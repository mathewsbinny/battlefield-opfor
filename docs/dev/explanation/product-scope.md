---
title: Product scope
type: explanation
audience: developer
status: current
owner: docs
last-reviewed: 2026-12-11
---
# Product scope

This page explains what Battlefield OPFOR (bfo) is, who it is for, and what version 1 contains. Read it before you
pick up work, so you know whether a task belongs to v1, to the medium term, or to no one.

## The problem
Several Battlefield games are locked to old consoles or to online services that no longer run: Battlefield: Bad
Company (BFBC1) and the Onslaught mode exist only on Xbox 360, Battlefield 1943 (BF1943) only on consoles, and
Battlefield: Bad Company 2 (BFBC2) multiplayer needed EA's servers. Players who own these games cannot play them
offline with bots on a PC.

bfo may not ship the games themselves. Everything must be built from files the player already owns.

## What bfo is
bfo is an end-user product. It modifies the BFBC2 PC engine (Frostbite 1.5) into a platform that hosts several
working Battlefield games. It is not a reimplementation of the engine.

It has four programs:
- **Setup** (`Setup.exe`): reads the player's game files, converts the console games and builds bfo's install folder.
- **the hub** (`OPFOR.exe`): the launcher where the player picks a game.
- **the engine host** (`OPFOREngine.exe`): a 32-bit program that loads the player's own BFBC2 executable, redirects
  its file and network access, and patches it per game.
- **`opfor-cli`**: the command-line tool Setup drives; developers and advanced players run it directly.

The install model is [ADR 0001](../../decisions/0001-bfo-builds-its-own-install-from-the-players-files.md): bfo
writes only its own folder and never changes the player's BFBC2 install. How the pieces fit together is in
[architecture](../../architecture/battlefield-opfor.md). The player's view is in
[how bfo works](../../user/explanation/how-bfo-works.md).

## Who it is for
- **Players** who own BFBC2 for PC and, optionally, the console games. They need no development tools.
- **Developers** who work on bfo and its sibling repositories (see [repositories](repositories.md)).

## Version 1
v1 ships every game together, each playable offline with bots
([ADR 0002](../../decisions/0002-v1-ships-five-games-together.md)):

| Game | Source the player supplies | Content |
|---|---|---|
| BFBC2 | BFBC2 for PC, build 795745 | campaign and multiplayer |
| BFBC2 Vietnam | the Vietnam DLC | multiplayer |
| BFBC1 | the Xbox 360 disc image | campaign and multiplayer |
| BF1943 Vanilla | the Xbox Live Arcade file | multiplayer, including Air Superiority |
| Onslaught | the Xbox Live Arcade file | co-op against DICE's AI |

Rules that shape every v1 task:
- **Fidelity:** each game matches its original; the only planned exception is the Xbox 360 menu buttons
  ([ADR 0004](../../decisions/0004-each-game-matches-its-original.md)).
- **Bots:** bots play every mode, use every vehicle, play the objectives, and give and follow orders
  ([ADR 0006](../../decisions/0006-dice-ai-keeps-its-path-data-injected-bots-use-causeway.md),
  [ADR 0014](../../decisions/0014-bots-coordinate-the-same-in-every-game.md)).
- **Offline:** the engine host never reaches the network
  ([ADR 0005](../../decisions/0005-the-hub-may-go-online-the-engine-stays-offline.md)).
- **Graphics:** faithful shaders on Dx10 and Dx11
  ([ADR 0008](../../decisions/0008-ported-games-default-to-dx10-and-dx11.md)).
- **Controllers:** Xbox, DualShock 4 and DualSense pads in every game
  ([ADR 0009](../../decisions/0009-v1-controller-support.md)).
- **Inputs:** one supported version of each player file
  ([ADR 0010](../../decisions/0010-setup-accepts-only-supported-file-versions.md)).
- **Content:** no EA content in the repository or the release; recipes instead
  ([ADR 0012](../../decisions/0012-never-ship-ea-content.md),
  [ADR 0013](../../decisions/0013-never-bypass-ownership-checks.md)).

## Medium term
These follow v1. Their tasks carry the `medium-term` tag in the task registry.
- **BF1943+:** BF1943 with BFBC2 balance, four kits and extra weapons, as its own era `bf1943plus`
  ([ADR 0003](../../decisions/0003-bf1943-plus-is-a-separate-later-era.md)).
- **Dx9 parity** for the ported games (`GFX-02`) and a Vulkan study through DXVK (`GFX-03`).
- **Controllers** beyond the v1 set.
- **Bot learning and tuning** on top of the v1 bot bar.
- **Authoring** in the suite's map editor: remakes of classic maps with BFBC2 and BF1943 assets, and a terrain
  generator.
- **Other Frostbite games** in the suite and bfo (for example Medal of Honor 2010, BF3, BF4).

## Out of scope
- A reimplemented engine. bfo always runs the player's own BFBC2 executable.
- Online play through EA's services, and any network access from the engine host.
- Shipping EA content, or unlocking content the player does not own.
- The community Onslaught mod as a player requirement: Onslaught is built from the player's Xbox file and PC
  install only.
- BF1943's "Pacific War" side project: retired. BF1943+ replaces it.

## See also
- [Repositories](repositories.md): the sibling repositories bfo builds on.
- [Architecture](../../architecture/battlefield-opfor.md): the processes and crates.
- The task registry, rendered as [TASKS.md](../../tasks/TASKS.md).
