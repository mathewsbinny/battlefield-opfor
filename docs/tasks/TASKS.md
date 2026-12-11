# Tasks

**Generated** by the suite's `bc2tools tasks` from `<suite>/tasks/registry/`, the one task registry of every repository (round TK0, 2026-11-28): do not edit this page, edit the registry and run `bc2tools tasks` in the suite. The suite's `ROADMAP.md` is written from the same registry.

1093 tasks; the suite at version 0.40.0. Lanes: In progress 4, Ready to merge 0, Queued next 140, Queued: battlefield-opfor's phase 7, Queued later 72, On hold 7, Done 711, Dropped or merged 152.

- **Owner** is the round's branch (its worktree under `<rounds>/<round>/`).
- **After** lists the open tasks it waits for.
- A task's full scope, its decisions (who ruled, when, where) and its links: `bc2tools tasks show <code>`.

## In progress (4)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| CONC-ALL | causeway, suite, bfo | navai | Every causeway bake carries the concealment layer (CONC): find why 22 of 73 bakes have none, write it in every bake, rebake a bake without CONC on install or repair: The user, 2026-12-11: 22 of the 73 NAV-BAKE .cwnav files have no CONC (concealment) layer, and the 3 install bakes (mp_004, mp_005, mp_012gr) predate it (BOT-CONTRACT1), so bots get no grass concealment there. Round ... | conc-all |  |
| HK-1211 | all | repos | Housekeeping queue of 2026-12-11: registry sync, Task Board, local mains, memory, branch sweep, causeway pin, bfo lints, JSON order, spec check, build-cache budget, old worktrees, OPFOR retirement, docs standard: The user's housekeeping queue of 2026-12-11, run after the current rounds (_rounds/HANDOFF_2026-12-07.md). State on 2026-12-11: item 1 (registry sync, GFX-01's text, REPO-04, bfo TASKS.md) and item 9 (spec --check ... |  |  |
| HK-GIT | all | repos | Housekeeping items 3, 5 and 12: local main checkouts fast-forwarded, merged branches swept in all 5 repositories, play1 / bc1fix1 / gold1 checked against main: Fast-forward the local main checkouts (bfo was 195 behind; causeway, xenolith) and refresh bfo's untracked utility/bc2tools.exe; delete merged branches in all 5 repositories, keeping every branch a live-queue package ... | hk-git |  |
| UNINSTALL-ERAS | bfo | release | The era port steps write through the install ledger, so a single-era uninstall also restores the folder: Follow-up of UNINSTALL-RESTORE (the user, 2026-12-11), built on its branch: the BFBC1, BF1943 and Onslaught port steps, mp-navmeshes, mp-bots and gm3-data are captured in the ledger like the core steps, so uninstall ... | uninstall-eras / UNINSTALL-RESTORE |  |

## Ready to merge (0)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|

## Queued next (140)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| BOT-12 | bfo, nemesis | navai | Bots play every game mode: Conquest, Rush, Squad Rush, Squad Deathmatch (BFBC2 / Vietnam), BFBC1's modes, BF1943 Conquest and Air Superiority, Onslaught co-op: User 2026-12-04, v1 bot bar: bots play every game mode, use every vehicle, achieve objectives, and issue and follow commands dynamically; refinement and polish are medium term. Conquest walking (BOT-01) and Rush ... |  |  |
| BOT-45 | bfo, nemesis, causeway | navai | Bots in vehicles never see or hit anything (0 kills from vehicle seats; seated bots see an enemy in 0-2% of samples vs 13-15% on foot), rarely board vehicles (2-9 per 10-30 min on MP_005, none on Harbour) and never take seats 2 / 3: BOT-16 live (2026-12-06): turrets now turn on the game's rotor actions, but seated sight fails (a slow seated view sweep in nemesis did not help); the cause is in seated eye position / facing fed to perception, the ... |  |  |
| BOT-15 | nemesis, bfo | navai | Bots fly and sail: helicopter, plane and boat control in every era on top of BOT-07's seat path (BF1943 plane controls and LCVP cradle release with BF43-RE-01): Split from BOT-07 (2026-12-05, _rounds/bot-07-re/plan.md): the seat path and driving are shared by every era; air and sea control need their own nemesis controllers (helicopter hover / strafe, plane take-off / ... |  |  |
| HOST-13 | bfo | host | BFBC1: a pad gets the soldier into a Humvee but cannot drive it (LT, RT and the left stick do nothing); BFBC2 and BF1943 vehicles drive by pad: HOST-02 live (2026-12-06, Harbour): on foot fire / move / look work by pad, B enters a Humvee, but no pad input drives it. BFBC1's console vehicle input partitions differ (see BC1-PORT-04). Progress 2026-12-07 ... |  |  |
| BF43-FIX-14 | bfo | host | BF1943 Wake: the game crashes when the player presses E to leave a landing craft after driving it on the carrier (0x00FF0FBD, null read in Havok animation sampling): FIX05-HOST02-LIVE (2026-12-06): 4 of 4 tries, also on a build without HOST-02 and with BF1943+'s original weapon values; not inside any bfo hook. Crash logs and minidumps in ... |  |  |
| BF43-FIX-15 | bfo | host | BF1943 Wake with bots: the player is always put on the Japanese side and the deploy screen will not spawn them: FIX05-HOST02-LIVE (2026-12-06): seen on every bots session on Wake, also without HOST-02. Blocks playing Wake against bots as the player. Progress 2026-12-07: bf43-wake a860af3 / d0404df / 2128e9c (round BF43-TR2 ... |  |  |
| BF43-ERA-01 | bfo | pacific | bf1943 is Vanilla only for v1: freeze the Vanilla / BF1943+ kit-set switch and hide it from Setup, the Hub, era-tags and the launcher; the fresh install builds only Vanilla's recipe set: User ruling (2026-12-07): BF1943+ becomes its own separate era instead of a kit-set switch inside BF1943. For v1, the bf1943 era is Vanilla only; later, bf1943plus is an overlay era on Vanilla (shares unchanged ... |  |  |
| BOT-44 | nemesis, causeway, bfo | navai | Dynamic cover system live: bots use causeway's generated cover (CW11 tactical layer) in matches - move to cover under fire, crouch behind half cover, peek and fire, reload and heal in cover, no stacking; cover a destructible part guarded is dropped when it breaks; a run-time fallback from navmesh edges and ray tests where the bake has none: User (2026-12-06): a cover system generated from the navmesh, not hand-authored. Much exists: causeway's CW11 bake generates cover points (full / half), exposure per point, pairs blocked by one destructible part ... |  |  |
| NAV-05 | bfo, causeway | navai | Collision ground truth for causeway: rewrite OPFOR's in-game navsample recorder as a bfo host [dev] probe in Rust that samples the loaded level's Havok world: OPFOR-EXIT0 (2026-12-04) evaluated OPFOR's three in-game recorders for causeway. navgen (runs DICE's orphaned Kynapse generator) stops at a FLEXnet developer-licence check, a dead end under the no-bypass rule ... |  |  |
| NAV-06 | bfo, suite | navai | MP_001's AI path data in bfo's modules rated Broken by levelcheck (LVCHK-AI-4, no SectorOffsets): check what the game and the bots load: BFO-DATA7: the suite's levelcheck rates MP_001 with modules/bfbc2/ai as Broken (LVCHK-AI-4: no SectorOffsets in that view). It may be a view problem in levelcheck or a real gap in the stock-MP bots overlay the bots ... |  |  |
| BOT-08 | bfo, nemesis | navai | Rush bots never find the M-COMs live: discover the Rush objectives from the level, not only a sidefile: BOT-MOVE1: on MP_012GR Rush the M-COMs come only from an objectives sidefile and are not found live, so bots head for the other side's base capture point. User 2026-12-04, v1 bot bar: bots play every game mode, use ... |  |  |
| BOT-09 | bfo, causeway | navai | INF-1: the game's part index is not causeway's bake ordinal for many objects; MP_004 reports nearly every object unknown: BOT-MOVE1: type-0x10 part events index the entity's part list at +0x50, which differs from the bake ordinal for 137 of 251 objects on MP_005 (object 3354: bake parts 0..1, game reports 0..13); on MP_004, 330-340 of ... |  |  |
| BOT-11 | bfo, nemesis | navai | Bots issue and follow commands dynamically: squad-leader attack / defend orders, commo-rose requests (medic, ammo, repair, pick-up), spotting, and orders from human players: User 2026-12-04, v1 bot bar: bots play every game mode, use every vehicle, achieve objectives, and issue and follow commands dynamically; refinement and polish are medium term. No task covered commands yet. Research ... |  |  |
| BOT-13 | bfo | navai | v1 bot acceptance gate: a live matrix per era x mode x vehicle class (objectives taken, every vehicle used, commands given and followed), run unattended: User 2026-12-04, v1 bot bar: bots play every game mode, use every vehicle, achieve objectives, and issue and follow commands dynamically; refinement and polish are medium term. The bar needs one measurable proof ... |  |  |
| BOT-14 | bfo, nemesis | navai | Squad command display choice for BFBC1 and BF1943 Vanilla: Faithful (bots coordinate internally) or BFBC2-style (orders, request wheel, spot markers shown), chosen in Setup and in the OPFOR Hub: User decision B1 (2026-12-05): incorporate both. Faithful is the default (matches the original games); BFBC2-style shows BFBC2's order / request / spotting UI in those eras. BF1943+ may show them either way. Builds ... |  |  |
| BOT-17 | nemesis, causeway, bfo | navai | Bots cannot see through grass and foliage: concealment grid in the causeway bake, gradual detection instead of instant LOS, aim error on partly hidden targets: User 2026-12-05: bots must not laser through grass. Today nemesis perception.rs marks a contact visible at confidence 1.0 the instant LOS + FOV + range pass (60 m); grass and most bushes have no collision, so a prone ... |  |  |
| BOT-18 | suite, causeway, bfo | navai | Grass concealment live: ground-cover data from each level's Visual.res into the causeway bake, host reads stance / firing / spotted, live check: BOT-17 (2026-12-05) built the concealment model, but real levels carry no ground-cover data yet: the suite's bc2-causeway adapter must write it from each level's Visual.res (terrain ground-cover layers: height ... |  |  |
| BOT-19 | nemesis, causeway, bfo | navai | Bot personalities: per-bot traits (aggression, patience, accuracy, reaction, risk tolerance, preferred kit / weapon, squad cohesion) so bots play as rushers, campers, flankers, medics who revive, snipers who hold: User 2026-12-06: bots must feel human; today every bot runs one profile. Traits are seeded per bot (deterministic for replays) and drawn from distributions per difficulty; personalities shape every other layer (aim ... |  |  |
| BOT-20 | nemesis, causeway, bfo | navai | Human-like bot aim: reaction delay, flick with overshoot and settle, tracking lag, imperfect recoil control, burst discipline at range, lead with error, body-first aim with skill-based headshots, turn-rate limits, flinch when hit: User 2026-12-06: no aimbots. Bots should lose fair fights, not just be slow. Builds on BOT-17's concealment spread and BOT-03 (nem-fire1) targeting. Standing rule (user 2026-12-06): bot skill (reaction time, aim ... |  |  |
| BOT-21 | nemesis, causeway, bfo | navai | Bots hear and investigate: footsteps, gunfire and explosions give a direction with uncertainty, bots investigate, clear corners and forget; they use the same cues a human gets (e.g. the minimap marker from unsuppressed fire): User 2026-12-06. nemesis perception already has a hearing range (45 m) but sounds give exact positions; this makes sound a fuzzy cue. Standing rule (user 2026-12-06): bot skill (reaction time, aim, tactics) sits on a ... |  |  |
| BOT-22 | nemesis, causeway, bfo | navai | Bots move like players: strafing in fights, prone / crouch under suppression, sprint cover to cover, reload and heal in cover, back off when hurt, varied routes and flanking instead of one shortest path: User 2026-12-06. Uses causeway's tactical layer (CW11: cover points, exposure, vantage points, lanes) and BOT-17 concealment. Standing rule (user 2026-12-06): bot skill (reaction time, aim, tactics) sits on a ... |  |  |
| BOT-23 | nemesis, causeway, bfo | navai | Bots use BFBC2's destruction like players: collapse an M-COM building in Rush, blow walls off sniper positions, shoot through thin cover by material, leave buildings about to collapse, open new routes with explosives: User 2026-12-06. The old breach-links task (BOTS-BREACH) was dropped; this replaces it on causeway's destruction-aware data. BFBC2's material penetration rules are known (bc2-material-slots RE). Standing rule (user ... |  |  |
| BOT-24 | nemesis, causeway, bfo | navai | Bot voice callouts in each era's own soldier VO: reloading, grenade, enemy spotted, need medic / ammo, objective calls, order acknowledgements: User 2026-12-06. Uses the games' own VO (BFBC2 soldier VO; BF1943's ported VO; BFBC1 VO streams being extracted). Faithful-display rules from BOT-14 apply where an era lacked a callout. Standing rule (user ... |  |  |
| BOT-25 | nemesis, causeway, bfo | navai | Bots learn on every map in every era: per-map danger and success statistics (where bots die, deadly sniper spots, routes that work), adapting during a session and kept across sessions: User 2026-12-06: extends BF43-BOT-02 (ww2-learn1, BF1943 only, Phoenix-style statistics, facts and ideas only) to all eras and maps. Adapts to the human's habits (counter-snipe or flank a repeated sniping spot) ... |  |  |
| BOT-26 | nemesis, causeway, bfo | navai | Honest bot difficulty: presets (and an optional adaptive mode) that only move reaction time, aim skill and tactical skill along a spectrum; never perfect, never omniscient; an audit that bots read no hidden information: User 2026-12-06: difficulty must be honest. Replaces the dropped ORS-BOT8 (bot phase 8). Presets set the trait distributions of BOT-19 and BOT-20; adaptive mode shifts them within a band from the human's performance ... |  |  |
| BOT-27 | nemesis, causeway, bfo | navai | Probability maps for unseen enemies (Isla occupancy maps): a lost contact spreads over the walkable area from its last-known point and bots search it sensibly instead of knowing where the target is: Technique: Damian Isla's occupancy maps (Bungie, Halo); Counter-Strike bots' likely-position checks are similar. Makes BOT-21's investigating honest and smart. Standing rule (user 2026-12-06): bot skill varies but is ... |  |  |
| BOT-28 | nemesis, causeway, bfo | navai | Team knowledge travels by voice: a bot's contacts reach squadmates only through a callout, with a short delay, in earshot or by radio; no hive mind: F.E.A.R.'s lesson: callouts that really carry information make AI read as smart. Joins BOT-24 (voice callouts) and BOT-26 (honesty audit). Standing rule (user 2026-12-06): bot skill varies but is never perfect: no ... |  |  |
| BOT-29 | nemesis, causeway, bfo | navai | Attack tokens and first-shot fairness: only a few bots fully commit to shooting one target at once (others reposition, suppress or flank); first shots at an unaware target tend to miss and reveal the shooter's direction: Technique from Doom (2016), Uncharted and Halo. Real players do not focus-fire perfectly; prevents 'the whole team melts me instantly'. Must never read as an obvious handicap. nemesis motor.rs already has some ... |  |  |
| BOT-30 | nemesis, causeway, bfo | navai | Fire-and-manoeuvre with overwatch, timing and suppression: one element suppresses while another moves, bounding overwatch, coordinated timing, suppression that pins targets: nemesis squad.rs already does fix-and-flank and role allocation; this adds proper overwatch, timing and suppression on BOT-22's movement and BOT-29's tokens. Standing rule (user 2026-12-06): bot skill varies but is ... |  |  |
| BOT-34 | nemesis, bfo | navai | Mode-aware bot behaviour: each game mode (and its state) changes how individual bots and squads play, not only the team's objective plan; Hardcore's information rules respected: User 2026-12-06: bot behaviour should differ by game mode. BOT-12 covers each mode's objective model and team plan (what to capture or destroy); this covers how bots behave inside it. Examples: Rush attackers value ... |  |  |
| BF43-FIX-16 | bfo | host | BF1943: Tab shows no scoreboard: FIX05-HOST02-LIVE (2026-12-06): also on a build without HOST-02; BFBC2's Tab scoreboard works. Progress 2026-12-07: fix-small 0a1a204 + a6413b6 (unmerged). First fix: Tab -> Back (0x12C) in a BF1943 match ... |  |  |
| HOST-14 | bfo | host | BFBC2: after leaving a tank the soldier keeps firing until the next mouse click: FIX05-HOST02-LIVE (2026-12-06, MP_005): also on a build without HOST-02, so an older input bug. Progress 2026-12-07: fix-small 0a1a204 + a6413b6 (unmerged). Root cause inferred, not the host: the host never touches ... |  |  |
| USER-01 | bfo | menus | Dedicated session with the user: each Xbox 360-specific menu / UI button in the ported games, rewire or remove, one by one: Baseline 2026-12-04: the main fidelity exception is menu and UI buttons in ported games (BFBC1, BF1943, Onslaught, BFBC2 Xbox content) that open Xbox 360-specific features. Some get rewired, others removed. The user ... |  |  |
| BF43-SETUP-01 | bfo, xenolith | pacific | BF1943 Vanilla vs BF1943+: Setup's install choice, the content split, and Vanilla's faithful defaults (3 classes, BF1943 balance, its own weapons' shaders): Baseline 2026-12-04: Pacific War is retired; BF1943 is a faithful replication with offline MP, in two variants chosen at install. Vanilla: 100% faithful, minimal QoL only. BF1943+: adds BFBC2 and Vietnam donor ... |  |  |
| ONS-PORT-01 | xenolith, bfo | onslaught | Onslaught for the end user from the player's own files: generated recipes on the PC MP levels, plus the Xbox-only parts ported when the DLC file is present: Baseline 2026-12-04: the faithful port from DICE's Xbox data is the only Onslaught path; Napisal's work is retired (whether his install and backups can now go is a question to the user, TASKS-TIDY1). The night lamps ... |  |  |
| BC1-SHD-02 | xenolith | shaders | BFBC1: 23 meshes render black offline (CAV, cockpits, SPAS15 3p, MEC/US heads, edge models): AUD-BC1 cluster C-BLACK, item V1 (57 entries, 23 meshes): renderqa apicompare draws the CAV 82% black on Dx9/10/11 where DICE's PC CAV is bright (mean luminance 134). The offline half of BC1-FIX-03. Blocks play ... |  |  |
| BC1-SHD-05 | xenolith, bfo | shaders | BFBC1 layouts: programs for every PC layout, SP_01 _Keep_Shader_Green as the Xbox draws it, missing _JUNGLE textures: AUD-BC1 clusters C-LAYOUT and C-TEX, items O1-O3: about 30 shared materials per level have no program for another mesh's vertex layout (Sandbags_Top, FenceCattle_Wood, Harbour_01, ExplosiveCrate; bc1view ... |  |  |
| BC1-HOST-01 | bfo | shaders | bfo host applies a BFBC1 level's translated WorldRenderSettings at level load (BFBC2 PC never reads the partition's copy): RX-BC1-A (wrs.json D4): the 92 translated BFBC1 WorldRenderSettings fields are inert on PC. BFBC2 PC never reads a level partition's WorldRenderSettings; the main view runs on code-made settings plus the user's ... | BC1-PORT-01 |  |
| BC1-FIX-03 | xenolith, bfo | shaders | BFBC1: world draws without terrain, black untextured meshes and a flat sky: Blocker 3 for BFBC1. RenderDoc: up to 440 draws per frame with an unbound pixel-shader texture; 1.2 M render_tex_slot_guard hits; SP_02 and SP_05 nearly all black; no NaN / inf in the targets checked. Trace the ... |  |  |
| BC1-MENU-02 | bfo | menus | BFBC1: campaign menu recovery, empty Previous Missions list, SP_03 crash recheck: Blocker 5 for BFBC1. After Resume Game's 'couldn't load saved game' dialog the menu ignores all input until a restart; Previous Missions is empty and shows 'undefined' (mapCompletionName / BFBC1's mapCompletion ... |  |  |
| BC1-LIVE-01 | bfo | eras | Live recheck: BFBC1 SP_06/07/08 with gameplay input, SP_03 without RenderDoc: VR4 left these: SP_06, SP_07 and SP_08 got no gameplay input once the run's input was limited to the focused game window (after its keystrokes leaked into the user's windows), and SP_03's crash at 0xF2F6D4 happened ... |  |  |
| BF43-MENU-01 | bfo | menus | BF1943: native menu services (XLA quits, Achievements overlay invisible, Leaderboard spins): Blocker 2 for BF1943. Xbox Live Arcade quits the game; Achievements opens a trophies overlay that never appears; Leaderboard spins forever (requestFLList unanswered). Each of these Xbox-specific entries is rewired or ... | USER-01 |  |
| BF43-SHD-02 | bfo, xenolith | pacific | BF1943 far ocean: deep water near-black and no ocean beyond the terrain square: AUD-BF43 cluster CL3, item W-ocean-far: bc2-render World draws the deep water near-black (Wake: 48.8% of the overview frame, 58.3% of the carrier frame) and the sky past the terrain edge; this matches PLAY1's live ... |  |  |
| BF43-PORT-01 | bfo, xenolith | pacific | BF1943: port its own buildings and 56 smaller objects (drop the BFBC2 look-alike swap): AUD-BF43 cluster CL6 (items B-buildings-substituted, X-not-converted): Airtower, Hangar, Factory, Storeroom, BeachHouse_t01, GuardTower, Warehouse, Bunker_1, RepairPlatform and 56 smaller objects (JettyBig ... |  |  |
| BF43-LIVE-01 | bfo | shaders | Live check of BF1943's translated sky (and emitters) on battlefield-opfor: RX-BF43-2 (xenolith f0284ec) translates BF1943's own sky Environment programs; they rely on the converted DynamicCloudLayerData carrying the volumetric-cloud values the PC engine writes at 0x00BDDA10. Check in game ... |  |  |
| BF43-USER-01 | bfo | pacific | BF1943 Xenia reference captures: console truth for the audit's in-game / no-reference items (the user drives): No BF1943 console reference exists for sky, ocean, emitters, tree cards, dragon-teeth LOD, undergrowth, scopes, minimap and the no-reference meshes. The user captures them in Xenia with their own BF1943 copy, from ... |  |  |
| BF43-SHD-05 | xenolith | shaders | SC1-rest: BF1943 undergrowth from its own Xbox entries (O6 out): SC1-rest: BF1943 undergrowth from its own Xbox entries (O6 out). CT1 impact: donor; when: after SCR4a; 3 tracker items; groups: undergrowth-translate. With AUD-CV1's AUD-D5 (2026-11-28): the installed Beach_grass_01 ... |  |  |
| TOOL-02 | suite | shaders | bc2-render: whole-level World path on Dx9 and Dx10: bc2-render's World is Dx11 only; Dx9 is checked only per mesh (renderqa render / apicompare / patches on D3D9Ex), so the audits could not verify whole levels on Dx9 (BF1943 item Dx9-whole) or Dx10. Blocks play: no. ... |  |  |
| TOOL-04 | suite | tooling | RX-TOOLS-1's data findings: nam_mp_002cq prepared without weather; renderqa's instanced undergrowth drawn without ugCacheColormap: RX-TOOLS-1 (2026-12-04): (1) the game-tier test stock_levels_resolve_as_their_folder_did fails on bfo because the prepared nam_mp_002cq copy has no weather data: find why prepare_level drops the Vietnam level's ... |  |  |
| BF43-PORT-07 | bfo, xenolith | pacific | Vanilla BF1943: port the Wake Island tutorial (wake_island_tutorial: level, plank, target balloon, invisible wall, practice targets, VO, tips): The 2026-11-15 ruling left the tutorial out of Pacific War. Under the baseline, Vanilla BF1943 is a 100% faithful reconstruction, and the user ruled on 2026-12-04 that it includes the tutorial. USER-01-PREP ... | BF43-SETUP-01 |  |
| ONS-PORT-03 | bfo | onslaught | Onslaught personal bests and profile flags on the faithful Xbox port: keep them local and updated, wired to the port's own best-time UI: OPFOR-EXIT0 item B5. OPFOR's game copy kept Onslaught best times (onslaught_times.ini [best] Levels_ONS_MP_008 / _002) and profile flags ([redeemed] f2000, [unlocks] all_progression, [gamemode] pacific); archived in ... |  |  |
| HOST-03 | bfo | input | Sony pads are never detected: fix the HID bridge (RID_DEVICE_INFO size, unplug, Bluetooth and DS3 reports, hot-plug) and feed HOST-02's read: INPUT-INV G4 (functional, all eras): controller.rs declares RidDeviceInfo as 40 bytes where Windows' RID_DEVICE_INFO is 32 on x86, so GetRawInputDeviceInfoW fails and Sony detection never triggers (the log shows ... |  |  |
| BC1-PORT-04 | xenolith, bfo | input | BFBC1 seats bound to console input partitions with no PC concepts (Specialist / MEC soldiers, cars, tanks, boats, artillery, gunners, helicopters): repoint them to BFBC2's PC partitions: INPUT-INV G3 (blocker, inferred, BFBC1): In all 15 served BFBC1 levels those seats still point at console input data that has no PC concepts, so they probably have no bindings on any device; missile and shell remote ... |  |  |
| FIX-01 | xenolith, bfo | input | A ported DefaultHaloAimer with yaw = pitch = 5000 under DICE's own GUIDs in BF1943's ww2_common and every Onslaught level: INPUT-INV G5 (functional, BF1943 and Onslaught): Seven instances (GUIDs 1F8A5AB4, 467D18BB, ...) override BFBC2 PC's aimer with 5000 yaw / pitch, which answers INP0's open question about the odd turn rate. Progress ... |  |  |
| MENU-07 | bfo | menus | Console menus by keyboard: Q / E send LT / RT, no key reaches LB / RB / Start / RS, translated keys also reach the game, BFBC1's input dead-lock after the failed-load dialog: INPUT-INV G6 (functional, BFBC1 and BF1943): Checked against the engine's code table at 0x8FE38C: XBM7 (console_input.rs) sends LT / RT for Q / E while its comments say LB / RB; LB 0x134 / RB 0x135, Start outside ... |  |  |
| BF43-HOST-02 | bfo | input | BF1943 horn and landing gear: hard-coded H / G keys read even when the game is not focused, no pad binding, not rebindable: INPUT-INV G8 (functional, BF1943): eras/bf1943.rs reads H and G through GetAsyncKeyState. HOST-02 (2026-12-05): the BF1943 gear and horn still have no pad binding. |  |  |
| BC1-FIX-04 | bfo | eras | BFBC1: Monastery Day2, Ignition Day1 and the quick-match game stay on kit selection; the play driver's deploy keys do not work on two maps: LIVE-CRASH1: after the deploy-crash fix a player spawned on Harbour Day1 and Beachhead Day1, but on Monastery Day2, Ignition Day1 and the quick-match game the session stayed on kit selection (no crash). It may be the ... |  |  |
| ONS-PORT-05 | bfo | onslaught | Interim Onslaught: the Xbox data rides on all four of Napisal's levels (Napisal as stand-in base, Xbox data on top): The user (2026-12-04): keep Napisal's levels in as stand-ins for now, with the Xbox data riding on all his Onslaught levels. Today modules/onslaught/dist serves his base bundles (FIX7b, code-only, VR3 hung live); how ... |  |  |
| MENU-09 | bfo | menus | Every level reachable from each era's own menus and server browser, proven live with RenderDoc captures: The user (2026-12-04): a RenderDoc round to ensure every level is accessible from each era's menu and server browser. Eras: BFBC2 (MP levels x modes, campaign), Vietnam, BFBC1 (Gold Rush MP + campaign), BF1943 ... |  |  |
| BC1-SHD-07 | xenolith | shaders | BFBC1 Lotus_01 (SP_02): an instancing adapter so a non-instanced layout gets a program from DICE's instanced-only template: RX-BC1-7: Lotus_01 is still a donor on every API: its PC data has only non-instanced Standard parts (layout 931d0e3f), DICE's PC template entry has only instanced programs (key byte 4 = 1 or 2), and the planner wants ... |  |  |
| SETUP-05 | bfo | release | Setup's Onslaught flow: detect what the player has, check the PC build, apply the recipes, port the DLC parts, label the edition: The user (2026-12-04): every Onslaught decision is accounted for in Setup. Decisions it must carry: recipes ship in bfo and apply to the player's PC MP levels (ONS-PORT-01); recipes accept only BFBC2's final PC build ... | ONS-PORT-01 |  |
| HOST-07 | bfo | input | Wider pad support from DS4Windows and DsHidMini: DualShock 3 / 4, DualSense and other controllers, studied from the two reference clones: Reference clones (2026-12-04, shallow, read-only) in C:/Programming/Projects: DS4Windows (ds4windowsapp, 43c4aed, GPL-3.0: facts only, no code copied into MIT bfo) and DsHidMini (nefarius, 166eba5, BSD-3-Clause: code ... |  |  |
| GFX-01 | bfo | eras | Ported eras start on Dx11 by default: DxVersion stays auto (Dx11 preferred, then Dx10, then Dx9), and a player who forces Dx9 in BFBC1, BF1943 or Onslaught gets a notice: User 2026-12-04: faithful shaders are scoped to Dx10 and Dx11 for bfo's completion; Dx9 parity for the ported games is a medium-term goal (GFX-02). Until GFX-02, the ported games' Dx9 path keeps the donor shaders it ... | LIVE-TRAIN-5 |  |
| BF43-FIX-06 | bfo, xenolith | pacific | BF1943 loading screens show the donor level's name (PORT VALDEZ); Coral Sea shows 'Missing GM tag: airsuperiority': MENU-09 live captures: every BF1943 level's loading screen names the BFBC2 donor level (PORT VALDEZ), and Coral Sea's shows the string 'Missing GM tag: airsuperiority'. Research 2026-12-05 ... |  |  |
| HOST-09 | bfo | input | Rerun HOST-02's 8 virtual-pad live plans (Vietnam, BFBC1, BF1943, Onslaught and the console menus) once the firewall prompt is answered: HOST-02: only BFBC2 MP_005 ran live; the plans and driver are ready (_rounds/host-02/drive.py, plans/, mkplans.py). One session also fell back to the main menu during the MP_005 load, once in 4 runs, cause unknown. |  |  |
| BF43-FIX-08 | bfo, xenolith | pacific | BF1943 in-game HUD text draws as blank grey boxes: BF43-LIVE-03 screenshots: after spawning, BF1943's in-game HUD text renders as blank grey boxes (pre-existing). Research 2026-12-05 (_rounds/bf43-fix-678/plan.md): the HUD text draws; the grey boxes are images ... |  |  |
| MENU-01 | bfo | menus | Console controller-UI polish pass (strings, HUD layers, era extras, per-device controls page, Hub button-art setting): Remaining console controller-look UI polish after CUI1/CUI2/CUI-PS: Xbox/PS3 controller strings per era (controls page, reconnect dialog, prompts), controller-look HUD layers (absorbs CUI-HUD), BFBC1/BF1943 per-era ... |  |  |
| MENU-05 | bfo | menus | Feasibility: offer both console and PC menus / UI, switched by the player's current input method (controller vs keyboard and mouse): The user (2026-12-04): it would be interesting to provide both console and PC menus / UI depending on the player's input method; that would make keyboard / mouse and controller integration easier. Inputs: the console ... |  |  |
| MENU-08 | bfo | menus | HUD key names and key-caps per device: port the two key-name hooks, KBM key-caps in the console eras, a listener for opforDeviceChanged, refresh art on switch: INPUT-INV G11 (polish, all eras): Keyboard / mouse in the console eras shows Xbox art (the ruling wants BFBC2 key-caps); the HUD key-name functions (0x59F6C0, 0x758800) are not ported; on-screen art does not refresh ... |  |  |
| HOST-06 | bfo | input | Faithful per-era pad layouts and presets (BFBC1 2, BF1943 4, Onslaught 16) behind the scheme switch: INPUT-INV G10 (polish, fidelity): The console originals' layouts differ from BFBC2's (weapon cycle on RB / LB, Y melee, D-pad camera / snap / radio); BF1943 had 4 presets, BFBC1 2, Onslaught 16. INPUT-INV read them ... |  |  |
| HOST-05 | bfo | input | Pad aimer swap: walk the pointers instead of scanning the heap, per-era aimer sets, keep console tuning across level changes, pass the joystick scale: INPUT-INV G12 (polish, all eras): The console aim-assist swap is off without a user aimer file, its heap scan is unsafe (HK0's defects), Sensitivity3-5 are ignored, the console tuning is dropped after a level change ... |  |  |
| HOST-04 | bfo | input | INP0-INP6 was marked done but never wired: connect input_scheme's presets, dead zones, trigger split, era profiles and rumble to HOST-02's read, or delete them: INPUT-INV G2 (process / functional, all eras): In opfor-host input_scheme.rs only init is ever called; presets, the radial dead zone, the trigger split, the per-era profiles (scheme = faithful \| standard) and rumble ... |  |  |
| HOST-08 | bfo | input | BFBC2 / Vietnam's PC spawn and kit screen has no pad path: a pad player cannot deploy: HOST-02 live: BFBC2's PC deploy screen is mouse-driven; with only a pad, the player cannot pick a kit or spawn point or deploy. User 2026-12-05: controller and keyboard / mouse integration must feel flawless, the ... |  |  |
| MENU-10 | bfo | eras | BFBC2 / Vietnam PC menus by pad: real focus navigation (D-pad / stick moves a highlight item to item, A selects, B backs) replacing the stick-driven virtual mouse: User 2026-12-05: controller and keyboard / mouse integration must feel flawless, the best possible: dynamic UI switching in game, PC <-> console menu swap where clean (MENU-05 approved), real mouse hover / click in ... |  |  |
| MENU-11 | bfo | eras | Console-menu mouse follow-up: focus stays put after a click opens a page until the mouse moves, BFBC1 slider drag overshoot, live pass on in-game menus and Onslaught's front end: MENU-06 (bfo 96b8248) rough edges: when a click opens a page the focus jumps to the row under the still pointer (PC convention: hover only follows real mouse motion); a BFBC1 slider drag can overshoot one step before ... |  |  |
| MENU-12 | xenolith, bfo | eras | BFBC2 Xbox 360 front end: inventory and port of the Limited Edition disc's console menus as the BFBC2 / Vietnam console menu set: User 2026-12-05 (A1): the BFBC2 / Vietnam console menu set comes from the user's BFBC2 Limited Edition Xbox 360 disc (battlefield-opfor original/bfbc2, gitignored), BFBC2's own console front end, instead of ... |  |  |
| MENU-13 | bfo, xenolith | eras | Retire BF1943's Pacific-War PC-style menu: BF1943 boots its faithful Xbox menu only; drop [bf1943] native_menu and the PC-style mainmenu-00 bundle from install: User decision A2 (2026-12-05): retire it. The only 'PC set' BF1943 has is the retired Pacific War menu; BF1943 now has full mouse support in its Xbox menu (MENU-06, bfo 96b8248), so no swap is needed for it. |  |  |
| BF43-LOC-02 | bfo, xenolith | pacific | BF1943 strings lose to BFBC2's: 211 loc keys exist in both with different text and BFBC2's wins (prompt 'ENTER' instead of 'TO ENTER', a BF1943 'YES' key reading 'NO'): Side finding of BF43-FIX-678-RE (2026-12-05, _rounds/bf43-fix-678/results.json): in the BF1943 era, 211 keys shared with BFBC2 resolve to BFBC2's text. |  |  |
| HOST-10 | bfo | eras | Pad home button (Xbox Guide / PS): in a match opens 'return to main menu', in the main menu offers quit to desktop, both with a confirm: User 2026-12-05: the PS button and the Xbox home button open a return-to-main-menu; already in the main menu, they quit to desktop. Coordinator: both behind a one-press confirm (A / Cross to confirm, B / Circle to ... |  |  |
| BC1-FIX-07 | bfo, xenolith | eras | BFBC1 loading screen: the loading spinner looks off compared with the Xbox original: User 2026-12-05: BFBC1's loading spinner looked off in a test a few days earlier (exact symptom not recorded). Not covered by any task; BC1-MENU-03's 'leaderboard spinner' is a different item. Cause found 2026-12-05 ... |  |  |
| BC1-MENU-03 | bfo | menus | BFBC1: menu polish (raw keys, Xbox-only items, PC settings pages, Extras > Movies, background): Blocker 7 for BFBC1. Raw keys (NAME_PP2000, NAME_ATM-00, HINT_JOIN_GAME_DESCRIPTION, BUTTON_SEE_GAMERCARD, 'undefined'); Xbox-only items still listed (Review Achievements, Squad Invite, Redeem Code, Claim Veteran ... | USER-01 |  |
| BC1-UI-01 | bfo, xenolith | eras | BFBC1 UI render audit and fixes: every menu page, loading screens, deploy / kit screen, in-game HUD (ammo, health, compass, prompts, kill feed, Gold Rush crate markers), scoreboard and the minimap render as the Xbox original: User 2026-12-05: BFBC1's menus, UI, HUD and minimap must all render properly. No task covered BFBC1's HUD and minimap rendering. Known suspects: the atlas-by-load-name rule found in BF43-FIX-08 (a movie loaded under ... |  |  |
| BC1-MAP-01 | bfo, xenolith | eras | BFBC1's faithful 3D minimap on every BFBC1 level (MMAP0 / MMAP1 proved one level): HUD minimap and full map panel, positions and shape as the Xbox draws them: User 2026-12-05: BFBC1's minimap must render properly; the 2026-11-27 console-menu ruling chose BFBC1's own 3D minimap. MMAP0 (static) and MMAP1 (one level) are done; the BC1-UI-01 audit found the white minimap comes ... |  |  |
| GFX-04 | bfo | eras | Opt-in Enhanced graphics for BFBC2, BFBC1 and BF1943 (Dx10 / Dx11): longer view distances, sharper and longer shadows, alpha-to-coverage on foliage, an SMAA pass, HBAO for the ported eras: User 2026-12-05: improve anti-aliasing and shadow quality for BFBC1, BF1943 and BFBC2. All three draw through BFBC2 PC's renderer, so one host change covers them. BC1-RENDER-RE found the WorldRender settings (created ... |  |  |
| BC1-MENU-04 | bfo, xenolith | eras | BFBC1 front end as on the Xbox: mission background movie + menu music by LastPlayedLevel, attract mode after 20 s idle, first-boot intro, Collectables 3D weapon previews: BC1-MENU-RE (2026-12-05, _rounds/bc1-menu-re/results.json; addresses in battlefield-decomp-work/bfbc1-decomp/notes/menu_background_re.md). Background: Bink per mission via LastPlayedLevel -> menuConfig.LevelMovies -> ... |  |  |
| BF43-LIVE-04 | bfo | pacific | BF1943 live proof of FIX-06 / 07 / 08 / 09: loading screens, readable HUD, BF1943+ recoloured deploy, bombs on Wake: BF43-FIX-6789 (2026-12-05) fixed four BF1943 defects with static proof only. First rebuild the install's utility/xenolith.exe from xenolith 5094a82 (bfo's port calls its new commands), re-port the BF1943 levels, run ... |  |  |
| BC1-FIX-09 | xenolith, bfo | eras | BFBC1 remaining crashes after BC1-FIX-08: SP second level change (0xA301A9, always loads SP_06), SP_03 null POMesh layer (0xF2F6D4), Ignition D2 kit-1 null weapon mesh (0x975DF4); shadows off in BFBC1 matches: BC1-FIX-08 (2026-12-06, _rounds/bc1-fix-08/results.json): (1) SP_02 / 05 / 06 end within 1-3 min of virtual-pad play; the next level loaded is always SP_06 though SP_02's data names SP_03; the crash comes at the ... |  |  |
| BF43-UI-01 | bfo, xenolith | menus | BF1943 loading screens say 'RUSSIAN ARMY' with white icons, and the deploy screen's left-hand button text is cut off: LIVE-05 (2026-12-06), BF1943 Vanilla. Captures under _rounds/live-05/captures/v_*. |  |  |
| HOST-12 | bfo | host | Host becomes a small loader: move opfor-host's remaining features (era fixes, menus, HUD, input, capture, patch sites) into DLLs loaded above the game, so only loading and patching the game stays below 0x00400000: User 2026-12-06: approved after choosing the DLL for the bots (HOST-11). The 32-bit host's image must stay below the game's 0x00400000 base; every feature added there eats the same few KB (LIVE-05's capture added ~10 ... |  |  |
| BF43-FIX-13 | bfo | bf1943-native | BF1943 levels: a main-menu readyToLogin during level load flips the host's scene back to InMenu: BF43-FIX-11 (2026-12-06) blocked Guadalcanal and Iwo Jima's auto-deploy; the fix stopped auto-deploy depending on the scene, but the flip itself remains and other scene-gated host features may misbehave. |  |  |
| BC1-FIX-10 | bfo | bfbc1 | BFBC1 campaign: after the level intro the screen stays black (SP_01 and SP_02), and START is ignored during the intro, so the SP HUD and pause menu are never seen: APT-SMOKE (2026-12-06) on SP_01: the loading movie and subtitles draw and the HUD and pause movies load with no fault, but the game ignores START during the intro and then stays black; LIVE-05 saw the same black ... |  |  |
| BC1-MENU-05 | bfo | menus | BFBC1 MP pause menu: its sub-pages do not open with A: APT-SMOKE (2026-12-06) on Harbour: the pause menu draws, but pressing A on its items opens nothing. |  |  |
| NAV-CONSOLE-01 | causeway, bfo | navai | causeway bakes (.cwnav) for every BF1943 and BFBC1 MP level, so console-era bots get walls in sight lines, cover and vehicle domains like BFBC2: BOT-39 (2026-12-06): console levels have no causeway bake, so Nemesis runs on the HPD infantry graph and sight ignores walls (terrain only). Round NAV-BAKE (2026-12-07, _rounds/nav-bake/results.json; suite nav-bake ... | LIVE-TRAIN-5 |  |
| BFO-TIDY1 | bfo, suite | repos | battlefield-opfor tidy: opfor-host under CI's clippy -D warnings, K27's shader-spec correction, delete work/navkit_bf1943: Coordinator review of battlefield-opfor (2026-12-04): CI's clippy -D warnings covers opfor-vfs, opfor-apt, opfor-cli, opfor-launcher and opfor-setup but not opfor-host, the largest crate (builds with 0 compiler ... |  |  |
| SETUP-03 | bfo, causeway | release | Ship pre-built causeway navmeshes with the battlefield-opfor release: the release pipeline bakes them with the pinned causeway, Setup installs and hash-checks them; no editor suite at install or run time: PORT-FRESH1 (2026-12-04): a fresh install gets no BFBC1 MP navmeshes unless the suite exe is present, and release.yml fetches it as an unpinned latest. The user ruled: navmeshes are a neutral data format for nemesis ... |  |  |
| REPO-05 | suite | repos | Stop the suite reading OPFOR's working folder: spec citations from a clone of the archived bundle, then repoint or remove the about 55 OPFOR fallbacks and the retired data-registry entries: OPFOR-EXIT0 item B4. The spec pins 390 citations to opfor@5d0feba and reads them with git cat-file from OPFOR's checkout; about 55 suite code paths still fall back to OPFOR's folder. Also retired since 2026-12-04 ... |  |  |
| SETUP-04 | bfo | release | Prove the install model: Setup and every era at run time never write the player's BFBC2 install, its settings or saves, or its registry key: Baseline: bfo's Setup.exe extracts, converts and organises the player's games into its own Battlefield: OPFOR folder wherever the player chooses, and never overrides or affects the player's BFBC2 install, settings or ... |  |  |
| REPO-06 | bfo | repos | battlefield-opfor runs and installs without the editor suite: no bc2tools.exe / bfbc2.exe at install or run time: Baseline dependency audit (2026-12-04): bfo needs the editor suite at run time. Current uses: preflight.rs fails without bfbc2.exe; suite_cli.rs looks up bc2tools.exe / bfbc2.exe; opfor-cli causeway-bake and the ... |  |  |
| REPO-07 | bfo, suite, xenolith | repos | One xenolith version for battlefield-opfor: crates and the bundled xenolith.exe from the same pinned rev, a CI check, and the suite on a tagged release: Baseline dependency audit (2026-12-04) found disagreeing xenolith pins: bfo's root Cargo.toml uses tag v0.3.0, opfor-cli uses rev 09d2c9a (PORT-FRESH1 moves it to 248b668), the suite uses tag v0.3.0, and bfo runs ... |  |  |
| BC1-PORT-03 | xenolith | formats | xenolith builds BFBC1's 3.2 GB streaming bundle in one memory buffer: stream it to disk: PORT-FRESH1 (2026-12-04): port-bfbc1-streaming died without output under RAM pressure; bfo now frees its own 1.4 GB first, but the root cause is in xenolith, which builds the whole streaming bundle in one buffer. ... |  |  |
| TOOL-11 | suite | editor | The editor's and levelwrite's export reader see only bfo's engine folder, not its modules: read the same layered view the game does: BFO-DATA7: on battlefield-opfor the export reader opens only engine/ and misses modules/<era>, which fails ex1's diff panel. The tests now build a flat view (bc2_gamefs::game::flat_view, hard links in %TEMP%), which ... |  |  |
| REPO-09 | bfo, suite | repos | The standard bfo layout: BFBC2's own content to modules/bfbc2 (stockmp folded in), BFBC1 entries out of engine/, layer stacking declared in the module manifests, conversion intermediates out of modules/: Every other era is self-contained under modules/<era>, but BFBC2's own content lives in engine/ (10 GB: OPFOREngine.exe, frostbite.bin and DLLs together with every BFBC2 MP and campaign level, its menus, VO and ... |  |  |
| BF43-SETUP-02 | bfo | release | BF1943's verify gate never runs: verify_bf1943.toml is missing: PORT-FRESH1: the install's verify step looks for a verify_bf1943.toml that does not exist, so BF1943 installs are never checked against their expected hashes, unlike BFBC1. |  |  |
| REPO-10 | bfo | repos | Remove the retired Pacific War's dead leftovers from bfo: EP2 redirect, opforKitCount, the launcher's PACIFIC_KITS, the Pacific main-menu bundle, pacific HUD config and icons: BF43-FIX-03 listed Pacific War leftovers in bfo that nothing in BF1943 Vanilla needs: the EP2 redirect, opforKitCount, the launcher's PACIFIC_KITS, the Pacific main-menu bundle, the pacific HUD config and its icons. ... |  |  |
| TOOL-13 | suite | tooling | Prepared work levels hold the shipped (Dist) copy, not the patched Package copy the game loads first: tools may read unpatched levels: TOOL-12: the data root's prepared work/opfor-bfbc2/levels/mp_005/dist/levels/MP_005.dbx (Dec 1) is Dist/win32's shipped copy (1,278,046 bytes), while the game loads Package/levels/mp_005/level-00.fbrb first ... |  |  |
| TOOL-14 | suite | tooling | bc2-editor vw2::weather_states_in_both_views fails (brightness correlation 0.41, needs over 0.8) on battlefield-opfor's live mp_002sr: TOOL-12's test run: vw2 failed twice with no editor code change since bfo-data7, where it passed. It renders mp_002sr from bfo's live install, which other rounds were changing at the time. |  |  |
| SETUP-06 | bfo | release | Setup accepts exactly the console and DLC file versions bfo uses today: record their hashes and refuse others with a clear message: User 2026-12-04: the supported versions of the player-supplied files are the ones the project uses right now (BFBC2 PC build 795745 already ruled). One version per input keeps Setup's detection and testing small. ... |  |  |
| BF43-PORT-12 | xenolith, bfo | pacific | BF1943 fresh install, producers P4: the level build (weapons, vehicles, objects, fx, sounds, soldiers, weather, shaders), several rounds; moves the suite's bc2-convert code into xenolith: BF43-SETUP-01: a fresh BF1943 install needs every entry the old WW2 rebuild produced; each producer is ported to Rust in xenolith (conversion) and proven by `opfor-cli bf1943-assemble` reproducing the recipe's SHA-1s ... |  |  |
| BF43-SETUP-04 | xenolith, bfo | pacific | BF1943 Vanilla's own recipe set and producers: Vanilla built from BF1943's own content (no Vietnam sea mist or Isla Inocentes shoreline, BF1943's own weapons and balance): BF43-SETUP-01: the installed BF1943 and its recipes are BF1943+ content (Vietnam sea mist and the Isla Inocentes shoreline on Wake, BFBC2-aligned weapons). Vanilla must be 100% faithful, so it needs its own recipe ... |  |  |
| BF43-PORT-13 | bfo, xenolith | pacific | BF1943 recipes: re-derive the 35 wave entries from today's decoder, source 12 ui entries from era-parity, find hud_root.dbx's producer, and wire bf1943-made into bfo's port-bf1943: BF43-PORT-09: (1) 35 wave .res recipe lines hold hashes from older conversions made with the SIMD decoder path; today's Rust decoder matches ffmpeg's C path (the 2026-11-22 oracle sound ruling), so the recipe lines ... |  |  |
| EDIT-07 | suite | editor | The asset viewer: one audit and modding viewer in the editor's asset browser (panels P1-P16, compare mode): Unified 16-panel audit & modding Asset Viewer in the editor's asset browser (absorbs AV-P1 through AV-P16) in 3 slices: (1) Compare-to-ground-truth + DBX diff + headless `bc2tools assetaudit` (P13), Geometry & LODs ... |  |  |
| BC1-SHD-08 | suite | shaders | renderqa must not draw _ZOnly mesh parts in the colour pass (the BFBC1 CAV renders black offline because lod0\|JerryCan_Kits_ZOnly is overdrawn with an unlit shader): BC1-SHD-02 root cause (round VIS-BC1, 2026-12-07, _rounds/vis-bc1/results.json): the CAV's lod0 MeshData has 9 parts; part 8, lod0\|JerryCan_Kits_ZOnly, is a whole-vehicle depth proxy on layout 0f37b3e5, and set slot ... | BC1-SHD-02 |  |
| BC1-UI-02 | bfo | host | BFBC1: does Tab (and pad Back) open the scoreboard on its console HUD movies? Not checked when BF43-FIX-16 fixed BF1943: BF43-FIX-16 follow-up (2026-12-07, fix-small round note): BFBC2's PC HUD reads Tab itself, but BFBC1 and BF1943 converted HUD movies are console movies that open the scoreboard on start2 (key 300 = pad Back). The ... | BF43-FIX-16 |  |
| BF43-FIX-17 | xenolith, bfo | pacific | BF1943 on Dx9: the game crashes at 0x009AFB8D about 30 s into a level (FX-PROC-4 emitter processor setup, 0x9AF940): Live train 3 (VIS-BF43 V2 / V4, 2026-12-07, _rounds/live-queue/done/VIS-BF43.json): BF1943 Dx9 on Wake and Guadalcanal crashes at eip 0x009AFB8D, 31-33 s after ingame, in 0x9AF940 (emitter processor setup), return ... |  |  |
| BF43-PORT-14 | xenolith, bfo | pacific | BF1943 fresh install: port grime.py (--apply weathering of Type38_D and other items across the roots) to xenolith: BF43-P4H finding (2026-12-07, _rounds/bf43-p4h/results.json): the rebuild root's Type38_D.res is grime.py --apply's weathered copy (plus other items across the roots), so a fresh install does not reproduce the ... |  |  |
| BF43-PORT-15 | xenolith, bfo | pacific | BF1943 fresh install: port soldiers.py, kitbags.py and kits.py (about 1,750 lines of Python) to xenolith: BF43-P4G / P4H (_rounds/bf43-p4g, bf43-p4h results.json, 2026-12-07): soldiers.py (691 lines), kitbags.py (481) and kits.py (582) are the remaining unported producers of the p4-weapons / p4-levels roots (mesh port ... | BF43-PORT-12 |  |
| BF43-WAKE | bfo | pacific | Fix round for live train 4's BF1943 Wake leftovers: the T5 K98 counter re-run without the harness key, and bf43-wake's opfor-bots conflict with bot-modes and bot-15: Live train 4 (2026-12-07, live-queue/done/BF43-WAKE-T4.json; rounds BF43-TR2 / BF43-FIX-15): T1 passes 3 of 3 (bots per team 15 / 16 on either side, spawn team right, no too-late lines) and the human_shot metric is ... |  |  |
| BOT-46 | nemesis, causeway, bfo | navai | Navmesh area costs and runtime blocking: FENCE (breachable barrier) 4x, STEEP_SLOPE 3x, WATER 10x traversal cost; breach_required on path waypoints; block_area / unblock_area at run time without a rebuild: nemesis ROADMAP Phase 11.1 (user spec, registered 2026-12-07): add semantic area flags and cost multipliers to NavMesh polygons (FENCE / breachable barrier 4x, STEEP_SLOPE 3x to avoid hillside sliding, WATER 10x) ... |  |  |
| BOT-47 | nemesis, bfo | navai | Breach-based staged stuck recovery: ActionFlags::MELEE, melee across breach_required waypoints, then jump / lateral escape, then block_area and replan: nemesis ROADMAP Phase 11.2 (user spec, registered 2026-12-07): add ActionFlags::MELEE (or a breach flag) to nemesis-proto so agents can swing across any host adapter; trigger it automatically on a breach_required ... | BOT-46 |  |
| BOT-48 | nemesis | navai | Focused vs peripheral field of view: SensorConfig focused ~100 deg and peripheral ~150 deg bands, vertical limits, no vision behind; the peripheral band sees only moving or firing targets: nemesis ROADMAP Phase 11.3 (user spec, registered 2026-12-07); the continuous awareness (0.0 -> 1.0 buildup by distance, view-centre angle, movement / sprint / firing, crouch penalty, decay, engagement only at >= ... | BOT-17 |  |
| BOT-49 | nemesis, bfo | navai | Virtual Player host contract (is_ai = false) documented and validated in nemesis INTEGRATION.md: match-lifetime slots, native respawn / kit / vehicle / objective ownership, roster + TacticalMemory lifecycle, AgentCommand coverage: nemesis ROADMAP Phase 11.6 (user spec, registered 2026-12-07): document and validate the Virtual Player integration contract in nemesis INTEGRATION.md (persistent match-lifetime player slots, native respawn / kit / ... |  |  |
| BOT-50 | nemesis, bfo | navai | Plane landing for bots: nemesis planes loiter and never land (BOT-15 left-over): BOT-15 (round bot-15, 2026-12-07, _rounds/bot-15/results.json; code done offline, live package queued): the plane pilot does take-off, transit and strafe but landing is not implemented, so planes loiter and the pilot ... | BOT-15 |  |
| BOT-51 | bfo, nemesis | navai | Host reads vehicle health so bots bail out: nemesis bail-out never fires live because bfo does not read vehicle health: BOT-15 (round bot-15, 2026-12-07): nemesis applies bail-out itself, but the host does not read vehicle health, so the input is always full and the bail-out never fires in a live match (unit-tested only). | BOT-15 |  |
| BOT-MODES | nemesis, causeway, bfo | navai | Fix round for live train 4's BOT-MODES failures: the exit crash at 0x006C4802, the M-COM reader finding 0 interactions, Vietnam bots not moving, the parked tank: Live train 4 (2026-12-07, live-queue/done/BOT-MODES-T4.json; round BOT-MODES-2 through bot-15, which holds every bot-modes commit): fail. m5 and m7 pass; the deal fix and the posture / guns / overwatch lines work. ... |  |  |
| HOST-15 | suite, bfo | host | The 0x00AF82B0 soldier-teardown guard is needed in every era, root cause unknown: the suite's patch-site record lf.vo.sp_af82b0_guard wrongly says era bfbc1, verdict retire: Live train 2 (BOT-MODES, 2026-12-07): MP_005 and MP_005SR with bots crash 2 of 2 at eip 0x00AF82B0 (read [ecx+0x44], ecx 0; 355 s and 1772 s; return chain 0x006C47A2 / 0x006C6608 ServerSoldierEntity, 0x00610B7D ... |  |  |
| LIVE-TRAIN-5 | all | tooling | Live train 5: every queued package tested in shared sessions on one merged build, verdicts per package, the passing ones merged: The next LIVE-TRAIN round (agent_rules.md, 'Live train'). Packages in _rounds/live-queue on 2026-12-11: the BC1 stack (bc1-fix-09 v3, vis-bc1, bc1-anim, bc1-fix-10b), fix-small-2 (a6413b6), menu-09-07 (658ad48) ... |  |  |
| NAV-VIETNAM-01 | causeway, bfo, suite | navai | causeway bakes (.cwnav) for every Vietnam level, so Vietnam bots leave spawn (the stock placeholder .hpd has 13 nodes): Live train 2 (BOT-MODES m6, 2026-12-07): Vietnam Conquest, 31 bots dealt, 0 flags captured, 0 kills: no .cwnav, so the legacy .hpd graph (infantry 13 nodes, 12 edges) is used and the bots never leave their spawn. ... |  |  |
| BOT-PROTO-04 | nemesis, causeway, bfo | navai | Bot protocol 0.4: ActionFlags FIRE_COUNTERMEASURE (16), GEAR_UP (17) and MELEE (18) in nemesis-proto; causeway and bfo pins moved: Round BOT-PROTO-04 (2026-12-11, _rounds/bot-proto-04/results.json), branch bot-proto-04 in each repo, push order nemesis, causeway, bfo. nemesis a6ae413 (protocol.rs: the three flags with the bot branches' exact ... | LIVE-TRAIN-5 |  |
| CLIPPY-HOST1 | bfo | tooling | bfo lint cleanup: workspace lints, opfor-host's 139 clippy errors and opfor-bots' i686 lints fixed, about 159 i686 warnings, then the clippy step gating: From CI-32BIT1 (_rounds/ci-32bit1/results.json): opfor-host alone has 139 clippy errors on Rust 1.100.0 (53 collapsible_if, 48 manual C-string literals, 12 upper_case_acronyms on Win32 type names, 5 deref_addrof and ... | CI-32BIT1 |  |
| DOCS-STD-BFO | bfo | docs | battlefield-opfor's docs rewritten to the DOCS-STD0 standard (the product first): The first rewrite round after the user approves DOCS-STD0's plan: bfo's docs folded, rewritten, renamed and moved per the mapping table, with the style guide and template; links valid (docs_check). Queued. | DOCS-STD0 |  |
| DOCS-STD-CAUSEWAY | causeway | docs | causeway's docs rewritten to the DOCS-STD0 standard: A rewrite round after DOCS-STD-BFO: causeway's docs (its numbered docs/ plan and design pages) per DOCS-STD0's mapping table, links valid. Queued. | DOCS-STD-BFO |  |
| DOCS-STD-NEMESIS | nemesis | docs | nemesis' docs rewritten to the DOCS-STD0 standard: A rewrite round after DOCS-STD-BFO: nemesis' docs (README, INTEGRATION.md, ROADMAP, CHANGELOG) per DOCS-STD0's mapping table, links valid. Queued. | DOCS-STD-BFO |  |
| DOCS-STD-SUITE | suite | docs | bfbc2-tool-suite's docs rewritten to the DOCS-STD0 standard: A rewrite round after DOCS-STD-BFO: the suite's docs (READMEs, docs/, tools' docs; the spec keeps its own rule format) per DOCS-STD0's mapping table, links valid. Queued. | DOCS-STD-BFO |  |
| DOCS-STD-XENOLITH | xenolith | docs | xenolith's docs rewritten to the DOCS-STD0 standard: A rewrite round after DOCS-STD-BFO: xenolith's docs per DOCS-STD0's mapping table, links valid. Queued. | DOCS-STD-BFO |  |
| DOCS-STD0 | all | docs | One documentation standard for every repository: inventory every doc, choose the standard, a style guide, a doc template and an old-to-new mapping table (read-only plan): The user, 2026-12-11 (housekeeping item 14): professional docs across all five repositories (bfo, the suite, xenolith, nemesis, causeway), written as by a software engineer and detailed enough for a junior developer ... |  |  |
| NET-02 | bfo | host | The network guard hooks all 26 network functions TEST-GAPS1 found unguarded, plus any guarded module loaded later: Round NET-02 (2026-12-11, _rounds/net-02/results.json): bfo branch net-02 75500ae, based on test-gaps1 9c4f029 (merge test-gaps1 first). net_guard hooks the 26 functions in place (WSAConnectByName / ByList ... | LIVE-TRAIN-5, TEST-GAPS1 |  |
| TEST-DATA1 | suite, bfo, xenolith | tooling | Game-data tests resolve their data from BFO_ROOT with a minimum count instead of skipping silently; bfo's game tier in bc2tools test game: The CI test audit's TEST-DATA1 item with the user's ruling of 2026-12-11 (a bfo game-data tier through BFO_ROOT): the env-gated tests that pass unrun when their data is missing become #[ignore = "game: ..."] and read ... |  |  |
| TEST-GAPS1 | bfo, nemesis, suite | tooling | Fill the test gaps the CI test audit found: a synthetic Setup end-to-end, one shared launch.ini type, the network-guard coverage table, pad patch sites, the bot contract checks: Round TEST-GAPS1 (2026-12-11, _rounds/test-gaps1/results.json). nemesis merged (f6cff0c); suite 7adf4b0c merged (the vw2 weather correlation checks gated as blocked: ONS-PORT-01). bfo branch test-gaps1 (9c4f029 ... | LIVE-TRAIN-5 |  |
| UNINSTALL-RESTORE | bfo | release | uninstall --era all returns the folder to its exact pre-install state; --keep-settings keeps the settings and saves; Setup's 'Keep settings & saves' box ticked by default: Round UNINSTALL-RESTORE (2026-12-11, _rounds/uninstall-restore/results.json): bfo branch uninstall-restore 43ef06a, based on test-gaps1 9c4f029. The first install run records the pre-install state ... | LIVE-TRAIN-5, TEST-GAPS1 |  |
| XM-DEDUPE2 | suite, xenolith | repos | The rest of the suite's xenolith forks: port the suite-only parts to xenolith, then re-export: TEST-PRUNE2 re-exported the bc2-convert / shaderdb / meshindex modules whose xenolith copy is equal or ahead. Still forked because the suite's copy is ahead or has no twin: bc2-formats::shaderdb::merge (SHDB-MRG-1 ... |  |  |

## Queued: battlefield-opfor's phase (7)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| BOT-02 | bfo | navai | The battlefield-opfor Nemesis bot family: the next layers (squads, Conquest re-targeting, patrols, named bots on the scoreboard, random MP kits, runtime breach links): Next layers of battlefield-opfor's multiplayer bots, now Nemesis simulated players (virtual ServerPlayers on player input): Conquest re-targeting on capture, squads, vehicles and patrols as Nemesis behaviour ... |  |  |
| BF43-HOST-01 | bfo, xenolith | pacific | BF1943: the air raid as a battlefield-opfor host round (with BFBC-M4's entity factory), exact BF1943 fidelity: OPFOR's branch ww2/air-raid (reference only, kept in _archive/opfor-bfbc2's bundle at 99db092; 34 ahead / 176 behind, last 2026-11-15, never run in a human game; the _rounds/airraid copy is gone). Audit 2026-12-04 ... |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| BF43-FIX-02 | bfo | pacific | Coral Sea plane-death crash: fault-report decode (needs the live repro first): Coral Sea plane-death crash: fault-report decode (needs the live repro first). CT1 impact: broken; when: after LIVE-CT1; 2 tracker items; groups: coral-sea-crash, hut-c7-live. | LIVE-03 |  |
| MENU-03 | bfo | menus | The in-engine 4-blade hub: HUB0 static (with UI0), HUB1 mutable router (UI6a), HUB2 superset registration (UI6b), HUB3 hub v0 via host overlay, HUB4 APT hub movie, HUB5 grafted Back buttons. |  |  |
| MENU-04 | bfo | menus | Quick match: a mode and map picker authored in each menu's own style: From the LV decision to keep quick match; new-screen work (MC0 option 3) once UI1 / UI3 exist. | MENU-02 |  |
| HOST-01 | bfo, suite | host | Guard retirement, each after its converter fix: R1 character physics, R2 AI settings, R3 Havok packfiles, R4 ANT animation, R5 BFBC1 reference closure (~100), R6 shader-database staging, R7 stock-map AI data; a guard goes when L3 shows zero hits. 2026-12-01/02 ... |  |  |
| LIVE-03 | bfo | menus | The combined live block: Combined approved live verification session series in dependency order under the live protocol (all L-*/LT-*/LX-* steps). Absorbs LIVE-CT1 (12-item CT1 checklist: horns, VO, repair pads, gear, kit bags, signs, skies ... |  |  |

## Queued later (72)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| RE-01 | suite | navai | What the bot AI spec left for Nemesis: the kill / score probe and the M-COM state (RE3): 2026-12-02: DC0 static pass completed for RE4, RE5, RE7, RE8 and RE9 (documented in bfo:docs/tasks/spec-task-notes.md). Since 2026-12-03 MP bots are Nemesis players, so the play-test of driving DICE's AI (steps 1-10 ... |  |  |
| NAM-BOT-01 | suite, bfo | navai | Nemesis bots on every Vietnam map (causeway bake), and the maps restored to playability: Bots on every Vietnam map: causeway bakes the Vietnam levels through bc2-causeway (CW4) and Nemesis plays them in the host (CW13), with what keeps them from playing offline fixed; the Vietnam mode is on by default ... | CW13 |  |
| CW13 | bfo, causeway | navai | battlefield-opfor host on causeway: load .cwnav, feed part / vehicle / seat events, replace the HPD, traversal-v3 and flat-grid paths; live test: opfor-host links causeway-runtime + causeway-nemesis; events from the CW-RE1 sites and the existing world snapshot; a user-approved live run on 3 levels (MP_005 Conquest, MP_002 Rush, MP_004 Isla Inocentes for boats ... |  |  |
| NAV-02 | suite, bfo | navai | Retire NavKit and k-navbuild altogether once causeway can replace them (MP, campaign and Onslaught paths); archive them inside bfbc2-tool-suite, not deleted: Once causeway can replace them on every path, NavKit (bc2-navbuild's builder and the .hpd tools) and k-navbuild retire altogether, by the user's ruling of 2026-12-04 (it overrides the 2026-12-03 freeze for DICE's ... | CW13 |  |
| NAV-03 | suite, causeway | navai | causeway gate on all 73 levels (editor-format levels), the mp_012gr upper-floor island, a .cwnav size ratchet: CW14 measured 20 of 73 levels (those prepared in NavKit's format): 2,379 of 2,396 routes, NavKit 2,372; 1 level better, 20 equal, mp_012gr 176/178. Left: (1) measure the other 53 editor-format levels (BFO-DATA1/4 now ... |  |  |
| BOT-03 | nemesis | navai | Nemesis targeting per seat and weapon: every vehicle seat and hand-held weapon picks, leads and engages its own targets: The user (2026-12-03): each crew member targets on its own. Per seat and weapon: target selection by capability and threat (tank main gun vs armour, coax / MG vs infantry, AA vs aircraft, helicopter gunner vs ground ... |  |  |
| BOT-04 | nemesis | navai | Nemesis support fire and gadgets: air raids (when and where), mortar strikes, UAV, tracer darts, mines, C4, repair, medkits, ammo, motion sensors: The user (2026-12-03): bots decide when to call support and where to aim it. Target choice from nemesis's influence maps, CW11's visibility and exposure, the team's spotted enemies and objective state (clusters of ... |  |  |
| BOT-05 | nemesis | navai | Nemesis combined arms: when to take, crew and leave every vehicle - tanks, APCs, boats, helicopters, planes, stationary weapons - with escorts and bail-out: The user (2026-12-03): bots decide vehicle use themselves, in any combination of domains. Vehicle utility (a vehicle spawning or idle near an objective or hotspot, the role it fills, travel time and danger saved via ... |  |  |
| BOT-06 | bfo, suite | navai | Helicopter bots for BFBC2 and Vietnam as Nemesis air controllers on causeway's air domain: Nemesis virtual players fly the helicopters (AH60, AH64, Mi28, Huey) through player input, on causeway's air layer (CW8 flight floor and helicopter A*, CW10 steering, CW13 host events). No seat-flag route: DICE's ... | CW13 |  |
| SETUP-01 | bfo | release | The causeway navigation gate per level in Setup (BOT-MEAS1's gate idea), logged and shown: Setup runs the navigation measurement gate per level on the baked causeway data (CW14's gates; routes found, islands, walkable area, bake time and size) before installing it, logged and shown. The .hpd gate retires ... |  |  |
| RE-02 | suite | navai | The M-COM's armed and destroyed state: Bot RE item 3: the M-COM's arming interaction (BOT-GS-9), its armed state and timer, and the event graph from OnInteraction to onDestroyed; static first, step 9 of the play test as the check. Details ... |  | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| NAV-04 | causeway | navai | causeway quality bar: audit and close the gaps to a professional, industry-standard navmesh toolkit: The user (2026-12-04): NavKit / DICE parity is retired as a desired outcome; causeway must be a good navkit built to professional, industry-standard quality. causeway replaces the RE'd NavKit / k-navbuild in bfo's ... |  |  |
| ONS-PORT-02 | xenolith | onslaught | Turn the faithful Onslaught port's hand-made state into data: work/xbox_dlc extracts from the STFS, any hand edit still needed recorded as a rule: Turn the hand-made state of the faithful Onslaught port into data: work/xbox_dlc's extracts made from the STFS by a Setup / xenolith stage; ONS_MP_004's Dx9 hand edit and Nelson Bay's stage 2 re-checked against the ... |  |  |
| BC1-PORT-01 | bfo, xenolith | shaders | Re-port the 15 BFBC1 levels with xenolith 48d9a63 (RX-BC1-1/2/9) and settle RX-BC1-A's WorldRenderSettings decisions: RX-BC1-A fixed the terrain holes (patch stream per vertex: D3D11 refused draws to 0 on all 15 levels), cloned + translated 36 water / undergrowth-cache entries, and translates WorldRenderSettings (92 fields kept, 4 ... |  |  |
| BC1-PORT-02 | xenolith, bfo | bfbc1 | BFBC1: MP kit selection shows BFBC2's 4 kits and weapons instead of BFBC1's 5 kits: Blocker 6 for BFBC1. The MP gameplay data is BFBC2's: kit selection lists BFBC2's 4 kits and their weapons. Port BFBC1's 5 kits and weapons (with BC1-DICE's content-matched dedup and the BFBC1 port rules). |  |  |
| BF43-MENU-02 | bfo | menus | BF1943: menu polish (raw keys, stats subtitle, overlaps, trial time, Play Tutorial wired to the port, settings pages): Blocker 3 for BF1943. Raw keys SCOREBOARD_LISTHEADER / MP_NO_FRIENDS_MSG; stats subtitle '5,2,4000'; 'PREFERRED MAPANY' overlap; 'REMAINING TRIAL TIME 166 MINUTES' (an Xbox Live Arcade trial item: USER-01 decides) ... | USER-01 |  |
| BF43-SHD-03 | xenolith | shaders | BF1943 depth-only programs and billboards: distant tree cards drawn as squares: AUD-BF43 items V-tree-cards and D-kind9-layout-depth: 107 / 117 / 122 / 81 translated entries per level have no depth-only program (MatMask bricks, mesh-particle fronds, palm / acacia fronds, billboards, decals) ... |  |  |
| BF43-SHD-04 | bfo, xenolith | pacific | BF1943 minimap ocean image: the console shader has no PC entry (streaked image): AUD-BF43 item W-minimap: PLAY1's live log 'Wake ocean minimap shader unavailable; native image retained'; the minimap image is streaked on Wake, Guadalcanal and Iwo Jima. Blocks play: no. |  |  |
| BF43-PORT-02 | bfo, xenolith | terrain | BF1943 terrain decals disabled (27 spline, 69 quad, 60 strips) and dead MP_005 entries: AUD-BF43 item T-terrain: terrain patches and masks render plausibly on all 4 levels (Dx11 pass), but terrain decals are not converted (27 spline decals, 69 quad decals, 60 strips disabled) and Terrains/MP_005 ... |  |  |
| BF43-PORT-03 | xenolith | pacific | BF1943 mesh converter keeps the binormal sign (position.w) on mirrored UVs: RX-BF43-A computes the missing binormal for DICE's skinned layout as cross(tangent, normal) * position.w, as DICE's shaders do; it matches the Xbox binormal on 98% of 2,994 matched M1 Garand vertices. The converter ... |  |  |
| BF43-PORT-04 | xenolith | pacific | BF1943 tripod pose tree from its own data (KORD window): BF1943 tripod pose tree from its own data (KORD window). CT1 impact: donor; when: after WW2B0; 2 tracker items; groups: tripod-pose-tree, remap-30cal-window-proof. |  |  |
| BF43-PORT-05 | xenolith | pacific | BF1943 weapon animation audit -> per-weapon conversion list: BF1943 weapon animation audit -> per-weapon conversion list. CT1 impact: partial; when: after WW2B0; 1 tracker items; groups: weapon-anims-audit. |  |  |
| BF43-BOT-01 | bfo | navai | BF1943 bot behaviour as Nemesis controllers in the host: roles, seat claims, cradle release, pilot missions and damage policy: Role allocator (pilot / AA gunner / boat crew / infantry) as Nemesis decision layers over virtual ServerPlayers, planning through causeway's multimodal planner and seat reservations (CW9) and driving legs with CW6 / ... | CW13, BF43-RE-01, BOT-05 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| BF43-RE-01 | suite | navai | Static RE for BF1943 vehicle bots: plane input, air exit, parachute, bot cradle release: Facts and addresses: the ported Zero / Corsair seat input mapping and bomb action; exit in the air and an AI soldier's parachute; a server-side cradle release for a bot driver (boatrelease.cpp triggers only from the ... |  | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| BF43-LIVE-02 | bfo | navai | BF1943 bots live block (Nemesis on causeway): carrier to beach by LCVP, pilots, AA: Needs the user's approval. Wake: Nemesis bots board, drop, land and capture; a pilot takes off, strafes and bails; AA manned. Pass lines: carrier-to-flag time within 1.5x offline, < 0.5 stuck events per bot-minute, a ... | BF43-BOT-01 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| BF43-NAV-01 | suite | navai | botmeasure on causeway: multimodal routes (carrier to objective by craft) and their gate: The BOTM-GATE idea kept, measured on causeway's .cwnav and multimodal planner (CW9, folded into CW14's gate): per team carrier spawn x objective, found by foot / craft, trip split walk1 / ride / walk2, alight zones ... |  | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| TOOL-05 | suite | shaders | The exact sun, exposure and fog from a RenderDoc capture: Also R5d's capture leftovers: StreamInstancingFloat programs, panoramic clouds' composite, MinScreenArea, far-water pixels. |  |  |
| ONS-REPO-01 | bfo, xenolith | onslaught | Retire Napisal's Onslaught levels once the generated path (ONS-PORT-01) replaces them; until then they stay as developer stand-ins under the Xbox data: Baseline 2026-12-04: Napisal's Onslaught work is retired; the faithful port from Xbox data (ONS-PORT-01) is the only path. Known traces: _data/sources/opfor/napisal_ons_2026-10-29 ... | ONS-PORT-01 |  |
| ONS-BOT-01 | bfo, nemesis, causeway | navai | Onslaught: inject friendly bots to fill the co-op squad, Nemesis on causeway, beside the stock enemies on DICE's .hpd: Ruling 2026-12-04 (NAV-02): Onslaught's stock enemy bots keep reading their own .hpd as designed; the friendly bots we inject to fill out the squad use causeway's navmeshes. Nothing injects friendlies yet (ONS-BOTS ... |  |  |
| BF43-PORT-08 | bfo, xenolith | input | BF1943 plane controls and the bombing-raid input: planes use BFBC2's helicopter-shaped Air concepts; the raid's remote entry map is not served: INPUT-INV G9 (functional, fidelity, BF1943): BF1943's original had separate Xbox maps for soldier, ground vehicle, plane, bombing raid and gunner seats; bfo serves BFBC2's Air concepts for planes and no bombing-raid map. |  |  |
| SETUP-02 | bfo | release | Clean-machine rehearsal of the whole Setup into a scratch root with hash comparison against today's install: Clean-machine rehearsal of Setup.exe into a scratch root (empty modules/cache/work, full run, verify-module, hash comparison against today's install). Absorbs SETUP-DRY1 (matrix.json scratch dry run) and WW2B6 ... | SETUP-01 |  |
| REPO-03 | suite | release | Pre-release Rust naming hygiene: remove round codes from public names and rename wake_* -> ww2_*: Rescoped (2026-12-02): Python/hpdview deletion finished in PX2-PX7 and CLI rename finished in CLI-RENAME; remaining scope is removing internal round codes from public Rust names and standardizing wake_* -> ww2_*. |  |  |
| TOOL-06 | suite, xenolith, bfo | tooling | Audit: algorithm and speed improvements across the suite, xenolith and battlefield-opfor: Read-only, after PR1a-c and NK2-NK5. Rescoped to the suite, xenolith and battlefield-opfor; it runs after PX7, from its measured baselines |  |  |
| SPEC-01 | suite | re | The engine's reading side as a second proof of every conversion, and a bc2 check tool: Also answers CA0's ER0 questions (Q9: null assets, package.mft targets, big-endian DB typed Dx9, atlas suffix). |  |  |
| RE-03 | suite | re | Third-party recompilations as source-side oracles: RC0 BF1943 Reborn's source (facts only), RC1 a BFBC1 trace harness, RC2 a render oracle (needs the user's go-ahead to run Reborn), RC3 a bot cross-check. |  |  |
| SPEC-02 | suite | docs | SPG2-rest7, SPG3-rest2, SPG4-rest2: the spec's static leftovers: Undergrowth sway, particle shaders, menu message ids, anim-tree elements; renderer fallbacks, event factories; sound graph, Jump / InAir, squad readers, kill cam, save body. Playtest items wait. |  |  |
| MENU-02 | suite | menus | APT menu viewer and editor: static RE, formats, viewer, edit + export: Suite half of the UI family, after the OR rounds with the xenolith migration; UI3 is MC0's option 3 back end. The read-only part (UI2's viewer without the wgpu renderer and glyph text: the display list, frame ... |  |  |
| RE-04 | private, suite | re | The decompiled database deepened: DC0 left: names on 1.8 % of functions (reflection getters / setters, EASTL / CRT signatures, the WW2 DLL hook tables), 596 signatures, RecoverClassesFromRTTI not run, 27,050 unconfirmed functions. Feeds NKM / ER / RCX. |  |  |
| TOOL-07 | suite | shaders | bc2-render: real shadow maps (cascades) instead of the 1x1 always-lit map: bc2-render's shadow map is 1x1 and always lit, so shadows (and the depth-only programs BF43-SHD-03 adds) cannot be checked offline. Blocks play: no. |  |  |
| TOOL-08 | suite | shaders | bc2-render: LOD and impostor switching by distance: bc2-render stays on LOD0, so LOD1 faults (dragon-teeth streaks), distant tree cards and impostors cannot be seen offline. Blocks play: no. |  |  |
| REPO-08 | causeway, nemesis, bfo | repos | Make causeway and nemesis game- and engine-agnostic: audit for Frostbite / BFBC2 specifics and move that glue into battlefield-opfor's host: Baseline: causeway (navmesh) and nemesis (bots) are bfo dependencies meant to become game- and engine-agnostic, with the game-specific glue in bfo's host. |  |  |
| EDIT-01 | suite | terrain | Vegetation in the map editor: what TG4 did not cover (painting, editing the vegetation of existing maps): Custom-model import gives new models their own occlusion data. |  |  |
| EDIT-02 | suite | shaders | The weather editor: Editor lighting and weather workspace: edit and export custom weather states beside DICE's. Absorbs VW2-rest (lamp placement tool, rain/snow emitters, VW1 leftovers) and VW2e (night-conversion light-fixtures view and ... |  |  |
| EDIT-03 | suite | editor | The authoring block (logic graph, minimap, destruction, prefabs, cross-game picker, factions, strings and presets): After EDIT-05; scope ruled 2026-11-27: vehicles / weapons / fx / sound / anim only chosen and modified; SP missions out. |  |  |
| EDIT-04 | suite, bfo | editor | A custom WW2 multiplayer map from the collated assets: A custom WW2 multiplayer map from BF1943 and BFBC2 assets (Zero, Kurogane, Corsair, Chi-Ha, Bofors, B-25), built in Sandtable (E-rounds, TG, EDIT-05) with its causeway nav bake and Nemesis bots (no NavKit build); the ... |  |  |
| EDIT-05 | suite | editor | Classic BF1942 / BF Vietnam maps remade with BFBC2 and BF1943 assets: Feasibility round first; medium term, after bfo is complete (baseline 2026-12-04: classic-map remakes polish the tool suite before its full release). |  |  |
| EDIT-06 | suite | editor | Resource workbench: browse, preview, export and import any bundle resource: An editor workspace: the game copy's bundles read-only beside a mod project's overrides, Copy to project and Restore original, export / import to common formats (PNG, DDS, WAV, BIK) through the existing bc2_formats / ... |  |  |
| EDIT-08 | suite | editor | Level look panel: typed forms for post-processing, sun, minimap / HUD and camera: Typed fields for post-processing per channel, sun angles / size / colour, minimap and HUD placement, camera distance and FOV; each change one project-log operation, previewed in the game-accurate view; only values ... |  |  |
| EDIT-09 | suite | editor | Spline tool: draw, edit and export DICE terrain splines (roads, rivers, shores, lakes): Full terrain spline & road tool on DICE's TerrainSplineData / PlaneData classes (roads, rivers, shores, lakes). Absorbs SPL-PROBE1 (1,372-plane PlaneType census vs visual water), OV-SPL1 (read-only viewport overlays ... |  |  |
| EDIT-10 | suite | terrain | What E5-rest left in the terrain paint: A per-shader tiled-slot model for the 16 mixed-layer terrains, growing the mask atlas, clones' undergrowth, SP_04 / SP_006 colour maps. |  |  |
| EDIT-11 | suite | terrain | The terrain generator's leftovers: Terrain generator leftovers: shores and partial water bodies (TGEN-WATER-1), bright shallow sea floor, ridged/terraced temperate option, jungle slope percentile, multi-ring terrains, live pre-export preview, and ... |  |  |
| TOOL-09 | bfo, suite | release | Conflict resolution for mod packages and editor exports; third-party packages and a load order: Unified mod-package & editor-export manager: conflict detection and load-order resolution across third-party mod packages and map-editor exports (bundle/resource/manifest collisions, module zip install/remove via ... |  |  |
| EDIT-12 | suite, bfo | navai | The AI behaviour simulator, Nemesis bot debugger and tactical map authoring as editor workspaces: Named in the ROADMAP's priority text and EDITOR_ARCHITECTURE section 10, but no queued row. Now built on Nemesis replays and causeway's data: the bot debugger reads Nemesis telemetry and recorded nav events (CW12) ... |  |  |
| TOOL-10 | suite | tooling | The full conversion audit sweep through the asset viewer's headless batch: Every AUD-CV1 check on every one of the 985 tracker items (MESH / TEX / DBX first with P1, P2, P13; then the other panels' checks), renders on two build slots, results merged into the tracker as proofs. | EDIT-07 |  |
| BC1-SHD-06 | xenolith | shaders | BFBC1 Dx9: the last 58 MatMask donors (41-42 lanes): prove how BFBC2Game.exe fills pixel-shader constants, then recompute lanes in the pixel shader: RX-BC1-7 cut MatMask donors 200 -> 58; the rest exceed Dx9's interpolators at 41 (23) or 42 (35) lanes. Recomputing lanes in the pixel shader needs worldTrans1..3 / outdoorLightShadowTransform0 there, which no DICE ... |  |  |
| BC1-SHD-01 | xenolith, bfo, suite | shaders | BFBC1 Dx9 terrain: binding renumbering, two-pass for the 20-sampler Harbour patches (host detour), no silent base programs: AUD-BC1 cluster C-DX9-TERR, items T2-T4 (236 unique entries). Dx9 patches draw false colour / magenta / black on Harbour, Ignition, Monastery and SP_03 (208 entries); Harbour's 4 twenty-sampler patches drop a colour ... |  |  |
| BC1-SHD-03 | xenolith, suite | shaders | BFBC1 Dx9 meshes: 96 meshes differ from Dx11 (47 with SSIM < 0.8): AUD-BC1 cluster C-DX9-MESH, item V2 (474 entries): renderqa apicompare Dx9 vs Dx11 fails 96 of 735 meshes (vegetation alpha, backdrops, screens / billboards); Dx10 vs Dx11 passes 735 / 735. Blocks play: Dx9 only. ... |  |  |
| BF43-SHD-01 | xenolith | shaders | BF1943 Dx9: SM3 sampler allocation and silent Dx9 donor fallbacks (soldiers, trees, cliffs, trenches, godrays): AUD-BF43 cluster CL1: Dx9 fails the Dx11 comparison on 3p / 1p soldiers (SSIM 0.03-0.88 against the DICE donor baseline p10 0.933), fill_tree, beech_01, cliff_01, poleground / stoneground, straight_18m trench and ... |  |  |
| BF43-SHD-06 | xenolith | shaders | BF1943 Dx9 sky: xenolith's translated Dx9 sky program is a 1-instruction stub that draws solid green: RX-REND1: the sky passes on Dx10/11 for Wake, Iwo, Guadalcanal and Coral Sea (clouds with the skydome mesh), but on Dx9 the translated sky program is a 1-instruction stub drawing solid green. Also open from RX-REND1 ... |  |  |
| GFX-02 | xenolith, bfo, suite | shaders | Medium term: faithful Dx9 for the ported games (BFBC1, BF1943, Onslaught): the Dx9 shader tasks parked on 2026-12-04: User 2026-12-04: faithful shaders are scoped to Dx10 and Dx11 for bfo's completion; Dx9 parity for the ported games is a medium-term goal (GFX-02). Umbrella for the parked Dx9 work: BC1-SHD-01 (Dx9 terrain, 20 h) ... |  |  |
| GFX-03 | bfo | shaders | Medium term study: Vulkan for bfo by intercepting the graphics API (DXVK as an opt-in D3D9/10/11 -> Vulkan layer), and what a deeper Vulkan path would take: User 2026-12-04: could bfo intercept the graphics API and support Vulkan? DXVK (zlib licence, MIT-compatible with its notice) translates D3D9 / 10 / 11 to Vulkan as drop-in DLLs beside the exe; Proton already runs ... |  |  |
| BF43-BOT-02 | bfo | navai | Per-map learning for BF1943 bots (landing zones, AA danger, craft stuck spots) on causeway data: Phoenix-style statistics (facts and ideas only): landing-zone and AA danger, plane-loss cells, craft stuck spots, faded on load; stored on causeway nav nodes / tiles (not .hpd or side-file nodes), read by Nemesis as ... | BF43-LIVE-02, CW13 | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| BOT-31 | nemesis, causeway, bfo | navai | Learn from the human's own play (Drivatar idea): record routes, engagement ranges, aggression and kit use to seed bot personalities or tune difficulty: Forza Drivatar's idea, done as parameter learning for the existing systems (BOT-19 traits, BOT-20 aim, BOT-26 difficulty), not neural networks: small, local, explainable, deterministic. Optional 'squadmates who play ... |  |  |
| BOT-32 | nemesis, causeway, bfo | navai | The team commander as an honest match-pacing director: nemesis's simulated commander (not a bot or player) shapes its own team's tempo: regroup and push in waves, Rush defenders surge when an M-COM is armed, quiet lulls: User 2026-12-06: the team commander, simulated in nemesis itself (strategic.rs Theatre Commander), acts as the match pacing director (Left 4 Dead AI Director idea). It only knows what its team knows (BOT-28 reports ... |  |  |
| BOT-33 | nemesis, causeway, bfo | navai | Camouflage and lighting in spotting: visibility depends on uniform-background contrast, shadow / light level and motion, with weaker peripheral vision (ARMA 3, The Last of Us): Extends BOT-17's detection meter. Matters most in BF1943's jungles and BFBC2's snow and night-ish maps. Standing rule (user 2026-12-06): bot skill varies but is never perfect: no aimbot accuracy, no omniscience ... |  |  |
| BF43-FIX-07 | bfo | pacific | BF1943 Pacific kit set: the deploy screen stays BF1943's 3-card igm_mp_cq with blank cards (deploy1943 replaces only Menu/igm_mp): BF43-LIVE-03 (movie_probe): BF1943's HUD (hud_root_cq) loads the deploy movie igm_mp_cq by name, but deploy1943 (BF43-SETUP-03) swaps only Menu/igm_mp, so with --kitset bf1943-pacific the player sees 3 blank cards ... |  |  |
| BF43-SETUP-03 | bfo | pacific | BF1943: keep the Pacific War kit set assemblable and installable by Setup (bf1943_pacific.kits beside Vanilla's): User 2026-12-04: with Pacific War retired and BF1943 Vanilla's kit set written by era-tags (BF43-FIX-03), the Pacific War's 4 BFBC2-style kits (KIT_ASSAULT/ENGINEER/MEDIC/RECON_NAM, BFBC2-donor weapons) must still be ... |  |  |
| BF43-PORT-06 | bfo | pacific | BF1943+: deferred extra content (glTF BAR / Type 99, Type 38 Arisaka, bazooka, destroyer fire support, US battle chatter, kit unlock polish): BF1943+ items (moved from the retired Pacific War side project; OPFOR's install test bed dropped 2026-12-02): free BAR / Type 99 glTF models, Type 38 Arisaka, bazooka rendering (G23), destroyer fire support, US ... | BF43-SETUP-01 | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| BF43-ERA-02 | bfo, xenolith | pacific | BF1943+ as its own era (bf1943plus): an overlay on Vanilla with its own module, recipes, kits, career, launcher / Hub entry and server-browser listing; shares unchanged bundles with Vanilla by hash: User ruling (2026-12-07): BF1943+ becomes its own separate era instead of a kit-set switch inside BF1943. For v1, the bf1943 era is Vanilla only; later, bf1943plus is an overlay era on Vanilla (shares unchanged ... |  |  |
| RE-05 | private, suite | re | Static x64 recompilation of BFBC2Game.exe: Readable, modifiable, private; an end-user replay tool; no EA-derived code distributed. User 2026-12-04: confirmed long term. |  |  |
| NAV-07 | causeway, bfo | navai | Onslaught without the DLC: path data for DICE's stock enemies from causeway (in the form their AI reads): ONS-PORT-04: without the Xbox DLC the four Onslaught levels have no .hpd, so the stock enemies cannot navigate; the user chose to wait for causeway rather than bake with the retiring NavKit. NAV-02's rule stays: with ... |  |  |
| ONS-PORT-06 | bfo | onslaught | Onslaught 'PC assets edition' without the Xbox DLC: recipes only, labelled gaps, PBL for the Mark V: The user (2026-12-04): recipes could recreate Onslaught without the hard-to-find DLC file, shipping no assets. ONS-PORT-04 measured 97.5-99.9 % reach by instance; the gaps: path data (NAV-07), 4 music stingers ... | ONS-PORT-01, NAV-07 |  |

## On hold (7)

| Task | Repositories | Category | What | Owner / after | Links |
|---|---|---|---|---|---|
| ONS-MENU-01 | bfo | onslaught | Original Xbox Onslaught front end, host answering startPeerHostedGame: The original Xbox Onslaught front end with the host answering startPeerHostedGame, done with the faithful Onslaught port; hours a placeholder. Folded into MENU-12 (2026-12-05): Onslaught's Xbox front end is BFBC2's ... |  |  |
| LIVE-01 | bfo | shaders | In-game render pass: the audits' in-game-only items on BFBC1 and BF1943 (live): The items only a live game can verify: 11 from AUD-BC1 (emitters, real shadows, WorldRenderSettings fog / exposure, Gunrack scene, 3D minimap, water and refused patches after RX-BC1-1/2, SP terrains, skinned ... |  |  |
| BC2-LIVE-01 | suite, bfo | editor | The first in-game test of an exported Aurora level: Waits for in-game tests. Includes the first in-game test of any exported level (OPFOR, raised 2026-11-19). OPFOR's 2026-11-05 hold (no Aurora reuse until a full map editor) was lifted by the 2026-11-16 editor ruling. ... |  |  |
| REL-01 | suite | release | The full suite release: The final suite task; ask the user before starting; ships without tests, with the IN1 diagnostics. |  |  |
| LIVE-02 | bfo, suite | tooling | In-game tests and playthroughs (the suite's playtest backlog): Paused 2026-11-20; approved verification runs only. Consolidated playtest backlog (spec-task-notes.md): terrain_edit section 5 (E5/E7/TG), E4 gameplay edits, SPG2-rest7 probes, stock-MP AI playtest & experiment 0 ... |  | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| REL-02 | bfo | release | Licensing fixes, deferred to the very end: persistence.rs grants, the promo bits, the Vietnam opt-in gate on 0x75FCC9, the 0x75FE35 redeem popup (B3, B4, MV0 rank 2); not until the user asks. |  |  |
| CI-32BIT1 | bfo, nemesis | tooling | 32-bit CI: i686 tests for opfor-host and opfor-bots and a nemesis i686 job; bfo rustfmt at width 120 and a gating fmt step; game-data tests behind BFO_ROOT: The CI test audit's CI-32BIT1 item (_rounds/ci-32bit1/results.json). nemesis: the i686 job, merged (bed48a5). bfo branch ci-32bit1 (6acbb8e: rustfmt.toml max_width 120 and cargo fmt over the workspace, 151 files ... | LIVE-TRAIN-5 |  |

## Done (711)

Most recent first.

| Task | Done | Version | Repositories | What | Evidence |
|---|---|---|---|---|---|
| TEST-PRUNE2 | 2026-12-11 | 0.40.0 | suite, xenolith, bfo, nemesis | Prune the dead and duplicated tests the CI test audit found; the game tier green again |  |
| SUITE-CW-PIN | 2026-12-11 | 0.40.0 | suite | bc2-causeway pins causeway fda5bf7, the revision battlefield-opfor uses (was d825101) |  |
| REPO-04 | 2026-12-11 | 0.40.0 | suite | Retire bf1943-tool-suite: switch the suite's bf1943import to the Rust FbRB reader, prove nothing else needs it, then delete the local folder |  |
| REGISTRY-SPLIT | 2026-12-11 | 0.40.0 | suite | Split the task registry into one file per lane (tasks/registry/<lane>.toml), each under 1 MB | `<suite>/rust/BENCHMARKS.md` "REGISTRY-SPLIT" |
| HK-REG | 2026-12-11 | 0.40.0 | suite, bfo | Housekeeping items 1 and 9: the task registry in line with the handoff of 2026-12-07 to 2026-12-11, the MOD-DEV-1 citations re-pointed to opfor-bots, the generated trackers name tasks/registry/ |  |
| CI-TEST-AUDIT | 2026-12-11 |  | all | Audit every repository's CI and tests: dead, duplicated, skipped and missing tests, CI time; follow-up rounds and rulings |  |
| CI-FAST1 | 2026-12-11 | 0.40.0 | suite, causeway, xenolith | Faster CI with the same checks: suite, causeway, xenolith |  |
| BOT-CONTRACT1 | 2026-12-11 |  | nemesis, causeway, bfo | Bot contract tests: a NavWorld conformance suite in nemesis run by causeway, a nemesis state-hash ratchet, the bake format checked between the suite's baker pin and bfo's runtime pin |  |
| SHD-01 | 2026-12-07 |  | xenolith | Translated emitter shaders: feed the real vertex-shadow factor per API, read PC linear depth, drop invScreenSize, fix Wake's Dx9 emitter VS (BFBC1 and BF1943) |  |
| BF43-PORT-11 | 2026-12-07 |  | xenolith, bfo | BF1943 fresh install, producers P3: pictures (254, loading pictures), needs the meshview renderer |  |
| BF43-PORT-10 | 2026-12-07 |  | xenolith, bfo | BF1943 fresh install, producers P2: voice-over (1,912 entries) |  |
| BF43-PORT-09 | 2026-12-07 |  | xenolith, bfo | BF1943 fresh install, producers P1: small shared pieces (menu and loading music, game tips, stings, terrain, UI) |  |
| BF43-FIX-12 | 2026-12-07 |  | bfo, xenolith | BF1943 Corsair: the propeller renders as a black square with yellow blades, and the plane ignores throttle on the carrier deck in the dev harness (so the bomb drop cannot be reached) |  |
| SETUP-09 | 2026-12-06 |  | bfo | Installed opfor-cli is stale (Dec 3) and silently ignores --kitset, so Setup's BF1943+ switch cannot stamp the Pacific kit set; unknown options must also fail loudly |  |
| SETUP-08 | 2026-12-06 |  | bfo | Install order: gm3-data must run after era-ui-input-parity, which otherwise drops the GM3 entries |  |
| SETUP-07 | 2026-12-06 |  | bfo | Setup runs every install step a working game needs, in order: opfor-cli input-maps (without it no pad bindings are written and the soldier never moves), and bfbc1-era-ui after era-tags --era bf1943 (otherwise it goes stale) |  |
| LIVE-CAP-01 | 2026-12-06 |  | bfo | Game-window-only screenshots for unattended live rounds: the host saves its own back buffer on request (no desktop grabs, no white PrintWindow frames) |  |
| HOST-11 | 2026-12-06 |  | bfo | The 32-bit host image ends about 16 KB short of 0x00400000 (the game's base): shrink or relocate it so it cannot collide |  |
| HOST-02 | 2026-12-06 |  | bfo | No controller can play any era: an XInput (and Sony-translated) pad read feeding the game, plus per-era pad bindings written at first run |  |
| DEV-IDLE-01 | 2026-12-06 |  | bfo | [dev] idle_kick_off does nothing in BFBC2: unattended matches return to the menu about 5 minutes after the match starts |  |
| BOT-43 | 2026-12-06 |  | bfo, nemesis | Bots spawn with a shotgun (USAS-12 Slug) instead of their kit's weapon: the game's spawn variant pass overwrites the bot's selection because bot soldiers have no unlock owner; plus one MP_005 squad flipping between defending flag 1 and attacking flag 5 every 21-38 s |  |
| BOT-42 | 2026-12-06 |  | bfo, nemesis | Bot ammo per era and order churn: BFBC1 primaries all read 6 rounds x 6 magazines (check the read), BF1943 kits read limited ammo with no sidearm so dry bots stay dry until death, and some MP_005 squads swap between two flags at the 20 s hysteresis cadence |  |
| BOT-41 | 2026-12-06 |  | nemesis, bfo | A squad's orders alternate between two flags about every second, so it dithers instead of moving |  |
| BOT-40 | 2026-12-06 |  | bfo, nemesis | Bots fire without killing: on Wake fights at 40-80 m never kill (1 kill in 32 min, every kill in all eras at 43 m or less, median 14 m), and after about 3 min on Harbour bots shoot at 13-15 m in the open without kills (likely empty magazines; the host cannot read ammo) |  |
| BOT-39 | 2026-12-06 |  | bfo | BF1943 and BFBC1 bots spawn but are not seen fighting: no deaths, respawns or flag changes in 4-6 minutes on Wake and Harbour; the per-death combat log is BFBC2-only |  |
| BOT-38 | 2026-12-06 |  | bfo | BFBC2 bots barely fight, and Rush attackers mostly kill themselves: 1 death in 8 minutes of MP_005 Conquest with 16 bots (tickets 250/250), and 23 of 27 Rush deaths self-inflicted |  |
| BOT-37 | 2026-12-06 |  | bfo | Bots follow the commander's objective plan in OPFOR: replace the host's pick_objective_fb (3 nearest objectives by entity index) with the commander's assignments, track live flag ownership, and find where an M-COM's armed state lives |  |
| BOT-36 | 2026-12-06 |  | bfo | Host feeds the commander the match state: bump battlefield-opfor's nemesis pin to a553f17+ and report tickets, time left, flags held and M-COM / crate charges per era through set_mode_state |  |
| BOT-35 | 2026-12-06 |  | nemesis, bfo | Commander upgrade: nemesis's team commander allocates squads by estimated force ratio, keeps and commits a reserve, knows tickets / time / mode state, and varies order priority and risk with the situation |  |
| BOT-16 | 2026-12-06 |  | nemesis, bfo | Bot vehicle follow-ups from BOT-LIVE1: turrets never turn, passenger seats 2 / 3 refused, bots rarely choose vehicles, human seat takeover and squad-menu orders unproven live |  |
| BF43-UI-02 | 2026-12-06 |  | bfo | BF1943+ deploy and HUD: kit weapon pictures draw as white boxes, and an unidentified green list panel shows at the right of the spawned HUD |  |
| BF43-FIX-11 | 2026-12-06 |  | bfo | BF1943+ cannot spawn: the deploy screen's kit weapon slots render empty, no pad or key input spawns, and the dev auto-deploy never fires (its resends setting) |  |
| BF43-FIX-10 | 2026-12-06 |  | bfo, xenolith | BF1943+ crashes loading every level, and entering a Corsair on Wake crashes, at 0x01305620 (a small function called from a recursive tree walk 0x0130E4D0 -> 0x012F9AA0; Coral Sea at 0x012F9CF2 in the same chain) |  |
| BF43-FIX-09 | 2026-12-06 |  | xenolith, bfo | BF1943 Zero and Corsair cannot drop bombs: the converted bomb firings have no input action (EiaUndefined) for humans or bots |  |
| BF43-FIX-05 | 2026-12-06 |  | bfo | BF1943 Vanilla installs stand-in weapons (expack, wrench, k98) and possibly BFBC2-balanced rebuild blueprints: Vanilla must use BF1943's own weapons and gadgets |  |
| BF43-BOT-03 | 2026-12-06 |  | bfo | BF1943 bots never spawn: on Wake 0 of 12 bots, and the host never reaches the spawn call (no retry lines) |  |
| BC1-BOT-02 | 2026-12-06 |  | bfo | BFBC1 bots never use the 5th kit: bot_roster::preferred_kit_index maps roles only to kits 0-3 |  |
| BC1-BOT-01 | 2026-12-06 |  | bfo, nemesis, causeway | BFBC1 bots: Nemesis on causeway on every BFBC1 multiplayer map, with its 5 kits and its vehicles |  |
| APT-REPORT-01 | 2026-12-06 |  | bfo, xenolith | Re-port every console APT movie with xenolith 20036d4's static-text fix: BFBC1's movies and mainmenu-bf1943-x360, bump bfo's xenolith pin, then remove bfo's fix_apt_stext_endian (it patches them wrongly) |  |
| NET-01 | 2026-12-05 |  | bfo | OPFOREngine never triggers the Windows Firewall prompt: find the socket that gets past the offline network guard and close the gap at the guard |  |
| MENU-06 | 2026-12-05 |  | bfo | A real mouse pointer in the console-ported menus (BFBC1, BF1943, Onslaught's Xbox front end): hover focuses the item under the cursor, click activates it |  |
| CUR-01 | 2026-12-05 |  | bfo | Per-era menu cursors from BFBC2's own cursor: BFBC2 / Vietnam / Onslaught unchanged, BF1943 white with a green interior, BFBC1 black and white |  |
| BOT-10 | 2026-12-05 |  | bfo | Bots pick kit index 3 in eras with 3 kits: clamp the bot kit choice to the era's kit set |  |
| BOT-07 | 2026-12-05 |  | bfo, nemesis | Bots cannot get into vehicles: find how a server-side player enters a seat (pulsing ChangeVehicle never seats a virtual bot) |  |
| BF43-FIX-04 | 2026-12-05 |  | bfo | BF1943: the in-process server refuses every spawn request (all kits, all spawn points, all four levels) |  |
| BC1-FIX-08 | 2026-12-05 |  | xenolith, bfo | BFBC1: remaining crashes after BC1-LIVE-04 (SP staticCullMerge, audio 0x130F120, SP_03 0xF2F6D4, Ignition D2 null mesh LOD) + bfo xenolith pin to ab603f3 |  |
| BC1-FIX-06 | 2026-12-05 |  | bfo, xenolith | BFBC1 campaign: all 7 SP levels crash during load reading null+0x24 (eip 0x58FA09 on SP_01/02/03/07, 0x5AC4DD on SP_05/06/08) |  |
| BC1-FIX-05 | 2026-12-05 |  | bfo | BFBC1: crash after spawning on MP_Harbour_Day1 (eip 0x7A957B, read of +0xC through a null object) |  |
| TOOL-12 | 2026-12-04 | 0.40.0 | suite | dbxedit_parity: 194 graft answers on MP_005SR differ from DbxEditGUI's recorded ones | `<suite>/rust/BENCHMARKS.md` "TOOL-12" |
| TOOL-03 | 2026-12-04 | 0.40.0 | suite | bc2-render: emitter / particle renderer for offline emitter checks |  |
| TOOL-01 | 2026-12-04 |  | suite | bc2-render draws the sky: volumetric cloud constants fed from the level's DynamicCloudLayerData, as the PC engine does |  |
| TEST-PRUNE1 | 2026-12-04 | 0.39.0 | suite, xenolith, bfo | Prune the tests that slow the suite down: duplicates, screenshot-only tests, the kill sweeps run side by side |  |
| RX-TOOLS-1 | 2026-12-04 | 0.40.0 | suite, xenolith | Render QA on bfo's install: bc2-render loads bfo modules, SP terrains, placements; renderqa / shaderdb / coverage fixes |  |
| RX-BF43-7 | 2026-12-04 |  | bfo | BF1943: 32 DICE textures missing from the WW2 level stack (hedgehogs black) |  |
| RX-BF43-5 | 2026-12-04 |  | xenolith | BF1943 weapons translated mode: M1 Garand 3p family pass 5 vs pass 0; non-BF1943 weapons native on the BFBC2 shader |  |
| RX-BF43-4 | 2026-12-04 |  | xenolith | BF1943 matched donors: DragonTeeth, Pillbox, WallWooden, House_06 bricks, ConcreteShard, Coral boulders |  |
| RX-BF43-2 | 2026-12-04 |  | xenolith, suite | BF1943 engine-contract systems: translate its own 12 emitter programs, WaterOcean and 3 weather Environment programs |  |
| RX-BC1-9 | 2026-12-04 |  | xenolith | BFBC1 WorldRenderSettings: translate BFBC1's own values (undo xenolith cf7d1ea's silent PC defaults) |  |
| RX-BC1-3 | 2026-12-04 |  | xenolith, bfo | BFBC1 emitters: translate BFBC1's own emitter VTex by default (12 Systems/Emitter entries ship mixed) |  |
| RX-BC1-2 | 2026-12-04 |  | xenolith, bfo | BFBC1 water and undergrowth-cache system entries missing on every level and API |  |
| RX-BC1-1 | 2026-12-04 |  | xenolith, bfo | BFBC1 terrain holes: translated patch VS reads TEXCOORD2 per-instance from stream 2 (9 levels, Dx10/11) |  |
| REPO-01 | 2026-12-04 | 0.40.0 | suite | Point the OPFOR-only game-tier tests at battlefield-opfor or a retail install so they run again |  |
| ONS-PORT-04 | 2026-12-04 |  | bfo, xenolith | Onslaught method study: recipe on a copied PC level vs a full port of the Xbox level, decided per level by evidence |  |
| INSP-ONS1 | 2026-12-04 | 0.40.0 | suite | Re-record the map inspector's ons_mp_004 reference on the current Onslaught port (7,100 recorded vs 6,575 now) and compare it again in inspector_parity |  |
| CW9 | 2026-12-04 |  | causeway | causeway: the multimodal planner - transition nodes (board, dismount, beach, dock, take-off, land, parachute, ladder, breach), seat reservations, time-aware legs, replanning |  |
| CW7 | 2026-12-04 |  | causeway, suite | causeway: boats - water layer from the WaterMesh with draft and waterline collision, beach / dock transitions |  |
| CW14 | 2026-12-04 | 0.40.0 | suite, causeway | causeway validation gates: botmeasure on causeway for all 73 levels, routes vs NavKit and DICE, multimodal scenarios, perf and determinism ratchet |  |
| CW12 | 2026-12-04 |  | causeway | causeway + nemesis: NavWorld trait (a nemesis round, the user's repo), causeway-nemesis bridge, leg executor, nav events in replays |  |
| CW11 | 2026-12-04 |  | causeway | causeway: tactical layer - cover points, visibility clusters, exposure, role-scored vantage points and baked spawn-to-objective lanes, destruction-aware |  |
| BOT-01 | 2026-12-04 |  | bfo, nemesis, causeway | Bots move on battlefield-opfor: Nemesis emits movement and asks causeway for paths; EntryInputState reaches the soldier; MP_012GR score-award crash diagnosed |  |
| BFO-DATA6 | 2026-12-04 | 0.39.0 | suite, bfo | Docs: NavKit QUICKSTART, the editor's README / EDITOR_ARCHITECTURE, bfo README on bfo + the data root |  |
| BFO-DATA5 | 2026-12-04 |  | xenolith | xenolith: the shader ratchet and corpus tests off OPFOR's paths |  |
| BFO-DATA4 | 2026-12-04 | 0.39.0 | suite, bfo | The other NavKit / nav / harness / stockmp tools on game_dir / work_dir, --opfor renamed --root |  |
| BFO-DATA3 | 2026-12-04 | 0.39.0 | suite | spec: re-cite the ~1,300 opfor: citations that resolve to the OPFOR checkout |  |
| BFO-DATA2 | 2026-12-04 | 0.40.0 | suite, OPFOR | Move the data that only OPFOR has into the data root (navsample, Onslaught builds, Napisal backup, the WW2 oracle) |  |
| BFO-DATA1 | 2026-12-04 | 0.39.0 | suite | battlefield-opfor and the suite's tools independent of Project OPFOR: prepared levels from bfo into the data root |  |
| BF43-FIX-03 | 2026-12-04 |  | bfo | BF1943: no spawn - kit selection sends selectKit('undefined') after the levels load |  |
| BF43-FIX-01 | 2026-12-04 |  | bfo | BF1943: every level crashes 2 s into the load at 0x980480 after the host reports engine mode 2 |  |
| BC1-SHD-04 | 2026-12-04 |  | xenolith | BFBC1 Dx9 donors: MatMask (41), UgMask (16), Lotus_01, Smallstones, Debug entries |  |
| BC1-MENU-01 | 2026-12-04 |  | bfo | BFBC1: no menu route into a Gold Rush match (quick match starts SP_01) |  |
| BC1-FIX-02 | 2026-12-04 |  | bfo, xenolith | BFBC1: game-thread freeze in the frame-job wait 0xA351A0 within about a minute |  |
| BC1-FIX-01 | 2026-12-04 |  | bfo, xenolith | BFBC1: deploying from kit selection crashes (0x41B8B0 from 0x776A8C) or freezes on all 8 Gold Rush maps |  |
| VR4 | 2026-12-03 |  | bfo | VR4: live RenderDoc run on every BFBC1 and BF1943 level and menu (2026-12-03) |  |
| TOOLS-RS1 | 2026-12-03 | 0.39.0 | suite | Rust replacements for the retired tasks/build.py, spec/trace.py and run_tests.py | `<suite>/rust/BENCHMARKS.md` "TOOLS-RS1" |
| SPEC-CITES1 | 2026-12-03 |  | suite | The specification's citations of files deleted with the suite's Python (about 1,400), so bc2tools spec --check passes |  |
| NAV-HPD-FIX | 2026-12-03 |  | bfo | Nemesis bots plan on the level's pathdata.hpd route graph at real heights when no side file exists |  |
| CW8B | 2026-12-03 |  | causeway | causeway: hybrid helicopter flight - transit height where safe, nap-of-the-earth only inside threat zones, graded by danger, refined while flying |  |
| CW8 | 2026-12-03 |  | causeway | causeway: air - 2.5-D flight floor field, helicopter A* on altitude bands, Dubins-airplane for fixed wing, take-off / landing lanes, parachute links |  |
| CW6 | 2026-12-03 |  | causeway | causeway: ground vehicles - lattice hybrid A* (Rust port of the user's rsnvhybrid) with Reeds-Shepp expansion in a navmesh corridor, speed profiles |  |
| CW5 | 2026-12-03 |  | causeway | causeway: dynamic layer - part-tagged tile cache, PartState / collapse / blocker events, budgeted tile rebuilds, breach links |  |
| CW4 | 2026-12-03 | 0.39.0 | suite, causeway | bc2-causeway: the BFBC2 adapter (level -> source scene: collision, parts and states, terrain, water, ladders, vehicle seats, spawns) and the bake command |  |
| CW3 | 2026-12-03 |  | causeway | causeway: run-time queries (tile mesh, BV tree, A* + funnel, nearest, raycast) and HPA* over tile portals |  |
| CW2 | 2026-12-03 |  | causeway | causeway: ground voxel pipeline per agent class (rasterise, filters, compact, erode, regions, contours, polys, detail, tiles) |  |
| CW10 | 2026-12-03 |  | causeway | causeway: steering - ORCA with navmesh edges for infantry, pure pursuit / Stanley for vehicles and boats, trajectory tracking for aircraft |  |
| CW1 | 2026-12-03 |  | causeway | causeway: workspace, .cwscene / .cwnav containers, synthetic corpus, golden ratchet, i686 build |  |
| CW0 | 2026-12-03 |  | causeway | causeway: design and feasibility of a new navmesh tool, and the nemesis integration (design docs in the causeway repo) |  |
| CW-RE2 | 2026-12-03 |  | causeway, suite, private | DICE vehicle physics for causeway: turning radius, top speed, acceleration, braking, reverse and input response per BFBC2 vehicle |  |
| CW-RE1 | 2026-12-03 |  | bfo, private | Destruction at run time, statically: the part-state change site and whether craters deform collision |  |
| XM9-XM11 | 2026-12-02 |  | suite, bfo, OPFOR, xenolith | The suite stops locating OPFOR, bfo builds from the ports, OPFOR retired |  |
| WW2B5 | 2026-12-02 |  | bfo | Setup wiring: reassemble the assets, run xenolith ports/bf1943 ww2, install through the ledger, verify |  |
| WW2B4 | 2026-12-02 |  | bfo | Setup: the Pacific War opt-out UI, presence checks, ledger records for the module and cache writes, uninstall |  |
| WW2-OPTOUT | 2026-12-02 |  | bfo | WW2 (Pacific War) opt-out in battlefield-opfor's installers |  |
| VR4-ERA-SCR | 2026-12-02 |  | bfo | Live smoke verification of ERA-TAGS + SCR7a/SCR8a/b across BFBC1 SP, BFBC1 MP, and BF1943 |  |
| VR3 | 2026-12-02 |  | bfo | The next verification run: BFBC1 / BF1943 level loads after FIX6, CV1 and CV2 (an approved live run) |  |
| UI7 | 2026-12-02 |  | bfo | Console / PC menu variants by input device (extern.opforDevice and its event) |  |
| TK0 | 2026-12-02 |  | suite, bfo | The progress trackers as one generated system: the task registry, its generator and check |  |
| SETUP-R1 | 2026-12-02 |  | bfo | Hub mod tracker with toggles and visible mod state; Setup repair and uninstall |  |
| PAC-SYSTEMS-BFO | 2026-12-02 |  | bfo | The Pacific War systems' DLL parts carried over to battlefield-opfor's host (DMZ, repair stations, Air Superiority, landing gear, loading, VO) |  |
| PAC-AWARDS | 2026-12-02 |  | bfo, OPFOR | The Pacific War career and awards | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| NAV-SETUP1 | 2026-12-02 |  | bfo | Setup's NavKit stage: per installed MP level per enabled era, input-hash cache, background, resumable, ledger |  |
| MV0-15 | 2026-12-02 |  | bfo, OPFOR | Behaviour tests on battlefield-opfor's Rust host (the C++ test port dropped); the docs condensed |  |
| MV0-13 | 2026-12-02 |  | bfo, suite | Dev and research hooks; testrun and the crash reader retargeted at bfo |  |
| MV0-12 | 2026-12-02 |  | bfo, suite | The map-editor export install in battlefield-opfor |  |
| MV0-11 | 2026-12-02 |  | bfo | Persistence hardening |  |
| JS0-actions | 2026-12-02 |  | all | JS0's clean-up actions |  |
| INP0-INP6 | 2026-12-02 |  | bfo, OPFOR | Controller and keyboard / mouse input for every era |  |
| HK2 | 2026-12-02 |  | bfo | Host moves and replacements |  |
| DL1 | 2026-12-02 |  | suite, bfo, xenolith | The GUIs brought in line with the design tokens |  |
| CUI2 | 2026-12-02 |  | bfo | HUD key names on device change (INP2 slice) |  |
| CUI1 | 2026-12-02 |  | bfo | extern.opforDevice and the live device switch of the stock PC glyph / prompt set (UI7 slice) |  |
| CUI-PS | 2026-12-02 |  | bfo | PlayStation pad support: detect DualShock 3/4 and DualSense, pad input, Ps3 art |  |
| CLI-RENAME | 2026-12-02 |  | suite, OPFOR, bfo, xenolith | The suite's CLI binary bfbc2.exe renamed to bc2tools.exe, with a forwarding bfbc2.exe shim for one release |  |
| CL-DEVNOTES | 2026-12-02 |  | OPFOR, private | Move OPFOR's DEVELOPMENT_NOTES to the private repository after OR13 |  |
| BOT-SETUP1 | 2026-12-02 |  | bfo | Setup's bots stage: suite stockmp generate / build / validate / install per level into the era's overlay |  |
| BC1-DICE | 2026-12-02 |  | bfo, xenolith | Prove the BFBC1 conversion against DICE's own PC versions of shared assets |  |
| AIS-rest2-RE9 | 2026-12-02 |  | suite | Award listeners and the career save | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE8 | 2026-12-02 |  | suite | The combat fire path | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE7 | 2026-12-02 |  | suite | The soldier interface's state bits | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE5 | 2026-12-02 |  | suite | The order and squad runtime beyond IssueOrder | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| AIS-rest2-RE4 | 2026-12-02 |  | suite | The bot's unnamed parts | [spec-task-notes.md](../tasks/spec-task-notes.md) |
| XM8 | 2026-12-01 |  | xenolith, suite | The BFBC1 upgraders and a versioned CLI contract in xenolith |  |
| XM7 | 2026-12-01 |  | xenolith, suite | WW2 level build, install closure, shared bundles and registration from the suite's ww2build Rust into xenolith ports/bf1943 |  |
| XM6 | 2026-12-01 |  | xenolith, suite | Move the suite's Onslaught install (stages 1-14, audit, Napisal fixes, driver) into xenolith ports/bfbc2-console with OR13's oracles |  |
| WW2-SEA1 | 2026-12-01 |  | suite | Boat worlds in Rust: LCVP / PBL / PWC water meshes with cradle, beach and dock transfers | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-NAV1 | 2026-12-01 |  | suite | WW2 soldier worlds for bots: decks, AA platforms, PathfindingTypes and SectorOffsets | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-GND1 | 2026-12-01 |  | suite | Kynapse vehicle worlds for WW2 ground vehicles (DICE driver) | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-AIR1 | 2026-12-01 |  | suite | Air worlds in Rust: altitude floor, cruise surface, take-off lanes, parachute drops | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| WW2-AIKITS | 2026-12-01 |  | suite, bfo | The AI toolkit's WW2 mode: no modern kits on WW2 levels | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| UI3D-SPEC | 2026-12-01 |  | suite | A spec chapter for the UI 3D scenes |  |
| TEX-L8 | 2026-12-01 |  | bfo, OPFOR | Wake reinstalled from the WW2 pipeline's current build (17 L8 tails unpadded, 8 orphaned short-name tinted bakes) |  |
| TERR-BC1 | 2026-12-01 |  | suite, xenolith | BFBC1 height-field headers and 512-sample tiles in the spec; console platform detection |  |
| SETUP-ONS1 | 2026-12-01 |  | bfo | Setup: the Onslaught step and its preflight inputs (Update #3, Linux levels, Napisal install / backup) |  |
| SCR9c | 2026-12-01 |  | xenolith | SC1-rest: X4510, 107 + 8 patches compiled, mask atlas render QA |  |
| SCR9b | 2026-12-01 |  | xenolith | SC1-rest: X4510, part 2 |  |
| SCR9a | 2026-12-01 |  | xenolith | SC1-rest: X4510 >16 samplers, the DICE-evidenced Dx9 reduction or two-pass split (needs the user's ruling), part 1 |  |
| SCR8b | 2026-12-01 |  | xenolith | SC1-rest: X4505, lower-opt retry + the 65 patches compiled |  |
| SCR8a | 2026-12-01 |  | xenolith | SC1-rest: X4505 temporaries, sequential per-layer blocks |  |
| SCR6c | 2026-12-01 |  | xenolith | SC1-rest: KEEP_DONOR's rotor and propeller entries translated (shader-100 ruling) |  |
| SCR6b | 2026-12-01 |  | xenolith | SC1-rest: BF1943-only glass, part 2 + render QA |  |
| SCR5b | 2026-12-01 |  | xenolith | SC1-rest: sibling-entry fallback for Dx9 names missing from the Xbox database |  |
| SCR10 | 2026-12-01 |  | xenolith | SC1-rest: the Mark V's own Xbox programs translated |  |
| SC1b-3 | 2026-12-01 |  | xenolith, suite | SC1b-3: the console Onslaught levels' shader state, from suite main after OR13 |  |
| PX7 | 2026-12-01 |  | suite | The baselines: functionality, performance, accuracy / parity; bfbc2 baseline |  |
| PX6 | 2026-12-01 |  | suite, OPFOR | The Python exit, part 6: the plumbing, then every .py deleted |  |
| PX5 | 2026-12-01 |  | suite | The Python exit, part 5: tests in Rust with the synthetic corpus |  |
| PX4 | 2026-12-01 |  | suite | The Python exit, part 4: PY1 (every bc2-pyrt use replaced, 58 twins retired) |  |
| PX3 | 2026-12-01 |  | suite | The Python exit, part 3: the 'stays Python' files reversed |  |
| PX2 | 2026-12-01 |  | suite | The Python exit, part 2: every 'partly' file finished |  |
| PX1 | 2026-12-01 |  | suite | The Python exit, part 1: OR16-rest (navregress, harness libraries, dbxparitylib, NavKit diagnostics, hpdview) |  |
| OPFOR-CONTENT | 2026-12-01 |  | OPFOR, xenolith | OPFOR's carried content defects |  |
| ONS-SIGN1 | 2026-12-01 |  | xenolith | Road signs at 0x98BD6E: a PC vertex-layout program for the sign parts instead of leaving the 40 km/h sign out |  |
| ONS-SH1 | 2026-12-01 |  | xenolith, bfo | Translate the console Onslaught levels' shaders instead of merging donor programs (shader-100 ruling) |  |
| ONS-M1 | 2026-12-01 |  | bfo | Onslaught front end now: DICE PC menus plus a host-fed Onslaught page |  |
| NKM0-NKMn | 2026-12-01 |  | suite | Kynapse's map builder read in BFBC2Game.exe, then built stage by stage in NavKit |  |
| NAVREGRESS-HELP | 2026-12-01 |  | suite | `navregress --help` starts a full regression instead of printing its usage |  |
| NAV-JOINGAP | 2026-12-01 |  | suite | Spawns and objectives resolved into 3-20 node islands beside the main island (small detailed areas, since KYG-NODE-7 placement) |  |
| MV0-9 | 2026-12-01 |  | bfo, OPFOR | The BFBC2 menu patches, Ad-Hoc / catalogue hooks, the Onslaught menu picture |  |
| MMAP2 | 2026-12-01 |  | bfo | 3D minimap: the other 14 levels |  |
| MMAP1 | 2026-12-01 |  | bfo | 3D minimap: one level |  |
| LS7 | 2026-12-01 |  | bfo | BFBC1 dog tags (then unhidden) |  |
| KB2-KB4 | 2026-12-01 |  | bfo, suite, xenolith | Knowledge base follow-ups after KB1 |  |
| HK0-table | 2026-12-01 |  | suite | HK0's patch-site table (471 records) and its probe spec/probes/patch_sites.py |  |
| GRK4 | 2026-12-01 |  | bfo | Gunrack polish |  |
| GM3 | 2026-12-01 |  | bfo | Each era's complete data set, registered |  |
| GM2 | 2026-12-01 |  | bfo | Native eras' engine patch set in the host, on GM4's host era table |  |
| GM0-rest | 2026-12-01 |  | suite, bfo | What GM0 left: bundle-ref readers, mode-kind virtuals, server mod strings; OPFOR's era HUD / icons; bfo's parser fix |  |
| ERA-TAGS | 2026-12-01 |  | xenolith, suite, bfo | The converters write each level description's real era tag (BC1 / PACIFIC), not the donor's BC2 |  |
| ERA-MODID-ALIGN | 2026-12-01 |  | bfo | Align ModeSpec::matchmaking_mod_id for BFBC1 from BFBC1 to canonical BC1 (ERA-NAT-1) |  |
| EP1-EP4 | 2026-12-01 |  | bfo | Each era's own gameplay data model through engine patching |  |
| DX9-PORT | 2026-12-01 |  | OPFOR, xenolith | The WW2 levels' Dx9 shader port | [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) |
| DOC1-check | 2026-12-01 |  | all | The coordinator's DOC1 merge checks |  |
| CV8d | 2026-12-01 |  | xenolith | BFBC1 HPD: sector/coverage parity with NavKit regen as the fallback oracle |  |
| CV8c | 2026-12-01 |  | xenolith | BFBC1 HPD: all 13 SP files through hpdtool info/roundtrip/meshtrip/hpdcheck |  |
| CV8b | 2026-12-01 |  | xenolith | BFBC1 HPD: InPlace->Runtime converter in hpd.rs |  |
| CV7b | 2026-12-01 |  | suite | Onslaught explosives branch, part 2: guard hit counters (HK1) + offline checks |  |
| CV7a | 2026-12-01 |  | suite | Onslaught explosives branch ported (C2), part 1: entities + slots |  |
| CV6 | 2026-12-01 |  | suite | Onslaught DLPP slots remapped through the GUID-to-slot map (validator 19/19) |  |
| CV12d | 2026-12-01 |  | bfo | Menu UI sound selection RE (static) then BF1943 front-end waves |  |
| CV12b | 2026-12-01 |  | xenolith | BF1943 soldier sound port (Vietnam stand-in out) |  |
| CV10c | 2026-12-01 |  | bfo | Per-era HUD: BF1943 stand-ins, part 2 + offline validator |  |
| CV10b | 2026-12-01 |  | bfo | Per-era HUD: BF1943 stand-ins (U1, U6, U7) to its own data, part 1 |  |
| CUI0 | 2026-12-01 |  | bfo | BFBC2 Xbox controller-look inventory and field compare against the PC (platform_buttons, settings controller pages, HUD layers, safe area) |  |
| CL-ROUNDS | 2026-12-01 |  | all | Delete the round report copies and merged worktrees under _rounds |  |
| CL-OPFOR-WORK | 2026-12-01 |  | OPFOR | Delete OPFOR's stale stage scratch (~27 GB) and the levels cache (~15 GB) after OR13 |  |
| BOTM-AIR | 2026-12-01 |  | suite | botmeasure: air spawns excluded from the ground routes |  |
| BFO-DEFECTS | 2026-12-01 |  | bfo | Open bfo defects no round owns yet |  |
| BC1-RICH-DBX | 2026-12-01 |  | xenolith, bfo | Preserve BFBC1-only AI/SP DBX fields (FightWhileRegrouping, CrouchOnArrival, etc.) via sidecar + host extension |  |
| XM3D | 2026-11-30 |  | bfo | battlefield-opfor's BFBC1 install re-run on the fixed writers |  |
| XM1-FMT | 2026-11-30 |  | bfo | `cargo fmt --all` across battlefield-opfor, as one commit after the open branches merge |  |
| XBM9-EXT | 2026-11-30 |  | bfo | XBM9 extension from the XBM34-0 trace |  |
| XBM9 | 2026-11-30 |  | bfo | (new, both eras) menu and HUD data classes converted at port time |  |
| XBM8 | 2026-11-30 |  | bfo | (new, both eras) HUD data model: console-pull rows from the PC's pushed events |  |
| XBM7 | 2026-11-30 |  | bfo | Keyboard and mouse in the console menus |  |
| XBM6-STATS | 2026-11-30 |  | bfo | BFBC1 persistence and per-era stats |  |
| XBM6-LIVE | 2026-11-30 |  | bfo | XBM6 live run |  |
| XBM6-CUT | 2026-11-30 |  | bfo | BFBC1 cutscene async bundles staged under DICE's PC names |  |
| XBM6-BRIEF | 2026-11-30 |  | bfo | Mission briefing movies via a level-load hook, and credits |  |
| XBM6 | 2026-11-30 |  | bfo | BFBC1's bundle: re-staged from pristine, the campaign flow |  |
| XBM5 | 2026-11-30 |  | bfo | BF1943's Xbox bundle under its own name |  |
| XBM4B | 2026-11-30 |  | bfo | Start routes of the console list pages |  |
| XBM4 | 2026-11-30 |  | bfo | The console list service (includes LS1, the service core) |  |
| XBM3 | 2026-11-30 |  | bfo | The console services that keep state, per era |  |
| XBM2 | 2026-11-30 |  | bfo | (= UI4) one command registry, one value registry, one event sender; era_ui off 0x753540 |  |
| XBM-POLISH | 2026-11-30 |  | bfo | Console menu polish: BFBC1 0x0041B07D caught fault, missing splash/menu loc keys, BF1943 TRIAL EXPIRED badge |  |
| XBM-FONTS | 2026-11-30 |  | bfo | Console menu font rendering for BFBC1 and BF1943 (startup font maps, BorderSize=3, style font override) + fresh-install wiring | [menus-apt.md](../engine/menus-apt.md) |
| UG-LAYOUT | 2026-11-30 |  | xenolith | BFBC1 vertex layouts in DICE's PC form: the stride rule and the instanced undergrowth layouts (AUD-D2, AUD-D3) |  |
| TAG-BACKFILL | 2026-11-30 |  | suite | Tag the suite's versions 0.25.0 to 0.37.0 on their merge commits |  |
| SKIN-REMAP | 2026-11-30 |  | suite | The BF1943 hand-held weapons' remapped bone palettes proven by bone name (AUD-R1) |  |
| SETUP-V1 | 2026-11-30 |  | bfo | Setup: verify-module per era against baselines with allowed deltas |  |
| SETUP-UI1 | 2026-11-30 |  | bfo | Setup GUI: per-era and per-stage toggles, per-step progress, repair / uninstall buttons, the files-it-will-write list |  |
| SETUP-SUITE-CLI | 2026-11-30 |  | bfo, suite | Setup ships and calls a pinned suite bfbc2.exe (NavKit / stockmp / botmeasure) through a versioned contract |  |
| SETUP-SH1 | 2026-11-30 |  | bfo | Setup: wire xenolith's bfbc1 / gunrack / bf1943 shader commands into the steps (replacing the mp_012gr donor append) |  |
| SETUP-P0 | 2026-11-30 |  | bfo, xenolith | Setup: preflight by hash and version, disk / RAM, no silent skips |  |
| SETUP-G3 | 2026-11-30 |  | bfo | Setup: fold the loose fix-up commands into the steps; B36 (Oasis = MP_Ignition_Day1); SectorOffsets for every BFBC1 level |  |
| SETUP-G2 | 2026-11-30 |  | bfo | Setup: manifest writer, cache bootstrap before any port, the Vietnam split and toggle |  |
| SETUP-G1 | 2026-11-30 |  | bfo | Setup: the step-graph runner, the ledger (repair / uninstall / opt-out) and headless `opfor-cli install` |  |
| SCR6a | 2026-11-30 |  | xenolith | SC1-rest: KEEP_DONOR limited to hash-identical DICE parts; BF1943-only glass translated, part 1 |  |
| SCR5a | 2026-11-30 |  | xenolith | SC1-rest: entry matching by material map for ported meshes named after DICE materials |  |
| SCR4a | 2026-11-30 |  | xenolith | SC1-rest: undergrowth instancing-kind key compare (plan.rs byte 4) + validator |  |
| SCR3 | 2026-11-30 |  | xenolith | SC1-rest: meshless billboard entries get DICE's billboard layout |  |
| SCR2 | 2026-11-30 |  | xenolith | SC1-rest: SM3 sampler map from live tfetch samplers (X4509) |  |
| SCR1 | 2026-11-30 |  | xenolith | SC1-rest: full compiler messages in the logs + causes.py buckets on the first error (fixes the unproven X4008 rows) |  |
| NRM-BC3 | 2026-11-30 |  | suite | Texture formats 19 / 20 are BC3, not BC5: every converter, writer and texqa |  |
| NK-PREP-R | 2026-11-30 |  | suite | `navkit prepare` in Rust (NAV-MP1 still runs the Python prepare) |  |
| NAV-ROWGAP | 2026-11-30 |  | suite | levelobjects reads placement transforms from the binary .dbx (the DBX denormal trap) |  |
| NAV-PARITY-RETAKE | 2026-11-30 |  | suite | Re-take the editor's game-tier nav_parity answers |  |
| MMAP0 | 2026-11-30 |  | bfo | 3D minimap static |  |
| LV3 | 2026-11-30 |  | bfo | Appended filters (E4): the dropped commands' buttons, leaderboards and dog tags hidden |  |
| LV2 | 2026-11-30 |  | bfo | The operand patch table (E3) in the rewrite pass |  |
| LV1 | 2026-11-30 |  | bfo | Host answers and command remaps for sign-in and presence (B28) |  |
| LS6 | 2026-11-30 |  | bfo | BFBC1 award import and engine |  |
| LS5 | 2026-11-30 |  | bfo | Per-era careers; BF1943's award grid |  |
| LS3 | 2026-11-30 |  | bfo | BFBC1 saves (B26) |  |
| LS2 | 2026-11-30 |  | bfo | BFBC1 server list |  |
| LOC1 | 2026-11-30 |  | bfo | (new) BF1943 localisation merge |  |
| LEVELFIX-COUNTS | 2026-11-30 |  | bfo | Merge bfo-fix4's and HK1's level-fix counts (274 / 36) |  |
| HK4 | 2026-11-30 |  | bfo | The UI 3D scene glue |  |
| HK3 | 2026-11-30 |  | bfo | The missing hooks for the console menus |  |
| GRK3 | 2026-11-30 |  | bfo | Gunrack host glue and the weapon row |  |
| GRK2 | 2026-11-30 |  | bfo | Gunrack per-scene shaders |  |
| GRK1 | 2026-11-30 |  | bfo | Gunrack meshes and textures |  |
| DP1-rest | 2026-11-30 |  | suite | Remove the old BF1943 path fallback (operation-rising-sun) |  |
| DP1 | 2026-11-30 |  | suite | The data root and BF1943's extracted data out of the retired operation-rising-sun folder |  |
| DC0-cite | 2026-11-30 |  | suite | Fix DC0's two wrong spec citations |  |
| DA0-apply | 2026-11-30 |  | all | The data migration through bfbc2 data apply |  |
| CV8a | 2026-11-30 |  | xenolith | BFBC1 HPD: decode Kynogon InPlace Mesh vs RuntimeMesh layouts against DICE PC HPDs |  |
| CV5c | 2026-11-30 |  | xenolith | BFBC1 Havok sanity guard: record which 5 of 226 hit it, decode, fix the converter |  |
| CV5b | 2026-11-30 |  | xenolith | BFBC1 animation-tree oracle on a BFBC2 Xbox tree whose PC twin DICE ships |  |
| CV5a | 2026-11-30 |  | xenolith | BFBC1 dedup content proof: every removed vehicle/weapon partition field-compared with PC mp_common (BC1-DICE) |  |
| CV4 | 2026-11-30 |  | xenolith | Coverage counts hash-identical DICE twins as native (xenolith coverage.rs) and the tracker reads the same rule; drop the two sourceless boat rows |  |
| CV3 | 2026-11-30 |  | xenolith | BF1943 occluders + irradiance through xenolith's existing converters, MESH_FLAGS re-enabled; hut children source search closed |  |
| CV11b | 2026-11-30 |  | bfo | BF1943-only classes, part 2 + converter stops dropping them |  |
| CV11a | 2026-11-30 |  | bfo | BF1943-only classes (aircraft HUD tracker etc.): registration in the host, part 1 |  |
| CV10a | 2026-11-30 |  | bfo | Per-era HUD: BFBC1 era-1 lookups point at its own hudConfig / icons / GameTips |  |
| CUI-PS3FIX | 2026-11-30 |  | bfo | prompts.rs writes 'PS3' instead of 'Ps3' and the art does not refresh |  |
| CL-JUNC | 2026-11-30 |  | private | Remove the bfbc2-decomp-private junction |  |
| APT-AP1 | 2026-11-30 |  | bfo | addProperty in the PC APT runtime |  |
| bfo-fix4 | 2026-11-29 |  | bfo | battlefield-opfor fix round 4 |  |
| XM5 | 2026-11-29 |  | xenolith, bfo | A ledger, atomic writes and stages in xenolith, adopted by bfo's Setup |  |
| XM4 | 2026-11-29 |  | suite, xenolith | bc2-shader (with SM3) and bc2-xma into xenolith |  |
| XM3C | 2026-11-29 |  | suite, xenolith | The other copied format families into xenolith (XM0's 97-100% copies: PE, wave, audioframe, aimanim, meshdata in x360-frostbite; STFS / XISO, Havok, Granny in platform / middleware) |  |
| XM3B | 2026-11-29 |  | suite, xenolith | The suite on xenolith's frostbite-core by tag: bc2-formats' fbrb / dbx / dbxedit / xmlinst / apt / bigf modules become re-exports |  |
| XM3-BFO | 2026-11-29 |  | bfo | XM3's battlefield-opfor half: opfor-cli on xenolith's frostbite-core |  |
| WW2B3 | 2026-11-29 |  | bfo | opfor-cli verify-module bf1943: per-entry hashes against the split install oracle with allowed deltas |  |
| SC1b-4 | 2026-11-29 |  | xenolith, suite | SC1b-4: the translator's fork pair kept identical (xenolith hlsl.rs and the suite's bc2-shader) |  |
| SC1b-2 | 2026-11-29 |  | xenolith, suite | SC1b-2: BF1943's shaders (Wake and the other levels) on the proven rebuild input |  |
| SC1-SM3 | 2026-11-29 |  | suite, xenolith | Port SC1's SM3 emission back into the suite's bc2-shader |  |
| SC1 | 2026-11-29 |  | bfo, xenolith | Shader coverage round 1 (from CA0's ranking) | [ca0-summary.md](../research/rounds/ca0-summary.md) |
| HK1a-c | 2026-11-29 |  | bfo | Host correctness (HK1a), level-fix mechanics (HK1b), the patch-site table check in bfo CI (HK1c) |  |
| FIX6 | 2026-11-29 |  | bfo | Fixes for VR2's findings: BFBC1 APT movie load crash (V1), BF1943 HUD icon-set null (V3), the exit report, BFBC2 JOIN GAME presence, the crash report |  |
| CV2 | 2026-11-29 |  | bfo | BFBC1 VO streams: referenced-SNS keys and --waves from every bundle under levels/<lv>/ incl. vo/en-00 (B21) |  |
| XM3 | 2026-11-28 | 0.39.0 | suite, xenolith, bfo | bc2-formats into xenolith's frostbite-core, family by family, deleting xenolith's rewrites |  |
| XM2 | 2026-11-28 | 0.39.0 | suite, xenolith | xenolith CI, an MIT-only build, an xma feature in the suite's bc2-convert |  |
| XM1 | 2026-11-28 | 0.39.0 | bfo | bfo hygiene: the lock without the local patch, rust-toolchain / rust-version, launch.ini as a template, CI workflow |  |
| XBM1 | 2026-11-28 | 0.39.0 | bfo | The console-call rewrite pass for the Xbox menus: movie walk, its gate and normalised command lists |  |
| XBM-T0 | 2026-11-28 | 0.39.0 | bfo | The deep trace of the BFBC1 and BF1943 console menus, movie script to PC handler to data source |  |
| WW2B2 | 2026-11-28 | 0.39.0 | bfo | bfo's BF1943 kit_count 4 to match the content and the rulings |  |
| WW2B1 | 2026-11-28 | 0.39.0 | bfo | bfo's assets/ww2: the own and CC-BY assets split under 1 MB with manifest, licences and credits |  |
| WW2B0 | 2026-11-28 | 0.39.0 | bfo, xenolith, suite | The WW2 asset inventory and the Setup-side design (read-only) |  |
| WW2-BOT0 | 2026-11-28 | 0.39.0 | suite, bfo | WW2 bots design: water meshes, nearest capable vehicle, multimodal planner, pilots | [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) |
| VR2 | 2026-11-28 | 0.39.0 | bfo | The second verification run: BFBC2 campaign and MP pass in game, BFBC1 and BF1943 still crash at level load |  |
| VR-fix4 | 2026-11-28 |  | bfo | Verification run after fix 4 and HK1, reaching Wake through the dev trigger |  |
| TR1 | 2026-11-28 |  | all | The whole-history task list (this round) |  |
| TR0 | 2026-11-28 |  | all | One complete task list, reconciled (this round) |  |
| SP-2 | 2026-11-28 | 0.39.0 | bfo | The BFBC2 menu patches and the persistence work of MV0-9 / MV0-11 in bfo's host |  |
| SETUP-AUD0 | 2026-11-28 | 0.39.0 | bfo, xenolith, suite | The full Setup pipeline audited and the rounds to build it planned |  |
| SC1a | 2026-11-28 | 0.39.0 | xenolith, bfo, suite | SC1's first part: the PC shader databases for the Gunrack and the BFBC1 levels, and the BF1943 translation counts |  |
| RQ-DX9 | 2026-11-28 | 0.39.0 | suite | renderqa on Direct3D 9: the Dx9 programs drawn offline (D3D9Ex) and held against Dx10 / 11 | `<suite>/rust/BENCHMARKS.md` "RQ-DX9" |
| REG2 | 2026-11-28 | 0.39.0 | suite | Registry update from the research rounds of 2026-11-28 |  |
| REF1 | 2026-11-28 |  | suite, bfo | The old community tools read for ideas: FBOneTools and the Unity BC2 map editor, and their UI against ours |  |
| PHX0 | 2026-11-28 |  | suite, bfo | Project Phoenix's server-side mechanisms mapped to BFBC2Game.exe |  |
| OR13 | 2026-11-28 | 0.38.0 | suite, OPFOR | OPFOR in Rust, the rest of the Onslaught console port (stage 14, shader audit, community-mod level fixes, driver); fixes ONS4-S7 | [onslaught.md](../eras/onslaught.md) |
| NAV-MP1 | 2026-11-28 | 0.39.0 | suite | NavKit path data rebuilt for every multiplayer level with the current generator, SectorOffsets, and the baseline | `<suite>/rust/BENCHMARKS.md` "NAV-MP1" |
| NAV-FEAT | 2026-11-28 | 0.39.0 | suite | NavKit's optional OPFOR features: ladder links, floors of buildings and towers joined, interiors and doorways | `<suite>/rust/BENCHMARKS.md` "NAV-FEAT" |
| NAP0 | 2026-11-28 | 0.39.0 | xenolith, suite | The community mod's Onslaught install taken apart: provenance of 286,427 entries and the recipe |  |
| KB1 | 2026-11-28 |  | bfo, suite, xenolith | The knowledge base checked against the code and the current state (battlefield-opfor, the suite, xenolith) |  |
| HK0 | 2026-11-28 |  | bfo, suite | Every guard, hook, patch and probe audited against DC0; the host-patching trail |  |
| HARN1 | 2026-11-28 | 0.39.0 | suite | Agent-harness scheduling in the task registry: needs_slot / est_h / actual_h / tokens / worktrees / agent_state, build.py next / stale / budget, merge --actual-h --tokens |  |
| FIX7B | 2026-11-28 | 0.39.0 | bfo | Fixes for VR3's findings, part b: BFBC1 profile handshake, BFBC1 reference case (console-refs-case), Onslaught Dist base layer |  |
| FIX7A | 2026-11-28 | 0.39.0 | bfo | Fixes for VR3's findings, part a: offline JOIN GAME / quick match, crash exit codes, BF1943 HUD icon set and hud_root parts, BF1943 menu rows |  |
| FIX5 | 2026-11-28 | 0.39.0 | bfo | The crash fixes from VR-fix4: BFBC1 / BF1943 level game modes, the engine-frame filter and the host crash report |  |
| DQ7 | 2026-11-28 |  | suite, bfo | The BFBC2 single-player campaign in battlefield-opfor's host, statically |  |
| DQ5 | 2026-11-28 |  | suite | DICE's AI start and the Kynapse runtime, statically |  |
| DQ0 | 2026-11-28 |  | suite, bfo | Every open RE question sorted: answerable from the decompiled database or needing the game |  |
| DA0 | 2026-11-28 | 0.39.0 | suite, OPFOR, bfo | The data architecture: one data root, its registry, bfbc2 data where / doctor / plan / apply | `<suite>/rust/BENCHMARKS.md` "DA0" |
| CV1 | 2026-11-28 | 0.39.0 | suite | Shader-database merge takes the mesh-part names of every entry it takes (the road-sign crash C1, 0x98BD6E) |  |
| CTR1 | 2026-11-28 | 0.39.0 | suite, bfo, xenolith | The conversion tracker triaged with evidence (round CT1, 2026-11-28) |  |
| BOTM-PTS2 | 2026-11-28 | 0.39.0 | suite | botmeasure: Vietnam M-COMs and BFBC1 Gold Rush crates read as objectives, with their stages (BOTM-PTS-4) | `<suite>/rust/BENCHMARKS.md` "BOTM-PTS2" |
| BOT0 | 2026-11-28 |  | suite, bfo | The bot baseline: the BF1943 bot work and Project Phoenix against ours, measured |  |
| BOT-MEAS1 | 2026-11-28 | 0.39.0 | suite | The bot navigation measurement gate in Rust (bfbc2 botmeasure) | `<suite>/rust/BENCHMARKS.md` "BOT-MEAS1" |
| AV-P18 | 2026-11-28 | 0.39.0 | suite | Asset viewer P18: Level & bundle inspector (a built or installed level's wiring into the game copy) | `<suite>/rust/BENCHMARKS.md` "AV-P18" |
| AV-P17 | 2026-11-28 | 0.39.0 | suite | Asset viewer P17: Menus & HUD (APT) - timeline, display list, byte code, engine names, strings, compare |  |
| AV-CORE | 2026-11-28 | 0.39.0 | suite | Asset viewer core: panel framework in the Asset preview, compare mode, bfbc2 assetview --json, P1 Geometry and P2 Textures | `<suite>/rust/BENCHMARKS.md` "AV-CORE" |
| AUD-FIX1 | 2026-11-28 | 0.39.0 | suite, xenolith | AUD-CV1's small fixes: undergrowth / vertex strides, Wake's L8 tails, the WW2 weapon palettes, TEX-FMT-1 |  |
| APT-FN2 | 2026-11-28 | 0.39.0 | xenolith, suite | xenolith's AptSwapper swaps DefineFunction2's register count and flags as two u16s (FIX6 V1 at the source); patch site lf.ui.sp_f9caa0_guard registered |  |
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

## Dropped or merged (152)

| Task | Repositories | What | Why |
|---|---|---|---|
| BF43-SETUP-05 | bfo | Setup's BF1943 Vanilla / BF1943+ choice selects the recipe set and kit set; repair re-assembles | merged into BF43-ERA-02 (Superseded by BF43-ERA-02 (user, 2026-12-07): BF1943+ becomes its own era instead of an install-time variant choice) |
| NAV-HPD-2 | bfo | NAV-HPD-FIX follow-ups: path data per level at level start, side-file sector units, off-mesh snapping, planning off the game thread | merged into CW13 (Merged by TASKS-TIDY1 (2026-12-04): the .hpd / traversal-v3 / flat-grid path it fixes is replaced by causeway in CW13 (CW12's NavWorld landed 2026-12-04) and retires with NavKit (CW15, the user's ruling of 2026-12-04); the causeway equivalents (per-level load at level start, planning off the game thread) belong to CW13.) |
| SCR9-DONORS | xenolith, bfo | Translate remaining BF1943/BFBC1 donor shader families (rotors, propellers, glass, particles) & DX10/DX11 parity | merged into BC1-SHD-01, BC1-SHD-04 (Merged by TASKS-TIDY1 (2026-12-04): an umbrella that closes with RX-BC1-3, RX-BC1-4, RX-BC1-7, RX-BF43-2 and RX-BF43-4; RX-BC1-3, RX-BF43-2 and RX-BF43-4 are done, so its rest is RX-BC1-4 and RX-BC1-7.) |
| XM7-W9 | xenolith | the meshview renderer; pictures + weapon_icons + type95_icon | merged into XM7 |
| XM7-W8 | xenolith | grime --apply | merged into XM7 |
| XM7-W7 | xenolith | kits + names | merged into XM7 |
| XM7-W6 | xenolith | weapons + melee + anims + duplicates | merged into XM7 |
| XM7-W5 | xenolith | soldiers + kitbags + ww2_char_shaders + skinning | merged into XM7 |
| XM7-W4 | xenolith | scopes + type100 + shingunto | merged into XM7 |
| XM7-W3 | xenolith | attachments + rifle_grenades + rg_projectiles -> meshes, rifle_grenades | merged into XM7 |
| XM7-W2 | xenolith | winchester1897 -> m1897 | merged into XM7 |
| XM7-W10 | xenolith | menu_art + menu_install (optional) | merged into XM7 |
| XM7-W1 | xenolith | glTF reader + Type 30 + Type 38 (type38.py, gltf.py) -> work/ww2/type38 identical to the oracle | merged into XM7 |
| XM12 | xenolith, suite, bfo | NavKit's generator, the stockmp layer writer and the bot gate move into xenolith, so bfo needs only xenolith | dropped: user ruling 2026-11-28: pinned suite tool instead (NavKit and the bot layer stay in the suite; bfo calls a pinned bfbc2.exe, see SETUP-SUITE-CLI) |
| WW2B6 | bfo | Clean-machine rehearsal of the WW2 build: empty work / cache / modules, a full Setup run, the three-tier proof | merged into SETUP-02 (Folded into SETUP-REH (clean-machine WW2 Setup rehearsal is a subset of full Setup rehearsal)) |
| WW2-PLAN1 | suite | Multimodal planner in Rust: foot + land + boat + air, nearest capable vehicle, seat ledger | merged into CW9 (Superseded by CW9 (causeway's multimodal planner: transition nodes, seat reservations) - bots are Nemesis players on causeway, not a Rust side-file planner (the user, 2026-12-03)) |
| WW2-KYBOAT | suite, bfo | Experiment: a third Kynapse world for boats | dropped: Obsolete: boats get causeway's water layer (CW7) driven by Nemesis, so an experiment with a third Kynapse world for DICE's driver is no longer wanted (the user, 2026-12-03) |
| WW2-FLIGHT1 | suite, bfo | Run-time flight follower in Rust: take-off, patrol, strafe / bomb, bail-out, landing | merged into CW8, CW10 (Superseded by CW8 (air: flight floor, helicopter A*, Dubins-airplane, take-off / landing) and CW10; Nemesis air controllers fly (the user, 2026-12-03)) |
| WW2-DRIVE1 | suite, bfo | Run-time vehicle followers in Rust: hybrid A*, pure pursuit, stuck recovery | merged into CW6, CW7, CW10 (Superseded by CW6 (ground vehicles and boats: lattice hybrid A*, port of rsnvhybrid), CW7 and CW10 (steering); Nemesis controllers drive them (the user, 2026-12-03)) |
| WW2-CRADLE1 | bfo, OPFOR | Defect: a bot driver cannot release a landing craft from its carrier cradle | merged into BF43-RE-01, BF43-BOT-01 (Duplicate defect already covered by WW2-RE1 (server-side cradle release RE) and WW2-BOTS1 (LCVP bot cradle release)) |
| SPL-PROBE1 | suite | Terrain spline planes: PlaneType census and lake / road geometry against DICE's water | merged into EDIT-09 (Folded into SPL1 (PlaneType census probe for SPL1)) |
| SETUP-DRY1 | bfo | The deferred scratch dry run of Setup (matrix.json dry_run), one build slot | merged into SETUP-02 (Folded into SETUP-REH (scratch dry run is a subset of full clean-machine rehearsal)) |
| SCR7b | xenolith | SC1-rest: interpolator packing, the 47 objects compiled + render QA | merged into BC1-SHD-04 (Merged by TASKS-TIDY1 (2026-12-04): reopened by AUD-BC1 as the same MatMask Dx9 donor work, and its own body says it closes with RX-BC1-7.) |
| SCR7a | xenolith | SC1-rest: SM3 interpolator packing (dedupe VS outputs, constants to PS) vs DICE MatMask Dx9 | merged into BC1-SHD-04 (Merged by TASKS-TIDY1 (2026-12-04): reopened by AUD-BC1 as the same MatMask Dx9 donor work, and its own body says it closes with RX-BC1-7.) |
| SC1b-1 | xenolith, suite | SC1b-1: the BFBC1 level shaders' remaining causes A-H and the FB1.0 emitter / weather decisions | merged into BC1-SHD-01 (Merged by TASKS-TIDY1 (2026-12-04): A-H is done; its reopened parts are RX-BC1-3's emitters (done 2026-12-04) and RX-BC1-4's two-pass Dx9 split, so it closes with RX-BC1-4. The 'Running' owner was stale (no sc1b-1 round folder).) |
| REG-PROBE1 | suite | Registered but absent level bundles: does start-up really crash? | merged into LIVE-02 (Folded into INGAME (on-hold in-game absent-level registration probe)) |
| PT-VEGETATION | suite, bfo | Pending playtests: vegetation | merged into LIVE-02 (Folded into INGAME (paused playtest backlog in spec-task-notes.md)) |
| PT-SQUADS | suite, bfo | Pending playtest: squad spawning | merged into LIVE-02 (Folded into INGAME (paused playtest backlog in spec-task-notes.md)) |
| PT-SETTINGS | suite, bfo | Pending test start: settings files | merged into LIVE-02 (Folded into INGAME (paused playtest backlog in spec-task-notes.md)) |
| PT-SCRIPTING | suite, bfo | Pending playtests: scripting | merged into LIVE-02 (Folded into INGAME (paused playtest backlog in spec-task-notes.md)) |
| PT-GAMEMODES | suite, bfo | Pending playtests: game modes | merged into LIVE-02 (Folded into INGAME (paused playtest backlog in spec-task-notes.md)) |
| PT-ERAS-N | suite, bfo | Pending playtests: N eras | merged into LIVE-02 (Folded into INGAME (paused playtest backlog in spec-task-notes.md)) |
| PT-ERAS | suite, bfo | Pending playtests: eras | merged into LIVE-02 (Folded into INGAME (paused playtest backlog in spec-task-notes.md)) |
| OV-SPL1 | suite | Draw DICE's terrain splines, rivers, shores and lakes in the editor's views | merged into EDIT-09 (Folded into SPL1 (read-only spline overlay is SPL1's first step)) |
| NAV-ISLANDS | suite | Edge / under-deck island class: follow-up investigation | merged into CW14 (NavKit frozen for DICE's campaign and Onslaught AI: no further DICE-parity island work; the under-deck / edge points go to CW14's gates (the user, 2026-12-03)) |
| NAP7 | xenolith | NavKit path data for the mismatched maps (optional) | dropped: Obsolete: optional Napisal mismatched-map navmesh task retired alongside NAP1-NAP6 |
| NAP6 | xenolith | Proof command + live run | dropped: Obsolete: Napisal community-mod rebuild pipeline superseded by XM6 + zero-state STFS Onslaught assembly (c95eb25, bfbfecf, ONS-FAITHFUL) |
| NAP5 | xenolith | Registration, path data, fix stage | dropped: Obsolete: Napisal community-mod rebuild pipeline superseded by XM6 + zero-state STFS Onslaught assembly (c95eb25, bfbfecf, ONS-FAITHFUL) |
| NAP4 | xenolith | Level partition graft + his layer | dropped: Obsolete: Napisal community-mod rebuild pipeline superseded by XM6 + zero-state STFS Onslaught assembly (c95eb25, bfbfecf, ONS-FAITHFUL) |
| NAP3 | xenolith | DBX rules | dropped: Obsolete: Napisal community-mod rebuild pipeline superseded by XM6 + zero-state STFS Onslaught assembly (c95eb25, bfbfecf, ONS-FAITHFUL) |
| NAP2 | xenolith | Bundle assembler | dropped: Obsolete: Napisal community-mod rebuild pipeline superseded by XM6 + zero-state STFS Onslaught assembly (c95eb25, bfbfecf, ONS-FAITHFUL) |
| NAP1 | xenolith | Provenance index + manifest generator (Rust) | dropped: Obsolete: Napisal community-mod rebuild pipeline superseded by XM6 + zero-state STFS Onslaught assembly (c95eb25, bfbfecf, ONS-FAITHFUL) |
| LS4 | bfo | Leaderboards and friends (then unhidden) | dropped: User ruling (2026-12-02): leaderboards and friend requests/lists will be removed across all eras. |
| LIVE-CT1 | bfo | One approved live run: the CT1 live checklist (horns, VO, repair pads, gear, kit bags, signs, skies, HUDs, menus) | merged into LIVE-03 (Folded into LV4 (CT1 12-item live checklist combined into LV4 session)) |
| D4 | bfo | FIX5's D4: the white-window live run with window_thread=dedicated, a procdump and the debug probes | dropped: Obsolete: white-window hang resolved by window-thread / DXGI deadlock fixes (f121e1c, 1a87039, 6d1784d) and superseded by VR4-ERA-SCR |
| CV7c | suite | Community-mod cull-slot remap (C6), only if the mod levels are re-imported | dropped: Obsolete: community-mod cull-slot remap retired alongside Napisal pipeline (ONS-FAITHFUL / zero-state STFS Onslaught) |
| CUI-HUD | bfo | HUD layers of the console controller look | merged into MENU-01 (Folded into CUI3 (consolidated remaining console controller-UI polish pass)) |
| CUI-ERA | bfo | Per-era extras of the controller look | merged into MENU-01 (Folded into CUI3 (consolidated remaining console controller-UI polish pass)) |
| CUI-CONTROLS | bfo | Controls page per device (Xbox scheme page / PC rebind page) | merged into MENU-01 (Folded into CUI3 (consolidated remaining console controller-UI polish pass)) |
| CUI-ART | bfo | OPFOR Hub setting 'Controller button art' read by the host | merged into MENU-01 (Folded into CUI3 (consolidated remaining console controller-UI polish pass)) |
| AV-P9 | suite | Asset viewer P9: Sound player | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P8 | suite | Asset viewer P8: Animation player | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P7 | suite | Asset viewer P7: Shader render Dx9 / 10 / 11 | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P6 | suite | Asset viewer P6: Destruction states | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P5 | suite | Asset viewer P5: Collision | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P4 | suite | Asset viewer P4: Skeleton & skin weights | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P3 | suite | Asset viewer P3: Material overlays | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P2 | suite | Asset viewer P2: Textures by channel | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P16 | suite | Asset viewer P16: UI 3D scenes | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P15 | suite | Asset viewer P15: Water | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P14 | suite | Asset viewer P14: Effects | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P13 | suite | Asset viewer P13: Compare-to-ground-truth mode (all panels) + DBX field diff | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P12 | suite | Asset viewer P12: Terrain heights / masks / decals | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P11 | suite | Asset viewer P11: Vegetation | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P10 | suite | Asset viewer P10: Sky / weather fields | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AV-P1 | suite | Asset viewer P1: Geometry & LODs | merged into EDIT-07 (Folded into ASSET-VIEWER (consolidated 16 per-panel tickets into one milestone-sliced Asset Viewer task)) |
| AIS-rest2-RE6 | suite | Who sets the seat-entry request | merged into RE-01 (Obsolete for MP: it finds how DICE's AI code sets the proxy's seat-entry request (BOT-CTL-8); Nemesis virtual players enter seats through player input (the user, 2026-12-03)) |
| AIS-rest2-RE2 | suite | Bots in captures and tickets: the play-test confirmation | merged into LIVE-02 (Folded into INGAME (bot AI playtest steps 8-9 already tracked in INGAME)) |
| AIS-rest2-RE1 | suite | The AI input object in a running game | merged into LIVE-02 (Folded into INGAME (bot AI playtest steps 1-7 already tracked in INGAME)) |
| XM5-XM8 | suite, xenolith, bfo | Ledger / atomic writes / stages, the Onslaught port, the WW2 port, the BFBC1 upgraders into xenolith | merged into XM5, XM6, XM7, XM8 (Split into XM5, XM6, XM7 (with XM7-W1..W10) and XM8) |
| XBM1-XBM7 | bfo | BF1943's and BFBC1's original Xbox menus in the PC engine | merged into XBM1, XBM2, XBM3, XBM4, XBM5, XBM6, XBM7 (Split into XBM1-XBM9, LOC1 and the sub-rounds of _rounds/xbm1/track.json (TK1, 2026-11-28)) |
| OPFOR-PYTHON | OPFOR, suite | OPFOR's Python pipeline as the implementation | dropped: Replaced by the suite's Rust in OR0-OR15; Python twins retired |
| MMAP0-MMAP2 | bfo | BFBC1's 3D minimap through the HUD minimap's mode 1 | merged into MMAP0, MMAP1, MMAP2 (Split into MMAP0, MMAP1, MMAP2) |
| LV0-LV4 | bfo | Removing Live and the EA sign-in gates | merged into LV1, LV2, LV3, LIVE-03 (Split into LV1-LV4 (LV0 answered by XBM-T0 and folded into LV1)) |
| LS0-LS7 | bfo | The native list screens, fed by the host | merged into LS2, LS3, LS4, LS5, LS6, LS7 (Split into LS2-LS7 (LS0 answered by XBM-T0, LS1 is XBM4)) |
| LIVE-RUNS | bfo | The research rounds' live runs | merged into LIVE-03 (Folded into LV4 (remaining Wireshark DNS/Winsock and Gunrack live checks)) |
| GRK0-GRK4 | bfo | The Gunrack on the engine's UI 3D scene path | merged into GRK1, GRK2, GRK3, GRK4 (Split into GRK1-GRK4 (GRK0 folded into HK4 as its first step)) |
| CRASH-INV | bfo | The OPFOREngine.exe crash investigation | dropped: Did not reproduce across VR4-ERA-SCR and 15/15 BFBC1 + 4/4 BF1943 live-boot verification runs (73af5ab) |
| CL-BF1943 | all | Move BF1943's extracted data to _data/extracted/bf1943; delete the operation-rising-sun folder | merged into DA0-apply (the move is one of DA0-apply's steps) |
| BFBC-K | all, bfo | Reconcile BFBC1 spec contradictions | merged into KB2-KB4 (the BFBC1 spec contradictions belong to the knowledge base rounds; K7 (which map is Oasis) was settled by KB1-bfo: Oasis exists in both BFBC1 and BFBC2, as separate versions) |
| B43TS-DOCS | bf1943 | bf1943-tool-suite: anything unique moved to the suite / xenolith, then a reference page of its peculiarities | dropped: Retired with bf1943-tool-suite (superseded by xenolith) |
| BFBC-M4 | all, bfo | Rehosted engine milestone 4: entity factory extension | merged into EP1-EP4, BF43-HOST-01 (the entity factory extension: the carrier classes to EP1-EP4, the air-raid classes to AIRRAID) |
| BFBC-G | all, bfo | BF1943 port gaps G1-G22 | merged into BF43-HOST-01, DX9-PORT, LIVE-02, PAC-AWARDS, VEH-AI, BF43-PORT-06, WW2-NAV (split into the cards that own each open gap: G1 WW2-NAV; G2 VEH-AI; G3 AIRRAID; G15 PAC-AWARDS; G22 DX9-PORT; G23 WW2-DEFERRED; G12, G19, G20, G21 (built, not yet seen in game) INGAME. The other gaps of G1-G22 are done (PACIFIC_GAP_ANALYSIS, "Done since 2026-11-09"); G18, the tutorial, is excluded) |
| TG5 | suite | Gameplay on generated terrain and the WW2 (pacific) biome | merged into EDIT-11 (Folded into TG-rest (in-game proof of generated terrain and Pacific biome)) |
| RD1 | suite | Road and track drawing tool | merged into EDIT-09 (Folded into SPL1 (road drawing on DICE TerrainSplineData/PlaneData is part of SPL1)) |
| NKS-deep-rest | suite | What NKS-deep B, D and E left | merged into NKM0-NKMn (the same open rules, answered by reading the map builder instead of fitting) |
| NKG-rest | suite | What NKG2 and NKG3 left | merged into NKM0-NKMn, LIVE-02 (the static items to NKM0-NKMn, the sample runs to INGAME) |
| NK5-rest2 | suite | NavKit build memory if a level outgrows the budget | dropped: NavKit frozen for DICE's campaign and Onslaught AI (the user, 2026-12-03): no further build-memory work unless a campaign level breaks, which would be a new task |
| MM1-rest | suite | Editor mod-manager leftovers (Help > Diagnostics, per-level export slots, layer rebasing) | merged into TOOL-09 (Folded into MM-PKG1 (editor-side diagnostics, per-level export slots, layer rebasing)) |
| MG0 | suite, bf1943, all | The multi-game plan around the GameProfile design (MOH 2010, BFBC1, BF3, MOH WF, BF4), and the suite's rename decided | dropped: Cancelled by the user (2026-12-02) |
| A3 | suite | Auto layout from 'valid' to 'plays like DICE' | dropped: DICE-parity work stopped: NavKit / k-navbuild frozen for DICE's campaign and Onslaught AI; MP bots move to causeway (the user, 2026-12-03) |
| A2-rest | suite | What the auto layout and NK6 left | merged into A3 (Folded into A3 (auto-layout leftovers combined into A3)) |
| VW2e | suite | Night conversion: the light-fixtures view and lit variants | merged into EDIT-02 (Folded into VW3 (night-conversion fixtures view combined into weather editor)) |
| VW2-rest | suite | The lamp tool (VW2c), rain and snow (VW2d), VW1's leftovers | merged into EDIT-02 (Folded into VW3 (lamp tool and rain/snow weather combined into weather editor)) |
| WIKI | suite | The wiki-style docs restructure of the suite's docs | dropped: the knowledge base (battlefield-opfor's docs/) is the wiki |
| TOOL-VIEWERS | OPFOR, suite | Separate path-data viewer and spawn map tools | dropped: Became Navigation Studio / Map Inspector, retired 11-20 into the map editor |
| IN1-rest | suite | Suite modder diagnostics and export-stage cleanup | merged into TOOL-09 (Folded into MM-PKG1 (suite modder diagnostics and export-stage cleanup)) |
| SPEC-L3-4 | suite | Spec layers 3-4: engine subsystems and the suite's transformations | dropped: the layers exist (SP2); "each porting round adds its spec rules" is a standing rule in RELEASING.md |
| WW2-TUTORIAL | OPFOR | BF1943 tutorial | dropped: Left out completely by the user's ruling |
| WW2-TRANSLATE | OPFOR, bfo | Translating the WW2 hand-held weapons and soldiers on Dx10 / 11 | merged into SC1 (the same weapons and translator; the live target is battlefield-opfor (and K26: Dx9 / Dx10 / Dx11, the donors the default)) |
| WW2-NAV | bfo, suite | WW2 navmesh and bot planning | merged into WW2-AIKITS, WW2-NAV1, WW2-PLAN1, BF43-BOT-01 (Superseded by WW2-AIKITS, WW2-NAV1, WW2-SEA1, WW2-GND1, WW2-AIR1 (done 2026-12-01) and WW2-PLAN1 / WW2-BOTS1) |
| WW2-FLAMERDUP | OPFOR | Type 100 flamethrower as an M2 duplicate | dropped: Dropped: type100.py builds it with its own tanks |
| WW2-TYPE92 | OPFOR | Type 92 HMG | dropped: Shelved by the user's ruling 10 |
| PROBES-REMOVE | OPFOR | Remove research probes | dropped: the user chose to drop it (the probes stay where MV0-13 leaves them) |
| B43TS-NKLE | bf1943 | Little-endian NavKit for converted BF1943 PC data | dropped: Retired with bf1943-tool-suite (superseded by xenolith) |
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
| BOTS-BREACH | bfo | Breach links through destruction | merged into BOT-02 (Folded into STOCKMP-NEXT (stock-MP bot polish pass)) |
| B43TS-HARNESS | bf1943 | Map and bot tests in the test harness | dropped: Retired with bf1943-tool-suite (superseded by xenolith) |
| BF43-P6 | bf1943 | Phase 6: converter and packaging | dropped: End-to-end converter, PC install layout, clean-machine no-network test; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P5 | bf1943 | Phase 5 gate: offline Wake match with bots | dropped: Native offline match on Wake Island with bots (combat, vehicle use and in-game values never started); superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P4 | bf1943 | Phase 4: WASAPI audio | dropped: Audio back end and XMA conversion matched against Xenia logs; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P3 | bf1943 | Phase 3: D3D12/Vulkan renderer | dropped: New renderer back end with offline shader and texture conversion; frame comparisons against Xenia captures; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P2 | bf1943 | Phase 2: platform services | dropped: File system, threads, timing, memory, offline XAM/Live, input; native main menu and Wake tutorial; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P1 | bf1943 | Phase 1: recompilation baseline | dropped: Recompile with Xbox back ends stubbed; headless native start matching a Xenia trace; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| BF43-P0 | bf1943 | Phase 0: seam map | dropped: Classify every function as game, Xbox platform or boundary; choose the render seam; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| B43TS-PLACEHOLDERS | bf1943 | Placeholder tool folders | dropped: Retired with bf1943-tool-suite (superseded by xenolith) |
| B43TS-CONV | bf1943 | bf1943-converter end-user toolkit | dropped: Retired with bf1943-tool-suite (superseded by xenolith) |
| BOTS-KITS | bfo | Randomised MP kits for bots | merged into BOT-02 (Folded into STOCKMP-NEXT (stock-MP bot polish pass)) |
| NAV-OBSTACLE | OPFOR, suite | Obstacle-order route rule | dropped: Not adopted: fired on campaign levels and its nodes were pruned |
| BOTS-SCOREBOARD | bfo | Every bot named and on the scoreboard | merged into BOT-02 (Folded into STOCKMP-NEXT (stock-MP bot polish pass)) |
| QUICKSTART | suite | A beginner QUICKSTART covering every tool | merged into REL-01 (a beginner guide for bfbc2.exe and the editor is one of the release's deliverables) |
| ORS-M5 | bf1943 | Solo bots validation and packaging | dropped: One bot end to end, then many bots on all maps; importer for user-owned assets; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| ORS-M4 | bf1943 | PC execution feasibility | dropped: Static recompilation vs selective reconstruction, memory model, kernel/XAM, graphics/audio support, native startup; superseded by the BF1943 Reborn retirement 2026-11-27; bfo runs BF1943 content in the BFBC2 engine |
| TOOL-PROBEKIT | OPFOR, suite | Probe toolkit spin-off | dropped: superseded |
| TOOL-PORTER | OPFOR, suite | Level porter (tooling backlog 6) | dropped: superseded by xenolith's ports and the editor's export |
| TOOL-BUNDLEMGR | OPFOR, suite | Bundle manager (tooling backlog 8) | dropped: superseded by MM1 and battlefield-opfor's modules |
| MENU-DROPDOWN | OPFOR | Close menu gaps left by removed items | merged into MV0-9 |
| BOTS-COMMAND | bfo | Squad / tactical / strategic command layer | merged into BOT-02 (Folded into STOCKMP-NEXT (stock-MP bot polish pass)) |
| SERVER-INI | OPFOR | Server settings file | merged into EDIT-03 (the same presets, one owner: AUT0-AUT7's AUT7 (text and server presets)) |
| OPFOR-INSTALLER | OPFOR, bfo | Installer | dropped: OPFOR's planned installer; superseded by bfo's Setup.exe (2026-11-26) and, for the suite, IN1; OPFOR itself retires (XM11). |
| NET-WIRESHARK | OPFOR | No-traffic check during a real match | merged into LIVE-RUNS (one traffic check, on battlefield-opfor's live runs) |
| VEH-AI | OPFOR, bfo, suite | Vehicle AI (bots driving, flying, seated) | merged into BOT-06, BF43-BOT-01, WW2-DRIVE1, WW2-FLIGHT1, BF43-RE-01, BF43-LIVE-02 (Redundant umbrella shell; every concrete vehicle AI deliverable is tracked in VEH-AI-HELI and WW2-BOTS1/DRIVE1/FLIGHT1/RE1/LIVE1) |
