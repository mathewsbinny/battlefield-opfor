---
title: Use a controller
type: how-to
audience: player
status: current
owner: input
last-reviewed: 2026-12-11
---
# Use a controller

Use this page to play with a gamepad and to change its stick and button layout. Keyboard and mouse keep working at
the same time; the on-screen button prompts follow the device you used last.

## Before you start
- An Xbox controller, or any pad Windows sees as one (XInput). PlayStation pads are not detected yet: see
  [known issues](../reference/known-issues.md).

`<install>` is your Battlefield OPFOR folder.

## Steps
1. Start `OPFOR.exe`. In the hub, move between game tiles with the D-pad or left stick, open one with **A**, and go
   back with **B**.
2. Start a match. In the game the pad works in the menus and in play. Each game uses its own console layout by
   default.
3. To change the layout, close the game and open `<install>\config\opfor.ini` in a text editor.
4. Add an `[input]` section at the end of the file (or edit it if it is there) with the settings you want:

   ```ini
   [input]
   scheme = faithful
   stick_preset = default
   button_preset = default
   rumble = true
   look_speed = 1.0
   ```

5. Save the file and start the game again. The settings are read when the game starts.

## The settings
| Key | Values | Default | What it does |
|---|---|---|---|
| `scheme` | `faithful`, `standard` | `faithful` | `faithful`: each game uses its own console layout. `standard`: every game uses BFBC2's Xbox layout |
| `stick_preset` | `default`, `southpaw`, `legacy`, `legacysouthpaw` | `default` | `southpaw` swaps the sticks; `legacy` swaps the sticks' left-right axes; `legacysouthpaw` swaps their up-down axes |
| `button_preset` | `default`, `tactical` | `default` | `tactical` swaps **B** and the right stick click |
| `rumble` | `true`, `false` | `true` | controller vibration |
| `look_speed` | a number above 0, up to 4 | `1.0` | multiplies the right stick's turn speed |

The button prompts switch between keyboard, Xbox and PlayStation art by themselves. To fix them to one style, add
this line to `opfor.ini`, written exactly like this, with no spaces around `=`:

```ini
controller_prompts=xbox
```

The values are `auto` (the default), `xbox` and `ps3`.

## Check that it worked
Start a match and move the right stick: with `stick_preset = southpaw` the left stick now turns the view.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| The pad does nothing | Windows does not see it as an Xbox (XInput) pad | check it in Windows' game controller settings; PlayStation pads are not supported yet |
| A setting has no effect | a typo in the key or value; unknown values fall back to the default | check the spelling against the table |
| `controller_prompts` has no effect | spaces around `=` | write `controller_prompts=xbox` with no spaces |

## See also
- [Config files](../reference/config-files.md)
