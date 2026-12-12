---
title: 0002. Version 1 ships five games together
type: decision
audience: developer
status: accepted
owner: setup
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0002. Version 1 ships five games together

## Context
bfo grew from a BFBC2 mod into a platform for several Battlefield games. Some of them were side projects with their
own repositories and goals (a "Pacific War" variant of BF1943, a community Onslaught install). The user needed one
release target. On 2026-12-04 they ruled that version 1.0 contains every game, with no release cut game by game.
On 2026-12-07 they narrowed BF1943 to its Vanilla form for v1 (see
[0003](0003-bf1943-plus-is-a-separate-later-era.md)).

## Decision
bfo 1.0 ships these games together, each fully playable offline with bots:
- Battlefield: Bad Company 2 (BFBC2), campaign and multiplayer;
- BFBC2 Vietnam;
- Battlefield: Bad Company (BFBC1), ported from the Xbox 360 disc;
- Battlefield 1943 (BF1943) Vanilla, ported from the Xbox Live Arcade file;
- Onslaught, ported from the Xbox Live Arcade file.

The bot bar for v1: bots play every game mode, use every vehicle, play the objectives, and give and follow orders.

## Consequences
- A game that is not ready holds the release; there is no partial release.
- The release gate for bots is the unattended acceptance matrix, `BOT-13`.
- Onslaught is built from the player's Xbox file and their PC install only. The community mod's files are not needed
  by players.
- Work that is not needed for v1 is tagged medium term in the task registry (for example `BF43-ERA-02`, `GFX-02`).

## Alternatives considered
- Release BFBC2 first and add games later: rejected by the user. The games share the host, Setup and the bot stack,
  so a staged release would freeze shared code too early.
