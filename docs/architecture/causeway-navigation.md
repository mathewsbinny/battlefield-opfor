# causeway: the MP bots' navigation in the host

How `OPFOREngine.exe` runs its Nemesis bots on causeway (round CW13): where a level's navigation file comes from,
how the host loads it, the engine events it feeds back, vehicles and seats, steering, and the switch back to the old
navigation.

**Status:** written (CW13, 2026-12-04); offline only. The live run on three levels is planned in
[../plans/causeway-live-run.md](../plans/causeway-live-run.md) and not yet done.

## The pieces
| Piece | Where | What |
|---|---|---|
| `causeway-format`, `-runtime`, `-steer`, `-nemesis`, `-build` (no default features) | causeway, a git dependency of `crates/opfor-bots` (opfor_bots.dll, HOST-11) pinned by rev | the `.cwnav` reader, planners, steering, the Nemesis `NavWorld` bridge, the tile rebuilder |
| `crates/opfor-bots/src/causeway_nav.rs` | battlefield-opfor | `[dev]` switches, the file's place, loading, the frame mirror (`SharedNav`), vehicle classes and seats, the steering-to-axes map |
| `crates/opfor-bots/src/causeway_events.rs` | battlefield-opfor | the channel-0x23 listener, message decoding, the vehicle and seat tracker |
| `crates/opfor-bots/src/opfor_nemesis.rs` | battlefield-opfor | the adapter: installs the bridge as the manager's `NavWorld`, feeds vehicles and navigation events each tick |
| `opfor-cli causeway-bake` | `crates/opfor-cli/src/suite_cli.rs` | runs the suite's bake into the place the host reads |
| `opfor-cli causeway-bakes`, install step `causeway-navmeshes` | `crates/opfor-cli/src/suite_cli.rs`, `install.rs` | every MP level of the installed eras, at install (round NAV-BAKE) |

Nemesis is a git dependency at the same rev for the bot DLL and for causeway (one `nemesis-nav` in `Cargo.lock`).

## Where a level's `.cwnav` lives and how it is made
battlefield-opfor ships the recipe, never the file: a `.cwnav` is built from the user's own game data.

1. The level is prepared from the user's install (`bfbc2 prepare_level`, round BFO-DATA1).
2. The suite builds the level's scene and bakes it: `bc2tools causeway bake <level> --out <file.cwnav> --root <root>` (suite contract 2; `--opfor` still works)
   (the suite's `bc2-causeway` adapter). `opfor-cli causeway-bake <level> [--era bfbc2] [--opfor <dir>]` runs that
   command with the output set to the place below.
3. The output is `modules/<era>/ai/levels/<level>/<level>.cwnav`, with `<level>.cwscene` written beside it. Both are
   ignored by git (`modules/` holds built content). The scene stays: it carries the vehicle spawners' seats, which
   the `.cwnav` does not.

**Setup** (round NAV-BAKE, NAV-CONSOLE-01): the install step `causeway-navmeshes` (after `mp-navmeshes` and
`bf1943-navmeshes`) runs `opfor-cli causeway-bakes --era <the installed eras>`: every MP level of BFBC2 (the `mp_*`
levels and the Package-only `bc1_*` maps), Vietnam, BFBC1 (the 8 Gold Rush maps) and BF1943 (Wake, Guadalcanal,
Iwo Jima, Coral Sea), one at a time: `prepare_level`, `causeway bake`, then the prepared copy deleted again (as
`mp-navmeshes` does). A level already baked is skipped (`--repair` bakes again); a level that fails is reported and
its bots keep the `.hpd`. Without the suite binary, or `bc2-causeway.exe` beside it, the step is skipped, as
`mp-navmeshes` is. For a console level the suite's prepare also unpacks the era's own common bundles (BF1943's
`ww2_common` and `mp_common` overlay, BFBC1's `mp_common` overlay, Vietnam's `nam_common`) in the order the level
loads them, so its collision and destruction parts resolve as in the game (`era_commons.json` in the prepared level).

**Stale bakes** (round CONC-ALL): every bake since `.cwnav` 1.6 carries the concealment layer `CONC` (empty, with
its reason in the META key `conc_none`, when the level has no ground cover). A `.cwnav` without `CONC` is a stale
bake: the step's cache key names the current format (`cwnav-1.6+CONC`), the step runs again whenever any installed
`.cwnav` is stale, and `causeway-bakes` bakes the stale ones again even without `--repair`; each new bake is checked
for `CONC` before it counts. The host refuses a stale file (`NavHandle::load`) and the bots keep the `.hpd` until
Setup's install or repair bakes the level again.

The host looks for `modules/<module>/ai/levels/<slug>/<slug>.cwnav` in each module folder in name order and takes
the first one found (the slug is the level path's last part in lower case), or takes `[dev] cwnav = <file>` (relative
to the install root). A bake of MP_005 takes about
41 s with every core and gives a 53.5 MB file.

## Switches (`config/opfor.ini`, `[dev]`)
| Key | Default | What |
|---|---|---|
| `nav_backend` | `causeway` | `legacy` (also `hpd`, `navkit`) keeps the old HPD / traversal-v3 / flat-grid navigation; kept until round CW15 removes it |
| `cwnav` | none | a `.cwnav` file instead of the module search |
| `causeway_rebuild_tiles` | 2 | tiles rebuilt per tick after a destruction event (1-64) |
| `causeway_events` | on | the channel-0x23 destruction listener |
| `causeway_vehicle_scan` | on | the server vehicle iterator scan (INF-5) |
| `causeway_state_from_component` | off | read the part's state index from the part component (INF-3) instead of health 0 = destroyed |
| `causeway_event_log` | off | log every 0x23 message, report and navigation event, and occupied vehicles' poses twice a second |

When `nav_backend` is `causeway` and no file is found or it does not load, the host logs
`opfor_nemesis: causeway not used (<why>); legacy navigation` and runs the old path, so a level without a bake still
gets bots.

## Frames
causeway's BFBC2 bake turns Frostbite's Y-up frame Z-up as `(x, z, y)`, a mirror. The host's Nemesis frame is
`(x, -z, y)`. `SharedNav`, the `NavWorld` the manager holds, mirrors every point, vector and heading on the way in
and out (`y -> -y`, `yaw -> -yaw`), so the rest of the host keeps its frame. A vehicle's causeway heading is
`atan2(m[2], m[0])` of its Frostbite matrix.

## Ownership
The manager owns its `NavWorld` boxed, and the host also needs the bridge (to register vehicles, read counters), so
the bridge lives in an `Arc<Mutex<CausewayNav>>` shared by `SharedNav` and `NavHandle`. The `.cwnav` bytes stay
loaded for the process, one buffer per file. Nemesis's `Box<dyn NavWorld>` and causeway's `Box<dyn TileBuilder>`
carry no `Send` bound, so the host's global adapter slot asserts `Send` itself (all calls are on the server thread);
a `+ Send` bound upstream would remove that.

## Engine events
- **Destruction**: a listener registered on the server message manager's channel 0x23, the way DICE's own AI
  registers (manager at `*(ServerGameContext::instance() 0x547BF0 + 0x18)`, vtable +8 registers). Message types:
  0x10 a static model's part changed state, 0x11 a part-state list applied, 0x13 a model-group member's part changed,
  0x14 an object destroyed. Each becomes a causeway part-state event (the game numbers health states lowest health
  first, causeway healthiest first: causeway state = n - 1 - game index; destroyed = n - 1).
- **Budgeted rebuild**: the bridge queues the touched tiles and rebuilds `causeway_rebuild_tiles` of them per tick
  in `observe`, swapping each in when done; `pending` counts the rest.
- **Vehicles and seats**: each tick the host lists server vehicles (iterator scan) and players' seated vehicles
  (`ServerPlayer` +0xC5C vehicle, +0xC58 seat). New vehicles become Nemesis entities and are registered with the
  bridge using the nearest spawner of the same class within 40 m (its seats); seat changes become seat events, and
  vehicles no longer seen are removed. Velocity is the pose difference over the tick.
- Reports for objects the level's graph does not know are counted (`unknown_objects`) and dropped, which is the
  guard on INF-1 and INF-2.

Facts from causeway's doc 07 marked inferred (INF-1 to INF-5) are listed in the live-run plan with the check for each.

## Vehicle classes and steering
The `.cwnav` names its agent classes (infantry, light vehicle, heavy vehicle, boat, helicopter, aeroplane); the
host maps a vehicle's name to a class and to causeway's CW-RE2 presets (jeep, quad, tank, APC, RHIB, helicopter,
aeroplane). A bot's steering command goes through `causeway-steer` per domain (ground, water, air) and is written to
the virtual player's analog axes (`EntryInputState`). The axis signs and gains are 1.0 until the live run measures
them.

## Tests (offline)
`cargo test -p opfor-bots --target i686-pc-windows-msvc causeway`: the adapter on causeway's synthetic corpora with a
recorded event stream (wall, coast with vehicles and seats), and, when the MP_005 bake is present (or
`CW13_CWNAV` names a file), a check of the real level in the host path: load, spawn-to-objective routes, a multimodal
plan, a destruction event with a budgeted rebuild. Measured on MP_005 (i686 release): load 0.45 s, 99 of 147
spawn-objective pairs routed (the others start or end off the mesh), median plan 0.9 ms, one destruction rebuilt in
one tick.

## Sources
- causeway: `docs/05` (the Nemesis bridge), `docs/07-bfbc2-runtime-events.md` (CW-RE1), the CW-RE2 vehicle presets
  (`causeway-runtime` `vehicle/classes.rs`, `air/`).
- The suite: `rust/bc2-causeway` (the bake command).
- This repository: the files in the table above; round CW13's results.
