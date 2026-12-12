---
title: 0001. bfo builds its own install from the player's files and never changes their BFBC2 install
type: decision
audience: developer
status: accepted
owner: setup
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0001. bfo builds its own install from the player's files and never changes their BFBC2 install

## Context
Battlefield OPFOR (bfo) runs several games on the engine of Battlefield: Bad Company 2 (BFBC2) for PC. The engine,
the data and the console games belong to EA, so bfo cannot ship them. Earlier work modified a BFBC2 install in place
and shared its Documents folder. That made a clean install impossible and put the player's own game, settings and
saves at risk. The user set the install model in the project baseline of 2026-12-04.

## Decision
The player installs BFBC2 for PC themselves. They may also supply the Vietnam DLC, a BFBC1 Xbox 360 disc image, the
BF1943 Xbox Live Arcade file and the Onslaught Xbox Live Arcade file. `Setup.exe` reads these files, converts them
and writes the result into bfo's own install folder, wherever the player chooses. Setup and the games at run time
never write to the player's BFBC2 install, its settings, its saves or its registry key.

## Consequences
- Setup treats the BFBC2 folder as read-only. It copies what it needs into `engine/`, `modules/` and `cache/`.
- The engine host (`OPFOREngine.exe`) redirects user data per game: the Documents folder, the registry key and the
  named mutexes (`crates/opfor-host/src/userdata.rs`). See
  [persistence](../dev/explanation/engine/persistence.md).
- Every write Setup makes is recorded in the install ledger (`ledger/`), so repair and uninstall work on bfo's folder
  only.
- An end-to-end proof that nothing touches the BFBC2 install is open work: `SETUP-04`.

## Alternatives considered
- Patch the player's BFBC2 install in place: rejected. It breaks the player's game and cannot be undone reliably.
- Ship a ready-made install: rejected. It would distribute EA content (see
  [0012](0012-never-ship-ea-content.md)).
