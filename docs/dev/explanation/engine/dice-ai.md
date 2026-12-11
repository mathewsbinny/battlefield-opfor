# AI and NavKit: bots, orders and path data

**Status:** **written** (KB1, 2026-11-28). Almost all of the engine side is **static only** (rounds AIS, AIS-rest,
SPG2-rest2 / rest3, NKS and NKS-deep, read from `BFBC2Game.exe` build 795745); the Onslaught and campaign facts were
seen in game in project-opfor-bfbc2 before the pause (2026-10-20 to 2026-10-26). Addresses checked against DC0's
database on 2026-11-28.

The goals are [../goals/bots.md](../../../goals/bots.md) (bots, then vehicle AI) and
[../goals/navkit-parity.md](../../../goals/navkit-parity.md) (path data equal to DICE's).

## 1. Current truth: DICE's AI in the PC client
- **The whole campaign AI is in the client.** The server's level load (0x574FB0) tests the level's `HasAI` byte
  (level data +0x3AE) at 0x575046 and only when it is set, and `Server.IsAiEnabled` is true, runs the AI's init
  (0x5B33C0), its set-active (0x5958F0) and the path-data world (0x5AF5F0) (AI-START-1). Every stock multiplayer level
  has `HasAI` false, so it skips all three (AI-NEED-1).
- **One Kynapse world per pathfinding type** the level lists (infantry, vehicle; AI-START-3), configured from the
  level's own assets: `SectorOffsetX / Z` from `Precomputed/<type>/SectorOffsets`, `SectorSize` from the type's
  `SubgraphBoxSize` (100), `SectorOverlap` from `DistEdgeMax` (15 m infantry, 50 m vehicle) (KYRT-CFG-1).
- **No usable generator.** Kynapse's path-data generator is compiled in (its driver 0xF299A0 has no caller) and its map
  builder asks for a developer licence the game lacks (AI-KY-2). Path data for a level without DICE's comes from
  existing data or from NavKit (section 4).
- **The AI frame.** The bot scheduler (0xE6DCE0) runs sensing, decisions and behaviours time-sliced per bot, each
  under its own budget; urgencies choose a goal (BOT-RT-4, BOT-RT-8). Every player has an AI proxy; a human's is a
  Kynapse obstacle (BOT-RT-5).
- **The control boundary.** A bot is a server player with the AI flag. Its AI input object (built at 0x5A7F00) owns an
  `EntryInputState` and pushes it each frame (0x6234B0) exactly as a remote human's client input is applied; aim is
  set directly on the soldier (BOT-CTL-1 to BOT-CTL-3). Stance, weapon slot, sprint and seats are set directly too
  (BOT-CTL-8).
- **What DICE's AI never does** (BOT-CMB-4, BOT-VEH-3, BOT-SQD-3, BOT-GS-1): read game-mode state (capture points,
  M-COMs, tickets), board a vehicle (bots are seated at spawn by their spawner and driven by patrol orders), revive,
  heal, resupply or repair, use class gadgets, or share objectives out. No order class is a game-mode objective
  (AIO-MODE-1).
- **Mode state, statically settled** (SPG2-rest2 / rest3): bots in a capture area count like humans (BOT-GS-5); a
  bot's death costs a ticket or a Rush life, its revive gives it back (BOT-GS-6 to BOT-GS-8). In-game confirmation
  waits for the play test.
- **Difficulty.** A multiplayer session's AI difficulty is a field of the session (+0xC8, set by its constructor
  0x561C10), Normal by default; the multiplayer start carries none, so offline matches run at Normal unless a campaign
  level ran earlier in the same session (BOT-DIF-4).
- **Scoring.** Offline nobody scores: the scoring flag is set by the join handler (0x865D70) only with 4 or more
  clients. With OPFOR's offline-scoring patch (MOD-PATCH-1) a human's kill of a bot scores; bots never earn score and
  their deaths are not counted (BOT-SCO-1 to BOT-SCO-3). The career save still writes 0 (PERS-SCORE-1, see
  [persistence.md](persistence.md)).
- **Crashes the AI is known to give** (AI-CRASH-1 to AI-CRASH-4): the AI's sphere query walks the static cull tree
  (0x56C4E0); the AI start can wait for a resource that never loads; an AI level needs the server's static-group
  physics; unsorted path data crashes the game on exit (fault 0x401090). The host's guards are in
  [host-patching/](../../../engine/host-patching/README.md).

## 2. The level data: orders and what a bot level needs
- **Fifteen order classes** (`AreaOrderEntityData`, `PatrolOrderEntityData`, `SearchAndDestroyOrderEntityData`,
  follow, aim, change-readiness and others; AIO-CLS-1). An order names its spawners and squads (AIO-ASN-1), runs when
  its `IssueOrder` event fires from the level's event graph (AIO-EVT-1, AIO-EVT-2) and weighs the squad behaviours
  through one `OrderReadiness` per order type (AIO-RDY-1, AIO-RDY-2).
- **What a working AI level has** (AI-NEED-2, every level where bots were seen to fight):
  1. `LevelData.HasAI = true`;
  2. `PathfindingTypes` naming the infantry and vehicle settings (empty on every stock multiplayer level);
  3. path data for each type with its `SectorOffsets` (without them Kynapse assumes (0, 0) and route requests outside
     sector (0, 0) fail);
  4. enabled AI spawners (`SSAiPlayer`) with a **real AI template** and a kit: the `DefaultSoldier` placeholder
     (combat field of view 0) makes bots aim and never fire; DICE's campaign grunt template
     (`SpawnTemplate_Enemy_Grunt` with `Enemy_Grunt_Sense` and `Enemy_Grunt_Bhv` from `sp_common`) fires. A
     multiplayer level loads `mp_common`, not `sp_common`, so the template is packed into the level's own bundles
     (AI-NEED-3);
  5. orders at the objectives (area orders at Conquest flags and Rush M-COMs) naming those spawners.
- **Reach.** A bot reaches only what the route graph connects to the main network; a spawn or objective on another
  island is out of reach (AI-NAV-1; the export's XVAL-PLACE-5 checks it).

## 3. Kynapse path data (`pathdata.hpd`)
One file per level and pathfinding type, in 100 m sectors. Each sector holds a **route graph** (nodes and edges the
search runs on) and a **runtime mesh** (walkable areas inside tiles, with outlines E, portals B and C, step lines D,
step cells F and neighbour links) used to resolve points, test straight moves and cross sector borders. Every byte is
explained (KYM-REC-1). The format is `<suite>/spec/formats/hpd.md` (HPD-*, KYM-*), its meaning
`<suite>/spec/formats/kynapse.md` (KYN-*), and what the runtime reads, resolves, searches and ignores
`<suite>/spec/engine/kynapse_runtime.md` (KYRT-*, 18 rules). A go-to is computed at once; "true" means the request was
taken, not that a route exists (AI-KY-3). Path data describes the intact level; destruction is handled by dynamic
edges and a local obstacle layer (HPD-RT-2, KYRT-DYN-1, KYRT-DYN-2).

**BFBC1's path data** is Kynogon HPD v1. xenolith's `upgrade-hpd` (`engines/frostbite/src/bfbc1/hpd.rs`) converts it
to the v2 layout BFBC2 reads (nodes kept, edges compacted from 20 to 12 bytes), and battlefield-opfor's
`opfor-cli bfbc1-navmeshes` runs it on the user's BFBC1 disc image. Whether BFBC2 loads the converted files in game is
**to confirm** (contradiction K4: older porting-spec text says v1 must be regenerated).

## 4. NavKit: path data without Kynapse's generator
NavKit (the suite's `rust/bc2-navbuild`, `bfbc2 navkit ...`; the Python driver `bfbc2-auto-navkit/navkit.py` until
PX1 retires it) builds a level's `pathdata.hpd` from collision samples (in game via `[dev] navsample`, or offline from
the level's Havok collision and height field: NKS-deep C) and the level's objects; applies a side file's edits;
installs through the suite's install ledger and restores DICE's original (XNAV-*, `<suite>/spec/transforms/navkit.md`).
The build is deterministic, reads back exactly and may only get closer to DICE's (XNAV-BLD-1 to XNAV-BLD-3).

**DICE's generator, as measured** (`<suite>/spec/transforms/kynapse_generation.md`, KYG-*, 35 rules over DICE's 35
files): seeds on sector perimeters and at soldier spawns, ground limited to the spawns' box (without the player's
alternate spawns) grown by 25 m, a 100 m sector grid with overlapping margins closed by C portals, nodes propagated
from the seeds `DistPropagation` (= `GraphAccuracy` + 0.35 m) apart, edges within `DistEdgeMax`, kept unless the graph
already has a route at most 1.2 times as long. On 2026-11-27 the user removed the clean-room rule: NKM0 reads
Kynapse's map builder in the executable end to end on DC0's database (**queued**).

**Parity today** (the 15-level regression reference, means; round NKS-deep D, 2026-11-27): ground 98.2 %, extra
ground 8.3 % (lower is better), over-connection 15.7 %, AI pairwise routes 95.6 %, outlines 98.0 %, but areas identical
5.2 % and portals 6.5 %. The goal is content parity on all 35 files, not bytes (ruled 2026-10-16); the remaining
causes are listed in that section of `<suite>/rust/BENCHMARKS.md`.

**In flight (2026-11-28):** PX1 (**issued**) carries OR16-rest: NavKit's DICE-parity row and regression run in Rust
(`bc2_navbuild::navparity`; OR16's work-in-progress commit, 15 of 15 regression rows identical, sits on PX1's branch),
the harness libraries and the NavKit diagnostics. **Queued:** NKG-rest (DICE's detailed sectors), NKM0 - NKMn,
A2-rest, A3 (from "valid" to "plays like DICE").

## 5. Bots on OPFOR's levels
### Onslaught (project-opfor-bfbc2, 2026-10-20 to 2026-10-26)
Valparaiso (ONS_MP_002), Isla Inocentes (ONS_MP_004), Atacama (ONS_MP_005GR) and Nelson Bay (ONS_MP_008) run DICE's
AI; the state per map is in [../procedures/ONSLAUGHT_PROCEDURE.md](../../../procedures/ONSLAUGHT_PROCEDURE.md). The MP
application log's conclusions, in order:
- the reference path data on ONS_MP_002 is DICE's console file, not Napisal's; the PC port lacks
  `Precomputed/Infantry/SectorOffsets`, so routes outside sector (0, 0) failed until offsets were supplied (first by
  a runtime override, then by writing the asset: `apply_sector_offsets`);
- bots "aimed and never fired" because the `DefaultSoldier` template does not resolve on a multiplayer level; packing
  DICE's campaign grunt template into the level made **the AI fire** (2026-10-21, `apply_ai_template --pack-grunt`);
- NavKit's builds were brought to DICE's on these maps: the objective floor rule put all 14 M-COM attack targets on
  walkable ground (2026-10-24), route-island pruning took ONS_MP_004's spawn-to-target routes from 67 % to 100 % of
  DICE's (2026-10-26);
- open: the play tests of all of it; one point on ONS_MP_002 ("(83, 254)", a runtime query-chain failure) parked by
  the user.

OPFOR's Onslaught AI tools (`apply_ai_template`, `apply_combat_squads`, `apply_sector_offsets`) are being ported to
the suite's Rust in OR13 (**issued**).

### Stock multiplayer maps
The suite's stock-MP AI layer (`bfbc2 stockmp generate | build | validate | install`, XSMP-*,
`<suite>/spec/transforms/stockmp.md`; plan: [STOCK_MP_AI_PLAN.md](../../../plans/opfor/STOCK_MP_AI_PLAN.md) option c) adds
`HasAI`, `PathfindingTypes`, AI spawners with the grunt template, area orders at the objectives and the path data.
Atacama Conquest (MP_005) and Valparaiso Rush were built and validated offline (2026-10-26); the in-game procedure is
**on hold** until a play test.

### battlefield-opfor (checked against main 2026-11-28)
- `opfor-cli author-stockmp-ai --level <lv> [--bots-per-team 8]` authors the layer into
  `modules/stockmp/levels/<lv>/level-00.fbrb` without touching `engine/`; `apply-sector-offsets --bundle --level
  --hpd [--layer]` writes `SectorOffsets.dbx` from the minimum sector of a `PathData.hpd`; `apply-ai-template --bundle
  [--pack-grunt]` swaps `DefaultSoldier` for the grunt template; `sync-cache` refreshes `cache/package.mft` so the VFS
  routes `modules/`. All in process through xenolith's `x360-frostbite`, no Python.
- Research switches in `config/opfor.ini` `[dev]` (`crates/opfor-bots/src/ai_runtime.rs`): `force_ai = true` sets
  `HasAI` at the 0x575046 test; `sector_offsets = X,Z` replaces zero offsets at 0x00F20B48 / 0x00F20BB0;
  `unit_counters_dump = true` (`unit_counters_interval_s`) logs per-pathfinder requests, successes, failures and
  distance to `user/logs/opfor_host.log`. HK0 marked the two `force_ai` sites **retire** (a data patch of the level
  does the same) in the patch-site table; see [host-patching/probes.md](../../../engine/host-patching/probes.md).

### Vehicle bots and the 2026-11-28 research (WW2-BOT0, BOTM-AIR0, NAP-AI0)
- **DICE's runtime builds one path database per path-finding type** (the setup 0xF2EFF0 sizes its memory by the list's
  count; the world set-up 0xF1B980 loops over the whole list). DICE ships two worlds, infantry and vehicle, on 12 of
  13 campaign levels and every Onslaught level; no level ships a boat or air world. DICE has no fixed-wing AI: the
  navigation types are ground, helicopter and none. Design (WW2-BOT0): ground vehicles use DICE's driver on NavKit
  vehicle worlds; boats and planes use our own world builders and controllers in a side file (the traversal format at
  v3), with transfers (board a boat at its spawn or cradle, alight at a landing); rounds listed in the registry
  (WW2-NAV1, WW2-SEA1, WW2-AIR1, the cradle-release defect WW2-CRADLE1). Risks it names: bot landing craft never leave
  their cradles until a server-side release exists, the ported planes' input mapping is unknown, vehicle path data
  parity is weak (39 to 92 percent connectivity).
- **Air spawns are parachute drops (BOTM-AIR0):** the 80 to 110 m high alternate spawns on four levels (`mp_008`,
  `mp_008cq`, `mp_012gr`, `mp_sp_002gr`) belong to a soldier spawner whose spawn event ends at a parachute trigger,
  so they are paratrooper deployments, not aircraft; no multiplayer spawn point seats a soldier in a vehicle (929 of
  929 have an empty vehicle list); unused alternate spawns exist (counted per level) and are never spawned at. In the
  15 Squad Deathmatch levels the team capture points are spawn anchors (radius 0, invisible), not objectives.
- **Helicopter bots:** every playable stock helicopter (AH-60, AH-64, Mi-28, the Huey) has helicopter AI data but its
  driver seat is flagged invalid for AI and forbidden, so DICE never let AI fly them in multiplayer. A helicopter bot
  needs the seat flags cleared (a data patch), the level flag for flying AI set (every stock multiplayer level has it
  false), and an aerial height map per level; the helicopter behaviour itself needs no path data (waypoints every
  75 m, at least 20 m up). Static aircraft and the UAV station are scenery, never route endpoints.
- **Napisal's vehicle AI (NAP-AI0):** no jet bots and no code-side AI exist in his pack; it is DICE's own AI put in
  vehicle seats by level data (an AI soldier spawner naming a vehicle spawner and seat), plus patrol loops on one
  polygon (DICE's campaign pattern). Tanks and helicopters make real DICE decisions; his "jets" are DICE's baked
  cutscene fly-bys and an airframe given helicopter AI. What he shows works: the seat binding, raising the mobile
  vehicle cap above 16, the armed helicopter data. His values are a measured starting point only (ruling). One of his
  levels has no AI flag set, so its tanks get no AI at all. Reuse is credited; DICE content stays recipes.
- **NavKit causes:** [../plans/navkit-gaps.md](../../../plans/navkit-gaps.md) (NAV-GAPS0).

### Not yet
Combat squads and scoreboard rows for bots, bots that board vehicles, team play (revive, resupply, objective
assignment): all OPFOR's to build, through one of the two ways of BOT-CTL-4 (drive DICE's AI through orders, or write
the AI input object from OPFOR's own decisions). The Pacific War's bots wait on WW2 navmesh planning (**on hold**,
2026-11-15); BFBC1's on its converted path data. Vietnam's maps are in scope offline (on by default since 2026-11-22);
whether bots cover them is not ruled (the stock-MP plan of 2026-10-21 left Vietnam out).

## 6. Open reverse engineering
From `<suite>/spec/engine/bot_ai.md` "Reverse engineering still needed" (AIS-rest2, **queued**): the AI input object in
a running game (decides between the two ways of BOT-CTL-4; needs the game), the M-COM's armed state, the bot's unnamed
parts, the order and squad runtime beyond `IssueOrder`, who sets the seat-entry request, and the combat fire path.

## Sources
- Round results of 2026-11-28, by round name: WW2-BOT0, BOTM-AIR0, NAP-AI0, NAV-GAPS0.
- Spec: `<suite>/spec/engine/ai.md` (AI-*, 17 rules), `<suite>/spec/engine/bot_ai.md` (BOT-*, 58 rules; its play-test
  plan and "Reverse engineering still needed"), `<suite>/spec/engine/kynapse_runtime.md` (KYRT-*),
  `<suite>/spec/model/ai_orders.md` (AIO-*), `<suite>/spec/formats/hpd.md`, `<suite>/spec/formats/kynapse.md`,
  `<suite>/spec/formats/navsample.md`, `<suite>/spec/transforms/kynapse_generation.md` (KYG-*),
  `<suite>/spec/transforms/navkit.md` (XNAV-*), `<suite>/spec/transforms/stockmp.md` (XSMP-*).
- `<suite>/rust/BENCHMARKS.md` sections NK3 - NK6, NKG1 - NKG3, NKS, NKS-rest, NKS-deep A - E (D: 2026-11-27), A1, A2;
  `<suite>/ROADMAP.md` rows PX1, OR13, NKG-rest, NKM0 - NKMn, A2-rest, A3, AIS-rest2 (read 2026-11-28).
- [MP_APPLICATION_LOG.md](../../../research/opfor/MP_APPLICATION_LOG.md) (2026-10-20 to 2026-10-26),
  [STOCK_MP_AI_PLAN.md](../../../plans/opfor/STOCK_MP_AI_PLAN.md) (2026-10-21, sections 12 - 14 2026-10-26),
  [BFBC2_CONSOLE_RESEARCH.md](../../../research/opfor/BFBC2_CONSOLE_RESEARCH.md) section 4 (the console's AI data),
  [left-out-summaries.md](../../../research/opfor/left-out-summaries.md) (DEVELOPMENT_NOTES section 6, AUDIT.md, the
  Napisal research), [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../../../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md).
- battlefield-opfor `crates/opfor-cli/src/main.rs` (the stock-MP commands), `crates/opfor-bots/src/ai_runtime.rs`,
  `crates/opfor-cli/src/bfbc1.rs` (`bfbc1-navmeshes`); xenolith `engines/frostbite/src/bfbc1/hpd.rs`.
- The loose `docs/STOCK_MP_AI.md` (KB0) was folded into sections 2 and 5 in KB1 (2026-11-28).
- `<archive>/project-opfor-bf1943/docs/`, `<archive>/operation-rising-sun/docs/` (the retired BF1943 rsnav / rsbot
  navigation and bots: background only).
