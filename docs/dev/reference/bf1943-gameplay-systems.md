---
title: BF1943 gameplay systems
type: reference
audience: developer
status: current
owner: eras
last-reviewed: 2026-12-11
applies-to: BFBC2Game.exe 795745; BF1943 Xbox 360 (image base 0x82000000)
---
# BF1943 gameplay systems

This page lists BF1943's gameplay systems that BFBC2 lacks, as BF1943 Vanilla needs them: the air raid, repair
stations, the landing gear, the voice-over (VO) events and the loading screens. For each it gives BF1943's data and
behaviour, the BFBC2 code the host uses instead, and what is still open. The air raid must match BF1943 exactly.

BFBC2 addresses are for `BFBC2Game.exe` build 795745 (image base 0x400000). BF1943 addresses are for its decoded Xbox
360 executable (image base 0x82000000). Every fact here is **static only** unless it says otherwise. The private
analysis notes behind it are in `battlefield-decomp-work` (never quoted here).

## Systems at a glance

| System | BF1943 data | Host code | Gate | State |
|---|---|---|---|---|
| Air raid | `TeamVehicleProjectileEntityData`, `AirRaidEffectsData`, `ScorePartComponentData`, HUD types BombRaid / Bunker | `crates/opfor-host/src/eras/airraid.rs` | BF1943 levels only | runtime in the host; no level carries the raid yet (`BF43-HOST-01`) |
| Repair stations | `RepairStationEntityData` | `crates/opfor-host/src/eras/bf1943.rs` (damage-area filter) | BF1943 levels only | runtime in the host; heal rate unproven |
| Landing gear | `LandingGearEntryComponentData`, gear parts on input 16 | `crates/opfor-host/src/eras/bf1943.rs` (input-frame latch, key G) | Corsair and Zero pilot seats | runtime in the host; no pad binding (`BF43-HOST-02`) |
| Tank horn | `CarHornComponentData` | `bf1943.rs` (key H on entry input 35), class registered in `airraid.rs` | Sherman and Chi-Ha | runtime in the host; no pad binding (`BF43-HOST-02`) |
| Landing craft release | the carrier's cradle spawner | `bf1943.rs` (spawner slot 45, throttle) | the LCVP driver seat | runtime in the host |
| VO events | one `VO_Triggers` asset, 74 events in 22 types | `crates/opfor-host/src/voprobe.rs` (multikill carrier, probe) | always; probe `[debug] vo_probe` | 14 types carried; 8 need carriers |
| Loading screens | `load_image_<level>` stills, no loading movie | `crates/opfor-cli/src/era_tags.rs` (`clear_loading_movie`) | BF1943 level descriptions | the mode text **verified live** on all four levels |

The host's patch sites for these systems are listed in spec rule `MOD-WW2-1` (`<suite>/spec/engine/module.md`). The
BF1943 classes BFBC2 lacks are in `B43-DBX-1` (`<suite>/spec/formats/bf1943.md`).

## Air raid

On Wake, the team that holds the airfield owns a bunker. A player who sits in it for 5 s launches a formation of three
bombers. The player flies the formation and drops bombs, then returns to the bunker.

### Partitions

**The bunker, `objects/vehicles/beach/bombingraid/airraidbunker_wake` (partition DB7D8997):**

| Instance | Type | Fields that matter (BF1943's values) |
|---|---|---|
| AB626CA7 | VehicleAsset | Object -> BA9F1F20 |
| BA9F1F20 | VehicleEntityData `AirRaidBunker_Wake` | NameSid `bombraid2` (no text: no vehicle name on the HUD); Material `Stationary_Metal`; mesh `bombingraid_prototype/airraiddummy_mesh`, depth only (`ZOnlyMesh` true); PhysicsData `airraiddummy_havok` (IsStatic); HudData.VehicleType **Bunker (7)**; four health zones of MaxHealth 10, HealthZonesShareDamage; GiveScore true; SpottedTime 30 |
| ECB7DB4F | VehicleComponentData `bunker` | entry 05896BF6, camera FF3465C3, weapon 65C73635; health states at 0 (banger `cruiseplatform_wreck`) and 100000 |
| 05896BF6 | PlayerEntryComponentData `EntryPoint Gunner` | at (0, 0.5, -2.5); **EntryRadius 3**; input maps `soldierinvehicle`; IsShielded; AIData -> 4CE1D4B1 |
| E0838216, 2E81B9E1, 5C50C437, 304D7D03 | VehicleExitPointComponentData | (0, 0, -1.74), (0, 2.38, 9.69), (5.72, 1.70, 2.50), (-5.66, 1.70, 2.50) |
| FF3465C3 | CameraComponentData `External Camera` | at (0, 10, 15), 15 deg down, FOV 45; **InputSuppression: EIAFire 0, EIAChangeVehicle 0** (no manual fire, no seat change) |
| 71C65DA4 | StaticCameraData | no yaw or pitch; no hints; no crosshair |
| 65C73635 | WeaponComponentData `RaidLauncher` | at (0, 5, 0); firing `airraidbunker_wake_firing`; no mesh |
| 4CE1D4B1 | ObjectData (entry AI) | **Forbidden true** (BF1943's bots never enter) |

**The firing, `airraidbunker_wake_firing` (partition 12693D21):**

| Instance | Type | Fields |
|---|---|---|
| 2F4BA0CB | WeaponFiringData | PrimaryFire -> 74A0B674; DeployTime 0 |
| 74A0B674 | FiringFunctionData | FireSoundEffect `air_raid_warningsound` (silent; the sirens are the level's); Shot: InitialPosition **(0, 175, -2000)**, InitialDirection (0, 0, 1), InitialSpeed **(0, 0, 250)**, **MaxProjectilesInWorld 1**; single fire, **ReloadTime 120**, magazine 1, infinite magazines; **AutoFireOnActivetWeapon true, AutoFireDelay 5** |
| E587019B | ExplosionEntityData | disabled |
| 5955EF96 | **TeamVehicleProjectileEntityData** | **Vehicles [mitchell_bomber, sally_bomber_plane]**; **EnterDelay 0.5**; **ExitAfterFireDelay 8**; **OnProjectileDestroyedUnspawnVehicle true**; InitialSpeed 250; **TimeToLive 70**; DetonateOnTimeout true |

**The bombers.** `mitchell_bomber` (US, B-25) and `sally_bomber_plane` (JP, Ki-21) are each one VehicleEntityData
(HudData.VehicleType **BombRaid (6)**, GiveScore false, Material `Bomber_Airframe`). Its component tree draws a V of
three planes. B-25 offsets: lead about (-0.7, 0.8, +14.5), left (+19.1, -0.3, -14.5), right (-19.1, -0.8, -13.6). The
Ki-21 has the same layout with its own offsets.
- Each plane mesh is a **ScorePartComponentData** (Score 10, ScoreString `PE_STRINGFORHOTVEHICLEDESTROY` "DESTROY
  VEHICLE", three health states).
- Each plane has a `500lb#bomb` weapon (firing `bombingraid_plane_firing`, Effects -> an **AirRaidEffectsData**).
- One RemoteEntryComponentData (input `defaultbombingraidinput`), a chase camera, a bomb-sight camera and a bombing
  camera at (0, 87.7, -17.75) looking straight down.

**The level (`levels/wake_island_s`).** Spawner 33558834 `MP_XX_airfield_VS05_bombraid2` sits under the Airfield
capture point: Team neutral, one bunker per team, **SpawnDelay 60**, **Immortal true**, MaxVehicles 1,
**SendWeaponEvents true**, OnlySendEventForHumanPlayers true.

| Source event | Target | Effect |
|---|---|---|
| spawner.OnSpawn | radar dish AnimationEntityData.Start, radar spin sound.Start | the dish on the bunker spins |
| spawner.OnSpawn | DelayTrigger (3 s) -> message | **AIRRAID_READY** "THE AIR RAID IS READY FOR DEPLOYMENT", to all |
| spawner.OnPlayerEnter | light effect `effect_poslight_big`.Start; SafetyStop (70 s, once) | after 70 s the sirens, the spin sound and the dish stop |
| spawner.OnFire | five sirens through DelayTriggers | North Village 3 s, South Base 6 s, North Base 9.3 s, Beach 10.2 s, Airfield 14 s |
| spawner.OnFire | team filters -> messages | **AIRRAID_LAUNCHED_YOURTEAM** to the launching team; **AIRRAID_LAUNCHED_ALLIED** / **AIRRAID_LAUNCHED_AXIS** to the other |
| spawner.OnUnSpawnVehicle | the light, the dish, the sirens and the spin sound stop | |

### BF1943's classes

| Class | Size | Base | Members (offset) |
|---|---|---|---|
| ProjectileEntityData | 176 | GamePhysicsEntityData | TimeToLive 156, InitialSpeed 160, DetonateOnTimeout 168 |
| VehicleProjectileEntityData | 192 | ProjectileEntityData | EnterDelay 176, Vehicle 180, OnProjectileDestroyedUnspawnVehicle 184 |
| **TeamVehicleProjectileEntityData** | 208 | ProjectileEntityData (a sibling of VehicleProjectile) | ExitAfterFireDelay 176, EnterDelay 180, Vehicles 184 (array), OnProjectileDestroyedUnspawnVehicle 204 |
| AirRaidEffectsData | 12 | WeaponEffectsData | none |
| ScorePartComponentData | 192 | PartComponentData | ScoreString 176, Score 188 (Float32) |
| VehicleHudType (enum) | | | Car 0, Tank 1, Boat 2, Helicopter 3, Stationary 4, Strategic 5, **BombRaid 6, Bunker 7**, Dummy 8 |

### BF1943's behaviour

| Step | BF1943 |
|---|---|
| Fire | only automatic: the weapon's auto-fire timer is loaded with AutoFireDelay (5 s) when the seat is taken; leaving earlier cancels it (activation code 0x821EA058) |
| Spawn | the spawn override (0x82361908) spawns `Vehicles[team - 1]` for the shooter's team: team 1 (US) the B-25, team 2 (JP) the Ki-21; a player with no team gets none |
| Shot frame | the RaidLauncher's world transform times InitialPosition (weapon fire 0x8228E0A8): 2 km behind and 180 m above the bunker's base, flying 250 m/s along the launcher's +Z |
| Enter | 0.5 s after the spawn the shooter is put in the formation (update override 0x82350238) |
| Exit | each bomb release restarts an 8 s timer; 8 s after the last release the shooter returns to the bunker and the bombers are removed (exit 0x82347808) |
| Timeout | with no release, TimeToLive (70 s) removes the bombers; a dead or departed shooter removes them at once |
| One raid | MaxProjectilesInWorld 1 per weapon; the spawner's MaxVehicles 1 and SpawnDelay 60 set the real cycle |
| Score | shooting one plane of the formation scores **10 points, "DESTROY VEHICLE"** (part damage handler 0x822EC090) |
| HUD | the minimap icon selector 0x82416C50 has frames BombRaid 0x6E-0x71 and Bunker 0x72-0x75; bombers are drawn on everyone's minimap even when not spotted (0x82467DC0) and bypass the proximity warning test (0x82432E80) |

### BFBC2's counterparts

| What | Address | Notes |
|---|---|---|
| Class registration | 0x500880 (ClassInfo constructor) | the type map 0x4872C0 must not have run yet when a class is added |
| VehicleProjectile entity | creator vtable 0x1427720; create 0x7137B0 (0x90 bytes); entity vtable 0x1428B60 | vehicle handle +0x80, age +0x84; BF1943's layout less 0x10 |
| Its spawn | 0x723E80 (slot 58) | the hook point for the per-team `Vehicles` |
| Its update | 0x711460 (slot 43) | no ExitAfterFireDelay, no fire listener, no unspawn on destroy |
| Enter vehicle / exit vehicle | 0x5725E0 / 0x56D480 | the exit posts game event 0x10 "LeaveVehicle", as BF1943's does |
| Player team / player vehicle | +0xA8 / +0xC6C | |
| Weapon-fired message | channel 0x1A, id 0x12 | the path the spawner's OnFire uses |
| VehicleHudType | | Strategic 5, **UAV 6, StationaryUAV 7**, Airplane 8: BF1943's BombRaid / Bunker values renamed |
| Minimap icon selector | 0x90A920 (called from 0x938B30) | type 7 gives StationaryUAV's single icon by default |
| Client input frame | 0x81AC70; restriction call at 0x81ADA8; state setter 0x612A00 | EiaFire is 8 |

DICE's UAV station (`objects/vehicles/air/uav/uav_station`) is the bunker's descendant: the same ReloadTime 120 and a
VehicleProjectile that seats the shooter. It is the template for both bunker partitions.

### What the host does

| Part | Host behaviour |
|---|---|
| Classes | registers `TeamVehicleProjectileEntityData`, `AirRaidEffectsData`, `ScorePartComponentData`, `CarHornComponentData` and `HudVehicleTrackerData` before the type map is built (hook 0x4872C0); marker string `OPFOR-AIRRAID-CLASSES-3` |
| Spawn | the shooter's team's bombers through BFBC2's own spawn |
| Update | BF1943's rules: enter after `EnterDelay`, exit `ExitAfterFireDelay` after the last release (release listener on channel 0x1A, id 0x12), the `TimeToLive` timeout, immediate end when the shooter is gone, one raid per weapon |
| Auto-fire | in the input frame: while the local player is in a HUD type 7 vehicle, EiaFire is held at 0, then pressed for 0.25 s once, 5 s after taking the seat; leaving earlier disarms it |
| Minimap | hooks 0x90A920: the bunker (7) takes the Airplane icon groups 0x7C-0x7F, the bombers (6) the UAV groups 0x76-0x79, drawn unspotted |

Log lines in the host log (exact text in `airraid.rs`): `air raid: release listener subscribed (channel 0x1A, weapon
fired 0x12)`, `air raid: minimap icon selector hooked (0x0090A920)`, `air raid: bunker seat taken -> auto-fire armed
(5.0s)`, `air raid: auto-fire -> bunker trigger pressed (0.25s)`, `air raid: bunker left before auto-fire ->
disarmed`.

### Hidden plumbing and deviations

| Case | BF1943 | Ported partition | Why the player sees no difference |
|---|---|---|---|
| Bunker HUD type | Bunker | StationaryUAV | the same value (7); the host picks the icon |
| Bomber HUD type | BombRaid | UAV | the same value (6) |
| FireOnDeploy | no field | false | true would fire at once; the host fires after 5 s |
| AutoFireOnActivetWeapon, AutoFireDelay, MaxProjectilesInWorld | in BF1943's classes | constants in the host | BFBC2's classes lack them; the host applies them |
| Minimap icon groups | BombRaid / Bunker frames | UAV / Airplane groups carrying BF1943's pictures and tints | BFBC2 reads `IconColor`, so BF1943's `Color` is copied there |

- **Deviation, approved by the user:** the bunker entry's `Forbidden` is false, so bots may use the bunker.
- **Bombs against soldiers:** the bombs take BF1943's relations against the WW2 soldiers' materials (`MAT-WW2-5`,
  `<suite>/spec/engine/materials.md`).

### Open

- **The data half** that puts the bunker, the bombers and the event graph into the levels exists nowhere yet, so no
  level carries the raid (`BF43-HOST-01`). The bombers, the bomber cockpit and the bunker's dummy mesh also need their
  own Xbox shader entries translated.
- Guadalcanal's and Iwo Jima's bunkers.
- The radar dish's start and stop (BFBC2 has no AnimationEntityData).
- The bomb sight and the bomber HUD mode (BF1943's art).
- ScorePart's 10-point award: BFBC2's part-damage hook and award call (0x86BE20) are not wired.
- Where BFBC2 applies a camera's InputSuppression is not found. If it applies after the input frame, the host's
  press is suppressed; the fallback is to leave EiaFire out of the ported camera's suppression.
- The auto-fire serves the local human only. A bot in the bunker needs a server-side press (`BOT-04`, `BF43-BOT-01`).

## Repair stations

A repair station heals the vehicles inside its area. It may serve one team and a list of vehicles.

### BF1943's stations

| Level | Team | RepairValue | AllowedVehicles | Geometry height |
|---|---|---|---|---|
| Wake | Neutral (airfield; follows its capture point) | 14 | zero_fighter, corsair | 20 |
| Wake | Team1 / Team2 | 14 | zero_fighter, corsair | 14.75 |
| Guadalcanal | Team1 / Team2 | 14 | zero_fighter, corsair | 20 / 19.75 |
| Guadalcanal | Team1 / Neutral / Team2 | 8 / 8 / 5 | any | 3 / 1.75 / 2 |
| Iwo Jima | Neutral | 8 | any | 5 |
| Iwo Jima | Neutral / Team1 / Team2 | 14 | planes | 15 / 14.75 |
| Coral Sea | Team1 x2 / Team2 x2 | 14 | planes | 14.75 |
| Coral Sea | Neutral x4 | 10 | any | none (carrier stations) |

- Geometry: one ring of four `Entity.AreaGeometryEntityData` points; Height is the prism height above them.
- Team switching on Wake's airfield: the capture point's `OnLost` sends the station `TeamNeutral`; `OnCaptured` goes
  through two `TeamFilterEntityData` to send `Team1` or `Team2`.
- **RepairValue's unit is not known.** As HP per second a plane (four 500 HP zones) repairs in about 36 s; as percent
  per second in about 7 s. Settle it with a BF1943 timing before tuning.
- There is no rearm. The planes' bombs have unlimited magazines and reload in 10 s anywhere; the machine guns run on
  heat.

### BFBC2's mechanism

| What | Address | Behaviour |
|---|---|---|
| Vehicle apply damage | 0x6BE4D0 (ServerVehicleEntity vtable +0xD0) | negative damage repairs the parts, then raises every health zone by its size, clamped to MaxHealth (0x6A77C0) |
| Damage-area event handler | 0x729C90 | event `DamageArea` starts the timer; a negative DamageTime never stops |
| Damage-area update | 0x729BE0 | applies DamagePerSecond times the time step |
| Damage-area apply | 0x728260 | queries vehicles in the AABB, tests each with the area test 0x6E0F50 (call at 0x7283CB), then calls apply damage |

`DamageAreaTriggerEntityData` has no sign test, so a negative DamagePerSecond makes a continuous repair zone. Its Area
can be the same `AreaGeometryEntityData` ring BF1943's stations use. Fields: DamagePerSecond +0x94, DamageTime +0x90,
DamageVehicles +0x9C, DamageSoldiers +0x9D, Area +0x98.

### What the host does

- **Event handler hook (0x729C90):** for a damage area with a negative DamagePerSecond, the host records each event's
  name hash per station. `DamageArea` resets the station; `Team1`, `Team2` and `TeamNeutral` set its team; any other
  event is an allowed-vehicle entry, hashed as `Allow:<NameSid>`.
- **Area test redirect (0x7283CB):** after the stock area test passes, the host repairs a vehicle only if the
  station's team is neutral or equals the vehicle's team (vehicle +0x40), and the vehicle's NameSid is allowed (an
  empty list allows all).
- Damage areas with a positive DamagePerSecond (DICE's kill zones) pass through unchanged.
- The hash constants are tested offline (`bf1943.rs` tests). The heal rate in game is **static only**.

## Landing gear

### BF1943's data

- The Zero's and the Corsair's pilot entry is a `LandingGearEntryComponentData`: LandingGearInput EIAInteract;
  PitchLimit 20, RollLimit 20, HeightLimit 60, SpeedLimit 35, each enabled.
- The gear's parts are `ChildComponentData` with a `ChildRotationBodyData` on RotationInput 16 (BF1943's enum): 14
  parts on the Corsair, 6 in the Zero's ported partition. Each folds while the input is held and springs back when it
  is released (ResetForceInputThreshold 0.1).
- The likely reading of the limits: the gear may be raised only while |pitch| <= 20 deg, |roll| <= 20 deg, height
  above ground >= 60 m and speed >= 35 m/s; it may be lowered at any time. This is a reading of the data, not of
  BF1943's code.

### BFBC2's mechanism

| What | Address | Behaviour |
|---|---|---|
| Part input read | 0x798440 | reads RotationInput (+0x38) and asks the seated player's input handler for that action's level |
| Part torque | 0x798340 | turns the level into a torque, or applies the reset force below the threshold |
| Client input frame | 0x81AC70 | fills the state at ClientPlayer+0xC74; the restriction call is at 0x81ADA8 |
| State setter | 0x612A00 | sets an entry input action on or off |
| Empty seat | 0x156F840 | a static empty input: an empty plane's gear comes down by itself |

Entry input actions 0-10 are analog floats; 11-48 are bits that read as 1.0 or 0.0. A bit set on the client reaches
the server in the player's input frame, as every other digital action does.

### What the host does

- The ported gear parts use **EiaDynamicGadget2 (36)**, which the air input mapping never produces.
- In the input frame, while the local player flies a Corsair or a Zero, key **G** toggles a latch. Raising needs the
  four limits; lowering is always allowed. The host holds action 36 at the latch's value.
- Pitch and roll come from the plane's transform (0x610A20); speed from the position change per frame; height above
  ground from a sphere cast (0xB145C0) run in the server's AI update (0x59E190).
- Log line: `bf1943: landing gear UP|DOWN (<plane>, speed=..., height=...)`.
- Open: a pad binding and a rebindable key (`BF43-HOST-02`); AI pilots never raise the gear; the gear-up collision
  shape is unchanged.

## Tank horn and landing craft

- **Tank horn:** in a Sherman or a Chi-Ha, key **H** holds entry input 35 (EiaDynamicGadget1), which BF1943's
  `CarHornComponentData` plays. The class is registered with the air raid's classes.
- **Landing craft:** the carrier's LCVP cradle releases when its driver applies throttle. The host watches the
  throttle in the input frame and raises `OnOccupantInputTriggered` on the spawner through its update slot (vtable
  0x14296D0 slot 45, only if it holds 0x72BCA0).

## Voice-over events

### BF1943's trigger set

BF1943's single `Sound/VO_Triggers/VO_Triggers` asset holds 74 events in 22 event types. There is no soldier battle
chatter; all multiplayer VO is these call-outs. Japanese lines exist twice: English speech (`EN/MP/Beach_MP_Jap`, 47
stems) and Japanese speech (`Common/MP/Beach_MP_Jap`, 40 stems, the same hashed names). Which bank wins is decided by
the engine's lookup order, which is unverified.

| Handling | Event types |
|---|---|
| Kept (10) | ETAvengeKill, ETIncomingGrenade, ETReachTicketPercentage, ETSoldierKilled, ETSpottedObject, ETThrowGrenade, ETTicketsLow, ETTicketsMirror, ETVehicleKilled, ETWonCapturePoint |
| Mapped (4) | ETEnterVehicle -> ETPlayerEnterEntry; ETOrderAttackEnemy / ETOrderAttackNeutral -> ETPlaceAttackFocusPoint; ETOrderDefend -> ETPlaceDefendFocusPoint |
| No BFBC2 event (8) | ETHeadshotKill, ETRoadkill, ETPlacedExplosive, ETVehicleRepaired, ETAwayGrief, ETHomeGrief, ETSoldierSpawned, ETSoldierEnableParachute |

Lines with no trigger in BF1943's asset (generic and per-map win / lose, multikill) are played by BF1943's game-mode
code.

### BFBC2's VO raise

- The enum table is at 0x01C33688: 125 entries of 24 bytes, value = index. ETNone is 124.
- The raise is 0x637770: a member of the VO system taking the event type, the inflictor and victim players, a position
  (never null) and a mode flag. The matcher is 0x636010. The server system's pointer is at 0x01566B6C, the client's at
  0x01571408.

| Type | Value | Raised by | Site |
|---|---|---|---|
| ETThrowGrenade | 9 | server | 0x5756A0 |
| ETIncomingGrenade | 0x0B | server | 0x5756A0 |
| ETSoldierFire | 0x0E | server | 0x5756A0 |
| ETSoldierKilled | 0x11 | client and server | 0x800CF0; 0x5ACA80 |
| ETAvengeKill | 0x14 | server | kill scoring 0x86C070 |
| ETVehicleKilled | 0x16 | server | 0x5756A0, 0x5ACA80 |
| ETSpottedObject | 0x32 | client | 0x800CF0 |
| ETPlaceAttackFocusPoint / ETPlaceDefendFocusPoint | 0x3A / 0x3B | client | 0x76E430 |
| ETWonCapturePoint / ETLostCapturePoint | 0x3E / 0x3F | client | capture point update 0x8C7190 |
| ETRoundWon / ETRoundLost | 0x40 / 0x41 | server | 0x67E3F0 |
| ETTicketsLow / ETReachTicketPercentage | 0x42 / 0x43 | client, from data only | ticket counter 0x8E9AF0 reads `TicketPercentages[].VOEvent` |
| ETTicketsMirror | 0x44 | client | 0x8E9AF0 |
| ETPlayerEnterEntry | 0x54 | client | 0x800CF0 |

Whether a server-side raise is heard on the in-process host is not known; the probe answers it.

### What the host does

- **Multikill carrier:** the host hooks the raise (0x637770). When the local player gets `[vo] multikill_count` kills
  (default 3) within `[vo] multikill_window_ms` (default 5000 ms), it raises ETGold (40), a value no stock site
  raises, which the ported multikill lines are mapped to. Log line: `vo: multikill call-out raised (...)`.
- **Probe:** `[debug] vo_probe = true` also hooks the matcher (0x636010) and logs each raised type's name, side and
  matched row count.
- Spare carrier values with no raise site found: ETGold 40, ETLookAtPlayer 41, ETSharedExpectedInformation 33,
  ETForgotKnownObject 37. Avoid ETLaserDesignator (1) and ETTracerDartAttached (3): both are raised.
- Carriers for headshot, roadkill, repaired and spawned are not written. ETAwayGrief / ETHomeGrief can map to
  ETLostCapturePoint, which the client raises.
- BFBC2's campaign prologue ships Japanese soldier chatter (`VO_SP_JP_Generic`, 15 event types, conditions on the
  Beach_JP person the Japanese kits carry). Its lines and waves already ship with multiplayer.

The VO data rules are `SND-VO-1` to `SND-VO-5` (`<suite>/spec/engine/audio.md`) and `SGR-VO-1`
(`<suite>/spec/engine/sound_graph.md`).

## Loading screens

### How BFBC2 draws a multiplayer loading screen

1. **The background picture.** The loader movie `Menu/loading_mp` reads the level description's `Description.Name`
   (a localization key such as `MP_005_NAME`), cuts it at `_NAME`, and loads
   `Awards/images/loadingScreens/<prefix>` from the on-demand awards bundles. A name with no `_NAME` loads no picture.
   BFBC2's pictures are DXT1, 1280 x 720, one mip level.
2. **A Bink fly-through**, only when `Description.LoadingMovie` names one (the base game's maps). Vietnam, BFBC1 and
   BF1943 descriptions have none.
3. **The panel** `Menu/loadingscreen_mp`: the map name, the game mode, the objective text and the team names
   (`MP_LOADING_TEAM_..._CQ_n`).

### BF1943's pictures

| Asset | Format |
|---|---|
| `levels/wake_island_s/ui/load_image_wake` | XenonTexture format 9 (32-bit ARGB), 1024 x 512, one mip |
| `levels/guadal_canal/ui/load_image_guadal` | the same |
| `levels/iwo_jima_s/ui/load_image_iwo` | the same |
| `levels/coral_sea/ui/load_image_coral` | the same |

BF1943's pictures are 2:1; BFBC2's are 16:9.

### What the port does

- The BF1943 level descriptions are cloned from BFBC2's `MP_012CQ` by `xenolith register-level`. The donor names a
  Bink movie that no BF1943 session mounts; opening it crashed every BF1943 level load. `opfor-cli era-tags` clears
  the donor's `LoadingMovie` (`clear_loading_movie` in `crates/opfor-cli/src/era_tags.rs`), so the still is shown.
- **Verified live:** on BF1943 Vanilla, Coral Sea's loading screen names Air Superiority and the other three levels
  Conquest, with no "Missing GM tag" text.
- Open: the loading screen's team names and icons (`BF43-UI-01`); the BFBC1 counterpart is `BC1-FIX-07`.

## See also

- [BF1943 as shipped](bf1943-as-shipped.md): the levels, modes and rules of the shipped game.
- [The BF1943 era](../../eras/bf1943-pacific-war.md).
- [Host patches](../../engine/host-patching/README.md): the host's patch sites.
- Spec rules `MOD-WW2-1` (`<suite>/spec/engine/module.md`), `B43-DBX-1` and `B43-LVL-1`
  (`<suite>/spec/formats/bf1943.md`), `MAT-WW2-5` (`<suite>/spec/engine/materials.md`).
