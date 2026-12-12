---
title: Eras
type: explanation
audience: developer
status: current
owner: eras
last-reviewed: 2026-12-12
---
# Eras

This page is the developer index of the eras bfo runs in the BFBC2 PC engine: where each era's content comes from,
which engine mode it runs on, and which page explains it. Players have their own page of the games.

## How it works
An era is a body of content with its own module folder (`modules/<slug>`), `launch.ini` `mode=` value, saves and
settings. Each era runs on one native engine mode, the engine's game-mod value (`opfor_vfs::EraId`,
`crates/opfor-vfs/src/modes.rs`; see [eras and game modes](../engine/eras-and-game-modes.md)). Onslaught is a game
mode inside the BFBC2 era.

| Era | Slug | Engine mode | Content from | Page |
|---|---|---|---|---|
| BFBC2 | `bfbc2` | 0 | the player's PC install | [BFBC2](bfbc2.md) |
| Vietnam | `vietnam` | 1 | the player's PC install (DLC) | [Vietnam](vietnam.md) |
| BF1943 (Vanilla) | `bf1943` | 2 | the player's Xbox Live Arcade copy | [BF1943](bf1943.md) |
| BF1943+ | `bf1943plus` | 2 | an overlay on the installed BF1943 era (optional, later) | [BF1943](bf1943.md#two-eras) |
| BFBC1 | `bfbc1` | 3 | the player's Xbox 360 disc | [BFBC1](bfbc1.md) |
| Onslaught | (BFBC2 era) | 0 | the player's Xbox 360 files | [Onslaught](onslaught.md) |

## Design choices
- bfo never ships EA content; every era is built from the player's own copies
  ([ADR 0012](../../../decisions/0012-never-ship-ea-content.md)).
- bfo never touches ownership checks (FLEXnet, copy protection, content checks)
  ([ADR 0013](../../../decisions/0013-never-bypass-ownership-checks.md)). Vietnam is owned DLC, offline and on by
  default; `vietnam=0` turns it off.
- Each game matches its original ([ADR 0004](../../../decisions/0004-each-game-matches-its-original.md)).
- BF1943 is Vanilla only in version 1; BF1943+ is a separate later era
  ([ADR 0003](../../../decisions/0003-bf1943-plus-is-a-separate-later-era.md)).
- Each era's saves and settings are its own.

## Limits
Open work per era, with its task codes, is in the generated [task list](../../../tasks/TASKS.md).

## See also
- [Level reachability](../../reference/level-reachability.md): which menu path reaches each level.
- [Register a new level](../../how-to/register-a-new-level.md).
- [Rendering ported content](../engine/rendering-ported-content.md).
