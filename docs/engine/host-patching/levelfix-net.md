# Level-fix guards: network, ghosts, entities and components (net.rs)

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 32 sites: 28 retire, 4 fix.

The level-fix guards are installed once at host start from the start era (`levelfix::install(initial_mode)`). See
[levelfix.md](levelfix.md) for what the family is, the root-cause classes and the retirement plan.

`levelfix/net.rs` holds 32 BFBC1-only guards on the ghost bitstream, entity and component set-up (weapons, rotors,
wheels, vehicles, firing effects, soldiers, a spawner template).

**Root causes (HK0).** Nearly all are BFBC1 component data with null references, including 0x71DEC0 where the data
classes have no BFBC2 factory (SCR-EVT-3); the fix is the BFBC1 DBX conversion. Bugs: 0xBEDF50 reports a packet as
fine when its bits do not match, so every later ghost in it decodes from the wrong bits; the ghost-write guards
0x69F302 / 0x69F256 write 4 or 6 zero bits whose counts come from comments, not from the readers; 0x6F1894 can store
0x170 as a pointer; 0x832938 leaks; 0x72BA21 reports a failed spawn as a success. 0x78EDA0 is in no DC0 function and
nothing calls or points to it: probably unreachable.

## Hooks DC0 shows we need but do not have

- **OPFOR's per-draw texture binding report (srvcheck_rules.h: program guid, empty slots, the texture each parameter block names)** PS_BIND / VS_BIND entries: the only trace from a 0xFFFFFFFF slot to the shader DB entry and texture that cause it; the Rust guard empties slots silently
- **Null checks on the sibling getters 0x6CDD60 (+0x80) and 0x6CDD70 (+0x8C) and the forwarder 0x78EDC0 (vfunc 0x84)** same null chains as ENT_GET_*_GUARD / ENT_COMP14_GUARD: only if the converter fix is not made: the same data faults one call later
- **A default-texture substitution for the unresolved texture handle 0xFFFFFFFF** where parameter-block texture records become state-cache slots (OPFOR notes 0x9B5CA0): narrower and cheaper than scanning every bound view per draw
- **A hit counter / one log line per guard** all net / trie / render guards: the retire rule (zero hits after the converter fix) needs counts; most guards are silent

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`lf.net.client_ref_obj_fact`](#lf-net-client_ref_obj_fact) | 0x0082E515 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.client_tick_guard`](#lf-net-client_tick_guard) | 0x007B44A7 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.client_mesh_guard`](#lf-net-client_mesh_guard) | 0x007EA79E | guard | bfbc1 | **retire** | 1 |
| [`lf.net.ent_parent_guard`](#lf-net-ent_parent_guard) | 0x006F1894 | guard | bfbc1 | **fix** | 2 |
| [`lf.net.ent_walk_guard`](#lf-net-ent_walk_guard) | 0x006EF52D | guard | bfbc1 | **retire** | 1 |
| [`lf.net.ent_owner_guard`](#lf-net-ent_owner_guard) | 0x006DD5A9 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_get_float90_guard`](#lf-net-ent_get_float90_guard) | 0x006CDD80 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.ent_get_u32_4c_guard`](#lf-net-ent_get_u32_4c_guard) | 0x006CDD50 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.spawn_ent_null_guard`](#lf-net-spawn_ent_null_guard) | 0x0071DEC0 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.ent_flags_null_guard`](#lf-net-ent_flags_null_guard) | 0x008BC1AA | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_flags2_null_guard`](#lf-net-ent_flags2_null_guard) | 0x008AC1B4 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.ent_data_null_guard`](#lf-net-ent_data_null_guard) | 0x0082CE96 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_comp2c_null_guard`](#lf-net-ent_comp2c_null_guard) | 0x0068D2E0 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_comp3c_null_guard`](#lf-net-ent_comp3c_null_guard) | 0x007BEE91 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_upd_data_guard`](#lf-net-ent_upd_data_guard) | 0x006E6D20 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.client_ent_f10_guard`](#lf-net-client_ent_f10_guard) | 0x00832938 | guard | bfbc1 | **fix** | 1 |
| [`lf.net.ent_tick2c_null_guard`](#lf-net-ent_tick2c_null_guard) | 0x006B8BD0 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.client_ent_f10b_guard`](#lf-net-client_ent_f10b_guard) | 0x008329D6 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_comp08_guard`](#lf-net-ent_comp08_guard) | 0x0078F3C1 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.ent_comp08_b_guard`](#lf-net-ent_comp08_b_guard) | 0x007993BA | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_comp08_c_guard`](#lf-net-ent_comp08_c_guard) | 0x007A088F | guard | bfbc1 | **retire** | 0 |
| [`lf.net.client_ent3c_guard`](#lf-net-client_ent3c_guard) | 0x007D0952 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.client_ent04_guard`](#lf-net-client_ent04_guard) | 0x0081D056 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.client_ent3c_b_guard`](#lf-net-client_ent3c_b_guard) | 0x007D4A6C | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_comp3c_b_guard`](#lf-net-ent_comp3c_b_guard) | 0x007BEF04 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.ent_comp3c_c_guard`](#lf-net-ent_comp3c_c_guard) | 0x007E0255 | guard | bfbc1 | **retire** | 0 |
| [`lf.net.sp_ent_edi3c_guard`](#lf-net-sp_ent_edi3c_guard) | 0x0072BA21 | guard | bfbc1 | **fix** | 1 |
| [`lf.net.sp_69f302_guard`](#lf-net-sp_69f302_guard) | 0x0069F302 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.sp_69f256_guard`](#lf-net-sp_69f256_guard) | 0x0069F256 | guard | bfbc1 | **retire** | 1 |
| [`lf.net.sp_packet_proc`](#lf-net-sp_packet_proc) | 0x00BEDF50 | detour | bfbc1 | **fix** | 2 |
| [`lf.net.ent_comp14_guard`](#lf-net-ent_comp14_guard) | 0x0078EDA0 | guard | bfbc1 | **retire** -> retired (HK1b) | 3 |
| [`lf.net.ent_comp14_b_guard`](#lf-net-ent_comp14_b_guard) | 0x0078FA0D | guard | bfbc1 | **retire** | 1 |

## Trail, site by site

<a id="lf-net-client_ref_obj_fact"></a>

### `lf.net.client_ref_obj_fact`: 0x0082E515 (guard)

**What it is.** Client entity factory: a ReferenceObjectData whose blueprint field (+0x78) is null makes the factory return null instead of reading [null+0x50].

- **Site:** in DC0's function 0x0082E4E0, 2703 bytes, +0x35; original `8B 43 78 8B 48 50`; patch: E9 <rel32 to client_ref_obj_fact_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (ebp frame; ebx = ReferenceObjectData being created, edi = 0).
- **What it must preserve:** yes: re-does both loads; skip 0x82E53F is DICE's own "return null" epilogue (xor eax / pops / ret 0x14) at the same stack depth
- **Callers and reach:** 2 (0x82E3E0, 0x82EF70): the client entity factory for ReferenceObjectData
- **Why it exists:** root cause **data**: The factory reads the blueprint at +0x78 unchecked after the isKindOf test at 0x82E50C; DICE's data always sets it. A converted ReferenceObjectData with an unresolved Blueprint reference gives null.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve every ReferenceObjectData.Blueprint or drop the object (REF-RES rules); a check that no converted ReferenceObjectData has a null Blueprint
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [ebx + 0x78] / mov ecx, dword ptr [eax + 0x50]; DC0: containing function 0x0082E4E0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - No log of which object had no blueprint, so the data fault stays hidden.
- **How it is verified:** static: done (stack depth and skip target checked); live: run a BFBC1 level with the guard counting hits, then with the converter fix and zero hits; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:931`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_ref_obj_fact`.

<a id="lf-net-client_tick_guard"></a>

### `lf.net.client_tick_guard`: 0x007B44A7 (guard)

**What it is.** Part component tick: a null sub-object at +0x10 skips one virtual notify instead of crashing.

- **Site:** in DC0's function 0x007B4300, 470 bytes, +0x1A7; original `8B 4E 10 8B 11`; patch: E9 <rel32 to client_tick_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (esi = part component, eax = argument already loaded).
- **What it must preserve:** yes: skip 0x7B44B5 is just past the virtual call (push eax; call [edx+0xC4]) so the stack is balanced
- **Callers and reach:** 2 (0x6F3A30 ServerPartComponent, 0x7EA760): part component tick
- **Why it exists:** root cause **data**: The part component's +0x10 object (its owning entity / part) is null only for converted part data that references nothing.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0x10] / mov edx, dword ptr [ecx]; DC0: containing function 0x007B4300, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Silent; no hit counter.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:942`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_tick_guard`.

<a id="lf-net-client_mesh_guard"></a>

### `lf.net.client_mesh_guard`: 0x007EA79E (guard)

**What it is.** Client component set-up: a null mesh at [ebx] skips the rest of the set-up.

- **Site:** in DC0's function 0x007EA760, 430 bytes, +0x3E; original `8B 0B 83 79 0C 01`; patch: E9 <rel32 to client_mesh_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (ebx = mesh holder, edi pushed at 0x7EA78E).
- **What it must preserve:** yes: skip path pops the edi pushed at 0x7EA78E and joins 0x7EA906 (pop esi/ebx, add esp 8, ret 0x10), the target DICE's own je at 0x7EA785 uses
- **Callers and reach:** 6 (ClientTrackWheel / Vehicle / Weapon / Child / Wheel components): client component mesh set-up
- **Why it exists:** root cause **data**: The component's mesh reference is null: a converted component naming a mesh that did not convert or resolve.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [ebx] / cmp dword ptr [ecx + 0xc], 1; DC0: containing function 0x007EA760, 6 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Skips the whole remaining set-up (0x7EA7A4-0x7EA905), so the component is left half initialised.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:953`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_mesh_guard`.

<a id="lf-net-ent_parent_guard"></a>

### `lf.net.ent_parent_guard`: 0x006F1894 (guard)

**What it is.** Entity init: a null parent (ecx) or null data (edx) stores the parent pointer and returns early.

- **Site:** in DC0's function 0x006F1780, 417 bytes, +0x114; original `8B 49 40 81 C1 70 01 00 00`; patch: E9 <rel32 to ent_parent_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (esi = object being initialised, ecx = parent, edx = data).
- **What it must preserve:** partly: re-does mov/add; skip 0x6F1919 is the function epilogue at the same depth
- **Callers and reach:** 4 (0x561B20, 0x694F30 ServerWeaponComponent, 0x7C8090, 0x7F8BE0): weapon/entity init
- **Why it exists:** root cause **data**: Parent or data pointer null for converted weapon/entity data.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [ecx + 0x40] / add ecx, 0x170; DC0: containing function 0x006F1780, 4 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Only ecx is tested: when [ecx+0x40] is null the guard stores 0x170 into [esi+0xC] and continues (a wild pointer instead of a crash).
  - The skip path runs "add ecx,0x170" before testing edx, so on the edx-null path it stores the computed value; on the ecx-null path it stores 0. Neither matches what later code expects.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:964`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_parent_guard`.

<a id="lf-net-ent_walk_guard"></a>

### `lf.net.ent_walk_guard`: 0x006EF52D (guard)

**What it is.** Weapon firing effects init: a null +0x10 object skips the rest of the walk.

- **Site:** in DC0's function 0x006EF420, 364 bytes, +0x10D; original `8B 4E 10 8B 01`; patch: E9 <rel32 to ent_walk_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** thiscall body (WeaponFiringEffects, esi = this).
- **What it must preserve:** yes: skip 0x6EF581 is the epilogue (pops, mov esp,ebp, ret 8) at the base depth
- **Callers and reach:** WeaponFiringEffects::0x6EF420 (vtable)
- **Why it exists:** root cause **data**: WeaponFiringEffects with no +0x10 object (its firing data / effect owner): converted weapon firing effects data with a null reference.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0x10] / mov eax, dword ptr [ecx]; DC0: containing function 0x006EF420, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Silent.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:975`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_walk_guard`.

<a id="lf-net-ent_owner_guard"></a>

### `lf.net.ent_owner_guard`: 0x006DD5A9 (guard)

**What it is.** Entity update: a null owner [esi+8] is treated like "no +0x40 object" (DICE's own skip).

- **Site:** in DC0's function 0x006DD580, 281 bytes, +0x29; original `39 50 40 0F 84 D3 00 00 00`; patch: E9 <rel32 to ent_owner_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (esi = this, eax = [esi+8], edx = 0).
- **What it must preserve:** yes: re-implements cmp [eax+0x40],edx / je 0x6DD685 exactly (the rel32 je is re-done in the entry; the trampoline is never executed); 0x6DD685 expects edx = 0, which holds
- **Callers and reach:** 7 (ServerWeaponComponent 0x6A55D0, 0x6BCF80, 0x6BD350, 0x7C8090, ClientSoldierEntity 0x8B2B20 / 0x8BE920, 0x8BAAB0)
- **Why it exists:** root cause **data**: The entity's +8 owner/data pointer is null for converted soldier/weapon data.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); relative branch in the replaced bytes: 006DD5AC je 0x6dd685 (re-implemented by the naked entry; the trampoline is not executed); replaced bytes: cmp dword ptr [eax + 0x40], edx / je 0x6dd685; DC0: containing function 0x006DD580, 7 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:986`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_owner_guard`.

<a id="lf-net-ent_get_float90_guard"></a>

### `lf.net.ent_get_float90_guard`: 0x006CDD80 (guard)

**What it is.** A one-line getter returning [[[this+8]+0x40]+0x90]: returns 0.0 when +8 or +0x40 is null.

- **Site:** in DC0's function 0x006CDD80, 13 bytes, at its start; original `8B 41 08 8B 48 40`; patch: E9 <rel32 to ent_get_float90_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** thiscall getter, no stack args, plain ret, result in st0.
- **What it must preserve:** yes: null path pushes 0.0 on the x87 stack (fldz) and returns
- **Callers and reach:** 7 (ServerWeaponComponent 0x6AFD00, ClientSoldierEntity 0x89B800, 0x695330, 0x6A5EC0, 0x7D4C10, 0x87CC60, 0x8AD460)
- **Why it exists:** root cause **data**: Same null +8 / +0x40 chain as ENT_OWNER_GUARD (soldier/weapon data without its +0x40 object).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [ecx + 8] / mov ecx, dword ptr [eax + 0x40]; DC0: containing function 0x006CDD80, 7 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The neighbouring getters 0x6CDD60 (+0x80) and 0x6CDD70 (+0x8C) read the same chain unguarded.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:997`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_get_float90_guard`.

<a id="lf-net-ent_get_u32_4c_guard"></a>

### `lf.net.ent_get_u32_4c_guard`: 0x006CDD50 (guard)

**What it is.** Getter [[[this+8]+0x40]+0x4C]: returns 0 when the chain is null.

- **Site:** in DC0's function 0x006CDD50, 10 bytes, at its start; original `8B 41 08 8B 48 40`; patch: E9 <rel32 to ent_get_u32_4c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** thiscall getter, no stack args, plain ret, result in eax.
- **What it must preserve:** yes
- **Callers and reach:** 10 (ServerWeaponComponent 0x6AFD00, ClientSoldierEntity 0x89B800, 0x695330, 0x696180, ...)
- **Why it exists:** root cause **data**: As ENT_GET_FLOAT90_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [ecx + 8] / mov ecx, dword ptr [eax + 0x40]; DC0: containing function 0x006CDD50, 10 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Same unguarded siblings (0x6CDD60, 0x6CDD70).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1008`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_get_u32_4c_guard`.

<a id="lf-net-spawn_ent_null_guard"></a>

### `lf.net.spawn_ent_null_guard`: 0x0071DEC0 (guard)

**What it is.** Server entity creation: a data class with no registered server factory returns null instead of calling through a null object.

- **Site:** in DC0's function 0x0071DD00, 516 bytes, +0x1C0; original `8B 16 8B 42 08`; patch: E9 <rel32 to spawn_ent_null_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (esi = result of the factory lookup, 0 when absent).
- **What it must preserve:** yes: skip 0x71DEFB returns esi (0) through DICE's own epilogue at the same depth; callers already handle null (other paths return 0)
- **Callers and reach:** 32 per DC0 (43 direct call sites): the server entity factory lookup 0x71DD00 -> 0x716BF0 (SCR-EVT-3)
- **Why it exists:** root cause **data**: The lookup returns 0 for a data class with no factory (SCR-EVT-3); DICE's data never uses such a class. BFBC1 data uses classes BFBC2 lacks or never registers (bfbc1.md: Audio.ValueRef, LevelReferencedAssetsData, RegroupOrderEntityData missing).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): map or drop data classes that have no BFBC2 server factory (SCR-EVT-3 list), reported at conversion time
- **Evidence:** spec rules SCR-EVT-3 (`<suite>/spec/engine/scripting.md`); replaced bytes: mov edx, dword ptr [esi] / mov eax, dword ptr [edx + 8]; DC0: containing function 0x0071DD00, 41 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - No log of the data class, which is exactly what the converter fix needs.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1019`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.spawn_ent_null_guard`.

<a id="lf-net-ent_flags_null_guard"></a>

### `lf.net.ent_flags_null_guard`: 0x008BC1AA (guard)

**What it is.** Client vehicle update: a null +0x124 object skips one flag update.

- **Site:** in DC0's function 0x008BC110, 1310 bytes, +0x9A; original `8B 85 24 01 00 00`; patch: E9 <rel32 to ent_flags_null_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function in ClientVehicleEntity::0x8BC110 (ebp = this).
- **What it must preserve:** yes: skip 0x8BC1C3 skips only the flag xor; ecx is reloaded after
- **Callers and reach:** ClientVehicleEntity (vtable)
- **Why it exists:** root cause **data**: Client vehicle without its +0x124 object (converted vehicle data missing a component).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [ebp + 0x124]; DC0: containing function 0x008BC110, 0 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1030`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_flags_null_guard`.

<a id="lf-net-ent_flags2_null_guard"></a>

### `lf.net.ent_flags2_null_guard`: 0x008AC1B4 (guard)

**What it is.** A null result of 0x78F650 reads its flags as 0.

- **Site:** in DC0's function 0x008ABFD0, 938 bytes, +0x1E4; original `8B 58 10 8B 4F 04`; patch: E9 <rel32 to ent_flags2_null_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (eax = result of 0x78F650, edi = this).
- **What it must preserve:** yes: re-does both loads; ebx = 0 on null
- **Callers and reach:** 1 (0x7EB3A0)
- **Why it exists:** root cause **data**: The looked-up sub-object is absent for converted data.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ebx, dword ptr [eax + 0x10] / mov ecx, dword ptr [edi + 4]; DC0: containing function 0x008ABFD0, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Flags read as 0 give "not bl" = 0xFF downstream, a value DICE never sees; behaviour of the following branch is assumed, not checked.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1041`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_flags2_null_guard`.

<a id="lf-net-ent_data_null_guard"></a>

### `lf.net.ent_data_null_guard`: 0x0082CE96 (guard)

**What it is.** A null +4 data pointer takes DICE's "no data" exit.

- **Site:** in DC0's function 0x0082CD40, 477 bytes, +0x156; original `8B 56 04 8B 42 0C`; patch: E9 <rel32 to ent_data_null_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (esi = this, ebx = 0).
- **What it must preserve:** yes: skip 0x82CF12 is DICE's own target for a null +0xC (je at 0x82CE9E)
- **Callers and reach:** 2 (0x837EC0, 0x87CB50)
- **Why it exists:** root cause **data**: Null +4 data for converted entities.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edx, dword ptr [esi + 4] / mov eax, dword ptr [edx + 0xc]; DC0: containing function 0x0082CD40, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1052`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_data_null_guard`.

<a id="lf-net-ent_comp2c_null_guard"></a>

### `lf.net.ent_comp2c_null_guard`: 0x0068D2E0 (guard)

**What it is.** World-interaction component query: a null +0x2C sub-component answers as "false".

- **Site:** in DC0's function 0x0068D2E0, 21 bytes, at its start; original `8B 49 2C 8B 01`; patch: E9 <rel32 to ent_comp2c_null_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** thiscall, no args, plain ret; returns 1 when the vfunc 0x94 result is false.
- **What it must preserve:** yes: null returns 1 = DICE's "false" answer
- **Callers and reach:** ServerWorldInteractionComponent::0x68D2E0 (vtable)
- **Why it exists:** root cause **data**: ServerWorldInteractionComponent without its +0x2C sub-component.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [ecx + 0x2c] / mov eax, dword ptr [ecx]; DC0: containing function 0x0068D2E0, 0 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1063`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp2c_null_guard`.

<a id="lf-net-ent_comp3c_null_guard"></a>

### `lf.net.ent_comp3c_null_guard`: 0x007BEE91 (guard)

**What it is.** Client vehicle component: null +0x3C answers as "false".

- **Site:** in DC0's function 0x007BEE70, 63 bytes, +0x21; original `8B 4E 3C 8B 11`; patch: E9 <rel32 to ent_comp3c_null_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, ClientVehicleComponent::0x7BEE70 (thiscall, ret 0xC).
- **What it must preserve:** yes: skip 0x7BEEAB = DICE's "vfunc 0x94 false" path
- **Callers and reach:** ClientVehicleComponent (vtable)
- **Why it exists:** root cause **data**: ClientVehicleComponent without its +0x3C object.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0x3c] / mov edx, dword ptr [ecx]; DC0: containing function 0x007BEE70, 0 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1074`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp3c_null_guard`.

<a id="lf-net-ent_upd_data_guard"></a>

### `lf.net.ent_upd_data_guard`: 0x006E6D20 (guard)

**What it is.** Weapon component update: returns at once when this, [this+8] or [[this+8]+0x40] is null.

- **Site:** in DC0's function 0x006E6D20, 197 bytes, at its start; original `51 56 8B F1 83 7E 7C 00`; patch: E9 <rel32 to ent_upd_data_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** thiscall, no args, plain ret (checked: 0x6E6DE4 ret).
- **What it must preserve:** yes: re-does push ecx/push esi/mov esi,ecx/cmp [esi+0x7C],0 and keeps the flags across push/ret
- **Callers and reach:** 8 (ServerWeaponComponent 0x68C6A0, ClientWeaponComponent 0x7C7D90 / 0x7C7DC0, 0x6BCF80, ...)
- **Why it exists:** root cause **data**: Same +8 / +0x40 chain as ENT_OWNER_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: push ecx / push esi / mov esi, ecx / cmp dword ptr [esi + 0x7c], 0; DC0: containing function 0x006E6D20, 8 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Also skips the child-component loop at 0x6E6DC8 that DICE runs even when the update itself is skipped.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1085`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_upd_data_guard`.

<a id="lf-net-client_ent_f10_guard"></a>

### `lf.net.client_ent_f10_guard`: 0x00832938 (guard)

**What it is.** Client firing effects init: a null +0x10 skips constructing the +0x104 object.

- **Site:** in DC0's function 0x00832790, 695 bytes, +0x1A8; original `8B 56 10 8B 4A 40`; patch: E9 <rel32 to client_ent_f10_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, ClientWeaponFiringEffects::0x832790; eax = fresh 0x100-byte allocation.
- **What it must preserve:** partly: skip 0x83294C stores 0 to +0x104 correctly
- **Callers and reach:** ClientWeaponFiringEffects (vtable)
- **Why it exists:** root cause **data**: ClientWeaponFiringEffects without its +0x10 object.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edx, dword ptr [esi + 0x10] / mov ecx, dword ptr [edx + 0x40]; DC0: containing function 0x00832790, 11 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The 0x100-byte block allocated at 0x83292C is leaked on the skip path (not freed, pointer dropped).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1096`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_ent_f10_guard`.

<a id="lf-net-ent_tick2c_null_guard"></a>

### `lf.net.ent_tick2c_null_guard`: 0x006B8BD0 (guard)

**What it is.** World interaction tick: returns when this or +0x2C is null.

- **Site:** in DC0's function 0x006B8BC0, 2033 bytes, +0x10; original `53 56 8B F1 8B 4E 2C`; patch: E9 <rel32 to ent_tick2c_null_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** inside the prologue of 0x6B8BC0 (ebp frame set, _alloca_probe done, nothing else pushed).
- **What it must preserve:** yes: null path does mov esp,ebp / pop ebp / ret, matching the function's plain ret (0x6B93BD)
- **Callers and reach:** 1 (ServerWorldInteractionComponent 0x6BCF50)
- **Why it exists:** root cause **data**: As ENT_COMP2C_NULL_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: push ebx / push esi / mov esi, ecx / mov ecx, dword ptr [esi + 0x2c]; DC0: containing function 0x006B8BC0, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1107`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_tick2c_null_guard`.

<a id="lf-net-client_ent_f10b_guard"></a>

### `lf.net.client_ent_f10b_guard`: 0x008329D6 (guard)

**What it is.** Null +0x10 takes DICE's "no +0x40" path.

- **Site:** in DC0's function 0x00832790, 695 bytes, +0x246; original `8B 46 10 D9 9E 70 06 00 00`; patch: E9 <rel32 to client_ent_f10b_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function (x87 value on the stack, esi = this, ebx = 0).
- **What it must preserve:** yes: does the fstp first, then joins 0x8329F6, DICE's own skip for a null +0x40
- **Callers and reach:** ClientWeaponFiringEffects (vtable)
- **Why it exists:** root cause **data**: As CLIENT_ENT_F10_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esi + 0x10] / fstp dword ptr [esi + 0x670]; DC0: containing function 0x00832790, 11 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1118`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_ent_f10b_guard`.

<a id="lf-net-ent_comp08_guard"></a>

### `lf.net.ent_comp08_guard`: 0x0078F3C1 (guard)

**What it is.** Rotor component: a null +8 object skips the compare and the setter call.

- **Site:** in DC0's function 0x0078F3B0, 73 bytes, +0x11; original `8B 4E 08 D9 5C 24 04`; patch: E9 <rel32 to ent_comp08_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function in 0x78F3B0 (thiscall, plain ret); st0 holds a float.
- **What it must preserve:** yes for stack and x87 (fstp done first); skip 0x78F3E7 is the epilogue
- **Callers and reach:** 2 (ServerRotorComponent 0x68B450, ClientRotorComponent 0x7BE930)
- **Why it exists:** root cause **data**: Rotor component without its +8 object (converted helicopter rotor data).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 8] / fstp dword ptr [esp + 4]; DC0: containing function 0x0078F3B0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Returns with eax = the data pointer from 0x78F3B9, not the setter's result; harmless only if every caller ignores the return value (not checked).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1129`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp08_guard`.

<a id="lf-net-ent_comp08_b_guard"></a>

### `lf.net.ent_comp08_b_guard`: 0x007993BA (guard)

**What it is.** Rotor update: a null +8 object reads as 0.0.

- **Site:** in DC0's function 0x007992E0, 631 bytes, +0xDA; original `8B 4E 08 8B 11`; patch: E9 <rel32 to ent_comp08_b_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, 0x7992E0 (ebp frame).
- **What it must preserve:** yes: null path writes 0.0 to [esp+8] where the virtual call's result is stored, then joins 0x7993C8
- **Callers and reach:** 2 (0x7A0870, ClientRotorComponent 0x7EA580)
- **Why it exists:** root cause **data**: As ENT_COMP08_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 8] / mov edx, dword ptr [ecx]; DC0: containing function 0x007992E0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1140`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp08_b_guard`.

<a id="lf-net-ent_comp08_c_guard"></a>

### `lf.net.ent_comp08_c_guard`: 0x007A088F (guard)

**What it is.** As ENT_COMP08_B_GUARD.

- **Site:** in DC0's function 0x007A0870, 89 bytes, +0x1F; original `8B 4E 08 D9 5C 24 08`; patch: E9 <rel32 to ent_comp08_c_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, 0x7A0870.
- **What it must preserve:** yes: does the fstp, then fldz stands in for the virtual call's st0 result before 0x7A089D
- **Callers and reach:** 2 (ServerRotorComponent 0x68B410, ClientRotorComponent 0x7EA500)
- **Why it exists:** root cause **data**: As ENT_COMP08_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 8] / fstp dword ptr [esp + 8]; DC0: containing function 0x007A0870, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1151`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp08_c_guard`.

<a id="lf-net-client_ent3c_guard"></a>

### `lf.net.client_ent3c_guard`: 0x007D0952 (guard)

**What it is.** Client weapon component: null +0x3C skips two notifies.

- **Site:** in DC0's function 0x007D0840, 323 bytes, +0x112; original `8B 4E 3C 8B 54 24 18`; patch: E9 <rel32 to client_ent3c_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, ClientWeaponComponent::0x7D0840 (ebp frame, ret 0xC).
- **What it must preserve:** yes: skip 0x7D097A is past both virtual calls (callee-popped), at the base depth
- **Callers and reach:** ClientWeaponComponent (vtable)
- **Why it exists:** root cause **data**: ClientWeaponComponent without its +0x3C object.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0x3c] / mov edx, dword ptr [esp + 0x18]; DC0: containing function 0x007D0840, 0 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1162`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_ent3c_guard`.

<a id="lf-net-client_ent04_guard"></a>

### `lf.net.client_ent04_guard`: 0x0081D056 (guard)

**What it is.** A switch on [[[this+4]+0x40]+0x24]: null +4 or +0x40 takes the default exit.

- **Site:** in DC0's function 0x0081D050, 2730 bytes, +0x6; original `8B 4E 04 8B 41 40`; patch: E9 <rel32 to client_ent04_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, 0x81D050 (sub esp 0x4C; push esi; ret 4).
- **What it must preserve:** yes: skip 0x81DAFA is DICE's own default-case exit at the same depth; also checks +0x40
- **Callers and reach:** 2 (0x81DB20, 0x81DB40)
- **Why it exists:** root cause **data**: Null +4 / +0x40 chain for converted entities.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 4] / mov eax, dword ptr [ecx + 0x40]; DC0: containing function 0x0081D050, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1173`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_ent04_guard`.

<a id="lf-net-client_ent3c_b_guard"></a>

### `lf.net.client_ent3c_b_guard`: 0x007D4A6C (guard)

**What it is.** As CLIENT_ENT3C_GUARD (second method).

- **Site:** in DC0's function 0x007D4A40, 204 bytes, +0x2C; original `8B 4E 3C 8B 44 24 1C`; patch: E9 <rel32 to client_ent3c_b_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, ClientWeaponComponent::0x7D4A40.
- **What it must preserve:** yes: skip 0x7D4A8C is past both virtual calls
- **Callers and reach:** ClientWeaponComponent (vtable)
- **Why it exists:** root cause **data**: As CLIENT_ENT3C_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0x3c] / mov eax, dword ptr [esp + 0x1c]; DC0: containing function 0x007D4A40, 0 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1184`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.client_ent3c_b_guard`.

<a id="lf-net-ent_comp3c_b_guard"></a>

### `lf.net.ent_comp3c_b_guard`: 0x007BEF04 (guard)

**What it is.** Null +0x3C answers as "false".

- **Site:** in DC0's function 0x007BEEF0, 48 bytes, +0x14; original `8B 4E 3C 8B 01`; patch: E9 <rel32 to ent_comp3c_b_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, ClientVehicleComponent::0x7BEEF0 (plain ret).
- **What it must preserve:** yes: skip 0x7BEF19 returns 1, DICE's answer when vfunc 0x94 is false
- **Callers and reach:** ClientVehicleComponent (vtable)
- **Why it exists:** root cause **data**: As ENT_COMP3C_NULL_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0x3c] / mov eax, dword ptr [ecx]; DC0: containing function 0x007BEEF0, 0 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1195`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp3c_b_guard`.

<a id="lf-net-ent_comp3c_c_guard"></a>

### `lf.net.ent_comp3c_c_guard`: 0x007E0255 (guard)

**What it is.** As ENT_COMP3C_B_GUARD.

- **Site:** in DC0's function 0x007E0240, 137 bytes, +0x15; original `8B 4E 3C 8B 01`; patch: E9 <rel32 to ent_comp3c_c_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function, ClientVehicleComponent::0x7E0240 (plain ret).
- **What it must preserve:** yes: skip 0x7E02C1 returns 1, DICE's answer when vfunc 0x94 is false (je 0x7E02C1 at 0x7E0264)
- **Callers and reach:** ClientVehicleComponent (vtable)
- **Why it exists:** root cause **data**: As ENT_COMP3C_NULL_GUARD.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0x3c] / mov eax, dword ptr [ecx]; DC0: containing function 0x007E0240, 0 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1206`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp3c_c_guard`.

<a id="lf-net-sp_ent_edi3c_guard"></a>

### `lf.net.sp_ent_edi3c_guard`: 0x0072BA21 (guard)

**What it is.** Spawner: a null object from 0x72A6F0 (or one with a null +0x3C vtable) ends the spawn early but reports success.

- **Site:** in DC0's function 0x0072B730, 911 bytes, +0x2F1; original `8B F8 8B 47 3C`; patch: E9 <rel32 to sp_ent_edi3c_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function in 0x72B730 (ebp frame, ret 4); eax = result of 0x72A6F0.
- **What it must preserve:** yes for the stack: skip 0x72BAB4 is the success epilogue (mov al,1)
- **Callers and reach:** 3 (0x72BAC0, 0x72C930, 0x72D160 spec_spawner_spawn)
- **Why it exists:** root cause **data**: The spawner's +0xAC lookup (0x72A6F0) finds nothing: a converted spawner whose spawned blueprint / template is absent.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): every spawner's referenced blueprint must resolve; drop or remap spawners whose template is console-only
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edi, eax / mov eax, dword ptr [edi + 0x3c]; DC0: containing function 0x0072B730, 3 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Returns al = 1 (spawned) for a spawn that did not happen; callers will treat a missing soldier/vehicle as present.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1217`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.sp_ent_edi3c_guard`.

<a id="lf-net-sp_69f302_guard"></a>

### `lf.net.sp_69f302_guard`: 0x0069F302 (guard)

**What it is.** Ghost write: when both the indexed slot and slot 0 of the +0x2B8 table are null, writes the 4 bits the client reader expects and stops.

- **Site:** in DC0's function 0x0069F2C0, 146 bytes, +0x42; original `85 F6 75 02 8B 31`; patch: E9 <rel32 to sp_69f302_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function in the ghost state writer 0x69F2C0 (edi = WriteBitStream, ecx = slot table).
- **What it must preserve:** yes for flow: re-implements test/jne/mov (the rel8 jne is re-done; trampoline never executed); on the exit path writes 4 zero bits (writeBits(0,4) via 0x50D5D0, thiscall, 2 args, callee pops) and joins 0x69F34A
- **Callers and reach:** 1 (0x6AB510): server soldier ghost write
- **Why it exists:** root cause **data**: The soldier's +0x2B8 per-slot table (indexed by 0x6CE960) has no entry and no slot 0: a soldier whose kit/weapon slot objects were not created from converted data.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): every soldier kit must create a slot-0 entry (cf. the Wake kit fix at 0x5DEB30)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); relative branch in the replaced bytes: 0069F304 jne 0x69f308 (re-implemented by the naked entry; the trampoline is not executed); replaced bytes: test esi, esi / jne 0x69f308 / mov esi, dword ptr [ecx]; DC0: containing function 0x0069F2C0, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The bit count (1 + 3) is asserted in a comment, not derived: 0x6CE670 (the bits skipped) and the reader 0x7F03D0 / 0x50BF20 were not shown to agree for every state; a mismatch desyncs the rest of the packet.
- **How it is verified:** static: decode 0x6CE670 (writer) and 0x7F03D0 + 0x50BF20 (reader) and count bits for the null case; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1228`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.sp_69f302_guard`.

<a id="lf-net-sp_69f256_guard"></a>

### `lf.net.sp_69f256_guard`: 0x0069F256 (guard)

**What it is.** As SP_69F302_GUARD for the second writer (6 bits: 5 + 1).

- **Site:** in DC0's function 0x0069F1F0, 200 bytes, +0x66; original `85 FF 75 02 8B 39`; patch: E9 <rel32 to sp_69f256_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function in the ghost state writer 0x69F1F0 (esi = WriteBitStream).
- **What it must preserve:** yes for flow: as SP_69F302_GUARD; writes 6 zero bits (writeBits(0,6)) and joins 0x69F2AF (pops, add esp 0x40, ret 8)
- **Callers and reach:** 1 (0x6AB510)
- **Why it exists:** root cause **data**: As SP_69F302_GUARD.
- **The fix that would retire it:** As SP_69F302_GUARD.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); relative branch in the replaced bytes: 0069F258 jne 0x69f25c (re-implemented by the naked entry; the trampoline is not executed); replaced bytes: test edi, edi / jne 0x69f25c / mov edi, dword ptr [ecx]; DC0: containing function 0x0069F1F0, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - As SP_69F302_GUARD: the skipped writer 0x6D7770 is variable-length; 6 bits only matches the reader when it decodes state 0 (claimed, not verified).
- **How it is verified:** static: decode 0x6D7770 and the reader 0x8026D0 / 0x50BE90 for the null case; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1239`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.sp_69f256_guard`.

<a id="lf-net-sp_packet_proc"></a>

### `lf.net.sp_packet_proc`: 0x00BEDF50 (detour)

**What it is.** Local loopback: a packet whose reader did not consume exactly the bits written (sete at 0xBEDFC8) is logged and reported as fine, so the connection stays up.

- **Site:** in DC0's function 0x00BEDF50, 130 bytes, at its start; original `53 8B 5C 24 08 55`; patch: E9 <rel32 to detour_packet_proc> + 1 x 90.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** thiscall(ecx = connection, 1 stack arg = packet, ret 4); detour is fastcall(this, edx, pkt) -> u8 (callee pops 4) - matches.
- **What it must preserve:** yes: trampoline copies push ebx / mov ebx,[esp+8] / push ebp (no relative branch) and is executed by the detour
- **Callers and reach:** 1 (0xBF4420, the per-packet loop; a 0 return closes the connection through vtable +0x2C)
- **Why it exists:** root cause **data**: Writer and reader are the same exe, so a bit mismatch comes from our side: guards that skip a ghost write or read (SP_69F302/69F256 and any client-side guard inside a ghost reader) or converted data the reader decodes differently.
- **The fix that would retire it:** fix the writer/reader asymmetry (verify the 69F guards' bit counts; keep client guards out of ghost read paths); no converter fix by itself
- **A better hook:** none needed once the asymmetry is fixed; meanwhile a log-only probe
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: push ebx / mov ebx, dword ptr [esp + 8] / push ebp; DC0: containing function 0x00BEDF50, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Returning 1 keeps a desynced packet: every ghost after the mismatch in that packet was decoded from the wrong bits and applied to entities (wrong positions/states), silently.
  - Logs only the first 8 failures per process.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 5bc0576 2026-11-26 Keep BFBC1 SP loopback alive past ghost packet desync and guard live-sim null derefs; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: every failure is counted (levelfix::hits) and logged (the first 8, then each power of two, with the running count); the loopback is still kept alive on purpose (a 0 closes an offline match's only connection): the desync's fix is BFBC1's ghost data, which the counts now measure.
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1250`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.sp_packet_proc`.

<a id="lf-net-ent_comp14_guard"></a>

### `lf.net.ent_comp14_guard`: 0x0078EDA0 (guard)

**What it is.** Forwarder to a sub-object's vfunc 0x80: returns when this, +4 or +0x14 is null.

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `8B C1 8B 48 04`; patch: E9 <rel32 to ent_comp14_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** thiscall, 0 args, plain ret (0x78EDB6); tail of a tiny forwarder: this -> [this+4] -> [+0x14] vfunc 0x80 with [this+8].
- **What it must preserve:** yes: re-does mov eax,ecx / mov ecx,[eax+4] and continues at 0x78EDA5 after checking [ecx+0x14]
- **Callers and reach:** none found: DC0 has no function here and the exe holds no direct call or pointer to 0x78EDA0 (a vtable slot built at run time or dead code)
- **Why it exists:** root cause **data**: Wheel/track components without their +0x14 object (see ENT_COMP14_B_GUARD).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, ecx / mov ecx, dword ptr [eax + 4].
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - DC0 has no function at 0x78EDA0 and no reference to it was found: the guard may never run.
  - Returns eax = this/garbage instead of the vfunc result; harmless only for void callers.
  - The sibling forwarder 0x78EDC0 (vfunc 0x84) has the same chain unguarded; DICE's own 0x78FA30 checks [ecx+8] the way this guard does.
- **How it is verified:** live: count hits; if zero across BFBC1 levels, delete; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: as lf.trie.trie_parent_cycle
- **Verdict (HK0):** **retire**, confidence low.
- **Status (HK1b):** retired (HK1b).
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: removed (dead: never executed) - its consts, naked entry and install block are gone; levelfix::install's expected counts are 274 (BFBC1) and 37 (BF1943) (BFBC1 only).
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1260`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp14_guard`.

<a id="lf-net-ent_comp14_b_guard"></a>

### `lf.net.ent_comp14_b_guard`: 0x0078FA0D (guard)

**What it is.** Wheel component: a null [[this+4]+0x14] skips the tail call.

- **Site:** in DC0's function 0x0078F9E0, 68 bytes, +0x2D; original `8B 46 08 8B 11`; patch: E9 <rel32 to ent_comp14_b_guard_entry>.
- **Gate:** era: bfbc1 (net::install returns unless the start mode is Bfbc1; mode fixed at process start) (era `bfbc1`).
- **Convention:** mid-function in 0x78F9E0 (push esi, push edi on the stack; ret 4).
- **What it must preserve:** yes: null path pops edi, esi and returns 0 with ret 4, matching the frame
- **Callers and reach:** 4 (ServerWheel 0x6956D0, ServerTrackWheel 0x69D730, ClientTrackWheel 0x7EAFA0, ClientWheel 0x8B2740)
- **Why it exists:** root cause **data**: Wheel/track-wheel component whose owner (+4) has no +0x14 object (converted vehicle chassis data).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): resolve or drop every reference field the PC component reads; add a parity check that flags converted component/entity data whose reference fields are null where DICE's BFBC2 instances of the same class are never null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esi + 8] / mov edx, dword ptr [ecx]; DC0: containing function 0x0078F9E0, 4 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - [this+4] itself is read at 0x78FA0A before the guard and is not checked.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/net.rs:1271`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_net.toml`, id `lf.net.ent_comp14_b_guard`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/levelfix_net.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
