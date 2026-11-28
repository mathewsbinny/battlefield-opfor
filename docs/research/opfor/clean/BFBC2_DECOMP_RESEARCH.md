# BFBC2 decompilation research – PC client: a structured index

> **KB4 (2026-11-28):** cleaned public index of the private source (`<private>/opfor-research/research/BFBC2_DECOMP_RESEARCH.md`, status 2026-10-14 with additions to 2026-10-31). The source is decompilation research by nature, so this is not a rewrite: it is an index of what was found, by subsystem, with each address and what it does, in plain language. Decompiled code, decompiler auto-names, pointer expressions and reconstructed script are left out; every finding, decision, date and address is kept. Functions are named by their entry address, or by the names OPFOR gave them from observed behaviour. Addresses rechecked in DC0's database on 2026-11-28 (`<suite>/tools/decomp/decomp.py --info`): every address listed as a function below is a function start in DC0, except those the tables mark as **not a start in DC0** (instructions inside a function, data, or a function DC0 did not split).

The private original also holds the raw Ghidra probe outputs it cites (`<private>/opfor-research/research/notes`,
named here, never quoted). Related sources: [DEVELOPMENT_NOTES.md](DEVELOPMENT_NOTES.md) (OPFOR's implementation),
[BFBC2_NAPISAL_RESEARCH.md](BFBC2_NAPISAL_RESEARCH.md) (Napisal's modpack), [../BFBC2_CONSOLE_RESEARCH.md](../BFBC2_CONSOLE_RESEARCH.md)
(Xbox 360 disc), [AUDIT.md](AUDIT.md) (the Phase 0 summary and open questions). Current truth for most of these
subsystems is the suite's specification (`<suite>/spec/engine/`) and the KB's engine articles
([../../../engine/README.md](../../../engine/README.md)).

## 1. Target and method

| Item | Finding |
|---|---|
| Executable | `BFBC2Game.exe`, PC client build 795745, file version 1.0.1.0, EA Digital Illusions CE AB |
| SHA-256 | `C603F686B2EA9CC7…0162` (identical in the retail install, OPFOR's `game/` copy and Napisal's modpack install) |
| Format | 32-bit PE, image base 0x400000, no PDB; RTTI only for third-party code (Kynapse `Kaim::*`) |
| Build path strings | the build machine's `RomePC.Nightly.Code.Client` tree (engine "Rome" = BC2's Frostbite 1.5 branch) |
| Libraries seen | EASTL (EA's STL), Havok (`hkp*`), Kynapse (Autodesk/Kynogon AI pathfinding), Geomerics (`geomerics.log`), Bink |

Tools (2026-10-14): a Ghidra 12.1.4 project, fully auto-analysed (about 15 minutes to redo), driven headless by a
probe script with decompile, cross-reference, caller tree, disassembly-range, scalar-operand, jump-table and string
reference commands, run from command files; runtime probes in OPFOR's core (`<opfor>/src/dll/probes.cpp`,
`[debug] probes=1`: register-saving stubs on function entries that log arguments without knowing the calling
convention); import-table wrappers (`net.cpp`, `userdata.cpp`); the data tools FbrbTool, DbxEdit (binary DBX to XML)
and AptTool, plus Python helpers for catalogue extraction and diffs. The workspace and its scripts are private.

## 2. Imports and operating-system interaction

| DLL | Imports of note | Notes |
|---|---|---|
| `DINPUT8.dll` | `DirectInput8Create` | resolved from the exe folder first: the hook point for OPFOR's core (`dinput8.dll` proxy) and for Project Rome |
| `XINPUT1_3.dll` | ordinals 2 `XInputGetState`, 3 `XInputSetState`, 4 `XInputGetCapabilities` | native Xbox-controller support; Rome ships its own `xinput1_3.dll` hook |
| `WS2_32.dll` | mostly by ordinal (socket, bind, connect, sendto, recvfrom, gethostbyname, getaddrinfo, WSAConnect, WSASendTo …) | EA online services, matchmaking, voice |
| `WINHTTP.dll` | `WinHttpConnect`, `WinHttpSendRequest` | EA web services (`easo.ea.com/easo/editorial/BF/2010/BFBC2/…`) |
| `iphlpapi.dll` | `IcmpSendEcho2` | server pings |
| `NETAPI32.dll` | `Netbios` | adapter (MAC) queries |
| `SHELL32.dll` | `SHGetSpecialFolderPathA`, `SHGetFolderPathW`, `SHCreateDirectoryExA` | Documents folder |
| `ADVAPI32.dll` | `RegOpenKeyExA`, `RegCreateKeyExA`, `RegQueryValueExA/W`, `RegSetValueExA/W`, `RegDeleteValueA`, `GetCurrentHwProfileA` | |
| `KERNEL32.dll` | `CreateMutexA`, `CreateEventA`, `CreateSemaphoreA`, `OpenSemaphoreA`, `Get/WritePrivateProfileStringA`, `GetTempPathA`, file APIs | |
| `USER32.dll` | `FindWindowA` | not called in a normal start |

**Per-user data (traced 2026-10-14):**
- Documents: one `SHGetSpecialFolderPathA(CSIDL_PERSONAL, create)` lookup, then `<Documents>/BFBC2/` (virtual path
  `/data/local/`): `settings.ini` (WindowSettings, Sound, Graphics, Chat), `GameSettings.ini` (GstAudio, GstRender,
  GstInput, GstGameplay incl. KitConfig_0..7, CurrentKit, PunkBuster, Telemetry; GstPlayerProfile; GstPersistence incl.
  ClanTag, FavoriteGames, RecentGames), `GameSettings.bin`, `input/{infantry,air,land,shared}.dbx`, `Screenshots/`,
  `pb/`, `reservedClanTagList.txt`; crash strings `CrashDump_Exception`, `MiniDumpWriteDump`,
  `/data/local/crashreport.xml`.
- Registry: `HKLM\SOFTWARE\Electronic Arts\Battlefield Bad Company 2` value `Locale` (read only);
  `HKLM\SOFTWARE\DICE\ROME\Game` `ClientWindowPosX/Y` (read and written; non-elevated writes land in the VirtualStore).
- Named objects: mutex `BFBC2-6A8D82A8-2C27-46db-A39C-96E64C8286B5` (single instance), `BFBC2Server-124DD424-A478-4d95-A026-DA20E544D4E2`
  (server), `SingleMgrMutex<pid>` (per process). Nothing written to the temp folder in a normal session.

Current truth: [../../../engine/network-offline.md](../../../engine/network-offline.md).

## 3. Engine settings registry

| Address | What it does | Notes |
|---|---|---|
| 0x004F4C40 | settings lookup: returns a pointer to a named engine setting's value (`Server.*`, `Game.*`, `Client.*`) on the registry object held at 0x0155CFDC; callers cache the pointer in a static behind a guard bit | type object 0x01BF0354 = boolean; 107 setting names with their references were listed (private notes `settings3` / `settings4`) |

| Setting | Default (live read) | Readers |
|---|---|---|
| `Server.IsAiEnabled` | 1 | gates AI init, per-frame AI update and AI spawning: 0x00574FB0, 0x0059E190, 0x00599820, 0x005941F0, 0x005B1DF0 |
| `Server.IsAIEnabled` (capital I) | 1 | the AI active flag, 0x005958F0 |
| `Game.AutoAimEnabled` | 1 | aim assist (section 10) |
| `Client.UseGlobalGamePadInput` | 0 | 0x007D2480 |
| `Server.UnrestrictedUnlocks` | false | the licence apply 0x008527D0, cached at 0x008527E1–0x00852806 (static 0x015714B4), read at 0x00852910 (instructions inside it); non-zero unlocks every licence item |
| `Server.DisableFinalize` | – | gates the stats finalize 0x0084CB90 |
| `Client.IsSpecialEdition`, `Client.LimitedMainMenu`, `Game.RetailServers`, `Server.AILooksIntoCamera`, `Server.Crosshair`, `Server.ShowHoldGroundFailures` | – | listed |

## 4. Session and offline multiplayer

| Address | What it does | DC0 |
|---|---|---|
| 0x0143C898 (`.rdata`) | menu command table: 574 name / id pairs; `startSingleplayer` 7, `joinMultiplayer` 8, `hostMultiplayer` 9, `hostMultiplayerLocal` 0xA | data |
| 0x0077BC10 | main-menu dispatcher (UI, name, arguments; pops 8); its switch at 0x0077BC8C (byte table 0x0077D964, jump table 0x0077D8B0) | start |
| 0x0077BEC3 | the shared handler of ids 9 and 0xA: builds a 0x110-byte StartRequest (local when id is 0xA; level = "Levels/" + the first argument) and queues it through 0x00956E10 (UiManager +0x82CD0) | not a start in DC0 (inside 0x0077BC10) |
| 0x00951E00 | UiManager's start-request consumer: case 0/1 sends host-game message 0x13 (built by 0x00918D70, 0x38 bytes: level +0x28, isLocal +0x34) on channel 0x28; the campaign sends message 0x10 (0x00918CA0) | start |
| 0x0056A890 | Session onMessage: switch on 0x10–0x17 (table 0x0056AA48). 0x13 → 0x0056A959: level to +0xB8, isLocal to +0xD4, +0xD5 = 0, +0xD0 = 1 (multiplayer), state 5. 0x10: +0xD0 = 0, +0xD4 = 1. 0x17 = abort | not a start in DC0 (jump-table handler, KB contradiction K28's kind) |
| 0x0056A6D0 / 0x00557150 | session updateState / setState; state 5 runs 0x00565450 | start |
| 0x00565450 | local session start: `Persistence/MP_Template` when multiplayer; creates the in-process server through the object at +0xDC (vtable 0x01418140, create 0x0054B0B0); the client connects to `127.0.0.1` (isLocal) or `localhost` on `Network.ServerPort` | start |
| 0x0054AEE0 (choice at 0x0054AF2C) | transport choice: singleplayer → 0, else 2 if the +0xD5 flag is set, else 1; setTransportMode 0x00650E60: 0 in-memory (0x004F1E00), 1 sockets (0x004F1E60), 2 remote (0x005F0F40). In mode 1 the in-process server never listens on PC, so the client times out after about 7 s (message 0x17). OPFOR forces 0 for local sessions | start |
| 0x0085F8A0 → 0x00574FB0 | server level load: "Init AI" → "Spawn entities" → "Load save game" | start |
| 0x00DBC440 | EA game-session join; drops at 0x00DBA466 ("not approved") and 0x00DBA4DE ("ticket mismatch"); not used offline | start |

Session states seen at runtime: campaign 5 → 7 → 13 → 4 → 8 → 6 → 9/14 → 3; offline MP on an MP level 5 → 7 → 13 → 4 →
8 → 6 → 9 → 14 → 3 (3 = match running); a campaign level started as MP (`Levels/SP_005`) stops at 14 (it lacks the MP
game-mode entities). Current truth: [../../../engine/network-offline.md](../../../engine/network-offline.md).

## 5. Menus (EA APT) and the UI manager

| Address | What it does |
|---|---|
| 0x0077BC10 | main-menu dispatcher (section 4) |
| 0x00753540 → 0x0095E680 | generic command entry; 0x0095E680 also handles the real persona-login response (case 0x2F, storing ClanTag / LastPersona) |
| 0x00929C40 | command name → id lookup |
| 0x00920360, 0x00588910, 0x00588940, 0x009299B0 | menu event: acquire, add string, add value, queue (values from MakeBool 0x00F7C600 / MakeString 0x012FBB40, cdecl) |
| 0x00929A70 | sendMenuEvent (simple events) |
| 0x0095B316 | the extern-property switch case serving `isLive`, `canEnterMultiplayer`, `hasMultiplayerPermissions`, `controllerConnected`, `hasConquest` (a case label inside the getter; DC0: inside the function at 0x0095A1B0) |
| 0x005ECF60 | server-list record constructor (0xF0-byte records; the list at UiManager +0xC8958) |
| 0x00956A80 | server-list row writer |
| 0x00958BF0 | rebuilds the rows and fires `activeArrayReady` |
| 0x00951480 | builds the level catalogue (UiManager +0xC3F34) from the `*_description.dbx` files; mode keys CONQUEST, RUSH, SQRUSH, SQDM, exact and case-sensitive |
| 0x0095DE00 | matchmaking events (queryBegin, queryEnd, pings, details, join) |
| 0x00788F94 | where `redeemStop(bool, msg)` is sent (an instruction; DC0: inside the function at 0x00788DB2) |

Findings:
- Commands seen: `postGetServers`, `startServerListMatch "id,pw"`, `presenceRequestOnline`, `presenceLoginAccount
  "name,tag,c1,c2,region"` (empty tag "-1"), `redeemCode <CODE>` (upper-cased), `hostMultiplayerLocal`. The event
  `presenceLoginAccount(mail, password)` makes main_root open the LOGIN_ACCOUNT dialog pre-filled; `redeemStart`,
  `redeemStop(bool, msg)`.
- `extern.isLive` means "running inside the engine"; set false, the menus switch to authoring-tool behaviour (raw
  localisation keys, mock data). `mainRoot.goOnlineAnd(cb)` (main_root offset 0x3E75) gates online pages.
- Server-list record fields: address +0x48 (non-empty or the row is greyed out), name +0x54, level +0x60, game-mode key
  +0x6C, players +0x84, max +0x88, ping +0x90, ids +0xE0 / +0xE4, flags +0xEC.
- APT format: menus are `SwfMovie` resources (BIGF archives with `.apt`, `.const`, `.geo`). `.const`: header, movie
  offset, count, `{type, value}` entries (1 string, 4 register). `.apt`: characters tagged 0x09876543 (1 shape, 2 text,
  3 font, 5 sprite, 7 image, 9 movie); frames `{count, itemsPtr}`; items 1 Action, 2 FrameLabel, 3 PlaceObject (0x40
  bytes: matrix ty +0x24, name +0x34, clip events +0x3C), 4 RemoveObject, 5 BackgroundColor, 8 InitAction. Bytecode is
  AVM1 plus EA opcodes (below 0x80 no argument; B4–B7 unaligned immediates; pointers, branches, ConstantPool,
  PushData and DefineFunction arguments 4-byte aligned; A2 / AE / AF / B0–B3 index the current ConstantPool, inherited
  by nested functions; 0x59 / 0x5A push 0 / 1, 0x73 / 0x74 push true / false; A6 EA_SetStringVar with an aligned
  pointer sets labels).
- **PushData value lists are converted in place at load**: a list referenced by two PushData instructions crashes the
  game while the menus load.
- `dice.Dialog` is defined in main_root, main_nav and main_popups (the first to load wins): dialog changes go in all
  three. main_nav: page router `mainRoot.switchPage` near offset 0x1AA02; MP dropdown sprites `mp_quickmatch`,
  `mp_wag`, `mp_stats`, `mp_leaderboards`, `mp_findmatch` in sprite 192 (`submenu_mp`, list built near 0x45779);
  start-page buttons `play_now_btn`, `continue_btn`, `login_btn`.

## 6. Player profile and join

| Address | What it does |
|---|---|
| 0x0055DFB0 | the client's sendJoin (client vtable +4, prologue `55 8B EC 83 E4 F8`): builds the join message from the player-name string at client +0x1604 (empty from the constructor 0x005585A0) and the local player profile (the member at +0x54 of the static 0x015713D8) |
| 0x005EE9C0 | player-profile constructor; clan tag string at +0x1E28, rank at +0x2860 |
| 0x0059EDD0 | sets the clan tag, cut to 8 characters |
| 0x00743A70 | clan-tag validation: letters and digits only |
| 0x00841930 | without an EA persona the server names the local player "Human player" with id 1 (string 0x01433338) |

## 7. Persistence: unlocks and stats

| Address | What it does |
|---|---|
| 0x00865D70 | server-side join → the per-player stats object 0x0085F7B0 |
| 0x007E9960 / 0x007E86A0 | stats object constructor / defaults (size 0x140F8) |
| 0x00848AC0 | stats lookup on the stats service (the pointer at 0x01566B64) by the player's +0x18 |
| 0x0085AED0 | stats request (never answered offline) |
| 0x008639D0 | Unlocks compute (manager, player, stats; pops 8): 11 kit-score buckets (`sc_general … sc_support`, manager +0x12F8, 0x00857910) and the 50-entry rank table (manager +0x1324, stride 0x3C, threshold +0x24, item +0x38 → the item's id +0x40 and bit +0x4C; 0x00852990, the sum of `sc_award/vehicle/assault/demo/recon/support`) |
| 0x008527D0 | Unlocks applyLicenses (table, player, stats, state; pops 0xC): state bit words +0x94, bit count +0x9C, changed flag +0xA4 |
| 0x00871620 → 0x0086BEB0 | the normal stats answer (message 0x2A / 0x10) |
| 0x007D6BF0 / 0x007D26C0 | Stats get / set (existing names only) |
| 0x0084CB90 | stats finalize (callers 0x00858560, 0x00858590, 0x0086FAD0, 0x00687EC0): hands changed stats objects to the listener at 0x01566B68 (its vtable 0x01433AF8 slot +0x20, original 0x00841830) |
| 0x00863FB0 / 0x00866B20 | stat events queued on the service (+0x2C) |

Findings: data in `Persistence/Weapons.dbx` and `Persistence/Specializations.dbx` (mp2_common / nam_common `ingame`).
`PersistentWeapon` has `Licenses` (required) and `AdditionalLicenses` (alternative). Licence ids: `ka/ke/km/kr`
SPECACT kits, `nam` Vietnam, `sa/se/sm/sr` kit shortcut packs, `le` Limited Edition, `vet` Veteran, `gst` GameStop.
Unlock bits follow the order of the Unlock-type entries: f2000 3, u12 7, qbu88 11, uzi 15, m60 19, mcs 27, s12k 34,
trad 41, mp412 45, m1a1 50, m1911 51, g3 53, mk14ebr 54; specializations `sp_*` from 62. `le` gates only m1911,
m1a1 (Thompson) and trad (tracer dart), which are also rank rewards (ranks 3, 9, 10). The stats object: a map at +0x98
(anchor +0x9C, first node +0xA0; node name +0x10, value float +0x14, changed +0x20), object changed flag +0x140F0,
owner id +0x08, owner name +0x10. Stat names include score, rank, form, level, kills, deaths, sc_squad, time,
veteran, elo, accuracy, webvet. Current truth: [../../../engine/persistence.md](../../../engine/persistence.md).

## 8. AI

**Architecture (strings and type data):** 32 goals (GoalAttack, GoalSearchAndDestroy, GoalMoveToCoverPosition,
GoalMoveOutOfCover, GoalHide, GoalSuppress, GoalInvestigateEnemy / Event, GoalMoveInFormation, GoalMoveInCombat,
GoalChase, GoalEvasive, GoalFindAttackPosition, GoalReload, GoalPilot, GoalAirAttack, GoalStationaryAttack,
GoalShootAtObject, GoalFireAtArea, GoalTeleport …); behaviours with creators (Fire, FireAtArea, Suppress, MoveTo,
MoveToValid, Chase, Melee, Reload, SwitchWeapons, Look, LookAround, LookAtSpecified, ChangePose, AlignGunner,
TurnGunner, FlyTo, Teleport, Stunned, Idle, IdleAnimation, ScriptedAnimation, SpecialMovement …); plans
PlanMoveToInfantry / Special; squad behaviours (Combat, Defend, SearchAndDestroy, MoveInFormation, AirCombat,
RandomWalk, Idle, ShootAtObject, Interlude); cover (CoverSearch, CoverData, CoverEntityData, crouch / stand cover
states); vehicles (AIVehicleBehaviourData, AIVehicleTypes, helicopter pathfinding search steps and waypoint
interpolation distance).

| Address | What it does | DC0 |
|---|---|---|
| 0x00E610B0 | BotManager (`evacuateImmortalsFromArea`) | start |
| 0x00EEF450 | the " Bot id: " string's user | start |
| 0x00574FB0 | server level load: AI init runs only if a gate reached through the static server object 0x01566B18 (its +0x20 member's +0x1C) is 0 (else the branch 0x00571F10), the level's HasAI byte (+0x3AE) is set, and Server.IsAiEnabled is true | start |
| 0x00575046 | the HasAI byte test (compare level +0x3AE with 0, skip to 0x005750B3): OPFOR's force_ai sets the byte here (2026-10-20) | not a start in DC0 (inside 0x00574FB0) |
| 0x005B4B20 → 0x005B33C0 | AI init with the difficulty (0 Casual / 1 Normal / 2 Hard, plus `Ons_*` profiles in Napisal's data): loads AI/Behaviours, Settings, Orders, Difficulty, Formations, Squads, Animations; singletons in the object at 0x018903EC (+0x498 settings, +0x4A0 orders, +0x4A4 difficulty) | start |
| 0x005958F0 | AI set-active: HasAI and Server.IsAIEnabled, stored at +0x10 of the object at 0x01894180; read back by 0x0057EE10 | start |
| 0x005AF5F0 | path data (level +0x3AD = HasFlyingAI → 0x0059A140) → 0x005A89F0 → 0x00F2EFF0 → 0x00F1B980 (the Kynapse world with its services; loads `…/PathData.hpd`); folder names from 0x005AE8F0 | start |
| 0x0059E190 | per-frame AI update (server thread) | start |
| 0x013A6DA0 | LevelData constructor; bytes +0x3AC..+0x3B0 (SP_005 at runtime: 0 0 1 1 1) | start |

Live results (2026-10-14, OPFOR's offline MP path): `Levels/MP_005GR` loads but AI init does not run (HasAI false);
`Levels/SP_005` as MP runs AI init (difficulty 1), the active flag, path data, the Kynapse world and the per-frame
update, without a crash. Level-side AI entities: SoldierSpawnEntityData (Team, Amount, SpawnDelay,
InitializedSpawnDelay, AllowMulipleSpawn, Immortal, Vehicle + VehiclePos, Squad, AlternativeSpawnPoints, SoldierKit,
Template, PlayerType SSAiPlayer | SSHumanPlayer, OnSpottedType, HumanTargetPreference, LodDistance, SpawnEnemyRadius,
TryToSpawnAwayFromSight, SpawnSoldierFromBeginning, SoldierSquadId); SquadEntityData (Soldiers, Formation, SquadId,
BaseReadiness, SquadStartDispersed); the order entities (Area, Patrol, SearchAndDestroy, FollowClosestHuman,
FollowAISoldier, JoinSquad, ShootAtObject, FireAtArea, AimAt, Interlude, Change, Cancel, ChangeFormation,
ChangeReadiness, RandomWalk, with common fields Squads, Soldiers, IssueOrderDelay, IsUrgent, ReissueIfSoldierIsKilled,
readiness events, Stance, SpeedState, AimState, UnspawnOnComplete / Fail); AI/Settings.dbx (AISettingsData) and
AI/Difficulty.dbx (DifficultyModesData → DifficultyData: health, accuracy, reaction, helicopter hover,
StickyBoxModifier, SnapBoxModifier, SuckZoomModifier, UsePitchZoomSnap). Current truth:
[../../../engine/ai-navkit.md](../../../engine/ai-navkit.md).

## 9. Navigation (Kynapse)

### 9.1 Files and loaders
- Stock path data `Output/win32/ai/levels/<level>/{infantry,vehicle}/pathdata.hpd` exists only for the 13 campaign
  levels (sp_009 has no vehicle data), 0.17–24.7 MB. Format: the magic "Kynogon HPD", then 2, 2, the sector count
  (+0x14), 1, …; one KynogonRuntimeMesh block per sector; little-endian; no tool metadata; identical on Xbox 360.
- Per level: `Levels/<lvl>/Precomputed/{Infantry,vehicle}/SectorOffsets.dbx` (PathdataSectorOffsets: XOffset,
  ZOffset). Level data: PathfindingTypes, DestructibleLocalPathfindingParts, PathObjectCount,
  MaxLocalPathfindingObjects. Object flags: ExcludeFromPathfinding, ForbidPathfinding, AllowPathdataSeeds,
  NeedsDetailedPathfinding, LocalPathfinding, DisablePathfinding.
- Loaders of `%s/%s.hpd`: 0x011709A0, 0x011707A0, 0x0116DCC0, 0x011C6540; `/PathData.hpd` in 0x00F1B980. Path finders
  Mpd CPathFinder (AStar, FollowPath), Fpd CPathFinder (ComputePath, FollowPath), Fpd CPathDataManager.

### 9.2 The generator compiled into the client (2026-10-14)
Its source files (FrostbiteMpdBuilderStep, FrostbiteMultiMeshBuilderStep) and classes (CMultiMeshBuilder, CAiMeshGen,
CPreLinker; PathdataGenerator, InfantrySeeds, PathdataCollisionModel, PathdataSectorOffsets) and messages ("No seed
found, write empty pathdata for sector", the local-rebuild warning, the "generation continues" message) are in the
image.

| Address | What it does | DC0 |
|---|---|---|
| 0x00F299A0 | the build driver (generator object in ECX): sets up the chain (0x00F29860 with mode 1), gets the MapBuilder, MpdBuilder, MultiMeshBuilder and SectorsMaker steps (0x01096840 by name), runs the stages "Dividing sectors" → "Generating seeds" → "Generating maps" → "Linking meshes" → "Linking graphs" → "Building hierarchical database", logs progress through the logger at 0x018947D4, stores results at +0x118 / +0x11C. **Orphaned**: no callers, no stored pointer, no direct call or jump anywhere in `.text` | start |
| 0x00F29860 | initialises the build chain (frees the old config +0x7C and world +0xA0, builds the config with 0x00F23ED0 and the Kynapse world with 0x0105FA90, wires the steps with 0x00F27140 for mode 1; error text at +0xD8) | start |
| 0x00F23ED0 | Kynapse world configuration (OneMeter, services; mode 1 adds BuildChain and calls 0x00F194F0; loads an optional `<Mode>World.xml` with 0x010529B0, absent from the game data). Mode names at 0x0151D794: 0 Minimal (runtime), 1 BuildChain (generator) | start |
| 0x00F27140 | wires the generator into MapBuilderStep (+0x138) and AutoSeedStep (+0x194), so **automatic seed placement exists**, and stores the generator at 0x018947CC | start |
| 0x00F194F0 | build-chain configuration: creates CBcSectorsMakerStep, FrostbiteAutoSeedStep, FrostbiteMapBuilderStep, FrostbiteMultiMeshBuilderStep, CBcPreLinkerStep, FrostbiteMpdBuilderStep, plus the Shared section (SectorsDefinitionFile from generator +0x70, SaveToSectorsDefinitionFile, SectorBoxSize, MapBuilderLocalSettingsZone with Pitch / GraphAccuracy / NbSectors and per-zone boxes) | start |
| 0x01066EE0 | per-sector writer ("No seed found…", "WriteEmptyPathData() FAILED"); virtual (vtables 0x014A8404, 0x014B94B4) | start |
| 0x0114DF80, 0x011749B0 | CMapBuilder vtable slot 1, CMpdBuilder slot 4 (Kynapse internals) | start |
| 0x00F07590, 0x00509830 | the generator's sector grid (+0x10..+0x28) and start time (+0x108) | start |
| 0x0137D6A0 | static init registering DICE's classes with Kynapse's class factory | not a start in DC0 (in no function it has) |
| 0x00F0E080 | FrostbiteAutoSeedStep creator (size 0x1A8, vtable 0x014A838C; overrides slots 0, 1, 7; +0x194 = generator) | start |
| 0x00F0E160 | FrostbiteMapBuilder (PgFrostbiteMapBuilder) creator (0x980, vtable 0x014A83C0; base CMapBuilder, constructor 0x01147D60, vtable 0x014C25F0; +0x97C = generator) | start |
| 0x00F07170 | FrostbiteMapBuilderStep creator (0x13C, vtable 0x014A83F4; slot 11 = 0x00F13570; +0x138 generator, +0xD0 map builder) | start |
| 0x00F07200 | FrostbiteMpdBuilderStep creator (0x110, vtable 0x014A8428; slot 4 = 0x00F07280 "Error in MpdBuilder service", slot 7 = 0x00F15CE0 config / input-file errors) | start |
| 0x00F0E2E0 | FrostbiteMultiMeshBuilderStep creator (0xEC, vtable 0x014A8990) | start |
| 0x00F13570 | map-builder step set-up: installs the geometry callbacks (+0x878 point test 0x00F0E210 → the generator's predicates 0x00F07680; +0x880 segment test 0x00F0E270 → exclusion volumes 0x00F076C0; +0x868 0x00EFE7F0 → 0x00B145A0 → 0x00B139A0, a point query; +0x870 0x00EFE840 → 0x00B145C0 → 0x00B12F60, a **ray cast** returning hit position and normal; +0x874 a capsule query 0x00EFE920 → 0x00B13D70, or a box query 0x00EFE980 → 0x00B14000, chosen by settings) | start |
| 0x00F194C0 → 0x00F15F50 | progress callback (generator from 0x018947CC) | start |
| 0x00F23B60 | generator destructor (confirms +0x04 holder, strings +0x64 / +0x70, vectors +0x38 / +0x48 / +0x80 / +0x90 / +0xE4 / +0xF4, error string +0xD8) | start |

Generator object layout (its constructor is stripped): +0x04 physics-query holder, +0x10..+0x28 sector grid, +0x30
float, +0x38 / +0x3C exclusion volumes (stride 0x80), +0x48 / +0x4C predicate callbacks, +0x5C UpMax, **+0x60
PathfindingSettings** (the runtime object of AI/Pathfinding/Infantry or Vehicles: +0x2C DetailedZoneSettings
{NbSectors, GraphAccuracy, Pitch}, +0x3C OutputType, +0x40 generator kind, +0x6C a flag), +0x70 path string, +0x7C
Kynapse config, +0xA0 Kynapse world, +0xD8 error string, +0xF4 / +0xF8 zone boxes, +0x108 start time, +0x118 / +0x11C
results; at least 0x120 bytes. Shipped settings (sp_common AI/Pathfinding): Infantry (StepMax 0.28, StepLength 0.36,
HoleMax 0.28, slope 40, Pitch 0.8, GraphAccuracy 3, NbSectors 32, EdgeRadius 0.41, EntityHeight 1.9, MaxPitch 1.6,
detailed zone 0.2 / 0.5 / 128, PgFrostbiteMapBuilder, PCMSweptSphere, ForbidWater, BuildRoads, UseForbid, ForbidHeight
1, WaterLevelAdjustment -3.5; output Infantry, EntityRadius 0.4, SubgraphBoxSize 100) and Vehicles (StepMax 0.4,
HoleMax 0.75, slope 25–40, Pitch 1, GraphAccuracy 15, NbSectors 64, EdgeRadius 2.51, EntityHeight 4,
PgVehicleMapBuilder, PCMCylinder, UseExclusions, ForbidHeight 5; output Vehicle, EntityRadius 2.5).

**Live runs with OPFOR's `navgen` option (2026-10-14, SP_009):**
- The generator settings are at LevelData +0x36C (an array of PathfindingSettings; StepMax at +0x48, EntityHeight at
  +0x20).
- **Kynapse allows one world by default:** the kernel parameter +8 = 1, written in 0x00F025D0 at 0x00F025EC, becomes
  the world registry's capacity (0x01521EDC → registry 0x01B58504, used +0x14 / capacity +0x18; 0x0109E930 refuses when
  full). The AI's runtime world occupies it; patching the immediate to 2 lets the BuildChain world be created.
- The progress logger at 0x018947D4 is never set in retail (interface: +0x2C write string, +0x5C write int, +0x28 end
  line).
- Kynapse file access goes through DICE callbacks set in 0x00F025D0: open 0x00EAA920 (absolute paths natively, else
  the Frostbite file system; write via 0x004DDBF0 → 0x004DD840), close 0x00E95530, seek-like 0x00E95590, write
  0x00E955D0, read 0x00E95620, seek 0x00E95670, and 0x00EAAA70 / 0x00EAABB0. An absolute output path outside the game
  failed; a path relative to the game folder (`navgen/<level>/`) works. (0x00E95590 and 0x00E955D0 are **not starts in
  DC0**.)
- The physics-query helper holder: the AI manager (the pointer at 0x0189037C; vtable 0x01419FA0, constructor
  0x005AB820, created in 0x005B4840) owns one at +0x130.
- **Result:** stages 1 and 2 complete (BuildChainWorld.xml, Sectors.xml, the `.autoseed` files); stage 3 starts
  (sectors 2/9, 3/9, empty `.aim .udg .pdl .fdl .fsg` files), then **CMapBuilder requests a FLEXnet (FLEXlm) licence
  for the feature "CMapBuilder"** (error -1,359): a modal "Kynapse License Error" dialog, and the game exits when it is
  closed. The runtime licence string does not cover the generator. **Decision: OPFOR does not bypass this licence check
  or supply a licence file**; the built-in generator is not used, and path data comes from existing data or OPFOR's own
  generator (NavKit). The earlier plan for a first run (allocate a generator object, call the driver) is superseded.
- The runtime world (0x00F2EFF0 → 0x00F1B980, mode Minimal) checks the Kynapse runtime licence string separately
  (through a thunk of 0x0105F620).

### 9.3 Engine physics queries (DICE code; used by OPFOR's `[dev] navsample`, 2026-10-14)
All are member functions on the **holder** (they load the helper from it); the helper keeps the Havok world at +4 and
two skipped-body lists at +0x0C / +0x18.

| Address | What it does |
|---|---|
| 0x00B145C0 | sphere cast (start, direction, radius, length, hit position, hit normal; pops 0x18; returns a bool): the sphere from 0x00B07830, the cast through 0x00B12F60 (world vtable +0x34) with two collectors; vectors read as 16 bytes; a cast that starts inside geometry hits at once |
| 0x00B14640 | capsule overlap at a position (radius, height; segment ± height × 0.5, the constant at 0x014D9488, along y; pops 0xC) |
| 0x00B145A0 | point / sphere proximity query (world vtable +0x3C) |
| 0x00B0D370 | the closest-hit ray collector's add-hit (vtable 0x014573D8): keeps the contact (+0x10 position, +0x20 normal / distance) and the two root collidables at +0x50 / +0x54; the +0x54 body's shape vtable tells the hit: 0x01454D14 terrain, 0x01483B38 objects, 0x01483378 soldiers (hits 1.3–1.5 m over the floor at squad spawns, corrected 2026-10-19) |
| 0x00EFE360 | FrostbiteAutoSeedStep slot 7: a point query (position, radius) through the generator's +4. Stage 2 on sp_01 probes only the sector perimeter lines 1.6 m inside each edge, every 0.8 m, swept down from the box top in 0.4 m steps with radius 0.4 (1,044,900 queries); the `.autoseed` files stayed empty (the behavioural write-up is NavKit's KYNAPSE_SPEC §3.5–3.7 in the suite) |

### 9.4 Runtime pathfinding (2026-10-19 / 10-20, OPFOR's probes and targeted disassembly while diagnosing NavKit's SP_004_B file)

| Address | What it does | DC0 |
|---|---|---|
| 0x0107FE80 | go-to (pathfinder; from, destination, force): records the destination (+0xF8..+0x100); if DataMode (+0x24: Flat 1, Hierarchical 2, default 1 in the constructor 0x01080CC0, parsed near 0x01082134) is 1 it computes the path in the call, else returns true at once. "True" means "request accepted". **BFBC2 runs Flat** | start |
| 0x0107F620 | the Flat compute: a state machine over an asynchronous path query (+0x7C; steps linked at +0x40, status object at +0x14 with status +0x10, 5 = done; failed / aborted at +0x38 / +0x30; created by 0x0106DD10, polled by 0x0105C440 done and 0x0105C480 failed). Returns false from seven exits: 0x0107F8E1; 0x0107F9B0 (the resolver, the game's 0x00F095C0 through the pathfinder's +0x1F4 slot +0x14, left the start / destination id +0xA8 / +0xAC at -1); 0x0107FABE / 0x0107FB0D (the result set lacks the start / destination id: 0x0105C4C0, a binary search per step through 0x0108D5E0 / 0x0108D550); 0x0107FC33 / 0x0107FCB2 (the ids are equal); 0x0107FD6B (the second search stage 0x010795E0 returns 0, 1 or 2; 3 done, 4 continue; 2 = its reached-node list at 0x01B9B080 is empty). The reason is at +0x110 (1 start, 2 destination, 3 later stage) | start |
| 0x00F095C0 | point → route node: the point query 0x00F09360 (or 0x0107ADD0 with a point wrapper), else the snap 0x00F01250 (a failed snap stores id -1 and returns true); then 0x01086CE0 | start |
| 0x01086CE0 | node lookup (six arguments, pops 0x18; point struct first, a cached id fifth, -1 for none): checks the query chain with 0x0105C440 (every link's status 5, failed / aborted clear), then the resolver 0x0105ED80 (0 = success); a cached id reads the record through the typed-slot getter 0x01075FF0; a second resolver call is the fallback. Exits 0x01086DA3 / 0x01086E26 (true), 0x01086E32 (false) | start |
| 0x0105ED80 | gathers route nodes within ±R of the point (R = the largest DistEdgeMax over the query's sector graphs; 15.0 m on SP_004_B) and takes the first that passes its checks (in the result set, edge / link checks, a straight-line navmesh test), recording each rejection as a bit. On SP_004_B every resolution took the nearest node with no rejection | start |
| 0x010B1AB0 | the go-to caller (probe after the call at 0x010B1C07): reads the path (16-byte points), sets a state: 1 when the last point equals the destination exactly (compare 0x00EFDA00), 0 when empty or ending elsewhere, 2 for no path (then resets and calls 0x01078DF0) | start |
| 0x010B2400 | the path reader: state 2 or an empty state-0 path → no follow; a non-empty state-0 path goes through a check and, when false, joins state 1's branch at 0x010B2467; a path not followed retries about 9.6 s later. With DICE's SP_004_B file a running squadmate re-requests about 200 times a second, every request state 1 | start |
| 0x01046AA0 | Kynapse memory release (through the free callback at 0x01521ECC; manager at 0x01B58518): what the probe first called "Kynapse error". At shutdown after exit, a release from 0x010A248A reached it after the manager was destroyed, landing in the pure-virtual-call handler 0x00401090 (return 0x01046AB3): **NavKit's unload crash**, not with DICE's file; gone once NavKit wrote each sector's nodes sorted by id (2026-10-20) | start; 0x010A248A and 0x00401090 are not starts in DC0 |
| 0x010A1970 / 0x010A22D0 / 0x010A2450 | the shutdown chain: an object (vtable 0x014BBE98) whose +8 member (vtable 0x014BBEE4, destructor 0x010A22D0) holds an array (+4, count +0x18); its vector deleting destructor 0x010A2450 resets each 20-byte element to Kaim CObject (vtable 0x014C1EE0) and frees it; 10 elements at shutdown with either file, so the count was not the cause | 0x010A2450 is not a start in DC0 |
| 0x0108F190 | listener registration (callback + context pairs, capacity 16, doubling; growth frees old arrays: returns 0x0108F2D5 / 0x0108F2DF) | start |
| 0x00F209F1..0x00F20C8E | sector offsets at level load: builds `…/PathData.hpd` and `<level>/Precomputed/<kind>/SectorOffsets` (strings 0x014A93D0, 0x014A93E0), loads the asset as a typed resource (0x004655D0), passes its +0x1C (XOffset) as SectorOffsetX and +0x18 (ZOffset) as SectorOffsetZ, then SectorSize and SectorOverlap (strings 0x014A93C0 / 0x014A93B0 / 0x014A93A4 / 0x014A9394; used again at 0x01090873..0x0109090C). A missing asset gives offsets 0 (probes at 0x00F20AD2 / 0x00F20B48 / 0x00F20BB0), and lookups in offset-dependent sectors fail (ONS_MP_002 sector 0x30a) | not a start in DC0 (inside 0x00F1B980) |

What this asks of path data: each sector's node array sorted by id as an unsigned value, border nodes (flag
0x80000000) last; bit 16 of a node's `c` field marks the copies of a border node in sectors that do not own it (one
owner per border node); and route nodes near the AI's order positions (a go-to failed in the second stage while the
nearest node was 3.6–6.3 m away). Current truth: [../../../engine/ai-navkit.md](../../../engine/ai-navkit.md).

## 10. Input, controllers and aim assist

| Address | What it does |
|---|---|
| 0x007D2480 | reads Client.UseGlobalGamePadInput; merges a global pad state of 0x12 buttons (0x0150A470) |
| 0x0092A160 | the menu flag `controllerConnected` |
| 0x0057A3C6 | the per-frame aim-assist gate: if Game.AutoAimEnabled and the soldier / weapon object's +0x46 → 0x006F3D70 applies auto-aim (an instruction; DC0: inside the function at 0x00579DC0) |
| 0x00832790 | soldier constructor; caches the setting at 0x01571369 |

Input data types: EntryInputActionMapsData, EntryInputActionMapData, PadInputActionData, the InputDevice pad buttons /
axes / POVs / keys / mouse buttons, per-axis deadzones, zoomed / non-zoomed sensitivities, rumble data,
SimulateJoystickAxis; GameSettings.ini [GstInput] (Scheme0..4 InputType / FlipY, Sensitivity0..5, Vibration,
InputAcceleration). Aim assist data: SoldierAutoAimData / AutoAimData (inner / outer boxes, snap and sticky scales,
KeepStickyAimTime, AngleToTargetSnap, UsePitchZoomSnap, UseAutoAiming, LockOn*) and the aimer DefaultHaloAimer (Suck*
magnetism, input polynomials, yaw / pitch speed and acceleration). The setting is true by default; on PC the aimer's
Suck* values are 0 in the data. The meaning of +0x46 was unknown (2026-10-14). Current truth:
[../../../engine/input.md](../../../engine/input.md).

## 11. Data formats

| Format | Findings |
|---|---|
| `.fbrb` bundles | "FbRB", a big-endian part-1 length, gzip header, gzip or raw payload; header: 2, string table, 24-byte entries (name, flags, payload offset, size, size2, type), a zipped byte, payload size (all big-endian). `Package` bundles are patch overlays over `Dist` (changed entries and *deleted* markers). Same on Xbox 360. Added 2026-10-27 to 10-31: the uncompressed async `ondemand_*` bundles align each entry to 4096 (0xBF fill, header region zero-padded to 4096, payload length = last entry's offset + size2, size2 = size - 64); `streaming_sounds` / `streaming_vo_en` put 64 bytes of 0xBF between entries and pad the header region to 4 |
| Binary DBX | a string table (big-endian offsets) and LEB128 tags (container, string, number vector, bool); partitions of typed instances with GUIDs; vectors keep an uninitialised fourth component on PC. Same on Xbox 360. DbxEdit limits (2026-10-21): `setfield` on a ref field does not change the ref (it reports success and writes the value as element text; use `copyfield` from an instance holding the wanted ref); `import` types an unmatched field from nothing, so new PathdataSectorOffsets offsets were written as floats where DICE stores big-endian 4-byte integers (import under the reference's GUIDs with `--like`, then `replace` / `partguid`). The runtime names the asset `<level>/Precomputed/<kind>/SectorOffsets` (string 0x014A93D0) while DICE's Name fields say `precomputed`: the lookup ignores case or goes by entry path |
| Level description | `Levels/<X>_description.dbx` (LevelDescriptionAsset): LevelName and Description {Name, Description, LoadingMovie, AttackerTeam, Music, MinimapTexture, GameMode, StartDelayTime, FactionTeam1/2, KitImages …}; game modes conquest, goldrush (Rush), squadrush, teamdeathmatch (Squad DM), singleplayer, `singelplayerfirstlevel` (sic), and `nam*` for Vietnam |
| Level data | `Levels/<X>.dbx` (LevelData): Objects, EventConnections, MaterialGrid, Covers, VoiceOvers, HasAI, HasFlyingAI, PathfindingTypes, PathObjectCount, MaxLocalPathfindingObjects, SpawnPointManager, LevelDescription, DefaultFOV, InfantryFOVMultiplier, FriendlyDamageModifier, MaxVehicleHeight, Hardcore*Modifier …; entities in the same partition wired through EventConnections |
| Object pathfinding flags | on blueprints; on sp_01 ForbidPathfinding is true for rocks, boulders, cliffs, stone formations, palms, big trees, trench camo, wreck parts and barrels (27 blueprints, 983 placed instances); dynamic props carry no flags |
| Placements | single objects are ReferenceObjectData (ReferencedObject + Transform); static-model groups, forest and middle growth are CompositeHavokAsset (`Levels/<X>/<group>_HavokAsset.dbx`: Assets and row-major 4×4 Transforms, translation in the last row); the `.res` is a DICE index table and a Havok packfile with one prototype body per asset type |
| Havok assets | Havok 5.5.0-r1 binary packfiles (magic `57E0E057 10C0C010`) after a DICE header; `__classnames__`, empty `__types__`, `__data__`; virtual fixups; collision mostly hkpStorageExtendedMeshShape subparts (hkVector4 vertices at +0x08, 16-bit indices at +0x14 in fours) and hkpConvexVerticesShape |
| Terrain heightfield | `Terrains/<X>/<X>.Heightfield-000.res`, loader 0x00F31250: six bound floats (sp_01 ±1024 m, y 0…1000), resolution 2048, 8, 9, a byte, material rows 2048, 0, the sample count, u16 heights from offset 0x31, then physics-material runs (row index table, then length / material pairs; decoder 0x00F2FF70; sp_01 is one material). The `-MaterialMap.res` (visual materials; loader 0x00F33320) is not decoded further. The Dec 2012 patch replaced only `<X>.Visual.res` |
| Mesh sets (2026-10-27 to 10-31) | a LOD's size field is its MeshData's vertex bytes + index bytes + 12; SkinnedMeshSet is the rigid layout without the flag byte, then the bones its parts use and their name hashes; a third-person weapon mesh can draw with its first-person partner's shader set; parts carry their own bone palettes; vertex layouts live in the level's shader database |
| Weapon bones | every weapon bone of the soldier skeleton (`characters/skeletons/ske01`, a Granny model in DICE's packing: a string table, then a 32-bit Granny 2 file whose names index it) binds at the weapon root; what a part on jntWpn_6 / jntWpn_7 shows depends on the animation's offset of that bone from jntWpn_1 (the rifle-grenade animations put both at the muzzle; the stock Garand's leave them at 0) |
| Weapon display names | a weapon's Name is looked up in `Menu/shared_config.dbx` (UISharedConfigAsset, Package `async/startup-00`): PersistentWeapon entries give NameSID / DescriptionSID / Abbreviation, kill-message entries a PresentationSID; stats categories in `Awards/WeaponCategories.dbx` |

**Engine sites found during the console Onslaught, Mark V and WW2 weapon work (2026-10-27 to 10-31):**

| Address | What it does | DC0 |
|---|---|---|
| 0x004EB4B0 | the loader's reference reader (pops 0x10): an element flagged as a reference with no "ref" value dereferences a null string at 0x004EB538 (console input data in a PC level) | start |
| 0x006EA340 | the voice-over set-up walk (cdecl): at a ReferenceObjectData (type 0x01C11E64) it reads the blueprint's Object (+0x78, then +0x50) unchecked; a null one crashed at 0x006EA3F0 | start |
| 0x00870070 | the game-event dispatcher (type at +0x88; 3 = player killed) → 0x0086DC90 (returns at once with no victim player) → kill scoring 0x0086C070 (PointSystemParams.KillScore at +0x360) → award 0x0086BE20 (entry +0: its P_POINT_ key). Kills of AI soldiers score nothing offline; `killprobe.cpp` was to find where | 0x00870070 is not a start in DC0; the rest are starts |
| 0x01C25870 | the field table entry of CapturePointEntityData.OnlyTakeableByTeam (an int at +0x84); the code reading it was not yet identified (`captureprobe.cpp`) | data |
| 0x00920360, 0x00588910, 0x00588940, 0x009299B0 | HUD events from the DLL: new event, add string, add value, send → `_root.gameEvent` (the Onslaught stopwatch, `onslaught_hud.cpp`) | start |
| 0x0098BD6E | renderer crash site: Isla Inocentes' console road / stop signs, when drawn (open) | not a start in DC0 (inside 0x0098BCE0) |

## 12. Multiplayer levels and the spawn system

Stock MP levels (the main data of every launch MP level compared; identical on Xbox 360): HasAI false, HasFlyingAI
false, no PathfindingTypes, no SpawnPointManager. Each base and each flag / objective area has a team-owned
SoldierSpawnEntityData (Amount 1, Enabled) with 4–12 AlternateSpawnEntityData points (16–140 per level), plus
VehicleSpawnEntityData (1–60), SquadData (9–18), TeamEntityData, AutoTeamEntityData, HumanPlayerEntityData,
TeamFilterEntityData; Rush adds LifeCounterEntityData (tickets) and MissionObjectiveEntityData. Many spawns human
players use are marked `PlayerType = SSAiPlayer` with SpawnDelay 15 (Arica Harbor CQ 8/8, White Pass CQ 7/7, Nelson
Bay Rush 11/13, Atacama CQ 7/8), others SSHumanPlayer with delay 0 (Laguna Alta); the field does not affect human
spawning. Whether they spawn AI when AI is active was untested.

Stock catalogue (the engine's level catalogue, logged by OPFOR):

| Map (level id) | Conquest | Rush | Squad Rush | Squad DM |
|---|---|---|---|---|
| Panama Canal (MP_001) | MP_001 | | MP_001SR | MP_001SDM |
| Valparaiso (MP_002) | | MP_002 | MP_002SR | |
| Laguna Alta (MP_003) | MP_003 | | MP_003SR | |
| Isla Inocentes (MP_004) | | MP_004 | | MP_004SDM |
| Atacama Desert (MP_005) | MP_005 | MP_005GR | MP_005SR | |
| Arica Harbor (MP_006) | MP_006CQ | MP_006 | | MP_006SDM |
| White Pass (MP_007) | MP_007 | MP_007GR | | MP_007SDM |
| Nelson Bay (MP_008) | MP_008CQ | MP_008 | | MP_008SDM |
| Laguna Presa (MP_009) | MP_009CQ | MP_009GR | MP_009SR | MP_009SDM |
| Port Valdez (MP_012) | MP_012CQ | MP_012GR | MP_012SR | |
| Harvest Day (BC1_Harvest_Day) | _CQ | _GR | _SR | _SDM |
| Oasis (BC1_Oasis) | _CQ | _GR | _SR | _SDM |
| Cold War (MP_SP_002) | | MP_SP_002GR | MP_SP_002SR | MP_SP_002SDM |
| Heavy Metal (MP_SP_005) | MP_SP_005CQ | | | MP_SP_005SDM |
| Vietnam: Vantage Point, Hill 137, Cao Son Temple, Phu Bai Valley, Operation Hastings (NAM_MP_002/3/5/6/7) | …CQ | …R | …SR | …SDM |

Campaign levels: SP_01, SP_02, SP_03, SP_003_B, SP_04, SP_004_B, SP_005, SP_005_B, SP_006, SP_007, SP_008, SP_008_B,
SP_009.

## 13. Network behaviour

The client talks to EA services (FESL / Theater-style login and matchmaking over WS2_32, web content over WinHTTP from
`easo.ea.com`, ICMP pings, NetBIOS adapter queries). OPFOR's network guard keeps everything on loopback
(DEVELOPMENT_NOTES §2); offline matches use the in-memory transport, so a match opens no sockets at all. Current
truth: [../../../engine/network-offline.md](../../../engine/network-offline.md).

## 14. Open questions (as of 2026-10-31)

See [AUDIT.md](AUDIT.md). The soldier +0x46 flag (aim assist); the generator's sector-grid fields (+0x10..+0x28) and
which perimeter transitions become seeds (the `.autoseed` output stayed empty); whether AI soldiers count as players
(scoreboard, tickets, objectives); whether stock SSAiPlayer spawners spawn AI when AI is active; the meaning of the
level-load gate through 0x01566B18 (section 8); where in-round results accumulate before the stats commit; what fills
the second search stage's reached-node list (0x01B9B080); and why a go-to needs a route node near the order position.
