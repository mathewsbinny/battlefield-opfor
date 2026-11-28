# Project OPFOR BFBC2 – Phase 0 audit (2026-10-14)

> **KB4 (2026-11-28):** cleaned public copy of the private source (`<private>/opfor-research/research/AUDIT.md`); decompiled code, decompiler auto-names and reconstructed script removed, every fact, finding, decision, date and address kept. Functions are named by their entry address. Addresses rechecked in DC0's database on 2026-11-28: 0x00574FB0 and 0x00571F10 are function starts.

Scope: what the game (BFBC2Game.exe build 795745 and its data) already provides for Goals 2–4,
what existing mods offer, and what is still unknown. Completed 2026-10-14. The detailed findings
are in three reference documents:

| Document | Contents |
|---|---|
| [BFBC2_DECOMP_RESEARCH.md](BFBC2_DECOMP_RESEARCH.md) (cleaned index) | PC executable and data: imports and OS interaction, settings registry, session / offline MP, menus, profile, unlocks and stats, AI, navigation, input and aim assist, data formats, MP spawn system, level catalogue |
| [BFBC2_NAPISAL_RESEARCH.md](BFBC2_NAPISAL_RESEARCH.md) (cleaned) | Napisal's BBC2 ModPack v5: level catalogue, Onslaught and campaign-as-MP levels, MP path data, AI tuning, use for OPFOR |
| [../BFBC2_CONSOLE_RESEARCH.md](../BFBC2_CONSOLE_RESEARCH.md) | The user's Xbox 360 Limited Edition disc: contents, path data identity, AI data, console aim assist and input values, MP level comparison |

Evidence: string scan of the exe, Ghidra probes (the private notes `ai1`–`ai5`, `in1`–`in2`, `pl1`–`pl2` under
`<private>/opfor-research/research/notes`, named here, never quoted), level data decoded with DbxTool
(`<opfor>/work/audit/`, `work/napisal/`, `work/xbox/`, `work/levelcmp/`, `work/catalog/`), live runs with the AI
probes in `<opfor>/src/dll/probes.cpp`, and an import-table trace of per-user data (`<opfor>/src/dll/userdata.cpp`).

## 1. Summary

| Area | Finding | Consequence |
|---|---|---|
| Soldier AI | Complete campaign AI in the client: goals, behaviours, squads, orders, cover search, difficulty | Bots can build on the engine's own AI |
| AI as players | Spawners have `PlayerType = SSAiPlayer` / `SSHumanPlayer`; spotting options name "EnemyBots" | AI soldiers are a player type |
| AI in MP sessions | AI starts on the server level load if `level.HasAI` and `Server.IsAiEnabled` (default true); proven live with SP_005 through OPFOR's offline-MP path | No engine change needed to run AI in an MP session |
| MP + AI together | Napisal's Onslaught levels run Rush with AI soldiers, AI vehicles and path data in this same executable | The combination is proven |
| MP game-mode set-up | A level needs MP game-mode entities (game mode, AutoTeam, Team, HumanPlayer, LifeCounter, MissionObjective, human spawns) to start a match; SP_005 alone stalls in session state 14 | Explains the stall; Napisal's MP_SP levels show the fix |
| MP spawn system | Every MP map has team-owned spawns at bases and flags (many already marked `SSAiPlayer`) | Bots can use the existing spawn points |
| Navigation | Kynapse `pathdata.hpd`; stock data only for the 13 campaign levels; Napisal adds Valparaiso, Isla Inocentes, Atacama (Onslaught); console data is byte-identical to PC | 13 stock MP maps (up to 16) still need path data |
| Nav generation | Kynapse's generator is compiled into the client but its map builder needs a FLEXnet licence (not bypassed); MP assets carry its flags | OPFOR's own clean-room generator, BC2 NavKit, is being built from the decoded format and observed behaviour |
| Vehicle AI | `AIVehicleBehaviourData`, `GoalPilot`, `GoalAirAttack`, AI vehicle spawners, `HasFlyingAI` | Goal 4 has a native basis |
| Controller | Native XInput + DirectInput, pad data, rumble | Xbox-type pads are likely supported (not yet tested in OPFOR). Correction (2026-10-23): the PC reads pads through DirectInput only and its XInput device is never created; OPFOR replaces the pad read ([CONTROLLER_PLAN.md](../../../plans/opfor/CONTROLLER_PLAN.md)) |
| Aim assist | `Game.AutoAimEnabled` true by default, gated per soldier (+0x46); PC data has the console aimer's `Suck*` values at 0; console values known | Goal 2 = enable the flag + console-style aimer values for pads |
| Per-user data | Documents\BFBC2, a DICE\ROME registry key and a single-instance mutex were shared with the base game | Now separated by OPFOR (`userdata.cpp`) |

## 2. Path data status per stock MP map

| Status | Maps |
|---|---|
| Available (Napisal's Onslaught, Rush layouts) | Valparaiso, Isla Inocentes, Atacama (Atacama's Conquest / Squad Rush areas to check) |
| Probably reusable campaign data | Cold War (`sp_02`), Heavy Metal (`sp_005`) – coordinates to verify |
| Possible source: console Onslaught DLC | Nelson Bay (not on the user's disc) |
| None anywhere | Panama Canal, Laguna Alta, Arica Harbor, White Pass, Laguna Presa, Port Valdez, Harvest Day, Oasis, 5 Vietnam maps |

Options: (1) drive the built-in Kynapse generator – best fidelity; (2) reuse campaign data where
terrain matches; (3) own navigation (recastnavigation, zlib) with an own movement layer.

## 3. Existing mods and tools (`<games>/Mods` and installs)

| Item | What it is | Use for OPFOR |
|---|---|---|
| Project Rome b.914 | Emulator Nexus online client (dinput8/xinput hooks) | none (stays for online play; now runs side by side with OPFOR) |
| BFBC2 Emu 0.9 | Server emulator + dedicated-server build and Linux server data; contains a "Crack" folder | reference only; the crack is not used |
| BFBC2 Mod Loader 2.0.2 / FBOneTools-master.zip | Bundle overlay manager + BFBC2 Toolkit source (C#, GPL-3) | format reference |
| BFBC2 Toolkit 1.0.3 | fbrb / dbx / swf tools (GPL-3, Heico) | format reference |
| Napisal BBC2 ModPack v5 (`<napisal-install>`) | AI-enabled levels, MP path data | reuse with credit; test bed ([BFBC2_NAPISAL_RESEARCH.md](BFBC2_NAPISAL_RESEARCH.md)) |
| Bad Company 2 Map Editor (AIO pack) | Unity project loading BC2 terrain/meshes | possible base for nav-seed authoring |
| BFBC2 Server-with-Bots | Placeholder repo, invented config keys, no binaries or code | none |
| bf3 fun-bots-master | BF3 Venice Unleashed Lua bots, waypoint traces; no licence file | design reference only |
| recastnavigation-main | Navmesh generation + Detour pathfinding (zlib) | navigation option 3 |
| x360ce-master | XInput emulation (LGPL-3; MinHook BSD-2) | reference for PlayStation-pad translation |
| ghidra-master | Ghidra source | none |
| Xbox 360 LE disc (user's own copy) | Console data | reference values ([../BFBC2_CONSOLE_RESEARCH.md](../BFBC2_CONSOLE_RESEARCH.md)) |

## 4. Open questions → first experiments

1. ~~SP level in MP stalls in session state 14~~ – answered: the level needs the MP game-mode
   entities (Napisal's MP_SP levels).
2. **MP level with AI** – force `HasAI` (+0x3AE) on an MP level: does the AI system run without path
   data, and do the stock `SSAiPlayer` base/flag spawners start spawning AI soldiers once AI is
   active (best on Atacama, where Onslaught path data exists)? **Update (2026-10-20 to 10-26, offline):** force_ai
   as first built acted too late (fixed to act at the server level load's HasAI test); stock MP levels also have an
   empty `PathfindingTypes` list, so HasAI alone would load no path data; the stock `SSAiPlayer` spawners are the
   human spawn points listed by the capture points (Template null). The experiment is rebuilt as level data
   ([STOCK_MP_AI_PLAN.md](../../../plans/opfor/STOCK_MP_AI_PLAN.md) §12, §14) and waits for a play test.
3. **AI soldiers as players** – do they appear in the scoreboard, count for tickets, capture flags,
   arm/disarm M-COMs? (Open, 2026-10-26: on the Onslaught ports bots take objectives; scoreboard listing is a Goal 3
   item, [DEVELOPMENT_NOTES.md](DEVELOPMENT_NOTES.md) §7.)
4. **Path data for MP maps** – the built-in generator was brought up to stage 3 on SP_009 and then
   requires a FLEXnet developer licence ("CMapBuilder"); OPFOR does not bypass it
   ([BFBC2_DECOMP_RESEARCH.md](BFBC2_DECOMP_RESEARCH.md) §9). Remaining routes: existing data (Onslaught: Valparaiso, Isla
   Inocentes, Atacama; campaign data for Cold War / Heavy Metal) for early bot work, and OPFOR's
   own generator writing the `pathdata.hpd` format. **Progress (2026-10-14):** BC2 NavKit
   (then `<suite>/bfbc2-auto-navkit/`) has the format fully decoded and rewritten byte-exactly, the builder's behaviour
   specified, and walkable surfaces reproduced from in-game collision samples to 97.9 % (base area)
   / 95.7 % (mountain) of DICE's sp_01 data within 0.8 m; mesh and graph generation is next
   (DEVELOPMENT_NOTES §6). **Update (2026-10-19):** NavKit generates complete path data for all 13
   campaign levels, measured against DICE's by content (`navparity`, `navboundary`); sp_01's file loads and
   the AI walks on it. SP_004_B play tests found what the game's pathfinder needs at the squad's spawns
   (DEVELOPMENT_NOTES §2, "NavKit play tests of sp_004_b"); the fixes await the next play test.
   **Update (2026-10-26):** sp_004_b's squad requests succeed 100 % (2026-10-20); 15 levels with DICE data (13
   campaign, two Onslaught) at 98.2 % of DICE's ground and 98.5 connectivity; D lines / F cells and vehicle path
   data generated; an offline sampler that measures stock MP maps from their collision files - 20 stock MP levels built offline, not yet
   installed or played (NavKit's README).
5. **Aim assist on PC** – meaning of soldier +0x46; does it activate with a controller once the
   console `DefaultHaloAimer` values are applied? (Open, 2026-10-26: OPFOR's `padaimer.cpp` is built, but the aimer
   instances are not yet found in memory; [CONTROLLER_PLAN.md](../../../plans/opfor/CONTROLLER_PLAN.md).)
6. A gate inside the server level load (the function at 0x00574FB0): a value reached through the static server
   object at 0x01566B18 (its member at +0x20, then that object's +0x1C). It was 0 in the SP_005 run; when it is
   non-zero the level load takes another branch, the function at 0x00571F10. Its meaning is unknown.
7. **Load a Napisal Onslaught level in OPFOR** (from the user's install) as the first end-to-end bot
   test bed. **Done (2026-10-15):** the three Onslaught maps import (`import_onslaught.bat`) and run offline
   with AI; Nelson Bay, ported from the user's Xbox 360 DLC, plays too.
8. Check the extent of the Atacama Onslaught path data against Atacama's Conquest / Squad Rush
   areas, and the campaign data against Cold War / Heavy Metal. (Atacama Conquest answered 2026-10-26: DICE's
   ons_mp_005gr data reaches all five capture points, STOCK_MP_AI_PLAN §12.1; no result for Cold War / Heavy Metal
   is recorded yet.)
9. **(2026-10-19) The pathfinder's `DataMode`** - 'Flat' computes a path inside the go-to call, otherwise it is
   left for later. **Answered (2026-10-19 / 10-20):** BFBC2 runs Flat (probe `AI: path compute (Flat mode)` on
   every request); the compute is a state machine over an asynchronous path query (BFBC2_DECOMP_RESEARCH
   §9). NavKit's unload crash (a Kynapse block released after the memory manager was destroyed, NavKit's file
   only) went away when NavKit wrote each sector's route nodes sorted by id as DICE does - checked on SP_004_B
   and SP_01; the container destroyed at shutdown holds 10 elements with either file.
