---
title: Bot navigation
type: explanation
audience: developer
status: current
owner: nav
last-reviewed: 2026-12-12
---
# Bot navigation

This page explains how the multiplayer bots in `OPFOREngine.exe` find their way with causeway: where a level's
navigation file comes from, how the bot DLL loads it, which engine events it feeds back, and how bots drive vehicles.
Read it before you change `crates/opfor-bots/src/causeway_*.rs` or the bake.

## The problem
The bots bfo adds (the nemesis bots) need navigation data for every level, including levels DICE never gave AI data,
and that data must follow destruction: a wall blown away opens a path. bfo may not ship navigation data built from EA
files, so it must be built on the player's PC from their own game data. DICE's own AI keeps its own path data
([decision 0006](../../decisions/0006-dice-ai-keeps-its-path-data-injected-bots-use-causeway.md)).

## How it works

### The pieces
| Piece | Where | What |
|---|---|---|
| `causeway-format`, `-runtime`, `-steer`, `-nemesis`, `-build` (no default features) | causeway, a git dependency of `crates/opfor-bots` pinned by rev | the `.cwnav` reader, planners, steering, the nemesis `NavWorld` bridge, the tile rebuilder |
| `crates/opfor-bots/src/causeway_nav.rs` | bfo | the `[dev]` switches, finding and loading the file, the frame mirror (`SharedNav`), vehicle classes and seats, the steering-to-axes map |
| `crates/opfor-bots/src/causeway_events.rs` | bfo | the channel-0x23 listener, message decoding, the vehicle and seat tracker |
| `crates/opfor-bots/src/opfor_nemesis.rs` | bfo | the adapter: installs the bridge as the nemesis manager's `NavWorld`, feeds vehicles and navigation events each tick |
| `opfor-cli causeway-bake` | `crates/opfor-cli/src/suite_cli.rs` | runs the suite's bake into the place the host reads |
| `opfor-cli causeway-bakes`, install step `causeway-navmeshes` | `crates/opfor-cli/src/suite_cli.rs`, `install.rs` | bakes every MP level of the installed eras at install |

nemesis is a git dependency at the same rev for the bot DLL and for causeway, so `Cargo.lock` holds one `nemesis-nav`.
All of this runs inside `opfor_bots.dll`.

### Where a level's `.cwnav` comes from
```text
the player's install --prepare--> the level's scene --bc2tools causeway bake--> <level>.cwnav + <level>.cwscene
                                                                                 in modules/<era>/ai/levels/<level>/
```

1. The suite prepares the level from the player's install and bakes it with
   `bc2tools causeway bake <level> --out <file.cwnav> --root <root>`.
2. `opfor-cli causeway-bake <level> [--era <era>] [--opfor <dir>] [--suite-cli <exe>]` runs that command with the
   output set to `modules/<era>/ai/levels/<level>/<level>.cwnav` (`--era` defaults to `bfbc2`).
3. The `.cwscene` is written beside it and kept: it carries the vehicle spawners' seats, which the `.cwnav` does not.

Both files are built content under `modules/`, never committed. [Run a live bot test](../how-to/run-a-live-bot-test.md)
walks through a bake.

**Setup** bakes every level: the install step `causeway-navmeshes` (after `mp-navmeshes` and `bf1943-navmeshes`) runs
`opfor-cli causeway-bakes --era <the installed eras>`: every MP level of BFBC2 (the `mp_*` levels and the
Package-only `bc1_*` maps), Vietnam, BFBC1 (the 8 Gold Rush maps) and BF1943 (Wake, Guadalcanal, Iwo Jima, Coral
Sea), one at a time: `prepare_level`, `causeway bake`, then the prepared copy deleted again (as `mp-navmeshes` does).
A level already baked is skipped (`--repair` bakes again); a level that fails is reported and its bots keep the
`.hpd`. Without the suite binary, or `bc2-causeway.exe` beside it, the step is skipped, as `mp-navmeshes` is. For a
console level the suite's prepare also unpacks the era's own common bundles (BF1943's `ww2_common` and `mp_common`
overlay, BFBC1's `mp_common` overlay, Vietnam's `nam_common`) in the order the level loads them, so its collision
and destruction parts resolve as in the game (`era_commons.json` in the prepared level).

**Stale bakes:** every bake since `.cwnav` 1.6 carries the concealment layer `CONC` (empty, with its reason in the
META key `conc_none`, when the level has no ground cover). A `.cwnav` without `CONC` is a stale bake: the step's cache
key names the current format (`cwnav-1.6+CONC`), the step runs again whenever any installed `.cwnav` is stale, and
`causeway-bakes` bakes the stale ones again even without `--repair`; each new bake is checked for `CONC` before it
counts. The host refuses a stale file (`NavHandle::load`) and the bots keep the `.hpd` until Setup's install or
repair bakes the level again.

The host looks for `modules/<module>/ai/levels/<slug>/<slug>.cwnav` in each module folder in name order and takes the
first one found (the slug is the level path's last part, in lower case). `[dev] cwnav = <file>` (relative to the
install root) overrides the search.

### Switches
In `config/opfor.ini`, section `[dev]`:

| Key | Default | What |
|---|---|---|
| `nav_backend` | `causeway` | `legacy` (also `hpd`, `navkit`) uses the older navigation: the traversal-v3 side file, else the level's `pathdata.hpd` route graph, else a flat grid |
| `cwnav` | none | a `.cwnav` file instead of the module search |
| `causeway_rebuild_tiles` | 2 | tiles rebuilt per tick after a destruction event (1 to 64) |
| `causeway_events` | on | the channel-0x23 destruction listener |
| `causeway_vehicle_scan` | on | the server vehicle iterator scan |
| `causeway_state_from_component` | off | read a part's state index from the part component instead of treating health 0 as destroyed |
| `causeway_event_log` | off | log every 0x23 message, report and navigation event |
| `causeway_pose_log` | 0 | log occupied vehicles' poses every n ticks (0 is off) |

When `nav_backend` is `causeway` and no file is found or it does not load, the host logs
`opfor_nemesis: causeway not used (<why>); legacy navigation` and uses the legacy path, so a level without a bake
still gets bots.

### Frames
causeway's BFBC2 bake turns Frostbite's Y-up frame into Z-up as `(x, z, y)`, a mirror. The bots' nemesis frame is
`(x, -z, y)`. `SharedNav`, the `NavWorld` the manager holds, mirrors every point, vector and heading on the way in and
out (`y -> -y`, `yaw -> -yaw`), so the rest of the bot code keeps its frame. A vehicle's causeway heading is
`atan2(m[2], m[0])` of its Frostbite matrix.

### Ownership
The manager owns its `NavWorld` boxed, and the bot code also needs the bridge (to register vehicles and read
counters). So the bridge lives in an `Arc<Mutex<CausewayNav>>` shared by `SharedNav` and `NavHandle`. The `.cwnav`
bytes stay loaded for the process, one buffer per file. nemesis's `Box<dyn NavWorld>` and causeway's
`Box<dyn TileBuilder>` carry no `Send` bound, so the global adapter slot asserts `Send` itself; every call is on the
server thread.

### Engine events
- **Destruction:** a listener registers on the server message manager's channel 0x23, the way DICE's own AI does
  (the manager at `ServerGameContext::instance()` 0x547BF0, +0x18; its vtable +8 registers). Message types: 0x10 a
  static model's part changed state, 0x11 a part-state list applied, 0x13 a model-group member's part changed, 0x14 an
  object destroyed. Each becomes a causeway part-state event. The game numbers health states lowest health first,
  causeway healthiest first: causeway state = n - 1 - game index; destroyed = n - 1.
- **Budgeted rebuild:** the bridge queues the touched tiles and rebuilds `causeway_rebuild_tiles` of them per tick,
  swapping each in when done.
- **Vehicles and seats:** each tick the bot code lists server vehicles (the iterator scan) and players' seated vehicles
  (`ServerPlayer` +0xC5C vehicle, +0xC58 seat). A new vehicle becomes a nemesis entity and is registered with the
  bridge with the seats of the nearest spawner of the same class within 40 m. Seat changes become seat events;
  vehicles no longer seen are removed. Velocity is the pose difference over the tick.
- Reports for objects the level's graph does not know are counted (`unknown_objects`) and dropped.

Several of these engine facts are inferred, not yet confirmed in a live session (**static only**); the live bot test
checks them.

### Vehicle classes and steering
The `.cwnav` names its agent classes (infantry, light vehicle, heavy vehicle, boat, helicopter, aeroplane). The bot
code maps a vehicle's name to a class and to causeway's vehicle presets (jeep, quad, tank, APC, RHIB, helicopter,
aeroplane). A bot's steering command goes through `causeway-steer` per domain (ground, water, air) and is written to the
virtual player's analog axes (`EntryInputState`). The axis gains and signs are 1.0 until a live run measures them
(`InputModel` in `causeway_nav.rs`).

## Design choices
- **Bake on the player's PC.** The `.cwnav` is derived from EA data, so bfo ships the recipe, not the file
  ([decision 0012](../../decisions/0012-never-ship-ea-content.md)).
- **Fall back, don't fail.** A level without a bake keeps legacy navigation, so bots always spawn.
- **Rebuild on a budget.** A few tiles per tick keep a large explosion from stalling the server frame.

## Limits
- The legacy navigation stays until it is removed; it is the fallback today.
- The vehicle input calibration is not measured yet.

## Tests
`cargo test -p opfor-bots --target i686-pc-windows-msvc causeway` runs the adapter on causeway's synthetic corpora
with a recorded event stream (a wall, a coast with vehicles and seats). The real-level check is a game-data test: it
reads `CW13_CWNAV`, else the baked MP_005 under `BFO_ROOT`, and checks loading, spawn-to-objective routes, a multimodal
plan, and a destruction event with a budgeted rebuild ([run the game-data tests](../how-to/run-the-game-data-tests.md)).

## See also
- [Bots](../reference/bots.md)
- [DICE's AI](engine/dice-ai.md)
- causeway's own documentation, in the causeway repository (`https://github.com/<owner>/causeway`).
