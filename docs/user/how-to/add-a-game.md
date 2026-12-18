---
title: Add a game to your install
type: how-to
audience: player
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Add a game to your install

Use this page when Battlefield OPFOR already runs BFBC2 and you want to add Vietnam, BFBC1, BF1943 or Onslaught. Each
game is converted from your own game files; nothing is downloaded.

## Before you start
- A working install. See [get started](../tutorials/getting-started.md).
- The source files for the game you are adding. See [supported game files](../reference/supported-game-files.md).
- About 6 GB of free disk space per game, and about 5 GB of free memory while BFBC1 converts.
- Time: a full BFBC1 conversion can take more than an hour; BF1943 takes less.

This page uses `<install>` for your Battlefield OPFOR folder and `<bfbc2>` for your BFBC2 PC folder.

## Steps with Setup
1. Close the hub (`OPFOR.exe`) and the game.
2. Run `<install>\Setup.exe`.
3. Tick the game you want to add and fill in its source:

   | Game | Tick | Source box |
   |---|---|---|
   | Vietnam | **Enable Battlefield: Bad Company 2 Vietnam expansion module** | none: it comes from `<bfbc2>` |
   | BFBC1 | **Enable Battlefield: Bad Company 1 (ISO)** | **BFBC1 Xbox 360 ISO**; also pick what to convert (all maps and missions is the default) |
   | BF1943 | **Enable Battlefield 1943 (XBLA STFS)** | **BF1943 XBLA File** |
   | Onslaught | **Enable Onslaught Co-op module (Xbox DLC)** | **Onslaught Xbox Levels Dir** |

   Optional, for any game: **BFBC2 Xbox 360 copy (optional, pad aim)** takes your BFBC2 Xbox 360 disc image (or a
   Games on Demand copy: the file without an extension next to its `.data` folder) so a pad
   aims in BFBC2 as on the console. Setup reads only the aim settings from it.

4. Click **Preview Plan (Dry Run)** to see the steps.
5. Click **Install & Port**.

Steps that already ran for the games you have are skipped, so only the new game is converted.

## Steps from the command line
You can run the same install without the Setup window.

1. Open PowerShell in `<install>`.
2. Run the install with `--only` and the game's source. For BFBC1:

   ```powershell
   .\utility\opfor-cli.exe install --bfbc2 "<bfbc2>" --only bfbc1 --bfbc1-iso "<path-to-iso>"
   ```

   For BF1943 use `--only bf1943 --bf1943-xbla "<path-to-package>"`. For Onslaught use
   `--only onslaught --onslaught-dir "<path-to-levels>"`. For Vietnam use `--only vietnam`.

Each step prints a line when it starts and finishes. All options are in
[command line](../reference/command-line.md).

## Check that it worked
Start `OPFOR.exe` and open the game's tile. Its maps are listed, and a map starts with **DEPLOY INTO ENGINE**.
`.\utility\opfor-cli.exe install --status` lists the games your install holds.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| Setup says the ISO or package path is empty or missing | the source box is empty or points at a missing file | pick the file again with **Browse...** |
| The preflight step fails with "not a recognized Xbox 360 XISO" or "not an Xbox 360 STFS package" | the file is not a supported source | see [supported game files](../reference/supported-game-files.md) |
| A warning that the Vietnam expansion or BFBC2's first campaign level is missing | BF1943 needs both in `<bfbc2>` | install the Vietnam expansion in BFBC2 and keep BFBC2's campaign files |
| BF1943 stops with a message about "WW2-built bundles" | a known limit of first-time BF1943 installs | see [known issues](../reference/known-issues.md) |

## See also
- [Games and eras](../reference/games-and-eras.md)
- [Repair or uninstall](repair-or-uninstall.md)
