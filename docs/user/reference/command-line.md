---
title: Command line
type: reference
audience: player
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Command line

This page lists the `opfor-cli` commands a player needs: install, add a game, repair, uninstall and check an install.
Setup runs the same commands, so anything here can also be done from the Setup window.

Run the commands in PowerShell from your Battlefield OPFOR folder, `<install>`:

```powershell
cd "<install>"
.\utility\opfor-cli.exe install --status
```

`opfor-cli` works on the folder you run it from. To work on another install, add `--opfor <folder>`. An option the
command does not take is an error, so a typo stops the command instead of being ignored.

## install
Prepares BFBC2 and converts the games you choose. Steps whose inputs have not changed since their last run are
skipped.

```powershell
.\utility\opfor-cli.exe install --bfbc2 "<bfbc2>" [options]
```

| Option | Value | Default | What it does |
|---|---|---|---|
| `--bfbc2` | folder | `C:\Games\Battlefield Bad Company 2` | your BFBC2 PC install; always give it |
| `--opfor` | folder | the current folder | the Battlefield OPFOR install to work on |
| `--bfbc1-iso` | file | none | your BFBC1 Xbox 360 disc image |
| `--bfbc1-mode` | `all`, `mp`, `sp`, `oasis` | `all` | what of BFBC1 to convert: everything, the multiplayer maps, the campaign, or a single map for a quick test |
| `--bf1943-xbla` | file or folder | none | your BF1943 Xbox Live Arcade package, or a folder it was already extracted to (only read) |
| `--ww2-weapon-shaders` | `donor`, `translated` | `donor` | how BF1943's hand-held weapons are drawn; see [config files](config-files.md) |
| `--onslaught-dir` | folder | none | your Xbox 360 Onslaught levels |
| `--bfbc2-xbox` | file or folder | none | your BFBC2 Xbox 360 disc image, Games on Demand copy (header file or `.data` folder), STFS package or extracted folder, read only for BFBC2's controller aim; without it BFBC2's pads use the PC aim |
| `--no-vietnam`, `--no-bfbc1`, `--no-bf1943`, `--no-onslaught` | | | leave that game out |
| `--only` | `vietnam`, `bfbc1`, `bf1943`, `onslaught`, comma-separated | all | run only those games' steps, plus the shared steps they need |
| `--repair` | | | run every step again, also the ones already done |
| `--dry-run` | | | list the steps and what each would do; change nothing |
| `--json` | | | print the result as JSON |

## install --status
Lists the games the install holds and the steps it remembers.

```powershell
.\utility\opfor-cli.exe install --status [--json]
```

## install --uninstall
Removes the files the install wrote, as recorded in its ledger.

```powershell
.\utility\opfor-cli.exe install --uninstall [--era <name>] [--dry-run]
```

`--era` takes `vietnam`, `bfbc1`, `bf1943`, `onslaught`, `core` or `all` (the default). `core` is the BFBC2 base that
the other games need.

## preflight
Checks your sources, free disk space and memory before an install, and changes nothing.

```powershell
.\utility\opfor-cli.exe preflight --bfbc2 "<bfbc2>" [--bfbc1-iso <file>] [--bf1943-xbla <file or folder>] [--min-disk-gb <n>] [--json]
```

Each check prints `PASS`, `WARN` or `FAIL`.

## version
Prints the version line Setup checks before it runs `opfor-cli`.

```powershell
.\utility\opfor-cli.exe version
```

## See also
- [Add a game](../how-to/add-a-game.md)
- [Repair or uninstall](../how-to/repair-or-uninstall.md)
