---
title: Move saves and settings
type: how-to
audience: player
status: current
owner: host
last-reviewed: 2026-12-11
---
# Move saves and settings

Use this page to back up your progress, move it to another PC, or keep the games' settings in a folder of your
choice. Battlefield OPFOR keeps its data apart from your BFBC2 install, so both can be played side by side.

## Where your data is
This page uses `<install>` for your Battlefield OPFOR folder and `<documents>` for your Windows Documents folder.

| What | Where |
|---|---|
| Player name and clan tag | `<install>\user\profile.ini` |
| BFBC2 and Vietnam career and campaign progress | `<install>\user\stats.txt`, `<install>\user\stats_campaign.txt` |
| BFBC1 career and campaign progress | `<install>\user\bfbc1\` |
| BF1943 career | `<install>\user\bf1943\` |
| Onslaught best times | `<install>\user\onslaught_times.ini` |
| Game settings, key bindings, screenshots | `<documents>\Battlefield OPFOR\BFBC2\` (BFBC2 and Vietnam), `...\BFBC1\`, `...\BF1943\` |

The first time a game starts, its settings folder gets a copy of your BFBC2 settings and key bindings, if you have
any. After that the two are separate.

## Back up or move your data
1. Close the hub and the game.
2. Copy `<install>\user` and `<documents>\Battlefield OPFOR` to the backup or to the other PC.
3. On the other PC, install Battlefield OPFOR, then put both folders back in the same places before you start the
   game.

## Keep the settings somewhere else
The `userdata` setting in `<install>\config\opfor.ini` chooses where the game settings go.

1. Close the game.
2. Open `<install>\config\opfor.ini` and find the `[paths]` section.
3. Set `userdata`:

   ```ini
   [paths]
   userdata = "%USERPROFILE%\Saved Games\Battlefield OPFOR"
   ```

   | Value | Settings go to |
   |---|---|
   | `""` (empty, the default) | `<documents>\Battlefield OPFOR` |
   | a folder path | that folder; environment variables such as `%USERPROFILE%` are expanded, and a relative path starts at `<install>` |
   | `"shared"` | the base game's own folder, `<documents>\BFBC2`, shared with your BFBC2 install |

4. Move the existing folders to the new place, if you want to keep them.
5. Save the file and start the game.

With `shared`, Battlefield OPFOR and BFBC2 also share the setting that stops two copies of the game running at once,
so you cannot run both together.

## Check that it worked
Change a setting in the game's options, quit, and look at the date of `settings.ini` in the folder you chose.

## See also
- [Config files](../reference/config-files.md)
- [Install folder](../reference/install-folder.md)
