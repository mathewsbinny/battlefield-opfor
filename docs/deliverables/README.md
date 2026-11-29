# Deliverables: what exists and works today

**Status:** written; checked 2026-11-28 (KB1).

What exists on 2026-11-28, and how each is proven. "Proven" means the evidence named; in-game proof is mostly pending
because in-game tests have been paused since 2026-11-20.

## battlefield-opfor (this repository, main 38085e2)
| Deliverable | What | Proof | Gaps |
|---|---|---|---|
| `OPFOR.exe` (opfor-launcher) | the 4-blade hub launcher | runs; `cargo test` | the hub drives no in-engine hub (XBM0 K4); BF1943 logo and three key arts missing |
| `Setup.exe` (opfor-setup) | stages BFBC2 read-only (Rome's DLLs skipped since bfo-fix3); ports BFBC1 (Oasis, MpAll, SpAll, Full) and BF1943; deploys the host (bfo-fix) | the live runs of 2026-11-27 | copies OPFOR's WW2 and Onslaught content instead of building it (MV0 #7) |
| `OPFOREngine.exe` (opfor-host) | the 32-bit host mapping the user's BFBC2Game.exe; the network guard by resolved address, per-era user data, the start-queue hook (bfo-fix3) | BFBC1's 8 MP maps and 7 SP missions boot into gameplay; BF1943 boots to its native menu (live runs of 2026-11-27); the host's 471 patch sites checked against DC0 (HK0, static) | the rest of MV0's list (licence logic deferred); BFBC1's InMenu hang (bfo-fix4 **issued**); the crash investigation **on hold** |
| `dinput8.dll` (opfor-dll) | the proxy with the import VFS | **retired** (HK1a, 2026-11-28) | no longer built or deployed; Setup removes a stale copy (MV0 #14) |
| `opfor-cli.exe` | staging, porting, UI / input parity, cache, hub, stock-MP AI authoring, console aimer extraction | unit tests | |
| `opfor-vfs`, `opfor-apt` | the per-era router; the APT BIGF reader / writer on DICE's layout | unit tests; DICE's BIGF layout (bfo-fix) | router leaks partly fixed (CA0 #6) |
| Docs | this knowledge base (KB0, DOC1, HK0's host-patching trail, KB1); `CREDITS.md`, `LICENSE` (MIT) | `python tools/docs_check.py --hygiene docs`: links, anchors and hygiene (KB1) | the engine stubs in [../engine/README.md](../engine/README.md) |
| CI | none on main | - | XM1 (**issued**) adds a GitHub Actions workflow: lock, fmt, clippy, tests, the `--locked` 64-bit and i686 builds |

## The suite (bfbc2-tool-suite 0.37.0)
| Deliverable | Proof |
|---|---|
| `bfbc2.exe`: every command's arguments in Rust; FbrbTool, DbxEdit and the GUIs folded in; no C# left | recorded answers replayed identical (O1-O5, RT1-RT3, GR4, EX1) |
| `bfbc2-editor.exe`: edit and export existing maps to any era and mode; gameplay tools; terrain sculpt and paint; Create Level from a height map or the generator; a game-accurate D3D11 view | BENCHMARKS sections E2-E7, R5-R5e, TG1-TG4; export rules (108) in `bc2_levelwrite::rules`; in-game proof pending |
| NavKit: path data built fully in Rust | NK1-NK6 identical to the old Python on recorded calls; parity measured over DICE's 35 files (NKS-deep) |
| The Asset Viewer and the level inspector (`bfbc2 assetview`, `aptview`, `levelcheck`; suite branches av-core, av-p17, av-p18) | unit tests; DICE's own meshes and textures pass P1 / P2 (AV-CORE); not merged (2026-11-28) |
| `bfbc2 mods` (the mod manager), `bc2_install` (install / revert, one install ledger since OR15), `bfbc2 doctor` / `settings` / `project share` | MM1, OR1, OR6, OR15; proven on scratch copies, not a real install |
| OPFOR's pipeline in Rust: the WW2 install and level build, the shader glue, material grid and pictures, menus, Onslaught stages 2-13, the rebuild step graph | the WW2 rebuild oracle (7,945 of 7,945 identical) and the install oracle (21,149 of 21,149), qa 8 / 8, last proven by OR15 (2026-11-27); Onslaught stages byte-identical on all four levels (OR9-OR12; OR13 adds stage 14) |
| The specification: 1,675 rules, 1,007 verified (main); the patch-site table (471 records) on the `hk0` branch | `spec/trace.py --check` in CI; `spec/probes/patch_sites.py` on the branch |
| The private decompiled database (DC0) | its build scripts and lookup tool in `tools/decomp/`; the database in `<private>` |

## xenolith
`xenolith.exe` (GUI and CLI) and its crates: STFS / XISO / XEX2, XMA2 (LGPL), Xenos shaders and textures, Havok
4.6.1 to 5.5.0, Granny, the Frostbite formats and the BFBC1 upgraders; the XMA crate behind the `xma` feature.
Proof: synthetic-data tests; no CI yet (XM2 **issued**). Its DBX / FbRB rewrites carry known bugs (XM0; see
[../architecture/xenolith.md](../architecture/xenolith.md)) and are to be replaced by the suite's versions (XM3).

## project-opfor-bfbc2 (being retired)
The C++ module with the offline client (tested in game before the pause: offline MP, menus, profile, unlocks, promo
codes, Vietnam, the Pacific War maps), its controller tools, the WW2 and Onslaught pipelines (now in the suite's Rust).
Its documents moved here in KB0 and were deleted there in DOC1 ([../research/opfor/MIGRATION.md](../research/opfor/MIGRATION.md));
`DEVELOPMENT_NOTES.md` stays until OR13 merges.

## Sources
- Round results of 2026-11-28, by round name: VR3 (the first live run of the toolchain), AV-CORE, AV-P17, AV-P18.
`README.md` and `git log` (this repository); `<suite>/ROADMAP.md`, `<suite>/CHANGELOG.md`, `<suite>/rust/BENCHMARKS.md`;
`<xenolith>/README.md`; [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md); [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md); [OPFOR_README.md](../research/opfor/OPFOR_README.md).
