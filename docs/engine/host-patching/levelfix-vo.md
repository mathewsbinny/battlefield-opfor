# Level-fix guards: voice-over, blueprints, AI, animation, sound, resources (vo.rs)

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 148 sites: 116 retire, 14 fix, 9 replace, 9 keep.

The level-fix guards are installed once at host start from the start era (`levelfix::install(initial_mode)`). See
[levelfix.md](levelfix.md) for what the family is, the root-cause classes and the retirement plan.

`levelfix/vo.rs` holds 148 guards despite its name: the voice-over walk (every era) and its list walk (BF1943 and
BFBC1), and 146 BFBC1-only guards over blueprints, the AI settings and Kynapse world, animation (ANT), sound banks,
the resource manager and strings, soldiers, vehicles and the HUD.

**Root-cause classes (HK0).**
- **AI settings sub-objects null** (13 guards): the AI settings holder [0x18903E8] that 0x5B33C0 loads from
  `AI/Settings` has null sub-objects (+0x18, +0x6C, +0x7C, +0x80) in the BFBC1 port. Ship a complete PC `AI/Settings`
  in the BFBC1 install, or make one check after 0x5B33C0.
- **Our own kill switch:** 0xEFB240 (`SP_AI_PATHDATA`) is a bare `ret 0x10` that turns off BFBC1 path-data
  registration, so the Kynapse world has no nav data; that causes the Kynapse-member guards after it.
- **BFBC1 ANT animation data** (about 21): largely one missing-asset chain (0xA4EF90 returns 0, which flows through
  0xA35830 and is caught again downstream).
- **Unresolved references in the converted level data:** blueprints (LOAD-PART-4, LOAD-CSUM-1, REF-RES-5), forest,
  middle-growth and static model groups, vehicle, child and rotor components, soldier data, sounds (SND-NULL-1),
  weather.
- **Blanket guards on shared helpers:** 0x13FC1F0 (41 callers), 0x459530 (110 callers), the free wrappers (10,571 and
  74 callers), stricmp (146): replace each with a check at the caller that passes the null, with logging.
- **The resource manager's spin-wait** (0x4B86B3) now gives up after about 15 sleeps, so a slow but legitimate load
  comes back unloaded; it may be feeding later null guards.

**Bugs (HK0).** 0xF2A320 returns with eax not defined; 0xFDA3B8 tests a stack address against 0x01000000, so on a low
stack its fallback runs for every audio emitter; 0x4B869C skips the load-depth decrement (a leak per hit); 0x4493A3
calls the tree successor with ecx unset; 0x448FB3 skips the engine's resolved flag; 0x487BC0 stops an unsubscribe
walk at the first null; several guards reject valid pointers at or above 0x7FFF0000 (the host is large-address-aware)
or below 0x400000; leaks at 0xFF2ABF, 0x62A7BE, 0xF68D8C, 0xB11870.

## Hooks DC0 shows we need but do not have

- **one AI-settings completeness check after AI_init_difficulty 0x5B33C0 (inside AI_server_level_load 0x574FB0)** : replaces 13 scattered SP_AI_MGR guards that each zero a field of [0x018903E8]; log which AI/Settings reference is missing
- **one "AI off for this level" decision at AI_server_level_load (AI-START-1 level +0x3AE / Server.IsAiEnabled)** : if BFBC1 SP is to run without converted path data, gating the AI there removes SP_AI_PATHDATA and the Kynapse-member guards
- **a shared hit counter / rate-limited log for every naked guard's skip path** : all 74 sites are silent; nothing tells which data defects are still live, so none can be retired with evidence
- **?** 0x009C4085: The not-found case of the inner search in 0x009C3F60 leaves esi=0 and reads [esi+8]; unguarded (the engine assumes a match). Only matters if BFBC1 data reaches it; no hit reported.
- **?** 0x00F6BF70: One entry-level check on [ebx] (the anim init data's asset) would replace SP_ANIM_INIT0 / INIT1 / INIT2 and SP_F6C449, which all guard the same missing asset.
- **?** 0x00B02510: One check on [edi+0x44] at 0x00B025D1 could replace the three B025 guards.

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`lf.vo.vo_walk`](#lf-vo-vo_walk) | 0x006EA340 | detour | all | **fix** | 3 |
| [`lf.vo.vo_walk_list`](#lf-vo-vo_walk_list) | 0x006DBFE0 | detour | console | **retire** | 1 |
| [`lf.vo.ref_obj_bp`](#lf-vo-ref_obj_bp) | 0x006EFD23 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.ref_obj_bp2`](#lf-vo-ref_obj_bp2) | 0x006EFCA1 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.vo_walk_child`](#lf-vo-vo_walk_child) | 0x006EAC60 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.vo_walk_sub`](#lf-vo-vo_walk_sub) | 0x0062AEE0 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.ref_obj_fact`](#lf-vo-ref_obj_fact) | 0x005711EF | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.level_list_walk`](#lf-vo-level_list_walk) | 0x006EBFF0 | detour | bfbc1 | **retire** | 2 |
| [`lf.vo.get_array_18`](#lf-vo-get_array_18) | 0x013FC1F0 | detour | bfbc1 | **replace** | 2 |
| [`lf.vo.world_entry_guard`](#lf-vo-world_entry_guard) | 0x00561709 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.res_proxy_load`](#lf-vo-res_proxy_load) | 0x00459530 | detour | bfbc1 | **replace** | 1 |
| [`lf.vo.bp_lookup_guard`](#lf-vo-bp_lookup_guard) | 0x00717035 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.ingame_comp_init`](#lf-vo-ingame_comp_init) | 0x0078F520 | detour | bfbc1 | **retire** | 2 |
| [`lf.vo.ingame_comp_init2`](#lf-vo-ingame_comp_init2) | 0x0079E840 | detour | bfbc1 | **retire** | 1 |
| [`lf.vo.ingame_comp_update`](#lf-vo-ingame_comp_update) | 0x0078F5C0 | detour | bfbc1 | **retire** | 1 |
| [`lf.vo.ingame_comp_query`](#lf-vo-ingame_comp_query) | 0x0078F620 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.vo_walk_arr_guard`](#lf-vo-vo_walk_arr_guard) | 0x006E05B5 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sound_bank_item_guard`](#lf-vo-sound_bank_item_guard) | 0x00FF2ABF | guard | bfbc1 | **retire** | 3 |
| [`lf.vo.sound_bank_select_guard`](#lf-vo-sound_bank_select_guard) | 0x00FF27D8 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.audio_mix_item_guard`](#lf-vo-audio_mix_item_guard) | 0x01015450 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sound_node_update`](#lf-vo-sound_node_update) | 0x00FD9E70 | detour | bfbc1 | **retire** | 1 |
| [`lf.vo.comp_attach_null_guard`](#lf-vo-comp_attach_null_guard) | 0x007991C0 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.dbx_null_attr_guard`](#lf-vo-dbx_null_attr_guard) | 0x004EB52A | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_bp_entry_guard`](#lf-vo-sp_bp_entry_guard) | 0x005AC6D6 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_bp_esi_guard`](#lf-vo-sp_bp_esi_guard) | 0x005AC704 | guard | bfbc1 | **keep** | 1 |
| [`lf.vo.sp_ai_mgr_guard`](#lf-vo-sp_ai_mgr_guard) | 0x00E9BA00 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr2_guard`](#lf-vo-sp_ai_mgr2_guard) | 0x00F2F03B | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr3_guard`](#lf-vo-sp_ai_mgr3_guard) | 0x00EB6800 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr4_guard`](#lf-vo-sp_ai_mgr4_guard) | 0x00EBC3E7 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr5_guard`](#lf-vo-sp_ai_mgr5_guard) | 0x00F27F1E | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_list2_null_guard`](#lf-vo-sp_list2_null_guard) | 0x005A8B3C | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_anim_res_guard`](#lf-vo-sp_anim_res_guard) | 0x00F6808C | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_anim_ctor_guard`](#lf-vo-sp_anim_ctor_guard) | 0x00F36BC0 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_list3_null_guard`](#lf-vo-sp_list3_null_guard) | 0x00571DD0 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_anim_data_guard`](#lf-vo-sp_anim_data_guard) | 0x0062A7BE | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_anim_init1_guard`](#lf-vo-sp_anim_init1_guard) | 0x00F6C112 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_anim_init2_guard`](#lf-vo-sp_anim_init2_guard) | 0x00F6C17A | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_mgr6_guard`](#lf-vo-sp_ai_mgr6_guard) | 0x00EFD2F2 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_terr_b14_guard`](#lf-vo-sp_terr_b14_guard) | 0x006EC021 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ent44_flag_guard`](#lf-vo-sp_ent44_flag_guard) | 0x00554A85 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr7_guard`](#lf-vo-sp_ai_mgr7_guard) | 0x00E94AAD | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ent44_c0_guard`](#lf-vo-sp_ent44_c0_guard) | 0x0053E37C | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr8_guard`](#lf-vo-sp_ai_mgr8_guard) | 0x00E52D05 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ent44_flag2_guard`](#lf-vo-sp_ent44_flag2_guard) | 0x0053E5F7 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_mgr9_guard`](#lf-vo-sp_ai_mgr9_guard) | 0x00E6D673 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_mgr10_guard`](#lf-vo-sp_ai_mgr10_guard) | 0x00E6D8D0 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_mgr11_guard`](#lf-vo-sp_ai_mgr11_guard) | 0x00E6DA89 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ent44_c0_b_guard`](#lf-vo-sp_ent44_c0_b_guard) | 0x0053E66C | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr12_guard`](#lf-vo-sp_ai_mgr12_guard) | 0x00EBC4F0 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_vec_last_guard`](#lf-vo-sp_vec_last_guard) | 0x0062805C | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ent08_e0_guard`](#lf-vo-sp_ent08_e0_guard) | 0x0071C3DB | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr13_guard`](#lf-vo-sp_ai_mgr13_guard) | 0x00F2CDA5 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ent08_c4_guard`](#lf-vo-sp_ent08_c4_guard) | 0x00611E2F | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ent80_68_guard`](#lf-vo-sp_ent80_68_guard) | 0x006DC736 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr14_guard`](#lf-vo-sp_ai_mgr14_guard) | 0x00F2CE18 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr15_guard`](#lf-vo-sp_ai_mgr15_guard) | 0x00F2CE25 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_mgr16_guard`](#lf-vo-sp_ai_mgr16_guard) | 0x00F2A320 | guard | bfbc1 | **fix** -> fixed (HK1b) | 2 |
| [`lf.vo.sp_ai_mgr17_guard`](#lf-vo-sp_ai_mgr17_guard) | 0x00EB7290 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_type_idx_guard`](#lf-vo-sp_type_idx_guard) | 0x00FE2A20 | guard | bfbc1 | **keep** | 1 |
| [`lf.vo.sp_ai_mgr18_guard`](#lf-vo-sp_ai_mgr18_guard) | 0x00EB9EB5 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_arr10_guard`](#lf-vo-sp_arr10_guard) | 0x006EC8B1 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_veh_slot_guard`](#lf-vo-sp_veh_slot_guard) | 0x006BD434 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_veh_slot2_guard`](#lf-vo-sp_veh_slot2_guard) | 0x0069F52E | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_obj20_guard`](#lf-vo-sp_ai_obj20_guard) | 0x00594EDA | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_esi14_guard`](#lf-vo-sp_ai_esi14_guard) | 0x005ACE57 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_matcpy_guard`](#lf-vo-sp_ai_matcpy_guard) | 0x00E93ED2 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_getac_guard`](#lf-vo-sp_ai_getac_guard) | 0x00E93A10 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_arr1c_guard`](#lf-vo-sp_ai_arr1c_guard) | 0x0058F830 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_nav_guard`](#lf-vo-sp_ai_nav_guard) | 0x00F10960 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_sub14_guard`](#lf-vo-sp_ai_sub14_guard) | 0x005AF9F8 | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_ai_ebx24_guard`](#lf-vo-sp_ai_ebx24_guard) | 0x00E6B2FB | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_pathdata_guard`](#lf-vo-sp_ai_pathdata_guard) | 0x00EFB240 | detour | bfbc1 | **replace** | 1 |
| [`lf.vo.sp_ai_eb86_guard`](#lf-vo-sp_ai_eb86_guard) | 0x00EB8660 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_ai_ebd2_guard`](#lf-vo-sp_ai_ebd2_guard) | 0x00EBD20A | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_fda3_guard`](#lf-vo-sp_fda3_guard) | 0x00FDA3B8 | guard | bfbc1 | **fix** -> fixed (HK1b) | 2 |
| [`lf.vo.sp_6b697b_guard`](#lf-vo-sp_6b697b_guard) | 0x006B697B | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_b025d1_guard`](#lf-vo-sp_b025d1_guard) | 0x00B025D1 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_b025ee_guard`](#lf-vo-sp_b025ee_guard) | 0x00B025EE | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_b02651_guard`](#lf-vo-sp_b02651_guard) | 0x00B02651 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_anim_init0_guard`](#lf-vo-sp_anim_init0_guard) | 0x00F6C0D1 | guard | bfbc1 | **fix** | 1 |
| [`lf.vo.sp_a4f800_guard`](#lf-vo-sp_a4f800_guard) | 0x00A4F800 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_free_41b8b0_guard`](#lf-vo-sp_free_41b8b0_guard) | 0x0041B8B0 | guard | bfbc1 | **replace** | 4 |
| [`lf.vo.sp_f36b80_guard`](#lf-vo-sp_f36b80_guard) | 0x00F36B80 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_a4ef90_guard`](#lf-vo-sp_a4ef90_guard) | 0x00A4EF90 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_a4efb0_guard`](#lf-vo-sp_a4efb0_guard) | 0x00A4EFB0 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f6c449_guard`](#lf-vo-sp_f6c449_guard) | 0x00F6C449 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_strbuf_7f80_guard`](#lf-vo-sp_strbuf_7f80_guard) | 0x00507F80 | guard | bfbc1 | **keep** | 2 |
| [`lf.vo.sp_strbuf_7fb0_guard`](#lf-vo-sp_strbuf_7fb0_guard) | 0x00507FB0 | guard | bfbc1 | **keep** | 1 |
| [`lf.vo.sp_strbuf_7fd0_guard`](#lf-vo-sp_strbuf_7fd0_guard) | 0x00507FD0 | guard | bfbc1 | **keep** | 2 |
| [`lf.vo.sp_f5cc10_guard`](#lf-vo-sp_f5cc10_guard) | 0x00F5CC10 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f62ba1_guard`](#lf-vo-sp_f62ba1_guard) | 0x00F62BA1 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f6b52b_guard`](#lf-vo-sp_f6b52b_guard) | 0x00F6B52B | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f689f9_guard`](#lf-vo-sp_f689f9_guard) | 0x00F689F9 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_a4f020_guard`](#lf-vo-sp_a4f020_guard) | 0x00A4F020 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f68cc4_guard`](#lf-vo-sp_f68cc4_guard) | 0x00F68CC4 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f42eea_guard`](#lf-vo-sp_f42eea_guard) | 0x00F42EEA | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_4b2ed3_guard`](#lf-vo-sp_4b2ed3_guard) | 0x004B2ED3 | guard | bfbc1 | **fix** | 3 |
| [`lf.vo.sp_f68d8c_guard`](#lf-vo-sp_f68d8c_guard) | 0x00F68D8C | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_f68e90_guard`](#lf-vo-sp_f68e90_guard) | 0x00F68E90 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_eastr_401340_guard`](#lf-vo-sp_eastr_401340_guard) | 0x00401340 | guard | bfbc1 | **replace** | 2 |
| [`lf.vo.sp_f68d40_guard`](#lf-vo-sp_f68d40_guard) | 0x00F68D40 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f691cc_guard`](#lf-vo-sp_f691cc_guard) | 0x00F691CC | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_f5d230_guard`](#lf-vo-sp_f5d230_guard) | 0x00F5D230 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_free_41b7f0_guard`](#lf-vo-sp_free_41b7f0_guard) | 0x0041B7F0 | guard | bfbc1 | **replace** | 3 |
| [`lf.vo.sp_1016679_guard`](#lf-vo-sp_1016679_guard) | 0x01016679 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_45ae5d_guard`](#lf-vo-sp_45ae5d_guard) | 0x0045AE5D | guard | bfbc1 | **replace** | 3 |
| [`lf.vo.sp_465311_guard`](#lf-vo-sp_465311_guard) | 0x00465311 | guard | bfbc1 | **fix** | 4 |
| [`lf.vo.sp_8745d6_guard`](#lf-vo-sp_8745d6_guard) | 0x008745D6 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_6c9e40_guard`](#lf-vo-sp_6c9e40_guard) | 0x006C9E40 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_4b8341_guard`](#lf-vo-sp_4b8341_guard) | 0x004B8341 | guard | bfbc1 | **fix** | 3 |
| [`lf.vo.sp_490ab0_guard`](#lf-vo-sp_490ab0_guard) | 0x00490AB0 | guard | bfbc1 | **fix** | 3 |
| [`lf.vo.sp_8be75d_guard`](#lf-vo-sp_8be75d_guard) | 0x008BE75D | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_6c370a_guard`](#lf-vo-sp_6c370a_guard) | 0x006C370A | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_b0380d_guard`](#lf-vo-sp_b0380d_guard) | 0x00B0380D | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_ccc220_guard`](#lf-vo-sp_ccc220_guard) | 0x00CCC220 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_b040f8_guard`](#lf-vo-sp_b040f8_guard) | 0x00B040F8 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_5afa4a_guard`](#lf-vo-sp_5afa4a_guard) | 0x005AFA4A | guard | bfbc1 | **keep** | 1 |
| [`lf.vo.sp_78fa37_guard`](#lf-vo-sp_78fa37_guard) | 0x0078FA37 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_78edc0_guard`](#lf-vo-sp_78edc0_guard) | 0x0078EDC0 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_af82b0_guard`](#lf-vo-sp_af82b0_guard) | 0x00AF82B0 | guard | all | **keep** | 0 |
| [`lf.vo.sp_b11870_guard`](#lf-vo-sp_b11870_guard) | 0x00B11870 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_b11951_guard`](#lf-vo-sp_b11951_guard) | 0x00B11951 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_b11970_guard`](#lf-vo-sp_b11970_guard) | 0x00B11970 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_f2cc2d_guard`](#lf-vo-sp_f2cc2d_guard) | 0x00F2CC2D | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_eae270_guard`](#lf-vo-sp_eae270_guard) | 0x00EAE270 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_74d885_guard`](#lf-vo-sp_74d885_guard) | 0x0074D885 | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_fa8a4e_guard`](#lf-vo-sp_fa8a4e_guard) | 0x00FA8A4E | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_448fb3_guard`](#lf-vo-sp_448fb3_guard) | 0x00448FB3 | guard | bfbc1 | **fix** -> fixed (HK1b) | 2 |
| [`lf.vo.sp_4b869c_guard`](#lf-vo-sp_4b869c_guard) | 0x004B869C | guard | bfbc1 | **fix** -> fixed (HK1b) | 1 |
| [`lf.vo.sp_449871_guard`](#lf-vo-sp_449871_guard) | 0x00449871 | guard | bfbc1 | **keep** | 0 |
| [`lf.vo.sp_487bc0_guard`](#lf-vo-sp_487bc0_guard) | 0x00487BC0 | guard | bfbc1 | **fix** -> fixed (HK1b) | 1 |
| [`lf.vo.sp_43d5c5_guard`](#lf-vo-sp_43d5c5_guard) | 0x0043D5C5 | guard | bfbc1 | **keep** | 1 |
| [`lf.vo.sp_508220_guard`](#lf-vo-sp_508220_guard) | 0x00508220 | guard | bfbc1 | **replace** | 2 |
| [`lf.vo.sp_6ca0b0_guard`](#lf-vo-sp_6ca0b0_guard) | 0x006CA0B0 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_af8560_guard`](#lf-vo-sp_af8560_guard) | 0x00AF8560 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_40a3c0_guard`](#lf-vo-sp_40a3c0_guard) | 0x0040A3C0 | guard | bfbc1 | **replace** | 2 |
| [`lf.vo.sp_f67ad6_guard`](#lf-vo-sp_f67ad6_guard) | 0x00F67AD6 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_aec8c0_guard`](#lf-vo-sp_aec8c0_guard) | 0x00AEC8C0 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_4b86b3_guard`](#lf-vo-sp_4b86b3_guard) | 0x004B86B3 | guard | bfbc1 | **fix** -> fixed (HK1b) | 2 |
| [`lf.vo.sp_f632db_guard`](#lf-vo-sp_f632db_guard) | 0x00F632DB | guard | bfbc1 | **retire** | 1 |
| [`lf.vo.sp_f69b84_guard`](#lf-vo-sp_f69b84_guard) | 0x00F69B84 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_95666e_guard`](#lf-vo-sp_95666e_guard) | 0x0095666E | guard | bfbc1 | **retire** | 2 |
| [`lf.vo.sp_e6a710_guard`](#lf-vo-sp_e6a710_guard) | 0x00E6A710 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_4495e0_guard`](#lf-vo-sp_4495e0_guard) | 0x004495E0 | guard | bfbc1 | **fix** | 3 |
| [`lf.vo.sp_9c4055_guard`](#lf-vo-sp_9c4055_guard) | 0x009C4058 | guard | bfbc1 | **keep** | 2 |
| [`lf.vo.sp_4493a3_guard`](#lf-vo-sp_4493a3_guard) | 0x004493A3 | guard | bfbc1 | **fix** -> fixed (HK1b) | 1 |
| [`lf.vo.sp_list_null_guard`](#lf-vo-sp_list_null_guard) | 0x005A8A34 | guard | bfbc1 | **retire** | 0 |
| [`lf.vo.sp_level_walk_guard`](#lf-vo-sp_level_walk_guard) | 0x006EFF8A | guard | bfbc1 | **retire** | 1 |

## Trail, site by site

<a id="lf-vo-vo_walk"></a>

### `lf.vo.vo_walk`: 0x006EA340 (detour)

**What it is.** Skips a ReferenceObjectData (type 0x1C11E64, is-kind-of 0x4E6100) whose blueprint (+0x78) or blueprint Object (+0x50) is null, and a null object, before the voice-over set-up walk crashes at 0x6EA3F0.

- **Site:** in DC0's function 0x006EA340 (Voice_over_set_up_walk), 2560 bytes, at its start; original `83 EC 24 C6 04 24 00`; patch: E9 <rel32 to detour_vo_walk> + 2 x 90.
- **Gate:** always (installed once at host start from the initial mode, before the engine runs) (era `all`).
- **Convention:** cdecl(object, a, b), plain ret.
- **What it must preserve:** cdecl, no callee cleanup; detour is extern "cdecl" with 3 args and calls the trampoline (copied bytes `sub esp,24h; mov byte [esp],0` hold no relative instruction): yes
- **Callers and reach:** 7 per DC0: the VO walk recursion itself (20 call sites), 0x6DBFE0 kit list walk, 0x6E0520 array walk, 0x6E84C0, 0x6E8550, 0x6EAD40, 0x6ED920
- **Why it exists:** root cause **data**: crashes.md row 0x006EA3F0 / LOAD-PART-4: a blueprint whose Object is null (WW2 kits, Onslaught console ports).
- **The fix that would retire it:** the WW2 / Onslaught installers: every kit blueprint must carry its Object (LOAD-PART-4)
- **Evidence:** spec rules LOAD-PART-4 (`<suite>/spec/engine/loading.md`), MOD-FIX-1 (`<suite>/spec/engine/module.md`); crashes.md: 0x006EA3F0 voice-over walk, a blueprint whose Object is null (LOAD-PART-4); commit 70e84e2 moved it to every era to match OPFOR; sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** src/dll/levelfix.cpp:378-433 VoWalkDetour: same address, same prologue, same test; OPFOR also logs and wraps in __try - differs
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs). OPFOR logs up to 20 skipped references with names; ours logs nothing.
  - Also skips when the blueprint pointer itself is null, which OPFOR does not (harmless widening, but undocumented).
  - No SEH around the type / is-kind-of calls on a possibly dangling object (OPFOR wraps them in __try).
- **How it is verified:** static: done (prologue, cdecl, no relative bytes); live: an Onslaught console-port load with a log line added; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); changed 2026-11-27 70e84e2 install moved to every era (OPFOR parity, Onslaught console ports); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4336`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.vo_walk`.

<a id="lf-vo-vo_walk_list"></a>

### `lf.vo.vo_walk_list`: 0x006DBFE0 (detour)

**What it is.** Drops a kit-list walk whose owner argument is a small/null pointer.

- **Site:** in DC0's function 0x006DBFE0, 71 bytes, at its start; original `51 8B 4C 24 08`; patch: E9 <rel32 to detour_vo_walk_list>.
- **Gate:** era: bf1943+bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `console`).
- **Convention:** cdecl(owner, a, b), plain ret (0x6DC026).
- **What it must preserve:** cdecl; detour calls the trampoline (`push ecx; mov ecx,[esp+8]`, no relative): yes
- **Callers and reach:** 1 per DC0: the VO walk 0x6EA340
- **Why it exists:** root cause **data**: The VO walk passes a null owner field from a kit / object; same data family as VO_WALK (LOAD-PART-4).
- **The fix that would retire it:** BF1943 / BFBC1 kit converters: no null object references in kit lists
- **A better hook:** fold into VO_WALK's detour (the only caller) or check the field at the 0x6EA340 call site
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); DC0: single caller 0x6EA340; sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BF1943 / BFBC1 load with a hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4349`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.vo_walk_list`.

<a id="lf-vo-ref_obj_bp"></a>

### `lf.vo.ref_obj_bp`: 0x006EFD23 (guard)

**What it is.** Skips a ReferenceObjectData in the level checksum whose blueprint or blueprint Object is null.

- **Site:** in DC0's function 0x006EFBC0 (Md5Buffer_checksum_over_LevelData_Objects), 1450 bytes, +0x163; original `8B 47 78 8B 78 50`; patch: E9 <rel32 to ref_obj_bp_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in Md5Buffer 0x6EFBC0 inner object loop (live: edi = object, ebx, [esp+1C] index).
- **What it must preserve:** flags not needed after CONT (next is mov/sub); skip lands on the inner-loop increment 0x6EFDA4 at the same stack depth: yes
- **Callers and reach:** 2 per DC0: 0x567DF0, 0x829B00 (server and client level checksum)
- **Why it exists:** root cause **data**: crashes.md 0x006EFF8A / 0x006EFCA4: a placement whose blueprint was not created or a null LevelData.Objects item (LOAD-CSUM-1, REF-RES-5).
- **The fix that would retire it:** BFBC1 level converter: every ReferenceObjectData must resolve its blueprint (REF-RES-5)
- **Evidence:** spec rules LOAD-CSUM-1 (`<suite>/spec/engine/loading.md`), NET-VER-4 (`<suite>/spec/engine/network.md`), REF-RES-5 (`<suite>/spec/model/references.md`); crashes.md rows 0x006EFCA4 / 0x006EFF8A; sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Skipped objects are silently left out of the level MD5; harmless offline only because server and client run the same skip.
- **How it is verified:** static: done; live: BFBC1 SP load with a hit counter after the converter fix; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4363`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.ref_obj_bp`.

<a id="lf-vo-ref_obj_bp2"></a>

### `lf.vo.ref_obj_bp2`: 0x006EFCA1 (guard)

**What it is.** Skips an outer-loop object whose blueprint (+0x78) or blueprint Object (+0x50) is null in the level checksum (crash 0x6EFCA4).

- **Site:** in DC0's function 0x006EFBC0 (Md5Buffer_checksum_over_LevelData_Objects), 1450 bytes, +0xE1; original `8B 46 78 8B 48 50`; patch: E9 <rel32 to ref_obj_bp2_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in Md5Buffer 0x6EFBC0 outer loop (live: esi = object; target is also the jump target of 0x6EFC96).
- **What it must preserve:** skip 0x6F010D is the outer-loop increment at the same depth; the branch from 0x6EFC96 lands on the patch start: yes
- **Callers and reach:** 2 per DC0: 0x567DF0, 0x829B00
- **Why it exists:** root cause **data**: crashes.md 0x006EFCA4: a placement whose blueprint was not created (LOAD-CSUM-1, CSUM-CHK-3, REF-RES-5).
- **The fix that would retire it:** BFBC1 level converter: blueprint references must resolve
- **Evidence:** spec rules CSUM-CHK-3 (`<suite>/spec/model/registration.md`), LOAD-CSUM-1 (`<suite>/spec/engine/loading.md`), REF-RES-5 (`<suite>/spec/model/references.md`); crashes.md row 0x006EFCA4; sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** as REF_OBJ_BP; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4374`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.ref_obj_bp2`.

<a id="lf-vo-vo_walk_child"></a>

### `lf.vo.vo_walk_child`: 0x006EAC60 (guard)

**What it is.** Skips the child walk when [object+0xD8] is null.

- **Site:** in DC0's function 0x006EA340 (Voice_over_set_up_walk), 2560 bytes, +0x920; original `8B 8E D8 00 00 00`; patch: E9 <rel32 to vo_walk_child_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in the VO walk (live: esi = object).
- **What it must preserve:** skip 0x6EAC8A is the engine's own null path (0x6EAC6B / 0x6EAC75 branch there): yes
- **Callers and reach:** VO walk (7 callers, see VO_WALK)
- **Why it exists:** root cause **data**: An object of the kind checked at 0x6EAC57 (type 0x1BFF46C) with a null +0xD8 member: converted BFBC1 data missing that reference.
- **The fix that would retire it:** BFBC1 converter: fill the +0xD8 reference (identify the field from type 0x1BFF46C)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 load, hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4385`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.vo_walk_child`.

<a id="lf-vo-vo_walk_sub"></a>

### `lf.vo.vo_walk_sub`: 0x0062AEE0 (guard)

**What it is.** Skips a list item that is null or whose +0x2C array owner is null, before getArray_0x18 on it.

- **Site:** in DC0's function 0x0062AEB0, 130 bytes, +0x30; original `8B 0C 98 8B 49 2C`; patch: E9 <rel32 to vo_walk_sub_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x62AEB0 (live: eax = array base, ebx = index; an out-pointer arg is already pushed at 0x62AEDF).
- **What it must preserve:** skip pops the pushed out-pointer (add esp,4) and lands on the loop increment 0x62AF1A: yes
- **Callers and reach:** 1 per DC0: the VO walk
- **Why it exists:** root cause **data**: Null item / null +0x2C in a converted list walked by the VO set-up.
- **The fix that would retire it:** BFBC1 converter: no null list items
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Overlaps GET_ARRAY_18 (which already turns a null owner into an empty array); one of the two is redundant.
- **How it is verified:** live BFBC1 load, hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4396`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.vo_walk_sub`.

<a id="lf-vo-ref_obj_fact"></a>

### `lf.vo.ref_obj_fact`: 0x005711EF (guard)

**What it is.** Returns "no entity" for a ReferenceObjectData with a null blueprint instead of crashing.

- **Site:** in DC0's function 0x005711B0, 2870 bytes, +0x3F; original `8B 46 78 8B 58 50`; patch: E9 <rel32 to ref_obj_fact_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in the entity factory 0x5711B0 (live: esi = ReferenceObjectData).
- **What it must preserve:** only eax null is tested; a null +0x50 falls into the engine's own test at 0x5711FB; skip 0x571218 is the engine's return-0 path at the same depth: yes
- **Callers and reach:** 3 per DC0: 0x5710B0, 0x571CF0 (from AI_server_level_load), 0x571F10
- **Why it exists:** root cause **data**: Placement whose blueprint was not created (REF-RES-5).
- **The fix that would retire it:** BFBC1 level converter: resolve blueprints
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** static: done; live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4407`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.ref_obj_fact`.

<a id="lf-vo-level_list_walk"></a>

### `lf.vo.level_list_walk`: 0x006EBFF0 (detour)

**What it is.** Drops the forest / model-group item set-up when its third argument (an item's +0x2C) is null.

- **Site:** in DC0's function 0x006EBFF0, 259 bytes, at its start; original `83 EC 18 53 55 56 57`; patch: E9 <rel32 to detour_level_list_walk> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, a0, a1, a2), ret 0xC (0x6EC0F0).
- **What it must preserve:** fastcall detour with 3 stack args pops 12 = ret 0xC; trampoline bytes have no relative: yes
- **Callers and reach:** 1 per DC0: 0x6F38B0, which is called only by ServerForestEntity construction 0x5549C0 and ClientForestEntity model-group construction 0x8FC260; a2 = [list item + 0x2C]
- **Why it exists:** root cause **data**: A forest / middlegrowth entity data item with a null +0x2C reference (BFBC1 vegetation data).
- **The fix that would retire it:** BFBC1 level converter: forest / middlegrowth entity data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Misnamed: not a level-list walk but forest / model-group construction (0x6F38B0 <- ServerForestEntity / ClientForestEntity).
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 load, hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4418`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.level_list_walk`.

<a id="lf-vo-get_array_18"></a>

### `lf.vo.get_array_18`: 0x013FC1F0 (detour)

**What it is.** Universal null-this guard: a getArray_0x18 on a null owner returns a static empty array.

- **Site:** in DC0's function 0x013FC1F0, 12 bytes, at its start; original `8B 44 24 04 83 C1 18`; patch: E9 <rel32 to detour_get_array_18> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, out*), ret 4 (12-byte getter: *out = this+0x18).
- **What it must preserve:** full replacement, never calls the trampoline; fastcall with 1 stack arg = ret 4; returns out like the original: yes
- **Callers and reach:** 41 per DC0 (shared helper across server tree bangers, VO walk, AI 0x5AC4C0, forest, model groups ...)
- **Why it exists:** root cause **data**: Some BFBC1 owner object is null; which caller(s) actually hit it is not recorded.
- **The fix that would retire it:** the converter fix for whichever caller hits it (log the return address to find it)
- **A better hook:** the specific caller(s): log the return address once, then guard those call sites (as VO_WALK_SUB / LEVEL_LIST_WALK already do) and remove the blanket hook
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Blanket guard on a 41-caller helper: hides every null owner in every BFBC1 system without a trace.
  - EMPTY_REF_ARRAY's 8 vtable slots are all a 2-register fastcall returning 0 with no stack cleanup; a caller using any slot that takes stack arguments (element access) would unbalance the stack. Viewed callers only call slot 0 (size).
- **How it is verified:** one live run logging return addresses of null-this calls; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4429`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.get_array_18`.

<a id="lf-vo-world_entry_guard"></a>

### `lf.vo.world_entry_guard`: 0x00561709 (guard)

**What it is.** Skips an auto-team world entry that is null or has a null +0x88.

- **Site:** in DC0's function 0x005616D0, 699 bytes, +0x39; original `8B 80 88 00 00 00`; patch: E9 <rel32 to world_entry_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x5616D0 (ServerAutoTeamEntity) loop (live: eax = entry from 0x6CA310, esi = index).
- **What it must preserve:** skip 0x56174F reloads eax and increments the loop at the same depth (0x6CA310 pops its arg): yes
- **Callers and reach:** 1 per DC0: ServerAutoTeamEntity 0x699D10
- **Why it exists:** root cause **data**: A BFBC1 auto-team / spawn entry with no +0x88 data.
- **The fix that would retire it:** BFBC1 converter: auto-team entity data (GMD-SW rules cite this function)
- **Evidence:** spec rules GMD-SW-1 (`<suite>/spec/engine/gamemodes.md`), GMD-SW-2 (`<suite>/spec/engine/gamemodes.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 load, hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4440`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.world_entry_guard`.

<a id="lf-vo-res_proxy_load"></a>

### `lf.vo.res_proxy_load`: 0x00459530 (detour)

**What it is.** Turns a null name-pointer argument of the resource proxy load into an empty string.

- **Site:** in DC0's function 0x00459530, 15 bytes, at its start; original `8B 44 24 04 8B 10`; patch: E9 <rel32 to detour_res_proxy_load> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, const char** name, a1, a2, a3), thunk that derefs name and tail-jumps 0x449810 (ret 0x14).
- **What it must preserve:** fastcall detour with 5 stack args pops 0x14 = 0x449810's ret 0x14; trampoline (`mov eax,[esp+4]; mov edx,[eax]`) has no relative: yes
- **Callers and reach:** 110 per DC0 (sites_raw count 177), incl. Session::startLocalSession 0x565450
- **Why it exists:** root cause **unknown**: Which caller passes a null name pointer is not recorded; decide with one live run logging the return address.
- **A better hook:** the caller that passes the null pointer (find it by logging the return address), or the resource-load function 0x4594F0 path if it is a missing asset name
- **Evidence:** spec rules ERA-MOD-2 (`<suite>/spec/engine/gamemodes.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Blanket guard on a 110-caller thunk with no logging.
- **How it is verified:** live BFBC1 SP run logging the return address of each null-name call; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4451`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.res_proxy_load`.

<a id="lf-vo-bp_lookup_guard"></a>

### `lf.vo.bp_lookup_guard`: 0x00717035 (guard)

**What it is.** Returns "not found" when the lookup entry's +0xD8 is null.

- **Site:** in DC0's function 0x00716FB0, 177 bytes, +0x85; original `8B 88 D8 00 00 00`; patch: E9 <rel32 to bp_lookup_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x716FB0 (live: eax = [ebx+0xC]).
- **What it must preserve:** skip 0x71705B is the engine's own return-0 path at the same depth: yes
- **Callers and reach:** 6 per DC0, incl. ServerVehicleSpawnEntity 0x72DD50
- **Why it exists:** root cause **data**: A BFBC1 vehicle-spawn / blueprint entry with a null +0xD8 reference.
- **The fix that would retire it:** BFBC1 converter: vehicle spawn data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - [ebx+0xC] itself (0x717032) is not checked.
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4462`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.bp_lookup_guard`.

<a id="lf-vo-ingame_comp_init"></a>

### `lf.vo.ingame_comp_init`: 0x0078F520 (detour)

**What it is.** Skips the vehicle-component in-game part init when its data argument is null.

- **Site:** in DC0's function 0x0078F520, 151 bytes, at its start; original `56 8B F1 8B 4C 24 08`; patch: E9 <rel32 to detour_ingame_comp_init> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, data), ret 4.
- **What it must preserve:** fastcall 1 stack arg pops 4; trampoline has no relative: yes
- **Callers and reach:** 2 per DC0: ServerVehicleComponent 0x68BBC0 and ClientVehicleComponent 0x7EB090 (data = the component constructor's data argument)
- **Why it exists:** root cause **data**: A vehicle component created with null data (BFBC1 vehicle blueprint references not resolved); INIT2 / UPDATE / QUERY guard the knock-on nulls of the same object.
- **The fix that would retire it:** BFBC1 vehicle converter: component data references
- **A better hook:** one check in the vehicle component constructors (0x68BBC0 / 0x7EB090), or none after the data fix
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Leaves [this+0x10] null, which is why INGAME_COMP_UPDATE and INGAME_COMP_QUERY exist (a guard chain).
- **How it is verified:** live BFBC1 SP run with a hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4473`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.ingame_comp_init`.

<a id="lf-vo-ingame_comp_init2"></a>

### `lf.vo.ingame_comp_init2`: 0x0079E840 (detour)

**What it is.** Skips the child-component init when its second argument is null.

- **Site:** in DC0's function 0x0079E840, 298 bytes, at its start; original `53 55 56 8B F1`; patch: E9 <rel32 to detour_ingame_comp_init2>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, a0, a1), ret 8.
- **What it must preserve:** fastcall 2 stack args pops 8; trampoline no relative: yes
- **Callers and reach:** 2 per DC0: ServerChildComponent 0x6F4430, ClientChildComponent 0x7EBA70
- **Why it exists:** root cause **data**: Same family as INGAME_COMP_INIT: child component with null data.
- **The fix that would retire it:** BFBC1 vehicle converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4488`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.ingame_comp_init2`.

<a id="lf-vo-ingame_comp_update"></a>

### `lf.vo.ingame_comp_update`: 0x0078F5C0 (detour)

**What it is.** Skips the update when [this+0x10] (set by the init) is null.

- **Site:** in DC0's function 0x0078F5C0, 75 bytes, at its start; original `56 8B F1 8B 4E 10`; patch: E9 <rel32 to detour_ingame_comp_update> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, a0), ret 4.
- **What it must preserve:** fastcall 1 stack arg; trampoline no relative: yes
- **Callers and reach:** 2 per DC0: ServerVehicleComponent 0x694BB0, ClientVehicleComponent 0x7EB340
- **Why it exists:** root cause **data**: Consequence of INGAME_COMP_INIT skipping the init (null component data).
- **The fix that would retire it:** BFBC1 vehicle converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4503`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.ingame_comp_update`.

<a id="lf-vo-ingame_comp_query"></a>

### `lf.vo.ingame_comp_query`: 0x0078F620 (guard)

**What it is.** Answers false when [this+0x10] is null.

- **Site:** in DC0's function 0x0078F620, 13 bytes, at its start; original `8B 49 10 8B 01`; patch: E9 <rel32 to ingame_comp_query_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this), tail-jumps vtable+0x94; no stack args (callers 0x68C230 / 0x68C280 push none).
- **What it must preserve:** null path `xor eax,eax; ret` is correct since the callers push no args: yes
- **Callers and reach:** 2 per DC0: ServerVehicleComponent 0x68C230, 0x68C280 (al = 0 makes them return 1)
- **Why it exists:** root cause **data**: Consequence of INGAME_COMP_INIT (null component data).
- **The fix that would retire it:** BFBC1 vehicle converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4518`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.ingame_comp_query`.

<a id="lf-vo-vo_walk_arr_guard"></a>

### `lf.vo.vo_walk_arr_guard`: 0x006E05B5 (guard)

**What it is.** Skips a null array item before passing its +0x50 to the VO walk.

- **Site:** in DC0's function 0x006E0520, 178 bytes, +0x95; original `8B 0E 8B 51 50`; patch: E9 <rel32 to vo_walk_arr_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x6E0520 loop (live: esi = item, eax, ebx, edi count).
- **What it must preserve:** skip 0x6E05C5 is the loop increment after the call's cleanup: yes
- **Callers and reach:** 1 per DC0: the VO walk
- **Why it exists:** root cause **data**: Null item in a kit / object array (LOAD-PART-4 family).
- **The fix that would retire it:** BFBC1 converter: no null array items
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4529`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.vo_walk_arr_guard`.

<a id="lf-vo-sound_bank_item_guard"></a>

### `lf.vo.sound_bank_item_guard`: 0x00FF2ABF (guard)

**What it is.** Skips a sampler whose wave entry (+0x14) is null, clearing its 16-byte slot, instead of crashing at 0xFF2AC2.

- **Site:** in DC0's function 0x00FF2A00, 340 bytes, +0xBF; original `8B 68 14 8B 45 0C`; patch: E9 <rel32 to sound_bank_item_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in the client sound set-up 0xFF2A00 loop (live: eax = item, esi = bank, [esp+14] = slot offset).
- **What it must preserve:** skip re-creates the two slot clears the normal path does before 0xFF2B11 and lands at the same depth: mostly
- **Callers and reach:** 1 per DC0: 0xFF2B90
- **Why it exists:** root cause **data**: SND-NULL-1: a sampler whose wave map entry resolves to no wave (hidden by a deleted marker or an on-demand wave out of its bundle).
- **The fix that would retire it:** BFBC1 install / bundle pipeline: every wave a loaded sound names must resolve (SND-NULL-1, PREC-ORD-1)
- **Evidence:** spec rules SND-NULL-1 (`<suite>/spec/engine/audio.md`); audio.md SND-NULL-1 (0xFF2AC2); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - The skip writes 0 into the slot without releasing a previous entry the normal path releases (0xFF2AEB vtable+4): a reference leak if the slot was filled.
  - ebp is left 0 on the skip path (only a loop temporary; restored by the epilogue).
- **How it is verified:** live BFBC1 SP load with a hit counter after the sound fix; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4540`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sound_bank_item_guard`.

<a id="lf-vo-sound_bank_select_guard"></a>

### `lf.vo.sound_bank_select_guard`: 0x00FF27D8 (guard)

**What it is.** Returns early when the selected bank entry is null.

- **Site:** in DC0's function 0x00FF27A0, 180 bytes, +0x38; original `8B 14 08 8B 0D D8 7C 9A 01`; patch: E9 <rel32 to sound_bank_select_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xFF27A0 (prologue pushes ecx, ebx, ebp, esi, edi; plain ret, void).
- **What it must preserve:** null path pops edi, esi, ebp, ebx, ecx and returns, matching the prologue; return value unused by 0xFF2A00: yes
- **Callers and reach:** 1 per DC0: 0xFF2A00
- **Why it exists:** root cause **data**: SND-NULL-1 family: null wave entry.
- **The fix that would retire it:** as SOUND_BANK_ITEM_GUARD
- **Evidence:** spec rules SND-NULL-1 (`<suite>/spec/engine/audio.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 9 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Skips the selection bookkeeping ([esi+0x30] counter, entry +0xC) - benign.
- **How it is verified:** as SOUND_BANK_ITEM_GUARD; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4551`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sound_bank_select_guard`.

<a id="lf-vo-audio_mix_item_guard"></a>

### `lf.vo.audio_mix_item_guard`: 0x01015450 (guard)

**What it is.** Skips a weather item that is null or whose +0x60 data is null.

- **Site:** in DC0's function 0x01015310, 4164 bytes, +0x140; original `8B 44 24 1C DD 05 40 96 4D 01`; patch: E9 <rel32 to audio_mix_item_guard_entry> + 5 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in WeatherSystem 0x1015310 loop (live: [esp+1C] = iterator; FPU empty at the patch).
- **What it must preserve:** re-does `mov eax,[esp+1C]; fld qword` on the continue path; skip 0x10155D2 is the iterator advance with no FPU push: yes
- **Callers and reach:** 0 per DC0 (virtual method of WeatherSystem)
- **Why it exists:** root cause **data**: A BFBC1 weather / sky item with no +0x60 data object.
- **The fix that would retire it:** BFBC1 level converter: weather / sky data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 10 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Misnamed: the function is WeatherSystem 0x1015310 (DC0), not an audio mixer.
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 load, hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4562`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.audio_mix_item_guard`.

<a id="lf-vo-sound_node_update"></a>

### `lf.vo.sound_node_update`: 0x00FD9E70 (detour)

**What it is.** Answers 1 when the sound entity's +0xA0 data is null.

- **Site:** in DC0's function 0x00FD9E70, 343 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to detour_sound_node_update> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, data) -> u8, ret 4.
- **What it must preserve:** fastcall 1 stack arg; trampoline (`push ebp; mov ebp,esp; and esp,-16`) no relative: yes
- **Callers and reach:** 1 per DC0: SoundEntity 0xFD9FD0 (arg = [[this+0x60]+0xA0]; al != 0 takes its done path)
- **Why it exists:** root cause **data**: A BFBC1 sound entity whose data +0xA0 (sound asset) is null.
- **The fix that would retire it:** BFBC1 sound conversion
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4573`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sound_node_update`.

<a id="lf-vo-comp_attach_null_guard"></a>

### `lf.vo.comp_attach_null_guard`: 0x007991C0 (guard)

**What it is.** Skips the rotor component attach when its data argument is null.

- **Site:** in DC0's function 0x007991C0, 277 bytes, at its start; original `53 56 8B F1 8B 4C 24 0C`; patch: E9 <rel32 to comp_attach_null_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, data, a1, a2, a3), ret 0x10; entry-point naked guard.
- **What it must preserve:** non-null path re-does push ebx; push esi; mov esi,ecx; mov ecx,[esp+0xC] exactly; null path ret 0x10 pops the 4 args: yes
- **Callers and reach:** 2 per DC0: ServerRotorComponent 0x69D570, ClientRotorComponent 0x7D4540 (return value unused)
- **Why it exists:** root cause **data**: A BFBC1 helicopter rotor component with null data.
- **The fix that would retire it:** BFBC1 vehicle converter: rotor component data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 8 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Null path leaves [this+4] and [this+8] unset (the normal path sets them), so later users of the rotor component see uninitialised fields.
- **How it is verified:** live BFBC1 SP run with a helicopter, hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4584`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.comp_attach_null_guard`.

<a id="lf-vo-dbx_null_attr_guard"></a>

### `lf.vo.dbx_null_attr_guard`: 0x004EB52A (guard)

**What it is.** Reads a reference with no `ref` value as null instead of crashing in the "null" string compare (0x4EB538).

- **Site:** in DC0's function 0x004EB4B0 (Loader_reference_reader), 381 bytes, +0x7A; original `8B FB BE 5C B9 40 01`; patch: E9 <rel32 to dbx_null_attr_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in Loader_reference_reader 0x4EB4B0 (live: ebx = the `ref` attribute value or 0).
- **What it must preserve:** null path sets eax 0 and jumps to the engine's null-reference return 0x4EB53C: yes
- **Callers and reach:** 1 per DC0: ClassInfo 0x4EB7E0
- **Why it exists:** root cause **data**: crashes.md 0x004EB538 / LOAD-PART-2: a reference element without its ref value (console input data).
- **The fix that would retire it:** console DBX converters: write the ref value (LOAD-PART-2)
- **A better hook:** already superseded: levelfix/diag.rs hooks 0x4EB4B0 itself in every era, answers exactly this case (flags & 8 with no ref value) as null and logs it, so this mid-function guard is never reached for it
- **Evidence:** spec rules LOAD-PART-2 (`<suite>/spec/engine/loading.md`); crashes.md row 0x004EB538; diag.rs:195 detour_ref_read, rules::reference_without_ref; sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Redundant with diag.rs REF_READ (0x4EB4B0, same condition, logged); two hooks in one function.
- **How it is verified:** static: diag hook installs first and returns before 0x4EB52A for a missing ref; confirm no hit with a counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4595`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.dbx_null_attr_guard`.

<a id="lf-vo-sp_bp_entry_guard"></a>

### `lf.vo.sp_bp_entry_guard`: 0x005AC6D6 (guard)

**What it is.** Skips a null array item before reading its +0x50.

- **Site:** in DC0's function 0x005AC4C0, 1179 bytes, +0x216; original `8B 0B 8B 71 50`; patch: E9 <rel32 to sp_bp_entry_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x5AC4C0 loop (live: ebx = item pointer, ebp = count).
- **What it must preserve:** skip 0x5AC759 is the loop increment: yes
- **Callers and reach:** 2 per DC0: itself (recursive), 0x5AD7D0
- **Why it exists:** root cause **data**: Null item in a BFBC1 object array.
- **The fix that would retire it:** BFBC1 converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4606`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_bp_entry_guard`.

<a id="lf-vo-sp_bp_esi_guard"></a>

### `lf.vo.sp_bp_esi_guard`: 0x005AC704 (guard)

**What it is.** Skips when esi is null - the engine itself sets esi = 0 at 0x5AC6F8 for an item of the wrong type and then dereferences it at 0x5AC704.

- **Site:** in DC0's function 0x005AC4C0, 1179 bytes, +0x244; original `83 BE F0 00 00 00 00`; patch: E9 <rel32 to sp_bp_esi_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x5AC4C0 (target is also the jump target of 0x5AC6FA).
- **What it must preserve:** re-does the cmp, flags reach the je at CONT unchanged (push/ret keep flags); skip = SP_BP_ENTRY skip: yes
- **Callers and reach:** as SP_BP_ENTRY_GUARD
- **Why it exists:** root cause **engine**: Engine fragility: 0x5AC6F8 clears esi for a non-matching / null +0x50 then 0x5AC704 dereferences it; only reachable when an item's +0x50 is null or not of type 0x1BFCA60 - which the BFBC1 data triggers.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** static: done; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4617`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_bp_esi_guard`.

<a id="lf-vo-sp_ai_mgr_guard"></a>

### `lf.vo.sp_ai_mgr_guard`: 0x00E9BA00 (guard)

**What it is.** Stores 0 instead of [[0x018903E8]+0x6C]+0x9C when the settings holder or its +0x6C is null.

- **Site:** in DC0's function 0x00E9BA00, 21 bytes, at its start; original `A1 E8 03 89 01 8B 50 6C`; patch: E9 <rel32 to sp_ai_mgr_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** entry of 0xE9BA00 (thiscall, no args, plain ret).
- **What it must preserve:** null path writes [this+0x640] = 0 and returns, as the original would with a zero value: yes
- **Callers and reach:** 1 per DC0: AI_path_data_world 0x5AF5F0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 8 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4628`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr_guard`.

<a id="lf-vo-sp_ai_mgr2_guard"></a>

### `lf.vo.sp_ai_mgr2_guard`: 0x00F2F03B (guard)

**What it is.** Returns false when the settings holder, its +0x3C or +0x6C is null.

- **Site:** in DC0's function 0x00F2EFF0, 1304 bytes, +0x4B; original `8B 43 6C 8B 70 74`; patch: E9 <rel32 to sp_ai_mgr2_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xF2EFF0 (ebx = [0x018903E8]; a cdecl arg of 0xE95510 is still on the stack, popped at 0xF2F093).
- **What it must preserve:** null path drops that arg (add esp,4) and jumps to the function's false-return epilogue 0xF2F4F9 (ret 0x10): yes
- **Callers and reach:** 1 per DC0: 0x5A89F0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4639`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr2_guard`.

<a id="lf-vo-sp_ai_mgr3_guard"></a>

### `lf.vo.sp_ai_mgr3_guard`: 0x00EB6800 (guard)

**What it is.** Skips the update when the settings holder or its +0x80 is null.

- **Site:** in DC0's function 0x00EB6800, 1177 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to sp_ai_mgr3_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** entry of 0xEB6800 (thiscall, plain ret).
- **What it must preserve:** re-does push ebp; mov ebp,esp; and esp,-16; null path plain ret: yes
- **Callers and reach:** 2 per DC0: 0xEB9CB0, 0xEBC4F0 (tail jump)
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4650`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr3_guard`.

<a id="lf-vo-sp_ai_mgr4_guard"></a>

### `lf.vo.sp_ai_mgr4_guard`: 0x00EBC3E7 (guard)

**What it is.** Loads 0.0 instead of [[0x018903E8]+0x80]+0x18.

- **Site:** in DC0's function 0x00EBC320, 270 bytes, +0xC7; original `8B 15 E8 03 89 01`; patch: E9 <rel32 to sp_ai_mgr4_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xEBC320 (CONT 0xEBC3F6 is past the 6 replaced bytes: the entry also re-does `mov eax,[edx+80h]; fld [eax+18h]`).
- **What it must preserve:** both paths push exactly one FPU value (fld or fldz) before CONT: yes
- **Callers and reach:** 1 per DC0: 0xEBD680
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4661`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr4_guard`.

<a id="lf-vo-sp_ai_mgr5_guard"></a>

### `lf.vo.sp_ai_mgr5_guard`: 0x00F27F1E (guard)

**What it is.** Skips the tail call when the path-data world's +0x3E4 is null.

- **Site:** in DC0's function 0x00F27E10, 290 bytes, +0x10E; original `8B 8B E4 03 00 00`; patch: E9 <rel32 to sp_ai_mgr5_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xF27E10 (thiscall(this, a0), tail-jumps a vtable+0x10 with the same arg).
- **What it must preserve:** null path runs the epilogue pops and `ret 4` (callers 0x5A8DA0 / 0x5AF6BE push one arg; eax unused): yes
- **Callers and reach:** 2 per DC0: 0x5A8AC0, AI_path_data_world 0x5AF5F0
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **A better hook:** remove the cause (SP_AI_PATHDATA_GUARD) or gate the Kynapse world update once instead of per member
- **Evidence:** spec rules BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4672`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr5_guard`.

<a id="lf-vo-sp_list2_null_guard"></a>

### `lf.vo.sp_list2_null_guard`: 0x005A8B3C (guard)

**What it is.** Skips a null object in the AI path-data world's object list.

- **Site:** in DC0's function 0x005A8AC0, 825 bytes, +0x7C; original `8B 54 24 1C 8B 32`; patch: E9 <rel32 to sp_list2_null_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x5A8AC0 loop ([esp+1C] = iterator).
- **What it must preserve:** skip 0x5A8D6E is the loop increment: yes
- **Callers and reach:** 1 per DC0: AI_path_data_world 0x5AF5F0
- **Why it exists:** root cause **data**: Null item in a BFBC1 level object list read by the AI path-data set-up.
- **The fix that would retire it:** BFBC1 level converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4683`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_list2_null_guard`.

<a id="lf-vo-sp_anim_res_guard"></a>

### `lf.vo.sp_anim_res_guard`: 0x00F6808C (guard)

**What it is.** Returns a blank object when the resource proxy is unresolved or its +0x10 is null.

- **Site:** in DC0's function 0x00F68050, 306 bytes, +0x3C; original `8B 0F E8 ED EA FC FF`; patch: E9 <rel32 to sp_anim_res_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xF68050 (edi = esi+4 resource proxy); replaced bytes contain `call 0xF36B80` (rel32).
- **What it must preserve:** the call is re-implemented inline as `mov eax,[ecx+10h]` (0xF36B80 is exactly that + ret) and the trampoline is never executed, so the copied rel32 is harmless; null path zeroes +0xC/+0x10/+0x14/+0x28 and jumps to the epilogue 0xF6817C (ret 4) at the same depth: yes
- **Callers and reach:** 1 per DC0: 0xF68190
- **Why it exists:** root cause **data**: An animation-related resource that does not resolve in the BFBC1 data.
- **The fix that would retire it:** BFBC1 animation / cutscene conversion
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: ['00F6808E call 0xf36b80']; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4694`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_anim_res_guard`.

<a id="lf-vo-sp_anim_ctor_guard"></a>

### `lf.vo.sp_anim_ctor_guard`: 0x00F36BC0 (guard)

**What it is.** Tolerates a null argument (stores 0) instead of reading [0+4].

- **Site:** in DC0's function 0x00F36BA0, 57 bytes, +0x20; original `89 50 18 8B 49 04`; patch: E9 <rel32 to sp_anim_ctor_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in constructor 0xF36BA0 (ecx = argument).
- **What it must preserve:** null path stores 0 into +0x1C exactly as a null [arg+4] would: yes
- **Callers and reach:** 1 per DC0: 0xF6BF70
- **Why it exists:** root cause **data**: Anim set-up passes a null object (0xF6BF70 chain from 0x82DD10 <- cutscene vehicle 0x62A770).
- **The fix that would retire it:** BFBC1 animation / cutscene conversion
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4705`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_anim_ctor_guard`.

<a id="lf-vo-sp_list3_null_guard"></a>

### `lf.vo.sp_list3_null_guard`: 0x00571DD0 (guard)

**What it is.** Skips a null object in the AI level-load object list.

- **Site:** in DC0's function 0x00571CF0, 533 bytes, +0xE0; original `8B 44 24 18 8B 34 B8`; patch: E9 <rel32 to sp_list3_null_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x571CF0 loop (edi = index).
- **What it must preserve:** skip 0x571E30 is the loop increment: yes
- **Callers and reach:** 1 per DC0: AI_server_level_load 0x574FB0
- **Why it exists:** root cause **data**: Null item in the BFBC1 level object list.
- **The fix that would retire it:** BFBC1 level converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4716`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_list3_null_guard`.

<a id="lf-vo-sp_anim_data_guard"></a>

### `lf.vo.sp_anim_data_guard`: 0x0062A7BE (guard)

**What it is.** Abandons the cutscene-vehicle anim set-up when [data+0xC8] or its +0x3C is null.

- **Site:** in DC0's function 0x0062A770, 275 bytes, +0x4E; original `8B 8F C8 00 00 00`; patch: E9 <rel32 to sp_anim_data_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x62A770 (CONT 0x62A7C7 is past the replaced bytes; the entry also re-does `mov ecx,[ecx+3Ch]`).
- **What it must preserve:** exit 0x62A878 is the engine's own epilogue (ret 8) at the same depth: yes
- **Callers and reach:** 2 per DC0: CutsceneVehicleEntityData 0x6FD410, ClientCutsceneVehicleEntity 0x8B02C0
- **Why it exists:** root cause **data**: A BFBC1 cutscene vehicle whose data +0xC8 (animation asset) is null.
- **The fix that would retire it:** BFBC1 cutscene / animation conversion
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - The exit leaks the 0xC0-byte object just allocated at 0x62A7B2 and returns with the rest of the constructor (0x62A7D5 on) not run.
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4727`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_anim_data_guard`.

<a id="lf-vo-sp_anim_init1_guard"></a>

### `lf.vo.sp_anim_init1_guard`: 0x00F6C112 (guard)

**What it is.** Skips the +0xE4 part when [ebx] is null.

- **Site:** in DC0's function 0x00F6BF70, 1443 bytes, +0x1A2; original `8B 13 39 7A 5C`; patch: E9 <rel32 to sp_anim_init1_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xF6BF70.
- **What it must preserve:** re-does the cmp; flags reach the je at CONT unchanged; null path stores 0 in +0xE4 and joins the engine's skip 0xF6C146: yes
- **Callers and reach:** 1 per DC0: 0x82DD10
- **Why it exists:** root cause **data**: Same cutscene / animation chain.
- **The fix that would retire it:** BFBC1 animation conversion
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4738`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_anim_init1_guard`.

<a id="lf-vo-sp_anim_init2_guard"></a>

### `lf.vo.sp_anim_init2_guard`: 0x00F6C17A (guard)

**What it is.** Uses 0 when [ebx+4] is null.

- **Site:** in DC0's function 0x00F6BF70, 1443 bytes, +0x20A; original `8B 4B 04 E8 FE A9 FC FF`; patch: E9 <rel32 to sp_anim_init2_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xF6BF70; replaced bytes contain `call 0xF36B80` (rel32).
- **What it must preserve:** call re-implemented inline as `mov eax,[ecx+10h]`, trampoline never executed: yes; null path passes eax = 0 on to 0xF57E60 (assumed to tolerate null; not checked)
- **Callers and reach:** 1 per DC0: 0x82DD10
- **Why it exists:** root cause **data**: Same cutscene / animation chain.
- **The fix that would retire it:** BFBC1 animation conversion
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: ['00F6C17D call 0xf36b80']; CONT/SKIP constants checked against the exe: CONT = target + 8 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Whether 0xF57E60 accepts a null argument was not checked.
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4749`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_anim_init2_guard`.

<a id="lf-vo-sp_ai_mgr6_guard"></a>

### `lf.vo.sp_ai_mgr6_guard`: 0x00EFD2F2 (guard)

**What it is.** Uses a 0.0 budget when the timing constants (+0x18) are missing.

- **Site:** in DC0's function 0x00EFD2E0, 118 bytes, +0x12; original `8B 48 18 D9 41 2C`; patch: E9 <rel32 to sp_ai_mgr6_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xEFD2E0 (AI step's time-sliced list, BOT-RT-3).
- **What it must preserve:** one FPU push on both paths; ecx is overwritten after CONT: yes
- **Callers and reach:** 1 per DC0: AI step 0xEBF3B0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - A 0.0 budget means the pass does no work: the guard silently disables that AI stage.
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4760`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr6_guard`.

<a id="lf-vo-sp_terr_b14_guard"></a>

### `lf.vo.sp_terr_b14_guard`: 0x006EC021 (guard)

**What it is.** Returns early when [this+0x14] is null.

- **Site:** in DC0's function 0x006EBFF0, 259 bytes, +0x31; original `8B 4B 14 8B 11`; patch: E9 <rel32 to sp_terr_b14_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x6EBFF0 (same function as LEVEL_LIST_WALK; ebx = this).
- **What it must preserve:** skip 0x6EC0E9 is the epilogue (ret 0xC) at the same depth as the engine's own jae there: yes
- **Callers and reach:** 1 per DC0: 0x6F38B0 (forest / model-group construction)
- **Why it exists:** root cause **data**: Forest / model-group object with a null +0x14 member (BFBC1 vegetation).
- **The fix that would retire it:** BFBC1 level converter: forest / middlegrowth data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Misnamed: not terrain; forest / model-group construction.
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4771`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_terr_b14_guard`.

<a id="lf-vo-sp_ent44_flag_guard"></a>

### `lf.vo.sp_ent44_flag_guard`: 0x00554A85 (guard)

**What it is.** Skips setting a flag on [this+0x44] (the forest data object) when it is null.

- **Site:** in DC0's function 0x005549C0, 219 bytes, +0xC5; original `8B 46 44 81 48 10 00 00 00 02`; patch: E9 <rel32 to sp_ent44_flag_guard_entry> + 5 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** end of ServerForestEntity constructor 0x5549C0.
- **What it must preserve:** skip 0x554A92 drops only a dead `add eax,10h`; epilogue ret 8: yes
- **Callers and reach:** 1 per DC0: ForestEntityData 0x70B980
- **Why it exists:** root cause **data**: ServerForestEntity created with null data at +0x44 (BFBC1 forest data).
- **The fix that would retire it:** BFBC1 level converter: forest entity data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 10 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4782`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ent44_flag_guard`.

<a id="lf-vo-sp_ai_mgr7_guard"></a>

### `lf.vo.sp_ai_mgr7_guard`: 0x00E94AAD (guard)

**What it is.** Returns 0.0 when the settings object's +0x18 is null.

- **Site:** in DC0's function 0x00E94AA0, 215 bytes, +0xD; original `8B 40 18 F3 0F 10 40 38`; patch: E9 <rel32 to sp_ai_mgr7_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xE94AA0 (thiscall(this, float), ret 4, returns st0).
- **What it must preserve:** null path pushes fldz and runs the epilogue (pop esi; add esp,28h; ret 4) matching the prologue: yes
- **Callers and reach:** 6 per DC0: the three bot passes, 0xE52CF0, 0xEFD2E0, AI_Kynapse_world 0xF1B980
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 8 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4793`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr7_guard`.

<a id="lf-vo-sp_ent44_c0_guard"></a>

### `lf.vo.sp_ent44_c0_guard`: 0x0053E37C (guard)

**What it is.** Returns 1 when [this+0x44] is null.

- **Site:** in DC0's function 0x0053E370, 93 bytes, +0xC; original `8B 4E 44 8B 01`; patch: E9 <rel32 to sp_ent44_c0_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in ServerForestEntity method 0x53E370.
- **What it must preserve:** skip 0x53E3C6 is the engine's own return-1 path: yes
- **Callers and reach:** 0 per DC0 (virtual)
- **Why it exists:** root cause **data**: As SP_ENT44_FLAG_GUARD.
- **The fix that would retire it:** BFBC1 forest data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4804`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ent44_c0_guard`.

<a id="lf-vo-sp_ai_mgr8_guard"></a>

### `lf.vo.sp_ai_mgr8_guard`: 0x00E52D05 (guard)

**What it is.** Skips the pass when the settings object's +0x18 is null.

- **Site:** in DC0's function 0x00E52CF0, 438 bytes, +0x15; original `8B 78 18 8B 83 00 0B 00 00`; patch: E9 <rel32 to sp_ai_mgr8_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xE52CF0 (pushes ebx, esi, edi after sub esp,10h; plain ret).
- **What it must preserve:** null path pops edi, esi, ebx, add esp,10h, ret - same as the epilogue 0xE52E9F: yes
- **Callers and reach:** 1 per DC0: bot scheduler 0xE6DCE0 (BOT-RT-4)
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 9 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4815`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr8_guard`.

<a id="lf-vo-sp_ent44_flag2_guard"></a>

### `lf.vo.sp_ent44_flag2_guard`: 0x0053E5F7 (guard)

**What it is.** Skips the +0x44 flag write when [this+0x44] is null (second constructor, likely the middlegrowth model group).

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `8B 46 44 81 48 10 00 00 00 02`; patch: E9 <rel32 to sp_ent44_flag2_guard_entry> + 5 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** end of a constructor at about 0x53E5xx (sets vtables 0x14167F8 ...; ret 8).
- **What it must preserve:** skip 0x53E604 drops only a dead `add eax,10h`: yes
- **Callers and reach:** unknown: DC0 has no function at 0x53E5F7
- **Why it exists:** root cause **data**: As SP_ENT44_FLAG_GUARD (likely ServerMiddlegrowthModelGroupEntity, whose method SP_ENT44_C0_B guards the same field).
- **The fix that would retire it:** BFBC1 forest / middlegrowth data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 10 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - DC0 has no containing function for 0x53E5F7 (not defined region): flagged.
- **How it is verified:** live hit counter; define the function in DC0; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4826`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ent44_flag2_guard`.

<a id="lf-vo-sp_ai_mgr9_guard"></a>

### `lf.vo.sp_ai_mgr9_guard`: 0x00E6D673 (guard)

**What it is.** 0.0 sensing budget when the timing constants (+0x18) are missing.

- **Site:** in DC0's function 0x00E6D660, 579 bytes, +0x13; original `8B 48 18 D9 41 40`; patch: E9 <rel32 to sp_ai_mgr9_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in sensing pass 0xE6D660.
- **What it must preserve:** one FPU push on both paths: yes
- **Callers and reach:** 1 per DC0: bot scheduler 0xE6DCE0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - A 0.0 budget means the pass does no work: the guard silently disables that AI stage.
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4837`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr9_guard`.

<a id="lf-vo-sp_ai_mgr10_guard"></a>

### `lf.vo.sp_ai_mgr10_guard`: 0x00E6D8D0 (guard)

**What it is.** 0.0 decision budget when the timing constants are missing.

- **Site:** in DC0's function 0x00E6D8B0 (spec_decision_pass), 448 bytes, +0x20; original `8B 48 18 D9 41 28`; patch: E9 <rel32 to sp_ai_mgr10_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in decision pass 0xE6D8B0.
- **What it must preserve:** one FPU push on both paths: yes
- **Callers and reach:** 1 per DC0: bot scheduler 0xE6DCE0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - A 0.0 budget means the pass does no work: the guard silently disables that AI stage.
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4848`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr10_guard`.

<a id="lf-vo-sp_ai_mgr11_guard"></a>

### `lf.vo.sp_ai_mgr11_guard`: 0x00E6DA89 (guard)

**What it is.** 0.0 behaviour budget when the timing constants are missing.

- **Site:** in DC0's function 0x00E6DA70 (spec_behaviour_pass), 570 bytes, +0x19; original `8B 48 18 D9 41 30`; patch: E9 <rel32 to sp_ai_mgr11_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in behaviour pass 0xE6DA70.
- **What it must preserve:** one FPU push on both paths: yes
- **Callers and reach:** 1 per DC0: bot scheduler 0xE6DCE0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - A 0.0 budget means the pass does no work: the guard silently disables that AI stage.
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4859`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr11_guard`.

<a id="lf-vo-sp_ent44_c0_b_guard"></a>

### `lf.vo.sp_ent44_c0_b_guard`: 0x0053E66C (guard)

**What it is.** Returns 1 when [this+0x44] is null.

- **Site:** in DC0's function 0x0053E660, 93 bytes, +0xC; original `8B 4E 44 8B 01`; patch: E9 <rel32 to sp_ent44_c0_b_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in ServerMiddlegrowthModelGroupEntity method 0x53E660.
- **What it must preserve:** skip 0x53E6B6 is the engine's own return-1 path: yes
- **Callers and reach:** 0 per DC0 (virtual)
- **Why it exists:** root cause **data**: Middlegrowth entity with null +0x44 data.
- **The fix that would retire it:** BFBC1 forest / middlegrowth data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4870`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ent44_c0_b_guard`.

<a id="lf-vo-sp_ai_mgr12_guard"></a>

### `lf.vo.sp_ai_mgr12_guard`: 0x00EBC4F0 (guard)

**What it is.** Skips the step part when the settings holder or its +0x80 is null.

- **Site:** in DC0's function 0x00EBC4F0, 43 bytes, at its start; original `A1 E8 03 89 01`; patch: E9 <rel32 to sp_ai_mgr12_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** entry of 0xEBC4F0 (thiscall, no stack args; tail-jumps 0xEB6800).
- **What it must preserve:** null path plain ret; the tail target also takes no stack args: yes
- **Callers and reach:** 1 per DC0: AI step 0xEBF3B0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4881`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr12_guard`.

<a id="lf-vo-sp_vec_last_guard"></a>

### `lf.vo.sp_vec_last_guard`: 0x0062805C (guard)

**What it is.** Returns 0 when the array is empty or its last item is null (the engine reads item[count-1] unchecked).

- **Site:** in DC0's function 0x00628030, 65 bytes, +0x2C; original `8B 4C 87 FC 8B 51 68`; patch: E9 <rel32 to sp_vec_last_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x628030 (eax = count, edi = data; ret 4).
- **What it must preserve:** null path edx = 0 and joins at 0x628067 (skipping a dead lea): yes
- **Callers and reach:** 2 per DC0: ServerStaticModelGroupEntity 0x722460, ClientStaticModelGroupEntity 0x8F9590
- **Why it exists:** root cause **data**: Empty array / null last item in BFBC1 static model group data; the engine assumes non-empty.
- **The fix that would retire it:** BFBC1 level converter: static model group data
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4892`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_vec_last_guard`.

<a id="lf-vo-sp_ent08_e0_guard"></a>

### `lf.vo.sp_ent08_e0_guard`: 0x0071C3DB (guard)

**What it is.** Uses the default constant when [this+8] is null.

- **Site:** in DC0's function 0x0071C340, 321 bytes, +0x9B; original `8B 4E 08 8B 11`; patch: E9 <rel32 to sp_ent08_e0_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x71C340 loop.
- **What it must preserve:** skip 0x71C40A is the engine's default-value path (the bypassed push belonged to the skipped callee-clean call): yes
- **Callers and reach:** 1 per DC0: ServerStaticModelGroupEntity 0x722460
- **Why it exists:** root cause **data**: Static model group member +8 null (BFBC1).
- **The fix that would retire it:** BFBC1 level converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4903`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ent08_e0_guard`.

<a id="lf-vo-sp_ai_mgr13_guard"></a>

### `lf.vo.sp_ai_mgr13_guard`: 0x00F2CDA5 (guard)

**What it is.** Treats a null [world+0x38] as an empty list.

- **Site:** in DC0's function 0x00F2CDA0 (spec_Kynapse_update), 213 bytes, +0x5; original `8B 75 38 57 8B 7E 08`; patch: E9 <rel32 to sp_ai_mgr13_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in Kynapse update 0xF2CDA0 (BOT-RT-3).
- **What it must preserve:** re-does mov esi; push edi; null path sets edi 0 and joins the engine's own zero-count path 0xF2CDE4: yes
- **Callers and reach:** 1 per DC0: AI step 0xEBF3B0
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **A better hook:** remove the cause (SP_AI_PATHDATA_GUARD) or gate the Kynapse world update once instead of per member
- **Evidence:** spec rules BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4914`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr13_guard`.

<a id="lf-vo-sp_ent08_c4_guard"></a>

### `lf.vo.sp_ent08_c4_guard`: 0x00611E2F (guard)

**What it is.** Returns when [this+8] is null.

- **Site:** in DC0's function 0x00611E20, 45 bytes, +0xF; original `8B 49 08 8B 11`; patch: E9 <rel32 to sp_ent08_c4_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x611E20 (thiscall, 2 stack args, ret 8; flags from `cmp byte [esp+8],0` feed the je after CONT).
- **What it must preserve:** entry re-does the cmp after its own test so the je sees the right flags: yes; null path `ret 8` but eax = the computed offset, not 0: partly
- **Callers and reach:** 1 per DC0: 0x8DD8C0
- **Why it exists:** root cause **data**: Member +8 null in a BFBC1 model group object.
- **The fix that would retire it:** BFBC1 level converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Null path returns eax = [this+4]+0x18 + arg instead of a defined value; the vcall result the caller expects is missing.
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4925`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ent08_c4_guard`.

<a id="lf-vo-sp_ent80_68_guard"></a>

### `lf.vo.sp_ent80_68_guard`: 0x006DC736 (guard)

**What it is.** Returns false when [ebp+0x80] is null.

- **Site:** in DC0's function 0x006DC670, 477 bytes, +0xC6; original `8B 85 80 00 00 00`; patch: E9 <rel32 to sp_ent80_68_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x6DC670 (returns al).
- **What it must preserve:** exit 0x6DC72F is the engine's own false return at the same depth: yes
- **Callers and reach:** 4 per DC0: 0x6E0F50, 0x6E54C0, 0x6EED90, 0x6F13B0
- **Why it exists:** root cause **data**: Object with a null +0x80 data reference (BFBC1).
- **The fix that would retire it:** BFBC1 level converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4936`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ent80_68_guard`.

<a id="lf-vo-sp_ai_mgr14_guard"></a>

### `lf.vo.sp_ai_mgr14_guard`: 0x00F2CE18 (guard)

**What it is.** Skips a vcall on a null [world+0x3E4].

- **Site:** in DC0's function 0x00F2CDA0 (spec_Kynapse_update), 213 bytes, +0x78; original `8B 8D E4 03 00 00`; patch: E9 <rel32 to sp_ai_mgr14_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in Kynapse update 0xF2CDA0.
- **What it must preserve:** skip 0xF2CE25 is right after the vcall: yes
- **Callers and reach:** 1 per DC0: AI step 0xEBF3B0
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **A better hook:** remove the cause (SP_AI_PATHDATA_GUARD) or gate the Kynapse world update once instead of per member
- **Evidence:** spec rules BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4947`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr14_guard`.

<a id="lf-vo-sp_ai_mgr15_guard"></a>

### `lf.vo.sp_ai_mgr15_guard`: 0x00F2CE25 (guard)

**What it is.** Skips a vcall on a null [world+0x3DC].

- **Site:** in DC0's function 0x00F2CDA0 (spec_Kynapse_update), 213 bytes, +0x85; original `8B 8D DC 03 00 00`; patch: E9 <rel32 to sp_ai_mgr15_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in Kynapse update 0xF2CDA0.
- **What it must preserve:** skip 0xF2CE31 is right after the vcall: yes
- **Callers and reach:** 1 per DC0: AI step 0xEBF3B0
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **A better hook:** remove the cause (SP_AI_PATHDATA_GUARD) or gate the Kynapse world update once instead of per member
- **Evidence:** spec rules BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4958`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr15_guard`.

<a id="lf-vo-sp_ai_mgr16_guard"></a>

### `lf.vo.sp_ai_mgr16_guard`: 0x00F2A320 (guard)

**What it is.** Returns early when this ([world+0x3DC]) is null.

- **Site:** in DC0's function 0x00F2A320, 112 bytes, at its start; original `0F B6 81 6C 06 00 00`; patch: E9 <rel32 to sp_ai_mgr16_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, a0), ret 4; reached by a tail jump from 0xF2B320 with this = [world+0x3DC].
- **What it must preserve:** null path `ret 4` pops the arg but eax is left not defined: no
- **Callers and reach:** 1 per DC0: 0xF2B320 (tail jump, so the value reaches 0xF2B320's callers)
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **A better hook:** remove the cause (SP_AI_PATHDATA_GUARD) or gate the Kynapse world update once instead of per member
- **Evidence:** spec rules BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Null path returns with eax holding whatever the caller left (the original returns a vcall result); it should zero eax (xor eax,eax before ret 4).
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence medium.
- **Status (HK1b):** fixed (HK1b).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the null path returns eax = 0 (xor eax, eax before ret 4) and is counted.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4969`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr16_guard`.

<a id="lf-vo-sp_ai_mgr17_guard"></a>

### `lf.vo.sp_ai_mgr17_guard`: 0x00EB7290 (guard)

**What it is.** Skips subtracting the memory time ([+0x7C]+0x10) when it is missing.

- **Site:** in DC0's function 0x00EB7270, 146 bytes, +0x20; original `8B 48 7C D8 61 10`; patch: E9 <rel32 to sp_ai_mgr17_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xEB7270 (st0 = AI time).
- **What it must preserve:** FPU depth unchanged on both paths: yes
- **Callers and reach:** 1 per DC0: AI step 0xEBF3B0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - With no subtraction the cutoff becomes "now", so every remembered event expires each step (a behaviour change, not a crash).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4980`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr17_guard`.

<a id="lf-vo-sp_type_idx_guard"></a>

### `lf.vo.sp_type_idx_guard`: 0x00FE2A20 (guard)

**What it is.** Answers false for a null argument.

- **Site:** in DC0's function 0x00FE2A20, 99 bytes, at its start; original `53 8B 5C 24 08`; patch: E9 <rel32 to sp_type_idx_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, obj) -> al, ret 4; entry-point naked guard.
- **What it must preserve:** re-does push ebx; mov ebx,[esp+8]; null path xor al, pop ebx, ret 4: yes
- **Callers and reach:** 2 per DC0: 0xFDBF50, 0xFDCB10 (sound code region)
- **Why it exists:** root cause **unknown**: Which caller passes null, and why, is not established; decide with a live run logging the return address.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run logging the return address; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence low.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:4991`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_type_idx_guard`.

<a id="lf-vo-sp_ai_mgr18_guard"></a>

### `lf.vo.sp_ai_mgr18_guard`: 0x00EB9EB5 (guard)

**What it is.** Loads 0.0 when [[0x018903E8]+0x80] is null.

- **Site:** in DC0's function 0x00EB9D20, 1518 bytes, +0x195; original `D9 81 C0 00 00 00`; patch: E9 <rel32 to sp_ai_mgr18_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xEB9D20 (ecx = [[0x018903E8]+0x80]).
- **What it must preserve:** one FPU push on both paths: yes
- **Callers and reach:** 1 per DC0: 0xEBC5D0
- **Why it exists:** root cause **data**: [0x018903E8] is the AI settings holder set by the AI init 0x5B33C0 (AI_server_level_load 0x574FB0) from the `AI/Settings` asset (writes at 0x5B343F / 0x587E69); its sub-objects (+0x18 timing constants per BOT-RT-4, +0x6C, +0x7C, +0x80, +0x94 helicopter constants) are null or the holder itself is null in the BFBC1 single-player port. 0xEB9E9C dereferences [0x018903E8]+0x80 unguarded before SP_AI_MGR18, so at least on that path the holder exists and only its sub-references are null.
- **The fix that would retire it:** BFBC1 install pipeline: ship a complete PC `AI/Settings` (and `AI/Difficulty`, `AI/Behaviours` ...) whose references resolve, e.g. reuse BFBC2 PC sp_common AI partitions; then retire every SP_AI_MGR guard
- **A better hook:** one load-time check after AI_init_difficulty 0x5B33C0 (log and either supply defaults or keep AI off for the level) instead of 13 scattered guards
- **Evidence:** spec rules AI-START-2 (`<suite>/spec/engine/ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-4 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live BFBC1 SP run with a one-shot log of [0x018903E8] and its +0x18/+0x6C/+0x7C/+0x80 after 0x5B33C0; static read of the BFBC1 install's AI/Settings partition; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5002`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_mgr18_guard`.

<a id="lf-vo-sp_arr10_guard"></a>

### `lf.vo.sp_arr10_guard`: 0x006EC8B1 (guard)

**What it is.** Abandons the set-up when the array pointer is <= 0x1000 (getArray_0x10 called on a null owner gives 0x10).

- **Site:** in DC0's function 0x006EC700, 680 bytes, +0x1B1; original `8B 4C 24 18 8B 11`; patch: E9 <rel32 to sp_arr10_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x6EC700 ([esp+18] = result of getArray_0x10 0x13B4FE0, i.e. owner+0x10).
- **What it must preserve:** exit 0x6EC987 is the epilogue (mov esp,ebp makes it depth-proof): yes
- **Callers and reach:** 2 per DC0: 0x6BD350 (ServerSoldierEntity path), 0x8BA910
- **Why it exists:** root cause **data**: Null owner object passed to getArray_0x10 (BFBC1 soldier / kit data).
- **The fix that would retire it:** BFBC1 converter for the owner (identify from 0x6BD350's caller ServerSoldierEntity 0x6C0EB0)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Uses a 0x1000 threshold where every other guard uses 0x10000.
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5013`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_arr10_guard`.

<a id="lf-vo-sp_veh_slot_guard"></a>

### `lf.vo.sp_veh_slot_guard`: 0x006BD434 (guard)

**What it is.** Returns early when the slot table [this+0x2B8] or the chosen and fallback slots are null.

- **Site:** in DC0's function 0x006BD350, 304 bytes, +0xE4; original `8B 8E B8 02 00 00`; patch: E9 <rel32 to sp_veh_slot_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x6BD350 (CONT 0x6BD443 is past the replaced bytes; entry re-does the slot lookup with its fallback to slot 0).
- **What it must preserve:** exit 0x6BD478 is the epilogue at the same depth: yes
- **Callers and reach:** 1 per DC0: ServerSoldierEntity 0x6C0EB0
- **Why it exists:** root cause **data**: Soldier slot table with null entries (BFBC1 kit / weapon data).
- **The fix that would retire it:** BFBC1 kit converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Misnamed: the owner is the soldier (ServerSoldierEntity path), not a vehicle.
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5024`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_veh_slot_guard`.

<a id="lf-vo-sp_veh_slot2_guard"></a>

### `lf.vo.sp_veh_slot2_guard`: 0x0069F52E (guard)

**What it is.** Returns 0 when the slot table [this+0x1F8] or its slots are null.

- **Site:** in DC0's function 0x0069F520, 47 bytes, +0xE; original `8B B6 F8 01 00 00`; patch: E9 <rel32 to sp_veh_slot2_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0x69F520 (plain ret, eax result).
- **What it must preserve:** null path pop esi; xor eax,eax; ret = the engine's own null return 0x69F54C: yes
- **Callers and reach:** 0 per DC0 (virtual)
- **Why it exists:** root cause **data**: As SP_VEH_SLOT_GUARD.
- **The fix that would retire it:** BFBC1 kit / vehicle converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5035`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_veh_slot2_guard`.

<a id="lf-vo-sp_ai_obj20_guard"></a>

### `lf.vo.sp_ai_obj20_guard`: 0x00594EDA (guard)

**What it is.** Returns when the soldier's data object ([[soldier+0xC]+0xBC], getter 0x6DE2A0) is null.

- **Site:** in DC0's function 0x00594E50 (spec_refreshed_each_frame), 713 bytes, +0x8A; original `80 78 20 00 0F 85 6A 01 00 00`; patch: E9 <rel32 to sp_ai_obj20_guard_entry> + 5 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in the per-proxy update 0x594E50 (BOT-RT-2); replaced bytes contain `jne 0x59504E` (rel32).
- **What it must preserve:** jne re-implemented with an absolute push/ret, trampoline never executed: yes; null path jumps to the epilogue 0x594ECC (pops then mov esp,ebp) at the same depth: yes
- **Callers and reach:** 4 per DC0: 0x599CC0, proxy update 0x599E70, proxy constructor 0x5AB5A0, 0x5AB6C0
- **Why it exists:** root cause **data**: BFBC1 soldier data with a null +0xBC sub-object (same getter as SP_AI_SUB14).
- **The fix that would retire it:** BFBC1 soldier / kit converter
- **Evidence:** spec rules BOT-CTL-6 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-2 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: ['00594EDE jne 0x59504e']; CONT/SKIP constants checked against the exe: CONT = target + 10 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - The null path skips the transform reset the engine's own no-soldier path does (0x594E6C-0x594EC7).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5046`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_obj20_guard`.

<a id="lf-vo-sp_ai_esi14_guard"></a>

### `lf.vo.sp_ai_esi14_guard`: 0x005ACE57 (guard)

**What it is.** Skips when esi or [esi+0x14] is null.

- **Site:** in DC0's function 0x005ACCD8, 226 bytes, +0x17F; original `8B 4E 14 85 C9`; patch: E9 <rel32 to sp_ai_esi14_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function (DC0 function 0x5ACCD8 is an orphan start, 0 callers - boundary doubtful).
- **What it must preserve:** flags of `test ecx,ecx` reach the je at CONT; skip 0x5ACE9B = the engine's own null path: yes
- **Callers and reach:** 0 per DC0 (orphan; real containing function unknown)
- **Why it exists:** root cause **unknown**: The code comment calls it an engine bug, but esi is already used as `this` at 0x5ACE50 on the other path, so a null esi means a null AI object (data) rather than a branch bug; decide by a live run logging esi's origin.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - DC0 containing function is an orphan (prologue scan, no references): flagged.
- **How it is verified:** live hit counter; fix the DC0 function boundary; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5057`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_esi14_guard`.

<a id="lf-vo-sp_ai_matcpy_guard"></a>

### `lf.vo.sp_ai_matcpy_guard`: 0x00E93ED2 (guard)

**What it is.** Tolerates a null source transform and a null object in an AI record constructor.

- **Site:** in DC0's function 0x00E93EC0, 55 bytes, +0x12; original `B9 10 00 00 00 F3 A5`; patch: E9 <rel32 to sp_ai_matcpy_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in constructor 0xE93EC0 (thiscall(this, obj, src*, a2), ret 0xC).
- **What it must preserve:** null src: zero-fills the 16 dwords (eax saved/restored around stosd); null obj: writes +0x44 / +0x48 like the original and skips the addref, exit 0xE93EEF is the epilogue: yes
- **Callers and reach:** 1 per DC0: 0x58F520
- **Why it exists:** root cause **data**: AI record built from a null object / transform (BFBC1 AI chain).
- **The fix that would retire it:** downstream of the AI / path-data gaps
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5068`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_matcpy_guard`.

<a id="lf-vo-sp_ai_getac_guard"></a>

### `lf.vo.sp_ai_getac_guard`: 0x00E93A10 (guard)

**What it is.** Null-this guard on an AI navigation getter (+0xAC).

- **Site:** in DC0's function 0x00E93A10, 7 bytes, at its start; original `8B 81 AC 00 00 00 C3`; patch: E9 <rel32 to sp_ai_getac_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** whole 7-byte getter 0xE93A10 (thiscall, plain ret).
- **What it must preserve:** replaced entirely; returns 0 for null this: yes
- **Callers and reach:** 5 per DC0: 0xE6B210, 0xF10310, NoNavigation 0xF10820, 0xF108E0, 0xF2C170 (navigation)
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **A better hook:** the callers 0xE6B210 / 0xF108E0 are already guarded (SP_AI_EBX24 / SP_AI_NAV); keep at most one point
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - Null-this guard on a 5-caller helper.
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5079`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_getac_guard`.

<a id="lf-vo-sp_ai_arr1c_guard"></a>

### `lf.vo.sp_ai_arr1c_guard`: 0x0058F830 (guard)

**What it is.** Returns 0 when this, [this+4] or its +0x1C array is null.

- **Site:** in DC0's function 0x0058F830, 16 bytes, at its start; original `8B 41 04 8B 48 1C`; patch: E9 <rel32 to sp_ai_arr1c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** whole 16-byte getter 0x58F830 (thiscall(this, index), ret 4).
- **What it must preserve:** re-implemented in full with null checks; ret 4: yes
- **Callers and reach:** 0 per DC0 (virtual)
- **Why it exists:** root cause **data**: AI proxy / record without its array (BFBC1 AI chain).
- **The fix that would retire it:** downstream of the AI / path-data gaps
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5090`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_arr1c_guard`.

<a id="lf-vo-sp_ai_nav_guard"></a>

### `lf.vo.sp_ai_nav_guard`: 0x00F10960 (guard)

**What it is.** Answers true when the navigation object is null.

- **Site:** in DC0's function 0x00F108E0, 173 bytes, +0x80; original `8B 16 84 C0 8B 42 18`; patch: E9 <rel32 to sp_ai_nav_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xF108E0 (thiscall, 2 args, ret 8; `test al,al` feeds the je after CONT).
- **What it must preserve:** entry re-does `test al,al` last so the flags are right; null path mov al,1; pop edi; pop esi; ret 8 = the epilogue: yes
- **Callers and reach:** 1 per DC0: 0xE6B210
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 7 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5101`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_nav_guard`.

<a id="lf-vo-sp_ai_sub14_guard"></a>

### `lf.vo.sp_ai_sub14_guard`: 0x005AF9F8 (guard)

**What it is.** Returns when the soldier data object (getter 0x6DE2A0) is null.

- **Site:** in DC0's function 0x005AF7CD, 295 bytes, +0x22B; original `83 78 14 00 56`; patch: E9 <rel32 to sp_ai_sub14_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function (DC0 function 0x5AF7CD is an orphan start inside AI_path_data_world's region); flags of the cmp feed the je after CONT.
- **What it must preserve:** non-null path re-does cmp then push (push keeps flags); null path skips the push and jumps to 0x5AFA04, the depth after the callee-clean call: yes
- **Callers and reach:** 0 per DC0 (orphan)
- **Why it exists:** root cause **data**: Same null soldier +0xBC sub-object as SP_AI_OBJ20.
- **The fix that would retire it:** BFBC1 soldier / kit converter
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
  - DC0 containing function is an orphan: flagged.
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5112`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_sub14_guard`.

<a id="lf-vo-sp_ai_ebx24_guard"></a>

### `lf.vo.sp_ai_ebx24_guard`: 0x00E6B2FB (guard)

**What it is.** Skips the navmesh query part when the argument object is null.

- **Site:** in DC0's function 0x00E6B210, 553 bytes, +0xEB; original `8B 5C 24 24 8B 13`; patch: E9 <rel32 to sp_ai_ebx24_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xE6B210 (ebp pushed at 0xE6B23D; ret 4).
- **What it must preserve:** null path pops the pushed ebp then joins the epilogue 0xE6B430: yes
- **Callers and reach:** 1 per DC0: 0xE6B440
- **Why it exists:** root cause **data**: Kynapse world members (+0x38, +0x3DC, +0x3E4 of the world / path-data world) are null because the BFBC1 .hpd path data is never registered: our own SP_AI_PATHDATA_GUARD (0xEFB240) returns before registration, so the downstream Kynapse objects are never built. This guard is a consequence of that skip.
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 6 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** after the path-data converter lands: live BFBC1 SP run with SP_AI_PATHDATA_GUARD removed and a hit counter on this guard (expect 0); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5123`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_ebx24_guard`.

<a id="lf-vo-sp_ai_pathdata_guard"></a>

### `lf.vo.sp_ai_pathdata_guard`: 0x00EFB240 (detour)

**What it is.** Unconditionally disables path-data (.hpd) registration with Kynapse for BFBC1 (its Frostbite 1.0 format is incompatible).

- **Site:** in DC0's function 0x00EFB240, 450 bytes, at its start; original `83 EC 14 56 8B F1`; patch: E9 <rel32 to sp_ai_pathdata_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** thiscall(this, a0, list*, a2, a3)... ret 0x10 (4 stack args; callers 0xE67BD1, 0xF2801F push 4).
- **What it must preserve:** entry is a bare `ret 0x10`, matching 0xEFB401: yes (no output is written; callers read only their own input list after it)
- **Callers and reach:** 3 per DC0: 0xE67AB0, 0xF27F40, 0xF28050
- **Why it exists:** root cause **data**: BFBC1 .hpd path data is in an older format the PC Kynapse cannot register; the skip leaves the Kynapse world without nav data, which is the cause of the Kynapse-member guards (MGR5, 13-16, GETAC, NAV, EBX24).
- **The fix that would retire it:** suite AI toolkit / NavKit: rebuild BFBC1 levels' path data in the BFBC2 PC .hpd format (HPD rules), drop SP_AI_PATHDATA_GUARD, then retire this guard
- **A better hook:** either the converter fix, or one explicit "no AI for this level" gate at AI_server_level_load (level +0x3AE / Server.IsAiEnabled, AI-START-1) instead of disabling registration and then guarding every consumer
- **Evidence:** spec rules AI-CRASH-4 (`<suite>/spec/engine/ai.md`), AI-START-1 (`<suite>/spec/engine/ai.md`), HPD-NODE-2 (`<suite>/spec/formats/hpd.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Not a guard but a feature kill-switch with no log; it creates the nulls a dozen downstream guards then hide.
- **How it is verified:** static: the BFBC1 .hpd header vs PC; live: BFBC1 SP run with converted path data and this patch off; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5134`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_pathdata_guard`.

<a id="lf-vo-sp_ai_eb86_guard"></a>

### `lf.vo.sp_ai_eb86_guard`: 0x00EB8660 (guard)

**What it is.** Skips the query when [ebx+4] is null.

- **Site:** in DC0's function 0x00EB8590, 584 bytes, +0xD0; original `8B 11 8B 42 04`; patch: E9 <rel32 to sp_ai_eb86_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xEB8590 (ecx = [ebx+4]).
- **What it must preserve:** exit 0xEB8794 is the engine's own post-loop tail at the same depth: yes
- **Callers and reach:** 1 per DC0: thunk 0xEBADE0
- **Why it exists:** root cause **data**: AI query on an object without its +4 member (AI chain).
- **The fix that would retire it:** downstream of the AI / path-data gaps
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5145`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_eb86_guard`.

<a id="lf-vo-sp_ai_ebd2_guard"></a>

### `lf.vo.sp_ai_ebd2_guard`: 0x00EBD20A (guard)

**What it is.** Skips a tracked item whose +4 is null.

- **Site:** in DC0's function 0x00EBD0A0, 481 bytes, +0x16A; original `8B 4E 04 8B 11`; patch: E9 <rel32 to sp_ai_ebd2_guard_entry>.
- **Gate:** era: bfbc1 (installed once at host start from the initial mode, before the engine runs) (era `bfbc1`).
- **Convention:** mid-function in 0xEBD0A0 loop (eax = iterator, esi = item).
- **What it must preserve:** skip 0xEBD28C is the engine's own null-item continue: yes
- **Callers and reach:** 1 per DC0: AI step 0xEBF3B0 (tracked player positions, BOT-RT-3, BOT-GS-2)
- **Why it exists:** root cause **data**: Player / soldier tracked by the AI without its +4 member (BFBC1 soldier data).
- **The fix that would retire it:** BFBC1 soldier converter
- **Evidence:** spec rules BOT-GS-2 (`<suite>/spec/engine/bot_ai.md`), BOT-RT-3 (`<suite>/spec/engine/bot_ai.md`); sites_raw: bytes match, ends on boundary: True, relative in copied bytes: none; CONT/SKIP constants checked against the exe: CONT = target + 5 or a documented later re-implemented point.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 port; src/dll has no hook at this address)
- **Risks and defects found by HK0:**
  - Silent: no log or hit counter, so the data defect it hides is invisible (OPFOR's VO walk guard logs).
- **How it is verified:** live hit counter; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; BFBC1 SP port); changed 2026-11-27 911dea4 moved from levelfix.rs into levelfix/vo.rs (modularize levelfix); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5156`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ai_ebd2_guard`.

<a id="lf-vo-sp_fda3_guard"></a>

### `lf.vo.sp_fda3_guard`: 0x00FDA3B8 (guard)

**What it is.** Stops the emitter init reading [arg1+0x18]/[arg1+0x1c] through a null arg1; falls back to 0 for [esi+0xC6] and [esi+0x98].

- **Site:** in DC0's function 0x00FDA2A0, 376 bytes, +0x118; original `8B 00 8B 48 0C 8B 50 10`; patch: E9 <rel32 to sp_fda3_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in an audio-emitter init (thiscall esi=this, arg1 at [ebp+8]); eax = out pointer returned by 0x013F24F0.
- **What it must preserve:** eax/ecx/edx are dead after CONT except ecx (low byte) and edx; flags unused. Preserves correctly, but the test is wrong (see issues).
- **Callers and reach:** 2 callers per DC0; 0x00FDB0E0 and 0x00FDBEB0 (emitter set-up)
- **Why it exists:** root cause **data**: 0x013F24F0 only stores arg1+0xC into a stack local and returns that local; the fault needs a null arg1 (emitter created without its data object, e.g. converted BFBC1 audio data with a missing reference; Audio.ValueRef does not exist in BFBC2Game.exe).
- **The fix that would retire it:** BFBC1 audio conversion: no emitter without its data object
- **A better hook:** Test arg1 ([ebp+8], or [eax]-0xC) < 0x10000 at the same site.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [eax] ; mov ecx, dword ptr [eax + 0xc] ; mov edx, dword ptr [eax + 0x10]; Imported in the initial workspace commit 68d3323 (2026-11-26, already named SP_); generic code path, not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - eax is always a stack address (the local filled by 0x013F24F0), so `cmp eax, 0x01000000; jb` takes the fallback on any thread whose stack lies below 16 MB (the main thread usually does): [esi+0xC6] and [esi+0x98] are zeroed for every emitter, not only broken ones.
  - [eax] = arg1+0xC is also rejected below 0x01000000, which includes valid low heap addresses.
- **How it is verified:** Static: disassembly of 0x00FDA2A0-0x00FDA3C0 and 0x013F24F0. Live: log esp and arg1 on the fallback in a BFBC1 run; expect the fallback every call today.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines); HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1b):** fixed (HK1b).
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot); changed 2026-11-28 by HK1b: the out pointer (a stack local) is no longer tested; the value it holds is checked by the large-address-aware rule and the readable check.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5167`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_fda3_guard`.

<a id="lf-vo-sp_6b697b_guard"></a>

### `lf.vo.sp_6b697b_guard`: 0x006B697B (guard)

**What it is.** A slot-table lookup ([esi+0x14C] indexed by 0x006CE960, falling back to slot 0) found no entry; skips to the function's existing null exit.

- **Site:** in DC0's function 0x006B68E0, 282 bytes, +0x9B; original `8B 40 14 3B C5`; patch: E9 <rel32 to sp_6b697b_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function, vtable method (DC0 0 callers); eax = slot-table entry or slot-0 fallback, ebp = 0.
- **What it must preserve:** Re-does mov eax,[eax+0x14]; cmp eax,ebp so the je at CONT sees the same flags; SKIP is the engine's own null exit. yes.
- **Callers and reach:** 0 callers per DC0; none in DC0 (virtual)
- **Why it exists:** root cause **data**: Same pattern as the ServerSoldierEntity slot read at 0x006C370A: a soldier with no entry in the selected slot nor slot 0.
- **The fix that would retire it:** BFBC1 kit and weapon conversion (5 kits onto BFBC2's 4): every soldier's weapon slot table needs a weapon in slot 0
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [eax + 0x14] ; cmp eax, ebp; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: SKIP 0x006B69F4 equals the je target at 0x006B6980. Live: count hits on BFBC1 maps after the kit conversion fix.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5178`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_6b697b_guard`.

<a id="lf-vo-sp_b025d1_guard"></a>

### `lf.vo.sp_b025d1_guard`: 0x00B025D1 (guard)

**What it is.** Null [edi+0x44] (physics descriptor) gives 0 for [esi+0x54] instead of faulting in the getter.

- **Site:** in DC0's function 0x00B02510, 366 bytes, +0xC1; original `8B 4F 44 E8 97 E5 23 00`; patch: E9 <rel32 to sp_b025d1_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in a physics-data copy (edi = source, esi = dest); replaced bytes are mov ecx,[edi+0x44]; call 0x00D40B70.
- **What it must preserve:** Replaced bytes hold a relative call; the entry does not use the trampoline, it inlines the callee, which is exactly mov eax,[ecx+0x10]; ret (verified). ecx left = [edi+0x44] as the original. yes.
- **Callers and reach:** 12 callers per DC0; 12 callers: physics component set-up (0x00696370, 0x006AB510, 0x006B0830, 0x00876970 ...)
- **Why it exists:** root cause **data**: Source physics data with a null descriptor at +0x44; the same field is read 9 more times in this function (covered by SP_B025EE / SP_B02651).
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **A better hook:** One check at 0x00B025D1 that writes all the fallback fields and jumps to 0x00B02633 / the epilogue would replace the three B025 guards.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [edi + 0x44] ; call 0xd40b70; relative branch in replaced bytes: 00B025D4 call 0xd40b70 (entry never runs the trampoline; re-implemented); Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: 0x00D40B70 bytes 8B 41 10 C3. Live: hit count per BFBC1 map.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5189`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b025d1_guard`.

<a id="lf-vo-sp_b025ee_guard"></a>

### `lf.vo.sp_b025ee_guard`: 0x00B025EE (guard)

**What it is.** Null [edi+0x44]: zero the six descriptor-derived fields and skip their copies.

- **Site:** in DC0's function 0x00B02510, 366 bytes, +0xDE; original `8B 57 44 D9 42 2C`; patch: E9 <rel32 to sp_b025ee_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function (edi source, esi dest), FPU stack empty at the site.
- **What it must preserve:** Fallback writes the same fields the skipped 0x00B025F4-0x00B02632 writes (0x70, 0x74 floats; bytes 0x8C, 0x8E, 0x8F, 0x90) as zero and pushes nothing on the FPU. yes.
- **Callers and reach:** 12 callers per DC0; 12 callers (see SP_B025D1)
- **Why it exists:** root cause **data**: As SP_B025D1.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **A better hook:** Merge with SP_B025D1 (one check).
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [edi + 0x44] ; fld dword ptr [edx + 0x2c]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: compare skipped stores with the fallback stores.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5200`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b025ee_guard`.

<a id="lf-vo-sp_b02651_guard"></a>

### `lf.vo.sp_b02651_guard`: 0x00B02651 (guard)

**What it is.** Null [edi+0x44] for the last three descriptor fields; returns early.

- **Site:** in DC0's function 0x00B02510, 366 bytes, +0x141; original `8B 4F 44 D9 41 50`; patch: E9 <rel32 to sp_b02651_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function near the epilogue (frame ebp, saved esi/edi, ret 4).
- **What it must preserve:** Fallback zeroes 0x84, 0x88, byte 0x8D and replays the epilogue pop edi; pop esi; mov esp,ebp; pop ebp; ret 4 exactly (0x00B02670-0x00B0267B). yes.
- **Callers and reach:** 12 callers per DC0; 12 callers (see SP_B025D1)
- **Why it exists:** root cause **data**: As SP_B025D1.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **A better hook:** Merge with SP_B025D1.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [edi + 0x44] ; fld dword ptr [ecx + 0x50]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: epilogue bytes.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5211`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b02651_guard`.

<a id="lf-vo-sp_anim_init0_guard"></a>

### `lf.vo.sp_anim_init0_guard`: 0x00F6C0D1 (guard)

**What it is.** Null anim asset at [ebx]: skip the 0x350-byte sub-object creation.

- **Site:** in DC0's function 0x00F6BF70, 1443 bytes, +0x161; original `8B 03 39 78 54`; patch: E9 <rel32 to sp_anim_init0_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in anim controller init 0x00F6BF70 (ebx = init data, edi = 0).
- **What it must preserve:** Re-does mov eax,[ebx]; cmp [eax+0x54],edi so the je at CONT sees the flags. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x0082DD10
- **Why it exists:** root cause **data**: Anim init data whose asset pointer [ebx] is null.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **A better hook:** One check at the start of 0x00F6BF70 on [ebx] (it is read at 0x00F6C0D1, 0x00F6C112, 0x00F6C17A) instead of three guards.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [ebx] ; cmp dword ptr [eax + 0x54], edi; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - SKIP 0x00F6C112 is itself detoured (SP_ANIM_INIT1, part A), which tests only [ebx]==0; a small non-zero [ebx] (1..0xFFFF) passes this guard's skip and still faults at cmp [edx+0x5C] there. Use the same test in both.
- **How it is verified:** Static: SP_ANIM_INIT1_GUARD = 0x00F6C112 in vo.rs:273.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5222`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_anim_init0_guard`.

<a id="lf-vo-sp_a4f800_guard"></a>

### `lf.vo.sp_a4f800_guard`: 0x00A4F800 (guard)

**What it is.** Null anim argument returns 0 instead of faulting on [esi+4].

- **Site:** in DC0's function 0x00A4F800, 181 bytes, at its start; original `56 8B 74 24 08`; patch: E9 <rel32 to sp_a4f800_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl(1 arg), function entry.
- **What it must preserve:** Replays push esi; mov esi,[esp+8]; the null path returns 0 like the function's own [esi+4]==0 path. yes.
- **Callers and reach:** 3 callers per DC0; 0x00A35800, 0x00A52710, 0x00A5CFD9 (anim system)
- **Why it exists:** root cause **data**: Anim call made with a null resource (missing BFBC1 anim asset).
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push esi ; mov esi, dword ptr [esp + 8]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Live: hit count after the anim conversion fix.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5233`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_a4f800_guard`.

<a id="lf-vo-sp_free_41b8b0_guard"></a>

### `lf.vo.sp_free_41b8b0_guard`: 0x0041B8B0 (guard)

**What it is.** Skips free() of null / misaligned / below-0x400000 / unmapped pointers.

- **Site:** in DC0's function 0x0041B8B0, 35 bytes, at its start; original `56 8B 74 24 08`; patch: E9 <rel32 to sp_free_41b8b0_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl free(p) wrapper, function entry.
- **What it must preserve:** Replays push esi; mov esi,[esp+8]; saves eax/ecx/edx around the check; bad pointer returns like the null path. Mechanically yes.
- **Callers and reach:** 10571 callers per DC0; 10571 callers: the engine's main free wrapper (EaString, containers, everything)
- **Why it exists:** root cause **unknown**: Some BFBC1 path frees a corrupt pointer; the guard does not say which caller.
- **A better hook:** Log the return address once per distinct caller with the guard in place, then guard that caller (or fix its data) and drop the global check.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push esi ; mov esi, dword ptr [esp + 8]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Blanket guard on a 10571-caller allocator path: hides double frees and heap corruption for the whole era.
  - Addresses below 0x00400000 are valid here (main-thread stack and early Win32 heaps sit there per OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md 4.1); the guard treats them as bad. Those blocks are leaked, not freed.
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits.
  - No logging: a skipped free is invisible.
- **How it is verified:** Live: one BFBC1 map with caller logging; count distinct return addresses.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5244`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_free_41b8b0_guard`.

<a id="lf-vo-sp_f36b80_guard"></a>

### `lf.vo.sp_f36b80_guard`: 0x00F36B80 (guard)

**What it is.** Anim resource getter returns 0 on a null this.

- **Site:** in DC0's function 0x00F36B80, 4 bytes, at its start; original `8B 41 10 C3 CC`; patch: E9 <rel32 to sp_f36b80_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall getter, whole function (mov eax,[ecx+0x10]; ret); the 5-byte patch covers the int3 padding byte.
- **What it must preserve:** Null this returns 0. yes.
- **Callers and reach:** 5 callers per DC0; 5 callers: 0x00B928E0, 0x00BAC790, 0x00BB5F50, 0x00F68050 ... (anim)
- **Why it exists:** root cause **data**: Anim object missing (also reached from SP_ANIM_INIT2 at 0x00F6C17A).
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [ecx + 0x10] ; ret ; int3; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Live: hit count.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5255`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f36b80_guard`.

<a id="lf-vo-sp_a4ef90_guard"></a>

### `lf.vo.sp_a4ef90_guard`: 0x00A4EF90 (guard)

**What it is.** Anim lookup on a null asset returns 0.

- **Site:** in DC0's function 0x00A4EF90, 8 bytes, at its start; original `8B 44 24 04 8B 40 04 C3`; patch: E9 <rel32 to sp_a4ef90_guard_entry> + 3 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl getter, whole function (returns [arg+4]).
- **What it must preserve:** Null arg returns 0. yes.
- **Callers and reach:** 4 callers per DC0; 4 callers incl. 0x00A35830 (anim lookup wrapper used by 0x00F5CBA0, 0x00F68890, 0x00F68AA0, 0x00F6BF70)
- **Why it exists:** root cause **data**: The 0 it returns flows out of 0x00A35830 and is then caught again by SP_F6C449, SP_F689F9 and SP_F68CC4: one missing asset, four guards.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [esp + 4] ; mov eax, dword ptr [eax + 4] ; ret; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Live: hit count.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5266`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_a4ef90_guard`.

<a id="lf-vo-sp_a4efb0_guard"></a>

### `lf.vo.sp_a4efb0_guard`: 0x00A4EFB0 (guard)

**What it is.** Null anim argument: skip the time update loop.

- **Site:** in DC0's function 0x00A4EFB0, 60 bytes, at its start; original `8B 54 24 04 8B 4A 24`; patch: E9 <rel32 to sp_a4efb0_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl(arg, float), function entry; void.
- **What it must preserve:** Replays the two loads; null path returns with the FPU untouched like the function's empty-list path. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00A5C820
- **Why it exists:** root cause **data**: As SP_A4F800.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [esp + 4] ; mov ecx, dword ptr [edx + 0x24]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Live: hit count.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5277`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_a4efb0_guard`.

<a id="lf-vo-sp_f6c449_guard"></a>

### `lf.vo.sp_f6c449_guard`: 0x00F6C449 (guard)

**What it is.** Anim lookup returned null: skip binding it.

- **Site:** in DC0's function 0x00F6BF70, 1443 bytes, +0x4D9; original `8B 56 18 8B 48 04`; patch: E9 <rel32 to sp_f6c449_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F6BF70; eax = result of 0x00A35830.
- **What it must preserve:** SKIP 0x00F6C458 skips four pushes and the callee-cleanup call 0x00A3B950: stack balanced. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x0082DD10
- **Why it exists:** root cause **data**: Null from 0x00A35830 (see SP_A4EF90).
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [esi + 0x18] ; mov ecx, dword ptr [eax + 4]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: no add esp after 0x00F6C453.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5288`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f6c449_guard`.

<a id="lf-vo-sp_strbuf_7f80_guard"></a>

### `lf.vo.sp_strbuf_7f80_guard`: 0x00507F80 (guard)

**What it is.** Bounds-checks the engine's unbounded fixed-buffer StringBuilder.

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `8B 41 04 8A 54 24 04`; patch: E9 <rel32 to sp_strbuf_7f80_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall StringBuilder::append(char) {begin, cur, end}, ret 4; whole function.
- **What it must preserve:** Re-implements the function and drops the char when cur >= end-1 (room kept for the terminator). yes.
- **Callers and reach:** unknown (DC0 has no function here)
- **Why it exists:** root cause **engine**: The builder (init 0x00507F90 stores begin/cur/end) never checks end; long BFBC1 names overflow 0x200-byte stack buffers such as the one in 0x004B2D40.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [ecx + 4] ; mov dl, byte ptr [esp + 4]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Silent truncation: a cut resource name then fails its lookup with no log line.
  - DC0 defines no function at 0x00507F80: flagged.
- **How it is verified:** Static: 0x00507F90 init. Add a one-time log on truncation.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5299`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_strbuf_7f80_guard`.

<a id="lf-vo-sp_strbuf_7fb0_guard"></a>

### `lf.vo.sp_strbuf_7fb0_guard`: 0x00507FB0 (guard)

**What it is.** Bounds-checked append-char.

- **Site:** in DC0's function 0x00507FB0, 24 bytes, at its start; original `8A 54 24 04 8B C1`; patch: E9 <rel32 to sp_strbuf_7fb0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall append(char) + terminator, ret 4; whole function.
- **What it must preserve:** Faithful plus bound. yes.
- **Callers and reach:** 15 callers per DC0; 15 callers incl. resource-name builders 0x004490D0, 0x00449170, 0x00449210
- **Why it exists:** root cause **engine**: As SP_STRBUF_7F80.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov dl, byte ptr [esp + 4] ; mov eax, ecx; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Silent truncation, no log.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5310`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_strbuf_7fb0_guard`.

<a id="lf-vo-sp_strbuf_7fd0_guard"></a>

### `lf.vo.sp_strbuf_7fd0_guard`: 0x00507FD0 (guard)

**What it is.** Bounds-checked append-string.

- **Site:** in DC0's function 0x00507FD0, 44 bytes, at its start; original `8B C1 8B 4C 24 04`; patch: E9 <rel32 to sp_strbuf_7fd0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall append(cstr) + terminator, ret 4; whole function.
- **What it must preserve:** Faithful plus bound; saves edi/ebx. yes.
- **Callers and reach:** 44 callers per DC0; 44 callers incl. 0x0042D7E0, 0x004490D0, 0x00449170, 0x00449210, 0x004B2D40
- **Why it exists:** root cause **engine**: As SP_STRBUF_7F80.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, ecx ; mov ecx, dword ptr [esp + 4]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - A source below 0x10000 returns without writing the terminator (the original would fault; harmless).
  - Silent truncation, no log.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5321`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_strbuf_7fd0_guard`.

<a id="lf-vo-sp_f5cc10_guard"></a>

### `lf.vo.sp_f5cc10_guard`: 0x00F5CC10 (guard)

**What it is.** Null anim data [esi+0x28] (or its first field): leave the frame count unchanged.

- **Site:** in DC0's function 0x00F5CBA0, 138 bytes, +0x70; original `8B 11 8B 4A 3C`; patch: E9 <rel32 to sp_f5cc10_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function near the end of thiscall 0x00F5CBA0 (saved esi, ret 4).
- **What it must preserve:** Fallback pop esi; ret 4 matches the epilogue; [esi+0x1C] left unchanged. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00F62B70
- **Why it exists:** root cause **data**: Anim controller with no anim data at +0x28.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [ecx] ; mov ecx, dword ptr [edx + 0x3c]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: epilogue 0x00F5CC1F.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5332`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f5cc10_guard`.

<a id="lf-vo-sp_f62ba1_guard"></a>

### `lf.vo.sp_f62ba1_guard`: 0x00F62BA1 (guard)

**What it is.** Null anim data [esi+0x28]: skip the frame-advance block.

- **Site:** in DC0's function 0x00F62B70, 482 bytes, +0x31; original `8B 10 8B 42 38`; patch: E9 <rel32 to sp_f62ba1_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F62B70.
- **What it must preserve:** SKIP 0x00F62C5B is the engine's own jg target from the same depth. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x00F6B4C0, 0x00F6B9C0
- **Why it exists:** root cause **data**: As SP_F5CC10 (same field, same object, called just before).
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [eax] ; mov eax, dword ptr [edx + 0x38]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5343`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f62ba1_guard`.

<a id="lf-vo-sp_f6b52b_guard"></a>

### `lf.vo.sp_f6b52b_guard`: 0x00F6B52B (guard)

**What it is.** Null anim data [esi+0x28].

- **Site:** in DC0's function 0x00F6B520, 199 bytes, +0xB; original `8B 08 80 79 7C 00`; patch: E9 <rel32 to sp_f6b52b_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F6B520.
- **What it must preserve:** Re-does the cmp so the je at CONT sees its flags; SKIP is that je's target. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x00F6B640, 0x00F6B9C0
- **Why it exists:** root cause **data**: As SP_F5CC10.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [eax] ; cmp byte ptr [ecx + 0x7c], 0; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5354`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f6b52b_guard`.

<a id="lf-vo-sp_f689f9_guard"></a>

### `lf.vo.sp_f689f9_guard`: 0x00F689F9 (guard)

**What it is.** Anim lookup returned null: skip the stat counters and the play call.

- **Site:** in DC0's function 0x00F68890, 416 bytes, +0x169; original `8B 40 04 01 05 B0 4B 8A 01`; patch: E9 <rel32 to sp_f689f9_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F68890; eax = result of 0x00A35830; replaced bytes include an absolute add to 0x018A4BB0 (not relative).
- **What it must preserve:** Re-does both instructions; SKIP 0x00F68A15 skips a callee-cleanup call, stack balanced. yes.
- **Callers and reach:** 3 callers per DC0; 3 callers 0x00F69D70, 0x00F6BB00, 0x00F6BF70
- **Why it exists:** root cause **data**: Null from 0x00A35830.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [eax + 4] ; add dword ptr [0x18a4bb0], eax; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5365`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f689f9_guard`.

<a id="lf-vo-sp_a4f020_guard"></a>

### `lf.vo.sp_a4f020_guard`: 0x00A4F020 (guard)

**What it is.** Null anim argument: return.

- **Site:** in DC0's function 0x00A4F020, 88 bytes, at its start; original `56 57 8B 7C 24 0C`; patch: E9 <rel32 to sp_a4f020_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl, function entry.
- **What it must preserve:** Replays push esi; push edi; mov edi,[esp+0xC]; null path pops and returns. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x00A35870, 0x00A4F080
- **Why it exists:** root cause **data**: As SP_A4F800.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push esi ; push edi ; mov edi, dword ptr [esp + 0xc]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5376`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_a4f020_guard`.

<a id="lf-vo-sp_f68cc4_guard"></a>

### `lf.vo.sp_f68cc4_guard`: 0x00F68CC4 (guard)

**What it is.** Anim lookup returned null: skip binding.

- **Site:** in DC0's function 0x00F68AA0, 613 bytes, +0x224; original `8B 54 24 20 8B 48 04`; patch: E9 <rel32 to sp_f68cc4_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F68AA0; eax = result of 0x00A35830.
- **What it must preserve:** SKIP 0x00F68CD7 skips six pushes and a callee-cleanup call. yes.
- **Callers and reach:** 4 callers per DC0; 4 callers 0x007B0F10, 0x00F69D70, 0x00F6BB00, 0x00F6BF70
- **Why it exists:** root cause **data**: Null from 0x00A35830.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [esp + 0x20] ; mov ecx, dword ptr [eax + 4]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5387`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f68cc4_guard`.

<a id="lf-vo-sp_f42eea_guard"></a>

### `lf.vo.sp_f42eea_guard`: 0x00F42EEA (guard)

**What it is.** Anim resource with an invalid inner object / vtable: return 0 entries.

- **Site:** in DC0's function 0x00F42ED0, 142 bytes, +0x1A; original `8B 08 8B 11 8B 02`; patch: E9 <rel32 to sp_f42eea_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F42ED0 (cdecl, returns ebp=0 on the jbe path).
- **What it must preserve:** SKIP 0x00F42F58 is the engine's own empty exit (returns 0). yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x00F62610, 0x00F68D10
- **Why it exists:** root cause **data**: Anim asset object whose referenced data (via 0x013E4450, this+0x18) is null.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [eax] ; mov edx, dword ptr [ecx] ; mov eax, dword ptr [edx]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5398`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f42eea_guard`.

<a id="lf-vo-sp_4b2ed3_guard"></a>

### `lf.vo.sp_4b2ed3_guard`: 0x004B2ED3 (guard)

**What it is.** Rejects a bad arg5 pointer before dereferencing it.

- **Site:** in DC0's function 0x004B2D40, 534 bytes, +0x193; original `8B 8C 24 50 08 00 00 8B 01`; patch: E9 <rel32 to sp_4b2ed3_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in resource lookup 0x004B2D40 (5 stack args, ret 0x14); [esp+0x850] = arg5.
- **What it must preserve:** Saves eax/ecx/edx around the probe; SKIP 0x004B2F2A is the engine's lookup-failed path at the same depth. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x004B55A0, 0x004B7E90 (resource manager)
- **Why it exists:** root cause **unknown**: arg5 arrives bad from the caller; the 0x200-byte name builder in the same function cannot reach it (it would need 0x820 bytes), so it is not the STRBUF overflow.
- **The fix that would retire it:** identify the BFBC1 resource name / reference that reaches the resource manager bad (log the caller once); likely a converted field typed as a pointer or a reference to one of the 3 classes BFBC2Game.exe lacks
- **A better hook:** Find the caller passing the bad arg5 (0x004B7E90 or 0x004B55A0) and guard / fix there.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [esp + 0x850] ; mov eax, dword ptr [ecx]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The process is large-address-aware (host linked /LARGEADDRESSAWARE, frostbite.bin characteristics 0x123), so heap pointers at or above 0x7FFF0000 are valid; the cap rejects them.
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits.
  - No logging of the rejected pointer.
- **How it is verified:** Live: log arg5 and the return address on a hit.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5409`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_4b2ed3_guard`.

<a id="lf-vo-sp_f68d8c_guard"></a>

### `lf.vo.sp_f68d8c_guard`: 0x00F68D8C (guard)

**What it is.** Anim entry with invalid inner object: drop the entry.

- **Site:** in DC0's function 0x00F68D10, 475 bytes, +0x7C; original `8B 08 8B 11 8B 02`; patch: E9 <rel32 to sp_f68d8c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F68D10.
- **What it must preserve:** SKIP 0x00F68DCE is the engine's allocation-failed path at the same depth. yes.
- **Callers and reach:** 7 callers per DC0; 7 callers 0x00F68F00, 0x00F69030, 0x00F6A110, 0x00F6A170 ...
- **Why it exists:** root cause **data**: As SP_F42EEA (same 0x013E4430 / 0x013E4450 accessor pair).
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [eax] ; mov edx, dword ptr [ecx] ; mov eax, dword ptr [edx]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The 0x20-byte entry allocated at 0x00F68D72 (edi) is leaked on the skip (xor edi,edi at SKIP).
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5420`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f68d8c_guard`.

<a id="lf-vo-sp_f68e90_guard"></a>

### `lf.vo.sp_f68e90_guard`: 0x00F68E90 (guard)

**What it is.** Null entry or entry data in the anim entry loop: skip that entry.

- **Site:** in DC0's function 0x00F68D10, 475 bytes, +0x180; original `8B 55 00 8B 4A 14`; patch: E9 <rel32 to sp_f68e90_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function loop in 0x00F68D10.
- **What it must preserve:** SKIP 0x00F68EB2 is the loop increment. yes.
- **Callers and reach:** 7 callers per DC0; 7 callers (see SP_F68D8C)
- **Why it exists:** root cause **data**: Anim entry list with null entries.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [ebp] ; mov ecx, dword ptr [edx + 0x14]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5431`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f68e90_guard`.

<a id="lf-vo-sp_eastr_401340_guard"></a>

### `lf.vo.sp_eastr_401340_guard`: 0x00401340 (guard)

**What it is.** Rejects a null begin or a span over 1 MB (or end < begin).

- **Site:** in DC0's function 0x00401340, 289 bytes, at its start; original `8B 44 24 04 83 EC 08`; patch: E9 <rel32 to sp_eastr_401340_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall EaString::append(begin, end), ret 8, function entry.
- **What it must preserve:** Replays mov eax,[esp+4]; sub esp,8; bad path returns this. yes.
- **Callers and reach:** 126 callers per DC0; 126 callers (EaString users)
- **Why it exists:** root cause **unknown**: A corrupt string span reaches append; no caller identified.
- **A better hook:** Log the return address on a hit and guard the caller.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [esp + 4] ; sub esp, 8; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Blanket guard on a 126-caller string helper; the 1 MB cap is arbitrary.
  - No logging.
- **How it is verified:** Live: caller logging.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5442`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_eastr_401340_guard`.

<a id="lf-vo-sp_f68d40_guard"></a>

### `lf.vo.sp_f68d40_guard`: 0x00F68D40 (guard)

**What it is.** Null entry in the anim entry search: skip it.

- **Site:** in DC0's function 0x00F68D10, 475 bytes, +0x30; original `8B 3A 39 6F 14`; patch: E9 <rel32 to sp_f68d40_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function search loop in 0x00F68D10.
- **What it must preserve:** Re-does mov/cmp so the je at CONT sees its flags; SKIP 0x00F68D4B is the loop increment. yes.
- **Callers and reach:** 7 callers per DC0; 7 callers (see SP_F68D8C)
- **Why it exists:** root cause **data**: As SP_F68E90.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edi, dword ptr [edx] ; cmp dword ptr [edi + 0x14], ebp; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5453`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f68d40_guard`.

<a id="lf-vo-sp_f691cc_guard"></a>

### `lf.vo.sp_f691cc_guard`: 0x00F691CC (guard)

**What it is.** Null anim buffer [ebx+0x38]: skip building the output buffers.

- **Site:** in DC0's function 0x00F69030, 2030 bytes, +0x19C; original `8B 43 38 8B 48 0C 8B 50 10`; patch: E9 <rel32 to sp_f691cc_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F69030 (ebx = anim source, ebp = output object).
- **What it must preserve:** Fallback sets ebx=0 and [ebp+0x4C]=[ebp+0x50]=0 then jumps 0x55C bytes to 0x00F69731, the engine's own jbe target; equal stack depth there was not proven statically.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00F6AC50
- **Why it exists:** root cause **data**: Anim source without its buffer.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [ebx + 0x38] ; mov ecx, dword ptr [eax + 0xc] ; mov edx, dword ptr [eax + 0x10]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Long skip; depth equality at 0x00F69731 from the site is unverified.
- **How it is verified:** Static: simulate esp along 0x00F691CC..0x00F69714.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5464`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f691cc_guard`.

<a id="lf-vo-sp_f5d230_guard"></a>

### `lf.vo.sp_f5d230_guard`: 0x00F5D230 (guard)

**What it is.** Null [[esi]+0x38]: skip copying four fields.

- **Site:** in DC0's function 0x00F5D1C0, 212 bytes, +0x70; original `8B 0E 8B 49 38`; patch: E9 <rel32 to sp_f5d230_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F5D1C0 (eax = new object or 0).
- **What it must preserve:** SKIP 0x00F5D251 leaves the output fields as zeroed just before. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00F69030
- **Why it exists:** root cause **data**: As SP_F691CC.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [esi] ; mov ecx, dword ptr [ecx + 0x38]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5475`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f5d230_guard`.

<a id="lf-vo-sp_free_41b7f0_guard"></a>

### `lf.vo.sp_free_41b7f0_guard`: 0x0041B7F0 (guard)

**What it is.** Skips free() of bad pointers.

- **Site:** in DC0's function 0x0041B7F0, 35 bytes, at its start; original `56 8B 74 24 08`; patch: E9 <rel32 to sp_free_41b7f0_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl free(p) wrapper (sibling), function entry.
- **What it must preserve:** As SP_FREE_41B8B0. Mechanically yes.
- **Callers and reach:** 74 callers per DC0; 74 callers
- **Why it exists:** root cause **unknown**: As SP_FREE_41B8B0.
- **A better hook:** As SP_FREE_41B8B0: log callers, guard the one at fault.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push esi ; mov esi, dword ptr [esp + 8]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Blanket guard on a shared free wrapper.
  - Addresses below 0x00400000 are valid here (main-thread stack and early Win32 heaps sit there per OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md 4.1); the guard treats them as bad. Those blocks are leaked.
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits.
- **How it is verified:** Live: caller logging.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5486`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_free_41b7f0_guard`.

<a id="lf-vo-sp_1016679_guard"></a>

### `lf.vo.sp_1016679_guard`: 0x01016679 (guard)

**What it is.** Null [edi] object / vtable: skip the final virtual call.

- **Site:** in DC0's function 0x01016610, 130 bytes, +0x69; original `8B 0F 8B 11 8B 52 0C`; patch: E9 <rel32 to sp_1016679_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function near the end of 0x01016610 (saved esi/edi, ret 0x10).
- **What it must preserve:** EXIT 0x0101668B is the epilogue (returns esi). yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x0087F820, 0x00F84510
- **Why it exists:** root cause **data**: Audio / client object created without its target object.
- **The fix that would retire it:** BFBC1 audio conversion (missing referenced objects)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [edi] ; mov edx, dword ptr [ecx] ; mov edx, dword ptr [edx + 0xc]; SP scope: unknown (audio / client object).; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Live: hit count.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5497`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_1016679_guard`.

<a id="lf-vo-sp_45ae5d_guard"></a>

### `lf.vo.sp_45ae5d_guard`: 0x0045AE5D (guard)

**What it is.** Rejects a bad second string argument.

- **Site:** in DC0's function 0x0045AE50, 98 bytes, +0xD; original `57 8B 7C 24 14`; patch: E9 <rel32 to sp_45ae5d_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl EaString concat(out, a, b), returns out; site after push ebp / push esi.
- **What it must preserve:** Replays push edi; mov edi,[esp+0x14]; bad path zeroes out and replays the epilogue. Mechanically yes.
- **Callers and reach:** 71 callers per DC0; 71 callers (string concatenation, incl. resource manager 0x004B7E90)
- **Why it exists:** root cause **unknown**: A corrupt EaString pointer reaches concat; no caller identified.
- **A better hook:** Log the return address and guard the caller.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push edi ; mov edi, dword ptr [esp + 0x14]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The process is large-address-aware (host linked /LARGEADDRESSAWARE, frostbite.bin characteristics 0x123), so heap pointers at or above 0x7FFF0000 are valid; the cap rejects them.
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits.
  - Returns an EaString with a null buffer; the engine's own empty string has a reserved buffer (0x00401280 then a terminator), so consumers that write or read [out+4] fault later.
- **How it is verified:** Live: caller logging; check consumers of the returned string.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5508`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_45ae5d_guard`.

<a id="lf-vo-sp_465311_guard"></a>

### `lf.vo.sp_465311_guard`: 0x00465311 (guard)

**What it is.** Stops the walk on a corrupt list node.

- **Site:** in DC0's function 0x004652E0, 200 bytes, +0x31; original `39 5F 08 74 06`; patch: E9 <rel32 to sp_465311_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function list walk under a lock in 0x004652E0 (edi node, esi sentinel, ebx key).
- **What it must preserve:** Replaced bytes hold a relative je: re-implemented (found -> DONE 0x0046531C, the original target; else CONT 0x00465316). The loop back-edge 0x0046531A re-enters the guard each node. Bad node -> edi=esi (not found). yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x0047A520, 0x004B7D90 (resource registration)
- **Why it exists:** root cause **unknown**: A corrupt node in a locked resource list: heap corruption or a stale node.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp dword ptr [edi + 8], ebx ; je 0x46531c; relative branch in replaced bytes: 00465314 je 0x46531c (entry never runs the trampoline; re-implemented); Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The process is large-address-aware (host linked /LARGEADDRESSAWARE, frostbite.bin characteristics 0x123), so heap pointers at or above 0x7FFF0000 are valid; the cap rejects them.
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits. Here it runs per node while the list lock is held.
  - Treating a corrupt list as "not found" inserts a duplicate entry (0x00465331 path).
  - No logging.
- **How it is verified:** Static: je target 0x0046531C. Live: log the first corrupt node.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5519`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_465311_guard`.

<a id="lf-vo-sp_8745d6_guard"></a>

### `lf.vo.sp_8745d6_guard`: 0x008745D6 (guard)

**What it is.** Entity constructed with null data: skip the two optional sub-objects.

- **Site:** in DC0's function 0x00874550, 225 bytes, +0x86; original `83 7F 68 00 74 20`; patch: E9 <rel32 to sp_8745d6_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in client entity ctor 0x00874550 (edi = data, esi = this, ret 4).
- **What it must preserve:** Relative je re-implemented (-> ZERO 0x008745FC, the original target); null edi -> epilogue 0x0087462A returning esi. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00837EC0
- **Why it exists:** root cause **data**: Client entity created without its data object.
- **The fix that would retire it:** BFBC1 entity data conversion (missing referenced data)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp dword ptr [edi + 0x68], 0 ; je 0x8745fc; relative branch in replaced bytes: 008745DA je 0x8745fc (entry never runs the trampoline; re-implemented); Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5530`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_8745d6_guard`.

<a id="lf-vo-sp_6c9e40_guard"></a>

### `lf.vo.sp_6c9e40_guard`: 0x006C9E40 (guard)

**What it is.** Soldier data pointer [+0x80] null: store 0.

- **Site:** in DC0's function 0x006C9E40, 16 bytes, at its start; original `8B 81 80 00 00 00`; patch: E9 <rel32 to sp_6c9e40_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall, whole function (3 instructions, ret).
- **What it must preserve:** Null [ecx+0x80] stores 0 to [ecx+0x88]. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x008BE620 (ClientSoldierEntity method)
- **Why it exists:** root cause **data**: Soldier whose data / kit object at +0x80 is null (also SP_6CA0B0).
- **The fix that would retire it:** BFBC1 kit and weapon conversion (5 kits onto BFBC2's 4): every soldier's weapon slot table needs a weapon in slot 0
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [ecx + 0x80]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5541`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_6c9e40_guard`.

<a id="lf-vo-sp_4b8341_guard"></a>

### `lf.vo.sp_4b8341_guard`: 0x004B8341 (guard)

**What it is.** Rejects a corrupt resource record esi.

- **Site:** in DC0's function 0x004B7E90, 1794 bytes, +0x4B1; original `8B 46 08 50 8B CD`; patch: E9 <rel32 to sp_4b8341_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in resource manager 0x004B7E90.
- **What it must preserve:** Saves eax/ecx/edx; SKIP 0x004B841E is the engine's null-result path at the same depth. yes.
- **Callers and reach:** 3 callers per DC0; 3 callers 0x004B85C0, 0x004B8870, 0x004B9C20
- **Why it exists:** root cause **unknown**.
- **The fix that would retire it:** identify the BFBC1 resource name / reference that reaches the resource manager bad (log the caller once); likely a converted field typed as a pointer or a reference to one of the 3 classes BFBC2Game.exe lacks
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [esi + 8] ; push eax ; mov ecx, ebp; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The process is large-address-aware (host linked /LARGEADDRESSAWARE, frostbite.bin characteristics 0x123), so heap pointers at or above 0x7FFF0000 are valid; the cap rejects them.
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits.
  - No logging.
- **How it is verified:** Live: log esi on a hit.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5552`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_4b8341_guard`.

<a id="lf-vo-sp_490ab0_guard"></a>

### `lf.vo.sp_490ab0_guard`: 0x00490AB0 (guard)

**What it is.** Skips appending a bad suffix string to the search path.

- **Site:** in DC0's function 0x00490A50, 228 bytes, +0x60; original `8B 84 24 30 06 00 00 8B C8`; patch: E9 <rel32 to sp_490ab0_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in path builder 0x00490A50 (frame 0x61C; [esp+0x630] = arg1, the suffix string).
- **What it must preserve:** Saves eax/ecx/edx; SKIP 0x00490AEA skips the inline strcat of the suffix. Mechanically yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x004B85C0
- **Why it exists:** root cause **unknown**.
- **The fix that would retire it:** identify the BFBC1 resource name / reference that reaches the resource manager bad (log the caller once); likely a converted field typed as a pointer or a reference to one of the 3 classes BFBC2Game.exe lacks
- **A better hook:** Validate arg1 once in 0x004B85C0 (the only caller) and log it.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [esp + 0x630] ; mov ecx, eax; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Addresses below 0x00400000 are valid here (main-thread stack and early Win32 heaps sit there per OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md 4.1); the guard treats them as bad. A suffix on the main-thread stack is skipped, so the path is built wrong and the lookup fails silently.
  - The process is large-address-aware (host linked /LARGEADDRESSAWARE, frostbite.bin characteristics 0x123), so heap pointers at or above 0x7FFF0000 are valid; the cap rejects them.
  - No logging.
- **How it is verified:** Live: log arg1 on a hit and whether it was a valid string.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5563`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_490ab0_guard`.

<a id="lf-vo-sp_8be75d_guard"></a>

### `lf.vo.sp_8be75d_guard`: 0x008BE75D (guard)

**What it is.** Soldier with no current weapon: skip the weapon-dependent block.

- **Site:** in DC0's function 0x008BE620, 768 bytes, +0x13D; original `8B 88 9C 00 00 00`; patch: E9 <rel32 to sp_8be75d_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in ClientSoldierEntity method 0x008BE620.
- **What it must preserve:** SKIP 0x008BE848 is the engine's own jbe target; ebp (zeroed on the engine path) is not read after it. yes.
- **Callers and reach:** 0 callers per DC0; none in DC0 (virtual)
- **Why it exists:** root cause **data**: The engine itself makes eax=0 for an empty weapon list or null first weapon ([esi+0x260], 0x008BE743 / 0x008BE752) and then reads [eax+0x9C]: it assumes every soldier has a weapon (commit 9b5e489: SvSoldier NULL-weapon).
- **The fix that would retire it:** BFBC1 kit and weapon conversion (5 kits onto BFBC2's 4): every soldier's weapon slot table needs a weapon in slot 0
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [eax + 0x9c]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5574`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_8be75d_guard`.

<a id="lf-vo-sp_6c370a_guard"></a>

### `lf.vo.sp_6c370a_guard`: 0x006C370A (guard)

**What it is.** Slot entry and slot-0 fallback both null: skip the slot-driven block.

- **Site:** in DC0's function 0x006C3610, 496 bytes, +0xFA; original `85 C0 75 02 8B 01`; patch: E9 <rel32 to sp_6c370a_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in ServerSoldierEntity method 0x006C3610.
- **What it must preserve:** Replaced bytes hold a relative jne: re-implemented exactly (test, jnz over the slot-0 load); CONT 0x006C3710 = original target; SKIP 0x006C378D skips the three later slot reads (balanced). yes.
- **Callers and reach:** 0 callers per DC0; none in DC0 (virtual)
- **Why it exists:** root cause **data**: As SP_6B697B: a soldier with an empty weapon slot table.
- **The fix that would retire it:** BFBC1 kit and weapon conversion (5 kits onto BFBC2's 4): every soldier's weapon slot table needs a weapon in slot 0
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: test eax, eax ; jne 0x6c3710 ; mov eax, dword ptr [ecx]; relative branch in replaced bytes: 006C370C jne 0x6c3710 (entry never runs the trampoline; re-implemented); Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5585`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_6c370a_guard`.

<a id="lf-vo-sp_b0380d_guard"></a>

### `lf.vo.sp_b0380d_guard`: 0x00B0380D (guard)

**What it is.** Null physics body [ecx+0x9C] or entry: zero outputs.

- **Site:** in DC0's function 0x00B03800, 63 bytes, +0xD; original `8B 89 9C 00 00 00`; patch: E9 <rel32 to sp_b0380d_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall(idx, 4 out pointers), ret 0x14; site before any push.
- **What it must preserve:** Fallback zeroes the 4 outputs at the right stack offsets and returns ret 0x14. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x0068E4B0
- **Why it exists:** root cause **data**: Physics component without its body.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [ecx + 0x9c]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5596`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b0380d_guard`.

<a id="lf-vo-sp_ccc220_guard"></a>

### `lf.vo.sp_ccc220_guard`: 0x00CCC220 (guard)

**What it is.** Physics set-position on a null object: return.

- **Site:** in DC0's function 0x00CCC220, 108 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to sp_ccc220_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall(2 args), ret 8, function entry.
- **What it must preserve:** Replays the aligned-frame prologue; null this returns ret 8. yes.
- **Callers and reach:** 9 callers per DC0; 9 callers 0x00B04090, 0x00B09390, 0x00B109B0, 0x00B10BE0 ...
- **Why it exists:** root cause **data**: Physics object missing.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push ebp ; mov ebp, esp ; and esp, 0xfffffff0; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5607`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_ccc220_guard`.

<a id="lf-vo-sp_b040f8_guard"></a>

### `lf.vo.sp_b040f8_guard`: 0x00B040F8 (guard)

**What it is.** Null physics world/shape [esi+8]: report no hit.

- **Site:** in DC0's function 0x00B04090, 159 bytes, +0x68; original `8B 01 8B 40 38`; patch: E9 <rel32 to sp_b040f8_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00B04090 (aligned frame, saved esi).
- **What it must preserve:** SKIP 0x00B04126 (returns al=1, "no hit") from the same depth as the engine's je. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00B095B0
- **Why it exists:** root cause **data**: As SP_CCC220.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [ecx] ; mov eax, dword ptr [eax + 0x38]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5618`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b040f8_guard`.

<a id="lf-vo-sp_5afa4a_guard"></a>

### `lf.vo.sp_5afa4a_guard`: 0x005AFA4A (guard)

**What it is.** 0x006DE2A0 returned null: skip both event-registration branches.

- **Site:** in DC0's function 0x005AF7CD, 295 bytes, +0x27D; original `83 78 14 00 74 27`; patch: E9 <rel32 to sp_5afa4a_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function (frame ebp; saved ebx/esi/edi; ret 0x10).
- **What it must preserve:** Relative je re-implemented (-> ZERO 0x005AFA77, original target); null eax -> epilogue 0x005AFA6E. yes.
- **Callers and reach:** 0 callers per DC0; none (DC0 function 0x005AF7CD found by orphan scan, odd start: likely a mis-split function)
- **Why it exists:** root cause **unknown**: Getter 0x006DE2A0 on the object from 0x006979B0 returned null.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp dword ptr [eax + 0x14], 0 ; je 0x5afa77; relative branch in replaced bytes: 005AFA4E je 0x5afa77 (entry never runs the trampoline; re-implemented); Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - DC0 function boundaries here are doubtful (orphan, unaligned start 0x005AF7CD).
- **How it is verified:** Re-split the function in DC0; live hit count.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence low.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5629`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_5afa4a_guard`.

<a id="lf-vo-sp_78fa37_guard"></a>

### `lf.vo.sp_78fa37_guard`: 0x0078FA37 (guard)

**What it is.** Component cleanup with a null owner chain: return.

- **Site:** in DC0's function 0x0078FA30, 25 bytes, +0x7; original `8B 49 04 8B 49 14`; patch: E9 <rel32 to sp_78fa37_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall, plain ret; site after the [ecx+8] null check.
- **What it must preserve:** Fallback ret matches the function. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x0068CD70, 0x0087CEB0
- **Why it exists:** root cause **data**: Component whose owner [ecx+4] or owner+0x14 is null.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [ecx + 4] ; mov ecx, dword ptr [ecx + 0x14]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Live: hit count.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5640`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_78fa37_guard`.

<a id="lf-vo-sp_78edc0_guard"></a>

### `lf.vo.sp_78edc0_guard`: 0x0078EDC0 (guard)

**What it is.** As SP_78FA37 for the sibling method.

- **Site:** in DC0's function 0x0078EDC0, 23 bytes, at its start; original `8B C1 8B 48 04`; patch: E9 <rel32 to sp_78edc0_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall, plain ret, function entry.
- **What it must preserve:** CONT 0x0078EDC8 = target+8: the entry also does the untouched mov ecx,[ecx+0x14] at 0x0078EDC5 and skips it. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x006CF4C0, 0x007C5BF0
- **Why it exists:** root cause **data**: As SP_78FA37.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, ecx ; mov ecx, dword ptr [eax + 4]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5651`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_78edc0_guard`.

<a id="lf-vo-sp_af82b0_guard"></a>

### `lf.vo.sp_af82b0_guard`: 0x00AF82B0 (guard)

**What it is.** Physics body clear on a null body [ecx+0x44].

- **Site:** in DC0's function 0x00AF82B0, 13 bytes, at its start; original `8B 41 44 C7 40 24 00 00 00 00`; patch: E9 <rel32 to sp_af82b0_guard_entry> + 5 x 90.
- **Gate:** every era since round BOT-MODES-2 (levelfix::install(initial_mode) at host boot; installed next to VO_WALK, before the console-port and BFBC1 returns in vo.rs). Before that: era bfbc1.
- **Convention:** thiscall(1 arg), ret 4; whole function.
- **What it must preserve:** Re-implements the function with null checks. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x006C46A0, 0x008C3730
- **Why it exists:** root cause **data**: Physics component without its body. BFBC2 too (round BOT-MODES-2): live-train-2 with bots, MP_005 Conquest (about 1772 s) and MP_005SR Squad Rush (about 355 s) both stopped here with ecx 0, at level unload after a round end: ServerLevel teardown 0x00570CF0 (from 0x00574F98) -> 0x006763C0 -> 0x00627CA0 -> 0x00610B70 -> 0x006C6600 -> soldier teardown 0x006C46A0, which calls this with `[soldier+0x120]` (the character physics) unchecked at 0x006C479D. The same teardown checks +0x120 for null a few instructions later, and the client one (0x008C3730) has the same pattern, so a soldier without character physics is a state the game itself allows. No game code writes 0 to +0x120; both crashing soldiers held the team 1 slot 0 kit. Why the bots' soldiers reach unload without it is not known yet.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [ecx + 0x44] ; mov dword ptr [eax + 0x24], 0; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium. Round BOT-MODES-2: **keep** (every era), until the bots' soldiers are shown to keep their character physics to level unload.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); retired 2ce86a9 2026-12-01 with the BFBC1 guards; restored for every era 2026-12-07 by round BOT-MODES-2.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs` (`sp_af82b0_guard_entry`). **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_af82b0_guard`.

<a id="lf-vo-sp_b11870_guard"></a>

### `lf.vo.sp_b11870_guard`: 0x00B11870 (guard)

**What it is.** Null rigid body [edi+8]: skip world removal and the ref release.

- **Site:** in DC0's function 0x00B11820, 477 bytes, +0x50; original `8B 47 08 8B 48 08`; patch: E9 <rel32 to sp_b11870_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in physics body dtor 0x00B11820.
- **What it must preserve:** SKIP 0x00B118A3 frees edi; stack balanced. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00B12800
- **Why it exists:** root cause **data**: Body wrapper without its Havok body.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [edi + 8] ; mov ecx, dword ptr [eax + 8]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The skip also skips releasing [edi+4]'s reference (a leak; [edi+4] may be valid).
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5673`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b11870_guard`.

<a id="lf-vo-sp_b11951_guard"></a>

### `lf.vo.sp_b11951_guard`: 0x00B11951 (guard)

**What it is.** Null Havok ref [esi+0x40]: skip its release.

- **Site:** in DC0's function 0x00B11820, 477 bytes, +0x131; original `66 83 79 04 00`; patch: E9 <rel32 to sp_b11951_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00B11820 (ebx = -1).
- **What it must preserve:** CONT 0x00B11958 = target+7: the entry re-does the je at 0x00B11956 (left in place, skipped); SKIP = that je's target. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00B12800
- **Why it exists:** root cause **data**: As SP_B11870.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp word ptr [ecx + 4], 0; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5684`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b11951_guard`.

<a id="lf-vo-sp_b11970_guard"></a>

### `lf.vo.sp_b11970_guard`: 0x00B11970 (guard)

**What it is.** Null Havok ref [esi+0x48]: skip its release.

- **Site:** in DC0's function 0x00B11820, 477 bytes, +0x150; original `66 83 79 04 00`; patch: E9 <rel32 to sp_b11970_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00B11820.
- **What it must preserve:** As SP_B11951 (CONT = target+7, SKIP = je target 0x00B1198C). yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00B12800
- **Why it exists:** root cause **data**: As SP_B11870.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp word ptr [ecx + 4], 0; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5695`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_b11970_guard`.

<a id="lf-vo-sp_f2cc2d_guard"></a>

### `lf.vo.sp_f2cc2d_guard`: 0x00F2CC2D (guard)

**What it is.** Null [esi+0x3E4] at teardown: skip its unregister call.

- **Site:** in DC0's function 0x00F2CC00, 263 bytes, +0x2D; original `8B 8E E4 03 00 00`; patch: E9 <rel32 to sp_f2cc2d_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in teardown 0x00F2CC00.
- **What it must preserve:** SKIP 0x00F2CC41 skips one pushed arg + callee-cleanup vcall. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x00F2E120, 0x00F2E780
- **Why it exists:** root cause **data**: Object never got its +0x3E4 sub-object at creation (audio/render).
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [esi + 0x3e4]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Live.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5706`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f2cc2d_guard`.

<a id="lf-vo-sp_eae270_guard"></a>

### `lf.vo.sp_eae270_guard`: 0x00EAE270 (guard)

**What it is.** Unregister on a null manager: return.

- **Site:** in DC0's function 0x00EAE270, 90 bytes, at its start; original `53 8B D9 57 8B BB 4C 06 00 00`; patch: E9 <rel32 to sp_eae270_guard_entry> + 5 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall(1 arg), ret 4, function entry.
- **What it must preserve:** Replays the 10-byte prologue; null this -> ret 4. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00F2CC00 (same teardown as SP_F2CC2D, ecx = [esi+0x3DC])
- **Why it exists:** root cause **data**: As SP_F2CC2D.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push ebx ; mov ebx, ecx ; push edi ; mov edi, dword ptr [ebx + 0x64c]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence low.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5717`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_eae270_guard`.

<a id="lf-vo-sp_74d885_guard"></a>

### `lf.vo.sp_74d885_guard`: 0x0074D885 (guard)

**What it is.** UI string getter on a null [x+0x20] (eax = [x+0x20]+0x90 < 0x10000).

- **Site:** in DC0's function 0x0074D860 (spec_HUD_s_root), 96 bytes, +0x25; original `8B 58 04 8B 28`; patch: E9 <rel32 to sp_74d885_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** stdcall-like (out EaString), ret 4; mid-function.
- **What it must preserve:** EXIT 0x0074D8B7 is the epilogue; out already zeroed. yes.
- **Callers and reach:** 0 callers per DC0; none in DC0 (function named by spec as HUD root accessor, found by orphan scan)
- **Why it exists:** root cause **data**.
- **The fix that would retire it:** BFBC1 HUD SWF / APT port: send BFBC2's ready fscommand and supply the HUD config assets (nam_hudConfig etc., an open defect in docs/eras/bfbc1.md)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ebx, dword ptr [eax + 4] ; mov ebp, dword ptr [eax]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Returns an EaString with a null buffer (see SP_45AE5D): consumers may fault later.
- **How it is verified:** Live.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5728`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_74d885_guard`.

<a id="lf-vo-sp_fa8a4e_guard"></a>

### `lf.vo.sp_fa8a4e_guard`: 0x00FA8A4E (guard)

**What it is.** Null HUD element chain [[esp+0x3C]]->+0x7C: skip the element block.

- **Site:** in DC0's function 0x00FA8390, 2350 bytes, +0x6BE; original `8B 00 8B 40 7C`; patch: E9 <rel32 to sp_fa8a4e_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in Flash HUD update 0x00FA8390.
- **What it must preserve:** SKIP 0x00FA8AFA is the engine's je target from the same depth. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00FA8D80
- **Why it exists:** root cause **data**.
- **The fix that would retire it:** BFBC1 HUD SWF / APT port: send BFBC2's ready fscommand and supply the HUD config assets (nam_hudConfig etc., an open defect in docs/eras/bfbc1.md)
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [eax] ; mov eax, dword ptr [eax + 0x7c]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5739`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_fa8a4e_guard`.

<a id="lf-vo-sp_448fb3_guard"></a>

### `lf.vo.sp_448fb3_guard`: 0x00448FB3 (guard)

**What it is.** Rejects a resource whose vtable / method is outside the exe.

- **Site:** in DC0's function 0x00448F30, 250 bytes, +0x83; original `8B 16 8B 42 0C`; patch: E9 <rel32 to sp_448fb3_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in resource resolve 0x00448F30 (esi = resource).
- **What it must preserve:** CONT replays both loads; EXIT 0x00449005 is past the engine's failure label 0x00449001.
- **Callers and reach:** 5 callers per DC0; 5 callers 0x00449450, 0x004495E0, 0x00459180, 0x00464EC0 ...
- **Why it exists:** root cause **unknown**.
- **The fix that would retire it:** identify the BFBC1 resource name / reference that reaches the resource manager bad (log the caller once); likely a converted field typed as a pointer or a reference to one of the 3 classes BFBC2Game.exe lacks
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [esi] ; mov eax, dword ptr [edx + 0xc]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - EXIT skips `or byte [esi+0x25], 0x10` at 0x00449001, which every engine failure path sets: the resource is never marked resolved and is retried on every call.
  - Hard-coded image ranges (vtable 0x01400000-0x01800000, code 0x00401000-0x01400000): true for this exe (.rdata 0x01405000-0x014EF10F) but rejects any object whose vtable lives outside it.
- **How it is verified:** Static: 0x00448FD3 / 0x00448FF1 both jump to 0x00449001.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence medium.
- **Status (HK1b):** fixed (HK1b).
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: a resource with a bad vtable leaves through the engine's failure label 0x449001 (marked resolved, not retried); no resource leaves past it (0x449005); the image ranges are gone: the resource and its vtable are checked by the large-address-aware rule and the readable check.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5750`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_448fb3_guard`.

<a id="lf-vo-sp_4b869c_guard"></a>

### `lf.vo.sp_4b869c_guard`: 0x004B869C (guard)

**What it is.** Lookup returned null: return null from the load.

- **Site:** in DC0's function 0x004B85C0, 682 bytes, +0xDC; original `8A 46 24 0F B6 C8`; patch: E9 <rel32 to sp_4b869c_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in resource-manager load 0x004B85C0 (thiscall, frame 0x414, ret 0x10); esi = 0x00449210 result.
- **What it must preserve:** No: SKIP 0x004B885B is past the thread-local depth decrement.
- **Callers and reach:** 0 callers per DC0; none in DC0 (virtual, orphan scan)
- **Why it exists:** root cause **data**: A BFBC1 resource name that resolves to nothing.
- **The fix that would retire it:** missing BFBC1 resources / names (see bundle and router defects in docs/eras/bfbc1.md)
- **A better hook:** Same site, but run the decrement (TlsSetValue(idx, TlsGetValue(idx)-1), idx at 0x0154C474) before the epilogue.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov al, byte ptr [esi + 0x24] ; movzx ecx, al; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The function adds 1 to a TLS counter at entry (0x004B85C6-0x004B85E5) and subtracts it at 0x004B86D9-0x004B86F2 before 0x004B884B; SKIP 0x004B885B jumps past the subtract, so every hit leaks +1 on this thread's load-depth counter for the rest of the session.
- **How it is verified:** Static: disassembly 0x004B85C0-0x004B8867.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1b):** fixed (HK1b).
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the reject path undoes the thread's load depth (TlsGetValue / TlsSetValue on [0x154C474], as 0x4B86D9 - 0x4B86F2 does) before it leaves through 0x4B885B.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5761`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_4b869c_guard`.

<a id="lf-vo-sp_449871_guard"></a>

### `lf.vo.sp_449871_guard`: 0x00449871 (guard)

**What it is.** Factory returned no resource: leave the proxy empty (the state 0x0043D5A0 recognises).

- **Site:** in DC0's function 0x00449810, 141 bytes, +0x61; original `89 46 04 8B 10`; patch: E9 <rel32 to sp_449871_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in ResourceProxy load (saved ebx/esi/edi, ret 0x14).
- **What it must preserve:** Fallback stores the engine's null-proxy sentinel 0x014F267C and replays the epilogue. yes.
- **Callers and reach:** 5 callers per DC0; 5 callers 0x004594F0, 0x00459530, 0x004655D0, 0x00465610 ...
- **Why it exists:** root cause **data**: Missing BFBC1 resource; the engine assumes the factory never fails.
- **The fix that would retire it:** missing BFBC1 resources
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov dword ptr [esi + 4], eax ; mov edx, dword ptr [eax]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: 0x0043D5A6 compares the same sentinel.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5772`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_449871_guard`.

<a id="lf-vo-sp_487bc0_guard"></a>

### `lf.vo.sp_487bc0_guard`: 0x00487BC0 (guard)

**What it is.** Null subscriber [ebp+0x1C]: stop the walk.

- **Site:** in DC0's function 0x00487B70, 418 bytes, +0x50; original `8B 7D 1C 8D 57 10`; patch: E9 <rel32 to sp_487bc0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function unsubscribe walk over a tree in 0x00487B70 (ebp node).
- **What it must preserve:** SKIP 0x00487CA3 is the loop exit at the right depth.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x004905F0, 0x00490680
- **Why it exists:** root cause **unknown**: A subscription node without its subscriber.
- **A better hook:** Skip to 0x00487C55 (successor computation) so the walk continues.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edi, dword ptr [ebp + 0x1c] ; lea edx, [edi + 0x10]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Stops at the first null subscriber, leaving every later subscription registered (dangling callbacks after the owner dies).
- **How it is verified:** Static: loop structure 0x00487BC0-0x00487C9D.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence medium.
- **Status (HK1b):** fixed (HK1b).
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: a null subscriber is passed over: the walk goes on at the tree successor 0x487C55 instead of ending at 0x487CA3.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5783`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_487bc0_guard`.

<a id="lf-vo-sp_43d5c5_guard"></a>

### `lf.vo.sp_43d5c5_guard`: 0x0043D5C5 (guard)

**What it is.** Proxy whose resource is null (not the sentinel): skip the release vcall.

- **Site:** in DC0's function 0x0043D5A0, 58 bytes, +0x25; original `8B 4E 04 8B 01`; patch: E9 <rel32 to sp_43d5c5_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in ResourceProxy::release (thiscall, ret 4).
- **What it must preserve:** SKIP 0x0043D5CF stores the sentinel and returns. yes.
- **Callers and reach:** 350 callers per DC0; 350 callers
- **Why it exists:** root cause **data**: Proxies left null by a failed load path.
- **The fix that would retire it:** missing BFBC1 resources
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [esi + 4] ; mov eax, dword ptr [ecx]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - On a 350-caller helper, but the test is a single compare on the path that would fault anyway.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5794`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_43d5c5_guard`.

<a id="lf-vo-sp_508220_guard"></a>

### `lf.vo.sp_508220_guard`: 0x00508220 (guard)

**What it is.** Case-insensitive compare on bad pointers.

- **Site:** in DC0's function 0x00508220, 89 bytes, at its start; original `8B 54 24 08 56`; patch: E9 <rel32 to sp_508220_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl stricmp(a, b), function entry.
- **What it must preserve:** Replays mov edx,[esp+8]; push esi; returns -1 / 1 for a bad a / b. yes.
- **Callers and reach:** 146 callers per DC0; 146 callers
- **Why it exists:** root cause **unknown**: Some caller passes a bad string (commit b69dc20).
- **A better hook:** Log the caller once and guard it.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [esp + 8] ; push esi; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Blanket guard on a 146-caller string compare.
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits. This is a hot path.
- **How it is verified:** Live: caller logging.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added b69dc20 2026-11-26 Guard hkpWorld::removeEntity (0x00CB22B0) and stricmp (0x00508220) against bad pointers; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5805`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_508220_guard`.

<a id="lf-vo-sp_6ca0b0_guard"></a>

### `lf.vo.sp_6ca0b0_guard`: 0x006CA0B0 (guard)

**What it is.** Null soldier data [esi+0x80]: return.

- **Site:** in DC0's function 0x006CA0A0, 76 bytes, +0x10; original `83 78 1C 00 74 34`; patch: E9 <rel32 to sp_6ca0b0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in thiscall 0x006CA0A0 (saved esi, plain ret).
- **What it must preserve:** Relative je re-implemented (both cases -> 0x006CA0EA, the original target). yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x008BF720
- **Why it exists:** root cause **data**: As SP_6C9E40.
- **The fix that would retire it:** BFBC1 kit and weapon conversion (5 kits onto BFBC2's 4): every soldier's weapon slot table needs a weapon in slot 0
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp dword ptr [eax + 0x1c], 0 ; je 0x6ca0ea; relative branch in replaced bytes: 006CA0B4 je 0x6ca0ea (entry never runs the trampoline; re-implemented); Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 5bc0576 2026-11-26 Keep BFBC1 SP loopback alive past ghost packet desync and guard live-sim null derefs; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5816`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_6ca0b0_guard`.

<a id="lf-vo-sp_af8560_guard"></a>

### `lf.vo.sp_af8560_guard`: 0x00AF8560 (guard)

**What it is.** Physics float getter on a null body [+0x44] / [+0x48].

- **Site:** in DC0's function 0x00AF8560, 133 bytes, at its start; original `83 EC 08 53 56 8B F1`; patch: E9 <rel32 to sp_af8560_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall float getter, plain ret, function entry.
- **What it must preserve:** Replays the prologue; null paths return 0.0 in st(0). yes.
- **Callers and reach:** 0 callers per DC0; none in DC0 (virtual)
- **Why it exists:** root cause **data**: Physics component without its bodies.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: sub esp, 8 ; push ebx ; push esi ; mov esi, ecx; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static: function ends 0x00AF85E4 ret.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 5bc0576 2026-11-26 Keep BFBC1 SP loopback alive past ghost packet desync and guard live-sim null derefs; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5827`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_af8560_guard`.

<a id="lf-vo-sp_40a3c0_guard"></a>

### `lf.vo.sp_40a3c0_guard`: 0x0040A3C0 (guard)

**What it is.** Skips freeing a pool pointer that is unmapped (ASCII bytes used as a pointer).

- **Site:** in DC0's function 0x0040A3C0, 80 bytes, at its start; original `8B 51 04 F6 C2 02`; patch: E9 <rel32 to sp_40a3c0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** thiscall pool_free(p), ret 4, function entry.
- **What it must preserve:** Replays mov edx,[ecx+4]; test dl,2 so the jne at CONT sees the flags; saves ecx. yes.
- **Callers and reach:** 18 callers per DC0; 18 callers 0x0044BAC0, 0x0045B740, 0x004905F0, 0x00490760 ...
- **Why it exists:** root cause **data**: String bytes freed as a pointer: a converted field interpreted with the wrong type.
- **The fix that would retire it:** find the structure (log the caller) and fix its conversion
- **A better hook:** Log the caller once and guard / fix that one.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [ecx + 4] ; test dl, 2; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Calls IsBadReadPtr/IsBadWritePtr for every pointer at or above 0x60000000, which in this LAA process is ordinary heap: slow, and it swallows guard-page hits. Runs on every pool free of such pointers.
  - No logging.
- **How it is verified:** Live.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 9b5e489 2026-11-26 Fix SvSoldier NULL-weapon ghost bitstream desync + post-snapshot guards (268/268); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5838`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_40a3c0_guard`.

<a id="lf-vo-sp_f67ad6_guard"></a>

### `lf.vo.sp_f67ad6_guard`: 0x00F67AD6 (guard)

**What it is.** Null anim graph node: leave its output slot null and continue.

- **Site:** in DC0's function 0x00F67A50, 241 bytes, +0x86; original `8B 0C B2 8B 01`; patch: E9 <rel32 to sp_f67ad6_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function loop in 0x00F67A50 (ebx this, edi = this+0x20 output vector, esi index).
- **What it must preserve:** Fallback stores 0 in the output slot [[edi]+esi*4] (the vector was resized to the node count at 0x00F67A8B) and does sub esp,0xC to balance the add esp,0xC at SKIP 0x00F67B2C. yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x00F67B50, 0x00F67BA0
- **Why it exists:** root cause **data**: Anim graph with null nodes.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [edx + esi*4] ; mov eax, dword ptr [ecx]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 9b5e489 2026-11-26 Fix SvSoldier NULL-weapon ghost bitstream desync + post-snapshot guards (268/268); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5849`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f67ad6_guard`.

<a id="lf-vo-sp_aec8c0_guard"></a>

### `lf.vo.sp_aec8c0_guard`: 0x00AEC8C0 (guard)

**What it is.** Physics query with a null object or null [arg2+0xC8]: return false.

- **Site:** in DC0's function 0x00AEC8C0, 838 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to sp_aec8c0_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl bool, aligned frame, function entry.
- **What it must preserve:** Replays the prologue; bad arg2 returns 0. yes.
- **Callers and reach:** 3 callers per DC0; 3 callers 0x008989E0, 0x00AECC10, 0x00AECC50
- **Why it exists:** root cause **data**: Entity without physics.
- **The fix that would retire it:** Havok 4.6.1 -> 5.5.0 packfile upgrade (221 of 226 converted per docs/eras/bfbc1.md) and the physics-data references of converted entities: no entity may reach the game with a null rigid body / shape / material reference
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: push ebp ; mov ebp, esp ; and esp, 0xfffffff0; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 9b5e489 2026-11-26 Fix SvSoldier NULL-weapon ghost bitstream desync + post-snapshot guards (268/268); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5860`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_aec8c0_guard`.

<a id="lf-vo-sp_4b86b3_guard"></a>

### `lf.vo.sp_4b86b3_guard`: 0x004B86B3 (guard)

**What it is.** Bounds the synchronous-load wait to 15 SleepEx(1, TRUE) calls (0x00509140).

- **Site:** in DC0's function 0x004B85C0, 682 bytes, +0xF3; original `80 7C 24 15 00 74 0D`; patch: E9 <rel32 to sp_4b86b3_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function spin-wait in 0x004B85C0 (esi resource, [esp+0x15] = wait flag).
- **What it must preserve:** Relative je re-implemented (-> DONE 0x004B86C7, original target); ebx saved; esi kept across SleepEx. Mechanically yes.
- **Callers and reach:** 0 callers per DC0; none in DC0 (virtual, orphan scan)
- **Why it exists:** root cause **data**: A missing / failed BFBC1 resource never sets the loaded bit [esi+0x25]&4.
- **The fix that would retire it:** missing BFBC1 resources
- **A better hook:** Same site, but bound by time (seconds, not 15 ms) and only give up when the resource is failed / has no pending request; log the name.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp byte ptr [esp + 0x15], 0 ; je 0x4b86c7; relative branch in replaced bytes: 004B86B8 je 0x4b86c7 (entry never runs the trampoline; re-implemented); Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Every synchronous load in BFBC1 mode now waits at most about 15-235 ms (15 x SleepEx(1)); a slow legitimate load is returned unloaded: DONE sees the bit clear and skips the 0x00448F30 resolve, so callers get an unresolved resource as if it were loaded (a plausible source of later null-deref guards).
  - No logging of the timed-out resource.
- **How it is verified:** Static: 0x00509140 = SleepEx(1,1). Live: log timeouts on a cold-cache BFBC1 load.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1b):** fixed (HK1b).
- **History:** added 69498fc 2026-11-26 Unblock ResourceManager spin-wait & UIIngame Flash-ready fallback so BFBC1 SP enters live gameplay (272/272); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the wait is bounded at 1000 yields (0x509140 = SleepEx(1, 1)) instead of 15, and a time-out is counted.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5871`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_4b86b3_guard`.

<a id="lf-vo-sp_f632db_guard"></a>

### `lf.vo.sp_f632db_guard`: 0x00F632DB (guard)

**What it is.** ANT asset without its data: return null.

- **Site:** in DC0's function 0x00F632C0, 358 bytes, +0x1B; original `8B 08 8B 49 08`; patch: E9 <rel32 to sp_f632db_guard_entry>.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in 0x00F632C0 (sub esp,0x1C; saved esi/edi; plain ret).
- **What it must preserve:** Fallback replays the epilogue (0x00F6341E-0x00F63425) returning 0. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00F69030
- **Why it exists:** root cause **data**: ANT asset with a null resource.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov ecx, dword ptr [eax] ; mov ecx, dword ptr [ecx + 8]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - The one caller must accept null; not verified.
- **How it is verified:** Check 0x00F69030 handles a null return.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 69498fc 2026-11-26 Unblock ResourceManager spin-wait & UIIngame Flash-ready fallback so BFBC1 SP enters live gameplay (272/272); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5882`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f632db_guard`.

<a id="lf-vo-sp_f69b84_guard"></a>

### `lf.vo.sp_f69b84_guard`: 0x00F69B84 (guard)

**What it is.** Null ANT entry or its data: skip it.

- **Site:** in DC0's function 0x00F69B10, 601 bytes, +0x74; original `8B 04 87 8B 48 08`; patch: E9 <rel32 to sp_f69b84_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function loop in 0x00F69B10.
- **What it must preserve:** SKIP 0x00F69BD9 is the outer-loop increment; edi reloaded there. yes.
- **Callers and reach:** 4 callers per DC0; 4 callers 0x00F6A9D0, 0x00F6AA20, 0x00F6AC50, 0x00F6AE70
- **Why it exists:** root cause **data**: As SP_F67AD6.
- **The fix that would retire it:** BFBC1 ANT animation conversion (xenolith -> suite): every animation asset the soldier / vehicle anim controllers reference must be emitted or remapped to a BFBC2 asset; refuse the build on an unresolved anim reference, then retire the anim guard chain
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [edi + eax*4] ; mov ecx, dword ptr [eax + 8]; Added while bringing up BFBC1 SP_01_GreenAcres (commit message); the code path is generic, so it also runs for BFBC1 Gold Rush maps: not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 69498fc 2026-11-26 Unblock ResourceManager spin-wait & UIIngame Flash-ready fallback so BFBC1 SP enters live gameplay (272/272); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5893`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_f69b84_guard`.

<a id="lf-vo-sp_95666e_guard"></a>

### `lf.vo.sp_95666e_guard`: 0x0095666E (guard)

**What it is.** If UIIngame never reports ready, marks it ready once the frame counter [esi+0xC3EB4] has fallen 120 below 1,000,000.

- **Site:** in DC0's function 0x00956650, 1043 bytes, +0x1E; original `80 B8 BC 72 02 00 00`; patch: E9 <rel32 to sp_95666e_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in UIManager update 0x00956650 (esi UIManager, eax UIIngame).
- **What it must preserve:** The je that follows the 7 replaced bytes is re-implemented (READY 0x00956677 = fall-through past it, WAIT 0x0095668C = its target). yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x00959900
- **Why it exists:** root cause **data**.
- **The fix that would retire it:** BFBC1 HUD SWF / APT port: send BFBC2's ready fscommand and supply the HUD config assets (nam_hudConfig etc., an open defect in docs/eras/bfbc1.md)
- **A better hook:** Count frames in the guard itself (or only act when the counter started at 0xF4240).
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp byte ptr [eax + 0x272bc], 0; SP scope: no (UIIngame is used by SP and MP); found on SP_01.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Assumes the counter started at 0xF4240 (set at 0x00956939); 0x009567F2 sets it to 4, and on that path the guard forces the ready byte on the first frame.
  - Writes UIIngame's ready byte permanently, so a later real ready signal is indistinguishable.
- **How it is verified:** Static: writes of [esi+0xC3EB4] at 0x00956451, 0x00956682, 0x009567F2, 0x00956939, 0x0095697D.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 69498fc 2026-11-26 Unblock ResourceManager spin-wait & UIIngame Flash-ready fallback so BFBC1 SP enters live gameplay (272/272); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5904`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_95666e_guard`.

<a id="lf-vo-sp_e6a710_guard"></a>

### `lf.vo.sp_e6a710_guard`: 0x00E6A710 (guard)

**What it is.** AI object with null [edi+0x90]: skip its unregister call.

- **Site:** in DC0's function 0x00E6A6E0, 228 bytes, +0x30; original `8B 51 18 8B 0D 60 42 89 01`; patch: E9 <rel32 to sp_e6a710_guard_entry> + 4 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in AI 0x00E6A6E0; replaced bytes include an absolute load of 0x01894260 (not relative).
- **What it must preserve:** SKIP 0x00E6A721 skips three pushes and a callee-cleanup call. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x005AB6C0
- **Why it exists:** root cause **data**: SP AI object without its component.
- **The fix that would retire it:** BFBC1 SP AI data conversion
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [ecx + 0x18] ; mov ecx, dword ptr [0x1894260]; SP scope: likely SP-mission-only in practice (AI; BFBC1 MP bots are still open).; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5915`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_e6a710_guard`.

<a id="lf-vo-sp_4495e0_guard"></a>

### `lf.vo.sp_4495e0_guard`: 0x004495E0 (guard)

**What it is.** Skips resolving a resource whose [+0x10] pointer is bad.

- **Site:** in DC0's function 0x004495E0, 32 bytes, at its start; original `8B 44 24 04 8B 40 10`; patch: E9 <rel32 to sp_4495e0_guard_entry> + 2 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** cdecl bool(resource, ctx), function entry; callback (DC0 orphan, 0 callers).
- **What it must preserve:** Replays both loads; bad paths return 1 like the function's own null path. Mechanically yes.
- **Callers and reach:** 0 callers per DC0; none in DC0 (pointer-called)
- **Why it exists:** root cause **unknown**.
- **The fix that would retire it:** identify the BFBC1 resource name / reference that reaches the resource manager bad (log the caller once); likely a converted field typed as a pointer or a reference to one of the 3 classes BFBC2Game.exe lacks
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov eax, dword ptr [esp + 4] ; mov eax, dword ptr [eax + 0x10]; Imported in the initial workspace commit 68d3323 (2026-11-26, already named SP_); generic code path, not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Addresses below 0x00400000 are valid here (main-thread stack and early Win32 heaps sit there per OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md 4.1); the guard treats them as bad.
  - The process is large-address-aware (host linked /LARGEADDRESSAWARE, frostbite.bin characteristics 0x123), so heap pointers at or above 0x7FFF0000 are valid; the cap rejects them.
  - A valid resource rejected here is never resolved (0x00448F30 skipped).
- **How it is verified:** Live: log rejected values.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5926`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_4495e0_guard`.

<a id="lf-vo-sp_9c4055_guard"></a>

### `lf.vo.sp_9c4055_guard`: 0x009C4058 (guard)

**What it is.** Null outer node: leave the loop.

- **Site:** in DC0's function 0x009C3F60, 1314 bytes, +0xF8; original `8B 7B 10 39 79 F8`; patch: E9 <rel32 to sp_9c4055_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function nested loop in 0x009C3F60 (ebx outer tree node, [esp+0x10] = this); const name says 0x9C4055, address is 0x009C4058.
- **What it must preserve:** Re-does mov/cmp so the jne at CONT sees its flags; the back-edge 0x009C407F re-enters the guard; fallback restores esi=this as 0x009C40B6 does and exits at 0x009C40C8, the engine's empty-tree exit. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x009C8120
- **Why it exists:** root cause **unknown**: Tree iterator produced a null node.
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edi, dword ptr [ebx + 0x10] ; cmp dword ptr [ecx - 8], edi; Imported in the initial workspace commit 68d3323 (2026-11-26, already named SP_); generic code path, not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - Name / address mismatch (SP_9C4055_GUARD = 0x009C4058).
  - The engine's unguarded not-found case (esi=0 read at 0x009C4085) remains.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5937`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_9c4055_guard`.

<a id="lf-vo-sp_4493a3_guard"></a>

### `lf.vo.sp_4493a3_guard`: 0x004493A3 (guard)

**What it is.** Null node esi in the walk.

- **Site:** in DC0's function 0x00449350, 245 bytes, +0x53; original `83 7E 10 00 8B CE`; patch: E9 <rel32 to sp_4493a3_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function tree walk in 0x00449350 (esi node, edi container, ret 0xC).
- **What it must preserve:** No: SKIP 0x004493D6 calls the iterator with an unset ecx.
- **Callers and reach:** 3 callers per DC0; 3 callers 0x00496850, 0x0049CED0, 0x004B6530
- **Why it exists:** root cause **unknown**: Iterator produced a null node (tree corruption).
- **A better hook:** Jump to 0x004493E2 (loop exit, which unlocks via 0x00508EA0).
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: cmp dword ptr [esi + 0x10], 0 ; mov ecx, esi; Imported in the initial workspace commit 68d3323 (2026-11-26, already named SP_); generic code path, not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - SKIP 0x004493D6 runs call 0x004BCB90 (tree successor, thiscall on ecx) but the guard sets ecx=esi only on the good path; on the bad path ecx is whatever the callback at 0x00449399 left, so the successor walks a garbage pointer. With esi null there is no successor anyway.
- **How it is verified:** Static: 0x004BCB90 reads [ecx+8] first.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1b):** fixed (HK1b).
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: a bad node ends the walk at its exit 0x4493E2 (the lock release) instead of calling the successor 0x4BCB90 with an unset ecx.
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5948`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_4493a3_guard`.

<a id="lf-vo-sp_list_null_guard"></a>

### `lf.vo.sp_list_null_guard`: 0x005A8A34 (guard)

**What it is.** Null entry in an object list: skip it.

- **Site:** in DC0's function 0x005A89F0, 198 bytes, +0x44; original `8B 16 8B 44 24 14`; patch: E9 <rel32 to sp_list_null_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function loop in 0x005A89F0.
- **What it must preserve:** Replays both loads; SKIP 0x005A8A67 is the loop increment; the back-edge re-enters the guard. yes.
- **Callers and reach:** 1 callers per DC0; 1 caller 0x005AF5F0
- **Why it exists:** root cause **data**: Object list (from 0x013A5660) with null entries.
- **The fix that would retire it:** BFBC1 level / entity list conversion: no null list entries
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced: mov edx, dword ptr [esi] ; mov eax, dword ptr [esp + 0x14]; Imported in the initial workspace commit 68d3323 (2026-11-26, already named SP_); generic code path, not SP-mission-only.; OPFOR C++ has no guard at this address.
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:** none.
- **How it is verified:** Static.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5959`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_list_null_guard`.

<a id="lf-vo-sp_level_walk_guard"></a>

### `lf.vo.sp_level_walk_guard`: 0x006EFF8A (guard)

**What it is.** Null LevelData.Objects entry: skip it in the checksum.

- **Site:** in DC0's function 0x006EFBC0 (Md5Buffer_checksum_over_LevelData_Objects), 1450 bytes, +0x3CA; original `8B 46 10 2B 46 0C`; patch: E9 <rel32 to sp_level_walk_guard_entry> + 1 x 90.
- **Gate:** era: bfbc1 (levelfix::install(initial_mode) at host boot, main.rs:371; after `if !is_bfbc1 { return }` in vo.rs:4359; no other condition) (era `bfbc1`).
- **Convention:** mid-function in the level checksum 0x006EFBC0 (esi = current LevelData Objects entry).
- **What it must preserve:** SKIP 0x006F010D is the engine's own not-a-placement path (0x006F001B, 0x006F00A2). yes.
- **Callers and reach:** 2 callers per DC0; 2 callers 0x00567DF0, 0x00829B00
- **Why it exists:** root cause **data**: LevelData.Objects item that is null or names no instance (LEVEL-OBJ-2).
- **The fix that would retire it:** Run DbxEdit check (LEVEL-OBJ-2, rust/bc2-formats/src/dbxedit/check.rs:317-343) on every converted BFBC1 level and fix the converter until it passes
- **Evidence:** spec rules LEVEL-OBJ-2 (`<suite>/spec/model/level.md`), LOAD-CSUM-1 (`<suite>/spec/engine/loading.md`), LOAD-CSUM-2 (`<suite>/spec/engine/loading.md`), REF-DEL-2 (`<suite>/spec/model/references.md`); replaced: mov eax, dword ptr [esi + 0x10] ; sub eax, dword ptr [esi + 0xc]; Imported in the initial workspace commit 68d3323 (2026-11-26, already named SP_); generic code path, not SP-mission-only.; OPFOR C++ has no guard at this address (levelfix.cpp:513-521 only logs crashes at the sibling 0x006EFCA4).
- **OPFOR:** absent (no OPFOR C++ guard at this address)
- **Risks and defects found by HK0:**
  - A skipped entry changes the level checksum; both ends run the same exe so offline play agrees.
- **How it is verified:** Run DbxEdit check over the BFBC1 levels.; HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/vo.rs:5970`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_vo.toml`, id `lf.vo.sp_level_walk_guard`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/levelfix_vo.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/exedb/README.md` (addresses only are quoted here).
