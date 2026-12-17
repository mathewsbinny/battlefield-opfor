---
title: Host patches
type: readme
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Host patches

This folder is the reference for every site where battlefield-opfor's engine host (`crates/opfor-host`, built as
`OPFOREngine.exe`) changes `BFBC2Game.exe` PC build 795745: each hook, byte patch, guard and probe, with its address,
original bytes, gate, reason and risks. Read it before you add, change or retire a site.

**Static only:** the per-site sections come from an audit against the executable and its decompiled database, not
from a live run. Their verdicts (keep, fix, replace, retire) and counts are the audit's; code changed since then is
checked by the host's own test (below), not by these pages.

## How the host patches the engine
- `OPFOREngine.exe` maps the user's `BFBC2Game.exe` itself, as `engine/frostbite.bin`, at its native base 0x00400000
  (no relocations, no SafeSEH, a small TLS block), resolves its imports (some of them to host functions: the network
  guard, the user-data redirect, the VFS) and writes its code patches **before the engine's first instruction**, so
  no thread has to be suspended. A few writes happen later at run time (the stats listener's vtable slot at the first
  join, the prompts' platform string on every input-device change, the Present slot).
- A **detour** (`hooks::install_detour`) checks the expected bytes, copies them verbatim into a 64-byte trampoline
  followed by a jump back, and writes `E9 rel32` plus `90` padding over the target. It does **not** relocate relative
  branches or calls. Every site whose replaced bytes hold one never runs its trampoline (the naked entry
  re-implements the instruction with its absolute target). A rule for new sites: no relative instruction in the
  copied bytes of a detour whose trampoline is called.
- A **mid-function guard** is a detour to a naked assembly entry that re-does the replaced instructions, tests a
  condition and jumps on to `*_CONT` (the site plus its length, or a later point whose instructions it also re-does)
  or `*_SKIP`.
- A **byte patch** (`hooks::patch_verified`) compares the whole original and writes the replacement.
- The **level-fix guards** are installed once, from the era the host starts in (`levelfix::install(initial_mode)`): an
  era switch inside the process does not add or remove them.
- The host maps the game itself; no proxy DLL is loaded. See [the architecture](../../explanation/architecture.md).

## The patch-site table
Every site is one record of the suite's patch-site table, `<suite>/spec/engine/patch_sites/*.toml` (format:
`MOD-SITE-1`, `<suite>/spec/engine/module.md`). A record holds the address, the containing function, the original
bytes, the patch, the convention, the gate, the owning spec rules, the code location here, the root cause, the
verdict and a link to the site's section in these pages.

The host checks itself against the table. `crates/opfor-host/src/patch_sites.rs` is the table's applied sites as a
Rust table, vendored with the suite commit in its header. The test

```powershell
cargo test --target i686-pc-windows-msvc -p opfor-host patch_sites_check
```

reads every `install_detour` / `patch_verified` / `bytes_match` call in the host's sources, resolves its address and
byte constants, and fails when a detour or patch is not at an applied table site, when its bytes disagree with the
site's original bytes, or when an applied site is no longer named in the host (`patch_sites_check.rs`).

**Limit:** `crates/opfor-host/tools/regen_patch_sites.ps1` regenerates `patch_sites.rs` through the suite's Python
probe `spec/probes/patch_sites.py`, which the suite has deleted. Until a replacement exists, edit `patch_sites.rs`
together with the table record by hand.

**When you add, change or retire a site:** change the code, then its table record (bytes, function, gate, verdict,
`issues`), then its section here (risks, how it is verified), then `patch_sites.rs`, and run `patch_sites_check`.
A retired site keeps its record with `status = "retired"`.

## The pages

| Page | Sites (audit) | Verdicts (audit) |
|---|---|---|
| [Level-fix guards](levelfix.md): the overview, root causes and retirement | 275 (in the five lists below) | 203 retire, 47 fix, 15 replace, 10 keep |
| [Level-fix guard retirement](guard-retirement.md) | the guards still installed, by bucket | `HK-R1` to `HK-R7` |
| [Host core](host-core.md): the mapping, the frame hook, the menu dispatcher, the start queue | 25 | 18 keep, 4 fix, 3 retire |
| [Network guard](network.md): loopback only, by import address | 20 | 19 keep, 1 fix |
| [User-data redirect](userdata.md): folders, registry and mutex names per era | 9 | 9 keep |
| [Eras and menus](era-menus.md): the era setter, the level parser, the menu config, the HUD and tips | 16 | 10 keep, 4 fix, 1 replace, 1 move |
| [Onslaught](onslaught.md): the server rows and the stopwatch HUD | 3 | 3 keep |
| [Persistence](persistence.md): unlocks, licences, the stats listener, the profile identity | 5 | 3 keep, 2 fix |
| [Input](input.md): button prompts, the pad aimer, raw input, XInput | 5 | 3 replace, 1 fix, 1 retire |
| [BF1943 gameplay](ww2.md): repair stations, landing gear, boat release, horn, air raid | 9 | 7 keep, 2 fix |
| [Probes](probes.md): diagnostics, kill probes, the pathfinder counters, force_ai | 24 | 14 keep, 7 retire, 2 fix, 1 replace |
| [Voice-over and BFBC1 data guards](levelfix-vo.md) (`vo.rs`) | 148 | 116 retire, 14 fix, 9 replace, 9 keep |
| [Havok and model-group guards](levelfix-havok.md) (`havok.rs`) | 53 | 37 retire, 12 fix, 4 replace |
| [Network and entity guards](levelfix-net.md) (`net.rs`) | 32 | 28 retire, 4 fix |
| [Name trie and pool guards](levelfix-trie.md) (`trie.rs`) | 28 | 16 retire, 12 fix |
| [Render and UI guards](levelfix-render-ui.md): texture binding, shaders, mesh LOD, string compare, fault helpers | 14 | 6 retire, 5 fix, 2 replace, 1 keep |
| [Sites still to port](sites-to-port.md) | 4 | 4 port |

Most level-fix guards counted above are retired since the audit; [guard retirement](guard-retirement.md) lists what
is still installed.

## The defects that matter most
**Static only.** Each links its site's section, which gives the fix.
- The licence detour on 0x8527D0 grants every licensed item in every era, against the Vietnam and BF1943 licence
  rulings ([persistence](persistence.md#pers-persistence-apply_licenses)). Licensing is deferred to the end by the
  user's ruling.
- The era setter 0x75FCB0 reads every caller's argument as a menu code; the presence re-apply passes an engine mod,
  which can switch a BF1943 or BFBC1 session to Vietnam ([eras and menus](era-menus.md#era-hooks-set_game_mod)).
- The level-era parser 0x8FF330 returns the session's era for every level
  ([eras and menus](era-menus.md#era-hooks-parse_game_mod)).
- The UI frame hook keeps a main-menu screen pointer that the engine frees when a level loads; four paths can call
  into the freed screen ([host core](host-core.md#core-hooks-ui_flags)).
- `era_ui` hooks 0x753540, the loading screen's handler; the HUD's is 0x7764F0
  ([eras and menus](era-menus.md#era-era_ui-ingame_fscommand_dispatcher)).
- Many level-fix guards reject valid pointers: the host is large-address-aware, yet guards treat addresses at or
  above 0x7FFF0000 (and some below 0x01000000) as bad; others leak, skip the engine's own bookkeeping, or return an
  undefined register ([level-fix guards](levelfix.md)).
- 0x4CF9A2's 7-byte patch covers the 0x4CF9A6 site, so that guard never installs
  ([trie guards](levelfix-trie.md#lf-trie-sp_pool_4cf9_guard)).
- The pad aimer's heap scan reads freed pages without fault handling, and forces console mode off after a level
  change ([input](input.md#in-padaimer-scan_heap)).

## Every site

Sorted by address; sites with no exe address last.

| Site | Address | Kind | Family | Era | Verdict | Article |
|---|---|---|---|---|---|---|
| [`core.pe_loader.map`](host-core.md#core-pe_loader-map) | 0x00400000 | data_write | host-core | all | keep | [host-core](host-core.md) |
| [`lf.vo.sp_eastr_401340_guard`](levelfix-vo.md#lf-vo-sp_eastr_401340_guard) | 0x00401340 | guard | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_40a3c0_guard`](levelfix-vo.md#lf-vo-sp_40a3c0_guard) | 0x0040A3C0 | guard | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`lf.ui.sp_alloc_guard`](levelfix-render-ui.md#lf-ui-sp_alloc_guard) | 0x0040A410 | guard | levelfix | bfbc1 | replace | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.trie.pool_pop1_guard`](levelfix-trie.md#lf-trie-pool_pop1_guard) | 0x0041A1FC | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.pool_pop2_guard`](levelfix-trie.md#lf-trie-pool_pop2_guard) | 0x0041A306 | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.vo.sp_free_41b7f0_guard`](levelfix-vo.md#lf-vo-sp_free_41b7f0_guard) | 0x0041B7F0 | guard | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_free_41b8b0_guard`](levelfix-vo.md#lf-vo-sp_free_41b8b0_guard) | 0x0041B8B0 | guard | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`lf.trie.pool_count_guard`](levelfix-trie.md#lf-trie-pool_count_guard) | 0x00427406 | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.pool_collect_guard`](levelfix-trie.md#lf-trie-pool_collect_guard) | 0x00427510 | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.ui.str_eq`](levelfix-render-ui.md#lf-ui-str_eq) | 0x004304D0 | detour | levelfix | all | keep | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.vo.sp_43d5c5_guard`](levelfix-vo.md#lf-vo-sp_43d5c5_guard) | 0x0043D5C5 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_448fb3_guard`](levelfix-vo.md#lf-vo-sp_448fb3_guard) | 0x00448FB3 | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_4493a3_guard`](levelfix-vo.md#lf-vo-sp_4493a3_guard) | 0x004493A3 | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_4495e0_guard`](levelfix-vo.md#lf-vo-sp_4495e0_guard) | 0x004495E0 | guard | levelfix | bfbc1 | fix | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_449871_guard`](levelfix-vo.md#lf-vo-sp_449871_guard) | 0x00449871 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.res_proxy_load`](levelfix-vo.md#lf-vo-res_proxy_load) | 0x00459530 | detour | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_45ae5d_guard`](levelfix-vo.md#lf-vo-sp_45ae5d_guard) | 0x0045AE5D | guard | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_465311_guard`](levelfix-vo.md#lf-vo-sp_465311_guard) | 0x00465311 | guard | levelfix | bfbc1 | fix | [levelfix-vo](levelfix-vo.md) |
| [`ww2.airraid.type_map_build`](ww2.md#ww2-airraid-type_map_build) | 0x004872C0 | detour | ww2 | all | keep | [ww2](ww2.md) |
| [`lf.vo.sp_487bc0_guard`](levelfix-vo.md#lf-vo-sp_487bc0_guard) | 0x00487BC0 | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_490ab0_guard`](levelfix-vo.md#lf-vo-sp_490ab0_guard) | 0x00490AB0 | guard | levelfix | bfbc1 | fix | [levelfix-vo](levelfix-vo.md) |
| [`lf.trie.sp_list_4968_guard`](levelfix-trie.md#lf-trie-sp_list_4968_guard) | 0x004968C0 | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`probe.diag.partition_load`](probes.md#probe-diag-partition_load) | 0x004AAB60 | probe | probes | all | fix | [probes](probes.md) |
| [`lf.vo.sp_4b2ed3_guard`](levelfix-vo.md#lf-vo-sp_4b2ed3_guard) | 0x004B2ED3 | guard | levelfix | bfbc1 | fix | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_4b8341_guard`](levelfix-vo.md#lf-vo-sp_4b8341_guard) | 0x004B8341 | guard | levelfix | bfbc1 | fix | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_4b869c_guard`](levelfix-vo.md#lf-vo-sp_4b869c_guard) | 0x004B869C | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_4b86b3_guard`](levelfix-vo.md#lf-vo-sp_4b86b3_guard) | 0x004B86B3 | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-vo](levelfix-vo.md) |
| [`lf.trie.trie_append_key_guard`](levelfix-trie.md#lf-trie-trie_append_key_guard) | 0x004BCB30 | detour | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_key_4bcb5d_guard`](levelfix-trie.md#lf-trie-trie_key_4bcb5d_guard) | 0x004BCB5D | guard | levelfix | console | retire -> retired (HK1b) | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_next_cycle_guard`](levelfix-trie.md#lf-trie-trie_next_cycle_guard) | 0x004BCBA3 | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_leaf_guard`](levelfix-trie.md#lf-trie-trie_leaf_guard) | 0x004BCBC2 | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_node_walk_guard`](levelfix-trie.md#lf-trie-sp_node_walk_guard) | 0x004BCBE0 | detour | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_parent_cycle`](levelfix-trie.md#lf-trie-trie_parent_cycle) | 0x004BCBE7 | guard | levelfix | console | retire -> retired (HK1b) | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_unlink2_guard`](levelfix-trie.md#lf-trie-trie_unlink2_guard) | 0x004C3678 | guard | levelfix | console | fix -> fixed (HK1b) | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_unlink_guard`](levelfix-trie.md#lf-trie-trie_unlink_guard) | 0x004C36A1 | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_insert_lock`](levelfix-trie.md#lf-trie-trie_insert_lock) | 0x004C36D0 | detour | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_ins_ptr_guard`](levelfix-trie.md#lf-trie-trie_ins_ptr_guard) | 0x004C37A0 | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_ins_guard`](levelfix-trie.md#lf-trie-sp_trie_ins_guard) | 0x004C37BB | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_find_lock`](levelfix-trie.md#lf-trie-trie_find_lock) | 0x004C3A80 | detour | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_find_ptr_guard`](levelfix-trie.md#lf-trie-trie_find_ptr_guard) | 0x004C3AA0 | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_find_guard`](levelfix-trie.md#lf-trie-sp_trie_find_guard) | 0x004C3ABC | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.trie_remove_lock`](levelfix-trie.md#lf-trie-trie_remove_lock) | 0x004C3B10 | detour | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_4c8950_guard`](levelfix-trie.md#lf-trie-sp_trie_4c8950_guard) | 0x004C8950 | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_4c89b0_guard`](levelfix-trie.md#lf-trie-sp_trie_4c89b0_guard) | 0x004C89B0 | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_4c8a10_guard`](levelfix-trie.md#lf-trie-sp_trie_4c8a10_guard) | 0x004C8A10 | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_4c8a70_guard`](levelfix-trie.md#lf-trie-sp_trie_4c8a70_guard) | 0x004C8A70 | guard | levelfix | console | retire -> retired (HK1b) | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_4c8ad0_guard`](levelfix-trie.md#lf-trie-sp_trie_4c8ad0_guard) | 0x004C8AD0 | detour | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_trie_4c8c80_guard`](levelfix-trie.md#lf-trie-sp_trie_4c8c80_guard) | 0x004C8C80 | detour | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_pool_4cf9_guard`](levelfix-trie.md#lf-trie-sp_pool_4cf9_guard) | 0x004CF9A2 | guard | levelfix | console | fix | [levelfix-trie](levelfix-trie.md) |
| [`lf.trie.sp_4cf9a6_guard`](levelfix-trie.md#lf-trie-sp_4cf9a6_guard) | 0x004CF9A6 | guard | levelfix | console | retire | [levelfix-trie](levelfix-trie.md) |
| [`probe.diag.ref_read`](probes.md#probe-diag-ref_read) | 0x004EB4B0 | guard | probes | all | retire | [probes](probes.md) |
| [`lf.vo.dbx_null_attr_guard`](levelfix-vo.md#lf-vo-dbx_null_attr_guard) | 0x004EB52A | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_strbuf_7f80_guard`](levelfix-vo.md#lf-vo-sp_strbuf_7f80_guard) | 0x00507F80 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_strbuf_7fb0_guard`](levelfix-vo.md#lf-vo-sp_strbuf_7fb0_guard) | 0x00507FB0 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_strbuf_7fd0_guard`](levelfix-vo.md#lf-vo-sp_strbuf_7fd0_guard) | 0x00507FD0 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_508220_guard`](levelfix-vo.md#lf-vo-sp_508220_guard) | 0x00508220 | guard | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`core.hooks.exe_tls_user`](host-core.md#core-hooks-exe_tls_user) | 0x005185F0 | detour | host-core | all | keep (new, HK1a) | [host-core](host-core.md) |
| [`lf.vo.sp_ent44_c0_guard`](levelfix-vo.md#lf-vo-sp_ent44_c0_guard) | 0x0053E37C | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ent44_flag2_guard`](levelfix-vo.md#lf-vo-sp_ent44_flag2_guard) | 0x0053E5F7 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ent44_c0_b_guard`](levelfix-vo.md#lf-vo-sp_ent44_c0_b_guard) | 0x0053E66C | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`core.hooks.transport_select`](host-core.md#core-hooks-transport_select) | 0x0054AF2C | call_redirect | host-core | all | keep | [host-core](host-core.md) |
| [`lf.vo.sp_ent44_flag_guard`](levelfix-vo.md#lf-vo-sp_ent44_flag_guard) | 0x00554A85 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`pers.profile.client_send_join`](persistence.md#pers-profile-client_send_join) | 0x0055DFB0 | detour | persistence | all | keep | [persistence](persistence.md) |
| [`lf.vo.world_entry_guard`](levelfix-vo.md#lf-vo-world_entry_guard) | 0x00561709 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.ref_obj_fact`](levelfix-vo.md#lf-vo-ref_obj_fact) | 0x005711EF | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_list3_null_guard`](levelfix-vo.md#lf-vo-sp_list3_null_guard) | 0x00571DD0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`probe.ai_runtime.has_ai_test`](probes.md#probe-ai_runtime-has_ai_test) | 0x00575046 | data_write | probes | dev | retire | [probes](probes.md) |
| [`probe.diag.sphere_query`](probes.md#probe-diag-sphere_query) | 0x00577390 | guard | probes | all | fix | [probes](probes.md) |
| [`lf.vo.sp_ai_arr1c_guard`](levelfix-vo.md#lf-vo-sp_ai_arr1c_guard) | 0x0058F830 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_obj20_guard`](levelfix-vo.md#lf-vo-sp_ai_obj20_guard) | 0x00594EDA | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`probe.ai_runtime.set_ai_active`](probes.md#probe-ai_runtime-set_ai_active) | 0x005958F0 | data_write | probes | dev | retire | [probes](probes.md) |
| [`ww2.bf1943.ai_update`](ww2.md#ww2-bf1943-ai_update) | 0x0059E190 | detour | ww2 | all | fix -> fixed (HK1a) | [ww2](ww2.md) |
| [`opfor.input.concept_key_name`](sites-to-port.md#opfor-input-concept_key_name) | 0x0059F6C0 | detour | input | all | port | [opfor-only](sites-to-port.md) |
| [`probe.diag.asset_user`](probes.md#probe-diag-asset_user) | 0x005A5A00 | probe | probes | all | replace | [probes](probes.md) |
| [`lf.vo.sp_list_null_guard`](levelfix-vo.md#lf-vo-sp_list_null_guard) | 0x005A8A34 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_list2_null_guard`](levelfix-vo.md#lf-vo-sp_list2_null_guard) | 0x005A8B3C | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_bp_entry_guard`](levelfix-vo.md#lf-vo-sp_bp_entry_guard) | 0x005AC6D6 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_bp_esi_guard`](levelfix-vo.md#lf-vo-sp_bp_esi_guard) | 0x005AC704 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_esi14_guard`](levelfix-vo.md#lf-vo-sp_ai_esi14_guard) | 0x005ACE57 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_sub14_guard`](levelfix-vo.md#lf-vo-sp_ai_sub14_guard) | 0x005AF9F8 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_5afa4a_guard`](levelfix-vo.md#lf-vo-sp_5afa4a_guard) | 0x005AFA4A | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.render.mesh_set_lod_guard`](levelfix-render-ui.md#lf-render-mesh_set_lod_guard) | 0x005CA970 | guard | levelfix | bfbc1 | retire | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.render.mesh_model_init`](levelfix-render-ui.md#lf-render-mesh_model_init) | 0x005D2070 | detour | levelfix | bfbc1 | fix | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.render.mesh_model_res_null`](levelfix-render-ui.md#lf-render-mesh_model_res_null) | 0x005D20D4 | guard | levelfix | bfbc1 | retire | [levelfix-render-ui](levelfix-render-ui.md) |
| [`probe.diag.kit_lookup`](probes.md#probe-diag-kit_lookup) | 0x005DEB30 | guard | probes | all | retire | [probes](probes.md) |
| [`lf.havok.havok.phys_slot_null_guard`](levelfix-havok.md#lf-havok-havok-phys_slot_null_guard) | 0x005F6354 | guard | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_slot_esi_guard`](levelfix-havok.md#lf-havok-havok-phys_slot_esi_guard) | 0x005F6CDE | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_create_guard`](levelfix-havok.md#lf-havok-havok-phys_create_guard) | 0x0061084A | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_ent08_c4_guard`](levelfix-vo.md#lf-vo-sp_ent08_c4_guard) | 0x00611E2F | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`ww2.bf1943.engine_calls`](ww2.md#ww2-bf1943-engine_calls) | 0x00612A00 | engine_call | ww2 | all | keep | [ww2](ww2.md) |
| [`lf.vo.sp_vec_last_guard`](levelfix-vo.md#lf-vo-sp_vec_last_guard) | 0x0062805C | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_anim_data_guard`](levelfix-vo.md#lf-vo-sp_anim_data_guard) | 0x0062A7BE | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.vo_walk_sub`](levelfix-vo.md#lf-vo-vo_walk_sub) | 0x0062AEE0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`probe.voprobe.vo_match`](probes.md#probe-voprobe-vo_match) | 0x00636010 | probe | probes | dev | keep | [probes](probes.md) |
| [`ww2.voprobe.vo_raise`](ww2.md#ww2-voprobe-vo_raise) | 0x00637770 | detour | ww2 | dev | keep | [ww2](ww2.md) |
| [`lf.net.ent_comp2c_null_guard`](levelfix-net.md#lf-net-ent_comp2c_null_guard) | 0x0068D2E0 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.sp_69f256_guard`](levelfix-net.md#lf-net-sp_69f256_guard) | 0x0069F256 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.sp_69f302_guard`](levelfix-net.md#lf-net-sp_69f302_guard) | 0x0069F302 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.sp_veh_slot2_guard`](levelfix-vo.md#lf-vo-sp_veh_slot2_guard) | 0x0069F52E | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.phys_query_guard`](levelfix-havok.md#lf-havok-havok-phys_query_guard) | 0x006A0A09 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_6b697b_guard`](levelfix-vo.md#lf-vo-sp_6b697b_guard) | 0x006B697B | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_tick2c_null_guard`](levelfix-net.md#lf-net-ent_tick2c_null_guard) | 0x006B8BD0 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.sp_veh_slot_guard`](levelfix-vo.md#lf-vo-sp_veh_slot_guard) | 0x006BD434 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_6c370a_guard`](levelfix-vo.md#lf-vo-sp_6c370a_guard) | 0x006C370A | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_6c47fc_guard`](levelfix-vo.md#lf-vo-sp_6c47fc_guard) | 0x006C47FC | guard | levelfix | all | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_6c9e40_guard`](levelfix-vo.md#lf-vo-sp_6c9e40_guard) | 0x006C9E40 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_6ca0b0_guard`](levelfix-vo.md#lf-vo-sp_6ca0b0_guard) | 0x006CA0B0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_get_u32_4c_guard`](levelfix-net.md#lf-net-ent_get_u32_4c_guard) | 0x006CDD50 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.ent_get_float90_guard`](levelfix-net.md#lf-net-ent_get_float90_guard) | 0x006CDD80 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.vo_walk_list`](levelfix-vo.md#lf-vo-vo_walk_list) | 0x006DBFE0 | detour | levelfix | console | retire | [levelfix-vo](levelfix-vo.md) |
| [`probe.diag.team_kit`](probes.md#probe-diag-team_kit) | 0x006DC280 | probe | probes | all | retire | [probes](probes.md) |
| [`lf.vo.sp_ent80_68_guard`](levelfix-vo.md#lf-vo-sp_ent80_68_guard) | 0x006DC736 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_owner_guard`](levelfix-net.md#lf-net-ent_owner_guard) | 0x006DD5A9 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.vo_walk_arr_guard`](levelfix-vo.md#lf-vo-vo_walk_arr_guard) | 0x006E05B5 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_upd_data_guard`](levelfix-net.md#lf-net-ent_upd_data_guard) | 0x006E6D20 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.vo_walk`](levelfix-vo.md#lf-vo-vo_walk) | 0x006EA340 | detour | levelfix | all | fix | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.vo_walk_child`](levelfix-vo.md#lf-vo-vo_walk_child) | 0x006EAC60 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.level_list_walk`](levelfix-vo.md#lf-vo-level_list_walk) | 0x006EBFF0 | detour | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_terr_b14_guard`](levelfix-vo.md#lf-vo-sp_terr_b14_guard) | 0x006EC021 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_arr10_guard`](levelfix-vo.md#lf-vo-sp_arr10_guard) | 0x006EC8B1 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_walk_guard`](levelfix-net.md#lf-net-ent_walk_guard) | 0x006EF52D | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.ref_obj_bp2`](levelfix-vo.md#lf-vo-ref_obj_bp2) | 0x006EFCA1 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.ref_obj_bp`](levelfix-vo.md#lf-vo-ref_obj_bp) | 0x006EFD23 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_level_walk_guard`](levelfix-vo.md#lf-vo-sp_level_walk_guard) | 0x006EFF8A | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_parent_guard`](levelfix-net.md#lf-net-ent_parent_guard) | 0x006F1894 | guard | levelfix | bfbc1 | fix | [levelfix-net](levelfix-net.md) |
| [`lf.vo.bp_lookup_guard`](levelfix-vo.md#lf-vo-bp_lookup_guard) | 0x00717035 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_190_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_190_guard) | 0x007192EC | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_ent08_e0_guard`](levelfix-vo.md#lf-vo-sp_ent08_e0_guard) | 0x0071C3DB | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.spawn_ent_null_guard`](levelfix-net.md#lf-net-spawn_ent_null_guard) | 0x0071DEC0 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`ww2.bf1943.repair_area_call`](ww2.md#ww2-bf1943-repair_area_call) | 0x007283CB | call_redirect | ww2 | all | keep | [ww2](ww2.md) |
| [`ww2.bf1943.repair_handler`](ww2.md#ww2-bf1943-repair_handler) | 0x00729C90 | detour | ww2 | all | keep | [ww2](ww2.md) |
| [`lf.net.sp_ent_edi3c_guard`](levelfix-net.md#lf-net-sp_ent_edi3c_guard) | 0x0072BA21 | guard | levelfix | bfbc1 | fix | [levelfix-net](levelfix-net.md) |
| [`core.hooks.engine_call_stop_movies_a`](host-core.md#core-hooks-engine_call_stop_movies_a) | 0x007438B0 | engine_call | host-core | console | keep | [host-core](host-core.md) |
| [`core.hooks.engine_call_attraction_end`](host-core.md#core-hooks-engine_call_attraction_end) | 0x00743A30 | engine_call | host-core | console | keep | [host-core](host-core.md) |
| [`lf.vo.sp_74d885_guard`](levelfix-vo.md#lf-vo-sp_74d885_guard) | 0x0074D885 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`era.pacific.tips_sites`](era-menus.md#era-pacific-tips_sites) | 0x00751BC9, 0x007776F1 | byte_patch | era-menus | console | keep | [era-menus](era-menus.md) |
| [`era.era_ui.ingame_fscommand_dispatcher`](era-menus.md#era-era_ui-ingame_fscommand_dispatcher) | 0x00753540 | detour | era-menus | console | move | [era-menus](era-menus.md) |
| [`era.era_names.hud_push`](era-menus.md#era-era_names-hud_push) | 0x007584AD | byte_patch | era-menus | console | keep | [era-menus](era-menus.md) |
| [`opfor.input.bindings_key_name`](sites-to-port.md#opfor-input-bindings_key_name) | 0x00758800 | detour | input | all | port | [opfor-only](sites-to-port.md) |
| [`era.hooks.menu_config_pick`](era-menus.md#era-hooks-menu_config_pick) | 0x0075AEA1 | byte_patch | era-menus | all | keep | [era-menus](era-menus.md) |
| [`era.hooks.set_game_mod`](era-menus.md#era-hooks-set_game_mod) | 0x0075FCB0 | detour | era-menus | all | fix -> fixed (HK1a) | [era-menus](era-menus.md) |
| [`era.hooks.mod_switch_gate`](era-menus.md#era-hooks-mod_switch_gate) | 0x0075FCC9 | byte_patch | era-menus | all | fix | [era-menus](era-menus.md) |
| [`era.hooks.nam_label_pushes`](era-menus.md#era-hooks-nam_label_pushes) | 0x0075FDB7 | byte_patch | era-menus | all | keep | [era-menus](era-menus.md) |
| [`era.hooks.nam_redeem_event`](era-menus.md#era-hooks-nam_redeem_event) | 0x0075FE35 | byte_patch | era-menus | all | fix | [era-menus](era-menus.md) |
| [`era.hooks.menu_extern_getter`](era-menus.md#era-hooks-menu_extern_getter) | 0x0076EC30 | detour | era-menus | console | keep | [era-menus](era-menus.md) |
| [`era.era_names.icons_load`](era-menus.md#era-era_names-icons_load) | 0x00775D1F | byte_patch | era-menus | console | keep | [era-menus](era-menus.md) |
| [`core.hooks.main_menu_dispatcher`](host-core.md#core-hooks-main_menu_dispatcher) | 0x0077BC10 | detour | host-core | all | keep -> fixed (HK1a) | [host-core](host-core.md) |
| [`lf.net.ent_comp14_guard`](levelfix-net.md#lf-net-ent_comp14_guard) | 0x0078EDA0 | guard | levelfix | bfbc1 | retire -> retired (HK1b) | [levelfix-net](levelfix-net.md) |
| [`lf.vo.sp_78edc0_guard`](levelfix-vo.md#lf-vo-sp_78edc0_guard) | 0x0078EDC0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_comp08_guard`](levelfix-net.md#lf-net-ent_comp08_guard) | 0x0078F3C1 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.ingame_comp_init`](levelfix-vo.md#lf-vo-ingame_comp_init) | 0x0078F520 | detour | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.ingame_comp_update`](levelfix-vo.md#lf-vo-ingame_comp_update) | 0x0078F5C0 | detour | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.ingame_comp_query`](levelfix-vo.md#lf-vo-ingame_comp_query) | 0x0078F620 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_comp14_b_guard`](levelfix-net.md#lf-net-ent_comp14_b_guard) | 0x0078FA0D | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.sp_78fa37_guard`](levelfix-vo.md#lf-vo-sp_78fa37_guard) | 0x0078FA37 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.comp_attach_null_guard`](levelfix-vo.md#lf-vo-comp_attach_null_guard) | 0x007991C0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_comp08_b_guard`](levelfix-net.md#lf-net-ent_comp08_b_guard) | 0x007993BA | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.ingame_comp_init2`](levelfix-vo.md#lf-vo-ingame_comp_init2) | 0x0079E840 | detour | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.net.ent_comp08_c_guard`](levelfix-net.md#lf-net-ent_comp08_c_guard) | 0x007A088F | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.client_tick_guard`](levelfix-net.md#lf-net-client_tick_guard) | 0x007B44A7 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.ent_comp3c_null_guard`](levelfix-net.md#lf-net-ent_comp3c_null_guard) | 0x007BEE91 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.ent_comp3c_b_guard`](levelfix-net.md#lf-net-ent_comp3c_b_guard) | 0x007BEF04 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`opfor.input.set_joy_yaw`](sites-to-port.md#opfor-input-set_joy_yaw) | 0x007CC820 | detour | input | all | port | [opfor-only](sites-to-port.md) |
| [`opfor.input.set_joy_pitch`](sites-to-port.md#opfor-input-set_joy_pitch) | 0x007CC840 | detour | input | all | port | [opfor-only](sites-to-port.md) |
| [`lf.net.client_ent3c_guard`](levelfix-net.md#lf-net-client_ent3c_guard) | 0x007D0952 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.havok.havok.ent_bbox_mesh_guard`](levelfix-havok.md#lf-havok-havok-ent_bbox_mesh_guard) | 0x007D49FF | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.net.client_ent3c_b_guard`](levelfix-net.md#lf-net-client_ent3c_b_guard) | 0x007D4A6C | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.ent_comp3c_c_guard`](levelfix-net.md#lf-net-ent_comp3c_c_guard) | 0x007E0255 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.client_mesh_guard`](levelfix-net.md#lf-net-client_mesh_guard) | 0x007EA79E | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.havok.havok.smg_client_guard`](levelfix-havok.md#lf-havok-havok-smg_client_guard) | 0x0080065C | guard | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`ww2.bf1943.restrict_call`](ww2.md#ww2-bf1943-restrict_call) | 0x0081ADA8 | call_redirect | ww2 | all | fix -> fixed (HK1a) | [ww2](ww2.md) |
| [`lf.net.client_ent04_guard`](levelfix-net.md#lf-net-client_ent04_guard) | 0x0081D056 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.ent_data_null_guard`](levelfix-net.md#lf-net-ent_data_null_guard) | 0x0082CE96 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.client_ref_obj_fact`](levelfix-net.md#lf-net-client_ref_obj_fact) | 0x0082E515 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.client_ent_f10_guard`](levelfix-net.md#lf-net-client_ent_f10_guard) | 0x00832938 | guard | levelfix | bfbc1 | fix | [levelfix-net](levelfix-net.md) |
| [`lf.net.client_ent_f10b_guard`](levelfix-net.md#lf-net-client_ent_f10b_guard) | 0x008329D6 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`pers.persistence.apply_licenses`](persistence.md#pers-persistence-apply_licenses) | 0x008527D0 | detour | persistence | all | fix | [persistence](persistence.md) |
| [`pers.persistence.unlocks_compute`](persistence.md#pers-persistence-unlocks_compute) | 0x008639D0 | detour | persistence | all | keep | [persistence](persistence.md) |
| [`core.hooks.min_player_checks`](host-core.md#core-hooks-min_player_checks) | 0x00865F36, 0x0086FD12, 0x00842E6A, 0x00842E9A, 0x0083B591 | byte_patch | host-core | all | keep | [host-core](host-core.md) |
| [`probe.probes.kp_award`](probes.md#probe-probes-kp_award) | 0x0086BE20 | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.probes.kp_score_kill`](probes.md#probe-probes-kp_score_kill) | 0x0086C070 | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.probes.kp_killed`](probes.md#probe-probes-kp_killed) | 0x0086DC90 | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.probes.kp_dispatch`](probes.md#probe-probes-kp_dispatch) | 0x00870070 | probe | probes | dev | keep | [probes](probes.md) |
| [`lf.havok.havok.client_phys_cb_guard`](levelfix-havok.md#lf-havok-havok-client_phys_cb_guard) | 0x00873EC9 | guard | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_8745d6_guard`](levelfix-vo.md#lf-vo-sp_8745d6_guard) | 0x008745D6 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.client_impulse_guard`](levelfix-havok.md#lf-havok-havok-client_impulse_guard) | 0x0087E048 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.destr_radius_guard4`](levelfix-havok.md#lf-havok-havok-destr_radius_guard4) | 0x00894360 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.ent_bbox_merge_guard`](levelfix-havok.md#lf-havok-havok-ent_bbox_merge_guard) | 0x008946CA | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.net.ent_flags2_null_guard`](levelfix-net.md#lf-net-ent_flags2_null_guard) | 0x008AC1B4 | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.net.ent_flags_null_guard`](levelfix-net.md#lf-net-ent_flags_null_guard) | 0x008BC1AA | guard | levelfix | bfbc1 | retire | [levelfix-net](levelfix-net.md) |
| [`lf.vo.sp_8be75d_guard`](levelfix-vo.md#lf-vo-sp_8be75d_guard) | 0x008BE75D | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.destr_radius_guard3`](levelfix-havok.md#lf-havok-havok-destr_radius_guard3) | 0x008D59F0 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_ent_init2_guard`](levelfix-havok.md#lf-havok-havok-phys_ent_init2_guard) | 0x008E210A | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_ent_init_guard`](levelfix-havok.md#lf-havok-havok-phys_ent_init_guard) | 0x008EA0D2 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.smg_render_member2_guard`](levelfix-havok.md#lf-havok-havok-smg_render_member2_guard) | 0x008EDBAA | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.part_setup`](levelfix-havok.md#lf-havok-havok-part_setup) | 0x008F4720 | detour | levelfix | all | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.smg_bbox2_guard`](levelfix-havok.md#lf-havok-havok-smg_bbox2_guard) | 0x008F7174 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.smg_bbox_guard`](levelfix-havok.md#lf-havok-havok-smg_bbox_guard) | 0x008F7207 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.smg_mesh_guard`](levelfix-havok.md#lf-havok-havok-smg_mesh_guard) | 0x008F9357 | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.smg_occluder_guard`](levelfix-havok.md#lf-havok-havok-smg_occluder_guard) | 0x008FC0CC | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.smg_render_member_guard`](levelfix-havok.md#lf-havok-havok-smg_render_member_guard) | 0x008FC381 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`era.hooks.parse_game_mod`](era-menus.md#era-hooks-parse_game_mod) | 0x008FF330 | detour | era-menus | all | fix -> fixed (HK1a) | [era-menus](era-menus.md) |
| [`ww2.airraid.minimap_selector`](ww2.md#ww2-airraid-minimap_selector) | 0x0090A920 | detour | ww2 | all | keep | [ww2](ww2.md) |
| [`era.pacific.map_image_start`](era-menus.md#era-pacific-map_image_start) | 0x00921CDB | detour | era-menus | dev | keep | [era-menus](era-menus.md) |
| [`era.pacific.map_overlay_start`](era-menus.md#era-pacific-map_overlay_start) | 0x00921CF7 | detour | era-menus | dev | keep | [era-menus](era-menus.md) |
| [`core.hooks.engine_call_send_menu_event`](host-core.md#core-hooks-engine_call_send_menu_event) | 0x00929A70 | engine_call | host-core | console | keep | [host-core](host-core.md) |
| [`core.hooks.ui_flags`](host-core.md#core-hooks-ui_flags) | 0x0092A160 | detour | host-core | all | fix -> fixed (HK1a) | [host-core](host-core.md) |
| [`ons.onslaught_hud.mode_owner`](onslaught.md#ons-onslaught_hud-mode_owner) | 0x0092AB10 | engine_call | onslaught | all | keep | [onslaught](onslaught.md) |
| [`core.start_queue.process_start_requests`](host-core.md#core-start_queue-process_start_requests) | 0x00951E00 | detour | host-core | dev | keep | [host-core](host-core.md) |
| [`lf.vo.sp_95666e_guard`](levelfix-vo.md#lf-vo-sp_95666e_guard) | 0x0095666E | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`ons.server_browser.engine_calls`](onslaught.md#ons-server_browser-engine_calls) | 0x00956A80 | engine_call | onslaught | all | keep | [onslaught](onslaught.md) |
| [`ons.server_browser.row_mode_text`](onslaught.md#ons-server_browser-row_mode_text) | 0x00956C61 | call_redirect | onslaught | all | keep | [onslaught](onslaught.md) |
| [`in.prompts.platform_push`](input.md#in-prompts-platform_push) | 0x0095B7D4 | byte_patch | input | all | replace | [input](input.md) |
| [`in.prompts.platform_push_runtime`](input.md#in-prompts-platform_push_runtime) | 0x0095B7D4 | byte_patch | input | all | replace | [input](input.md) |
| [`lf.render.render_bucket_guard`](levelfix-render-ui.md#lf-render-render_bucket_guard) | 0x00970D52 | guard | levelfix | bfbc1 | retire | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.render.mesh_lod_select_guard`](levelfix-render-ui.md#lf-render-mesh_lod_select_guard) | 0x00975DF0 | guard | levelfix | bfbc1 | fix | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.render.render_param_guard`](levelfix-render-ui.md#lf-render-render_param_guard) | 0x0098BD66 | guard | levelfix | bfbc1 | retire | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.render.vs_bind`](levelfix-render-ui.md#lf-render-vs_bind) | 0x009BC661 | detour | levelfix | all | fix | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.render.ps_bind`](levelfix-render-ui.md#lf-render-ps_bind) | 0x009BC68E | detour | levelfix | all | fix | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.render.shader_db_lookup_guard`](levelfix-render-ui.md#lf-render-shader_db_lookup_guard) | 0x009C28A9 | guard | levelfix | bfbc1 | retire | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.vo.sp_9c4055_guard`](levelfix-vo.md#lf-vo-sp_9c4055_guard) | 0x009C4058 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_a4ef90_guard`](levelfix-vo.md#lf-vo-sp_a4ef90_guard) | 0x00A4EF90 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_a4efb0_guard`](levelfix-vo.md#lf-vo-sp_a4efb0_guard) | 0x00A4EFB0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_a4f020_guard`](levelfix-vo.md#lf-vo-sp_a4f020_guard) | 0x00A4F020 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_a4f800_guard`](levelfix-vo.md#lf-vo-sp_a4f800_guard) | 0x00A4F800 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_10_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_10_guard) | 0x00A9E7F0 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_userdata_guard`](levelfix-havok.md#lf-havok-havok-phys_userdata_guard) | 0x00A9F0D0 | guard | levelfix | bfbc1 | replace | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_get_xform`](levelfix-havok.md#lf-havok-havok-phys_get_xform) | 0x00AA72E0 | guard | levelfix | bfbc1 | replace | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_get_vel_guard`](levelfix-havok.md#lf-havok-havok-phys_get_vel_guard) | 0x00AA75B0 | guard | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_part_bounds`](levelfix-havok.md#lf-havok-havok-phys_part_bounds) | 0x00AA84D0 | detour | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_set_part_guard`](levelfix-havok.md#lf-havok-havok-phys_set_part_guard) | 0x00AAEE20 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_c970_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_c970_guard) | 0x00ABC970 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_80_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_80_guard) | 0x00ABECF0 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.phys_body_a0_guard`](levelfix-havok.md#lf-havok-havok-phys_body_a0_guard) | 0x00ACDE20 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_aec8c0_guard`](levelfix-vo.md#lf-vo-sp_aec8c0_guard) | 0x00AEC8C0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_add_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_add_guard) | 0x00AF7140 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_cb24_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_cb24_guard) | 0x00AF82A0 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_af82b0_guard`](levelfix-vo.md#lf-vo-sp_af82b0_guard) | 0x00AF82B0 | guard | levelfix | all | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_af8560_guard`](levelfix-vo.md#lf-vo-sp_af8560_guard) | 0x00AF8560 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_a0_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_a0_guard) | 0x00B02255 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_b025d1_guard`](levelfix-vo.md#lf-vo-sp_b025d1_guard) | 0x00B025D1 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_b025ee_guard`](levelfix-vo.md#lf-vo-sp_b025ee_guard) | 0x00B025EE | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_b02651_guard`](levelfix-vo.md#lf-vo-sp_b02651_guard) | 0x00B02651 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_b0380d_guard`](levelfix-vo.md#lf-vo-sp_b0380d_guard) | 0x00B0380D | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_4c_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_4c_guard) | 0x00B03F20 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_b040f8_guard`](levelfix-vo.md#lf-vo-sp_b040f8_guard) | 0x00B040F8 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_9c_b_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_9c_b_guard) | 0x00B08CE0 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_9c_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_9c_guard) | 0x00B090A5 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_44_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_44_guard) | 0x00B0C25A | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_44_b_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_44_b_guard) | 0x00B0F57B | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_44_c_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_44_c_guard) | 0x00B0F698 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_f8c_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_f8c_guard) | 0x00B11175 | guard | levelfix | bfbc1 | replace | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_f80_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_f80_guard) | 0x00B115A3 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_9c_c_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_9c_c_guard) | 0x00B11628 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_b11870_guard`](levelfix-vo.md#lf-vo-sp_b11870_guard) | 0x00B11870 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_b11951_guard`](levelfix-vo.md#lf-vo-sp_b11951_guard) | 0x00B11951 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_b11970_guard`](levelfix-vo.md#lf-vo-sp_b11970_guard) | 0x00B11970 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_bd0a_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_bd0a_guard) | 0x00B2BD0A | guard | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_bd80_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_bd80_guard) | 0x00B2BD80 | guard | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.destr_radius_guard2`](levelfix-havok.md#lf-havok-havok-destr_radius_guard2) | 0x00B8B6E0 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.destr_radius_guard1`](levelfix-havok.md#lf-havok-havok-destr_radius_guard1) | 0x00B8BE50 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.destr_bbox_guard2`](levelfix-havok.md#lf-havok-havok-destr_bbox_guard2) | 0x00B92B00 | detour | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.destr_bbox_guard1`](levelfix-havok.md#lf-havok-havok-destr_bbox_guard1) | 0x00B93510 | detour | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.destr_mesh_guard2`](levelfix-havok.md#lf-havok-havok-destr_mesh_guard2) | 0x00B9B9D8 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.destr_mesh_guard1`](levelfix-havok.md#lf-havok-havok-destr_mesh_guard1) | 0x00B9BF6C | guard | levelfix | bfbc1 | fix | [levelfix-havok](levelfix-havok.md) |
| [`lf.render.postfx_tex_size_guard`](levelfix-render-ui.md#lf-render-postfx_tex_size_guard) | 0x00BDFA30 | guard | levelfix | bfbc1 | retire | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.net.sp_packet_proc`](levelfix-net.md#lf-net-sp_packet_proc) | 0x00BEDF50 | detour | levelfix | bfbc1 | fix | [levelfix-net](levelfix-net.md) |
| [`lf.havok.havok.sp_cb22b0_guard`](levelfix-havok.md#lf-havok-havok-sp_cb22b0_guard) | 0x00CB22B0 | guard | levelfix | bfbc1 | replace | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_ccc220_guard`](levelfix-vo.md#lf-vo-sp_ccc220_guard) | 0x00CCC220 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.havok.havok.sp_phys_c250_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_c250_guard) | 0x00CCC247 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.havok.havok.sp_phys_c290_guard`](levelfix-havok.md#lf-havok-havok-sp_phys_c290_guard) | 0x00CCC290 | guard | levelfix | bfbc1 | retire | [levelfix-havok](levelfix-havok.md) |
| [`lf.vo.sp_ai_mgr8_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr8_guard) | 0x00E52D05 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_e6a710_guard`](levelfix-vo.md#lf-vo-sp_e6a710_guard) | 0x00E6A710 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_ebx24_guard`](levelfix-vo.md#lf-vo-sp_ai_ebx24_guard) | 0x00E6B2FB | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr9_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr9_guard) | 0x00E6D673 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr10_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr10_guard) | 0x00E6D8D0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr11_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr11_guard) | 0x00E6DA89 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_getac_guard`](levelfix-vo.md#lf-vo-sp_ai_getac_guard) | 0x00E93A10 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_matcpy_guard`](levelfix-vo.md#lf-vo-sp_ai_matcpy_guard) | 0x00E93ED2 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr7_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr7_guard) | 0x00E94AAD | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr_guard) | 0x00E9BA00 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_eae270_guard`](levelfix-vo.md#lf-vo-sp_eae270_guard) | 0x00EAE270 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr3_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr3_guard) | 0x00EB6800 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr17_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr17_guard) | 0x00EB7290 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_eb86_guard`](levelfix-vo.md#lf-vo-sp_ai_eb86_guard) | 0x00EB8660 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr18_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr18_guard) | 0x00EB9EB5 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr4_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr4_guard) | 0x00EBC3E7 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr12_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr12_guard) | 0x00EBC4F0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_ebd2_guard`](levelfix-vo.md#lf-vo-sp_ai_ebd2_guard) | 0x00EBD20A | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_pathdata_guard`](levelfix-vo.md#lf-vo-sp_ai_pathdata_guard) | 0x00EFB240 | detour | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr6_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr6_guard) | 0x00EFD2F2 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_nav_guard`](levelfix-vo.md#lf-vo-sp_ai_nav_guard) | 0x00F10960 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`probe.ai_runtime.take_sector_x`](probes.md#probe-ai_runtime-take_sector_x) | 0x00F20B48 | data_write | probes | dev | retire | [probes](probes.md) |
| [`probe.ai_runtime.take_sector_z`](probes.md#probe-ai_runtime-take_sector_z) | 0x00F20BB0 | data_write | probes | dev | retire | [probes](probes.md) |
| [`lf.vo.sp_ai_mgr5_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr5_guard) | 0x00F27F1E | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr16_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr16_guard) | 0x00F2A320 | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f2cc2d_guard`](levelfix-vo.md#lf-vo-sp_f2cc2d_guard) | 0x00F2CC2D | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr13_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr13_guard) | 0x00F2CDA5 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr14_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr14_guard) | 0x00F2CE18 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr15_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr15_guard) | 0x00F2CE25 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_ai_mgr2_guard`](levelfix-vo.md#lf-vo-sp_ai_mgr2_guard) | 0x00F2F03B | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f36b80_guard`](levelfix-vo.md#lf-vo-sp_f36b80_guard) | 0x00F36B80 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_anim_ctor_guard`](levelfix-vo.md#lf-vo-sp_anim_ctor_guard) | 0x00F36BC0 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f42eea_guard`](levelfix-vo.md#lf-vo-sp_f42eea_guard) | 0x00F42EEA | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f5cc10_guard`](levelfix-vo.md#lf-vo-sp_f5cc10_guard) | 0x00F5CC10 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f5d230_guard`](levelfix-vo.md#lf-vo-sp_f5d230_guard) | 0x00F5D230 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f62ba1_guard`](levelfix-vo.md#lf-vo-sp_f62ba1_guard) | 0x00F62BA1 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f632db_guard`](levelfix-vo.md#lf-vo-sp_f632db_guard) | 0x00F632DB | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f67ad6_guard`](levelfix-vo.md#lf-vo-sp_f67ad6_guard) | 0x00F67AD6 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_anim_res_guard`](levelfix-vo.md#lf-vo-sp_anim_res_guard) | 0x00F6808C | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f689f9_guard`](levelfix-vo.md#lf-vo-sp_f689f9_guard) | 0x00F689F9 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f68cc4_guard`](levelfix-vo.md#lf-vo-sp_f68cc4_guard) | 0x00F68CC4 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f68d40_guard`](levelfix-vo.md#lf-vo-sp_f68d40_guard) | 0x00F68D40 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f68d8c_guard`](levelfix-vo.md#lf-vo-sp_f68d8c_guard) | 0x00F68D8C | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f68e90_guard`](levelfix-vo.md#lf-vo-sp_f68e90_guard) | 0x00F68E90 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f691cc_guard`](levelfix-vo.md#lf-vo-sp_f691cc_guard) | 0x00F691CC | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f69b84_guard`](levelfix-vo.md#lf-vo-sp_f69b84_guard) | 0x00F69B84 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f6b52b_guard`](levelfix-vo.md#lf-vo-sp_f6b52b_guard) | 0x00F6B52B | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_anim_init0_guard`](levelfix-vo.md#lf-vo-sp_anim_init0_guard) | 0x00F6C0D1 | guard | levelfix | bfbc1 | fix | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_anim_init1_guard`](levelfix-vo.md#lf-vo-sp_anim_init1_guard) | 0x00F6C112 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_anim_init2_guard`](levelfix-vo.md#lf-vo-sp_anim_init2_guard) | 0x00F6C17A | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_f6c449_guard`](levelfix-vo.md#lf-vo-sp_f6c449_guard) | 0x00F6C449 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`core.hooks.engine_call_make_int`](host-core.md#core-hooks-engine_call_make_int) | 0x00F7C5D0 | engine_call | host-core | all | keep | [host-core](host-core.md) |
| [`core.stats_screens.value_builders`](host-core.md#core-stats_screens-value_builders) | 0x00F7C610 | engine_call | host-core | all | keep | [host-core](host-core.md) |
| [`era.pacific.play_ui_sound`](era-menus.md#era-pacific-play_ui_sound) | 0x00F909C0 | detour | era-menus | bf1943 | keep | [era-menus](era-menus.md) |
| [`lf.vo.sp_fa8a4e_guard`](levelfix-vo.md#lf-vo-sp_fa8a4e_guard) | 0x00FA8A4E | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sound_node_update`](levelfix-vo.md#lf-vo-sound_node_update) | 0x00FD9E70 | detour | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_fda3_guard`](levelfix-vo.md#lf-vo-sp_fda3_guard) | 0x00FDA3B8 | guard | levelfix | bfbc1 | fix -> fixed (HK1b) | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_type_idx_guard`](levelfix-vo.md#lf-vo-sp_type_idx_guard) | 0x00FE2A20 | guard | levelfix | bfbc1 | keep | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sound_bank_select_guard`](levelfix-vo.md#lf-vo-sound_bank_select_guard) | 0x00FF27D8 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sound_bank_item_guard`](levelfix-vo.md#lf-vo-sound_bank_item_guard) | 0x00FF2ABF | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.audio_mix_item_guard`](levelfix-vo.md#lf-vo-audio_mix_item_guard) | 0x01015450 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`lf.vo.sp_1016679_guard`](levelfix-vo.md#lf-vo-sp_1016679_guard) | 0x01016679 | guard | levelfix | bfbc1 | retire | [levelfix-vo](levelfix-vo.md) |
| [`probe.ai_runtime.pf_compute_false`](probes.md#probe-ai_runtime-pf_compute_false) | 0x0107F8D8 | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_resolve_false`](probes.md#probe-ai_runtime-pf_resolve_false) | 0x0107F98D | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_start_not_in`](probes.md#probe-ai_runtime-pf_start_not_in) | 0x0107FAAB | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_dest_not_in`](probes.md#probe-ai_runtime-pf_dest_not_in) | 0x0107FAFA | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_equal_a`](probes.md#probe-ai_runtime-pf_equal_a) | 0x0107FC0E | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_equal_b`](probes.md#probe-ai_runtime-pf_equal_b) | 0x0107FC8F | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_stage2`](probes.md#probe-ai_runtime-pf_stage2) | 0x0107FD0F | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_goto`](probes.md#probe-ai_runtime-pf_goto) | 0x0107FE80 | probe | probes | dev | keep | [probes](probes.md) |
| [`probe.ai_runtime.pf_goto_result`](probes.md#probe-ai_runtime-pf_goto_result) | 0x010B1C07 | probe | probes | dev | keep | [probes](probes.md) |
| [`lf.vo.get_array_18`](levelfix-vo.md#lf-vo-get_array_18) | 0x013FC1F0 | detour | levelfix | bfbc1 | replace | [levelfix-vo](levelfix-vo.md) |
| [`ud.userdata.regopenkeyexa`](userdata.md#ud-userdata-regopenkeyexa) | 0x01405014 | iat | userdata | all | keep | [userdata](userdata.md) |
| [`ud.userdata.regcreatekeyexa`](userdata.md#ud-userdata-regcreatekeyexa) | 0x0140501C | iat | userdata | all | keep | [userdata](userdata.md) |
| [`ud.userdata.opensemaphorea`](userdata.md#ud-userdata-opensemaphorea) | 0x01405114 | iat | userdata | all | keep | [userdata](userdata.md) |
| [`ud.userdata.createmutexa`](userdata.md#ud-userdata-createmutexa) | 0x01405118 | iat | userdata | all | keep | [userdata](userdata.md) |
| [`in.imports.createfilew`](host-core.md#in-imports-createfilew) | 0x01405154 | iat | host-core | all | keep | [host-core](host-core.md) |
| [`ud.userdata.createsemaphorea`](userdata.md#ud-userdata-createsemaphorea) | 0x01405214 | iat | userdata | all | keep | [userdata](userdata.md) |
| [`ud.userdata.createeventa`](userdata.md#ud-userdata-createeventa) | 0x01405230 | iat | userdata | all | keep | [userdata](userdata.md) |
| [`core.wndthread.switch_to_thread`](host-core.md#core-wndthread-switch_to_thread) | 0x01405268 | iat | host-core | all | keep | [host-core](host-core.md) |
| [`in.imports.switchtothread`](host-core.md#in-imports-switchtothread) | 0x01405268 | iat | host-core | all | keep | [host-core](host-core.md) |
| [`in.imports.getfileattributesa`](host-core.md#in-imports-getfileattributesa) | 0x014052A4 | iat | host-core | all | fix | [host-core](host-core.md) |
| [`in.imports.createfilea`](host-core.md#in-imports-createfilea) | 0x014052EC | iat | host-core | all | fix | [host-core](host-core.md) |
| [`net.net_guard.getprocaddress`](network.md#net-net_guard-getprocaddress) | 0x01405314 | iat | network | all | keep | [network](network.md) |
| [`in.imports.outputdebugstringa`](host-core.md#in-imports-outputdebugstringa) | 0x0140533C | iat | host-core | all | keep | [host-core](host-core.md) |
| [`net.net_guard.netbios`](network.md#net-net_guard-netbios) | 0x01405794 | iat | network | all | keep | [network](network.md) |
| [`ud.userdata.shgetspecialfolderpatha`](userdata.md#ud-userdata-shgetspecialfolderpatha) | 0x014057C4 | iat | userdata | all | keep | [userdata](userdata.md) |
| [`ud.userdata.shgetfolderpathw`](userdata.md#ud-userdata-shgetfolderpathw) | 0x014057CC | iat | userdata | all | keep | [userdata](userdata.md) |
| [`ud.userdata.findwindowa`](userdata.md#ud-userdata-findwindowa) | 0x014057F8 | iat | userdata | all | keep | [userdata](userdata.md) |
| [`in.imports.createwindowexa`](host-core.md#in-imports-createwindowexa) | 0x014058AC | iat | host-core | all | keep | [host-core](host-core.md) |
| [`net.net_guard.winhttpconnect`](network.md#net-net_guard-winhttpconnect) | 0x01405920 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.winhttpsendrequest`](network.md#net-net_guard-winhttpsendrequest) | 0x01405934 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.recv`](network.md#net-net_guard-recv) | 0x014059AC | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.accept`](network.md#net-net_guard-accept) | 0x014059B4 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.send`](network.md#net-net_guard-send) | 0x014059B8 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.gethostbyaddr`](network.md#net-net_guard-gethostbyaddr) | 0x014059CC | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.connect`](network.md#net-net_guard-connect) | 0x014059D0 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.gethostbyname`](network.md#net-net_guard-gethostbyname) | 0x014059D4 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.listen`](network.md#net-net_guard-listen) | 0x014059DC | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.bind`](network.md#net-net_guard-bind) | 0x014059E0 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.socket`](network.md#net-net_guard-socket) | 0x014059EC | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.sendto`](network.md#net-net_guard-sendto) | 0x01405A24 | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.recvfrom`](network.md#net-net_guard-recvfrom) | 0x01405A3C | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.closesocket`](network.md#net-net_guard-closesocket) | 0x01405A48 | iat | network | all | keep | [network](network.md) |
| [`in.imports.xinputgetstate`](input.md#in-imports-xinputgetstate) | 0x01405A5C | iat | input | all | retire | [input](input.md) |
| [`in.imports.binkopen`](host-core.md#in-imports-binkopen) | 0x01405A64 | iat | host-core | all | keep | [host-core](host-core.md) |
| [`net.net_guard.icmpsendecho2`](network.md#net-net_guard-icmpsendecho2) | 0x01405B30 | iat | network | all | fix | [network](network.md) |
| [`ww2.bf1943.spawner_update_slot`](ww2.md#ww2-bf1943-spawner_update_slot) | 0x01429784 | vtable_slot | ww2 | all | keep | [ww2](ww2.md) |
| [`era.pacific.hud_rank_slot`](era-menus.md#era-pacific-hud_rank_slot) | 0x0142B774 | vtable_slot | era-menus | all | keep | [era-menus](era-menus.md) |
| [`pers.profile.identity_slot`](persistence.md#pers-profile-identity_slot) | 0x01433B3C | vtable_slot | persistence | all | keep | [persistence](persistence.md) |
| [`core.display_mode.adapter_modes`](host-core.md#core-display_mode-adapter_modes) | 0x01572A60 | scanner | host-core | all | keep | [host-core](host-core.md) |
| [`core.main.tls_index`](host-core.md#core-main-tls_index) | 0x0187AC7C | data_write | host-core | all | fix -> retired (HK1a) | [host-core](host-core.md) |
| [`era.intro_watchdog.intro_list`](era-menus.md#era-intro_watchdog-intro_list) | 0x019A4CA8 | scanner | era-menus | console | replace | [era-menus](era-menus.md) |
| [`core.dx_overlay.present_slot`](host-core.md#core-dx_overlay-present_slot) | runtime | vtable_slot | host-core | console | keep | [host-core](host-core.md) |
| [`in.controller.raw_input`](input.md#in-controller-raw_input) | host code (no exe address) | probe | input | all | fix | [input](input.md) |
| [`in.imports.createwindowexw`](host-core.md#in-imports-createwindowexw) | not imported | iat | host-core | all | retire | [host-core](host-core.md) |
| [`in.imports.getfileattributesexw`](host-core.md#in-imports-getfileattributesexw) | not imported | iat | host-core | all | retire | [host-core](host-core.md) |
| [`in.imports.getfileattributesw`](host-core.md#in-imports-getfileattributesw) | not imported | iat | host-core | all | retire | [host-core](host-core.md) |
| [`in.padaimer.scan_heap`](input.md#in-padaimer-scan_heap) | heap (HaloAimerData instances, vtable 0x | scanner | input | console | replace | [input](input.md) |
| [`lf.mod.opfor_is_bad_ptrs`](levelfix-render-ui.md#lf-mod-opfor_is_bad_ptrs) | host code (no exe address) | guard | levelfix | all | replace | [levelfix-render-ui](levelfix-render-ui.md) |
| [`lf.seh.seh`](levelfix-render-ui.md#lf-seh-seh) | host code (no exe address) | guard | levelfix | all | fix -> fixed (HK1b) | [levelfix-render-ui](levelfix-render-ui.md) |
| [`net.net_guard.getaddrinfo`](network.md#net-net_guard-getaddrinfo) | not imported | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.wsaconnect`](network.md#net-net_guard-wsaconnect) | not imported | iat | network | all | keep | [network](network.md) |
| [`net.net_guard.wsasendto`](network.md#net-net_guard-wsasendto) | not imported | iat | network | all | keep | [network](network.md) |
| [`pers.persistence.listener_commit_slot`](persistence.md#pers-persistence-listener_commit_slot) | run-time: *(*(0x01566B68)) + 0x20 | vtable_slot | persistence | all | fix | [persistence](persistence.md) |
