# Probes: diagnostics, kill probes, the pathfinder counters, force_ai

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 24 sites: 14 keep, 7 retire, 2 fix, 1 replace.

What the host measures and the diagnostic hooks it keeps: `levelfix/diag.rs`'s six level-load hooks (the AI sphere
query, the reference reader, the asset user, the partition load, the kit lookup, the team kit), the kill probes,
the voice-over matcher, `[dev] force_ai`, `[dev] sector_offsets` and the pathfinder counters.

**HK0's findings.** The dev probes are correct and off in a play install. Retire `force_ai` (0x575046, 0x5958F0) and
the sector-offset rewrites (0xF20B48, 0xF20BB0) once the stock-map AI data and the converted sector offsets are
right; retire the reference-reader, kit-lookup and team-kit hooks once the data fixes named in their records land
(the reference-reader guard in vo.rs at 0x4EB52A is already redundant with diag's 0x4EB4B0). Fix: the partition-load
logger assumes the stack of one of its four callers (check the return address 0x4B5F84 first); the sphere-query hook
logs about 200 lines in every play session and swallows any fault in a three-caller function (log behind `[debug]`,
and check the child index in 0x56C4E0 instead).

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`probe.voprobe.vo_match`](#probe-voprobe-vo_match) | 0x00636010 | probe | dev | **keep** | 1 |
| [`probe.probes.kp_dispatch`](#probe-probes-kp_dispatch) | 0x00870070 | probe | dev | **keep** | 2 |
| [`probe.probes.kp_killed`](#probe-probes-kp_killed) | 0x0086DC90 | probe | dev | **keep** | 0 |
| [`probe.probes.kp_score_kill`](#probe-probes-kp_score_kill) | 0x0086C070 | probe | dev | **keep** | 0 |
| [`probe.probes.kp_award`](#probe-probes-kp_award) | 0x0086BE20 | probe | dev | **keep** | 1 |
| [`probe.ai_runtime.has_ai_test`](#probe-ai_runtime-has_ai_test) | 0x00575046 | data_write | dev | **retire** | 1 |
| [`probe.ai_runtime.set_ai_active`](#probe-ai_runtime-set_ai_active) | 0x005958F0 | data_write | dev | **retire** | 1 |
| [`probe.ai_runtime.take_sector_x`](#probe-ai_runtime-take_sector_x) | 0x00F20B48 | data_write | dev | **retire** | 0 |
| [`probe.ai_runtime.take_sector_z`](#probe-ai_runtime-take_sector_z) | 0x00F20BB0 | data_write | dev | **retire** | 0 |
| [`probe.ai_runtime.pf_goto`](#probe-ai_runtime-pf_goto) | 0x0107FE80 | probe | dev | **keep** | 1 |
| [`probe.ai_runtime.pf_goto_result`](#probe-ai_runtime-pf_goto_result) | 0x010B1C07 | probe | dev | **keep** | 0 |
| [`probe.ai_runtime.pf_compute_false`](#probe-ai_runtime-pf_compute_false) | 0x0107F8D8 | probe | dev | **keep** | 0 |
| [`probe.ai_runtime.pf_resolve_false`](#probe-ai_runtime-pf_resolve_false) | 0x0107F98D | probe | dev | **keep** | 0 |
| [`probe.ai_runtime.pf_start_not_in`](#probe-ai_runtime-pf_start_not_in) | 0x0107FAAB | probe | dev | **keep** | 0 |
| [`probe.ai_runtime.pf_dest_not_in`](#probe-ai_runtime-pf_dest_not_in) | 0x0107FAFA | probe | dev | **keep** | 1 |
| [`probe.ai_runtime.pf_equal_a`](#probe-ai_runtime-pf_equal_a) | 0x0107FC0E | probe | dev | **keep** | 0 |
| [`probe.ai_runtime.pf_equal_b`](#probe-ai_runtime-pf_equal_b) | 0x0107FC8F | probe | dev | **keep** | 0 |
| [`probe.ai_runtime.pf_stage2`](#probe-ai_runtime-pf_stage2) | 0x0107FD0F | probe | dev | **keep** | 0 |
| [`probe.diag.sphere_query`](#probe-diag-sphere_query) | 0x00577390 | guard | all | **fix** | 2 |
| [`probe.diag.ref_read`](#probe-diag-ref_read) | 0x004EB4B0 | guard | all | **retire** | 1 |
| [`probe.diag.asset_user`](#probe-diag-asset_user) | 0x005A5A00 | probe | all | **replace** | 1 |
| [`probe.diag.partition_load`](#probe-diag-partition_load) | 0x004AAB60 | probe | all | **fix** | 1 |
| [`probe.diag.kit_lookup`](#probe-diag-kit_lookup) | 0x005DEB30 | guard | all | **retire** | 2 |
| [`probe.diag.team_kit`](#probe-diag-team_kit) | 0x006DC280 | probe | all | **retire** | 0 |

## Trail, site by site

<a id="probe-voprobe-vo_match"></a>

### `probe.voprobe.vo_match`: 0x00636010 (probe)

**What it is.** Measures how many trigger rows matched each VO event (thread-local, printed by the raise probe).

- **Site:** in DC0's function 0x00636010, 1469 bytes, at its start; original `55 8B EC 83 E4 F8`; patch: E9 <rel32 to detour_match> + 1 x 90.
- **Gate:** ini [debug] vo_probe (off in a play install) (era `dev`).
- **Convention:** thiscall(db, type, params, rows, max), ret 0x10 (checked); detour fastcall with 4 stack args - matches.
- **What it must preserve:** returns the original count - yes
- **Callers and reach:** 1 caller per DC0: 0x637770 (the VO raise)
- **Why it exists:** root cause **n/a**: diagnostic
- **A better hook:** the match count is the return value of the one call inside 0x637770; a call-site redirect there would avoid a function detour, but the gain is nil for a dev probe
- **Evidence:** spec rules MOD-WW2-1 (`<suite>/spec/engine/module.md`), SND-EVT-3 (`<suite>/spec/engine/audio.md`); MOD-WW2-1 row: [debug] vo_probe=0.
- **OPFOR:** src/dll/voprobe.cpp MatchDetour: same
- **Risks and defects found by HK0:**
  - The probe log line omits the caller (OPFOR logs _ReturnAddress), which was the useful part for finding who raises an event.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/voprobe.rs:215`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.voprobe.vo_match`.

<a id="probe-probes-kp_dispatch"></a>

### `probe.probes.kp_dispatch`: 0x00870070 (probe)

**What it is.** Logs each server game event type (+0x88) with its +0x90 / +0x94 words.

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); original `81 EC 0C 01 00 00`; patch: E9 <rel32 to detour_dispatch> + 1 x 90.
- **Gate:** ini [debug] kill_probe (off in a play install) (era `dev`).
- **Convention:** thiscall(ecx = server game context, event*), ret 4 (checked at 0x8711F6); switch on event+0x88 through the table at 0x8711FC; detour fastcall with 1 stack arg - matches.
- **What it must preserve:** logs, then the trampoline - yes
- **Callers and reach:** one direct call at 0x87164B inside 0x871620 (DC0 'found by prologue'); the case for type 0x10 calls the kill handler 0x86DC90 at 0x870121
- **Why it exists:** root cause **n/a**: diagnostic
- **A better hook:** the game-message manager subscription (game context 0x547BF0 +0x18, vfunc +8, as airraid.rs's listener) could observe events without a code detour
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-NEED-5 (`<suite>/spec/engine/ai.md`), BOT-GS-2 (`<suite>/spec/engine/bot_ai.md`); bc2tools exedb 0x870070: 'No function at or named 0x870070'; call 0x870070 at 0x87164B.
- **OPFOR:** src/dll/killprobe.cpp: same address and bytes
- **Risks and defects found by HK0:**
  - DC0 coverage gap: the dispatcher 0x870070 (about 0x1190 bytes, ret 4 at 0x8711F6) is not a DC0 function although spec rules cite it - add it to DC0.
  - safe_read_u32 only range-checks, it does not guard a fault (OPFOR used __try).
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/probes.rs:197`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.probes.kp_dispatch`.

<a id="probe-probes-kp_killed"></a>

### `probe.probes.kp_killed`: 0x0086DC90 (probe)

**What it is.** Logs victim / killer pointers, their teams (+0xA8) and the headshot flag.

- **Site:** in DC0's function 0x0086DC90 (spec_player_killed_handler), 2712 bytes, at its start; original `81 EC 08 01 00 00`; patch: E9 <rel32 to detour_killed> + 1 x 90.
- **Gate:** ini [debug] kill_probe (era `dev`).
- **Convention:** thiscall, 6 stack args, ret 0x18 (checked 0x86E72A); detour has 6 stack args - matches.
- **What it must preserve:** yes
- **Callers and reach:** 0 per DC0; called from the dispatcher case at 0x870121
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-NEED-5 (`<suite>/spec/engine/ai.md`), BOT-CTL-1 (`<suite>/spec/engine/bot_ai.md`), BOT-SCO-1 (`<suite>/spec/engine/bot_ai.md`), BOT-SCO-3 (`<suite>/spec/engine/bot_ai.md`), PERS-AWD-4 (`<suite>/spec/engine/persistence.md`), PERS-AWD-6 (`<suite>/spec/engine/persistence.md`); ret 0x18.
- **OPFOR:** src/dll/killprobe.cpp: same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/probes.rs:203`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.probes.kp_killed`.

<a id="probe-probes-kp_score_kill"></a>

### `probe.probes.kp_score_kill`: 0x0086C070 (probe)

**What it is.** Logs killer, victim and the five extra scoring arguments.

- **Site:** in DC0's function 0x0086C070 (spec_kill_scoring), 5790 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to detour_score_kill> + 1 x 90.
- **Gate:** ini [debug] kill_probe (era `dev`).
- **Convention:** thiscall, 7 stack args, ret 0x1C (checked); detour has 7 stack args - matches.
- **What it must preserve:** yes
- **Callers and reach:** 1 per DC0: 0x86DC90
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-NEED-5 (`<suite>/spec/engine/ai.md`), BOT-SCO-1 (`<suite>/spec/engine/bot_ai.md`), BOT-SCO-2 (`<suite>/spec/engine/bot_ai.md`), PERS-SCORE-1 (`<suite>/spec/engine/persistence.md`), SND-EVT-4 (`<suite>/spec/engine/audio.md`); ret 0x1C x2.
- **OPFOR:** src/dll/killprobe.cpp: same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/probes.rs:209`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.probes.kp_score_kill`.

<a id="probe-probes-kp_award"></a>

### `probe.probes.kp_award`: 0x0086BE20 (probe)

**What it is.** Logs each score award's text key (entry+0, P_POINT_...) and player.

- **Site:** in DC0's function 0x0086BE20 (spec_score_award), 133 bytes, at its start; original `83 EC 0C 56 6A 00`; patch: E9 <rel32 to detour_award> + 1 x 90.
- **Gate:** ini [debug] kill_probe (era `dev`).
- **Convention:** thiscall(scoring, player, const ScoreEntry*), ret 8 (checked); detour has 2 stack args - matches.
- **What it must preserve:** yes
- **Callers and reach:** 2 per DC0: 0x86C070, 0x86D750
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-NEED-5 (`<suite>/spec/engine/ai.md`), BOT-SCO-2 (`<suite>/spec/engine/bot_ai.md`), PERS-SCORE-1 (`<suite>/spec/engine/persistence.md`), PERS-SCORE-2 (`<suite>/spec/engine/persistence.md`); ret 8.
- **OPFOR:** src/dll/killprobe.cpp: same
- **Risks and defects found by HK0:**
  - The key string is read through from_ansi_ptr without a fault guard (OPFOR __try).
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/probes.rs:215`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.probes.kp_award`.

<a id="probe-ai_runtime-has_ai_test"></a>

### `probe.ai_runtime.has_ai_test`: 0x00575046 (data_write)

**What it is.** Forces LevelData.HasAI (+0x3AE) to 1 so stock MP levels start AI and path data.

- **Site:** 80 B9 AE 03 00 00 00 (cmp byte [ecx+3AEh], 0); patch: E9 <rel32 to force_ai_test_entry> + 2 x 90; entry: pushad/pushfd, on_force_ai(ecx, 1), popfd/popad, jmp trampoline (which re-runs the cmp and jumps to 0x57504D).
- **Gate:** ini [dev] force_ai (off in a play install) (era `dev`).
- **Convention:** mid-function (registers live: ecx = level data; flags produced by the relocated cmp).
- **What it must preserve:** all registers and flags (pushad/pushfd), the compare runs after the write so it sees 1 - yes; no branch targets 0x575047-0x57504C; CONT = target + 7
- **Callers and reach:** the server level load 0x574FB0 (1 caller: 0x85F8A0)
- **Why it exists:** root cause **data**: stock MP LevelData has HasAI false
- **The fix that would retire it:** the Stock-MP bots layer / level install could set HasAI in the level's LevelData DBX (bc2-install level build) so no code write is needed
- **A better hook:** a data patch of the level (HasAI = true) instead of a code hook
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-START-1 (`<suite>/spec/engine/ai.md`), LVL-RT-1 (`<suite>/spec/engine/levels.md`); branch-target scan of 0x574FB0: no branch into 0x575047..0x57504C.
- **OPFOR:** src/dll/forceai.cpp: same address and effect; differs: OPFOR runs it as an observer of the [debug] probes table (needs probes=1) and also logs Server.IsAiEnabled; ours is a standalone hook
- **Risks and defects found by HK0:**
  - Logs on every level load (fine for dev).
- **How it is verified:** static done; live: [dev] force_ai=1 on a stock MP map logs 'force_ai: level ... +0x3AE = 0 -> 1' and bots spawn
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:573`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.has_ai_test`.

<a id="probe-ai_runtime-set_ai_active"></a>

### `probe.ai_runtime.set_ai_active`: 0x005958F0 (data_write)

**What it is.** Writes HasAI = 1 again on AI set active (a confirmation; OPFOR found this site alone too late on stock MP).

- **Site:** original `B8 01 00 00 00`; patch: E9 <rel32 to force_ai_set_active_entry>; entry reads arg1 at [esp+40] after pushad+pushfd, on_force_ai(arg1, 0).
- **Gate:** ini [dev] force_ai (era `dev`).
- **Convention:** function entry, arg1 = level data at [esp+4].
- **What it must preserve:** pushad/pushfd - yes
- **Callers and reach:** 1 per DC0: 0x574FB0 (after the HasAI test)
- **Why it exists:** root cause **data**: as has_ai_test
- **The fix that would retire it:** as has_ai_test
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-START-1 (`<suite>/spec/engine/ai.md`); forceai.cpp header: acting only at 0x5958F0 was too late.
- **OPFOR:** src/dll/forceai.cpp: same (observer)
- **Risks and defects found by HK0:**
  - Redundant once 0x575046 has run: 0x5958F0 is reached only after the HasAI test passed.
- **How it is verified:** static done
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:579`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.set_ai_active`.

<a id="probe-ai_runtime-take_sector_x"></a>

### `probe.ai_runtime.take_sector_x`: 0x00F20B48 (data_write)

**What it is.** Replaces a zero SectorOffsetX when a level lacks its SectorOffsets asset.

- **Site:** original `89 44 24 6C 89 5C 24 7C`; patch: E9 <rel32 to sector_x_entry> + 3 x 90; entry: on_sector_offset(edx, eax, 1) replaces the saved eax ([esp+32] after pushfd) when the asset's X ([edx+1Ch]) is 0.
- **Gate:** ini [dev] sector_offsets=X,Z (off in a play install) (era `dev`).
- **Convention:** mid-function (registers live: eax = value about to be stored, edx = loaded SectorOffsets object, ebx).
- **What it must preserve:** all but eax (deliberately replaced), flags restored; relocated stores are esp-relative and run at the same esp - yes; no branch into 0xF20B49-0xF20B4F
- **Callers and reach:** the Kynapse world set-up 0xF1B980 (1 caller 0xF2EFF0)
- **Why it exists:** root cause **data**: Napisal's PC Onslaught ports ship no <level>/Precomputed/<kind>/SectorOffsets asset; the loader then returns a default object
- **The fix that would retire it:** the navmesh / path-data pipeline should emit a SectorOffsets asset for every level it ships path data for
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-KY-1 (`<suite>/spec/engine/ai.md`), HPD-USE-2 (`<suite>/spec/formats/hpd.md`); pushad frame: saved eax at [esp+28], +4 for pushfd = [esp+32] - correct.
- **OPFOR:** src/dll/sectoroffsets.cpp: same address and register use (observer; needs [debug] probes=1)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done; retire after the converter emits SectorOffsets and an ONS level loads with the expected offsets
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:595`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.take_sector_x`.

<a id="probe-ai_runtime-take_sector_z"></a>

### `probe.ai_runtime.take_sector_z`: 0x00F20BB0 (data_write)

**What it is.** Replaces a zero SectorOffsetZ; logs the X/Z outcome once per load.

- **Site:** original `89 44 24 6C 89 9C 24 90 00 00 00`; patch: E9 <rel32 to sector_z_entry> + 6 x 90; on_sector_offset(edx, eax, 0) with [edx+18h].
- **Gate:** ini [dev] sector_offsets (era `dev`).
- **Convention:** mid-function (eax, edx live).
- **What it must preserve:** as take_sector_x - yes; no branch into the range
- **Callers and reach:** as take_sector_x
- **Why it exists:** root cause **data**: as take_sector_x
- **The fix that would retire it:** as take_sector_x
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`), AI-KY-1 (`<suite>/spec/engine/ai.md`), HPD-USE-2 (`<suite>/spec/formats/hpd.md`).
- **OPFOR:** src/dll/sectoroffsets.cpp: same
- **Risks and defects found by HK0:** none.
- **How it is verified:** as take_sector_x
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:601`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.take_sector_z`.

<a id="probe-ai_runtime-pf_goto"></a>

### `probe.ai_runtime.pf_goto`: 0x0107FE80 (probe)

**What it is.** Counts go-to requests per pathfinder, first/last start and target XZ, distance walked.

- **Site:** in DC0's function 0x0107FE80 (spec_Kynapse_go), 253 bytes, at its start; original `53 56 8B F1 33 DB`; patch: E9 <rel32 to pf_goto_entry> + 1 x 90 (built by the install loop at ai_runtime.rs:626).
- **Gate:** ini [dev] unit_counters_dump (off in a play install) (era `dev`).
- **Convention:** thiscall(ecx = pathfinder, start, target, x), ret 0xC; entry reads arg1 [esp+40] / arg2 [esp+44] after pushad+pushfd.
- **What it must preserve:** pushad/pushfd - yes
- **Callers and reach:** 1 per DC0: 0x10B1AB0 (call at 0x10B1C02)
- **Why it exists:** root cause **n/a**: diagnostic
- **A better hook:** the pathfinder objects' own state (+0x110 failure code, +0x3BA result, +0x10C) could be sampled per interval from the Kynapse manager [0x1894718]+0x10 instead of nine mid-function hooks
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`); ret 0xC x2.
- **OPFOR:** src/dll/unitcounters.cpp (observer of probes 0x0107FE80): same address, same pathfinder register (ecx)
- **Risks and defects found by HK0:**
  - UNITS map is unbounded (OPFOR caps at 512).
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_goto`.

<a id="probe-ai_runtime-pf_goto_result"></a>

### `probe.ai_runtime.pf_goto_result`: 0x010B1C07 (probe)

**What it is.** Counts go-to ok / fail per pathfinder.

- **Site:** in DC0's function 0x010B1AB0, 476 bytes, +0x157; 3A C3 88 9E BA 03 00 00 (cmp al,bl; mov [esi+3BAh],bl); patch: E9 <rel32 to pf_result_entry> + 3 x 90; on_pf_event(1, esi, eax, 0).
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function, the return point of call 0x107FE80 (al = result, esi = pathfinder); the relocated cmp sets the flags that the jne at 0x10B1C14 reads, and the relocated mov does not change them.
- **What it must preserve:** yes; no branch into 0x10B1C08-0x10B1C0E; CONT = 0x10B1C0F
- **Callers and reach:** 0x10B1AB0 has 0 callers per DC0 (virtual)
- **Why it exists:** root cause **n/a**: diagnostic
- **A better hook:** the result is stored in [esi+3BAh] / [esi+3BCh] by the next instructions - readable from the pathfinder object
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** unitcounters.cpp + probes.cpp 0x010B1C07: same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_goto_result`.

<a id="probe-ai_runtime-pf_compute_false"></a>

### `probe.ai_runtime.pf_compute_false`: 0x0107F8D8 (probe)

**What it is.** Counts failed path computes per pathfinder.

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, +0x2B8; 5F 5E 5D 32 C0 (pop edi; pop esi; pop ebp; xor al,al); patch: E9 <rel32 to pf_compute_false_entry>; on_pf_event(2, esi, 0, 0) before the pops.
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function shared failure exit; esi = pathfinder at entry to the label.
- **What it must preserve:** yes; six branches target the label start (0x107F7FC, 0x107F840, 0x107F87F, 0x107FA20, 0x107FC97, 0x107FD50) plus the fall-through - none into 0x107F8D9-0x107F8DC; CONT = 0x107F8DD
- **Callers and reach:** Flat_compute is called by 0x107FE80
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`); branch-target scan of 0x107F620-0x107FE75.
- **OPFOR:** probes.cpp / unitcounters.cpp: same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_compute_false`.

<a id="probe-ai_runtime-pf_resolve_false"></a>

### `probe.ai_runtime.pf_resolve_false`: 0x0107F98D (probe)

**What it is.** Counts resolve failures by code 1 / 2 / other.

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, +0x36D; original `8B 46 04 8B 48 14`; patch: E9 <rel32 to pf_resolve_false_entry> + 1 x 90; on_pf_event(3, esi, 0, 0) reads [esi+110h].
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function merge point (fall-through after call 0x10779E0 with code 1, and jmp from 0x107F9C2 with code 2).
- **What it must preserve:** yes; only the label start is targeted; CONT = 0x107F993
- **Callers and reach:** as pf_compute_false
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_resolve_false`.

<a id="probe-ai_runtime-pf_start_not_in"></a>

### `probe.ai_runtime.pf_start_not_in`: 0x0107FAAB (probe)

**What it is.** Counts 'start not in result' state-7 exits.

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, +0x48B; original `5F C7 86 10 01 00 00 01 00 00 00`; patch: E9 <rel32 to pf_start_not_in_entry> + 6 x 90; on_pf_event(4, esi, 0, 0).
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function exit (esi = pathfinder).
- **What it must preserve:** yes; targeted only at its start (je 0x107FA95); CONT = 0x107FAB6
- **Callers and reach:** as above
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_start_not_in`.

<a id="probe-ai_runtime-pf_dest_not_in"></a>

### `probe.ai_runtime.pf_dest_not_in`: 0x0107FAFA (probe)

**What it is.** Counts 'destination not in result' state-7 exits (merged with start-not-in in the same counter).

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, +0x4DA; original `5F C7 86 10 01 00 00 02 00 00 00`; patch: E9 <rel32 to pf_dest_not_in_entry> + 6 x 90; on_pf_event(4, esi, 0, 0).
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function exit.
- **What it must preserve:** yes; targeted only at its start (je 0x107FAE4)
- **Callers and reach:** as above
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** same
- **Risks and defects found by HK0:**
  - Start-not-in and dest-not-in share kind 4, so the two causes cannot be told apart in the dump.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_dest_not_in`.

<a id="probe-ai_runtime-pf_equal_a"></a>

### `probe.ai_runtime.pf_equal_a`: 0x0107FC0E (probe)

**What it is.** Counts equal-id exits (A).

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, +0x5EE; original `C7 86 10 01 00 00 03 00 00 00`; patch: E9 <rel32 to pf_equal_a_entry> + 5 x 90; on_pf_event(5, esi, 0, 0).
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function.
- **What it must preserve:** yes; targeted only at its start (je 0x107FBF8)
- **Callers and reach:** as above
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_equal_a`.

<a id="probe-ai_runtime-pf_equal_b"></a>

### `probe.ai_runtime.pf_equal_b`: 0x0107FC8F (probe)

**What it is.** Counts equal-id exits (B).

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, +0x66F; 8B B6 18 01 00 00 (mov esi,[esi+118h]); patch: E9 <rel32 to pf_equal_b_entry> + 1 x 90; on_pf_event(5, esi, 0, 0) with esi before the relocated load.
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function.
- **What it must preserve:** yes; targeted only at its start (je 0x107FC77)
- **Callers and reach:** as above
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_equal_b`.

<a id="probe-ai_runtime-pf_stage2"></a>

### `probe.ai_runtime.pf_stage2`: 0x0107FD0F (probe)

**What it is.** Counts second-stage results 2 and 4.

- **Site:** in DC0's function 0x0107F620 (Flat_compute), 2134 bytes, +0x6EF; original `8B F8 8B 86 0C 01 00 00`; patch: E9 <rel32 to pf_stage2_entry> + 3 x 90; on_pf_event(6, esi, eax, 0).
- **Gate:** ini [dev] unit_counters_dump (era `dev`).
- **Convention:** mid-function, the return point of call 0x10795E0 (eax = stage-2 code).
- **What it must preserve:** yes; no branch into the range; CONT = 0x107FD17
- **Callers and reach:** as above
- **Why it exists:** root cause **n/a**: diagnostic
- **Evidence:** spec rules MOD-DEV-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** same
- **Risks and defects found by HK0:** none.
- **How it is verified:** static done
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 911dea4; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/ai_runtime.rs:626`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.ai_runtime.pf_stage2`.

<a id="probe-diag-sphere_query"></a>

### `probe.diag.sphere_query`: 0x00577390 (guard)

**What it is.** Logs the first 200 AI sphere queries and turns a fault inside the cull-tree walk into 'no objects' (return 0).

- **Site:** in DC0's function 0x00577390 (spec_AI_sphere_query), 271 bytes, at its start; original `55 8B EC 83 E4 F0`; patch: E9 <rel32 to detour_sphere_query> + 1 x 90 (installed by the hook! macro at diag.rs:415).
- **Gate:** always (every era, play installs included) (era `all`).
- **Convention:** thiscall(self, out, pos, a3, float radius), ret 0x10 (checked); detour 4 stack args - matches.
- **What it must preserve:** yes
- **Callers and reach:** 3 per DC0: 0x577790, 0x6C7880, 0x836FD0
- **Why it exists:** root cause **data**: AI-CRASH-1: a console-ported level's static cull tree that does not describe its objects (garbage child index in 0x56C4E0); the AI reads it as the renderer does
- **The fix that would retire it:** the console level converter's cull-tree rebuild (CULL-SLOT-3) - once every shipped level's cull tree is rebuilt, the swallow can go
- **A better hook:** the walk 0x56C4E0 itself (a bounds check on the child index) would be narrower than swallowing any fault in the whole query
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`), AI-CRASH-1 (`<suite>/spec/engine/ai.md`), ONS-CAP-2 (`<suite>/spec/engine/onslaught.md`); AI-CRASH-1 (console Nelson Bay crash 2026-10-29).
- **OPFOR:** src/dll/levelfix.cpp SphereQueryDetour: same (also logs 200 always)
- **Risks and defects found by HK0:**
  - Blanket swallow of every fault in a 3-caller query, with the engine left mid-walk (RtlUnwind of engine frames) - can hide real corruption.
  - 200 query lines are logged on every play session; the trace is a diagnostic and should be behind [debug].
- **How it is verified:** static done; live: an Onslaught console port loads without the FAULTED line
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-27 70e84e2; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/levelfix/diag.rs:426`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.diag.sphere_query`.

<a id="probe-diag-ref_read"></a>

### `probe.diag.ref_read`: 0x004EB4B0 (guard)

**What it is.** An element flagged as a reference (flags & 8) with no ref value is answered as a null reference instead of faulting at 0x4EB538.

- **Site:** in DC0's function 0x004EB4B0 (Loader_reference_reader), 381 bytes, at its start; original `83 EC 08 55 8B 6C 24 18`; patch: E9 <rel32 to detour_ref_read> + 3 x 90.
- **Gate:** always (era `all`).
- **Convention:** thiscall(self, out, element, flags, a4), ret 0x10 (checked); detour 4 stack args - matches; the relocated mov ebp,[esp+18h] is esp-relative and runs with the same frame when the detour calls the trampoline.
- **What it must preserve:** yes
- **Callers and reach:** 1 per DC0: 0x4EB7E0
- **Why it exists:** root cause **data**: console input data (action maps) in PC levels carries reference elements without a ref attribute (Valparaiso / Nelson Bay Onslaught ports)
- **The fix that would retire it:** the console-to-PC level converter must give such seats PC input or emit ref="null"; then retire
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`), LOAD-PART-2 (`<suite>/spec/engine/loading.md`), XCONS-STG-2 (`<suite>/spec/transforms/console.md`); LOAD-PART-2.
- **OPFOR:** src/dll/levelfix.cpp RefReadDetour: same
- **Risks and defects found by HK0:**
  - Reads flags as a u32 from a u8 pointer (harmless over-read).
- **How it is verified:** retire once no shipped level logs 'reference without ref attribute'
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-27 70e84e2; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/levelfix/diag.rs:427`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.diag.ref_read`.

<a id="probe-diag-asset_user"></a>

### `probe.diag.asset_user`: 0x005A5A00 (probe)

**What it is.** On a fault (null asset at 0x5A5A61) logs the object's strings, then lets the crash go on.

- **Site:** in DC0's function 0x005A5A00 (spec_asset_user), 935 bytes, at its start; original `83 EC 50 53 55 56`; patch: E9 <rel32 to detour_asset_user> + 1 x 90.
- **Gate:** always (era `all`).
- **Convention:** thiscall(self, object), ret 4 (checked); detour 1 stack arg - matches.
- **What it must preserve:** yes; the SEH filter returns continue-search, so the crash proceeds
- **Callers and reach:** 1 per DC0: 0x5AC4C0
- **Why it exists:** root cause **data**: LOAD-PART-3: objects whose asset does not resolve in the level's bundles
- **The fix that would retire it:** the level builder's bundle-completeness check (every referenced asset resolves)
- **A better hook:** the host's vectored crash logger already sees the fault; the object pointer is in a register there, so this per-call SEH frame could be folded into the crash logger
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`), LOAD-PART-3 (`<suite>/spec/engine/loading.md`), XCONS-STG-2 (`<suite>/spec/transforms/console.md`); LOAD-PART-3.
- **OPFOR:** src/dll/levelfix.cpp AssetUserDetour: same
- **Risks and defects found by HK0:**
  - A per-call SEH frame on every call, in play installs, for a log line.
- **How it is verified:** static done
- **Verdict (HK0):** **replace**, confidence low.
- **History:** added 2026-11-27 70e84e2; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/levelfix/diag.rs:428`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.diag.asset_user`.

<a id="probe-diag-partition_load"></a>

### `probe.diag.partition_load`: 0x004AAB60 (probe)

**What it is.** On a fault, logs the partition's name read from the caller's stack frame, then lets the crash go on.

- **Site:** in DC0's function 0x004AAB60 (spec_partition_load), 190 bytes, at its start; original `83 EC 0C 56 57`; patch: E9 <rel32 to partition_load_entry> (lea edx,[esp+8]; jmp detour_partition_load).
- **Gate:** always (era `all`).
- **Convention:** thiscall(loader, desc), ret 4 (checked 0x4AAC1E); the entry stub passes the caller's post-call esp in edx.
- **What it must preserve:** yes; filter continues the search
- **Callers and reach:** 4 per DC0: 0x4AEB70, 0x4AEF90, 0x4B1EB0, 0x4B56A0
- **Why it exists:** root cause **data**: LOAD-PART-1: streamed wave data placed in a level bundle is read as a partition
- **The fix that would retire it:** bc2-install level build keeps streamed waves out of level bundles (SND-STRM-1)
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`), LOAD-PART-1 (`<suite>/spec/engine/loading.md`); call at 0x4B5F7F, return 0x4B5F84.
- **OPFOR:** src/dll/levelfix.cpp PartitionLoadDetour: same
- **Risks and defects found by HK0:**
  - The frame layout (+0x228 name buffer, +0x80 name pointer, +0x2C) is that of the caller 0x4B56A0 (call at 0x4B5F7F) only; a fault reached from the other three callers logs garbage - check the return address (0x4B5F84) before reading the frame.
- **How it is verified:** static done
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-27 70e84e2; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/levelfix/diag.rs:429`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.diag.partition_load`.

<a id="probe-diag-kit_lookup"></a>

### `probe.diag.kit_lookup`: 0x005DEB30 (guard)

**What it is.** A null key from those two callers gets a zeroed 0x400-byte entry instead of null; misses are logged.

- **Site:** in DC0's function 0x005DEB30, 158 bytes, at its start; original `83 EC 10 56 8B F1`; patch: E9 <rel32 to kit_lookup_entry> + 1 x 90 (mov edx,[esp]; jmp detour_kit_lookup).
- **Gate:** always (era `all`).
- **Convention:** thiscall(manager, key), ret 4 (checked); edx = return address.
- **What it must preserve:** yes
- **Callers and reach:** 24 per DC0; the two unchecked readers return to 0x7785D7 (in a DC0 orphan region 0x777C37) and 0x752456 (in 0x752440)
- **Why it exists:** root cause **data**: Wake's spawn list carries empty kit entries (the WW2 kit data), which the kit menu and spawn request look up with a null key
- **The fix that would retire it:** the WW2 kits / wake_level spawn-list conversion should not emit empty kit slots; then retire
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`); 0x7785D2 call 0x5DEB30 -> 0x7785D7; 0x752451 call -> 0x752456 mov ebx,[eax+64h].
- **OPFOR:** src/dll/levelfix.cpp KitLookupDetour: same (return-address test)
- **Risks and defects found by HK0:**
  - EMPTY_KIT_ENTRY is one shared writable static; if a caller writes into the returned entry the next caller sees it (same in OPFOR).
  - DC0 region around 0x7785D7 is an orphan fragment (0x777C37, 'found by orphan') - flag for DC0.
- **How it is verified:** retire once Wake logs no 'kit lookup with no key'
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-27 70e84e2; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/levelfix/diag.rs:430`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.diag.kit_lookup`.

<a id="probe-diag-team_kit"></a>

### `probe.diag.team_kit`: 0x006DC280 (probe)

**What it is.** Logs once per team/kit pair a kit with no registered soldier.

- **Site:** in DC0's function 0x006DC280, 86 bytes, at its start; original `8B 44 24 04 8B 0C 81`; patch: E9 <rel32 to detour_team_kit> + 2 x 90.
- **Gate:** always (era `all`).
- **Convention:** thiscall(teams, team, kit), ret 8 (checked); detour 2 stack args - matches; relocated bytes are esp/ecx-relative and run under the detour's call with the same layout.
- **What it must preserve:** yes
- **Callers and reach:** 5 per DC0: 0x764020, 0x772A80, 0x93B770, 0x94E0E0, 0x94E260
- **Why it exists:** root cause **data**: Wake's WW2 kits' SoldierAsset objects not registered in [0x156D500]
- **The fix that would retire it:** the WW2 soldier / kit conversion registering each kit's soldier
- **Evidence:** spec rules MOD-FIX-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/levelfix.cpp TeamKitDetour: same
- **Risks and defects found by HK0:** none.
- **How it is verified:** retire once no 'has no registered soldier' line on WW2 levels
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-27 70e84e2; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/levelfix/diag.rs:431`. **Table record:** `<suite>/spec/engine/patch_sites/probes.toml`, id `probe.diag.team_kit`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/probes.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/exedb/README.md` (addresses only are quoted here).
