# OPFOR's sites battlefield-opfor lacks

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 55 sites: 46 dev-only, 8 port, 1 superseded.

Project OPFOR BFBC2's module (`opfor:src/dll/*.cpp`, the reference implementation; the suite's MOD-* rules) patches
sites the host does not. HK0 compared them by address with the host's sites and checked each against the exe and
DC0. 8 should be ported, 46 are dev-only probes (OPFOR's `[debug] probes=1` table and its navgen / navquery /
navsample tools), 1 is superseded (OPFOR's 21-signature all-or-nothing check: the host checks every site's bytes; a
whole-file hash of frostbite.bin would be better than either).

**To port (HK0's order):** the pad update 0x7CC4A0 (redirect its one call at 0x7D2504 instead of a prologue detour),
the stick scale setters 0x7CC820 / 0x7CC840 (virtual: slots 0x142F464 / 0x142F468, not prologue detours), the key
names 0x59F6C0 / 0x758800, the level catalogue's digit rule 0x95178F (every WW2 level's browser row shows no map
today), the shared CONQUEST key 0x956C2F, and the Offline Matches builder 0x9421F0 (better: answer `multiplayerMaps`
in the host's existing 0x76EC30 getter hook, no new hook).

**The rows MV0 saw as different**, re-read: the licence detour 0x8527D0 is worse than MV0 said (it grants
everything, see [persistence.md](persistence.md)); the start queue 0x951E00 is ported (MV0 is stale) but its per-level
licence decision is still a TODO; 0x75FCC9 / 0x75FE35 are OPFOR's bytes but ungated; the era setter dropped OPFOR's
return-address check; the parser, the transport and the scoring minimum keep OPFOR's effect; the voice-over walk and
texture-binding guards now install in every era, as OPFOR's do.

## Hooks DC0 shows we need but do not have

- **XInput console pad (0x7CC4A0 call at 0x7D2504) + joystick-scale vtable slots 0x142F464 / 0x142F468** :  Round: 1.
- **Pad key names in HUD prompts: 0x59F6C0, 0x758800** :  Round: 2.
- **Offline Matches records: handle 'multiplayerMaps' inside bfo's existing 0x76EC30 detour (era filter + Onslaught records)** :  Round: 2.
- **Catalogue base-name redirect 0x95178F (digitless WW2 level names)** :  Round: 1.
- **Row mode-name redirect 0x956C2F (Coral Sea Air Superiority shares CONQUEST)** :  Round: 2.

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`opfor.input.pad_update`](#opfor-input-pad_update) | 0x007CC4A0 | detour | all | **port** | 0 |
| [`opfor.input.set_joy_yaw`](#opfor-input-set_joy_yaw) | 0x007CC820 | detour | all | **port** | 0 |
| [`opfor.input.set_joy_pitch`](#opfor-input-set_joy_pitch) | 0x007CC840 | detour | all | **port** | 1 |
| [`opfor.input.concept_key_name`](#opfor-input-concept_key_name) | 0x0059F6C0 | detour | all | **port** | 1 |
| [`opfor.input.bindings_key_name`](#opfor-input-bindings_key_name) | 0x00758800 | detour | all | **port** | 0 |
| [`opfor.era-menus.build_mp_maps`](#opfor-era-menus-build_mp_maps) | 0x009421F0 | detour | all | **port** | 0 |
| [`opfor.era-menus.catalog_base_call`](#opfor-era-menus-catalog_base_call) | 0x0095178F | call_redirect | all | **port** | 0 |
| [`opfor.era-menus.row_mode_name_call`](#opfor-era-menus-row_mode_name_call) | 0x00956C2F | call_redirect | all | **port** | 0 |
| [`opfor.probes.icon_lookup`](#opfor-probes-icon_lookup) | 0x00F88510 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.icon_set_load`](#opfor-probes-icon_set_load) | 0x00F9C9E0 | probe | dev | **dev-only** | 1 |
| [`opfor.probes.ky_file_open`](#opfor-probes-ky_file_open) | 0x00EAA920 | detour | dev | **dev-only** | 0 |
| [`opfor.probes.ky_file_write`](#opfor-probes-ky_file_write) | 0x00E955D0 | detour | dev | **dev-only** | 1 |
| [`opfor.probes.ky_max_worlds`](#opfor-probes-ky_max_worlds) | 0x00F025EF | byte_patch | dev | **dev-only** | 0 |
| [`opfor.probes.ky_autoseed_slot7`](#opfor-probes-ky_autoseed_slot7) | 0x014A83A8 | vtable_slot | dev | **dev-only** | 1 |
| [`opfor.probes.ky_logger_global`](#opfor-probes-ky_logger_global) | 0x018947D4 | data_write | dev | **dev-only** | 0 |
| [`opfor.probes.nav_add_hit`](#opfor-probes-nav_add_hit) | 0x00B0D370 | detour | dev | **dev-only** | 0 |
| [`opfor.userdata.trace_imports`](#opfor-userdata-trace_imports) | host code (no exe address) | iat | all | **dev-only** | 0 |
| [`opfor.host-core.signatures`](#opfor-host-core-signatures) | host code (no exe address) | guard | all | **superseded** | 0 |
| [`opfor.probes.hostgamemessage_ctor_consumer_posted_host_msg_0x13`](#opfor-probes-hostgamemessage_ctor_consumer_posted_host_msg_0x13) | 0x00918D70 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.session_onmessage_arg1_type`](#opfor-probes-session_onmessage_arg1_type) | 0x0056A890 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.session_updatestate_arg1_state`](#opfor-probes-session_updatestate_arg1_state) | 0x0056A6D0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.session_setstate_arg1_new_state`](#opfor-probes-session_setstate_arg1_new_state) | 0x00557150 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.session_startlocalsession`](#opfor-probes-session_startlocalsession) | 0x00565450 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.gm_onjoinrequest`](#opfor-probes-gm_onjoinrequest) | 0x00DBC440 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.gm_player_dropped_not_approved`](#opfor-probes-gm_player_dropped_not_approved) | 0x00DBA466 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.gm_player_dropped_ticket_mismatch`](#opfor-probes-gm_player_dropped_ticket_mismatch) | 0x00DBA4DE | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ui_cmd_generic`](#opfor-probes-ui_cmd_generic) | 0x00753540 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ui_cmd_lookup`](#opfor-probes-ui_cmd_lookup) | 0x00929C40 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.stats_get`](#opfor-probes-stats_get) | 0x007D6BF0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.stats_set`](#opfor-probes-stats_set) | 0x007D26C0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_server_level_load`](#opfor-probes-ai_server_level_load) | 0x00574FB0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_init_arg1_difficulty`](#opfor-probes-ai_init_arg1_difficulty) | 0x005B33C0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_path_data_world`](#opfor-probes-ai_path_data_world) | 0x005AF5F0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_kynapse_wait_ready`](#opfor-probes-ai_kynapse_wait_ready) | 0x010074E0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_kynapse_memory_release`](#opfor-probes-ai_kynapse_memory_release) | 0x01046AA0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.quit_flag_writer_a`](#opfor-probes-quit_flag_writer_a) | 0x005418B0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.quit_flag_writer_b`](#opfor-probes-quit_flag_writer_b) | 0x0095E680 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_kynapse_world`](#opfor-probes-ai_kynapse_world) | 0x00F1B980 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_path_end_vs_destination`](#opfor-probes-ai_path_end_vs_destination) | 0x010B1C1E | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_follow_branch`](#opfor-probes-ai_follow_branch) | 0x010B2467 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_path_compute_flat_mode`](#opfor-probes-ai_path_compute_flat_mode) | 0x0107F620 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_kynapse_container_dtor`](#opfor-probes-ai_kynapse_container_dtor) | 0x010A22D0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_gather`](#opfor-probes-ai_node_gather) | 0x0105EEE4 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_candidate`](#opfor-probes-ai_node_candidate) | 0x0105F278 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_accept_no_checks`](#opfor-probes-ai_node_accept_no_checks) | 0x0105F2C8 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_accept_checked`](#opfor-probes-ai_node_accept_checked) | 0x0105F2EE | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_accept_fallback`](#opfor-probes-ai_node_accept_fallback) | 0x0105F335 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_point_query`](#opfor-probes-ai_point_query) | 0x00F093E2 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_point_snap`](#opfor-probes-ai_point_snap) | 0x00F01250 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_point_snap_result`](#opfor-probes-ai_point_snap_result) | 0x00F09680 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_lookup`](#opfor-probes-ai_node_lookup) | 0x01086CE0 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_lookup_cached_id`](#opfor-probes-ai_node_lookup_cached_id) | 0x01086DA3 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_lookup_found`](#opfor-probes-ai_node_lookup_found) | 0x01086E26 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_node_lookup_failed`](#opfor-probes-ai_node_lookup_failed) | 0x01086E32 | probe | dev | **dev-only** | 0 |
| [`opfor.probes.ai_sector_offsets_load`](#opfor-probes-ai_sector_offsets_load) | 0x00F20AD2 | probe | dev | **dev-only** | 0 |

## Trail, site by site

<a id="opfor-input-pad_update"></a>

### `opfor.input.pad_update`: 0x007CC4A0 (detour)

**What it is.** Replaces the game's DirectInput global-pad read (18 button floats, 4 axes, both triggers merged on one axis) with an XInput read in the console layout: analog triggers, radial dead zones, LT tap/hold aim, Y toggle, plus the menu pad. Root of the whole MOD-IN-1 controller feature.

- **Site:** in DC0's function 0x007CC4A0, 633 bytes, at its start; original `55 8B EC 83 E4 F8`; patch: E9 <rel32 to PadUpdateStub> + 1 x 90 (OPFOR InstallHook; trampoline holds push ebp / mov ebp,esp / and esp,-8 + jmp 0x7CC4A6).
- **Gate:** ini [input] xinput_pad=1 (default) and XInput present (era `all`).
- **Convention:** thiscall(ecx = the global DirectInput pad object 0x150A470), no stack args, plain ret.
- **What it must preserve:** ecx and the caller's esi (the player input). OPFOR's naked stub reads [esp] to tell its one caller (return 0x7D2509) and saves esi then, then jumps to a fastcall detour - correct; the copied prologue has no relative branch, so the trampoline is safe
- **Callers and reach:** 1 per DC0 and per an E8 scan of .text: the client input 0x7D2480, call at 0x7D2504 (returns to 0x7D2509)
- **Why it exists:** root cause **engine**: PC build reads pads only through DirectInput profiles chosen by USB id (init 0x7E7D50); XInput is never mapped into the 18-float pad state
- **A better hook:** Redirect the single call at 0x7D2504 (E8 rel32 -> a wrapper) instead of a prologue detour plus return-address test: the wrapper gets the player input in esi directly and no trampoline is needed
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`), INP-PAD-1 (`<suite>/spec/engine/input.md`), INP-MOD-1 (`<suite>/spec/engine/input.md`); DC0: 0x7CC4A0 confirmed, 633 bytes, decompile ok, one caller 0x7D2480 (client input); E8 scan: only 0x7D2504 calls it; XBM0 report: 'First, port MOD-IN-1 (the 0x7CC4A0 replacement)'.
- **OPFOR:** src/dll/input.cpp:61-63 (constants), :930-966 (stub + install); absent in battlefield-opfor
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match; live: XInput pad in an offline match, triggers independent, LT tap/hold
- **Verdict (HK0):** **port**, confidence high.
- **History:** added 2026-10-24 2371633 (OPFOR, Controllers Goal 2); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.input.pad_update`.

<a id="opfor-input-set_joy_yaw"></a>

### `opfor.input.set_joy_yaw`: 0x007CC820 (detour)

**What it is.** Records the game's joystick yaw scale (0.5-1.5) and computes the console sensitivity from Sensitivity3/4 via 0x80D0C0; with an XInput pad the field is held at 1.0 so the sensitivity goes into the aim speeds instead.

- **Site:** in DC0's function 0x007CC820, 17 bytes, at its start; original `F3 0F 10 44 24 04`; patch: E9 <rel32 to SetJoyYawStub> + 1 x 90.
- **Gate:** with the pad hook (same ini) (era `all`).
- **Convention:** thiscall(ecx = player input, 1 float stack arg), ret 4; writes the float to ecx+0xB4.
- **What it must preserve:** ecx, the stack arg; the stub also captures edi (the settings object) when the return address lies in 0x7C4790-0x7C4894. Copied bytes are one movss with no relative operand: trampoline safe
- **Callers and reach:** 0 direct callers per DC0; it is virtual: its address sits in .rdata at 0x142F464 (vtable entry), called from the joystick-settings apply function 0x7C4790 per OPFOR
- **Why it exists:** root cause **engine**: the PC sliders scale the DirectInput stick directly; console aim speeds need the raw value
- **A better hook:** the vtable slot 0x142F464 (a data write, no trampoline) - equivalent; or read +0xB4 after the apply function returns
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`), INP-SET-1 (`<suite>/spec/engine/input.md`); DC0: 0x7CC820 confirmed, 17 bytes, found by orphan, 0 callers; dword reference to 0x7CC820 at 0x142F464 (.rdata).
- **OPFOR:** src/dll/input.cpp:211-262, :968; absent in bfo
- **Risks and defects found by HK0:** none.
- **How it is verified:** static; live: change the in-game stick sensitivity with a pad connected
- **Verdict (HK0):** **port**, confidence high.
- **History:** added 2026-10-24 2371633 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.input.set_joy_yaw`.

<a id="opfor-input-set_joy_pitch"></a>

### `opfor.input.set_joy_pitch`: 0x007CC840 (detour)

**What it is.** Pitch twin of set_joy_yaw (Sensitivity5).

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `F3 0F 10 44 24 04`; patch: E9 <rel32 to SetJoyPitchStub> + 1 x 90.
- **Gate:** with the pad hook (era `all`).
- **Convention:** thiscall(ecx = player input, 1 float), ret 4; writes ecx+0xB8.
- **What it must preserve:** as set_joy_yaw; trampoline safe (movss, no relative operand)
- **Callers and reach:** DC0 has NO function at 0x7CC840 (a gap: the twin of 0x7CC820 was not defined); its address is the next vtable entry 0x142F468
- **Why it exists:** root cause **engine**: as set_joy_yaw
- **A better hook:** vtable slot 0x142F468
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`); dword reference to 0x7CC840 at 0x142F468 (.rdata); capstone: 0x7CC846 movss [ecx+0xB8], xmm0.
- **OPFOR:** src/dll/input.cpp:211, :970; absent in bfo
- **Risks and defects found by HK0:**
  - DC0 does not define a function here; the bytes (movss xmm0,[esp+4] / movss [ecx+0xB8],xmm0) were checked with capstone
- **How it is verified:** static; live as set_joy_yaw
- **Verdict (HK0):** **port**, confidence high.
- **History:** added 2026-10-24 2371633 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.input.set_joy_pitch`.

<a id="opfor-input-concept_key_name"></a>

### `opfor.input.concept_key_name`: 0x0059F6C0 (detour)

**What it is.** While the pad is in use, the interaction prompt ('ENTER' + key) names the concept's pad binding as an Xbox button instead of the keyboard key.

- **Site:** in DC0's function 0x0059F6C0, 478 bytes, at its start; original `83 EC 18 55 56 57`; patch: E9 <rel32 to ConceptKeyNameDetour> + 1 x 90.
- **Gate:** ini [input] prompts=auto\|pad (not pc) (era `all`).
- **Convention:** thiscall(ecx = binding manager 0x1570EF0, string* out, concept id), ret 8.
- **What it must preserve:** ecx, both args; the out string must be constructed when the detour answers itself (OPFOR builds it with 0x4014C0). No relative branch in the copied prologue
- **Callers and reach:** DC0 lists 0 callers; an E8 scan finds 0x779137 and 0x77917E, both inside the HUD getter 0x777B30, which DC0 defines only partly (355 bytes, the interior an orphan 0x777C37) - the interaction-prompt case 0x7790A3
- **Why it exists:** root cause **engine**: PC prompt text prefers mouse, then keyboard, then pad bindings
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`); DC0: 0x59F6C0 confirmed, 478 bytes, callees include 0x59B940 (device key name); E8 scan: 0x779137, 0x77917E.
- **OPFOR:** src/dll/prompts.cpp:53-54, :192; absent in bfo (prompts.rs only switches extern.platform at 0x95B7D4)
- **Risks and defects found by HK0:**
  - DC0's caller table misses both callers (HUD getter under-defined)
- **How it is verified:** live: approach a vehicle with a pad in use; prompt shows the Xbox button
- **Verdict (HK0):** **port**, confidence high.
- **History:** added 2026-10-26 c094e5e (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.input.concept_key_name`.

<a id="opfor-input-bindings_key_name"></a>

### `opfor.input.bindings_key_name`: 0x00758800 (detour)

**What it is.** Hints, the vote hint and SP tooltips take their key text here; with the pad in use the first pad binding is named as an Xbox button.

- **Site:** in DC0's function 0x00758800, 1950 bytes, at its start; original `81 EC B0 00 00 00`; patch: E9 <rel32 to BindingsKeyNameDetour> + 1 x 90.
- **Gate:** ini [input] prompts=auto\|pad (era `all`).
- **Convention:** thiscall(ecx = HUD, string* out, const vector of 8-byte binding entries*), ret 8.
- **What it must preserve:** ecx, both args; one sub esp copied, no relative operand
- **Callers and reach:** 1 per DC0 (0x771A40); the E8 scan finds 5: 0x771B79, 0x771D1D (in 0x771A40), 0x7792BE, 0x7792F8, 0x77A54C (inside the partly defined HUD getter 0x777B30)
- **Why it exists:** root cause **engine**: as concept_key_name
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`); DC0: 0x758800 confirmed, 1950 bytes; E8 scan: five call sites.
- **OPFOR:** src/dll/prompts.cpp:55-56, :194; absent in bfo
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: a hint with a pad in use
- **Verdict (HK0):** **port**, confidence high.
- **History:** added 2026-10-26 c094e5e (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.input.bindings_key_name`.

<a id="opfor-era-menus-build_mp_maps"></a>

### `opfor.era-menus.build_mp_maps`: 0x009421F0 (detour)

**What it is.** Offline Matches / Play Now's mode and map lists: adds an ONSLAUGHT record per Onslaught map and puts Pacific War / Vietnam levels in the right menu mode. The stock builder keeps only records whose MatchmakingModID equals 'BC2' (mod 0) or 'VIETNAM' (mod 1).

- **Site:** in DC0's function 0x009421F0 (spec_multiplayerMaps_builder), 1038 bytes, at its start; original `83 EC 54 55 8B E9`; patch: E9 <rel32 to the builder detour> + 1 x 90.
- **Gate:** always (OPFOR) (era `all`).
- **Convention:** thiscall(ecx = the level catalogue, UiManager+0xC3F34), returns the extern value.
- **What it must preserve:** ecx; OPFOR swaps the catalogue's record vector (+0x38/+0x3C) for a copy with ONSLAUGHT records appended for the call and restores it; no relative branch in the prologue
- **Callers and reach:** 1: the main menu's extern getter 0x76EC30 (call at 0x76EF40, extern multiplayerMaps)
- **Why it exists:** root cause **engine**: the builder filters by a two-valued mod tag; levels from other games carry other tags
- **The fix that would retire it:** partly: the level description converters could tag WW2 / BFBC1 levels with the tag of the era's engine mod, but Onslaught records do not exist in DICE data at all
- **A better hook:** bfo already detours the only caller, MenuExternGetter 0x76EC30 (hooks.rs detour_extern_getter): handle the name 'multiplayerMaps' there by swapping catalogue+0x38/+0x3C for an era-filtered, Onslaught-extended copy around the original call - no new hook
- **Evidence:** spec rules MOD-BRWS-1 (`<suite>/spec/engine/module.md`), NET-SB-3 (`<suite>/spec/engine/network.md`), GAME-MODE-7 (`<suite>/spec/engine/gameplay.md`), ERA-MOD-1 (`<suite>/spec/engine/gamemodes.md`), ERA-NEW-1 (`<suite>/spec/engine/gamemodes.md`), ERA-NEW-2 (`<suite>/spec/engine/gamemodes.md`); DC0: 0x9421F0 confirmed, 1038 bytes, named the multiplayerMaps builder, one caller 0x76EC30; OPFOR research WW2_THIRD_MODE.md:88 (tag filter at 0x942247).
- **OPFOR:** src/dll/server_browser.cpp:497-560, :805; absent in bfo
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: Offline Matches in the BF1943 and BFBC1 eras lists that era's levels; Onslaught maps listed in BFBC2
- **Verdict (HK0):** **port**, confidence medium.
- **History:** added 2026-10-24 1b0a647 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.era-menus.build_mp_maps`.

<a id="opfor-era-menus-catalog_base_call"></a>

### `opfor.era-menus.catalog_base_call`: 0x0095178F (call_redirect)

**What it is.** The level catalogue derives each description's base level name with 0x6E8650, which empties a name with no digit. WW2 level names (WAKE_ISLAND_S, GUADAL_CANAL, IWO_JIMA_S, CORAL_SEA) then have no catalogue level, so browser rows show no map and the filters / Offline Matches cannot offer them.

- **Site:** in DC0's function 0x00951480 (BuildLevelCatalog), 1153 bytes, +0x30F; original `E8 BC 6E D9 FF`; patch: E8 <rel32 to CatalogBaseLevel> (call 0x6E8650 redirected).
- **Gate:** always (OPFOR) (era `all`).
- **Convention:** cdecl(String* in place), caller cleans; mid-function in the catalogue builder.
- **What it must preserve:** the wrapper calls 0x6E8650 itself, then restores the original name when the engine's base name came back empty; eax/ecx are caller-saved there (the next instruction reloads ecx). Correct
- **Callers and reach:** the builder 0x951480 has 4 callers per DC0 (0x731290, 0x773940, 0x951D30, AddServerRow 0x956A80)
- **Why it exists:** root cause **engine**: the base-name routine assumes DICE's MP_0xx naming; BF1943 level names keep DICE's own digitless names
- **The fix that would retire it:** renaming the WW2 levels to carry a digit would remove it but breaks the DICE-name fidelity rule; keep the redirect
- **Evidence:** spec rules MOD-BRWS-1 (`<suite>/spec/engine/module.md`), GMD-CAT-1 (`<suite>/spec/engine/gamemodes.md`), GMD-READ-1 (`<suite>/spec/engine/gamemodes.md`), MENU-CAT-1 (`<suite>/spec/engine/menus.md`), NET-SB-1 (`<suite>/spec/engine/network.md`); DC0: contained in BuildLevelCatalog 0x951480 (confirmed, 1153 bytes); capstone: 0x95178F call 0x6E8650.
- **OPFOR:** src/dll/server_browser.cpp:461-494, :801; absent in bfo
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: BF1943 era server browser rows show Wake Island's map name
- **Verdict (HK0):** **port**, confidence high.
- **History:** added 2026-11-12 3306751 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.era-menus.catalog_base_call`.

<a id="opfor-era-menus-row_mode_name_call"></a>

### `opfor.era-menus.row_mode_name_call`: 0x00956C2F (call_redirect)

**What it is.** A row's mode name comes from the first catalogue name of its mode key. Coral Sea's Air Superiority shares the CONQUEST key and comes first, so every CONQUEST row is looked up under 'airsuperiority' and all other Conquest rows lose their map and mode. OPFOR answers its own rows with their catalogue mode name.

- **Site:** in DC0's function 0x00956A80 (AddServerRow), 903 bytes, +0x1AF; original `E8 8C 27 FD FF`; patch: E8 <rel32 to RowModeName> (call 0x9293C0 redirected).
- **Gate:** always (OPFOR) (era `all`).
- **Convention:** thiscall(ecx = UiManager+0xC3F34, key String*, out String*), ret 8, returns bool in al (tested at 0x956C34).
- **What it must preserve:** ecx and both args passed through; returns al for the je at 0x956C36. OPFOR's fastcall wrapper matches
- **Callers and reach:** inside AddServerRow 0x956A80 (1 caller: WriteServerRows 0x958BF0)
- **Why it exists:** root cause **data**: BF1943's Coral Sea description uses MatchmakingQueryID CONQUEST for Air Superiority (the stats system keeps only CONQUEST)
- **The fix that would retire it:** the WW2 description converter could give Coral Sea its own key, but that changes DICE's data and its stats mapping; keep the redirect
- **Evidence:** spec rules MOD-BRWS-1 (`<suite>/spec/engine/module.md`), NET-SB-1 (`<suite>/spec/engine/network.md`), NET-SB-2 (`<suite>/spec/engine/network.md`); DC0: inside AddServerRow 0x956A80 (confirmed); capstone: 0x956C2F call 0x9293C0; test al,al; je 0x956C75; bfo docs/engine/network-offline.md: 'a key shared by two modes blanks one mode's rows'.
- **OPFOR:** src/dll/server_browser.cpp:420-458, :800; absent in bfo
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: BF1943 era browser with Coral Sea installed; Wake Island Conquest row keeps its map
- **Verdict (HK0):** **port**, confidence medium.
- **History:** added 2026-11-16 6f809e1 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.era-menus.row_mode_name_call`.

<a id="opfor-probes-icon_lookup"></a>

### `opfor.probes.icon_lookup`: 0x00F88510 (probe)

**What it is.** Logs HUD icon lookups and misses (why WW2 flag diamonds were missing). Diagnostic only.

- **Site:** in DC0's function 0x00F88510 (spec_icon_lookup), 45 bytes, at its start; original `51 56 8B F1 8D 44 24 0C`; patch: E9 <rel32> + 3 x 90.
- **Gate:** ini [debug] icon_probe=0 (default off) (era `dev`).
- **Convention:** thiscall(icon table, id), ret 4.
- **What it must preserve:** n/a (dev-only)
- **Callers and reach:** 20 per DC0 (the conquest flag HUD 0x767A30 among them)
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`), GAME-MODE-6 (`<suite>/spec/engine/gameplay.md`), MENU-HUD-4 (`<suite>/spec/engine/menus.md`); DC0: 0xF88510 confirmed, 45 bytes.
- **OPFOR:** src/dll/gamemode.cpp:462-471, :528
- **Risks and defects found by HK0:** none.
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-11-14 279c6e0 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.icon_lookup`.

<a id="opfor-probes-icon_set_load"></a>

### `opfor.probes.icon_set_load`: 0x00F9C9E0 (probe)

**What it is.** Logs which HUD icon set loads. Diagnostic only; bfo era_names.rs already redirects the icon-set names at 0x775D1F / 0x775D24.

- **Site:** in DC0's function 0x00F9C9E0 (icons_data), 238 bytes, at its start; original `83 EC 0C 8B 44 24 10`; patch: E9 <rel32> + 2 x 90.
- **Gate:** ini [debug] icon_probe=0 (era `dev`).
- **Convention:** thiscall(icon table, texture name, data name).
- **What it must preserve:** n/a
- **Callers and reach:** 0 per DC0 (called from the region 0x775BFF-0x776435 that DC0 leaves not defined; OPFOR names 0x775D02)
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`), ERA-MOD-1 (`<suite>/spec/engine/gamemodes.md`), GAME-MODE-6 (`<suite>/spec/engine/gameplay.md`); DC0: 0xF9C9E0 confirmed, 238 bytes, named icons_data.
- **OPFOR:** src/dll/gamemode.cpp:511-527
- **Risks and defects found by HK0:**
  - DC0 lists no callers: its call site is in the not defined region
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-11-14 279c6e0 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.icon_set_load`.

<a id="opfor-probes-ky_file_open"></a>

### `opfor.probes.ky_file_open`: 0x00EAA920 (detour)

**What it is.** Captures the Kynapse generator's output files during in-game NavKit generation research.

- **Site:** in DC0's function 0x00EAA920 (spec_generator_s_file_capture_hooks), 320 bytes, at its start; original `83 EC 0C 53 56`; patch: E9 <rel32 to OpenCapture>.
- **Gate:** dev only ([dev] navgen) (era `dev`).
- **Convention:** Kynapse file open (cdecl per OPFOR).
- **What it must preserve:** n/a
- **Callers and reach:** 0 per DC0
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`); DC0: 0xEAA920 confirmed, 320 bytes.
- **OPFOR:** src/dll/navgen.cpp:308, :379
- **Risks and defects found by HK0:** none.
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-10-14 cf2337d (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ky_file_open`.

<a id="opfor-probes-ky_file_write"></a>

### `opfor.probes.ky_file_write`: 0x00E955D0 (detour)

**What it is.** Captures Kynapse generator writes.

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `8B 44 24 10 53`; patch: E9 <rel32 to WriteCapture>.
- **Gate:** dev only ([dev] navgen) (era `dev`).
- **Convention:** Kynapse file write.
- **What it must preserve:** n/a
- **Callers and reach:** DC0 has no function at 0xE955D0 (its address is stored as a callback: 0xF025F3 writes 0xE954C0 nearby into the Kynapse file object)
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/navgen.cpp:308, :380
- **Risks and defects found by HK0:**
  - DC0 does not define a function here
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-10-14 cf2337d (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ky_file_write`.

<a id="opfor-probes-ky_max_worlds"></a>

### `opfor.probes.ky_max_worlds`: 0x00F025EF (byte_patch)

**What it is.** Raises the Kynapse world limit from 1 to 2 so the generator can run beside the level's world.

- **Site:** in DC0's function 0x00F025D0, 237 bytes, +0x1F; original `01`; patch: 02 (the immediate of mov dword [esi+8], 1 at 0xF025EC).
- **Gate:** dev only ([dev] navgen) (era `dev`).
- **Convention:** data immediate inside 0xF025D0.
- **What it must preserve:** n/a
- **Callers and reach:** 0xF025D0 has 1 caller (0xF2EFF0)
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-KY-2 (`<suite>/spec/engine/ai.md`); capstone: 0xF025EC mov dword ptr [esi+8], 1.
- **OPFOR:** src/dll/navgen.cpp:412-416 (verifies C7 46 08 01 00 00 00 at 0xF025EC, writes byte +3)
- **Risks and defects found by HK0:** none.
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-10-14 cf2337d (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ky_max_worlds`.

<a id="opfor-probes-ky_autoseed_slot7"></a>

### `opfor.probes.ky_autoseed_slot7`: 0x014A83A8 (vtable_slot)

**What it is.** Captures the generator's auto-seed point queries.

- **Site:** original `60 E3 EF 00`; patch: <OPFOR auto-seed capture address>.
- **Gate:** dev only ([dev] navgen) (era `dev`).
- **Convention:** vtable 0x14A838C slot 7 (holds 0xEFE360).
- **What it must preserve:** n/a
- **Callers and reach:** virtual
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`); frostbite.bin dword at 0x14A83A8 = 0x00EFE360 (DC0: function 0xEFE360, 75 bytes, confirmed).
- **OPFOR:** src/dll/navgen.cpp:307, :385
- **Risks and defects found by HK0:**
  - OPFOR writes the slot without checking it holds 0xEFE360 (it does in frostbite.bin)
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-10-14 cf2337d (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ky_autoseed_slot7`.

<a id="opfor-probes-ky_logger_global"></a>

### `opfor.probes.ky_logger_global`: 0x018947D4 (data_write)

**What it is.** Sets the Kynapse generator's progress logger, never set in retail.

- **Site:** patch: <a logger object pointer>.
- **Gate:** dev only ([dev] navgen) (era `dev`).
- **Convention:** global in the uninitialised tail of .data (no file bytes; zero at load).
- **What it must preserve:** n/a
- **Callers and reach:** n/a
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/navgen.cpp:34, :238
- **Risks and defects found by HK0:** none.
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-10-14 cf2337d (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ky_logger_global`.

<a id="opfor-probes-nav_add_hit"></a>

### `opfor.probes.nav_add_hit`: 0x00B0D370 (detour)

**What it is.** Records ray-hit bodies for NavKit level sampling research.

- **Site:** in DC0's function 0x00B0D370 (physics_ray_collector_add_hit), 235 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to AddHitCapture> + 1 x 90.
- **Gate:** dev only ([dev] navsample) (era `dev`).
- **Convention:** thiscall (physics ray collector add-hit).
- **What it must preserve:** n/a
- **Callers and reach:** 0 per DC0 (virtual)
- **Why it exists:** root cause **n/a**: research
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-KY-4 (`<suite>/spec/engine/ai.md`); DC0: 0xB0D370 confirmed, 235 bytes, named physics_ray_collector_add_hit.
- **OPFOR:** src/dll/navsample.cpp:397-398
- **Risks and defects found by HK0:** none.
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-10-14 d5b7fd7 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.nav_add_hit`.

<a id="opfor-userdata-trace_imports"></a>

### `opfor.userdata.trace_imports`: host code (no exe address) (iat)

**What it is.** Log-once tracing of user-folder file operations, INI files and registry values. None of these changes behaviour: the redirect itself is SHGetSpecialFolderPathA / SHGetFolderPathW, RegOpenKeyExA / RegCreateKeyExA and the named-object functions, which bfo's userdata.rs ports.

- **Site:** patch: import slots matched by resolved address: SHCreateDirectoryExA; CreateDirectoryA/W, DeleteFileA/W, MoveFileA/W, CopyFileA, GetTempPathA, GetPrivateProfileStringA, GetPrivateProfileIntA, WritePrivateProfileStringA; RegQueryValueExA/W, RegSetValueExA/W, RegDeleteValueA.
- **Gate:** always (OPFOR), logging only (era `all`).
- **Convention:** stdcall Win32 imports.
- **What it must preserve:** n/a
- **Callers and reach:** the exe's imports
- **Why it exists:** root cause **n/a**: tracing
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); OPFOR wrappers only call LogOnce then the real function.
- **OPFOR:** src/dll/userdata.cpp:266-337, :416-451; bfo userdata.rs:349-363 hooks the redirecting subset only
- **Risks and defects found by HK0:** none.
- **How it is verified:** n/a
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added 2026-10-14 (OPFOR userdata.cpp); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.userdata.trace_imports`.

<a id="opfor-host-core-signatures"></a>

### `opfor.host-core.signatures`: host code (no exe address) (guard)

**What it is.** All-or-nothing build check before patching.

- **Site:** 21 byte signatures (bc2.h kSignatures); patch: none (compare only).
- **Gate:** always (OPFOR): any mismatch and nothing is patched (era `all`).
- **Convention:** n/a.
- **What it must preserve:** n/a
- **Callers and reach:** n/a
- **Why it exists:** root cause **n/a**: build identity
- **A better hook:** a whole-file SHA-256 of engine\frostbite.bin checked by the host before mapping (closes MOD open question 1 better than 21 signatures)
- **Evidence:** spec rules MOD-EXE-1 (`<suite>/spec/engine/module.md`), MOD-HOOK-3 (`<suite>/spec/engine/module.md`); sites_raw: bytes_match SET_GAME_MOD in is_bfbc2_795745.
- **OPFOR:** src/dll/bc2.h:128-160, src/dll/opfor.cpp:175-188; bfo keeps one (is_bfbc2_795745 at SetGameMod) plus every site's own byte check
- **Risks and defects found by HK0:** none.
- **How it is verified:** static
- **Verdict (HK0):** **superseded**, confidence high.
- **History:** added 2026-10-12 (OPFOR); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.host-core.signatures`.

<a id="opfor-probes-hostgamemessage_ctor_consumer_posted_host_msg_0x13"></a>

### `opfor.probes.hostgamemessage_ctor_consumer_posted_host_msg_0x13`: 0x00918D70 (probe)

**What it is.** OPFOR diagnostic probe 'HostGameMessage::ctor (consumer posted host msg 0x13)': logs each hit

- **Site:** in DC0's function 0x00918D70 (HostGameMessage_constructor), 42 bytes, at its start; original `8B C1 33 D2 89 50 1C`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:71 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.hostgamemessage_ctor_consumer_posted_host_msg_0x13`.

<a id="opfor-probes-session_onmessage_arg1_type"></a>

### `opfor.probes.session_onmessage_arg1_type`: 0x0056A890 (probe)

**What it is.** OPFOR diagnostic probe 'Session::onMessage (arg1 = type)': logs each hit

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `8B 44 24 04 83 C0 F0`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:73 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.session_onmessage_arg1_type`.

<a id="opfor-probes-session_updatestate_arg1_state"></a>

### `opfor.probes.session_updatestate_arg1_state`: 0x0056A6D0 (probe)

**What it is.** OPFOR diagnostic probe 'Session::updateState (arg1 = state)': logs each hit

- **Site:** in DC0's function 0x0056A6D0 (updateState), 402 bytes, at its start; original `55 8B 6C 24 08`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:75 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.session_updatestate_arg1_state`.

<a id="opfor-probes-session_setstate_arg1_new_state"></a>

### `opfor.probes.session_setstate_arg1_new_state`: 0x00557150 (probe)

**What it is.** OPFOR diagnostic probe 'Session::setState (arg1 = new state)': logs each hit

- **Site:** in DC0's function 0x00557150 (setState), 115 bytes, at its start; original `8B C1 8B 90 88 00 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 3 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:77 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.session_setstate_arg1_new_state`.

<a id="opfor-probes-session_startlocalsession"></a>

### `opfor.probes.session_startlocalsession`: 0x00565450 (probe)

**What it is.** OPFOR diagnostic probe 'Session::startLocalSession': logs each hit

- **Site:** in DC0's function 0x00565450 (startLocalSession), 836 bytes, at its start; original `B8 E4 41 01 00`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:79 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.session_startlocalsession`.

<a id="opfor-probes-gm_onjoinrequest"></a>

### `opfor.probes.gm_onjoinrequest`: 0x00DBC440 (probe)

**What it is.** OPFOR diagnostic probe 'GM::onJoinRequest': logs each hit

- **Site:** in DC0's function 0x00DBC440 (game_server_join_request), 1199 bytes, at its start; original `8B 44 24 04 81 EC 5C 06 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 5 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:81 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.gm_onjoinrequest`.

<a id="opfor-probes-gm_player_dropped_not_approved"></a>

### `opfor.probes.gm_player_dropped_not_approved`: 0x00DBA466 (probe)

**What it is.** OPFOR diagnostic probe 'GM: player DROPPED - not approved': logs each hit

- **Site:** in DC0's function 0x00DBA300, 744 bytes, +0x166; original `8B 16 8B E8 8B 5D 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:83 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.gm_player_dropped_not_approved`.

<a id="opfor-probes-gm_player_dropped_ticket_mismatch"></a>

### `opfor.probes.gm_player_dropped_ticket_mismatch`: 0x00DBA4DE (probe)

**What it is.** OPFOR diagnostic probe 'GM: player DROPPED - ticket mismatch': logs each hit

- **Site:** in DC0's function 0x00DBA300, 744 bytes, +0x1DE; original `8B 16 8B E8 8B 5D 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:84 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.gm_player_dropped_ticket_mismatch`.

<a id="opfor-probes-ui_cmd_generic"></a>

### `opfor.probes.ui_cmd_generic`: 0x00753540 (probe)

**What it is.** OPFOR diagnostic probe 'UI cmd [generic]': logs each hit

- **Site:** in DC0's function 0x00753540 (UI_command_generic), 123 bytes, at its start; original `83 EC 0C 53 55`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:89 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ui_cmd_generic`.

<a id="opfor-probes-ui_cmd_lookup"></a>

### `opfor.probes.ui_cmd_lookup`: 0x00929C40 (probe)

**What it is.** OPFOR diagnostic probe 'UI cmd lookup': logs each hit

- **Site:** in DC0's function 0x00929C40 (UI_command_name_lookup), 60 bytes, at its start; original `8B 44 24 04 83 EC 08`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:91 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ui_cmd_lookup`.

<a id="opfor-probes-stats_get"></a>

### `opfor.probes.stats_get`: 0x007D6BF0 (probe)

**What it is.** OPFOR diagnostic probe 'Stats::get': logs each hit

- **Site:** in DC0's function 0x007D6BF0 (get), 59 bytes, at its start; original `51 8B 44 24 08`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:95 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.stats_get`.

<a id="opfor-probes-stats_set"></a>

### `opfor.probes.stats_set`: 0x007D26C0 (probe)

**What it is.** OPFOR diagnostic probe 'Stats::set': logs each hit

- **Site:** in DC0's function 0x007D26C0 (set), 101 bytes, at its start; original `51 8B 44 24 08`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:97 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.stats_set`.

<a id="opfor-probes-ai_server_level_load"></a>

### `opfor.probes.ai_server_level_load`: 0x00574FB0 (probe)

**What it is.** OPFOR diagnostic probe 'AI: server level load': logs each hit

- **Site:** in DC0's function 0x00574FB0 (AI_server_level_load), 797 bytes, at its start; original `81 EC D8 00 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 1 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:101 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_server_level_load`.

<a id="opfor-probes-ai_init_arg1_difficulty"></a>

### `opfor.probes.ai_init_arg1_difficulty`: 0x005B33C0 (probe)

**What it is.** OPFOR diagnostic probe 'AI: init (arg1 = difficulty)': logs each hit

- **Site:** in DC0's function 0x005B33C0 (AI_init_difficulty), 886 bytes, at its start; original `55 8B EC 83 E4 F8`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 1 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:103 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_init_arg1_difficulty`.

<a id="opfor-probes-ai_path_data_world"></a>

### `opfor.probes.ai_path_data_world`: 0x005AF5F0 (probe)

**What it is.** OPFOR diagnostic probe 'AI: path data world': logs each hit

- **Site:** in DC0's function 0x005AF5F0 (AI_path_data_world), 337 bytes, at its start; original `83 EC 08 53 55`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:110 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_path_data_world`.

<a id="opfor-probes-ai_kynapse_wait_ready"></a>

### `opfor.probes.ai_kynapse_wait_ready`: 0x010074E0 (probe)

**What it is.** OPFOR diagnostic probe 'AI: Kynapse wait-ready': logs each hit

- **Site:** in DC0's function 0x010074E0 (spec_Kynapse_wait_ready), 2138 bytes, at its start; original `81 EC 84 00 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 1 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:113 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_kynapse_wait_ready`.

<a id="opfor-probes-ai_kynapse_memory_release"></a>

### `opfor.probes.ai_kynapse_memory_release`: 0x01046AA0 (probe)

**What it is.** OPFOR diagnostic probe 'AI: Kynapse memory release': logs each hit

- **Site:** in DC0's function 0x01046AA0 (Kynapse_memory_release_through_the_allocator), 38 bytes, at its start; original `8B 0D 18 85 B5 01`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 1 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:120 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_kynapse_memory_release`.

<a id="opfor-probes-quit_flag_writer_a"></a>

### `opfor.probes.quit_flag_writer_a`: 0x005418B0 (probe)

**What it is.** OPFOR diagnostic probe 'quit flag writer A': logs each hit

- **Site:** in DC0's function 0x005418B0 (quit_flag_writer), 46 bytes, at its start; original `56 8B F1 8B 4E 04`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 1 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:122 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.quit_flag_writer_a`.

<a id="opfor-probes-quit_flag_writer_b"></a>

### `opfor.probes.quit_flag_writer_b`: 0x0095E680 (probe)

**What it is.** OPFOR diagnostic probe 'quit flag writer B': logs each hit

- **Site:** in DC0's function 0x0095E680 (quit_flag_writer_B), 215 bytes, at its start; original `B8 B8 23 00 00`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:124 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.quit_flag_writer_b`.

<a id="opfor-probes-ai_kynapse_world"></a>

### `opfor.probes.ai_kynapse_world`: 0x00F1B980 (probe)

**What it is.** OPFOR diagnostic probe 'AI: Kynapse world': logs each hit

- **Site:** in DC0's function 0x00F1B980 (AI_Kynapse_world), 22165 bytes, at its start; original `81 EC 98 04 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 1 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:126 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_kynapse_world`.

<a id="opfor-probes-ai_path_end_vs_destination"></a>

### `opfor.probes.ai_path_end_vs_destination`: 0x010B1C1E (probe)

**What it is.** OPFOR diagnostic probe 'AI: path end vs destination': logs each hit

- **Site:** in DC0's function 0x010B1AB0, 476 bytes, +0x16E; original `8B 46 60 8B 88 B8 01 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 4 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:143 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_path_end_vs_destination`.

<a id="opfor-probes-ai_follow_branch"></a>

### `opfor.probes.ai_follow_branch`: 0x010B2467 (probe)

**What it is.** OPFOR diagnostic probe 'AI: follow branch': logs each hit

- **Site:** in DC0's function 0x010B2400, 508 bytes, +0x67; original `8B 06 8B 50 70`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:147 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_follow_branch`.

<a id="opfor-probes-ai_path_compute_flat_mode"></a>

### `opfor.probes.ai_path_compute_flat_mode`: 0x0107F620 (probe)

**What it is.** OPFOR diagnostic probe 'AI: path compute (Flat mode)': logs each hit

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, at its start; original `83 EC 30 53 55`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:151 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_path_compute_flat_mode`.

<a id="opfor-probes-ai_kynapse_container_dtor"></a>

### `opfor.probes.ai_kynapse_container_dtor`: 0x010A22D0 (probe)

**What it is.** OPFOR diagnostic probe 'AI: Kynapse container dtor': logs each hit

- **Site:** in DC0's function 0x010A22D0, 79 bytes, at its start; original `56 8B F1 83 7E 18 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:156 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_kynapse_container_dtor`.

<a id="opfor-probes-ai_node_gather"></a>

### `opfor.probes.ai_node_gather`: 0x0105EEE4 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node gather': logs each hit

- **Site:** in DC0's function 0x0105ED80 (spec_start_destination_lookups), 1554 bytes, +0x164; original `3B C3 89 47 0C`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:187 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_gather`.

<a id="opfor-probes-ai_node_candidate"></a>

### `opfor.probes.ai_node_candidate`: 0x0105F278 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node candidate': logs each hit

- **Site:** in DC0's function 0x0105ED80 (spec_start_destination_lookups), 1554 bytes, +0x4F8; original `83 47 08 01 8B 47 08`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:189 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_candidate`.

<a id="opfor-probes-ai_node_accept_no_checks"></a>

### `opfor.probes.ai_node_accept_no_checks`: 0x0105F2C8 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node accept (no checks)': logs each hit

- **Site:** in DC0's function 0x0105ED80 (spec_start_destination_lookups), 1554 bytes, +0x548; original `8B 03 8B 8C 24 68 01 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 4 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:191 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_accept_no_checks`.

<a id="opfor-probes-ai_node_accept_checked"></a>

### `opfor.probes.ai_node_accept_checked`: 0x0105F2EE (probe)

**What it is.** OPFOR diagnostic probe 'AI: node accept (checked)': logs each hit

- **Site:** in DC0's function 0x0105ED80 (spec_start_destination_lookups), 1554 bytes, +0x56E; original `8B 13 8B 84 24 68 01 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 4 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:193 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_accept_checked`.

<a id="opfor-probes-ai_node_accept_fallback"></a>

### `opfor.probes.ai_node_accept_fallback`: 0x0105F335 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node accept (fallback)': logs each hit

- **Site:** in DC0's function 0x0105ED80 (spec_start_destination_lookups), 1554 bytes, +0x5B5; original `8B 47 10 85 C0`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:195 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_accept_fallback`.

<a id="opfor-probes-ai_point_query"></a>

### `opfor.probes.ai_point_query`: 0x00F093E2 (probe)

**What it is.** OPFOR diagnostic probe 'AI: point query': logs each hit

- **Site:** in DC0's function 0x00F09360 (spec_point_query), 139 bytes, +0x82; original `3C 01 0F 94 C0`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:201 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_point_query`.

<a id="opfor-probes-ai_point_snap"></a>

### `opfor.probes.ai_point_snap`: 0x00F01250 (probe)

**What it is.** OPFOR diagnostic probe 'AI: point snap': logs each hit

- **Site:** in DC0's function 0x00F01250 (spec_failed_point_query_the_snap), 1138 bytes, at its start; original `83 EC 50 8B 44 24 60`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:206 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_point_snap`.

<a id="opfor-probes-ai_point_snap_result"></a>

### `opfor.probes.ai_point_snap_result`: 0x00F09680 (probe)

**What it is.** OPFOR diagnostic probe 'AI: point snap result': logs each hit

- **Site:** in DC0's function 0x00F095C0 (Point_route_node), 386 bytes, +0xC0; original `83 C4 14 84 C0`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:207 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_point_snap_result`.

<a id="opfor-probes-ai_node_lookup"></a>

### `opfor.probes.ai_node_lookup`: 0x01086CE0 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node lookup': logs each hit

- **Site:** in DC0's function 0x01086CE0 (spec_node_lookup), 350 bytes, at its start; original `83 EC 28 53 55`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:208 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_lookup`.

<a id="opfor-probes-ai_node_lookup_cached_id"></a>

### `opfor.probes.ai_node_lookup_cached_id`: 0x01086DA3 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node lookup cached id': logs each hit

- **Site:** in DC0's function 0x01086CE0 (spec_node_lookup), 350 bytes, +0xC3; original `5F 5E 5D 89 0A`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:209 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_lookup_cached_id`.

<a id="opfor-probes-ai_node_lookup_found"></a>

### `opfor.probes.ai_node_lookup_found`: 0x01086E26 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node lookup found': logs each hit

- **Site:** in DC0's function 0x01086CE0 (spec_node_lookup), 350 bytes, +0x146; original `5F 5E 5D B0 01`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:210 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_lookup_found`.

<a id="opfor-probes-ai_node_lookup_failed"></a>

### `opfor.probes.ai_node_lookup_failed`: 0x01086E32 (probe)

**What it is.** OPFOR diagnostic probe 'AI: node lookup failed': logs each hit

- **Site:** in DC0's function 0x01086CE0 (spec_node_lookup), 350 bytes, +0x152; original `5F 5E 5D 32 C0`; patch: E9 <rel32 to stub>.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:211 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_node_lookup_failed`.

<a id="opfor-probes-ai_sector_offsets_load"></a>

### `opfor.probes.ai_sector_offsets_load`: 0x00F20AD2 (probe)

**What it is.** OPFOR diagnostic probe 'AI: sector offsets load': logs each hit

- **Site:** in DC0's function 0x00F1B980 (AI_Kynapse_world), 22165 bytes, +0x5152; original `8B 8C 24 A8 01 00 00`; patch: E9 <rel32 to a pushad/pushfd logging stub> + 2 x 90.
- **Gate:** dev only ([debug] probes=1) (era `dev`).
- **Convention:** mid-function or entry; the stub saves every register and the flags, logs, then runs the relocated bytes and jumps back.
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/probes.cpp:216 (kProbes table)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: bytes match frostbite.bin (checked); only matters if [debug] probes is ported
- **Verdict (HK0):** **dev-only**, confidence high.
- **History:** added: before the repository history (initial import); audited 2026-11-27 by HK0.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.probes.ai_sector_offsets_load`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/opfor_only.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
