# Level-fix guards: Havok physics, destruction, model groups (havok.rs)

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 53 sites: 37 retire, 12 fix, 4 replace.

The level-fix guards are installed once at host start from the start era (`levelfix::install(initial_mode)`). See
[levelfix.md](levelfix.md) for what the family is, the root-cause classes and the retirement plan.

`levelfix/havok.rs` holds 53 guards: the static-model-group part set-up 0x8F4720 (every era, OPFOR's Nelson Bay
guard) and 52 BFBC1-only guards over the character physics, Havok bodies, destruction and mesh LOD settings. The
`is_console_port` test before the early return is redundant: BF1943 gets none of the 52.

**Root-cause classes (HK0).**
- **The CharacterEntity cascade** (18 guards): the BFBC1 soldiers' CharacterPhysics is null, but the guard at
  0xB11175 lets the constructor 0xB110E0 build the character anyway; the pose table, the state builder 0xB08CE0 and
  the proxy then stay empty, so 17 more guards follow. Fix in the BFBC1 DBX upgrade: give the soldiers a full
  CharacterPhysicsData (or BFBC2's DefaultSoldierPhysics); one check at the factory 0xB12330 would replace the cluster.
- **Havok bodies the world fails to create:** 5 of 226 BFBC1 packfiles fail the 4.6.1 -> 5.5.0 port and are passed
  through unconverted (the body create 0x61084D, the part setters, the entity-init and vehicle guards).
- **Unresolved meshes and mesh-set LOD settings** (the RNDR-DRAW-7 crash 0x8D59FB, LEVEL-MG-3's 0xAF7144): run the
  suite's reference and closure checks (`dbxedit/check.rs`, `levelbuild/closure.rs`) on BFBC1 output.

**Bugs (HK0).** 0x8F9357 passes a null on to 0x5D2070, which faults at 0x459534 instead; 0x5F6354, 0xB2BD80 and
0xB2BD0A reject valid pointers above 2 GB; 0xAA75B0 reports a null body's velocity as (1, 0, 0); 0xAA84D0 zeroes half
its output box; 0x80065C leaks a 0xA0-byte object; 0xAA72E0, 0xA9F0D0 and 0xCB22B0 are blanket guards on shared
helpers; 0x8F4720 skips the engine's type check and, unlike OPFOR's, neither logs nor catches faults.

## Hooks DC0 shows we need but do not have

- **sibling model-group factory 0xAF7100 reads [arg+0x2C] of a null PhysicsData exactly like 0xAF7144 (SP_PHYS_ADD_GUARD) but is unguarded; same LEVEL-MG-3 data fault** 0x00AF7104: 
- **the second branch of 0x873EA0 dereferences [ebp+8] unguarded (CLIENT_PHYS_CB_GUARD covers only the first)** 0x00873EF0: 
- **PART_SETUP: [[part+0x50]+0x44] is used by 0x78F1B0 inside the loop; the detour checks +0x50 but not its +0x44** 0x008F4760: 
- **the CharacterEntity factory: the single right place to refuse (or default) a null CharacterPhysicsData, replacing the SP_PHYS_* cluster** 0x00B12330: 

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`lf.havok.havok.part_setup`](#lf-havok-havok-part_setup) | 0x008F4720 | detour | all | **fix** | 3 |
| [`lf.havok.havok.smg_mesh_guard`](#lf-havok-havok-smg_mesh_guard) | 0x008F9357 | guard | bfbc1 | **fix** -> fixed (HK1b) | 1 |
| [`lf.havok.havok.smg_bbox_guard`](#lf-havok-havok-smg_bbox_guard) | 0x008F7207 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.phys_set_part_guard`](#lf-havok-havok-phys_set_part_guard) | 0x00AAEE20 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.phys_create_guard`](#lf-havok-havok-phys_create_guard) | 0x0061084A | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.phys_userdata_guard`](#lf-havok-havok-phys_userdata_guard) | 0x00A9F0D0 | guard | bfbc1 | **replace** | 1 |
| [`lf.havok.havok.smg_client_guard`](#lf-havok-havok-smg_client_guard) | 0x0080065C | guard | bfbc1 | **fix** | 1 |
| [`lf.havok.havok.phys_query_guard`](#lf-havok-havok-phys_query_guard) | 0x006A0A09 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.phys_get_xform`](#lf-havok-havok-phys_get_xform) | 0x00AA72E0 | guard | bfbc1 | **replace** | 2 |
| [`lf.havok.havok.smg_bbox2_guard`](#lf-havok-havok-smg_bbox2_guard) | 0x008F7174 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.phys_part_bounds`](#lf-havok-havok-phys_part_bounds) | 0x00AA84D0 | detour | bfbc1 | **fix** | 2 |
| [`lf.havok.havok.smg_render_member_guard`](#lf-havok-havok-smg_render_member_guard) | 0x008FC381 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.phys_ent_init_guard`](#lf-havok-havok-phys_ent_init_guard) | 0x008EA0D2 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.phys_ent_init2_guard`](#lf-havok-havok-phys_ent_init2_guard) | 0x008E210A | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.smg_occluder_guard`](#lf-havok-havok-smg_occluder_guard) | 0x008FC0CC | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.smg_render_member2_guard`](#lf-havok-havok-smg_render_member2_guard) | 0x008EDBAA | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.destr_mesh_guard1`](#lf-havok-havok-destr_mesh_guard1) | 0x00B9BF6C | guard | bfbc1 | **fix** | 1 |
| [`lf.havok.havok.destr_mesh_guard2`](#lf-havok-havok-destr_mesh_guard2) | 0x00B9B9D8 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.destr_radius_guard1`](#lf-havok-havok-destr_radius_guard1) | 0x00B8BE50 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.destr_radius_guard2`](#lf-havok-havok-destr_radius_guard2) | 0x00B8B6E0 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.destr_radius_guard3`](#lf-havok-havok-destr_radius_guard3) | 0x008D59F0 | guard | bfbc1 | **retire** | 2 |
| [`lf.havok.havok.destr_bbox_guard1`](#lf-havok-havok-destr_bbox_guard1) | 0x00B93510 | detour | bfbc1 | **fix** | 1 |
| [`lf.havok.havok.destr_bbox_guard2`](#lf-havok-havok-destr_bbox_guard2) | 0x00B92B00 | detour | bfbc1 | **fix** | 1 |
| [`lf.havok.havok.phys_get_vel_guard`](#lf-havok-havok-phys_get_vel_guard) | 0x00AA75B0 | guard | bfbc1 | **fix** | 1 |
| [`lf.havok.havok.phys_slot_null_guard`](#lf-havok-havok-phys_slot_null_guard) | 0x005F6354 | guard | bfbc1 | **fix** | 2 |
| [`lf.havok.havok.ent_bbox_merge_guard`](#lf-havok-havok-ent_bbox_merge_guard) | 0x008946CA | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.client_impulse_guard`](#lf-havok-havok-client_impulse_guard) | 0x0087E048 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.destr_radius_guard4`](#lf-havok-havok-destr_radius_guard4) | 0x00894360 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.phys_slot_esi_guard`](#lf-havok-havok-phys_slot_esi_guard) | 0x005F6CDE | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.client_phys_cb_guard`](#lf-havok-havok-client_phys_cb_guard) | 0x00873EC9 | guard | bfbc1 | **fix** | 1 |
| [`lf.havok.havok.phys_body_a0_guard`](#lf-havok-havok-phys_body_a0_guard) | 0x00ACDE20 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.sp_phys_f8c_guard`](#lf-havok-havok-sp_phys_f8c_guard) | 0x00B11175 | guard | bfbc1 | **replace** | 1 |
| [`lf.havok.havok.sp_phys_add_guard`](#lf-havok-havok-sp_phys_add_guard) | 0x00AF7140 | guard | bfbc1 | **retire** | 3 |
| [`lf.havok.havok.sp_phys_9c_guard`](#lf-havok-havok-sp_phys_9c_guard) | 0x00B090A5 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_80_guard`](#lf-havok-havok-sp_phys_80_guard) | 0x00ABECF0 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_4c_guard`](#lf-havok-havok-sp_phys_4c_guard) | 0x00B03F20 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_10_guard`](#lf-havok-havok-sp_phys_10_guard) | 0x00A9E7F0 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.sp_phys_9c_b_guard`](#lf-havok-havok-sp_phys_9c_b_guard) | 0x00B08CE0 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_44_guard`](#lf-havok-havok-sp_phys_44_guard) | 0x00B0C25A | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_c290_guard`](#lf-havok-havok-sp_phys_c290_guard) | 0x00CCC290 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_f80_guard`](#lf-havok-havok-sp_phys_f80_guard) | 0x00B115A3 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_c250_guard`](#lf-havok-havok-sp_phys_c250_guard) | 0x00CCC247 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_9c_c_guard`](#lf-havok-havok-sp_phys_9c_c_guard) | 0x00B11628 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.sp_phys_44_b_guard`](#lf-havok-havok-sp_phys_44_b_guard) | 0x00B0F57B | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_cb24_guard`](#lf-havok-havok-sp_phys_cb24_guard) | 0x00AF82A0 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_a0_guard`](#lf-havok-havok-sp_phys_a0_guard) | 0x00B02255 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_phys_44_c_guard`](#lf-havok-havok-sp_phys_44_c_guard) | 0x00B0F698 | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.sp_phys_bd80_guard`](#lf-havok-havok-sp_phys_bd80_guard) | 0x00B2BD80 | guard | bfbc1 | **fix** | 1 |
| [`lf.havok.havok.sp_phys_bd0a_guard`](#lf-havok-havok-sp_phys_bd0a_guard) | 0x00B2BD0A | guard | bfbc1 | **fix** | 2 |
| [`lf.havok.havok.sp_phys_190_guard`](#lf-havok-havok-sp_phys_190_guard) | 0x007192EC | guard | bfbc1 | **retire** | 1 |
| [`lf.havok.havok.sp_phys_c970_guard`](#lf-havok-havok-sp_phys_c970_guard) | 0x00ABC970 | guard | bfbc1 | **retire** | 0 |
| [`lf.havok.havok.sp_cb22b0_guard`](#lf-havok-havok-sp_cb22b0_guard) | 0x00CB22B0 | guard | bfbc1 | **replace** | 2 |
| [`lf.havok.havok.ent_bbox_mesh_guard`](#lf-havok-havok-ent_bbox_mesh_guard) | 0x007D49FF | guard | bfbc1 | **retire** | 0 |

## Trail, site by site

<a id="lf-havok-havok-part_setup"></a>

### `lf.havok.havok.part_setup`: 0x008F4720 (detour)

**What it is.** Skips a static-model-group member whose physics part lookup (owner vtable +0xD4 with the group index at data+0x18) returns null or a part without +0x50 (Nelson Bay null).

- **Site:** in DC0's function 0x008F4720 (spec_static_model_group_part), 196 bytes, at its start; original `83 EC 08 57 8B F9`; patch: E9 <rel32 to detour_part_setup> + 1 x 90.
- **Gate:** always (every era) (era `all`).
- **Convention:** thiscall(ecx=static-model-group part, no stack args, ret); the detour is fastcall(ecx, edx) and calls ORIG through the trampoline.
- **What it must preserve:** callee-saved registers by the compiler; the trampoline copies sub esp,8 / push edi / mov edi,ecx (no relative branch) - yes
- **Callers and reach:** 1 per DC0 info (0x8F9590 ClientStaticModelGroupEntity set-up; raw list also names 0x8F7840)
- **Why it exists:** root cause **data**: The engine reads [[part+0x50]+0x44] of the looked-up part unchecked; client-side group physics that lack the member's bodies (a PC client level used as an AI level) give a null part (AI-CRASH-3, LOAD-MG-1).
- **The fix that would retire it:** ONS-PORT-4: build console levels on the Linux server level (bfbc2-tool-suite rust/bc2-install/src/onslaught/linux.rs); add a suite check that every static-group member index resolves to a physics part
- **Evidence:** spec rules AI-CRASH-3 (`<suite>/spec/engine/ai.md`), LOAD-MG-1 (`<suite>/spec/engine/loading.md`), MOD-FIX-1 (`<suite>/spec/engine/module.md`), ONS-PORT-4 (`<suite>/spec/engine/onslaught.md`); AI-CRASH-3, LOAD-MG-1, ONS-PORT-4, MOD-FIX-1; engine checks the data+0x60 type against 0x1C084E4 at 0x8F473B before the lookup; crashes.md row 0x008F4720.
- **OPFOR:** levelfix.cpp:32 PartSetupDetour: same hook; differs (C++ skips only when the lookup returns 0, SEH-guarded, logs; Rust also requires [part+0x50] and checks the vtable)
- **Risks and defects found by HK0:**
  - The detour calls the owner's part lookup for any data+0x60 object, while the engine only does so when that object's type is 0x1C084E4; the lookup runs on data the engine never looks up for.
  - No log or count of skipped members, unlike OPFOR C++ (levelfix.cpp logs the first 20); a data fault is silently hidden.
  - No fault protection around the reads (C++ used __try); a garbage owner vtable faults inside the detour.
- **How it is verified:** static: compare detour conditions with 0x8F4726-0x8F4760; live: Nelson Bay console port load with a skip counter logged; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1464`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.part_setup`.

<a id="lf-havok-havok-smg_mesh_guard"></a>

### `lf.havok.havok.smg_mesh_guard`: 0x008F9357 (guard)

**What it is.** A null element of the entity's part/mesh array ([esp+0x14][ebp]) gets eax=0 instead of faulting on [edx+0x18].

- **Site:** in DC0's function 0x008F9070, 1301 bytes, +0x2E7; original `8B 8E EC 00 00 00 8B 42 18`; patch: E9 <rel32 to smg_mesh_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in ClientStaticModelEntity set-up 0x8F9070 loop (live: esi=entity, edx=array element, ebp=index, ebx=0).
- **What it must preserve:** re-does mov ecx,[esi+0xEC]; sets eax=0 when edx is null; flags dead (add follows) - registers yes
- **Callers and reach:** 0x8F9070 has 4 callers (StaticModelEntityData 0x88DDF0, FenceModelEntityData 0x88DE90, InteractableStaticModelEntityData 0x88DF30, ClientLadderEntity 0x8F9F30)
- **Why it exists:** root cause **data**: A static model whose per-part entry is null: an unresolved mesh / part reference in converted BFBC1 data.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **A better hook:** skip the whole iteration: jump to 0x8F936C (the loop step) when edx is null
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0x5D2070: lea ecx,[edi+0xC] with edi = first argument, then call 0x459530; 0x459530: mov edx,[eax] on that argument.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The guard does not prevent the crash: eax=0 is pushed as the first argument of 0x5D2070, which takes [arg+0xC] and passes it to 0x459530, which reads [0xC] - the fault moves from 0x8F935D to 0x459534.
- **How it is verified:** static: disassembly 0x8F9360-0x8F936C and 0x5D2070; live: a BFBC1 level with the null element (log it); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1b):** fixed (HK1b).
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: a null element skips its set-up call 0x5D2070 and goes on with the next (0x8F936C) instead of passing eax = 0 into it.
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1481`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.smg_mesh_guard`.

<a id="lf-havok-havok-smg_bbox_guard"></a>

### `lf.havok.havok.smg_bbox_guard`: 0x008F7207 (guard)

**What it is.** A part entry with no mesh ([ebx] null) or a mesh without its bounds object (+0x44) is left out of the entity bounding box.

- **Site:** in DC0's function 0x008F7130, 1122 bytes, +0xD7; original `8B 0B 8B 41 44`; patch: E9 <rel32 to smg_bbox_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x8F7130 (bbox build, called only from 0x8F9070); live: ebx=part entry (0x28 stride), edi=count, esi=entity.
- **What it must preserve:** re-does mov ecx,[ebx] / mov eax,[ecx+0x44]; skip goes to the loop step 0x8F728D - yes
- **Callers and reach:** 0x8F7130: 1 caller, ClientStaticModelEntity set-up 0x8F9070
- **Why it exists:** root cause **data**: Same null part/mesh as SMG_MESH_GUARD: an unresolved mesh in converted BFBC1 static models.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); skip target 0x8F728D is the engine's own loop increment.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converter check finds no null part meshes; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1492`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.smg_bbox_guard`.

<a id="lf-havok-havok-phys_set_part_guard"></a>

### `lf.havok.havok.phys_set_part_guard`: 0x00AAEE20 (guard)

**What it is.** A body the Havok factory failed to create (null) is not given its part index.

- **Site:** in DC0's function 0x00AAEE20, 63 bytes, at its start; original `8B 91 88 00 00 00`; patch: E9 <rel32 to phys_set_part_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** thiscall(ecx=rigid body, 1 stack arg, ret 4); function entry.
- **What it must preserve:** re-does mov edx,[ecx+0x88]; null this returns 0 with ret 4 like the engine's no-part path - yes
- **Callers and reach:** DC0 lists 0 callers, but two direct calls exist at 0xAF7128 and 0xAF7185 inside the physics factories 0xAF7100 / 0xAF7140 region that DC0 does not define; both pass the factory's new body unchecked
- **Why it exists:** root cause **data**: The factory (vtable +0x10/+0x18 of the physics creator) returns null for a PhysicsData whose Havok packfile is unusable.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** guard at the two call sites 0xAF7126 / 0xAF7183 (test esi) - equivalent, and documents why
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); call rel32 scan: 0xAF7128, 0xAF7185 -> 0xAAEE20.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - DC0 call graph misses its two real callers (0xAF7128, 0xAF7185); the region is not defined in DC0.
- **How it is verified:** static: done; live: count null bodies on a BFBC1 level; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1503`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_set_part_guard`.

<a id="lf-havok-havok-phys_create_guard"></a>

### `lf.havok.havok.phys_create_guard`: 0x0061084A (guard)

**What it is.** A vehicle physics body the world failed to create leaves the object with a null body instead of faulting at 0x61084D.

- **Site:** in DC0's function 0x006107E0, 172 bytes, +0x6A; original `89 46 04 8B 10`; patch: E9 <rel32 to phys_create_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x6107E0 after the world's create call (live: eax=new body, esi=out object, edi).
- **What it must preserve:** re-does mov [esi+4],eax / mov edx,[eax]; skip to 0x610882 (the engine's empty-loop exit) - yes
- **Callers and reach:** 0x6107E0: 2 callers, VehicleEntityData 0x6FC360 and ClientVehicleEntity 0x8BBF30
- **Why it exists:** root cause **data**: The create call returns null for a vehicle whose PhysicsData packfile did not convert; crashes.md lists 0x61084D as "not explained yet".
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); crashes.md: "a load-test crash at 0x61084D with no recorded cause".
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Silent: the vehicle continues without physics and needs PHYS_QUERY / CLIENT_IMPULSE / CLIENT_PHYS_CB downstream; no log.
- **How it is verified:** live: log the vehicle blueprint on skip; retire once the Havok port has no skipped packfiles; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1514`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_create_guard`.

<a id="lf-havok-havok-phys_userdata_guard"></a>

### `lf.havok.havok.phys_userdata_guard`: 0x00A9F0D0 (guard)

**What it is.** The user-data setter (+0x68) ignores a null body.

- **Site:** in DC0's function 0x00A9F0D0, 10 bytes, at its start; original `8B 44 24 04 89 41 68`; patch: E9 <rel32 to detour_phys_userdata> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** thiscall(ecx=body, 1 stack arg, ret 4); detour fastcall(this, edx, val) = ret 4 - matches.
- **What it must preserve:** the setter has no other effect - yes
- **Callers and reach:** 15 callers: banger, tree banger, vehicle, rigid model, static model, terrain, explosion pack, dynamic model (server and client)
- **Why it exists:** root cause **data**: Called right after a body create that returned null (0x8EA0CD, 0x7192E7, ...).
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** the create sites (0x8EA0C1, 0x7192D5): one guard there skips both the setter and the next use
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); callers per DC0 --info 0xA9F0D0.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Blanket null-this guard on a 15-caller setter: hides every null body in every subsystem in BFBC1 mode.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1525`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_userdata_guard`.

<a id="lf-havok-havok-smg_client_guard"></a>

### `lf.havok.havok.smg_client_guard`: 0x0080065C (guard)

**What it is.** A static model whose mesh lookup returns a null mesh does not build its 0xA0-byte client object.

- **Site:** in DC0's function 0x008005D0, 212 bytes, +0x8C; original `8B 08 8B 79 44 8B 54 24 10 8B 5A 44`; patch: E9 <rel32 to smg_client_guard_entry> + 7 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x8005D0 (live: eax=result of 0x8C5A10, ebp=new 0xA0-byte object, esi, ebx/edi pushed).
- **What it must preserve:** re-does the four loads; skip pops edi/ebx, sets esi=0 and joins 0x800681 like the failed-allocation path - registers yes
- **Callers and reach:** 0x8005D0: 1 caller, ClientStaticModelEntity set-up 0x8F9070
- **Why it exists:** root cause **data**: The mesh slot returned by 0x8C5A10 is null: unresolved mesh in converted BFBC1 data.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **A better hook:** test before the allocation at 0x80063A, or free ebp on the skip path
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); allocation 0x80063F (0x420DB0, 0xA0 bytes) precedes the site.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The skip path leaks the 0xA0-byte object allocated at 0x80063F (ebp is never freed or constructed).
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1536`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.smg_client_guard`.

<a id="lf-havok-havok-phys_query_guard"></a>

### `lf.havok.havok.phys_query_guard`: 0x006A0A09 (guard)

**What it is.** A vehicle with no physics body (+0xB8) skips its physics query.

- **Site:** in DC0's function 0x006A09A0, 513 bytes, +0x69; original `8B 8E B8 00 00 00`; patch: E9 <rel32 to phys_query_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x6A09A0 (ServerVehicleEntity 0x6B3400 path; live: esi=vehicle).
- **What it must preserve:** re-does mov ecx,[esi+0xB8]; skip 0x6A0B9B is the function's own early-out epilogue - yes
- **Callers and reach:** 0x6A09A0: 1 caller, ServerVehicleEntity 0x6B3400
- **Why it exists:** root cause **data**: Cascade of PHYS_CREATE_GUARD: the vehicle body was never created.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); je 0x6A0B9B at 0x6A0A03 is the engine's own skip.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1547`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_query_guard`.

<a id="lf-havok-havok-phys_get_xform"></a>

### `lf.havok.havok.phys_get_xform`: 0x00AA72E0 (guard)

**What it is.** The body transform getter returns an identity matrix for a null body or a body without its Havok object.

- **Site:** in DC0's function 0x00AA72E0, 12 bytes, at its start; original `8B 81 8C 00 00 00`; patch: E9 <rel32 to detour_phys_get_xform> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** thiscall(ecx=body), no args, ret; detour fastcall returns [this+0x8C]+0xE0 - faithful.
- **What it must preserve:** eax only - yes
- **Callers and reach:** 51 callers across server and client entities (track wheels, terrain, explosion packs, 0x873EA0, 0xACDE4E ...)
- **Why it exists:** root cause **data**: Null bodies from failed creates (Havok packfiles).
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** the few callers that see a null body (0xACDE4E after PHYS_BODY_A0, 0x873EA0)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); DC0 --info 0xAA72E0: 51 callers.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Blanket guard on a 51-caller getter in BFBC1 mode.
  - Returns a pointer into a read-only Rust static: a caller that writes through it faults with a confusing address.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1558`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_get_xform`.

<a id="lf-havok-havok-smg_bbox2_guard"></a>

### `lf.havok.havok.smg_bbox2_guard`: 0x008F7174 (guard)

**What it is.** An entity whose main mesh (+0xF4) or its bounds object is missing gets a zero bounding box.

- **Site:** in DC0's function 0x008F7130, 1122 bytes, +0x44; original `8B 02 8B 40 44`; patch: E9 <rel32 to smg_bbox2_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x8F7130 (live: edx=[esi+0xF4], eax result).
- **What it must preserve:** re-does the two loads; null gives a pointer to a 64-byte zero buffer that the code only reads (+0x10..+0x28) - yes
- **Callers and reach:** 0x8F7130: 1 caller, 0x8F9070
- **Why it exists:** root cause **data**: Unresolved mesh of a converted BFBC1 static model.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); reads at 0x8F7179-0x8F71A7 stay within the 64-byte buffer.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1569`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.smg_bbox2_guard`.

<a id="lf-havok-havok-phys_part_bounds"></a>

### `lf.havok.havok.phys_part_bounds`: 0x00AA84D0 (detour)

**What it is.** A null body returns a zero part bounding box.

- **Site:** in DC0's function 0x00AA84D0, 94 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to detour_phys_part_bounds> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** thiscall(ecx=body, 2 stack args: out AABB, part index; ret 8); detour fastcall(this, edx, out, idx) = ret 8 - matches; trampoline copies push ebp/mov ebp,esp/and esp (no relative branch).
- **What it must preserve:** yes for registers; see issues for the output
- **Callers and reach:** 3 callers: 0x798E90, 0x798F10, 0xAAF800
- **Why it exists:** root cause **data**: Null body from a failed create; the function itself reads [this+0x88]+0x1C (the part table), the same field PHYS_SET_PART checks.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0xAA8505-0xAA8525: seven float stores up to out+0x18.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The output is a 32-byte AABB (the engine writes +0x00..+0x08 and +0x10..+0x18) but the detour types it [f32;4] and zeroes only the first 16 bytes; the max corner is left uninitialised.
  - Only a null this is caught; a body whose part table [this+0x88] is null still faults at 0xAA84FF.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1580`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_part_bounds`.

<a id="lf-havok-havok-smg_render_member_guard"></a>

### `lf.havok.havok.smg_render_member_guard`: 0x008FC381 (guard)

**What it is.** A forest/group member whose mesh (+0x4C) is null or has no data (+0x70) is not given render parts.

- **Site:** in DC0's function 0x008FC260 (model_group_entity_construction), 626 bytes, +0x121; original `8B 4B 4C 33 DB`; patch: E9 <rel32 to smg_render_member_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in ClientForestEntity model-group construction 0x8FC260 (live: ebx=member, eax=[member+0x14], esi=0).
- **What it must preserve:** re-does mov ecx,[ebx+0x4C] / xor ebx,ebx; skip 0x8FC438 is the outer loop step, which reloads ebx - yes
- **Callers and reach:** 0x8FC260: 1 caller, ForestEntityData 0x899D60
- **Why it exists:** root cause **data**: Member with an unresolved mesh (LOAD-MG-1 / LEVEL-MG-3 family) in converted BFBC1 groups.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); LOAD-MG-1, LEVEL-MG-3.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Checks more than the replaced bytes fault on ([ecx+0x70]); the engine reads +0x4C later, so the extra test is the real guard - fine, but undocumented.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1595`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.smg_render_member_guard`.

<a id="lf-havok-havok-phys_ent_init_guard"></a>

### `lf.havok.havok.phys_ent_init_guard`: 0x008EA0D2 (guard)

**What it is.** A dynamic model whose body create (+0x5C) returned null skips adding it to the world.

- **Site:** in DC0's function 0x008EA050, 231 bytes, +0x82; original `8B 4E 5C 8B 11`; patch: E9 <rel32 to phys_ent_init_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in ClientDynamicModelEntity set-up 0x8EA050 (live: esi=entity, edi=data).
- **What it must preserve:** re-does the loads; skip 0x8EA0E2 skips the vcall +0xD0 (thiscall, 2 pushes inside the skipped range) - stack yes
- **Callers and reach:** 0x8EA050: 1 caller, DynamicModelEntityData 0x88D850
- **Why it exists:** root cause **data**: Body create at 0x8EA0BD returns null (unconverted packfile).
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** one guard at 0x8EA0C1 covering the setter call at 0x8EA0CD too (which now relies on PHYS_USERDATA_GUARD)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); create 0x8EA0BD, store 0x8EA0C1, setter 0x8EA0CD.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1606`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_ent_init_guard`.

<a id="lf-havok-havok-phys_ent_init2_guard"></a>

### `lf.havok.havok.phys_ent_init2_guard`: 0x008E210A (guard)

**What it is.** The same null body in a follow-up query uses the default value.

- **Site:** in DC0's function 0x008E20C0, 182 bytes, +0x4A; original `8B 4F 5C 8B 11`; patch: E9 <rel32 to phys_ent_init2_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x8E20C0 (called from 0x8EA050; live: edi=data/entity with +0x5C body, ebx index).
- **What it must preserve:** skip writes the same default float [0x14D976C] to [esp+0x18] as the engine path, eax=0, joins 0x8E214E (the engine's null-result target) - yes
- **Callers and reach:** 0x8E20C0: 1 caller, 0x8EA050
- **Why it exists:** root cause **data**: Cascade of PHYS_ENT_INIT.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0x8E2129 je 0x8E214E.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1617`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_ent_init2_guard`.

<a id="lf-havok-havok-smg_occluder_guard"></a>

### `lf.havok.havok.smg_occluder_guard`: 0x008FC0CC (guard)

**What it is.** A member mesh without its occluder/part object (+0x2C) is treated as having none.

- **Site:** in DC0's function 0x008FC060, 465 bytes, +0x6C; original `8B B3 38 01 00 00`; patch: E9 <rel32 to smg_occluder_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x8FC060 (live: ebx=[mesh+0x2C], ebp=0).
- **What it must preserve:** esi=0 when ebx is null, then the engine's own cmp esi,ebp / je handles it - yes
- **Callers and reach:** 0x8FC060: 1 caller, 0x8FC260
- **Why it exists:** root cause **data**: Mesh resource missing a sub-object: mesh conversion / resolution.
- **The fix that would retire it:** mesh set resolution: bfbc2-tool-suite rust/bc2-install/src/levelbuild/closure.rs (RNDR-DRAW-7 closure: every partition a mesh set names, its LOD settings included, must be in a bundle the level loads) run on BFBC1 output; xenolith bundle_port MeshSet / bfbc1 upgrade_mesh_header for skipped meshes
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0x8FC0D2 cmp esi,ebp; 0x8FC0E0 je 0x8FC12F.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1628`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.smg_occluder_guard`.

<a id="lf-havok-havok-smg_render_member2_guard"></a>

### `lf.havok.havok.smg_render_member2_guard`: 0x008EDBAA (guard)

**What it is.** Same as SMG_RENDER_MEMBER for middle-growth groups.

- **Site:** in DC0's function 0x008EDAD0, 446 bytes, +0xDA; original `8B 43 40 89 44 24 10`; patch: E9 <rel32 to smg_render_member2_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in ClientMiddlegrowthModelGroupEntity 0x8EDAD0 (live: ebx=member, esi index).
- **What it must preserve:** re-does the two instructions; skip 0x8EDC62 is the loop step, ebx reloaded at 0x8EDB97 - yes
- **Callers and reach:** 0x8EDAD0: 1 caller, MiddlegrowthModelGroupEntityData 0x88E4C0
- **Why it exists:** root cause **data**: Member with an unresolved mesh.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); LOAD-MG-1.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1639`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.smg_render_member2_guard`.

<a id="lf-havok-havok-destr_mesh_guard1"></a>

### `lf.havok.havok.destr_mesh_guard1`: 0x00B9BF6C (guard)

**What it is.** A rigid mesh entity whose data has no mesh (+0x78) returns early.

- **Site:** in DC0's function 0x00B9BF10, 356 bytes, +0x5C; original `8B 48 78 83 C4 08`; patch: E9 <rel32 to destr_mesh_guard1_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB9BF10 (RigidMeshEntity 0xBA0620; live: esi=entity, eax=[esi+0x68] data).
- **What it must preserve:** re-does mov ecx,[eax+0x78] / add esp,8; skip 0xB9C06D pops esi, add esp,0xC, ret 4 - stack yes
- **Callers and reach:** 0xB9BF10: 1 caller, RigidMeshEntity 0xBA0620
- **Why it exists:** root cause **data**: The engine itself tests [data+0x78] at 0xB9BF2C and passes it to 0x97A250, then dereferences it unconditionally at 0xB9BF6C; DICE data always has it, converted BFBC1 RigidMeshEntityData does not.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **A better hook:** skip to 0xB9C051 (the local buffer clean-up) instead of 0xB9C06D
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0xB9BF2C test eax,eax on the same field.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Skipping to 0xB9C06D bypasses the free of the local buffer at 0xB9C051-0xB9C06C: a small leak per entity.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1650`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_mesh_guard1`.

<a id="lf-havok-havok-destr_mesh_guard2"></a>

### `lf.havok.havok.destr_mesh_guard2`: 0x00B9B9D8 (guard)

**What it is.** A composite mesh entity whose data has no mesh returns early.

- **Site:** in DC0's function 0x00B9B930, 509 bytes, +0xA8; original `8B 5A 78 83 7B 44 00`; patch: E9 <rel32 to destr_mesh_guard2_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB9B930 (CompositeMeshEntity 0xBA03E0; live: edx=[esi+0x68], ebx just pushed).
- **What it must preserve:** null: pop ebx restores the saved ebx, then joins the epilogue 0xB9BB25 (pop esi, pop ebp, add esp,0xC, ret 4); non-null: flags of cmp kept for the je at CONT - yes
- **Callers and reach:** 0xB9B930: 1 caller, CompositeMeshEntity 0xBA03E0
- **Why it exists:** root cause **data**: CompositeMeshEntityData mesh (+0x78) null in converted data.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); locals destroyed at 0xB9B9C6 / 0xB9B9CF before the site.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1661`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_mesh_guard2`.

<a id="lf-havok-havok-destr_radius_guard1"></a>

### `lf.havok.havok.destr_radius_guard1`: 0x00B8BE50 (guard)

**What it is.** The entity's mesh radius getter ([[[this+0x68]+0x78]+0x30]+0x20) returns 0.0 when the mesh or its bounds object is missing.

- **Site:** in DC0's function 0x00B8BE50, 13 bytes, at its start; original `8B 41 68 8B 48 78`; patch: E9 <rel32 to destr_radius_guard1_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** RigidMeshEntity vtable slot (pointer at 0x1477168); thiscall, returns a float in st0, ret.
- **What it must preserve:** checks the chain and jumps to CONT (re-reads [ecx+0x30]); null path pushes 0.0 and returns - FPU depth yes
- **Callers and reach:** 0 direct callers; one vtable reference at 0x1477168
- **Why it exists:** root cause **data**: Null mesh in the entity data (as DESTR_MESH_GUARD1/2).
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **A better hook:** patch the vtable slot at 0x1477168 to point at the guard (no code bytes touched)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); pointer scan.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1672`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_radius_guard1`.

<a id="lf-havok-havok-destr_radius_guard2"></a>

### `lf.havok.havok.destr_radius_guard2`: 0x00B8B6E0 (guard)

**What it is.** The entity's mesh radius getter ([[[this+0x68]+0x78]+0x30]+0x20) returns 0.0 when the mesh or its bounds object is missing.

- **Site:** in DC0's function 0x00B8B6E0, 13 bytes, at its start; original `8B 41 68 8B 48 78`; patch: E9 <rel32 to destr_radius_guard2_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** CompositeMeshEntity vtable slot (pointer at 0x1476EE8); thiscall, returns a float in st0, ret.
- **What it must preserve:** checks the chain and jumps to CONT (re-reads [ecx+0x30]); null path pushes 0.0 and returns - FPU depth yes
- **Callers and reach:** 0 direct callers; one vtable reference at 0x1476EE8
- **Why it exists:** root cause **data**: Null mesh in the entity data (as DESTR_MESH_GUARD1/2).
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **A better hook:** patch the vtable slot at 0x1476EE8 to point at the guard (no code bytes touched)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); pointer scan.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1683`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_radius_guard2`.

<a id="lf-havok-havok-destr_radius_guard3"></a>

### `lf.havok.havok.destr_radius_guard3`: 0x008D59F0 (guard)

**What it is.** The mesh set LOD-settings radius ([[[this+0xF4]]+0x58]+0x20) returns 0.0 when unresolved.

- **Site:** in DC0's function 0x008D59F0, 15 bytes, at its start; original `8B 81 F4 00 00 00`; patch: E9 <rel32 to destr_radius_guard3_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** ClientStaticModelEntity vtable slot (pointers at 0x1439D88, 0x143A5D0); thiscall, float in st0.
- **What it must preserve:** re-implements the whole 14-byte body - yes
- **Callers and reach:** 0 direct callers; two vtable references
- **Why it exists:** root cause **data**: This is the RNDR-DRAW-7 fault 0x8D59FB: a mesh set's LOD settings partition present in no loaded bundle.
- **The fix that would retire it:** mesh set resolution: bfbc2-tool-suite rust/bc2-install/src/levelbuild/closure.rs (RNDR-DRAW-7 closure: every partition a mesh set names, its LOD settings included, must be in a bundle the level loads) run on BFBC1 output; xenolith bundle_port MeshSet / bfbc1 upgrade_mesh_header for skipped meshes
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); RNDR-DRAW-7; crashes.md row 0x008D59FB.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Misnamed: it is the client mesh set-up LOD read, not destruction.
  - A 0.0 radius changes LOD / culling of the mesh silently.
- **How it is verified:** run the closure check on BFBC1 levels; expect no missing LOD settings; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1694`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_radius_guard3`.

<a id="lf-havok-havok-destr_bbox_guard1"></a>

### `lf.havok.havok.destr_bbox_guard1`: 0x00B93510 (detour)

**What it is.** The entity's bounding box getter returns a zero box when this or its mesh (+0x50) is missing.

- **Site:** in DC0's function 0x00B93510, 59 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to detour_destr_bbox1> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** RigidMeshEntity vtable slot (pointer at 0x1477164); thiscall(ecx, 1 stack arg out), ret 4; detour fastcall(this, edx, out) = ret 4 - matches.
- **What it must preserve:** trampoline copies push ebp/mov ebp,esp/and esp (no relative branch); zeroes 32 bytes - yes
- **Callers and reach:** 0 direct callers; one vtable reference at 0x1477164
- **Why it exists:** root cause **data**: Null mesh (+0x50) of a converted rigid / composite mesh entity.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **A better hook:** vtable slot 0x1477164
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); body: [ecx+0x50] -> [+0x44] -> seven float copies.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The function also dereferences [[this+0x50]+0x44] (the mesh's bounds object), which the detour does not check; a mesh without it still faults at 0xB9351C.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1705`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_bbox_guard1`.

<a id="lf-havok-havok-destr_bbox_guard2"></a>

### `lf.havok.havok.destr_bbox_guard2`: 0x00B92B00 (detour)

**What it is.** The entity's bounding box getter returns a zero box when this or its mesh (+0x50) is missing.

- **Site:** in DC0's function 0x00B92B00, 59 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to detour_destr_bbox2> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** CompositeMeshEntity vtable slot (pointer at 0x1476EE4); thiscall(ecx, 1 stack arg out), ret 4; detour fastcall(this, edx, out) = ret 4 - matches.
- **What it must preserve:** trampoline copies push ebp/mov ebp,esp/and esp (no relative branch); zeroes 32 bytes - yes
- **Callers and reach:** 0 direct callers; one vtable reference at 0x1476EE4
- **Why it exists:** root cause **data**: Null mesh (+0x50) of a converted rigid / composite mesh entity.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **A better hook:** vtable slot 0x1476EE4
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); body: [ecx+0x50] -> [+0x44] -> seven float copies.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The function also dereferences [[this+0x50]+0x44] (the mesh's bounds object), which the detour does not check; a mesh without it still faults at 0xB92B0C.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1716`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_bbox_guard2`.

<a id="lf-havok-havok-phys_get_vel_guard"></a>

### `lf.havok.havok.phys_get_vel_guard`: 0x00AA75B0 (guard)

**What it is.** The body velocity getter returns a pointer to a fallback vector when the body is null.

- **Site:** in DC0's function 0x00AA75B0, 12 bytes, at its start; original `8B 81 8C 00 00 00`; patch: E9 <rel32 to phys_get_vel_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** thiscall(ecx=body), returns pointer [this+0x8C]+0x150 in eax.
- **What it must preserve:** eax only - yes
- **Callers and reach:** 3 callers: 0x66FFA0, 0x69D820, 0x8AB850
- **Why it exists:** root cause **data**: Null body from a failed create.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); phys_get_vel_guard_entry: lea eax,[IDENTITY_MAT4].
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The fallback is IDENTITY_MAT4, whose first 16 bytes are (1,0,0,0): a null body reports a velocity of 1 along x instead of zero.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1727`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_get_vel_guard`.

<a id="lf-havok-havok-phys_slot_null_guard"></a>

### `lf.havok.havok.phys_slot_null_guard`: 0x005F6354 (guard)

**What it is.** A mesh with no LOD chosen (index 0xFF) or a garbage LOD entry pointer skips the draw / instance set-up.

- **Site:** in DC0's function 0x005F5FC0, 4783 bytes, +0x394; original `89 44 24 10 8B 40 0C`; patch: E9 <rel32 to phys_slot_null_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x5F5FC0 (4.7 KB vtable method, pointer at 0x141BC4C; mesh draw / LOD path; live: eax=LOD entry [mesh+0x44+lod*4], [esp+0x28]=LOD index, st0 holds a float).
- **What it must preserve:** both paths store eax to [esp+0x10]; skip pops st0 (fstp [esp+0x18]) and clears [esp+0x1F] like the original, esi=0, joins 0x5F6DEA - FPU yes
- **Callers and reach:** 0 direct callers; called through the vtable (pointer 0x141BC4C)
- **Why it exists:** root cause **data**: The LOD chooser 0x975F50 returns 0xFF or an entry that is not set: converted BFBC1 mesh sets whose LOD tables do not match the PC layout (inferred; not traced in data).
- **The fix that would retire it:** mesh set resolution: bfbc2-tool-suite rust/bc2-install/src/levelbuild/closure.rs (RNDR-DRAW-7 closure: every partition a mesh set names, its LOD settings included, must be in a bundle the level loads) run on BFBC1 output; xenolith bundle_port MeshSet / bfbc1 upgrade_mesh_header for skipped meshes
- **A better hook:** test the index (0xFF) before the load at 0x5F6346, which already reads [mesh+0x43C] for index 0xFF
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); opfor-host build.rs: /LARGEADDRESSAWARE; frostbite.bin LAA flag set.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The pointer range check (0x02000000 to 0x7FFF0000) rejects valid pointers: the host is /LARGEADDRESSAWARE (heaps above 2 GB) and low heaps below 32 MB exist; such meshes are silently not drawn.
  - Misnamed PHYS_*: this is the render-side mesh LOD path, not physics.
- **How it is verified:** static; live: count skips with memory above 2 GB; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1738`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_slot_null_guard`.

<a id="lf-havok-havok-ent_bbox_merge_guard"></a>

### `lf.havok.havok.ent_bbox_merge_guard`: 0x008946CA (guard)

**What it is.** An entity whose mesh slot or the mesh's bounds object is null keeps the input box.

- **Site:** in DC0's function 0x008946A0, 250 bytes, +0x2A; original `8B 00 0F 10 0E 8B 40 44`; patch: E9 <rel32 to ent_bbox_merge_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in ClientEntity 0x8946A0 (bbox merge; live: eax=mesh from vcall +0xD0, esi=out box).
- **What it must preserve:** re-does the three instructions with null tests; skip 0x894790 is the engine's own "no mesh" exit (returns esi) - yes
- **Callers and reach:** 0x8946A0: 2 callers, ClientPhysicsEntity 0x894A20, ClientPickupEntity 0x894ED0
- **Why it exists:** root cause **data**: Unresolved mesh in converted data.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0x8946C4 je 0x894790.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1749`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.ent_bbox_merge_guard`.

<a id="lf-havok-havok-client_impulse_guard"></a>

### `lf.havok.havok.client_impulse_guard`: 0x0087E048 (guard)

**What it is.** A null physics component from the lookup skips applying the impulse.

- **Site:** in DC0's function 0x0087E020, 569 bytes, +0x28; original `8B 16 8B 82 84 00 00 00`; patch: E9 <rel32 to client_impulse_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x87E020 (live: esi=result of 0x78F650, st0 = [[edi+0x44]+0xC]).
- **What it must preserve:** skip pops st0 and joins the epilogue 0x87E250 (pop edi/esi/ebx, ret 0xC) - FPU and stack yes
- **Callers and reach:** 0x87E020: 3 callers, 0x8AB920, 0x8ABB60, 0x8ABE00
- **Why it exists:** root cause **data**: Cascade of a vehicle / physics entity without its body.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); epilogue 0x87E250.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - eax is left unspecified on the skip path (the function's return value is not traced).
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1760`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.client_impulse_guard`.

<a id="lf-havok-havok-destr_radius_guard4"></a>

### `lf.havok.havok.destr_radius_guard4`: 0x00894360 (guard)

**What it is.** The vehicle mesh set's LOD-settings radius ([[[this+0x1CC]]+0x58]+0x20) returns 0.0 when unresolved.

- **Site:** in DC0's function 0x00894360, 15 bytes, at its start; original `8B 81 CC 01 00 00`; patch: E9 <rel32 to destr_radius_guard4_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** ClientVehicleEntity vtable slot (pointer at 0x1436D90); float in st0.
- **What it must preserve:** re-implements the whole body - yes
- **Callers and reach:** 0 direct callers; one vtable reference
- **Why it exists:** root cause **data**: The vehicle form of RNDR-DRAW-7: LOD settings partition not loaded.
- **The fix that would retire it:** mesh set resolution: bfbc2-tool-suite rust/bc2-install/src/levelbuild/closure.rs (RNDR-DRAW-7 closure: every partition a mesh set names, its LOD settings included, must be in a bundle the level loads) run on BFBC1 output; xenolith bundle_port MeshSet / bfbc1 upgrade_mesh_header for skipped meshes
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); same chain as 0x8D59F0.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Misnamed (mesh LOD, not destruction).
- **How it is verified:** closure check; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1771`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.destr_radius_guard4`.

<a id="lf-havok-havok-phys_slot_esi_guard"></a>

### `lf.havok.havok.phys_slot_esi_guard`: 0x005F6CDE (guard)

**What it is.** A LOD entry of a type other than 0 reaches the handle store with no instance record (esi null).

- **Site:** in DC0's function 0x005F5FC0, 4783 bytes, +0xD1E; original `85 C0 89 86 90 00 00 00`; patch: E9 <rel32 to phys_slot_esi_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x5F5FC0 (live: eax=handle from 0xC44A40, esi=instance record from the LOD type-0 path).
- **What it must preserve:** test eax kept for the je at CONT; skip joins 0x5F6DEA (the engine's null-handle target) - yes
- **Callers and reach:** vtable only (0x141BC4C)
- **Why it exists:** root cause **data**: Same mesh LOD data as PHYS_SLOT_NULL_GUARD (inferred).
- **The fix that would retire it:** mesh set resolution: bfbc2-tool-suite rust/bc2-install/src/levelbuild/closure.rs (RNDR-DRAW-7 closure: every partition a mesh set names, its LOD settings included, must be in a bundle the level loads) run on BFBC1 output; xenolith bundle_port MeshSet / bfbc1 upgrade_mesh_header for skipped meshes
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); decompiled flow: record allocated only for LOD type 0.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The handle returned by 0xC44A40 is dropped on the skip path (possible leak).
- **How it is verified:** live log of the LOD type on skip; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1782`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_slot_esi_guard`.

<a id="lf-havok-havok-client_phys_cb_guard"></a>

### `lf.havok.havok.client_phys_cb_guard`: 0x00873EC9 (guard)

**What it is.** A null physics entity argument skips its virtual call.

- **Site:** in DC0's function 0x00873EA0, 276 bytes, +0x29; original `8B 4D 08 8B 11`; patch: E9 <rel32 to client_phys_cb_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x873EA0 (thiscall, 3 stack args, ret 0xC; [ebp+8]=physics entity).
- **What it must preserve:** skip joins the epilogue 0x873EDB - yes
- **Callers and reach:** 0x873EA0: 3 callers, 0x8AB920, 0x8ABB60, 0x8ABE00
- **Why it exists:** root cause **data**: Cascade of a missing body.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** test [ebp+8] once at function entry 0x873EA0
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0x873EF0 mov edi,[ebp+8].
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Only one branch is guarded: the other branch at 0x873EF0 also dereferences [ebp+8] (mov edi,[ebp+8] ... ) unchecked.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1793`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.client_phys_cb_guard`.

<a id="lf-havok-havok-phys_body_a0_guard"></a>

### `lf.havok.havok.phys_body_a0_guard`: 0x00ACDE20 (guard)

**What it is.** A body set-up whose shape/body object (+0xA0) is null returns before its transform step.

- **Site:** in DC0's function 0x00ACDD60, 303 bytes, +0xC0; original `8B 8E A0 00 00 00 8B 01`; patch: E9 <rel32 to phys_body_a0_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in vtable method 0xACDD60 (pointer at 0x1456314; live: esi=this, edi=desc).
- **What it must preserve:** skip pops edi, esi, restores esp/ebp, ret 4 - matches the prologue and the engine epilogue 0xACDE82
- **Callers and reach:** 0 direct callers; vtable reference 0x1456314
- **Why it exists:** root cause **data**: Body object never created (Havok packfile).
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); epilogue 0xACDE82-0xACDE8C.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The skipped tail leaves [esi+0x50..0x58] unset.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1804`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.phys_body_a0_guard`.

<a id="lf-havok-havok-sp_phys_f8c_guard"></a>

### `lf.havok.havok.sp_phys_f8c_guard`: 0x00B11175 (guard)

**What it is.** Lets a CharacterEntity be constructed with a null CharacterPhysicsData (kept at +0x9C).

- **Site:** in DC0's function 0x00B110E0, 1738 bytes, +0x95; original `D9 80 8C 00 00 00`; patch: E9 <rel32 to sp_phys_f8c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in the CharacterEntity constructor 0xB110E0 (live: eax=2nd argument CharacterPhysicsData, esi=character).
- **What it must preserve:** null pushes 0.0 instead of [eax+0x8C]; continues to CONT - FPU yes
- **Callers and reach:** 0xB110E0: 1 caller, 0xB12330 (DC0 orphan, the character factory)
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** a single check at the factory 0xB12330 / constructor entry: no character without physics data (or substitute the default data)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2; 0xB11189 mov [esi+0x9C],eax.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - This guard creates the cascade: ~17 later guards (SP_PHYS_*) exist only because construction continues with +0x9C null.
- **How it is verified:** check the converted SoldierEntityData.CharacterPhysics; live: log on null; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1815`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_f8c_guard`.

<a id="lf-havok-havok-sp_phys_add_guard"></a>

### `lf.havok.havok.sp_phys_add_guard`: 0x00AF7140 (guard)

**What it is.** The model-group part factory returns null for a null PhysicsData instead of faulting at 0xAF7144.

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `8B 44 24 04 8B 50 2C`; patch: E9 <rel32 to sp_phys_add_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** vtable slot of the physics factory (pointer at 0x14575DC); thiscall(ecx, 1 stack arg PhysicsData), ret 4.
- **What it must preserve:** null returns eax = the null argument with ret 4 - yes
- **Callers and reach:** DC0 has no function here (0xAF7140 is in a region DC0 does not define); one vtable reference 0x14575DC
- **Why it exists:** root cause **data**: LEVEL-MG-3 / LOAD-MG-1: a null PhysicsData or MeshEntityType on a model group, member, forest or tree member.
- **The fix that would retire it:** bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs:247-259 (LEVEL-MG-3 check) and rust/bc2-install/src/levelbuild/gates.rs run on BFBC1 output; xenolith bfbc1 dbx.rs dangling-ref clearing is the likely source
- **Evidence:** spec rules LOAD-MG-1 (`<suite>/spec/engine/loading.md`); LEVEL-MG-3; crashes.md row 0x00AF7144.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Not in DC0 (outside any defined function): flagged.
  - Name is misleading (SP_*): it is the model-group factory of LOAD-MG-1.
  - The sibling factory 0xAF7100 reads the same [arg+0x2C] at 0xAF7104 unguarded.
- **How it is verified:** run the LEVEL-MG-3 check on BFBC1 levels; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1826`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_add_guard`.

<a id="lf-havok-havok-sp_phys_9c_guard"></a>

### `lf.havok.havok.sp_phys_9c_guard`: 0x00B090A5 (guard)

**What it is.** Skips filling the pose table from a null CharacterPhysicsData.

- **Site:** in DC0's function 0x00B090A0, 68 bytes, +0x5; original `8B 8E 9C 00 00 00`; patch: E9 <rel32 to sp_phys_9c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB090A0 (thiscall; esi=character).
- **What it must preserve:** skip joins the epilogue 0xB090E9 (pop edi/esi/ecx, ret); the return value is unused at 0xB1140F - yes
- **Callers and reach:** 1 caller, 0xB110E0
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1837`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_9c_guard`.

<a id="lf-havok-havok-sp_phys_80_guard"></a>

### `lf.havok.havok.sp_phys_80_guard`: 0x00ABECF0 (guard)

**What it is.** Skips a state update that reads MaxAscendAngle from a null CharacterPhysicsData.

- **Site:** in DC0's function 0x00ABECF0, 322 bytes, at its start; original `83 EC 08 8B 44 24 10`; patch: E9 <rel32 to sp_phys_80_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** function entry 0xABECF0 (thiscall, 2 stack args, ret 8); 2nd arg = CharacterPhysicsData (+0x80 MaxAscendAngle).
- **What it must preserve:** re-does sub esp,8 / mov eax,[esp+0x10]; null path undoes sub esp,8, ret 8 - yes
- **Callers and reach:** 1 caller, 0xAC5690
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1848`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_80_guard`.

<a id="lf-havok-havok-sp_phys_4c_guard"></a>

### `lf.havok.havok.sp_phys_4c_guard`: 0x00B03F20 (guard)

**What it is.** Skips the proxy shape set-up of a character without physics data or poses.

- **Site:** in DC0's function 0x00B03F20, 355 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to sp_phys_4c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** function entry 0xB03F20 (thiscall, no stack args, ret); [this] = character.
- **What it must preserve:** tests [this]+0x9C, +0xA0, [+0xA0], then re-does push ebp/mov ebp,esp/and esp,-16 - yes
- **Callers and reach:** 1 caller, 0xB110E0
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1859`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_4c_guard`.

<a id="lf-havok-havok-sp_phys_10_guard"></a>

### `lf.havok.havok.sp_phys_10_guard`: 0x00A9E7F0 (guard)

**What it is.** The part-entry lookup returns 0 for a null object.

- **Site:** in DC0's function 0x00A9E7F0, 92 bytes, at its start; original `8B 41 10 25 00 00 00 40`; patch: E9 <rel32 to sp_phys_10_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** function entry 0xA9E7F0 (thiscall, 2 stack args, ret 8).
- **What it must preserve:** null this returns 0 with ret 8 - matches the engine ret 8
- **Callers and reach:** 5 callers: 0x61C005, 0x631CD0, 0x633520, 0x6EBFF0, 0x8F4720 (static-group part set-up)
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Null-this guard on a 5-caller shared helper; which caller passes null is not recorded.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1870`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_10_guard`.

<a id="lf-havok-havok-sp_phys_9c_b_guard"></a>

### `lf.havok.havok.sp_phys_9c_b_guard`: 0x00B08CE0 (guard)

**What it is.** Skips building the nine character states (SOLD-PHYS-2) when there is no CharacterPhysicsData; context +0x44 and manager +0x48 stay null.

- **Site:** in DC0's function 0x00B08CE0 (spec_RTTI_PHYS), 951 bytes, at its start; original `83 EC 14 53 55`; patch: E9 <rel32 to sp_phys_9c_b_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** function entry of the state builder 0xB08CE0 (thiscall, ret).
- **What it must preserve:** tests [ecx+0x9C], re-does sub esp,0x14/push ebx/push ebp - yes
- **Callers and reach:** 1 caller, 0xB110E0
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules SOLD-PHYS-2 (`<suite>/spec/engine/soldier.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1881`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_9c_b_guard`.

<a id="lf-havok-havok-sp_phys_44_guard"></a>

### `lf.havok.havok.sp_phys_44_guard`: 0x00B0C25A (guard)

**What it is.** Skips the context state read when the state context (+0x44) was never built.

- **Site:** in DC0's function 0x00B0C240, 198 bytes, +0x1A; original `8B 4E 44 C6 46 5C 01`; patch: E9 <rel32 to sp_phys_44_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB0C240 (live: esi=character).
- **What it must preserve:** re-does both instructions (order swapped, no dependency); skip 0xB0C27E is the engine's own "state 0" target - yes
- **Callers and reach:** 7 callers (ServerSoldierEntity, entry components, 0xB110E0 ...)
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1892`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_44_guard`.

<a id="lf-havok-havok-sp_phys_c290_guard"></a>

### `lf.havok.havok.sp_phys_c290_guard`: 0x00CCC290 (guard)

**What it is.** Skips a character-proxy update whose phantom/shape (+0x10) is null.

- **Site:** in DC0's function 0x00CCC290, 55 bytes, at its start; original `56 8B 74 24 08`; patch: E9 <rel32 to sp_phys_c290_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** vtable slot (pointers 0x1487EE8, 0x148A630, 0x148E350); thiscall, 1 stack arg, ret 4.
- **What it must preserve:** tests [ecx+0x10], re-does push esi / mov esi,[esp+8] - yes
- **Callers and reach:** 0 direct callers; three vtable references
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1903`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_c290_guard`.

<a id="lf-havok-havok-sp_phys_f80_guard"></a>

### `lf.havok.havok.sp_phys_f80_guard`: 0x00B115A3 (guard)

**What it is.** Reads MaxAscendAngle (+0x80) as 0.0 from a null CharacterPhysicsData.

- **Site:** in DC0's function 0x00B110E0, 1738 bytes, +0x4C3; original `D9 81 80 00 00 00`; patch: E9 <rel32 to sp_phys_f80_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB110E0 (live: ecx = CharacterPhysicsData).
- **What it must preserve:** null pushes 0.0 instead of MaxAscendAngle - FPU yes
- **Callers and reach:** 1 caller, 0xB12330
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1914`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_f80_guard`.

<a id="lf-havok-havok-sp_phys_c250_guard"></a>

### `lf.havok.havok.sp_phys_c250_guard`: 0x00CCC247 (guard)

**What it is.** Skips the proxy step when its phantom (+0x10) is null.

- **Site:** in DC0's function 0x00CCC220, 108 bytes, +0x27; original `8B 4E 10 DC 0D 88 94 4D 01`; patch: E9 <rel32 to sp_phys_c250_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xCCC220 (thiscall, 2 stack args, ret 8; live: esi=proxy, st0 loaded).
- **What it must preserve:** null: pops st0 and joins the epilogue 0xCCC284 (pop edi/esi, ret 8); keeps the absolute fmul operand - yes
- **Callers and reach:** 9 callers (character proxy updates 0xB04090, 0xB09390, 0xB109B0, ...)
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1925`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_c250_guard`.

<a id="lf-havok-havok-sp_phys_9c_c_guard"></a>

### `lf.havok.havok.sp_phys_9c_c_guard`: 0x00B11628 (guard)

**What it is.** Skips creating the character proxy from a null CharacterPhysicsData.

- **Site:** in DC0's function 0x00B110E0, 1738 bytes, +0x548; original `8B 96 9C 00 00 00`; patch: E9 <rel32 to sp_phys_9c_c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB110E0 (live: esi=character, eax=world from vcall +0xB0).
- **What it must preserve:** null sets [esi+0xCC]=0 and joins 0xB116C6
- **Callers and reach:** 1 caller, 0xB12330
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The skip joins the success path 0xB116C6; the engine's own null result takes the error path at 0xB11647, and the store of eax to [esp+0x30] (0xB11634) is skipped.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1936`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_9c_c_guard`.

<a id="lf-havok-havok-sp_phys_44_b_guard"></a>

### `lf.havok.havok.sp_phys_44_b_guard`: 0x00B0F57B (guard)

**What it is.** Skips the state reset when the context (+0x44) is null.

- **Site:** in DC0's function 0x00B0F560, 218 bytes, +0x1B; original `8B 46 44 88 5E 5C`; patch: E9 <rel32 to sp_phys_44_b_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB0F560 (live: esi=character, ebx=0).
- **What it must preserve:** re-does both instructions; skip 0xB0F5A3 is the engine's own no-state target - yes
- **Callers and reach:** 10 callers (server soldier, entry components, network 0xB0F760 ...)
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1947`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_44_b_guard`.

<a id="lf-havok-havok-sp_phys_cb24_guard"></a>

### `lf.havok.havok.sp_phys_cb24_guard`: 0x00AF82A0 (guard)

**What it is.** Ignores a context field write ([[this+0x44]+0x24]) when the context is null.

- **Site:** in DC0's function 0x00AF82A0, 13 bytes, at its start; original `8B 41 44 8B 4C 24 04`; patch: E9 <rel32 to sp_phys_cb24_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** function entry 0xAF82A0 (thiscall, 1 stack arg, ret 4).
- **What it must preserve:** re-implements the whole setter - yes
- **Callers and reach:** 2 callers: ServerSoldierEntity 0x6C4040, ClientSoldierEntity 0x8C2BB0
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1958`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_cb24_guard`.

<a id="lf-havok-havok-sp_phys_a0_guard"></a>

### `lf.havok.havok.sp_phys_a0_guard`: 0x00B02255 (guard)

**What it is.** Skips copying the pose's values when the pose table (+0xA0) or its entry is null.

- **Site:** in DC0's function 0x00B02210, 106 bytes, +0x45; original `8B 8E A0 00 00 00`; patch: E9 <rel32 to sp_phys_a0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB02210 (13 callers; live: esi=character, eax=[esi+0x60] pose).
- **What it must preserve:** replaces 6 bytes but re-implements 9 (also mov eax,[ecx+eax*4] at 0xB0225B), so CONT = site+9 is correct; exit joins the epilogue 0xB02273 - yes
- **Callers and reach:** 13 callers (soldier entities and components)
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1969`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_a0_guard`.

<a id="lf-havok-havok-sp_phys_44_c_guard"></a>

### `lf.havok.havok.sp_phys_44_c_guard`: 0x00B0F698 (guard)

**What it is.** Returns early (0xB0F752, ret 8) when the state context (+0x44) is null.

- **Site:** in DC0's function 0x00B0F640, 281 bytes, +0x58; original `8B 4E 44 E8 D0 14 23 00`; patch: E9 <rel32 to sp_phys_44_c_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB0F640 (live: esi=character, edi=state).
- **What it must preserve:** the replaced bytes hold call 0xD40B70 (mov eax,[ecx+0x10]; ret); the entry inlines it and jumps to CONT = site+8, so the trampoline (with its unrelocated call) is never run - yes
- **Callers and reach:** 4 callers: 0x68E240, 0x6B04B0, 0x882DA0, 0x8AE1D0
- **Why it exists:** root cause **data**: one cluster with SP_PHYS_F8C (0xB11175): the CharacterEntity constructor 0xB110E0 is passed a null CharacterPhysicsData (2nd argument, kept at +0x9C); the F8C guard lets construction go on, then the pose table (+0xA0), the state builder 0xB08CE0 (context +0x44, manager +0x48) and the Havok character proxy stay empty, and each later use needs its own guard
- **The fix that would retire it:** SoldierEntityData.CharacterPhysics of the converted BFBC1 soldiers is null or incomplete: xenolith engines/frostbite/src/bfbc1/dbx.rs must map BFBC1 soldier physics to a CharacterPhysicsData with Poses and all nine States (SOLD-PHYS-1/2), or point it at BFBC2's Objects/Soldiers/Common/DefaultSoldierPhysics; add a suite check that every SoldierEntityData.CharacterPhysics resolves
- **A better hook:** retire with the cluster; if a guard stays, the one at the CharacterEntity factory 0xB12330
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); SOLD-PHYS-1, SOLD-PHYS-2: CharacterPhysicsData +0x6C States, +0x80 MaxAscendAngle; state builder 0xB08CE0; context +0x44.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The unused trampoline holds a copied rel32 call that would land at a wrong address; harmless only while nothing calls it.
- **How it is verified:** static: done; retire after the converted soldiers have a CharacterPhysicsData (live: BFBC1 SP_01 spawn with the cluster disabled); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1980`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_44_c_guard`.

<a id="lf-havok-havok-sp_phys_bd80_guard"></a>

### `lf.havok.havok.sp_phys_bd80_guard`: 0x00B2BD80 (guard)

**What it is.** Skips two virtual calls on a body slot that is null or out of a pointer range.

- **Site:** in DC0's function 0x00B2BB10, 874 bytes, +0x270; original `8B 0E 8B 11 8B 52 48`; patch: E9 <rel32 to sp_phys_bd80_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB2BB10 (2 callers; live: esi = slot holding a Havok body).
- **What it must preserve:** re-does the three loads; skip 0xB2BD95 skips both virtual calls (no pushes) - stack yes
- **Callers and reach:** 0xB2BB10: 2 callers, 0xB2BF80, 0xB32090
- **Why it exists:** root cause **data**: The body create at 0xB2BD08 returned null (see SP_PHYS_BD0A).
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** test [esi] for null only
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); opfor-host build.rs /LARGEADDRESSAWARE.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - The range checks (0x01000000 to 0x7FFF0000 on esi and [esi]) reject valid pointers under the /LARGEADDRESSAWARE host (heap above 2 GB) and low heaps: valid bodies are silently skipped.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:1991`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_bd80_guard`.

<a id="lf-havok-havok-sp_phys_bd0a_guard"></a>

### `lf.havok.havok.sp_phys_bd0a_guard`: 0x00B2BD0A (guard)

**What it is.** A body the create returned as null is not passed to 0xAAFA50.

- **Site:** in DC0's function 0x00B2BB10, 874 bytes, +0x1FA; original `8B 4C 24 18 89 06`; patch: E9 <rel32 to sp_phys_bd0a_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xB2BB10 right after the body create vcall (live: eax=new body, esi=slot).
- **What it must preserve:** stores eax to [esi] only when esi is in range; skip 0xB2BD1F skips the 0xAAFA50 call (stack balanced)
- **Callers and reach:** 0xB2BB10: 2 callers
- **Why it exists:** root cause **data**: Havok create returns null for an unconverted packfile.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** test eax for null only, after the original store
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); 0xB2BD0E mov [esi],eax.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Same false range checks as SP_PHYS_BD80 on esi and [esp+0x18].
  - When esi is "out of range" the new body is not stored to [esi] at all: the slot keeps a stale value and the body leaks.
- **How it is verified:** static; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:2002`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_bd0a_guard`.

<a id="lf-havok-havok-sp_phys_190_guard"></a>

### `lf.havok.havok.sp_phys_190_guard`: 0x007192EC (guard)

**What it is.** An explosion pack (C4 / mine) whose body create (+0x190) returned null is not added to the world.

- **Site:** in DC0's function 0x00719290, 552 bytes, +0x5C; original `8B 8E 90 01 00 00`; patch: E9 <rel32 to sp_phys_190_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in ServerExplosionPackEntity 0x719290 (vtable; live: esi=entity, edi, ebx).
- **What it must preserve:** skip 0x719306 skips both calls (their pushes are inside the range) - yes
- **Callers and reach:** 0 direct callers; three vtable references (0x1429E38, 0x1429FD0, 0x142A168)
- **Why it exists:** root cause **data**: The explosive's Havok packfile did not convert; the setter call at 0x7192E7 before it relies on PHYS_USERDATA_GUARD.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/havok.rs (port_havok_461_to_550_pc) and middleware/havok port: 5 of 226 BFBC1 packfiles fail and bundle_port.rs passes them through unconverted (EntryStatus::Skipped); make a failed port fatal or replace the asset with a BFBC2 donor, and gate the BFBC1 install on it
- **A better hook:** one guard at 0x7192D5 covering the setter as well
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); create 0x7192D1, store 0x7192D5.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - Misnamed SP_*: explosion pack, not soldier physics.
- **How it is verified:** live: place C4 on a BFBC1 level with the guard logging; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:2013`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_190_guard`.

<a id="lf-havok-havok-sp_phys_c970_guard"></a>

### `lf.havok.havok.sp_phys_c970_guard`: 0x00ABC970 (guard)

**What it is.** A null object skips a large physics routine (alloca of 0x4000).

- **Site:** in DC0's function 0x00ABC970, 710 bytes, at its start; original `53 8B DC 83 EC 08`; patch: E9 <rel32 to sp_phys_c970_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** function entry 0xABC970 (thiscall, 3 stack args, ret 0xC).
- **What it must preserve:** null this returns 0 with ret 0xC (matches 0xABCC33); re-does push ebx/mov ebx,esp/sub esp,8 - yes
- **Callers and reach:** 1 caller, 0x631960
- **Why it exists:** root cause **unknown**: Which object is null at 0x631960 is not traced; likely a missing body (cascade).
- **A better hook:** guard at the caller 0x631960
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); ret 0xC at 0xABCC33.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** live log of the caller; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:2024`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_phys_c970_guard`.

<a id="lf-havok-havok-sp_cb22b0_guard"></a>

### `lf.havok.havok.sp_cb22b0_guard`: 0x00CB22B0 (guard)

**What it is.** Skips removing an entity when the world pointer is below 0x10000 or fails IsBadWritePtr / IsBadReadPtr.

- **Site:** in DC0's function 0x00CB22B0, 227 bytes, at its start; original `83 EC 08 56 8B F1`; patch: E9 <rel32 to sp_cb22b0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** function entry 0xCB22B0 (thiscall ecx=Havok world, 1 stack arg entity, ret 4).
- **What it must preserve:** saves eax/ecx/edx around the probe, re-does sub esp,8/push esi/mov esi,ecx - yes; flags clobbered (dead)
- **Callers and reach:** 23 callers (the entity remove of the Havok world; the character path 0xB0F5B3 among them)
- **Why it exists:** root cause **unknown**: A bad world pointer here is a use-after-free or a world never created; on BFBC1 the character cascade passes [[char+0x58]+0xA230]+0x20 while its proxy was never built (not traced).
- **A better hook:** guard the specific caller (0xB0F5B3 / the character tear-down) on a precise condition
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); commit b69dc20 "Guard hkpWorld::removeEntity (0x00CB22B0)".
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:**
  - IsBadWritePtr / IsBadReadPtr on every call of a hot, shared Havok function: racy, can consume guard pages, and hides use-after-free instead of reporting it.
  - It tests the world (ecx), not the entity argument.
- **How it is verified:** live: log the caller on skip; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence low.
- **History:** added 2026-11-26 b69dc20 "Guard hkpWorld::removeEntity (0x00CB22B0) and stricmp" (in levelfix.rs); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:2035`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.sp_cb22b0_guard`.

<a id="lf-havok-havok-ent_bbox_mesh_guard"></a>

### `lf.havok.havok.ent_bbox_mesh_guard`: 0x007D49FF (guard)

**What it is.** A weapon whose mesh or its bounds object is missing reports "no box" (false).

- **Site:** in DC0's function 0x007D4900, 308 bytes, +0xFF; original `8B 09 8B 41 44`; patch: E9 <rel32 to ent_bbox_mesh_guard_entry> + 0 x 90.
- **Gate:** era: bfbc1 (install(mode) returns after PART_SETUP unless the initial mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in ClientWeaponComponent 0x7D4900 (vtable 0x1430DC8; live: ecx = mesh slot, esi=out).
- **What it must preserve:** skip returns al=0 with pop edi/esi, mov esp,ebp, pop ebp, ret 4 = the engine epilogue at 0x7D49F7 - yes
- **Callers and reach:** 0 direct callers; vtable reference 0x1430DC8
- **Why it exists:** root cause **data**: Converted BFBC1 weapon with an unresolved mesh.
- **The fix that would retire it:** xenolith engines/frostbite/src/bfbc1/dbx.rs (DbxSchemaRules::bfbc1_to_fb15, clear_dangling_refs) leaves null mesh / physics references; resolve them (or donor-substitute), then run the suite gates on BFBC1 output: bfbc2-tool-suite rust/bc2-formats/src/dbxedit/check.rs (LEVEL-MG-3) and rust/bc2-install/src/levelbuild/closure.rs (every partition a mesh set names is in a loaded bundle)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); epilogue 0x7D49F5-0x7D49FC.
- **OPFOR:** absent (no OPFOR C++ equivalent; OPFOR C++ has no BFBC1 mode)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace (BFBC1 SP guards; no round named); changed 2026-11-27 911dea4 modularize levelfix (levelfix.rs split; moved into levelfix/havok.rs); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/havok.rs:2046`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_havok.toml`, id `lf.havok.havok.ent_bbox_mesh_guard`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/levelfix_havok.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
