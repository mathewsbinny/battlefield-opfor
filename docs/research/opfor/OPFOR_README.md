# Project OPFOR BFBC2

> **KB1 (2026-11-28):** partly stale; a dated source, not current truth. This is project-opfor-bfbc2's README body
> as of 2026-11-27. Since then DOC1 replaced that README with a short one and deleted the documents it lists under
> "Documentation" (they live in this KB), moved `research\notes` and the RE references to the private repository,
> and OR15 retired `opforcore\ledger.py` for the suite's Rust ledger. Current truth:
> [project-opfor-bfbc2.md](../../architecture/project-opfor-bfbc2.md); the goals and status: [../goals/README.md](../../goals/README.md).

> **KB3 (2026-11-28):** project-opfor-bfbc2's DOC1 is merged (b588d81); the eight decompiler-derived documents it left
> out of the KB now have cleaned public versions in [clean/](clean/README.md) (KB4). hk1 (**pending**) removes
> battlefield-opfor's `dinput8.dll` pass-through. Current truth:
> [project-opfor-bfbc2.md](../../architecture/project-opfor-bfbc2.md).

> Origin: project-opfor-bfbc2 `README.md`, last changed in commit 987f669 2026-11-27, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Mod project for Battlefield: Bad Company 2 (PC client build 795745): a standalone client with the
real main menu and offline multiplayer in a single process, with no outbound network traffic. Later
goals: controller support with aim assist, multiplayer bots, vehicle AI. Scope: all base maps and
modes, including the Vietnam DLC.

The client in `game\` is a copy of the base game without Project Rome's files, so it keeps working
even if the original install is removed. The original install is never modified (starting it still
gives Project Rome), and OPFOR keeps its own settings, registry key and single-instance lock, so both
can run at the same time.

## Layout

```
OPFOR BFBC2.exe      launcher – starts game\BFBC2Game.exe
game\                standalone client (copy of the base game, made by setup_game.bat)
  dinput8.dll        OPFOR core – loaded by Windows in place of a system/Rome dinput8
  opfor.ini          core settings ([paths], [dev], [patches], [stats], [modekeys], [debug], [input], [pad_aim])
  opfor_console_aimer.ini   console aim tuning, imported from the user's Xbox data (not shipped)
  maps.ini           map/mode names for the Ad-Hoc Matches list
  profile.ini        Player Profile (name, clan tag), [unlocks] options, [redeemed] promo codes
  stats.txt          local stats
  logs\opfor.log     core log
<Documents>\Project OPFOR\BFBC2\   OPFOR's game settings, key bindings, screenshots
src\                 core (dll\), launcher, menu patches (menus\), tools (tools\; controller import in tools\controller\)
research\            reverse-engineering workspace and research documents
setup_game.bat       copies the base game into game\ (skips Rome/Nexus files)
build.bat            builds the core into game\ and OPFOR BFBC2.exe (32-bit, Visual Studio 2026)
build_menus.bat      builds the tools and the patched menu bundle from original\ + src\menus\
```

The modding tools OPFOR uses and publishes separately are in the **BFBC2 Tool Suite**, one Git repository,
`bfbc2-tool-suite\`, next to this folder (`<Toolkit>` below = `<projects>\`, the folder that holds
both; another location: set `OPFOR_TOOLKIT`):
- `bfbc2-auto-navkit\`: BC2 NavKit, the AI navigation-data generator;
- `bfbc2-dbx-tools\`, `bfbc2-fbrb-tool\` and `bfbc2-console-readers\` (with `apt.py`, the APT menu reader);
- the suite's own tools: the map editor (`bin\bfbc2-editor.exe`; it replaced the Map Inspector, retired
  2026-11-20, and the Navigation Studio, whose views and edits are its AI workspace since 2026-11-20), `bfbc2.exe leveldiff` (LevelDiff's command line; its Diff panel in the editor), test harness (`harness.py`, with the crash reader
  and `exeref.py`), the stock-MP AI layer (`bfbc2-stockmp-ai`), the menu tools (`aptcheck`, `aptrefs`, `bc2loc`),
  and more planned (see `bfbc2-tool-suite\README.md` and `DESIGN.md`);
- the suite's Rust core and its command-line binary `bin\bfbc2.exe` (most tools' command lines as subcommands:
  `bfbc2.exe fbrbtool`, `aptcheck`, `culltree`, `stockmp` ...). Get both with `python rust\build_native.py
  --download` in the suite (no Rust needed), or build them. OPFOR's scripts run `bfbc2.exe` when it is there and
  the tool's Python otherwise (`BFBC2_CLI_PYTHON=1` asks for the Python); the Rust core itself is required since
  2026-11-18.

`build_menus.bat` needs it.

## Build, test and install

```
setup_game.bat ["C:\path\to\Battlefield Bad Company 2"] [/force]    the base game into game\
build.bat                                                           the core and the launcher
build_menus.bat                                                     the tools and the patched menu bundles
import_onslaught.bat ["C:\path\to\BFBC2 Napisal"] [--force-napisal] Napisal's Onslaught maps and their bot fixes
```

Two refusals protect what is installed (2026-11-09, Python code audit C1 and M15):
- `setup_game.bat` refuses an existing game copy unless given `/force`. Copying over it would put the stock shared
  files back under OPFOR's installs and leave their backups and records behind, so revert the installs first.
- `import_onslaught.bat` refuses a level that is console-ported already. Napisal's bundles would be mixed into the
  port and break every console stage's revert. `--force-napisal` imports it anyway, and the port must then be built
  again (`ONSLAUGHT_PROCEDURE.md`, step 1).

**The install ledger (round DF2).** Every tool that writes `game\` - the Onslaught stages, the Pacific War install
and menu mode, the map export's install, the import scripts, and the suite's NavKit and stock-MP - records its writes
in `game\opfor\ledger`: one owner per tool and level, the file before each install kept once (DICE's original among
them), every write atomic and journalled (an interrupted one is rolled back by the next run), a revert refused in
plain words while a later install was built on it. A game copy with the older backup markers
(`*.opfor-<stage>-orig`, `*.opfor-last`, `*-applied`) is migrated once, keeping every original:
`python src\tools\opforcore\migrate.py` shows the plan, `--apply` migrates (`DEVELOPMENT_NOTES.md` section 3, "The
install model"). `python src\tools\opforcore\stages.py status` lists what is installed.

**Turning mods on and off (the suite's mod manager, round MM1, 2026-11-22).** `bfbc2 mods` (the suite's
`bin\bfbc2.exe`; also the hub's Mods tab) works on the same ledger: `list` and `status` show what is installed,
`disable <mod>` takes one mod out and keeps its files staged in `game\opfor\mods`, `enable <mod>` puts them back byte
for byte with their write times (no rebuild), and `restore-original <file> | --all` gives DICE's files back while
keeping the installs. The mods: `ww2` (the Pacific War), `pacific-menus`, `vietnam`, `onslaught` or
`onslaught:<level>`, `mapedit`, `navkit:<level>`, `stockmp:<level>`, `base`. Mods built on the one being disabled
are named and taken with it only after `--yes`; `verify` checks every file the ledger holds, and an interrupted
operation is finished by the next command or by `resume`. Proved on scratch copies of the game files; not yet run
against a real install.

**Tests.** No pytest is needed, and no test writes into `game\`:
- `python src\tools\tests\run_tests.py [quick] [-k name]` runs the WW2, Onslaught, map-export install and testrun
  tools and the .bat scripts on fake game copies, plus ruff and mypy over `src\tools` (`test_lint.py`,
  `test_types.py`: every folder free of mypy errors, no baseline); `quick` leaves out the slow
  .bat runs.
- `python src\tools\opforcore\tests\run_tests.py [quick] [-k name]` runs the shared-file ledger's tests. Its `REAL`
  tests read the game copy; in a worktree, set `OPFOR_TEST_GAME` to the main checkout's `game\`.
- `src\dll\tests\run_tests.bat [scratch folder]` runs the core's pure logic, built with `build.bat`'s flags. A warning
  counts as a failure.

The suite has its own runner (`bfbc2-tool-suite\README.md`, "Tests"). Details: `DEVELOPMENT_NOTES.md` section 3,
"Tests".

**WW2 (Pacific War) build and install**, from `src\tools\ww2`:
1. `python rebuild_all.py` runs every WW2 build into `work\ww2`, in dependency order, and hashes the outputs. It has
   `--list`, `--from <step>` and `--hash`, and keeps its logs in `work\ww2\_rebuild\`. It installs nothing.
   `--changed` runs only the steps whose code, inputs or outputs changed since they last ran: every run records what
   each step read and wrote (`stepstamps.py`, `work\ww2\_rebuild\track\`), and a step whose rerun gives the same
   files does not rerun the steps after it. `--changed --dry` says which steps would run and why. The records
   include the files the suite's Rust core reads and writes (bundles read through `fbrb.read`, in-process DbxEdit /
   FbrbTool) and the paths a step only tested for. One rebuild runs at a time: a second one (also from a worktree
   that shares `work\`) is refused with who holds `work\ww2\_rebuild\rebuild.lock`. The other WW2 levels' builds run
   side by side (`--jobs <n>`, default 2 - a level build peaks at ~3 GB; `--jobs 1` one after another). After the hashes it says how they compare
   with the committed oracle; `--verify` (or `python src\tools\tests\compare_oracle.py`) checks a rebuild against
   it, and `compare_oracle.py --install` checks the staging of `wake_install.py --plan` against the install oracle
   (both in `src\tools\tests\data`: digests only).
   Its final `fidelity_checks.py` step rejects known flag, AA, water, overlay and emitter-atlas regressions directly
   in the generated outputs before hashes are recorded. It can also be run independently.
2. `qa_checks.py` runs after the steps and hashes, comparing the build and previous install staging with its
   baseline. `--no-qa` skips this baseline comparison; the producer fidelity gate still runs.
3. `python wake_install.py --plan` builds into `work\ww2\install` and reports, changing nothing. `--apply` builds and
   checks everything first (the model group check, the backups), then copies, patches and registers the level last;
   `--revert` undoes it. A failed check exits 1. Since round OR1 ("OPFOR in Rust", stage 1) the build stays here and
   the install runs in the suite's `bin\bfbc2.exe` (`bfbc2 install`, crate `bc2-install`): `wake_install.py` writes
   the install plan (`work\ww2\_rebuild\install_plan.json`) and calls it, so the suite's Rust core must be built
   (`python rust\build_native.py` in the suite). The install takes the rebuild's lock too: it does not start while a
   rebuild or another install runs (exit 3).

**Map editor exports** (the suite's map editor, rounds E3-E3d, 2026-11-18 / 19): a level the editor exported
(the suite's `mapexport build`: any map, as BFBC1, BFBC2, Vietnam or WW2, in Conquest, Rush, Squad Rush or Squad
Deathmatch) installs into `game\` as a new multiplayer level, from `src\tools\mapedit` (the editor's Export window
runs the same lines: Install... / Uninstall...):
- `python mapedit_install.py --plan <stage>` checks the stage (the suite's `mapexport check` rules) and builds what
  the install would write into `work\mapedit`, printing every change; nothing in `game\` changes.
- `--apply <stage>` installs it (the level's bundles; startup-00, overlay-00 and ondemand_awards-00 for its name and
  pictures; `maps.ini`; `package.mft` and `bundleManifest` last); `--revert <LEVEL>` / `--revert-all` take it out,
  every shared file back as it was before; `--status` lists the installed exports. `--check-game <folder>` checks a
  stage against one game copy while installing into another (a scratch copy). A stock level is never replaced.
- Since the suite's round OR6 the install runs in the suite's `bin\bfbc2.exe` (`bfbc2 install mapedit`; `python
  rust\build_native.py` in the suite builds it): this script passes its options on. A kill part way is finished by
  running the same command again.

Exports are built and checked offline, not yet tested in game: in-game tests are paused by the user (2026-11-20).

## Status

Each entry is dated where it changed (the list began on 2026-10-31; the newest change is 2026-11-23).

- Tooling (2026-11-22 / 23): the WW2 build's shader merging and the shader levels' scans run in the suite's Rust core
  (rounds OR3a, OR3b); its sounds are decoded in Rust, so no step runs ffmpeg (PR1b-1c: the WW2 oracles re-recorded
  for sounds from ffmpeg's deterministic C path, the old ones archived); a full rebuild takes about 15 minutes, every
  change still proved against the oracle (7,945 files since WW2-ORC1 regenerated it from a seeded-empty rebuild; 10,852
  before, with files no step writes any more) and the install oracle (21,149 files). The suite's mod manager
  turns each mod on and off (above).

- Standalone client, launcher, real main menu without Project Rome.
- Network guard: the client sends nothing off the PC (loopback only, DNS/WinHTTP/ICMP blocked).
- Offline multiplayer in the same process (`hostMultiplayerLocal` + in-memory transport), with full
  multiplayer rules (teams, kits, spawn screen, objectives, vehicles).
- Menus: "Offline Matches" (stock Play Now panel), "Ad-Hoc Matches" (all maps and modes from the
  game's catalogue, filled on opening - user-tested; Onslaught rows show the mode "ONSLAUGHT"), "Player Profile" (name and clan
  tag, also shown on the scoreboard), offline Redeem Code (the five public promo codes), Leaderboards and the
  Friends tab / Friend Requests box removed. Vietnam: for owners of the DLC, `[patches] vietnam=1` opens the
  Vietnam game mod without EA's sign-in and unlocks the Vietnam licence's weapons (premium items such as SPECACT
  stay locked); on by default since 2026-11-22 (a missing key counts as on; `vietnam=0` turns it off). Onslaught in the Offline Matches list (2026-10-24), with its own mode picture: the console's, imported
  at build time from the user's Xbox 360 Update #3 package when present, else a look-alike made of the PC menu's own
  artwork (`build_menus.bat`: the suite's `bfbc2 menuart onslaught`); shown in game (user-tested 2026-10-24; its light
  haze since made transparent, like the other mode pictures).
- Progression unlocks from local stats, optional `[unlocks] all_progression=1`; local stats
  recording (round test pending).
- Weapons & Gadgets and My Stats (Your Stats, Vehicle Stats) filled offline from the local stats and the game's own
  unlock tree (2026-10-26, play test pending; `[stats] mock=1` adds demonstration numbers for what the local stats do
  not have yet). Awards and Dog Tags still empty offline.
- User data separated from the base game (Documents folder, registry, single-instance mutex).
- Bots groundwork: Phase 0 research for controllers and bots is complete. BC2 NavKit, OPFOR's own
  replacement for the licence-locked Kynapse generator, reads and rewrites the game's
  `pathdata.hpd` exactly and generates complete path data for all 13 campaign levels.
  - **The goal now:** 100 % of DICE's content (not bytes).
  - **Measured by content:** baseline A (2026-10-15) reproduced 98 % of DICE's walkable ground but marked
    37 % more ground walkable, with different areas and routes. Since then (2026-10-16 to 10-19) the water
    rule, DICE's area-division rule, the bound to DICE's extent, symmetric portals, soldiers left out of the
    sampled ground, DICE's area height ranges and a headroom rule brought SP_004_B to: 98 % of DICE's
    ground, 8 % extra, area boundaries 99 % precise / 94 % found, the same 40 sectors, every portal two-way,
    97.8 % of the AI's order positions covered. Details: NavKit's README and spec §4.5.
  - **In game (2026-10-20):** on SP_004_B the friendly squad's go-to requests now succeed 100 % with
    NavKit's file (they first stalled at the spawn, later at the top of the stairs). Play tests with
    OPFOR's pathfinder probes traced it to the ground at the spawns (soldiers in the sampled level,
    low-headroom floors) and then to four things the game needs from the file: one route node per
    surface, nodes sorted by id, one owner per border node, and a route node at each AI order position.
    Leaving a level with NavKit's file no longer crashes (the sorted node order; checked on SP_004_B and
    SP_01). Details: `DEVELOPMENT_NOTES.md` §2, NavKit's README.
  - **Now (2026-10-24), all 15 levels with DICE path data** (the 13 campaign levels and two Onslaught maps):
    98.2 % of DICE's walkable ground, 8.3 % extra, 98.5 % of the routes DICE's data allows, 98.5 % of the AI's order
    positions on an area, every area boundary closed, and all 14 Onslaught M-COM targets on an area, as in DICE's
    files (the objective floor rule, 2026-10-24). Since 10-20:
    detailed zones at 0.2 m chosen from the level alone and sampled by default, ladder links, door and gate
    collision fixes (SP_009's aircraft fully connected), sills and narrow lips, unreached rooftops dropped, and a
    parity measure that leaves out DICE data built before late geometry. Soldier spawns off the main route network:
    none on either Onslaught map (as in DICE's files); on the campaign levels 572 against DICE's 675, mostly the
    missions' sections, but more than DICE on sp_03 (70 against 29) and sp_008. Not yet play-tested in this state.
  - **2026-10-26 (offline, not yet play-tested):** D lines and F cells (the step rule measured on DICE's files),
    route-island pruning (ONS_MP_004: 109 -> 41 route islands, DICE 42-44; spawn -> objective routes 67 -> 100 % of
    DICE's), vehicle path data (77 % of DICE's vehicle ground on 14 levels), boat meshes and a planner for routes
    across domains (prototypes for the bot layer), and an offline sampler that measures a level from its collision
    files without starting the game (20 stock MP levels built with it; not yet installed - each still needs its
    SectorOffsets asset and an AI layer). Details: NavKit's README.
  - **Tools:** a window (`<Toolkit>\bfbc2-tool-suite\bfbc2-auto-navkit\navkitGUI.pyw`) and a step-by-step guide
    (`QUICKSTART.md` there).
- Tools: everything is in the toolkit's `bfbc2-tool-suite` (DbxEdit with XML import and level check - its commands
  in the suite's Rust core since 2026-11-18, as FbrbTool's - and DbxEditGUI, its window;
  LevelDiff (`bfbc2.exe leveldiff` since suite round EX1); the crash reader and `exeref.py`; NavKit; the Map Inspector and the Navigation Studio with editing (both
  retired 2026-11-20 into the map editor: its Properties / Links and its AI workspace);
  the offline test harness, milestone M5, 2026-10-26; the stock-MP AI layer; the menu tools with `aptgraft` and
  `bc2loc set`; newer: the console resource converter (Xbox 360 physics, textures, meshes and mesh sets to
  PC), shader-database tools, cull trees, a mesh viewer, model tools and Granny animation tools). The whole suite
  was reviewed on 2026-10-31 and every finding fixed; 75 tests. Since then (2026-11-08 / 09): three code-quality
  rounds and an architecture audit (`<suite>/docs/archive/QUALITY_AUDIT.md`, `<suite>/docs/archive/ARCHITECTURE_AUDIT.md`), one path finder
  (`bfbc2core.paths`), and the BF1943 import's dbxport rewrite.
  Planned: the bot AI debugger with OPFOR telemetry (M6), the tactical authoring tool (M7)
  (`bfbc2-tool-suite\DESIGN.md`). `testrun.bat` tests a level in one command.
  **2026-11-17 to 11-20:** the suite's Rust core runs the formats, converters and NavKit's builds (required since
  2026-11-18; DbxEdit.exe and FbrbTool.exe retired, their commands in process); `bfbc2.exe` runs most tools' command
  lines, and OPFOR's scripts use it with the Python as the fallback (`build_menus.bat`, `import_onslaught.bat`,
  the aptcheck calls, testrun's crash reader, `console_cull`'s culltree, `console_hud`'s aptgraft); the suite's map
  editor (`bin\bfbc2-editor.exe`) views and edits any level as a project and exports it as a new multiplayer level of
  any era and mode, installed by `src\tools\mapedit\mapedit_install.py` (above; not yet tested in game); the Map
  Inspector is retired into it. OPFOR's tools follow the suite's ruff and mypy rules (`pyproject.toml`; every
  folder at 0, no baselines), and the console stages delete their scratch folders when they finish (the disk budget,
  2026-11-19). OPFOR's tests: 380.
- Onslaught: Napisal's three Onslaught co-op maps (Valparaiso, Isla Inocentes, Atacama) import from
  the user's own install (`import_onslaught.bat`) and run offline with AI. The import also fixes their bots
  (the path data's sector offsets and a real AI template for the spawners; needs Python 3 and the toolkit): on
  Valparaiso, Isla Inocentes and Atacama the bots move, take objectives and fire in normal play, and on Atacama
  friendly bots fight beside the player (2026-10-21; the first Rush stage verified). How and status per map:
  `ONSLAUGHT_PROCEDURE.md`. Re-running the import refuses a level that has been console-ported (below): it would
  mix Napisal's bundles into the port; `--force-napisal` imports it anyway, and the port must then be built again.
  **Console ports (2026-10-29 to 10-31):** all four console Onslaught maps - Valparaiso,
  Isla Inocentes, Atacama and the console-only Nelson Bay - are now built from the user's own Xbox 360 package and
  the PC maps' Linux server levels (`src\tools\onslaught\console_port.py`, 13 stages), with the console game mode
  (flags, not M-COMs), the console soldier classes and kits, the Onslaught stopwatch on the HUD, and on Valparaiso
  the console-only Mark V patrol boat converted to PC. Load-tested, not yet played; open: Isla Inocentes' road signs
  crash the renderer, the explosive objects are disabled. Details: `DEVELOPMENT_NOTES.md` §4.
- WW2 side project (2026-10-30): a custom WW2 multiplayer map from the game's own WW2 content (US Marines against
  the Imperial Japanese Army). Built so far: bayonets and rifle grenades for the M1 Garand and the Type 5 (DICE cut
  their models; rebuilt on the surviving textures), the weapons and their names; not installed - the map is still
  to choose (Operation Aurora is the candidate). The user's Battlefield 1943 (XBLA) copy is the source for what
  BFBC2 lacks (Sherman, Willys MB, LCVP, B-25, bazookas, bolt-action rifles, DICE's own bayonet and its melee
  animations), taken from the user's own copy like the console data (`research\BF1943_WW2_ASSETS.md`).
  `DEVELOPMENT_NOTES.md` §4. **Since 2026-11-06** the map is BF1943's Wake Island, installed and playable offline in
  the Pacific War mode (a third mode beside BFBC2 and Vietnam: `research\WW2_THIRD_MODE.md`, `WW2_MENU.md`). On
  2026-11-09 the code audits' fixes (install safety), the dbxport rewrite, the converter and level fixes, the merged
  emitter atlas and the texture pass landed. **Since 2026-11-12** Guadalcanal and Iwo Jima are installed with Wake.
  **Since 2026-11-14** Coral Sea is installed too, in OPFOR's Air Superiority mode, and every WW2 map has BF1943's
  DMZs, repair stations (DLL), loading screens, flag letters on the deploy list, voice-overs (round won / lost,
  multikill, the Imperial Navy in Japanese) and crosshairs; the planes' landing gear is built (G key, DLL; to check
  in game). **2026-11-15:** BF1943's own soldiers and first-person arms draw with BF1943's translated shaders on
  Dx10 / 11 (the weapons keep theirs, the user's choice). The air raid is on the `ww2/air-raid` branch (not merged
  into `main`; Wake loads with its classes in a separate test copy, 2026-11-15), on hold in the user's priority
  order of 2026-11-19 with the rest of the Pacific War queue; in-game tests are paused (2026-11-20).
  What is done and open, item by item: `research\PACIFIC_GAP_ANALYSIS.md` (current as of 2026-11-20);
  the plan's history: `research\WW2_PORT_PLAN.md`.
  Every WW2 map's milestone includes its navmesh (NavKit path data) and bot support, which the user develops
  alongside the map port (`research\PACIFIC_GAP_ANALYSIS.md`, milestones and roadmap).
- Controllers (Goal 2, in progress since 2026-10-23; `CONTROLLER_PLAN.md`): an Xbox-type (XInput) pad plays on
  foot with the console layout (from the user's Xbox data) - every button separate, analog triggers, the console
  sensitivity formula on the joystick sliders, Y primary / sidearm, LT tap-or-hold aim, D-pad item scrolling. Land
  vehicles and helicopters bound to the console defaults, seat switching on A (play test pending). Menus with the
  pad (2026-10-25, user-tested): a virtual mouse - either stick moves the cursor, A clicks (held: drags sliders), B is
  Esc and then back to MAIN; dialogs navigate natively. (A focus ring over the live menu items was tried first and
  dropped: the main menu, its Vietnam twin and the Options pages differ too much.) Look response
  (2026-10-25, user-tested): OPFOR shapes the right stick so it turns at console speed with a console-like curve
  instead of the PC's mouse tuning (`[pad_aim]`: presets console / dynamic / linear / expo; in a match F7 cycles the
  preset and F8 / F6 the speed, 0-100 % in 5 % steps, each switch shown on the HUD as a server message in multiplayer).
  The cursor also works in the in-game menus (spawn screen, pause menus; user-tested 2026-10-25), and the last used
  curve and speed are kept in `opfor.ini`. Button prompts follow the device in use (2026-10-26, play test pending):
  with the pad the HUD's key prompts name the pad's buttons and button art shows Xbox buttons
  (`[input] prompts`). Being built: aim assist (the console aimer values written into the game's aimers - the
  scan does not find them in memory yet). Later: rumble, the console presets, PlayStation pads.
- Bots on stock multiplayer maps (`STOCK_MP_AI_PLAN.md`, option c): the authoring tool is built
  (`<Toolkit>\bfbc2-tool-suite\bfbc2-stockmp-ai`, 2026-10-26) and has built Atacama Conquest (16 bots, 6 orders) and
  Valparaiso Rush (40 bots over 5 stages), both checked offline; not yet run in the game - the in-game steps,
  starting with experiment 0, are on hold for a play test (plan §14). Found on the way: every stock MP level has
  an empty PathfindingTypes list, so HasAI alone would load no path data. Later goals: full Onslaught console
  parity, every bot on the scoreboard, randomised multiplayer kits for bots.
- Next (play tests of what is built; in-game tests are paused by the user since 2026-11-20, the work goes on
  offline - the suite's `ROADMAP.md` has the current order): the first in-game test of an exported level; the console Onslaught ports and the Mark V; Weapons & Gadgets / My Stats; button prompts; stock-MP
  experiment 0 and Atacama Conquest, then Valparaiso Rush; NavKit's current build on ONS_MP_002 (Valparaiso; bots
  reaching and arming M-COMs, a destroyed house's floors, ladders, corner cutting and steps now that D lines and F
  cells are written); a NavKit vehicle file. Also: aim assist (a memory probe in a match first), then rumble and
  presets; NavKit's remaining items (sp_03 / sp_008 spawn islands, the offline sampler and vehicle build wired into
  `navkit.py`); Nelson Bay's level faults and import step; an installer. Later, with the bot layer: bots that use
  openings made by destruction (`STOCK_MP_AI_PLAN.md` §11), routes that combine walking, driving, boats and aircraft
  (design: §11 and NavKit's `research\CROSS_DOMAIN_ROUTES.md`; boat mesh and planner prototypes built offline
  2026-10-26; Napisal's AI boats on Isla Inocentes run without navigation data).

Test a level: `testrun.bat <level>` (e.g. `testrun.bat ONS_MP_008`). It checks the level, starts it
offline, prints a timeline (session states, AI start, errors), and reports one of: in game, crashed (with
the crash reader's analysis), not in game in time, or exited. It closes the game and restores
`game\opfor.ini` afterwards. `--play` leaves the game to you; `--help` lists the options. For a campaign level
the developer trigger often stalls in session state 14 (a black screen): play-test those by starting OPFOR
normally and picking the mission from the campaign menu. Started by hand with F9 (`[dev] level=Levels/SP_004_B`)
it loaded in two runs on 2026-10-20 - useful when the campaign save is on another mission.

Play a scripted test with nobody at the machine: `python src\tools\testrun\playtest.py <scenario.txt>`
(`--root <copy>` for a test copy such as `opfor-airraid`; `--check` reads the scenario without starting anything).
A scenario is one command per line: the level, `ini` settings and temporary key `bind`ings, then `start`, `wait` /
`wait_log`, menu `click`s and `press`es through the virtual pad, `key`s, `look`, `shot`s, `repeat` blocks, and
`expect` / `refute` checks on the log. Each run leaves its screenshots, `report.txt` and `log.txt` in
`work\playtest\<scenario>-<time>\`; opfor.ini and the key bindings are put back. `playtest.py --help` lists every
command; `src\tools\testrun\scenarios\` has examples.

Developer trigger: `[dev] level=` in `game\opfor.ini`, then F9 in the main menu (one trigger per
run) or `autostart=1`. Research options in the same section, all off by default and needing `[debug] probes=1`:
`force_ai=1` (AI on a level whose data says HasAI false), `sector_offsets=<X>,<Z>` (path-data sector offsets
for a level without its `SectorOffsets` asset - no longer needed for the imported Onslaught levels, which get the
asset from the import), `unit_counters_dump=1`
(per-AI-unit route counters in the log at exit and every `unit_counters_interval_s` seconds). The multiplayer
path-data work is logged in `MP_APPLICATION_LOG.md`.

## Documentation

- `DEVELOPMENT_NOTES.md` – how OPFOR is built, what it changes, to-do list.
- `ONSLAUGHT_PROCEDURE.md` – how to get Napisal's Onslaught maps and their bots working (status per map), and the
  console ports of all four maps.
- `STOCK_MP_AI_PLAN.md` – the plan for bots on stock multiplayer maps, the data findings, the authoring tool and
  the in-game steps on hold, and the later bot goals.
- `CONTROLLER_PLAN.md` – controller support: state, findings (pad path, aim tuning, menus, rumble), next steps, files.
- `MP_APPLICATION_LOG.md` – the multiplayer path-data and AI work, run by run.
- `README_UNLOCKS.md` – the public promo codes the offline Redeem Code accepts.
- `research\README.md` – the index of every research document (the WW2 port plan and audits, the code audits).
- `research\AUDIT.md` – Phase 0 summary and open questions.
- `research\BFBC2_DECOMP_RESEARCH.md`, `research\BFBC2_NAPISAL_RESEARCH.md`,
  `research\BFBC2_CONSOLE_RESEARCH.md` – research reference.
- `<Toolkit>\bfbc2-tool-suite\bfbc2-auto-navkit\QUICKSTART.md` – how to build AI path data for a level with NavKit.
- `<Toolkit>\bfbc2-tool-suite\bfbc2-auto-navkit\README.md`, `<Toolkit>\bfbc2-tool-suite\bfbc2-auto-navkit\research\KYNAPSE_SPEC.md` – NavKit and the path-data specification.

## Credits

See `CREDITS.md` – including Napisal, whose BBC2 ModPack AI work OPFOR builds on.
