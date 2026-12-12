---
title: Choose a graphics API
type: how-to
audience: player
status: current
owner: host
last-reviewed: 2026-12-11
---
# Choose a graphics API

Use this page to make a game run on Direct3D 11, 10 or 9. The default, `auto`, picks the newest one your PC
supports, and that is the right choice for almost everyone.

## Before you start
- Each game keeps its own settings, so you set the API per game.
- Prefer Dx11 or Dx10. The games converted from the console (BFBC1, BF1943, Onslaught) are drawn most faithfully
  there, and BF1943 has a known crash on Dx9: see [known issues](../reference/known-issues.md).

This page uses `<documents>` for your Windows Documents folder. If you changed `userdata` in `opfor.ini`, use that
folder instead (see [move saves and settings](move-saves-and-settings.md)).

## Steps
1. Start the game once, so its settings file exists, then quit.
2. Open the game's `settings.ini` in a text editor:

   | Game | File |
   |---|---|
   | BFBC2, Vietnam | `<documents>\Battlefield OPFOR\BFBC2\settings.ini` |
   | BFBC1 | `<documents>\Battlefield OPFOR\BFBC1\settings.ini` |
   | BF1943 | `<documents>\Battlefield OPFOR\BF1943\settings.ini` |

3. In the `[Graphics]` section, set `DxVersion`:

   ```ini
   [Graphics]
   DxVersion=auto
   ```

   | Value | Meaning |
   |---|---|
   | `auto` | try Dx11, then Dx10, then Dx9 |
   | `11`, `10`, `9` | use that version |

   Any other value behaves like `auto`.
4. Save the file and start the game.

## Check that it worked
The game starts and reaches its main menu.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| The game does not start after the change | the graphics card may not support that version | set `DxVersion=auto` |
| BF1943 crashes about half a minute into a level | the known Dx9 crash | set `DxVersion=auto` or `11` |

## See also
- [Config files](../reference/config-files.md)
