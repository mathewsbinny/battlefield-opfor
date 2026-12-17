//! The `pathdata.hpd` route graph as a Nemesis `NavWorld` (round BOT-39), for levels without a `.cwnav` (BF1943,
//! BFBC1, and any BFBC2 level not baked yet).
//!
//! Before this round a level without a bake handed the route graph to Nemesis only as a `NavMesh` of small polygons
//! (a 2 m square at every node, a 1 m corridor along every edge, [`crate::hpd_nav::build_route_navmesh`]). Nemesis
//! plans on such a mesh only when the bot stands on one of those polygons and the goal does too; a soldier spawned
//! a few metres off the graph, or a capture point's centre off it, gave no path, so every bot stood at its spawn for
//! the whole match (BOT-39 live: Wake and Harbour, 12 of 12 bots, `plans: 0`, move (0, 0) for 5 minutes). And
//! without a `NavWorld` Nemesis's leg executor, sight lines and the reachable-flag filter (BOT-38) were all off.
//!
//! [`HpdWorld`] snaps the start and the goal to the nearest graph node (horizontal distance, a height window), runs
//! A* over the graph's edges (lengths in metres, the caller's cost overlay at each edge's middle), and returns one
//! foot leg through the nodes. It plans on foot only (the vehicle layer's graph is not joined to the infantry one),
//! has no sight lines (`visible` stays unsupported: perception keeps its range and field-of-view limits) and no
//! seats, cover, perches or lanes.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use nemesis_nav::{
    CostOverlay, LegMode, LegTransition, LegWaypoint, NavCaps, NavLeg, NavPath, NavPlan, NavPlanRequest, NavStart,
    NavWorld, PlanError, PlanId, WaypointAction,
};
use nemesis_proto::{LocomotionDomain, Vec3};

use crate::hpd_nav::{HpdRouteGraph, fb_to_nemesis};

/// The spatial index's cell, metres.
pub const INDEX_CELL_M: f32 = 16.0;
/// A start further than this (horizontally) from every node is off the graph, metres.
pub const START_SNAP_M: f32 = 40.0;
/// A goal further than this from every node is off the graph, metres (a capture point's centre may stand on a roof
/// or a plinth the graph does not reach; its capture radius is larger than the walk to the nearest node).
pub const GOAL_SNAP_M: f32 = 60.0;
/// Nodes more than this above or below a point are not its neighbours when a closer-height one exists, metres.
pub const HEIGHT_WINDOW_M: f32 = 6.0;
/// The goal itself ends the leg when it is this close to its node (horizontally), metres; else the node does.
pub const GOAL_TAIL_M: f32 = 10.0;
/// A* gives up after expanding this many nodes.
pub const SEARCH_BUDGET: usize = 400_000;
/// The foot speed used for the plan's times, m/s.
pub const FOOT_SPEED_MS: f32 = 4.0;
/// The swim speed used for the plan's times, m/s.
pub const SWIM_SPEED_MS: f32 = 2.0;
/// The longest swim from an isolated part of the graph to the level's main part, metres (Wake's carriers lie 170 -
/// 180 m off the island).
pub const SWIM_MAX_M: f32 = 300.0;
/// A swim starts at most this far above the node it reaches (a carrier's deck over a beach), metres.
pub const SWIM_MAX_DROP_M: f32 = 30.0;
/// A swim ends at most this far above the node it starts from (a shore, not a cliff top), metres.
pub const SWIM_MAX_CLIMB_M: f32 = 4.0;
/// Nodes of a part tried when looking for its swim.
pub const SWIM_SAMPLES: usize = 3000;
/// A swimming soldier snaps to a node this far away, metres.
pub const SWIMMER_SNAP_M: f32 = 250.0;
/// Sight lines are sampled this often, metres.
pub const SIGHT_STEP_M: f32 = 4.0;
/// A sample's ground is the nearest node within this distance (horizontally), metres.
pub const SIGHT_GROUND_M: f32 = 4.0;
/// A sight line this far under a sample's lowest ground is blocked, metres.
pub const SIGHT_MARGIN_M: f32 = 0.5;

#[derive(Copy, Clone, PartialEq)]
struct Open {
    f: f32,
    node: u32,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.total_cmp(&self.f).then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A level's infantry route graph, Nemesis frame (Z up).
#[derive(Debug, Default)]
pub struct HpdWorld {
    nodes: Vec<Vec3>,
    /// Per node: (neighbour, length in metres).
    adj: Vec<Vec<(u32, f32)>>,
    index: HashMap<(i32, i32), Vec<u32>>,
    /// Per node: its connected part (parts numbered from 0; `main` is the largest).
    comp: Vec<u32>,
    comp_size: Vec<usize>,
    main: u32,
    /// Swim crossings found so far: (from part, to part) -> (node leaving `from`, node reached in `to`).
    crossings: HashMap<(u32, u32), Option<(u32, u32)>>,
    next_plan: u32,
}

fn cell_of(p: Vec3) -> (i32, i32) {
    ((p.x / INDEX_CELL_M).floor() as i32, (p.y / INDEX_CELL_M).floor() as i32)
}

fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

impl HpdWorld {
    /// Builds the world from a decoded graph (Frostbite positions are turned Z up here).
    #[must_use]
    pub fn from_graph(graph: &HpdRouteGraph) -> Self {
        let nodes: Vec<Vec3> = graph.nodes.iter().map(|n| fb_to_nemesis(n.pos_fb)).collect();
        let mut adj = vec![Vec::new(); nodes.len()];
        for &(a, b) in &graph.edges {
            let (ai, bi) = (a as usize, b as usize);
            if ai >= nodes.len() || bi >= nodes.len() || ai == bi {
                continue;
            }
            let len = nodes[ai].distance(nodes[bi]).max(0.01);
            adj[ai].push((b, len));
            adj[bi].push((a, len));
        }
        let mut index: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, &p) in nodes.iter().enumerate() {
            index.entry(cell_of(p)).or_default().push(i as u32);
        }
        let mut comp = vec![u32::MAX; nodes.len()];
        let mut comp_size = Vec::new();
        for s in 0..nodes.len() {
            if comp[s] != u32::MAX {
                continue;
            }
            let c = comp_size.len() as u32;
            comp[s] = c;
            let mut stack = vec![s as u32];
            let mut n = 0usize;
            while let Some(x) = stack.pop() {
                n += 1;
                for &(y, _) in &adj[x as usize] {
                    if comp[y as usize] == u32::MAX {
                        comp[y as usize] = c;
                        stack.push(y);
                    }
                }
            }
            comp_size.push(n);
        }
        let main = (0..comp_size.len()).max_by_key(|&c| comp_size[c]).unwrap_or(0) as u32;
        Self {
            nodes,
            adj,
            index,
            comp,
            comp_size,
            main,
            crossings: HashMap::new(),
            next_plan: 1,
        }
    }

    /// The connected parts' sizes, largest first (tests).
    #[cfg(test)]
    #[must_use]
    pub fn part_sizes(&self) -> Vec<usize> {
        let mut v = self.comp_size.clone();
        v.sort_unstable_by(|a, b| b.cmp(a));
        v
    }

    /// The node nearest `p` (horizontally, within `max_m`) of part `part` and at most `max_rise` above `p`, by ring
    /// search over the index.
    fn nearest_in_part(&self, p: Vec3, part: u32, max_m: f32, max_rise: f32) -> Option<(f32, u32)> {
        let (cx, cy) = cell_of(p);
        let rings = (max_m / INDEX_CELL_M).ceil() as i32;
        let mut best: Option<(f32, u32)> = None;
        for r in 0..=rings {
            for dx in -r..=r {
                for dy in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let Some(list) = self.index.get(&(cx + dx, cy + dy)) else {
                        continue;
                    };
                    for &i in list {
                        if self.comp[i as usize] != part || self.nodes[i as usize].z - p.z > max_rise {
                            continue;
                        }
                        let d = flat_dist(self.nodes[i as usize], p);
                        if d <= max_m && best.is_none_or(|b| d < b.0) {
                            best = Some((d, i));
                        }
                    }
                }
            }
            // a ring further out cannot hold anything nearer than (r - 1) cells
            if best.is_some_and(|b| b.0 < (r as f32 - 1.0).max(0.0) * INDEX_CELL_M) {
                break;
            }
        }
        best
    }

    /// The shortest swim from part `from` to part `to`: the pair of nodes closest horizontally, within
    /// [`SWIM_MAX_M`] and [`SWIM_MAX_DROP_M`] (cached; at most [`SWIM_SAMPLES`] nodes of `from` are tried).
    fn crossing(&mut self, from: u32, to: u32) -> Option<(u32, u32)> {
        if let Some(c) = self.crossings.get(&(from, to)) {
            return *c;
        }
        let members: Vec<u32> = (0..self.nodes.len() as u32)
            .filter(|&i| self.comp[i as usize] == from)
            .collect();
        let stride = (members.len() / SWIM_SAMPLES).max(1);
        let mut best: Option<(f32, u32, u32)> = None;
        for &a in members.iter().step_by(stride) {
            let pa = self.nodes[a as usize];
            if let Some((d, b)) = self.nearest_in_part(pa, to, SWIM_MAX_M, f32::INFINITY)
                && pa.z - self.nodes[b as usize].z <= SWIM_MAX_DROP_M
                && self.nodes[b as usize].z - pa.z <= SWIM_MAX_CLIMB_M
                && best.is_none_or(|x| d < x.0)
            {
                best = Some((d, a, b));
            }
        }
        let out = best.map(|(_, a, b)| (a, b));
        self.crossings.insert((from, to), out);
        out
    }

    /// Node count (tests).
    #[cfg(test)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the graph has no node.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The node nearest `p` within `max_m` horizontally: among the nodes within [`HEIGHT_WINDOW_M`] of `p`'s height
    /// when any is in reach (a soldier on a bridge snaps to the bridge, not the road under it), else any height. Only
    /// nodes with at least one edge count.
    #[must_use]
    pub fn nearest_node(&self, p: Vec3, max_m: f32) -> Option<u32> {
        let r = (max_m / INDEX_CELL_M).ceil() as i32;
        let (cx, cy) = cell_of(p);
        let mut best_in: Option<(f32, u32)> = None;
        let mut best_any: Option<(f32, u32)> = None;
        for dx in -r..=r {
            for dy in -r..=r {
                let Some(list) = self.index.get(&(cx + dx, cy + dy)) else {
                    continue;
                };
                for &i in list {
                    if self.adj[i as usize].is_empty() {
                        continue;
                    }
                    let n = self.nodes[i as usize];
                    let d = flat_dist(n, p);
                    if d > max_m {
                        continue;
                    }
                    let dz = (n.z - p.z).abs();
                    let score = d + dz;
                    if dz <= HEIGHT_WINDOW_M && best_in.is_none_or(|b| score < b.0) {
                        best_in = Some((score, i));
                    }
                    if best_any.is_none_or(|b| score < b.0) {
                        best_any = Some((score, i));
                    }
                }
            }
        }
        best_in.or(best_any).map(|b| b.1)
    }

    /// A* from node `s` to node `g`: the node sequence, or `None` (not joined, or over the budget).
    #[must_use]
    pub fn route(&self, s: u32, g: u32, cost: &dyn CostOverlay) -> Option<Vec<u32>> {
        if s == g {
            return Some(vec![s]);
        }
        let goal = self.nodes[g as usize];
        let mut best: HashMap<u32, (f32, u32)> = HashMap::new();
        let mut open = BinaryHeap::new();
        best.insert(s, (0.0, s));
        open.push(Open {
            f: self.nodes[s as usize].distance(goal),
            node: s,
        });
        let mut expanded = 0usize;
        while let Some(Open { node, .. }) = open.pop() {
            if node == g {
                let mut out = vec![g];
                let mut cur = g;
                while cur != s {
                    cur = best[&cur].1;
                    out.push(cur);
                }
                out.reverse();
                return Some(out);
            }
            expanded += 1;
            if expanded > SEARCH_BUDGET {
                return None;
            }
            let here = best[&node].0;
            let p = self.nodes[node as usize];
            for &(next, len) in &self.adj[node as usize] {
                let q = self.nodes[next as usize];
                let mid = Vec3::new((p.x + q.x) * 0.5, (p.y + q.y) * 0.5, (p.z + q.z) * 0.5);
                let extra = cost.cost_per_mille(LegMode::Foot, mid) as f32 / 1000.0;
                let c = here + len * (1.0 + extra);
                if best.get(&next).is_none_or(|b| c < b.0) {
                    best.insert(next, (c, node));
                    open.push(Open {
                        f: c + q.distance(goal),
                        node: next,
                    });
                }
            }
        }
        None
    }

    /// The foot route's points from `start` to `goal`: the snapped nodes' route, the goal itself at the end when it
    /// is near its node.
    pub fn foot_points(&self, start: Vec3, goal: Vec3, cost: &dyn CostOverlay) -> Result<Vec<Vec3>, PlanError> {
        let s = self.nearest_node(start, START_SNAP_M).ok_or(PlanError::OffMesh)?;
        let g = self.nearest_node(goal, GOAL_SNAP_M).ok_or(PlanError::OffMesh)?;
        if self.comp[s as usize] != self.comp[g as usize] {
            return Err(PlanError::NoPath);
        }
        let route = self.route(s, g, cost).ok_or(PlanError::NoPath)?;
        let mut pts: Vec<Vec3> = route.iter().map(|&i| self.nodes[i as usize]).collect();
        if flat_dist(self.nodes[g as usize], goal) <= GOAL_TAIL_M {
            pts.push(goal);
        }
        Ok(pts)
    }
}

impl HpdWorld {
    /// The ground under `p`: the nearest node within [`SIGHT_GROUND_M`] horizontally; of nodes stacked there (within
    /// 1 m of the nearest, horizontally) the lowest, so a road under a bridge counts as the ground.
    fn ground_below(&self, p: Vec3) -> Option<f32> {
        let (cx, cy) = cell_of(p);
        let mut near: Vec<(f32, f32)> = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &i in self.index.get(&(cx + dx, cy + dy)).map_or(&[][..], Vec::as_slice) {
                    let n = self.nodes[i as usize];
                    let d = flat_dist(n, p);
                    if d <= SIGHT_GROUND_M {
                        near.push((d, n.z));
                    }
                }
            }
        }
        let nearest = near.iter().map(|c| c.0).fold(f32::INFINITY, f32::min);
        near.iter()
            .filter(|c| c.0 <= nearest + 1.0)
            .map(|c| c.1)
            .reduce(f32::min)
    }

    /// Whether the line between two eyes clears the ground the graph knows (BOT-39): it is blocked where a sample's
    /// ground ([`Self::ground_below`]) lies above the line (a hill, a ridge); a sample with no node near it (water, a
    /// cliff face) or with a surface below the line (a road under a bridge) does not block. Walls and other
    /// upright cover are not in the graph and never block.
    #[must_use]
    pub fn clear_line(&self, from: Vec3, to: Vec3) -> bool {
        let len = from.distance(to);
        let steps = (len / SIGHT_STEP_M).floor() as usize;
        (1..steps).all(|k| {
            let t = k as f32 * SIGHT_STEP_M / len;
            let p = Vec3::new(
                from.x + (to.x - from.x) * t,
                from.y + (to.y - from.y) * t,
                from.z + (to.z - from.z) * t,
            );
            self.ground_below(p).is_none_or(|g| g <= p.z + SIGHT_MARGIN_M)
        })
    }
}

impl NavWorld for HpdWorld {
    fn capabilities(&self) -> NavCaps {
        NavCaps {
            visibility: true,
            ..NavCaps::default()
        }
    }

    fn visible(&self, from: Vec3, to: Vec3) -> Option<bool> {
        Some(self.clear_line(from, to))
    }

    fn is_traversable(&self, point: Vec3, domain: LocomotionDomain) -> bool {
        domain == LocomotionDomain::Foot && self.nearest_node(point, 3.0).is_some()
    }

    fn find_path(&self, start: Vec3, goal: Vec3, domain: LocomotionDomain, cost: &dyn CostOverlay) -> Option<NavPath> {
        if domain != LocomotionDomain::Foot {
            return None;
        }
        let mut waypoints = self.foot_points(start, goal, cost).ok()?;
        // (no swims here: BOT-38's reachable-flag filter asks whether a soldier can walk between two points)
        waypoints.insert(0, start);
        Some(NavPath { waypoints })
    }

    fn nearest(&self, point: Vec3, domain: LocomotionDomain, max_dist: f32) -> Option<Vec3> {
        if domain != LocomotionDomain::Foot {
            return None;
        }
        self.nearest_node(point, max_dist).map(|i| self.nodes[i as usize])
    }

    fn plan(&mut self, req: &NavPlanRequest, cost: &dyn CostOverlay) -> Result<NavPlan, PlanError> {
        // On foot or falling the plan walks from where the soldier is (a falling one lands first); a swimmer swims
        // to the nearest node of the main part first; a seated soldier has no plan here (no seats on this graph: the
        // host's stuck-vehicle rule gets it out).
        let (start, swimming) = match req.start {
            // A soldier whose nearest node is well above it (under a carrier's flight deck, in the sea at its hull)
            // cannot climb back: it is planned as a swimmer, to a node it can reach (BOT-39, Wake: two bots that
            // dropped off a deck's side snapped back onto the deck and treaded water there for the whole match).
            NavStart::Foot(p) | NavStart::Falling { pos: p, .. } => (
                p,
                self.nearest_node(p, START_SNAP_M)
                    .is_some_and(|n| self.nodes[n as usize].z - p.z > HEIGHT_WINDOW_M),
            ),
            NavStart::Swimming(p) => (p, true),
            NavStart::InVehicle { .. } => return Err(PlanError::Unsupported),
        };
        let g = self.nearest_node(req.goal, GOAL_SNAP_M).ok_or(PlanError::OffMesh)?;
        let goal_part = self.comp[g as usize];
        let mut legs: Vec<(LegMode, Vec<Vec3>)> = Vec::new();
        let s = if swimming {
            let (_, n) = self
                .nearest_in_part(start, goal_part, SWIMMER_SNAP_M, HEIGHT_WINDOW_M)
                .or_else(|| self.nearest_in_part(start, self.main, SWIMMER_SNAP_M, HEIGHT_WINDOW_M))
                .ok_or(PlanError::OffMesh)?;
            legs.push((LegMode::Swim, vec![start, self.nodes[n as usize]]));
            n
        } else {
            self.nearest_node(start, START_SNAP_M).ok_or(PlanError::OffMesh)?
        };
        let start_part = self.comp[s as usize];
        let foot_from = |w: &Self, a: u32, b: u32, first: Vec3| -> Result<Vec<Vec3>, PlanError> {
            let route = w.route(a, b, cost).ok_or(PlanError::NoPath)?;
            Ok(std::iter::once(first)
                .chain(route.iter().map(|&i| w.nodes[i as usize]))
                .collect())
        };
        let first = legs.last().map_or(start, |l| *l.1.last().unwrap_or(&start));
        if start_part == goal_part {
            legs.push((LegMode::Foot, foot_from(self, s, g, first)?));
        } else {
            // Leaving an isolated part (a carrier's deck, an islet) for the part the goal is on: walk to the part's
            // edge nearest the goal's part, swim across, walk on. Only out of a smaller part into a larger one: a
            // goal on an isolated part is not walked to (BOT-38's reachable-flag filter drops such objectives).
            if self.comp_size[start_part as usize] >= self.comp_size[goal_part as usize] {
                return Err(PlanError::NoPath);
            }
            let (a, b) = self.crossing(start_part, goal_part).ok_or(PlanError::NoPath)?;
            legs.push((LegMode::Foot, foot_from(self, s, a, first)?));
            legs.push((LegMode::Swim, vec![self.nodes[a as usize], self.nodes[b as usize]]));
            legs.push((LegMode::Foot, foot_from(self, b, g, self.nodes[b as usize])?));
        }
        if flat_dist(self.nodes[g as usize], req.goal) <= GOAL_TAIL_M
            && let Some(l) = legs.last_mut()
        {
            l.1.push(req.goal);
        }
        let id = PlanId(self.next_plan);
        self.next_plan = self.next_plan.wrapping_add(1).max(1);
        let mut t = 0.0f32;
        let n = legs.len();
        let legs: Vec<NavLeg> = legs
            .into_iter()
            .enumerate()
            .map(|(k, (mode, pts))| {
                let len: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
                let speed = if mode == LegMode::Swim {
                    SWIM_SPEED_MS
                } else {
                    FOOT_SPEED_MS
                };
                let t0 = t;
                t += len / speed;
                // a leg that another follows hands over with the swim transition (the executor moves straight on)
                let exit = if k + 1 < n {
                    LegTransition::Swim
                } else {
                    LegTransition::None
                };
                let enter = if k > 0 {
                    LegTransition::Swim
                } else {
                    LegTransition::None
                };
                NavLeg {
                    mode,
                    vehicle: None,
                    seat: None,
                    role: None,
                    start: pts[0],
                    end: *pts.last().unwrap_or(&pts[0]),
                    points: pts
                        .into_iter()
                        .map(|pos| LegWaypoint {
                            pos,
                            action: WaypointAction::None,
                        })
                        .collect(),
                    refined: true,
                    enter,
                    exit,
                    t_start_s: t0,
                    eta_s: t,
                    danger: 0.0,
                    end_yaw: None,
                }
            })
            .collect();
        Ok(NavPlan {
            id,
            legs,
            eta_s: t,
            cost: t,
            danger: 0.0,
            made_at: req.now,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hpd_nav::HpdNode;
    use nemesis_nav::{NavAgentProfile, NoOverlay};
    use nemesis_proto::{AgentId, EntityId, FactionId, Tick};

    /// A Frostbite-frame line of nodes along +X at height `h`, 5 m apart, joined in order; plus one node off the line.
    fn line(n: u32, h: f32) -> HpdRouteGraph {
        let mut g = HpdRouteGraph::default();
        for i in 0..n {
            g.nodes.push(HpdNode {
                id: i,
                pos_fb: [i as f32 * 5.0, h, 0.0],
                border: false,
            });
        }
        for i in 1..n {
            g.edges.push((i - 1, i));
        }
        // an island: a node with no edge
        g.nodes.push(HpdNode {
            id: 999,
            pos_fb: [2.0, h, 1.0],
            border: false,
        });
        g
    }

    fn req(start: Vec3, goal: Vec3) -> NavPlanRequest {
        NavPlanRequest {
            agent: AgentId::from_raw(1),
            entity: EntityId::from_raw(1),
            faction: FactionId(1),
            start: NavStart::Foot(start),
            goal,
            now: Tick(7),
            profile: NavAgentProfile::default(),
            vehicles: None,
        }
    }

    #[test]
    fn a_bot_off_the_graph_snaps_on_and_walks_the_nodes_to_a_goal_off_the_graph() {
        let mut w = HpdWorld::from_graph(&line(41, 100.0));
        // 12 m to the side of the line at its start, goal 7 m off its far end (Nemesis frame: y = -z_fb, z = height)
        let start = Vec3::new(1.0, 12.0, 100.0);
        let goal = Vec3::new(200.0, -7.0, 101.0);
        let plan = w.plan(&req(start, goal), &NoOverlay).expect("a plan");
        assert_eq!(plan.legs.len(), 1);
        let leg = &plan.legs[0];
        assert_eq!(leg.mode, LegMode::Foot);
        // the soldier's own position first (the executor heads for point 1), then the nodes from the snapped one
        assert_eq!(leg.points.first().map(|p| p.pos), Some(start));
        assert_eq!(leg.points.get(1).map(|p| p.pos), Some(Vec3::new(0.0, 0.0, 100.0)));
        assert_eq!(
            leg.points.last().map(|p| p.pos),
            Some(goal),
            "the goal ends the leg when near its node"
        );
        assert_eq!(leg.points.len(), 43);
        assert_eq!((leg.enter, leg.exit), (LegTransition::None, LegTransition::None));
        assert!(plan.eta_s > 200.0 / FOOT_SPEED_MS - 1.0);
        assert_eq!(plan.made_at, Tick(7));
        // the island node never snaps: it has no edge
        assert_eq!(w.nearest_node(Vec3::new(2.0, -1.0, 100.0), 1.5), None);
    }

    #[test]
    fn too_far_from_the_graph_is_off_mesh_and_unjoined_parts_have_no_path() {
        let mut g = line(5, 0.0);
        // a second, unjoined segment 100 m away
        let base = g.nodes.len() as u32;
        for i in 0..3u32 {
            g.nodes.push(HpdNode {
                id: 500 + i,
                pos_fb: [100.0 + i as f32 * 5.0, 0.0, 0.0],
                border: false,
            });
        }
        g.edges.push((base, base + 1));
        g.edges.push((base + 1, base + 2));
        let mut w = HpdWorld::from_graph(&g);
        let r = w.plan(&req(Vec3::new(0.0, 0.0, 0.0), Vec3::new(105.0, 0.0, 0.0)), &NoOverlay);
        assert_eq!(r.err(), Some(PlanError::NoPath));
        let r = w.plan(&req(Vec3::new(0.0, 300.0, 0.0), Vec3::new(10.0, 0.0, 0.0)), &NoOverlay);
        assert_eq!(r.err(), Some(PlanError::OffMesh));
        // a seated soldier: not this world's to plan
        let mut q = req(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0));
        q.start = NavStart::InVehicle {
            vehicle: EntityId::from_raw(9),
            seat: 0,
            pos: Vec3::ZERO,
        };
        assert_eq!(w.plan(&q, &NoOverlay).err(), Some(PlanError::Unsupported));
    }

    /// Wake (BOT-39): each side spawns on a carrier deck whose graph part lies 170 - 180 m off the island's. A bot on
    /// the deck walks to the deck's edge nearest the island, swims across and walks on; nobody plans onto a deck.
    #[test]
    fn a_bot_on_an_isolated_deck_walks_to_its_edge_swims_and_walks_on() {
        let mut g = line(30, 0.0); // the island: x 0..145, height 0 (29 nodes + an unjoined one)
        let base = g.nodes.len() as u32;
        for i in 0..4u32 {
            // the deck: x -205..-190, 16 m up
            g.nodes.push(HpdNode {
                id: 700 + i,
                pos_fb: [-205.0 + i as f32 * 5.0, 16.0, 0.0],
                border: false,
            });
        }
        for i in 1..4u32 {
            g.edges.push((base + i - 1, base + i));
        }
        let mut w = HpdWorld::from_graph(&g);
        assert_eq!(w.part_sizes()[..2], [30, 4]);
        let start = Vec3::new(-204.0, 1.0, 16.0);
        let goal = Vec3::new(100.0, 0.0, 0.0);
        let plan = w.plan(&req(start, goal), &NoOverlay).expect("a plan");
        let modes: Vec<LegMode> = plan.legs.iter().map(|l| l.mode).collect();
        assert_eq!(modes, [LegMode::Foot, LegMode::Swim, LegMode::Foot]);
        let swim = &plan.legs[1];
        assert_eq!(
            swim.start,
            Vec3::new(-190.0, 0.0, 16.0),
            "the deck node nearest the island"
        );
        assert_eq!(swim.end, Vec3::new(0.0, 0.0, 0.0), "the island node nearest the deck");
        assert_eq!(plan.legs[0].exit, LegTransition::Swim);
        assert_eq!(plan.legs[2].exit, LegTransition::None);
        assert!(plan.eta_s > 190.0 / SWIM_SPEED_MS);
        // from the island to the deck: no plan (and no foot path either way)
        assert_eq!(w.plan(&req(goal, start), &NoOverlay).err(), Some(PlanError::NoPath));
        assert!(w.find_path(start, goal, LocomotionDomain::Foot, &NoOverlay).is_none());
        // a soldier in the sea at the deck's side (its nearest node 15 m up) swims to the island, not to the deck
        let below = Vec3::new(-195.0, 0.0, 1.0);
        let plan = w.plan(&req(below, goal), &NoOverlay).expect("a plan from the sea");
        assert_eq!(
            plan.legs.iter().map(|l| l.mode).collect::<Vec<_>>(),
            [LegMode::Swim, LegMode::Foot]
        );
        assert_eq!(plan.legs[0].end, Vec3::new(0.0, 0.0, 0.0));
        // a swimmer in between swims to the island's nearest node first
        let mut q = req(Vec3::new(-60.0, 0.0, -1.0), goal);
        q.start = NavStart::Swimming(Vec3::new(-60.0, 0.0, -1.0));
        let plan = w.plan(&q, &NoOverlay).expect("a swimmer's plan");
        assert_eq!(
            plan.legs.iter().map(|l| l.mode).collect::<Vec<_>>(),
            [LegMode::Swim, LegMode::Foot]
        );
    }

    /// A ridge between two soldiers hides them from each other; a road under a bridge and open water do not.
    #[test]
    fn the_graphs_ground_blocks_sight_over_a_ridge_only() {
        let mut g = HpdRouteGraph::default();
        let mut add = |p: [f32; 3]| {
            g.nodes.push(HpdNode {
                id: g.nodes.len() as u32,
                pos_fb: p,
                border: false,
            });
        };
        // flat ground x 0..100 at height 0, except a ridge at x 48..52 rising to 10 m
        for i in 0..=50 {
            let x = i as f32 * 2.0;
            add([x, if (48.0..=52.0).contains(&x) { 10.0 } else { 0.0 }, 0.0]);
        }
        // a bridge deck 8 m up over x 20..24, above the road nodes there
        for x in [20.0, 22.0, 24.0] {
            add([x, 8.0, 0.0]);
        }
        let w = HpdWorld::from_graph(&g);
        let eye = |x: f32| Vec3::new(x, 0.0, 1.7);
        assert!(!w.clear_line(eye(30.0), eye(70.0)), "over the ridge");
        assert_eq!(w.visible(eye(30.0), eye(70.0)), Some(false));
        assert!(
            w.clear_line(eye(10.0), eye(40.0)),
            "under the bridge: the road is below the line"
        );
        assert!(w.clear_line(eye(120.0), eye(200.0)), "no ground known: open");
        // over the ridge from high up
        assert!(w.clear_line(Vec3::new(30.0, 0.0, 30.0), Vec3::new(70.0, 0.0, 30.0)));
        assert!(w.capabilities().visibility);
    }

    #[test]
    fn a_node_at_the_soldiers_height_wins_over_a_nearer_one_far_below() {
        // a bridge node 1 m away horizontally but 20 m below, and a node 4 m away at the soldier's height
        let mut g = HpdRouteGraph::default();
        for (i, p) in [[1.0, 0.0, 0.0], [6.0, 0.0, 0.0], [4.0, 20.0, 0.0], [9.0, 20.0, 0.0]]
            .into_iter()
            .enumerate()
        {
            g.nodes.push(HpdNode {
                id: i as u32,
                pos_fb: p,
                border: false,
            });
        }
        g.edges.push((0, 1));
        g.edges.push((2, 3));
        let w = HpdWorld::from_graph(&g);
        assert_eq!(w.nearest_node(Vec3::new(0.0, 0.0, 20.5), 10.0), Some(2));
        assert_eq!(w.nearest_node(Vec3::new(0.0, 0.0, 0.5), 10.0), Some(0));
    }

    /// The cost overlay steers the route: of two equal ways round a square, the one without the extra cost.
    #[test]
    fn the_cost_overlay_prices_the_edges() {
        struct Hot;
        impl CostOverlay for Hot {
            fn cost_per_mille(&self, _m: LegMode, p: Vec3) -> u32 {
                if p.y < -1.0 { 5000 } else { 0 }
            }
        }
        let mut g = HpdRouteGraph::default();
        // square: 0 (0,0) - 1 (10, z 0) - 2 (10, z 10) ; 0 - 3 (0, z 10) - 2 ; Nemesis y = -z_fb
        for (i, p) in [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.0, 10.0], [0.0, 0.0, 10.0]]
            .into_iter()
            .enumerate()
        {
            g.nodes.push(HpdNode {
                id: i as u32,
                pos_fb: p,
                border: false,
            });
        }
        g.edges.extend([(0, 1), (1, 2), (0, 3), (3, 2)]);
        let w = HpdWorld::from_graph(&g);
        // node 3 (z_fb 10, Nemesis y -10) and edges near it are hot: the route goes through node 1
        assert_eq!(w.route(0, 2, &Hot), Some(vec![0, 1, 2]));
    }

    /// A real level's infantry graph for the three diagnoses below: `OPFOR_HPD_INFANTRY=<pathdata.hpd>`, else the
    /// install's MP_005 (BFBC2's own path data), else the stock game's SP_005. None after a skip.
    fn real_level_graph() -> Option<crate::hpd_nav::HpdRouteGraph> {
        let defaults = [
            opfor_vfs::game_tier::in_root(&["modules/bfbc2/ai/levels/mp_005/infantry/pathdata.hpd"]),
            opfor_vfs::game_tier::in_stock(&["Output/win32/ai/levels/sp_005/infantry/pathdata.hpd"]),
        ]
        .concat();
        let path = opfor_vfs::game_tier::input("OPFOR_HPD_INFANTRY", &defaults)?;
        let bytes = std::fs::read(&path).expect("read hpd");
        Some(crate::hpd_nav::decode_hpd_route_graph(&bytes).expect("decode"))
    }

    /// The pairs to plan (Frostbite frame): `OPFOR_HPD_PAIRS=x,y,z>x,y,z;...`, else built-in pairs on the graph's
    /// largest connected part, which every planner must cross: its first node to its middle and last nodes, its
    /// quarter to its three-quarter node, and its westmost node to its eastmost (one end of the level to the other).
    fn real_level_pairs(g: &crate::hpd_nav::HpdRouteGraph, w: &HpdWorld) -> Vec<(String, Vec3, Vec3)> {
        let p3 = |s: &str| {
            let v: Vec<f32> = s.split(',').map(|x| x.trim().parse().expect("number")).collect();
            fb_to_nemesis([v[0], v[1], v[2]])
        };
        if let Ok(pairs) = std::env::var("OPFOR_HPD_PAIRS")
            && !pairs.trim().is_empty()
        {
            return pairs
                .split(';')
                .filter(|p| !p.trim().is_empty())
                .map(|pair| {
                    let (a, b) = pair.split_once('>').expect("a>b");
                    (pair.to_owned(), p3(a), p3(b))
                })
                .collect();
        }
        let main = (0..w.comp_size.len())
            .max_by_key(|&c| w.comp_size[c])
            .expect("a graph with nodes") as u32;
        let part: Vec<usize> = (0..w.len()).filter(|&i| w.comp[i] == main).collect();
        let n = part.len();
        assert!(n >= 2, "the largest part has {n} node(s)");
        let x = |i: &usize| g.nodes[*i].pos_fb[0];
        let west = *part.iter().min_by(|a, b| x(a).total_cmp(&x(b))).expect("nodes");
        let east = *part.iter().max_by(|a, b| x(a).total_cmp(&x(b))).expect("nodes");
        [
            (part[0], part[n / 2]),
            (part[0], part[n - 1]),
            (part[n / 4], part[3 * n / 4]),
            (west, east),
        ]
        .into_iter()
        .map(|(a, b)| {
            let (pa, pb) = (g.nodes[a].pos_fb, g.nodes[b].pos_fb);
            let f = |p: [f32; 3]| format!("{:.1},{:.1},{:.1}", p[0], p[1], p[2]);
            (format!("{}>{}", f(pa), f(pb)), fb_to_nemesis(pa), fb_to_nemesis(pb))
        })
        .collect()
    }

    /// The real level graphs (BOT-39 live diagnosis): a level's infantry `pathdata.hpd` and pairs to plan
    /// ([`real_level_graph`], [`real_level_pairs`]); every pair must plan.
    #[test]
    #[ignore = "game: OPFOR_HPD_INFANTRY=<a level's pathdata.hpd> (default: the install's MP_005) + OPFOR_HPD_PAIRS (default: built in)"]
    fn real_level_spawn_to_flag_plans() {
        let Some(g) = real_level_graph() else {
            return;
        };
        let mut w = HpdWorld::from_graph(&g);
        let pairs = real_level_pairs(&g, &w);
        let mut failed = 0;
        for (pair, a, b) in &pairs {
            let r = w.plan(&req(*a, *b), &NoOverlay);
            match &r {
                Ok(p) => eprintln!("{pair}: {} points, eta {:.0} s", p.legs[0].points.len(), p.eta_s),
                Err(e) => {
                    failed += 1;
                    eprintln!("{pair}: {e:?}");
                }
            }
        }
        assert_eq!(failed, 0);
    }

    /// Diagnosis: graph holes along sight lines ([`real_level_graph`], [`real_level_pairs`]).
    #[test]
    #[ignore = "game: OPFOR_HPD_INFANTRY=<a level's pathdata.hpd> (default: the install's MP_005) + OPFOR_HPD_PAIRS (default: built in)"]
    fn real_level_sight_holes() {
        let Some(g) = real_level_graph() else {
            return;
        };
        let w = HpdWorld::from_graph(&g);
        for (pair, a, b) in real_level_pairs(&g, &w) {
            let n = (flat_dist(a, b) / 0.5).ceil().max(1.0) as usize;
            let mut row = String::new();
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let q = Vec3::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t);
                let (cx, cy) = cell_of(q);
                let mut best = f32::INFINITY;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for &i in w.index.get(&(cx + dx, cy + dy)).map_or(&[][..], Vec::as_slice) {
                            best = best.min(flat_dist(w.nodes[i as usize], q));
                        }
                    }
                }
                row.push(if best <= 1.0 {
                    '.'
                } else if best <= 2.0 {
                    ':'
                } else {
                    '#'
                });
            }
            eprintln!("{pair}: {row}");
        }
    }

    /// Diagnosis: the graph's connected parts ([`real_level_graph`]).
    #[test]
    #[ignore = "game: OPFOR_HPD_INFANTRY=<a level's pathdata.hpd> (default: the install's MP_005)"]
    fn real_level_components() {
        let Some(g) = real_level_graph() else {
            return;
        };
        let w = HpdWorld::from_graph(&g);
        let mut comp = vec![u32::MAX; w.len()];
        let mut sizes = Vec::new();
        for s in 0..w.len() {
            if comp[s] != u32::MAX {
                continue;
            }
            let c = sizes.len() as u32;
            let mut stack = vec![s as u32];
            comp[s] = c;
            let mut n = 0usize;
            while let Some(x) = stack.pop() {
                n += 1;
                for &(y, _) in &w.adj[x as usize] {
                    if comp[y as usize] == u32::MAX {
                        comp[y as usize] = c;
                        stack.push(y);
                    }
                }
            }
            sizes.push(n);
        }
        let mut sorted = sizes.clone();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        let border = g.nodes.iter().filter(|n| n.border).count();
        eprintln!(
            "nodes {} edges {} sectors {} border nodes {} components {} largest {:?}",
            w.len(),
            g.edges.len(),
            g.sectors.len(),
            border,
            sizes.len(),
            &sorted[..sorted.len().min(12)]
        );
        let main = (0..sizes.len()).max_by_key(|&c| sizes[c]).unwrap_or(0) as u32;
        let mut order: Vec<usize> = (0..sizes.len())
            .filter(|&c| sizes[c] >= 50 && c as u32 != main)
            .collect();
        order.sort_unstable_by(|a, b| sizes[*b].cmp(&sizes[*a]));
        for c in order.into_iter().take(10) {
            let mut best = (f32::MAX, 0.0f32, Vec3::ZERO, Vec3::ZERO);
            let mut lo = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
            let mut hi = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
            for i in (0..w.len()).filter(|&i| comp[i] == c as u32) {
                let p = w.nodes[i];
                lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
                for j in (0..w.len()).step_by(7) {
                    if comp[j] == main {
                        let q = w.nodes[j];
                        let d = flat_dist(p, q);
                        if d < best.0 {
                            best = (d, (q.z - p.z).abs(), p, q);
                        }
                    }
                }
            }
            eprintln!(
                "  part {} nodes, box fb x {:.0}..{:.0} z {:.0}..{:.0} h {:.0}..{:.0}; nearest main node {:.1} m (dz {:.1}) from fb {:?} to {:?}",
                sizes[c],
                lo.x,
                hi.x,
                -hi.y,
                -lo.y,
                lo.z,
                hi.z,
                best.0,
                best.1,
                [best.2.x, best.2.z, -best.2.y],
                [best.3.x, best.3.z, -best.3.y]
            );
        }
    }
}
