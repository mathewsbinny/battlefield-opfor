# The map editor's plans

The parts of the suite's map editor record that are plans rather than the design as built: the 2026-11-16 UX draft,
the features deferred in 3.10, stage 2 and stage 3, the old order of work, the questions still open, and the three
planned AI workspaces. The goal is [../goals/map-editor.md](../goals/map-editor.md), the rulings
[../decisions/map-editor.md](../decisions/map-editor.md); the live queue is the suite's `ROADMAP.md` (the AUT, CM,
RD1, VW and E6 rows).

**Status:** written (KB2, 2026-11-28). The text below is the record as the suite kept it; a later KB round turns it
into current truth. What has been built since (KB2's reading of the suite record and its ROADMAP, 2026-11-28):
- the UX draft: the start flow (G4), the Problems panel (V1), Install / Uninstall (E3, OR6), the dockable panels, the
  workspaces and the project lock are built; the guided first map, the QUICKSTART and the sample project are E6's
  (**queued**);
- stage 2: the terrain writer, height-map import and the generator are built (E5, E5-rest, E7, TG1 - TG4); scatter
  beyond the base's vegetation and stage 3 (new collision) are not;
- the order of work: its rows stopped being kept up to date after E3; the ROADMAP's Done rows are the record;
- section 10's workspaces: none started; each waits for battlefield-opfor's bot layer.

> Origin: the suite's `bfbc2-map-editor/EDITOR_ARCHITECTURE.md`, sections 3.9, 3.10's "Later", 4, 5, 7 and 10, at suite main f7d5afd6 (2026-11-28). Moved into the knowledge base in round KB2 (2026-11-28); the suite keeps a one-line pointer where each part was, and its section numbers (code cites them). The text is unchanged; section numbers such as 3.8 or 3.12 are the suite document's, and paths are relative to `<suite>/`.

## The UX and workflow draft (2026-11-16; the suite record's 3.9)

The draft as written; what was built is 3.10's "Done in round" lists (the start flow is round G4's, the Problems
panel V1's, Install / Uninstall 3.12's) and the editor's README.

The editor is for a modder who has never opened a DBX file. Every step is visible, safe to try, and undoable.
Everything the GUI does is an operation in the project log, so the CLI does it the same way.

**Start screen**
- **New map from an existing map.** Pick a stock, Vietnam, WW2 or custom map, then give the new map its name. For a
  stock base this happens at once, because stock maps are never overwritten (6.1). The content profile follows the
  base (WW2 for a Pacific War map).
- **Open a project, recent projects, open a shared project.** For a shared project, the editor checks that this
  game copy has its base map and assets, and names anything missing in plain words. It never asks for game files from
  another person.
- **View a map:** open any map read-only (the editor's View workspace since G1). "Edit a copy" makes a new project.
- **Later (S2):** new map from terrain (import or generate).

**Main window.** The panels are dockable (the user, 2026-11-16). A default layout ships as described below, and
the user can drag, dock, tab, float and reset panels. The layout is saved per user, and tutorials say "Reset layout"
first.
- **Centre:** the 3D view. Orbit, fly (WASD) and focus (F) as today, plus camera bookmarks and a top-down map view
  drawn like the in-game map.
- **Top bar:**
  - the workspace switcher: Objects, Gameplay, AI, and later Terrain;
  - the mode layout (Conquest, Rush, Air Superiority, a custom mode ...) the Gameplay and AI workspaces show;
  - the content profile badge (BFBC2, Vietnam, WW2);
  - Build, Install and Play-test.
- **Left:**
  - the outliner: the map's contents by kind (gameplay, objects, vehicles, AI, areas), searchable, with hide and
    isolate;
  - the asset browser tab.
- **Right:** properties of the selection. Fields are typed from the schema; references are links; several selected
  objects can be edited at once.
- **Bottom:**
  - Problems: live validation, each with what is wrong, why it matters, how to fix it, a button to jump to the object,
    and a quick fix where one is safe ("snap to the ground", "add a spawn for this flag");
  - the build log;
  - History: the operation log with names, times and undo/redo to any point.

**Workspaces**
- **Objects:**
  - select (click, box, polygon);
  - move and rotate with the gizmo (snap to ground, surface normal, grid, angle);
  - scale only where proven safe (the user, 2026-11-16). An object type is allowed to scale only once tests and a
    play-test show the engine handles it: collision, destruction and cull data. The list starts empty, so move and
    rotate are the only transforms at first;
  - duplicate, delete, and place from the asset browser by dragging into the view.
  - Unsafe assets (3.3) are greyed out, with the reason shown.
- **Gameplay:** the active mode layout's entities: flags, spawns, vehicles, objectives, combat and team areas
  (polygons with vertex handles), ceilings. A checklist from the mode's definition shows what the mode still needs
  ("Conquest: 2 bases, at least 1 flag, a spawn per base").
- **AI (3.4a):**
  - overlays: the navmesh, coverage, islands, routes and links;
  - tools: spawners, orders, routes, links, walkable/unwalkable regions;
  - a path test (click A, then B);
  - "Regenerate navigation", which runs in the background and shows progress.

**Build, install, play-test**
- **Build** runs apply (3.5) in the background. The step graph shows as progress: which steps run in parallel, which
  are done, and which failed. Errors stop the build and land in Problems with a jump button. Warnings do not stop it.
- **Install** is a separate button. It installs the built map under its own name and keeps the revert. The game must
  be closed, and the editor says so instead of failing.
- **Play-test** builds if needed, installs and starts the map offline in the chosen mode layout, with bots where the
  map has AI. It asks first, because the game starts. A crash comes back into the editor as the crash reader's
  summary, with the objects it names linked.
- **Export** (the user, 2026-11-16):
  - "Share project" writes the small data-only file (6.2). It is the only way a map is shared: the other person
    builds it from their own game copy.
  - "Export built map" packs the built map **for this machine only**. A built map holds EA content, so the editor
    offers no shareable built package.

**Guard rails**
- The base map is read-only; there is no "save over the original".
- The WW2 profile hides modern kits and assets that need a licence.
- An unsaved project is kept in an autosave log.
- One editor per project (round QW2, audit AU1 R4): an open project holds `<project>.mapedit.json.lock`; a
  second editor refuses it in words, a lock whose process is gone is taken over, and a save first checks that the
  file is still the one this editor read or wrote (modified time and length), else writes nothing and says so.
- Long work never freezes the window.

**Getting started**
- A guided first map: copy Valparaiso as a new name, move a flag, add a vehicle, build, play-test.
- A QUICKSTART, tooltips on every tool, and a sample project.

## Deferred from the parity list (2026-11-18; the end of 3.10)

**Later** (the user, 2026-11-18): scripting and plugins (an API for modders' automations and panels), customisable
hotkeys (shortcuts are fixed and shown until then), and the nearest thing to play-in-editor - a live connection to
the running game (the bot-AI debugger) to see it and jump back to objects. True play-in-editor is not possible: the
editor cannot host the game's engine; the fast build / install / launch of 3.6 stands in for it.

## Stage 2: new maps from imported or randomized terrain (the suite record's section 4)

- **Terrain sources:** an imported heightmap (an image, or real-world elevation data), or terrain generated from
  noise with erosion and a seed, so it can be made again.
- **Terrain writer:** done for a generated terrain (rounds E5, TG1 and TG2, `spec/transforms/terrain_gen.md`): the
  main block and the ring from new heights (`bc2_formats::terrain_codec`), the material map, a rule-layer
  VisualTerrain and the visual water from a donor's (`visual_terrain`, `water::VisualWaterFile`), the colour /
  occlusion map (`itexture`) and the donor's shader entries cloned under the new name (`shaderdb::terrain`); tiled
  layers and their mask atlas tiles since rounds E5-rest and TG4, and Create level's import and Generate since
  E7-TG3 (3.10, "Done in round G4").

  The terrain-patch rule applies: the material/mask atlas layout must match the donor's, or tiled cells draw black.
- **A new-level shell:** the level-root files (shader database collection, emitter system, atlases), the material
  grid, weather and the description. These come from a donor under the new name, as the WW2 levels do from mp_005
  and NAM_MP_002CQ.
- **Populating:** existing assets only, so no new collision is needed. Optional scatter tools place vegetation and
  props by slope, height and density with a seed. Each scattered object still goes through the "safe to place" rules.
- **Terrain collision:** *(inferred)* the game builds terrain collision from the heightfield itself, which needs
  checking before stage 2 starts.
- **Stage 3, new models:** a Havok shape and MOPP builder for new geometry, plus cull shapes for blueprints that
  have none. It is needed only for custom models, not for terrain or existing assets.

## The order of work, 2026-11-16 (the suite record's section 5)

The 2026-11-16 order, with the status the early rounds wrote into it. The rounds since went by other names (G, R, E3b
on, V, A, GR, TG ...) and are listed, with the live queue, in `ROADMAP.md`; the rows below are not kept up to date.

| Step | Delivers |
|---|---|
| E0 | The Rust workspace (3.8): Rust toolchain, Cargo workspace in the suite, PyO3 bindings; the first core formats (DBX, FBRB) ported and proven on the existing corpora; baseline timings. **Status (2026-11-16, branch `rust-e0`):** workspace `rust/` (`bc2-formats`, `bc2-py` / `bc2_native`), the DBX reader ported and identical to the Python reader on all 48,120 distinct corpus files and to DbxEdit on its 31,404 fingerprints, `bfbc2core.dbx` on it with the Python fallback, timings in `rust/BENCHMARKS.md`. **E0b (branch `rust-e0b`):** the FBRB reader ported (`bc2_formats::fbrb`; `bfbc2core.fbrb` on it with the Python fallback), the same entries and bytes as the Python reader on every bundle of the game copy and `work\ww2`, and FbrbTool's unpack on the built and sampled bundles; level loading through `dbx.parse_many`. Bundle packing stays with FbrbTool (E1 / `levelwrite`). E0 done. |
| E1 | Core (Rust): dynamic scene, gizmo, selection, command log; `levelwrite` with tests (round trip against DbxEdit). **E1a (branch `rust-e1a`, 2026-11-16):** a level load profiled (the collision index was 85-95 % of it); terrain, water and Havok readers in `bc2-formats`, the collision index and the scene (`bc2-scene`) loading what `level.load` loads, identical to the Python loader entity by entity on 18 levels; `level.load` on it (6-15 s -> under a second). **E1b (branch `rust-e1b`):** the writers in Rust: `dbx.write` (the Python writer's bytes on all 48,119 corpus files) and bundle packing (`fbrb.pack` / `pack_many`, FbrbTool's bytes on all 1,086 bundles of the game copy, with a byte-exact port of zlib's deflate). **E1c (branch `rust-e1c`):** shader databases (reader / writer, all 745 corpus databases identical) and the cull tree tool's element reader and level search in `bc2-formats` (3.8). **E1e (branch `rust-e1e`):** the mesh alias table read from the binary partitions and cached by the files' sizes and times (identical on all 37 prepared levels; MP_005's index 0.36 -> 0.11 s warm), NavKit's `detailed`, `ladders`, `navsample_offline` and `navwater_mesh` on the Rust collision readers (their output byte for byte the same), a WW2 level (Guadalcanal) loaded and timed from a temp prepare. **E1d (branch `rust-e1d`, 2026-11-16):** a WW2 level build and a NavKit build profiled; console textures (`bc2-convert`) and NavKit's grid walks and floods (`bc2-navbuild`) in Rust, byte-identical to the Python code on every BF1943 / Onslaught texture and on whole NavKit builds; the converters' partition reads one pass per bundle (`meshview.Partitions`): coral_sea's build 1,293 -> 667 s, a NavKit build of sp_004_b 566 -> 186 s (sp_009 153 -> 19 s). **Integrated** on branch `rust-e1`. **G1 (branch `rust-g1`, 2026-11-18): the editor's view on the scene** - the application's shell in `rust/bc2-editor` (binary `bfbc2-editor`, egui 0.36 on wgpu 30 through eframe, docked panels with egui_dock): the theme generated from `design/project/tokens.json` (Dark and Light, IBM Plex), the start screen ("View a map": the game copy's levels, read-only), the 3D view on `bc2-scene` (terrain, water, collision instanced per blueprint, entities as markers in team colours with labels, outlines; orbit / fly / focus, GPU picking, the selection outlined in `selection`, camera bookmarks) plus top / front / side orthographic views with their own cameras, the Outliner / Properties / Problems panels, an action registry shared by the top bar, the shortcuts and a command palette (Ctrl+Shift+P), and a CPU ray-cast on the scene's surfaces (the base of 3.10's surface snapping); the hub starts it. Proven headless: every token reaches the theme in both themes; the outliner equals the Map Inspector's lists on SP_01, MP_005, MP_009GR and ONS_MP_004 entity by entity; offscreen frames, outline, picking and clicks (README.md, "The map editor"). Next: entity creation / deletion and field edits with `levelwrite` |
| E2 | Map project and operation log; edit mode in the Map Inspector: move, rotate, delete, duplicate; save; with 3.10: surface / grid / angle / vertex snapping incl. sinking below the surface, align and distribute, ruler; layers and outliner folders; groups; several viewports and the viewport modes; the command palette; autosave and crash recovery. **Status (2026-11-18, branch `rust-e2edit`, first part):** the map project and its log in Rust (`rust/bc2-levelwrite`: `<name>.mapedit.json` after navtune.json's pattern - base level, partition sha1, content profile, operations with `by` / `when`, UUIDv5 guids, undo / redo, base-changed report, autosave beside it and crash recovery); levelwrite on `EditDbx` (transform, delete = DbxEdit's `drop` plus the deleted object's event connections, duplicate wired into `LevelData.Objects` and `EventConnections`, typed field sets from the partitions' own data by `dbxcatalogue`'s rules, never guessed; a field-level diff), proven on MP_005, SP_01 and Guadalcanal (parse, exactly the expected changes, writer round trips, the scene loads them; DbxEdit `drop` / `setfield` and the Python `dbxbin` reference byte for byte); the Objects workspace in `bfbc2-editor` ("New map from an existing map", "Open a project"; select by click and box, the move / rotate gizmo in world or local axes, grid / angle / vertex and edge / surface snapping with a sink depth in metres or a share of the height, along the normal or straight down, kept with the object; delete, duplicate, align, distribute, ruler, layers with hide / isolate / lock / colour, outliner folders, groups, typed properties; every edit one undoable operation in the History panel; the actions in the command palette). Remaining for E2: the viewport modes (lit / unlit / wireframe / collision / navmesh / cull tree), polygon selection, editing static group members (their group files), deep duplicates (owned sub-instances such as a flag's capture area), multi-object property editing ("Mixed"), and the levelwrite proofs extended to every prepared level (rust/BENCHMARKS.md, "E2") |
| E3 | Apply for an edited stock map: partition, closure, shader entries, cull tree, bundles, validation gate, stage, install / revert; the level installer split out of `wake_install`. **Status (2026-11-18, branch `rust-e3`, 3.12):** export as a NEW multiplayer level, campaign levels included - `bc2_levelwrite::{export, mpconvert, culltree}` and `mapexport` (build, offline check, the startup patch), the editor's Export window, OPFOR's `mapedit_install.py` (plan / apply / revert on the stage protocol); SP_01 staged as `MAPEDIT_AURORA_CQ` and every offline check passed, the game copy unchanged. Next: the first in-game test (with the user), new shader entries for placed meshes (E4's placing), bots |
| E4 | Asset browser with the safe-to-place rules; placing new objects; gameplay panels (flags, spawns, vehicles, combat areas); the mode definition format with the built-in modes (Conquest, Rush, Squad Rush, Squad Deathmatch, Onslaught, Air Superiority); with 3.10: prefabs, copy and paste between maps, performance budgets, splines |
| E5 | NavKit and AI regenerated on apply; play-test button; content profiles incl. WW2; custom game modes from mode definitions; export of a built map |
| E5a | The AI workspace (3.4a): spawners and orders, routes and connections, navmesh coverage and its regions, the workspace checks; Navigation Studio's editing and stockmp-ai brought into the editor's project. WW2's bot tools (carriers, LCVPs, spawn choice) when the WW2 bot planning becomes a build |
| E6 | Modder polish: QUICKSTART, guided first map, plain-language errors, a sample project; with 3.10: version control (history, diffs, branches) |
| S2 | New maps: terrain import / generation, terrain writer, new-level shell, scatter; with 3.10: terrain sculpting and painting brushes and the foliage brush (the terrain writer is their prerequisite; they also work on existing maps' terrain) |
| S3 | Custom models: collision and cull-shape generation |

## Still open (the suite record's section 7)

1. **The WW2 AI mode's timing:** WW2 bots are still being planned (battlefield-opfor's knowledge base,
   `bfo:docs/plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md`). WW2 maps are fully editable, including their bot side (3.4a),
   so the editor is where that work will be done. Bots play on them once the WW2 bot runtime (the DLL side) exists.
2. **Custom modes needing engine work:** some mode rules may need OPFOR's DLL (as Air Superiority's mode tests did).
   The mode definition format needs a way to say so, and the editor a way to report it.

## Planned workspaces: tactical authoring, the bot AI debugger, the AI behaviour simulator (round FM1, 2026-11-20; the suite record's section 10)

Three tools of `DESIGN.md`'s first plan (2026-10-16) were never built: the tactical map authoring tool, the bot AI
debugger and the AI behaviour simulator. Each had a folder holding only a README ("Planned - see ../DESIGN.md"). The
user ruled (2026-11-19) that they become workspaces of the editor, not tools of their own, and that planned tools get
no folders (2026-11-20); round FM1 deleted the three folders (`RETIRED.md`) and moved their plans here from
`DESIGN.md` 4.3, 4.4 and 4.8. They build on the AI workspace (3.4a), and the same project, undo and apply rules
hold. Nothing here is scheduled yet: each waits for Project OPFOR's bot layer (`ROADMAP.md`).

### 10.1 Tactical authoring (milestone M7, when OPFOR's bot layer takes shape)

A layer above the navigation data, for OPFOR's bots: generated as candidates, corrected by hand.

- **Layers:**
  - objectives and their approaches;
  - cover candidates (positions with protection from one or more directions);
  - firing positions (with fields of view);
  - rally points, vehicle approach routes, squad routes;
  - strategic regions (sectors of a map with a role: base, front, flank).
- **Generators propose candidates** from geometry and the navigation data: cover from collision near walkable
  ground, sight lines by ray casts (the editor's CPU ray-cast on the scene's surfaces, 3.10), approaches by path
  search (the AI workspace's A*, GR2). People correct them in the workspace, each correction an operation of the
  project's log.
- **Output:** a per-level annotation file, `<level>.tactical.json` (`DESIGN.md` 5.3: typed annotations, each with a
  position, orientation, extent, team relevance, game-mode relevance and source - generated or hand-made; the schema
  is fixed when the bot layer's needs are known), which OPFOR's bot layer reads. It is not stockmp-ai's layer:
  stockmp writes game data, this writes annotation side files.

### 10.2 The bot AI debugger (milestone M6, as soon as AI runs in OPFOR; first for the game's own AI)

A live view of the AI while the game runs: positions, orders, targets, path requests, tactical states, line of
sight, threats, squads.

- **OPFOR side:** a telemetry module in OPFOR's DLL streams AI state over 127.0.0.1 a few times a second (`DESIGN.md`
  5.4: JSON lines over TCP, one frame per update, `{"t": ..., "soldiers": [...], "squads": [...], "events": [...]}`,
  the schema fixed and versioned with the first module): soldier positions and orientation, team, current order and
  goal, target, path request and route, tactical state, perceived threats, squad membership. It starts with what the
  game's own AI exposes, then adds OPFOR's bot layer as it is built.
- **Editor side:** a workspace on the same 3D view, with the live soldiers drawn over the level and its navigation
  data:
  - click a soldier for its state;
  - its current route, line of sight and threat lines;
  - a timeline to scrub back through the last minutes;
  - recording to a file for later, and playing a recording back without the game.
- It also feeds the test harness's in-game tests (bot traversal, stuck detection, squads, vehicles), which are on
  hold with the user's pause of in-game tests (2026-11-20).

### 10.3 The AI behaviour simulator (with OPFOR's bot layer, Goal 3)

Runs OPFOR's bot decision code (behaviour trees or state machines, threat scoring, squad orders, objective
priorities) on simplified maps, without the game. It finds logic flaws cheaply, though not problems with controls,
physics or animation.

- **The rule this brings forward:** OPFOR's bot decision logic is written as an engine-independent library. It
  reaches the world only through an interface: positions, line of sight, paths, objective states, squad messages.
  OPFOR's DLL connects that interface to the game; the simulator connects it to a simplified map. Both run the same
  decision code, so a flaw found in simulation is a flaw in the bots.
- **The simplified map** comes from NavKit's navigation data (route graph, areas), the tactical annotations (10.1),
  and line of sight from collision geometry.
- **Scenarios:** teams, spawns and objectives from the level (or the project's mode layer); scripted or random enemy
  behaviour; many runs faster than real time; results into the test harness. The workspace draws a run as 10.2 draws
  a live game, so one view serves both.
- **Out of scope:** controls, physics, animation, weapon ballistics. Those stay with in-game tests.

## Sources
- `<suite>/bfbc2-map-editor/EDITOR_ARCHITECTURE.md` at f7d5afd6 (the sections named above).
- `<suite>/ROADMAP.md` (the live queue; the editor's Done rows).
