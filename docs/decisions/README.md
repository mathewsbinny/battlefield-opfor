---
title: Decision records
type: readme
audience: developer
status: current
owner: docs
last-reviewed: 2026-12-12
---
# Decision records

One record per standing decision: the context, the decision, its consequences and the alternatives turned down.
Read the records before you change something they cover.

## Records

| Record | Decision |
|---|---|
| [0001](0001-bfo-builds-its-own-install-from-the-players-files.md) | bfo builds its own install from the player's files and never changes their BFBC2 install |
| [0002](0002-v1-ships-five-games-together.md) | version 1 ships five games together |
| [0003](0003-bf1943-plus-is-a-separate-later-era.md) | BF1943 is Vanilla only in v1; BF1943+ becomes its own era later |
| [0004](0004-each-game-matches-its-original.md) | each game matches its original, except the Xbox 360 menu buttons |
| [0005](0005-the-hub-may-go-online-the-engine-stays-offline.md) | the hub may go online; the engine host stays offline |
| [0006](0006-dice-ai-keeps-its-path-data-injected-bots-use-causeway.md) | DICE's AI keeps its own path data; bots bfo adds use causeway |
| [0007](0007-navigation-meshes-ship-pre-built.md) | navigation meshes ship pre-built with the release |
| [0008](0008-ported-games-default-to-dx10-and-dx11.md) | the ported games default to Dx10 and Dx11 |
| [0009](0009-v1-controller-support.md) | v1 supports Xbox, DualShock 4 and DualSense pads in every game |
| [0010](0010-setup-accepts-only-supported-file-versions.md) | Setup accepts only the game file versions bfo is built for |
| [0011](0011-mit-licence-with-an-lgpl-process-boundary.md) | bfo is MIT; LGPL code runs only in a separate process |
| [0012](0012-never-ship-ea-content.md) | bfo never ships EA content; it ships recipes |
| [0013](0013-never-bypass-ownership-checks.md) | bfo never bypasses ownership or copy-protection checks |
| [0014](0014-bots-coordinate-the-same-in-every-game.md) | bots coordinate the same way in every game; what they show follows the game |
| [0015](0015-uninstall-restores-the-pre-install-state.md) | a full uninstall restores the folder as it was before the install |
| [0016](0016-bot-protocol-0-4.md) | new bot action flags bump the bot protocol to 0.4 |
| [0017](0017-render-sync-fix-in-every-era.md) | the render dispatch deadlock fix is installed in every era |
| [0018](0018-the-opfor-repository-is-retired.md) | the OPFOR repository is retired |
| [0019](0019-mouse-aims-as-bfbc2-pads-as-each-console-original.md) | the mouse aims as BFBC2 PC in every game; a pad aims as each game's console original |

The map editor's rulings are the suite's decision records 0005 to 0008 (`<suite>/docs/decisions/`).

## Add a record

1. Copy the shape of an existing record: front matter with `type: decision`, `status: proposed` or `accepted` and
   `decided`, then Context, Decision, Consequences, Alternatives considered.
2. Number it with the next free number. Numbers are never reused or changed.
3. Add a row to the table above and to [the docs home](../README.md).
4. When a decision is overturned, set the old record's `status: superseded` and `superseded-by`, keep the file, and
   write a new record.

See [write docs](../dev/how-to/write-docs.md) for the standard.
