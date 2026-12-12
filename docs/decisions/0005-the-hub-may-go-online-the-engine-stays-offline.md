---
title: 0005. The hub may go online; the engine host stays offline
type: decision
audience: developer
status: accepted
owner: host
last-reviewed: 2026-12-11
decided: 2026-12-05
---
# 0005. The hub may go online; the engine host stays offline

## Context
BFBC2's engine opens sockets for multiplayer. bfo's offline multiplayer runs client and server in one process, so the
engine needs no network beyond the local machine. The host's network guard (`net_guard` in `crates/opfor-host`)
already rewrote binds on any address to the loopback address. Even so, Windows Firewall asked "allow public and
private networks" for every new `OPFOREngine.exe` path. The prompt stole focus and hung unattended test sessions. On
2026-12-05 the user ruled where the network line runs.

## Decision
The hub (`OPFOR.exe`, crate `opfor-launcher`) may use the internet. The engine host (`OPFOREngine.exe`, crate
`opfor-host`) stays fully offline: its sockets are limited to loopback by `net_guard`, and nothing is exposed to the
network.

## Consequences
- Engine network fixes go into `net_guard`. bfo never adds firewall rules.
- Hub features that need the internet (for example update checks) stay in the hub and never pass through the engine.
- The socket that escaped the guard was found and closed in `NET-01`. The proof: a fresh exe path shows no firewall
  prompt.
- See [offline network](../dev/explanation/engine/offline-network.md).

## Alternatives considered
- Add a firewall rule at install time: rejected. It needs elevation and exposes a listening game to the network.
- Keep the hub offline too: rejected. The hub is a normal desktop program; only the game must be sealed.
