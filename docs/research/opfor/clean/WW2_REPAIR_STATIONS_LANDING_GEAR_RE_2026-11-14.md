# WW2 repair stations and plane landing gear: BF1943 data and BFBC2Game.exe RE (2026-11-14)

> **KB4 (2026-11-28):** cleaned public copy of the private source (`<private>/opfor-research/research/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md`); decompiled code, decompiler auto-names and reconstructed script removed, every fact, finding, decision, date and address kept. The original's pointer and cast expressions and the zone-heal formula are described in words, and its session scratch path is dropped. Addresses rechecked in DC0's database on 2026-11-28: every function in the address list (section 5) is a function start, except that the vehicle constructor 0x006B3160 is in no function DC0 has (it is found by its vtable store, as the source says) and 0x007283CB is an instruction inside the function at 0x00728260; the team getter 0x0060F8F0 is in no function DC0 has.

A read-only static study. Nothing was run in game and no project file was changed. Sources:
- BF1943 data through `bf1943import.Source` (`<opfor>/src/tools/ww2`, `bfbc2core.dbx.to_xml`): the four Pacific levels, the
  Zero, the Corsair and their firing partitions.
- Our port: `<opfor>/work/ww2/bf1943_vehicles/Objects/Vehicles/Beach/us_corsair/*.dbx`.
- DICE data: `<opfor>/work/audit/mp_005/levels/MP_005.xml` and the other `work/audit` level XML; the power tool
  (`<opfor>/work/audit/mp_common/Objects/Weapons/Handheld/PowerTool`).
- BFBC2Game.exe: headless Ghidra on the read-only copy of the BC2 project (the `matslot` Probe.java driver; REA's own
  Ghidra session timed out on the 19 MB exe), plus capstone / pefile scripts. The raw output was kept in a session
  scratch folder (`<scratch>/rr/`, not kept): the decompiles, `fields.txt` (the exe's whole reflection field table:
  name, offset), `cm.pkl` (the class-info map), and the helpers `p.py` / `s.py`.

How sure each finding is: **CONFIRMED** means read in the decompile or disassembly. **LIKELY** means inferred from
code shape or naming. **OPEN** means not settled.

## 0. Summary

- **Repair needs no new mechanism.** BFBC2 already heals vehicles through negative damage. The vehicle's damage
  entry point (`ServerVehicleEntity` vtable +0xD0, `0x6BE4D0`) has an explicit branch for negative damage. It repairs
  the parts and raises every health zone by the damage's magnitude, clamped to the zone's MaxHealth.
- **BFBC2 has a data entity that applies damage per second to the vehicles inside an area:
  `DamageAreaTriggerEntityData`.** Its runtime does not check the sign of DamagePerSecond. A negative value
  therefore repairs, and a negative DamageTime keeps it running forever. Its Area can be the same
  `Entity.AreaGeometryEntityData` ring BF1943's stations use (70 of DICE's 89 damage areas use one).
- **What data cannot express:** the station's team and its AllowedVehicles. A small DLL filter at one call site
  covers both (section 3).
- **Rearm is not needed.** BF1943's plane weapons have unlimited ammunition. The bombs have NumberOfMagazines -1 and
  reload in 10 s anywhere; the MGs have MagazineCapacity -1 and run on heat. RepairStationEntityData has no rearm
  field, and our port keeps those values.
- **Landing gear:** BF1943 drives the gear with ChildRotationBody parts on input 16, latched by
  `LandingGearEntryComponentData` (LandingGearInput EIAInteract, plus four conditions). BFBC2 has no such class and
  no toggle facility in its input data. The proposal is data plus a DLL latch (section 4).

## 1. BF1943 data

### 1.1 Repair stations (`GameSharedResources.RepairStationEntityData`)

| Level | Team | RepairValue | AllowedVehicles | Geometry height |
|---|---|---|---|---|
| Wake | Neutral (airfield, follows the capture of MP_XX_airfield) | 14 | zero_fighter, corsair | 20 |
| Wake | Team1 | 14 | zero_fighter, corsair | 14.75 |
| Wake | Team2 | 14 | zero_fighter, corsair | 14.75 |
| Guadalcanal | Team1 / Team2 | 14 | zero_fighter, corsair | 20 / 19.75 |
| Guadalcanal | Team1 | 8 | any | 3 |
| Guadalcanal | Neutral | 8 | any | 1.75 |
| Guadalcanal | Team2 | 5 | any | 2 |
| Iwo Jima | Neutral | 8 | any | 5 |
| Iwo Jima | Neutral | 14 | planes | 15 |
| Iwo Jima | Team1 / Team2 | 14 | planes | 14.75 |
| Coral Sea | Team1 x2 / Team2 x2 | 14 | planes | 14.75 |
| Coral Sea | Neutral x4 | 10 | any | none (no geometry, transform 0) |
| Wake tutorial | Team1 / Neutral | 10 | planes | 14.75 / 20 |

- **Geometry:** one ring of four `Entity.AreaGeometryEntityData` points (Next / Previous, the Transform's
  translation is the point, Height is the prism height above the points).
- **Team switching (Wake's airfield station `DC0C3F95`):**
  - The capture point `E86899DB` (MP_XX_airfield) fires `OnLost`, which sends the station `TeamNeutral`.
  - `OnCaptured` fires `TeamFilterEntityData` "repairteam1" (AllowTeam Team1) and "Repairteam2" (AllowTeam Team2).
  - Their `OnImpulse` sends the station `Team1` / `Team2`.
- **Input restrictions:** `InputRestrictionEntityData` also has `GearUp` / `GearDown` fields.

**RepairValue unit: OPEN.** Nothing in the data states it.
- Vehicle health: the Zero, Corsair and Kurogane have four 500 HP zones (HealthZonesShareDamage true). The Sherman
  has 1200 / 500 / 1200 / 1200.
- Read as HP per second: a plane repairs in about 36 s and a tank at 5 to 8 HP/s in 150 to 240 s.
- Read as percent of max per second: about 7 s and 12 to 20 s.
- The percent reading fits BF1943's feel better but is unproven. Settle it with a BF1943 timing (a video or the Xbox
  build) before choosing the BFBC2 DamagePerSecond.
- In BFBC2 a negative DamagePerSecond of -X restores X HP/s **to every zone** (section 2.3).

### 1.2 Rearm

Plane weapons, the same in the Zero and the Corsair:

| Weapon | Ammo | Fire logic |
|---|---|---|
| `*_bombs_firing` | MagazineCapacity 1, NumberOfMagazines -1 (unlimited), AutoReplenishMagazine false | ReloadTime 10, ReloadThreshold 1, fltSingleFire, rtMagazine |
| `*_firing` (MG) | MagazineCapacity -1, NumberOfMagazines 1 | fltAutomaticFire, HeatPerBullet 0.05625, HeatDropPerSecond 0.25 |

- No rearm, refill or replenish field exists on RepairStationEntityData, and none exists anywhere in BF1943's DBX
  besides the AmmoConfig fields, which are all inactive on the planes.
- BF1943's "rearm" is the 10 s bomb reload, which works anywhere.
- Our port (`<opfor>/work/ww2/.../corsair_bombs_firing.dbx`) keeps capacity 1, NumberOfMagazines -1 and ReloadTime 10.
  Nothing to implement.

### 1.3 Landing gear (Zero, Corsair)

- **The pilot's entry is `GameSharedResources.LandingGearEntryComponentData`.** It is a PlayerEntry plus
  `LandingGearRetractionData`:
  - LandingGearInput EIAInteract
  - EnablePitchCondition true, PitchLimit 20
  - EnableRollCondition true, RollLimit 20
  - EnableHeightCondition true, HeightLimit 60
  - EnableSpeedCondition true, SpeedLimit 35
- **The gear's moving parts are `ChildComponentData` with a `ChildRotationBodyData` MovingBody on RotationInput 16:**
  - Corsair (14 parts): PortUndercarriageRetreaction, StarboardUndercarriageRetreaction, WheelWellDoor Starboard / Port,
    small hatch left / right, Right / left retraction, Right front hatch, Front hatch, Rear retraction, Rear landing
    hatch left / right.
  - Zero (8 parts): the undercarriage legs, the well doors and two hatches.
  - Each part has ForceModifier (driven), ResetForceModifier (return to rest when |input| < ResetForceInputThreshold
    0.1) and an AngularConstraint of about 0 to 84-92 degrees.
- **The flight surfaces are on 4 / 5 / 6** (Yaw / Pitch / Roll, the same numbers as BFBC2).
- **Input 16 is BF1943's own enum value.** BF1943's enum differs from BFBC2's after 6 (dbxport.py ENUM_NUMBERS), and in
  BFBC2, 16 is EiaChangeVehicle. The LandingGearEntryComponent raises input 16 itself: the gear folds while it is held
  at 1 and springs back when it is released, so the component must keep the input latched.
- **Condition semantics: OPEN.** The data gives the limits, not their logic. The most likely reading is that the gear
  toggles only while |pitch| <= 20, |roll| <= 20, height above ground >= 60 m and speed >= 35. Whether it also comes
  down on its own when low and slow is unknown; confirm in BF1943 footage.
- **Today's port:** dbxport maps 16 to EiaUndefined, so the gear stays down (`dbxport.py` ENUM_NUMBERS). The pilot seat
  is written as a PlayerEntryComponentData with BFBC2's air concepts and mapping.

## 2. BFBC2Game.exe: vehicle health and repair (CONFIRMED unless marked)

### 2.1 Reflection and class infos

- **Field table:** 0x18-byte records (name pointer, flags, type pointer, an unknown word, offset, an unknown word) in
  one contiguous run (`fields.txt`). Class infos are registered by short stubs that push the parent and the type info,
  load the class info into ECX and call 0x500660.
- **getType is a two-instruction function at vtable slot 2** that returns the class info. Class infos used here:

| Class | Class info | Main vtable |
|---|---|---|
| ServerVehicleEntity | `0x1BF2400` (parent ServerControllableEntity `0x1BF23C8`) | `0x1424000` |
| ServerSoldierEntity | `0x1BF2390` | — |
| ServerPartComponent | `0x1BF2C60` | `0x1425508` |
| ServerChildComponent | `0x1BF2B80` | `0x1425970` |
| ServerDamageAreaTriggerEntity | `0x1BF3750` | `0x14285D8` |

### 2.2 ServerVehicleEntity layout (SVE)

| What | Where | Notes |
|---|---|---|
| Constructor | `0x6B3160` | a member function with two stack arguments (LIKELY pops 8). Stores the vtable `0x1424000` at +0. Sub-vtables: +0x2C `0x1423FD8`, +0x38 `0x1423FCC`, +0x3C `0x1423FC0`, +0x4C `0x1423F9C`. |
| Destructor | Vtable slot 3 `0x6AC630` (scalar deleting), body `0x6A6D00` | |
| Entity data | SVE +0x0C, the VehicleEntityData pointer | |
| Team | the int at SVE +0x40 | Getter: sub-object +0x3C, slot 1 `0x60F8F0` (it returns the sub-object's +4, the same field). The bullet path compares it with the shooter player's team at player+0xA8. TeamId: Neutral 0, Team1 1, Team2 2. CONFIRMED for the field; whether an empty vehicle carries its spawner's team or 0 is OPEN. |
| Transform | `0x610A20` | fastcall (the entity in ECX), returns a pointer to a matrix; the translation is at +0x30. |
| Health object | the pointer at SVE +0x114 | |
| getHealth | Sub-object +0x2C, slot 2 `0x68ED20` → `0x61A360` | Returns min over zones of health / zoneMax, times the largest zoneMax. |
| getMaxHealth | Main vtable +0x100 (slot 64) `0x68ED10` → `0x61A4A0` | The largest zone MaxHealth. |
| Apply damage | Main vtable +0xD0 (slot 52) `0x6BE4D0` | a member function taking the DamageInfo and the giver. See 2.3. |

**Health object:**
- The zones vector runs from its +0x14 to its +0x18, 12 bytes per zone: the zone's float health, its HealthZoneData
  pointer and an unknown word.
- HealthZoneData: MaxHealth +0x1C, UseDamageAngleCalculation +0x20, Effect +0x18, MinDamageAngle +0x10,
  DamageAngleMultiplier +0x14.
- VehicleEntityData zones: Front +0x190, Rear +0x160, Left +0x1C0, Right +0x220. HealthZonesShareDamage +0x257,
  NameSid +0x210 (LIKELY a string pointer), LowHealthTreshold +0xA8 (of the base data).

### 2.3 The damage path and how repair works

**Apply damage, `0x6BE4D0` (SVE vtable +0xD0):**
1. Returns at once if the health is 0.
2. The damage is the DamageInfo's +0x38.
3. For positive damage only: returns if invulnerable (the byte at SVE +0x19C, or SVE +0x15C above 0) and scales by the
   hardcore modifier `0x6A0860` unless the DamageInfo's +0x4C flag 8 is set.
4. **If the damage is negative:** walks the vehicle's parts and calls part vtable +0xD4 (`0x6CF9E0` → +0x10C `0x6F2C00`),
   so the parts are repaired too.
5. Calls `0x6A77C0` with the health object and the damage. Its negative branch: for each zone with a non-zero
   MaxHealth, the zone's health minus the damage, clamped between 0 and MaxHealth, becomes the new health. So -X adds
   X HP to every zone.
6. Compares the health before and after and calls `0x6887D0` (giver, vehicle, delta, maxHealth). This is LIKELY the
   repair / damage score.

The engineer's power tool uses the same path. Its bullet has StartDamage 5 and Material "Powertool"; the Powertool
material relation turning that damage negative is LIKELY, not checked. Its firing effects classes are
`ServerPowerToolFiringEffects` (vtable `0x1417828`; update `0x6D7480` cools the tool) and
`ServerRepairToolFiringEffects` (vtable `0x14178C8`, update `0x54AD20` → `0x54ACA0`).

**Bullet hit (server), `0x722990`:** computes the damage with `0x6122B0`, builds DamageInfo with `0x5303A0`, and
calls part +0xD4 or entity +0xD0. Part health is a float in the array at the part's +0x54, indexed by the part index
from `0x7A0770` (getter `0x6CFA50`).

### 2.4 `DamageAreaTriggerEntityData`: the repair station BFBC2 already has

**Data fields (+offset):**
- From TriggerEntityData: Delay, RunOnce.
- Area +0x98 (an `AreaGeometryEntityData` or `AabbGeometryEntityData`).
- DamageVehicles +0x9C, DamageSoldiers +0x9D, DamageBangers +0x9E.
- DamagePerSecond +0x94, DamageTime +0x90.

**Runtime:**

| Function | What it does |
|---|---|
| Event handler `0x729C90` (vtable slot 6) | Event hashes are djb2-xor: start at 5381, then for each character multiply by 33 and xor the character. On event **"DamageArea"** (`0xD573B959`): the timer (+0x2C) is set to DamageTime. If DamageTime is not 0 it registers the per-frame update (`0x627640` with pass 10, flag 1); if DamageTime is 0 it applies DamagePerSecond once. The event `0x205D3D7C` (name OPEN) only resets the timer. "Trigger" is `0x9B59CEBD`; DICE wires "Start" and "DamageArea" to it. |
| Per-frame update `0x729BE0` (slot 41, a member function taking a pointer to the time step) | Calls `0x728260` with DamagePerSecond times the time step. Decrements the timer while it is above 0. Stops only when the timer is at or below 0 and DamageTime is at least 0, so **a negative DamageTime never stops**. |
| Apply `0x728260` (a member function taking the float damage, pops 4; its only caller is `0x729BE0`) | Builds a class filter (`0x4F5970` init, `0x4FE190` with a class info and 1 adds soldiers / vehicles / bangers per the flags) and queries the spatial world (`0x68F640`, then `0x6C3FC0` with the AABB at this +0x40). For each entity that is alive (health above 0 through sub-object +0x2C slot 2) and enabled (+0x26 bit 3), it tests the position (the translation of `0x610A20`'s matrix) with **`0x6E0F50` (cdecl: a position pointer and an area pointer, returns a bool)**, builds DamageInfo (`0x5303A0`, giver from this +0x30) and calls **entity vtable +0xD0**. |

- No sign test anywhere on that path. With a negative DamagePerSecond this is a continuous repair zone.
- DICE uses 89 of these: all 10000 DPS for 3 or 5 s, kill zones under destructible buildings. 70 use
  `Entity.AreaGeometryEntityData`, the same class and fields as BF1943's station geometry (BFBC2 offsets: Next +0x7C,
  Previous +0x80, Height +0x78, Weight +0x70, Waypoint +0x74).

### 2.5 Server vehicle enumeration and a per-frame hook

- **Area enumeration:** `0x728260` is the engine's own query by class (`0x4FE190` with ServerVehicleEntity's class info
  `0x1BF2400` and 1) in an AABB. No global vehicle list was found.
- **Whole-level enumeration:** a DLL can keep its own list by hooking the SVE constructor `0x6B3160` and the destructor
  `0x6A6D00`.
- **Blueprint test for AllowedVehicles:** SVE +0x0C is the VehicleEntityData. Compare its pointer, or NameSid +0x210
  ("Corsair" in our port), against the allowed list. Resolving BF1943's AllowedVehicles references to our ported
  partitions is converter work.
- **Per-frame server hooks:**
  - `0x59E190` is the per-frame AI update on the server thread. navgen.cpp and navsample.cpp already hook it; it runs
    only while AI is enabled, which OPFOR always has offline.
  - The entity update registration `0x627640` (entity, pass, 1) is the engine's own per-frame mechanism (the damage
    area uses pass 10).
  - gamemode.cpp hooks only UI and menu code; it has no server tick.

### 2.6 Ammo (for reference; not needed for the Pacific)

- **AmmoConfigData offsets:** AutoReplenishDelay +0x00, AmmoPickupMaxAmount +0x04, AmmoBoxPickupAmount +0x08,
  AmmoBoxPickupRate +0x0C, NumberOfMagazines +0x10, MagazineCapacity +0x14, TraceFrequency +0x18,
  AmmoPickupMinAmount +0x1C, AutoReplenishMagazine +0x20.
- **Ammo box runtime:** ServerAmmoBoxEntity (class info `0x1BF3210`, vtable `0x142A080`) and ServerAmmoBoxFiringEffects
  (vtable `0x1416DF0`) were found but not decoded. The runtime magazine state of vehicle weapons was not traced. That
  is OPEN and only matters if a future map has limited vehicle ammo.

## 3. Proposed repair-station implementation

**Converter (data):** one `DamageAreaTriggerEntityData` per BF1943 RepairStationEntityData.

**Field mapping:**

| Field | Value |
|---|---|
| Transform | The station's |
| Area | The ported ring (AreaGeometryEntityData copied as-is) |
| DamageVehicles | true |
| DamageSoldiers | false |
| DamageBangers | false |
| DamagePerSecond | -RepairValue × k, with k = 1 for HP/s or MaxHealth/100 for %/s (section 1.1, OPEN) |
| DamageTime | -1 |
| Delay | 0 |

**Event wiring:**
- Start each station with its "DamageArea" event. It needs a source that fires once at round start. Which BFBC2 entity
  fires once at round start in our levels is still to choose. Alternatively the DLL starts it (it can call the event
  handler `0x729C90` with an event whose +0x0C hash is `0xD573B959`; the event object layout is OPEN).
- Coral Sea's four Neutral stations have no geometry: carrier stations, left for that map.

**DLL filter (team and AllowedVehicles):**
- **Hook:** replace the call to `0x6E0F50` at **`0x7283CB`** (bytes `E8 80 8B FB FF`) inside `0x728260` with a call to a
  naked thunk. At the thunk the first stack argument is the position and the second the area pointer, **ESI holds the
  entity**, and **the stack slot at +0x20 holds the trigger** (the caller saved it at its own +0x14).
- **Lookup:** the area pointer (or the trigger's data, trigger +0x0C) identifies the station. Area pointers of
  non-station damage areas pass straight through to `0x6E0F50`.
- **Test:** the station's current team (0 Neutral = any; else it must equal the vehicle's team at SVE +0x40, or the
  driver's team if the vehicle team proves unreliable) and the allowed list (VehicleEntityData pointer / NameSid). On a
  mismatch return false; otherwise return the result of `0x6E0F50` for the same position and area.
- **Airfield team changes:** the DLL keeps the airfield station's team, fed from the capture point. One way: three
  DamageArea copies per neutral station, each kept enabled only for its team by the existing TeamFilter events. A
  simpler way: the DLL reads the capture point's owner each tick.

Everything else stays the engine's: the query, the area test, the negative-damage repair of zones and parts, the
network replication and the repair scoring path.

**To verify in game** (a [debug] probe on `0x6BE4D0` logging the damage and `getHealth`):
- the heal rate;
- that an empty plane is healed;
- that a destroyed vehicle (health 0) is skipped, which the code does;
- that clients see the health rise.

## 4. Proposed landing-gear implementation

**BFBC2 has nothing to reuse:**
- No LandingGear / Retraction class, field or string in the exe.
- `ConceptGearUp` / `ConceptGearDown` exist only as car-gearbox input concepts.
- BFBC2's ChildRotationBody behaves as BF1943's (ForceModifier while |input| > ResetForceInputThreshold, else
  ResetForceModifier).
- BFBC2's input data has no toggle or latch.

So it cannot be data-only; it needs data plus a DLL latch.

**Data (dbxport / bf1943_vehicles):**
1. Map the gear parts' RotationInput 16 to an EIA the plane pilot never produces. Candidates: EiaHandBrake (3),
   EiaGrenadeLauncher (33), EiaDynamicGadget2 (36). Check BFBC2AirInputMapping before choosing.
   - BFBC2 enum for reference: 0 Throttle, 1 Strafe, 2 Brake, 3 HandBrake, 4 Yaw, 5 Pitch, 6 Roll,
     7 SwitchPrimaryWeapon, 8 Fire, 9 CameraPitch, 10 CameraYaw, 11 FireCountermeasure, 12 AltFire,
     13 CycleRadioChannel, 14 Zoom, 15 Jump, 16 ChangeVehicle, 17 ChangeEntry, 18-25 SelectEntry0-7, 26 ChangePose,
     27 Interact, 28 ToggleParachute, 29 Reload, 30 ToggleCamera, 31 Sprint, 32 IngameMenu, 33 GrenadeLauncher,
     34 StaticGadget, 35 DynamicGadget1, 36 DynamicGadget2, 37 MeleeAttack, 38 ThrowGrenade, 39 Order,
     40 ScoreboardMenu, 41 PushToTalk, 42 SnapView, 43 VoteYes, 44 VoteNo, 45-48 chat, 49 Undefined.
2. Give the pilot seat a clone of BFBC2AirInputMapping that maps one spare concept to that EIA. ConceptGearUp is
   unused by aircraft.

**DLL (input.cpp already synthesizes held virtual pad buttons, IDB_Rtopleft / Rtopright, merged at `0x7D2480`):**
- Toggle a latch on the Interact press (BF1943's LandingGearInput) while the player is in a Zero or Corsair pilot
  seat, subject to the four conditions (|pitch| <= 20, |roll| <= 20, height >= 60 m, speed >= 35).
- While latched, hold the virtual input that feeds the chosen concept at 1. The client input then carries the EIA to
  the server, where the ChildRotationBody folds the gear; releasing it lowers the gear through ResetForceModifier.
- Keyboard users need the same injection on the keyboard path, or a key binding bound by the DLL.
- Clear the latch on seat exit and on vehicle death.

**OPEN:**
- Where the server reads ChildRotationBodyData.RotationInput (+0x38) into its input array. The moving-body helper
  `0x79E840` resolves RotationBody / LinearMovingBody / ChildRotationBody / ChildMovingBody into
  +0x08 / +0x0C / +0x10 / +0x14, but the input read was not found. The client side (`0x7EBA70` / `0x7DF820`) only
  interpolates the server's result. (Answered the same day by part 2:
  [WW2_LANDING_GEAR_RE2_2026-11-14.md](WW2_LANDING_GEAR_RE2_2026-11-14.md), the read at `0x798440`.)
- Whether every EIA reaches the server as an analog value.
- The exact semantics of the four conditions.

A fallback that needs no input mapping: once the server input read is found, the DLL writes the chosen EIA slot
directly on the server.

## 5. Address list

| Address | What | Confidence |
|---|---|---|
| `0x6B3160` / `0x6A6D00` | SVE ctor / dtor body | CONFIRMED (vtable stores) |
| SVE+0x0C / +0x40 / +0x114 | data pointer / team / health object | CONFIRMED |
| `0x68ED20` → `0x61A360` | getHealth (via +0x2C slot 2) | CONFIRMED |
| `0x68ED10` → `0x61A4A0` | getMaxHealth (vtable +0x100) | CONFIRMED |
| `0x6BE4D0` | SVE apply damage (vtable +0xD0); negative damage repairs parts and zones | CONFIRMED |
| `0x6A77C0` | zone damage / heal, clamp to MaxHealth | CONFIRMED |
| `0x6887D0` | repair / damage score after a health change | LIKELY |
| `0x610A20` | entity transform (translation +0x30) | CONFIRMED |
| `0x5303A0` | DamageInfo builder (20 arguments; damage +0x38, flags +0x4C) | CONFIRMED (use) |
| `0x729C90` / `0x729BE0` / `0x728260` | damage area: event / per-frame / apply | CONFIRMED |
| `0x7283CB` | the call to the area test 0x6E0F50 inside the apply loop (ESI = entity) | CONFIRMED |
| `0x6E0F50` | cdecl area contains point | CONFIRMED (cdecl, the caller pops 8) |
| `0x627640` | entity update-pass registration | CONFIRMED (use) |
| `0x59E190` | per-frame AI update, server thread (existing DLL hook) | CONFIRMED (navgen.cpp) |
| `0x722990` / `0x6122B0` | server bullet hit / damage computation | CONFIRMED (from [MATERIAL_SLOTS_RE.md](../MATERIAL_SLOTS_RE.md) + this) |
| `0x79E840` | moving-body helper init (ChildRotationBodyData at +0x10) | CONFIRMED; input read OPEN |
