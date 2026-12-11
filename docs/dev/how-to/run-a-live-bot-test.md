# The causeway live run (CW13, the in-game part)

The plan for running battlefield-opfor's bots on causeway in the game on three levels: what to set up, what to
measure, the telemetry, and what passes. It also checks the facts the host takes from causeway's doc 07 as inferred.
How the path works is in [../architecture/causeway-navigation.md](../../architecture/causeway-navigation.md).

**Status:** planned (CW13, 2026-12-04). Needs the user's approval and the live slot; not started.

## Levels
| Level | Why | Vehicles to drive |
|---|---|---|
| MP_005 (Atacama Desert) | the level baked and checked offline in CW13 (5 agent classes, 2,871 destructible objects) | jeep or quad, tank, APC, helicopter if present |
| MP_004 (Isla Inocentes) | water and air: boats between islands, helicopters over cover | RHIB, helicopter |
| MP_012 (Port Valdez) | heavy armour and dense destruction in the harbour | tank, APC, helicopter |

Before the run, check each level's classes and spawners from its `.cwscene` (the host logs them when it installs the
bridge) and drop any vehicle row the level does not have.

## Setup
1. Bake each level: `opfor-cli causeway-bake <level>` (writes `modules/bfbc2/ai/levels/<level>/`).
2. `config/opfor.ini` `[dev]`: `nav_backend = causeway`, `causeway_event_log = on`, the bot count as for PLAY1;
   the rest of the causeway keys at their defaults. One run per level, Conquest, 10 minutes or more.
3. A second short run per level with `nav_backend = legacy` as the baseline for bot behaviour.
4. Keep `opfor_host.log` and the run's `[dev]` section with the results.

## Telemetry (`opfor_host.log`)
| Line | When | Gives |
|---|---|---|
| `opfor_nemesis: navigation source: ...` | level start | the `.cwnav` used, its classes, objects, parts, spawner sites |
| `causeway: channel-0x23 listener registered with message manager 0x...` | first frame after load | registration worked |
| `causeway: frame N: plans= events= tiles_rebuilt= pending= version= \| 0x23 messages= part_events= object_events= unknown_objects= ambiguous= \| vehicles scanned=` | every 900 frames | the bridge's and the feed's counters |
| `causeway: 0x23 type=0x.. msg=0x...`, `causeway: report ...`, `causeway: nav event ...` | each message (with the event log) | the raw feed for INF-1 to INF-4 |
| `causeway: veh frame= ent= sid= team= pos=(x,y,z) yaw= seats={seat: player}` | every 15 frames per occupied vehicle (with the event log) | the vehicle metrics below, from consecutive lines |

## Metrics
Speeds and rates come from the `veh` lines (positions in Frostbite metres, `yaw` in radians, 15 frames apart). The
values to compare with are causeway's CW-RE2 presets; those marked [E] there are estimates this run replaces.

| Metric | How | Preset (CW-RE2) |
|---|---|---|
| top speed per class | the highest speed held over 3 s on a straight | jeep 15, quad 18, tank 10, APC 12, boat 15 m/s |
| acceleration | 0 to 80 % of top speed, time on flat ground | jeep 4, quad 5, tank 2, APC 2.5, boat 2 m/s^2 |
| braking | from top speed to stop when a bot stops at an objective | jeep 7, quad 8, tank 5, APC 5, boat 2.5 m/s^2 |
| steering | yaw rate against speed in turns; the smallest turning radius seen | the class's r(v) table; tank pivot 0.6 rad/s |
| air rates | helicopter horizontal speed, climb and descent rate, yaw rate | speed 40 m/s, yaw rate 1.0 rad/s |
| boat rates | speed and turning radius on open water | as the boat row |
| helicopter threat cost | the share of a helicopter's path inside threat cover bands with and without known threats | lower with threats |
| destruction | per 0x23 event: tiles queued, ticks until `pending = 0`, any bot path through a destroyed part afterwards | at most a few ticks at 2 tiles per tick |
| frame cost | the host's per-tick time in the bot step | no frame over 2 ms from navigation |

## The inferred facts to check
| Id | Inferred | Check in the log | If wrong |
|---|---|---|---|
| INF-1 | an object entity's +8 is the placed object's `Enumeration` | `unknown_objects` stays near 0 while `part_events` grows; reported ids match objects destroyed by hand | turn `causeway_events` off; find the id field |
| INF-2 | a model-group member's id is its `SpawnDatas` `Enumeration` | type 0x13 reports name known objects | as INF-1 |
| INF-3 | the part list at object entity +0x50, state index at component +0x40 | with `causeway_state_from_component = on`, states between 0 and the part's count, matching what is seen | leave it off (health 0 = destroyed only) |
| INF-4 | the listener's vtable slot 0 is a scalar deleting destructor | never called during a run (no crash at level end or map change) | add a guard for slot 0 |
| INF-5 | the vehicle iterator lists `ServerVehicleEntity` instances | `vehicles scanned` equals the vehicles on the map; no non-vehicle names in `veh` lines | turn `causeway_vehicle_scan` off (seated vehicles only) |
| - | delivery: in the frame or queued | the frame of a `0x23` line against the frame the object is seen destroyed | none: the rebuild budget absorbs either |
| - | axis signs and gains for `EntryInputState` | the bot turns towards its path (yaw error falls) and does not reverse when commanded forward | flip the sign or scale per domain in `InputModel` |

## Pass and fail
Pass, per level:
- the bridge installs (`navigation source` names the `.cwnav`) and the listener registers;
- bots on foot reach every objective of their team's spawn within the time the legacy baseline needs, give or take
  25 %;
- every class that is on the level is driven by a bot from its spawner to at least one objective; boats stay on
  water, helicopters do not hit terrain;
- each measured metric is within 25 % of its preset, or the new value is written into the preset (a CW-RE2 follow-up);
- every destruction event reaches `pending = 0` within 10 ticks, and no bot path crosses a destroyed part afterwards;
- INF-1, INF-2 and INF-5 hold; no crash in 10 minutes and across one map change.

Fail: a crash, the listener not registering, bots not moving, or `unknown_objects` above 10 % of part events. A fail
switches the level to `nav_backend = legacy` until fixed.

## Sources
- [../architecture/causeway-navigation.md](../../architecture/causeway-navigation.md).
- causeway `docs/07-bfbc2-runtime-events.md` (CW-RE1) and the CW-RE2 presets in `causeway-runtime`.
- Round CW13's offline results (MP_005 in the host path).
