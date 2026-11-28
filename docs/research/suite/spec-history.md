# The specification's history: the plan, what remained, what was left (2026-11-19 to 2026-11-28)

How the suite's specification (`<suite>/spec/`) was planned and grown, round by round, as its index and its coverage
matrix recorded it: the layer plan (round SP1), the "Remaining" list each round filled in at its end, and the
coverage matrix's lists of what was left after each gap pass (SPG to SPG4-rest2 and the later research rounds). The
specification itself, its matrix (section 1) and its verification census (section 4) stay in the suite; the goal is
[../../goals/specification.md](../../goals/specification.md).

**Status:** written (KB2, 2026-11-28). A dated source: its body is frozen. What is still open from these lists goes to
round TK0's task tracker ([../../tasks/spec-task-notes.md](../../tasks/spec-task-notes.md) lists the playtests and
reverse engineering the chapters named).

> Origin: the suite's `spec/README.md` sections "The plan" and "Remaining", and `spec/COVERAGE.md` sections 2, 2c, 2b, 2a and 3, both last changed in commit 55998665 (2026-11-28), taken from suite main f7d5afd6. Moved into the knowledge base in round KB2 (2026-11-28); the suite keeps a pointer in each place. The text is unchanged, its headings one level down; file names are relative to `<suite>/spec/`, and Markdown links in it are the suite's (relative to `<suite>/spec/`).

## Part 1: the index's plan and its "Remaining" list (`spec/README.md`)

### The plan

#### Layer 1 and 2 (round SP1)

Written in this order, the containers and DBX first and deepest: FBRB and resource entries; DBX (binary, types,
references, XML); the data model and registration; terrain, water, collision / Havok; mesh and texture (PC and Xbox
360); shader databases; path data; APT; audio; loc / BIGF / STFS / XISO; cull trees; the rest. What this round left
for later is listed under **Remaining** at the end of this file.

#### Layer 3: engine subsystems (round SP2, then later rounds)

One file per subsystem under `engine/`, each rule tied to `BFBC2Game.exe` evidence (`[exe: ...]`), a play test, or
the suite's reproduction and its tests. Every recorded crash address is a rule in its subsystem's file and a row of
`engine/crashes.md`. Written in round SP2:

1. **Loading** (`loading.md`): the session states of a load, the startup bundle, the level checksum (Md5Buffer,
   0x6EFBC0, its faults 0x6EFCA4 / 0x6EFF8A), partitions and references at load, model groups.
2. **Levels** (`levels.md`): ids, mode levels, the level data at run time, the description's declarations.
3. **Gameplay / modes** (`gameplay.md`): mode layers, Conquest, tickets, Rush stages, Squad Deathmatch, spawns, combat
   areas; DICE's measured conventions from the map editor's placement study, each rule naming its L1 warning rules.
4. **AI / navigation** (`ai.md`): the AI's start, the Kynapse runtime, what bots need.
5. **Rendering** (`rendering.md`): the Direct3D 11 pipeline as round R5 reproduced it.
6. **Audio / voice-over** (`audio.md`): waves, streaming and on-demand rules, the announcer per content set.
7. **Networking / hosting** (`network.md`): the in-process host, the transports and the connection layer, the
   server's listen path, the back-end, the server browser; `network_feasibility.md` studies remote play.
8. **Menus** (`menus.md`): the level catalogue, engine-movie events, movie unload.

Round SPG (the gap pass, `COVERAGE.md`) wrote lighting, weather, effects, weapons, vehicles, materials,
destruction and persistence; round SPG2 the rest of its list: terrain writing, vegetation, the shader translation, the
game module's patch points, animation and characters, decals, the rest of persistence, BF1943 as a source, Onslaught,
the effects' processor chain and streaming. What is left is `COVERAGE.md` section 2.

#### Layer 4: the suite's transformations (grown by each porting round)

One file per transformation under `transforms/`; each rule states a precondition (what the transformation refuses) or
a postcondition (an invariant between input and output) and cites the test that proves it. Started in round SP2 with
pack / unpack, DBX round trips, cull-tree additions, the console conversion, the WW2 rebuild, NavKit, the stock-map AI
layer, map export, install / revert and the editor's project log; each porting round updates the file of the
transformation it changes, or adds one.

### Remaining

Filled in at the end of each round.

**After round SP1** (2026-11-19: 439 rules in 27 files - 250 verified, 48 implemented, 134 observed, 7 inferred;
158 rules without a test; 341 of the suite's 514 test functions cite no rule yet):

- **Formats not specified.** Resource types the suite copies without reading: `AnimTreeInfo`, `OccluderMesh`,
  `IrradianceVolume`, `BinkMemory`, `WeatherSystem`, `ImpulseResponse`, `RagdollResource`; `SootMesh` (converted
  Xbox 360 -> PC by `bc2-convert`, not yet written down); `database.dbmanifest`; EALayer3 streamed audio. The PS3.
- **Tests to tie in.** The `spec:` comment convention is in place but no test carries one yet; the next step is to
  add them to the tests the rules already cite and to write tests for the 158 rules that have none (the observed
  corpus facts first: most can become `game`-tier checks).
- **The biggest open questions** (each file's own section has the rest):
  1. what the level checksum covers and where it is computed; why a registered-but-absent bundle crashes a new level
     but not DICE's (REG / CSUM, `model/registration.md`);
  2. the executable's class schema (field types per class), so that DBX values stop being typed from data
     (TYPE-SCH-1);
  3. the Havok wrapper's part and material hashes and the material-table run form, needed to add parts and
     materials (`formats/havok.md`);
  4. which header fields the game reads at all: FBRB version, flags, size2 and payload length, the DBX header's
     kept word, the RES wrapper's length words (`formats/fbrb.md`, `formats/dbx.md`, `formats/res.md`);
  5. the height field's main-block tail, needed for terrain of a new size (`formats/terrain.md`);
  6. the path data's unexplained header words, A records and the runtime's tile-size choice (`formats/hpd.md`).
- **Layers 3 and 4** as planned above, layer 3 starting with level loading and the checksum (it closes question 1).

**After round SP2** (2026-11-20: 663 rules in 45 files - 359 verified, 55 implemented, 241 observed, 8 inferred;
224 new: layer 3 138 rules in 8 files - 26 verified, 6 implemented, 105 observed, 1 inferred; layer 4 86 rules in 10
files - 82 verified, 2 implemented, 2 observed; REG-NEW-3 corrected to E3c's behaviour; 272 rules without a test, 115
of them new; 335 of the suite's 556 test functions cite no rule):

- **Question 1, narrowed.** The level checksum that faults on bad `Objects` is Md5Buffer (0x6EFBC0), run when a
  level loads (LOAD-CSUM-1). Whether the start-up crash of a wrongly registered level (CSUM-CHK-1, CSUM-CHK-2) is the
  same function run over every registered level, and what it reads of `package.mft` / `bundleManifest`, is still
  open.
- **Layer 3 not written:** physics, streaming, gameplay data (plan above). Menus has four rules; the APT runtime's
  action script is not covered.
- **Layer 3 evidence to strengthen.**
  - Most layer 3 rules are **observed**: the 35 placement conventions of `gameplay.md` (they become tests when round V1
    turns `l1_rules.json` into the editor's checks: each rule already names its L1 IDs); the crash rules (a game-tier
    check per data requirement, as `DbxEdit check` does for LEVEL-OBJ-2, would make them verified).
  - Two crash sites (0x6F2310, a hang; 0x5AC3F0) are known only from the crash reader's symbol table, their data not
    recorded; 0x61084D has no recorded cause and no rule (`engine/crashes.md`).
  - Rendering's per-frame engine values wait for the in-game capture R5 asked for (`engine/rendering.md` Open
    questions); audio's untested points (in-memory voice-over, a streaming flag on in-memory audio, the bank that wins
    for Japanese line names in both banks, server-raised voice-over on the in-process host).
  - Gameplay's open points: capture-zone `Extents` half or full size, `SurroundingGeometry`, whether a spawner's own
    transform is a spawn place, ticket bleed on BF1943's data, aircraft capturing, how PC reads `OnlyTakeableByTeam`
    1 and 2, Onslaught's rules.
- **Layer 4 TODO** (each with the round that next changes it): the shader translation (Xenos -> HLSL, BF1943's
  shaders; the Wake carrier as its oracle); emitter atlases (emitteratlas / effectport); Granny skeleton and animation
  conversion; the menus (`aptgraft`, the HUD patches); the XAS audio encoder as its own transformation (only inside
  `console.md` now); the ledger's adoption of stage-protocol files; NavKit's offline sampling; project versions beyond
  2 (round V1). In-game proofs still open: an exported level loaded in game, the stock-map AI layer played.
- **C++ tests.** OPFOR's DLL rule tests (`src/dll/tests/*_test.cpp`) are `int main()` programs, which `trace.py`
  cannot cite as `[test: ...]`; the network and menu rules cite the DLL code instead.

**After round SPG** (2026-11-22: 933 rules in 54 files - 473 verified, 73 implemented, 357 observed, 30 inferred;
164 new in 8 engine files - 14 verified, 17 implemented, 114 observed, 19 inferred; 421 rules without a test):

- **The coverage matrix** (`COVERAGE.md`): 36 systems; before SPG 15 covered, 13 thin, 8 with no rule; after it 24
  covered, 12 thin, none without rules. Its section 2 is the order of what is left.
- **Closed:** the wrapper's material hash function (MAT-SLOT-1; `formats/havok.md` Open questions).
- **The probes** (`probes/*.py`) measure DICE's data read-only and print counts and ranges; the rules they back are
  **observed**. Turning the stable counts into game-tier checks would make them verified.
- **What only RE or a playtest settles**: the point light chosen per draw and the effects' instance cap (LIGHT-PT-7,
  LIGHT-PT-8), the hit material on plain placed objects (MAT-PEN-3), which weather state the engine starts in
  (RNDR-WTHR-6), irradiance-volume sampling (LIGHT-IRR-3).

**After round SPG2** (2026-11-22: 1,169 rules in 68 files - 521 verified, 115 implemented, 485 observed, 48 inferred;
118 new in 11 files - 22 verified, 42 implemented, 46 observed, 8 inferred; the bot AI round AIS had brought the count
to 1,051 in 59 files before it):

- **New files**: `transforms/terrain_edit.md`, `transforms/shaders.md`, `engine/vegetation.md`, `engine/decals.md`,
  `engine/animation.md`, `engine/module.md`, `engine/onslaught.md`, `engine/streaming.md`, `formats/bf1943.md`;
  `engine/persistence.md` and `engine/effects.md` extended. Two probes (`probes/terrain.py`,
  `probes/effects_chain.py`) and the first game-tier check of probe counts (`core/tests/test_spec_probes.py`, in
  `run_tests.py game`): 14 rules verified by it.
- **Corrected in place** (DICE's 30 terrains contradicted rules written from 3 levels): TERR-VT-3 (the undergrowth
  entry's second field is a string; the suite misreads NAM_MP_003), TERR-VT-4 (sub-terrain maps of 4, 8 or 16; the
  rule-only cells' leftover flag), TERR-VT-7 (flags 2 - 64, a shared tile on 8 terrains), RNDR-TERR-5 (14 of 30 height
  ranges are not 500 m), LIGHT-PT-3 (the game copy's ONS_MP_002 is OPFOR's console port, not Napisal's), SND-STRM-1's
  moved citation.
- **Open, recorded as such**: PERS-SCORE-1 against AI-NEED-5 (settled statically by round AIS-rest, BOT-SCO-3; a
  playtest confirms); the main height-field tail (E7); the material map; the undergrowth numbers; the processor semantics; the mount
  functions.

**After round SPV1** (2026-11-22: 1,269 rules - 749 verified, 127 implemented, 346 observed, 47 inferred; 127 observed
rules verified by game-tier checks, nine of them corrected in place first):

- **The checks**: `rust/bc2-formats/tests/spec_corpus.rs` (DICE's 1,021 bundles in one pass: FBRB, RES, DBX, the
  type system, instances and references, textures, meshes, BIGF) and `core/tests/test_spec_probes.py` (new probes
  `probes/level.py` and `probes/registry.py`; SPG's probes' printed counts for the weapon, vehicle, material,
  destruction, lighting and weather rules). The corpus is DICE's files only (the game copy's bundles dated before
  2013): where a rule's count was the whole game copy's, a `[data: ...]` line now gives DICE's.
- **Corrected** (the data contradicted the wording): FBRB-HDR-10 (the build overlays are stored too), FBRB-DEL-2
  (DICE writes an empty gzip member after a bundle of markers; FbrbTool writes none), TYPE-ATTR-3 (14 namespaces, not
  12), LEVEL-ENV-1 (not one per level: 6 levels have none, 2 have three), WPN-DMG-3 (the SMG automatic row), WPN-AMMO-1
  (pickups), WPN-SWAY-2 (cones; the zoomed minimum), VEH-HP-4 (the chassis states), VEH-MAT-1 (a boat's material).
- **Left**: `COVERAGE.md` section 4 lists every rule still observed with the kind of evidence that would verify it -
  67 more data probes over DICE's files, 23 AI value lists for `ai_corpus.rs`, 24 placement conventions (a re-run
  of the L1 study), 23 half-data / half-RE, 32 on other corpora (Xbox 360, BF1943, OPFOR's builds, research
  scripts), 21 needing the game running, 119 read from the executable, and the 37 Kynapse / NavKit rules (round
  NKG2's files).

**After rounds SPG2-rest3, E4 / E4-rest, PR1b-2-rest2 and NKS-deep part A** (2026-11-23: 1,289 rules in 68 files -
762 verified, 127 implemented, 352 observed, 48 inferred):

- **The bot AI's game state** (SPG2-rest3, `engine/bot_ai.md`): the real ticket and life counters (BOT-GS-4
  corrected), a death costs its team a ticket and a revive gives it back with no AI test (BOT-GS-6, BOT-GS-7), Rush's
  lives, stages and events (BOT-GS-8), the M-COM interaction (BOT-GS-9), the bot object and its senses (BOT-RT-6);
  the mount table's drain (STRM-MNT-3 corrected), dirt only on vehicles (MAT-TEX-20). From the executable: observed
  until a playtest.
- **Gameplay authoring** (E4, E4-rest, `engine/gameplay.md`, `transforms/projectlog.md`): a flag's unit is its own
  (GAME-CQ-11), Rush stage counters count their M-COMs (GAME-RUSH-10), DICE's stage wiring - one base counter per
  stage and a strict enable chain on 30 levels (GAME-RUSH-11), the flag texts' letter scheme with keys A-F in 8
  languages (GAME-CQ-12), DICE's round values per mode and era (GAME-RULES-1).
- **Kynapse's generator settings** (NKS-deep part A, `transforms/kynapse_generation.md` section 9, `formats/hpd.md`,
  `formats/kynapse.md`): read from DICE's settings writer and Kynapse's parameter reader in the executable - the
  graph accuracy plus Kynapse's default radius 0.35 m is the propagation distance and the step-pair gap (KYG-PAR-1,
  verified), DICE's AI/Pathfinding settings mapped to the generator's fields (KYG-PAR-2), the break slope StepMax /
  StepLength = 0.778 (KYG-PAR-3); the HPD header named from the generator's writer (KYN-FILE-2), node ids from 101 per
  sector (KYG-NODE-6), the table times (HPD-TAB-4).
- **Model tools' arithmetic** (PR1b-2-rest2): `decimate` / `shapes` reproduce OpenBLAS's SkylakeX kernels written out,
  so the Rust is deterministic on any CPU and gives the oracle recorded on the development PC (XWW2-MOD-1).
- **Running**: NKG3 (the D sides' slope rule KYG-DF-1, on by the user's ruling with sp_02's dip a named exception),
  SPG3 (settings, input, scripting, dependency graphs) and NET2 (the network layer and a LAN / VLAN / Direct IP /
  local hosting feasibility study).

**After round SPG4** (2026-11-23: 1,420 rules in 85 files - 842 verified, 129 implemented, 391 observed, 58 inferred;
72 new in 13 new files and three extended ones; RES-TYPE-1's table re-pointed):

- **The census** (`CENSUS.md`, `census.json`, `probes/census.py`): DICE's game files as four inventories - 16 kinds
  of file outside the bundles (1,317 files), 37 bundle entry types, 630 DBX instance classes (2,888,042 instances
  with their members), and the executable's 1,900 `typeinfo` records in 22 modules (ENG-TI-1 - 3). Before the round
  6 file kinds, 28 entry types, 304 classes and 19 modules had a rule naming them; after it 13 + 3 out of scope, 37,
  630 and 22. The quick tier's `spec-census` fails on any file kind, entry type, class with 10 or more instances or
  module with no rule and no out-of-scope reason; the game tier re-measures the census and fails when DICE's files
  disagree with `census.json`.
- **Every resource type has a layout**: `OccluderMesh` (OCC), `SootMesh` (SOOT; the PC's 16-byte vertex form the
  console converter refuses), `AnimTreeInfo` (ATREE: the compiler's memory image and its base address),
  `ImpulseResponse` (IR-HDR-1: big-endian `irf1` FFT partitions), `RagdollResource` (HAVOK-RAG-1), `BinkMemory` and
  the out-of-bundle movies (BINK: a RES header with zero lengths), the shader types (SHDB-TYPE-1); `IrradianceVolume`
  and `WeatherSystem` were specified already (LIGHT-IRR-1, WTH-RES-1) and are now linked from RES-TYPE-1. Opaque
  inside, said so: the anim tree's blocks, the occluder's triangle records, the IR partitions' data.
- **The loose files**: the aerial height map (GFILE-AHM-1, read by the flying AI of the one level with
  `HasFlyingAI`), `database.dbmanifest` (DICE's editor database manifest, a copy of the build overlays' entry),
  `dfe` (1,000 opaque bytes nothing names), the patcher's `InstallationData.xml` / `UpdateHistory.log`; DirectX,
  `winui.dll` and `Support` out of scope with reasons.
- **Systems with no file before**: the soldier, squads, the HUD (minimap, markers, spectator, kill cam), the
  campaign (objectives, saves, cutscenes, triggers), text and fonts, sound graphs and voice-over, engine internals,
  and the remaining classes by system (`engine/data_classes.md`). Their rules are the data side - which classes and
  members DICE uses, where, how many - verified by the census; the run-time behaviour behind them is each file's
  open questions.
- **Left (SPG4-rest)**: 1,101 typeinfo records no rule names (`CENSUS.md` section 5, by module: mostly
  `GameSharedResources`' value types and enumerations and `GameDll`'s run-time entities), the semantics behind the
  data-side rules (the controller's states, the squad manager, the kill cam, the sound nodes), and the opaque
  insides listed above.

**After round SPG4-rest** (2026-11-27: 1,571 rules in 90 files; 39 new in four new files and eight extended ones;
ENG-TI-1, HUD-KILL-1, OCC-TRI-1 corrected in place):

- **Every typeinfo record named, with its layout** (`engine/typeinfo/`, `typeinfo.json`, `probes/typeinfo.py`): each
  of the 1,900 records is registered by a static initialiser (RTTI-REG-1) that gives a class its parent and, for a
  data class, its member table; a member is a 24-byte descriptor with its run-time offset (RTTI-MEM-1). The tables
  list every record's parent, size, own members and offsets or values; the quick tier's `spec-typeinfo` keeps them
  current and the game tier re-reads the executable. The census's typeinfo records went from 816 to 1,900 covered.
- **DICE's data against the run-time members** (RTTI-DBX-1, 2): 398 classes the same, 230 with pipeline-only fields
  the game cannot read: the static models' pathfinding switches, the AI's sensing template, the mesh build's
  settings, the sound nodes' names.
- **Which run-time class each data class makes** (RTTI-FAC-1): the factories followed to their constructors, 173
  classes.
- **The run-time behind SPG4's data side**: the controller's nine states, ids and transitions (SOLD-PHYS-2); the
  spawn on a squad mate, its checks and 13 positions (SQD-PLAY-2); the kill cam is the spectate entities gated by
  `Server.KillCam` and hardcore (HUD-KILL-2); the campaign save's `header` and `body` (CAMP-SAVE-1); the sound nodes'
  factories and enumerations (SGR-NODE-2).
- **The opaque insides**: the occluder's per-triangle 192-bit part masks (OCC-TRI-1), the soot's declaration flags and
  part slots (SOOT-FLAG-1, SOOT-SLOT-1), the impulse responses' block-scaled spectra (IR-PART-1).
- **Left (SPG4-rest2)**: `spec/COVERAGE.md` section 2.

## Part 2: what was left, after each gap pass (`spec/COVERAGE.md` sections 2 - 3)

### 2. What is left, in the order the queued rounds need it

Round GM4 (2026-11-27, static only) wrote `engine/eras_n.md` (13 rules: 2 verified by `spec/probes/gamemodes.py`'s new
range and page-bound checks, 6 observed, 5 inferred): every limit on the era count (ERA-N-1), the menu tracker's four
`UIMenuTrackerPage` pages with an era's page k + 2 (ERA-N-2, correcting ERA-SITE-5), the launcher pipe (ERA-N-6), a host
era table and GM2's patch set read from it (ERA-N-8, 9), the labels' contract and a fifth era's 17 sprites (ERA-N-11,
12). Left: battlefield-opfor's use of the launcher pipe, the Store page's writer, the playtests.

Round GM1 (2026-11-27, static only) wrote `engine/eras.md` (21 rules: 8 verified by `spec/probes/gamemodes.py`'s new
patch-range checks, 4 observed, 9 inferred): native eras 2 (`PACIFIC`, `BFBC2143`) and 3 (`BC1`, `BFBC2Beach`), a decision
and GM2 patch for each of the 41 instructions (ERA-SITE-1), the parser / setter changes (ERA-NAT-3 - 5), a
`UISharedConfigAsset` per era chosen at the slot reads (ERA-SITE-3), DICE's four-era main_nav and every movie's
`gameMod` test (ERA-UI-1, 2), the menus' contract (ERA-UI-3), Vietnam's checks kept byte for byte (ERA-LIC-2). Left: the
new-item tracker's tag writer (ERA-SITE-5), the server's mod strings, the Vietnam weapon maps' keys, the playtests.

Round GM0 (2026-11-27, static only) wrote `engine/gamemodes.md` (24 rules: 10 verified by `spec/probes/gamemodes.py`, 8 observed,
5 inferred, 1 implemented). Found: the game mod follows the loaded level's
`MatchmakingModID` (ERA-MOD-2; GAME-MODE-6 corrected: no profile setting), the exe's 26 mode-id compares and the mode-kind
object (GMD-SW-1, GMD-SW-2), the catalogue keyed by ModeID (GMD-CAT-1), the SP / MP-only persistence template
(GMD-PERS-1), the Vietnam patch's half of `UISharedConfigAsset` (ERA-RES-2), and battlefield-opfor's level-parser
detour that forces every level into the active era (ERA-OPF-2). Left: the playtests the file lists, the readers of
`AddToIngameBundleRefs` / `AddToLoaderBundleRefs` and `KickIfLicenseMissing`, the mode-kind objects' virtual functions.

Round SPG2-rest6 (2026-11-27, static only; capstone over a scratch copy of the executable, D3DCompiler's disassembler
over DICE's Dx11 programs in memory) worked SPG2-rest5's list (below). Found:
- the undergrowth sway: every DICE `windParams` vertex program moves x and z by sin(((x + y + z) x 1000 + w.x) x w.y)
  x max(y, 0) x w.z, so `WindScale` is metres of sway per metre of height (VEG-UG-10, verified: 25 of 25 distinct
  Dx11 programs); `UndergrowthMaxHeight` is the height a cell's bounding box reaches above its highest instance, for
  the frustum test and the fade's distance, never read by the generator (VEG-UG-11);
- the mesh evaluator (an entry of `DistributionData`) and the sample-texture one (a texel of the row baked in
  `GradientData`, DICE's 15 all 512 wide: FX-PROC-6); the quad vertex fill 0xB292E0 / 0xB280C0 with the
  transparency's 0.8 m near fade, the alpha levels, the texture frame, the size and the clip-scale lookup (FX-PROC-9;
  0xB27BF0 has no caller); the force vectors (FX-PROC-10: positive `Gravity` pulls down, air resistance never
  reverses); 0xB328C0 is the lifetime step every emitter runs, the mesh spawn 0xB328D0 (FX-PROC-11); FX-PROC-8's size
  corrected (the update's sizes are the bounds');
- each FSCommand case's action: a message to the server, a job for the client's dispatcher, a level load, or a UI
  manager field (MENU-RT-8); the criterion objects are made by the award listener's set-up through the factory
  0x8430E0, seven classes by `CriteriaType` (PERS-AWD-8, verified), and event 0x51 is `StatEvent_Suicide`
  (PERS-AWD-6);
- the anim-tree node header (ATREE-NODE-2), the animation node's fields (ATREE-NODE-3) and each type's fields with u16
  child indices (ATREE-NODE-4, verified on 1,926 trees); block B's cycle distance and angle (ATREE-BLK-5); block C
  is the animation node's five property curves, mode words beside each pointer and its interval count (ATREE-BLK-6).

Rules went from 1,587 to 1,599 (12 new). Left (queued as SPG2-rest7):

1. **Undergrowth**: the Dx9 programs' sway read (counted only); the engine's default `UndergrowthWindSpeed` and
   `UndergrowthMaxHeight` (a settings dump).
2. **Effects**: the particle shaders (the quad from the corner index, the frame lookup, the alpha levels, the clip
   scale); other emittable types through the mesh spawn; the turbulence draws' axes; the caller's per-draw byte and
   vector; who sets the emitter parameters.
3. **Menus**: the server message ids' names and the dispatcher's job numbers (MENU-RT-8).
4. **Persistence**: the factory's two other callers 0x8617B0 / 0x8489A0; whether the 0x51 test's +0xA8 is the player
   or the team.
5. **Anim trees**: the array elements of types 2, 3, 6, 7, 13 and 23, the Selector's group order, the If node's
   expression record, which block C curves are the hands', legs' and `WeaponIkAnimation`, the header's pairs.
6. **Playtests** (paused): as before, plus a suicide and a team kill with the award log (PERS-AWD-6), a `WindScale` 0
   type standing still and a mesh taller than `UndergrowthMaxHeight` culled early (VEG-UG-10, 11), `LocalForce`'s
   sign on a DICE effect (FX-PROC-10).

The list below is SPG4-rest's, as it was.

Round SPG4-rest (2026-11-27, static only; capstone over a scratch copy of the executable, REA not used) worked SPG4's
list (`CENSUS.md` section 5 and the items below). Found:
- every `typeinfo` record's registration (RTTI-REG-1: data classes with their parent, creator and member table,
  run-time classes with their parent, value types and enumerations with their tables) and member descriptor
  (RTTI-MEM-1); the 1,900 records' layouts as tables (`engine/typeinfo/`, 31 rules), so the census's typeinfo
  coverage went from 816 to 1,900 records; ENG-TI-1's table address corrected;
- DICE's data against the run-time members (RTTI-DBX-1, 2): 118 pipeline-only field names, the pathfinding switches
  and the AI's sensing template among them; the factories' run-time classes (RTTI-FAC-1);
- the controller's nine states (SOLD-PHYS-2), spawn on a squad mate (SQD-PLAY-2), the kill cam (HUD-KILL-2;
  HUD-KILL-1's reading withdrawn), the campaign save (CAMP-SAVE-1), the sound nodes' factories and enumerations
  (SGR-NODE-2);
- the occluder's per-triangle part masks (OCC-TRI-1), the soot's flags and part slots (SOOT-FLAG-1, SOOT-SLOT-1), the
  impulse responses' block-scaled spectra (IR-PART-1). AnimTreeInfo's blocks stay as SPG2-rest5's ATREE-* left them.

Rules went from 1,532 to 1,571 (39 new). Left (queued as SPG4-rest2):

1. **Run-time**: the sound nodes' evaluation (SGR-NODE-2); the controller's Jump entry and InAir / Falling exits
   (SOLD-PHYS-2); `MaxPlayersPerSquad`'s and `SquadSpawnRadius`' readers and the a != b spawn form (SQD-PLAY-2); the
   kill cam's client camera (HUD-KILL-2); the save body's objects and its restore (CAMP-SAVE-1).
2. **Factories**: the 22 component and 16 order factories RTTI-FAC-1 did not resolve, the client's bangers.
3. **Resources**: the occluder's fourth vertex word's consumer; the soot's second mask and box use; the impulse
   responses' reader on PC.
4. **Playtests** (paused): spawn on a mate prone on a ledge, in a full vehicle, outside the combat area, twice in a
   row (SQD-PLAY-2); a hardcore server with `Server.KillCam` on and off (HUD-KILL-2); a parachute closing into
   falling (SOLD-PHYS-2); a save and its reload (CAMP-SAVE-1); and every playtest SPG3-rest listed below.

The list below is SPG3-rest's, as it was.

Round SPG3-rest (2026-11-27, static only; REA's Ghidra provider timed out on the executable, so capstone over a
scratch copy) worked SPG3's list below (its items 1, 2 and 4; item 3, the WW2 rebuild's step items, is round OR7's).
Found:
- `GameSettings.bin`: 11 typed lists, one per category, of the settings that are not user-exposed (SET-BIN-1); the
  parsers on bad values: a number that does not parse becomes 0, an empty value keeps the default, an unknown
  `DxVersion` selects no renderer (SET-PARSE-1);
- no `-<Object>.<Field>` option: the argument list is asked only for fixed names, and the settings registry's own
  `<Object>.<Field> <value>` text path is never reached (SET-CLI-2);
- the sliders: `Sensitivity0` - `2` are the mouse's sensitivity, yaw factor and pitch factor; the switches' settings
  (INP-SET-2);
- the game setting entity inverts every player's vertical look over the network; the console command entity does
  nothing (SCR-CMD-2); of the 107 classes DICE's graphs do not use, 45 have no factory and make nothing, 62 do, with
  their input events (SCR-EVT-3); the debug document server is never made (SCR-DEV-2);
- the references inside resources: mesh sets, shader databases, Flash movies, terrain and water visuals, and the
  voice-over waves by composition from the line banks (XDEP-RES-2).

Rules went from 1,524 to 1,532 (8 new). Left:

1. **Settings**: what the renderer does with `SelectedRenderer_None`; a damaged `.bin` (a count past the end); what
   else writes `Scheme0Sensitivity`.
2. **Scripting**: the factories SCR-EVT-3 did not follow to a handler (lights, emitters, meshes, bangers,
   `WeaponCallback`); five unnamed event hashes; the events the classes raise; the unused classes' fields.
3. **Asset graph**: the 70 voice-over waves no bank names; the resources' unresolved names (mostly their own).
4. **Playtests** (paused): a level with a game setting entity sending `ChangeSetting`; a `GameSettings.ini` with a
   word for a number (expected: 0) and an unknown `DxVersion`.

The list below is SPG2-rest5's, as it was.

Round SPG2-rest5 (2026-11-27, static only) worked SPG2-rest4's list below. Found:
- the render settings that scale the undergrowth, traced from `VisualTerrainSettings` to their use (density,
  view distance and its fade, the cell grid, the capacity: VEG-UG-8); `WindScale` is the third value of the
  undergrowth shader's `windParams` with the clock and `UndergrowthWindSpeed`; the second flag byte has no reader
  (VEG-UG-9);
- every particle evaluator but mesh and sample texture (FX-PROC-6: the polynomial operator's operands run from the
  linear term up, the reverse of the polynomial's); the inputs (FX-PROC-7: only `EfNormTime` is used, DICE's 40
  `EfVelocity` processors are turbulences without an evaluator, `EmitterParameter` picks one of the particle's four
  parameters); the particle record and what the spawn and force processors write (FX-PROC-8);
- the loading screen's root is the level's game mode's `LoaderName`, the HUD's its `HudRootName` (MENU-LOAD-2); the
  screens' FSCommand handlers and the shared one, 4 of 133 commands answered by nothing (MENU-RT-7); no code sets an
  event's delay (MENU-EVT-5);
- criteria resets by `CriteriaType` (PERS-AWD-6); every award code's `<Code>_00` / `_01` is a `Final` value template
  (PERS-AWD-7);
- the 26 anim-tree node types by the executable's own names (ATREE-NODE-1); blocks B and C hold one entry per
  animation node, B's first float its length, the node's +0x20 its index (ATREE-BLK-4).

Rules went from 1,506 to 1,518. Left (queued as SPG2-rest6):

1. **Undergrowth**: the shaders' use of `windParams`; `UndergrowthMaxHeight`'s use.
2. **Effects**: the mesh and sample-texture evaluators; the colour, transparency, alpha, texture-coordinate and
   clip-scale processors (the vertex fill 0xB27BF0 / 0xB280C0); the mesh particles' update 0xB328C0; the force
   vectors' set-up.
3. **Menus**: what each FSCommand handler case does.
4. **Persistence**: who makes the criterion objects; the event 0x51; OPFOR's PERS-SCORE-2 fix (an OPFOR round).
5. **Anim trees**: the node records' fields; block C's words beside its pointers.
6. **Playtests** (paused): as before, plus a save with an award (PERS-AWD-7) and a burst of one menu event
   (MENU-EVT-5).

The list below is SPG2-rest4's, as it was.

Round SPG2-rest4 (2026-11-23, static only) worked SPG2-rest3's items 1 and 3 below (the list after it is kept as it
was). Found:
- the undergrowth entry's loader: the factory 0xA2F440 and the loader 0xA2BA20, not the type's registration 0x1375A20,
  which has no factory. The 12 numbers are named by the code that uses them and verified against DICE's data
  (VEG-UG-5); the generator's formulas are VEG-UG-7;
- the particle evaluators' dispatch and the polynomial: c.x t^3 + c.y t^2 + c.z t + c.w, clamped, then scaled
  (FX-PROC-5);
- the FSCommand callback's ten own commands, checked by the menus probe (MENU-RT-6), and the event queue's drain:
  once a frame, with delayed events deduplicated (MENU-EVT-4; MENU-EVT-2's "target movie" corrected);
- the award listener and where a finished award is written: `<Code>_00` / `_01` stats (PERS-AWD-5);
- why the career save has no kills: the scoring record's stats pointer, which only EA's answer sets (PERS-SCORE-2);
  the fix is OPFOR's;
- the compiled anim tree's three blocks from the loader's relocation walkers, verified on all 1,926 trees
  (ATREE-BLK-1 to 3).

Rules went from 1,468 to 1,477. Left (queued as SPG2-rest5):

1. **Undergrowth**: `WindScale` and the second flag byte (no reader in the terrain module); which render settings
   scale density and view distance.
2. **Effects**: the other evaluators (box, random, sphere, rotate vector, colour interpolation), the polynomial
   operator, what each processor does with its value, the `EfVelocity` path.
3. **Menus**: the loading screens' root names (the screen classes' root-name slot; the main menu's is 0x753660);
   who sets an event's delay; the screens' FSCommand handlers (vtable +0x30).
4. **Persistence**: OPFOR's fix for PERS-SCORE-2 (attach the filled stats with 0x866240) and its playtest; the
   criteria classes; whether `<Code>_00` names are in DICE's `Final` templates.
5. **Anim trees**: the 26 node types' meanings and fields; block B's words and block C's records beyond their
   pointers.
6. **Playtests** (paused): as SPG2-rest3's item 4, plus a save with kills after the PERS-SCORE-2 fix.

Round SPG4 (2026-11-23) made the spec's coverage measurable: `spec/CENSUS.md` (generated by `spec/probes/census.py`)
lists everything in DICE's game files - 16 file kinds outside the bundles, 37 bundle entry types, 630 DBX classes,
1,900 typeinfo records in 22 modules - with the rules that cover each, and the quick tier's `spec-census` fails when
a file kind, entry type, class (10+ instances) or module has none. Before: 6 / 16 file kinds, 28 / 37 entry types,
304 / 630 classes, 19 / 22 modules; after: 13 + 3 out of scope, 37, 630, 22 (the ten rows above the totals). Left for
SPG4-rest, by value: the 1,101 typeinfo records no rule names (CENSUS.md section 5: `GameSharedResources`' value types
and enumerations, `GameDll`'s run-time entities), then the run-time semantics behind the new data-side rules (each new
file's open questions: the character controller, the squad manager, the kill cam, the sound nodes, the save file), then
the opaque insides of OccluderMesh's triangle records, AnimTreeInfo's blocks and the impulse responses' partitions.


Round NET2 (2026-11-23, static only) extended `engine/network.md` from 9 to 25 rules (23 observed, 2 inferred) and
wrote `engine/network_feasibility.md`, a study of locally hosted play, Direct IP, VLAN and LAN with no rules of its
own. Left for networking, in its order: one diagnostic run with the socket transport to settle why the in-process
server never listened, its port defaults and `Network.Version` (network.md's open questions); then, if the user takes
remote play up, the listen server and Direct IP as one milestone (the study's sections 4 and 5). Statically still
open: transport 2's path, the server's compare sites for the version, title and level digest, and whether Plasma's
GameManager is ever created on PC.
Round SPG3 (2026-11-23) added the four systems above (section 1's last rows); what it left is in the four files' open
questions and here:

1. **Settings**: `GameSettings.bin`'s layout; the parsers' behaviour on a bad value; whether `-<Object>.<Field>` sets
   the engine settings (SET-CLI-1); which slider writes `Sensitivity0` - `Sensitivity2` (INP-SET-1). The first two
   need a test start with copies of the files (paused).
2. **Scripting**: the handlers of `GameSettingEntityData` and `ConsoleCommandEntityData` and the events of the 107
   entity classes DICE's graphs do not use (SCR-EVT-2, SCR-CMD-1); whether the debug document server starts.
3. **Step graph**: the read-before-write steps are fixed (XDEP-STEP-3, round WW2-ORD1), the inputs no step writes
   are declared and the oracle regenerated (XDEP-STEP-5 / -6, round WW2-ORC1), and the rebuild runs as a step graph
   (XDEP-STEP-8 - 10, round OR7); the install plan's porting is a rebuild step (XDEP-STEP-5, round OR15). Left:
   the levels' vegetation staging, still the plan's; the reads the hook cannot see, which are declared by hand
   (`READS`); the stale records of renamed steps.
4. **Asset graph**: references held inside resources (mesh sets' shader names, shader databases' texture names, the
   VO tables' waves), which the string-table listing does not see (XDEP-RES-1).

The rest of this section is SPG2-rest3's list, as it was.

Round SPG2-rest3 (2026-11-22, with AIS-rest2's static half) worked section 2c's item 3 and bot_ai.md's RE list; section
2c keeps SPG2-rest2's list as it was. Found: the ticket counter's and the life counter's state and what moves them
(BOT-GS-6, BOT-GS-8: a bot's death costs a ticket or a life; the Rush stage is the defenders' bases left), the death
and revive messages (BOT-GS-7), the mode classes corrected (BOT-GS-4), the bot object and its senses (BOT-RT-6), who
drains the mount table (STRM-MNT-3, its record's fields named and corrected), which entities run the dirt build-up
(MAT-TEX-20: client vehicles only). Left:

1. **Terrain, in game** (as 2c item 1) and **the undergrowth entry's parser**: not in `VisualTerrain`'s 19 slots
   (VEG-UG-6); next the resource factory registered with the type at 0x1375A20. VEG-UG-5 stays inferred.
2. **Bot AI, static**: the combat fire site (bot_ai.md RE item 8: narrowed to `BehaviourFire`'s action object at
   +0x10), the M-COM's armed state (BOT-GS-9, item 3), the bot's unnamed parts (item 4).
3. **RE not reached this round**: the particle update (FX-PROC-4: 0x11DD76A is the C runtime's `toupper`; the other
   switches of 36+ cases are not all read), the award listener classes and where a finished award is written
   (PERS-AWD-4), why the career save drops the round's kills (PERS-SCORE-1), the Flash loading roots, the menus' event
   queue and FSCommand callback (MENU-LOAD-1), the compiled anim tree's layout (ANIM-TREE-3).
4. **Playtests**: bot_ai.md's plan grew steps 8 - 10 (tickets, Rush lives and stages, the fire behaviour's action
   object); the rest as 2c item 4.

### 2c. What was left after SPG2-rest2 (kept as written)

Round SPG2-rest2 (2026-11-22) did section 2b's items 3 (in part) and 4 and wrote item 1's playtest plan; section 2b keeps
SPG2-rest's list as it was. Left (queued as SPG2-rest3):

1. **Terrain, in game**: the plan is written (`transforms/terrain_edit.md` section 5: depth map, stale and synthetic
   lower envelope and min / max tree, material sampling, collision, a new level); it waits on in-game tests. The
   suite's height-field readers still split the tail the old way (`Tail::Sections`): E7 reads the four parts.
2. **The undergrowth loader**: not found (VEG-UG-6: the type's offsets lead nowhere, the run-time keeps its own
   layout); next the `VisualTerrain` class's 19 slots (vtable 0x144FCF0) for the entry's parser. VEG-UG-5 stays
   inferred.
3. **RE still needed**: the particle update (FX-PROC-4 has the enums and fields, not the formulas); who drains the
   mount table (STRM-MNT-3); the award listener classes and where a finished award is written (PERS-AWD-4), why the
   career save drops the round's kills (PERS-SCORE-1); which entities run the dirt build-up (MAT-TEX-20); the Flash
   loading roots (MENU-LOAD-1 rules out the level description), the event queue and FSCommand callback; the compiled
   anim tree's layout (ANIM-TREE-3).
4. **Playtests found by this round's reading**: ONS-CAP-3's patch for "defenders cannot retake"; bots alone on a flag
   (BOT-GS-5); a RenderDoc capture of a vehicle before and after Mud (MAT-TEX-20); the kill probe (PERS-SCORE-1).

### 2b. What was left after SPG2-rest (kept as written)

Round SPG2-rest (2026-11-22) did section 2a's items 1 - 2, 4 and 5 and part of 3 (the undergrowth fields); section 2a
keeps SPG2's list as it was. Left:

1. **Terrain, in game**: E5's and E7's rules are written down to the bytes, but no edited terrain has been loaded:
   what the engine does with the depth map's values (TERR-HF-9) and a stale or synthetic lower envelope (TERR-HF-11),
   and how it samples the material map (TEDIT-MM-1), wait on a playtest; what reads the height field for collision.
   The suite's height-field readers still split the tail the old way (`Tail::Sections`): the round that writes main
   blocks (E7) reads the four parts.
2. **The undergrowth loader** (VEG-UG-5 is matched by data): the order inside the two-float scales and the two closing
   flags.
3. **RE still needed**: the emitter processors' semantics (FX-PROC-2), the mount functions (STRM-MNT-1), the
   `OnlyTakeableByTeam` reader (ONS-CAP-1), the award evaluator and whether bots' deaths are scored (PERS-SCORE-1
   against AI-NEED-5: a kill-probe playtest), the compiled anim tree's layout (ANIM-TREE-3); run-time dirt build-up
   (MAT-TEX-6, MAT-TEX-7: a capture); the menus' loading roots, event queue and FSCommand callback (engine/menus.md
   Open questions).
4. **Readers that keep the one-byte undergrowth reading**: `bc2-convert`'s visual-terrain walk and console-convert's
   `terrain.py` (Xbox and BF1943 inputs, whose second strings are all empty); a fix with the round that next touches
   them.
5. **Probes still printing only**: none of the probes' rules is observed for want of a check any more; the rules still
   observed rest on counts no check holds (per-class ranges in the weapon and vehicle outputs) or on the executable.

### 2a. What was left after SPG2 (kept as written)

1. **Terrain for E7**: the main block's tail (TERR-HF-4) and the material map's encoding (TEDIT-MM-1); what reads the
   height field for collision (TEDIT open questions). E5's sculpt and paint rules are in place; every one waits on a
   playtest of an edited terrain.
2. **The suite's undergrowth reader** misreads NAM_MP_003's visual terrain (VEG-UG-2): a reader fix for the round that
   next touches `bc2-render/src/terrain.rs` (QW-sized).
3. **RE still needed**: the undergrowth numbers' meanings (VEG-UG-3), the emitter processors' semantics (FX-PROC-2),
   the mount functions (STRM-MNT-1), the `OnlyTakeableByTeam` reader (ONS-CAP-1), the award evaluator (whether bots'
   deaths are scored was settled statically by AIS-rest, BOT-SCO-3; a kill-probe playtest confirms), the compiled anim tree's layout
   (ANIM-TREE-3).
4. **Grime / camouflage** (MAT-TEX) and **the menus' action-script runtime** stay thin.
5. **More probe counts as checks**: SPG's five probes (lighting, weapons, vehicles, materials, destruction) still back
   observed rules only; their stable counts can join `test_spec_probes.py` the same way.

### 3. What was left after SPG (kept as written)

1. **Terrain writer rules** (for E5, E7): the height field's main-block tail (TERR open questions), patch-map and mask
   atlas writing, the destruction layer when terrain is sculpted; the paint layer's ratio rule is LIGHT-BAKE-6.
2. **Vegetation** (`engine/vegetation.md`, for E6): `TreeMeshSet` levels and billboards (beyond MSET-PART-2), the
   undergrowth system (`MiddlegrowthModelEntityData`, the undergrowth cache, the terrain undergrowth masks), tree
   bangers (DSTR), DICE's densities per level measured over the stock levels.
3. **The shader translation** (`transforms/shaders.md`, for the Dx9 port and the weapon / soldier translation): the
   binding table's ids, the program key's mesh kind and layout GUID rule, the fetch-format match, the D3D9
   multiply rule, alpha test, the Wake carrier as its oracle (all in OPFOR's notes as prose today).
4. **The game module's patch points** (`engine/module.md`): one row per hook or patch (address, original bytes, what
   it changes, the rule it serves), from `src/dll`'s constants; the crashes index gets the rows it lacks.
5. **Animation and characters** (`engine/animation.md`): compiled anim trees (`AnimTreeInfo` and its baked hand IK),
   skeletons and kinds, AimAnimation use, soldiers and kits as DBX classes (`bfo:docs/plans/opfor/WW2_KITS.md`).
6. **Decals and roads**: the baked road strips and decal entries (RNDR-TERR-4), impact decals per material (MAT-FX).
7. **Persistence, the rest**: `Persistence/*.dbx` (unlock tree, ranks, awards) as classes, the stats keys, then
   BF1943's award rules for the Pacific War career.
8. **BF1943 as a source** (`formats/bf1943.md`): its bundles and levels, the class differences DICE resolved, what
   DICE already ships of BF1943 in BFBC2 (`objects/weapons/handheld/beach/`, the 8 campaign vehicles).
9. **Xbox Onslaught** (`engine/onslaught.md`): the mode's rules (waves, checkpoints, the four levels), the DLC's
   content list against the PC Package port (WX1: the port lacks the night lamps, moon and night ambience).
10. **Effects' processor chain** (FX-CLS-1): the `Emitter.*Data` classes, if the editor previews particles.
11. **Streaming**: the mount order and precedence of `async`, `streaming_*` and `ondemand_*` bundles.


## Sources
- `<suite>/spec/README.md` and `<suite>/spec/COVERAGE.md` at f7d5afd6.
- `<suite>/rust/BENCHMARKS.md` (one section per round named here).
