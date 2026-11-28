# Project OPFOR BFBC2 development notes: a cleaned digest

> **KB4 (2026-11-28):** cleaned chronological digest of the private source (<private>/opfor-research/DEVELOPMENT_NOTES.md, 229 KB); decompiled code, decompiler auto-names and reconstructed script removed. The full notes stay private.

The source was project-opfor-bfbc2's running engineering log, kept from 2026-10-13 to its last edit on 2026-11-27. It is
organised by subsystem, not by date. This digest keeps its facts, findings, decisions, dates and addresses in two
parts: the standing reference (what each subsystem is and how it works, as of the last edit) and a dated timeline.
Functions the decompiler never named are written "the function at 0x...". Every address is for the PC client build
795745 (`BFBC2Game.exe`, 32-bit, image base 0x400000, no PDB or RTTI); the core refused to patch any site whose bytes
did not match.

Addresses rechecked in DC0's database on 2026-11-28 (KB4): 0x77BC10 (the main-menu command dispatcher; the
`hostMultiplayerLocal` handler 0x77BEC3 is inside it), 0x54AEE0 (the client creation that picks the transport),
0x951E00 (the start-request processor), 0x8639D0 (`Unlocks::compute`), 0x8527D0 (`Unlocks::applyLicenses`), 0x7D6BF0
(`Stats::get`), 0x841930 (the offline identity method), 0x76EC30 (the main menu's extern getter), 0x92A160 (the
per-frame UI hook site), 0x105ED80 (the point-to-route-node resolver), 0x4304D0 (the mode-name comparison), 0x84CB90
(the stats finalize), 0x75FCB0 (the game-mod switch), 0x5958F0 (AI set-active), 0x9BC230 (the render state flush):
all function starts. 0x56A890 (the session's message handler) is not a function start in DC0 (a jump-table handler,
as [../../../issues/contradictions.md](../../../issues/contradictions.md) K28 records for the same kind of site).
Fault sites, not function starts: 0x98BD6E (inside the draw-record builder at 0x98BCE0), 0xAB4E58 (inside the function
at 0xAB4E10), 0x107F8D8 (inside the Flat-mode path compute at 0x107F620).

Related public documents: [MP_APPLICATION_LOG.md](../MP_APPLICATION_LOG.md) (the MP application log split out of
these notes on 2026-10-20), [OPFOR_README.md](../OPFOR_README.md), the plans in
[../../../plans/opfor/](../../../plans/README.md) (`STOCK_MP_AI_PLAN.md`, `CONTROLLER_PLAN.md`, `WW2_PORT_PLAN.md`),
[the Onslaught procedure](../../../procedures/ONSLAUGHT_PROCEDURE.md), and the engine articles
[ai-navkit](../../../engine/ai-navkit.md), [network-offline](../../../engine/network-offline.md),
[persistence](../../../engine/persistence.md), [menus-apt](../../../engine/menus-apt.md),
[input](../../../engine/input.md).

---

## Part 1: the standing reference (state at the last edit, 2026-11-27)

### 1.1 Layout and build
- `OPFOR BFBC2.exe` (launcher) starts `game\BFBC2Game.exe` with `game\` as the working directory. `game\` is a copy
  of the base game made by `setup_game.bat` (skipping `dinput8.dll`, `xinput1_3.dll`, Nexus, Register: no Project Rome
  files). The base install is never modified; starting it still runs Project Rome.
- `game\dinput8.dll` is the OPFOR core (`src\dll`): Windows loads it from the exe's folder before the game's entry
  point; DirectInput exports forward to the system DLL. Its modules: opfor, net, patches, probes, hook,
  server_browser, profile, persistence, userdata, navgen, navsample, navquery, levelfix, forceai, sectoroffsets,
  unitcounters, input, padaimer, prompts, stats_screens (+ `stats_model.h`), ui_frame (one per-frame UI hook at
  0x92A160 shared by input, prompts, server_browser and stats_screens), menutree (the main menu's live display tree,
  for the pad cursor), dinput8_proxy; later gamemode, repair, gear, voprobe, boatrelease, horn, inputframe,
  onslaught_hud, killprobe, captureprobe.
- Game-copy files: `opfor.ini` (core settings), `maps.ini` (map and mode catalogue with friendly names),
  `profile.ini` (name, clan tag, `[unlocks]`, `[redeemed]`), `stats.txt` (local stats), `logs\opfor.log`.
  `original\` held pristine copies of every file OPFOR modified (made by `build_menus.bat`).
- Tools: `src\tools\onslaught` (console Onslaught builder and fix scripts), `menus` (`menuart.py`), `testrun`,
  `ww2` (the WW2 builds, `wake_install.py`, `rebuild_all.py`), `opforcore` (the ledger client `stages.py`,
  `migrate.py`, `slots.py`, `fbrbedit.py`, `paths.py`, `addons.py`), `mapedit` (`mapedit_install.py`), `controller`,
  `tests`. Menu patches in `src\menus\*.patch`.
- Builds: `build.bat` (core and launcher, Visual Studio 2026, x86), `build_menus.bat` (menu bundles from `original\`
  plus the patches), `setup_game.bat`.
- Version control: local git, branch `main`; `game\`, `original\`, `work\`, `build\`, built executables and the 257 MB
  Ghidra project ignored. Commits carry the user as sole author.
- The tool suite (`<suite>`, beside OPFOR under `<projects>` since 2026-10-29) became one repository on 2026-10-16,
  each earlier tool repository merged in with its history. OPFOR finds it through `OPFOR_TOOLKIT` (default: OPFOR's
  parent folder); the suite finds OPFOR through `--opfor`, `OPFOR_ROOT` or a sibling `project-opfor-bfbc2` folder.
  OPFOR's scripts call the suite's `bin\bfbc2.exe <tool>` when it is built, else the Python (`BFBC2_CLI_PYTHON=1`
  forces the Python); DbxEdit and FbrbTool run in process through the suite's Rust core (their `.exe` builds retired
  2026-11-18).

### 1.2 Start-up of the core
1. `DllMain`: open the log, strip a UTF-8 byte-order mark from `opfor.ini`, set the working directory to the game
   folder (the game opens data by relative paths), install the network guard, then the user-data separation.
2. The init thread strips byte-order marks from `profile.ini`, `maps.ini` and `opfor_console_aimer.ini`, verifies byte
   signatures, and runs the patch batch (2026-11-09, C++ audit C1): every module prepares its hooks and only queues
   its writes; `CommitPatchBatch` takes one thread snapshot, suspends the other threads, waits for any thread inside a
   range to be written (up to 20 x 1 ms), re-checks every range, makes all writes or none, resumes exactly the threads
   it suspended and logs `patch batch: N of N writes made ...`. Before, the threads stayed suspended through every
   module's install, and one suspended while holding the heap, CRT file or profile lock froze start-up. The
   stats-commit hook is installed later, on the first join.
3. Byte-order marks (2026-11-09, audit low 1): a Notepad-saved mark made the first section vanish (`profile.ini`'s name
   read back as "Player"). `ini_bom.h` removes exactly the three bytes and logs it.

### 1.3 Network guard (`net.cpp`)
The client makes no traffic outside the PC. The exe's import entries are routed through wrappers, matched by resolved
address because WS2_32 is imported mostly by ordinal:

| Path | Policy |
|---|---|
| connect, sendto, WSAConnect, WSASendTo | loopback (127/8) only |
| gethostbyname, gethostbyaddr, getaddrinfo | `localhost` and loopback literals only |
| bind to INADDR_ANY | rewritten to 127.0.0.1 |
| WinHttpConnect, WinHttpSendRequest | always fail |
| IcmpSendEcho2 | loopback only |
| Netbios | local adapter queries only |

Every blocked call is logged (`net BLOCKED ...`). Since 2026-11-09 (audit low 10) the exe's own `GetProcAddress` is
routed too, so lookups of WSOCK32 and ICMP forwarders get the wrappers; other modules' import tables are deliberately
not covered (no module in the game copy networks; there is no `pb\` folder, so PunkBuster never loads).
(battlefield-opfor's MV0 later found the ordinal path bypassed the guard in its own host: issues B1.)

### 1.4 User-data separation (`userdata.cpp`, `[paths] userdata=`), traced 2026-10-14

| Base game uses | OPFOR uses |
|---|---|
| `<Documents>\BFBC2\` (one Documents lookup): settings, GameSettings, `input\*.dbx`, screenshots, `pb\`, reserved clan tags | `<Documents>\Project OPFOR\BFBC2\` (or `[paths] userdata=`); settings, GameSettings and `input\` copied once from the base game |
| `HKLM\SOFTWARE\DICE\ROME\Game` window position | `HKCU\Software\Project OPFOR\BFBC2` |
| the single-instance mutex `BFBC2-6A8D82A8-...` (and `BFBC2Server-...`) | the same name plus `-OPFOR` (every named mutex, event or semaphore starting `BFBC2`) |
| the EA locale key (read only) | shared |

Verified: with the base game's mutex held, OPFOR starts and plays, and the base game's Documents files are untouched.
`userdata=shared` turns it off. Since 2026-11-09 (audit low 8) the Documents path stays wide end to end; a folder that
would lose a character in the ANSI copy keeps Documents shared (logged).

### 1.5 The offline multiplayer session (the in-process host path)
- The main-menu command `hostMultiplayerLocal` (id 0xA, handler 0x77BEC3 inside the dispatcher 0x77BC10) builds a
  0x110-byte StartRequest (type 1, level `Levels/<map>`) and queues it on the UI manager (+0x82CD0) through the
  function at 0x956E10.
- The start-request processor 0x951E00 posts host-game message 0x13 (+0x34 isLocal). The session's message handler
  (0x56A890, case 0x13 at 0x56A959) sets mode +0xD0 = 1 (multiplayer), +0xD4 = isLocal, state 5. The state machine at
  0x56A6D0 calls the local-session start at 0x565450 (`Persistence/MP_Template`, the in-process server, the client
  connecting to 127.0.0.1).
- **The transport patch** (`[patches] local_inmemory_transport`): the client creation at 0x54AEE0 picks the transport at
  0x54AF2C (in-memory for single player, else sockets or remote join). In socket mode the in-process server never
  listens on PC and the client times out (~7 s, message 0x17). The patch also picks in-memory when the local flag
  (+0xD4) is set, which only the campaign and `hostMultiplayerLocal` do. Offline matches then run like the campaign,
  with full multiplayer rules.
- **Dev trigger:** `[dev] level=` then F9 in the main menu, or `autostart=1`; a hook on 0x951E00 (6-byte prologue)
  queues the same StartRequest ([dev-start-trigger](../../../procedures/dev-start-trigger.md)).
- **Lesson: never change `extern.isLive`.** In the menus it means "running inside the engine", not "online"; false
  makes them behave as in the authoring tool (raw localisation keys, mock server data, other controller maps). Its
  getter case (0x95B316) is shared with canEnterMultiplayer, hasMultiplayerPermissions, controllerConnected and
  hasConquest. `mainRoot.goOnlineAnd(cb)` (main_root 0x3E75) calls `cb` at once only when not live, else when presence
  is connected, else it sends `presenceRequestOnline`; the gates are removed per call site instead.

### 1.6 Offline server browser and Offline Matches (`server_browser.cpp`, `server_browser.patch`)
- The menus' backend Engine class maps the browser to FSCommands (`postGetServers`, `startServerListMatch "id,pw"`) and
  `extern.serverList`. The patch turns the browser's four `goOnlineAnd` gates into direct calls, padded with no-ops.
- The core hooks the dispatcher 0x77BC10: `postGetServers` clears the engine's server list (UI manager +0xC8958, records
  of 0xF0 bytes) and adds one record per level and mode from the engine's level catalogue (UI manager +0xC3F34, built
  by the function at 0x951480 from the `*_description.dbx` files), using the game's record constructor (0x5ECF60), row
  writer (0x956A80) and row refresh (0x958BF0, fires `activeArrayReady`). Record fields: name +0x54, level +0x60, mode
  key +0x6C, players +0x84, max +0x88, ping +0x90, ids +0xE0 / +0xE4 (OPFOR rows +0xE0 = 0x4F50), flags +0xEC,
  address +0x48 (empty greys the row). Mode keys must match the catalogue exactly; `maps.ini` supplies friendly names
  and the mode-specific level a join starts (Atacama Rush starts `Levels/MP_005GR`).
- `startServerListMatch` on an OPFOR row queues `hostMultiplayerLocal`. The same hook routes the Player Profile
  (`presenceRequestOnline`, `presenceLoginAccount`) and Redeem Code (`redeemCode`).
- 2026-10-24: the browser opened blank on the all-servers tab (it waits for Search); OPFOR lists the offline matches
  itself when no `postGetServers` follows `serverFilterSettings` within 300 ms, and sends a second `queryEnd` 250 ms
  after each list. Onslaught rows keep the map's catalogue Rush entry (so the map name resolves) and a detour at
  0x956C61 (field 12 of the row writer's 17) shows "Onslaught".
- Offline Matches (Play Now) reads `extern.multiplayerMaps` through the getter 0x76EC30 (name to id at 0x929C00;
  id 0x36 to the builder 0x9421F0 on the owner from 0x731290). The builder groups a vector (owner +0x38 / +0x3C) of
  five-string records (mode key, map-name key, base level, level id, game mod; 44 records, probed with Frida
  2026-10-24). OPFOR hands the builder a copy with one ONSLAUGHT record per imported Onslaught map; main_nav's mode
  tables pass unknown keys through. "All maps" stays the engine's own search.
- The matchmaking service's query events (0x95DE00) are bypassed entirely.

### 1.7 Diagnostic probes (`probes.cpp`, `[debug] probes`)
- Off by default since 2026-11-09 (C++ audit M8): 51 probes, several on Kynapse hot paths, each through one global lock.
  The research options (navgen, navsample, navquery, `force_ai`, `sector_offsets`, unit counters) need `probes=1`;
  `testrun.py` sets it.
- Entry probes on the host message, the session's message / update / set-state / local-start, the EA join admission,
  the menu command entries (0x77BC10, 0x753540, the name-to-id lookup 0x929C40). Stats probes: `Stats::get` 0x7D6BF0,
  `Stats::set` 0x7D26C0. AI-audit probes: server level load 0x574FB0, AI init 0x5B33C0, AI set-active 0x5958F0 (with
  the level's bytes +0x3AC..+0x3B0 and the settings `Server.IsAiEnabled`, `Game.AutoAimEnabled`,
  `Client.UseGlobalGamePadInput`), path-data world 0x5AF5F0, Kynapse world 0xF1B980, per-frame AI update 0x59E190.
  Level-load sector offsets 0xF20AD2 / 0xF20B48 / 0xF20BB0. Up to eight observers see every hit.
- Added 2026-10-29 / 30: `onslaught_hud.cpp` (not a probe: sends the console HUD's `coopRoundTime` /
  `coopOldBestRoundTime` events through the HUD event path 0x920360 / 0x588910 / 0x588940 / 0x9299B0; best times in
  `game\onslaught_times.ini`); `killprobe.cpp` (the server's game-event dispatcher 0x870070, player-killed handler
  0x86DC90, kill scoring 0x86C070, score awards 0x86BE20: why AI kills score nothing offline); `captureprobe.cpp`
  (hardware breakpoints on a capture point's `OnlyTakeableByTeam`, +0x84, for Nelson Bay's flag A); in `levelfix.cpp`
  the reference guard at the loader's reference reader 0x4EB4B0 (a reference without a "ref" value crashed at
  0x4EB538; answered as null) and the voice-over walk probe at 0x6EA340 (a null blueprint object crashed at 0x6EA3F0).

### 1.8 Navigation developer options (research only, off by default)
- `forceai.cpp` (`force_ai=1`) sets a level's HasAI byte (+0x3AE) when 0x5958F0 runs. On stock MP maps it did nothing
  (2026-10-20): the server level load tests the byte earlier (0x575046) and skips the AI start; later fixed to act at
  that test.
- `sectoroffsets.cpp` (`sector_offsets=<X>,<Z>`) replaces the offsets the level load takes (0xF20B48 / 0xF20BB0) when
  the level's `SectorOffsets` asset gives 0,0.
- `unitcounters.cpp` keeps per-pathfinder route counters (requests, results, failure exits, start / target, metres).
- `[dev] navsample=1`: NavKit's in-game collision sampler. Grid over `navsample_box` at `navsample_pitch`, through the
  engine's own physics-query helper (AI manager at 0x189037C, +0x130): downward ray casts (0xB145C0, every surface of a
  column) and the soldier capsule (0xB14640); a hook on the ray collector (0xB0D370) records terrain vs object. Work
  spread over frames; output `work\navsample\<name>.bin` (v3 writes column counts in one trailing block, "CNT3").
  `navsample_rects` (2026-10-21) samples only detailed sectors. 200 x 200 m at 0.2 m took 20-30 s. No Kynapse code runs.
- `[dev] navgen=1` drives the generator built into the exe (0xF299A0). It gets through "Dividing sectors" and
  "Generating seeds", then Kynapse's map builder asks for a FLEXnet licence and the game exits. **Not bypassed, by
  decision.** `navgen_capture` records only the generator's boundary (auto-seed queries, files written). Patches the
  Kynapse world limit 1 to 2 while on.
- The user is warned before any run that launches the game.
- `testrun.bat <level>` (2026-10-16): `DbxEdit check` on the level, sets the dev options (backup of `opfor.ini`,
  restored byte for byte), follows the log for session states, AI start and `levelfix:` lines; outcome codes 0 in game,
  1 crashed, 2 timed out, 3 exited, 4 not started; `--play` leaves the game to the user. An exit counts only after 5 s
  absent (2026-10-19: one missed poll had closed a still-loading game).

### 1.9 Game files and formats
- **.fbrb bundles:** `"FbRB"`, big-endian length, gzip header, gzip or raw payload; header of strings and 24-byte
  entries. `unpack` writes `fbrb.manifest` so `pack` rebuilds faithfully (a round trip of `mainmenu-00.fbrb` is
  byte-identical except the gzip timestamp). `Package\` bundles overlay `Dist\`; `*deleted*` markers are zero-byte
  entries (286,055 in 1,055 bundles), kept in the manifest only since 2026-10-16. Format credit: Frankelstner and the
  BFBC2 Toolkit.
- **APT menus:** `SwfMovie` resources are BIGF archives (`.apt`, `.const`, `.geo`), EA's APT (not Scaleform); knowledge
  from OpenSAGE plus inspection. Character and frame-item types, AVM1 plus EA opcodes, unaligned immediate pushes,
  4-byte-aligned pointer operands. The loader converts PushData lists in place, so two pushes sharing a list crash the
  menus at load. Rules (learned 2026-10-24 from a crash at 0x1309968 in the movie walk 0x1309880): one item list per
  PushData, no 00 byte inside a function (use `59 17` / `59 4A 17` filler), keep each function's length, decode the
  patched function before installing. A control is hidden by setting y to -5000.
- **HUD events:** movies register with `catchEvent`; the engine sends through the UI manager (pointer at 0x19A4CA8):
  0x920360 takes a free event, 0x588910 adds the name and strings, 0x588940 adds a value (0xF7C5D0 makes an int),
  0x9299B0 calls `gameEvent`. Example: `serverSystemMessage` at 0x788896. OPFOR sends from the UI frame, only in play.
- **Binary DBX:** string table plus LEB128-encoded tags; DbxEdit is OPFOR's own code from Frankelstner's dbx.py spec
  (2026-10-16), replacing DbxTool (a C# port with no known licence) after matching its XML on 43,290 unique files;
  ported to the suite's Rust core (2026-11-17, proven identical).
- **Menu build:** pristine bundle, unpack, apply patches (lines of member, hex offset, expected bytes, an arrow, new bytes and a comment; every original
  byte verified), repack, install. Then the suite's `menuart onslaught` adds the ONSLAUGHT mode picture (a sixth frame
  on main_nav's picture sprite 64; image from the user's Xbox Update #3 package when present, else a look-alike from
  the PC atlas; nothing from the console committed).
- **Patch files:** `main_nav` (MP pages open directly: five one-byte changes at 0x1AB6C, 0x1AB80, 0x1AB94, 0x1ABB4,
  0x1ABC8; Leaderboards removed; the Redeem Code gate at 0x45732 bypassed; Play Now renamed OFFLINE MATCHES, Server
  Browser AD-HOC MATCHES, Login PLAYER PROFILE; Friends removed 2026-10-24), `main_popups` and `main_root` (the
  Player Profile dialog), `server_browser`, Weapons & Gadgets / My Stats (the mock-data branch skipped in seven
  movies), controller menus (12 movies carrying the joystick class: one byte each makes it pick the console key map).
  The dialog class is defined in three movies and the joystick class in twelve, so a change goes into every copy.

### 1.10 The install ledger (round DF2, 2026-11-21; one implementation since suite OR15, 2026-11-27)
- Every whole-file write into `game\` is recorded in `<game>\opfor\ledger` through `opforcore\stages.py`; since OR15
  the store is the suite's `bc2_gamefs::ledger` (format unchanged). Owners: the Onslaught stages, the Napisal-level
  fixes, the Pacific War install (`wake`) and menu mode, `mapedit`, the import scripts, NavKit (`navkit:<lv>`) and
  stock-MP (`stockmp:<lv>`). The old `*.opfor-*-orig` markers are retired.
- One record per owner, a stack per file; the bottom prior is kept once as a blob named by its sha256. Install is one
  journalled commit (written beside, flushed, renamed over; retried while an antivirus holds the file). A file changed
  outside the ledger is refused. Revert out of order: a derived layer refuses; an independent layer (NavKit, stock-MP)
  is spliced. An interrupted commit is rolled back by the next run.
- `migrate.py` (dry run 2026-11-21: 23 marked files, all migratable; on a scratch copy 45 owners reverted top-down each
  gave back its old backup byte for byte).

### 1.11 Player profile, unlocks and stats
- **Player Profile** (implemented): `profile.ini` name (3-16 characters) and clan tag (0-4, the game's own rule at
  0x743A70). The Login button sends `presenceRequestOnline`; the core answers with `presenceLoginAccount(name, tag)`,
  which opens the relabelled account dialog; the submit is saved locally and never reaches the game. The join message
  (`Client::sendJoin`, 0x55DFB0) is filled from the profile (client name at client +0x1604; profile object at
  0x15713D8 +0x54, clan tag +0x1E28, rank +0x2860). Nothing is sent to EA; the real persona-login response (case 0x2F
  of 0x95E680) is deliberately unused.
- **Scoreboard name** (2026-10-24, user-tested): the offline identity method 0x841930 (vtable slot 0x1433B3C) wrote
  "Human player"; a wrapper writes the profile name.
- **Unlock data:** `Persistence/Weapons.dbx` / `Specializations.dbx`; `Licenses` (SPECACT `ka/ke/km/kr`, `nam`) and
  `AdditionalLicenses` (`sa/se/sm/sr` kit packs, `le` Limited Edition, `vet` Veteran, `gst` GameStop). Unlock bit order
  follows the `Unlock` entries (f2000 3, u12 7, qbu88 11, uzi 15, m60 19, mcs 27, s12k 34, trad 41, mp412 45, m1a1 50,
  m1911 51, g3 53, mk14ebr 54; sp_* from 62). The Thompson, M1911 and tracer dart are rank rewards (9, 3, 10).
- **Server-side flow:** join (0x865D70), per-player stats object (0x85F7B0; constructor 0x7E9960, defaults 0x7E86A0;
  service at 0x1566B64, lookup 0x848AC0), stats request (0x85AED0, never answered offline), then `Unlocks::compute`
  (0x8639D0): 11 kit-score buckets (0x857910), the 50-rank table (0x852990), `Unlocks::applyLicenses` (0x8527D0).
  Stats answers normally arrive as message 0x2A / 0x10 (0x871620) to the handler 0x86BEB0. Stats object: map at +0x98,
  node key +0x10, value +0x14.
- **OPFOR:** the compute hook fills the local player's stats from `stats.txt`; `[unlocks] all_progression=1` runs the
  compute once at maximum kit scores (every rank and kit reward, no licence item; verified in game 2026-10-29). Redeem
  Code accepts only the five public codes (tested 2026-10-13); an `applyLicenses` post-hook sets the promo bit.
- **`Server.UnrestrictedUnlocks`:** looked up once in `applyLicenses` (0x8527E1-0x852806; setting string 0x143375C,
  bool type descriptor 0x1BF0354, cached pointer at 0x15714B4) and read at 0x852910; when true every licence item
  unlocks. Nothing in OPFOR sets it.
- **Rulings:** 2026-10-14, the game's own code decides licence items (OPFOR neither unlocks nor locks them).
  2026-10-24, Vietnam offline for owners: `[patches] vietnam=1` (default on since 2026-11-22; `vietnam=0` off) skips the
  game-mod switch's sign-in request (0x75FCB0, UI manager +0xC38D4) and the `showNamRedeemPopup`; a post-hook grants
  every item naming `nam` (user-tested 2026-10-24). 2026-11-06, WW2 levels grant every licence item (the WW2 kits reuse
  BFBC2 entries gated by Veteran and Limited Edition); since 2026-11-09 (audit H1) decided per started level on a path
  every start passes through, with Offline Matches' `startFindServer` decided from its level argument. Not unlocked:
  SPECACT, kit packs, Limited / Special Edition, Veteran, `UnrestrictedUnlocks`.
- **Local stats recording:** the stats finalize (0x84CB90, gated by `Server.DisableFinalize`) hands each changed object
  to the stats listener (pointer at 0x1566B68, vtable +0x20), the upload to EA. OPFOR replaces that slot (listener
  vtable 0x1433AF8, original 0x841830) and writes the local player's stats to `stats.txt` first. Open: whether
  in-round results reach the object before the commit (stat events queued by 0x863FB0 / 0x866B20).
- **Weapons & Gadgets / My Stats** (built 2026-10-26, play test pending): every per-player answer came from the
  client's copy of EA's stats (UI manager +0xC38D4, made by the download handler 0x9644A0), which never exists offline;
  recreating that EA layer was rejected. `stats_screens.cpp` hooks the getter 0x76EC30 and, while that copy is null,
  answers `playerStats` (0x944D50, 26 values), `unlockGrid` (0x946530, 18 per item, from the shared config's unlock
  tree via 0x920860 and the weapon data via 0x93C550), `vehicleGrid` (0x946D40) and `weaponProficiency$` (0x943B20,
  which would otherwise dereference the missing copy), and sends `unlockInfo` 250 ms after a `playerStats` request.
  Items whose licence is not held stay hidden. `[stats] mock=1` adds a demonstration profile. Not covered: Awards,
  Dog Tags, per-item stat lines, grid children. Verified offline 2026-10-26 (warning-free build, 63 host checks, menu
  patches decode with four bytes changed per movie).
- **Planned, on hold:** a `server.ini` allowlist of engine settings through the settings registry (0x4F4C40; research
  on 107 setting names; not to be implemented until asked). An installer (agreed 2026-10-14; the game copy differed from
  retail in five files; Inno Setup plan; ship only OPFOR's own files).

### 1.12 Button prompts (`prompts.cpp`, built 2026-10-26, play test on hold)
- Each screen has its own extern getter (main menu 0x76EC30, HUD 0x777B30, a third 0x76E780), decoding the name
  (0x932B60), mapping it to an id (0x929C00; table at 0x143C898, 574 entries) and falling through to the UI manager's
  getter 0x95A1B0. Generic answers: `platform` = "Win32" (the push at 0x95B7D3), `enterButton` 1, `controllerConnected`
  and `isLive` true.
- The platform buttons' class goes to the "Ps3" or "Xenon" frame by `extern.platform`; "Win32" has no label and plays
  into the Ps3 frame. So "Xenon" changes only the button art.
- Key prompts are engine strings, localised by the input enum names (enum to string 0x4E61B0); the interaction prompt
  uses 0x59F6C0 (first binding on mouse, keyboard, then pad, via 0x59B940), hints and tooltips use 0x758800.
- What it does: per UI frame, pad prompts when `prompts=pad` or `auto` with a pad in use; it repoints the push
  immediate at 0x95B7D4 to "Xenon" or "Win32", and hooks 0x59F6C0 / 0x758800 to name the pad's binding (A / B / X / Y,
  arrows, START, LB / RB / LT / RT / LS / RS / BACK, or the engine's names). Not covered: texts fixed in the movies.
  A seven-step play test is written down.

### 1.13 Onslaught
- **Napisal's three maps imported** (2026-10-15, `import_onslaught.bat`) from the user's own ModPack install: level
  folders, registration (`merge_manifests.ps1`), descriptions (`merge_startup.ps1`), and for Isla Inocentes a fill
  bundle of stock sp_005 data. Since 2026-10-21 the import also writes each level's SectorOffsets
  (`apply_sector_offsets.py`) and gives the AI spawners a real AI template (`apply_ai_template.py`), so the bots work
  with no dev options. Procedure: [ONSLAUGHT_PROCEDURE.md](../../../procedures/ONSLAUGHT_PROCEDURE.md).
- **The console ports** (2026-10-29 to 10-31, `console_port.py <level> --xbox --linux [--from N]`): the console
  Onslaught level (Xbox Update #3) on the PC map's Linux dedicated-server level (whose world has the AI physics the PC
  client's lacks). Stages: 1 the level and registration; 2 the console gameplay on the Linux level; 3 the `onslaught`
  mode, spawn manager, capture values, doorway pre-destructions; 4 the load set (no PC `mp2_common`); 5 console-only
  vehicles left out (a crash at 0x5A5A61); 6 console soldiers and kits on PC bodies; 7 shader databases; 8 Valparaiso's
  Mark V; 9 PC input for console seats (console action maps crashed at 0x4EB538); 10 missing PC partitions copied in;
  11 cull-tree places; 12 the loading video; 13 the HUD (stopwatch, objectives, team names, loading texts). Stages 1-4
  moved to the suite's Rust in OR5 / OR9, 8-10 in OR11, 11-13 in OR12, each byte for byte. A last-writer rule (later
  the ledger) stops a re-applied stage from wiping a later one's work.
- **Nelson Bay** (2026-10-15): built by hand on the official Linux server level with the console Onslaught gameplay
  grafted on; played that day. See-through houses and cars while moving: each placed object's `Enumeration` is its
  cull-tree slot, and the console slots did not fit the Linux tree; fixed by remapping. 2026-10-29: 14 objects only the
  console layout has sat in slot 0 (indestructible, unenterable); fixed by moving the console's exclusive tree to the
  Linux offset (5674 to 5726, every slot +52). Objective A could not be captured because the builder had swapped the
  console `onslaught` mode for `goldrush`: console Onslaught has capture points, a mission entity and communication
  stations, no M-COMs. Fixed by writing an Onslaught game mode from PC Conquest (ModeID `onslaught`), restoring the
  spawn point manager and five explosive objects, and making the UI's "conquest" comparison (0x4304D0) true for
  "onslaught"; the PC exe names `goldrush` and `conquest` only in UI code.
- **Mark V patrol boat** (Valparaiso, 2026-10-30): converted with the suite's console converter (physics, textures,
  meshes, mesh set), nine shader entries cloned from PC donors, seats on the PBL's input; load-tested, not driven.
  2026-10-31: the mesh set's LOD sizes fixed (vertex + index bytes + 12).
- **Status per map (2026-10-31):** Valparaiso every stage, load-tested; Isla Inocentes every stage but 5, 8, 9, and its
  road / stop signs crash the renderer at 0x98BD6E (open); Atacama console port every stage but 5, 8 (Napisal's
  `ons_mp_005gr` kept); Nelson Bay every stage but 2 (hand-built), 5, 8, 9. Open on all four: explosive objects
  disabled; Nelson Bay's stage 2 still a hand run. Napisal's Valparaiso and Isla Inocentes have the same cull-slot
  mismatch (83-85 % of objects) and probably the same see-through objects.

### 1.14 The WW2 side project (started 2026-10-30)
- **Decided (2026-10-30):** US Marines against the Imperial Japanese Army, four classes each; Recon with unscoped
  rifles; Vietnam-era gadget models; the US Engineer gets an AT mine; no support machine guns; everything unlocked.
  Jeeps: Vietnam's M151A1 (US), the Kurogane (Japan).
- **Rifle attachments** (2026-10-30 / 31): DICE cut the Garand's and Type 5's bayonet, M7 launcher and rifle-grenade
  parts to stubs, but the textures survive. Built in `work\ww2` (not installed): modelled bayonet and grenade parts,
  grenade animations re-seated (the bone at z 1.2826 moved to 1.4162), six weapon partitions, the bayonet thrust in the
  knife slot (16 BF1943 animations converted), names in every language.
- **BF1943 as a source** (2026-10-31): the user's own XBLA copy, used like the console Onslaught data (an import step,
  never shipped). Skeletons match BFBC2's 147 bones (another order, within 1.3 mm). BFBC2's Aurora data already holds a
  bazooka and the explosive pack. User decisions: the rifle grenades keep the modelled parts; the bayonet thrust
  replaces the knife on the Garand and Type 5 kits.
- **Map choice:** Aurora was the first candidate; by 2026-11-08 the WW2 map was BF1943's Wake Island, installed and
  playable offline in the Pacific War mode.
- **2026-11-13:** the scoped rifles went grey when zoomed: a RenderDoc capture showed the field of view NaN, from the
  K98's zoom levels carrying DICE's sniper multipliers (0.2 / -6 / 0.002); `zoom_like` now gives 1 / 1 / 0. The Pacific
  pause maps drew transparent with the ocean extension on (its shader had to be built from AlphaTexture). Guadalcanal
  and Iwo Jima played unattended for the first time. Pacific War tips, menu music and award stings through three DLL
  patches (tips name 0x751BC2 / 0x7776EA, menu config name 0x75AEB2, the HUD's sound by name 0xF909C0 and its rank-up
  call 0x142B774).
- **2026-11-14 / 15:** BF1943's DMZs, repair stations (`repair.cpp`), loading pictures, flag letters, VO events
  (`voprobe.cpp`), vehicle crosshairs; Coral Sea in the Air Superiority mode; landing gear built (`gear.cpp`, G key, not
  seen working). BF1943's soldiers and arms draw with translated shaders after a fix to the suite's Xenos translator
  (MAXA / MAXAS set the address register after the instruction). The input-frame modules read the local player's
  vehicle at ClientPlayer +0xC68 (found 2026-11-15; +0xC54 is the soldier).
- **2026-11-20:** nothing new since 2026-11-16; the work was speed and process (Rust builds, deterministic rebuilds,
  the install plan 602 to 321 s). The air raid stays on its branch, on hold; in-game tests paused by the user.
- **Module settings:** `[gamemode] repair_stations`, `landing_gear`, `boat_release`, `tank_horn` (default 1);
  `[input] gear_key` G, `horn_key` H; `[vo] multikill_count` 3, `multikill_window_ms` 5000; `[debug] gear_probe`,
  `vo_probe` (default 0).
- **Unattended play tests (2026-11-13):** the game ignores injected mouse input but takes injected keys (also in
  RenderDoc); `[dev] virtual_pad=<file>` drives the menus through a scripted pad (written atomically); zoom gets a
  temporary key binding.
- **The oracles and the rebuild (OR0, 2026-11-21):** committed sha1 oracles (`ww2_rebuild_oracle.json`, then 10,852
  outputs; `ww2_install_oracle.json`); absolute paths taken out of the outputs; the step tracker (stepstamps v2) sees
  the suite's Rust calls; one rebuild at a time (`rebuild.lock`); levels built side by side in a pool of 2 (a level
  build peaks at 2.9 GB working set / 4.3 GB commit on the 15 GB PC). (Later: 7,945 outputs after WW2-ORC1 archived
  2,903 relics; contradictions S-row K18.)
- **The WW2 install in Rust (OR1, 2026-11-21):** the game-copy side moved to the suite's `bc2-install`; the build stays
  Python. Proven on scratch copies: every file and ledger record identical, printed lines identical, a kill before each
  of 38 apply steps resumes to the same result, the real game copy's 1,582 files unchanged.
- **Install order and checks (2026-11-09):** build into `work\ww2\install`, then the model group check and refused
  backups, then copy, patch, set the dev ini and register last (a level registered without its bundles is the start-up
  checksum crash), then verify. The model group check came from the crash at 0xAB4E58 (a part bitset out of range):
  BF1943's WallWooden resolved to BFBC2's own copy with 6 parts against 2. Measured rule: static, rigid and
  middle-growth groups use exactly the member's part count (4,356 of 4,356); forest groups use fewer, never more.
- **dbxport's API** (2026-11-09): a cached catalogue of BFBC2's partitions; templates ranked DICE counterpart, paired
  donor, pool instance by role, catalogue default; unresolved references null unless a stand-in names them;
  `SchemaError` for unhandled shapes; `wake_vo` with the line banks' guids (else 148 line references nulled).
- **Texture pass and emitter atlas** (2026-11-09): textures from OPFOR's own builds count as found; entries no drawn
  mesh set lists are skipped; found-nowhere 69 to 0. `grime.py` keeps DXT1 1-bit alpha. The emitter atlas swap stops
  the install on a stale manifest.
- **Closure by guid** (2026-11-09): a reference to a read partition without that guid is dangling too; DICE's
  `<terrain>-water` references are its convention (all 31 terrains).
- **Weather and sky** (the user's choice, 2026-11-09): Wake keeps its own sky, fog and post-process in DICE's units
  (MiddleGray capped at 0.15; every field inside DICE's 348 states); only Laguna Alta's cloud-layer panorama mapping is
  copied.
- **The draw log** (2026-11-09): levelfix's texture binding guard at the state flush 0x9BC230 empties a slot whose view
  is not a live Direct3D view and logs each distinct draw once (at most 200); `program_lookup.py` maps a logged guid to
  its shader-database entry.

### 1.15 Map editor exports (`mapedit_install.py`, 2026-11-18 / 19, not tested in game)
E3 (309893c) plan / apply / revert with registration last; D1 (40eec62) finds the suite's binary; E3b (bb62805) the
overlay texts and pictures bundles; E3c (a96c95c) the donor's VO bundle; E3d (cee5389) any era and mode, and
`--check-game`. Since the suite's OR6 (2026-11-27) the install is the suite's Rust (`bfbc2 install mapedit`), the Python
twin retired after a parity proof. Status 2026-11-20: no export installed; the first in-game test (Aurora) waits for
in-game tests to resume; bots on an export need path data and an AI layer.

### 1.16 Tests
`opforcore\tests\run_tests.py` (ledger, slots, bundles, paths, add-ons), `src\tools\tests\run_tests.py` (the WW2,
Onslaught and testrun tools; ruff and mypy at 0 errors since quality round 2, 2026-11-21; 380 tests on 2026-11-20),
`compare_oracle.py`, and `src\dll\tests\run_tests.bat` (the core's pure logic; a warning counts as a failure). No test
writes into `game\`.

---

## Part 2: the timeline

### 2026-10-13 to 10-14: the first offline features and the Phase 0 audit

| Date | What | Outcome |
|---|---|---|
| 10-13 | Offline Redeem Code | tested in game: valid, repeated and wrong codes; the redeemed F2000 selectable |
| 10-14 | User-data separation (`userdata.cpp`) | traced and implemented; the base game's files untouched, both run side by side |
| 10-14 | Licence ruling | the game's own code decides licence items; OPFOR neither unlocks nor locks |
| 10-14 | Phase 0 audit: AI, navigation, input | the client holds the complete campaign AI and treats AI soldiers as a player type (`SSAiPlayer`); AI starts at the server level load when HasAI (+0x3AE) is set and `Server.IsAiEnabled` is true. `Levels/SP_005` via the offline-MP path runs the whole AI chain but stalls in session state 14 (no MP mode on an SP level). MP levels have HasAI false and no path data |
| 10-14 | Path data survey | Kynapse `pathdata.hpd` only on the 13 SP levels; the generator is compiled into the client. Valparaiso, Isla Inocentes, Atacama covered by Napisal's Onslaught data; Nelson Bay possibly by the console DLC; 13 maps none |
| 10-14 | MP spawns | every MP map has team-owned spawns, many already `PlayerType = SSAiPlayer` |
| 10-14 | Controllers | console aim assist present, `Game.AutoAimEnabled` true, gated per soldier (+0x46). Corrected 10-23: PC reads pads through DirectInput only; the XInput device is never created |
| 10-14 | Napisal ruling | Napisal released his work for open community use (he has passed away); OPFOR may reuse and adapt it, always credited; EA content inside it is taken from the user's own installs by an import step |
| 10-14 | The Xbox 360 disc | path data byte-identical on Xbox and PC; AI difficulty identical; PC has the console aim assist off in data (the halo aimer's "Suck*" values 0); launch MP levels identical, no MP AI on the disc |
| 10-14 | Installer agreed | plan only (after Goal 1) |
| 10-14 | Repository, workspace, credits | git repository created; the research workspace moved out of the install; NavKit steps 1-3 and the walkability rules |

### 2026-10-15 to 10-16: Onslaught import, Nelson Bay, the suite, DICE parity

| Date | What | Outcome |
|---|---|---|
| 10-15 | Napisal's three Onslaught maps imported | all three load offline with AI and path data |
| 10-15 | Nelson Bay built by hand | played by the user ("seems to play fine"); see-through houses and cars traced to cull-tree slots and remapped |
| 10-15 | NavKit generator | runs on all 13 campaign levels, 96.0 % of DICE-covered AI order positions; sp_01 loads and AI walks on it |
| 10-15 | Ladder requirement (the user) | on MP maps, floors reached by ladder must be reachable by bots; NavKit to emit ladder links (optional per build) |
| 10-15 | Command layer idea (the user) | a squad / tactical / strategic layer issuing native AI orders |
| 10-15 | Tooling backlog agreed | level checker, cull-slot fixer, Onslaught import step, crash reader, level diff; later level porter, level editor, bundle manager, path-data viewer, spawn map; spin-offs |
| 10-16 | DbxEdit rewritten as OPFOR's own code | identical behaviour proven; XML import, `check`, `fixslots`, GUI, tests |
| 10-16 | LevelDiff, the crash reader, `testrun.bat` | built |
| 10-16 | The suite | designed (`DESIGN.md`) and every tool merged into one repository with its history; published under the MIT licence with no EA / DICE content in its history; M1 (DBX reader, level loader, 3D viewer, first Map Inspector) and M2 (full Map Inspector) done |
| 10-16 | Terrain and water decoded | little-endian u16 heights from offset 0x31, within 4.5 cm of the game on 13 campaign levels; every level's water mesh and shaders |
| 10-16 | DICE parity goal (the user) | 100 % of DICE's content (areas, connections, routes), not identical bytes. Baseline A: ground 98.0 %, extra +36.9 %, areas identical 0 %, route nodes 0.6 %, connectivity 96.6 %, over-connection 26.4 %, AI positions 95.8 %, pairwise 83.5 % |
| 10-16 | Suite M3 and M4 steps 1-6 | the Navigation Studio's viewing and editing; the NavKit water rule (ground over 1.5 m under water left out: extra ground +36.9 to +29.1 %) |

### 2026-10-19 to 10-20: NavKit in game on sp_004_b

| Date | What | Outcome |
|---|---|---|
| 10-19 | First sp_004_b play tests | DICE's file: the squad follows (400 / 0 go-to results); NavKit's: the squad does not move (7 / 66). Cause 1: soldiers at their spawns were sampled as obstacles (collision class 0x1483378); fixed (`CHARACTERS_ABSENT`) |
| 10-19 | The "Kynapse error" probe | 0x1046AA0 is Kynapse's memory release, not an error report; earlier log lines were noise |
| 10-19 | Height ranges and the headroom band | height range matched to DICE's (no change in game); with the headroom band the squad moves, then stops on "no path" |
| 10-19 | The follow logic | after a true go-to the caller (0x10B1AB0) sets a path state by exact equality of the last point (0xEFDA00); the reader (0x10B2400) sorts paths; not itself the gate |
| 10-19 | Detailed zones | sectors 0x901 / 0x902 are detailed (0.2 m, 20 m tiles) in DICE's file; the midline-cut idea retracted |
| 10-19 | Probe runs 1-3 | the failures leave the Flat-mode compute (0x107F620) through its state-7 exits (0x107FAAB / 0x107FAFA: an id not in the query's result set) and the second search stage (0x10795E0, code 2: nothing reached); the point query (0x107ADD0) fails often off-mesh and the snap rescues it |
| 10-19 / 20 | Probe run 4 | runtime ids are NavKit's route nodes; NavKit has 754 zero-length edges (duplicates), DICE none |
| 10-20 | Dedup build | zero-cost edges 0; not the cause |
| 10-20 | **Node order found** | DICE sorts each sector's nodes by unsigned id (border ids last) in 40 of 40 sectors, NavKit in 0; the runtime binary-searches these arrays (0x108D5E0 / 0x108D550). `SORT_NODES_BY_ID`: "destination id not in the result" gone |
| 10-20 | **Border owner bit** | bit 16 of node field `c` marks the non-owner copies of a border node; NavKit set it on every copy. `BORDER_OWNER`: 9,604 true / 37 false; every earlier failing route works |
| 10-20 | Milestone | sp_004_b movement 99.6 %; three writer faults each gave its own runtime failure |
| 10-20 | Detour repair | the route ratio ruled out as the cause; `DETOUR_REPAIR` off by default |
| 10-20 | The resolver (0x105ED80) | gathers nodes within R = 15 m and accepts the nearest that passes its checks; the failing target took a dead-end node 6.3 m away (DICE has one 0.2 m from the order point) |
| 10-20 | **Order nodes** | a route node at each AI order point with none within 3 m: 0 false results (10,000 true) on sp_004_b. Milestone: sp_004_b movement 100 % |
| 10-20 | **Unload crash fixed** | leaving a level with NavKit's file hit a pure virtual call (handler 0x401090) in a Kynapse release after its memory manager was destroyed (from 0x10A248A); gone with the sorted node order (sp_004_b, sp_01). The container count (10) was not the cause |
| 10-20 | Full 13-level regression | `B_runtime_fixes`, then `C_borderdedup` (border-to-border duplicates fixed: zero-cost edges 0 on all 13), then `D_island25` (order nodes dropped in route islands under 25 nodes; replaced a per-level sp_009 exception). Step 1 accepted |
| 10-20 | ONS_MP_002 on DICE's file | runtime sector offsets 0,0 (asset missing) fail every request from sector 0x30a; with `sector_offsets=-3,-7` every request resolves and the AI destroy an M-COM. NavKit's file 1.8-2.5 % failed against DICE's 0.09 % |
| 10-20 | Stock MP maps | no AI layer at all (HasAI false, one disabled spawner, no orders, squads, path data or offsets); the work is authoring one |
| 10-20 | Bots on the scoreboard (the user) | every bot named and listed like a player (extended 10-21 to both teams) |

### 2026-10-21 to 10-26: Onslaught bots, controllers, menus, stats screens

| Date | What | Outcome |
|---|---|---|
| 10-21 | Combat fixed (test A') | Napisal's spawners used a template from sp_common, which ONS_MP_002 does not load; packing the campaign grunt template chain and setting Template on the 28 AI spawners made them fire and advance. Rule: every AI spawner needs a real template in a loaded bundle |
| 10-21 | The import does it | SectorOffsets written from the path data; templates swapped or packed per level; ONS_MP_002, 004 and 005GR played with moving, firing bots and no dev options; Atacama's friendly bots fight beside the player (offsets -9,-4 / -9,-3) |
| 10-21 | Nelson Bay faults | objective A not capturable, a building indestructible, AI stalled at 9 pathfinders |
| 10-21 | Startup merge fixed | `merge_startup.ps1` now adds to the current bundle (two runs byte-identical) |
| 10-21 | Stock-MP AI plan written | options a / b / c, 3-5 weeks; recommends option c after an experiment 0 |
| 10-21 | Randomised kits, full Onslaught parity (the user) | goals recorded |
| 10-21 / 22 | Detailed zones in NavKit | chosen from the level alone, sampled at 0.2 m by default |
| 10-23 | Pad read replaced | DirectInput only on PC; OPFOR's own read (`input.cpp`); Goal 2 to ~35 % |
| 10-23 | Closed boundaries; M-COM targets | 1.7-3.1 % of NavKit's areas had open outlines; 14 of 15 M-COM attack orders were on no area |
| 10-24 | Objective floors | the floor under an order on a forbidden object kept; all 14 targets on an area, AI coverage 100 / 100 |
| 10-24 | Vietnam offline (the user's ruling) | menus and weapons offline for owners; user-tested |
| 10-24 | Scoreboard name, Friends removed, browser filled on opening, Onslaught rows | user-tested |
| 10-24 | A main_nav change crashed the menu at 0x1309968 | the APT patch rules written down |
| 10-24 | Routes across domains (the user's idea) | per-domain navigation joined by a strategic graph of transfer points |
| 10-25 | Onslaught in Offline Matches; the mode picture | built |
| 10-26 | Weapons & Gadgets / My Stats offline; button prompts | built, play tests pending |
| 10-26 | NavKit: D lines and F cells, route-island pruning, vehicle path data (77 % of DICE's vehicle ground), boat meshes, the offline sampler; 20 stock MP levels built offline | none play-tested |
| 10-26 | Stock-MP AI layers | Atacama Conquest and Valparaiso Rush built and validated offline |

### 2026-10-29 to 10-31: console Onslaught ports, WW2 start, suite review

| Date | What | Outcome |
|---|---|---|
| 10-29 | Folder move | the projects to `<projects>` |
| 10-29 | Nelson Bay cull tree and objectives | fixed offline (section 1.13); play test pending |
| 10-29 | `all_progression` | verified in game by the user |
| 10-29 to 10-31 | All four console Onslaught maps ported | load-tested, not played; Isla Inocentes' signs crash at 0x98BD6E |
| 10-30 | The WW2 side project | decided and started (section 1.14) |
| 10-30 | Last-writer rule | after two stages re-applied from old backups wiped Valparaiso's soldiers and Mark V |
| 10-31 | BF1943 as a source; skeleton match; DICE's bayonet; animation porting (`granny.py topc`, proven on all 2,654 twin resources) | built in `work\` |
| 10-31 | Suite review | every finding fixed (suite f166fde); 75 tests; OPFOR committed at 679024b |
| 10-31 | NavKit reference re-saved | 15 levels: ground 98.2 %, extra 8.3 %, connectivity 98.8, AI coverage 99.2 |

### 2026-11-06 to 11-15: Pacific War

| Date | What | Outcome |
|---|---|---|
| 11-05 | Aurora ruling | no Aurora reuse until a full editor exists (the WW2 map became Wake) |
| 11-06 | WW2 licence ruling | WW2 levels grant every licence item |
| 11-08 | Wake installed and playable offline | the scoped rifles' arms, the Type 38's sight, gunner seats, the LCVP release, the Zero's propeller, the pause map's surround fixed |
| 11-09 | C++ and Python code audits | the patch batch (C1), probes off (M8), byte-order marks, wide Documents paths, `GetProcAddress` routing, the per-level licence decision (H1); `rebuild_all.py`, install order, model group check, dbxport API, texture pass, closure by guid, weather in DICE's units, the draw log |
| 11-13 | Scope NaN, transparent pause maps, unattended runs, Guadalcanal and Iwo Jima, tips / music / stings | fixed or built (section 1.14); about 18 GB of dated study folders deleted (the user's call) |
| 11-14 / 15 | DMZs, repair stations, loading pictures, flag letters, VO, crosshairs, Coral Sea in Air Superiority, landing gear, translated soldiers | built; landing gear not seen working |

### 2026-11-16 to 11-27: speed, process and the move to Rust

| Date | What | Outcome |
|---|---|---|
| 11-17 | DbxEdit's commands in the suite's Rust core | proven identical |
| 11-18 | DbxEdit.exe and FbrbTool.exe retired; ruff and mypy in the tests; the map export's install (E3) | the suite's Rust core required |
| 11-19 | D1, D1f, D1f2 (the suite's binary for culltree, aptgraft, aptcheck; outputs identical both ways, c6936f6); E3b-E3d | done |
| 11-19 | Scratch rule | each stage deletes its work folder on success; streaming replaced 4.5 GB, 0.6 GB and 1.5 GB unpacks |
| 11-20 | In-game tests paused by the user | open in-game checks stay open |
| 11-20 | Map Inspector and Navigation Studio retired into the map editor | the editor's All fields / Links / Measure and its AI workspace |
| 11-20 | WK1 `work\` clean-up (user-approved) | kept the Napisal and package.mft backups and `work\audit`; Nelson Bay's hand-built bundles moved to a dated backup; debug unpacks archived to a zip and deleted; `import_backup` (1.1 GB, every file duplicated elsewhere) and the ledger tests' scratch deleted; about 2.35 GB freed |
| 11-21 | DF2: the install ledger | every whole-file write through one ledger (section 1.10) |
| 11-21 | OR0 and OR1 | the oracles, the tracker, the lock, the side-by-side levels; the WW2 install in Rust |
| 11-21 | Quality round 2 | the last mypy baselines (`tests` 193, `ww2` 721) to 0 |
| 11-22 | Vietnam on by default | `vietnam=1` in the shipped ini and when the key is missing |
| 11-27 | OR6 and OR15 | the map-export install in Rust; one ledger implementation |

---

## Part 3: progress estimates

The notes kept dated estimates (weights from 2026-10-16: Phase 0 5 %, Goal 1 20 %, tooling 15 %, Goal 2 15 %, Goal 3
30 %, Goal 4 15 %). They are estimates; where the source gave a range or a conservative reading it said to state both.

| Date | Phase 0 | Goal 1 | Tooling | Goal 2 | Goal 3 | Goal 4 | Overall |
|---|---|---|---|---|---|---|---|
| 10-15 (old weights) | ~100 | ~88 | - | ~10 | ~30 | ~8 | ~42-45 |
| 10-16 | ~100 | ~88 | ~40 | ~10 | ~25 | ~8 | ~39 |
| 10-19 | ~100 | ~88 | ~55 | ~10 | ~30 | ~8 | ~43 |
| 10-20 | ~100 | ~88 | ~58-60 | ~10 | ~40-45 | ~8 | ~46-48 (conservative ~47) |
| 10-21 | ~100 | ~88 | ~61-62 | ~10 | ~48-52 | ~8 | ~49.5-50 |
| 10-23 | ~100 | ~88 | ~66 | ~35 | ~54 | ~8 | ~55 |
| 10-24 | ~100 | ~90 | ~67 | ~42 | ~55 | ~9 | ~57 |
| 10-25 | ~100 | ~91 | ~67 | ~45 | ~55 | ~9 | ~58 |
| 10-26 | ~100 | ~93 | ~78 | ~55 | ~62 | ~20 | ~65 |
| 10-31 | ~100 | ~93 | ~85 | ~55 | ~64 | ~20 | ~67 (the WW2 project outside the weights) |

## Part 4: open at the last edit

- **Play tests waiting** (unchanged since 2026-10-26, and paused since 2026-11-20): Weapons & Gadgets / My Stats, button
  prompts, the stock-MP AI builds, NavKit's current build on ONS_MP_002 (M-COM arming, D lines / F cells, route
  islands, ladders, a destroyed house: 556 placed objects carry `DisablePathfinding = PdtWhenDestroyed`), a NavKit
  vehicle file, the full-round stats test, the Mark V, the console Onslaught maps, the Nelson Bay fixes, the WW2
  bayonet and landing gear, the first map-editor export.
- **ONS_MP_002:** on DICE's own file some units walk north toward the map edge or stop in lines; attackers shuffle after
  the first M-COM; NavKit's failures at (82-83, 254) toward Fishing Port were traced to the runtime's query-chain check
  (0x105C440), parked as a known confound (0.65 % of requests).
- **Onslaught:** Isla Inocentes' signs (0x98BD6E); explosive objects disabled on all four ports; Nelson Bay's stage 2 a
  hand run; the console `ons_templates` parity; a second Rush stage never reached; Napisal's maps' cull slots.
- **NavKit:** sliver areas, the remaining walkability gap (~2 % in base areas, ~4 % on steep terrain; the step limit
  0.28 m vs 0.4 m), the order nodes' small connectivity drop on sp_004_b, the second search stage's candidate list and a
  second resolver caller, `navgen` capture (only two sectors set up, so the seed choice is inferred). The 2026-10-31 run
  was slightly worse on `nodes_near` and D-line recall than its reference, cause not established.
- **Later, with the bot layer:** routes across domains (infantry and land vehicles on Kynapse data, boats on a water
  mesh, aircraft on a safe-altitude field, joined by transfer points; the patrol boat's AI profile has navigation
  NTNone, so its driver never asks for a route) and breach links through destruction (precomputed beside the path
  data, enabled by the DLL when the game reports a part destroyed; regenerating path data in game ruled out).
- **Menus:** close the gaps left by removed dropdown items (requested 2026-10-15); Play Now left stock by design;
  Awards, Dog Tags and per-item stat lines still empty offline.
- **Other:** remove the research probes once answered (stats probes, `killprobe`, `captureprobe`, the VO walk probe);
  the aimer instances for aim assist not found in memory; presets, rumble and PlayStation pads; the no-traffic check
  with Wireshark during a real match; the installer and the Napisal import step.

## Sources
- `<private>/opfor-research/DEVELOPMENT_NOTES.md` (the full notes, private; 2026-10-13 to 2026-11-27).
- DC0's database (`<suite>/tools/decomp/decomp.py <address> --info`), for the address rechecks of 2026-11-28.
- [MP_APPLICATION_LOG.md](../MP_APPLICATION_LOG.md), [left-out-summaries.md](../left-out-summaries.md),
  [MIGRATION.md](../MIGRATION.md).
