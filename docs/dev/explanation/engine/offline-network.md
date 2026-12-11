---
title: Offline network
type: explanation
audience: developer
status: current
owner: host
last-reviewed: 2026-12-11
---
# Offline network

This page explains how bfo hosts a multiplayer match inside one game process, how the menus list offline matches,
and how the host's network guard keeps the game off every network. Read it before you touch the start queue, the
server-browser hooks or `net_guard.rs`.

## The problem
BFBC2's multiplayer expects EA's online back end and a separate server. EA's back end is gone, and bfo must play
offline: no traffic leaves the PC, and Windows Firewall never asks about `OPFOREngine.exe`. The engine still has to
run a full multiplayer match, with its own server, on the player's machine.

## How it works

### Hosting a match in one process
The main menu's `hostMultiplayerLocal` command (id 0xA; `hostMultiplayer` is 9) runs the engine's own local-host
path:
1. The main-menu dispatcher (0x77BC10) runs the shared handler for ids 9 and 0xA. It builds a start request (type 1
   for local, level `Levels/<map>`) and queues it on the UI manager.
2. `processStartRequests` (0x951E00) posts a host message.
3. The session's message handler (0x56A890) sets mode 1, the local flag and state 5.
4. The state machine (0x56A6D0) runs the local session start (0x565450). It loads `Persistence/MP_Template`, creates
   the in-process server and connects to 127.0.0.1.
5. The transport choice (0x54AF2C) is 0 in-memory, 1 sockets or 2 remote join. Sockets time out after about 7 s,
   because the in-process server never listens on PC, so the host forces the in-memory transport when the local flag
   is set.

A running offline match passes the session states 5, 7, 13, 4, 8, 6, 9, 14, 3 (`<suite>/spec/engine/loading.md`,
LOAD-*). A campaign level started as a multiplayer match stalls at 14.

The host detours `processStartRequests` (`crates/opfor-host/src/start_queue.rs`). Every queued start that names a
level gets the per-level start work once (the Onslaught stopwatch reset, a log line). The same detour drives the
developer trigger; see [start a level directly](../../how-to/start-a-level-directly.md).

### The network layer
- Offline matches open no sockets. Only one game instance runs (a named mutex; `-runMultipleGameInstances` and
  `-dedicated` skip it).
- The game's own sockets are UDP only. Above them a connection manager does a challenge handshake, ghosts, moves and
  voice. There are 14 disconnect reasons (`<suite>/spec/engine/network.md`, NET-*).
- The level checksum runs on both load paths; a level registered without its bundles crashes it
  ([bundles and registration](bundles-and-registration.md)). PunkBuster loads only from `pb\`.
- The client contains the whole server and can join by address. The back end is EA's Plasma (FESL, then Theater).
  Remote and LAN play are studied in `<suite>/spec/engine/network_feasibility.md`, not built.
- Server-browser rows are 0xF0-byte records keyed by mode name; a key shared by two modes blanks one mode's rows.

### The offline menus
- **Ad-Hoc Matches** fills the server list from the level catalogue, which is built from the `*_description`
  partitions.
- **Offline Matches** uses `extern.multiplayerMaps`. Its builder (0x9421F0) filters records by the matchmaking tag
  (`BC2` or `VIETNAM`).
- The menu patches remove the online gates per call site ([menus and APT](menus-and-apt.md)); `extern.isLive` is
  never changed.
- The host hooks the catalogue in three places: 0x95178F keeps a level name without digits whole, 0x956C2F looks up a
  bfo Conquest or Air Superiority row under its own catalogue mode name, and 0x9421F0 adds one ONSLAUGHT record per
  Onslaught map in `config/maps.ini` to the Offline Matches panel. That record's `startFindServer` starts the level
  as an offline match.

### The network guard
`crates/opfor-host/src/net_guard.rs` enforces the rules below for the whole process:

| Call | Rule |
|---|---|
| `connect`, `sendto`, `WSAConnect`, `WSASendTo`, `WSASendMsg` | loopback only (127.0.0.0/8, `::1`) |
| DNS (`gethostbyname`, `getaddrinfo`, `GetAddrInfoW`, `gethostbyaddr`) | only `localhost` and 127.x literals; anything else fails without a query |
| `bind` | any address that is not loopback (the wildcard, a LAN or public address) is rewritten to loopback, port kept |
| an unbound socket's first send or connect | bound to loopback first (Windows would bind the wildcard) |
| `listen` | refused on a socket bound to a non-loopback address |
| WinHTTP (`WinHttpConnect`, `WinHttpSendRequest`) | always fails |
| ICMP echo | loopback only |
| NetBIOS | local adapter queries only |
| `socket`, `accept`, `send`, `recv`, `recvfrom`, `closesocket`, `WSAIoctl` | logged, never blocked |

- **Hooked in place from process start.** The guarded exports of the 32-bit system DLLs begin with the hot-patch
  prologue. The guard replaces those five bytes with a jump to its wrapper, so every caller in every module goes
  through it, whatever the import style. WS2_32's exports are hooked from a TLS callback of `OPFOREngine.exe`, which
  runs before the entry point and before any DLL injected at start; WinHTTP, ICMP and NetBIOS are hooked before the
  game's import table is resolved.
- **Matched by address as a fallback.** A function whose prologue is not the expected one is routed through the
  game's import table instead: every import whose resolved target is a guarded function goes to the wrapper,
  whatever DLL name or ordinal it used (`BFBC2Game.exe` imports WS2_32 by ordinal), as does every hit of the
  executable's own `GetProcAddress`.
- Blocked calls are logged with the caller's module and rate-limited.
- `[patches] offline_network_guard = false` in `config/opfor.ini` turns the guard off. The in-place hooks are then
  removed and the log says so loudly.

### The EA sign-in gate
The engine's presence cases post EA requests that never answer offline (also friends, messages, playgroups,
join-session, gamer card and the browser jobs). The host answers them locally: presence is answered, terms of
service and account creation are removed, and the EULA is kept. Ownership checks are never touched.

## Design choices
- **The engine host stays offline; the hub may go online.** By the user's network policy, the hub (`OPFOR.exe`) may
  use the network for its own features, while `OPFOREngine.exe` never talks to anything outside the PC and never
  triggers a firewall prompt. Today the hub opens no connection either.
- **Rewrite, do not refuse, binds.** Rewriting a wildcard bind to loopback keeps the engine's own in-process traffic
  working while no port is opened on a network interface.
- **In-place hooks over import patching.** Import patching missed ordinal imports and calls from other modules (a
  debugging DLL listening on all interfaces caused the firewall prompt); in-place hooks cover every caller.

## Limits
- Remote and LAN play are not built.
- A no-traffic check during a full live match has not been recorded; the guard's rules are **verified offline** by
  its unit tests and the 32-bit in-place test.

## See also
- Spec: `<suite>/spec/engine/network.md`, `<suite>/spec/engine/network_feasibility.md`,
  `<suite>/spec/engine/loading.md`.
- Code: `crates/opfor-host/src/net_guard.rs`, `crates/opfor-host/src/start_queue.rs`,
  `crates/opfor-host/src/server_browser.rs`.
- [Persistence](persistence.md) for the stats hand-overs at a round's end.
