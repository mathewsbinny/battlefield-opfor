# Network and offline play

**Status:** **written**; checked 2026-11-28 (KB1). The offline host path was reverse-engineered in October 2026 and
works in project-opfor-bfbc2; the network layer chapter (NET2) is **static only**. battlefield-opfor's network guard
gap (MV0 #1) was closed in bfo-fix3 (5c978fd, merged 2026-11-27); no live check of it yet.

## Current truth: hosting a match in one process
The main menu's `hostMultiplayerLocal` command (id 0xA; `hostMultiplayer` is 9) runs the engine's own local-host
path:
1. The main-menu dispatcher (0x77BC10) runs the shared handler for ids 9 and 0xA. It builds a start request (type 1
   for local, level `Levels/<map>`) and queues it on the UI manager.
2. `processStartRequests` (0x951E00) posts a host message.
3. The session's message handler (0x56A890) sets mode 1, the local flag and state 5.
4. The state machine (0x56A6D0) runs the local session start (0x565450): it loads `Persistence/MP_Template`, creates
   the in-process server and connects to 127.0.0.1.
5. The transport choice (0x54AF2C): 0 in-memory, 1 sockets, 2 remote join. Sockets time out after about 7 s because
   the in-process server never listens on PC, so OPFOR forces the in-memory transport when the local flag is set.

Session states for a running offline match: 5, 7, 13, 4, 8, 6, 9, 14, 3. A campaign level started as MP stalls at 14.
Both OPFOR and battlefield-opfor hook 0x951E00 (`processStartRequests`). battlefield-opfor's detour (bfo-fix3,
18058ba, `start_queue.rs`) gives every queued start that names a level the per-level start once (the Onslaught
stopwatch reset, a log line), and drives the developer trigger (`[dev]` in `opfor.ini`: `level`, `autostart`,
`autostart_delay_ms`, F9, `start_type`, `start_command` / `start_args`). OPFOR also applies the per-level licence
decision there; battlefield-opfor leaves it out, because licensing is deferred to the end of the project.

## Current truth: the network layer
- Offline matches open no sockets. Only one game instance runs (a named mutex; `-runMultipleGameInstances` and
  `-dedicated` skip it).
- The game's own sockets are UDP only. Above them a connection manager does a challenge handshake, ghosts, moves and
  voice. There are 14 disconnect reasons.
- Settings: the network settings (ports, title id, protocol version, the build string as `Network.Version`, max
  clients) and 41 named start-up options such as `-listen`.
- The level checksum runs on both load paths; a level registered without its bundles crashes it
  ([bundles-registration.md](bundles-and-registration.md)). PunkBuster loads only from `pb\`.
- The client contains the whole server and can join by address. The back end is EA's Plasma (FESL then Theater);
  Plasma's game manager has a LAN broadcast mode. Remote and LAN play are studied in `network_feasibility.md`, not
  built.
- Server-browser rows are 0xF0-byte records keyed by mode name; a key shared by two modes blanks one mode's rows.

## Current truth: the offline menus (project-opfor-bfbc2)
- **Ad-Hoc Matches** fills the server list from the level catalogue, which is built from the `*_description`
  partitions.
- **Offline Matches** uses `extern.multiplayerMaps` (its builder 0x9421F0 filters records by the matchmaking tag,
  `BC2` or `VIETNAM`).
- Online gates are removed per call site in the menus; `extern.isLive` is never changed.

### In battlefield-opfor (SP-2, branch `sp2`, 2026-11-28, static only)
The 12 menu patches are applied by `opfor-cli bfbc2-menus` into the BFBC2 era's overlay
([menus-apt.md](menus-and-apt.md#opfors-menu-patches)); the host has the catalogue hooks: 0x95178F (a digitless level
name kept whole), 0x956C2F (an OPFOR Conquest / Air Superiority row looked up under its own catalogue mode name) and
0x9421F0 (one ONSLAUGHT record per installed maps.ini Onslaught map in the Offline Matches panel, BFBC2 era; its
`startFindServer` starts that level as an offline match). The suite's patch-site table does not list these three sites
yet (`PENDING_SUITE` in `patch_sites_check.rs`).

## The stats hand-overs and the save location
- **Two hand-overs** (PERS-SAVE-2, DQ7): the server's stats manager hands each changed stats object to the listener's
  slot +0x20 with a second argument: **0, the checkpoint** (0x84CAE0, every 300 s of a round; switch
  `Server.DisableCheckpoints`) and **1, the finalize** (0x84CB90; switch `Server.DisableFinalize`), run at a round's
  end (0x86FAD0) and at every campaign save (0x687EC0, CAMP-SAVE-4). `Server.DisableCheckpoints` turns off only the
  stats checkpoint, never the campaign's saves.
- **The host's detour** (`crates/opfor-host/src/persistence.rs`, fixed in SP-2): only the local player's finalize
  writes. In a multiplayer session it writes the career, `user\stats.txt`, and ends the Onslaught round clock; in a
  campaign session it writes `user\stats_campaign.txt` (beside `stats.txt`, same `name=value` format). A checkpoint
  writes nothing. Before SP-2 the argument was ignored: every campaign save rewrote `stats.txt` from the campaign
  player's stats and the first 300 s checkpoint stopped the Onslaught clock (issue B43).
- **Which session:** as the engine tells it, the UI manager's single-player byte +0x82CC0 (set to 1 by the start queue
  0x951E00 for start types 3 and 4, `newSP` / `startSingleplayer` / `continueSP`; to 0 for types 0, 1 and 9; read by
  0x8FED40); the start queue's last start type when the byte cannot be read. The unlock computation seeds the local
  player from the same session's file. The listener's slot is hooked at the first unlock computation or the first UI
  frame with a listener, so a campaign-only session's saves are seen too.
- **The campaign save** is `GameSettings.bin` (its `header` and `body` streams, CAMP-SAVE-1) in the era's user-data
  folder, `<Documents>\Battlefield OPFOR\BFBC2\BFBC2\`. On that folder's first use the host copies the base game's
  `settings.ini`, `GameSettings.ini` and `GameSettings.bin` in once (`userdata.rs` `FIRST_USE_FILES`), so a base-game
  campaign continues; kept by the user's ruling of 2026-11-28 ([../decisions/README.md](../../../decisions/README.md)).

## The network guard
- **OPFOR:** loopback only. WinHTTP always fails; DNS answers only localhost. It matched the import table by resolved
  address. A no-traffic check during a real match was never done.
- **battlefield-opfor (since bfo-fix3, 5c978fd, 2026-11-27):** a port of OPFOR's guard (`crates/opfor-host/src/net_guard.rs`).
  The guarded functions' addresses are resolved up front, and every import whose target matches (any DLL, by name or
  by ordinal) is routed to the wrapper, as is every hit of the exe's own `GetProcAddress` lookups. Covered as in
  OPFOR: socket, bind (any address to 127.0.0.1), connect, `WSAConnect`, listen, accept, send, recv, sendto,
  `WSASendTo`, recvfrom, closesocket, the three DNS lookups, `WinHttpConnect`, `WinHttpSendRequest`, `IcmpSendEcho2`,
  NetBIOS (local queries only), `GetProcAddress`. Loopback stays allowed; blocked calls are logged and rate-limited.
  `[patches] offline_network_guard` in `opfor.ini` switches it (default on). Until then BFBC2Game.exe's 41 Winsock
  ordinal imports had bypassed the override, so only `WinHttpConnect` was guarded (MV0 rank 1). A no-traffic check
  in a live match is still to do.

## The EA sign-in gate
The engine's presence cases post real EA requests that never answer offline (also friends, messages, playgroups,
join-session, gamer card, the browser jobs). The design (XB3D0 D, MC0) answers them in the host: presence answered
locally, terms of service and account creation removed, the EULA kept, ownership checks untouched (the
console-menu offline ruling, 2026-11-27). HK1 (**issued**, HK1a-6) shims BF1943's empty `requestLBList` /
`requestFLList` arguments, which the dispatcher read past. According to XB3D0 (2026-11-27), today's host
sends BF1943 the wrong presence event, sends BFBC1 Connected without Connecting first, and writes "PS3" where the
movies test "Ps3".

## Sources
- `<suite>/spec/engine/network.md` (NET-*, 25 rules after NET2, 2026-11-23), `<suite>/spec/engine/network_feasibility.md`,
  `<suite>/spec/engine/loading.md` (LOAD-*: session states).
- `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 2 (the network guard, the offline MP call chain, online gates, the offline
  server browser), `<private>/opfor-research/research/AUDIT.md`.
- [MV0 report](../../../research/rounds/MV0_REPORT_2026-11-27.md) headlines 1 and 4; [XB3D0 report](../../../research/rounds/XB3D0_REPORT_2026-11-27.md) section D.
- battlefield-opfor commits 5c978fd (the network guard by address) and 18058ba (the start-queue hook and `[dev]`
  trigger), bfo-fix3, merged 2026-11-27 (4036e32).
- [DQ7 report](../../../research/rounds/DQ7_REPORT_2026-11-28.md); `<suite>/spec/engine/persistence.md` PERS-SAVE-2,
  `<suite>/spec/engine/campaign.md` CAMP-SAVE-1 / CAMP-SAVE-4; round SP-2 (branch `sp2`).
- The October 2026 static RE of the host path (summarised here; the decompiler notes behind it are private).
