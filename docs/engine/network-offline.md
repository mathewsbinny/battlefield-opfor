# Network and offline play

**Status:** **written**. The offline host path was reverse-engineered in October 2026 and works in
project-opfor-bfbc2; the network layer chapter (NET2) is **static only**. battlefield-opfor's network guard has a gap
(MV0 #1), being fixed (**issued**, to confirm).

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
OPFOR's developer trigger hooks 0x951E00 (`[dev] level=`, then F9 or autostart); battlefield-opfor does not have this
hook yet (MV0 #4), and with it OPFOR also applied the per-level licence decision to every queued start.

## Current truth: the network layer
- Offline matches open no sockets. Only one game instance runs (a named mutex; `-runMultipleGameInstances` and
  `-dedicated` skip it).
- The game's own sockets are UDP only. Above them a connection manager does a challenge handshake, ghosts, moves and
  voice. There are 14 disconnect reasons.
- Settings: the network settings (ports, title id, protocol version, the build string as `Network.Version`, max
  clients) and 41 named start-up options such as `-listen`.
- The level checksum runs on both load paths; a level registered without its bundles crashes it
  ([bundles-registration.md](bundles-registration.md)). PunkBuster loads only from `pb\`.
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

## The network guard
- **OPFOR:** loopback only. WinHTTP always fails; DNS answers only localhost. It matched the import table by resolved
  address. A no-traffic check during a real match was never done.
- **battlefield-opfor:** BFBC2Game.exe imports Winsock by ordinal (41 imports), and the host's PE loader passes
  ordinal imports through without its override, so the connect / bind / sendto hooks never install. Only
  `WinHttpConnect` is guarded. DNS, `WSASendTo`, `WSAConnect`, ICMP, NetBIOS, `WinHttpSendRequest` and
  `GetProcAddress` are not. The fix is to match by resolved address, ordinals included (MV0 rank 1, size S).

## The EA sign-in gate
The engine's presence cases post real EA requests that never answer offline (also friends, messages, playgroups,
join-session, gamer card, the browser jobs). The design (XB3D0 D, MC0) answers them in the host: presence answered
locally, terms of service and account creation removed, the EULA kept, ownership checks untouched. Today's host
sends BF1943 the wrong presence event, sends BFBC1 Connected without Connecting first, and writes "PS3" where the
movies test "Ps3".

## Sources
- `<suite>/spec/engine/network.md` (NET-*, 25 rules after NET2, 2026-11-23), `<suite>/spec/engine/network_feasibility.md`,
  `<suite>/spec/engine/loading.md` (LOAD-*: session states).
- `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 2 (the network guard, the offline MP call chain, online gates, the offline
  server browser), `<private>/opfor-research/research/AUDIT.md`.
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md) headlines 1 and 4; [XB3D0 report](../research/rounds/XB3D0_REPORT_2026-11-27.md) section D.
- The October 2026 static RE of the host path (summarised here; the decompiler notes behind it are private).
