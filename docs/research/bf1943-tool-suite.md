# bf1943-tool-suite: a reference

**Status:** written; checked 2026-11-28 (KB4).

bf1943-tool-suite (`<bf1943-suite>`) is the public repository of tools for Battlefield 1943's Xbox 360 (XBLA) data.
It is **on hold**: frozen since 2026-11-06 and kept, not archived, until anything unique in it has a home in the
suite or xenolith. This page records how it differs from the suite and xenolith, so the repository can be read
later without rediscovering its peculiarities. The decision behind it is the review's **B43TS-DOCS** (the user,
2026-11-28): "move anything unique to the suite / xenolith first; afterward, make a document describing the
peculiarities, as a reference for later". The proposed homes are in
[Unique content and proposed homes](#unique-content-and-proposed-homes); moving anything is a coordinator round.

## What it is
- **Purpose when it was built (2026-10-23 to 2026-11-06):** the tool side of the native BF1943 PC client
  (project-opfor-bf1943) and its research repository (operation-rising-sun). Both were retired on 2026-11-27
  ([../architecture/retired-and-planned.md](../architecture/retired-and-planned.md#retired-project-opfor-bf1943-and-operation-rising-sun-2026-11-27));
  bf1943-tool-suite itself was retired on 2026-12-10 ([decisions](../decisions/README.md)). bf1943-tool-suite is retired (2026-12-10): its GitHub repository is archived read-only, a git bundle is kept in `<data>/archive/projects/bf1943-legacy/`, and the local folder (with its `work/`) is deleted. The suite keeps the bundle reader's reference copy (`<suite>/rust/bc2-formats/reference/fbrb1943.py.txt`, SHA-1 pinned).
- **Origin:** a copy of the BFBC2 suite at its commit `fab30c0` (114 files), made with its own
  `tools/import_opfor.py`, which records each copied file's hash in `provenance/opfor-imports.json` and can pull later
  suite changes (`--update`, conflicts reported). Tools from operation-rising-sun moved in on 2026-10-23 and are
  recorded in `provenance/rising-sun-imports.json`. A copied tool reads BFBC2 data until it is adapted; the README's
  table says which are.
- **Language and shape:** Python 3.13 throughout, plus two C# programs (DbxEdit and LevelDiff, built with
  `build.bat` against the .NET Framework 4 compiler) and Java / PowerShell for the Ghidra steps. One shared `core/`
  (still named `bfbc2core`) and one folder per tool, mirroring the suite's layout of October 2026. No Rust.
- **Hub:** `BF1943 Tool Suite.pyw`, tabs Levels, Bundles, Level diff, Xenia run, Xbox files, Tests, More tools.
- **Where it reads and writes:** the game copy as the Xenia kit extracts it (`BF1943_GAME` overrides); output to
  `<bf1943-suite>/work` (`BF1943_WORK` overrides; git-ignored); the executable tools to a research workspace
  laid out as operation-rising-sun's (`BF1943_RESEARCH`).

| Folder | What | State at the freeze |
|---|---|---|
| `bf1943-xenia-kit/` | an offline Xenia setup from the user's own package (below) | ready |
| `bf1943-auto-navkit-big-endian/` | NavKit for BF1943's Xbox 360 levels (below) | ready: all four MP maps built and audited |
| `bf1943-auto-navkit-common/` | the NavKit modules both variants share: the `navbuild` package with explicit `Settings`, walkability rules, samples, the `.hpd` reader and writer, the Havok 4.6.1 reader, level objects, `navdiff`, its copy of `KYNAPSE_SPEC.md` | ready |
| `bf1943-auto-navkit-little-endian/` | OPFOR's BFBC2 NavKit, kept in step by `import_opfor.py --update`, with Havok 4.6.1 reading added | partly: still BFBC2 |
| `bf1943-dbx-tools/` | DbxEdit and DbxEditGUI with BF1943's level rules and reflection schema (below) | ready |
| `bf1943-diff-workbench/level-diff/` | LevelDiff on BF1943's binary partitions | ready |
| `bf1943-fbrb-tool/` | `fbrb1943.py`: BF1943 bundles (FbRB directory v2): list, info, extract, replace into a copy | ready |
| `bf1943-apt-tools/` | `apt.py`: reader, disassembler and block rewriter for BF1943's big-endian APT menu movies | ready |
| `bf1943-spawn-map/` | each level's bases and flags with the spawns they own; `--navflags` writes a plain flag file for bots | ready |
| `bf1943-console-readers/` | a read-only STFS reader (the disc-image reader removed: BF1943 is download-only) | ready |
| `bf1943-map-inspector/`, `bf1943-navigation-studio/` | 3D views of BF1943 levels and of NavKit builds | ready |
| `bf1943-automated-map-and-bot-test-harness/xenia-run/` | the Xenia run tools, guestmem (below) | partly: map and bot tests planned only |
| `bf1943-xex-tools/` | the executable tools (below) | ready |
| `core/` | DBX, terrain, water and material readers; `game1943`, `level1943`, `vehicles1943`; the RSNV file, its search and planners; a 3D viewer; `fuzzcheck.py` | ready for BF1943, three modules still BFBC2 |
| `bf1943-ai-behavior-simulator/`, `bf1943-bot-ai-debugger/`, `bf1943-tactical-map-authoring-tool/` | placeholders from OPFOR's design: a README, no code | not yet |
| `docs/opfor-bfbc2/` | OPFOR's README and DESIGN of October 2026, unchanged | reference |
| `tools/` | `import_opfor.py`, `mutate.py` (mutation testing), `mutation_equivalents.toml` | ready |

## The big-endian NavKit variant
NavKit exists here in three folders, a split the suite never had:
- **`bf1943-auto-navkit-big-endian`** holds the BF1943 pipeline: the driver `navkit.py`, the window `navkitGUI.pyw`
  and the `tools/*1943.py` modules. "Big-endian" names its **input**: BF1943's Xbox 360 terrain height fields and
  Havok 4.6.1 packfiles, whose byte order the readers take from the file. It began as a copy of the little-endian
  variant on 2026-10-23.
- **`bf1943-auto-navkit-little-endian`** is OPFOR's BFBC2 NavKit (driver renamed `navkit_le.py` on 2026-10-31 so no
  module name is in two folders), meant later for BF1943 levels converted for the PC.
- **`bf1943-auto-navkit-common`** holds one copy of every module both use (merged 2026-10-31, both variants' builds
  byte for byte as before).

How the BF1943 pipeline differs from the suite's NavKit (`<suite>/bfbc2-auto-navkit`, `<suite>/rust/bc2-navbuild`):
- **Sampling is offline:** collision is measured from the level's own Havok 4.6.1 triangles, at 0.8 m everywhere and
  0.2 m in the detailed sectors, by `navsample1943.py` child processes, two runs at each grid (the soldier's step, and
  a 0.6 m step for stairs). The suite's NavKit measured BFBC2 through an in-game sampler (it later gained an offline
  sampler too).
- **BF1943's soldier** (`tools/soldier1943.py`, from `DefaultSoldierPhysics`): radius 0.35 m, step 0.3 m plus a
  0.07 m tolerance, height 1.8 m, 45 degrees, water depth 1.4 m. Its `SETTINGS` (a `navbuild.Settings`) turn on the
  rules BF1943 needs and BFBC2 keeps off: the seam-gap nodes and the border nodes on a mixed-pitch seam,
  `column_sectors_cm` (Guadalcanal's sliver sector goes) and `normal_links_own_grid` (links between 0.8 m sectors by
  the 0.8 m rule after the merge; off for BFBC2 until measured), all 2026-11-05.
- **A stage table:** every step records what it was made from in the level's `navkit.json` (needs, drops-with, owned
  keys; 2026-11-06), and a later step refuses work from another generation.
- **Checks:** `hpdcheck` plus `routecheck1943.py` (every spawn and flag joined); `tools/navaudit1943.py` audits a
  build against its level (masks, then an audit report).
- **Export to RSNV,** not only `.hpd`: `tools/navexport1943.py` writes the navigation runtime's own file (below), and
  `tools/navexport_vehicles1943.py` builds vehicle worlds: ground (`groundnav1943.py`, jeep and tank), sea
  (`seanav1943.py`, the LCVP) and air (`airnav1943.py`, planes, with take-off lanes).
- **Results (2026-10-24, rebuilt 2026-10-31):** all four MP maps built and audited; every flag pair routed (Coral Sea
  has one flag); `hpdcheck` passes; every required position on land reachable except Coral Sea's South Base flag,
  whose walkable ground is 2.1 m away against the audit's 2 m reach. The builds are still in the git-ignored
  `<bf1943-suite>/work/levels/<level>/navkit/` (`.hpd`, `.rsnv`, `.be.rsnv`, and the jeep, tank, LCVP and plane
  worlds where the map has them), with dated earlier builds beside them. The work folder is about 6.7 GB.

This matters to [the Pacific War era page](../eras/bf1943-pacific-war.md)'s gap G1 ("BF1943 ships no path data", not
started): BF1943 indeed ships none, but navigation for all four maps was built here from the Xbox data with BF1943's
soldier. It is built for the retired runtime and BF1943's Xbox coordinates, not for battlefield-opfor's Kynapse
host; whether the `.hpd` builds or their settings carry over is for the WW2 navmesh planning (on hold, rescoped to
bfo and the suite's NavKit WW2 mode by the review's WW2-NAV).

## rsnvtool and the RSNV file
**RSNV** was the file of "rsnav", the retired native client's own navigation runtime (a per-level graph exported
from NavKit's builder and queried with A*, instead of BFBC2's Kynapse runtime). Its reader, reference search and
planners are in `core/bfbc2core/rsnv.py`, `rsnvtrip.py` (trips across vehicle worlds, with transfer filters) and
`rsnvhybrid.py`; both byte orders are supported (`.be.rsnv` is big-endian).

`bf1943-auto-navkit-big-endian/tools/rsnvtool.py` inspects an export and never writes one: `info`, `validate`,
`locate` (the walkable cell and nearest node under a point), `los` (line of sight by the runtime's rule), `route` (a
search as rsnav does it, optionally with the soldier filter: water x1.5 / x3, a tight edge +50 m), `pockets` (the
network's pieces without tight edges), `tight` (every tight walk edge with the rule that refuses it and by how much),
`cells` and `walk` (text maps and the build's samples along a line), `picture` (a top-down PNG) and `diff`. Neither
the suite nor xenolith has RSNV: battlefield-opfor's bots use the engine's Kynapse, so the format died with the
client. Its value now is as a debugging pattern (tight-edge diagnosis, pockets, line-of-sight replay) for a Kynapse
`.hpd` tool.

## The Xenia kit
`bf1943-xenia-kit/xeniakit.py build <package> <Xenia folder>` turns the user's own BF1943 content package into an
offline Xenia setup; `verify` re-checks everything it made and `launch` verifies, then starts Xenia. It ships no game
data and refuses rather than guesses:
- **Pinned inputs:** only the full release's package (SHA-256 pinned), and only Xenia Canary build `e6cd2e4bc`, since
  the network fix is tied to that build's code. Every extracted 4 KB block's SHA-1 and every file's SHA-256 is checked
  against `known.json`, and each edit's result against the hash of a result that was tested in game (2026-10-22).
- **The game's code, in a Xenia patch file** (`patches/5841097E - Battlefield 1943.patch.toml`, applied in memory by
  module hash): signed in to Xbox LIVE with all privileges (9 code words), no network (1 word, else the menu loops
  on "Connecting"), no automatic team on joining (1 word); a full licence through `--license_mask=1`.
- **Xenia itself:** `netfix.py` writes `xenia_canary_netfix.exe`, a copy with five byte swaps NOPed in Xenia's
  `sendto`, `WSASendTo` and `recvfrom`. Unfixed, Xenia byte-swaps every UDP destination, so a local client's join
  goes to `1.0.0.127` and the match never starts. The original exe is untouched.
- **The game's files:** the main menu movie (Quick Match becomes LOCAL MATCH, a browser of the four maps that hosts a
  local match), the in-game menu movie (CHOOSE YOUR SIDE before the first deploy, a front line without
  leaderboards, no gamer card) and `config.zz`'s two network ports.
- **`launch.cmd`** switches the console to UTF-8 and back, so any folder name works; `verify` checks it byte for byte
  against what the build writes, with the `--gpu` (Vulkan or D3D12) recorded in `kit-manifest.json`.
- **`--experiment-bots`:** a second patch file from `bots.py`, PowerPC code assembled by `ppcasm.py` (a small two-pass
  assembler for just the instructions it uses) into an unused code cave and called from a hook in the server's player
  update. It adds 23 server-side bots that spawn at their bases and are on the scoreboard; their soldiers step from
  input frames read from a **mailbox in guest memory** (walk, strafe, facing, sprint, jump, crouch; confirmed in game
  2026-10-30). The lifecycle has named states and a transition table (2026-11-05). No decisions were ever written.

None of this applies to battlefield-opfor, which runs BF1943's content in the BFBC2 PC engine. It is the one record
of how BF1943 plays offline in an emulator, and of Xenia's UDP byte-order bug.

## guestmem and the Xenia run tools
In `bf1943-automated-map-and-bot-test-harness/xenia-run/`:
- **`guestmem.py`** reads and writes the running game's memory from outside Xenia. It finds Xenia's guest base by
  trying the addresses Xenia reserves (1 << n for n = 32 to 46, then every mapped region) and accepts one only where
  guest 0x82000000 starts with `MZ`. It checks the bots experiment's code and hook, reads the mailbox (each bot's
  state record under a two-word lock; capture points, soldier health and aim) and writes only command records, under
  a sequence lock, stamped with the guest's tick about 60 times a second; a command older than 10 ticks is ignored,
  so the bots stand once it stops. Mailbox v1 worked in game (2026-10-30, guest base 0x100000000); v2 was tested on
  a made-up guest only. Its real host was navhost in the retired client.
- **`xeniarun.py`** tells what happened in the last session: patches, warnings, the bots' reports, a Xenia crash from
  Windows' Application log.
- **`run_xenia_probe.ps1`** runs a traced session of the kit's build (Xenia's log, GPU traces, shader dumps, optional
  function trace) into a dated folder, with `verify` before and after.
- **`capture_xenia_window.ps1`** (screenshots of Xenia's window when the picture changes) and **`udp_join_probe.py`**
  (watches a local join from the host side, loopback only).

The suite's harness drives BFBC2 PC on Windows; it has nothing for an emulated guest.

## The xex tools
`bf1943-xex-tools/` works on BF1943's `default.xex` and refuses any other build (its image SHA-256, base 0x82000000
and entry point 0x827D78B0 are pinned):
- decode the XEX to a checked memory image and verify its page digests (`verify_xex_image.py`, with XEXLoaderWV's
  Java sources at a pinned commit doing the decoding);
- map functions and imports (`map_functions.py`, `map_imports.py`, using XenonRecomp's `xbox.h`);
- an isolated **Xenon (PowerPC + VMX128) language for Ghidra** with the project's own vector and floating-point
  semantics (`build_vmx_language.py`, `xenon_vector_semantics.py`, `xenon_splice.py`), its encoding table taken from
  GNU binutils' `ppc-dis.c`, and Java tests of the language (`Test*.java`), whose results are stamped with
  `vmx_inputs.py`;
- batch decompiling, the call graph and strings (`export_callgraph_strings.py`), a function-trace parser for Xenia's
  traces, and disassembly helpers (`ppcdis.py`, `bfbc2dis.py`, which also reads BFBC2's Xbox 360 image for comparison).

Third-party sources (XenonRecomp, binutils, Xenia, Ghidra, XEXLoaderWV) are supplied by the user and checked by
hash; none is copied into the repository. The Ghidra work needs a research workspace and fixed install paths. The
decompiled output these tools made lives in the private BF1943 database
(`battlefield-decomp-work/bf1943-decomp`), never here. xenolith's `platform/x360-containers` parses XEX2 headers and
verifies page digests against an already-decoded image, but has no decoder, function map or Ghidra language.

## DbxEdit's BF1943 level rules
`bf1943-dbx-tools/` is the C# DbxEdit (13 source files, one reader and writer shared by DbxEdit, DbxEditGUI and
LevelDiff). It reads, writes and edits BF1943 partitions (all of Wake Island's round-trip byte for byte). Its level
check chooses BF1943's rules or BFBC2's from the file (`--rules` overrides). BF1943's rules differ from BFBC2's in
kind:
- **They come from data, not crashes.** Each holds in all five shipped BF1943 levels (`wake_island_s`,
  `guadal_canal`, `iwo_jima_s`, `coral_sea`, `wake_island_tutorial`), derived by a research-workspace script with the
  evidence of each (levels, counts, types, fields) recorded. What the game does with a broken one was never tried.
  BFBC2's rules each name the crash they prevent.
- **They use the executable's reflection schema:** `schema1943.py` writes the completed schema (members, reference
  and element classes, enum values) into `DbxEdit.Schema1943.cs`, so the check knows every class, its members, the
  class a reference must point to and each enum's value names.
- **Errors** (the file inconsistent with itself or with BF1943's classes): unique GUIDs; every type a BF1943 class;
  one LevelData as the primary instance; class-typed references and the items of 29 arrays pointing to the right
  class; model-group members' kind, `InstanceCount` and physics-part chain; enum fields holding a value name; with
  `--bundle`, the two static cull trees' shape and numbering.
- **Warnings** (the level unlike every shipped one): three teams, two ticket counters, two bases; soldier spawns
  owned by capture points (BF1943's spawns are TeamNeutral and take the point's side); the singletons listed once;
  `Name` is `Levels/<id>`; unknown fields (20 data-only fields, 6,060 occurrences, are accepted: the game skips them);
  with `--bundle`, the cull-tree geometry rules.
- **Not rules,** because a shipped level breaks them: unique capture-point indexes (the tutorial repeats some),
  spawners on every capture point (Coral Sea's south base has none), every entity listed.
- **Cull slots:** slots 1..N are the client tree's leaves (one per model-group and forest instance), N+1..N+L the
  exclusive tree's (the placed objects; two leaves when the blueprint has physics, one without; no free leaf). So a
  new static object cannot get a valid slot without rebuilding the tree; `fixslots` gives it 0. A leaf's radius is
  `Max` + 1/8 m rounded up to 1/4 m, at least 1.25 m. BFBC2 PC's `mp_005` has the same layout (a lead only). What
  consumes a physics object's second leaf, and the camera factor of the size-at-distance cull, were not found.

The suite's DbxEdit (`<suite>/bfbc2-dbx-tools`, now Python and Rust in `<suite>/rust/bc2-formats/src/dbx`) checks
BFBC2 levels only; the suite's cull-tree tool (`<suite>/bfbc2-culltree`) builds BFBC2 trees.

## How its tools differ from the suite's
| Area | bf1943-tool-suite | the suite (and xenolith) today |
|---|---|---|
| language | Python, two C# tools, Java for Ghidra | Rust first (`<suite>/rust`), Python as the oracle; xenolith pure Rust |
| target data | BF1943 Xbox 360, big-endian, read where the Xenia kit extracted it | BFBC2 PC; BF1943 imported through `<suite>/bfbc2-bf1943-import` and xenolith's ports |
| game runtime | Xenia (emulated Xbox 360), patched in memory | BFBC2 PC, through battlefield-opfor's host |
| bots | the retired rsnav runtime and guest-memory bots | the engine's Kynapse with the suite's NavKit |
| NavKit | three folders, offline sampling of Havok 4.6.1, explicit BF1943 `Settings`, RSNV export, vehicle worlds | one NavKit for BFBC2 (`bc2-navbuild`), no WW2 mode yet |
| DbxEdit | C#, BF1943 rules from data and the reflection schema | BFBC2 rules from crashes |
| copies from OPFOR | `import_opfor.py` with a hash per file and three-way `--update` | (the source) |
| tests | `run_tests.py` tiers `quick` and `bf1943`, pytest-compatible, fuzz tests for every binary reader, branch coverage with a ratchet (82.5), mutation testing (all ten core modules 100 % of 2,858 mutants, 96 equivalent, 2026-11-06), pyright standard | the suite's tiers, oracles and parity records (`<suite>/rust/BENCHMARKS.md`) |

## State and why it is on hold
- **Frozen since 2026-11-06:** the last commit is `a5df7c3` (2026-11-06, mutation survivors killed; all ten core
  modules at 100 %), 53 commits in all, a clean working tree (2026-11-28). Its remote is public.
- **Why it stopped:** the client it served was retired, and the three-repo plan (2026-11-27) made battlefield-opfor
  the BF1943 client, running BF1943's content in the BFBC2 engine with the engine's own AI. Most of the repository's
  purpose (Xenia play, rsnav, guest bots, Xbox executable research) has no consumer.
- **Why it is kept, not archived:** the review (2026-11-28) kept every B43TS card on hold (B43TS-CONV, the end-user
  converter that was never created; B43TS-DOCS, the README that still describes the retired client;
  B43TS-HARNESS, the planned map and bot tests; B43TS-NKLE, NavKit on PC-converted BF1943 data; B43TS-PLACEHOLDERS,
  the three empty tool folders). The user's note on B43TS-DOCS sets the order: unique content to the suite or
  xenolith first, then this reference.
- **A live dependency (removed 2026-12-10):** the suite read BF1943's bundles through this repository. `<suite>/rust/bc2-cli/src/bf1943src.rs`
  and `<suite>/bfbc2-bf1943-import/bf1943import.py` look for `bf1943-tool-suite/bf1943-fbrb-tool/fbrb1943.py` beside
  the suite (or `BF1943_SUITE_FBRB`), check its SHA-1 against the version `<suite>/rust/bc2-formats/src/bf1943.rs`
  ports, and fail without it. Round BF43-SUITE-RETIRE moved the reader into the suite (`rust/bc2-formats/reference/fbrb1943.py.txt`, `BF1943_SUITE_FBRB` still overrides), so the archived repository is no longer needed.
- **Its README is stale:** it still describes the native client, OPFOR's suite in a game folder, and the status of
  2026-10-23 (B43TS-DOCS).

## Unique content and proposed homes
A **proposal** for the coordinator round that moves content (KB4 moved nothing). "Counterpart" is what exists
today; the homes follow the three-repo plan (shared readers and porting to xenolith, authoring and NavKit to the
suite, the game's behaviour to battlefield-opfor).

| # | What | Path in `<bf1943-suite>` | Counterpart today | Proposed home |
|---|---|---|---|---|
| U1 | the BF1943 bundle reader the suite loads at run time | `bf1943-fbrb-tool/fbrb1943.py` | `<suite>/rust/bc2-formats/src/bf1943.rs` ports its verdict and payload reads, but `bf1943src.rs` and `bf1943import.py` still require the Python file | **first**: the suite stops requiring it (the Rust reader made whole, or the file vendored with its SHA-1); later xenolith's `engines/frostbite/src/fbrb.rs` |
| U2 | NavKit's BF1943 profile: `soldier1943.SETTINGS`, the seam rules, `column_sectors_cm`, `normal_links_own_grid`, offline Havok 4.6.1 sampling, jump links, `routecheck1943`, `navaudit1943` and its checks | `bf1943-auto-navkit-big-endian/tools/`, `bf1943-auto-navkit-common/tools/navbuild/` | none: the suite's NavKit has no WW2 mode | the suite's NavKit WW2 mode (`<suite>/rust/bc2-navbuild`), with the WW2-NAV planning (on hold) |
| U3 | the built navigation of the four MP maps (`.hpd`, RSNV, vehicle worlds) | `work/levels/*/navkit/` (git-ignored, about 6.7 GB with samples) | none (G1: not started) | deleted 2026-12-10 with `work/` (user decision); causeway now bakes the four maps (NAV-BAKE) |
| U4 | vehicle navigation worlds: ground, sea, air with take-off lanes, trips across worlds | `bf1943-auto-navkit-big-endian/tools/{groundnav,seanav,airnav,rsnvgrid,vehicleclasses}1943.py`, `core/bfbc2core/rsnvtrip.py` | none (vehicle AI is a later goal) | a reference for the vehicle-AI rounds in battlefield-opfor; no code move |
| U5 | the RSNV format, its reader, search and `rsnvtool` | `core/bfbc2core/rsnv*.py`, `.../tools/rsnvtool.py` | none (rsnav retired) | drop as a format; keep this page as the record; `rsnvtool`'s diagnostics (tight edges, pockets, line of sight) as a pattern for a Kynapse `.hpd` tool in the suite |
| U6 | DbxEdit's BF1943 level rules, the reflection schema and its generator, the BF1943 cull-slot rules, the slot fixer for BF1943 | `bf1943-dbx-tools/DbxEdit.LevelRules1943.cs`, `DbxEdit.Schema1943.cs`, `DbxEdit.CullTrees1943.cs`, `schema1943.py` | none: the suite's DbxEdit checks BFBC2 only; the suite's cull-tree tool builds BFBC2 trees | the suite's DbxEdit level check as a BF1943 rule set (and the editor's WW2 mode), ported to Rust; the cull-slot findings into the suite's spec |
| U7 | the Xenia kit: package extraction against pinned hashes, the menu and config edits, the patch file, `netfix`, `launch.cmd` | `bf1943-xenia-kit/` | none | keep on hold here (no consumer in the plan); the netfix finding recorded on this page |
| U8 | the guest-memory bots experiment and its tools: `bots.py`, `ppcasm.py`, `guestmem.py`, the mailbox v1 / v2 | `bf1943-xenia-kit/`, `.../xenia-run/guestmem.py` | none | keep on hold here; drop if the Xenia route is closed for good |
| U9 | the Xenia run tools: `xeniarun.py`, `run_xenia_probe.ps1`, `capture_xenia_window.ps1`, `udp_join_probe.py` | `bf1943-automated-map-and-bot-test-harness/xenia-run/` | none | keep with the kit; `capture_xenia_window.ps1` is generic and could serve xenolith's console checks |
| U10 | the xex tools: XEX decode to a checked image, function and import maps, the Xenon VMX128 Ghidra language and its tests, the batch decompile, the trace parser | `bf1943-xex-tools/` | xenolith `platform/x360-containers/src/xex.rs`: header and page-digest check only | the decoder and the function / import maps to xenolith (`x360-containers`, as a decode step); the Ghidra language and batch decompile stay research tooling, beside the private BF1943 database, not in a public repository's build |
| U11 | `apt.py`'s block rewriter (relocates action blocks unchanged) | `bf1943-apt-tools/apt.py` | xenolith `engines/frostbite/src/apt.rs`, `menu_port.rs`; the suite's `bc2-formats/src/apt.rs` | check against xenolith's APT writer; drop if covered |
| U12 | the spawn map and its `--navflags` flag file | `bf1943-spawn-map/spawnmap.py` | the editor's level views show spawns; no flag export | fold the objective and spawn extraction into the suite's NavKit WW2 mode (U2) |
| U13 | test machinery: `mutate.py` with its equivalents file, `fuzzcheck.py`, the coverage ratchet in `test_repo.py`, `import_opfor.py`'s provenance and three-way update | `tools/`, `core/fuzzcheck.py`, `tests/test_repo.py` | the suite has its own tiers and fuzz tests in places; no mutation testing | mutation testing as an idea for the suite's Rust crates (`cargo-mutants`, not this script); `import_opfor.py` dropped (copying ends with the repository) |
| U14 | `KYNAPSE_SPEC.md`'s copy | `bf1943-auto-navkit-common/research/` | `<suite>/bfbc2-auto-navkit/research/KYNAPSE_SPEC.md` (the files differ) | diff the two; move any BF1943-only sections into the suite's spec (`<suite>/spec/transforms/kynapse_generation.md`) |
| U15 | the planned tool folders and `docs/opfor-bfbc2` | `bf1943-ai-behavior-simulator/` and two others, `docs/opfor-bfbc2/` | the editor's planned AI workspaces; OPFOR's own history | drop (B43TS-PLACEHOLDERS); nothing unique |

## Sources
- `<bf1943-suite>` at `a5df7c3` (2026-11-06): `README.md`; `bf1943-xenia-kit/README.md`, `ARCHITECTURE.md`;
  `bf1943-auto-navkit-big-endian/README.md`, `ARCHITECTURE.md`, `tools/soldier1943.py`, `tools/rsnvtool.py`;
  `bf1943-auto-navkit-little-endian/README.md`; `bf1943-dbx-tools/README.md` ("Check a level"), `ARCHITECTURE.md`;
  `bf1943-automated-map-and-bot-test-harness/xenia-run/README.md`, `guestmem.py`; `bf1943-xex-tools/README.md`;
  `bf1943-spawn-map/README.md`, `bf1943-apt-tools/README.md`; `git log`.
- `<suite>`: `rust/bc2-cli/src/bf1943src.rs`, `bfbc2-bf1943-import/bf1943import.py`, `rust/bc2-formats/src/bf1943.rs`
  (the run-time dependency), `bfbc2-dbx-tools/README.md`, `bfbc2-auto-navkit/`.
- `<xenolith>`: `platform/x360-containers/src/xex.rs`, `engines/frostbite/src/`, `docs/ECOSYSTEM_ROADMAP.md`.
- The review's decisions of 2026-11-28 (B43TS-CONV, -DOCS, -HARNESS, -NKLE, -PLACEHOLDERS: keep on hold; WW2-NAV).
- [../architecture/retired-and-planned.md](../architecture/retired-and-planned.md),
  [../eras/bf1943-pacific-war.md](../eras/bf1943-pacific-war.md), [../decisions/README.md](../decisions/README.md).
