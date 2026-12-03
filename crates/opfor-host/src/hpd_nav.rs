//! Kynogon `pathdata.hpd` route graph -> Nemesis navigation (round NAV-HPD-FIX, a stopgap until causeway).
//!
//! The file's layout is the suite's `bc2-formats::hpd` reader and `docs/navkit/research/KYNAPSE_SPEC.md` 4.3:
//! - a sector table entry (48 bytes): `u32` grid id `0xXXYY`, 6 x `f32` bounds (min x, max x, min y, max y,
//!   min z, max z), a reserved word, the block's size and offset (from the end of the table), date, time;
//! - a sector block: `u32` node count, `u32` edge count, the nodes (36 bytes: `u32` id, 3 x `f32` world
//!   position Y up, flags, value, a, b, c), the edges (12 bytes in v2, 20 in v1 with the same first 12: cost,
//!   source node index, target node index, indices local to the sector), then the runtime mesh.
//!
//! Node positions are world space already. The level's `SectorOffsets` (`XOffset` / `ZOffset`) place the sector
//! grid, not the nodes: a sector's 100 m cell is its grid id plus the offset (`floor(centre / 100) = id + offset`).
//! The decoder infers the offset the file was built with from its own sectors, so a configured offset can be
//! checked against it; nothing is added to a position.
//!
//! A border node (id high bit) is stored in every sector it joins, with the same id and position; the copies are
//! merged into one node so routes cross sector lines.
//!
//! Nemesis's `TacticalAgentManager` (nemesis rev `59aa882`) plans only on its flat `NavGrid2D` or on a `NavMesh`
//! set with `set_navmesh`, so the route graph is handed over as a `NavMesh`: one square polygon around every node
//! and one corridor polygon along every edge, joined by point portals at the nodes. A path found on it runs
//! through the graph's nodes at their real heights.

use std::collections::{BTreeMap, BTreeSet};

use nemesis_nav::{NavMesh, PolyFlags, PolyId, WaypointFlags, WaypointGraph, WaypointId};
use nemesis_proto::Vec3;

/// The v2 file's first 12 bytes.
pub const HPD_V2_MAGIC: &[u8; 12] = b"Kynogon HPD\0";
/// The v1 (BFBC1) file's first word.
pub const HPD_V1_MAGIC: u32 = 0x3FA6_6666;
pub const HPD_V1_HDR_LEN: usize = 0x84;
pub const HPD_V2_HDR_LEN: usize = 0x9C;
pub const HPD_SECTOR_ENTRY_LEN: usize = 48;
pub const HPD_NODE_LEN: usize = 36;
pub const HPD_V1_EDGE_LEN: usize = 20;
pub const HPD_V2_EDGE_LEN: usize = 12;
/// A node id's high bit: a border node shared with neighbouring sectors.
pub const HPD_BORDER_BIT: u32 = 0x8000_0000;
/// Frostbite's sector grid cell in metres.
pub const SECTOR_SIZE_M: f32 = 100.0;

/// Half the side of the square polygon put around every route node (metres).
pub const NODE_HALF_M: f32 = 2.0;
/// Half the width of the corridor polygon put along every route edge (metres).
pub const EDGE_HALF_M: f32 = 1.0;
/// The `NavMesh` vertical tolerance for route-graph meshes (metres above / below a polygon).
pub const ROUTE_VERTICAL_TOLERANCE_M: f32 = 2.5;
/// The largest layer handed to Nemesis node by node; larger ones go on cells ([`add_cell_layer`]).
pub const EXACT_MAX_NODES: usize = 50_000;
/// The cell size for large layers (metres).
pub const CELL_M: f32 = 6.0;

/// Converts Frostbite right-handed Y-up `[x, y_up, z]` into Nemesis right-handed Z-up
/// (`x' = x, y' = -z, z' = y`, determinant `+1`).
#[inline]
pub const fn fb_to_nemesis(fb: [f32; 3]) -> Vec3 {
    Vec3::new(fb[0], -fb[2], fb[1])
}

/// Which `PathfindingType` a file belongs to (`ai/levels/<lv>/<layer>/pathdata.hpd`).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum HpdLayer {
    Infantry,
    Vehicle,
}

impl HpdLayer {
    /// The `NavMesh` polygon flags of this layer's polygons.
    pub const fn poly_flags(self) -> PolyFlags {
        match self {
            Self::Infantry => PolyFlags::WALKABLE,
            Self::Vehicle => PolyFlags::VEHICLE_OK,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Infantry => "infantry",
            Self::Vehicle => "vehicle",
        }
    }
}

/// A route-graph node after merging border copies: Frostbite world position, Y up.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct HpdNode {
    pub id: u32,
    pub pos_fb: [f32; 3],
    pub border: bool,
}

/// A sector table entry's grid id and bounds.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct HpdSector {
    /// `0xXXYY`: x grid id in the high byte, z grid id in the low byte.
    pub grid_id: u32,
    /// min x, max x, min y, max y, min z, max z.
    pub bounds: [f32; 6],
}

/// A decoded route graph: merged nodes and undirected edges (indices into `nodes`, `a < b`).
#[derive(Clone, Default, Debug)]
pub struct HpdRouteGraph {
    pub is_v2: bool,
    pub sectors: Vec<HpdSector>,
    pub nodes: Vec<HpdNode>,
    pub edges: Vec<(u32, u32)>,
    /// Node records in the file (border copies counted in every sector).
    pub raw_nodes: usize,
    /// Edge records in the file (both directions counted).
    pub raw_edges: usize,
    /// Nodes outside their sector's bounds (more than 1 m): 0 when positions are world space.
    pub nodes_outside_sector: usize,
    /// Sectors whose block could not be read (skipped).
    pub bad_sectors: usize,
}

/// Summary returned after decoding a Kynogon `pathdata.hpd` file.
#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub struct HpdDecodeSummary {
    pub sectors: usize,
    pub nodes: usize,
    pub edges: usize,
    pub raw_nodes: usize,
    pub raw_edges: usize,
    pub is_v2: bool,
    /// The `SectorOffsets` the file was built with (most common per-sector value), if any sector has bounds.
    pub file_sector_offsets: Option<(i32, i32)>,
    /// Sectors agreeing with `file_sector_offsets`.
    pub sectors_on_offsets: usize,
    pub nodes_outside_sector: usize,
    pub bad_sectors: usize,
    /// Lowest and highest node height (Frostbite Y).
    pub height_range: Option<(f32, f32)>,
}

fn rd_u32_le(buf: &[u8], off: usize) -> Option<u32> {
    let bytes: [u8; 4] = buf.get(off..off.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn rd_f32_le(buf: &[u8], off: usize) -> Option<f32> {
    Some(f32::from_bits(rd_u32_le(buf, off)?))
}

/// Decodes a Kynogon `pathdata.hpd` (v1 or v2) into its route graph, merging border-node copies.
///
/// # Errors
/// A bad magic, a truncated header or sector table, or a payload past the end of the file.
pub fn decode_hpd_route_graph(data: &[u8]) -> Result<HpdRouteGraph, String> {
    let (is_v2, hdr_len, sector_count, edge_len) = if data.starts_with(HPD_V2_MAGIC) {
        if data.len() < HPD_V2_HDR_LEN {
            return Err("HPD v2 header truncated".into());
        }
        let sc = rd_u32_le(data, 0x14).unwrap_or(0) as usize;
        (true, HPD_V2_HDR_LEN, sc, HPD_V2_EDGE_LEN)
    } else {
        if data.len() < HPD_V1_HDR_LEN {
            return Err("HPD v1 header truncated".into());
        }
        let magic = rd_u32_le(data, 0).unwrap_or(0);
        if magic != HPD_V1_MAGIC {
            return Err(format!("invalid HPD magic {magic:#010x}"));
        }
        let sc = rd_u32_le(data, 4).unwrap_or(0) as usize;
        (false, HPD_V1_HDR_LEN, sc, HPD_V1_EDGE_LEN)
    };

    let tbl_end = sector_count
        .checked_mul(HPD_SECTOR_ENTRY_LEN)
        .and_then(|t| t.checked_add(hdr_len))
        .ok_or_else(|| "HPD sector table overflow".to_string())?;
    if tbl_end > data.len() {
        return Err("HPD sector table exceeds buffer length".into());
    }

    // Blocks are addressed from the end of the table; the last block ends the file.
    let pay_base = if sector_count == 0 {
        tbl_end
    } else {
        let last_pos = hdr_len + (sector_count - 1) * HPD_SECTOR_ENTRY_LEN;
        let last_sz = rd_u32_le(data, last_pos + 0x20).unwrap_or(0) as usize;
        let last_off = rd_u32_le(data, last_pos + 0x24).unwrap_or(0) as usize;
        let total = last_off
            .checked_add(last_sz)
            .ok_or_else(|| "HPD payload length overflow".to_string())?;
        if total > data.len() {
            return Err("HPD payload exceeds file length".into());
        }
        data.len() - total
    };

    let mut graph = HpdRouteGraph {
        is_v2,
        ..HpdRouteGraph::default()
    };
    // Border copies: (id, exact position bits) -> merged node index.
    let mut border_index: BTreeMap<(u32, [u32; 3]), u32> = BTreeMap::new();
    let mut edge_set: BTreeSet<(u32, u32)> = BTreeSet::new();

    for i in 0..sector_count {
        let epos = hdr_len + i * HPD_SECTOR_ENTRY_LEN;
        let grid_id = rd_u32_le(data, epos).unwrap_or(0);
        let mut bounds = [0.0f32; 6];
        for (k, b) in bounds.iter_mut().enumerate() {
            *b = rd_f32_le(data, epos + 4 + k * 4).unwrap_or(f32::NAN);
        }
        graph.sectors.push(HpdSector { grid_id, bounds });

        let sz = rd_u32_le(data, epos + 0x20).unwrap_or(0) as usize;
        let off = rd_u32_le(data, epos + 0x24).unwrap_or(0) as usize;
        let Some(sec) = pay_base
            .checked_add(off)
            .and_then(|s| Some((s, s.checked_add(sz)?)))
            .and_then(|(s, e)| data.get(s..e))
            .filter(|s| s.len() >= 8)
        else {
            graph.bad_sectors += 1;
            continue;
        };
        let n_nodes = rd_u32_le(sec, 0).unwrap_or(0) as usize;
        let n_edges = rd_u32_le(sec, 4).unwrap_or(0) as usize;
        let nodes_end = n_nodes
            .checked_mul(HPD_NODE_LEN)
            .and_then(|n| n.checked_add(8));
        let edges_end = nodes_end.and_then(|ne| n_edges.checked_mul(edge_len)?.checked_add(ne));
        let (Some(nodes_end), Some(edges_end)) = (nodes_end, edges_end) else {
            graph.bad_sectors += 1;
            continue;
        };
        if edges_end > sec.len() {
            graph.bad_sectors += 1;
            continue;
        }

        // Local node index -> merged node index.
        let mut local = Vec::with_capacity(n_nodes);
        for n in 0..n_nodes {
            let noff = 8 + n * HPD_NODE_LEN;
            let id = rd_u32_le(sec, noff).unwrap_or(0);
            let pos_fb = [
                rd_f32_le(sec, noff + 4).unwrap_or(f32::NAN),
                rd_f32_le(sec, noff + 8).unwrap_or(f32::NAN),
                rd_f32_le(sec, noff + 12).unwrap_or(f32::NAN),
            ];
            graph.raw_nodes += 1;
            if !node_in_bounds(pos_fb, &bounds) {
                graph.nodes_outside_sector += 1;
            }
            let border = id & HPD_BORDER_BIT != 0;
            let idx = if border {
                let key = (id, pos_fb.map(f32::to_bits));
                *border_index.entry(key).or_insert_with(|| {
                    graph.nodes.push(HpdNode { id, pos_fb, border });
                    (graph.nodes.len() - 1) as u32
                })
            } else {
                graph.nodes.push(HpdNode { id, pos_fb, border });
                (graph.nodes.len() - 1) as u32
            };
            local.push(idx);
        }

        for e in 0..n_edges {
            let eoff = nodes_end + e * edge_len;
            let (Some(src), Some(dst)) = (rd_u32_le(sec, eoff + 4), rd_u32_le(sec, eoff + 8))
            else {
                continue;
            };
            graph.raw_edges += 1;
            let (Some(&a), Some(&b)) = (local.get(src as usize), local.get(dst as usize)) else {
                continue;
            };
            if a != b {
                edge_set.insert((a.min(b), a.max(b)));
            }
        }
    }
    graph.edges = edge_set.into_iter().collect();
    Ok(graph)
}

fn node_in_bounds(p: [f32; 3], b: &[f32; 6]) -> bool {
    const SLACK: f32 = 1.0;
    if b.iter().any(|v| !v.is_finite()) {
        return true;
    }
    p[0] >= b[0] - SLACK
        && p[0] <= b[1] + SLACK
        && p[1] >= b[2] - SLACK
        && p[1] <= b[3] + SLACK
        && p[2] >= b[4] - SLACK
        && p[2] <= b[5] + SLACK
}

impl HpdRouteGraph {
    /// The `SectorOffsets` the file was built with: per sector `floor(centre / 100) - grid id` on x and z,
    /// the most common value (ties to the smallest), and how many sectors agree with it.
    pub fn inferred_sector_offsets(&self) -> Option<((i32, i32), usize)> {
        let mut votes: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        for s in &self.sectors {
            let b = s.bounds;
            if b.iter().any(|v| !v.is_finite() || v.abs() > 1e5) {
                continue;
            }
            let gx = ((s.grid_id >> 8) & 0xFF) as i32;
            let gz = (s.grid_id & 0xFF) as i32;
            let cx = ((b[0] + b[1]) * 0.5 / SECTOR_SIZE_M).floor() as i32;
            let cz = ((b[4] + b[5]) * 0.5 / SECTOR_SIZE_M).floor() as i32;
            *votes.entry((cx - gx, cz - gz)).or_insert(0) += 1;
        }
        let mut best: Option<((i32, i32), usize)> = None;
        for (k, n) in votes {
            if best.is_none_or(|(_, bn)| n > bn) {
                best = Some((k, n));
            }
        }
        best
    }

    /// Lowest and highest node height (Frostbite Y), finite values only.
    pub fn height_range(&self) -> Option<(f32, f32)> {
        let mut r: Option<(f32, f32)> = None;
        for n in &self.nodes {
            let y = n.pos_fb[1];
            if y.is_finite() {
                r = Some(r.map_or((y, y), |(lo, hi)| (lo.min(y), hi.max(y))));
            }
        }
        r
    }

    pub fn summary(&self) -> HpdDecodeSummary {
        let inferred = self.inferred_sector_offsets();
        HpdDecodeSummary {
            sectors: self.sectors.len(),
            nodes: self.nodes.len(),
            edges: self.edges.len(),
            raw_nodes: self.raw_nodes,
            raw_edges: self.raw_edges,
            is_v2: self.is_v2,
            file_sector_offsets: inferred.map(|(o, _)| o),
            sectors_on_offsets: inferred.map_or(0, |(_, n)| n),
            nodes_outside_sector: self.nodes_outside_sector,
            bad_sectors: self.bad_sectors,
            height_range: self.height_range(),
        }
    }

    /// The graph as a Nemesis `WaypointGraph` (node ids = merged indices + `id_base`), Z up.
    pub fn to_waypoint_graph(&self, layer: HpdLayer, id_base: u32) -> WaypointGraph {
        let flags = match layer {
            HpdLayer::Infantry => WaypointFlags::NONE,
            HpdLayer::Vehicle => WaypointFlags::VEHICLE_OK,
        };
        let mut g = WaypointGraph::new();
        for (i, n) in self.nodes.iter().enumerate() {
            g.add_node(
                WaypointId(id_base + i as u32),
                fb_to_nemesis(n.pos_fb),
                flags,
            );
        }
        for &(a, b) in &self.edges {
            g.connect_bidirectional(WaypointId(id_base + a), WaypointId(id_base + b), 1.0, flags);
        }
        g
    }
}

/// Counts of a route-graph `NavMesh` build.
#[derive(Copy, Clone, Eq, PartialEq, Default, Debug)]
pub struct RouteMeshStats {
    pub node_polys: usize,
    pub edge_polys: usize,
    pub portals: usize,
    /// Edges between nodes at the same x / z (stacked): joined directly, no corridor.
    pub vertical_edges: usize,
    /// Cell-cluster polygons (layers over [`EXACT_MAX_NODES`]).
    pub cell_polys: usize,
    /// Layers built on cells.
    pub cell_layers: usize,
}

/// Builds one Nemesis `NavMesh` from route-graph layers with the default sizes: a layer of at most
/// [`EXACT_MAX_NODES`] nodes exactly ([`add_exact_layer`]), a larger one on [`CELL_M`] cells ([`add_cell_layer`]).
/// Each layer's polygons carry its [`HpdLayer::poly_flags`].
pub fn build_route_navmesh(layers: &[(&HpdRouteGraph, HpdLayer)]) -> (NavMesh, RouteMeshStats) {
    build_route_navmesh_with(layers, EXACT_MAX_NODES, CELL_M)
}

/// [`build_route_navmesh`] with an explicit exact-graph limit and cell size.
pub fn build_route_navmesh_with(
    layers: &[(&HpdRouteGraph, HpdLayer)],
    exact_max_nodes: usize,
    cell_m: f32,
) -> (NavMesh, RouteMeshStats) {
    let mut mesh = NavMesh::new(ROUTE_VERTICAL_TOLERANCE_M);
    let mut stats = RouteMeshStats::default();
    let mut next_id = 0u32;
    for &(graph, layer) in layers {
        if graph.nodes.len() <= exact_max_nodes {
            add_exact_layer(
                &mut mesh,
                &mut stats,
                &mut next_id,
                graph,
                layer.poly_flags(),
            );
        } else {
            add_cell_layer(
                &mut mesh,
                &mut stats,
                &mut next_id,
                graph,
                layer.poly_flags(),
                cell_m,
            );
            stats.cell_layers += 1;
        }
    }
    (mesh, stats)
}

/// The exact graph: a square polygon of half side [`NODE_HALF_M`] at every node, a corridor of half width
/// [`EDGE_HALF_M`] along every edge, and point portals at the nodes, so a path is the graph's node sequence at
/// the nodes' heights.
pub fn add_exact_layer(
    mesh: &mut NavMesh,
    stats: &mut RouteMeshStats,
    next_id: &mut u32,
    graph: &HpdRouteGraph,
    flags: PolyFlags,
) {
    let node_base = *next_id;
    let pos: Vec<Vec3> = graph
        .nodes
        .iter()
        .map(|n| fb_to_nemesis(n.pos_fb))
        .collect();
    for p in &pos {
        let h = NODE_HALF_M;
        mesh.add_polygon(
            PolyId(*next_id),
            vec![
                Vec3::new(p.x - h, p.y - h, p.z),
                Vec3::new(p.x + h, p.y - h, p.z),
                Vec3::new(p.x + h, p.y + h, p.z),
                Vec3::new(p.x - h, p.y + h, p.z),
            ],
            flags,
        );
        *next_id += 1;
        stats.node_polys += 1;
    }
    for &(a, b) in &graph.edges {
        let (Some(&pa), Some(&pb)) = (pos.get(a as usize), pos.get(b as usize)) else {
            continue;
        };
        let (na, nb) = (PolyId(node_base + a), PolyId(node_base + b));
        let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-3 {
            mesh.connect_portals(na, nb, (pa + pb).scale(0.5), 1.0);
            stats.vertical_edges += 1;
            stats.portals += 1;
            continue;
        }
        // Left normal of a -> b in the XY plane; vertices counter-clockwise.
        let (nx, ny) = (-dy / len * EDGE_HALF_M, dx / len * EDGE_HALF_M);
        let corridor = PolyId(*next_id);
        mesh.add_polygon(
            corridor,
            vec![
                Vec3::new(pa.x - nx, pa.y - ny, pa.z),
                Vec3::new(pb.x - nx, pb.y - ny, pb.z),
                Vec3::new(pb.x + nx, pb.y + ny, pb.z),
                Vec3::new(pa.x + nx, pa.y + ny, pa.z),
            ],
            flags,
        );
        *next_id += 1;
        stats.edge_polys += 1;
        mesh.connect_portals(na, corridor, pa, 1.0);
        mesh.connect_portals(corridor, nb, pb, 1.0);
        stats.portals += 2;
    }
}

fn uf_find(p: &mut [u32], mut x: u32) -> u32 {
    while p[x as usize] != x {
        let up = p[p[x as usize] as usize];
        p[x as usize] = up;
        x = up;
    }
    x
}

/// A large graph on `cell_m` cells (Nemesis's `NavMesh` search and point location are linear in polygons, too
/// slow on DICE's densest graphs: MP_005 infantry has 395,853 nodes): the nodes of one x / z cell that the
/// graph joins inside the cell form one cluster (so floors and the two sides of a wall stay apart), drawn as
/// the cell's square with each corner at the height of the cluster node nearest it. Clusters joined by an edge
/// share a point portal at the midpoint of the shortest such edge, so a path crosses from cell to cell on the
/// graph's own edges at their heights.
pub fn add_cell_layer(
    mesh: &mut NavMesh,
    stats: &mut RouteMeshStats,
    next_id: &mut u32,
    graph: &HpdRouteGraph,
    flags: PolyFlags,
    cell_m: f32,
) {
    let cell_m = cell_m.max(1.0);
    let n = graph.nodes.len();
    let key = |i: usize| {
        let p = graph.nodes[i].pos_fb;
        (
            (p[0] / cell_m).floor() as i32,
            (p[2] / cell_m).floor() as i32,
        )
    };
    let keys: Vec<(i32, i32)> = (0..n).map(key).collect();
    let mut parent: Vec<u32> = (0..n as u32).collect();
    for &(a, b) in &graph.edges {
        if keys.get(a as usize) == keys.get(b as usize) && (b as usize) < n {
            let (ra, rb) = (uf_find(&mut parent, a), uf_find(&mut parent, b));
            if ra != rb {
                parent[ra.max(rb) as usize] = ra.min(rb);
            }
        }
    }
    // Root -> cluster polygon id, in node order (deterministic).
    let mut cluster_of = vec![0u32; n];
    let mut members: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for i in 0..n as u32 {
        let r = uf_find(&mut parent, i);
        members.entry(r).or_default().push(i);
    }
    let mut cluster_id: BTreeMap<u32, u32> = BTreeMap::new();
    for (&root, list) in &members {
        let id = *next_id;
        *next_id += 1;
        cluster_id.insert(root, id);
        for &m in list {
            cluster_of[m as usize] = id;
        }
        let (cx, cz) = keys[root as usize];
        let (x0, z0) = (cx as f32 * cell_m, cz as f32 * cell_m);
        let (x1, z1) = (x0 + cell_m, z0 + cell_m);
        let corner = |x: f32, z: f32| {
            let mut best = (f32::MAX, 0.0f32);
            for &m in list {
                let p = graph.nodes[m as usize].pos_fb;
                let d = (p[0] - x) * (p[0] - x) + (p[2] - z) * (p[2] - z);
                if d < best.0 {
                    best = (d, p[1]);
                }
            }
            fb_to_nemesis([x, best.1, z])
        };
        // Counter-clockwise in Nemesis x / y (y = -z).
        mesh.add_polygon(
            PolyId(id),
            vec![
                corner(x0, z1),
                corner(x1, z1),
                corner(x1, z0),
                corner(x0, z0),
            ],
            flags,
        );
        stats.cell_polys += 1;
    }
    // Cluster pair -> (squared length, midpoint) of the shortest edge joining them.
    let mut joins: BTreeMap<(u32, u32), (f32, [f32; 3])> = BTreeMap::new();
    for &(a, b) in &graph.edges {
        let (Some(&ca), Some(&cb)) = (cluster_of.get(a as usize), cluster_of.get(b as usize))
        else {
            continue;
        };
        if ca == cb {
            continue;
        }
        let (pa, pb) = (
            graph.nodes[a as usize].pos_fb,
            graph.nodes[b as usize].pos_fb,
        );
        let d2 = (0..3)
            .map(|k| (pb[k] - pa[k]) * (pb[k] - pa[k]))
            .sum::<f32>();
        let mid = [
            (pa[0] + pb[0]) * 0.5,
            (pa[1] + pb[1]) * 0.5,
            (pa[2] + pb[2]) * 0.5,
        ];
        let e = joins
            .entry((ca.min(cb), ca.max(cb)))
            .or_insert((f32::MAX, mid));
        if d2 < e.0 {
            *e = (d2, mid);
        }
    }
    for ((ca, cb), (_, mid)) in joins {
        mesh.connect_portals(PolyId(ca), PolyId(cb), fb_to_nemesis(mid), 1.0);
        stats.portals += 1;
    }
}

/// The `pathdata.hpd` files to plan on, infantry first:
/// - `configured` (`[dev] nemesis_hpd`, absolute or under `root`): that file (its layer from its folder name),
///   plus the sibling `vehicle/pathdata.hpd` when it is an `infantry/pathdata.hpd`;
/// - else `level` (`[dev] level`, e.g. `Levels/MP_005`): the first of `engine/Output/win32/ai/levels/<lv>` and
///   `modules/<module>/ai/levels/<lv>` (modules in name order) holding an infantry or vehicle `pathdata.hpd`.
pub fn resolve_level_hpds(
    root: &std::path::Path,
    configured: Option<&str>,
    level: Option<&str>,
) -> Vec<(std::path::PathBuf, HpdLayer)> {
    let layer_of = |p: &std::path::Path| {
        let parent = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|n| n.to_str());
        if parent.is_some_and(|n| n.eq_ignore_ascii_case("vehicle")) {
            HpdLayer::Vehicle
        } else {
            HpdLayer::Infantry
        }
    };
    let mut out = Vec::new();
    if let Some(c) = configured.map(str::trim).filter(|c| !c.is_empty()) {
        let p = std::path::Path::new(c);
        let full = if p.is_absolute() {
            p.to_path_buf()
        } else {
            root.join(p)
        };
        let layer = layer_of(&full);
        let in_infantry = full
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("infantry"));
        let vehicle = full
            .parent()
            .and_then(|d| d.parent())
            .map(|d| d.join("vehicle").join("pathdata.hpd"))
            .filter(|v| in_infantry && v.is_file());
        out.push((full, layer));
        if let Some(v) = vehicle {
            out.push((v, HpdLayer::Vehicle));
        }
        return out;
    }
    let Some(slug) = level
        .and_then(|l| l.rsplit(['/', '\\']).next())
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
    else {
        return out;
    };
    let mut dirs = vec![
        root.join("engine")
            .join("Output")
            .join("win32")
            .join("ai")
            .join("levels")
            .join(&slug),
    ];
    if let Ok(rd) = std::fs::read_dir(root.join("modules")) {
        let mut mods: Vec<std::path::PathBuf> =
            rd.filter_map(Result::ok).map(|e| e.path()).collect();
        mods.sort();
        dirs.extend(
            mods.into_iter()
                .map(|m| m.join("ai").join("levels").join(&slug)),
        );
    }
    for d in dirs {
        for layer in [HpdLayer::Infantry, HpdLayer::Vehicle] {
            let f = d.join(layer.name()).join("pathdata.hpd");
            if f.is_file() {
                out.push((f, layer));
            }
        }
        if !out.is_empty() {
            break;
        }
    }
    out
}

/// Where a level's Nemesis navigation comes from, in order of preference.
#[derive(Clone, PartialEq, Debug)]
pub enum NavSource {
    /// The traversal side file (`config/nemesis_traversal_v3.txt`).
    TraversalSideFile { polys: usize, portals: usize },
    /// The level's decoded `pathdata.hpd` route graph(s).
    HpdRouteGraph {
        layers: Vec<(HpdLayer, usize, usize)>,
        mesh: RouteMeshStats,
    },
    /// Neither: Nemesis's own flat `NavGrid2D` (plane z 0, no obstacles).
    FlatGrid,
}

impl std::fmt::Display for NavSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TraversalSideFile { polys, portals } => {
                write!(f, "traversal side file ({polys} polys, {portals} portals)")
            }
            Self::HpdRouteGraph { layers, mesh } => {
                write!(f, "pathdata.hpd route graph (")?;
                for (i, (layer, nodes, edges)) in layers.iter().enumerate() {
                    if i > 0 {
                        write!(f, "; ")?;
                    }
                    write!(f, "{}: {nodes} nodes, {edges} edges", layer.name())?;
                }
                write!(
                    f,
                    "; mesh {} node + {} edge + {} cell polys, {} portals)",
                    mesh.node_polys, mesh.edge_polys, mesh.cell_polys, mesh.portals
                )
            }
            Self::FlatGrid => write!(
                f,
                "flat fallback grid (no side file, no path data: bots plan at height 0 without obstacles)"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nemesis_nav::NavBackend;
    use nemesis_proto::LocomotionDomain;

    /// A node record: id, world position, then flags 0x8000_0000 and zeros.
    fn node(id: u32, p: [f32; 3]) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&id.to_le_bytes());
        for f in p {
            v.extend_from_slice(&f.to_le_bytes());
        }
        v.extend_from_slice(&0x8000_0000u32.to_le_bytes());
        v.extend_from_slice(&[0u8; HPD_NODE_LEN - 20]);
        v
    }

    fn edge(src: u32, dst: u32, len: f32) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&(0x8000_0000u32 | (len * 16.0) as u32).to_le_bytes());
        v.extend_from_slice(&src.to_le_bytes());
        v.extend_from_slice(&dst.to_le_bytes());
        v
    }

    /// A v2 file from sectors of (grid id, bounds, nodes, edges as local index pairs, both directions written).
    #[allow(clippy::type_complexity)]
    fn synth_hpd(sectors: &[(u32, [f32; 6], Vec<(u32, [f32; 3])>, Vec<(u32, u32)>)]) -> Vec<u8> {
        let mut hpd = vec![0u8; HPD_V2_HDR_LEN];
        hpd[0..12].copy_from_slice(HPD_V2_MAGIC);
        hpd[0x14..0x18].copy_from_slice(&(sectors.len() as u32).to_le_bytes());
        let mut blocks = Vec::new();
        let mut table = Vec::new();
        for (grid_id, bounds, nodes, edges) in sectors {
            let mut b = Vec::new();
            b.extend_from_slice(&(nodes.len() as u32).to_le_bytes());
            b.extend_from_slice(&((edges.len() * 2) as u32).to_le_bytes());
            for &(id, p) in nodes {
                b.extend_from_slice(&node(id, p));
            }
            for &(s, d) in edges {
                b.extend_from_slice(&edge(s, d, 1.0));
                b.extend_from_slice(&edge(d, s, 1.0));
            }
            b.extend_from_slice(b"KynogonRuntimeMesh\0\0");
            let mut entry = [0u8; HPD_SECTOR_ENTRY_LEN];
            entry[0..4].copy_from_slice(&grid_id.to_le_bytes());
            for (k, f) in bounds.iter().enumerate() {
                entry[4 + k * 4..8 + k * 4].copy_from_slice(&f.to_le_bytes());
            }
            entry[0x20..0x24].copy_from_slice(&(b.len() as u32).to_le_bytes());
            entry[0x24..0x28].copy_from_slice(&(blocks.len() as u32).to_le_bytes());
            table.extend_from_slice(&entry);
            blocks.extend_from_slice(&b);
        }
        hpd.extend_from_slice(&table);
        hpd.extend_from_slice(&blocks);
        hpd
    }

    /// Two sectors of a level 120-160 m up, SectorOffsets (-3, -7): sector 0x0309 is world cell x 0, z 2
    /// (z 200-300) and 0x030A the cell north of it (z 300-400), joined by border node 0x8000_0001 at z 300.
    fn two_sector_level() -> Vec<u8> {
        let border = 0x8000_0001;
        synth_hpd(&[
            (
                0x0309,
                [0.0, 100.0, 100.0, 200.0, 200.0, 300.0],
                vec![
                    (1, [10.0, 120.0, 210.0]),
                    (2, [40.0, 125.0, 260.0]),
                    (border, [50.0, 130.0, 300.0]),
                ],
                vec![(0, 1), (1, 2)],
            ),
            (
                0x030A,
                [0.0, 100.0, 100.0, 200.0, 300.0, 400.0],
                vec![
                    (border, [50.0, 130.0, 300.0]),
                    (1, [60.0, 150.0, 350.0]),
                    (2, [90.0, 160.0, 390.0]),
                ],
                vec![(0, 1), (1, 2)],
            ),
        ])
    }

    #[test]
    fn decodes_world_positions_after_the_node_id_and_merges_border_copies() {
        let g = decode_hpd_route_graph(&two_sector_level()).unwrap();
        assert!(g.is_v2);
        assert_eq!(g.sectors.len(), 2);
        assert_eq!(g.raw_nodes, 6);
        assert_eq!(g.raw_edges, 8);
        assert_eq!(
            g.nodes.len(),
            5,
            "the border node's two copies are one node"
        );
        assert_eq!(g.edges.len(), 4, "directed pairs are one undirected edge");
        // Positions are read at +4 (not the id at +0) and are not shifted by the offsets.
        assert_eq!(g.nodes[0].pos_fb, [10.0, 120.0, 210.0]);
        assert_eq!(g.nodes_outside_sector, 0);
        assert_eq!(g.height_range(), Some((120.0, 160.0)));
        let s = g.summary();
        assert_eq!(s.file_sector_offsets, Some((-3, -7)));
        assert_eq!(s.sectors_on_offsets, 2);
        assert_eq!(s.bad_sectors, 0);
    }

    #[test]
    fn route_navmesh_plans_across_sectors_at_node_heights() {
        let g = decode_hpd_route_graph(&two_sector_level()).unwrap();
        let (mesh, stats) = build_route_navmesh(&[(&g, HpdLayer::Infantry)]);
        assert_eq!(stats.node_polys, 5);
        assert_eq!(stats.edge_polys, 4);
        // From near the first node (0.5 m off it, at foot height) to the last.
        let start = fb_to_nemesis([10.5, 120.2, 210.3]);
        let goal = fb_to_nemesis([90.0, 160.0, 390.0]);
        let path = mesh.find_path(start, goal, LocomotionDomain::Foot).unwrap();
        assert!(path.waypoints.len() >= 2);
        let last = *path.waypoints.last().unwrap();
        assert!(last.distance(goal) < 1e-3);
        // Every waypoint is on the graph at its height (120-160 m), none at 0.
        for w in &path.waypoints {
            assert!(
                (119.0..=161.0).contains(&w.z),
                "waypoint {w:?} off the graph's heights"
            );
        }
        // The turning border node at (50, 130, 300) is on the path.
        let border = fb_to_nemesis([50.0, 130.0, 300.0]);
        assert!(path.waypoints.iter().any(|w| w.distance(border) < 1e-3));
        // Midway along an edge locates too (corridor polygon).
        assert!(mesh.is_traversable(fb_to_nemesis([25.0, 122.5, 235.0]), LocomotionDomain::Foot));
        // Far off the graph, or 50 m under it, does not.
        assert!(!mesh.is_traversable(
            fb_to_nemesis([10.0, 120.0, 230.0 + 50.0]),
            LocomotionDomain::Foot
        ));
        assert!(!mesh.is_traversable(fb_to_nemesis([10.0, 70.0, 210.0]), LocomotionDomain::Foot));
        // Infantry polygons are not vehicle ground.
        assert!(
            mesh.find_path(start, goal, LocomotionDomain::Wheeled)
                .is_none()
        );
    }

    #[test]
    fn vehicle_layer_shares_the_mesh_with_its_own_flags() {
        let g = decode_hpd_route_graph(&two_sector_level()).unwrap();
        let (mesh, stats) =
            build_route_navmesh(&[(&g, HpdLayer::Infantry), (&g, HpdLayer::Vehicle)]);
        assert_eq!(stats.node_polys, 10);
        let start = fb_to_nemesis([10.0, 120.0, 210.0]);
        let goal = fb_to_nemesis([90.0, 160.0, 390.0]);
        assert!(
            mesh.find_path(start, goal, LocomotionDomain::Wheeled)
                .is_some()
        );
        assert!(
            mesh.find_path(start, goal, LocomotionDomain::Foot)
                .is_some()
        );
    }

    #[test]
    fn rejects_bad_magic_and_truncation_and_skips_bad_blocks() {
        assert!(decode_hpd_route_graph(b"not an hpd file at all, really not one at all").is_err());
        let hpd = two_sector_level();
        assert!(decode_hpd_route_graph(&hpd[..HPD_V2_HDR_LEN + 10]).is_err());
        // A node count past the block: that sector is skipped, the other still decodes.
        let mut bad = hpd.clone();
        let first_block = HPD_V2_HDR_LEN + 2 * HPD_SECTOR_ENTRY_LEN;
        bad[first_block..first_block + 4].copy_from_slice(&1000u32.to_le_bytes());
        let g = decode_hpd_route_graph(&bad).unwrap();
        assert_eq!(g.bad_sectors, 1);
        assert_eq!(g.nodes.len(), 3);
    }

    #[test]
    fn stacked_nodes_join_without_a_corridor() {
        let hpd = synth_hpd(&[(
            0x0101,
            [0.0, 100.0, 0.0, 50.0, 0.0, 100.0],
            vec![(1, [10.0, 5.0, 10.0]), (2, [10.0, 6.5, 10.0])],
            vec![(0, 1)],
        )]);
        let g = decode_hpd_route_graph(&hpd).unwrap();
        let (_mesh, stats) = build_route_navmesh(&[(&g, HpdLayer::Infantry)]);
        assert_eq!(stats.vertical_edges, 1);
        assert_eq!(stats.edge_polys, 0);
    }

    #[test]
    fn large_layers_go_on_cells_that_keep_heights_and_split_unjoined_nodes() {
        let g = decode_hpd_route_graph(&two_sector_level()).unwrap();
        // Force cells (limit 0), 4 m: every node is its own cluster here.
        let (mesh, stats) = build_route_navmesh_with(&[(&g, HpdLayer::Infantry)], 0, 4.0);
        assert_eq!(
            (stats.cell_layers, stats.cell_polys, stats.node_polys),
            (1, 5, 0)
        );
        assert_eq!(stats.portals, 4);
        let start = fb_to_nemesis([10.5, 120.2, 210.3]);
        let goal = fb_to_nemesis([90.0, 160.0, 390.0]);
        let path = mesh.find_path(start, goal, LocomotionDomain::Foot).unwrap();
        for w in &path.waypoints {
            assert!(
                (119.0..=161.0).contains(&w.z),
                "waypoint {w:?} off the graph's heights"
            );
        }
        // Anywhere in a cluster's cell at its height locates; under it does not.
        assert!(mesh.is_traversable(fb_to_nemesis([11.9, 120.0, 211.9]), LocomotionDomain::Foot));
        assert!(!mesh.is_traversable(fb_to_nemesis([11.9, 90.0, 211.9]), LocomotionDomain::Foot));

        // One 50 m cell: joined nodes merge, an unjoined node in the same cell (another floor) stays apart.
        let hpd = synth_hpd(&[(
            0x0101,
            [0.0, 100.0, 0.0, 50.0, 0.0, 100.0],
            vec![
                (1, [10.0, 5.0, 10.0]),
                (2, [20.0, 5.0, 10.0]),
                (3, [15.0, 9.0, 12.0]),
            ],
            vec![(0, 1)],
        )]);
        let g = decode_hpd_route_graph(&hpd).unwrap();
        let (mesh, stats) = build_route_navmesh_with(&[(&g, HpdLayer::Infantry)], 0, 50.0);
        assert_eq!(stats.cell_polys, 2);
        assert_eq!(stats.portals, 0);
        assert!(mesh.is_traversable(fb_to_nemesis([30.0, 5.0, 30.0]), LocomotionDomain::Foot));
    }

    #[test]
    fn resolves_configured_and_level_path_data() {
        let root = std::env::temp_dir().join(format!("opfor_hpd_nav_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let eng = root.join("engine/Output/win32/ai/levels/sp_01");
        let modl = root.join("modules/bfbc2/ai/levels/mp_005");
        for d in [
            eng.join("infantry"),
            eng.join("vehicle"),
            modl.join("infantry"),
        ] {
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("pathdata.hpd"), b"x").unwrap();
        }
        // Level from [dev] level: the engine's output first, else a module's.
        let r = resolve_level_hpds(&root, None, Some("Levels/SP_01"));
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].1, r[1].1), (HpdLayer::Infantry, HpdLayer::Vehicle));
        let r = resolve_level_hpds(&root, None, Some("Levels/MP_005"));
        assert_eq!(r.len(), 1);
        assert!(r[0].0.starts_with(root.join("modules")));
        assert!(resolve_level_hpds(&root, None, Some("Levels/MP_404")).is_empty());
        assert!(resolve_level_hpds(&root, None, None).is_empty());
        // A configured infantry file brings its vehicle sibling; it wins over the level.
        let r = resolve_level_hpds(
            &root,
            Some("engine/Output/win32/ai/levels/sp_01/infantry/pathdata.hpd"),
            Some("Levels/MP_005"),
        );
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].1, HpdLayer::Vehicle);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nav_source_log_names_the_source() {
        let s = NavSource::FlatGrid.to_string();
        assert!(s.contains("flat fallback grid"));
        let s = NavSource::HpdRouteGraph {
            layers: vec![(HpdLayer::Infantry, 5, 4)],
            mesh: RouteMeshStats {
                node_polys: 5,
                edge_polys: 4,
                portals: 8,
                ..RouteMeshStats::default()
            },
        }
        .to_string();
        assert!(s.starts_with("pathdata.hpd route graph (infantry: 5 nodes, 4 edges"));
    }
}
