---
title: Repair or uninstall
type: how-to
audience: player
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Repair or uninstall

Use a repair when a game in Battlefield OPFOR stops starting or its files were changed or deleted. Use an uninstall to
take one game, or the whole install, out again. Neither touches your BFBC2 install.

## Before you start
- Close the hub (`OPFOR.exe`) and the game.
- Have the same source files you installed from: a repair converts them again. See
  [supported game files](../reference/supported-game-files.md).
- Back up `<install>\user` if you want to keep your profile and career, where `<install>` is your Battlefield OPFOR
  folder.

## Repair with Setup
1. Run `<install>\Setup.exe`.
2. Check that the folders and the source files are the ones you installed from, and that the games you have are
   ticked.
3. Click **Repair**.

A repair runs every install step again, also the ones whose results are already in place.

## Uninstall with Setup
1. Run `<install>\Setup.exe`.
2. In the list next to **Uninstall**, choose what to remove: **All Eras**, or one game (**Vietnam**, **BFBC1**,
   **BF1943**, **Onslaught**).
3. With **All Eras**, choose whether to tick **Keep settings & saves** (ticked by default).
4. Click **Uninstall**.

Uninstalling one game removes the files the install wrote for it, as recorded in the install's ledger
(`<install>\ledger`). Removing BF1943 also removes anything built on top of it.

Uninstalling **All Eras** puts the install folder back exactly as it was before Setup first ran there. With
**Keep settings & saves** ticked, your settings in `<install>\config` and your saves in `<install>\user` stay. Your
BFBC2 folder is never changed.

## From the command line
Open PowerShell in `<install>`, then:

```powershell
.\utility\opfor-cli.exe install --bfbc2 "<bfbc2>" --repair
.\utility\opfor-cli.exe install --uninstall --era bfbc1
```

`<bfbc2>` is your BFBC2 PC folder. Add the same `--bfbc1-iso`, `--bf1943-xbla` or `--onslaught-dir` options you
installed with, so the repair can find those games' sources. `--era` takes `vietnam`, `bfbc1`, `bf1943`, `onslaught`,
`core` or `all` (the default). With `--era all`, add `--keep-settings` to keep your settings and saves. Add
`--dry-run` to see what would happen without changing anything.

Taking one game out (`--era bf1943`, for example) leaves the folder as an install without that game would have it,
including the files it changed in the shared `cache\` bundles. An install step that stopped part way still recorded
what it wrote, so those files go too. The port's working copy of its source (`work\<game>\`) stays until
`--era all`.

For Battlefield 1943, `--bf1943-xbla` takes the Xbox Live Arcade package file or the folder it was extracted into
(the one holding `dist\xenon\`). Either is only read.

## Check that it worked
Run `.\utility\opfor-cli.exe install --status`. It lists what the install still holds.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| Setup says a game is enabled but its source path is empty or missing | a ticked game needs its source file or folder | pick the source again, or untick the game |
| Setup's buttons are greyed out | a step is still running, or the OPFOR folder is empty | wait for the step to finish; fill in **OPFOR Folder** |

## See also
- [Command line](../reference/command-line.md)
- [Install folder](../reference/install-folder.md)
