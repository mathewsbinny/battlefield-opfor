---
title: Supported game files
type: reference
audience: player
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Supported game files

This page lists the game files Battlefield OPFOR is made from and what Setup checks before it uses them. You supply
every file from your own copies of the games; Battlefield OPFOR ships none of them.

## The sources
| Game | What you give Setup | Setup's box | Command-line option | What Setup checks |
|---|---|---|---|---|
| BFBC2 (required) | your BFBC2 PC install folder | **BFBC2 PC Folder (read-only)** | `--bfbc2 <folder>` | `BFBC2Game.exe` is a Windows program; the `Dist` and `Package` folders exist |
| Vietnam | the Vietnam expansion, installed in that BFBC2 folder | the Vietnam tick box | (on unless `--no-vietnam`) | nothing separate: it is part of the BFBC2 folder |
| BFBC1 | a disc image (`.iso`) of your Xbox 360 Battlefield: Bad Company disc | **BFBC1 Xbox 360 ISO** | `--bfbc1-iso <file>` | the file is an Xbox 360 disc image (XISO) |
| BF1943 | your Xbox Live Arcade package of Battlefield 1943 | **BF1943 XBLA File** | `--bf1943-xbla <file>` | the file is an Xbox 360 package (STFS: `LIVE`, `PIRS` or `CON`); a folder the package was already extracted to (holding `dist/xenon/`) works too, and is only read |
| Onslaught | the Onslaught levels from the Xbox 360 BFBC2 add-on: an extracted `levels` folder, or the add-on's package files | **Onslaught Xbox Levels Dir** | `--onslaught-dir <folder>` | the folder exists |
| BFBC2 pad aim (optional) | a disc image (`.iso`) of your Xbox 360 BFBC2 disc, a Games on Demand copy (the file without an extension next to its `.data` folder, or that folder), an STFS package, or its extracted folder. Setup reads only its controller aim settings (one file, `mp_common`'s `level-00.fbrb`), so a pad aims in BFBC2 as on the console; left empty, BFBC2's pads use the PC aim | **BFBC2 Xbox 360 copy (optional, pad aim)** | `--bfbc2-xbox <file or folder>` | the path exists; a file it cannot read is a warning, not an error |

## Requirements between the games
- **BF1943** is built partly from BFBC2's files. It needs the Vietnam expansion and BFBC2's campaign levels in your
  BFBC2 folder; Setup warns when either is missing.
- **Onslaught** uses the BFBC2 maps it is played on, so it needs a full BFBC2 install.

## Versions
Setup checks the kind of each file, not yet its exact version. Use the latest released version of each game: BFBC2
for PC with its last update, and the Xbox 360 releases of the console games. A file from another version may fail to
convert or may not start.

## What Setup never does
- It never writes to your BFBC2 folder. It copies what it needs into the Battlefield OPFOR install.
- It never changes your disc image or package files.
- It does not download game content.

## See also
- [Games and eras](games-and-eras.md)
- [Add a game](../how-to/add-a-game.md)
