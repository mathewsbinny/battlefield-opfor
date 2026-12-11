# Starting a level directly with the `[dev]` trigger

**Status:** **written** (KB1, 2026-11-28), from the code; **static only**: not run for this article (in-game tests
are paused apart from approved verification runs). For battlefield-opfor's host (`OPFOREngine.exe`), main after
bfo-fix3 (18058ba, merged 2026-11-27).

The host can queue a level start itself, through the engine's own start queue (`processStartRequests`, 0x951E00),
so a test reaches gameplay without clicking through the menus. It is the same path the menus use
([../engine/network-offline.md](../explanation/engine/offline-network.md)).

## Steps
1. Pick the era. The trigger starts the level in the era the host was launched in: `mode=` in `config/launch.ini`
   (written by the launcher; `launch.ini` holds the player's name and clan tag, so it is never committed).
2. In `config/opfor.ini`, section `[dev]`, set the level as the engine names it, with the `Levels/` prefix:

   ```ini
   [dev]
   level = "Levels/WAKE_ISLAND_S"
   autostart = false
   autostart_delay_ms = 8000
   ```

   Examples: BF1943's Wake Island `Levels/WAKE_ISLAND_S`; BFBC1's `Levels/MP_Beachhead_Day1`; an Onslaught level
   `Levels/MP_005GR`.
3. Optional keys:
   - `start_type`: the start request's type. 1 (the default) is `hostMultiplayerLocal`, an offline match in one
     process; 3 is a campaign level start.
   - `start_command` and `start_args`: run that main-menu command through the game's own dispatcher instead of
     queueing a start.
4. Start the game and wait for the main menu. Then either press **F9** with the game window focused, or set
   `autostart = true` to start `autostart_delay_ms` (default 8000) after the menu's first frame with no input.
5. The host log names the trigger ("F9" or "autostart timer") and the queued start. Every queued start that names a
   level also gets the per-level start (the Onslaught stopwatch reset and a log line).

## Notes
- With `level` empty the trigger does nothing.
- The per-level licence decision project-opfor-bfbc2 makes at this point is left out: licensing is deferred to the
  end of the project.
- Fix round 4 (**issued**) documents these keys in the shipped `config/opfor.ini` (44b12a5); on main the `[dev]`
  section lists only the older keys (`force_ai`, `sector_offsets`, `unit_counters_*`), but the host reads all of them.

## Sources
- `crates/opfor-host/src/start_queue.rs` (the trigger and the start-queue detour), `config/opfor.ini`.
- battlefield-opfor commit 18058ba (bfo-fix3, 2026-11-27); fix round 4's branch, commit 44b12a5 (2026-11-28).
- project-opfor-bfbc2's original: `opfor.cpp` (`NoteQueuedStarts` and the dev trigger), named in 18058ba.
