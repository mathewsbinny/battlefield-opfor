# WW2 (Pacific War): repair stations, landing gear, boat release, horn, air raid

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 9 sites: 7 keep, 2 fix.

The BF1943 gameplay sites (MOD-WW2-1): the client input frame's restriction call (0x81ADA8: landing gear, boat
release, tank horn, the air-raid bunker), the damage-area trigger redirect (0x7283CB, repair stations), the spawner
update slot (0x1429784, the landing craft's cradle), the per-frame ground probe (0x59E190), the multikill call-out,
and the air raid's type map and minimap selector.

**HK0's findings.** The mechanics are right: both call redirects compute the right rel32 and match their callee's
convention; the spawner slot is checked to hold 0x72BCA0 before it is written. But none of the game-memory reads in
the input-frame and ground-probe handlers is fault-guarded (OPFOR wraps them in `__try`; the host has
`levelfix::seh` for this), and a null NameSid on the controlled entity returns before the air-raid bunker's tick.
OPFOR's `[gamemode]` switches (tank_horn, landing_gear, boat_release, repair_stations) and key settings are gone; the
keys are fixed to H and G. Air-raid fidelity gaps (both OPFOR and bfo): the TimeToLive message is never posted, the
stop-watching action is ignored, three facts BF1943 reads are assumed true, and ScorePartComponentData's Score is
never awarded.

## Hooks DC0 shows we need but do not have

- **probe.missing.probe_table** 0x00918D70 0x0056A890 0x0056A6D0 0x00557150 0x00565450 0x00DBC440 0x00DBA466 0x00DBA4DE 0x00753540 0x00929C40 0x007D6BF0 0x007D26C0 0x00574FB0 0x005B33C0 0x005AF5F0 0x010074E0 0x01046AA0 0x005418B0 0x0095E680 0x00F1B980 0x0059E190(probe) 0x010B1C1E 0x010B2467 0x0107F620 0x010A22D0 0x0105EEE4 0x0105F278 0x0105F2C8 0x0105F2EE 0x0105F335 0x00F093E2 0x00F01250 0x00F09680 0x01086CE0 0x01086DA3 0x01086E26 0x01086E32 0x00F20AD2: not needed as a fixed table; port on demand as individual [debug] hooks when a research round needs one (session / join states are better read from the session object)
- **probe.missing.navgen** 0x00F025EF (byte) 0x00EAA920 0x00E955D0 0x014A83A8 (slot) 0x00F299A0 (call): port if the in-engine path-data generator is still a NavKit parity oracle; otherwise not needed
- **probe.missing.navquery** 0x01894718 (Kynapse manager) 0x01B9C654 (CPathFinder class); observers on 0x005958F0 / 0x0059E190 / 0x0107FE80: not needed for play; port only with the AI toolkit's parity work
- **probe.missing.navsample** 0x00B0D370 (hook) 0x00B145C0 / 0x00B14640 (casts) via [0x0189037C]+0x130: not needed for play; port with the AI toolkit if sampling ground truth is still wanted
- **probe.missing.capture_probe** none (hardware breakpoints): not needed; fix the probes.rs doc comment
- **ww2.missing.ini_switches** n/a: port the switches (MOD-WW2-1's Gate column documents them); default on as OPFOR

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`ww2.bf1943.restrict_call`](#ww2-bf1943-restrict_call) | 0x0081ADA8 | call_redirect | all | **fix** -> fixed (HK1a) | 4 |
| [`ww2.bf1943.spawner_update_slot`](#ww2-bf1943-spawner_update_slot) | 0x01429784 | vtable_slot | all | **keep** | 2 |
| [`ww2.bf1943.repair_handler`](#ww2-bf1943-repair_handler) | 0x00729C90 | detour | all | **keep** | 2 |
| [`ww2.bf1943.repair_area_call`](#ww2-bf1943-repair_area_call) | 0x007283CB | call_redirect | all | **keep** | 1 |
| [`ww2.bf1943.ai_update`](#ww2-bf1943-ai_update) | 0x0059E190 | detour | all | **fix** -> fixed (HK1a) | 2 |
| [`ww2.bf1943.engine_calls`](#ww2-bf1943-engine_calls) | 0x00612A00 | engine_call | all | **keep** | 1 |
| [`ww2.airraid.type_map_build`](#ww2-airraid-type_map_build) | 0x004872C0 | detour | all | **keep** | 3 |
| [`ww2.airraid.minimap_selector`](#ww2-airraid-minimap_selector) | 0x0090A920 | detour | all | **keep** | 2 |
| [`ww2.voprobe.vo_raise`](#ww2-voprobe-vo_raise) | 0x00637770 | detour | dev | **keep** | 1 |

## Trail, site by site

<a id="ww2-bf1943-restrict_call"></a>

### `ww2.bf1943.restrict_call`: 0x0081ADA8 (call_redirect)

**What it is.** After BFBC2's input restrictions run, sets the WW2 entry inputs of the local player's vehicle: tank horn (EIA 35 on H, Sherman / Chi-Ha), landing gear (EIA 36 on G, Corsair / Zero), LCVP throttle release request, air-raid bunker auto-fire (EIA 8).

- **Site:** in DC0's function 0x0081AC70, 491 bytes, +0x138; E8 F3 29 FD FF (call 0x007ED7A0); patch: E8 <rel32 = detour_restrict_input - 0x0081ADAD>.
- **Gate:** always installed; acts only when the Pacific War era is active (is_pacific_active) (era `all`).
- **Convention:** callee 0x7ED7A0 is thiscall(ecx = ClientPlayer), no stack args, plain ret (checked: ret at 0x7ED828); the detour is fastcall(ecx, edx) with no stack args and returns with plain ret - matches.
- **What it must preserve:** ebx/esi/edi/ebp (Rust preserves them); the caller reloads ecx at 0x81ADAD and uses no eax/edx from the call - yes
- **Callers and reach:** the client input frame 0x81AC70 (2 callers per DC0: 0x81AE60, 0x8219E0); the redirect only changes this one call site
- **Why it exists:** root cause **engine**: BFBC2 has no CarHornComponent / LandingGearEntryComponent input logic; the ported parts read dynamic-gadget inputs the client must set after the restriction mask
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`), MOD-IN-1 (`<suite>/spec/engine/module.md`), MOD-CNT-1 (`<suite>/spec/engine/module.md`), SET-GS-4 (`<suite>/spec/engine/settings.md`); static: 0x81ADA8 holds E8 F3 29 FD FF, target 0x7ED7A0 ends with pop edi; pop esi; ret; 0x81ADAD reloads ecx from [0x1571370]; MOD-WW2-1 table row (0x81ADA8, MOD-IN-1).
- **OPFOR:** src/dll/inputframe.cpp (same address, same bytes, same rel32 construction) + horn.cpp / gear.cpp / boatrelease.cpp handlers: same behaviour, differs in robustness and configuration (see issues)
- **Risks and defects found by HK0:**
  - Game-memory reads (player+0xC68 entity, entity+0x0C data, data+0x210 NameSid string, data+0x208 HUD type) are unguarded; OPFOR wraps each in __try / GuardEnter, and the host already has levelfix::seh for the same purpose - a dangling vehicle pointer during a vehicle's destruction crashes the client thread.
  - When the controlled entity has no readable NameSid (controlled_entity_sid returns None) the whole handler returns before the bunker auto-fire tick, so a bunker whose data has a null NameSid would never auto-fire; OPFOR's bunker handler reads the HUD type independently of the NameSid.
  - OPFOR's ini switches are gone: [gamemode] tank_horn / landing_gear / boat_release / repair_stations and [input] horn_key / gear_key - the keys are hard-coded H and G and nothing can be turned off.
  - Ground-probe request is not cleared when the handler returns early (no entity / no sid), so the server keeps casting at the last plane position until the player next controls a non-plane entity (harmless cost, stale telemetry).
- **How it is verified:** static byte/rel32 check done; live: Iwo Jima / Wake - H in a Sherman logs, G in a Corsair at speed logs gear UP, LCVP drops on W, bunker fires 5 s after seating; HK1a: static: no raw game-memory dereference left in bf1943.rs (rd / rd_ptr / guarded / name_sid); live L1 (BF1943 Wake / Iwo Jima): horn, gear, LCVP and bunker log as before, and no CRASH line when a controlled vehicle is destroyed
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1a):** fixed (HK1a).
- **History:** added 2026-11-26 68d3323 (initial workspace port); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: every read (player +0xC74 state, +0xC68 entity, +0x0C data, +0x210 NameSid, +0x208 HUD type, the throttle) goes through levelfix::seh (bf1943::rd / rd_ptr / name_sid, printable NameSid only) and SetEntryInput (0x612A00) and the transform (0x610A20) run guarded; a missing NameSid no longer skips the bunker tick; no controlled entity clears the plane state and the ground-probe request.
- **Code:** `crates/opfor-host/src/bf1943.rs:602`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.bf1943.restrict_call`.

<a id="ww2-bf1943-spawner_update_slot"></a>

### `ww2.bf1943.spawner_update_slot`: 0x01429784 (vtable_slot)

**What it is.** BF1943 LCVP cradle release: the spawner standing at the requesting boat's position raises OnOccupantInputTriggered (0x1002950) on itself.

- **Site:** the slot must hold 0x0072BCA0; A0 BC 72 00 (0x0072BCA0, ServerVehicleSpawnEntity vtable 0x14296D0 slot 45); patch: address of detour_spawner_update (written only when the slot holds 0x72BCA0).
- **Gate:** always installed; only acts when a client LCVP request is pending (set only in Pacific War) (era `all`).
- **Convention:** thiscall(ecx = spawner, const float* dt), ret 4 (checked at 0x72BCF9); detour fastcall(ecx, edx, dt) pops 4 - matches.
- **What it must preserve:** calls 0x72BCA0 first, then the release logic - yes
- **Callers and reach:** virtual: the server's per-frame entity update via vtable 0x14296D0 (the only reference to 0x72BCA0 in the image is this slot)
- **Why it exists:** root cause **engine**: BFBC2's VehicleStateTrigger has no input check, so BF1943's EIAThrottle trigger cannot be expressed in data
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`); static: dword at 0x1429784 = 0x0072BCA0; 0x72BCA0 ret 4; 0x1002950 ret 0xC (raise(hash, 0, 1)).
- **OPFOR:** src/dll/boatrelease.cpp: same slot, same 0x72BCA0 pre-check (answer: yes, ours checks the slot holds 0x72BCA0 before writing, bf1943.rs:615), same match radius 4 m and 2 s request window; differs: no [gamemode] boat_release switch, no log when a request expires, write via write_code (VirtualProtect RWX then restore) instead of OPFOR's data PatchWrite
- **Risks and defects found by HK0:**
  - Unguarded engine calls (transform 0x610A20 on the spawner, raise 0x1002950); OPFOR guards both with __try.
  - No ini switch (OPFOR [gamemode] boat_release).
- **How it is verified:** static done; live: Iwo Jima carrier LCVP drops on throttle, log 'LCVP spawner raised OnOccupantInputTriggered'; HK1a: static: no raw game-memory dereference left in bf1943.rs (rd / rd_ptr / guarded / name_sid); live L1 (BF1943 Wake / Iwo Jima): horn, gear, LCVP and bunker log as before, and no CRASH line when a controlled vehicle is destroyed
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the spawner's transform (0x610A20) and the raise (0x1002950) run under levelfix::seh; a faulted raise is logged.
- **Code:** `crates/opfor-host/src/bf1943.rs:614`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.bf1943.spawner_update_slot`.

<a id="ww2-bf1943-repair_handler"></a>

### `ww2.bf1943.repair_handler`: 0x00729C90 (detour)

**What it is.** Keeps the per-station team (Team1/Team2/TeamNeutral) and Allow:<NameSid> events the level sends a repair station; reset on DamageArea.

- **Site:** in DC0's function 0x00729C90 (ServerDamageAreaTriggerEntity event handler (DC0 class name only)), 225 bytes, at its start; original `56 57 8B 7C 24 0C`; patch: E9 <rel32 to detour_repair_handler> + 1 x 90.
- **Gate:** always installed; records only when Pacific War is active and the trigger's DamagePerSecond (data+0x94) < 0 (era `all`).
- **Convention:** thiscall(ecx = trigger, event*), ret 4 (checked: ret 4 at 0x729D51/62/71); detour fastcall(ecx, edx, event) - matches; trampoline bytes have no relative branch.
- **What it must preserve:** records the event then calls the trampoline with the same args - yes
- **Callers and reach:** 0 direct callers per DC0; referenced only by the ServerDamageAreaTriggerEntity vtable entry at 0x14285F0
- **Why it exists:** root cause **engine**: BFBC2's DamageAreaTriggerEntityData has no team or allowed-vehicle fields; the data cannot say them
- **A better hook:** vtable slot 0x14285F0 (the only reference to 0x729C90): a slot write with a 'holds 0x729C90' check would avoid the trampoline; equivalent in effect
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`); static: prologue push esi; push edi; mov edi,[esp+0C]; vtable reference 0x14285F0 -> 0x729C90; MOD-WW2-1 row 1.
- **OPFOR:** src/dll/repair.cpp: same address, bytes, hash rule and 8-entry allowed list; differs: ours additionally requires is_pacific_active, no log lines, no [gamemode] repair_stations switch
- **Risks and defects found by HK0:**
  - Event read (event+0x0C) and station_dps reads are unguarded (OPFOR uses __try); low risk since the engine passes live objects.
  - STATIONS map is keyed by trigger address and never cleared between levels; a reused address inherits a stale team until its DamageArea reset event (OPFOR has the same behaviour).
- **How it is verified:** static done; live: Wake airfield - a plane of the owning team repairs, an enemy plane does not (log lines would help: add OPFOR's 40-line limited log); HK1a: static: no raw game-memory dereference left in bf1943.rs (rd / rd_ptr / guarded / name_sid); live L1 (BF1943 Wake / Iwo Jima): horn, gear, LCVP and bunker log as before, and no CRASH line when a controlled vehicle is destroyed
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the event hash (+0x0C) and station_dps (+0x0C, +0x94) are read under levelfix::seh.
- **Code:** `crates/opfor-host/src/bf1943.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.bf1943.repair_handler`.

<a id="ww2-bf1943-repair_area_call"></a>

### `ww2.bf1943.repair_area_call`: 0x007283CB (call_redirect)

**What it is.** Wraps the area test so a repair station says no to a vehicle of the wrong team or not in its allowed list.

- **Site:** in DC0's function 0x00728260, 747 bytes, +0x16B; E8 80 8B FB FF (call 0x006E0F50); patch: E8 <rel32 = thunk - 0x007283D0>; thunk: push [esp+20h]; push esi; push [esp+10h]; push [esp+10h]; mov eax, station_area_test; call eax; add esp,10h; ret.
- **Gate:** always installed; filters only Pacific War triggers with DamagePerSecond < 0 (era `all`).
- **Convention:** callee 0x6E0F50 is cdecl bool(pos, area), plain ret, caller cleans (add esp,8 at 0x7283D0) - the thunk is cdecl with plain ret and returns the bool in al - matches. At the call: [esp+4] pos, [esp+8] area, esi = vehicle entity, [esp+20h] = the trigger saved by 0x728260 at [esp+14h] (0x72827C) before the two pushes.
- **What it must preserve:** eax clobbered (return value anyway), ecx/edx caller-saved; esi/edi/ebx/ebp preserved by Rust - yes
- **Callers and reach:** 0x728260 (the damage-area apply loop) is called by 0x729BE0 (per-frame update) and 0x729C90
- **Why it exists:** root cause **engine**: as the handler: team and allowed vehicles are not expressible in BFBC2's damage-area data
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`), MOD-CNT-1 (`<suite>/spec/engine/module.md`); static: 0x7283C9 push ecx; push eax; call; 0x7283D0 add esp,8; test al,al; 0x72827C mov [esp+14h], edi (this).
- **OPFOR:** src/dll/repair.cpp AreaTestThunk: same stack offsets and argument order; ours loads the target with mov eax + call eax instead of a direct call - equivalent
- **Risks and defects found by HK0:**
  - station_area_test reads entity+0x40 team and the NameSid string unguarded (OPFOR VehicleInfo is __try-guarded and filters non-printable characters).
- **How it is verified:** static done; live: as ww2.bf1943.repair_handler; HK1a: static: no raw game-memory dereference left in bf1943.rs (rd / rd_ptr / guarded / name_sid); live L1 (BF1943 Wake / Iwo Jima): horn, gear, LCVP and bunker log as before, and no CRASH line when a controlled vehicle is destroyed
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: station_area_test reads the team (+0x40) and the NameSid under levelfix::seh (printable only); an unreadable team keeps the stock answer.
- **Code:** `crates/opfor-host/src/bf1943.rs:624`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.bf1943.repair_area_call`.

<a id="ww2-bf1943-ai_update"></a>

### `ww2.bf1943.ai_update`: 0x0059E190 (detour)

**What it is.** Server-thread sphere cast straight down (0xB145C0 via [0x189037C]+0x130) for the landing gear's 60 m height limit.

- **Site:** in DC0's function 0x0059E190 (AI_per_frame_update), 180 bytes, at its start; original `56 8B F1 80 7E 18 00`; patch: E9 <rel32 to detour_ai_update> + 2 x 90.
- **Gate:** always installed; casts only while the client asks for a height (a Corsair / Zero is controlled) (era `all`).
- **Convention:** thiscall(ecx = AI system, dt), ret 4 (checked 0x59E241); detour fastcall(ecx, edx, u32) - matches; trampoline bytes have no relative branch (the jne follows at 0x59E197).
- **What it must preserve:** original first, then the probe - yes
- **Callers and reach:** 1 caller per DC0: 0x53ECE0 (server frame)
- **Why it exists:** root cause **engine**: physics queries belong to the server thread; the client input frame cannot cast
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`), BOT-CTL-5 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-2 (`<suite>/spec/engine/bot_ai.md`); static: prologue push esi; mov esi,ecx; cmp byte [esi+18h],0; 0xB145C0 physics_query_ray_cast ret 0x18 (6 stack args) matches SphereCastFn.
- **OPFOR:** src/dll/gear.cpp: same address, bytes, cast arguments (start 3 m below, radius 0.05, length 1600, 0.5 s freshness); differs: OPFOR guards the cast with __try and logs a fault / missing helper once, and falls back to a probe observer when [debug] probes holds the address (bfo has no generic probe table, so no conflict today)
- **Risks and defects found by HK0:**
  - The sphere cast and the [0x189037C]+0x130 holder reads are unguarded; OPFOR wraps them in __try because the helper can be torn down during level unload - a fault here kills the server thread.
  - Relies on the AI update running every frame; on a level with AI inactive the gear has no height limit (same as OPFOR, which documents it).
- **How it is verified:** static done; live: Corsair below 60 m refuses gear up, above it accepts; HK1a: static: no raw game-memory dereference left in bf1943.rs (rd / rd_ptr / guarded / name_sid); live L1 (BF1943 Wake / Iwo Jima): horn, gear, LCVP and bunker log as before, and no CRASH line when a controlled vehicle is destroyed
- **Verdict (HK0):** **fix**, confidence medium.
- **Status (HK1a):** fixed (HK1a).
- **History:** added 2026-11-26 68d3323; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the [0x189037C] +0x130 holder reads and the sphere cast 0xB145C0 run under levelfix::seh; a faulted cast is logged once and ends the probe step.
- **Code:** `crates/opfor-host/src/bf1943.rs:672`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.bf1943.ai_update`.

<a id="ww2-bf1943-engine_calls"></a>

### `ww2.bf1943.engine_calls`: 0x00612A00 (engine_call)

**What it is.** Engine functions the WW2 hooks call: entry-input setter, entity transform, event raise, physics sphere cast, damage-area test.

- **Site:** in DC0's function 0x00612A00, 140 bytes, at its start.
- **Gate:** as the hooks (era `all`).
- **Convention:** 0x612A00 thiscall(state, eia, on) ret 8; 0x610A20 thiscall(entity) -> matrix, plain ret; 0x1002950 thiscall(entity, hash, 0, 1) ret 0xC; 0xB145C0 thiscall(holder, start, dir, radius, length, hitPos, hitNormal) ret 0x18; 0x6E0F50 cdecl(pos, area) - all match the Rust fn types.
- **What it must preserve:** n/a
- **Callers and reach:** called from detour_restrict_input, detour_spawner_update, detour_ai_update, station_area_test
- **Why it exists:** root cause **n/a**: n/a
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`); ret immediates read from the exe: 0x612A00 ret 8, 0x1002950 ret 0xC, 0xB145C0 ret 0x18, 0x610A20 ret.
- **OPFOR:** same addresses in inputframe.cpp / gear.cpp / boatrelease.cpp / repair.cpp
- **Risks and defects found by HK0:**
  - DC0 names 0x612A00 'spec_any_direct_AI' - misleading for the entry-input setter; worth a DC0 rename (not a code bug).
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/bf1943.rs:19-49`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.bf1943.engine_calls`.

<a id="ww2-airraid-type_map_build"></a>

### `ww2.airraid.type_map_build`: 0x004872C0 (detour)

**What it is.** Registers BF1943-only classes TeamVehicleProjectileEntityData (+ server creator with spawn slot 58 / update slot 43 replaced), AirRaidEffectsData and ScorePartComponentData (+ server and client part creators) before the type-name map and isKindOf ranges are built.

- **Site:** in DC0's function 0x004872C0, 208 bytes, at its start; original `55 8B EC 83 E4 F8 83 EC 2C`; patch: E9 <rel32 to detour_type_map_build> + 4 x 90.
- **Gate:** always (every era; the classes are inert unless a level names them) (era `all`).
- **Convention:** no register or stack arguments (ecx is loaded before use at 0x4872EF; ebx/esi/edi saved), plain ret; detour extern C fn() -> i32 - matches; trampoline bytes have no relative branch.
- **What it must preserve:** registers the three classes once, then runs the original - yes
- **Callers and reach:** 1 caller per DC0: 0x56EDE0 (start-up)
- **Why it exists:** root cause **engine**: BFBC2 has no class for BF1943's air raid; a level naming an unknown class does not load
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`); static: 0x4872C0 body reads only globals 0x154C434 / 0x14F2638; 0x723E80 ret 0x2C (11 args) matches SpawnFn, 0x711460 ret 4, 0x7137B0 ret 8, 0x500880 ret 0x10, 0x71C790 / 0x8B6A60 ret 4, 0x5725E0 ret 8, 0x56D480 ret 4.
- **OPFOR:** OPFOR branch ww2/air-raid (not merged to OPFOR main) src/dll/airraid.cpp InstallAirRaidEarly: same address, bytes, class records, offsets, vtable copies and the 0x711460 / 0x723E80 slot pre-check; the projectile lifecycle (update / spawn / release listener) is a line-for-line port of airraid_rules Step
- **Risks and defects found by HK0:**
  - No spec rule cites 0x4872C0 or the air-raid lifecycle (decomp --info lists none); the address facts live only in airraid.rs / the OPFOR branch comments.
  - BF1943 fidelity gaps shared with the OPFOR branch: the TimeToLive message (0x13 kind 0x10) is never posted, kStopWatching is not acted on, and ownerHasSoldier / vehicleAlive / vehicleUnspawnable are assumed true instead of read; ScorePartComponentData's Score is registered but nothing awards it (BF1943 0x822EC090 behaviour not hooked).
  - LIVE_SLOTS / CARRIER_SLOTS are static mut touched from the server update and the message listener without a lock (same as OPFOR).
- **How it is verified:** static done; live: Wake air raid - bunker fires, bombers spawn for the shooter's team, shooter exits 8 s after the last release; log 'registered ... (ok=true)'
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/airraid.rs:921`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.airraid.type_map_build`.

<a id="ww2-airraid-minimap_selector"></a>

### `ww2.airraid.minimap_selector`: 0x0090A920 (detour)

**What it is.** BF1943 minimap icons for the raid bombers (UAV groups 0x76+, always visible) and bunker (Airplane groups 0x7C+).

- **Site:** in DC0's function 0x0090A920, 743 bytes, at its start; original `51 53 8B 5C 24 0C`; patch: E9 <rel32 to detour_minimap_selector> + 1 x 90.
- **Gate:** always installed; overrides only on Pacific War for HUD types 6 (bombers) and 7 (bunker) (era `all`).
- **Convention:** thiscall(ecx = hud, entity, int* icon, bool* a3, bool* a4) returning bool in al, ret 0x10 (checked); detour fastcall with 4 stack args - matches; team test 0x8FF9E0 thiscall with 5 stack args ret 0x14 - matches.
- **What it must preserve:** falls through to the trampoline for other types - yes
- **Callers and reach:** 1 caller per DC0: 0x938B30 (the minimap's vehicle list)
- **Why it exists:** root cause **engine**: BFBC2's selector gives type 7 one StationaryUAV icon and draws enemy bombers only when spotted
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`); static: stock selector already compares type 9/4/5/7 at 0x90A948..0x90A993; ret 0x10 at every exit.
- **OPFOR:** OPFOR branch ww2/air-raid airraid.cpp MinimapSelectorDetour: same (address, bytes, team-test argument order, icon arithmetic, a3/a4 for type 6)
- **Risks and defects found by HK0:**
  - No spec rule cites 0x90A920 / 0x8FF9E0.
  - The entity's data-slot virtual call and +0x208 read are unguarded (same as OPFOR).
- **How it is verified:** static done; live: Wake minimap shows the bunker and bombers with BF1943 art; HK1a: static: no raw game-memory dereference left in bf1943.rs (rd / rd_ptr / guarded / name_sid); live L1 (BF1943 Wake / Iwo Jima): horn, gear, LCVP and bunker log as before, and no CRASH line when a controlled vehicle is destroyed
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the entity's data-slot call and the +0x208 HUD type read run under levelfix::seh; a fault falls through to DICE's selector.
- **Code:** `crates/opfor-host/src/airraid.rs:933`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.airraid.minimap_selector`.

<a id="ww2-voprobe-vo_raise"></a>

### `ww2.voprobe.vo_raise`: 0x00637770 (detour)

**What it is.** BF1943 multikill call-out: after [vo] multikill_count (3) client-side ETSoldierKilled raises by one inflictor within multikill_window_ms (5000), raises ETGold, which only the WW2 trigger sets answer.

- **Site:** in DC0's function 0x00637770, 878 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to detour_raise> + 1 x 90.
- **Gate:** always (multikill carrier); the probe log only with [debug] vo_probe (era `dev`).
- **Convention:** thiscall(ecx = VO system, type, inflictor, victim, const float* pos, mode), ret 0x14 (checked); detour fastcall with 5 stack args - matches; trampoline has no relative branch.
- **What it must preserve:** original first, then an extra ETGold (40) raise - yes
- **Callers and reach:** 13 callers per DC0 (AI forwarder 0x57D380, kill scoring 0x86C070, round end 0x67E3F0, capture point 0x8C7190, ticket counter 0x8E9AF0, the client kill raise in 0x800F47 at 0x8012C3 ...)
- **Why it exists:** root cause **engine**: BFBC2 has no multikill VO event
- **A better hook:** the call site 0x8012C3 (redirect one call) would scope it exactly to the client kill raise instead of every VO event
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`), SND-EVT-2 (`<suite>/spec/engine/audio.md`); static: 'push 0x11' raise only at 0x8012C3 (mov ecx,[eax+30h] after call 0x7FF060 which returns 0x15713D8); audio.md: server [0x1566B6C], client [0x1571408].
- **OPFOR:** src/dll/voprobe.cpp RaiseDetour: same address and bytes; differs in how the client kill raise is recognised - OPFOR tests the return address 0x8012C8, ours tests vo == [0x1571408]; the only immediate 'push 0x11' raise is at 0x8012C3 and its VO pointer is [0x15713D8 singleton]+0x30 = 0x1571408, so equivalent today, but ours would also count a type-0x11 raise passed in a register to the client system
- **Risks and defects found by HK0:**
  - Fires on every era (no Pacific check) - harmless since stock trigger sets do not answer ETGold, same as OPFOR.
- **How it is verified:** static done; live: 3 kills in 5 s on Wake plays BF1943's multikill line, log 'vo: multikill call-out raised'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/voprobe.rs:222`. **Table record:** `<suite>/spec/engine/patch_sites/ww2.toml`, id `ww2.voprobe.vo_raise`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/ww2.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
