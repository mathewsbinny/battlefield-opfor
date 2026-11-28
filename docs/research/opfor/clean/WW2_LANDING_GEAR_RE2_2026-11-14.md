# WW2 plane landing gear, part 2: how BFBC2 drives an input-driven part, and where the DLL can latch it (2026-11-14)

> **KB4 (2026-11-28):** cleaned public copy of the private source (`<private>/opfor-research/research/WW2_LANDING_GEAR_RE2_2026-11-14.md`); decompiled code, decompiler auto-names and reconstructed script removed, every fact, finding, decision, date and address kept. The original's reconstructed pseudo-code of 0x798440 (section 2.2) and its pointer expressions are described in words. Addresses rechecked in DC0's database on 2026-11-28: every function in the address list (section 6) is a function start, except that 0x0081ADA8 and 0x0081AD76 are instructions inside the function at 0x0081AC70, 0x00654302 is inside the function at 0x00654260, 0x0064A95D inside the one at 0x0064A900, 0x006B260E inside the one at 0x006B24E0, 0x007D2FBD inside the one at 0x007D2EE0, and 0x007BC750 is in no function DC0 has; 0x0156F840 is a data address.

A read-only static study, following section 4 of [WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md](WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md),
which left the input read OPEN. Nothing was run in game and no project file was changed. Sources:
- BFBC2Game.exe (build 795745), with pefile + capstone: a linear sweep of `.text` plus targeted disassembly. The Ghidra
  MCP provider was down. Scratch scripts were in a session scratch folder (`<scratch>/lg/`: `bdis.py`, `ins.pkl`; not
  kept).
- Our port: `<opfor>/work/ww2/bf1943_vehicles/Objects/Vehicles/Beach/{us_corsair/corsair.dbx, jap_zero_fighter/zero_fighter.dbx}`
  through `bfbc2core.dbx.to_xml`.
- DICE data: `input/inputmappings/bfbc2airinputmapping.dbx` via `meshview.Index`, and a count of the `RotationInput`
  values in `<opfor>/work/` XML.

Confidence: **CONFIRMED** means read in the disassembly. **LIKELY** means inferred from code shape, call order or
naming. **OPEN** means not settled.

## 0. Summary

- **The field.** `ChildRotationBodyData` (class info `0x1BFF700`, parent RotationBodyData `0x1BF8CF0`) carries
  RotationInput +0x38 (an EntryInputAction), ResetForceInputThreshold +0x3C, ForceModifier +0x40,
  ResetForceModifier +0x44, UseLinearInput +0x48, WorldSpaceLock +0x49 and WorldSpaceLockEfficiency +0x34.
  `ChildMovingBodyData` uses InputAction +0x60. DICE uses ChildRotationBody RotationInput on about 4,700 parts (Pitch
  2465, Roll 1621, Yaw 435, Throttle 151, Fire 67, **HandBrake 10**, Undefined 18). CONFIRMED.
- **The per-frame read.** `0x798440` reads the RotationInput field (data +0x38) and asks the player's input handler for
  that EIA's level (`0x61C3E0`). `0x798340` turns the level into a torque on the part, or applies the reset force. Both
  the server and the client run it with the **seated player's input**. CONFIRMED.
- **Value type.** EIAs 0 to 10 are analog floats. EIAs 11 to 48 are digital bits that read as 1.0 or 0.0. The
  server's copy comes from the client's EntryInputState, so a held bit reaches the server. LIKELY for the network
  path; the server and client reads are CONFIRMED.
- **The clean DLL write.** Write the bit on the client, in the local player's EntryInputState (`ClientPlayer+0xC74`),
  right after the engine applies the input restrictions (`0x7ED7A0`, called once per frame at **`0x81ADA8`**). The
  engine then applies that state locally (`0x8ACB50`) and pushes it into the input handler that is sent to the
  server (`0x6234B0`). Writing the bit is one call: the state setter `0x612A00` with the state, the EIA and true.
  CONFIRMED.
- **When the pilot leaves.** An unoccupied entry is updated with a static empty input (`0x156F840`), so the gear
  comes down by itself when the pilot leaves. CONFIRMED.

## 1. The data side

### 1.1 BFBC2's input-driven part data (field table, `fields.txt` rows `0x1C27610`..`0x1C276A0`)

| Field | Offset | Class |
|---|---|---|
| WorldSpaceLockEfficiency | +0x34 | ChildRotationBodyData |
| RotationInput | +0x38 | ChildRotationBodyData (EntryInputActionEnum, 0..49) |
| ResetForceInputThreshold | +0x3C | ChildRotationBodyData |
| ForceModifier | +0x40 | ChildRotationBodyData |
| ResetForceModifier | +0x44 | ChildRotationBodyData |
| UseLinearInput | +0x48 (byte) | ChildRotationBodyData |
| WorldSpaceLock | +0x49 (byte) | ChildRotationBodyData |
| InputDelay +0x68, Speed +0x6C, InputAction +0x60, IsOneShotInput +0x70 | | ChildMovingBodyData (linear) |

The RotationBodyData base has Mass, Inertia, the AngularMomentum fields, the AngularConstraint fields and RotationAxis.
Two of its offsets show in the code: +0x10 is a divisor (LIKELY Inertia) and +0x1C is the axis index (RotationAxis,
0/1/2).

**`MovingBody`** sits at ChildComponentData +0xF4. The helper `0x79E840` (a member function, pops 8) sorts it into
RotationBody +0x08, LinearMovingBody +0x0C, ChildRotationBody +0x10 or ChildMovingBody +0x14 of the part's
moving-body helper. That helper is at ServerChildComponent **+0x64**, and on the client at +0xC0 of the object the
ClientChildComponent's +0x10 member points to.

### 1.2 The gear in our port (both partitions, today)

Every gear part is a `ChildComponentData` whose MovingBody is a `ChildRotationBodyData` with `RotationInput
EiaUndefined`, `ResetForceInputThreshold 0.1` and `UseLinearInput false`. dbxport's ENUM_NUMBERS maps BF1943's 16 to
EiaUndefined (`<suite>/bfbc2-bf1943-import/dbxport.py`, `('ChildRotationBodyData','RotationInput')`). The
flight surfaces are already live: Rudder EiaYaw, Elevators EiaPitch, Wings EiaRoll.

**Corsair (`corsair.dbx`), 14 gear parts:**

| Part | Axis | Constraint | Force / Reset |
|---|---|---|---|
| PortUndercarriageRetreaction | 1 | 0..90 | 10000 / 10000 |
| StarboardUndercarriageRetreaction | 1 | -90..0 | 10000 / -10000 |
| WheelWellDoor Starboard | 2 | 0..92.4 | 800 / 20000 |
| WheelWellDoor Port left | 2 | 0..92.8 | -800 / -20000 |
| small hatch left / right | 2 | -83.4..0 / -82.5..0 | -800 / 20000, 800 / -20000 |
| Right retraction / left retraction | 0 | 0..83 | -2500 / -20000 |
| Right front hatch / Front hatch | 0 | 0..75.28 | -800 / -20000 |
| Rear retraction | 0 | 0..60 | -2500 / -20000 |
| Rear landing hatch left / right | 2 | 0..76 / 0..75 | -800 / -20000 |

**Zero (`zero_fighter.dbx`), 6 gear parts:**

| Part | Axis | Constraint | Force / Reset |
|---|---|---|---|
| PortUndercarriageRetreaction | 2 | -84.1..0 | -2500 / 20000 |
| StarboardUndercarriageRetreaction | 2 | 0..84.0 | -2500 / -20000 |
| WheelWellDoor Starboard / Port | 2 | -87..0 / 0..87 | -800 / ±20000 |
| small hatch x2 | 2 | -84.3..0 / 0..84.3 | -2500 / ±20000 |

The earlier note says the Zero has 8 gear parts. Our ported partition has **6** parts on EiaUndefined. Recount against
BF1943's source before assuming any part is missing (OPEN).

### 1.3 BFBC2AirInputMapping (the pilot seat's mapping)

- **EIAs it maps:** Throttle, Strafe, Brake (twice), Yaw, Pitch, Roll, Jump, Sprint, ChangePose, Zoom, Fire, AltFire,
  FireCountermeasure, ChangeVehicle (the exit), ChangeEntry, SelectEntry0-5, ToggleCamera, SnapView, CameraPitch /
  Yaw, Order, CycleRadioChannel, ScoreboardMenu, the chat and vote EIAs, and PushToTalk.
- **EiaInteract is not mapped in the air seat.** The PC exit is ConceptChangeVehicle → EiaChangeVehicle. BF1943's
  LandingGearInput EIAInteract therefore has no PC key in a BFBC2 plane seat.
- Concepts that map to EiaUndefined: CommMenu2, SelectInventoryItem1 / 2 / 3, MapThreeDimensional, Undefined.

## 2. The per-frame read (CONFIRMED)

### 2.1 Call chain on the server

1. **`0x695ED0`** — ServerControllableEntity, per entry `i` (a member function taking the entry index):
   - the entry is element `i` of the array at this +0x90;
   - the player is the entry's +0xE8;
   - it checks that the player's controlled entity (player virtual slot +0x2C) is this vehicle;
   - the handler comes from **`0x531C30` (the player's), which returns ServerPlayer +0xC38**;
   - it calls this entity's virtual slot +0x11C with the index and the handler.

   `0x6B260E`..`0x6B261E` calls the same slot with the static empty handler **`0x156F840`** when nobody sits in the
   entry.
2. **vtable slot +0x11C** is the per-entry input update:
   - ServerVehicleEntity's slot is `0x697B90` (vtable `0x1424000`, +0x11C);
   - ServerSoldierEntity's is `0x6B0780`.

   It calls **`0x6EC9B0`**, a member function of the entry component taking the handler and two flags (pops 0xC).
3. **`0x6EC9B0`**:
   - calls the cdecl tree walker **`0x6CF110`** (node, handler, extra) on the entry's **parent** part node, so every
     part beneath the entry's parent gets this entry's input;
   - then reads ToggleCamera (30) and SnapView (42) presses from the same handler.

   The gear parts and the pilot entry are siblings under the chassis, as the flight surfaces are, which already move.
4. **`0x6CF110`** calls each component's **vtable +0xEC**, which for ServerChildComponent (vtable `0x1425970`) is
   **`0x6E2160`**, a member function taking the handler and a pointer to the time step (pops 8). It:
   - calls `0x78EA90` on the helper at component +0x64 (the physics body);
   - applies WorldSpaceLock (`0x79EA50`);
   - calls **`0x798440`** with the helper and the handler.

### 2.2 `0x798440`: a member function of the moving-body helper, taking the input handler (pops 4)

What it does, in order:
1. It takes the ChildRotationBodyData from the helper's +0x10.
2. It asks the handler for the level of that data's RotationInput EIA (`0x61C3E0`; a float on the x87 stack).
3. If the handler's state value from `0x61C500` (the state's +0xA0 float; LIKELY a time step) is above a constant, it
   divides the level by that value times another constant.
4. It passes the level to `0x798340`.

`0x798340` (a member function of the helper taking the float level, pops 4) turns the level into a torque or a reset
force:

- k = ForceModifier / data+0x10 (LIKELY Inertia).
- If UseLinearInput is false, level = level·|level|.
- torque[axis] = −level·k·data+0x2C, with the axis from data+0x1C.
- If |torque| < ResetForceInputThreshold, it adds ResetForceModifier / data+0x10 × currentAngle (body virtual slot
  +0x34) × data+0x2C.
- The result goes to the body (virtual slot +0x48).

So the gear folds while the level is held, and springs back once the level drops: BF1943's behaviour, already in
BFBC2.

**On the client** the same function runs for the local player's prediction:
- `0x7BC750` (ClientChildComponent: the helper is the +0xC0 of the object at its +0x10);
- `0x7D2FBD` (with WorldSpaceLock `0x79EA50`).

Remote vehicles interpolate the server's result (`0x7EBA70` / `0x7DF820`, from the earlier note), so other clients see
the server's gear angle (LIKELY).

### 2.3 The input objects

**InputHandler** (the object `0x61C3E0` works on; ServerPlayer+0xC38 on the server, ClientPlayer+0xC70 on the client):

| Member | Contents |
|---|---|
| +0x1A0 | current EntryInputState* |
| +0x1A4 | previous EntryInputState* |
| +0x34 + eia·2 | per-EIA half-float time held |

Its methods:

| Method | What it does |
|---|---|
| `0x61C3E0` (member, EIA argument, pops 4) | Level: jumps to `0x6128F0` on the state at +0x1A0 |
| `0x61C3F0` | isDown |
| `0x61C400` (member, EIA argument) | Pressed this frame: down in +0x1A0, up in +0x1A4 |
| `0x61C440` | The release counterpart (LIKELY) |
| `0x61C500` | the float at +0xA0 of the state at +0x1A0 |
| **`0x6234B0`** (member, EntryInputState pointer, pops 4) | Push a new frame: swaps +0x1A0 / +0x1A4, copies the state (`0x5369F0`) and updates the hold timers |

**EntryInputState:**

| Member | Contents |
|---|---|
| float array at **+0x08 + eia·4** | Analog levels; used for eia 0..10 only (the mask is bit `eia` of 0x7FF) |
| 64-bit mask at **+0x98 (low) / +0x9C (high)** | Digital bits, valid to bit 48 (high mask 0x1FFFF) |
| +0xA0 / +0xA4 | Two floats (set by `0x612B60` / `0x612B90`) |

Its methods:

| Method | What it does |
|---|---|
| `0x6128F0` (member, EIA argument, pops 4) | Level: float for eia ≤ 10, else 1.0 / 0.0 from the bit; eia 49 (Undefined) → 0 |
| **`0x612A00`** (member, EIA and on / off arguments, pops 8) | Set: analog eia → float 1.0 / 0.0; digital eia → set or clear the bit |
| `0x612AB0` (member, EIA argument, pops 4) | Toggle; the engine uses it only to invert Pitch / CameraPitch, at `0x81AD76` |

### 2.4 Analog, digital and replication

- **A gear EIA from 11 to 48 reads 1.0 or 0.0.** This is enough: the threshold is 0.1.
- **HandBrake (3) is analog**, so a written 1.0 works too, but the vehicle physics may read it as a wheel brake (DICE
  uses HandBrake on 10 parts).
- **Client to server.** The client builds the state in `0x81AC70` and pushes it with `0x6234B0` on ClientPlayer+0xC70.
  The server pushes received frames into its handler (`0x654302` / `0x64A95D`: the handler is the object's +0x30, the
  frames come from a queue at the object's +8). That the queued frames are the client's serialized EntryInputState,
  with every digital bit, is LIKELY: Fire, ChangeVehicle and every other digital EIA already work on the server.
- **Server to other clients.** The part's motion is replicated from the server's result. LIKELY, from the earlier
  note.

## 3. Holding a chosen EIA: where and how (CONFIRMED addresses)

**The client input frame, `0x81AC70`** (a member function of ClientPlayer taking the float time step, pops 4; called
from `0x81AE72` and `0x821AC5`):
1. Fills the EntryInputState at ClientPlayer+0xC74 from the input mapping (`0x7C6530`, mapping virtual slot +0x0C).
2. Calls the invert toggles at `0x81AD76` / `0x81AD8C`.
3. Calls **`0x7ED7A0`** at **`0x81ADA8`**: apply input restrictions. It is a member function of ClientPlayer with no
   stack arguments (plain `ret`) and has one caller. It clears analog EIAs 0..8 outside the mask at +0x158 and digital
   EIAs 11..42 outside the 64-bit mask at +0x160 / +0x164.
4. Calls `0x612D90`, then **`0x8ACB50`** with the controlled entity and the state (client-side apply / prediction; the
   entity comes from the weak pointer at ClientPlayer+0xC54, minus 4).
5. Calls **`0x6234B0`** on the handler at ClientPlayer+0xC70 with the state (the handler that feeds the network).

**Hook:** replace the `E8` call at **`0x81ADA8`** (rel32 to `0x7ED7A0`) with a call to a `GearInputHook` that receives
the ClientPlayer in ECX. The hook:
1. Calls `0x7ED7A0` on it.
2. Reads the toggle press from the raw state, if a key is mapped to the gear EIA (section 5).
3. Updates the latch.
4. Calls `0x612A00` on the state at ClientPlayer+0xC74 with the gear EIA and the latch.

It runs after the restrictions, so a vehicle's InputRestriction cannot clear the bit. Everything downstream — local
prediction, the handler push, the network and the server part update — sees the held EIA. `ClientPlayer+0xC74` is
the address to write each frame.

**Choice of EIA:** pick one the air mapping does not produce and that no vehicle or entry code reads.

- **What the code reads by constant** (tally of `push imm` before the getters):
  - 0, 1, 2, 4, 5, 6, 8, 13, 14, 15;
  - 16 to 25 (ChangeVehicle / ChangeEntry / SelectEntry0-7: the server switches seats on them);
  - 26, 27, 28, 30, 31, 37, 38, 42.
- **Never read that way:** 3, 7, 9 to 12, 29, 32 to 36, 39 to 41, 43 to 48.
- **Recommended: `EiaDynamicGadget2` (36).** It is digital and replicated, unmapped in BFBC2AirInputMapping, and the
  pilot holds no gadget (ShowSoldierWeaponInEntry false).
- **Fallbacks:** EiaStaticGadget (34), then EiaGrenadeLauncher (33).
- **Avoid:** HandBrake (an analog wheel brake) and 16 to 25 (seat changes).
- Check in a playtest that the seated soldier does not react to 36 (weapon InputAction data could reference it).

**Server-side alternative** (for bots, or if the client path fails): in a detour of `0x695ED0` before the
virtual slot +0x11C call, or at the top of `0x6EC9B0`, set the bit on the handler's current state (+0x1A0) with
`0x612A00`. The handler's current state is replaced every frame by `0x6234B0`, so write it after the push and before
the part walk. The local client's prediction would then not see the bit; the client follows the server only through
correction. Use this only for AI pilots.

## 4. Enforcing BF1943's four limits

BF1943's limits: PitchLimit 20, RollLimit 20, HeightLimit 60, SpeedLimit 35. Their semantics are OPEN; the likely
reading is that the gear may be raised only while |pitch| ≤ 20°, |roll| ≤ 20°, height ≥ 60 m and speed ≥ 35, and may be
lowered at any time.

- **Transform:** `0x610A20` (ECX = any Entity, returns a pointer to a matrix; rows right / up / forward / translation at
  +0x00 / +0x10 / +0x20 / +0x30). Pitch = asin(forward.y) and roll = atan2(right.y, up.y), both in degrees. CONFIRMED
  for the getter; the row order is LIKELY (Frostbite convention, as navsample uses the translation at +0x30).
- **Controlled vehicle on the client:** the weak pointer at ClientPlayer+0xC54 (the object it points to, minus 4). The
  blueprint test is the entity's +0x0C = VehicleEntityData, with NameSid at +0x210 ("Corsair" / the Zero's), as on the
  server (LIKELY on the client too).
- **Speed:** no velocity getter was traced. Use |Δtranslation| / dt between frames in the hook; dt is the float
  argument of `0x81AC70`. The unit of BF1943's 35 is OPEN; m/s fits a WW2 fighter's take-off speed, so 35 m/s is
  about 126 km/h.
- **Height above ground:** the AI physics holder's sphere cast `0x00B145C0`. It is used in navsample.cpp, on the holder
  at +0x130 of the AI manager (the pointer at 0x0189037C), and runs on the server thread. Cast straight down from a
  point about 3 m below the plane's origin, so the cast does not hit the plane itself, and use the hit's y. Thread
  safety from the client hook is OPEN. In offline OPFOR, server and client share the process but not the thread. A
  safer option is to cache the height from the server-side AI tick (`0x59E190`, already hooked) and read it in the
  client hook. Fallback: the height above the water plane, since the Pacific maps are mostly sea.

## 5. Implementation plan

**Data (bf1943_vehicles.py / dbxport):**
1. Change ENUM_NUMBERS for `('ChildRotationBodyData','RotationInput')` from `16 → 'EiaUndefined'` to
   **`16 → 'EiaDynamicGadget2'`**.
   - Only the planes' gear uses BF1943 16; check with a grep over the ported partitions.
   - The Corsair gets 14 parts and the Zero 6. The flight surfaces are unchanged.
   - Keep it a named constant (`GEAR_EIA`) shared with the DLL's documentation.
2. **Toggle key (optional, data side):** give the planes' pilot seat a clone of BFBC2AirInputMapping that adds
   `ConceptSelectInventoryItem3 → EiaDynamicGadget2` (or another concept that maps to Undefined today). The press then
   reaches the state, and the DLL turns it into a latch. ConceptChangeVehicle (E) must not be used: it is the exit.
   - The alternative is a DLL-only key (keyboard hook / input.cpp pad button) with no data change.

**DLL (new `gear.cpp`, wired like input.cpp):**
1. **Patch.** Patch the rel32 at `0x81ADA8` → `GearInputHook` (a naked thunk for the member call; ECX = ClientPlayer).
2. **Each frame in the hook:**
   - call `0x7ED7A0`;
   - take the state at ClientPlayer+0xC74;
   - the gear key is pressed when `0x6128F0` on the state for EIA 36 is above 0.5, with the rising edge taken against
     the hook's own previous value;
   - resolve the controlled entity and check that it is a Zero or a Corsair (one seat each, so seated means pilot);
   - on a rising edge: if the gear is down, raise it only when the four limits pass; if it is up, lower it;
   - write the latch with `0x612A00` on the state for EIA 36.
3. **Clearing the latch.**
   - On seat exit or vehicle change, clear it: the entity is no longer a plane.
   - On death or vehicle destruction, clear it.
   - Level load clears all.
   - The server already lowers the gear of an empty plane (the static empty handler).
4. **Pad.** An input.cpp virtual button (as IDB_Rtopleft / Rtopright) bound to the chosen concept.
5. **[debug] gear_probe=1.** Logs the latch, the four values and the level of EIA 36 (`0x6128F0`) on both the client
   state and the server handler's current state (ServerPlayer+0xC38, then +0x1A0), to prove the replication.

**Risks:**
- **Not tested in game.**
  - The bit's arrival on the server is LIKELY, not confirmed: the network serializer was not read.
  - The seated soldier's reaction to EIA 36 is unchecked.
- **Gear-up physics.** The gear-up collision shape is unchanged: Havok parts may still collide (the wheels' physics
  stays where it is). BFBC2 has no gear-up landing or damage logic.
- **The four conditions** are a reading of the data, not of BF1943's code.
- **AI pilots** never raise the gear (server-side write needed if wanted).
- **The Zero part count** (6 in the port, 8 in the earlier note) needs recounting.

## 6. Address list

| Address | What | Confidence |
|---|---|---|
| `0x798440` | member of the helper, taking the InputHandler, pops 4: reads RotationInput +0x38, gets the level, calls 0x798340 | CONFIRMED |
| `0x798340` | member of the helper, taking a float, pops 4: torque = f(level, ForceModifier); reset below threshold | CONFIRMED |
| `0x6E2160` | ServerChildComponent vtable `0x1425970` +0xEC: per-part input update (helper at +0x64) | CONFIRMED |
| `0x6CF110` | cdecl (node, handler, extra): part-tree walk calling component virtual slot +0xEC | CONFIRMED |
| `0x6EC9B0` | member of the entry (handler, two flags), pops 0xC: walks the entry's parent subtree; ToggleCamera / SnapView | CONFIRMED |
| `0x697B90` / `0x6B0780` | Vehicle / soldier vtable +0x11C: per-entry input update (index, handler) | CONFIRMED |
| `0x695ED0` | ServerControllableEntity: entry i → player+0xE8 → handler `0x531C30` → virtual slot +0x11C | CONFIRMED |
| `0x531C30` / `0x531C20` | ServerPlayer+0xC38 handler get / set | CONFIRMED |
| `0x156F840` | static empty input for unoccupied entries (data) | CONFIRMED |
| `0x61C3E0` / `0x61C400` / `0x61C500` | handler: level(eia) / pressed(eia) / state+0xA0 | CONFIRMED |
| `0x6128F0` / `0x612970` | state: level(eia) / isDown(eia) | CONFIRMED |
| `0x612A00` | state: set(eia, on / off), pops 8 | CONFIRMED |
| `0x6234B0` | handler: push frame (swap cur/prev at +0x1A0/+0x1A4, copy, hold timers) | CONFIRMED |
| `0x81AC70` | client input frame (ClientPlayer: +0xC74 state, +0xC70 handler, +0xC54 controlled entity) | CONFIRMED |
| `0x81ADA8` | the call to 0x7ED7A0 (restrictions), inside 0x81AC70: **hook site** | CONFIRMED |
| `0x7ED7A0` | apply input restrictions (masks +0x158, +0x160/+0x164) | CONFIRMED |
| `0x8ACB50` | client apply of the state to the controlled entity | LIKELY |
| `0x654302` / `0x64A95D` | server: push queued (received) frames into the player handler (instructions inside 0x654260 / 0x64A900) | LIKELY |
| `0x610A20` | entity transform matrix (translation +0x30) | CONFIRMED |
| `0x00B145C0` | sphere cast on the AI physics holder (AI manager at 0x0189037C, holder at +0x130; navsample.cpp) | CONFIRMED (existing use) |
| `0x79E840` | moving-body helper init (MovingBody at ChildComponentData +0xF4) | CONFIRMED |
