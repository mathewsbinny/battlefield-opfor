# Battlefield 1943's air raid on Wake: specification and reverse engineering (2026-11-12)

> **Moved here on 2026-12-04** from project-opfor-bfbc2's retired branch `ww2/air-raid` (head 99db092, kept in
> the archived OPFOR bundle). Public copy: addresses, layouts and behaviour only; the condensed decompiler
> pseudo-code of sections 2.2 and 2.3 is replaced by descriptions, and the full original is kept privately
> (`private:bf1943-decomp/notes/AIR_RAID_SPEC_2026-11-15.md`). File and tool names below (`bf1943_vehicles.py`,
> `wake_install`, `src\dll\airraid.cpp`, ...) are OPFOR's and historical: the DLL half now lives in
> `crates/opfor-host/src/eras/airraid.rs`; the data half is to be rewritten in Rust (task BF43-HOST-01).
> The 2026-11-12 rulings quoted below predate the project baseline of 2026-12-04, which keeps "exactly as BF1943"
> and bots using the bunkers (Vanilla and BF1943+).

Steps 1 and 2 of the air-raid plan: the spec of every raid partition and the event graph, the reverse
engineering of the unknowns, and the bunker placed and enterable (data side). Steps 3 onward (the DLL, the
bombers' fidelity) build on this file. The user's rulings that bind it (2026-11-12):

- The raid looks and works **exactly** as BF1943's. A BFBC2 type may stand in only as hidden plumbing whose
  player-visible result is identical, and every such case is listed (section 6).
- BF1943's `TeamVehicleProjectileEntityData` behaviour is implemented **in the native DLL**, not as per-team
  plumbing on `VehicleProjectileEntityData` (no per-team bunkers, spawners or projectiles).
- Proof is data diffs, reverse engineering and DLL event logs (no Xenia capture needed).
- PC keyboard / mouse flying of the raid mirrors BFBC2's jet / helicopter bindings.
- Wake first. **Bots may use the bunker** - a deliberate change from BF1943's `Forbidden = true` (section 6.2).

Sources. BF1943 data: the user's own copy (Wake's `levels/wake_island_s/reduced-level-00.fbrb`,
`levels/levels-common-00.fbrb`). BF1943 code: the decoded XEX (image base 0x82000000) and BF1943's reflection
schema. BFBC2 code: `BFBC2Game.exe` build 795745 (image base 0x400000), its `typeinfo` / `fieldinf` sections,
disassembly. Analysis notes are private (`private:bf1943-decomp`, `private:bfbc2-decomp`).

## 1. The partitions

### 1.1 `objects/vehicles/beach/bombingraid/airraidbunker_wake` (partition DB7D8997)

| Instance | Type | Fields that matter (BF1943's values) |
|---|---|---|
| AB626CA7 | VehicleAsset | Name `Objects/Vehicles/Beach/BombingRaid/AirRaidBunker_Wake`, Object -> BA9F1F20 |
| BA9F1F20 | VehicleEntityData `AirRaidBunker_Wake` | Name / NameSid `bombraid2` (no text in either game: the HUD shows no vehicle name); Material `Stationary_Metal`; Mesh `bombingraid_prototype/airraiddummy_mesh` (depth-only: `ZOnlyMesh` true, `SootType` StDisabled - the bunker is the level's building, the vehicle an invisible box in it); PhysicsData -> 55C36372 (`airraiddummy_havok`, IsStatic); HudData.VehicleType **VehicleHudType_Bunker** (7); four health zones MaxHealth 10, HealthZonesShareDamage; MaxPlayersInVehicle -1; GiveScore true; MPMode.VehiclePoints 0; UsePrediction true; SpottedTime 30; EnterExitFadeWaitTime 0.07 / FadeInTime 0.1 |
| ECB7DB4F | VehicleComponentData `bunker` | Components: entry 05896BF6, camera FF3465C3, weapon 65C73635; health states A61185DB (Health 0, SpawnedBanger `cruiseplatform_wreck`) and E4D07B08 (Health 100000, mesh AirRaidDummy); VehicleConfig A1AEDA34 (BodyMass 0, all inputs zero), Gearbox 0011DFB3 |
| 05896BF6 | PlayerEntryComponentData `EntryPoint Gunner` | at (0, 0.5, -2.5); EntryClass ecPrimary; **EntryRadius 3**; InputActionMaps `soldierinvehicle`; IsShielded, LockSoldierAimingToEntry; ShowSoldier* false; all poses allowed; AIData -> 4CE1D4B1 |
| E0838216, 2E81B9E1, 5C50C437, 304D7D03 | VehicleExitPointComponentData x4 | (0, 0, -1.74), (0, 2.38, 9.69), (5.72, 1.70, 2.50), (-5.66, 1.70, 2.50) |
| FF3465C3 | CameraComponentData `External Camera` | at (0, 10, 15) looking back and 15 deg down at the bunker; FOV 45; **InputSuppression: EIAFire 0, EIAChangeVehicle 0** (the player cannot fire or change seat - the raid launches by itself) |
| 71C65DA4 | StaticCameraData | no yaw / pitch (angles 0); Hud: no hints, no crosshair type |
| 65C73635 | WeaponComponentData `RaidLauncher` | at (0, 5, 0); WeaponFiring -> `airraidbunker_wake_firing`; no mesh; AIData -> 4CE43610 |
| 4CE1D4B1 | ObjectData (entry AI) | StrengthType Infantry; **Forbidden true** (bots never enter); ForbiddenForHuman false |
| 4CE43610 | WeaponData (weapon AI) | strengths 0; IsAiAllowed true |

### 1.2 `objects/vehicles/beach/bombingraid/airraidbunker_wake_firing` (partition 12693D21)

| Instance | Type | Fields |
|---|---|---|
| 2F4BA0CB | WeaponFiringData | PrimaryFire -> 74A0B674; DeployTime 0; ShotLimit 0 |
| 74A0B674 | FiringFunctionData | FireSoundEffect `effects/weapons/soundeffects/air_raid_warningsound` (an EffectAsset playing `bsfx_null`: silent - the sirens are the level's); **Shot**: InitialPosition **(0, 175, -2000)**, InitialDirection (0, 0, 1), InitialSpeed **(0, 0, 250)**, InheritWeaponSpeedAmount 1, MuzzleExplosion E587019B (disabled), ProjectileData -> 5955EF96, **MaxProjectilesInWorld 1**; FireLogic: fltSingleFire, RateOfFire 1, **ReloadTime 120**, rlReloadUnaffectedByWeaponSwitch, rtMagazine, WaitForTriggerRelease; Ammo: MagazineCapacity 1, NumberOfMagazines -1 (infinite), DisplayInHud false; **AutoFireOnActivetWeapon true, AutoFireDelay 5** |
| E587019B | ExplosionEntityData | Enabled false; Small_explosion; BlastImpulse 300 (inert) |
| 5955EF96 | **TeamVehicleProjectileEntityData** | **Vehicles [mitchell_bomber (AFE12854), sally_bomber_plane (C9943087)]**; **EnterDelay 0.5**; **ExitAfterFireDelay 8**; **OnProjectileDestroyedUnspawnVehicle true**; InitialSpeed 250; **TimeToLive 70**; **DetonateOnTimeout true**; Explosion null; Material Default; VisualConvergeDistance 30 |

### 1.3 The bombers (ported earlier by `bf1943_vehicles.py` b25 / ki21; reviewed here, changed in later steps)

`mitchell_bomber` (US) and `sally_bomber_plane` (JP) are each ONE VehicleEntityData (Name `bombraid`,
HudData.VehicleType **VehicleHudType_BombRaid** (6), GiveScore false, Material Bomber_Airframe) whose component
tree draws a **three-plane V formation**: a root ChildComponentData at (0, 0, -14) carrying three chains to the
`Front` / `Left` / `Right Bomber Mesh` parts. Composed offsets (B-25; translations only): lead about
(-0.7, 0.8, +14.5), left wing (+19.1, -0.3, -14.5), right wing (-19.1, -0.8, -13.6). Each bomber mesh is a
**ScorePartComponentData** (Score 10, ScoreString `PE_STRINGFORHOTVEHICLEDESTROY` = "DESTROY VEHICLE", three
health states) with its own `Rotating bomb dispenser` ChildComponentData holding a `500lb#bomb`
WeaponComponentData (firing `bombingraid_plane_firing`, Effects -> an **AirRaidEffectsData** instance). One
**RemoteEntryComponentData** (input `defaultbombingraidinput`, EntryRadius 1, IsAllowedToExitInAir true), a chase
camera, a `Bomb sight` camera and a `Bombing camera` at (0, 87.7, -17.75) (straight down, hints `VH_VEHICLE3P`
"CHANGE CAMERAS" / `VH_BOMBRAID_FIRE` "RELEASE BOMBS"), JetEngineConfigData, AeroDynamicPhysicsData, a
RadarSweepComponentData. The Ki-21 is the same layout with its own offsets.

### 1.4 The level: spawner and event graph (`levels/wake_island_s`)

Spawner **33558834 `MP_XX_airfield_VS05_bombraid2`** (VehicleSpawnEntityData) at (358.8, 235.8, 232.7), yaw
from its transform: Team TeamNeutral; Vehicles [{bunker, Team1}, {bunker, Team2}], Vehicle = bunker;
**SpawnDelay 60**, InitializedSpawnDelay 0; **Immortal true**; MaxVehicles 1, MaxVehiclesPerMap 1; AutoSpawn,
SpawnVehicleFromBeginning, SnapToSurface true; TimeUntilAbandoned 10 (IsDestroyed 10); KeepAliveRadius 30;
**SendWeaponEvents true**; OnlySendEventForHumanPlayers true; EnterRestriction eerNoRestriction. It sits under
the Airfield capture point: whoever holds the airfield's spawns owns the bunker (BF1943's Wake has one raid).

| Source . event | Target . event | Target data |
|---|---|---|
| spawner.OnSpawn | Radar Dish Animation (2716DDEC, AnimationEntityData).Start | the radar dish on the bunker spins |
| spawner.OnSpawn | Bombingraid Radar Spin Sound (3C8DAA16).Start | `bsfx_amb_object_radarspin` |
| spawner.OnSpawn | DelayTrigger 3332AEB3 (Delay **3**, RunOnce false).Trigger -> Message 7D4ABDB7.SendMessage | **AIRRAID_READY** "THE AIR RAID IS READY FOR DEPLOYMENT", MrAll, 3 s |
| spawner.OnPlayerEnter | Bombingraid Light Effect (3EDB0EE9, `effect_poslight_big`).Start | the bunker's light |
| spawner.OnPlayerEnter | Bombingraid SafetyStop (6A2D1C45, Delay **70**, RunOnce true).Trigger | -> Sirensounds Stop, Radar Spin Sound.Stop, Radar Dish.Stop |
| spawner.OnFire | Air Raid Sirensounds Start (99D19408, MultipleTrigger) -> five DelayTriggers -> five siren GameSoundEntityData.Start | North Village 3 s, South Base 6 s, North Base 9.3 s, Beach 10.2 s, Airfield 14 s (`beach_sfx_ambi_airraidsiren_001..004`) |
| spawner.OnFire | TeamFilter team1 (17742120, AllowTeam Team1).Impulse -> Messages 6695300A (**AIRRAID_LAUNCHED_YOURTEAM** to Team1) and C070ED89 (**AIRRAID_LAUNCHED_ALLIED** "MARINES LAUNCHED THE AIR RAID" to Team2) | MrTeam, 3 s |
| spawner.OnFire | TeamFilter team2 (E7F30E56).Impulse -> Messages 999E505C (YOURTEAM to Team2), 25AE62F7 (**AIRRAID_LAUNCHED_AXIS** "IMPERIAL NAVY LAUNCHED THE AIR RAID" to Team1) | |
| spawner.OnUnSpawnVehicle | Light Effect.Stop, Radar Dish.Stop, Sirensounds Stop (A49DA627 -> the five sirens' Stop), Radar Spin Sound.Stop | |

Texts: BF1943's English `us_loc` (overlay `build_overlay-00.fbrb`, keys hashed as BFBC2's `bc2loc.khash`):
AIRRAID_READY, AIRRAID_LAUNCHED_YOURTEAM "YOUR TEAM HAS LAUNCHED THE AIR RAID", _AXIS, _ALLIED - ported by
`names.py` (air_raid.STRINGS).

## 2. Reverse engineering: BF1943 (XEX)

### 2.1 Classes and layouts (reflection schema)

| Class | type object / typeinfo | size | base | members (offset) |
|---|---|---|---|---|
| ProjectileEntityData | 82d68b90 | 176 | GamePhysicsEntityData | TimeToLive 156, InitialSpeed 160, DetonateOnTimeout 168 ... |
| VehicleProjectileEntityData | 82d68db4 / 82d685b8 | 192 | ProjectileEntityData | EnterDelay 176, Vehicle 180, OnProjectileDestroyedUnspawnVehicle 184 |
| **TeamVehicleProjectileEntityData** | 82d68dec / 82d685d0 | 208 | **ProjectileEntityData** (a sibling of VehicleProjectile, not a subclass) | ExitAfterFireDelay 176, EnterDelay 180, Vehicles 184 (array of VehicleAsset), OnProjectileDestroyedUnspawnVehicle 204 |
| AirRaidEffectsData | 82d69064 / 82d687e8 | 12 | WeaponEffectsData (82d6902c) | none; data ctor 0x827714e0 (vtable 0x8205f024) |
| ScorePartComponentData | 82d64620 / 82d640d4 | 192 | PartComponentData (82d645e8) | ScoreString 176, Score 188 |
| FiringFunctionData | 82d68f0c | 464 | | Shot 160, AutoFireDelay 352, AutoFireOnActivetWeapon 445 ... |
| ShotConfigData | 82d68e24 | 80 | | InitialPosition 32, MaxProjectilesInWorld 56, ProjectileData 72 ... |
| VehicleHudType (enum) | 82d66d90 / 82d66cec | | | Car 0, Tank 1, Boat 2, Helicopter 3, Stationary 4, Strategic 5, **BombRaid 6, Bunker 7**, Dummy 8, Count 9 |

### 2.2 TeamVehicleProjectile entity (the projectile)

Entity creator vtable **0x82017e50** = [dtor 0x82343bc0, dataType 0x82345250 (-> 82d68dec), alloc 0x8234c938,
size 0x821ecb18 (0xb0), **create 0x82353310**]; create -> ctor **0x82350038** (base projectile ctor 0x8234fde0),
entity vtable **0x82018bf0**, listener interface at +0x90 (vtable 0x82018b60). Entity fields: +0x14 data,
+0x60 owner, **+0x94 spawned vehicle handle**, **+0x98 age**, **+0x9c age at the vehicle's first shot**,
+0xa0 entered, +0xa1 done. VehicleProjectile's creator for comparison: 0x82017e3c, create 0x823532b0, ctor
0x82350690, size 0xa0, vtable 0x82018d18. Overrides of the Team entity (vtable slots): 42 update 0x82350238,
55 spawn 0x82361908, 59 exit 0x82347808, 60 unregister 0x82350118, interface slot 0 0x82340390.

**Spawn - per-team vehicle (0x82361908):**
The spawn override reads the owner player, takes the data's `Vehicles` array (data+0xb8: count +0xc, items
+0x10) and the player's team (player+0x30: 1 = Team1 US, 2 = Team2 JP). When the team is non-zero and within
the array, it spawns `Vehicles[team - 1]` (its Object must be a VehicleEntityData, 82d66df8) through 0x82360e28
at the projectile's transform, stores the handle at +0x94, gives the vehicle the projectile's velocity and
activates it; then it posts message 0x13 kind 0x11 (projectile spawned, with the position).
So **Team1 (US) flies Vehicles[0] = the B-25, Team2 (JP) Vehicles[1] = the Ki-21**, chosen by the *shooter's*
team at the moment of firing. A player with no team (0) or a team past the array gets no bombers.

**Update (0x82350238), per frame dt:**
Each frame the update override: with no owner, unregisters the fire listeners, unspawns the vehicle and
destroys the projectile. With a vehicle: adds dt to the age; once the age passes `EnterDelay` (0.5) and the player
is not yet in, either puts the player in the vehicle at entry 0 (0x82398b98) and adds the fire listener (+0x90)
to every weapon of the vehicle, or, if the player has no soldier, marks entered and done and removes vehicle and
projectile; when `TimeToLive` (70) is non-zero and passed with the vehicle alive, posts message 0x13 kind 0x10
(timed out) and unspawns the vehicle if its flag +0x2e bit 12 is set; when not done, entered, `ExitAfterFireDelay`
(8) >= 0, a shot has been recorded at +0x9c and the age passes that plus the delay, calls exit (slot 59). Without
a vehicle: if not done and `OnProjectileDestroyedUnspawnVehicle` is set, unspawns the player's vehicle, then
destroys the projectile.
**Exit (0x82347808):** `0x82394d48(player, 1)` (takes the player out of the vehicle, back to the soldier at the
bunker), and if `OnProjectileDestroyedUnspawnVehicle` and the player is still in a vehicle, unspawn it; done = 1.

So the timeline (BF1943): t=0 fire (5 s after entering the bunker, 2.4), bombers spawned 2 km behind the
bunker's launcher and 175 m up flying 250 m/s along the launcher's +Z; t=0.5 s the player is put in the
formation; every bomb release restarts the 8 s exit timer (correction, step 3: the listener 0x82340390 copies the
age into +0x9c on each shot, so it is the LAST release) - 8 s after the last release the player is taken out and
the bombers are removed; if the player never releases, the 70 s TimeToLive removes them
(DetonateOnTimeout); a dead / disconnected shooter removes them at once. Projectile and bombers never outlive
70 s, which is why the level's SafetyStop is 70 s.

**Shot spawn frame (inference from the shared weapon code; the generic shot math was not re-derived):** the
Shot's InitialPosition / Direction / Speed are in the firing weapon's frame - the `RaidLauncher` component at
(0, 5, 0) of the bunker, oriented by the spawner's transform (its yaw). The bombers therefore start at
weapon-local (0, 175, -2000) with velocity (0, 0, 250) (InheritWeaponSpeedAmount 1 of a static weapon adds 0):
2 km behind, 180 m above the bunker's base, heading over it, reaching it after 8 s if not steered.
MaxProjectilesInWorld 1: one raid alive per weapon. *Resolved in 5.6 (the code of 0x8228E0A8).*

### 2.3 Manual fire vs auto-fire

On weapon activation `0x821ea058` / `0x821ea0c8` / `0x822e3580`:
On activation, if the primary fire's `AutoFireOnActivetWeapon` (+0x1bd) is set, the firing object's auto-fire
timer (+0x154 or +0xd4) is loaded with `AutoFireDelay` (+0x160); on deactivation the timer is set to 0.
With the bunker's camera suppressing EIAFire (1.1), the raid is **fired only automatically, 5 s after the player
takes the seat**; leaving within 5 s cancels it (deactivation zeroes the timer). ReloadTime 120 and the infinite
one-round magazine mean the bunker could fire again after 120 s - but the spawner's MaxVehicles 1 / the bunker
being unspawned with the raid (OnUnSpawnVehicle) and the 60 s SpawnDelay set the actual cycle. *The countdown's
consumer (where the timer reaching 0 fires) is UNRESOLVED - not among the readers of +0x154 checked
(0x822e4bc8, 0x822e6640, 0x8237c700).*

### 2.4 AirRaidEffectsData (callback 0x827714e0)

0x827714e0 is only the data constructor (12-byte object, vtable 0x8205f024, no fields). The behaviour is in the
weapon objects the factories make when a weapon's `Effects` is AirRaidEffectsData - the bombers' three
`500lb#bomb` weapons:

- Server weapon factory **0x822a3008** (switch on the effects class) -> `0x8224d870` (0x650 bytes, vtable
  0x8200b850, base ServerWeapon 0x822a1b88). Overrides: fire `0x8228e038` (fires the shot, then `0x8228a4b0`);
  trigger press / release `0x82255a78` / `0x82255af8`: when the owner is a human, post message channel 0x1b id
  0x16 with 1 / 0 (bomb bay / release state to the HUD); secondary slot 0 `0x822502c8`: over the list
  `0x821ca760` (every live raid) sets +0xa1 on all but the newest.
- Client weapon factory **0x823937f0** -> client weapon (0x140 bytes) vtable 0x8201b1d4 (+0xd0 vtable
  0x8201b178). Overrides (vs plain 0x8201b074): update `0x8239a568`: state +0xdc == 1 posts message 0x1a id 0x19
  with the weapon position (the bomb-drop marker), then state 2; `0x82376ee0` / `0x82376f30` subscribe / unsubscribe
  messages 0x1a ids 0x17 / 0x16; `0x823763c8` stops the effect at +0xd4 and flags the owner.

So AirRaidEffectsData marks the raid's bombs for the HUD (release state, drop marker) and links the bombers'
weapons to the raid. *The meaning of message ids 0x16 / 0x17 / 0x19 on channels 0x1a / 0x1b is inferred from their
senders; their HUD consumers are UNRESOLVED.*

### 2.5 ScorePart scoring

Creators: client 0x821f2bd8 -> component 0x821e3e78 (0x68 bytes); server **0x823457d0** -> **0x822e4e90**
(0x6c bytes, vtable 0x82010138, base part component 0x822e4798). Data: Score 10 at +188, ScoreString at +176.
Each of the three bomber meshes is a part with its own health states: shooting one plane of the formation down
destroys that part (its bombs with it) and is scored **10 points with the text "DESTROY VEHICLE"**; the vehicle
itself has GiveScore false. *The award call inside the server component (vtable 0x82010138 overrides
0x822d90a0, 0x822e4ee8, 0x822d8b90, ...) is UNRESOLVED; scoring per part is from the data.*

### 2.6 The HUD types

- Minimap / vehicle icon selector **0x82416c50** (`switch VehicleEntityData.HudData.VehicleType`, +0x1d8):
  Car 0x2a-0x2d, Tank 0x32-0x35, Boat 0x26-0x29, Helicopter 0x2e-0x31, **BombRaid 0x6e-0x71**, **Bunker
  0x72-0x75** (four frames each: default, and three state flags from 0x82416a38 - occupied / friendly / enemy).
  The bombers and the bunker have their own icon frames.
- Minimap vehicle list **0x82467dc0**: draws every vehicle but Stationary (4) and Strategic (5) - Bunker and
  BombRaid included; a BombRaid vehicle is drawn **even when the visibility test 0x821fcae8 fails** (bombers are
  always on everyone's minimap).
- Proximity warning **0x82432e80**: vehicles near the local player within a radius trigger 0x82432a30; BombRaid
  bypasses the same test (incoming-bomber warning).
- **0x8241e2a8**: "the local player's vehicle is a BombRaid" - the bomber HUD mode (callers 0x8241e1a8,
  0x82467330, 0x8246f960).
- *What the bunker's own in-vehicle HUD draws (beyond its minimap icon) is UNRESOLVED; its static camera has no
  crosshair and no hints, so it is at most the default vehicle HUD.*

## 3. Reverse engineering: BFBC2 (`BFBC2Game.exe` 795745)

| What | Address | Notes |
|---|---|---|
| Class registration | **0x500880** `ClassInfo::ClassInfo(this = type object, typeinfo, base, dataCtor, fieldinf)` (thiscall) | e.g. VehicleProjectileEntityData: 0x13a15c0 calls it with type object **0x1bfc248**, typeinfo 0x1bfb9a8 (name, u16 category 0x35, u16 size **0xc0**, flags 0x10210 = 2 members), base 0x1bfbfd8, ctor 0xb39f30, fieldinf 0x1c20140 (EnterDelay +0xb0, Vehicle +0xb4). Same record layout as BF1943's (24-byte typeinfo, 24-byte fieldinf) |
| VehicleProjectile entity creator | vtable **0x1427720** = [dtor 0x6feb90, dataType 0x700e40, alloc 0x711740, size 0x6fc5c0 (0x90), **create 0x7137b0**] | ctor 0x7137b0 -> base 0x710f70 (vtable 0x1428a38); entity vtable **0x1428b60**: +0x80 vehicle handle, +0x84 age, +0x88 entered - BF1943's VehicleProjectile layout less 0x10 |
| Creator registry | **0x71c790** `registerCreator(this = 0x157041c, creator)` | the static list at 0x71cae0.. registers each creator (0x1427720 at 0x71cb4f) |
| **ServerVehicleProjectileEntity::spawn** | **0x723e80** (vtable slot 58) | data(+0xc)->Vehicle(+0xb4)->Object(+0x50) checked as VehicleEntityData (type 0x1c00e80), spawned by 0x553150, handle +0x80 - **the hook point for the per-team Vehicles** |
| **ServerVehicleProjectileEntity::update** | **0x711460** (slot 43) | owner 0x54a4c0(this+0x50); age += dt; if !entered and age > data.EnterDelay(+0xb0): enter 0x5725e0(player, vehicle, entry 0x542620(0)); TimeToLive (+0xa0). **No ExitAfterFireDelay, no fire listener, no unspawn-on-destroy branch** |
| VehicleHudType (enum) | typeinfo 0x1c00d74, values 0x1c2a358 | Car 0 ... Strategic 5, **UAV 6, StationaryUAV 7**, Airplane 8, Dummy 9, Count 10 - BF1943's BombRaid / Bunker slots, renamed by DICE |
| VehicleEntityData.HudData.VehicleType | fieldinf 0x1c2a610 (+0x4 of VehicleHudData) | |
| ProjectileEntityData.MaxCount | fieldinf 0x1c1fae0, +0xa4 | BFBC2 moved BF1943's Shot.MaxProjectilesInWorld to the projectile; *its consumer is UNRESOLVED* |
| WeaponFiringData.FireOnDeploy | fieldinf 0x1c21b38, +0x48 (bool); DeployTime +0x38, ReactivateCooldownTime +0x3c | BFBC2's descendant of AutoFireOnActivetWeapon, without a delay (the UAV station: true). *Its consumer is UNRESOLVED* |
| VehicleSpawnEntityData.SendWeaponEvents | fieldinf 0x1c31228, +0x101 | present: the spawner's **OnFire** is native |
| ObjectData.Forbidden | fieldinf 0x1c393d0, +0x23 | |

DICE's UAV station (`objects/vehicles/air/uav/uav_station` + `_firing`) is the bunker's descendant: a
VehicleEntityData (HUD StationaryUAV = 7) whose weapon fires a VehicleProjectileEntityData that puts the shooter
in the UAV (HUD UAV = 6), FireOnDeploy true, ReloadTime 120 - the same numbers. It is the template of both bunker
partitions.

## 4. What the data port does (step 2)

- `src\tools\ww2\air_raid.py` (new): the raid's constants, plumbing, deviations, the native table and the
  event-graph check. `bf1943_vehicles.py` `airraid_wake`: both partitions on the UAV station's templates, the
  dummy's mesh (meshport) and physics (havokport, `bombingraid_prototype/airraiddummy_*`); every BF1943 value the
  ported partition lacks goes to `work\ww2\bf1943_vehicles\airraid_native.json` (the DLL's table).
- `bf1943_fx.py`: `effects/weapons/soundeffects/air_raid_warningsound` ported (BF1943's silent fire sound -
  before, dbxport stood the UAV station's sound in for it).
- `wake_level.py`: the spawner is no longer left out (its bunker exists); `air_raid.check_graph` proves every
  connection of its graph is kept and resolves, but the three to the radar dish's AnimationEntityData (6.3).
- `names.py`: the four AIRRAID texts.
- `material_grid.py`: `Bomb_explosion` and `BombingRaid_Bomb_explosion` stand in with **40mm_grenade_explosion**
  against BFBC2-only materials - DICE's own choice for BF1943's bombs (its prologue `zero_bombs_firing` /
  `corsair_bombs_firing` turned `Bomb_explosion` into `40mm_grenade_explosion`); MortarStrike_explosion was a
  guess no DICE data makes.
- `fidelity_checks.check_air_raid`: ported partition + native table == BF1943's, field for field; references
  resolve; the level's raid graph. Runs in `fidelity_checks.py` (rebuild_all's last step).

### 4.1 Proof (2026-11-12, worktree `opfor-airraid`, outputs in its own work\ww2)

- dbxport: `airraidbunker_wake` 59 added / 16 left out / **0 substituted / 0 nulled**; `_firing` 25 / 20 /
  **0 / 0**; dummy mesh and physics partitions 0 / 0. All four pass `DbxEdit roundtrip` (identical).
- `check_air_raid` on the built outputs: 491 BF1943 values in the partitions, 53 in the native table, 2 plumbing
  (class, HUD type), 1 deviation (Forbidden), 29 references resolved (ours or BFBC2's), the raid graph 32 of 35
  connections kept (3 = the radar dish).
- `wake_install.py --plan` exit 0: the native table's two bombers walked in, model groups ok (4 groups, 29
  members), DbxEdit level check 0 errors (31 warnings, none the raid's), no unresolved reference from the raid's
  partitions; one mesh without a shader entry, the dummy (6.3).
- Tests: OPFOR `src\tools\tests` 179 passed (10 new in `test_ww2_air_raid.py`); suite `run_tests.py quick` 64 of
  64 (the suite is unchanged).

## 5. Step 3: the DLL and the corrections (2026-11-12)

The user's decisions: the DLL implements BF1943's class itself and the partition keeps it verbatim; one raid in the
world enforced by the DLL; the radar dish driven by the DLL from the spawner's events; BF1943's bunker / bomber icon
frames and bomb-sight graphics ported into BFBC2's Flash HUD as its own SWF assets, the DLL selecting them by HUD type.

### 5.1 Data (done)

- **TeamVehicleProjectileEntityData verbatim** (`air_raid.restore_team`): dbxport aligns the instance as BFBC2's
  VehicleProjectile (its base, ProjectileEntityData, takes BFBC2's schema), then BF1943's class name and its four
  members come back from the source: Vehicles [B-25, Ki-21], EnterDelay 0.5, ExitAfterFireDelay 8,
  OnProjectileDestroyedUnspawnVehicle true. The native table now holds only fields BFBC2's own classes lack
  (FiringFunctionData's AutoFireOnActivetWeapon / AutoFireDelay, Shot.MaxProjectilesInWorld, ...): internal plumbing
  the DLL reads, never a class substitute. **A level holding the class loads only with the DLL's registration.**
- **The bombs' material relations are BF1943's own** (`material_grid.BF1943_OWN`): against a material only BFBC2
  has, Bomb_explosion / BombingRaid_Bomb_explosion take BF1943's relation with that material's BF1943 counterpart
  (DICE's re-assignments R1 / R2 / R5 / R9, then the grid's BF1943 -> BFBC2 pairing read backwards); materials with
  no counterpart get no relation (listed in the grid's report).
- **The bombers' stand-ins replaced** (data alone): BF1943's own bomb firing `bombingraid_plane_firing` (with the
  `gen_bomb` model, physics and LOD settings), the `cockpit_bombingraid_us_mesh` cockpit, the engine sound effects
  (`bomberextindfx001-003`, `bomberextdrone001`), the bomb release `bomberlaunchbombsfx001` and the reflections; the
  bomb whistle is DICE's own same-named partition; HudData.VehicleType keeps BF1943's value 6 (BFBC2's name UAV).
  Still dropped by dbxport: the bombers' AirRaidEffectsData (3 per bomber) and ScorePartComponentData (3 per
  bomber) - they need DLL registration like the projectile (pending).
- **The dummy mesh is drawn by BF1943**: BF1943's Wake shader database `levels/wake_island_s/shaders/single.res`
  has an entry `.../AirRaidDummy_Mesh/Objects/Shaders/GenericShader_01` (one of its 544). So it needs a faithful PC
  entry (the full rebuild's shader passes; result in 5.4).

### 5.2 RE for the DLL (BFBC2Game.exe 795745)

| What | Address / fact |
|---|---|
| Type-name map and isKindOf ranges | **0x4872C0** builds the map 0x14F2638 from the class list 0x154C434 and numbers the ranges (+0x1C / +0x1E, 0x4294B0); the lookup 0x464530 uses the map once it is built; isKindOf 0x4E6100 compares ranges - so a class must be registered **before** 0x4872C0 runs |
| ClassInfo ctor | 0x500880 -> 0x500660 (base link +0x28 / +0x2C) -> 0x4FE260 (type id +0xC, vector 0x155CFC0) -> 0x4293F0 (list) |
| Records | typeinfo {name, u16 category, u16 size, 0x15165DC, flags (byte 1 = member count)}; fieldinf {name, flags (0x48 array), type, element, offset, 0} |
| Ref array | 20 bytes: 0x4E4910 init + vtable 0x146423C (count +0xC, items +0x10) |
| Data objects | VP data ctor 0x139CEE0 (vtable 0x145EC5C; its dtor 0x139CFB0 releases +0xB4); PED data vtable 0x145EB3C; alloc 0x4E4EB0 |
| Entity creators | the lazily built registry 0x71C7F0 -> 0x157041C; register 0x71C790; VP creator vtable 0x1427720 |
| VP entity | create 0x7137B0 (size 0x90), vtable 0x1428B60 (62 slots): update slot 43 0x711460 (ret 4, float* dt), spawn slot 58 0x723E80 (ret 0x2C); owner handle +0x50 (0x54A4C0), vehicle handle +0x80 (0x542620), data +0xC; destroy vfunc +0x98 |
| Enter vehicle | 0x5725E0 thiscall(player, vehicle, entry 0) ret 8 |
| Player team | +0xA8 (the kill scoring's team-kill compare, 0x86C13A) |
| Other VehicleProjectile type checks | 0x6D93B0, 0x6EA340 (voice-over walk), 0x7FB470, 0x823380 - false for the Team class, as for BF1943's sibling class; whether one preloads the Vehicle's assets is UNRESOLVED |
| FireOnDeploy / MaxCount readers, vehicle exit, weapon-fire listener, HUD VehicleType switch | UNRESOLVED (tried: 0x56D480, reached from the water-damage throw-out, is a damage path, not an exit) |

### 5.3 What the DLL does (src\dll\airraid.cpp, airraid_rules.h)

- Implemented: the class registration (hook 0x4872C0 from DllMain), its data object, its server entity creator; the
  spawn (the shooter's team's bombers through BFBC2's own spawn on a VP data object carrying Vehicles[team-1]); the
  update as BF1943's 0x82350238 (`airraid_rules::Step`): enter after 0.5 s, the 70 s TimeToLive unspawn, immediate
  unspawn and end when the shooter is gone, the projectile ending with its bombers; one raid per weapon in the world
  (MayFire, MaxProjectilesInWorld 1); an event-log line per transition (`air raid: t=... enter`, ...).
- Decided and tested, BFBC2 hook pending: the release listener (exit 8 s after the last release), the shooter's
  exit, the 5 s auto-fire, the radar dish's spawner events, the HUD frame selection. Logged where reached.
- Not started: the Flash HUD art (BF1943's minimap frames 0x6E-0x75 and the bomb sight as SWF assets, with the
  suite's aptgraft); AirRaidEffectsData / ScorePart registration.
- Verified offline: `src\dll\tests\run_tests.bat` (airraid_rules_test 56 checks), the DLL compiles at /W4 with no
  warning. Never run in the game.

### 5.4 Proof of the data (step 3)

- Full `rebuild_all.py --no-qa` in the worktree, all 35 steps, ending in the `fidelity_checks.py` gate, exit 0. The
  first run stopped at step 9 because the gitignored `research\ww2 models` was missing from the worktree; after
  copying it in, the run resumed from step 9. `check_air_raid`: 495 values in the partitions, 49 in the table, 1
  plumbing (HUD type), 1 deviation, 30 references, raid graph 32 of 35 (the 3 left out are the dish's).
- dbxport: bunker 0 substituted / 0 nulled; firing 0 / 0 (projectile verbatim); B-25 0 substituted, 3 nulled (its
  three AirRaidEffectsData, no class yet); `bombingraid_plane_firing`, `gen_bomb`, cockpit 0 / 0.
- `wake_install.py --plan` exit 0: **304 of 304 meshes covered, 0 without an entry** (the dummy's GenericShader_01
  has its entry after the full shader passes), model groups ok (4 groups, 29 members), DbxEdit level check 0 errors
  (31 warnings, none the raid's).
- Tests: OPFOR tools 180 passed; DLL `run_tests.bat` all ok (airraid_rules_test 56 checks); suite unchanged.

### 5.5 The bombs' 46 pairs without a BF1943 relation (the user's ruling: convert the BF1943 things, later)

The 23 BFBC2-only materials (x 2 bombs) were scanned on everything the Wake level places: every placement's and
spawner's object, three references deep, by the DBX fields and physics MaterialMappings (matscan, 157 roots). The
physics resources' face lists are hashed and were not scanned, and terrain heightfield runs were not scanned either.

| BFBC2-only material | What on Wake carries it | Why DICE's there | BF1943's own | What converting would take / affect |
|---|---|---|---|---|
| SoldierBody_Vietnam, SoldierHead_Vietnam | the 8 WW2 soldier kits (`objects/soldiers/ww2_us`, `ww2_jp`: assault, demolition, recon, support) | soldiers.py builds the WW2 soldiers on DICE's Vietnam soldier data | **yes**: BF1943's soldiers are on `SoldierBody` / `SoldierHead` (with Bomb_explosion and BombingRaid_Bomb_explosion relations in its grid) | the soldiers' part materials -> BF1943's: every weapon's damage, penetration and blood / impact effects against soldiers would follow those materials' relations (BF1943's for BF1943 weapons, DICE's SoldierBody ones for BFBC2 weapons); no visual change. **The most important pair: the raid's bombs have no relation against the soldiers today** |
| TankShell_explosion | the propane tank (`objects/objects/propanetank/propanetank`, ours) | DICE's re-authored twin (PHYSICS_MATERIALS #26) | **yes**: BF1943's propane tank explodes with `Large_explosion` | the tank's explosion material -> Large_explosion: its blast's damage and effects against everything; the bombs' pair becomes irrelevant (an explosion against an explosion) |
| 40mm_Grenade, Hellfire, Helo_rocket, MortarStrike, MortarStrike_explosion, RPG_explosion, Shotgun_pellet, MeleeDestruction, Predestruction | nothing Wake places, as a surface: they are projectile / explosion materials from Isla Inocentes' grid, plus BFBC2 weapons (UL_rgl_HK416 firing, knife, M18 and the rifle grenades' RPG_explosion / Shotgun_pellet firings) | the grid is Isla Inocentes' plus BF1943's; the weapons are BFBC2's or DICE-based | n/a (a bomb never hits a projectile) | none needed: an explosion-against-projectile pair is never looked up |
| Armoured_Jeep, Tire_Tractor, Vehicle_Part_Armored, Vehicle_Part_Metal, Objective, MedKit, Fabric, ChickenWire_Opaque, Gravel, Tarmac, SeaBed | no placed object, spawned vehicle or soldier names them in DBX (only the grid; Armoured_Jeep also in a Kornet mesh-particle physics from the stock emitter system) | Isla Inocentes' grid materials, kept by the merged grid | n/a unless a hashed physics face list or the terrain map uses them (not scanned: to verify) | likely none; verify the native vehicles' (Kurogane, Chi-Ha) and the twin buildings' face lists and Wake's terrain material map before deciding |

Kept as the user ruled: the 46 pairs stay without a relation; nothing is approximated.

### 5.6 Step 3b (2026-11-12): the user's decisions applied

- **Bombs against soldiers** (`material_grid.SOLDIER_COUNTERPARTS`): for the bombs' relations only, the WW2
  soldiers' SoldierBody_Vietnam / SoldierHead_Vietnam take BF1943's SoldierBody / SoldierHead relations of
  Bomb_explosion / BombingRaid_Bomb_explosion. Every other weapon keeps DICE's relations for those materials.
  The propane tank keeps DICE's twin explosion material (TankShell_explosion; BF1943's is Large_explosion): a known
  twin difference, left as it is. The 21 unplaced materials are left as they are.
- **The shooter's exit is BFBC2's real one**: **0x56D480** thiscall(player, int) ret 4. It posts game event 0x10
  (the server event dispatcher 0x870070 logs case 16 as "LeaveVehicle") on channel 0x2C, as BF1943's exit
  0x82394D48 posts event 0x10 on 0x2C. It then checks the vehicle's type as BF1943's does. Other callers: enter
  0x5725E0 (it leaves the current vehicle first) and the water throw-out 0x6A09A0. The raid calls it with 1 (as
  BF1943's raid exit), before unspawning the bombers. The player's vehicle is read at +0xC6C.
- **Release listener**: a listener subscribed to the weapons' message channel 0x1A. The game context is 0x547BF0;
  its manager at +0x18 has subscribe at vfunc +8. Message id 0x12 means a weapon fired; the message's vfunc +0x2C is
  the vehicle. This is the path the VehicleSpawnEntity's SendWeaponEvents uses for its OnFire (subscribe
  0x7077E0, handler 0x70C680). Each release by the raid's bombers restarts the 8 s exit wait.
- **The bombers' classes**: AirRaidEffectsData (3 per bomber; base WeaponEffectsData 0x1BFC464) and
  ScorePartComponentData (3 per bomber; base PartComponentData 0x1BFF308, ScoreString +0xB0, Score +0xBC). Both are
  kept in the partitions (air_raid.RAID_CLASSES), so dbxport no longer drops them and no Effects field is nulled.
  The DLL registers both. ScorePart's components use BFBC2's part creators: server 0x1426A80 (registry 0x71C7F0),
  client 0x1435144 (registry 0x8B6B10, register 0x8B6A60).
- **Installer gate**: `wake_install --apply` refuses a level naming any of the three classes unless
  `game\dinput8.dll` carries `OPFOR-AIRRAID-CLASSES-2 ...` (airraid.cpp's kDllMarker, also logged at start-up).
  `--plan` reports the gate's result.

Still pending, each decided and tested in airraid_rules.h unless noted:
- the 5 s auto-fire call site: BFBC2's counterpart of BF1943's weapon activation 0x821EA058 and its weapon fire;
  the FireOnDeploy readers tried are not it;
- the radar dish's animation start / stop (BFBC2 has no AnimationEntityData; the dish's animated model needs its
  play / stop calls);
- the HUD: **BFBC2's minimap icon selector is 0x90A920**, BF1943's 0x82416C50 counterpart. It is a thiscall
  returning a bool that writes the icon index through its last argument, ret 0x10, and is called from 0x938B30. It
  switches on VehicleEntityData +0x208 (HudData.VehicleType, HudData at +0x204): Dummy (9) gets no icon, Stationary
  (4) 0x34, Strategic (5) 0x35, StationaryUAV (7) 0x7A, and so on. So BF1943's bunker (7) and bombers (6) would draw
  BFBC2's UAV-station / UAV icons today. The DLL hook there will return BF1943's frames
  (airraid_rules::MinimapFrame), once BF1943's frames 0x6E-0x75 exist in BFBC2's minimap movie. That art port, and
  the bomb sight's, are not started;
- ScorePart's scoring: BF1943 scores a raid plane in its part's damage handler **0x822EC090**. After the damage
  (0x822EB198), if the part's health went from above 0 to 0 or below and its root owner is a vehicle, it calls
  0x82303F58(Score, vehicle, damage info, attacker, ScoreString): 10 points, "DESTROY VEHICLE". Score is a
  **Float32**, not an int (BF1943's type 0x82d5f108). The BFBC2 award 0x86BE20 and the BFBC2 part-damage hook are
  still to be found;
- the shot spawn construction - **resolved, no hook needed**. BF1943's weapon fire 0x8228E0A8 builds the shot
  frame as the weapon's world transform (the entity's rows at +0x30) times Shot.InitialPosition (ShotConfigData +0x20).
  It has two alternatives: RelativeTargetAiming (+0x4C) aims at the target entity's transform instead, and
  ForceSpawnToCamera (+0x4E) uses the camera. The raid's shot sets neither, so the bombers start at the
  RaidLauncher's world transform times (0, 175, -2000), facing InitialDirection (+Z), at InitialSpeed. BFBC2's
  ShotConfigData has the same members, and its own weapon fire builds the same frame for the projectile. The DLL's
  spawn hook only chooses the vehicle.

Proof (step 3b, the worktree):
- rebuild_all from step 2 through the fidelity gate, exit 0. names.py ran from the main copy's 29 Oct
  startup backup, because the main copy's `.opfor-wake-orig` equals its installed bundle.
- The material grid writes 20 BF1943 counterpart relations (4 of them the soldiers'); 42 bomb pairs are left without.
- `wake_install --plan`: 304 of 304 meshes covered, model groups ok, DbxEdit level check 0 errors. The gate names
  the 3 staged partitions holding raid classes and reports that the main copy's DLL lacks the registration, so
  `--apply` would refuse.
- Tests: tools 183 passed; DLL tests all ok; suite quick 64 of 64. The DLL builds at /W4 with the marker in it.

### 5.7 The test install (later, separate from main; nothing here is done yet)

The worktree's `game` is a junction to the main game copy and must never receive the test.

1. In a test worktree: `cmd /c rmdir game` (removes the junction only), then `setup_game.bat` to make that
   worktree's own game copy.
2. `build.bat` (the DLL with airraid.cpp, copied into that game copy).
3. `python src\tools\ww2\rebuild_all.py --no-qa`, then `python src\tools\ww2\wake_install.py --apply`. The gate
   refuses unless step 2's DLL is in place.
4. Revert: `python src\tools\ww2\wake_install.py --revert` (the level's bundles out, the shared files back from
   `.opfor-wake-orig`). Then delete the test game copy, or rebuild the DLL from main.

What `game\logs\opfor.log` must show, in order. Each line proves one part:

| Line | Proves |
|---|---|
| `air raid: OPFOR-AIRRAID-CLASSES-2 ...` | the DLL is the raid build |
| `hook air raid: class registration (type map) @ 0x004872C0 installed` | the hook went in before the game's code ran |
| `air raid: TeamVehicleProjectileEntityData registered before the type map (type object ..., id N), server entity creator registered` | the class exists before the map and isKindOf ranges are built (the level loads) |
| `air raid: t=0.00 fired by team T - bombers Vehicles[T-1] spawned` | the raid fired; the team picked its own bombers (team 1: B-25, team 2: Ki-21) |
| `air raid: t=0.5x enter watch-fire` | the shooter put in the bombers after EnterDelay |
| `air raid: release listener subscribed (channel 0x1A, weapon fired 0x12)` | the release path is live |
| `air raid: t=... release` (one per bomb release) | each release seen; the exit wait restarts |
| `air raid: t=<last release + 8> exit-shooter unspawn-shooter-vehicle` | the exit, 8 s after the last release |
| or `air raid: t=70.0x timeout-message stop-watching unspawn-bombers` | no release: the 70 s TimeToLive |
| `air raid: t=... destroy-projectile` | the projectile ends with its bombers |
| `air raid: projectile ... no bombers (one raid already in the world)` | a second raid of the same weapon was refused |

| `hook air raid: minimap icons (0x90A920) @ 0x0090A920 installed` | the minimap hook went in |
| `air raid: minimap icon 0x7C..0x7F for vehicle type 7 (...)` (once) | the bunker drew BF1943's bunker icon (Airplane group carrying it) |
| `air raid: minimap icon 0x76..0x79 for vehicle type 6 (...)` (once) | the bombers drew BF1943's raid icon, unspotted |

Not yet in the log: the auto-fire (pending; until it is hooked, nothing fires the bunker), the dish and the bomb
sight.

### 5.8 Step 4 (2026-11-12): icons and the minimap

- Vehicle icons (WeaponIcon / small / seat map): BF1943's own kill-feed art for the WW2 vehicles (weapon_icons.py,
  de4bfdc). wake_install's gate fails --plan / --apply when a vehicle Wake uses has no WeaponIcon label or a used
  Name sits on a reclaimed frame (a weapon counts when a reached partition names its SoldierWeaponAsset; the
  870MCS, BINOC and LZ-537 are reached for parts only). Last --plan: 12 vehicle Names, 0 missing, 0 clashes.
- Onslaught: console_icons.py (stage 14) draws the Mark V (MRKV; no authentic WeaponIcon art in any PC or console
  movie) in DICE's style from DICE's MarkV_Static_Mesh into ons_mp_002's weaponicon; `--check-all` gates every
  multiplayer level package.mft registers (user ruling: multiplayer only; the campaign's DICE gaps are reported, not
  patched). The LCRS (JETS) is placed by no multiplayer level; its silhouette stays ready, unapplied.
- Minimap: BFBC2's icon table is UI.UIAnimatedTextureData (Menu/minimap/icons_nam_data, nam_common), groups keyed
  by UIHudIcon; the draw (0x92b4b0) looks a group up (0xf88510) and copies its IconColor (+0x10, field table
  0x1c41b60) into the icon colour. BF1943's BombRaid / Bunker groups are one picture each tinted by Color.
  minimap_icons.py puts both pictures into icons_nam0 and onto the UAV groups (0x76-0x79: BFBC2's selector already
  picks them for type 6 with BF1943's arithmetic - enemy +2, squad +3, friend +1) and the Airplane groups (0x7C-0x7F)
  with BF1943's tints as IconColor (plumbing: no WW2 level has a UAV or airplane-type vehicle). airraid.cpp hooks
  0x90A920 on Pacific War levels: type 7 takes 0x7C + variant through the team test 0x8FF9E0 (BFBC2 gave it the one
  StationaryUAV icon); type 6 keeps BFBC2's pick and is drawn unspotted (BF1943's AlwaysVisible: the enemy flag is
  cleared after the icon is chosen and a3 set, so the caller 0x938B30 skips its spotted test 0x890AF0).
- Auto-fire: still open. WeaponFiringData's FireOnDeploy is +0x48, DeployTime +0x38 (field table 0x1c21a60); 19
  functions compare a byte at +0x48 near a float read at +0x38; 0x72D960, 0x8D30F0, 0x7B0050, 0x6229B3 (a
  static-model flag), 0x874490 are not the weapon's deploy-fire. No proof that FireOnDeploy + DeployTime 5 behaves as
  BF1943's AutoFireDelay, so the partition keeps FireOnDeploy false and nothing fires the bunker yet.
  Step 4b: a whole-.text scan for a byte read at +0x48 and a float read at +0x38 through the same data pointer
  (`mov r, [this + k]`) finds only two functions, 0xAF79E0 (a comparison of two WeaponFiringData) and 0xB5E100 (a
  copy); the register-matched scan (+0x38 / +0x3C / +0x40 / +0x48 on one base) finds only constructors and copies
  (0x68D700, 0xAF8650, 0xB0EBC0, 0xFC4E50, 0x1141020) and stack frames. No code reads FireOnDeploy to fire a weapon:
  **the plumbing is rejected** (it cannot be proven to fire at all, let alone after 5 s). The DLL must fire.
  The lead for the DLL's fire: **0x57AFC0** (slot 3 of the weapon-fire callback interface in the vtables 0x1416B10 /
  0x1416E30 / 0x1416F70; 0x57B050 at 0x1416D9C is its twin posting 0x11) - it builds the shot frame (0x579DC0) and
  posts the weapons' message 0x12 on channel 0x1A, the OnFire the level's sirens / messages hang on. The interface
  sits at +0xD0 of ServerWeaponFiringEffects (type 0x1BF0D58, ctor 0x534290) and its kin: the firing effects, told of
  a shot by the weapon firing logic, not the logic itself. Its caller (the
  weapon firing logic's shot, honouring ReloadTime 120 and the one-round magazine) is the call the DLL must make
  5 s after the bunker's entry; not yet found.

### 5.9 Step 5 (2026-11-15): main merged in, the auto-fire

- **Main merged** (2026-11-15: the DMZ, repair stations, landing gear, VO, Air Superiority, loading screens, soldier
  shaders). The worktree's `work\ww2` rebuilt with `rebuild_all.py --no-qa`.
- **The auto-fire, through the seat's own trigger.** BFBC2's input-action enum (table 0x1C27C58) numbers EiaFire 8
  (EiaDynamicGadget2 36, the gear's, in the same table). The client's input frame 0x81AC70 fills the local player's
  EntryInputState (ClientPlayer+0xC74), runs the player's restrictions 0x7ED7A0 (actions not allowed by the masks
  +0x158 / +0x160 - set by 0x531DB0 thiscall(player, action, enabled) - go to 0) and pushes the state on. The DLL
  redirects that call (0x81ADA8; `inputframe.cpp`, now shared with the gear) and, while the local player controls a
  vehicle whose data has HudData.VehicleType 7 (the bunker), holds EiaFire at 0 (the camera's InputSuppression,
  BF1943's) and presses it for 0.25 s once 5 s after taking the seat; leaving earlier disarms it
  (`airraid_rules::BunkerTrigger`, tested). The bunker's weapon then fires through BFBC2's own firing logic: its
  ReloadTime 120, one-round magazine, the spawner's OnFire (sirens, messages) and the projectile, whose spawn the DLL
  already handles. 0x612A00 thiscall(state, action, on) writes analog actions (0-10) as a float level 1.0 / 0.0 at
  state+8+4*action and the others as bits at +0x98 / +0x9C.
- **Where BFBC2 applies a camera's InputSuppression is not found** (CameraComponentData +0xA0, InputSuppressionData =
  the array SuppressVehicleInput of {SuppressingValue +0, ActionToSuppress +4}; no reader found by the scans for a
  +0xA0 read followed by an 8-byte loop and an input-state write). If BFBC2 applies it after the input frame (in the
  vehicle or on the server), the press is suppressed: the test log shows "auto-fire - bunker trigger pressed" with no
  "fired by team". The fallback, hidden plumbing to flag to the user: EiaFire left out of the ported camera's
  suppression, the DLL alone suppressing manual fire (the player-visible result is the same).
- Limits: the local (human) player only - a bot in the bunker (allowed by the user's ruling) would need the
  server-side equivalent; WW2 maps have no bots yet.
- Log lines: `air raid: bunker auto-fire installed (EiaFire 8, 5.0 s after taking the seat)`, `air raid: local player
  controls a vehicle of HUD type N` (each change), `air raid: bunker seat taken - auto-fire armed`, `air raid:
  auto-fire - bunker trigger pressed`, `air raid: bunker left before the auto-fire - disarmed`.

### 5.10 The first in-game run (2026-11-15, the separate test copy)

- **The test copy:** the worktree's `game` junction removed and the main game copied in (10.8 GB, robocopy), the
  worktree's `build.bat` (the raid DLL, marker `OPFOR-AIRRAID-CLASSES-2`) and `wake_install --plan / --apply-staged`
  from the worktree into it; the main game untouched (its DLL and bundles kept their times). Revert: delete the
  worktree's `game` folder (and re-make the junction, `mklink /J`, if wanted).
- **Install on a fresh worktree build:** the tree-billboard step (ww2_level_build `billboards`) finds the beech only in
  trees a previous install plan staged, so a clean rebuild needed plan -> billboards -> plan passes per level, and
  Coral Sea's dome state was lost when its database was rewritten (wake_sky after it). A tool bug for main's QA list.
- **Result:** Wake **loads** with BF1943's raid classes in its data. The log shows the marker, the type-map hook and
  `TeamVehicleProjectileEntityData registered before the type map (type object ..., id 1992), server entity creator
  registered`, the minimap hook and the auto-fire installed; the deploy screen came up for both teams.
- **Not reached:** every flag starts neutral and the bunker spawns for the airfield's holder, so the raid itself
  (the bunker, the auto-fire, the bombers, the exit, the minimap icons) waits for a human run: capture the airfield,
  sit in the bunker for 5 s. The DLL's vehicle read is ClientPlayer+0xC68 since main's fix of the same day (the
  bunker check read the soldier at +0xC54 before).

## 6. Plumbing, deviations, gaps (every case)

### 6.1 Hidden plumbing (player-visible result identical once the DLL is in)

| Case | BF1943 | Partition | Why identical |
|---|---|---|---|
| Bunker HUD type | VehicleHudType_Bunker | VehicleHudType_StationaryUAV | the same enum value (7); what it draws is the DLL's |
| Bomber HUD type | VehicleHudType_BombRaid | VehicleHudType_UAV | the same value (6) |
| FireOnDeploy | (no field) | false | a BFBC2-only field; true (the UAV template's) would fire at once instead of after 5 s |
| AutoFireOnActivetWeapon / AutoFireDelay, Shot.MaxProjectilesInWorld and the other BF1943-only fields of BFBC2 classes | in the source | in the table (airraid_native.json) | read by the DLL |
| Bomber minimap icons | UIHudIcon_BombRaid* (0x6E-0x71) | UIHudIcon_UAV* groups (0x76-0x79) carry BF1943's picture, tints, size, rotation | the same selector arithmetic; unspotted drawing by the DLL |
| Bunker minimap icons | UIHudIcon_Bunker* (0x72-0x75) | UIHudIcon_Airplane* groups (0x7C-0x7F) | the DLL's 0x90A920 hook picks them by BF1943's arithmetic |
| Tint | group Color | group IconColor (Color copied too) | BFBC2 reads IconColor, not Color |

### 6.2 Deviations (user-approved)

- ObjectData 4CE1D4B1 (the bunker entry's AIData) `Forbidden` true -> **false**: bots may use the bunker
  (ruling 2026-11-12). The table keeps BF1943's true.

### 6.3 Known gaps

- Still pending (2026-11-15): the radar dish's start / stop (it spins always: bf1943_objects.radar_dish), the
  bomb-sight HUD (BF1943's art and the bomber HUD mode), ScorePart's 10-point award (BFBC2's part damage and award
  calls not yet found), Guadalcanal's and Iwo Jima's bunkers (air_raid.py names Wake's partitions). The auto-fire is
  in (5.9); the release listener and the exit are in since step 3b. None of it has run in game.
- The bombers' AirRaidEffectsData / ScorePart: dropped (no class) until the DLL registers them.
- The DLL's reads of the player's soldier, the bombers' health and their unspawnable flag are not resolved: the
  update assumes a soldier, live bombers and the flag set (as BF1943's raid bombers have it).
- Never run in game: the registration order, the ref-array layout and the creator registry built early (the DLL
  calls 0x71C7F0 during the type-map hook) are static readings only.
