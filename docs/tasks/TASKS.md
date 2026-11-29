# Tasks

**Generated** by the suite's `tasks/build.py` from `<suite>/tasks/registry.toml`, the one task registry of every repository (round TK0, 2026-11-28): do not edit this page, edit the registry and run `python <suite>\tasks\build.py`. The suite's `ROADMAP.md` is written from the same registry.

810 tasks; the suite at version 0.38.0. Lanes: In progress 11, Ready to merge 7, Queued next 54, Queued: battlefield-opfor's phase 70, Queued later 147, On hold 30, Done 430, Dropped or merged 61.

- **Owner** is the round's branch (its worktree under `<rounds>/<round>/`).
- **After** lists the open tasks it waits for.
- A task's full scope, its decisions (who ruled, when, where) and its links: `python <suite>\tasks\build.py show <code>`.

## In progress (11)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| bfo-fix4 | bfo | host | battlefield-opfor fix round 4: Worktree bfo-fix4: about 15 uncommitted files (display mode, overlay, era names / era_ui, levelfix, window thread, VFS modes, BFBC1 port, opfor.ini); 0 commits; scope not written down anywhere. | bfo-fix4 (bfo) |  |
| HK1a-c | bfo | host | Host correctness (HK1a), level-fix mechanics (HK1b), the patch-site table check in bfo CI (HK1c): Branch hk1 (9 commits, 2026-11-28): HK1a-1 opfor-dll retired, era-setter caller check, per-level era tag parser, UI frame hook never calls a freed screen, the exe's TLS slot, the LB/FL list over-read shim, WW2 ... | hk1 (bfo) |  |
| PX1 | suite | tooling | The Python exit, part 1: OR16-rest (navregress, harness libraries, dbxparitylib, NavKit diagnostics, hpdview): Worktree px1 sits on OR16's WIP commit (1 ahead, 11 behind main); sub-worktrees harness (16 files) and navdiag (14 files) hold uncommitted work. Absorbs OR16. Queued again after the other rounds in flight. | px1 (suite) |  |
| SC1b-1 | xenolith, suite | shaders | SC1b-1: the BFBC1 level shaders' remaining causes A-H and the FB1.0 emitter / weather decisions: Running (_rounds/sc1b-1). Plan: case alias (A), the generalised template-layout path and fragment alias (B / C), the (stream, offset) element map (D), the Dx9 cut, sampler count and shadow contract (E-H), FB1.0 ... | sc1b-1 (xenolith, suite) |  |
| SC1b-2 | xenolith, suite | shaders | SC1b-2: BF1943's shaders (Wake and the other levels) on the proven rebuild input: Running (_rounds/sc1b-2). The BF1943 side of SC1's handoff, built from OPFOR's oracle-proven rebuild output (not the Antigravity-patched module); weapons and soldiers translated as a switchable output with the ... | sc1b-2 (xenolith, suite) |  |
| FIX6 | bfo | host | Fixes for VR2's findings: BFBC1 APT movie load crash (V1), BF1943 HUD icon-set null (V3), the exit report, BFBC2 JOIN GAME presence, the crash report: Running (_rounds/fix6, battlefield-opfor branch fix6). VR2's diagnoses V1-V7: aptcheck the BFBC1 loading and menu movies (unrelocated pools, the Try 0x8F operand layout), BF1943 menu/minimap/icons0 and icons_data ... | fix6 (bfo) |  |
| CV2 | bfo | bfbc1 | BFBC1 VO streams: referenced-SNS keys and --waves from every bundle under levels/<lv>/ incl. vo/en-00 (B21): Running (_rounds/cv2): bfo's port.rs and sns.rs report instead of dropping untranscodable streams. Same work as SETUP-AUD0's VO1 (BFBC1 VO stream data, B21), counted once here. | cv2 (bfo) |  |
| SC1 | bfo, xenolith | shaders | Shader coverage round 1 (from CA0's ranking): xenolith branch sc1: 2 commits (hlsl.rs synced with bc2-shader, an SM3 / Dx9 emission mode) plus an uncommitted frostbite-shaders crate; bfo-shaders worktree 3 files. Targets: Gunrack shaders, mp_beachhead_day1's PC ... | bfo-shaders (bfo), sc1 (xenolith) | [ca0-summary.md](../research/rounds/ca0-summary.md) |
| XM3-BFO | bfo | repos | XM3's battlefield-opfor half: opfor-cli on xenolith's frostbite-core: Running (_rounds/xm3-bfo): opfor-cli moved onto frostbite-core (bundle entries keep their size2, DBX text edits through DbxEdit's XML and import), commit 0cf0393 on branch xm3-bfo. | xm3-bfo (bfo) |  |
| DOC1-check | all | docs | The coordinator's DOC1 merge checks: DOC1 is merged in the suite, OPFOR and bfo; the coordinator's post-merge checks (references, private: and bfo: prefixes, the junction) are open. | the coordinator |  |
| TK0 | suite, bfo | repos | The progress trackers as one generated system: the task registry, its generator and check: tasks/registry.toml the source of truth; ROADMAP.md, battlefield-opfor docs/tasks/TASKS.md and the board generated; CHANGELOG, BENCHMARKS, PYTHON_STATUS and RELEASING re-scoped; the 46 review decisions applied | tk0 (suite, bfo) |  |

## Ready to merge (7)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| NAV-PARITY-RETAKE | suite | navai | Re-take the editor's game-tier nav_parity answers: Done on branch light1: the MP_005 overlay test (view_toggles mp_005_overlays_walk_and_modes) asserts per whatever path data the game copy holds (MP_005 has NavKit data in work/navkit_offline). The game-tier ... |  |  |
| HK0-table | suite | host | HK0's patch-site table (471 records) and its probe spec/probes/patch_sites.py: Suite branch hk0 1 ahead / 4 behind, unmerged; HK0's bfo side (the host-patching trail, 17 articles) is merged (38085e2). | hk0 (suite) |  |
| DP1 | suite | repos | The data root and BF1943's extracted data out of the retired operation-rising-sun folder: Branch dp1 4 ahead / 4 behind, worktree clean; quick tier 136/139 (3 layout-only failures pass with OPFOR_ROOT); Done row and a DP1-rest row drafted on the branch. | dp1 (suite) |  |
| CL-JUNC | private | repos | Remove the bfbc2-decomp-private junction: No bfbc2-decomp-private junction exists any more (none in Projects, battlefield-decomp-work holds only bfbc2-decomp and bf1943-decomp, no reparse points); the remaining mentions in the four repos are history and the ... | light1 (suite) |  |
| DC0-cite | suite | docs | Fix DC0's two wrong spec citations: ERA-LIC-1 now cites the two persistent-item checks at their function entries 0x652290 / 0x652420 (0x652380 / 0x6524C0 were mid-function), and spec/formats/animtree.md the run-time tree constructor 0xF69030 (0xF69140 ... | light1 (suite) |  |
| SKIN-REMAP | suite | pacific | The BF1943 hand-held weapons' remapped bone palettes proven by bone name (AUD-R1): 21 LOD meshes (K98, M18, Springfield, long knife, wrench): 133 of 133 palette slots name the same bone in BF1943's Xbox ske01 (147 bones) and BFBC2's PC ske01 (147); not a defect. _rounds/aud-fix1/skinremap.json. |  |  |
| UG-LAYOUT | xenolith | bfbc1 | BFBC1 vertex layouts in DICE's PC form: the stride rule and the instanced undergrowth layouts (AUD-D2, AUD-D3): xenolith bfbc1::build_pc_layout_body: stream-0 stride by DICE's rule (span <= 64: up to a multiple of 16; 190 of 190 DICE mesh layouts), the Xbox-only stream-2 format-0x20 element dropped, the stream table rebuilt ... | aud-fix1 (xenolith) |  |

## Queued next (54)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| LEVELFIX-COUNTS | bfo | host | Merge bfo-fix4's and HK1's level-fix counts (274 / 36): bfo-fix4 counts 274 level fixes and HK1's guard hit counters 36; one counting scheme (one table of fixes, each with its hit counter) when both branches merge | bfo-fix4, HK1a-c |  |
| ERA-TAGS | xenolith, suite, bfo | eras | The converters write each level description's real era tag (BC1 / PACIFIC), not the donor's BC2: HK1 measured it on 15 BFBC1 and 4 BF1943 levels: their level descriptions carry the donor's BC2 tag, so the host's per-level era parser (HK1a) cannot tell the era from the level. The WW2 port, the Onslaught port and ... | GM2 |  |
| CV3 | xenolith | pacific | BF1943 occluders + irradiance through xenolith's existing converters, MESH_FLAGS re-enabled; hut children source search closed: BF1943 occluders + irradiance through xenolith's existing converters, MESH_FLAGS re-enabled; hut children source search closed. CT1 impact: broken; when: now (bundle_port.rs, not SC1 files; tell WW2B0); 2 tracker ... |  |  |
| NRM-BC3 | suite | formats | Texture formats 19 / 20 are BC3, not BC5: every converter, writer and texqa: The suite's converters and texqa still treat texture formats 19 and 20 as BC5, but the game creates them as BC3 (0x9D7850 on Dx10 / 11, 0x9D6A30 on Dx9; found by RQ-DX9). Audit every converter and writer that maps or ... |  |  |
| XM4 | suite, xenolith | repos | bc2-shader (with SM3) and bc2-xma into xenolith: After SC1-SM3. Proof: the translator's recorded answers; XMA-DEC-1. Size M. | SC1-SM3 |  |
| XM6 | xenolith, suite | repos | Move the suite's Onslaught install (stages 1-14, audit, Napisal fixes, driver) into xenolith ports/bfbc2-console with OR13's oracles: Split out of the XM5-XM8 family (2026-11-28 TK1); the user ranked it in the decoupling group. move the suite's bc2-install onslaught (stages 1-14, audit, Napisal fixes, driver) into xenolith ports/bfbc2-console with ... |  |  |
| XM7 | xenolith, suite | repos | WW2 level build, install closure, shared bundles and registration from the suite's ww2build Rust into xenolith ports/bf1943: XM7 core (the L round of the XM5-XM8 family; split out 2026-11-28): the suite's 46-function ww2build Rust and the remaining WW2 Python (shader tools, console-convert terrain / texture, havokport); proof against the ... |  |  |
| SETUP-P0 | bfo, xenolith | release | Setup: preflight by hash and version, disk / RAM, no silent skips: preflight by hash and version, disk / RAM, no silent skips |  |  |
| SETUP-G2 | bfo | release | Setup: manifest writer, cache bootstrap before any port, the Vietnam split and toggle: manifest.toml writer from the mode table; cache bootstrap (startup-00 from engine Package/async, overlay-00 from engine Dist, bundleManifest from engine Dist) before any port; Vietnam split + toggle (reuse ... |  |  |
| SETUP-G3 | bfo | release | Setup: fold the loose fix-up commands into the steps; B36 (Oasis = MP_Ignition_Day1); SectorOffsets for every BFBC1 level: Also covers CT1's CV9 (the BFBC1 Oasis name, with a test). fold bfbc1-menu-fix (loop guard), rename-xenon-atlases, bfbc1-fonts-merge, native-menu placement and the ww2-common base into the steps; B36 (Oasis = ... | SETUP-G2 |  |
| SETUP-G1 | bfo | release | Setup: the step-graph runner, the ledger (repair / uninstall / opt-out) and headless `opfor-cli install`: the step graph runner with per-step input-hash cache, the ledger (repair / uninstall / per-era opt-out), `opfor-cli install` headless mode; Setup calls it | SETUP-G2, SETUP-G3, SETUP-P0 |  |
| XM5 | xenolith, bfo | repos | A ledger, atomic writes and stages in xenolith, adopted by bfo's Setup: XM5 of the XM5-XM8 family (split out 2026-11-28): the suite's ledger, atomic writes and stage runner become xenolith's, bfo adopts them (SETUP-G1's ledger builds on it). |  |  |
| SC1-SM3 | suite, xenolith | shaders | Port SC1's SM3 emission back into the suite's bc2-shader: XM0 prerequisite before XM4: the shader translator has forked (XM0 high #3). | SC1 |  |
| XM1-FMT | bfo | repos | `cargo fmt --all` across battlefield-opfor, as one commit after the open branches merge: XM1's checks need the workspace formatted; formatting now would conflict with every open battlefield-opfor branch (bfo-fix4, hk1, bfo-shaders, da0), so it is one formatting-only commit after they merge | bfo-fix4, HK1a-c, SC1 |  |
| DA0-apply | all | repos | The data migration through bfbc2 data apply: 155-step plan: 102 GB moved by renames, 25.9 GB stale scratch deleted, about 12 GB of game copies hard-linked to retail, 92 dangerous junctions removed (links only); waits for OR13, PX1, DP1 and SC1 (bfo-fix3 done). | DP1, PX1, SC1 |  |
| DP1-rest | suite | repos | Remove the old BF1943 path fallback (operation-rising-sun): Once the data sits in _data/extracted/bf1943: BF1943_OLD_XENON / BF1943_WORKSPACE, bf1943src::OLD_XENON and their test go; spec B43-SRC-1. | DA0-apply, DP1 |  |
| XM3B | suite, xenolith | repos | The suite on xenolith's frostbite-core by tag: bc2-formats' fbrb / dbx / dbxedit / xmlinst / apt / bigf modules become re-exports: After XM3 is merged and pushed and xenolith is tagged: bc2-formats depends on frostbite-core (git tag, no local patch in the lock) and re-exports its modules; culltree / shaderdb keep using them ... |  |  |
| XM3C | suite, xenolith | repos | The other copied format families into xenolith (XM0's 97-100% copies: PE, wave, audioframe, aimanim, meshdata in x360-frostbite; STFS / XISO, Havok, Granny in platform / middleware): Diff each copy against bc2-formats, keep the suite's code, delete xenolith's, one family per commit; the APT BE-to-LE movie converter (apt::convert_bigf_be_to_le) checked against aptmodel's little-endian write on the ... |  |  |
| XM9-XM11 | suite, bfo, OPFOR, xenolith | repos | The suite stops locating OPFOR, bfo builds from the ports, OPFOR retired: XM9 data-root installs replace OPFOR_ROOT; XM10 bfo builds its modules from the ports, drops opfor-dll's duplicates (covers MV0 rank 7); XM11 tag, archive bundle, RETIRED record. The opfor-dll item is struck once hk1 ... | HK1a-c |  |
| NK-PREP-R | suite | navai | `navkit prepare` in Rust (NAV-MP1 still runs the Python prepare): navkit prepare in Rust (NAV-MP1 still runs the Python prepare) |  |  |
| SC1b-3 | xenolith, suite | shaders | SC1b-3: the console Onslaught levels' shader state, from suite main after OR13: Read the OR13 report and BENCHMARKS for the console shader state, prove the OR13 oracle still matches, then translate per the shader-100 ruling (ONS-SH1 is the same work in Setup). |  |  |
| SC1b-4 | xenolith, suite | shaders | SC1b-4: the translator's fork pair kept identical (xenolith hlsl.rs and the suite's bc2-shader): Every translator change goes to xenolith platform/x360-xenos-shader hlsl.rs and the suite's rust/bc2-shader hlsl.rs (byte-identical apart from the crate name and the SM3 additions), and plan.rs / shadertranslate.rs ... |  |  |
| NAVREGRESS-HELP | suite | tooling | `navregress --help` starts a full regression instead of printing its usage: Found 2026-11-28: the Python navregress.py treats --help as a level filter and runs every level. Answered in Rust by PX1 (bfbc2.exe navregress parses its arguments first; --help prints the usage, runs nothing) | px1 |  |
| PX2 | suite | tooling | The Python exit, part 2: every 'partly' file finished: PYTHON_STATUS: 18 files, 13,160 lines (BF1943 import steps, audio / texqa, granny / shapes references), each with parity on real data. |  |  |
| PX3 | suite | tooling | The Python exit, part 3: the 'stays Python' files reversed: pcbuild (d3dcompiler from Rust), xdiff, xenos_exec, shaderview previews (wake_preview / weapon_preview), testrun and playtest.py, sample_all. Absorbs the OPFOR-in-Rust rows' last leftovers. |  |  |
| PX4 | suite | tooling | The Python exit, part 4: PY1 (every bc2-pyrt use replaced, 58 twins retired): Duplicate of the ROADMAP's PY1 row (merged here): DICE behaviour kept with evidence, Python-isms made spec rules or decided against DICE data; ONS4-S7's self-clone suspicion settled by OR13. |  |  |
| PX5 | suite | tooling | The Python exit, part 5: tests in Rust with the synthetic corpus: Duplicate of the ROADMAP's 'Tests in Rust' row (merged here): 193 test files (53,204 lines), corpus generated from the spec so CI runs without the game. |  |  |
| PX6 | suite, OPFOR | tooling | The Python exit, part 6: the plumbing, then every .py deleted: suite_paths, bfbc2core, bc2-py / maturin, run_tests.py, the stays scripts as Rust benches; OPFOR's callers switched to bfbc2.exe; test_repo refuses new .py. |  |  |
| PX7 | suite | tooling | The baselines: functionality, performance, accuracy / parity; bfbc2 baseline: Feature matrix with golden runs, idle-PC timings and peak memory, the WW2 / Onslaught oracles and NavKit's DICE rows; run in CI where no game data is needed. |  |  |
| CL-DEVNOTES | OPFOR, private | repos | Move OPFOR's DEVELOPMENT_NOTES to the private repository after OR13: DOC1 left it in OPFOR because OR13's branch edits it; it is one of the 8 decompiler-tainted documents. |  |  |
| CL-OPFOR-WORK | OPFOR | repos | Delete OPFOR's stale stage scratch (~27 GB) and the levels cache (~15 GB) after OR13: Deferred by the user 2026-11-28 (not now): OPFOR work/ stays untouched. The plan (folders and sizes: combat_a/b, console_deps and the other console_* scratch except console_cull, menus, sectoroff = 24.4 GB ... |  |  |
| CL-ROUNDS | all | repos | Delete the round report copies and merged worktrees under _rounds: Part done 2026-11-28 (round light1): 56 merged worktrees removed (suite 24, battlefield-opfor 21, xenolith 7, OPFOR 4), 17 rust-targets folders deleted. Left: cv2, fix6, xm3-bfo (registry shows them running), ww2b3 ... |  |  |
| JS0-actions | all | repos | JS0's clean-up actions: Round light1 did the worktree and stale-target part (CL-ROUNDS) and found CL-JUNC already done. Not done: the other tier A rows (round scratch ca0 / mc0 / xbm0 / bfo-live, retired C# binaries, shaderview ... |  |  |
| AV-P1 | suite | editor | Asset viewer P1: Geometry & LODs: Shows: parts, LOD chain, vertex declaration + stride, topology (strip / list), bounds, index buffer; compare: part table, stride, indices, decoded streams vs the Xbox source / DICE twin / the stock asset a mod ... | AV-P13 |  |
| AV-P13 | suite | editor | Asset viewer P13: Compare-to-ground-truth mode (all panels) + DBX field diff: Shows: pairing (Xbox source by name, DICE twin, the stock asset a mod replaces, an imported file), field diff, pass / fail per check, JSON report; headless batch (bfbc2 assetaudit) for audit sweeps. Reader: all ... |  |  |
| AV-P2 | suite | editor | Asset viewer P2: Textures by channel: Shows: format, flags, mips, R / G / B / A, normal maps as the game reads them (BC3 x=alpha, y=green, z rebuilt), mip coherence, decoded diff vs source / twin / imported file. Reader: bc2-convert texcheck + texture ... | AV-P13 |  |
| CLI-RENAME | suite, OPFOR, bfo, xenolith | tooling | The suite's CLI binary bfbc2.exe renamed to bc2tools.exe, with a forwarding bfbc2.exe shim for one release: User ruling 2026-11-28, part of the PR1c naming work. Scope: the binary name in bc2-cli and every reference to it in the suite (docs, run_tests, CI workflows, scripts, include_str! keyed help text, environment ... |  |  |
| CUI0 | bfo | menus | BFBC2 Xbox controller-look inventory and field compare against the PC (platform_buttons, settings controller pages, HUD layers, safe area): Read-only (CT1's console-only UI items, back in scope by the 2026-11-28 console-menu ruling): the reference for every era's controller look. Tracker mapping: XBM5 (BF1943 fonts, collectibles, credits), XBM6 (BFBC1) ... |  |  |
| CV4 | xenolith | tooling | Coverage counts hash-identical DICE twins as native (xenolith coverage.rs) and the tracker reads the same rule; drop the two sourceless boat rows: Coverage counts hash-identical DICE twins as native (xenolith coverage.rs) and the tracker reads the same rule; drop the two sourceless boat rows. CT1 impact: classification; when: tracker side now (coordinator) ... |  |  |
| CV5a | xenolith | bfbc1 | BFBC1 dedup content proof: every removed vehicle/weapon partition field-compared with PC mp_common (BC1-DICE): BFBC1 dedup content proof: every removed vehicle/weapon partition field-compared with PC mp_common (BC1-DICE). CT1 impact: unverified; when: now; 3 tracker items; groups: bc1-dedup-content. |  |  |
| CV5b | xenolith | bfbc1 | BFBC1 animation-tree oracle on a BFBC2 Xbox tree whose PC twin DICE ships: BFBC1 animation-tree oracle on a BFBC2 Xbox tree whose PC twin DICE ships. CT1 impact: unverified; when: now; 1 tracker items; groups: bc1-animtree-oracle. |  |  |
| CV5c | xenolith | bfbc1 | BFBC1 Havok sanity guard: record which 5 of 226 hit it, decode, fix the converter: BFBC1 Havok sanity guard: record which 5 of 226 hit it, decode, fix the converter. CT1 impact: broken; when: now; 1 tracker items; groups: bc1-havok-guard. |  |  |
| DL1 | suite, bfo, xenolith | tooling | The GUIs brought in line with the design tokens: xenolith's apps/xenolith/src/theme.rs reads only 19 colour tokens, uses egui's default fonts instead of Plex, and its token mapping breaks the rules (inputs on ground, all text ink, control borders line, pressed = ... |  |  |
| NAV-ROWGAP | suite | navai | levelobjects reads placement transforms from the binary .dbx (the DBX denormal trap): Root cause of nam_mp_006's map-wide straight gaps: positive denormal singles in StaticModelGroupEntity transforms misprinted by the XML. Fix: levelobjects (Python and the Rust port ... |  |  |
| SCR1 | xenolith | shaders | SC1-rest: full compiler messages in the logs + causes.py buckets on the first error (fixes the unproven X4008 rows): SC1-rest: full compiler messages in the logs + causes.py buckets on the first error (fixes the unproven X4008 rows). CT1 impact: donor; when: inside SC1 or right after; 29 tracker items; groups ... |  |  |
| SCR10 | xenolith | shaders | SC1-rest: the Mark V's own Xbox programs translated: SC1-rest: the Mark V's own Xbox programs translated. CT1 impact: donor; when: after SC1; 1 tracker items; groups: sc1-markv-translation. | SC1b-2 |  |
| SCR2 | xenolith | shaders | SC1-rest: SM3 sampler map from live tfetch samplers (X4509): SC1-rest: SM3 sampler map from live tfetch samplers (X4509). CT1 impact: donor; when: inside SC1 or right after; 7 tracker items; groups: sm3-x4509-sampler-map. |  |  |
| SCR3 | xenolith | shaders | SC1-rest: meshless billboard entries get DICE's billboard layout: SC1-rest: meshless billboard entries get DICE's billboard layout. CT1 impact: donor; when: after SC1; 22 tracker items; groups: billboard-meshless-layout, billboard-no-parts. | SC1b-1 |  |
| SCR4a | xenolith | shaders | SC1-rest: undergrowth instancing-kind key compare (plan.rs byte 4) + validator: SC1-rest: undergrowth instancing-kind key compare (plan.rs byte 4) + validator. CT1 impact: donor; when: after SC1; 46 tracker items; groups: undergrowth-instanced-layouts. | SC1b-1 |  |
| SCR5a | xenolith | shaders | SC1-rest: entry matching by material map for ported meshes named after DICE materials: SC1-rest: entry matching by material map for ported meshes named after DICE materials. CT1 impact: donor; when: after SC1; 2 tracker items; groups: ported-mesh-dice-material-names. | SC1b-1 |  |
| SCR6a | xenolith | shaders | SC1-rest: KEEP_DONOR limited to hash-identical DICE parts; BF1943-only glass translated, part 1: SC1-rest: KEEP_DONOR limited to hash-identical DICE parts; BF1943-only glass translated, part 1. CT1 impact: donor; when: after SC1; 4 tracker items; groups: keep-donor-glass. | SC1b-1 |  |
| SCR7a | xenolith | shaders | SC1-rest: SM3 interpolator packing (dedupe VS outputs, constants to PS) vs DICE MatMask Dx9: SC1-rest: SM3 interpolator packing (dedupe VS outputs, constants to PS) vs DICE MatMask Dx9. CT1 impact: donor; when: after SC1; 48 tracker items; groups: sm3-interpolator-packing. | SC1b-1 |  |
| SCR8a | xenolith | shaders | SC1-rest: X4505 temporaries, sequential per-layer blocks: SC1-rest: X4505 temporaries, sequential per-layer blocks. CT1 impact: donor; when: after SC1; 65 tracker items; groups: sm3-x4505-temp-limit. | SC1b-1 |  |
| TAG-BACKFILL | suite | release | Tag the suite's versions 0.25.0 to 0.37.0 on their merge commits: RELEASING.md tags every released version; v0.9.0 to v0.24.0 are tagged, 0.25.0 to 0.37.0 (2026-11-23 to 2026-11-27) were merged without the tag step. Each tag on the merge that wrote its VERSION; pushing them is the ... |  |  |

## Queued: battlefield-opfor's phase (70)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| MV0-9 | bfo, OPFOR | menus | The BFBC2 menu patches, Ad-Hoc / catalogue hooks, the Onslaught menu picture: OPFOR's 12 BFBC2 menu patches (B9: the BFBC2 blade shows the online login), Ad-Hoc list 0x9421F0, digitless names 0x95178F, mode-name redirect 0x956C2F, the Onslaught menu picture and loading text. Size M. SP-2 (done ... |  |  |
| MV0-11 | bfo | persistence | Persistence hardening: all_progression, the PERS-SCORE-2 kills fix (C10), the stats screens' ini keys, stats per era; atomic stats.txt and save_ini's [unlocks] / [redeemed] done in bfo-fix3. Licence grants excluded (deferred). SP-2 (done ... |  |  |
| STOCKMP-NEXT | bfo | navai | The battlefield-opfor bot family: the stock-MP AI's next layers, with BOTS-SCOREBOARD, BOTS-KITS, BOTS-BREACH and BOTS-COMMAND: Conquest re-targeting on capture, squads, vehicles, patrols; bfo tracks it now | AIS-rest2 |  |
| INP0-INP6 | bfo, OPFOR | input | Controller and keyboard / mouse input for every era: Standard scheme first, then each game's own as default with a switch; data from the user's discs, never shipped; supersedes OPFOR's CONTROLLER_PLAN (aim assist, rumble, presets, PS pads). Also covers OPFOR's rumble ... |  |  |
| XBM5 | bfo | menus | BF1943's Xbox bundle under its own name: menu/main/mainmenu_bf1943 built from the pristine Xbox bundle (movies through the XBM1 pass, Xbox textures to ITexture, XMA to EA-XAS), the name thunks at the two UI +0xC3F20 sites 0x9294E0 / 0x9098B0, registration ... | HUB0-HUB5, LOC1, XBM2, XBM9 |  |
| XBM6 | bfo | menus | BFBC1's bundle: re-staged from pristine, the campaign flow: menu/main/mainmenu_bc1 from the pristine Xbox bundle (movies through the XBM1 pass, no mouse code, the NaN loop guards), the name thunks, registration, the campaign flow (newSP / continueSP / querySavedGames), the ... | HUB0-HUB5, XBM2, XBM3, XBM9 |  |
| XM3D | bfo | repos | battlefield-opfor's BFBC1 install re-run on the fixed writers: The installed modules/bfbc1 and cache bundles were written by xenolith's old writers (corruption.json: the 8 MP descriptions' [00 00] scalars, build_overlay zipped, SectorOffsets as texts, a duplicated shaders ... |  |  |
| BOTS-COMMAND | bfo | navai | Squad / tactical / strategic command layer: Issue native AI orders at runtime; first experiment: inject one order | AIS-rest2 |  |
| BOTS-SCOREBOARD | bfo | navai | Every bot named and on the scoreboard: Both teams listed like players; bfo tracks it now | AIS-rest2 |  |
| BOTS-KITS | bfo | navai | Randomised MP kits for bots: All four classes with varied loadouts; bfo tracks it now | AIS-rest2 |  |
| BOTS-BREACH | bfo | navai | Breach links through destruction: Precomputed links enabled when a wall part is destroyed; bfo tracks it now | AIS-rest2 |  |
| AIRRAID | bfo, OPFOR | pacific | Pacific War: the air raid as a battlefield-opfor host round (with BFBC-M4's entity factory), exact BF1943 fidelity: Branch ww2/air-raid parked (34 ahead / 176 behind, last 2026-11-15) with a 19.7 GB game / work copy in _rounds/airraid; next a human run. Repair stations and Air Superiority / Coral Sea were done 2026-11-14 (the ... |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| WW2-OPTOUT | bfo | release | WW2 (Pacific War) opt-out in battlefield-opfor's installers: MV0: 'WW2 opt-out: partly'. Also the [dev] level auto-start into Wake becomes an explicit dev option, dropped at release. |  |  |
| BC1-DICE | bfo, xenolith | bfbc1 | Prove the BFBC1 conversion against DICE's own PC versions of shared assets: Three-repo plan step 3 (DICE's PC bc1_* maps as oracle); conversion-depth rule. AUD-CV1's AUD-D1 (2026-11-28): xenolith bfbc1/dedup.rs takes a path match with DICE's PC mp_common for a content match, so 902 BFBC1 ... |  |  |
| BFO-DEFECTS | bfo | bfbc1 | Open bfo defects no round owns yet: B21 BFBC1 VO stubbed (6,449 of 6,570 Waves), B26 BFBC1 saved-games list (to confirm; or LS3), B15 / B17 rest / B18 root (to confirm), B34 dead opfor.ini keys. |  |  |
| EP1-EP4 | bfo | eras | Each era's own gameplay data model through engine patching: EP1 static (S), EP2 era-table columns + 0x459530 redirect + repoint + KitConfig thunk + validator (with GM2), EP3 bucket-to-slot cave (only for >4 kit ranks), EP4 career per era and PERS-SCORE-2 attach; live runs ... |  |  |
| GM2 | bfo | eras | Native eras' engine patch set in the host, on GM4's host era table: Fixes B10 (parser forces the active era, ERA-OPF-2) and B11 (era numbers); every range digest-checked first; with EP2. |  |  |
| GM3 | bfo | eras | Each era's complete data set, registered: Mode partitions, menu / HUD config, tips, icons, shared-config clone, award / stats categories; WW2 level descriptions drop nam (ERA-LIC-3); fixes B13. |  |  |
| HUB0-HUB5 | bfo | menus | The in-engine 4-blade hub: HUB0 static (with UI0), HUB1 mutable router (UI6a), HUB2 superset registration (UI6b), HUB3 hub v0 via host overlay, HUB4 APT hub movie, HUB5 grafted Back buttons. |  |  |
| MV0-12 | bfo, suite | editor | The map-editor export install in battlefield-opfor: bfo has no install path for the editor's exports; build on bc2_install::mapedit / IN1. Size M. |  |  |
| MV0-13 | bfo, suite | host | Dev and research hooks; testrun and the crash reader retargeted at bfo: The 51 diagnostic probes, [dev] virtual_pad, testrun / playtest and the crash-reader format pointed at OPFOREngine.exe. Size M. |  |  |
| MV0-15 | bfo, OPFOR | tooling | Behaviour tests on battlefield-opfor's Rust host (the C++ test port dropped); the docs condensed: The research / notes move is done (DOC1); the C++ tests are left. Size M. |  |  |
| QM | bfo | menus | Quick match: a mode and map picker authored in each menu's own style: From the LV decision to keep quick match; new-screen work (MC0 option 3) once UI1 / UI3 exist. | UI0-UI3, XBM2 |  |
| UI7 | bfo | menus | Console / PC menu variants by input device (extern.opforDevice and its event): battlefield-opfor half of the UI family; UI4 = XBM2, UI5 = HUB3 / HUB4, UI6 = HUB1 / HUB2 (duplicates noted, counted once). Shrunk to UI7: UI4 is XBM2, UI5 HUB3-HUB4, UI6 HUB1-HUB2, so each piece of work has one owner | XBM2, XBM7 |  |
| APT-AP1 | bfo | menus | addProperty in the PC APT runtime: Implement addProperty in the PC APT runtime (needed by the console movies). | XBM9-EXT |  |
| CUI-PS3FIX | bfo | input | prompts.rs writes 'PS3' instead of 'Ps3' and the art does not refresh: Fix prompts.rs: write 'Ps3' (not 'PS3') for PlayStation pads and refresh the art on a device change. XBM3 item S6: write 'Ps3' for PlayStation pads and 'Xenon' for keyboard/mouse in console eras until the key-cap ... | XBM3 |  |
| CV10a | bfo | eras | Per-era HUD: BFBC1 era-1 lookups point at its own hudConfig / icons / GameTips: Per-era HUD: BFBC1 era-1 lookups point at its own hudConfig / icons / GameTips. CT1 impact: donor; when: after SP-2; 3 tracker items; groups: bc1-hud-own, era-hud-assets. |  |  |
| CV10b | bfo | eras | Per-era HUD: BF1943 stand-ins (U1, U6, U7) to its own data, part 1: Per-era HUD: BF1943 stand-ins (U1, U6, U7) to its own data, part 1. CT1 impact: donor; when: after SP-2; 3 tracker items; groups: era-hud-standins. |  |  |
| CV10c | bfo | eras | Per-era HUD: BF1943 stand-ins, part 2 + offline validator: Per-era HUD: BF1943 stand-ins, part 2 + offline validator. CT1 impact: donor; when: after CV10b; 3 tracker items; groups: era-hud-standins. | CV10b |  |
| CV11a | bfo | pacific | BF1943-only classes (aircraft HUD tracker etc.): registration in the host, part 1: BF1943-only classes (aircraft HUD tracker etc.): registration in the host, part 1. CT1 impact: broken; when: bfo phase; 1 tracker items; groups: missing-bf1943-classes. |  |  |
| CV11b | bfo | pacific | BF1943-only classes, part 2 + converter stops dropping them: BF1943-only classes, part 2 + converter stops dropping them. CT1 impact: broken; when: after CV11a; 1 tracker items; groups: missing-bf1943-classes. | CV11a |  |
| CV11c | bfo | pacific | Coral Sea plane-death crash: fault-report decode (needs the live repro first): Coral Sea plane-death crash: fault-report decode (needs the live repro first). CT1 impact: broken; when: after LIVE-CT1; 2 tracker items; groups: coral-sea-crash, hut-c7-live. | LIVE-CT1 |  |
| CV12d | bfo | menus | Menu UI sound selection RE (static) then BF1943 front-end waves: Menu UI sound selection RE (static) then BF1943 front-end waves. CT1 impact: donor; when: bfo phase; 2 tracker items; groups: menu-ui-sounds-re. |  |  |
| GRK1 | bfo | menus | Gunrack meshes and textures: the 40 skinned mesh sets, 41 MeshData, Granny models and the 40 animations (ske01, export1p), 73+ textures and UICamera_Mesh converted for real (replacing the donor copy), in the converter Offline proof: mesh / ... | XBM6 |  |
| GRK2 | bfo | menus | Gunrack per-scene shaders: each scene's <name>/Shaders database on PC (Dx9 / 10 / 11) from SC1a, not the mp_012gr donor Live steps: L-GR3: Dx9 / 10 / 11 Offline proof: every scene's shader database resolves every mesh's material (shaderdb check) | GRK1 |  |
| GRK3 | bfo | menus | Gunrack host glue and the weapon row: setGunrackWeapon / zoomGunrackCamera, extern.currentGunrackWeapon (11-12 field row from the side table XBM9 writes), right-stick rotation and zoom through the view's camera matrix Live steps: LT-B5 / L-GR2: all 40 ... | GRK2, HK4, XBM9 |  |
| GRK4 | bfo | menus | Gunrack polish: lighting / fov parity with the captures; the redeem button left as an ownership flow (hidden only if the ruling says so) Live steps: captures compared Offline proof: Decision needed: the Gunrack's redeem button: an ... | GRK3 |  |
| HK-R1-R7 | bfo, suite | host | Guard retirement, each after its converter fix: R1 character physics, R2 AI settings, R3 Havok packfiles, R4 ANT animation, R5 BFBC1 reference closure (~100), R6 shader-database staging, R7 stock-map AI data; a guard goes when L3 shows zero hits. Absorbs TASKS ... |  |  |
| HK2 | bfo | host | Host moves and replacements: era_ui onto the HUD 0x7764F0 / the command registry (with XBM2), intro watchdog and pad aimer as pointer walks, stats listener redirect, the ports, IcmpSendEcho / IPv6 in the network guard, WW2 ini switches. Size ... |  |  |
| HK3 | bfo | menus | The missing hooks for the console menus: userLogin / settingsLoaded senders, menu callback pointer 0x1BEAAF8, HUD getter 0x777B30, generic getter 0x95A1B0, the event filter; with XBM2 / XBM3. Size M; live run L5. Build plan (XBM34-0): HK3 -> XBM2 -> LV1 -> ... |  |  |
| HK4 | bfo | menus | The UI 3D scene glue: loadScene 0xFA8D80, bind body 0xFA4BF0, createView 0xFA4550, 0xFA7EB0; with the GRK rounds. Size M. | HK3, XBM2 |  |
| LOC1 | bfo | menus | (new) BF1943 localisation merge: find BF1943's LANGUAGE_*_NORMAL.BIN, list the keys the BF1943 movies use, append the missing ones to the era localisation (MENU-ED-10) Live steps: LX-B6 (with XBM5's fonts): no missing-key text on BF1943 pages New ... | XBM9 |  |
| LS2 | bfo | menus | BFBC1 server list: setServerFilter + serverList from maps.ini / server_browser.rs; joinMultiplayer to the local host Live steps: L-LS2: BFBC1 mp server list shows the installed maps and joins one Offline proof: host tests: rows from ... | LV1, XBM4 |  |
| LS3 | bfo | menus | BFBC1 saves (B26): fix the profile.rs:288 / hooks.rs:473 bypass of case 0x81 -> 0x76AE90; querySavedGames Begin / End, savedGames rows, mapCompletionName / mapCompletion Live steps: LT-B6: sp page shows saved games; continueSP loads ... | XBM3, XBM4 |  |
| LS4 | bfo | menus | Leaderboards and friends (then unhidden): setLBListPageNr -> requestLBList -> LBListReady -> lbList / lbLocalUserInfo (19 per page) from the local stats; friends empty; the LV3 filter for leaderboards removed Live steps: L-LS4: leaderboard pages of both ... | LV3, XBM4 |  |
| LS5 | bfo | menus | Per-era careers; BF1943's award grid: BF1943 8 x 6 grid via awardGridCursor / awardGridQuery / awardGrid[0] and rankData (50 ranks, 25 insignia: the user's decision), weaponUnlock; from OPFOR's awards.json and the career files Live steps: L-LS5: BF1943 ... | GM3, XBM3, XBM4 |  |
| LS6 | bfo | menus | BFBC1 award import and engine: the 15 x 16 grid, awardProgressList, setActiveAward / setActiveAwardInRound, an award engine from BFBC1's rules (disc import) Live steps: L-LS6: an award earned in a BFBC1 round appears in the grid Offline proof ... | XBM4, XBM8 |  |
| LS7 | bfo | menus | BFBC1 dog tags (then unhidden): dogTagListReady / setDogTagListPage / dogTagList (19 per page) from a knife-kill log; the LV3 filter removed Live steps: L-LS7: dog tags page fills after a knife kill Offline proof: host tests | LV3, XBM4, XBM8 |  |
| LV1 | bfo | menus | Host answers and command remaps for sign-in and presence (B28): first LV0's remaining static items (0.3 h); then readyToLogin -> userLogin -> settingsLoaded; presenceRequestOnline answered locally (BF1943 presenceConnected; BFBC1 presenceConnecting then presenceConnected) ... | XBM2 |  |
| LV2 | bfo | menus | The operand patch table (E3) in the rewrite pass: the pass gains guard retargets: E3a u8 constant index in platform == 'Xenon' guards, E3b '== Ps3' flips (12 12 -> 17 73); BFBC1 MP gate 0x35F40, BF1943 start-page gate 0x1FF38 and auto sign-in 0x205D8; each site ... |  |  |
| LV3 | bfo | menus | Appended filters (E4): the dropped commands' buttons, leaderboards and dog tags hidden: appended frame actions that filter each page's menu arrays so focus compacts: Live / party / marketplace / gamer card buttons and prompts (sites in the trace rewrite_tables), BF1943 squad entry, the tutorial entry ... | LV2 |  |
| LV4 | bfo | menus | The combined live block: the live steps of every round above in one approved session series, in dependency order, with the agent_rules live protocol Live steps: all L-* / LT-* / LX-* steps listed per round Offline proof: |  |  |
| MMAP0 | bfo | menus | 3D minimap static: whether bfo-fix3's MinimapTexture keeps the HUD off mode 1; mode 1's draw / update / zoom; the module hooks 0x921CDB / 0x921CF7; the setter's camera writes Offline proof: static notes (decomp-work) + results JSON |  |  |
| MMAP1 | bfo | menus | 3D minimap: one level: minimap_final / minimap_raw and minimap_scenesettings converted for one BFBC1 level, no minimap texture (description +0x158 = 0), icons_data from XBM9 Live steps: L-MM1: the 3D minimap draws, updates and zooms in a ... | MMAP0, XBM8 |  |
| MMAP2 | bfo | menus | 3D minimap: the other 14 levels: the remaining 7 MP and 7 SP levels Live steps: L-MM2: each level's minimap draws once Offline proof: per level as MMAP1 | MMAP1 |  |
| ONS-M1 | bfo | onslaught | Onslaught front end now: DICE PC menus plus a host-fed Onslaught page: Onslaught front end, first half: DICE's PC menus with a host-fed Onslaught page. | APT-AP1 |  |
| PAC-SYSTEMS-BFO | bfo | pacific | The Pacific War systems' DLL parts carried over to battlefield-opfor's host (DMZ, repair stations, Air Superiority, landing gear, loading, VO): PAC-SYSTEMS stays done in Project OPFOR; its DLL-side features are rebuilt on battlefield-opfor's host | HK2 |  |
| TEX-L8 | bfo, OPFOR | pacific | Wake reinstalled from the WW2 pipeline's current build (17 L8 tails unpadded, 8 orphaned short-name tinted bakes): AUD-D4: bfo's modules/bf1943/levels/wake_island_s/level-00.fbrb is the 2026-11-16 install: 17 L8 textures with unpadded 2 x 2 / 1 x 1 levels and flag bit 1 (the converter of before WW2-ORC1, kept by a skip) and 12 ... |  |  |
| XBM2 | bfo | menus | (= UI4) one command registry, one value registry, one event sender; era_ui off 0x753540: per-era pass / rename / emulate / drop table (the routes files' host column becomes the registry's rows); constant externs answered (isTrial 0, hasCoralSea 1, trialTimeLeft 0, canChangeStorageDevice 0 ... | HK3 |  |
| XBM3 | bfo | menus | The console services that keep state, per era: profile handshake answered once (hasProfile 1, the auto-save notice once), savingStart / savingStop around saves, settings / saves / stats in the era's own Documents folder, memCardResponse / storage acknowledged ... | LV1, XBM2 |  |
| XBM4 | bfo | menus | The console list service (includes LS1, the service core): first LS0's remaining static items (0x5B / 0x5C call semantics, 0.3 h); setArray* / refreshArray / setArraySelection / popupRequest answered synchronously with activeArrayReady; on the PC list registry 0x919120 where ... | XBM2 |  |
| XBM4B | bfo | menus | Start routes of the console list pages: The start routes (XBM34-0 build plan) after XBM4; hours a placeholder until scoped. | XBM4 |  |
| XBM6-BRIEF | bfo | menus | Mission briefing movies via a level-load hook, and credits: Mission briefing movies played through a level-load hook; credits done together with XBM9. | XBM6, XBM9 |  |
| XBM6-CUT | bfo | menus | BFBC1 cutscene async bundles staged under DICE's PC names: BFBC1's cutscene async bundles staged under DICE's PC names, faithful. | XBM6 |  |
| XBM6-LIVE | bfo | menus | XBM6 live run: One live run covering the BFBC1 front end (user-approved run needed). | XBM6 |  |
| XBM6-STATS | bfo | persistence | BFBC1 persistence and per-era stats: Persistence and per-era stats for the BFBC1 console front end. | XBM6, XBM3 |  |
| XBM7 | bfo | menus | Keyboard and mouse in the console menus: host translation of mouse and keys to pad events through 0xF82020 (A 0x12E, B 0x12F, D-pad 0x0E / 0x0F / 0x01 / 0x02), hover from the live display tree (MENU-RT-5); replaces the injected mouse listener Live steps ... | XBM2, XBM5 |  |
| XBM8 | bfo | menus | (new, both eras) HUD data model: console-pull rows from the PC's pushed events: HUD getter detour 0x777B30 (prologue 55 8B EC 83 E4 F0) and an event translator at the drain 0x918E50 (51 53 8B D9 89 5C 24 04) / senders 0x929A70 / 0x9299B0: kill feed (deathServer / deathLocal -> deathMessage + ... | GM3, HK3, XBM2 |  |
| XBM9 | bfo | menus | (new, both eras) menu and HUD data classes converted at port time: first a static read of how the PC DBX reader treats unknown members; then the converter maps MenuConfigAsset (BF1943: empty IntroMovies, BackgroundMusic, AwardGrid; BFBC1: credits into CreditsData, music; Gunrack / ... | GM3 |  |
| XBM9-EXT | bfo | menus | XBM9 extension from the XBM34-0 trace: The XBM9 data-class extension found by the XBM34-0 trace. | XBM9, XBM4B |  |

## Queued later (147)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| AIS-rest2 | suite | navai | What the bot AI spec left (play test and static items): The play-test plan steps 1-10 wait for in-game tests; statically the fire site, M-COM armed state, order issue. |  |  |
| A2-rest | suite | editor | What the auto layout and NK6 left: A sculpted terrain sampled from the stage, NavKit for Package-only (WW2) levels, the stock-MP AI layer for a staged level, a later Rush stage's vehicles, engine limits. |  |  |
| NAM-BOTS | suite, bfo | navai | Bots on every Vietnam map, and the maps restored to playability: NavKit builds and stock-MP AI layers for the Vietnam expansion's maps, with what keeps them from playing offline fixed; the Vietnam mode is on by default since 2026-11-22 (`vietnam=0` turns it off; the Vietnam owned ... |  |  |
| CV6 | suite | onslaught | Onslaught DLPP slots remapped through the GUID-to-slot map (validator 19/19): Onslaught DLPP slots remapped through the GUID-to-slot map (validator 19/19). CT1 impact: broken; when: after NAV-MP1 / NAV-FEAT (linux.rs, KYRT-DYN); 7 tracker items; groups: ons-dlpp-slot-remap. |  |  |
| D4 | bfo | host | FIX5's D4: the white-window live run with window_thread=dedicated, a procdump and the debug probes: FIX5 left it open (the white window's cause): a live run with window_thread=dedicated and a procdump -ma of the window, the [debug] probes on. Combine with VR3's session. | FIX6 |  |
| VR3 | bfo | host | The next verification run: BFBC1 / BF1943 level loads after FIX6, CV1 and CV2 (an approved live run): A live run the user approves (agent_rules.md live protocol): BFBC1 MP_Beachhead_Day1 and SP_01_Greenacres, BF1943 Wake, the BFBC2 campaign and MP again; D4's white-window run folds in. Waits for FIX6. | FIX6, CV2 |  |
| SETUP-SUITE-CLI | bfo, suite | release | Setup ships and calls a pinned suite bfbc2.exe (NavKit / stockmp / botmeasure) through a versioned contract: User ruling 2026-11-28: NavKit and the bot layer stay in the suite, and battlefield-opfor uses pinned copies of xenolith.exe AND the suite's bfbc2.exe through versioned CLI contracts (this replaces the dropped XM12). ... | SETUP-G1, SETUP-P0, SETUP-G2, SETUP-G3 |  |
| SETUP-UI1 | bfo | release | Setup GUI: per-era and per-stage toggles, per-step progress, repair / uninstall buttons, the files-it-will-write list: Setup GUI: per-era and per-stage toggles, progress per step, background stages, repair / uninstall buttons, the files-it-will-write list (REF1 SETUP-R1) | SETUP-G1 |  |
| SETUP-V1 | bfo | release | Setup: verify-module per era against baselines with allowed deltas: verify-module per era: per-entry hashes against baselines (WW2 oracles, a BFBC1 baseline captured from today's install, Onslaught oracles) with allowed deltas | SETUP-G1 |  |
| XM8 | xenolith, suite | repos | The BFBC1 upgraders and a versioned CLI contract in xenolith: XM8 of the XM5-XM8 family (split out 2026-11-28): the BFBC1 upgraders and the versioned command-line contract between xenolith and bfo. |  |  |
| XM7-W1 | xenolith | pacific | glTF reader + Type 30 + Type 38 (type38.py, gltf.py) -> work/ww2/type38 identical to the oracle: glTF reader + Type 30 + Type 38 (type38.py, gltf.py) -> work/ww2/type38 identical to the oracle. | XM7 |  |
| XM7-W2 | xenolith | pacific | winchester1897 -> m1897: winchester1897 -> m1897. | XM7-W1 |  |
| XM7-W3 | xenolith | pacific | attachments + rifle_grenades + rg_projectiles -> meshes, rifle_grenades: attachments + rifle_grenades + rg_projectiles -> meshes, rifle_grenades. | XM7-W1 |  |
| XM7-W4 | xenolith | pacific | scopes + type100 + shingunto: scopes + type100 + shingunto. | XM7 |  |
| XM7-W5 | xenolith | pacific | soldiers + kitbags + ww2_char_shaders + skinning: soldiers + kitbags + ww2_char_shaders + skinning. | XM7 |  |
| XM7-W6 | xenolith | pacific | weapons + melee + anims + duplicates: weapons + melee + anims + duplicates. | XM7-W3, XM7-W4 |  |
| XM7-W7 | xenolith | pacific | kits + names: kits + names. | XM7-W5, XM7-W6 |  |
| XM7-W8 | xenolith | pacific | grime --apply: grime --apply. | XM7-W1, XM7-W4 |  |
| XM7-W9 | xenolith | pacific | the meshview renderer; pictures + weapon_icons + type95_icon: the meshview renderer; pictures + weapon_icons + type95_icon. | XM7-W8 |  |
| XM7-W10 | xenolith | pacific | menu_art + menu_install (optional): menu_art + menu_install (optional). Waits on the user's call: keep the BFBC2-style Pacific War menu? | XM7-W9 |  |
| SETUP-SH1 | bfo | shaders | Setup: wire xenolith's bfbc1 / gunrack / bf1943 shader commands into the steps (replacing the mp_012gr donor append): wire xenolith bfbc1-level-shaders / gunrack-shaders / bf1943-level-shaders (donor \| translated weapons) into the steps, replacing the mp_012gr donor append | SETUP-G1, SC1 |  |
| ONS-HAND1 | xenolith | onslaught | Turn the hand-made Onslaught state into data: the ONS_MP_004 Dx9 hand edit as a rule, Nelson Bay stage 2, work/xbox_dlc extracts: turn the hand-made state into data: the ONS_MP_004 Dx9 hand edit as a recorded rule, Nelson Bay's stage 2 as a stage, work/xbox_dlc extracts from the STFS | XM6 |  |
| SETUP-ONS1 | bfo | release | Setup: the Onslaught step and its preflight inputs (Update #3, Linux levels, Napisal install / backup): Onslaught step + its preflight inputs (Update #3, Linux levels, Napisal install / backup); retire enrich_onslaught_loader_ingame into it | XM6, ONS-HAND1, SETUP-G1 |  |
| ONS-SIGN1 | xenolith | onslaught | Road signs at 0x98BD6E: a PC vertex-layout program for the sign parts instead of leaving the 40 km/h sign out: road signs at 0x98BD6E: give the sign parts a PC vertex layout program instead of leaving the 40 km/h sign out | XM6 |  |
| ONS-SH1 | xenolith, bfo | onslaught | Translate the console Onslaught levels' shaders instead of merging donor programs (shader-100 ruling): translate the console Onslaught levels' shaders (shader-100 ruling) instead of merging donor programs; keep SHDB-MRG-1 for the base | SC1b-3, XM6 |  |
| NAV-SETUP1 | bfo | release | Setup's NavKit stage: per installed MP level per enabled era, input-hash cache, background, resumable, ledger: the NavKit stage: per installed MP level per enabled era, input-hash cache, background, resumable, ledger; SP path data as shipped | NK-PREP-R, SETUP-G1, SETUP-SUITE-CLI |  |
| BOT-SETUP1 | bfo | release | Setup's bots stage: suite stockmp generate / build / validate / install per level into the era's overlay: the bots stage: suite stockmp generate / build / validate / install per level into the era's overlay; WW2 kits only on Pacific levels; retire or delegate bfo author-stockmp-ai; one sector-offset rule | BOTS-KITS, NAV-SETUP1, SETUP-SUITE-CLI, STOCKMP-NEXT |  |
| BOT-GATE1 | bfo | release | The BOT-MEAS1 gate per level in Setup, logged and shown: the BOT-MEAS1 gate per level in Setup, logged and shown | BOT-SETUP1, SETUP-SUITE-CLI |  |
| WW2B3 | bfo | pacific | opfor-cli verify-module bf1943: per-entry hashes against the split install oracle with allowed deltas: opfor-cli verify-module bf1943: per-entry hashes against the split install oracle + allowed deltas; run it on today's module (expected result: the stale waves / textures) |  |  |
| WW2B4 | bfo | pacific | Setup: the Pacific War opt-out UI, presence checks, ledger records for the module and cache writes, uninstall: Setup: the Pacific War opt-out UI, presence checks (Vietnam DLC, sp_01), ledger records for module and cache writes, uninstall | XM5 |  |
| WW2B5 | bfo | pacific | Setup wiring: reassemble the assets, run xenolith ports/bf1943 ww2, install through the ledger, verify: Setup wiring: reassemble assets, run xenolith's ports/bf1943 'ww2', install through the ledger, verify (WW2B3) | XM7, XM8, WW2B4, WW2B3 |  |
| WW2B6 | bfo | pacific | Clean-machine rehearsal of the WW2 build: empty work / cache / modules, a full Setup run, the three-tier proof: clean-machine rehearsal: empty work / cache / modules/bf1943, a full Setup run, the three-tier proof, the hash manifest recorded | WW2B5 |  |
| SETUP-REH | bfo | release | Clean-machine rehearsal of the whole Setup into a scratch root with hash comparison against today's install: clean-machine rehearsal into a scratch root: empty modules / cache / work, full run, verify-module, hash comparison against today's install | SETUP-V1, BOT-GATE1, SETUP-ONS1 |  |
| SETUP-DRY1 | bfo | release | The deferred scratch dry run of Setup (matrix.json dry_run), one build slot: the deferred scratch dry run (see matrix.json dry_run) |  |  |
| PR1c | suite, OPFOR | release | Names before the release, Rust only: round codes out of names, one crate / CLI naming scheme: Round codes out of names, one naming scheme, the installable package, wake_* -> ww2_*, hpdview deletion, the menu / console-readers Python deleted (OR14 list). The Python items (hpdview, the Python package) end with ... |  |  |
| AU6 | suite, xenolith, bfo | tooling | Audit: algorithm and speed improvements across the suite, editor and OPFOR: Read-only, after PR1a-c and NK2-NK5. Rescoped to the suite, xenolith and battlefield-opfor; it runs after PX7, from its measured baselines | PX7 |  |
| E6 | suite | terrain | Vegetation in the map editor: what TG4 did not cover (painting, editing the vegetation of existing maps): Custom-model import gives new models their own occlusion data. |  |  |
| RenderDoc | suite | shaders | The exact sun, exposure and fog from a RenderDoc capture: Also R5d's capture leftovers: StreamInstancingFloat programs, panoramic clouds' composite, MinScreenArea, far-water pixels. |  |  |
| VW2-rest | suite | shaders | The lamp tool (VW2c), rain and snow (VW2d), VW1's leftovers: Needs placing another bundle's blueprints with emitters; exported night / rain off by default until seen in game. |  |  |
| VW2e | suite | shaders | Night conversion: the light-fixtures view and lit variants: After WX1 and VW2c. |  |  |
| VW3 | suite | shaders | The weather editor: A state's own values edited and exported as a new state beside DICE's. |  |  |
| A3 | suite | editor | Auto layout from 'valid' to 'plays like DICE': A real generator, travel-time balance, Rush flow, sightlines and cover, a held-out score against DICE's layouts. |  |  |
| TG5 | suite | terrain | Gameplay on generated terrain and the WW2 (pacific) biome: After TG4 and A3; in-game proof when tests resume. |  |  |
| IN1-rest | suite | release | The installer for modders: the suite installs the editor's exports (the players' installer is battlefield-opfor's): Done in OR15: mapedit install, settings, project share, doctor. Left: a small player install tool, old export stages pruned, a one-button anonymised bug-report bundle, Help > Diagnostics. Kept for modders only; the ... |  |  |
| MM1-rest | suite, bfo | release | The rest of the mod manager, against battlefield-opfor's modules and Setup.exe: Help > Diagnostics, one export disabled while others stay (per-level slots), a kept layer re-based, WW2 / Onslaught installs from the hub. The editor-side items stay (Help > Diagnostics, per-level export slots); the ... |  |  |
| AUT0-AUT7 | suite | editor | The authoring block (logic graph, minimap, destruction, prefabs, cross-game picker, factions, strings and presets): After CM0; scope ruled 2026-11-27: vehicles / weapons / fx / sound / anim only chosen and modified; SP missions out. |  |  |
| WW2-MAP | suite, OPFOR, bfo | editor | A custom WW2 multiplayer map from the collated assets: The original WW2 side goal (Zero, Kurogane, Corsair, Chi-Ha, Bofors, B-25); now an editor job (E-rounds, TG, CM0); includes its navmesh and bots. The acceptance project for the editor's WW2 mode; see CM0 and TG5 |  |  |
| RD1 | suite | terrain | Road and track drawing tool: End of the queue, after E5-rest; Catmull-Rom / Bezier, baked to the road blocks. REF1: roads on DICE's TerrainSplineData / PlaneData (Road type, per-point Left / RightEdge, Segments, UserMasks, Start / EndIndex ... |  |  |
| NKM0-NKMn | suite | navai | Kynapse's map builder read in BFBC2Game.exe, then built stage by stage in NavKit: Clean-room rule removed; nothing translated from Kynapse is published; FLEXnet not bypassed. |  |  |
| ER0-ERn | suite | re | The engine's reading side as a second proof of every conversion, and a bc2 check tool: Also answers CA0's ER0 questions (Q9: null assets, package.mft targets, big-endian DB typed Dx9, atlas suffix). |  |  |
| RC0-RC3 | suite | re | Third-party recompilations as source-side oracles: RC0 BF1943 Reborn's source (facts only), RC1 a BFBC1 trace harness, RC2 a render oracle (needs the user's go-ahead to run Reborn), RC3 a bot cross-check. |  |  |
| SPG-rests | suite | docs | SPG2-rest7, SPG3-rest2, SPG4-rest2: the spec's static leftovers: Undergrowth sway, particle shaders, menu message ids, anim-tree elements; renderer fallbacks, event factories; sound graph, Jump / InAir, squad readers, kill cam, save body. Playtest items wait. |  |  |
| GM0-rest | suite, bfo | eras | What GM0 left: bundle-ref readers, mode-kind virtuals, server mod strings; OPFOR's era HUD / icons; bfo's parser fix: Static first; plus GM1 / GM4's open questions (0x9381F0's Vietnam keys, the Store writer). |  |  |
| UI0-UI3 | suite | menus | APT menu viewer and editor: static RE, formats, viewer, edit + export: Suite half of the UI family, after the OR rounds with the xenolith migration; UI3 is MC0's option 3 back end. The read-only part (UI2's viewer without the wgpu renderer and glyph text: the display list, frame ... |  |  |
| NK5-rest2 | suite | navai | NavKit build memory if a level outgrows the budget: Conditional round: stage a reduced, stage b traced in sector chunks. |  |  |
| MG0 | suite, bf1943, all | repos | The multi-game plan around the GameProfile design (MOH 2010, BFBC1, BF3, MOH WF, BF4), and the suite's rename decided: After the BFBC2 editor is complete; keep a game layer meanwhile. bf1943-tool-suite and xenolith's ECOSYSTEM_ROADMAP plan to fold the tool suites into one frostbite-tool-suite with per-game profiles. MOH 2010 ... |  |  |
| RCX0-RCXn | private, suite | re | Static x64 recompilation of BFBC2Game.exe: Readable, modifiable, private; an end-user replay tool; no EA-derived code distributed. |  |  |
| VEH-AI | OPFOR, bfo, suite | navai | Vehicle AI (bots driving, flying, seated): Part of the original project outline; partly in AIS-rest2 (a seated driver) and NKG-rest (vehicle D / F); no round of its own. BF1943 port gap G2 (from BFBC-G) BOTM-AIR0: helicopter bots for BFBC2 / Vietnam need ... |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| OPFOR-CONTENT | OPFOR, xenolith | onslaught | OPFOR's carried content defects: C1 Isla Inocentes road signs (0x98BD6E), C2 Onslaught explosives disabled, C3 Nelson Bay stage 2 hand-run merge, C5 ONS_MP_002 bot routes, C7 Wake hut floor / seats / MG inputs, C8 Coral Sea plane-death crash, C9 11 ... |  |  |
| PAC-AWARDS | bfo, OPFOR | persistence | The Pacific War career and awards: Decided 2026-11-15: a separate career, BF1943's 50 ranks, its 12 Xbox achievements as trophies, our own stars, gated awards shown; MV0: 'not built'. Builds on EP4. BF1943 port gap G15 (from BFBC-G) |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| AIW | suite, OPFOR | navai | The AI behaviour simulator, bot AI debugger and tactical map authoring as editor workspaces: Named in the ROADMAP's priority text and EDITOR_ARCHITECTURE section 10, but no queued row. Includes OPFOR's planned suite milestones M6 / M7 (bot AI debugger with OPFOR telemetry, tactical authoring, raised 2026-10-26). |  |  |
| DC1 | private, suite | re | The decompiled database deepened: DC0 left: names on 1.8 % of functions (reflection getters / setters, EASTL / CRT signatures, the WW2 DLL hook tables), 596 signatures, RecoverClassesFromRTTI not run, 27,050 unconfirmed functions. Feeds NKM / ER / RCX. |  |  |
| E5-rest2 | suite | terrain | What E5-rest left in the terrain paint: A per-shader tiled-slot model for the 16 mixed-layer terrains, growing the mask atlas, clones' undergrowth, SP_04 / SP_006 colour maps. |  |  |
| KB2-KB4 | bfo, suite, xenolith | docs | Knowledge base follow-ups after KB1: KB2-KB3 named only in the session so far; KB4 cleaned copies of DOC1's moved documents. KB1 itself merged on 2026-11-28 (its own card). |  |  |
| TG-rest | suite | terrain | The terrain generator's leftovers: Shores and partial water bodies (TGEN-WATER-1), the bright shallow sea floor, temperate's ridged / terraced option, jungle's slope percentile, multi-ring terrains, generated terrain shown in the views before export ... |  |  |
| UI3D-SPEC | suite | docs | A spec chapter for the UI 3D scenes: A rule family for XB3D0's scene findings (Gunrack, 3D minimap). |  |  |
| AE1 | suite | editor | Resource workbench: browse, preview, export and import any bundle resource: An editor workspace: the game copy's bundles read-only beside a mod project's overrides, Copy to project and Restore original, export / import to common formats (PNG, DDS, WAV, BIK) through the existing bc2_formats / ... |  |  |
| AIS-rest2-RE3 | suite | navai | The M-COM's armed and destroyed state: Bot RE item 3: the M-COM's arming interaction (BOT-GS-9), its armed state and timer, and the event graph from OnInteraction to onDestroyed; static first, step 9 of the play test as the check. Details ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE4 | suite | navai | The bot's unnamed parts: Bot RE item 4: the roles of the bot object's +0x80, +0x94 and +0xA0 - +0xB0 and the senses' target record layout (BOT-PER-4); static. Details: bfo:docs/tasks/spec-task-notes.md, "Bot AI". |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE5 | suite | navai | The order and squad runtime beyond IssueOrder: Bot RE item 5: the order issue (0x5A5490), how a goal list takes the order's urgency modifiers, the urgency sum and arg-max, the squad update; static. Details: bfo:docs/tasks/spec-task-notes.md, "Bot AI". |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE6 | suite | navai | Who sets the seat-entry request: Bot RE item 6: a scan for writes of the proxy's +0x24 from DICE's AI code (BOT-CTL-8); static. Details: bfo:docs/tasks/spec-task-notes.md, "Bot AI". |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE7 | suite | navai | The soldier interface's state bits: Bot RE item 7: name the soldier interface's state bits and input slot 16's value from the soldier's readers; static. Details: bfo:docs/tasks/spec-task-notes.md, "Bot AI". |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE8 | suite | navai | The combat fire path: Bot RE item 8: who stores BehaviourFire's action object (+0x10) and what its update calls; static, with step 10 of the play test naming the site. Details: bfo:docs/tasks/spec-task-notes.md, "Bot AI". |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE9 | suite | navai | Award listeners and the career save: Bot RE item 9: the award listener classes, where a finished award is written, and why the career save drops the round's kills; static. Not part of AIS-rest2's own scope; filed under it as the bot item it was listed ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| ASSET-VIEWER | suite | editor | The asset viewer: one audit and modding viewer in the editor's asset browser (panels P1-P16, compare mode): AUD-CV1's missing audit tools as panels of one asset viewer on the editor's Asset preview, beside AE1's resource workbench: geometry, textures by channel, materials, skeleton, collision, destruction, render per API ... |  |  |
| AUD-CV2 | suite | tooling | The full conversion audit sweep through the asset viewer's headless batch: Every AUD-CV1 check on every one of the 985 tracker items (MESH / TEX / DBX first with P1, P2, P13; then the other panels' checks), renders on two build slots, results merged into the tracker as proofs. | AV-P13 |  |
| AV-P10 | suite | editor | Asset viewer P10: Sky / weather fields: Shows: side-by-side DBX field table, colour swatches, sky dome render. Reader: dbx. Checks made visible: SKY-1. Gap today: field table missing (XML diff exists). 8 h core + 4 h user-facing polish (plain labels, help ... | AV-P13 |  |
| AV-P11 | suite | editor | Asset viewer P11: Vegetation: Shows: tree mesh sets, billboard atlases, undergrowth layers, instance counts per level. Reader: meshset, terrain undergrowth, level DBX placements. Checks made visible: VEG-1. Gap today: instance counts per level ... | AV-P13 |  |
| AV-P12 | suite | editor | Asset viewer P12: Terrain heights / masks / decals: Shows: heightfield view + diff, mask tile atlas, material map, spline / quad decals. Reader: bc2-formats terrain. Checks made visible: TER-1, TER-2, DEC-1. Gap today: heightfield diff / mask atlas view missing. 18 h ... | AV-P13 |  |
| AV-P14 | suite | editor | Asset viewer P14: Effects: Shows: emitter fields, emitter atlas frames. Reader: dbx + emitteratlas. Checks made visible: FX-1. Gap today: emitter atlas view missing (prove exists). 8 h core + 3 h user-facing polish (plain labels, help text per ... | AV-P13 |  |
| AV-P15 | suite | editor | Asset viewer P15: Water: Shows: water mesh, VisualWater fields. Reader: water readers. Checks made visible: WAT-1. Gap today: water view missing. 6 h core + 2 h user-facing polish (plain labels, help text per field, clear errors for ... | AV-P13 |  |
| AV-P16 | suite | editor | Asset viewer P16: UI 3D scenes: Shows: scene graph (Gunrack, BFBC1 3D minimap): meshes, entries, glue. Reader: scene_load + meshset. Checks made visible: UI3D-1. Gap today: scene graph view missing. 8 h core + 3 h user-facing polish (plain labels ... | AV-P13 |  |
| AV-P3 | suite | editor | Asset viewer P3: Material overlays: Shows: per part / per face: part material (damage), hit material (penetration, impact fx), shader entry per API. Reader: physmat / havokport material tables, shaderdb. Checks made visible: MAT-1, SHD-1. Gap today: no ... | AV-P13 |  |
| AV-P4 | suite | editor | Asset viewer P4: Skeleton & skin weights: Shows: bones, bind pose, weight heat map, weight sums, palette per part, bone-name remap vs the target skeleton. Reader: granny + skin_decode. Checks made visible: SKIN-1, SKIN-2. Gap today: weights / bind pose / ... | AV-P13 |  |
| AV-P5 | suite | editor | Asset viewer P5: Collision: Shows: Havok shapes, MOPP ray probe, per-face materials; compare vs the console packfile. Reader: havok / mopp readers. Checks made visible: COL-1. Gap today: collision view missing (verify exists headless). 18 h ... | AV-P13 |  |
| AV-P6 | suite | editor | Asset viewer P6: Destruction states: Shows: health states, composite parts, destroyed meshes, MatMask. Reader: DBX + CompositeMeshSet. Checks made visible: DES-1. Gap today: destruction state viewer missing. 14 h core + 5 h user-facing polish (plain ... | AV-P13 |  |
| AV-P7 | suite | editor | Asset viewer P7: Shader render Dx9 / 10 / 11: Shows: renderqa views per API, apicompare SSIM / IoU, coverage per part, vs-reference view. Reader: bc2-render (RQ-DX9 Dx9 device). Checks made visible: SHD-1, SHD-2, SHD-3. Gap today: exists as renderqa (CLI) ... | AV-P13 |  |
| AV-P8 | suite | editor | Asset viewer P8: Animation player: Shows: clips, frame counts, tracks, playback on the skeleton, curve compare; anim trees. Reader: granny_sample, aimanim, AnimTreeInfo reader (new). Checks made visible: ANI-1, ANI-2. Gap today: anim tree comparer ... | AV-P13 |  |
| AV-P9 | suite | editor | Asset viewer P9: Sound player: Shows: decode + play, waveform, SNR / length compare vs source, sound graph refs. Reader: bc2-xma, xas decode, wave_read. Checks made visible: SND-1, SND-2. Gap today: player missing (decode exists). 10 h core + 4 h ... | AV-P13 |  |
| BOTM-AIR | suite | navai | botmeasure: air spawns excluded from the ground routes: Round NAV-MP1: some AlternateSpawnEntityData stand 80-110 m above the ground under them (MP_012GR 9 spawns at y 147-150 over ground at 41-44; MP_008 4 at y 257-268 over 179-186): air spawns, not ground spawns. Their ... |  |  |
| BOTM-MM1 | suite | navai | botmeasure: multimodal routes (carrier to objective by craft) and their gate: Plans list side-file worlds beside the .hpd; per team carrier spawn x objective: found by foot / craft, trip split walk1 / ride / walk2, alight zones per objective, deck board reach; gated as BOTM-GATE (no found ... | WW2-PLAN1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| CUI-ART | bfo | menus | OPFOR Hub setting 'Controller button art' read by the host: Hub setting 'Controller button art' = Automatic (default) \| Xbox \| PlayStation \| Keyboard/mouse, read by the host. | CUI-PS |  |
| CUI-CONTROLS | bfo | input | Controls page per device (Xbox scheme page / PC rebind page): The settings controls page follows the device in use: the Xbox scheme page for a pad, the PC rebind page for keyboard and mouse; both stay reachable. | XBM2, INP0-INP6 |  |
| CUI-ERA | bfo | menus | Per-era extras of the controller look: The per-era extras from the CUI0 inventory (BFBC1 / BF1943 specifics). | CUI1 |  |
| CUI-HUD | bfo | menus | HUD layers of the console controller look: The console HUD layers from the CUI0 inventory (controller-look HUD pieces) ported. | CUI1 |  |
| CUI-PS | bfo | input | PlayStation pad support: detect DualShock 3/4 and DualSense, pad input, Ps3 art: Detect DualShock 3 / 4 and DualSense by HID vendor id, including DS4Windows and Steam Input wrapping; pad input working; the prompts show the Ps3 art. | CUI1 |  |
| CUI1 | bfo | menus | extern.opforDevice and the live device switch of the stock PC glyph / prompt set (UI7 slice): UI7's first slice: switch the PC glyph and prompt set live by the input device in use; after SP-2's ui_state.rs. | CUI0, UI7 |  |
| CUI2 | bfo | input | HUD key names on device change (INP2 slice): INP2's slice: HUD key names change with the device in use; after CUI1. | CUI1 |  |
| CUI3 | bfo | menus | Console-look strings for the controller pages and prompts: The strings of the Xbox controller look (controls page, reconnect dialog, prompts) ported per era; after CUI1 / CUI2. | CUI1, CUI2 |  |
| CV12a | xenolith | pacific | BF1943 tripod pose tree from its own data (KORD window): BF1943 tripod pose tree from its own data (KORD window). CT1 impact: donor; when: after WW2B0; 2 tracker items; groups: tripod-pose-tree, remap-30cal-window-proof. |  |  |
| CV12b | xenolith | pacific | BF1943 soldier sound port (Vietnam stand-in out): BF1943 soldier sound port (Vietnam stand-in out). CT1 impact: donor; when: after WW2B0; 1 tracker items; groups: soldier-sound-port. |  |  |
| CV12c | xenolith | pacific | BF1943 weapon animation audit -> per-weapon conversion list: BF1943 weapon animation audit -> per-weapon conversion list. CT1 impact: partial; when: after WW2B0; 1 tracker items; groups: weapon-anims-audit. |  |  |
| CV7a | suite | onslaught | Onslaught explosives branch ported (C2), part 1: entities + slots: Onslaught explosives branch ported (C2), part 1: entities + slots. CT1 impact: broken; when: after CV6; 1 tracker items; groups: ons-explosives-branch. | CV6 |  |
| CV7b | suite | onslaught | Onslaught explosives branch, part 2: guard hit counters (HK1) + offline checks: Onslaught explosives branch, part 2: guard hit counters (HK1) + offline checks. CT1 impact: broken; when: after CV7a; 1 tracker items; groups: ons-explosives-branch. | CV7a |  |
| CV7c | suite | onslaught | Community-mod cull-slot remap (C6), only if the mod levels are re-imported: Community-mod cull-slot remap (C6), only if the mod levels are re-imported. CT1 impact: broken; when: later (ONS-FAITHFUL may retire it); 1 tracker items; groups: napisal-cull-remap. | CV6 |  |
| CV8a | xenolith | bfbc1 | BFBC1 HPD: decode Kynogon InPlace Mesh vs RuntimeMesh layouts against DICE PC HPDs: BFBC1 HPD: decode Kynogon InPlace Mesh vs RuntimeMesh layouts against DICE PC HPDs. CT1 impact: broken; when: after NAV-MP1 / NAV-FEAT; 8 tracker items; groups: bc1-hpd-inplace-mesh. |  |  |
| CV8b | xenolith | bfbc1 | BFBC1 HPD: InPlace->Runtime converter in hpd.rs: BFBC1 HPD: InPlace->Runtime converter in hpd.rs. CT1 impact: broken; when: after CV8a; 8 tracker items; groups: bc1-hpd-inplace-mesh. | CV8a |  |
| CV8c | xenolith | bfbc1 | BFBC1 HPD: all 13 SP files through hpdtool info/roundtrip/meshtrip/hpdcheck: BFBC1 HPD: all 13 SP files through hpdtool info/roundtrip/meshtrip/hpdcheck. CT1 impact: broken; when: after CV8b; 8 tracker items; groups: bc1-hpd-inplace-mesh. | CV8b |  |
| CV8d | xenolith | bfbc1 | BFBC1 HPD: sector/coverage parity with NavKit regen as the fallback oracle: BFBC1 HPD: sector/coverage parity with NavKit regen as the fallback oracle. CT1 impact: broken; when: after CV8c; 8 tracker items; groups: bc1-hpd-inplace-mesh. | CV8c |  |
| MM-PKG1 | bfo, suite | release | Conflict resolution for mod packages and editor exports; third-party packages and a load order: One solution that finds and resolves conflicts across third-party mod packages AND the map editor's exports: every colliding bundle, resource, level registration (package.mft / bundleManifest) and file listed by ... |  |  |
| NAP1 | xenolith | onslaught | Provenance index + manifest generator (Rust): stream-index the DICE sources and <napisal>; classify a/b/c; write the per-level manifest (names, sha1s, renames, aliases, markers, graft/drop GUID lists, his layer extracted as JSON); port of this round's Python. ... | XM6 |  |
| NAP2 | xenolith | onslaught | Bundle assembler: steps 1-3, 9-11: copy/rename/alias/markers/shader patches, pack; ONS_MP_002/004/005GR first, then the rest + the commons. Proof: P1, P2, P6 on all 23 levels + 2 commons. | NAP1 |  |
| NAP3 | xenolith | onslaught | DBX rules: steps 4, 5, 7, 8: renames, clones (UUIDv5), descriptions, tuning tables. Proof: P3 on every b entry (4,477 changed DBX + the clones). | NAP2 |  |
| NAP4 | xenolith | onslaught | Level partition graft + his layer: step 6 on the suite's mpconvert / dbx graft; the layer applied from the credited file. Proof: P3 + P4 on the 23 level partitions. | NAP3 |  |
| NAP5 | xenolith | onslaught | Registration, path data, fix stage: steps 10, 12, 13; OPFOR import_onslaught.bat retired for the Napisal version. Proof: P5; the fix stage against OR13's outputs. | NAP4 |  |
| NAP6 | xenolith | onslaught | Proof command + live run: step 14 as a Rust command, BENCHMARKS section; user-approved live load of 3 levels. Proof: P1-P7. | NAP5 |  |
| NAV-ISLANDS | suite | navai | Edge / under-deck island class: follow-up investigation: Spawn / objective points on lower layers or under decks (mp_005gr (-2.4, 322.2), M-COM (176.8, 467.5)) that the plain flood joins to main; follow-up to NAV-JOINGAP. | NAV-JOINGAP |  |
| NAV-JOINGAP | suite | navai | Spawns and objectives resolved into 3-20 node islands beside the main island (small detailed areas, since KYG-NODE-7 placement): Round NAV-MP1: a soldier spawn stands beside a small detailed (0.2 m) area of about 26-30 cells (0-1 portals) that forms its own 3-20 node route island 0.1-0.5 m from the main island at the same height, typically ... |  |  |
| ONS-M2 | bfo | onslaught | Original Xbox Onslaught front end, host answering startPeerHostedGame: The original Xbox Onslaught front end with the host answering startPeerHostedGame, done with the faithful Onslaught port; hours a placeholder. | ONS-M1 |  |
| OV-SPL1 | suite | editor | Draw DICE's terrain splines, rivers, shores and lakes in the editor's views: A read-only view overlay of every spline and plane by type; SPL1's first step (REF1 idea 3); our own design, better than the reference, never its implementation (the user, 2026-11-28): the design notes record where ... |  |  |
| QT1 | suite | editor | Level look panel: typed forms for post-processing, sun, minimap / HUD and camera: Typed fields for post-processing per channel, sun angles / size / colour, minimap and HUD placement, camera distance and FOV; each change one project-log operation, previewed in the game-accurate view; only values ... |  |  |
| SCR4b | xenolith | shaders | SC1-rest: BF1943 undergrowth from its own Xbox entries (O6 out): SC1-rest: BF1943 undergrowth from its own Xbox entries (O6 out). CT1 impact: donor; when: after SCR4a; 3 tracker items; groups: undergrowth-translate. With AUD-CV1's AUD-D5 (2026-11-28): the installed Beach_grass_01 ... | SCR4a |  |
| SCR5b | xenolith | shaders | SC1-rest: sibling-entry fallback for Dx9 names missing from the Xbox database: SC1-rest: sibling-entry fallback for Dx9 names missing from the Xbox database. CT1 impact: donor; when: after SCR5a; 3 tracker items; groups: xbox-name-sibling-map. | SCR5a |  |
| SCR6b | xenolith | shaders | SC1-rest: BF1943-only glass, part 2 + render QA: SC1-rest: BF1943-only glass, part 2 + render QA. CT1 impact: donor; when: after SCR6a; 4 tracker items; groups: keep-donor-glass. | SCR6a |  |
| SCR6c | xenolith | shaders | SC1-rest: KEEP_DONOR's rotor and propeller entries translated (shader-100 ruling): The hard-coded KEEP_DONOR list (rotor, propeller, glass: 'its look depends on engine values BFBC2 does not send') keeps BF1943-only parts on DICE donors; SCR6a / SCR6b translate the glass, this the rotor and ... | SCR6a |  |
| SCR7b | xenolith | shaders | SC1-rest: interpolator packing, the 47 objects compiled + render QA: SC1-rest: interpolator packing, the 47 objects compiled + render QA. CT1 impact: donor; when: after SCR7a; 48 tracker items; groups: sm3-interpolator-packing. | SCR7a |  |
| SCR8b | xenolith | shaders | SC1-rest: X4505, lower-opt retry + the 65 patches compiled: SC1-rest: X4505, lower-opt retry + the 65 patches compiled. CT1 impact: donor; when: after SCR8a; 65 tracker items; groups: sm3-x4505-temp-limit. | SCR8a |  |
| SCR9b | xenolith | shaders | SC1-rest: X4510, part 2: SC1-rest: X4510, part 2. CT1 impact: donor; when: after SCR9a; 107 tracker items; groups: sm3-x4510-sampler-limit. | SCR9a |  |
| SCR9c | xenolith | shaders | SC1-rest: X4510, 107 + 8 patches compiled, mask atlas render QA: SC1-rest: X4510, 107 + 8 patches compiled, mask atlas render QA. CT1 impact: donor; when: after SCR9b; 107 tracker items; groups: sm3-x4510-sampler-limit. | SCR9b |  |
| SETUP-R1 | bfo | release | Hub mod tracker with toggles and visible mod state; Setup repair and uninstall: The hub: a mod tracker listing every installed module and mod with its state, per-module toggles through the ledger, an all-off state shown in words, the 'OPTION B MODULES' heading reworded. Setup: Verify / Repair ... |  |  |
| SPL-PROBE1 | suite | terrain | Terrain spline planes: PlaneType census and lake / road geometry against DICE's water: Count the 1,372 planes by type; compare each Lake polygon (Start / EndIndex respected) with the visual water's open-water triangles (WATER-VIS-4 / -6); record shipped Road planes. A probe for SPL1, TG-rest and RD1 |  |  |
| SPL1 | suite | editor | Spline tool: draw, edit and export DICE terrain splines (roads, rivers, shores, lakes): Overlays first (OV-SPL1: each spline polyline and plane by type, lake fill, river / shore bands from Left / RightEdge, labels; new view-* tokens 3.5:1 on terrain and water), then editing on DICE's own classes ... |  |  |
| TERR-BC1 | suite, xenolith | formats | BFBC1 height-field headers and 512-sample tiles in the spec; console platform detection: REF1 P1-P5: TERR-HF-13 (BFBC1 0x29 / 0x2D / 0x31 headers, 512 x 512, from xenolith bfbc1/terrain.rs; verified on a twin proof from the BFBC1 ISO); 512 in TERR-HF-1 plus the question whether BFBC2 takes a 512 block ... |  |  |
| VEH-AI-HELI | OPFOR, bfo, suite | navai | Helicopter bots for BFBC2 and Vietnam: Clear DICE's InvalidForAI / Forbidden driver-seat flags, set HasFlyingAI per level and generate an AerialHeightmap per level; after the BFBC2 bots core. Hours a placeholder. |  |  |
| WW2-AIKITS | suite, bfo | navai | The AI toolkit's WW2 mode: no modern kits on WW2 levels: Standing ruling: the stock-MP AI layer gets a WW2 mode (WW2_US / WW2_JP kits) that refuses modern kits on WW2 levels. |  | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-AIR1 | suite | navai | Air worlds in Rust: altitude floor, cruise surface, take-off lanes, parachute drops: Port of airnav1943: 16 m floor (terrain + object tops + 25 m), cruise 60 m above climbing <= 7 deg, 64 m nodes, collision-checked take-off lanes (carrier decks, airfields), climb-out / approach links, parachute drops ... |  | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-BOTS1 | bfo | navai | WW2 decision layer in the host: roles, seat claims, cradle release, pilot missions and damage policy: Role allocator (pilot / AA gunner / boat crew / infantry) over the BFBC2 bots core; seats by 0x5725E0 on the server thread, leave 0x56D480; LCVP driver waits for passengers then posts the cradle release; pilot ... | WW2-PLAN1, WW2-DRIVE1, WW2-FLIGHT1, WW2-RE1, WW2-CRADLE1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-CRADLE1 | bfo, OPFOR | navai | Defect: a bot driver cannot release a landing craft from its carrier cradle: Round WW2-BOT0: OPFOR's boatrelease.cpp posts the release request only from the local human player's client input (ClientPlayer+0xC68 LCVP, first open-throttle frame of EiaThrottle); the server side (the wrapped ... |  |  |
| WW2-DRIVE1 | suite, bfo | navai | Run-time vehicle followers in Rust: hybrid A*, pure pursuit, stuck recovery: Port of the user's rsnav_hybrid / rsnav_vehicle (16-heading lattice, per-kind primitives: car 4.5 m, boat 8 m, tanks pivot; corner speed planning; stuck recovery) with its kinematic simulator: LCVP 96/96 including ... | WW2-SEA1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-FLIGHT1 | suite, bfo | navai | Run-time flight follower in Rust: take-off, patrol, strafe / bomb, bail-out, landing: Port of rsnav_flight (65 KB C) and its point-mass simulator (374/374 runs): phases take-off, cruise, patrol, attack (guns, bomb release), bail-out over a drop point, return and land on a repair pad; outputs bank / ... | WW2-AIR1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-GND1 | suite | navai | Kynapse vehicle worlds for WW2 ground vehicles (DICE driver): NavKit navvehicle (Rust NK5) builds a VehicleData .hpd for Wake / Iwo / Guadalcanal with classes from the BF1943 blueprints (vehicleclasses1943: jeep r 1.5, tank r 1.8, slope, ford), plus ... |  | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-LEARN1 | bfo | navai | Per-map learning for WW2 bots (landing zones, AA danger, craft stuck spots): Phoenix-style statistics (facts and ideas only): landing-zone and AA danger, plane-loss cells, craft stuck spots, faded on load; stored on .hpd and side-file nodes, read as leg cost multipliers. | WW2-LIVE1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-LIVE1 | bfo | navai | WW2 bots live block: carrier to beach by LCVP, pilots, AA: Needs the user's approval. Wake: bots board, drop, land and capture; a pilot takes off, strafes and bails; AA manned. Pass lines: carrier-to-flag time within 1.5x offline, < 0.5 stuck events per bot-minute, a beach ... | WW2-BOTS1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-NAV1 | suite | navai | WW2 soldier worlds for bots: decks, AA platforms, PathfindingTypes and SectorOffsets: Wake / Iwo Jima / Guadalcanal / Coral Sea soldier .hpd rebuilt after NAV-JOINGAP (NAV-MP1: Wake 62.5 %, Iwo 59.4 %, all failures carrier islands; Coral Sea 0 %); deck and AA-platform islands listed; Infantry (and ... | NAV-JOINGAP | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-PLAN1 | suite | navai | Multimodal planner in Rust: foot + land + boat + air, nearest capable vehicle, seat ledger: navdomains (hierarchical, exact) + rsnvtrip into bc2_navbuild::domains: per-domain transition tables, availability, choice of the nearest available vehicle able to cross to the objective's island, seat-claim API ... | WW2-SEA1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-RE1 | suite | navai | Static RE for WW2 vehicle bots: plane input, air exit, parachute, bot cradle release: Facts and addresses: the ported Zero / Corsair seat input mapping and bomb action; exit in the air and an AI soldier's parachute; a server-side cradle release for a bot driver (boatrelease.cpp triggers only from the ... |  | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-SEA1 | suite | navai | Boat worlds in Rust: LCVP / PBL / PWC water meshes with cradle, beach and dock transfers: Port of the user's seanav1943 (2 m sea grid, depth = water - terrain, draft 0.9, bow ramp 5.5 m, landing zones every 25 m onto the main soldier island) merged with the suite's navwater_mesh (PBL/PWC profiles, shore ... |  | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |

## On hold (30)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| LIVE-RUNS | bfo | host | The research rounds' live runs: XBM0 L1-L15, MC0 L-MC1 to L-MC3, XB3D0 L-GRK1 to L-GRK4, HK0 L1-L5, EP0 EP-L1 to EP-L6, MV0's three checks (DNS / Winsock blocked, which Documents folder, Onslaught without gated guards); none done. bfo-phase lists ... |  |  |
| CM0 | suite | editor | Classic BF1942 / BF Vietnam maps remade with BFBC2 and BF1943 assets: Feasibility round at the end of the queue; awaits the user's go-ahead. |  |  |
| Release | suite | release | The full suite release: The final suite task; ask the user before starting; ships without tests, with the IN1 diagnostics. |  |  |
| B43TS-CONV | bf1943 | bf1943-native | bf1943-converter end-user toolkit: Verify the user's copy and convert it to the native PC build; never created, and its target client is retired (probably obsolete) |  |  |
| B43TS-PLACEHOLDERS | bf1943 | bf1943-native | Placeholder tool folders: ai-behavior-simulator, bot-ai-debugger, tactical-map-authoring-tool are empty OPFOR placeholders; the retired-tools policy says no placeholder folders |  |  |
| B43TS-HARNESS | bf1943 | bf1943-native | Map and bot tests in the test harness: Xenia run tools are ready; map and bot tests are planned and not written |  |  |
| B43TS-NKLE | bf1943 | bf1943-native | Little-endian NavKit for converted BF1943 PC data: Only partly adapted (its prepare needs OPFOR's FbrbTool); meant for the retired PC port's converted levels |  |  |
| WW2-DEFERRED | OPFOR | pacific | Deferred WW2 asset items: The free BAR / Type 99 glTF models, a fully working Type 38 Arisaka, the install test bed (deferred by the user 2026-10-31). Also: bazooka rendering (G23). Also: destroyer fire support. Also: the US battle chatter ... |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| DX9-PORT | OPFOR, xenolith | shaders | The WW2 levels' Dx9 shader port: Planned 24-35 days; SC1's SM3 emission mode may change the estimate. BF1943 port gap G22 (from BFBC-G). Kept; re-estimated after SC1 (its SM3 emission mode) | SC1 | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| WW2-NAV | bfo, suite | navai | WW2 navmesh and bot planning: Don't start; a WW2 mode in the AI toolkit refusing modern kits; planes single-seaters. BF1943 port gap G1 (from BFBC-G). Rescoped to battlefield-opfor and the suite's NavKit WW2 mode |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| AURORA | suite, bfo | editor | The first in-game test of an exported Aurora level: Waits for in-game tests. Includes the first in-game test of any exported level (OPFOR, raised 2026-11-19). OPFOR's 2026-11-05 hold (no Aurora reuse until a full map editor) was lifted by the 2026-11-16 editor ruling. ... | MV0-12 |  |
| ONS-FAITHFUL | OPFOR, xenolith, bfo | onslaught | A faithful Xbox Onslaught port without the community mod's work: Keep the mod install and its backups for now; the night lamps of ONS_MP_002 to be converted, not dropped. |  |  |
| INGAME | all, OPFOR, bfo, suite | tooling | In-game tests and playthroughs (the suite's playtest backlog): Paused 2026-11-20; approved verification runs only. Backlog: terrain_edit section 5 (E5 / E7 / TG), E4's gameplay edits, AIS-rest2 steps 1-10, SPG2-rest7's probes, the stock-MP AI play test and experiment 0, Wake / ... |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| B43TS-DOCS | bf1943 | bf1943-native | bf1943-tool-suite: anything unique moved to the suite / xenolith, then a reference page of its peculiarities: Kept on hold. First move anything unique in bf1943-tool-suite to the suite or xenolith; afterwards write one document describing its peculiarities, as a reference for later. (Was: the README still describes the ... |  |  |
| CRASH-INV | bfo | host | The OPFOREngine.exe crash investigation: Until the user asks. Re-checked after VR-fix4; closed (dropped) if the crash does not reproduce |  |  |
| LIC-DEFER | bfo | release | Licensing fixes, deferred to the very end: persistence.rs grants, the promo bits, the Vietnam opt-in gate on 0x75FCC9, the 0x75FE35 redeem popup (B3, B4, MV0 rank 2); not until the user asks. |  |  |
| AIS-rest2-RE1 | suite | navai | The AI input object in a running game: Bot RE item 1: the play test (steps 1 - 7 of the plan) that proves BOT-CTL-2, BOT-CTL-3 and BOT-CTL-7 and decides between the two ways of BOT-CTL-4. Waits for in-game tests. Details ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE2 | suite | navai | Bots in captures and tickets: the play-test confirmation: Bot RE item 2: settled statically (captures BOT-GS-5; tickets and Rush lives BOT-GS-6 - 8); steps 8 and 9 of the play-test plan confirm it in game. Details: bfo:docs/tasks/spec-task-notes.md, "Bot AI". |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| LIVE-CT1 | bfo | host | One approved live run: the CT1 live checklist (horns, VO, repair pads, gear, kit bags, signs, skies, HUDs, menus): One approved live run: the CT1 live checklist (horns, VO, repair pads, gear, kit bags, signs, skies, HUDs, menus). CT1 impact: unverified; when: needs the user; 12 tracker items; groups: pacific-human-checks ... |  |  |
| NAP7 | xenolith | onslaught | NavKit path data for the mismatched maps (optional): MP_SP_001GR (SP_01 world) and MP_SP_003GR (SP_03 world), plus MP-area coverage. Proof: NavKit parity tooling; bots walk the MP layer. | NAP4 |  |
| PT-ERAS | suite, bfo | tooling | Pending playtests: eras: eras.md's eight playtests: each era loading in its own era in one session, switching to eras 2 and 3 offline, the gameModChange labels, each era's table entries, the era asset's pages, the offline level list's ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| PT-ERAS-N | suite, bfo | tooling | Pending playtests: N eras: eras_n.md's four playtests: a page above 3 in GameSettings.bin, gotoAndStop with an unknown label, a fifth era's frames, the server's level list with an era tag. On hold with the in-game tests (paused 2026-11-20). ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| PT-GAMEMODES | suite, bfo | tooling | Pending playtests: game modes: gamemodes.md's six playtests: the menu era after a Vietnam match, a level of another era in an era session, a Pacific level's stings, a new ModeID's squad behaviour, the mode names of Air Superiority and Onslaught, a ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| PT-SCRIPTING | suite, bfo | tooling | Pending playtests: scripting: scripting.md: a playtest of ChangeSetting (a level with a game setting entity) and a test start with IsMenuDevOptsEnabled forced (what DICE's debug-menu entities do). On hold with the in-game tests (paused ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| PT-SETTINGS | suite, bfo | tooling | Pending test start: settings files: settings.md: a test start with copies of the files: what the renderer does with SelectedRenderer_None, and what a damaged GameSettings.bin does. On hold with the in-game tests (paused 2026-11-20). Details ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| PT-SQUADS | suite, bfo | tooling | Pending playtest: squad spawning: squads.md: spawning on a mate prone on a ledge, in a full vehicle, outside the combat area, and twice in a row. On hold with the in-game tests (paused 2026-11-20). Details: bfo:docs/tasks/spec-task-notes.md. |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| PT-VEGETATION | suite, bfo | tooling | Pending playtests: vegetation: vegetation.md: a settings dump for the engine's default UndergrowthWindSpeed and UndergrowthMaxHeight, and a test start setting the engine settings from the command line (SET-CLI-1, VEG-UG-8). On hold with the ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| REG-PROBE1 | suite | formats | Registered but absent level bundles: does start-up really crash?: The Mod Loader pre-registered 10 community levels whether or not installed; test a fully absent registered level against a half-present one on a scratch copy (CSUM-CHK-2's open condition). In game, so on hold |  |  |
| SCR9a | xenolith | shaders | SC1-rest: X4510 >16 samplers, the DICE-evidenced Dx9 reduction or two-pass split (needs the user's ruling), part 1: SC1-rest: X4510 >16 samplers, the DICE-evidenced Dx9 reduction or two-pass split (needs the user's ruling), part 1. CT1 impact: donor; when: after the ruling; 107 tracker items; groups: sm3-x4510-sampler-limit. | SC1b-1 |  |
| WW2-KYBOAT | suite, bfo | navai | Experiment: a third Kynapse world for boats: The runtime builds one database per PathfindingTypes entry (0xF2EFF0 / 0xF1B980 loop the list), but no behaviour drives a boat by Kynapse (PBL is NTNone). One live check whether a boat PathfindingType plus a PBL-like ... | WW2-SEA1 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |

## Done (430)

Most recent first.

| Task | Done | Version | Repositories | What | Evidence |
|---|---|---|---|---|---|
| XM3 | 2026-11-28 | unreleased | suite, xenolith, bfo | bc2-formats into xenolith's frostbite-core, family by family, deleting xenolith's rewrites |  |
| XM2 | 2026-11-28 | unreleased | suite, xenolith | xenolith CI, an MIT-only build, an xma feature in the suite's bc2-convert |  |
| XM1 | 2026-11-28 | unreleased | bfo | bfo hygiene: the lock without the local patch, rust-toolchain / rust-version, launch.ini as a template, CI workflow |  |
| XBM1 | 2026-11-28 | unreleased | bfo | The console-call rewrite pass for the Xbox menus: movie walk, its gate and normalised command lists |  |
| XBM-T0 | 2026-11-28 | unreleased | bfo | The deep trace of the BFBC1 and BF1943 console menus, movie script to PC handler to data source |  |
| WW2B2 | 2026-11-28 | unreleased | bfo | bfo's BF1943 kit_count 4 to match the content and the rulings |  |
| WW2B1 | 2026-11-28 | unreleased | bfo | bfo's assets/ww2: the own and CC-BY assets split under 1 MB with manifest, licences and credits |  |
| WW2B0 | 2026-11-28 | unreleased | bfo, xenolith, suite | The WW2 asset inventory and the Setup-side design (read-only) |  |
| WW2-BOT0 | 2026-11-28 | unreleased | suite, bfo | WW2 bots design: water meshes, nearest capable vehicle, multimodal planner, pilots | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| VR2 | 2026-11-28 | unreleased | bfo | The second verification run: BFBC2 campaign and MP pass in game, BFBC1 and BF1943 still crash at level load |  |
| VR-fix4 | 2026-11-28 |  | bfo | Verification run after fix 4 and HK1, reaching Wake through the dev trigger |  |
| TR1 | 2026-11-28 |  | all | The whole-history task list (this round) |  |
| TR0 | 2026-11-28 |  | all | One complete task list, reconciled (this round) |  |
| SP-2 | 2026-11-28 | unreleased | bfo | The BFBC2 menu patches and the persistence work of MV0-9 / MV0-11 in bfo's host |  |
| SETUP-AUD0 | 2026-11-28 | unreleased | bfo, xenolith, suite | The full Setup pipeline audited and the rounds to build it planned |  |
| SC1a | 2026-11-28 | unreleased | xenolith, bfo, suite | SC1's first part: the PC shader databases for the Gunrack and the BFBC1 levels, and the BF1943 translation counts |  |
| RQ-DX9 | 2026-11-28 | unreleased | suite | renderqa on Direct3D 9: the Dx9 programs drawn offline (D3D9Ex) and held against Dx10 / 11 | `<suite>/rust/BENCHMARKS.md` "RQ-DX9" |
| REG2 | 2026-11-28 | unreleased | suite | Registry update from the research rounds of 2026-11-28 |  |
| REF1 | 2026-11-28 |  | suite, bfo | The old community tools read for ideas: FBOneTools and the Unity BC2 map editor, and their UI against ours |  |
| PHX0 | 2026-11-28 |  | suite, bfo | Project Phoenix's server-side mechanisms mapped to BFBC2Game.exe |  |
| OR13 | 2026-11-28 | 0.38.0 | suite, OPFOR | OPFOR in Rust, the rest of the Onslaught console port (stage 14, shader audit, community-mod level fixes, driver); fixes ONS4-S7 | [onslaught.md](../eras/onslaught.md) |
| NAV-MP1 | 2026-11-28 | unreleased | suite | NavKit path data rebuilt for every multiplayer level with the current generator, SectorOffsets, and the baseline | `<suite>/rust/BENCHMARKS.md` "NAV-MP1" |
| NAV-FEAT | 2026-11-28 | unreleased | suite | NavKit's optional OPFOR features: ladder links, floors of buildings and towers joined, interiors and doorways | `<suite>/rust/BENCHMARKS.md` "NAV-FEAT" |
| NAP0 | 2026-11-28 | unreleased | xenolith, suite | The community mod's Onslaught install taken apart: provenance of 286,427 entries and the recipe |  |
| KB1 | 2026-11-28 |  | bfo, suite, xenolith | The knowledge base checked against the code and the current state (battlefield-opfor, the suite, xenolith) |  |
| HK0 | 2026-11-28 |  | bfo, suite | Every guard, hook, patch and probe audited against DC0; the host-patching trail |  |
| HARN1 | 2026-11-28 | unreleased | suite | Agent-harness scheduling in the task registry: needs_slot / est_h / actual_h / tokens / worktrees / agent_state, build.py next / stale / budget, merge --actual-h --tokens |  |
| FIX7B | 2026-11-28 | unreleased | bfo | Fixes for VR3's findings, part b: BFBC1 profile handshake, BFBC1 reference case (console-refs-case), Onslaught Dist base layer |  |
| FIX7A | 2026-11-28 | unreleased | bfo | Fixes for VR3's findings, part a: offline JOIN GAME / quick match, crash exit codes, BF1943 HUD icon set and hud_root parts, BF1943 menu rows |  |
| FIX5 | 2026-11-28 | unreleased | bfo | The crash fixes from VR-fix4: BFBC1 / BF1943 level game modes, the engine-frame filter and the host crash report |  |
| DQ7 | 2026-11-28 |  | suite, bfo | The BFBC2 single-player campaign in battlefield-opfor's host, statically |  |
| DQ5 | 2026-11-28 |  | suite | DICE's AI start and the Kynapse runtime, statically |  |
| DQ0 | 2026-11-28 |  | suite, bfo | Every open RE question sorted: answerable from the decompiled database or needing the game |  |
| DA0 | 2026-11-28 | unreleased | suite, OPFOR, bfo | The data architecture: one data root, its registry, bfbc2 data where / doctor / plan / apply | `<suite>/rust/BENCHMARKS.md` "DA0" |
| CV1 | 2026-11-28 | unreleased | suite | Shader-database merge takes the mesh-part names of every entry it takes (the road-sign crash C1, 0x98BD6E) |  |
| CTR1 | 2026-11-28 | unreleased | suite, bfo, xenolith | The conversion tracker triaged with evidence (round CT1, 2026-11-28) |  |
| BOTM-PTS2 | 2026-11-28 | unreleased | suite | botmeasure: Vietnam M-COMs and BFBC1 Gold Rush crates read as objectives, with their stages (BOTM-PTS-4) | `<suite>/rust/BENCHMARKS.md` "BOTM-PTS2" |
| BOT0 | 2026-11-28 |  | suite, bfo | The bot baseline: the BF1943 bot work and Project Phoenix against ours, measured |  |
| BOT-MEAS1 | 2026-11-28 | unreleased | suite | The bot navigation measurement gate in Rust (bfbc2 botmeasure) | `<suite>/rust/BENCHMARKS.md` "BOT-MEAS1" |
| AV-P18 | 2026-11-28 | unreleased | suite | Asset viewer P18: Level & bundle inspector (a built or installed level's wiring into the game copy) | `<suite>/rust/BENCHMARKS.md` "AV-P18" |
| AV-P17 | 2026-11-28 | unreleased | suite | Asset viewer P17: Menus & HUD (APT) - timeline, display list, byte code, engine names, strings, compare |  |
| AV-CORE | 2026-11-28 | unreleased | suite | Asset viewer core: panel framework in the Asset preview, compare mode, bfbc2 assetview --json, P1 Geometry and P2 Textures | `<suite>/rust/BENCHMARKS.md` "AV-CORE" |
| AUD-FIX1 | 2026-11-28 | unreleased | suite, xenolith | AUD-CV1's small fixes: undergrowth / vertex strides, Wake's L8 tails, the WW2 weapon palettes, TEX-FMT-1 |  |
| APT-FN2 | 2026-11-28 | unreleased | xenolith, suite | xenolith's AptSwapper swaps DefineFunction2's register count and flags as two u16s (FIX6 V1 at the source); patch site lf.ui.sp_f9caa0_guard registered |  |
| bfo-fix3 | 2026-11-27 |  | bfo | battlefield-opfor fix round 3 | [mv0-summary.md](../research/rounds/mv0-summary.md) |
| bfo-fix2 | 2026-11-27 |  | bfo | battlefield-opfor fix round 2 |  |
| bfo-fix1 | 2026-11-27 |  | bfo | battlefield-opfor fix round 1 |  |
| XM0 | 2026-11-27 |  | all | Repo decoupling audit and the XM plan |  |
| XENO-MOD | 2026-11-27 |  | xenolith | xenolith modularised; xma behind a Cargo feature |  |
| XENO-DBXC | 2026-11-27 |  | xenolith | A pure-Rust xml-to-dbx compiler |  |
| XD2 | 2026-11-27 | 0.29.0 | suite | The shader translator's differential proof widened | `<suite>/rust/BENCHMARKS.md` "XD2" |
| XBM0 | 2026-11-27 |  | bfo | Research: BF1943's and BFBC1's original Xbox menus in the PC engine | [xbm0-summary.md](../research/rounds/xbm0-summary.md) |
| XB3D0 | 2026-11-27 |  | bfo | Research: the Xbox UI 3D scenes (Gunrack, 3D minimap, list screens, Live) | [xb3d0-summary.md](../research/rounds/xb3d0-summary.md) |
| TG4 | 2026-11-27 | 0.31.0 | suite | Vegetation, tiled layers and sculpt on a generated terrain | `<suite>/rust/BENCHMARKS.md` "TG4" |
| SUITE-PINS | 2026-11-27 |  | OPFOR, suite | SUITE_REQUIRES version pins |  |
| SPLIT1 | 2026-11-27 | 0.33.0 | suite | The specification's rule index split before it met the 1,000,000-byte limit | `<suite>/rust/BENCHMARKS.md` "SPLIT1" |
| SPG4-rest | 2026-11-27 | 0.29.0 | suite | What round SPG4 left, static only | `<suite>/rust/BENCHMARKS.md` "SPG4-rest" |
| SPG3-rest | 2026-11-27 | 0.29.0 | suite | What round SPG3 left, static only | `<suite>/rust/BENCHMARKS.md` "SPG3-rest" |
| SPG2-rest6 | 2026-11-27 | 0.32.0 | suite | Reverse engineering for the specification | `<suite>/rust/BENCHMARKS.md` "SPG2-rest6" |
| SPG2-rest5 | 2026-11-27 | 0.29.0 | suite | Reverse engineering for the specification | `<suite>/rust/BENCHMARKS.md` "SPG2-rest5" |
| OR9 | 2026-11-27 | 0.32.0 | suite, OPFOR | OPFOR in Rust, the Onslaught console port's stages 2 - 4 | `<suite>/rust/BENCHMARKS.md` "OR9" |
| OR8 | 2026-11-27 | 0.31.0 | suite, OPFOR | OPFOR in Rust, the leftovers | `<suite>/rust/BENCHMARKS.md` "OR8" |
| OR7 | 2026-11-27 | 0.29.0 | suite, OPFOR | OPFOR in Rust, rebuild_all as a step graph | `<suite>/rust/BENCHMARKS.md` "OR7" |
| OR6 | 2026-11-27 | 0.29.0 | suite, OPFOR | OPFOR in Rust, the export's install side | `<suite>/rust/BENCHMARKS.md` "OR6" |
| OR5 | 2026-11-27 | 0.27.0 | suite, OPFOR | OPFOR in Rust stage 5 | `<suite>/rust/BENCHMARKS.md` "OR5" |
| OR4 | 2026-11-27 | 0.28.0 | suite, OPFOR | OPFOR in Rust stage 4: the material grid and the pictures | `<suite>/rust/BENCHMARKS.md` "OR4" |
| OR15 | 2026-11-27 | 0.37.0 | suite, OPFOR | OPFOR in Rust, the leftovers part two | `<suite>/rust/BENCHMARKS.md` "OR15" |
| OR14 | 2026-11-27 | 0.33.0 | suite, OPFOR | OPFOR in Rust, the picture and menu leftovers | `<suite>/rust/BENCHMARKS.md` "OR14" |
| OR12 | 2026-11-27 | 0.35.0 | suite, OPFOR | OPFOR in Rust, the Onslaught console port's stages 11 - 13 | `<suite>/rust/BENCHMARKS.md` "OR12" |
| OR11 | 2026-11-27 | 0.34.0 | suite, OPFOR | OPFOR in Rust, the Onslaught console port's stages 8 - 10 | `<suite>/rust/BENCHMARKS.md` "OR11" |
| OR10 | 2026-11-27 | 0.36.0 | suite, OPFOR | OPFOR in Rust, the Onslaught console port's stages 5 - 7 | `<suite>/rust/BENCHMARKS.md` "OR10" |
| NKS-deep D | 2026-11-27 | 0.29.0 | suite | Walkability and extent | `<suite>/rust/BENCHMARKS.md` "NKS-deep D" |
| MV0 | 2026-11-27 |  | bfo | Research: what bfo must take over from OPFOR (ranked move list) | [mv0-summary.md](../research/rounds/mv0-summary.md) |
| MC0 | 2026-11-27 |  | bfo | Research: menu calls and the list service | [mc0-summary.md](../research/rounds/mc0-summary.md) |
| KB0 | 2026-11-27 |  | bfo | battlefield-opfor's engineering knowledge base | [README.md](../README.md) |
| JS0 | 2026-11-27 |  | all | Junk and duplicate scan of the projects folder |  |
| GM4 | 2026-11-27 | 0.36.0 | suite | N native eras, research, static only | `<suite>/rust/BENCHMARKS.md` "GM4" |
| GM1 | 2026-11-27 | 0.36.0 | suite | Native eras 2 / 3, research, static only | `<suite>/rust/BENCHMARKS.md` "GM1" |
| GM0 | 2026-11-27 | 0.34.0 | suite | Authoring new game modes and eras, research, static only | `<suite>/rust/BENCHMARKS.md` "GM0" |
| EP0 | 2026-11-27 |  | bfo | Research: engine patching for per-era data |  |
| E7-TG3 | 2026-11-27 |  | suite | Create Level's terrain | `<suite>/rust/BENCHMARKS.md` "E7-TG3" |
| E5-rest | 2026-11-27 | 0.29.0 | suite | What round E5 left | `<suite>/rust/BENCHMARKS.md` "E5-rest" |
| E4-rest2 | 2026-11-27 | 0.29.0 | suite | What E4 and E4-rest left | `<suite>/rust/BENCHMARKS.md` "E4-rest2" |
| DOC1 | 2026-11-27 | 0.36.0 | all, OPFOR, bfo, private | OPFOR's superseded documents removed, its private research moved | `<suite>/rust/BENCHMARKS.md` "DOC1" |
| DC0 | 2026-11-27 | 0.36.0 | private, suite | The decompiled database of BFBC2Game.exe | `<suite>/rust/BENCHMARKS.md` "DC0" |
| CA0 | 2026-11-27 |  | bfo | Research: shader coverage audit and ranking | [ca0-summary.md](../research/rounds/ca0-summary.md) |
| BFO-RUNTIME | 2026-11-27 |  | bfo, xenolith | OPFOR's runtime features, the stock-MP bots layer and the console aimer in bfo |  |
| BFO-LIVE-1127 | 2026-11-27 |  | bfo | Approved verification runs of bfo (2026-11-27) |  |
| BFO-ERAMENUS | 2026-11-27 |  | bfo | Era-isolated menus for BFBC1 and BF1943 |  |
| BF1943-RETIRE | 2026-11-27 |  | private | The two BF1943 repositories bundled and archived; battlefield-decomp-work set up |  |
| XENO-BFBC1 | 2026-11-26 |  | xenolith | BFBC1 Frostbite 1.0 to 1.5 upgraders |  |
| BFO-INIT | 2026-11-26 |  | bfo | battlefield-opfor's Rust workspace created |  |
| BFBC1-SPBOOT | 2026-11-26 |  | bfo | BFBC1 single-player boots into live gameplay in the BFBC2 engine |  |
| BFBC-S5 | 2026-11-26 |  | all, bfo | BFBC1 porting spec v2.1: ported and booting |  |
| BFBC-S4 | 2026-11-26 |  | all, bfo | Rehosted engine architecture, milestones 1-3 |  |
| XENO-RESEARCH | 2026-11-24 |  | xenolith | Xbox 360 engine and middleware research |  |
| XENO-INIT | 2026-11-24 |  | xenolith | xenolith: a modular Rust Xbox 360 to PC porting toolkit |  |
| XENO-GUI | 2026-11-24 |  | xenolith | xenolith GUI, design tokens and docs |  |
| BFBC-S3 | 2026-11-24 |  | all, bfo | Unified 4-mode architecture and hub design |  |
| BFBC-S2 | 2026-11-24 |  | all, bfo | BF1943 specification and port gaps |  |
| WW2-ORD1 | 2026-11-23 | 0.25.0 | OPFOR, suite | OPFOR | `<suite>/rust/BENCHMARKS.md` "WW2-ORD1" |
| WW2-ORC1 | 2026-11-23 | 0.25.0 | OPFOR, suite | OPFOR | `<suite>/rust/BENCHMARKS.md` "WW2-ORC1" |
| TG2 | 2026-11-23 | 0.25.0 | suite | The generated terrain's ring and visual side | `<suite>/rust/BENCHMARKS.md` "TG2" |
| TG1 | 2026-11-23 | 0.25.0 | suite | The terrain generator's core in Rust | `<suite>/rust/BENCHMARKS.md` "TG1" |
| TG0 | 2026-11-23 | 0.25.0 | suite | Terrain generator feasibility and spec | `<suite>/rust/BENCHMARKS.md` "TG0" |
| SPG4 | 2026-11-23 | 0.25.0 | suite | The specification's census | `<suite>/rust/BENCHMARKS.md` "SPG4" |
| SPG3 | 2026-11-23 | 0.25.0 | suite | The specification's gap pass for four systems | `<suite>/rust/BENCHMARKS.md` "SPG3" |
| SPG2-rest4 | 2026-11-23 | 0.25.0 | suite | Reverse engineering for the specification | `<suite>/rust/BENCHMARKS.md` "SPG2-rest4" |
| PR1b-2-rest3 | 2026-11-23 | 0.25.0 | suite | The Granny object in Rust; texqa's rayon measured | `<suite>/rust/BENCHMARKS.md` "PR1b-2-rest3" |
| PR1b-2-rest2 | 2026-11-23 | 0.24.0 | suite | Merge step 3, typed menu errors, decimate and shapes in Rust | `<suite>/rust/BENCHMARKS.md` "PR1b-2-rest2" |
| OR3c | 2026-11-23 | 0.25.0 | suite, OPFOR | OPFOR in Rust stage 3c | `<suite>/rust/BENCHMARKS.md` "OR3c" |
| OR3b | 2026-11-23 | 0.23.0 | suite, OPFOR | OPFOR in Rust stage 3b | `<suite>/rust/BENCHMARKS.md` "OR3b" |
| OR2 | 2026-11-23 | 0.26.0 | suite, OPFOR | OPFOR in Rust stage 2, the level build | `<suite>/rust/BENCHMARKS.md` "OR2" |
| NKS-deep E | 2026-11-23 | 0.25.0 | suite | The measures and node placement's remaining inputs | `<suite>/rust/BENCHMARKS.md` "NKS-deep E" |
| NKS-deep C | 2026-11-23 | 0.25.0 | suite | NavKit's offline sampler in Rust | `<suite>/rust/BENCHMARKS.md` "NKS-deep C" |
| NKS-deep B | 2026-11-23 | 0.25.0 | suite | DICE's node placement read from BFBC2Game.exe's map builder | `<suite>/rust/BENCHMARKS.md` "NKS-deep B" |
| NET2 | 2026-11-23 | 0.25.0 | suite | BFBC2's network layer in depth, static only |  |
| E5 | 2026-11-23 | 0.25.0 | suite | Terrain sculpt and paint | `<suite>/rust/BENCHMARKS.md` "E5" |
| BFBC-S1 | 2026-11-23 |  | all | BFBC1 behaviour specification v1.0 |  |
| BFBC-A2 | 2026-11-23 |  | all | BFBC1 strings, bundles and config extracted |  |
| BFBC-A1 | 2026-11-23 |  | all | BFBC1 disc inventory and XEX metadata |  |
| VIET-DEFAULT | 2026-11-22 |  | OPFOR | Vietnam opt-in on by default |  |
| SPV1-fix | 2026-11-22 | 0.23.0 | suite | What round SPV1's verification found | `<suite>/rust/BENCHMARKS.md` "SPV1-fix" |
| SPV1 | 2026-11-22 | 0.22.0 | suite | The specification's verification pass | `<suite>/rust/BENCHMARKS.md` "SPV1" |
| SPG2-rest3 | 2026-11-22 | 0.22.0 | suite | Reverse engineering for the specification, with AIS-rest2's static half | `<suite>/rust/BENCHMARKS.md` "SPG2-rest3" |
| SPG2-rest2 | 2026-11-22 | 0.21.0 | suite | Reverse engineering for the specification | `<suite>/rust/BENCHMARKS.md` "SPG2-rest2" |
| SPG2-rest | 2026-11-22 | 0.17.0 | suite | What SPG2 left | `<suite>/rust/BENCHMARKS.md` "SPG2-rest" |
| SPG2 | 2026-11-22 | 0.15.0 | suite | The rest of the specification's gap pass | `<suite>/rust/BENCHMARKS.md` "SPG2" |
| SPG | 2026-11-22 | 0.15.0 | suite | The specification's gap pass | `<suite>/rust/BENCHMARKS.md` "SPG" |
| QW3 | 2026-11-22 | 0.15.0 | suite | Small cleanups | `<suite>/rust/BENCHMARKS.md` "QW3" |
| PYI | 2026-11-22 | 0.15.0 | suite | The Python inventory | `<suite>/rust/BENCHMARKS.md` "PYI" |
| PR1b-2-rest | 2026-11-22 | 0.19.0 | suite, OPFOR | The mesh viewer's Python API on its Rust port | `<suite>/rust/BENCHMARKS.md` "PR1b-2-rest" |
| PR1b-2 | 2026-11-22 | 0.17.0 | suite | Crate shape, in part | `<suite>/rust/BENCHMARKS.md` "PR1b-2" |
| PR1b-1e | 2026-11-22 | 0.22.0 | suite, OPFOR | The DBX catalogue's cache in Rust | `<suite>/rust/BENCHMARKS.md` "PR1b-1e" |
| PR1b-1d | 2026-11-22 | 0.21.0 | suite, OPFOR | The parity tools in Rust | `<suite>/rust/BENCHMARKS.md` "PR1b-1d" |
| PR1b-1c | 2026-11-22 | 0.20.0 | suite, OPFOR | Sounds decoded in Rust, content keys, the export's one walk, in part | `<suite>/rust/BENCHMARKS.md` "PR1b-1c" |
| PR1b-1-rest | 2026-11-22 | 0.16.0 | suite | The rest of storage and I/O, in part | `<suite>/rust/BENCHMARKS.md` "PR1b-1-rest" |
| PR1b-1 | 2026-11-22 | 0.16.0 | suite | Storage, I/O and memory, in part | `<suite>/rust/BENCHMARKS.md` "PR1b-1" |
| PR1b-0 | 2026-11-22 | 0.15.0 | suite | The map editor's core before E4 | `<suite>/rust/BENCHMARKS.md` "PR1b-0" |
| OR3a | 2026-11-22 | 0.18.0 | suite, OPFOR | OPFOR in Rust stage 3a, the shader Merger | `<suite>/rust/BENCHMARKS.md` "OR3a" |
| OPFOR-Q2 | 2026-11-22 |  | OPFOR | OPFOR quality round 2: mypy to 0 |  |
| NKS-rest2 | 2026-11-22 | 0.17.0 | suite | The Kynapse generator's rules against the levels' own data | `<suite>/rust/BENCHMARKS.md` "NKS-rest2" |
| NKS-rest | 2026-11-22 | 0.16.0 | suite | The Kynapse specification's open rules | `<suite>/rust/BENCHMARKS.md` "NKS-rest" |
| NKS-deep A | 2026-11-22 | 0.23.0 | suite | The Kynapse generator's parameters and public documentation | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "NKS-deep A" |
| NKS | 2026-11-22 | 0.15.0 | suite | The Kynapse specification | `<suite>/rust/BENCHMARKS.md` "NKS" |
| NKG3 | 2026-11-22 | 0.25.0 | suite | NavKit's step data toward DICE's | `<suite>/rust/BENCHMARKS.md` "NKG3" |
| NKG2 | 2026-11-22 | 0.22.0 | suite | NavKit's graph toward DICE's | `<suite>/rust/BENCHMARKS.md` "NKG2" |
| NKG1 | 2026-11-22 | 0.17.0 | suite | NavKit's path data, structure toward DICE's | `<suite>/rust/BENCHMARKS.md` "NKG1" |
| NK6 | 2026-11-22 | 0.16.0 | suite | NavKit in the editor and the export's path data built in process | `<suite>/rust/BENCHMARKS.md` "NK6" |
| NK5-rest | 2026-11-22 | 0.17.0 | suite | Navbuild.py retired | `<suite>/rust/BENCHMARKS.md` "NK5-rest" |
| NK5 | 2026-11-22 | 0.16.0 | suite | NavKit's build fully in Rust | `<suite>/rust/BENCHMARKS.md` "NK5" |
| NK4 | 2026-11-22 | 0.15.0 | suite | NavKit's walkability end to end in Rust | `<suite>/rust/BENCHMARKS.md` "NK4" |
| NK3 | 2026-11-22 | 0.14.0 | suite | NavKit's D lines and F cells in Rust | `<suite>/rust/BENCHMARKS.md` "NK3" |
| MM1 | 2026-11-22 | 0.18.0 | suite, OPFOR | The OPFOR mod manager | `<suite>/rust/BENCHMARKS.md` "MM1" |
| E4-rest | 2026-11-22 | 0.23.0 | suite | What E4 left, in part | `<suite>/rust/BENCHMARKS.md` "E4-rest" |
| E4 | 2026-11-22 | 0.21.0 | suite | The map editor's gameplay tools | `<suite>/rust/BENCHMARKS.md` "E4" |
| CI1 | 2026-11-22 | 0.19.0 | suite | GitHub's checks run green but for the audio group | `<suite>/rust/BENCHMARKS.md` "CI1" |
| AIS-rest | 2026-11-22 | 0.17.0 | suite | The bot AI specification's static RE | `<suite>/rust/BENCHMARKS.md` "AIS-rest" |
| AIS | 2026-11-22 | 0.15.0 | suite | The bot AI specification | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "AIS" |
| A2 | 2026-11-22 | 0.16.0 | suite | The auto layout's vehicles, control and the export's path-data step | `<suite>/rust/BENCHMARKS.md` "A2" |
| XF1 | 2026-11-21 | 0.10.0 | suite | The export registers every mesh the level reaches in its shader databases | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "XF1" |
| VW2 | 2026-11-21 | 0.10.0 | suite | The mode view layer | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "VW2" |
| V1 | 2026-11-21 | 0.14.0 | suite | The export's compatibility and validation layer | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "V1" |
| TS1 | 2026-11-21 | 0.10.0 | suite | Faster test tiers | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "TS1" |
| SG1 | 2026-11-21 | 0.12.0 | suite | Static group members editable | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "SG1" |
| RT3 | 2026-11-21 | 0.10.0 | suite, OPFOR | Hpdtool.parse and the Wave readers retired after their errors were ported | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "RT3" |
| R5e | 2026-11-21 | 0.11.0 | suite | The WW2 open sea drawn | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "R5e" |
| R5d | 2026-11-21 | 0.10.0 | suite | The game-accurate view's visual gaps | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "R5d" |
| QW2 | 2026-11-21 | 0.10.0 | suite | The audits' leftovers | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "QW2" |
| PR1a | 2026-11-21 | 0.14.0 | suite | The post-Rust improvements' small fixes that stop drift | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "PR1a" |
| OR1 | 2026-11-21 | 0.14.0 | suite, OPFOR | "OPFOR in Rust", stage 1 | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "OR1" |
| OR0 | 2026-11-21 |  | OPFOR, suite | Project OPFOR's round |  |
| OP1 | 2026-11-21 | 0.12.0 | suite | The editor's core before E5 | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "OP1" |
| NK2 | 2026-11-21 | 0.14.0 | suite | NavKit's build, graphs to file, in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "NK2" |
| NK1 | 2026-11-21 | 0.14.0 | suite | Navkit apply's edit stage in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "NK1" |
| HG1 | 2026-11-21 | 0.11.0 | suite | The Rust test binaries' hangs and slow tests | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "HG1" |
| GR4 | 2026-11-21 | 0.13.0 | suite | DbxEditGUI, the last C#, folded into the editor as the DBX inspector | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "GR4" |
| GR3 | 2026-11-21 | 0.11.0 | suite | The mesh viewer folded into the asset browser | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "GR3" |
| DF2 | 2026-11-21 | 0.10.0 | suite, OPFOR | Install and revert safety | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "DF2" |
| DF1 | 2026-11-21 | 0.10.0 | suite | The editor's state and gating | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "DF1" |
| AV1 | 2026-11-21 | 0.14.0 | suite | O2's build-795745 stand-in exe written without its MZ / PE signatures | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "AV1" |
| A1 | 2026-11-21 | 0.15.0 | suite | The optional auto layout of a mode's gameplay | `<suite>/rust/BENCHMARKS.md` "A1" |
| WK1 | 2026-11-20 |  | OPFOR | work folder clean-up recorded |  |
| VW1 | 2026-11-20 | 0.10.0 | suite | The view toggles | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "VW1" |
| SV1 | 2026-11-20 | 0.10.0 | suite | The simplified view draws the objects' render meshes | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "SV1" |
| SP2 | 2026-11-20 |  | suite | The engine specification, layers 3 and 4 |  |
| SD1 | 2026-11-20 | 0.10.0 | suite | The shader database reader's last Python | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "SD1" |
| RV1 | 2026-11-20 |  | suite | The game-accurate view draws the whole terrain and every placed mesh |  |
| RT2 | 2026-11-20 | 0.10.0 | suite | Record then retire | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "RT2" |
| RT1 | 2026-11-20 | 0.10.0 | suite | Full tier 232 of 232 | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "RT1" |
| QW1 | 2026-11-20 | 0.10.0 | suite, OPFOR | Audit AU2's quick wins | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "QW1" |
| O5 | 2026-11-20 | 0.10.0 | suite | Shaderdb | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "O5" |
| GW1 | 2026-11-20 | 0.10.0 | suite | The game-accurate view finds a level's weather through its weather entity and the bundle ... | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "GW1" |
| GR2 | 2026-11-20 | 0.10.0 | suite | The Navigation Studio folded into the editor's AI workspace and retired | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "GR2" |
| GR1 | 2026-11-20 | 0.10.0 | suite | The Map Inspector folded into the map editor and retired | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "GR1" |
| FM1 | 2026-11-20 | 0.10.0 | suite, OPFOR | The map editor's own folder bfbc2-map-editor\ |  |
| F4 | 2026-11-20 | 0.10.0 | suite | F3's leftovers in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "F4" |
| EX1 | 2026-11-20 | 0.10.0 | suite, OPFOR | Every name of an export editable and checked together | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "EX1" |
| E3d-ED | 2026-11-20 |  | suite, OPFOR | Any map exported to any era and any of its multiplayer modes | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3d (map export)" |
| DOCS-1120 | 2026-11-20 |  | suite, OPFOR | Documentation brought up to date with what is built (the 11-20 DOC round) |  |
| SP1 | 2026-11-19 |  | suite | The engine specification, layers 1-2 |  |
| R5c | 2026-11-19 | 0.9.0 | suite | The game-accurate view interactive and editable, the picture unchanged | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "R5c" |
| P1 | 2026-11-19 | 0.9.0 | suite | ROADMAP.md, CHANGELOG.md, VERSION 0.9.0 |  |
| O4 | 2026-11-19 | 0.9.0 | suite | NavKit's driver and tools, the editor's prepare, the test harness and texqa in bfbc2.exe ... | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "O4" |
| O3 | 2026-11-19 | 0.9.0 | suite | Caches, stock-MP, aptgraft, audio, BF1943 parity tools, meshview and culltree in ... | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "O3" |
| O2 | 2026-11-19 | 0.9.0 | suite | The menu, crash-reader and NavKit / converter command lines in bfbc2.exe ... | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "O2" |
| I1 | 2026-11-19 | 0.9.0 | suite | The suite's application icon |  |
| G4 | 2026-11-19 | 0.9.0 | suite | The start flow | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "G4" |
| E3c-ED | 2026-11-19 |  | suite, OPFOR | The exported level's announcer voice-over follows its profile |  |
| E3b-ED | 2026-11-19 |  | suite, OPFOR | Exports for every content profile |  |
| E2b | 2026-11-19 | 0.9.0 | suite | Context menus, edit modes, sink by mouse, deep duplicate, the asset browser | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E2b" |
| D1 | 2026-11-19 | 0.9.0 | suite, OPFOR | The disk budget | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "D1" |
| CT1 | 2026-11-19 | 0.24.0 | suite | Culltree add streamed | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "CT1" |
| WW2-PLANSPEED | 2026-11-18 |  | OPFOR | WW2 install plan sped up |  |
| S1 | 2026-11-18 | 0.8.0 | suite | Streamed bundle packing, process-wide BF1943 restart points, the shader coverage index | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "S1" |
| R5b | 2026-11-18 | 0.8.0 | suite | The game-accurate view draws the whole level, pixel for pixel against the C++ render ... |  |
| R5 | 2026-11-18 | 0.8.0 | suite | Game-accurate rendering, phase 1 | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "R5" |
| R4 | 2026-11-18 | 0.8.0 | suite, OPFOR | DbxEdit.exe and FbrbTool.exe retired as tools |  |
| R3 | 2026-11-18 |  | suite | The shader translator's Python HLSL emission retired |  |
| R2 | 2026-11-18 |  | suite | The converters' ported Python retired |  |
| R1 | 2026-11-18 |  | suite | The rest of NavKit's ported Python retired |  |
| OPFOR-Q1 | 2026-11-18 |  | OPFOR | Quality round 1: suite ruff + mypy rules |  |
| O1 | 2026-11-18 | 0.8.0 | suite | The orchestration inventory; FbrbTool's and DbxEdit's command lines as bfbc2.exe fbrbtool ... | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "O1" |
| G3 | 2026-11-18 |  | suite | The levels that live only in game\Package | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "G3" |
| G2 | 2026-11-18 |  | suite | The user's decisions on G1 | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "G2" |
| G1 | 2026-11-18 |  | suite | The editor's shell and read-only map view | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "G1" |
| F3 | 2026-11-18 |  | suite | The rest of the Python format readers and writers in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "F3" |
| F2b | 2026-11-18 |  | suite | The BF1943 importer's remaining Python | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "F2b" |
| F2a | 2026-11-18 |  | suite | The console converter's rest, the model tools and Granny's writing side in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "F2a" |
| F1a | 2026-11-18 |  | suite | The core format readers' and writers' Python retired |  |
| F0 | 2026-11-18 |  | suite | The file formats with no Rust yet ported | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "F0" |
| E4f | 2026-11-18 |  | suite | The map and bot test harness and the crash-reader tools in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E4f" |
| E4e | 2026-11-18 |  | suite | NavKit's tools around the build in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E4e" |
| E4d | 2026-11-18 | 0.8.0 | suite | Dbxport's partition port in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E4d" |
| E4c | 2026-11-18 |  | suite | Aptgraft's movie model, aptcheck and aptrefs in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E4c" |
| E4b | 2026-11-18 |  | suite | The shader database logic in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E4b" |
| E4a | 2026-11-18 |  | suite | The stock-MP AI layer's logic in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E4a" |
| E3 | 2026-11-18 | 0.8.0 | suite, OPFOR | Export of an edited level as a new multiplayer level |  |
| E2 | 2026-11-18 | 0.8.0 | suite | Editing an existing map, first part | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E2" |
| RUST-PLAN | 2026-11-17 |  | OPFOR | OPFOR Rust port plan |  |
| RETIRE-E1 | 2026-11-17 |  | suite | Texture conversion's and NavKit's E1d Python retired |  |
| REPLACE-RETRY | 2026-11-17 |  | suite | Whole-file writes wait out a moment's lock |  |
| E3r | 2026-11-17 |  | suite | The rest of the BF1943 importer faster by measurement | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3r" |
| E3q | 2026-11-17 |  | suite | Logs capped by size and day, archived before pruning |  |
| E3p | 2026-11-17 |  | suite | Cache housekeeping |  |
| E3o | 2026-11-17 |  | suite | Navdata, kymesh, navpath, havok.verify and texqa faster, each against its reference | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3o" |
| E3n | 2026-11-17 |  | suite | The menu tools' APT decoder in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3n" |
| E3m | 2026-11-17 |  | suite | The sweep of the unprofiled tools, ranked by expected gain | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3m" |
| E3l | 2026-11-17 |  | suite | shaderview -serve: one Direct3D device for many jobs | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3l" |
| E3k | 2026-11-17 |  | suite | FbrbTool's commands in process | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3k" |
| E3j | 2026-11-17 |  | suite | The stock-MP AI layer's bundles unpacked in process | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3j" |
| E3i | 2026-11-17 |  | suite | Granny skeletons and animations in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3i" |
| E3h | 2026-11-17 |  | suite | The rest of NavKit's generator pieces and parity measures in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3h" |
| E3g | 2026-11-17 |  | suite | The BF1943 model, physics and effect ports faster, byte-identical | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3g" |
| E3f | 2026-11-17 |  | suite | The Xbox 360 shader translator in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3f" |
| E3e | 2026-11-17 |  | suite | The bundle cache | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3e" |
| E3d | 2026-11-17 | 0.10.0 | suite | HLSL compiles cached and on all cores; dbxport's ranking from an index | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3d" |
| E3c | 2026-11-17 | 0.9.0 | suite | The rest of NavKit's generator's hot paths in Rust |  |
| E3b | 2026-11-17 | 0.9.0 | suite | DbxEdit's commands in process through the Rust core | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3b" |
| E3a | 2026-11-17 |  | suite, OPFOR | The EA-XAS audio encoder and decoder in Rust | `<suite>/rust/BENCHMARKS_ARCHIVE_1.md` "E3a" |
| E2b-RT | 2026-11-17 |  | suite | run_tests.py runs tests side by side |  |
| E2a | 2026-11-17 |  | suite | NavKit's walkability rules, areas and cell picking in Rust |  |
| WW2-OBJAUDIT | 2026-11-16 |  | OPFOR | WW2 object render audit fixes |  |
| WW2-KITBAGS | 2026-11-16 |  | OPFOR | Kit bags, sprint sound, sound fields |  |
| PAC-MENUMAP | 2026-11-16 |  | OPFOR | Menus and minimap for Pacific maps |  |
| E1a-e | 2026-11-16 |  | suite, OPFOR | The level loader, terrain / water / collision, the writers |  |
| E0 | 2026-11-16 |  | suite | The Cargo workspace, the DBX and FBRB readers in Rust, bfbc2core.dbx on Rust with a ... | `<suite>/rust/BENCHMARKS.md` "E0" |
| DBXPORT-FAIR | 2026-11-16 |  | suite, OPFOR | dbxport's fair ports pass again |  |
| WW2-VEHSOUNDS | 2026-11-15 |  | OPFOR | Vehicle sounds and horns |  |
| WW2-OOB | 2026-11-15 |  | OPFOR | Out-of-bounds shelling and ceiling |  |
| WW2-DOMES | 2026-11-15 |  | OPFOR | Guadalcanal / Iwo Jima domes, LCVP throttle |  |
| WW2-CHARSHADERS | 2026-11-15 |  | OPFOR | Soldier shader translation on |  |
| SUITE-0.6 | 2026-11-15 |  | suite | Version 0.6.0: Xbox 360 shaders on PC for terrain, sub-terrain rings, format 9 |  |
| REBUILD-FAST | 2026-11-15 |  | OPFOR | Faster rebuilds and unattended playtest driver |  |
| QA-SWEEP-1114 | 2026-11-15 |  | OPFOR | QA sweep of 2026-11-14 |  |
| QA-1115 | 2026-11-15 |  | OPFOR | QA C3 / C12 and DLL robustness |  |
| PAC-AWARDS-TBL | 2026-11-15 |  | OPFOR | BF1943 awards table (step 2) |  |
| DEEP-SCAN | 2026-11-15 |  | suite | The deep scan: atomic installs and writes, honest caches |  |
| WW2-QUICKWINS | 2026-11-14 |  | OPFOR | Pacific quick wins |  |
| WW2-MARKERS | 2026-11-14 |  | OPFOR | Conquest flag markers as DICE's |  |
| PAC-SYSTEMS | 2026-11-14 |  | OPFOR | DMZ, repair stations, Air Superiority, gear, loading, VO |  |
| WW2-SCOPEZOOM | 2026-11-13 |  | OPFOR | Scoped Garand / Type 5 grey zoom fixed |  |
| WW2-MAPVIS | 2026-11-13 |  | OPFOR | Pause / loading map visibility and ocean |  |
| WW2-KUROGANE | 2026-11-13 |  | OPFOR | Kurogane from BF1943's data |  |
| ONS-VEHFIX | 2026-11-13 |  | OPFOR | Onslaught invisible vehicles and seat input |  |
| WW2-STRIPS | 2026-11-12 |  | OPFOR, suite | Terrain strips (roads, decals) |  |
| WW2-PATCHES | 2026-11-12 |  | OPFOR, suite | Terrain patches |  |
| WW2-NOV12-PROD | 2026-11-12 |  | OPFOR | Water, shore and research reviews |  |
| WW2-MORELEVELS | 2026-11-12 |  | OPFOR, suite | Guadalcanal, Iwo Jima, Coral Sea |  |
| WW2-ICONS | 2026-11-12 |  | OPFOR | WW2 vehicle icons |  |
| PAC-BROWSER | 2026-11-12 |  | OPFOR | Per-mode server browser lists |  |
| TRACK-E | 2026-11-10 |  | OPFOR, suite | Track E rendering fixes |  |
| SUITE-0.5 | 2026-11-10 |  | suite | Version 0.5.0: the BF1943 importer's ground truth and the offline QA tools |  |
| S4-SOLDIERS | 2026-11-10 |  | OPFOR, suite | Stage 4: BF1943 soldiers in the kits |  |
| S2-VEH | 2026-11-10 |  | OPFOR, suite | Stage 2: vehicles, weapons, physics materials |  |
| S2-FX | 2026-11-10 |  | OPFOR, suite | Stage 2: effects and sounds |  |
| QA-CHECKS | 2026-11-10 |  | OPFOR | qa_checks after every rebuild |  |
| Q1-Q3-M1 | 2026-11-10 |  | suite | Quality rounds 1-3 and architecture step M1 (one path finder) |  |
| TONIGHT-MISC | 2026-11-09 |  | OPFOR | Research write-ups and small fixes |  |
| STAGE3-LEVEL | 2026-11-09 |  | OPFOR | Stage 3: Wake level fixes |  |
| STAGE1-DBXPORT | 2026-11-09 |  | OPFOR, suite | Stage 1: WW2 builds on the rewritten dbxport |  |
| STAGE05 | 2026-11-09 |  | OPFOR | Stage 0.5: install safety |  |
| PAC-SEP | 2026-11-09 |  | OPFOR | Pacific War separation (P0 / P1) |  |
| AUDIT-1109 | 2026-11-09 |  | OPFOR | Code and parity audits |  |
| ATLAS | 2026-11-09 |  | OPFOR, suite | Merged emitter atlas for Wake |  |
| ARCH-AUDIT | 2026-11-09 |  | suite | The suite's architecture audit (read-only) |  |
| WW2-XLATE-WAKE | 2026-11-08 |  | OPFOR | BF1943 shaders translated for Wake |  |
| WW2-WEAPONPT | 2026-11-08 |  | OPFOR | WW2 weapon playtest fixes and previewer |  |
| WW2-PLANES | 2026-11-08 |  | OPFOR | Zero and Corsair ported; seats; boat release |  |
| PAC-MODE | 2026-11-08 |  | OPFOR | Pacific War third mode and menu |  |
| SUITE-0.4 | 2026-11-07 |  | suite | Version 0.4.0: Xbox 360 terrain / sound / texture conversion and the Xenos shader translator |  |
| WW2-WAKEINSTALL | 2026-11-06 |  | OPFOR | Wake installed and playable offline |  |
| WW2-VO | 2026-11-06 |  | OPFOR | Wake voice-over from BF1943 |  |
| WW2-TYPE38 | 2026-11-06 |  | OPFOR | Type 38 Arisaka and bayonets |  |
| WW2-RIFLEGREN | 2026-11-06 |  | OPFOR | Rifle grenades as Assault gadgets |  |
| WW2-PICTURES | 2026-11-06 |  | OPFOR | Loadout pictures for new WW2 weapons |  |
| WW2-LICENCE | 2026-11-06 |  | OPFOR | WW2 maps grant licence items offline |  |
| WW2-KITS | 2026-11-06 |  | OPFOR | US Marines and SNLF kits |  |
| WW2-GRIME | 2026-11-06 |  | OPFOR | Grime pass and detail layers |  |
| WW2-DUPES | 2026-11-06 |  | OPFOR | WW2 duplicates: Daihatsu, Type 95 boat, Type 100 |  |
| WW2-COMMON | 2026-11-06 |  | OPFOR | WW2 common bundles |  |
| WW2-AMBIENCE | 2026-11-06 |  | OPFOR | Wake ambience |  |
| BF43-STATUS | 2026-11-06 |  | bf1943 | Final status docs |  |
| B43TS-SM | 2026-11-06 |  | bf1943 | State machines and transactions |  |
| B43TS-MUT | 2026-11-06 |  | bf1943 | Mutation testing and branch coverage |  |
| B43TS-DEFER | 2026-11-06 |  | bf1943 | NavKit deferred rules settled for BF1943 |  |
| WW2-WAKELEVEL | 2026-11-05 |  | OPFOR | Wake Island level in BFBC2's schema |  |
| WW2-OBJECTS | 2026-11-05 |  | OPFOR | BF1943 static objects |  |
| WW2-M1897 | 2026-11-05 |  | OPFOR | Winchester 1897 trench gun |  |
| BF43-SM | 2026-11-05 |  | bf1943 | Explicit state machines in rsbot and rsnav |  |
| B43TS-ARCH | 2026-11-05 |  | bf1943 | ARCHITECTURE pages |  |
| B43TS-CIFIX | 2026-11-03 |  | bf1943 | CI fixes and dependency bumps |  |
| B43TS-TYPES | 2026-11-01 |  | bf1943 | Types and CI hygiene |  |
| B43TS-READ8 | 2026-11-01 |  | bf1943 | Readability to 8 |  |
| WW2-WEAPONS | 2026-10-31 |  | OPFOR | BF1943 weapons in BFBC2 |  |
| WW2-VEHICLES | 2026-10-31 |  | OPFOR | BF1943 vehicles in BFBC2 |  |
| WW2-PLAN | 2026-10-31 |  | OPFOR | WW2 port plan |  |
| WW2-HAVOK | 2026-10-31 |  | OPFOR, suite | Havok 4.6.1 to 5.5 physics converter |  |
| WW2-BF1943SRC | 2026-10-31 |  | OPFOR | BF1943 as the WW2 source |  |
| WW2-BAYONET | 2026-10-31 |  | OPFOR | DICE bayonet and bayonet thrust |  |
| SUITE-0.3 | 2026-10-31 |  | suite | Version 0.3.0: console converter, shader / cull-tree / mesh / model / animation tools, BF1943 import pipeline |  |
| ORS-SUITESYNC | 2026-10-31 |  | bf1943 | Scripts follow the suite's refactor |  |
| ONS-MARKV | 2026-10-31 |  | OPFOR | Mark V patrol boat on Valparaiso |  |
| ONS-CONSOLE | 2026-10-31 |  | OPFOR | Console Onslaught ports of all four maps |  |
| BF43-REVIEW | 2026-10-31 |  | bf1943 | rsbot / navhost / rsnav review fixes |  |
| B43TS-STRUCT | 2026-10-31 |  | bf1943 | Shared NavKit folder and readability pass |  |
| B43TS-REV3 | 2026-10-31 |  | bf1943 | Review round 3 |  |
| B43TS-PKG | 2026-10-31 |  | bf1943 | Packaging and CI |  |
| B43TS-LINT | 2026-10-31 |  | bf1943 | Lint, coverage, pytest and fuzzing |  |
| ORS-UNUSED | 2026-10-30 |  | bf1943 | Unused content study |  |
| ORS-NAVR6 | 2026-10-30 |  | bf1943 | NavKit round 6: fine-column fix |  |
| ORS-NAVR5 | 2026-10-30 |  | bf1943 | NavKit round 5: three-way comparison |  |
| ORS-N0 | 2026-10-30 |  | bf1943 | Probe N0 in game: bots driven from outside Xenia |  |
| ORS-BC2AI | 2026-10-30 |  | bf1943, OPFOR | BFBC2 AI reference and table converters |  |
| BF43-N4 | 2026-10-30 |  | bf1943 | N4: rsbot core and navhost built offline |  |
| B43TS-REV2 | 2026-10-30 |  | bf1943 | Review round 2 |  |
| B43TS-REV1 | 2026-10-30 |  | bf1943 | Review round 1 |  |
| ORS-NAVR4 | 2026-10-29 |  | bf1943 | NavKit round 4: every tight pair and pocket classified |  |
| ORS-NAVR3 | 2026-10-29 |  | bf1943 | NavKit round 3 and code-review fixes |  |
| OPFOR-RENAME | 2026-10-29 |  | OPFOR | Renamed to Project OPFOR BFBC2 |  |
| BF43-LOS3 | 2026-10-29 |  | bf1943 | rsnav round-3 line of sight and transfers |  |
| BF43-FLIGHT | 2026-10-29 |  | bf1943 | rsnav plane flight follower |  |
| B43TS-CREDITS | 2026-10-29 |  | bf1943 | Third-party credits and --help |  |
| SUITE-0.2 | 2026-10-26 |  | suite | Version 0.2.0: NavKit toward DICE's path data, the parity tools, the APT reader |  |
| STOCKMP-TOOL | 2026-10-26 |  | OPFOR, suite | Stock-MP AI authoring tool |  |
| STATS-SCREENS | 2026-10-26 |  | OPFOR | Weapons & Gadgets / My Stats offline |  |
| ORS-NAVR2 | 2026-10-26 |  | bf1943 | NavKit round 2 |  |
| ORS-NAVR1 | 2026-10-26 |  | bf1943 | NavKit round 1 (exporter 1.3) |  |
| ORS-M1B | 2026-10-26 |  | bf1943 | Milestone 1 follow-up: integrity, call graph, FP/VMX p-code |  |
| ORS-DOCAUDIT | 2026-10-26 |  | bf1943 | Documentation audit 2026-10-26 |  |
| ORS-DBXRULES | 2026-10-26 |  | bf1943 | DbxEdit BF1943 level rules and cull trees |  |
| CTRL-PROMPTS | 2026-10-26 |  | OPFOR | Button prompts follow the input device |  |
| CTRL-AIMCURVE | 2026-10-26 |  | OPFOR | Pad look response with console curve |  |
| BF43-VEH | 2026-10-26 |  | bf1943 | rsnav vehicles: worlds, transfers, trips, driver |  |
| ONS-MENU | 2026-10-25 |  | OPFOR | Onslaught in Offline Matches and the browser |  |
| CTRL-MENUS | 2026-10-25 |  | OPFOR | Menus on the pad as a virtual mouse |  |
| BF43-N3 | 2026-10-25 |  | bf1943 | N3: following, costs, queue, hardening |  |
| B43TS-RSNV12 | 2026-10-25 |  | bf1943 | RSNV exporter 1.1-1.2 |  |
| VIET-OFFLINE | 2026-10-24 |  | OPFOR | Vietnam mode and weapons offline |  |
| SCOREBOARD-NAME | 2026-10-24 |  | OPFOR | Profile name on the scoreboard |  |
| ORS-GMAT | 2026-10-24 |  | bf1943 | Ground materials decoded |  |
| ORS-DESIGN | 2026-10-24 |  | bf1943 | Bot module and navigation runtime designs |  |
| ORS-AUDIT1 | 2026-10-24 |  | bf1943 | Navigation audit of all four maps |  |
| NAVKIT-MCOM | 2026-10-24 |  | OPFOR, suite | M-COM targets on an area (objective floor rule) |  |
| CTRL-XINPUT | 2026-10-24 |  | OPFOR | XInput pads read directly |  |
| BF43-N2 | 2026-10-24 |  | bf1943 | N2: rsnav core in C99 |  |
| B43TS-N1 | 2026-10-24 |  | bf1943 | N1: RSNV export and audit tooling |  |
| ORS-MOVE | 2026-10-23 |  | bf1943 | Research tools moved to the tool suite |  |
| ORS-M3 | 2026-10-23 |  | bf1943 | Milestone 3: navigation for every conquest map |  |
| ORS-BOTS1 | 2026-10-23 |  | bf1943 | Bots research and first connectionless bots |  |
| BF43-PLAN | 2026-10-23 |  | bf1943 | Native BF1943 PC client plan and front-end rulings |  |
| BF43-NAVROUTE | 2026-10-23 |  | bf1943 | Navigation route: own runtime over NavKit graphs |  |
| B43TS-NAVKIT | 2026-10-23 |  | bf1943 | NavKit for BF1943 and tools tailored |  |
| B43TS-BOTX | 2026-10-23 |  | bf1943 | Bots experiment and spawn map |  |
| ORS-XENIA | 2026-10-22 |  | bf1943 | Offline local multiplayer in Xenia |  |
| ORS-SP01 | 2026-10-22 |  | bf1943, OPFOR | BFBC2 SP_01 builder benchmark |  |
| ORS-M2 | 2026-10-22 |  | bf1943 | Milestone 2: no navigation or bots survive |  |
| ORS-M1 | 2026-10-22 |  | bf1943 | Milestone 1: every function decompiles |  |
| ORS-CORR | 2026-10-22 |  | bf1943 | PC feasibility: BFBC2 correspondence chain |  |
| B43TS-XKIT | 2026-10-22 |  | bf1943 | bf1943-xenia-kit offline setup |  |
| B43TS-SETUP | 2026-10-22 |  | bf1943 | Suite set up from OPFOR's tools |  |
| B43TS-APT | 2026-10-22 |  | bf1943 | APT menu tools and FbRB reader/writer |  |
| STOCKMP-PLAN | 2026-10-21 |  | OPFOR | Stock MP bots plan written |  |
| ONS-MERGESTARTUP | 2026-10-21 |  | OPFOR | merge_startup keeps the current startup bundle |  |
| ONS-BOTS | 2026-10-21 |  | OPFOR | Onslaught import yields working bots |  |
| MP-SECTOROFF | 2026-10-21 |  | OPFOR | Sector offsets for Onslaught path data |  |
| MP-COMBAT | 2026-10-21 |  | OPFOR | AI fire on Onslaught maps (real AI template) |  |
| NAVKIT-STEP1 | 2026-10-20 |  | OPFOR, suite | NavKit 13-level regression accepted |  |
| NAVKIT-SP004B | 2026-10-20 |  | OPFOR | sp_004_b squad movement and unload crash |  |
| AI-FORCEAI | 2026-10-20 |  | OPFOR | [dev] force_ai and AI diagnostics |  |
| OPFOR-PROFILE | 2026-10-19 |  | OPFOR | Player Profile, Redeem Code, progression unlocks, local stats |  |
| TESTRUN | 2026-10-16 |  | OPFOR | testrun.bat level test |  |
| SUITE-M1-M4 | 2026-10-16 |  | suite, OPFOR | The suite: the tools merged into one repository; core M1-M4 |  |
| ORS-PILOT | 2026-10-16 |  | bf1943 | Wake tutorial asset and XEX pilots |  |
| ORS-M0 | 2026-10-16 |  | bf1943 | Preserve and identify the XBLA package |  |
| ONS-NELSON | 2026-10-15 |  | OPFOR | Nelson Bay console Onslaught on PC |  |
| ONS-IMPORT | 2026-10-15 |  | OPFOR | Napisal's Onslaught levels imported |  |
| NAVQUERY | 2026-10-15 |  | OPFOR | navquery runtime path-query harness |  |
| NAVKIT-13 | 2026-10-15 |  | OPFOR, suite | NavKit on all 13 campaign levels |  |
| DBXEDIT | 2026-10-15 |  | OPFOR, suite | DbxEdit binary DBX editor |  |
| OPFOR-XBOXDISC | 2026-10-14 |  | OPFOR | Xbox 360 disc analysis |  |
| OPFOR-USERDATA | 2026-10-14 |  | OPFOR | User data separated from the base game |  |
| OPFOR-PHASE0 | 2026-10-14 |  | OPFOR | Phase 0 audit: AI, navigation, input |  |
| OPFOR-NETGUARD | 2026-10-14 |  | OPFOR | Network guard |  |
| OPFOR-NAVGEN | 2026-10-14 |  | OPFOR | Kynapse generator research (navgen) |  |
| OPFOR-NAPISAL | 2026-10-14 |  | OPFOR | Napisal modpack audit and reuse decision |  |
| OPFOR-MPHOST | 2026-10-14 |  | OPFOR | Offline multiplayer host in one process (hostMultiplayerLocal) |  |
| OPFOR-LICDEC | 2026-10-14 |  | OPFOR | Licence decisions recorded |  |
| OPFOR-CORE | 2026-10-14 |  | OPFOR | Core DLL, launcher and real main menu without Project Rome |  |
| NAVKIT-START | 2026-10-14 |  | OPFOR, suite | NavKit: path-data format decoded and first generator build |  |

## Dropped or merged (61)

| Task | Repositories | What | Why |
|---|---|---|---|
| XM12 | xenolith, suite, bfo | NavKit's generator, the stockmp layer writer and the bot gate move into xenolith, so bfo needs only xenolith | dropped: user ruling 2026-11-28: pinned suite tool instead (NavKit and the bot layer stay in the suite; bfo calls a pinned bfbc2.exe, see SETUP-SUITE-CLI) |
| XM5-XM8 | suite, xenolith, bfo | Ledger / atomic writes / stages, the Onslaught port, the WW2 port, the BFBC1 upgraders into xenolith | merged into XM5, XM6, XM7, XM8 (Split into XM5, XM6, XM7 (with XM7-W1..W10) and XM8) |
| XBM1-XBM7 | bfo | BF1943's and BFBC1's original Xbox menus in the PC engine | merged into XBM1, XBM2, XBM3, XBM4, XBM5, XBM6, XBM7 (Split into XBM1-XBM9, LOC1 and the sub-rounds of _rounds/xbm1/track.json (TK1, 2026-11-28)) |
| OPFOR-PYTHON | OPFOR, suite | OPFOR's Python pipeline as the implementation | dropped: Replaced by the suite's Rust in OR0-OR15; Python twins retired |
| MMAP0-MMAP2 | bfo | BFBC1's 3D minimap through the HUD minimap's mode 1 | merged into MMAP0, MMAP1, MMAP2 (Split into MMAP0, MMAP1, MMAP2) |
| LV0-LV4 | bfo | Removing Live and the EA sign-in gates | merged into LV1, LV2, LV3, LV4 (Split into LV1-LV4 (LV0 answered by XBM-T0 and folded into LV1)) |
| LS0-LS7 | bfo | The native list screens, fed by the host | merged into LS2, LS3, LS4, LS5, LS6, LS7 (Split into LS2-LS7 (LS0 answered by XBM-T0, LS1 is XBM4)) |
| GRK0-GRK4 | bfo | The Gunrack on the engine's UI 3D scene path | merged into GRK1, GRK2, GRK3, GRK4 (Split into GRK1-GRK4 (GRK0 folded into HK4 as its first step)) |
| CL-BF1943 | all | Move BF1943's extracted data to _data/extracted/bf1943; delete the operation-rising-sun folder | merged into DA0-apply (the move is one of DA0-apply's steps) |
| BFBC-K | all, bfo | Reconcile BFBC1 spec contradictions | merged into KB2-KB4 (the BFBC1 spec contradictions belong to the knowledge base rounds; K7 (which map is Oasis) was settled by KB1-bfo: Oasis exists in both BFBC1 and BFBC2, as separate versions) |
| BFBC-M4 | all, bfo | Rehosted engine milestone 4: entity factory extension | merged into EP1-EP4, AIRRAID (the entity factory extension: the carrier classes to EP1-EP4, the air-raid classes to AIRRAID) |
| BFBC-G | all, bfo | BF1943 port gaps G1-G22 | merged into AIRRAID, DX9-PORT, INGAME, PAC-AWARDS, VEH-AI, WW2-DEFERRED, WW2-NAV (split into the cards that own each open gap: G1 WW2-NAV; G2 VEH-AI; G3 AIRRAID; G15 PAC-AWARDS; G22 DX9-PORT; G23 WW2-DEFERRED; G12, G19, G20, G21 (built, not yet seen in game) INGAME. The other gaps of G1-G22 are done (PACIFIC_GAP_ANALYSIS, "Done since 2026-11-09"); G18, the tutorial, is excluded) |
| NKS-deep-rest | suite | What NKS-deep B, D and E left | merged into NKM0-NKMn (the same open rules, answered by reading the map builder instead of fitting) |
| NKG-rest | suite | What NKG2 and NKG3 left | merged into NKM0-NKMn, INGAME (the static items to NKM0-NKMn, the sample runs to INGAME) |
| WIKI | suite | The wiki-style docs restructure of the suite's docs | dropped: the knowledge base (battlefield-opfor's docs/) is the wiki |
| TOOL-VIEWERS | OPFOR, suite | Separate path-data viewer and spawn map tools | dropped: Became Navigation Studio / Map Inspector, retired 11-20 into the map editor |
| SPEC-L3-4 | suite | Spec layers 3-4: engine subsystems and the suite's transformations | dropped: the layers exist (SP2); "each porting round adds its spec rules" is a standing rule in RELEASING.md |
| WW2-TUTORIAL | OPFOR | BF1943 tutorial | dropped: Left out completely by the user's ruling |
| WW2-TRANSLATE | OPFOR, bfo | Translating the WW2 hand-held weapons and soldiers on Dx10 / 11 | merged into SC1 (the same weapons and translator; the live target is battlefield-opfor (and K26: Dx9 / Dx10 / Dx11, the donors the default)) |
| WW2-FLAMERDUP | OPFOR | Type 100 flamethrower as an M2 duplicate | dropped: Dropped: type100.py builds it with its own tanks |
| WW2-TYPE92 | OPFOR | Type 92 HMG | dropped: Shelved by the user's ruling 10 |
| PROBES-REMOVE | OPFOR | Remove research probes | dropped: the user chose to drop it (the probes stay where MV0-13 leaves them) |
| ORS-UNUSEDQ | bf1943 | Unused-content runtime questions | dropped: Whether the tutorial air raid shows the Kord, bunker destructibility, BFBC2 textures in shader databases; tutorial excluded from Pacific War (2026-11-15) and superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-NAVSLOPES | bf1943 | Three steep slopes for an in-game check | dropped: NavKit audit left 3 steep slopes to confirm in game; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-N4G | bf1943 | N4 in-game run of navhost | dropped: First in-game run on Wake Island: bots leave spawns, reach flags, 20-minute match without a crash; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-N0B | bf1943 | Rest of probe N0 | dropped: Ladders, wading speed, fall damage, carrier landing craft, how a running soldier turns; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| STATS-AWARDS | OPFOR | Awards and Dog Tags offline | merged into LS5 (awards to MV0-11, dog tags to LS0-LS7 (LS7)) |
| ORS-VMXOPAQUE | bf1943 | Remaining opaque vector ops | dropped: vpkd3d128 and some vupkd3d128 types left opaque; their D3D formats needed for exact recompilation; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| CTRL-FOCUSRING | OPFOR | Pad focus ring over live menu items | dropped: Menus differ too much; replaced by the virtual mouse |
| ORS-RE | bf1943 | RE investigations R1-R16 | dropped: Open questions for in-guest bots: code space, data loading, ray casts, sprint enum, dispersion, pose, ladders, turrets, timebase, destructible state; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-N8 | bf1943 | N8: rsnav in the PC client | dropped: Link rsnav into the native server tick with a deterministic replay test; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-N7 | bf1943 | N7: vehicles and planes in game | dropped: Jeeps and tanks flag to flag on Guadalcanal, planes take off and patrol on Coral Sea (simulation only so far); superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-N6 | bf1943 | N6: destruction edges | dropped: NavKit blocker attribution to conditional edges and the game's destruction signal; the lesson (not exported) is recorded in bfo docs/architecture/retired-and-planned.md; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-N5 | bf1943 | N5: landing-craft transfers in game | dropped: Carrier bots reach a beach flag by landing craft in at least 80% of attempts (runtime side built offline); superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-N2B | bf1943 | N2: BFBC2 SP_005 benchmark | dropped: rsnav benchmark on a BFBC2 level never recorded; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-BOT8 | bf1943 | Bot phase 8: difficulty and polish | dropped: Difficulty profiles in the offline browser, level-of-detail scheduler, squad follow, tick budget; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-BOT7 | bf1943 | Bot phase 7: planes | dropped: Flight control, orbit and strafe, take-off and landing in game; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-BOT6 | bf1943 | Bot phase 6: stationary guns | dropped: AA and MG seats with closed-loop turret aim; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-BOT5 | bf1943 | Bot phase 5: ground vehicles and landing craft | dropped: Seat entry, jeep and tank driving, carrier lanes, bail rules; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-BOT4 | bf1943 | Bot phase 4: sprint, pose, grenades, AT | dropped: Button pulses, kit weapon tables, grenade and bazooka logic; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-BOT3 | bf1943 | Bot phase 3: combat | dropped: Perception rays, target memory, aim with human error, bursts, reload, friendly-fire check; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-BOT0 | bf1943 | Bot phase 0: in-guest module harness | dropped: C core compiled for the guest and called from a hook; replaced in practice by the external navhost; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| NAV-REGEN | OPFOR | Regenerate path data in game | dropped: Ruled out: builder port into the DLL and live Kynapse edits; breach links instead |
| BF43-P6 | bf1943 | Phase 6: converter and packaging | dropped: End-to-end converter, PC install layout, clean-machine no-network test; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P5 | bf1943 | Phase 5 gate: offline Wake match with bots | dropped: Native offline match on Wake Island with bots (combat, vehicle use and in-game values never started); superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P4 | bf1943 | Phase 4: WASAPI audio | dropped: Audio back end and XMA conversion matched against Xenia logs; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P3 | bf1943 | Phase 3: D3D12/Vulkan renderer | dropped: New renderer back end with offline shader and texture conversion; frame comparisons against Xenia captures; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P2 | bf1943 | Phase 2: platform services | dropped: File system, threads, timing, memory, offline XAM/Live, input; native main menu and Wake tutorial; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P1 | bf1943 | Phase 1: recompilation baseline | dropped: Recompile with Xbox back ends stubbed; headless native start matching a Xenia trace; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P0 | bf1943 | Phase 0: seam map | dropped: Classify every function as game, Xbox platform or boundary; choose the render seam; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| NAV-OBSTACLE | OPFOR, suite | Obstacle-order route rule | dropped: Not adopted: fired on campaign levels and its nodes were pruned |
| QUICKSTART | suite | A beginner QUICKSTART covering every tool | merged into Release (a beginner guide for bfbc2.exe and the editor is one of the release's deliverables) |
| ORS-M5 | bf1943 | Solo bots validation and packaging | dropped: One bot end to end, then many bots on all maps; importer for user-owned assets; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-M4 | bf1943 | PC execution feasibility | dropped: Static recompilation vs selective reconstruction, memory model, kernel/XAM, graphics/audio support, native startup; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| TOOL-PROBEKIT | OPFOR, suite | Probe toolkit spin-off | dropped: superseded |
| TOOL-PORTER | OPFOR, suite | Level porter (tooling backlog 6) | dropped: superseded by xenolith's ports and the editor's export |
| TOOL-BUNDLEMGR | OPFOR, suite | Bundle manager (tooling backlog 8) | dropped: superseded by MM1 and battlefield-opfor's modules |
| MENU-DROPDOWN | OPFOR | Close menu gaps left by removed items | merged into MV0-9 |
| SERVER-INI | OPFOR | Server settings file | merged into AUT0-AUT7 (the same presets, one owner: AUT0-AUT7's AUT7 (text and server presets)) |
| OPFOR-INSTALLER | OPFOR, bfo | Installer | dropped: OPFOR's planned installer; superseded by bfo's Setup.exe (2026-11-26) and, for the suite, IN1; OPFOR itself retires (XM11). |
| NET-WIRESHARK | OPFOR | No-traffic check during a real match | merged into LIVE-RUNS (one traffic check, on battlefield-opfor's live runs) |
