---
title: Run a live bot test
type: how-to
audience: developer
status: current
owner: bots
last-reviewed: 2026-12-11
---

# Run a live bot test

Run bfo's bots on causeway navigation in the game, collect the telemetry, and judge the run. It also checks the
inferred engine facts (INF-1 to INF-5) the host relies on. How the path works is in
[../../architecture/causeway-navigation.md](../../architecture/causeway-navigation.md).

## Before you start

- A live session: the game runs on the desktop and must not be shared with another test.
- The levels you test, baked by causeway.

## Pick the levels

| Level | Why | Vehicles to drive |
|---|---|---|
| MP_005 (Atacama Desert) | the level baked and checked offline in the host path | jeep or quad, tank, APC, helicopter if present |
| MP_004 (Isla Inocentes) | water and air: boats between islands, helicopters over cover | RHIB, helicopter |
| MP_012 (Port Valdez) | heavy armour and dense destruction in the harbour | tank, APC, helicopter |

The host logs each level's classes and spawners when it installs the bridge. Drop any vehicle row the level does not
have.

## Steps

1. Bake each level: `opfor-cli causeway-bake <level> [--era <era>]`. It writes the `.cwnav` into
   `modules/<era>/ai/levels/<level>/`, where the host finds it.
2. In `config/opfor.ini`, section `[dev]`, set:

   ```ini
   [dev]
   nemesis_ai = true
   nemesis_bots = 8
   nav_backend = causeway
   causeway_event_log = on
   ```

   Leave the other `causeway_*` keys at their defaults.
3. Start the level in Conquest, by hand or with the start trigger
   ([start-a-level-directly.md](start-a-level-directly.md)). Run for 10 minutes or more, and include one map change.
4. Run each level again for a short baseline with `nav_backend = legacy`.
5. Keep `opfor_host.log` and the run's `[dev]` section with the results.

## Telemetry in `opfor_host.log`

| Line | When | Gives |
|---|---|---|
| `opfor_nemesis: navigation source: ...` | level start | the `.cwnav` used, its classes, objects, parts, spawner sites |
| `causeway: channel-0x23 listener registered with message manager 0x...` | first frame after load | registration worked |
| `causeway: frame N: plans= events= tiles_rebuilt= pending= version= \| 0x23 messages= part_events= object_events= unknown_objects= ambiguous= \| vehicles scanned=` | every 900 frames | the bridge's and the feed's counters |
| `causeway: 0x23 type=0x.. msg=0x...`, `causeway: report ...`, `causeway: nav event ...` | each message, with the event log | the raw feed for INF-1 to INF-4 |
| `causeway: veh frame= ent= sid= team= pos=(x,y,z) yaw= seats={seat: player}` | every 15 frames per occupied vehicle, with the event log | the vehicle metrics below |

## Measure

Take speeds and rates from consecutive `veh` lines: positions in Frostbite metres, `yaw` in radians, 15 frames apart.
Compare them with causeway's CW-RE2 presets in `causeway-runtime`. Presets marked [E] there are estimates the run
replaces.

| Metric | How | Preset |
|---|---|---|
| top speed per class | the highest speed held over 3 s on a straight | jeep 15, quad 18, tank 10, APC 12, boat 15 m/s |
| acceleration | time from 0 to 80 % of top speed on flat ground | jeep 4, quad 5, tank 2, APC 2.5, boat 2 m/s^2 |
| braking | from top speed to a stop at an objective | jeep 7, quad 8, tank 5, APC 5, boat 2.5 m/s^2 |
| steering | yaw rate against speed in turns; the smallest turning radius | the class's r(v) table; tank pivot 0.6 rad/s |
| air rates | helicopter horizontal speed, climb, descent and yaw rate | 40 m/s, yaw rate 1.0 rad/s |
| boat rates | speed and turning radius on open water | as the boat row |
| helicopter threat cost | share of a helicopter's path inside threat cover bands, with and without known threats | lower with threats |
| destruction | per 0x23 event: tiles queued, ticks until `pending = 0`, any bot path through a destroyed part afterwards | a few ticks at 2 tiles per tick |
| frame cost | the host's per-tick time in the bot step | no frame over 2 ms from navigation |

## Check the inferred facts

The host reads these engine layouts without proof. `crates/opfor-bots/src/causeway_events.rs` and
`crates/opfor-bots/src/opfor_nemesis.rs` cite them by id.

| Id | Inferred | Check in the log | If wrong |
|---|---|---|---|
| INF-1 | an object entity's +8 is the placed object's `Enumeration` | `unknown_objects` stays near 0 while `part_events` grows; reported ids match objects destroyed by hand | set `causeway_events = off`; find the id field |
| INF-2 | a model-group member's id is its `SpawnDatas` `Enumeration` | type 0x13 reports name known objects | as INF-1 |
| INF-3 | the part list is at object entity +0x50, the state index at component +0x40 | with `causeway_state_from_component = on`, states lie between 0 and the part's count and match what is seen | leave it off (health 0 means destroyed only) |
| INF-4 | the listener's vtable slot 0 is a scalar deleting destructor | never called in a run: no crash at level end or map change | add a guard for slot 0 |
| INF-5 | the vehicle iterator lists `ServerVehicleEntity` instances | `vehicles scanned` equals the vehicles on the map; no non-vehicle names in `veh` lines | set `causeway_vehicle_scan = off` (seated vehicles only) |
| - | delivery happens in the frame or is queued | the frame of a `0x23` line against the frame the object is seen destroyed | nothing: the rebuild budget absorbs either |
| - | axis signs and gains for `EntryInputState` | the bot turns towards its path (yaw error falls) and does not reverse when commanded forward | flip the sign or scale per domain in `InputModel` |

## Judge the run

A level passes when:

- the bridge installs (`navigation source` names the `.cwnav`) and the listener registers;
- bots on foot reach every objective of their team's spawn within the legacy baseline's time, give or take 25 %;
- every vehicle class on the level is driven by a bot from its spawner to at least one objective; boats stay on water
  and helicopters do not hit terrain;
- each metric is within 25 % of its preset, or the measured value replaces the preset;
- every destruction event reaches `pending = 0` within 10 ticks, and no bot path crosses a destroyed part afterwards;
- INF-1, INF-2 and INF-5 hold; there is no crash in 10 minutes or across one map change.

A level fails on a crash, a listener that does not register, bots that do not move, or `unknown_objects` above 10 % of
part events. Switch a failed level to `nav_backend = legacy` until it is fixed.

## See also

- [../../architecture/causeway-navigation.md](../../architecture/causeway-navigation.md).
- causeway `docs/07-bfbc2-runtime-events.md`: the runtime events the bridge reads.
- `crates/opfor-bots/src/causeway_nav.rs`: every `[dev]` causeway key.
