---
title: Start a level directly
type: how-to
audience: developer
status: current
owner: host
last-reviewed: 2026-12-11
---

# Start a level directly

Use the `[dev]` start trigger to reach gameplay without clicking through the menus. The host queues the start through
the engine's own start queue (0x951E00), the same path the menus use. See
[../explanation/engine/offline-network.md](../explanation/engine/offline-network.md).

## Before you start

- A working bfo install with `OPFOREngine.exe`.
- The level must be reachable: installed, registered and in the era. See
  [../reference/level-reachability.md](../reference/level-reachability.md).

## Steps

1. Pick the era. The trigger starts the level in the era the host was launched in: `mode=` in `config/launch.ini`.
   The launcher writes that file; it holds the player's name and clan tag, so never commit it.
2. In `config/opfor.ini`, section `[dev]`, set the level as the engine names it, with the `Levels/` prefix:

   ```ini
   [dev]
   level = "Levels/WAKE_ISLAND_S"
   autostart = false
   autostart_delay_ms = 8000
   ```

   Examples: BFBC2 `Levels/MP_001`; BF1943 Wake Island `Levels/WAKE_ISLAND_S`; BFBC1 `Levels/MP_Beachhead_Day1`.
3. Set the optional keys you need:

   | Key | Meaning |
   |---|---|
   | `start_type` | The start request's type: 1 (default) is `hostMultiplayerLocal`, an offline match in one process; 3 is a campaign level. |
   | `start_command`, `start_args` | Run this main-menu command through the game's own dispatcher instead of queueing a start. |
   | `deploy_kit`, `deploy_delay_ms` | Once the deploy screen has been up `deploy_delay_ms`, the host selects kit N and deploys (up to three tries). -1 is off. |
   | `enter_battle_kit`, `enter_battle_delay_ms` | BFBC1 multiplayer only: the host selects kit N, spawn point 0 and spawns. -1 is off. |
   | `idle_kick_off` | `true` keeps the idle kick timeout at 0 for unattended runs. Leave it `false` for normal play. |

4. Start the game and wait for the main menu.
5. Press **F9** with the game window focused. Or set `autostart = true`: the level starts `autostart_delay_ms`
   (default 8000) after the menu's first frame, with no input.
6. Check `opfor_host.log`. It names the trigger (`F9` or `autostart timer`) and the queued start.

## If it does nothing

- `level` is empty: the trigger does nothing.
- F9 works only while the game window has focus. Use `autostart` for unattended runs.

## See also

- `crates/opfor-host/src/start_queue.rs`: the trigger and the start-queue detour.
- [run-a-live-bot-test.md](run-a-live-bot-test.md).
