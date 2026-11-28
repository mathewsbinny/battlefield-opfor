# OPFOR's pipeline in Rust: port plan (draft, 2026-11-17)

> Origin: project-opfor-bfbc2 `research/RUST_PORT_PLAN.md`, last changed in commit 4506b5a 2026-11-20, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** superseded: executed. The port ran as the suite's rounds OR0 - OR15 (2026-11-21 to
> 2026-11-27; OR13 **issued**) and the Python exit continues in PX1 (**issued**). Section 4's decision changed in
> practice: no `src\rust\opfor-pipeline` crate was made; the OPFOR-specific steps went into the suite's crates
> (`bc2-install`: install, level build, rebuild graph, ledger; `bc2-convert`: shaders, effects, pictures) and its
> `bfbc2` command, which OPFOR's scripts call. Each round's record is in `<suite>/ROADMAP.md` (Done) and
> `<suite>/rust/BENCHMARKS.md`.

The user's ruling of 2026-11-17 (tool suite `bfbc2-map-editor/EDITOR_ARCHITECTURE.md` 3.8): Rust is the preferred
language of the tool suite **and of this project's pipeline** (`src\tools`). Code moves to Rust wherever Rust is
measurably faster, however slightly; profiles set the order, the largest gain first. A port is used only once it is
proven identical to the Python it replaces; ported logic's Python is then retired after a full test run.

## 1. What there is

| Folder | Python (lines, tests excluded) | What |
|---|---:|---|
| `src\tools\ww2` | 32,400 | Pacific War: BF1943 import and conversion, the four levels' builds, shaders, sounds, menus, installers |
| `src\tools\onslaught` | 6,100 | the console Onslaught maps: conversion, cull trees, loading screens, installs |
| `src\tools\opforcore` | 2,500 | shared helpers |
| `src\tools\testrun` | 1,300 | unattended play-tests |
| `src\tools\menus`, `controller` | 800 | menu and controller helpers |
| `src\tools\tests` | (348 tests) | the safety net: every test runs on fake game copies and work folders |

The heavy formats (DBX, bundles, shader databases, textures, packing) already run in the suite's Rust core since
round E1 (suite 5e420bc). What is left here is the logic around them: choosing donors, porting partitions,
translating shaders, building levels, staging installs.

## 2. Where the time goes (full WW2 rebuild, 2026-11-16, before E1: 52 steps in 115 min)

| Step | Seconds | Share | Known costs (suite E1d profile of `coral_sea`) |
|---|---:|---:|---|
| `ww2_level_build.py` x3 (Guadalcanal, Iwo Jima, Coral Sea) | 3,582 | 52 % | Python DBX trees (~208 s per level), the donor choice `wake_shaders.role_score` (~169 s), HLSL compiles (~176 s, Microsoft's compiler), dbxport's `_best` (~46 s); E1 already halved Coral Sea (1,293 -> 667 s) |
| `material_grid.py` | 565 | 8 % | not profiled |
| `bf1943_fx.py` | 353 | 5 % | not profiled |
| `wake_translate.py` (objects) | 220 | 3 % | Xbox shader programs to HLSL: per-program Python logic plus compiles |
| `wake_shaders.py` (+ `--clone`) | 339 | 5 % | the merge (E1c: now ~9 s per level), the clone step's compiles |
| `pictures.py` | 174 | 3 % | not profiled (image work) |
| `wake_level.py`, `wake_ambience.py` | 279 | 4 % | not profiled |
| everything else (40 steps) | ~1,400 | 20 % | each under 2 min |
| the install (`wake_install --plan`) | 600+ | - | the plan step; packing now 97 s (was 203 s) |

All these figures predate E1 or were taken on a busy PC. **Step 0 is a fresh profile on a quiet PC.**

### Round 0 profile (2026-11-17, after round E1; cProfile, its overhead included)

| Step (profiled) | Where the time goes |
|---|---|
| `ww2_level_build.py coral_sea` (771 s) | `wake_shaders.role_score` 173 s: 1.16 M calls, inside them `bf_role` / `donor_role` 8.6 M calls each and 46 M `re.search` (77 s) - roles of a name, recomputed; the HLSL compiles 147 s (2,444, one at a time); `fbrb_read` 132 s (726 reads of the same game bundles); dbxport's `_best` 76 s; DBX parsing 50 s (already Rust: 6,213 files, so row 1 below is largely done by E1); the XAS encoder 16 s |
| `wake_translate.py` (437 s) | the HLSL compiles 365 s (3,652, one at a time); the translator itself ~15 s; `fbrb_read` 29 s |
| `bf1943_fx.py` (262 s) | the suite's EA-XAS audio encoder (`audio.py` `xas_encode_frames`, pure Python) 158 s; `fbrb_read` 38 s; `_best` 8 s |
| `material_grid.py` (136 s) | `fbrb_read` 71 s (139 reads); DBX parsing 24 s; `_best` 9 s |

What it changes: the largest costs left are three fixes that need no new Rust - memoize `bf_role` / `donor_role`
(and `role_textures`) per name, run the HLSL compiles on all cores (`pcbuild`), and read each game bundle once per
run (a shared cache of `fbrb_read` results, or one `fbrb_read_many` up front) - together perhaps a level build from
~11 to ~4-5 minutes and `wake_translate` from ~7 to ~1.5. Then the real ports: `_best` (algorithm, then Rust) and
the XAS encoder (a suite crate: generic, numeric loops).

## 3. How a port is proven

- **The whole rebuild is the oracle.** `rebuild_all.py` already hashes every output (10,852 files,
  `work\ww2\_rebuild\hashes.json`). A ported step must give the same hashes as its Python, and an install the same
  staged bundles, byte for byte (as round E1's packer did on all 26 bundles).
- **That needs a deterministic pipeline first.** Two rebuilds of the same inputs must give the same hashes. One
  cause was found and fixed in E1 (`terrain_rules.json`, the layers in hash-seed order); a determinism audit (two
  rebuilds under different `PYTHONHASHSEED`, hashes compared) finds the rest before any port relies on the oracle.
- The 348 OPFOR tests keep running against both paths while a step has both.
- Timings before and after, on a quiet PC, for every port.

## 4. Where the Rust lives (decided 2026-11-17)

- **Generic pieces go to the suite's crates:** anything another tool could use (DBX tree queries, the shader
  translator engine, image operations, the partition porter's matching) belongs in `bc2-formats` / `bc2-convert` or
  a new suite crate, with Python bindings in `bc2-py`.
- **OPFOR-specific orchestration goes to a crate in this repo** (`src\rust\opfor-pipeline`, depending on the suite's
  crates by path), with its own Python bindings so the existing scripts can call it step by step.
- **The drivers stay Python at first** (`rebuild_all.py`, the CLIs), calling into Rust function by function. Once a
  whole step is Rust, its driver becomes a Rust command; `rebuild_all` itself moves last, and can then run
  independent steps in parallel as a dependency graph (EDITOR_ARCHITECTURE.md 3.8, "Building").

## 5. Proposed order

| # | Port | Why first | Proof |
|---|---|---|---|
| 0 | Quiet-PC profile of a level build, `material_grid`, `bf1943_fx`, `wake_translate`; the determinism audit | sets the order on facts | two rebuilds, same hashes |
| 1 | Level-build DBX reading: read through the Rust tree (`parse_tree` / `parse_many`) instead of Python trees | ~208 s per level, generic; **round 0: largely done by E1 (50 s left, already Rust)** - replaced in order by the three fixes the round 0 profile found (role memo, parallel compiles, bundle reads once) and the XAS encoder | level outputs' hashes |
| 2 | `role_score` (donor shader choice) and dbxport's `_best`: algorithm first, then Rust | ~215 s per level; E1c showed an algorithm fix can win 10x before any port | merge and port outputs' hashes |
| 3 | The HLSL compile driver on all cores (the suite's `pcbuild`) | ~176 s per level plus `wake_translate` / `--clone`; Rust cannot speed the compiler, parallel runs can | identical compiled programs |
| 4 | `material_grid`, `bf1943_fx`, `pictures`: after their profile | 18 % of the rebuild together | step outputs' hashes |
| 5 | The shader translator (`wake_translate`, Xbox -> HLSL) into a suite crate | runs on 17,000+ programs per level; also the Dx9 port and the weapons / soldiers translation queued | the translator's differential test plus hashes |
| 6 | The install (`wake_install`, `ww2_level_install`): planning and staging in Rust | runs on every install | staged bundles byte for byte |
| 7 | The Onslaught tools, `testrun`, the rest: by profile | smaller | per step |
| 8 | `rebuild_all` as a Rust dependency graph, steps in parallel | the last big win once the steps are Rust | the whole hash set |

Each row is a round: ported, proven, timed, then the Python retired after a full test run.

## 6. Decided (the user, 2026-11-17)

- **Where the Rust lives:** as section 4 proposes - generic pieces in the tool suite's crates, OPFOR-specific steps
  in a crate in this repo (`src\rust\opfor-pipeline`, depending on the suite's crates by path).
- **Retiring OPFOR Python:** a ported step's Python is retired once the OPFOR tests pass and a whole rebuild gives
  identical output hashes with the Rust step in place.
