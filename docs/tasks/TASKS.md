# Tasks

Every task, by status: **issued** (in progress), **queued**, **on hold** and **completed**. Updated 2026-11-27 (KB0).

- The suite's `<suite>/ROADMAP.md` stays the master list for suite rounds; its queued and done rows are mirrored here,
  shortened (the row there has the full text and evidence links). Its "Last updated" line says 2026-11-22 while its
  rows go to 2026-11-27, so the rows are taken as current.
- battlefield-opfor's rounds, the research rounds and the KB rounds are listed only here.
- Owner = the round (its branch / worktree under `<rounds>/<round>/`). "to confirm" marks a row the sources do not
  settle.

## Issued (in progress)
| Round | Owner / where | What | Since | Links |
|---|---|---|---|---|
| OR13 | suite, `<rounds>/or13` | OPFOR in Rust, the leftovers: the rest of the Onslaught console port (stage 14 `console_icons`, `console_shader_audit`, the community-mod level fixes, `console_port.py`'s driver, `console_common`'s leftovers), proven byte for byte against the Python's work files; its branch also carries an ONS4-S7 fix (the shader merger leaving out a base's programs no entry group owns) | 2026-11-27 | ROADMAP OR13, ONS4-S7; [../eras/onslaught.md](../eras/onslaught.md) |
| OR15 | suite, `<rounds>/or15` | one install ledger in Rust instead of three; the WW2 install's stage operations on `bc2_install::stages`; the install plan's porting as a rebuild step; step times re-derived; `bfbc2 doctor` touched | 2026-11-27 | ROADMAP OR15 |
| OR16 | suite, `<rounds>/or16` | (**to confirm** as issued: a work-in-progress commit exists) the remaining Python orchestration; so far NavKit's DICE-parity row in Rust (15 of 15 regression rows identical) | 2026-11-27 | three-repo plan step 1 |
| bfo-fix3 | battlefield-opfor, `<rounds>/bfo-fix3` | the battlefield-opfor fix round 3: uncommitted changes to the PE loader, the host's import overrides and a new ini module (scope **to confirm**; likely MV0 rank 1, the network guard by resolved address) | 2026-11-27 | [../research/2026-11-27-mv0.md](../research/2026-11-27-mv0.md) |
| SC1 | battlefield-opfor / xenolith, `<rounds>/bfo-shaders` | shader coverage round 1, from CA0's ranking (scope **to confirm**: the worktree has only a provenance stage) | 2026-11-27 | [../research/2026-11-27-ca0.md](../research/2026-11-27-ca0.md) |
| KB0 | battlefield-opfor, `<rounds>/kb0` | this knowledge base: skeleton, index, tasks, goals, decisions, architecture, eras, issues, the main engine articles, and the move of project-opfor-bfbc2's documentation | 2026-11-27 | [../README.md](../README.md) |

## Queued

### battlefield-opfor and research (not on the suite's ROADMAP, or only as a family row)
| Task | Owner | What | Links |
|---|---|---|---|
| XM (xenolith migration) | suite + xenolith | the shared format crates, then the WW2 / Onslaught / BFBC1 port pipelines into xenolith; after all OR rounds | [../architecture/README.md](../architecture/README.md) |
| bfo safety and isolation | battlefield-opfor | MV0's ranked move list (15 items; ranks 2, 3 and the ruling breaches wait for the user's word) | [../plans/bfo-phase.md](../plans/bfo-phase.md) |
| BFBC1 against DICE's PC data | battlefield-opfor | prove the BFBC1 conversion against DICE's own PC versions of shared assets | three-repo plan step 3 |
| Triage the 272 BFBC1 guards | battlefield-opfor | which guards fix a real Frostbite 1.0 to 1.5 boundary and which hide a conversion fault | three-repo plan step 3 |
| GR0-GR4 (Gunrack; name to confirm) | battlefield-opfor | the Gunrack on the engine's UI 3D scene path | [../engine/ui-3d-scenes.md](../engine/ui-3d-scenes.md) |
| MM0-MM2 (3D minimap; name to confirm) | battlefield-opfor | BFBC1's 3D minimap through the HUD minimap's mode 1 | [../engine/ui-3d-scenes.md](../engine/ui-3d-scenes.md) |
| LS0-LS7 | battlefield-opfor | the native list screens | [../research/2026-11-27-xb3d0.md](../research/2026-11-27-xb3d0.md) |
| LV0-LV4 | battlefield-opfor | removing Live and the EA sign-in gates | [../research/2026-11-27-xb3d0.md](../research/2026-11-27-xb3d0.md) |
| LICENSE file | battlefield-opfor | the repository has no LICENSE (MV0 #6); CREDITS added in KB0 | [../goals/releases.md](../goals/releases.md) |
| Spec chapter for UI 3D scenes | suite | a rule family for XB3D0's scene findings | [../engine/ui-3d-scenes.md](../engine/ui-3d-scenes.md) |
| KB1 and later | battlefield-opfor | the KB stubs and the remaining topic articles | [../README.md](../README.md) |

### The suite's ROADMAP queue (51 rows, in its priority order)
The ROADMAP's "In progress" table is empty, so OR13 and OR15 still appear here although they are issued (above).
Two "OPFOR in Rust" family rows are duplicates in the ROADMAP itself.
| Round | What (from the ROADMAP row, shortened) |
|---|---|
| MM1-rest | the rest of round MM1 (`rust/BENCHMARKS.md` "MM1", "Left"): the editor's Help > Diagnostics entry beside IN1's doctor; one map editor export disabled while the others stay (the shared patch is one owner, `mapedit`: rebuilt by `bc2_install::mapedit` from each ... |
| IN1 | before the public release (the user, 2026-11-20; audit AU1 R42-R49): the level installer in the suite (no Python, no OPFOR needed; the install itself is `bc2_install::mapedit` since OR6, AU1-G-N8), a game-folder setting, portable and anonymised project ... |
| VW2-rest | the rest of round VW2 (left 2026-11-21, reasons in `rust/BENCHMARKS.md` "VW2"): **VW2c** the lamp tool (point-light effect emitters with `ActAsPointLight` from SP_01's donors, placed by the user in the Objects workspace: needs placing a blueprint of another ... |
| VW2e | with VW2c's lamp tool, after research round WX1 (the user, 2026-11-21): **night conversion** - a "Light fixtures" view that highlights every object that is a light source in daytime mode (lamps, street lights, lanterns, searchlights, lit windows and signs ... |
| VW3 | with VW2-rest, after E5 (the user, 2026-11-21): a weather editor - a state's own values edited, not only picked: the sun (direction, colour, intensity), fog (start / end, colour), ambient and sky tint, exposure and the other fields WX0 inventoried ... |
| GUIs | GR2 Navigation Studio (done) (done), GR3 mesh viewer (done) (done), GR4 DbxEditGUI (done) (done) (LevelDiff (done): EX1, done): each folded into the editor, then retired (`EDITOR_ARCHITECTURE.md` section 9) |
| OPFOR in Rust | 5 stages (WW2 install (done): OR1, done; level build (done): OR2, done; shader glue; material grid and pictures (done): OR4, done (`rust/BENCHMARKS.md` "OR4", "What is left": `effectport`'s ports (done) (OR8, done, with the sound porter), the preview tools ... |
| OR13 | OPFOR in Rust, the leftovers (the user, 2026-11-27): the rest of the Onslaught console port, proven like OR9 against the Python's work files byte for byte (the plan: `rust/BENCHMARKS.md` "OR9", "The plan"; OR10, OR11 and OR12 done): stage 14 (`console_icons` ... |
| ONS4-S7 | after OR13 (found by OR10, 2026-11-27): ONS_MP_004's stage 7 Dx9 shader merge fails its read-back check ("32 programs in no entry group") under both the Python and the Rust - not independent there, since shaderdb.py merge has used the suite's Rust ... |
| OR15 | OPFOR in Rust, the leftovers (the user, 2026-11-27): one install ledger instead of three (audit AU5-ARC-3: OPFOR's `ledger.py`, `bfbc2core/gameledger.py`, `bc2_gamefs::ledger`), the WW2 install's own copy of the stage operations onto `bc2_install::stages` ... |
| OPFOR in Rust | 5 stages (WW2 install (done): OR1, done; level build (done): OR2, done; shader glue; material grid and pictures (done): OR4, done (`rust/BENCHMARKS.md` "OR4", "What is left": `effectport`'s ports (done) (OR8, done, with the sound porter), the preview tools ... |
| NKG-rest | what rounds NKG2 and NKG3 left (`rust/BENCHMARKS.md` "NKG2", "NKG3"): DICE's detailed sector choice (now sampleable at 0.2 m offline, NKS-deep C) and the coarse build that must match before `DICE_DETAILED` goes on, the rectangle on DICE's own levels (needs ... |
| AIS-rest2 | what round AIS-rest left (`spec/engine/bot_ai.md` "Reverse engineering still needed"; the static half was done by round SPG2-rest3): the play test when in-game tests resume (the checklist in `bot_ai.md`, "Play-test plan for item 1", steps 1 - 10: probes on ... |
| NKS-deep | the user, 2026-11-22: go deeper on the Kynapse specification to raise NavKit's accuracy, in three parts, each finding measured on all 35 DICE files and kept only if no measure gets worse (or ruled by the user). **A** (done 2026-11-22, see Done: KYG-PAR-1 to ... |
| SPG2-rest7 | what round SPG2-rest6 left (`spec/COVERAGE.md` section 2): the Dx9 undergrowth programs' sway (counted, not read) and the engine's default `UndergrowthWindSpeed` / `UndergrowthMaxHeight` (VEG-UG-10, 11); the particle shaders (the quad from the corner index ... |
| SPG4-rest2 | what round SPG4-rest left (`spec/COVERAGE.md` section 2): the sound graph nodes' evaluation (SGR-NODE-2 has the factories and enumerations, not the update functions); the controller's entry into Jump and InAir's / Falling's exit conditions (SOLD-PHYS-2) ... |
| SPG3-rest2 | what round SPG3-rest left (`spec/COVERAGE.md` section 2): what the renderer does with `SelectedRenderer_None` (an unknown `DxVersion`) and a damaged `GameSettings.bin`; what else writes `Scheme0Sensitivity`; the factories SCR-EVT-3 did not follow to a handler ... |
| PR1c | names and packaging, before the release: the round-code renames (NAM-1, NAM-3: the Rust test files, test data and runner entries grandfathered in `tests/test_repo.py`, keyed by stable id and path since PR1a), module docs by function as they are touched ... |
| NK5-rest2 | if a level grows past the memory budget (`rust/BENCHMARKS.md` "NK5", "What is left" item 3; NK5-rest retired `navbuild.py`): stage a reduced to what the merge reads before stage b, stage b's tracing in chunks of sectors |
| AU6 | after PR1a-c and NK2-NK5 (the user, 2026-11-21): a read-only audit for algorithm and speed improvements across the suite, the editor and OPFOR once the post-Rust rounds and NavKit's build are in Rust - hot paths measured (profiles, timings, peak memory) ... |
| PY1 | after NK5 and the Python Merger's retirement (the user, 2026-11-21): the goal is BFBC2 / DICE fidelity, not Python's. Every port runs in two steps - parity with the Python twin first (bc2-pyrt where needed), then, once the twin is retired, each bc2-pyrt use ... |
| Tests in Rust | a synthetic test corpus generated from the specification, so CI and other people can run the tests without the game copy, and the Python tests ported (for one language, not for speed: the Python entries run hidden behind the cargo entry) |
| A2-rest | what rounds A2 and NK6 left (`rust/BENCHMARKS.md` "A2", "NK6"; NavKit's build in process with the project's spawns and objectives (done), its navigation edits (done), the stage sampled offline (done) (a Python step), OPFOR's install of the staged `path_data` ... |
| A3 | after A2 and NK5, once real path data exists (the user, 2026-11-22): proposals from "valid" to "plays like DICE" - a real generator instead of a transformed donor layer (objectives anchored on the level's own structures: buildings, compounds, hilltops ... |
| Spec layers 3-4 | the engine subsystems; the suite's transformations (grows with each porting round) |
| TG5 | after TG4 and A3: gameplay on generated terrain (objectives on the generator's pads, combat areas from its flat region: TGEN-PLAY-1 - 3) and the WW2 (pacific) biome under WW2 mode (TGEN-BIOME-3); the in-game proof (terrain_edit.md section 5 step 7) once ... |
| E6 | vegetation (E4, E5, E5-rest and E7 done; custom-model import gives new models their own occlusion data) |
| RenderDoc | exact sun, exposure and fog |
| MG0 | after the BFBC2 editor is complete (the user, 2026-11-22): the multi-game plan - the suite and editor extended to Medal of Honor (2010, multiplayer: Frostbite 1.5), Battlefield: Bad Company (Frostbite 1.0, Xbox 360 / PS3), Battlefield 3 and Medal of Honor ... |
| NKM0 - NKMn | after DC0 (the user, 2026-11-27; the clean-room rule is removed): **NKM0** reads Kynapse's map builder in BFBC2Game.exe end to end on DC0's database (sector set-up and margins, seeding, node propagation, the linking stage, area records and the midline cut ... |
| ER0 - ERn | after DC0, beside NKM0 (the user, 2026-11-27): the engine's reading side as a second proof of every conversion - for each format the suite writes (DBX partitions and their instances, meshes, Havok, textures, shaders, terrain, level bundles, manifests), its ... |
| RCX0 - RCXn | later (the user, 2026-11-27): static recompilation of BFBC2Game.exe to x64 on DC0's database - the lifter chosen and proven function by function (a 32-bit DLL replacing originals behind hooks, each compared with the original on the same inputs), then the ... |
| RC0 - RC3 | after ER0 (the user, 2026-11-27): the third-party recompilations as source-side oracles - **RC0** reads BF1943 Reborn's source (GPL-3: facts only, no code into the MIT suite) for how BF1943 reads what we port (Xenos shader constants, weapon values, materials ... |
| GM0-rest | after GM0, beside GM1 (rust/BENCHMARKS.md "GM0", spec engine/gamemodes.md), static first: the readers GM0 did not find - `GameModeData.AddToIngameBundleRefs` / `AddToLoaderBundleRefs` and `LevelDescription.KickIfLicenseMissing` (a reflection-path search, not ... |
| GM2 | battlefield-opfor phase, after GM1; built on GM4's host era table (ruled by the user, 2026-11-27) (spec engine/eras.md): the engine patch set for native eras in battlefield-opfor's host, exactly as ERA-SITE-1 lists it - the 0x8FF330 detour parsing the level's ... |
| GM3 | battlefield-opfor phase, with GM2: each era's complete data set as ERA-SITE-2 / ERA-SITE-3 name it - game-mode partitions with the era's HUD root, loading movies, `<era>_menuConfig` (main menu bundle), `<era>_hudConfig`, `Menu/GameTips/<era>_GameTips`, the ... |
| UI0 - UI7 | the user, 2026-11-27: an APT menu viewer and editor (2D UI only) and the in-engine 4-blade hub. **UI0** static RE: the FSCommand callback 0xFA4930 / pointer 0x1BEAAF8, unknown command ids per screen, the HUD and generic extern getters, UIMenuNameTranslation / ... |
| XBM1 - XBM7 | battlefield-opfor phase (the user, 2026-11-27; research round XBM0, its report `_rounds/xbm0/REPORT.md`, kept outside the repos): BF1943's and BFBC1's original Xbox menus in the BFBC2 PC engine, unmodified (APT 74 on both, no opcode outside the PC's table ... |
| INP0 - INP6 | battlefield-opfor phase (the user, 2026-11-27; research round XBM0, its report `_rounds/xbm0/REPORT.md`, kept outside the repos): controller and keyboard / mouse input for every era - standardised first (BFBC2 Xbox layout and aimer in every era), then each ... |
| HUB0 - HUB5 | battlefield-opfor phase (the user, 2026-11-27; research round XBM0, its report `_rounds/xbm0/REPORT.md`, kept outside the repos): the in-engine 4-blade hub in OPFOR.exe's style (battlefield-opfor `opfor-launcher` `ui_hub()`), leading to every game's own menu ... |
| RD1 | end of the queue (the user, 2026-11-23); after E5-rest, whose paint and sculpt layers it uses: a road / track drawing tool in the map editor for asphalt, dirt, gravel and tyre-track roads. **Drawing:** straight segments (a polyline with optional corner ... |
| CM0 | end of the queue, and awaits the user's go-ahead (the user's idea, 2026-11-23): feasibility of remaking classic Battlefield 1942 maps for the WW2 (Pacific War) roster and Battlefield Vietnam maps for Vietnam in the map editor, with BFBC2 (incl. its Vietnam ... |
| AUT0 | after CM0 (the user, 2026-11-27, from the REDkit comparison): the authoring block's research round - per item below, what the level data and the engine hold (spec rules first, DC0's database and ER0's loader readings), the editor workspace each needs, and the ... |
| AUT1 | after AUT0 (the user, 2026-11-27, from the REDkit comparison): level logic - the connections between a level's objects (events, values and links: M-COM arming and destruction, triggers, capture areas, spawns per Rush stage, stage changes) viewed as a graph ... |
| AUT2 | after AUT0 (the user, 2026-11-27, from the REDkit comparison): the minimap / overview map, map icons and the loading picture for a new or edited level, drawn from the editor's top view in DICE's formats and conventions (sizes, the overview's scale and origin ... |
| AUT3 | after AUT0 (the user, 2026-11-27, from the REDkit comparison): destruction on new and imported models - parts, destruction states, collision per state (the Havok per-part header), debris, effects and soot, as DICE's destructible buildings set them; for CM0's ... |
| AUT4 | after AUT0 (the user, 2026-11-27, from the REDkit comparison): prefabs - reusable object groups (a compound with its M-COM, fences and spawns; a base) saved from a selection, placed on any level, built on the editor's object copying and its bundle grafting |
| AUT5 | after AUT0 (the user, 2026-11-27, from the REDkit comparison): choosing between the games' versions and modifying them, not authoring from scratch - vehicles, weapons, kits and progression, effects, materials, sound and animation picked per level / mode / era ... |
| AUT6 | after AUT0 (the user, 2026-11-27, from the REDkit comparison): factions and kits - per faction and era, which character model (from any of the games' soldiers) goes with which kit class, edited and written to the level / mode data; team looks chosen, not ... |
| AUT7 | after AUT0 (the user, 2026-11-27, from the REDkit comparison): text and server presets - a strings editor over the localization files (weapon, map, mode names in every language: F0's format) and the launcher's presets (map rotation, mode settings such as ... |
| Release | started only after asking the user (the user, 2026-11-22: "check in with me before full release"): the full suite release: standalone, WITHOUT the tests (tests, goldens, replays, BENCHMARKS and spec tooling stay in the repo and CI; the user, 2026-11-21) ... |

## On hold (until the user picks them up)
| Task | Since | Note |
|---|---|---|
| The OPFOREngine.exe crash investigation | 2026-11-27 | until the user asks |
| In-game tests and playthroughs | 2026-11-20 | paused; work continues offline; approved verification runs only (the 2026-11-27 live runs were such runs) |
| The full suite release | 2026-11-22 | the last suite task; ask the user before starting |
| The wiki-style docs restructure of the suite's docs | 2026-11-20 | shelved; this KB is battlefield-opfor's, not that restructure |
| The first in-game test of an exported Aurora level | ROADMAP | waits for in-game tests |
| Pacific War: the air raid, then repair stations, then Air Superiority / Coral Sea | ROADMAP | the air raid on branch `ww2/air-raid` (`<rounds>/airraid`), not merged; repair stations and Coral Sea were done 2026-11-14 (a stale ROADMAP line, **to confirm**) |
| The Dx9 shader port | 2026-11-12 | planned 24-35 days |
| Translating the WW2 weapons and soldiers | 2026-11-13 | CA0 found soldiers translated on Dx10 / 11 in battlefield-opfor's install (**to confirm**) |
| WW2 navmesh planning | 2026-11-15 | don't start |
| A faithful Xbox Onslaught port without the community mod's work | 2026-11-19 | keep the mod install for now |
| Fixing MV0's ruling breaches (licences, Vietnam opt-in) | 2026-11-27 | don't fix until the user asks |
| CM0 classic maps | 2026-11-23 | end of the queue, awaits the user's go-ahead |

## Completed

### Recently (2026-11-27)
| Round | What | Proof / record |
|---|---|---|
| DC0 | the private decompiled database of BFBC2Game.exe | BENCHMARKS "DC0" |
| GM0, GM1, GM4 | game modes and eras, native eras 2 / 3, N eras (static) | spec `gamemodes.md`, `eras.md`, `eras_n.md`; BENCHMARKS |
| OR9, OR10, OR11, OR12 | the Onslaught console port's stages 2-13 in Rust, byte-identical to the retired Python | BENCHMARKS OR9-OR12; versions 0.32.0-0.36.0 |
| OR14 | the picture and menu leftovers in Rust | BENCHMARKS "OR14"; version 0.33.0 |
| XBM0 | research: Xbox menus, input, the hub | [../research/2026-11-27-xbm0.md](../research/2026-11-27-xbm0.md) |
| MC0 | research: the menu command process and authoring | [../research/2026-11-27-mc0.md](../research/2026-11-27-mc0.md) |
| XB3D0 | research: Gunrack, 3D minimap, list screens, Live removal | [../research/2026-11-27-xb3d0.md](../research/2026-11-27-xb3d0.md) |
| CA0 | research: the shader and asset audit | [../research/2026-11-27-ca0.md](../research/2026-11-27-ca0.md) |
| MV0 | research: what must move from project-opfor-bfbc2 | [../research/2026-11-27-mv0.md](../research/2026-11-27-mv0.md) |
| EP0 | research: era parity viability; BF1943's ranks settled at 50 | (no report found; **to confirm**) |
| bfo-fix | battlefield-opfor: the mouse hit-test rebuilt, BF1943's native Xbox menu routed, BF1943 fonts, Setup deploys the host, DICE's BIGF layout, the BF1943 resolution deadlock | merge 56599de |
| bfo-fix2 | battlefield-opfor: boot resolution deferral and window-thread pump, BFBC1's NaN guard, the intro watchdog and console handshake, dispatcher logging, CA0's fixes | merge a44eb3c |
| BF1943 repos retired | the two BF1943 repositories bundled and archived | `<archive>/README.md` |

### The suite's Done rows (171, most recent first within each group)
| Round | Merged | Result (shortened) |
|---|---|---|
| OR10 | 2026-11-27 | OPFOR in Rust, the Onslaught console port's stages 5 - 7 (rust/BENCHMARKS.md "OR10", version 0.36.0; spec XCONS-ONS-5 - 7 new): `console_vehicles` (console-only vehicles ... |
| DC0 | 2026-11-27 | the decompiled database of BFBC2Game.exe (PC build 795745; rust/BENCHMARKS.md "DC0"; `tools/decomp/`, spec/README.md "The decompiled database"): Ghidra 12.1.4 headless ... |
| OR12 | 2026-11-27 | OPFOR in Rust, the Onslaught console port's stages 11 - 13 (rust/BENCHMARKS.md "OR12", version 0.35.0; spec XCONS-ONS-11 - 13 new): `console_cull` (cull-tree places for ... |
| OR11 | 2026-11-27 | OPFOR in Rust, the Onslaught console port's stages 8 - 10 (rust/BENCHMARKS.md "OR11", version 0.34.0; spec XCONS-ONS-8 - 10 new): `console_markv` (Valparaiso's Mark V ... |
| GM4 | 2026-11-27 | N native eras, research, static only (rust/BENCHMARKS.md "GM4"; spec engine/eras_n.md, 13 rules ERA-N-1 - 13; spec/probes/gamemodes.py's nine further ranges and the ... |
| GM1 | 2026-11-27 | native eras 2 / 3, research, static only (rust/BENCHMARKS.md "GM1"; spec engine/eras.md, 21 rules ERA-NAT-* / ERA-SITE-* / ERA-UI-* / ERA-LIC-2, 3 / ERA-RISK-* ... |
| GM0 | 2026-11-27 | authoring new game modes and eras, research, static only (rust/BENCHMARKS.md "GM0"; spec engine/gamemodes.md, 24 rules GMD-* / ERA-*; probe spec/probes/gamemodes.py ... |
| OR14 | 2026-11-27 | OPFOR in Rust, the picture and menu leftovers (rust/BENCHMARKS.md "OR14", version 0.33.0; spec XWW2-PIC-5 / 6, MENU-ED-9 / 10): the Type 95 silhouette ... |
| SPLIT1 | 2026-11-27 | the specification's rule index split before it met the 1,000,000-byte limit (rust/BENCHMARKS.md "SPLIT1"): `spec/rules.json` (977,029 bytes) into one shard per spec file ... |
| OR9 | 2026-11-27 | OPFOR in Rust, the Onslaught console port's stages 2 - 4 (rust/BENCHMARKS.md "OR9", version 0.32.0; spec XCONS-ONS-2 - 4 new): `console_linux_base` (the console gameplay ... |
| SPG2-rest6 | 2026-11-27 | reverse engineering for the specification (rust/BENCHMARKS.md "SPG2-rest6"; done, the rest queued as SPG2-rest7): the undergrowth programs' sway, x and z by sin(((x + y ... |
| OR8 | 2026-11-27 | OPFOR in Rust, the leftovers (rust/BENCHMARKS.md "OR8", version 0.31.0): the WW2 effect porter (`effectport.py`'s walk, emitter index and ports) and the sound porter ... |
| SPG4-rest | 2026-11-27 | what round SPG4 left, static only (rust/BENCHMARKS.md "SPG4-rest"; done, the rest queued as SPG4-rest2): every one of the executable's 1,900 typeinfo records named with ... |
| OR6 | 2026-11-27 | OPFOR in Rust, the export's install side (rust/BENCHMARKS.md "OR6", version 0.29.0): Project OPFOR's `mapedit_install.py` in Rust - `bc2_install::mapedit` (feature ... |
| SPG3-rest | 2026-11-27 | what round SPG3 left, static only (rust/BENCHMARKS.md "SPG3-rest"; the two near-duplicate queued rows merged into this one; done, the rest queued as SPG3-rest2; the WW2 ... |
| SPG2-rest5 | 2026-11-27 | reverse engineering for the specification (rust/BENCHMARKS.md "SPG2-rest5"; done, the rest queued as SPG2-rest6): the undergrowth's render settings traced to their use ... |
| SPG2-rest4 | 2026-11-23 | reverse engineering for the specification (rust/BENCHMARKS.md "SPG2-rest4"; done, the rest queued as SPG2-rest5): the undergrowth entry's loader (the factory 0xA2F440 ... |
| TG4 | 2026-11-27 | vegetation, tiled layers and sculpt on a generated terrain (rust/BENCHMARKS.md "TG4"): DICE's vegetation measured on its 19 multiplayer terrains per biome and kind ... |
| TG2 | 2026-11-23 | the generated terrain's ring and visual side (rust/BENCHMARKS.md "TG2"): the sub-terrain ring (twelve 64-sample blocks stitched as DICE's 12 single rings, TGEN-RING-1 ... |
| PR1b-2-rest3 | 2026-11-23 | the Granny object in Rust; texqa's rayon measured (rust/BENCHMARKS.md "PR1b-2-rest3"): `granny.Granny(b)` is `bc2_native.Granny` - the resource's bytes, tables, `root` / ... |
| TG1 | 2026-11-23 | the terrain generator's core in Rust (rust/BENCHMARKS.md "TG1"): new crate `rust/bc2-terragen` (seeded, deterministic on any thread count: spectral synthesis at the ... |
| TG0 | 2026-11-23 | terrain generator feasibility and spec (rust/BENCHMARKS.md "TG0"): `spec/transforms/terrain_gen.md` (32 rules TGEN-*): what a valid terrain is end to end (eight kinds of ... |
| SPG4 | 2026-11-23 | the specification's census (rust/BENCHMARKS.md "SPG4"): `spec/CENSUS.md` / `census.json` from `spec/probes/census.py` - DICE's 16 file kinds outside the bundles, 37 ... |
| WW2-ORC1 | 2026-11-23 | OPFOR: the WW2 rebuild oracle regenerated cleanly (rust/BENCHMARKS.md "WW2-ORC1"; spec XDEP-STEP-5 / -6 implemented, -7 new): 2,903 relics moved out of `work\ww2` with a ... |
| WW2-ORD1 | 2026-11-23 | OPFOR: the WW2 rebuild settles in one pass from an empty `work\ww2` (spec XDEP-STEP-3 implemented, XDEP-STEP-5 / -6 new): `bf1943_jp_bazooka`, `wake_vo`, `anims`, then ... |
| NET2 | 2026-11-23 | BFBC2's network layer in depth, static only (`spec/engine/network.md`, 9 -> 25 rules): the transport is one process-wide socket factory (in-memory, UDP, the online one) ... |
| SPG3 | 2026-11-23 | the specification's gap pass for four systems (rust/BENCHMARKS.md "SPG3"): `spec/engine/settings.md` (`settings.ini`'s 29 keys, `GameSettings.ini` from its defaults ... |
| PR1b-2-rest2 | 2026-11-23 | merge step 3, typed menu errors, decimate and shapes in Rust (rust/BENCHMARKS.md "PR1b-2-rest2"): `bfbc2.exe culltree` on the one DBX document (`EditDbx` through one ... |
| NKS-deep A | 2026-11-22 | the Kynapse generator's parameters and public documentation (part A of NKS-deep; B and C stay queued): the generator code in `BFBC2Game.exe` read for DICE's ... |
| NKS-deep B | 2026-11-23 | DICE's node placement read from `BFBC2Game.exe`'s map builder (`kymapbuilderrgg.cpp`) and built: propagation from the seeds in NbSectors directions (32 / 128 / 64) ... |
| SPV1-fix | 2026-11-22 | what round SPV1's verification found (rust/BENCHMARKS.md "SPV1-fix"): the bundle packer writes DICE's 20-byte empty gzip member after the header of a zipped bundle whose ... |
| PR1b-1e | 2026-11-22 | the DBX catalogue's cache in Rust (rust/BENCHMARKS.md "PR1b-1e", version 0.22.0): `work\tools_out\dbx_catalogue.bin`, `bc2_convert::dbxcatalogue::cache`, keyed by ... |
| SPG2-rest3 | 2026-11-22 | reverse engineering for the specification, with AIS-rest2's static half (done, the rest queued as SPG2-rest4): the mode entities' classes corrected (BOT-GS-4) and their ... |
| SPV1 | 2026-11-22 | the specification's verification pass: of 473 observed rules, 127 verified by game-tier checks on DICE's files (`rust/bc2-formats/tests/spec_corpus.rs`, one pass over ... |
| OR3b | 2026-11-23 | OPFOR in Rust stage 3b (rust/BENCHMARKS.md "OR3b", version 0.23.0): the level cover index in Rust (`bc2_convert::shaderlevels`, `bc2_native.shadercover_levels`: one ... |
| OR2 | 2026-11-23 | OPFOR in Rust stage 2, the level build (rust/BENCHMARKS.md "OR2", version 0.26.0): `wake_install.build`'s parts other than the shader glue in `bc2_install::levelbuild` ... |
| OR7 | 2026-11-27 | OPFOR in Rust, `rebuild_all` as a step graph (rust/BENCHMARKS.md "OR7", version 0.29.0; spec XDEP-STEP-8 - 10 new, XDEP-STEP-4 implemented, XDEP-STEP-3 closed for the ... |
| OR5 | 2026-11-27 | OPFOR in Rust stage 5 (rust/BENCHMARKS.md "OR5", version 0.27.0): Project OPFOR's menu build, Onslaught import and test run logic in Rust - `bfbc2 aptpatch` (OPFOR's ... |
| OR3c | 2026-11-23 | OPFOR in Rust stage 3c (rust/BENCHMARKS.md "OR3c", version 0.25.0): Project OPFOR's BF1943 shader translation driver in Rust (`bc2_convert::shadertranslate` ... |
| OR3a | 2026-11-22 | OPFOR in Rust stage 3a, the shader Merger (audit ARC-9, AU3 AR-5): `bc2_formats::shaderdb::merge` gains `clone_entry`, `add_part` and donors read for one call (what is ... |
| CI1 | 2026-11-22 | GitHub's `checks` run green but for the audio group (round PR1b-1c's): the runner reproduced locally (a fresh clone on another drive than an 8.3 TEMP, no OPFOR, no ... |
| PR1b-2-rest | 2026-11-22 | the mesh viewer's Python API on its Rust port (rust/BENCHMARKS.md "PR1b-2-rest"): `meshview.Index` / `load_mesh` / `mesh_surfaces` / `stack_models` / `render` through ... |
| PR1b-2 | 2026-11-22 | crate shape, in part (rust/BENCHMARKS.md "PR1b-2"): the one DBX document (DbxEdit's model merged into `EditDbx`'s arena: GR4's 1,232 steps and 31,037 files the same) ... |
| SPG2-rest2 | 2026-11-22 | reverse engineering for the specification (done, the rest queued as SPG2-rest3): the `OnlyTakeableByTeam` reader found (the capture update 0x726B60 skips a point whose ... |
| SPG2-rest | 2026-11-22 | what SPG2 left (done, the rest queued as SPG2-rest2): the main height-field block's tail decoded (a run-length depth map, a min / max tree, a lower envelope: TERR-HF-4 ... |
| PYI | 2026-11-22 | the Python inventory: `PYTHON_STATUS.md` / `python_status.json`, every `.py` file (358, 104,486 non-blank lines) with its kind, status, Rust counterpart, callers ... |
| SPG2 | 2026-11-22 | the rest of the specification's gap pass (done; what is left is SPG2-rest): 118 rules (22 verified, 42 implemented, 46 observed, 8 inferred) in ... |
| AIS-rest | 2026-11-22 | the bot AI specification's static RE (done in part; the play test and the rest are queued as AIS-rest2): 12 new rules in `spec/engine/bot_ai.md` and ... |
| AIS | 2026-11-22 | the bot AI specification (partly done; the rest is queued as AIS-rest): `spec/engine/bot_ai.md` (41 rules: the AI frame, time-sliced passes, the proxy and bot object ... |
| QW3 | 2026-11-22 | small cleanups: `dbxport` keeps `wabsShg` on a shotgun (DICE's pump-action body set; BF1943's knife still `wabsRif`; no WW2 output changes: BF1943 has no shotgun), the ... |
| NKS-deep D | 2026-11-27 | walkability and extent (part D of NKS-deep; rust/BENCHMARKS.md "NKS-deep D"): DICE's rectangle without the player's alternate spawns (KYG-RECT-1 corrected: 52 of 52 ... |
| NKS-deep E | 2026-11-23 | the measures and node placement's remaining inputs (part E of NKS-deep; rust/BENCHMARKS.md "NKS-deep E"): the graph judged over every DICE node and edge by one-to-one ... |
| NKS-deep C | 2026-11-23 | NavKit's offline sampler in Rust (part C of NKS-deep; rust/BENCHMARKS.md "NKS-deep C"): `bc2_navbuild::sampler`, `bfbc2 navkit sample <level> --offline [--pitch] ... |
| NKG3 | 2026-11-22 | NavKit's step data toward DICE's (partly done; NKG3-rest queued): DICE's rule for D sides between terrain cells decoded (KYG-DF-1: the terrain's slope across the side ... |
| NKG2 | 2026-11-22 | NavKit's graph toward DICE's (the graph-and-areas half; NKG2-rest queued): each sector's pairs pruned to DICE's greedy 1.2-spanner (KYG-EDGE-3), every edge on its ... |
| NKG1 | 2026-11-22 | NavKit's path data, structure toward DICE's: table bounds the node box (KYN-SEC-2, 2,489 of 2,494 sectors), no duplicate edges (KYN-EDGE-4, verified; 6,916 before) ... |
| NKS-rest2 | 2026-11-22 | the Kynapse generator's rules against the levels' own data (partly done; the rest is queued as NKS-rest3): the rectangle is the soldier and vehicle spawns' box grown by ... |
| NKS-rest | 2026-11-22 | the Kynapse specification's open rules (partly done; the rest is queued as NKS-rest2): per-feature fits over DICE's 35 files ... |
| NKS | 2026-11-22 | the Kynapse specification (partly done; the rest is queued as NKS-rest): `spec/formats/kynapse.md` (20 rules: the data model; hpd.md's 9 open questions as tracked items ... |
| PR1b-1d | 2026-11-22 | the parity tools in Rust (rust/BENCHMARKS.md "PR1b-1d", version 0.21.0): `bfbc2 dbxparity` (the field-by-field comparison and `--predict`: the Rust `dbxport` on fair ... |
| PR1b-1c | 2026-11-22 | sounds decoded in Rust, content keys, the export's one walk, in part (rust/BENCHMARKS.md "PR1b-1c"): an XMA2 decoder, `rust/bc2-xma` (FFmpeg's ported, LGPL-2.1-or-later ... |
| PR1b-1-rest | 2026-11-22 | the rest of storage and I/O, in part (rust/BENCHMARKS.md "PR1b-1-rest"): restart points in a deflate stream (`bc2_formats::restart`, zlib-rs's `Z_BLOCK` / ... |
| PR1b-1 | 2026-11-22 | storage, I/O and memory, in part (audit AU5 section 6): NumPy's OpenBLAS kept to one thread (`OPENBLAS_NUM_THREADS`, set by `suite_paths` / `bfbc2core`): 490 MB of ... |
| E7-TG3 | 2026-11-27 | Create Level's terrain (rust/BENCHMARKS.md "E7-TG3"): "From a height map" and "Generate" (the terrain generator's settings) make a project on a base level (format 13) ... |
| E5-rest | 2026-11-27 | what round E5 left (rust/BENCHMARKS.md "E5-rest"): the visual paint (`bc2_levelwrite::terrainpaint`: a terrain's layers from its patch shader names, TEDIT-VT-2 - 7 of ... |
| E5 | 2026-11-23 | terrain sculpt and paint (rust/BENCHMARKS.md "E5"): `bc2_formats::terrain_codec` (the main block with its depth map, min / max tree and lower envelope, and the material ... |
| E4-rest2 | 2026-11-27 | what E4 and E4-rest left (`rust/BENCHMARKS.md` "E4-rest2"): the AI workspace's nine navigation edit tools one `ViewTool` (`navtool::NavDrawTool`, `Tool::Nav`) and ... |
| E4-rest | 2026-11-22 | what E4 left, in part (`rust/BENCHMARKS.md` "E4-rest"): whole Rush stages - DICE's stage wiring decoded on 30 Rush and Squad Rush levels (GAME-RUSH-11: one base counter ... |
| E4 | 2026-11-22 | the map editor's gameplay tools: a Gameplay tool on the views (`ViewTool`) adds flags, spawn points and M-COMs (to a Rush stage, its counters counting them) as copies of ... |
| PR1b-0 | 2026-11-22 | the map editor's core before E4 (audit AU5 section 6): undo, redo and History share the terrain, its ray grid (no 0.11 s rebuild after each), the height field and the ... |
| SPG | 2026-11-22 | the specification's gap pass (partly; the rest is SPG2): `spec/COVERAGE.md` maps 36 BFBC2 systems to their tools, rounds and rules (before: 15 covered, 13 thin, 8 ... |
| PR1a | 2026-11-21 | the post-Rust improvements' small fixes that stop drift (audit AU5 section 6): one whole-file writer, `bc2_formats::atomic` (per-process-and-write temporary names ... |
| OR1 | 2026-11-21 | "OPFOR in Rust", stage 1 (audit AU3 OP-1, OP-6): the WW2 install's game-copy side in the new crate `bc2-install` and `bfbc2 install plan / apply / revert / marks` - the ... |
| AV1 | 2026-11-21 | O2's build-795745 stand-in exe written without its MZ / PE signatures (`SI`), restored on read by the menu tools only under the test variable ... |
| QW2 | 2026-11-21 | the audits' leftovers: version 0.10.0 released for RT1-RT3 / GR1 / GR2 / EX1 / FM1's removals and the rule that a merge removing something releases the next minor ... |
| OR0 | 2026-11-21 | Project OPFOR's round (merged there as 19dd0da; audit AU3 OP-2, OP-5, TS-9, TS-10, AU4 BUG-1): the WW2 rebuild oracle and an install oracle (21,197 staging digests) ... |
| HG1 | 2026-11-21 | the Rust test binaries' hangs and slow tests: the g3 / g4 editor hang was a loader-lock deadlock in NVIDIA's driver (a Vulkan device made while another thread exited ... |
| TS1 | 2026-11-21 | faster test tiers (audit AU3 TS-1 to TS-8, TS-12 to TS-14; AU4 DF4): quick tier 3,593 -> 854 s on this PC (warm folder; about 740 s cold); per-test Rust times ... |
| DF2 | 2026-11-21 | install and revert safety (audit AU4, 23 findings): one install ledger for every tool that writes the game copy (OPFOR's `opforcore.ledger` format; the suite's ... |
| QW1 | 2026-11-20 | audit AU2's quick wins: the editor / levelwrite / render tests once per quick tier (quick tier 4,677 -> 2,276 s on this PC); dev builds with line tables and one ... |
| FM1 | 2026-11-20 | the map editor's own folder `bfbc2-map-editor\` (README, `EDITOR_ARCHITECTURE.md` moved with its history, section 10: the three planned AI tools as editor workspaces) ... |
| SP1 | 2026-11-19 | the engine specification, layers 1-2 (`spec/`): 439 rules (250 verified, 48 implemented, 134 observed, 7 inferred), `spec/trace.py` checked by the quick tier |
| P1 | 2026-11-19 | `ROADMAP.md`, `CHANGELOG.md`, `VERSION` 0.9.0 (tagged), `RELEASING.md`, CI (`checks.yml`), `run_tests.py quick --no-game` |
| A2 | 2026-11-22 | the auto layout's vehicles, control and the export's path-data step (partly: the rest is A2-rest): vehicles placed by team and class from the level's own spawners in ... |
| A1 | 2026-11-21 | the optional auto layout of a mode's gameplay (`bc2_levelwrite::autolayout`, the Gameplay workspace's Auto layout panel): the project's mode layer - DICE's own layout ... |
| V1 | 2026-11-21 | the export's compatibility and validation layer: one rule registry (`bc2_levelwrite::rules`, `mapexport rules`: 108 rules: 51 errors, 55 warnings, 2 notes), each with a ... |
| GR4 | 2026-11-21 | DbxEditGUI, the last C#, folded into the editor as the DBX inspector (a window: files, bundle entries, the level's files, the project's partition whose field edits are ... |
| SG1 | 2026-11-21 | static group members editable (Wake: 2,999 of its objects): selected, moved and turned with the gizmo, deleted, duplicated, pasted and placed into a group from the asset ... |
| OP1 | 2026-11-21 | the editor's core before E5 (audit AU1 R14 / R17 / R18 / R24, AU4 DS-20 / BUG-12 / BUG-13 / CQ-7, DF1's left items): operations name the files they change and the ... |
| R5e | 2026-11-21 | the WW2 open sea drawn (Wake Island, Guadalcanal, Iwo Jima, Coral Sea): a program's material goes to its block header's registers (`[0x19, 0x18)`), not only to a ... |
| GR3 | 2026-11-21 | the mesh viewer folded into the asset browser: the Asset preview (a picked blueprint or any mesh by name: orbit, Side / Top / Front as the mesh viewer's pictures, levels ... |
| DF1 | 2026-11-21 | the editor's state and gating (audit AU4, 19 findings, all fixed; three parts left with reasons in `rust/BENCHMARKS.md` "DF1": the game view's load on a worker, a ... |
| R5d | 2026-11-21 | the game-accurate view's visual gaps: Wake Island's and Coral Sea's black ground (the height scale, the water's height map, mask tiles spanning 8 x 8 / 4 x 4 cells: the ... |
| VW2 | 2026-11-21 | the mode view layer (every object, the mode layer only or the world, one Rush stage as played: L1's simulation, its bases per stage proved on 4 levels) in both views ... |
| VW1 | 2026-11-20 | the view toggles: effects (emitter spawn volumes), dynamic lights (point-light emitters) and sound emitters (min distance, falloff, sound areas), combat areas, capture ... |
| GW1 | 2026-11-20 | the game-accurate view finds a level's weather through its weather entity and the bundle stack (Guadalcanal and Iwo Jima open; all four WW2 levels draw their whole ... |
| XF1 | 2026-11-21 | the export registers every mesh the level reaches in its shader databases (merged from the levels that draw it; 0x98BD6E traced to the draw-record builder) and gives ... |
| EX1 | 2026-11-20 | every name of an export editable and checked together (level id, its folder, the server-browser name, the on-screen name and description per language; the black-screen ... |
| E3d | 2026-11-20 | any map exported to any era and any of its multiplayer modes: era and mode as project data (the donor's mode layer as editable objects), cross-set closure copied into ... |
| E3c | 2026-11-19 | the exported level's announcer voice-over follows its profile (the donor's banks, trigger sets, vo blocks and voice-over bundles); Aurora passes the check on all four ... |
| I1 | 2026-11-19 | the suite's application icon (the user's M67 render) in `bfbc2.exe`, `bfbc2-editor.exe`, `mapexport.exe`, the editor's window and the hub's |
| E3b | 2026-11-19 | exports for every content profile (BFBC2, Vietnam, WW2, BFBC1) with the level's own name and picture, and the campaign strip checklist |
| G4 | 2026-11-19 | the start flow: Open project, Edit existing level (multiplayer maps), Create level (from a level or a height map) |
| R5c | 2026-11-19 | the game-accurate view interactive and editable, the picture unchanged (live draw list, culling on a grid) |
| E2b | 2026-11-19 | context menus, edit modes, sink by mouse, deep duplicate, the asset browser (content set, Spawners, Objectives) |
| E3 | 2026-11-18 | export of an edited level as a new multiplayer level (levelwrite export, mpconvert, culltree; the Export window) |
| R5b | 2026-11-18 | the game-accurate view draws the whole level, pixel for pixel against the C++ render harness |
| R5 | 2026-11-18 | game-accurate rendering, phase 1: the study and a prototype (`bc2-render`, Direct3D 11) |
| G3 | 2026-11-18 | the levels that live only in `game\Package` (Vietnam, the Pacific War, BFBC1); the "Choose mode" start screen |
| E2 | 2026-11-18 | editing an existing map, first part: the map project and its operation log, levelwrite, the Objects workspace |
| G2 | 2026-11-18 | the user's decisions on G1: faction team labels, 3D-view tokens, Help from the action registry |
| G1 | 2026-11-18 | the editor's shell and read-only map view (egui on wgpu, `bfbc2-editor.exe`) |
| O5 | 2026-11-20 | shaderdb (with merge), renderqa, xdiff, apt, stfs, xiso, bf1943import, stockmp's pipeline, detailed and navkit status in `bfbc2.exe`; 745 recorded lines identical, 194 ... |
| CT1 | 2026-11-19 | `culltree add` streamed: 1.65 GB / 7.3 s down to 80-90 MB / 0.7 s warm; row cache shared with the Python; outputs identical on the 8 Onslaught bundles |
| O4 | 2026-11-19 | NavKit's driver and tools, the editor's prepare, the test harness and texqa in `bfbc2.exe`; 622 recorded lines identical, prepare byte-identical on 56,831 files |
| O3 | 2026-11-19 | caches, stock-MP, aptgraft, audio, BF1943 parity tools, meshview and culltree in `bfbc2.exe`; 1,220 recorded lines identical |
| O2 | 2026-11-19 | the menu, crash-reader and NavKit / converter command lines in `bfbc2.exe`; 966 recorded lines identical |
| O1 | 2026-11-18 | the orchestration inventory; FbrbTool's and DbxEdit's command lines as `bfbc2.exe fbrbtool` / `dbxedit` |
| XD2 | 2026-11-27 | the shader translator's differential proof widened (rust/BENCHMARKS.md "XD2"): vertex shaders (`xdiff --vs`, the interpreter runs vfetch and exports) and every Xbox ... |
| D1 | 2026-11-19 | the disk budget: cargo builds outside the checkout, binaries in `bin\`, one budget for every cache |
| S1 | 2026-11-18 | streamed bundle packing, process-wide BF1943 restart points, the shader coverage index |
| NK5-rest | 2026-11-22 | `navbuild.py` retired (its command line with it: version 0.17.0): the build's settings and switches the Rust defaults (`navkit_settings`; callers pass overrides ... |
| MM1 | 2026-11-22 | the OPFOR mod manager: `bfbc2 mods list / status / enable / disable / install / uninstall / restore-original / verify / baseline / migrate / resume` ... |
| NK6 | 2026-11-22 | NavKit in the editor and the export's path data built in process: NavKit's level driver a library (`bc2_navbuild::inputs`, `::apply`; `graphedit` without `bc2-pyrt`) ... |
| NK5 | 2026-11-22 | NavKit's build fully in Rust (`bc2_navbuild::stage`, `::build`; `navkit_build`, `navkit_stage_grid`): the stage after walkability, `merge_detailed`, `detail_pass`'s ... |
| NK4 | 2026-11-22 | NavKit's walkability end to end in Rust (`bc2_navbuild::walk`, `navkit_walk_stage`): the sample file, `coarse`, the hand edits (matplotlib's crossing test ported: 0 of ... |
| NK3 | 2026-11-22 | NavKit's D lines and F cells in Rust (`bc2_navbuild::detail`, `navdetail.features`): the Rust equals the old Python on 27,176 of 27,193 detail calls of the 15 regression ... |
| NK2 | 2026-11-21 | NavKit's build, graphs to file, in Rust (`bc2_navbuild::graphfile`, `NavLevel.sector_links`): the shadow islands, the order nodes, the node and edge tables, the file and ... |
| NK1 | 2026-11-21 | navkit apply's edit stage in Rust (`bc2_navbuild::graphedit`): `bfbc2.exe navkit apply` answers a DICE base (252 of 252 recorded lines; 33 of 33 real files ... |
| RT3 | 2026-11-21 | `hpdtool.parse` and the Wave readers retired after their errors were ported (replayed: path data 2,113 game answers, Waves 426,208, 0 wrong); the command lines ... |
| RT2 | 2026-11-20 | record then retire (tests/replay.py, `native.Refused`): the terrain, mesh, texture, Havok, havokport, mopp, navtune, xmlinst, menu and PE references, navsample.load v1 / ... |
| RT1 | 2026-11-20 | full tier 232 of 232 (5 h, -j 2); retired graphstats.py, the editor's prepare_level.py, aimanim's and navsample_offline.file_bytes's references; `--download` also ... |
| SD1 | 2026-11-20 | the shader database reader's last Python (open / dispatch, pick_database, dx from name) in one Rust module shared by bc2_native and `bfbc2.exe shaderdb`; 745 databases ... |
| F4 | 2026-11-20 | F3's leftovers in Rust: the disassembler's header, audio decode and ffmpeg glue, hkpack's handle-based Packfile, navsample_offline's hulls (5 tied Railway_Switch hulls ... |
| F3 | 2026-11-18 | the rest of the Python format readers and writers in Rust (aimanim, hpdtool's mesh layout, audio framing, navsample, hkpack, the Xenos disassembly) |
| F2b | 2026-11-18 | the BF1943 importer's remaining Python (mopp, havokport, dbxcatalogue, emitteratlas, meshport's layout search), the PE reader, xmlinst, navtune |
| F2a | 2026-11-18 | the console converter's rest, the model tools and Granny's writing side in Rust |
| F1a | 2026-11-18 | the core format readers' and writers' Python retired (dbx, fbrb, terrain, water, collision, level) |
| F0 | 2026-11-18 | the file formats with no Rust yet ported (path data, localization, BIGF, STFS / XISO, Wave, mesh headers) |
| R4 | 2026-11-18 | DbxEdit.exe and FbrbTool.exe retired as tools (their commands in process, recorded answers kept) |
| R3 | 2026-11-18 | the shader translator's Python HLSL emission retired |
| R2 | 2026-11-18 | the converters' ported Python retired |
| R1 | 2026-11-18 | the rest of NavKit's ported Python retired |
| E4f | 2026-11-18 | the map and bot test harness and the crash-reader tools in Rust (`bc2-harness`) |
| E4e | 2026-11-18 | NavKit's tools around the build in Rust |
| E4d | 2026-11-18 | dbxport's partition port in Rust (and its parity fix) |
| E4c | 2026-11-18 | aptgraft's movie model, aptcheck and aptrefs in Rust |
| E4b | 2026-11-18 | the shader database logic in Rust (a handle, its queries) |
| E4a | 2026-11-18 | the stock-MP AI layer's logic in Rust |
| E3r | 2026-11-17 | the rest of the BF1943 importer faster by measurement (no Rust needed) |
| E3q | 2026-11-17 | logs capped by size and day, archived before pruning |
| E3p | 2026-11-17 | cache housekeeping: one size budget, least recently used first |
| E3o | 2026-11-17 | navdata, kymesh, navpath, havok.verify and texqa faster, each against its reference |
| E3n | 2026-11-17 | the menu tools' APT decoder in Rust |
| E3m | 2026-11-17 | the sweep of the unprofiled tools, ranked by expected gain |
| E3k | 2026-11-17 | FbrbTool's commands in process (list 4-48x, unpack 2.6-6.3x faster) |
| E3j | 2026-11-17 | the stock-MP AI layer's bundles unpacked in process |
| E3i | 2026-11-17 | Granny skeletons and animations in Rust |
| E3h | 2026-11-17 | the rest of NavKit's generator pieces and parity measures in Rust |
| E3g | 2026-11-17 | the BF1943 model, physics and effect ports faster, byte-identical |
| E3f | 2026-11-17 | the Xbox 360 shader translator in Rust (`bc2-shader`) |
| E3e | 2026-11-17 | the bundle cache: repeated reads no longer decompress again |
| E3d | 2026-11-17 | HLSL compiles cached and on all cores; dbxport's ranking from an index |
| E3c | 2026-11-17 | the rest of NavKit's generator's hot paths in Rust |
| E3b | 2026-11-17 | DbxEdit's commands in process through the Rust core |
| E3a | 2026-11-17 | the EA-XAS audio encoder and decoder in Rust |
| E2a | 2026-11-17 | NavKit's walkability rules, areas and cell picking in Rust |
| E1a-e | 2026-11-16 | the level loader, terrain / water / collision, the writers (zlib, DBX), shader databases and cull trees, textures and NavKit's grid walks, the mesh alias table in Rust |
| E0 | 2026-11-16 | the Cargo workspace, the DBX and FBRB readers in Rust, `bfbc2core.dbx` on Rust with a Python fallback |
| Deep scan | 2026-11-15 | atomic installs and writes, honest caches, damaged files reported |
| The suite | 2026-10-16 | the tools merged into one repository; core M1-M4 (DBX reader, level loader, Map Inspector, Navigation Studio and its editing) |

### project-opfor-bfbc2 milestones (before the suite took over, from its README and notes)
| When | What |
|---|---|
| 2026-10-14 | the Phase 0 audit; the network guard; offline MP in one process; promo codes |
| 2026-10-15 to 10-21 | the community mod's Onslaught maps imported; bots move and fire on the first stage |
| 2026-10-24 to 10-29 | Vietnam offline; unlocks from local stats; all-progression verified in game |
| 2026-10-25 / 26 | the pad read, menu virtual mouse and stick presets user-tested; button prompts built |
| 2026-10-26 | the stock-MP AI tool: Atacama Conquest and Valparaiso Rush validated offline |
| 2026-10-29 to 11-06 | console Onslaught ports; the PACIFIC WAR menu confirmed in game |
| 2026-11-07 to 11-15 | Wake Island and the other Pacific maps; shader translation on Dx10 / 11; repair stations and Coral Sea (11-14) |
| 2026-11-21 / 22 | the install ledger (DF2) and the mod manager (MM1) |
| 2026-11-22 | OPFOR's mypy baseline to 0 (quality round 2) |
