---
title: Install folder
type: reference
audience: player
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Install folder

This page lists what is in your Battlefield OPFOR folder, `<install>`, and who writes each part. Use it to find a
file, or to see what is safe to back up or delete.

## Files and folders
| Path | Comes from | What it holds |
|---|---|---|
| `Setup.exe` | the release | installs, converts, repairs and uninstalls |
| `OPFOR.exe` | the release | the hub: pick a game and a map, set your profile and display |
| `OPFOREngine.exe`, `opfor_bots.dll` | the release | the engine host that runs the game, and the bots; Setup copies them into `engine` |
| `utility\opfor-cli.exe` | the release | the command-line installer; see [command line](command-line.md) |
| `utility\xenolith.exe` | the release | the converter `opfor-cli` uses for the console games' files |
| `config\` | the release, then you | the settings files; see [config files](config-files.md) |
| `assets\` | the release | the project's own files used by the install |
| `LICENSE`, `CREDITS.md`, `THIRD_PARTY_LICENSES\` | the release | licences and credits |
| `engine\` | Setup | the BFBC2 runtime copied from your BFBC2 install, and the engine host |
| `modules\` | Setup | one folder per game with its converted files, plus the hub's pictures |
| `cache\` | Setup and the hub | merged lists of game files, rebuilt when needed |
| `ledger\` | Setup | the record of every file the install wrote, used by repair and uninstall |
| `work\` | Setup | intermediate files from converting the console games |
| `user\` | the hub and the game | your profile, career progress and logs |

## user
| Path | What it holds |
|---|---|
| `user\profile.ini` | your player name and clan tag |
| `user\stats.txt`, `user\stats_campaign.txt` | BFBC2 and Vietnam career and campaign progress |
| `user\bfbc1\`, `user\bf1943\` | the same for BFBC1 and BF1943 |
| `user\onslaught_times.ini` | Onslaught best times |
| `user\logs\opfor_host.log` | the engine host's log of the last sessions |
| `user\logs\opfor_crash.log` | crash lines, written only after a crash |

The games' own settings and key bindings are not here: they are under your Documents folder. See
[move saves and settings](../how-to/move-saves-and-settings.md).

## What is safe to delete
- `user\logs\`: the logs only.
- Nothing else by hand. To remove a game, use the uninstall in Setup; see
  [repair or uninstall](../how-to/repair-or-uninstall.md). Deleting files under `engine`, `modules` or `cache` by hand
  breaks the install until you run a repair.

## See also
- [How Battlefield OPFOR works](../explanation/how-bfo-works.md)
