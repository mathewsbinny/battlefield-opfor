# Rulings and decisions

The user's rulings and the project's standing decisions, newest first within each group. Each row: date, decision,
reason, source. "The user" made the ruling unless the row says otherwise. Sources named "user ruling" are the user's
own words to the coordinator, recorded in the coordinator's notes (not in a repository); the KB restates them here.

**Status:** written; checked 2026-11-28 (KB1): the rulings since KB0 added, every row checked against the
coordinator's notes. A ruling the coordinator relayed without a date is dated by the day it was first recorded.

Records that keep a subject's rulings in full, beside this log: [map-editor.md](map-editor.md) (the map editor's
rulings, 2026-11-16 to 2026-11-19, from the suite's editor record, KB2) and [pacific-war-career.md](pacific-war-career.md)
(the Pacific War career's plan and decisions, from the suite's `spec/engine/persistence.md`, KB2).

## Scope and fidelity
| Date | Decision | Reason | Source |
|---|---|---|---|
| 2026-11-28 | The Pacific War uses **four kit classes a side** (Assault, Demolition, Support, Recon), BFBC2's, not BF1943's three; battlefield-opfor's `kit_count = 3` for `bf1943` was wrong and is now 4 | restates the ruling of 2026-10-30 and matches the installed kits (contradiction K29) | user ruling, relayed by the coordinator (WW2B2) |
| 2026-11-28 | Setup **requires the Vietnam DLC** for the Pacific War: without it the Pacific War is not offered | the WW2 kits are built on Vietnam's kit data (the NAM_US / NAM_NVA kits, the M2, the 870, the PPSh, the TT-33, the icons) | user ruling, relayed by the coordinator (WW2B2); the presence check is round WW2B4, which waits on XM5 |
| 2026-11-28 | The WW2 source assets are committed to battlefield-opfor (`assets/ww2/`: the Type 38, Type 30 and M1897 models, CC-BY-4.0, the Permanent Marker font, Apache-2.0, and the LCVP photo, public domain: US Marine Corps photograph, NARA 80-CF-112-5-3), as local commits only, never pushed | the development PC held the only copies (WW2B0) | user ruling, relayed by the coordinator (WW2B1) |
| 2026-11-28 | The console menus' online features: **achievements** and **quick match** are kept (fed offline by the host); **leaderboards** and **dog tags** are hidden (the plan proposed hiding them until LS4 / LS7 serve them; whether they return then is not part of the ruling). This settles the decisions [../plans/bfo-phase.md](../plans/bfo-phase.md) listed as needed before LV3 | the LV rounds need the answer before LV3 | user ruling, relayed by the coordinator (KB1) |
| 2026-11-27 | Licensing is deferred to the end: the host's licence logic (MV0 rank 2: the Vietnam opt-in gate patched unconditionally, Vietnam granted in every era) and other licensing questions are not fixed now; the safety fixes go ahead without them | ship the safety and isolation fixes first | user ruling; bfo-fix3's merge (4036e32: "licensing deferred") |
| 2026-11-27 | UI0-UI7: an APT menu viewer and editor (2D UI only) and the in-engine 4-blade hub; UI0-UI3 suite work after the OR rounds, UI4-UI7 battlefield-opfor's | menus authored, not hand-patched | user ruling; ROADMAP UI0 - UI7 |
| 2026-11-27 | Authoring scope: level logic, minimap / overview and loading pictures, destruction on new or imported models, prefabs, the strings editor and server presets are authored; vehicles, weapons, kits and progression, effects, materials, sound and animation are only chosen between the games' versions and modified; factions pick a character model per kit class; SP missions and cutscenes out of scope | the user's own scope call after the REDkit comparison | user ruling; `<suite>/ROADMAP.md` AUT0-AUT7 |
| 2026-11-27 | Console menus offline: every Xbox Live button, screen and popup removed at conversion; EA sign-in prompts and gates removed (never ownership checks: FLEXnet, copy protection, content checks untouched; Vietnam stays on its opt-in); native list screens rebuilt in each game's own UI and fed by the host; the Gunrack 3D showroom and BFBC1's 3D minimaps implemented, not dropped | the user wants the ported menus whole and working offline | user ruling; XBM0, MC0, XB3D0 |
| 2026-11-27 | The modular goal: seamless switching between each era's menus, UI, HUD and visuals; each era keeps its own gameplay data model through engine patching | each game faithful, not a reskin | user ruling; EP0 launched |
| 2026-11-27 | Native eras the thorough way, not a mapping onto 0 / 1: GM1 decides per read site; GM2 patches eras 2 (BF1943) and 3 (BFBC1) in battlefield-opfor's host, built on GM4's host era table; labels for eras 0 / 1 stay DICE's `BFBC2` / `BFBC2Nam`, new eras' labels are free | a further era should be a table row plus data | user ruling; `spec/engine/eras.md`, `eras_n.md` |
| 2026-11-27 | Input per era: standardised first (BFBC2's Xbox layout and aimer everywhere), then each game's own scheme as the per-era default with a switch; the games' data imported from the user's discs, never shipped; keyboard and mouse always BFBC2 PC's aimer with no assist. Round names INP0-INP6 (IN1 is the installer) | faithful controls without shipping EA data | user ruling; ROADMAP INP0-INP6 |
| 2026-11-27 | MC0's option 1 (faithful Xbox menus plus host emulation and a rewrite pass) as the base; option 2 (stripped PC menu) rejected; option 3 (own script) only for new screens | highest fidelity for the least work | MC0 recommendation, adopted in the ROADMAP rows |
| 2026-11-23 | Classic BF1942 / BF Vietnam maps rebuilt by hand in the editor with BFBC2 and BF1943 assets only; no Refractor assets (they look too different); feasibility round CM0 first, end of the queue, awaits the user's go-ahead | fill the WW2 and Vietnam rosters | user ruling; ROADMAP CM0 |
| 2026-11-23 | A terrain generator of our own from the game's assets; a feasibility and spec round (TG0) first | extend E7 and E5 into procedural generation | user ruling; TG0 |
| 2026-11-22 | Multi-game later: MOH 2010, MOH WF, BFBC1, BF3, BF4; keep a game layer now; MG0 plans it after the BFBC2 editor is complete | a full Frostbite-family modding environment | user ruling; ROADMAP MG0 |
| 2026-11-22 | Vietnam offline **on by default** when installing OPFOR; `vietnam=0` turns it off; the mod manager gets a switch | owned content | user ruling |
| 2026-11-21 | Fidelity is to BFBC2 / DICE, not to Python: ports prove parity with the Python twin first, then each Python-ism is kept with DICE evidence, made a spec rule, or decided against DICE's data (round PY1) | Python's accidents are not DICE's behaviour | user ruling; ROADMAP PY1 |
| 2026-11-19 | Onslaught: keep the community mod's install for now; later a more faithful Xbox Onslaught port that needs none of its work | faithful to the console mode | user ruling; ROADMAP On hold |
| 2026-11-16 | The map editor grows out of the Map Inspector; edits existing maps first (first target: Aurora, `sp_01`, as a Conquest map and a sub-pens deathmatch); public modders are an audience; an explicit WW2 mode; edited stock maps never overwrite the original | a guided, validated editor | user ruling; [map-editor.md](map-editor.md) (moved from the suite's `bfbc2-map-editor/EDITOR_ARCHITECTURE.md` in KB2) |
| 2026-11-16 | Planes are single-seaters for bot routing: bot pilots dogfight and attack, never ferry soldiers; a damaged bot plane bails out or flies back to repair | WW2 bot behaviour | user ruling; [../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| 2026-11-15 | Pacific War awards: a separate career, BF1943's ranks (50, its point scale), BF1943's 12 hidden Xbox achievements as trophies, our own stars system, awards needing missing content shown | BF1943 fidelity plus BFBC2-style depth | user ruling; [../research/opfor/WW2_AWARDS_COMPARISON_2026-11-15.md](../research/opfor/WW2_AWARDS_COMPARISON_2026-11-15.md) option C |
| 2026-11-15 | BF1943's tutorial left out completely, not even optional | scope | user ruling |
| 2026-11-15 | WW2 navmesh planning: still planning, don't start; a WW2 mode in the AI toolkit so WW2 levels never get modern kits | a silent wrong kit would be a bad AI layer | user ruling; ROADMAP On hold |
| 2026-11-13 | Pacific War queue order: air raid, then repair stations, then Air Superiority / Coral Sea (the last two done 2026-11-14) | | user ruling |
| 2026-11-13 | Translate the WW2 hand-held weapons and soldiers on Dx10 / 11 later; queued, not now | BF1943-first fidelity | user request |
| 2026-11-12 | The air raid must look and work exactly as BF1943's: its own bunker, bombers, path, timing, damage, HUD and audio; implemented through DLL / RE work over substitute mechanics; bots allowed to use the bunker (a deliberate change) | BF1943 parity, not an adaptation | user ruling |
| 2026-11-12 | The Dx9 shader port kept for later | | user request; [../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md) |
| 2026-11-09 | The WW2 pipeline is a standalone subproject, not part of the OPFOR core; installers must allow opting out | Pacific War as an optional add-on | user ruling |
| 2026-11-09 | Ported WW2 weapons follow DICE's BFBC2 conventions (damage and falloff, sway, zoom, ammo, gravity, animation sets) | they must fit beside stock weapons | user ruling |
| 2026-11-08 | Conversion depth: every import compared with DICE's own version, decoded to the root cause, fixed in the suite's converter, proven over every file of the type | depth found real converter faults | user ruling |
| 2026-11-06 | WW2 maps grant licence items offline (WW2 kits reuse BFBC2's licensed entries); the stock game still does not | the WW2 defaults were locked | user ruling |
| 2026-11-06 | A new level must be registered in bundleManifest and package.mft on server and client | the server checksums every registered level | user note |
| 2026-10-30 | A side goal: collate WW2 assets for a custom WW2 map (grew into the Pacific War port) | | user ruling |
| 2026-10-24 | Vietnam mode and `nam` weapons reachable offline behind an opt-in; never SPECACT, Veteran, Limited Edition or kit packs; never touch `extern.isLive` | owned DLC is not premium items | user ruling |
| 2026-10-16 | NavKit's goal is 100 % content match with DICE's path data, not byte identity | judged by what the AI gets | user ruling |
| 2026-10-12 | The project outline: a standalone client (SP, offline MP in one process, Rome possible), the original install untouched; controllers and aim assist; bots; vehicle AI; all base maps and modes | | user outline |

## Engineering process
| Date | Decision | Reason | Source |
|---|---|---|---|
| 2026-11-28 | One task registry for every repository: `<suite>/tasks/registry.toml` is the source of truth; the suite's ROADMAP, this KB's [tasks/TASKS.md](../tasks/TASKS.md) and the task board are generated from it; a branch no longer numbers its own version (assigned at the merge) | the trackers had drifted apart (KB1-suite's 26 findings, contradiction K16) | TK0 |
| 2026-11-28 | The task review's 46 decisions on contested tasks: 18 dropped or merged (among them the tooling backlog's porter, bundle manager and probe kit, WIKI, SPEC-L3-4 as a standing rule, NKS-deep-rest and NKG-rest into NKM0-NKMn), the rest kept, rescoped or rehomed (AIRRAID a battlefield-opfor host round, STOCKMP-NEXT and BOTS-* one battlefield-opfor bot family, UI4-UI7 shrunk to UI7, MV0-15 without the C++ test port), among them K15 (bots on Vietnam's maps) and K26 (the WW2 weapons translated on Dx9 / 10 / 11, the donors the default) | each piece of work has one owner | user decisions (TK0 review page); each recorded on its task in the registry |
| 2026-11-28 | XM1's `launch.ini` template is neutral | | user decision (coordinator) |
| 2026-11-28 | Pushing: xenolith may be pushed to its public remote by the coordinator once its checks pass (CI: fmt, clippy, tests, the MIT-only build); rounds only commit to branches. battlefield-opfor is still never pushed without the user's say-so | battlefield-opfor cannot take new xenolith code until xenolith is pushed (XM0 high finding 2) | user ruling, relayed by the coordinator (KB1); [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md) |
| 2026-11-27 | Round renames: XB3D0's Gunrack rounds GR0-GR4 become **GRK0-GRK4** and its 3D-minimap rounds MM0-MM2 become **MMAP0-MMAP2**, because the suite already used GR1-GR4 (the GUIs folded into the editor) and MM1 (the mod manager); XBM0's IN0-IN6 had already become **INP0-INP6** (IN1 is the installer) | round codes stay unique across the repositories | user ruling; battlefield-opfor commit 2a737f9 |
| 2026-11-27 | The Python exit PX1-PX7: finish the porting, delete every Python leftover, then functionality, performance and accuracy / parity baselines for the Rust suite; PY1 becomes PX4 and Tests in Rust PX5 | one language, with measured baselines | user ruling; ROADMAP PX1 - PX7 (acaa1bf) |
| 2026-11-27 | The three-repo plan: finish all OR rounds, migrate shared crates and port pipelines into xenolith, then battlefield-opfor's phase; no xenolith / battlefield-opfor rounds before the OR rounds (fix, research and hygiene rounds excepted); never push either without the user's say-so (for xenolith, relaxed on 2026-11-28, above) | xenolith's copies drifting; battlefield-opfor without parity proof | user ruling; [../architecture/README.md](../architecture/README.md) |
| 2026-11-27 | The OPFOREngine.exe crash investigation is on hold until the user asks | | user ruling |
| 2026-11-27 | Kynapse's clean-room rule removed: NKM0 reads Kynapse's map builder in the executable on DC0's database | accuracy | user ruling |
| 2026-11-27 | A static x64 recompilation of BFBC2Game.exe, readable, private, with a replay tool for end users; EA-derived code never distributed; FLEXnet and copy protection untouched | escape 32-bit patching limits; a unified 64-bit host | user ruling |
| 2026-11-27 | Round worktrees under `<projects>/_rounds/<round>/` | keep the projects folder tidy | user ruling |
| 2026-11-27 | The two BF1943 repositories retired (bundled and archived); bf1943-tool-suite stays | a third-party recompilation covers the native client; battlefield-opfor covers BF1943 with bots | user agreement |
| 2026-11-27 | KB0 scope addition: move and reorganise all of project-opfor-bfbc2's documentation into this knowledge base; nothing deleted there until the user reviews the migration table | one knowledge base | user, through the coordinator |
| 2026-11-22 | The full suite release is the final suite task; ask the user before starting it | | user ruling |
| 2026-11-22 | The XMA2 decoder (FFmpeg-derived) is LGPL-2.1-or-later; the rest stays MIT | removes the ffmpeg dependency | user ruling |
| 2026-11-22 | Sound files in the WW2 oracle re-recorded from ffmpeg's C path; non-sound files must stay identical (regenerated cleanly 2026-11-23) | CPU-independent output | coordinator ruling told to the user; user update |
| 2026-11-21 | The release ships without tests; users get diagnostics (`doctor`, crash reader, verify, a bug-report bundle) | tests matter in development only | user ruling |
| 2026-11-20 | In-game tests and playthroughs paused; work continues offline (approved verification runs excepted) | | user ruling |
| 2026-11-20 | Retired tools: the folder deleted, one RETIRED.md record, no placeholder folders; the editor in its own `bfbc2-map-editor` folder | | user ruling |
| 2026-11-20 | The wiki-style docs restructure of the suite's docs put on hold (proposed 2026-11-13, shelved; the Pacific War was to be the pilot). battlefield-opfor's knowledge base (KB0, KB1) follows the same rule, current truth first with dated reports as sources, but is its own project, not that restructure | after all other objectives | user ruling |
| 2026-11-19 | Priority order: the editor's start and export; Rust porting; R5d; post-Rust improvements; tests to Rust; OPFOR quality 2; then E4-E7 and the RenderDoc rendering; the release last | | user ruling; ROADMAP |
| 2026-11-19 | Process formalisation: ROADMAP.md, versions and CHANGELOG, CI checks before merge, a synthetic test corpus, one RE reference | the process was informal | user approval |
| 2026-11-19 | GUIs: per GUI, list what the editor lacks, add it, then retire the GUI | one editor | user ruling |
| 2026-11-20 | Autonomous work: the coordinator may work every queued item without asking, extended through the night of 2026-11-22 / 23, under the standing rules | progress while the user is away | user authorisation (historical) |
| 2026-11-18 | Worktrees: every junction a worktree or toolkit makes into the main checkout's `game\`, `work\` or repositories is removed (`rmdir` on each reparse point) before the worktree is deleted; merged worktrees are removed automatically | a recursive delete through a junction destroys the main checkout's data | user approval |
| 2026-11-18 | OPFOR held to the suite's lint and type rules | consistency | user ruling |
| 2026-11-18 | The disk budget: one shared Rust build root per worktree, scratch deleted per step, hashes not copies, one cache budget, streaming | disk-full failures | user approval (round D1) |
| 2026-11-17 | Rust is the suite's preferred language; anything Rust makes even slightly faster is ported, measured and proven identical first | performance first-class | user ruling |
| 2026-11-17 | Post-Rust improvements (caches, fewer processes, a step graph, determinism, one native registry, packaging, ...) after the Rust porting | | user ruling |
| 2026-11-16 | One design language across the suite's GUIs: engine-editor greys, light and dark, a blue accent, orange viewport selection, IBM Plex fonts, tokens as data | a modern, consistent UI | user ruling |
| 2026-11-16 | Tools first (switched from OPFOR's goals to the suite on 2026-10-16); beginner quick-start and GUIs for every tool after the suite | cut token use, speed up, let others replicate | user ruling |
| 2026-10-14 | Commits in the user's repositories carry no AI attribution; the user is the sole author | | user ruling |

## Sources
The coordinator's notes of the user's rulings (summarised in the KB's own words; no personal details), `<suite>/ROADMAP.md`,
the round reports in [../research/README.md](../research/README.md).
