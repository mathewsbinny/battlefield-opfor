---
title: Config files
type: reference
audience: player
status: current
owner: host
last-reviewed: 2026-12-11
---
# Config files

This page lists the settings files in `<install>\config` (where `<install>` is your Battlefield OPFOR folder) and the
keys a player may change. The values come from the code that reads them; anything not listed here is for developers
and is best left as shipped.

All files are plain text. Lines starting with `;` or `#` are comments, section and key names ignore case, and a value
may be quoted (`key = "value"`). Close the hub and the game before you edit a file; changes apply at the next start.

## Files
| File | Written by | What it holds |
|---|---|---|
| `opfor.ini` | you | the engine host's settings (below) |
| `display.ini` | the hub (**Settings & Modules**, **Apply Display**) and you | the game window's size |
| `launch.ini` | the hub, before every match | the game, map, player name and window size for the next start; do not edit |
| `launch.ini.example` | the release | the template `launch.ini` is created from |
| `maps.ini` | the release | the map catalogue the hub lists; do not edit |

## display.ini
| Key (section `[display]`) | Values | Default | What it does |
|---|---|---|---|
| `width` | pixels | `1920` | window or screen width |
| `height` | pixels | `1080` | window or screen height |
| `fullscreen` | `1` or `0` | `1` | full screen or a window |

These values seed each game's own `settings.ini` the first time that game starts.

## opfor.ini
### [paths]
| Key | Values | Default | What it does |
|---|---|---|---|
| `userdata` | empty, `shared`, or a folder | empty | where the games' settings and key bindings go; see [move saves and settings](../how-to/move-saves-and-settings.md) |

Leave the other `[paths]` keys (`engine`, `modules`, `cache`, `user`, `ledger`) as they are.

### [input]
Not in the shipped file; add it when you need it. The keys (`scheme`, `stick_preset`, `button_preset`, `rumble`,
`look_speed`) and the `controller_prompts` line are described in [use a controller](../how-to/use-a-controller.md).

### [bf1943]
| Key | Values | Default | What it does |
|---|---|---|---|
| `native_menu` | `true`, `false` | `true` | `true`: BF1943 opens its converted Xbox 360 main menu; `false`: a simpler fallback menu |
| `ww2_weapon_shaders` | `donor`, `translated` | `donor` | how BF1943's hand-held weapons are drawn. `donor` keeps aiming down sights working in first person; `translated` uses BF1943's own look, but those weapons cannot aim down sights. Takes effect after the BF1943 conversion runs again |

### [patches]
| Key | Values | Default | What it does |
|---|---|---|---|
| `offline_network_guard` | `true`, `false` | `true` | keeps the game from contacting anything outside your PC; see [how Battlefield OPFOR works](../explanation/how-bfo-works.md) |
| `window_thread` | `engine`, `dedicated` | `engine` | which thread runs the game window; leave it on `engine` |

### [vo]
| Key | Values | Default | What it does |
|---|---|---|---|
| `multikill_count` | a number | `3` | kills that count as a multi-kill for BF1943's voice call-out |
| `multikill_window_ms` | milliseconds | `5000` | the time those kills must fall within |

### Developer sections
`[hub]`, `[vfs]`, `[modes]`, `[dev]` and `[debug]` are for development and testing. Leave them as shipped: some keys
start levels by themselves or change how a match runs.

## See also
- [Install folder](install-folder.md)
- [Choose a graphics API](../how-to/choose-a-graphics-api.md)
