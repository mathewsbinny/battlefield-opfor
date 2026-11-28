# Level-fix guards: texture binding, shaders, mesh LOD, string compare, the fault helpers

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 14 sites: 6 retire, 5 fix, 2 replace, 1 keep.

The level-fix guards are installed once at host start from the start era (`levelfix::install(initial_mode)`). See
[levelfix.md](levelfix.md) for what the family is, the root-cause classes and the retirement plan.

The render guards (`levelfix/render.rs`: the pixel and vertex shader resource bindings 0x9BC68E / 0x9BC661 in every
era, and 8 BFBC1-only shader, post-effect and mesh LOD guards), the UI guards (`levelfix/ui.rs`: OPFOR's string
compare 0x4304D0 that makes "onslaught" and "airsuperiority" equal "conquest", and an allocator guard), the pointer
helpers (`levelfix/mod.rs`: IsBadReadPtr / IsBadWritePtr based) and the fault handling.

**The texture-binding root cause (HK0).** In OPFOR's log the "dead view" is almost always 0xFFFFFFFF (752 of 802 slot
lines), the engine's handle for a texture it never resolved: a shader-database parameter block naming a texture no
loaded bundle holds, from the WW2 / console shader database staging. Fix: check each program's texture records
against the level's textures (`program_lookup.py` already maps the guids). The Rust port dropped OPFOR's per-draw
report (program guid and texture name) and its check that a view's QueryInterface lies in the D3D module: restore the
report so a run can name the texture.

**The fault handling.** The vectored exception handler lives in `main.rs`, not `seh.rs` (`seh.rs` is a frame-based
try/except helper, which does resume after a handled fault). The handler is registered first (OPFOR's last), so it
logs every first-chance fault as a CRASH line, including each IsBad*Ptr probe that hits bad memory; it formats
strings and writes a file inside the handler (unsafe on a stack overflow or a corrupt heap). Register it last and
write from a preallocated buffer. The IsBad*Ptr helpers are racy and swallow guard pages: replace them with the
frame-based helper at the few sites that need it.

**Bugs (HK0).** 0x975DF0 hides one-level meshes with null LOD settings that DICE would draw; 0x5D2070 leaves the mesh
pointer and flags uninitialised; 0x40A410 allocates from the global operator new when the allocator pointer looks
bad, and that memory is later freed through another allocator.

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`lf.render.ps_bind`](#lf-render-ps_bind) | 0x009BC68E | detour | all | **fix** | 3 |
| [`lf.render.vs_bind`](#lf-render-vs_bind) | 0x009BC661 | detour | all | **fix** | 1 |
| [`lf.render.mesh_model_init`](#lf-render-mesh_model_init) | 0x005D2070 | detour | bfbc1 | **fix** | 1 |
| [`lf.render.mesh_model_res_null`](#lf-render-mesh_model_res_null) | 0x005D20D4 | guard | bfbc1 | **retire** | 0 |
| [`lf.render.render_param_guard`](#lf-render-render_param_guard) | 0x0098BD66 | guard | bfbc1 | **retire** | 1 |
| [`lf.render.shader_db_lookup_guard`](#lf-render-shader_db_lookup_guard) | 0x009C28A9 | guard | bfbc1 | **retire** | 1 |
| [`lf.render.postfx_tex_size_guard`](#lf-render-postfx_tex_size_guard) | 0x00BDFA30 | guard | bfbc1 | **retire** | 0 |
| [`lf.render.mesh_lod_select_guard`](#lf-render-mesh_lod_select_guard) | 0x00975DF0 | guard | bfbc1 | **fix** | 1 |
| [`lf.render.render_bucket_guard`](#lf-render-render_bucket_guard) | 0x00970D52 | guard | bfbc1 | **retire** | 1 |
| [`lf.render.mesh_set_lod_guard`](#lf-render-mesh_set_lod_guard) | 0x005CA970 | guard | bfbc1 | **retire** | 0 |
| [`lf.ui.str_eq`](#lf-ui-str_eq) | 0x004304D0 | detour | all | **keep** | 2 |
| [`lf.ui.sp_alloc_guard`](#lf-ui-sp_alloc_guard) | 0x0040A410 | guard | bfbc1 | **replace** | 4 |
| [`lf.seh.seh`](#lf-seh-seh) | host code (no exe address) | guard | all | **fix** -> fixed (HK1b) | 5 |
| [`lf.mod.opfor_is_bad_ptrs`](#lf-mod-opfor_is_bad_ptrs) | host code (no exe address) | guard | all | **replace** | 6 |

## Trail, site by site

<a id="lf-render-ps_bind"></a>

### `lf.render.ps_bind`: 0x009BC68E (detour)

**What it is.** Before PSSetShaderResources, empties each slot in the dirty range whose view is not a live Direct3D (or RenderDoc) view.

- **Site:** in DC0's function 0x009BC230 (spec_state_flush), 1429 bytes, +0x45E; original `8B 17 8B 52 20`; patch: E9 <rel32 to ps_bind_entry>.
- **Gate:** always (every era, as OPFOR) (era `all`).
- **Convention:** mid-function in the state flush 0x9BC230 (ebx = state cache, edi = context, esi = program record); entry pushad/pushfd, calls opfor_check_views(ebx, 0x144, 0x214, 0x21C), restores, jumps to the trampoline.
- **What it must preserve:** yes: all registers and flags restored; trampoline (mov edx,[edi] / mov edx,[edx+0x20]) has no relative branch and is executed
- **Callers and reach:** 1 (0x9CEF10): every draw's state flush (hot path, render thread)
- **Why it exists:** root cause **data**: OPFOR's draw log (game\logs\opfor.log: 752 "released view FFFFFFFF" slot lines, 56 per-draw lines all FFFFFFFF; only one burst of 50 dangling-pointer lines, in the main menu) shows the "dead view" is almost always 0xFFFFFFFF, the engine's handle for a texture it never resolved, not a released view. A program's parameter block names a texture (slots 1, 8, 10, 11) that no loaded bundle holds: translated or donor-cloned shader DB entries of the WW2 / console installs whose texture records do not match the level's textures.
- **The fix that would retire it:** WW2 / console shader DB staging (wake_install / the suite's bc2_install shader-DB step): check every program's texture records against the level's and the common bundles' textures, using program_lookup.py's guid map; fix or re-point the entries
- **A better hook:** where the program's texture records become slot values (OPFOR notes 0x9B5CA0 reads the blocks): substitute a default texture for the 0xFFFFFFFF handle once, instead of a per-draw scan
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`), RNDR-CRASH-2 (`<suite>/spec/engine/rendering.md`); replaced bytes: mov edx, dword ptr [edi] / mov edx, dword ptr [edx + 0x20]; DC0: containing function 0x009BC230 (spec_state_flush), 1 callers, status ok, confirmed True.
- **OPFOR:** levelfix.cpp PsBindEntry / VsBindEntry + CheckViews (kPsBind 0x9BC68E / kVsBind 0x9BC661): same hook; differs (OPFOR logs each distinct draw with program guid, empty slots and the texture names, srvcheck_rules.h; checks QueryInterface lies in the same d3d module; SEH instead of IsBadReadPtr)
- **Risks and defects found by HK0:**
  - Regression from OPFOR: the per-draw report (program guid, empty slots, the texture each parameter block names; srvcheck_rules.h) was not ported, so the data fault can no longer be traced.
  - view_looks_live accepts any vtable inside the first d3d1x module seen and skips OPFOR's check that QueryInterface lies in the same module; a freed view whose memory was reused by another D3D object passes.
  - IsBadReadPtr on every bound view of every flush in every era; when the probe faults, the host VEH (registered first) logs it as a CRASH line.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted: a view check (opfor_check_views) with no single reject path; a cleared view is not a data fault.
- **Code:** `crates/opfor-host/src/levelfix/render.rs:308`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.ps_bind`.

<a id="lf-render-vs_bind"></a>

### `lf.render.vs_bind`: 0x009BC661 (detour)

**What it is.** As PS_BIND for the vertex shader slots.

- **Site:** in DC0's function 0x009BC230 (spec_state_flush), 1429 bytes, +0x431; original `8B 17 8B 52 64`; patch: E9 <rel32 to vs_bind_entry>.
- **Gate:** always (every era, as OPFOR) (era `all`).
- **Convention:** as PS_BIND (opfor_check_views(ebx, 0xC4, 0x210, 0x218); VSSetShaderResources).
- **What it must preserve:** yes
- **Callers and reach:** as PS_BIND
- **Why it exists:** root cause **data**: OPFOR's draw log (game\logs\opfor.log: 752 "released view FFFFFFFF" slot lines, 56 per-draw lines all FFFFFFFF; only one burst of 50 dangling-pointer lines, in the main menu) shows the "dead view" is almost always 0xFFFFFFFF, the engine's handle for a texture it never resolved, not a released view. A program's parameter block names a texture (slots 1, 8, 10, 11) that no loaded bundle holds: translated or donor-cloned shader DB entries of the WW2 / console installs whose texture records do not match the level's textures.
- **The fix that would retire it:** WW2 / console shader DB staging (wake_install / the suite's bc2_install shader-DB step): check every program's texture records against the level's and the common bundles' textures, using program_lookup.py's guid map; fix or re-point the entries
- **A better hook:** as PS_BIND
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`), RNDR-CRASH-2 (`<suite>/spec/engine/rendering.md`); replaced bytes: mov edx, dword ptr [edi] / mov edx, dword ptr [edx + 0x64]; DC0: containing function 0x009BC230 (spec_state_flush), 1 callers, status ok, confirmed True.
- **OPFOR:** levelfix.cpp PsBindEntry / VsBindEntry + CheckViews (kPsBind 0x9BC68E / kVsBind 0x9BC661): same hook; differs (OPFOR logs each distinct draw with program guid, empty slots and the texture names, srvcheck_rules.h; checks QueryInterface lies in the same d3d module; SEH instead of IsBadReadPtr)
- **Risks and defects found by HK0:**
  - As PS_BIND.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted: as lf.render.ps_bind.
- **Code:** `crates/opfor-host/src/levelfix/render.rs:318`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.vs_bind`.

<a id="lf-render-mesh_model_init"></a>

### `lf.render.mesh_model_init`: 0x005D2070 (detour)

**What it is.** MeshModel init with a null mesh asset: fills the six LOD slots with -1 and returns.

- **Site:** in DC0's function 0x005D2070, 155 bytes, at its start; original `83 7C 24 0C 01 56 57`; patch: E9 <rel32 to detour_mesh_model_init> + 2 x 90.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** thiscall(ecx = MeshModel, asset, a1, a2; ret 0xC); detour fastcall with 3 stack args - matches.
- **What it must preserve:** yes: trampoline copies cmp [esp+0xC],1 / push esi / push edi (no relative branch)
- **Callers and reach:** 3 (0x5D70C0, 0x5D7100, ClientStaticModelEntity 0x8F9070)
- **Why it exists:** root cause **data**: A static model entity whose MeshAsset is null: converted data naming a mesh that did not convert or resolve.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): every StaticModelEntityData.Mesh resolves (or the entity is dropped)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: cmp dword ptr [esp + 0xc], 1 / push esi / push edi; DC0: containing function 0x005D2070, 3 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Leaves [this+0] (the mesh resource normally set by 0x459530) and the +0x22..+0x24 flags uninitialised; later users test [this] for null (MESH_SET_LOD_GUARD) and fault on a garbage non-null value.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:331`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.mesh_model_init`.

<a id="lf-render-mesh_model_res_null"></a>

### `lf.render.mesh_model_res_null`: 0x005D20D4 (guard)

**What it is.** MeshModel init: an asset whose mesh resource [esi] did not resolve returns early.

- **Site:** in DC0's function 0x005D2070, 155 bytes, +0x64; original `8B 06 8B 48 0C`; patch: E9 <rel32 to mesh_model_res_null_entry>.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x5D2070 (8 bytes of cdecl args still on the stack).
- **What it must preserve:** yes: add esp,8 / pop edi / pop esi / ret 0xC matches the frame
- **Callers and reach:** as MESH_MODEL_INIT
- **Why it exists:** root cause **data**: The mesh asset names a .res mesh that no loaded bundle holds.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): every converted MeshAsset's mesh resource is staged in a bundle the level loads
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esi] / mov ecx, dword ptr [eax + 0xc]; DC0: containing function 0x005D2070, 3 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:342`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.mesh_model_res_null`.

<a id="lf-render-render_param_guard"></a>

### `lf.render.render_param_guard`: 0x0098BD66 (guard)

**What it is.** Draw-record builder: a null program (or part) copies zero vectors instead of faulting at 0x98BD6E.

- **Site:** in DC0's function 0x0098BCE0 (spec_draw_record_builder), 294 bytes, +0x86; original `8B 44 24 18 0F 10 48 10 0F 10 42 08`; patch: E9 <rel32 to render_param_guard_entry> + 7 x 90.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in the draw-record builder 0x98BCE0 (cdecl; edx = [state+8] program, [esp+0x18] mesh part).
- **What it must preserve:** yes for registers: eax reloaded at 0x98BD72; xmm0/xmm1 set to zero when null
- **Callers and reach:** 1 (0x9C8400)
- **Why it exists:** root cause **data**: RNDR-DRAW-6: a mesh part with no program for its layout (a mesh without entries in the level's databases, SHDB-LVL-1/2; BFBC1's Xbox-typed databases).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): give every mesh part a program for its own layout and its instanced layout (SHDB-LVL-2), as wake_install does for WW2
- **A better hook:** skip the draw (no record) in the caller 0x9C8400 when [state+8] is null, instead of building a record with a null program
- **Evidence:** spec rules RNDR-DRAW-6 (`<suite>/spec/engine/rendering.md`), SHDB-LVL-1 (`<suite>/spec/formats/shaderdb.md`), SHDB-LVL-2 (`<suite>/spec/formats/shaderdb.md`); replaced bytes: mov eax, dword ptr [esp + 0x18] / movups xmm1, xmmword ptr [eax + 0x10] / movups xmm0, xmmword ptr [edx + 8]; DC0: containing function 0x0098BCE0 (spec_draw_record_builder), 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The record is built with a null program and zero vectors; whatever later reads the program from the record is not protected.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:353`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.render_param_guard`.

<a id="lf-render-shader_db_lookup_guard"></a>

### `lf.render.shader_db_lookup_guard`: 0x009C28A9 (guard)

**What it is.** Program lookup by key hash: a null table returns "not found".

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `8B 4E 0C 0B D0`; patch: E9 <rel32 to shader_db_lookup_guard_entry>.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in a cdecl hash lookup (key, table, flag) starting 0x9C26B0 (3 callers: 0x9C2ADC, 0x9C308C, 0x9C367C).
- **What it must preserve:** yes: skip 0x9C28CE is DICE's own "not found" epilogue (returns 0)
- **Callers and reach:** 3 direct (0x9C2ADC, 0x9C308C, 0x9C367C); DC0 has no function here (region not defined)
- **Why it exists:** root cause **data**: The level's shader database lacks the table for this lookup (BFBC1 levels with Xbox-typed or unreferenced databases).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): stage PC databases for every BFBC1 level
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0xc] / or edx, eax.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - DC0 has no function at 0x9C28A9 (its start 0x9C26B0 is missing from the database): flagged.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:364`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.shader_db_lookup_guard`.

<a id="lf-render-postfx_tex_size_guard"></a>

### `lf.render.postfx_tex_size_guard`: 0x00BDFA30 (guard)

**What it is.** Post-process: a null texture gives 0 inverse sizes instead of a crash.

- **Site:** in DC0's function 0x00BDDA10, 9048 bytes, +0x2020; original `8B 11 8B 42 20`; patch: E9 <rel32 to postfx_tex_size_guard_entry>.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0xBDDA10 (9 KB post-process set-up; ecx = ITexture from [esp+0x80]).
- **What it must preserve:** yes: null path stores 0 in the 1/width slot [esp+0x10], fldz stands in for 1/height, re-creates the lea ecx,[esp+0x4F0] the next push needs, joins 0xBDFA88
- **Callers and reach:** 2 (0xBDFD80, 0xBE0680)
- **Why it exists:** root cause **data**: A post-process / UI texture that did not resolve for the converted level.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): stage the textures the level's post-process data names
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edx, dword ptr [ecx] / mov eax, dword ptr [edx + 0x20]; DC0: containing function 0x00BDDA10, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:375`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.postfx_tex_size_guard`.

<a id="lf-render-mesh_lod_select_guard"></a>

### `lf.render.mesh_lod_select_guard`: 0x00975DF0 (guard)

**What it is.** LOD select: a null mesh or null LOD settings (+0x58) returns 0xFF (no level).

- **Site:** in DC0's function 0x00975DF0, 206 bytes, at its start; original `8B 44 24 04 8B 48 40`; patch: E9 <rel32 to mesh_lod_select_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** cdecl(mesh, ..., distance) at the entry; plain ret; result in al.
- **What it must preserve:** flow yes
- **Callers and reach:** 3 (0x5F3670, 0x975F50, 0x975F70)
- **Why it exists:** root cause **data**: RNDR-DRAW-7: a mesh set whose LOD settings resolve nowhere.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion): every mesh set's LodSettings partition is in a bundle the level loads (or re-pointed to DefaultMeshLodSettings)
- **Evidence:** spec rules RNDR-DRAW-7 (`<suite>/spec/engine/rendering.md`); replaced bytes: mov eax, dword ptr [esp + 4] / mov ecx, dword ptr [eax + 0x40]; DC0: containing function 0x00975DF0, 3 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - DICE returns 0 for a one-level mesh (count 1) without reading +0x58; the guard returns 0xFF for it when +0x58 is null, hiding a mesh the engine would draw.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:386`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.mesh_lod_select_guard`.

<a id="lf-render-render_bucket_guard"></a>

### `lf.render.render_bucket_guard`: 0x00970D52 (guard)

**What it is.** Render bucket walk: a bucket table below 0x10000 or with a null +0x10 is skipped.

- **Site:** in DC0's function 0x00970CC0, 957 bytes, +0x92; original `33 F6 39 32 89 74 24 1C`; patch: E9 <rel32 to render_bucket_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** mid-function in 0x970CC0 (edx = bucket table).
- **What it must preserve:** yes: re-does xor/mov/cmp and leaves the flags for the jbe at CONT 0x970D5A; skip 0x970F66 is DICE's "empty" target
- **Callers and reach:** 1 (0x97E990)
- **Why it exists:** root cause **data**: A render bucket without its item array, for converted meshes.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: xor esi, esi / cmp dword ptr [edx], esi / mov dword ptr [esp + 0x1c], esi; DC0: containing function 0x00970CC0, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Also skips a table with a non-zero count and null +0x10, which DICE would walk (the meaning of +0x10 is assumed).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:397`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.render_bucket_guard`.

<a id="lf-render-mesh_set_lod_guard"></a>

### `lf.render.mesh_set_lod_guard`: 0x005CA970 (guard)

**What it is.** setLod: a null MeshModel, mesh or +0x44 returns without setting +0x22.

- **Site:** in DC0's function 0x005CA970, 22 bytes, at its start; original `8B 01 8B 50 44`; patch: E9 <rel32 to mesh_set_lod_guard_entry>.
- **Gate:** era: bfbc1 (render::install: after PS/VS_BIND, returns unless the start mode is Bfbc1) (era `bfbc1`).
- **Convention:** thiscall(ecx = MeshModel, 1 arg; ret 4) at the entry.
- **What it must preserve:** yes: null path ret 4
- **Callers and reach:** 8 (ClientSkinnedMesh / Track / Weapon components, 0x8772E0, ...)
- **Why it exists:** root cause **data**: As MESH_MODEL_INIT (MeshModel with no mesh).
- **The fix that would retire it:** As MESH_MODEL_INIT
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [ecx] / mov edx, dword ptr [eax + 0x44]; DC0: containing function 0x005CA970, 8 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/render.rs:408`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.render.mesh_set_lod_guard`.

<a id="lf-ui-str_eq"></a>

### `lf.ui.str_eq`: 0x004304D0 (detour)

**What it is.** "onslaught" and "airsuperiority" compare equal to the "conquest" literal (flag HUD, loading text).

- **Site:** in DC0's function 0x004304D0 (spec_OPFOR_s), 187 bytes, at its start; original `8B 4C 24 08 8B C1`; patch: E9 <rel32 to detour_str_eq> + 1 x 90.
- **Gate:** always (every era; OPFOR installs it only if 0x142ABD8 reads "conquest", the Rust does not check) (era `all`).
- **Convention:** cdecl(EaString*, const char*) -> bool; detour cdecl - matches.
- **What it must preserve:** yes: trampoline copies mov ecx,[esp+8] / mov eax,ecx (no relative branch)
- **Callers and reach:** 95 per DC0 (341 direct call sites): the engine's string == C-string compare; the 7 UiManager sites pass the "conquest" literal
- **Why it exists:** root cause **n/a**: Not a fault guard: a mode-name mapping (ONS-MODE-3).
- **Evidence:** spec rules GMD-NEW-2 (`<suite>/spec/engine/gamemodes.md`), GMD-SW-1 (`<suite>/spec/engine/gamemodes.md`), MENU-HUD-4 (`<suite>/spec/engine/menus.md`), MOD-FIX-1 (`<suite>/spec/engine/module.md`), ONS-MODE-1 (`<suite>/spec/engine/onslaught.md`), ONS-MODE-3 (`<suite>/spec/engine/onslaught.md`); replaced bytes: mov ecx, dword ptr [esp + 8] / mov eax, ecx; DC0: containing function 0x004304D0 (spec_OPFOR_s), 105 callers, status ok, confirmed True.
- **OPFOR:** levelfix.cpp StrEqDetour (kStrEq 0x4304D0): same hook; differs (OPFOR gates on the literal and uses __try)
- **Risks and defects found by HK0:**
  - The Rust does not check that 0x142ABD8 reads "conquest" before installing, as OPFOR does.
  - Reads the string bytes without fault protection (OPFOR used __try); a dangling EaString faults inside the detour.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted: an extension (Onslaught / Air Superiority compare as Conquest), not a guard.
- **Code:** `crates/opfor-host/src/levelfix/ui.rs:84`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.ui.str_eq`.

<a id="lf-ui-sp_alloc_guard"></a>

### `lf.ui.sp_alloc_guard`: 0x0040A410 (guard)

**What it is.** An allocator object pointer outside 0x01000000..0x7FFF0000 allocates from the global heap instead.

- **Site:** in DC0's function 0x0040A410, 6 bytes, at its start; original `8B 01 8B 00 FF E0`; patch: E9 <rel32 to sp_alloc_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (era `bfbc1`).
- **Convention:** the allocator thunk (ecx = allocator, jmp [vtable+0]); callers pass (size, alignment), callee pops 8.
- **What it must preserve:** flow yes on the good path; the bad path calls 0x420DB0(size) (global operator new, 1468 callers) and ret 8
- **Callers and reach:** 18 functions per DC0 (46 direct call sites): every EASTL container allocation through an allocator object
- **Why it exists:** root cause **data**: An EASTL container whose allocator pointer was overwritten (same corruption class as the trie / pool guards).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **A better hook:** none: find the overwrite (the trie / pool corruption root cause) instead
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [ecx] / mov eax, dword ptr [eax] / jmp eax; DC0: containing function 0x0040A410, 28 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The block comes from a different allocator than the one that will free it (through the same garbage allocator pointer or a repaired one): heap corruption later.
  - The alignment argument is ignored.
  - Any allocator object above 0x7FFF0000 (LAA host) or below 16 MB is called invalid and silently rerouted.
  - Blanket guard on a shared helper with 46 call sites.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **replace**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/ui.rs:100`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.ui.sp_alloc_guard`.

<a id="lf-seh-seh"></a>

### `lf.seh.seh`: host code (no exe address) (guard)

**What it is.** seh.rs: the host's __try/__except: a fault the filter accepts (all, with no filter) ends the guarded game call and RESUMES after it; a declined fault continues the search. veh_logger: logs access violation, illegal instruction, divide by zero, stack overflow, heap corruption and breakpoint with registers and image return addresses, then CONTINUE_SEARCH (never resumes them); returns CONTINUE_EXECUTION only for the SetThreadName notification 0x406D1388; stays silent while seh::guarded().

- **Site:** .
- **Gate:** always (seh: when a diag guard runs; VEH: installed at host start) (era `all`).
- **Convention:** levelfix/seh.rs is NOT a vectored handler: it is a frame-based SEH guard (an EXCEPTION_REGISTRATION pushed on fs:[0], handler listed with .safeseh) used by levelfix/diag.rs (seh::call, read_u32, read_cstr). The vectored handler is main.rs:260 veh_logger (AddVectoredExceptionHandler(1, ...), registered first)..
- **What it must preserve:** seh::call: saves ebx/esi/edi/ebp, unwinds the frames above with RtlUnwind, resumes after the call with edx = 1; Rust frames between are not dropped (documented)
- **Callers and reach:** seh::call / read_u32 / read_cstr: levelfix/diag.rs only (the six OPFOR level-load guards / probes). veh_logger: every exception in the process.
- **Why it exists:** root cause **n/a**: Infrastructure, not a fault guard.
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`); main.rs:260 AddVectoredExceptionHandler(1, veh_logger); OPFOR levelfix.cpp:827 AddVectoredExceptionHandler(0, &CrashLogger) // last among the vectored handlers.
- **OPFOR:** levelfix.cpp CrashLogger: AddVectoredExceptionHandler(0, ...) - registered LAST among vectored handlers; GuardEnter/GuardLeave = seh::enter/leave. The Rust VEH differs: registered first.
- **Risks and defects found by HK0:**
  - veh_logger is registered first (AddVectoredExceptionHandler(1, ...)), so it logs first-chance faults that a frame handler would handle: every IsBadReadPtr / IsBadWritePtr probe that hits bad memory (PS/VS_BIND views, trie / pool / list guards) and any engine or driver __try fault is written as a "CRASH" line. OPFOR registers last (0).
  - veh_logger formats strings, allocates and appends to opfor_crash.log inside the handler: on 0xC00000FD (stack overflow) there is no stack for that, and on 0xC0000374 or a fault inside the heap with its lock held the allocation can deadlock.
  - veh_logger reads 64 stack words and, at 0x49EA77, [edi+4] and its name pointer without fault protection: a fault inside the handler re-enters exception dispatch.
  - seh::call resuming after a fault in an engine call abandons any engine lock taken by the unwound frames (engine C++ does not release them on SEH unwind): a later deadlock instead of a crash.
  - The brief's "levelfix/seh.rs vectored exception handler" is in main.rs, not seh.rs.
- **How it is verified:** static: done; live: register the VEH last (0) and compare CRASH lines in a session that exercises the IsBadReadPtr guards; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static; live L2: a guarded IsBad probe writes no CRASH line; a real crash writes one CRASH line with 'first-chance faults before: N' to both logs
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1b):** fixed (HK1b).
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the vectored handler is registered last (just before the engine's entry) and only counts first-chance faults into atomics (no formatting, no file); the crash is reported by the top-level filter (SetUnhandledExceptionFilter; the exe's own call is routed to hook_set_unhandled_filter so the host's stays first and calls the engine's), which formats outside the vectored handler and hands the line to the logger thread (opfor_host.log and opfor_crash.log), waiting at most 1.5 s for it to be written.
- **Code:** `crates/opfor-host/src/levelfix/seh.rs:150 (call); crates/opfor-host/src/main.rs:130 (veh_logger), :260 (registration)`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.seh.seh`.

<a id="lf-mod-opfor_is_bad_ptrs"></a>

### `lf.mod.opfor_is_bad_ptrs`: host code (no exe address) (guard)

**What it is.** Pointer plausibility probes for the guards; view_looks_live also identifies live D3D views by their vtable's module (d3d1x or renderdoc.dll) and caches that module's range.

- **Site:** .
- **Gate:** with the guards that call them (era `all`).
- **Convention:** cdecl helpers called from the naked guard entries (eax/ecx/edx clobbered: callers save them).
- **What it must preserve:** callers push eax/ecx/edx around each call (checked in trie.rs entries); render entries use pushad/pushfd
- **Callers and reach:** view_looks_live / opfor_check_views: PS_BIND, VS_BIND (every draw); opfor_is_bad_ptr (IsBadReadPtr 4 bytes): TRIE_KEY_4BCB5D, SP_LIST_4968, trie_append_key_bounded; opfor_is_bad_pool_ptr (IsBadWritePtr 4): the four POOL guards; opfor_is_bad_write_ptr (IsBadWritePtr p..p+8 and IsBadReadPtr p-8..p): TRIE_FIND_PTR, TRIE_LEAF, TRIE_INS_PTR, SP_POOL_4CF9, SP_4CF9A6, trie_node_valid
- **Why it exists:** root cause **n/a**: Helpers.
- **A better hook:** seh::read_u32-style frame-guarded reads (already in seh.rs) instead of IsBad*Ptr
- **Evidence:** spec rules RNDR-CRASH-2 (`<suite>/spec/engine/rendering.md`); mod.rs:45-155; crates/opfor-host/build.rs:44 /LARGEADDRESSAWARE.
- **OPFOR:** levelfix.cpp ViewLooksLive / ViewLooksLiveSlow (SEH, QueryInterface-in-same-module check, up to 4 module ranges); no IsBad* use
- **Risks and defects found by HK0:**
  - IsBadWritePtr tests by writing back the bytes it reads (a read-modify-write probe): on a pool header or trie node another thread is writing, it can undo that write.
  - IsBad*Ptr touching a PAGE_GUARD page consumes the guard (a wild pointer into another thread's stack guard page breaks that stack's growth later); Microsoft documents both functions as unsafe and obsolete.
  - They only detect unmapped pages: freed-but-committed heap passes, so use-after-free is not caught - the corruption they react to is mostly in committed memory.
  - Each probe that faults is logged as a CRASH by the first-registered VEH (lf.seh.seh).
  - The callers' own range tests disagree (0x01000000, 0x02000000, 0x50000000, 0x60000000, 0x7FFF0000) and several reject the LAA host's upper 2 GB outright.
  - view_looks_live: fast path trusts any vtable in the first cached module and skips OPFOR's QueryInterface-in-module check; only one module range is kept.
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **replace**, confidence high.
- **History:** added 2026-11-26 68d3323 initial battlefield-opfor Rust workspace; changed 2026-11-27 911dea4 modularize levelfix; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - the helpers count nothing themselves: each guard counts its own reject; changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/mod.rs:45-155`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`, id `lf.mod.opfor_is_bad_ptrs`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/levelfix_render_ui.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
