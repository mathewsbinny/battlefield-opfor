# NavKit's gaps to DICE's generator, in priority order

What NavKit's path data still does differently from DICE's Kynapse generator, ordered by what the runtime does with
each difference, and the round that closes or closed each one. The rules (KYG-*, KYN-*, KYRT-*) stay in
`<suite>/spec/transforms/kynapse_generation.md`, each with NavKit's gap; the goal is
[../goals/navkit-parity.md](../goals/navkit-parity.md); the NavKit narratives are in
[../research/navigation/README.md](../research/navigation/README.md).

**Status:** written (KB2, 2026-11-28). The list as the chapter kept it on 2026-11-28: items marked done there are
**completed** (rounds NKG1, NKG2, NKS-deep); the rest **queued** (NKS-deep, NKM in the suite's ROADMAP).

> Origin: the suite's `spec/transforms/kynapse_generation.md` section "The NavKit gap list, in priority order", last changed in commit 55998665 (2026-11-28), taken from suite main f7d5afd6. Moved into the knowledge base in round KB2 (2026-11-28); the chapter keeps the heading and a pointer here, and its mentions of "the gap list (item n)" now mean this page. The text is unchanged; rule IDs are the suite spec's.

## The list

Ordered by what the runtime does with each difference (path existence first, then which node a point gets, then
movement detail, then bytes):

1. **Detailed sectors** (KYG-DET-1): 710 against 502, 2.8x DICE's detailed areas. A wrong pitch changes ground, areas
   and nodes at once; DICE's bots stand in its detailed zones. **NKG2's target**: DICE's own detailed sectors on DICE
   levels (502). For new maps DICE's choice is not recoverable from level data (designer zones, KYG-DET-1); the best
   stand-in is `NeedsDetailedPathfinding` within 10 m (precise: 300 of 304 picks detailed) together with 28 or more
   placed objects with collision in the sector (91.8 % of DICE's sectors classified right), offered as the default
   and overridable per sector. **Round NKG2**: written (`DICE_DETAILED`) and measured, but off: 40 of DICE's 502 were
   never sampled at pitch 0.2, and with the other 462 eight means got worse (KYG-DET-1). Open: a pitch-0.2 sampling
   run over DICE's list (in game) and a coarse build as good as the detailed one in the 293 sectors only NavKit makes
   detailed; the new-map stand-in is not changed (the level's flag and stacked-floor choice stays). **Round NKS-deep
   E**: measured again with all 502 sampled at 0.2 m by part C's offline sampler (the control: NavKit's own choice
   from the same offline run): placement on, ground 98.14 -> 98.38, areas_same 5.16 -> 5.40, nodes_near 56.90 ->
   57.05, connectivity 98.33 -> 98.36, ai_pairwise 93.84 -> 94.38, D / F recall 23.89 / 33.46 -> 28.40 / 39.96,
   over_connection 15.70 -> 15.56, detailed areas 9,913 -> 8,261 (DICE 3,099), but portals 6.43 -> 6.16, outline
   97.96 -> 97.57, costs and nodes_paired 23.48 -> 23.30 lower; placement off the node measures fall too (nodes_near
   47.77 -> 46.38). The offline 0.2 m samples are themselves worse than the in-game ones for NavKit's own choice
   (connectivity 99.06 -> 98.33, ai_pairwise 95.57 -> 93.84), so `DICE_DETAILED` stays off: a ruling for the user
   (`rust/BENCHMARKS.md` "NKS-deep E").
2. **Node placement** (KYG-NODE-1, KYG-NODE-2): every NavKit node on a cell centre against DICE's 4 %; a sparse border
   row against DICE's band; corner sharing 288 against 9,426. The go-to's resolver takes the first node in lookup-list
   order within 15 m that passes a straight-line test (KYRT-NODE-1, KYRT-NODE-2), so placement decides routes
   (`nodes_near` 47.6 %). **NKG2's target**: DICE's border band, as wide as `SectorOverlap` = DistEdgeMax (KYRT-CFG-1),
   and interior nodes placed to DICE's coverage (KYG-NODE-5): every sample point of the ground sees a node within
   DistEdgeMax / 2 (DICE: 96.5 % coarse, 98.3 % detailed within 7.5 m; 95.2 % vehicle within 25 m), with no node on the
   cell-centre grid by construction. The exact positions are still open (KYG-NODE-1 lists what they are not, now the
   collision too; KYG-NODE-4's step pairs are their only decoded trace), so NKG2 measures the coverage, `nodes_near`
   and `ai_pairwise`, not `nodes_same`. **Round NKG2**: the band done (KYG-NODE-2: the owner rule's relocation; border
   ids 125,145 against DICE's 103,085, in three or four sectors 6,239 against 8,352). Interior placement not: nodes moved off
   the grid toward their share's centroid and coarse coverage nodes every 7.5 m were both measured worse (KYG-NODE-1;
   coverage nodes raised `nodes_near` 47.63 -> 50.14 % but `over_connection` rose on 4 levels and ONS_MP_004's
   `connectivity` fell 0.44): the exact placement stays a named exception. **Round NKS-deep B**: the placement decoded (KYG-NODE-7,
   KYG-NODE-8) and built behind `Switches::placement`, on by the user's ruling (2026-11-23; the measures in KYG-NODE-1).
   **Round NKS-deep E**: the seeds decoded (KYG-SEED-2: the sector's spawns and perimeter autoseeds, unlocked; no
   border nodes) and built behind `Switches::dice_seeds` (off). On the 6 levels measured before the build of sp_005
   passed 50 minutes, `nodes_near` 57.19 -> 58.39, `nodes_paired` 26.14 -> 27.70, `edges_paired` 5.78 -> 6.14, but
   `connectivity` lower on 5 of 6 (mean 98.74 -> 98.60), `over_connection` 24.27 -> 24.60; the screen variants
   (perimeter on terrain only, without the order positions, border nodes held back until the sector's own seeds
   propagated, seeds locked) each made another measure worse (locked seeds: 4-7 x the nodes). NavKit's sectors have
   no margins and no linking stage, so its border nodes stand in for both; the switch stays off.
3. **Edges** (KYG-EDGE-1, KYG-EDGE-3, KYG-EDGE-4): the duplicates are gone (NKG1). 111,968 edges sit on non-owner
   border copies (DICE 8,039); the runtime uses them (KYRT-PATH-3), and with NavKit's single border row they are its
   only edges into the lower sector, so they move onto owner copies with the band (NKG2, KYG-NODE-2: round NKG1
   measured 100 -> 6.5 % strongly connected without them). DICE's one-way edges are its border convention: the graph
   is symmetric by id (KYG-EDGE-4), as NavKit's is. **NKG2's target**: KYG-EDGE-3's pair rule, a greedy 1.2-spanner over
   mutually reachable pairs within DistEdgeMax (which reproduces DICE's missing pairs at 63-81 % and keeps all but
   0.2 % of its edges); `edges_same` and `over_connection` measure it. **Round NKG2**: done, both: the spanner on every
   sector (KYG-EDGE-3) and edges on owner copies only (KYG-EDGE-4: 0 edges out of non-owner copies, DICE 7,355).
4. **Area division** (KYG-AREA-2): no midline cut and 5-10x the off-grid portals (`portals` 6.5 %, `areas_same`
   5.2 %). The cut's trigger is still open (size, tile, hole, crossing count and what lies between the crossings
   excluded); NKG2 can take the off-grid portals (KYG-AREA-1's step boundaries DICE does not link) first. **Round
   NKG2**: not changed (KYG-AREA-2: the trigger is undecoded, and the off-grid portals carry routes until NavKit's
   area and link rules agree); both wait for the raw-sample fit. **Round NKS-deep E**: the trigger's size decoded
   (KYG-AREA-5) and the cut built behind `Switches::midline_cut` (off): NavKit's records are far larger than DICE's
   (detailed areas up to 48 KB against DICE's 14.7 KB), so the test fires on hundreds of areas a level: areas
   14,267 -> 27,400 (DICE 10,960), `areas_same` unchanged, `ai_coverage` 99.16 -> 97.27, `ai_pairwise` 95.57 ->
   92.99. The cut waits for NavKit's own records to be DICE-sized (its outlines and portals).
5. **The rectangle** (KYG-RECT-1): a borrowed bound on DICE levels, none on new maps. **NKG2's target**: the rule,
   verified on the 13 campaign levels: the box of the soldier and vehicle spawns grown by 25 m, sample points kept up
   to about 24.5 m beyond the outermost spawn (infantry; about 22.2 m on vehicle files), the same on new maps. It
   replaces `navbuild.CLIP_TO_REFERENCE` on campaign levels; the Onslaught levels keep DICE's extent (their files are
   not bounded by the prepared partitions' spawns). **Round NKG2**: the rule bounds every build without DICE path data
   (new maps, the editor's stages); on DICE's campaign levels it was measured in place of DICE's extent and kept off
   (KYG-RECT-1: the 7 sides where DICE's ground ends before the rectangle). **Round NKS-deep D**: the 7 sides are
   the player's alternate spawns, which DICE's box leaves out (all 52 campaign sides at the corrected box); the
   rectangle on the campaign levels (`RECT_ON_DICE_LEVELS`) measured and left off for the user's ruling (KYG-RECT-1).
6. **D / F** (KYG-DF-1, KYG-DF-2): coarse recall 19 % / 33 %, nothing for vehicles or detailed areas. **NKG3's
   target** stays the coarse rule's recall. The vehicle rule cannot be fitted from the files on disk (no vehicle-shaped
   sample run exists, KYG-DF-2): NKG3 needs one in-game `[dev] navsample` run at the vehicle settings (pitch 1.0 m, a
   cylinder of radius 2.5 m, height 4 m) on sp_04 or sp_02 first, so it is a playtest item while in-game runs are
   paused. **Round NKG3**: the coarse rule decoded (KYG-DF-1: D sides between terrain cells follow the terrain's slope
   across the side, above 0.77; F cells the centres' steps), implemented behind `Switches::df_slope` and measured: D
   precision / recall 50.5 / 18.8 -> 56.7 / 23.9 %, F and every other measure unchanged, but sp_02's D recall -0.33,
   on by the user's ruling (2026-11-22), sp_02's dip a named exception. The detailed rule (no single measure separates DICE's breaks) and the vehicle rule
   (no vehicle-shaped sample run) stay open.
7. **C portal directions** (KYG-SEC-2, KYN-C-1): DICE's "diagonal" and "up" values are not geometric and are read in
   no test traced; not imitated. Diagonal-neighbour links: done (NKG1, KYG-LINK-1). DICE's C records are also cut
   differently (17 % cross a square line; its 45-degree corner cuts), which follows its tracing (NKG2).
8. **Table bounds** (KYN-SEC-2): done (NKG1): the node box in 2,489 of 2,494 sectors; the 5 others (no node, or a box
   an earlier sector has) keep the build's bounds.
9. **Lookup-list ties** (KYG-NODE-3): a stable sort; DICE's order is unknown. The runtime's resolver reads the lists
   in order (KYRT-NODE-2), so ties can change which node a point gets, but only between nodes with the same
   coordinate; with NavKit's own positions this matters only once placement matches DICE's. **Round NKG2**: a named
   exception (KYG-NODE-3: no rule on the stored values gives DICE's order).

## Causes found on 2026-11-28 (round NAV-GAPS0, research only)
- **Straight gaps in the Vietnam 006 maps (NAV-ROWGAP): found.** Two trench pieces in `nam_mp_006*` hold positive
  denormal floats in their rotation slots (really 0). The DBX XML printer writes a four-byte number whose top byte is
  0 as its integer bits (kept on purpose, round trips need it), and NavKit's object reader parses that text, so the
  trench's collision becomes a slab millions of metres wide and the sampler finds no ground across the map at z 14.4
  (276 m on `nam_mp_006cq`). About 20 more misprinted placements sit on seven levels. Fix: read placement transforms
  from the binary values (both the Python reader and its Rust port); a whole-number fallback for XML-only input.
  Issue C11.
- **Lost routes in the measurement (NAV-JOINGAP): two parts.** The measurement's join (nearest node within 4 m of
  height) is not the runtime's resolver (nodes within 15 m, first one that passes the straight-line test, KYRT-NODE-1
  / KYRT-NODE-2), and it accounts for every route NAV-MP1 listed as lost; DICE's own file shows the same splits on the
  same spots, so the game most likely resolves those spawns to main nodes. Separately, NavKit makes about five times
  DICE's small same-height islands (366 against 71 on 15 levels) because the 0.2 m detailed pass is seeded with every
  kept 0.8 m surface, so ground the coarse flood reached across thin fences is kept as sealed pockets. Decisions the
  round left to the user: change the measurement's join to the runtime's rule (raises the gate's baseline, for
  example `mp_005gr` 707 to 832 against DICE's 768), and read transforms from the binary values.

## Sources
- `<suite>/spec/transforms/kynapse_generation.md` at f7d5afd6.
- Round results of 2026-11-28: NAV-GAPS0 (`findings.json`).
- `<suite>/rust/BENCHMARKS.md` sections "NKG1", "NKG2", "NKS-deep A" to "NKS-deep E".
