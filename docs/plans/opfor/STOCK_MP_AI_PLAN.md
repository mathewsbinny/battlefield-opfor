# Bots on stock multiplayer maps: a plan

> Origin: project-opfor-bfbc2 `STOCK_MP_AI_PLAN.md`, last changed in commit 2450330 2026-11-21, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. Sections 1 - 13 stand as the design and its offline findings; the in-game
> procedure (section 14) is still **on hold**. The tool of section 13 is the suite's Rust now (`bfbc2 stockmp`, crate
> `rust/bc2-stockmp`; the Python command line was retired in RT3; spec `transforms/stockmp.md`, XSMP-*), and
> battlefield-opfor has its own in-process authoring (`opfor-cli author-stockmp-ai`). Section 1's "Vietnam out of
> scope" predates the Vietnam rulings (2026-10-24, on by default 2026-11-22); whether bots cover Vietnam's maps is not
> ruled. Current truth: [ai-navkit.md](../../engine/ai-navkit.md).

Status: design document, 2026-10-21. Since 2026-10-26: the open questions answered from the data as far as possible
offline (section 12), the authoring tool built and checked offline (section 13), and the first in-game procedure
written (section 14, on hold until a play test).

## 1. The goal

Stock Bad Company 2 multiplayer maps with bots that fight the way the Onslaught ports now do:
- bots spawn on both teams, move along the path data, advance on and defend the objectives, and fire;
- no developer options; the user starts the map from the Server Browser.

**In scope:** the base-game maps in `maps.ini`, Rush and Conquest first:
- the launch maps: Panama Canal, Valparaiso, Laguna Alta, Isla Inocentes, Atacama, Arica Harbor, White Pass,
  Nelson Bay, Laguna Presa, Port Valdez;
- the later additions: Cold War, Heavy Metal, Oasis, Harvest Day.

That is 14 maps and about 25 Rush / Conquest variants. Squad Rush and Squad Deathmatch come later.

**Out of scope:** Vietnam, and other DLC, unless the user decides otherwise.

## 2. What a working AI level needs: the reference

Four versions of the same kind of level, from `MP_APPLICATION_LOG.md` ("How stock MP differs ..."):

| | PC stock MP_002 | Napisal ONS_MP_002 | Xbox ONS_MP_002 | Xbox ONS_MP_008 |
|---|---|---|---|---|
| HasAI | false | true | true | true |
| AI soldier spawners | 1 (disabled) | 148 (28 enabled, the rest switched on by events) | 78 (all enabled) | 50 |
| AreaOrder / PatrolOrder | 0 / 0 | 41 / 0 | 32 / 9 | 28 / 3 |
| SquadEntityData | 0 | 0 | 17 | not counted |
| path data / SectorOffsets | none / none | DICE's console file / none (OPFOR now adds it) | own / -3,-7 | own / -3,-5 |

Why each part matters, as far as we know:

- **HasAI** on LevelData. When it is false, the server level load skips AI init, the active flag and the
  path-data world, so nothing AI runs (measured at `0x00575046`). OPFOR's `force_ai` sets it at that test. It
  was fixed after the last stock-map run, and has not yet been tried on a stock map.
- **AI spawners with a real AI template.** This is the lesson of the Onslaught work. With the DefaultSoldier
  placeholder (combat field of view 0, no alert range), bots aim and never fire. With DICE's grunt template
  they fire. The spawners also set the team: Atacama's spawners on both teams give the player friendly bots.
- **AI orders.**
  - `AreaOrder` gives the AI its destinations. Napisal put 38 of his 41 on the PC Rush objectives.
  - `PatrolOrder` gives it routes.
  - `SquadEntityData` groups spawners. Adding squads made no difference to firing (test B), so for now they are
    optional, not required.
- **Path data with SectorOffsets.** Without the asset, the runtime uses 0,0 and route requests from some sectors
  fail. OPFOR now writes the asset from the path data itself (`apply_sector_offsets.py`).
- **Objectives the AI can use:** MissionObjectiveEntityData, capture points, M-COM stations. Napisal's port kept
  the PC Rush objectives and his AreaOrders sit on them, so on Rush maps the orders and objectives go together.
  Whether the AI uses objectives *without* orders is unknown (section 8).

## 3. What stock MP maps have: the gap

From the audit (`research\BFBC2_DECOMP_RESEARCH.md` §12; the MP log):
- **AI layer:** HasAI false; no AreaOrder, PatrolOrder or squad entities.
- **Path data:** none shipped (no `Output\win32\ai\levels\mp_*`), and no SectorOffsets.
- **Spawners:** one disabled AI spawner on MP_002. Many player spawns, though, are marked
  `PlayerType = SSAiPlayer`, with SpawnDelay 15:
  - Arica Harbor CQ: 8 of 8;
  - White Pass CQ: 7 of 7;
  - Nelson Bay Rush: 11 of 13;
  - Atacama CQ: 7 of 8.

  Whether those produce AI soldiers when AI is on is **untested**.
- **What they do have:** objectives, capture points, 769 AreaGeometry points on MP_002 (zones and combat
  areas), TeamEntityData and SquadData (MaxPlayerCount only).

So a stock map is a human-only level. Bots need an authored AI layer, not just a switch.

## 4. Three authoring options

**a. Port a reference layer** (copy the AI spawners, orders and template from an ONS port onto the stock map).
- Fast where it applies. Valparaiso, Isla Inocentes and Atacama Rush are the same worlds and objectives as
  Napisal's ports. His ports *are* the stock Rush levels with a layer added, so for those three Rush variants
  the layer is already there.
- It doesn't generalise. Other maps, and the Conquest variants of these, have different objectives, and the
  copied orders would sit where Napisal put them, not where that map needs them. The console Onslaught path
  data was also built for the console objective set.

**b. Author each map by hand.** For each map:
- add AI spawners near the map's spawn points and objectives, on both teams, with the grunt template;
- add AreaOrders at the capture points and M-COM stations;
- give it path data (DICE's where it exists, NavKit's elsewhere) and its SectorOffsets assets;
- set HasAI.

Flexible and general, but slow, and the placement is manual each time.

**c. Hybrid.** A shared tool reads the map's own spawns, capture points, mission objectives and team set-up.
It proposes the AI layer automatically (spawners, orders, team assignment), and someone tidies each map by
hand. This is the natural direction with 14 maps and about 25 variants.

## 5. What to reuse from the Onslaught work

- **`apply_ai_template.py`**: the template pack/swap logic, the per-level decision from the `package.mft` load
  set, backups with installed-hash markers, idempotency, and the check that tolerates the original's errors.
- **`apply_sector_offsets.py`**: per-level, per-kind SectorOffsets assets from the path data's sector ids.
- **`import_onslaught.bat`** as the pipeline pattern, and `ONSLAUGHT_PROCEDURE.md` as the procedure pattern.
- **`testrun.bat`** (does the level load, does AI init), the DLL's per-unit counters, and the sector-offset
  probes.
- **DbxEdit** `graft` / `copyfield` / `additem` and `campaign_fill.ps1` for the mechanics, together with the
  known limitations: `setfield` can't set a reference, and `import` can't type new fields.
- **NavKit** for maps without DICE path data. It is playable, but not at DICE parity: on ONS_MP_002, 1.8-2.5 %
  of route requests failed, against DICE's 0.09 %.
- **The audit data:** AI spawner teams per map, and the SSAiPlayer counts above.

## 6. What still has to be built

1. **A level-data authoring tool** that inserts SoldierSpawnEntityData and AreaOrder entities, and links them
   into LevelData.Objects and the event wiring the spawners need, on a map that has none. DbxEdit does the
   mechanics. The new part is the placement logic: where, which team, which objective.
2. **A per-map configuration:**
   - team assignment (attackers and defenders in Rush, both sides in Conquest);
   - which orders belong to which objective;
   - patrol routes, if needed;
   - which spawners are switched on by which stage. Rush needs this: Napisal's ports enable most AI spawners by
     events.
3. **A validation harness** with the same criteria as the Onslaught ports:
   - the level loads and AI init runs;
   - the offsets are read from the asset;
   - pathfinders appear after spawning;
   - every order has a path-data node nearby;
   - the template partitions are in the load set.
4. **Path data per map:** DICE's where the user's install has it (the four Onslaught worlds), NavKit builds for
   the rest.

## 7. Scope estimate

These are honest numbers, with large uncertainty until the open questions are answered.

| Work | Estimate |
|---|---|
| Experiment 0 (section 9) | 1-2 days |
| Authoring tool and per-map configuration format | 4-6 days |
| Validation harness | 1-2 days |
| Per map, first variant: configuration, NavKit build if needed, load test, 1-2 play tests, fixes | 4-8 h |
| Per map, further variants | 2-4 h |
| Total, 14 maps (~25 Rush / Conquest variants) | **3-5 weeks of focused work** |

Rush also needs stage-by-stage spawner switching, which may add to the per-map time. Not included: NavKit parity
work, and the bot names on the scoreboard (Goal 3's own item).

## 8. Testing strategy

The same as for the Onslaught ports:
- **`testrun.bat <level>`:** the level loads, the session reaches the game, and AI init runs.
- **The log:**
  - both SectorOffsets loads read from the asset, with no override lines;
  - the pathfinder count rises after spawning;
  - no template or partition load failures;
  - exit(0) and no crash report.
- **The user plays:** do bots spawn on both teams, advance on and defend the objectives, and fire? In Rush, a
  later stage must also be reached and observed. The pathfinder count is not a stage signal: it rose 21 -> 30 on
  ONS_MP_004 without a stage change.

## 9. Open questions this document cannot answer

1. **Do stock maps' SSAiPlayer spawners produce AI when HasAI is on?** Untested. The only stock run had HasAI
   false, because `force_ai` was not yet working.
2. **Does the AI use objectives as destinations by itself, or only through AreaOrders?** Every working AI level
   we have uses orders. We don't know if they are required.
3. **Does a map's event logic need changes?** For example, Rush stages switching AI spawners on, or game modes
   that assume human players only. Or is HasAI, plus path data, plus spawners enough?
4. **Does Conquest work with AI at all** in this engine build? Every AI level we have run is Rush or campaign.
5. **Does mixing AI with human spawns on the same team break spawn selection?**

## 10. Recommendation

**Option c**, tested on one map before scaling. First, though, a cheap **experiment 0** that answers question 1
without authoring anything:
- **The map:** stock **Atacama Conquest (MP_005)**. 7 of its 8 player spawns are SSAiPlayer, and the user's
  install already has DICE path data for that world (`ons_mp_005gr`, offsets -9,-4 / -9,-3). That path data was
  built for the Onslaught / Rush layout, so it may not reach every Conquest flag. For this experiment it only has
  to cover the spawns.
- **The steps:** install that path data under `mp_005`, add the SectorOffsets assets with
  `apply_sector_offsets.py` (it would need `mp_005` added to its level list), set `force_ai=1`, and launch once.
- **Reading the result:**
  - If bots appear, the stock spawners can carry AI, and option c starts from them.
  - If not, the layer has to be authored from scratch, and the per-map estimate moves to the upper end.

After that, the first real map for option c should be one with DICE path data available (Valparaiso, Isla
Inocentes, Atacama or Nelson Bay). That keeps the path-data quality question out of the first build. NavKit maps
follow once the tool works.

## 11. Further goals (user, 2026-10-21)

These are later goals, not part of the first stock-map build. The authoring tool and per-map configuration should
leave room for them.

**Onslaught at full parity with the console mode.** Today's ports play Rush. Napisal kept the stock PC Rush
objectives (the `mpobjective` M-COM stations) and the `goldrush` game mode. DICE's console Onslaught was its own
mode (`onslaught`), with a different objective set:
- no M-COMs;
- capture points: 5 on Xbox ONS_MP_002, 4 on ONS_MP_008;
- on ONS_MP_008, 15 `communicationstation` objects. Their role is not known yet.

As far as the data shows, the attackers take the points in turn, like Conquest flags, while the AI defend them.
Getting there means, per map:
- the Onslaught game mode, or a mode set-up that behaves the same;
- the console objective layout (capture points in place of the M-COMs);
- the AI orders matched to that layout. Here DICE's console path data fits better than it does today, because it
  was made for that objective set;
- DICE's console AI templates (`ons_templates`) and AI kits;
- the gameplay values (tickets, timers).

All of this comes from the user's own Xbox DLC and is applied at import time. None of it is shipped. Nelson Bay,
which already carries the console gameplay, is the natural first case, once its level faults are fixed. Open
questions:
- whether the PC game runs the `onslaught` mode at all;
- what the communication stations do;
- whether the console objectives work on the PC client and server levels.

**Every bot on the scoreboard, on both teams.** This extends the existing Goal 3 item ("bots named and on the
scoreboard"): every AI soldier of either team is listed and counted like a human player (name, score, kills,
deaths). Today the native AI soldiers are not listed as players, and the local human shows as "Human player". The
first step is to find how the engine creates AI players (SSAiPlayer) and how the scoreboard collects its rows.

**Randomised multiplayer kits and loadouts for the bots.** Bots should spawn as all four multiplayer classes -
Assault, Engineer, Medic, Recon (internal names `assault`, `demolition`, `support`, `recon`) - with varied
loadouts (weapons, gadgets, specialisations), not one fixed kit per spawner. Today:
- Napisal's AI spawners each name one fixed multiplayer kit (on Valparaiso: assault 10, support 8, demolition 5,
  recon 5);
- DICE's AI use AI kits (`sp_ru/*`, `ons_ru_ai/*`).

Possible routes, none tested:
- the AI template's `AllowedKits` / `AllowedAppearances` arrays (empty in the grunt template);
- the authoring tool assigning varied kits per spawner;
- a DLL hook that picks a kit and loadout at spawn.

To check first: whether the AI can use multiplayer kits' weapons and gadgets properly. They fire with the grunt
template while carrying Napisal's multiplayer kits, so at least the main weapon works.

**Bots that use openings made by destruction (user, 2026-10-23).** Path data - DICE's and NavKit's - describes the
intact level; a wall blown open is not a route, and DICE's bots do not use such openings. With this plan's bot layer
in place: NavKit precomputes "breach links" through destructible wall parts (walkable ground within 1-2 m on both
sides, and the object and part that must be destroyed), written beside the path data like its traversal
annotations; the DLL enables a link when the game reports that part destroyed; the bot layer takes an active breach
when it shortens or unblocks a route. Run-time cost is negligible. Needs the game's destruction event (targeted
reverse engineering) and a passability check. Details: `DEVELOPMENT_NOTES.md` section 7.

**Vehicle, boat and aircraft navigation, and routes that combine them (user, 2026-10-24).** BC2's path data has two
types only, infantry and vehicles (land), with water excluded and no air type (NavKit's `KYNAPSE_SPEC.md` section
2.1). Napisal's Isla Inocentes seats AI in patrol boats and helicopters, but no navigation data exists for them: the
vehicle file stays on land and no order targets the boats. Each domain needs its own navigation:
- **Land vehicles:** their own coarse mesh (DICE's vehicle settings: pitch 1, cylinder radius 2.5 / height 4, gentler
  step and slope limits, seeds from vehicle spawns). Forgiving of slopes and small obstacles, and treating
  destructible objects as passable at a cost, since a tank drives through them. Which objects a vehicle crushes is a
  research item (the destruction data).
- **Boats:** a flat mesh on the water only. Built from the level's water mesh (NavKit already reads it); minus cells
  where the terrain is less than the boat's draft (about 1 m) under the surface; minus static collision that crosses
  the water plane (piers, docks, wrecks, buoys, ships), padded by the boat's radius (about 3.5 m for the patrol boat,
  1.5 m for the jet ski). Then NavKit's pipeline at a coarse pitch (1-2 m): areas, portals, route graph.
- **Aircraft:** 3D, aware of terrain, tall trees, buildings and other aircraft (a height field of the level plus
  avoidance at run time; ramming as a deliberate tactic is an option).
- **Routes across domains:** transfer links where one domain meets another - shore points (water cells next to
  infantry ground a soldier can walk out on), vehicle spawns and parked vehicles (enter / exit), landing zones. A
  planner over the joined graph, with the time to reach, enter and leave a vehicle in the costs, lets a bot decide
  that the best way to an objective is to take a boat to the nearest shore and walk the rest, or to drive or fly.

How the meshes reach the game, two options:
- **A. In the engine's vehicle data:** water areas added to the vehicle `pathdata.hpd` as a separate region with no
  portals to the land. Boats spawn on the water, so their routes stay there, and land vehicles never connect into it.
  Quick to test, if the engine's boat driver asks for vehicle routes at all. Risks: a land query near the shore snapping
  onto a water area; no routes across domains.
- **B. In this plan's bot layer:** OPFOR's own water and air graphs, boats and aircraft steered by input, and the
  cross-domain planner. More work, but routes across domains need it anyway.

Order: first a probe on Isla Inocentes (the AI boats' position, speed and route requests over time, with OPFOR's
pathfinder probes) and a short targeted look at the vehicle driver's route request; then option A as a cheap
experiment; option B as the long-term home. The probe needs a game launch (not yet scheduled).

## 12. Findings from the data (2026-10-26, offline)

Read from the converted level partitions in `work\` (stock MP_005 Conquest from its Package bundle, which the game loads
before Dist's; stock MP_002 and MP_009GR Rush; Napisal's ONS_MP_005GR, ONS_MP_002, ONS_MP_004; DICE's Xbox ONS_MP_002;
DICE's SP_004_B) and a survey of event connections over 54 level files. **Inference** marks what the data suggests
but a play test must confirm.

### 12.1 What a working AI level has that a stock one lacks (Atacama and references)

| | stock MP_005 (CQ) | Napisal ONS_MP_005GR | Napisal ONS_MP_002 | Xbox ONS_MP_002 | SP_004_B |
|---|---|---|---|---|---|
| HasAI | false | true | true | true | true |
| **PathfindingTypes** (LevelData) | **empty** | infantry + vehicles | infantry + vehicles | infantry + vehicles | infantry + vehicles |
| HasFlyingAI | false | true | false | false | false |
| SSAiPlayer spawners (enabled) | 7 (7), Template null | 84 (24) | 148 (28) | 78 (78) | 96 (91) |
| orders | none | 1 Area, 4 Patrol, 1 SearchAndDestroy, 1 FollowClosestHuman | 41 Area | 32 Area, 9 Patrol, 6 S&D | 61 Area, 58 Patrol, 58 Interlude, 5 S&D |
| enabled AI spawners named by an order | - | 17 of 24 | 28 of 28 | 78 of 78 (54 via squads) | 91 of 91 |
| SquadEntityData | 0 | 0 | 0 | 17 | 16 |
| EventConnections | 797 | 2,140 | 1,715 | 608 | 1,737 |

New in this pass: **PathfindingTypes.** Every level with working AI lists mp_common's two PathfindingSettings
(`ai/pathfinding/infantry/3096da77-...`, `ai/pathfinding/vehicles/de958285-...`) in LevelData; every stock MP level
read has the array empty. Inference: the path-data world set-up (`0x005AF5F0`) loads one Kynapse world per listed type,
so HasAI alone (force_ai) would start the AI system without any path data loaded. Experiment 0 as planned in section 10
(force_ai only) would therefore not have tested the spawners fairly; it is rebuilt as a level-data variant (13.4).

Where things sit:
- All entities (spawners, orders, triggers, order areas) are listed in LevelData.Objects; the event wiring is
  LevelData.EventConnections (Source, Target, SourceEvent / TargetEvent names, Id 0 everywhere).
- An order names its soldiers directly (AreaOrder.Soldiers = spawner references) or through squads; its destination is
  its `Area` (an AabbGeometry, SphereGeometry or AreaGeometry entity) and its Transform.
- What issues orders (`IssueOrder` sources over 54 levels): EventSplitter 2,948, PatrolOrder.OnComplete 1,296,
  AreaTrigger.OnEnter 846, ..., SoldierSpawn.OnSpawn 110 (DICE's campaign: 36 to AreaOrders, 66 to PatrolOrders).
  Napisal's PC-proven pattern is an AreaTrigger (ATPlayers, radius 48-100 m, no geometry) at the objective, OnEnter /
  OnLeave / OnInsideArea -> IssueOrder. DICE never uses HumanPlayerEntityData.OnPlayerEnter -> IssueOrder.
- Napisal's AreaOrders (PC-proven: "advance on objective and fire"): AreaMoveTo, IsUrgent, ReissueIfSoldierIsKilled,
  RLNone, SSORunning, IssueOrderDelay 5-40 s, AabbGeometry half-extents about 3 m. DICE's: mostly AreaHoldGround, not
  urgent, RLReady / RLCombat.
- The mp_005 level bundle loads only its own bundles and mp_common (package.mft), not sp_common: an AI template has to be
  packed into the level's bundles, as on ONS_MP_002. Kits: `objects/soldiers/us|ru/assault|demolition|support|recon`
  are in mp_common (all eight stock MP_005 spawners, Team2's included, name us/assault).
- DICE's ons_mp_005gr path data covers stock Atacama Conquest: all five capture points within 5 m of a route node of
  the main group (8,725 of 12,033 nodes); 3 of the 4 ground spawn points at the US base have no node within 6 m.
  Its sector ids give SectorOffsets infantry -9,-4 (100 % / 100 % of sectors agree), vehicle -9,-3 (96 % / 100 %), as
  section 10 says.

### 12.2 The open questions of section 9

1. **Stock SSAiPlayer spawners:** they exist (Atacama CQ 7 of 8, all enabled), but they are the human spawn points:
   each is listed in a CapturePoint's `Spawners` (the flag's owner spawns there), carries `AlternativeSpawnPoints`
   (the ground positions; the spawner itself stands 25-35 m above the ground, 92 m at the US base), has no event
   connection, Template null, Amount 1, SpawnSoldierFromBeginning false, and Team2's carry the US kit. **Inference:** the
   MP spawn screen uses them whatever their PlayerType; with AI running they would at best give one template-less
   bot each (aim but never fire, as DefaultSoldier did), possibly in mid-air and with the wrong faction's kit. Option c
   should not build on them: the tool adds its own AI spawners and by default marks the stock ones SSHumanPlayer.
   Whether they spawn AI at all is still a play-test question (13.4, variant exp0).
2. **Objectives without orders:** not answerable offline. Convention: DICE names every enabled AI spawner in an order;
   Napisal's Atacama leaves 7 of 24 without one (3 seated in vehicles, 4 infantry) - the play test did not separate
   them. The tool gives every AI spawner an order.
3. **Event logic:** Conquest needs none for spawning (enabled AI spawners with SpawnSoldierFromBeginning spawn by
   themselves, as in all reference levels) - only the order issuing. Rush needs stage switching, and the stock logic
   provides the hook: per stage a MultipleTriggerEntityData (TriggerAmount 2, e.g. "Fishing_Port_taken") fed by its two
   M-COMs' onDestroyed, enabled by the previous stage's trigger, whose OnTrigger moves the defenders' CombatArea on.
   Napisal built his own copies of exactly these triggers; the tool wires the stock ones (MP_002: 5 stages, MP_009GR:
   5). Plus the level-data switches HasAI and PathfindingTypes (12.1).
4. **Conquest with AI:** no structural blocker in the data - DICE's Onslaught levels combine CapturePoints and AI
   (CapturePoint.OnCaptured -> orders, spawners Disable), and the path data reaches every Atacama flag. Whether AI
   soldiers count for capturing (MinNrToTakeControl) and for tickets is open (play test).
5. **AI and human spawns on one team:** Napisal's ONS_MP_005GR Team1 has one enabled human spawner and three AI
   spawners (FollowClosestHumanOrder) and the 2026-10-21 play test reported friendly bots fighting beside the player,
   so mixing works there (Rush). The stock human spawn points are separate entities; the tool's AI spawners are not
   added to any CapturePoint's Spawners, so human spawn selection is untouched (inference).

### 12.3 Technical notes found on the way

- DICE's files store an empty array as an empty *text* element (`<array name="X" />`) and a filled one as a container;
  the writer keeps both forms.
- DbxEdit's import type book counts no evidence for negative integers (their top byte is 0xFF), which is why
  `XOffset -3` became a decimal in the SectorOffsets work; the same would type AnimationIndex -1 wrongly. Suggested fix
  for DbxEdit (`TypeBook.Learn`): count a value as an integer when its signed reading lies in (-2^24, 2^24). Not
  changed here; the new tool writes typed binary directly and does not need it.
- The level partition differs between Dist (1,278,046 bytes) and Package (1,281,569) for MP_005; both are authored.

## 13. The authoring tool (built 2026-10-26)

### 13.1 Where it lives, and why

`<Toolkit>\bfbc2-tool-suite\bfbc2-stockmp-ai\` (README there). It is a general BC2 level-data tool (any MP level, any
modder), built on the suite's pieces - the DBX format spec and DbxEdit, FbrbTool, NavKit's path-data readers, the core
reader - and tested with the suite (`run_tests.py`: quick and game rows). Like NavKit it reads the user's install and
ships no game data. It is not the planned tactical authoring tool (DESIGN.md 4.3: annotation side files for OPFOR's own
bot layer), and not OPFOR's import scripts: an OPFOR import step (as `import_onslaught.bat` calls
`apply_sector_offsets.py`) or the asset builder can call it later.

### 13.2 How it works

`bfbc2.exe stockmp generate | build | validate | all | install | summary <lv>` (the suite's `bin\bfbc2.exe`, its
Rust port with the same arguments, output and files since 2026-11-19; the suite's round RT3 retired `stockmp.py`,
whose library is `stockmplib.py`; section 14):
1. **generate** - reads the level (`levelmodel.py`): mode, factions, capture points with owners and outlines, the
   stock spawners and their ground points, M-COMs, Rush stages. Proposes (`config.py`) N AI spawners per team on the
   team base's ground spawn points (checked against the path data: on an area, else moved to a route node within 6 m,
   else dropped; extra bots on rings around them), the four classes in turn, facing their objective; one order per team
   and objective (Conquest: AreaMoveTo per neutral flag, bots spread over the flags nearest first; Rush: per stage and
   M-COM, AreaHoldGround for the defenders spawned at the stage's defender capture point, AreaMoveTo for the attackers
   at their forward one); the stage switches. Writes `work\stockmp\<lv>\config.json`, to tidy by hand.
2. **build** - `author.py` inserts the layer into the level partition of each level-00 bundle with `dbxbin.py` (a typed
   binary DBX writer, byte-exact on all 8,216 files tried): HasAI, PathfindingTypes, AI spawners (cloned from the
   level's own spawner, so every field keeps its type), orders (layout from DICE's SP_004_B), order areas, triggers,
   Objects, EventConnections; order issuing = each soldier's OnSpawn (DICE's campaign pattern), the human player's
   OnPlayerEnter (inference: belt and braces), an AreaTrigger at the objective (Napisal's). `pipeline.py` adds the
   SectorOffsets assets (values from the path data's sector ids, OPFOR's guids, the integer type kept) and, when the
   level does not load sp_common, the grunt template chain; packs both bundles; stages the path data. Deterministic.
3. **validate** - the checks of section 6.3 that files can decide (`validate.py`, listed in the tool's README).
4. **install** - copies `out\game\` over the game folder with backups and markers (`--apply`, `--revert`); the default
   only prints the plan. Never run by the build; for the user (14).

### 13.3 Atacama Conquest (MP_005): what was generated and how it validated

`work\stockmp\mp_005\`: 16 AI spawners (8 per team: US at the US base, RU at the Russian base), 6 AreaOrders (each team
on flags A, B, C), 6 order areas, 3 area triggers, 28 event connections, 7 stock spawners made SSHumanPlayer; packed
template (3 partitions) and SectorOffsets -9,-4 / -9,-3 in both level bundles; DICE's ons_mp_005gr path data staged as
mp_005's. Notes: 3 of the US base's ground points dropped (no route node within 6 m).

Offline results (`validation.json`), both bundles: DbxEdit check 0 errors / 31 warnings (the stock level's own 31);
roundtrip and XML -> import identical; 31 new instances all in Objects, all 825 / 826 event connections resolve; the
existing instances unchanged except HasAI and 7 PlayerType fields; the 10 new references into other partitions resolve
(template in the packed partition, kits and PathfindingSettings in mp_common); SectorOffsets stored as 4-byte integers
equal to the staged path data's; the packed bundles unpack to the built files (2,363 / 566). Navigation: all 16
spawners on the navigation data, every order within 5.0 m of a route node, every spawner route-connected to its
objectives. Two builds are byte-identical (game-tier test).

Also built: `work\stockmp\mp_005-exp0\` (experiment 0 as data: HasAI, PathfindingTypes, path data and SectorOffsets
only; stock spawners untouched; all checks pass) and `work\stockmp\mp_002\` (Valparaiso Rush, 40 AI spawners over 5
stages, 20 orders, 4 stage switches on the stock "<base>_taken" triggers; all checks pass) as a test of the Rush logic.

### 13.4 Limits and next steps

- Conquest orders are static (each bot keeps its flag); re-targeting on CapturePoint.OnCaptured / OnLost (per team via
  TeamFilter, as the stock VO logic does) is the obvious next layer once the play test shows bots capture at all.
- No squads, vehicles or patrols yet; kits are the four classes in turn (section 11's varied loadouts start here).
- AI template: the campaign grunt everywhere; DICE's console ons_templates are a later option (Nelson Bay has them).
- Maps without DICE path data need a NavKit build (`--pathdata` takes any installed folder).
- The harness's AI-readiness checks (`bfbc2-automated-map-and-bot-test-harness`) read the game copy; pointing them at
  a built `out\game\` overlay before an install would be a useful addition for that tool's owner.

## 14. Experiment 0 and the first map in the game (ON HOLD - needs a play test)

Nothing here has been run. In order, one launch each; after each, revert before the next.

**Before:** OPFOR's DLL with force_ai and the unit counters (current build); a backup of `game\` is not needed (install
keeps one per file), but no other edit of mp_005's bundles may be installed (the install refuses to revert a file
changed since).

**Step A - experiment 0 (are the stock SSAiPlayer spawners AI spawners?):**
1. `<Toolkit>\bfbc2-tool-suite\bin\bfbc2.exe stockmp install mp_005 --variant exp0` (plan), then the same with
   `--apply`. (`bfbc2.exe stockmp` is the suite's Rust port, round O3: the same output, files and exit codes. It is the
   only one since the suite's round RT3 retired `stockmp.py`: get the binary with `python <Toolkit>\bfbc2-tool-suite\rust\build_native.py
   --download`; `stockmp` below is it.) It installs mp_005's two level-00 bundles and `Output\win32\ai\levels\mp_005\infantry|vehicle\pathdata.hpd`.
2. `game\opfor.ini`: `[dev] level=Levels/MP_005`, `autostart=1`, `force_ai=0` (the level has HasAI itself),
   `sector_offsets=0,0`, `unit_counters_dump=1`; `[debug] probes=1`. Or start Atacama Conquest from the Server Browser.
3. Launch (`testrun.bat Levels/MP_005 --play`), play 2-3 minutes, quit.
4. In `game\logs\opfor.log` look for: "AI init started"; "AI: set active"; "AI: path data world"; both sector-offsets
   loads with X -9 Z -4 (infantry) and X -9 Z -3 (vehicle) and no override line; doSpawn; the unit counters'
   pathfinder count above 0; no partition or template load failure; exit(0), no crashreport.xml.
5. Watch for: soldiers appearing at the flags' spawn points (possibly falling from the spawn cameras), their team, and
   whether they fire. Classification: pathfinders > 0 = the stock spawners spawn AI (question 1 yes); 0 = they do not.
6. `stockmp install mp_005 --variant exp0 --revert`; opfor.ini back.

**Step B - option c on Atacama Conquest:**
1. `stockmp install mp_005` (plan), then `--apply` (the build in `work\stockmp\mp_005\`).
2. opfor.ini as in step A (force_ai=0).
3. Launch, play 5 minutes or more. The log as in A, plus: pathfinders rising to about 16 after spawning, route requests
   with few failures (unit counters at exit).
4. Watch for: 8 bots per team spawning at the bases, running to flags A, B and C, fighting, firing; whether a flag
   changes owner when only bots stand in it (question 4); whether your own spawning still works on both teams
   (question 5); tickets; anything stuck.
5. `stockmp install mp_005 --revert`; opfor.ini back. Report what was seen; tune `config.json` (bots per team,
   orders, issue_on, IssueOrderDelay) and `build` again.

**Then:** Valparaiso Rush (`work\stockmp\mp_002\`, built): the same steps; watch for the stage switch after the first two
M-COMs (stage-0 bots killed and disabled, stage-1 bots appearing at the next base).
