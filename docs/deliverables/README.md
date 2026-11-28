# Deliverables: what exists and works today

What exists on 2026-11-27, and how each is proven. "Proven" means the evidence named; in-game proof is mostly pending
because in-game tests have been paused since 2026-11-20.

## battlefield-opfor (this repository, main a44eb3c)
| Deliverable | What | Proof | Gaps |
|---|---|---|---|
| `OPFOR.exe` (opfor-launcher) | the 4-blade hub launcher | runs; `cargo test` | the hub drives no in-engine hub (XBM0 K4); BF1943 logo and three key arts missing |
| `Setup.exe` (opfor-setup) | stages BFBC2 read-only; ports BFBC1 (Oasis, MpAll, SpAll, Full) and BF1943; deploys the host (bfo-fix) | the live runs of 2026-11-27 | copies OPFOR's WW2 and Onslaught content instead of building it (MV0 #7) |
| `OPFOREngine.exe` (opfor-host) | the 32-bit host mapping the user's BFBC2Game.exe | BFBC1's 8 MP maps and 7 SP missions boot into gameplay; BF1943 boots to its native menu (live runs) | the gaps in MV0's list; the crash investigation **on hold** |
| `dinput8.dll` (opfor-dll) | the proxy with the import VFS | **retired** (HK1a, 2026-11-28) | no longer built or deployed; Setup removes a stale copy (MV0 #14) |
| `opfor-cli.exe` | staging, porting, UI / input parity, cache, hub, stock-MP AI authoring, console aimer extraction | unit tests | |
| `opfor-vfs`, `opfor-apt` | the per-era router; the APT BIGF reader / writer on DICE's layout | unit tests; DICE's BIGF layout (bfo-fix) | router leaks partly fixed (CA0 #6) |
| Docs | this knowledge base; the three feature references | KB0's hygiene checks | stubs listed in [../engine/README.md](../engine/README.md) |

## The suite (bfbc2-tool-suite 0.36.0)
| Deliverable | Proof |
|---|---|
| `bfbc2.exe`: every command's arguments in Rust; FbrbTool, DbxEdit and the GUIs folded in; no C# left | recorded answers replayed identical (O1-O5, RT1-RT3, GR4, EX1) |
| `bfbc2-editor.exe`: edit and export existing maps to any era and mode; gameplay tools; terrain sculpt and paint; Create Level from a height map or the generator; a game-accurate D3D11 view | BENCHMARKS sections E2-E7, R5-R5e, TG1-TG4; export rules (108) in `bc2_levelwrite::rules`; in-game proof pending |
| NavKit: path data built fully in Rust | NK1-NK6 identical to the old Python on recorded calls; parity measured over DICE's 35 files (NKS-deep) |
| `bfbc2 mods` (the mod manager), `bc2_install` (install / revert, the ledger) | MM1, OR1, OR6; proven on scratch copies, not a real install |
| OPFOR's pipeline in Rust: the WW2 install and level build, the shader glue, material grid and pictures, menus, Onslaught stages 2-13, the rebuild step graph | the WW2 rebuild oracle (7,945 of 7,945 identical, OR14) and the install oracle (21,149 of 21,149); Onslaught stages byte-identical on all four levels (OR9-OR12) |
| The specification: 1,673 rules, 1,005 verified | `spec/trace.py --check` in CI |
| The private decompiled database (DC0) | its build scripts and lookup tool in `tools/decomp/` |

## xenolith
`xenolith.exe` (GUI and CLI) and its crates: STFS / XISO / XEX2, XMA2 (LGPL), Xenos shaders and textures, Havok
4.6.1 to 5.5.0, Granny, the Frostbite formats and the BFBC1 upgraders. Proof: synthetic-data tests; its DBX / FbRB
rewrites drifted from the suite's and are to be replaced by the suite's versions (three-repo plan).

## project-opfor-bfbc2 (being retired)
The C++ module with the offline client (tested in game before the pause: offline MP, menus, profile, unlocks, promo
codes, Vietnam, the Pacific War maps), its controller tools, the WW2 and Onslaught pipelines (now in the suite's Rust).
Its documents moved here in KB0 ([../research/opfor/MIGRATION.md](../research/opfor/MIGRATION.md)).

## Sources
`README.md` and `git log` (this repository); `<suite>/ROADMAP.md`, `<suite>/CHANGELOG.md`, `<suite>/rust/BENCHMARKS.md`;
`<xenolith>/README.md`; [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md); [../architecture/opfor-readme.md](../architecture/opfor-readme.md).
