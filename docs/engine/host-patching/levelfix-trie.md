# Level-fix guards: the name trie, pools and the allocator (trie.rs)

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 28 sites: 16 retire, 12 fix.

The level-fix guards are installed once at host start from the start era (`levelfix::install(initial_mode)`). See
[levelfix.md](levelfix.md) for what the family is, the root-cause classes and the retirement plan.

`levelfix/trie.rs` holds 28 guards (BF1943 and BFBC1): a global spin lock around the resource name trie's insert and
find, bounds and unlink checks on its nodes, and the memory-pool free lists.

**Is the trie raced? No evidence (HK0).** DICE already locks the registry trie with its own reader/writer lock around
find and insert (0x50EC30 / 0x50EC70 in 0x449210), and stock BFBC2 never faults here. The faults carry ASCII
("obje", "data") and 0x0101 patterns in node pointers: memory is being **overwritten**. Likely writers: DICE's path
build (0x4BCBE0 / 0x4BCB30) ignoring the end pointer callers pass, and BFBC1 levels that load misread Xbox shader
databases (two big-endian Xbox databases typed as Dx9). The global spin lock (with no yield) should go once the
overwrite is found.

**Bugs (HK0).** 0x4C3678 jumps to the wrong label on a bad child (the parent is never relinked) and treats every
node above 0x50000000 as corrupt; the pool guards 0x41A1FC, 0x41A306, 0x427406, 0x427510 drop free lists for valid
high addresses; 0x4CF9A2 returns the corrupt end pointer as the insert iterator, and its 7 bytes cover 0x4CF9A6, so
that guard never installs; 0x4BCBC2 and 0x4C89B0 return 0 where callers compare against the end node. Dead code:
0x4C8A70 (a function DC0 does not confirm and nothing references), 0x4BCBE7 and 0x4BCB5D (inside functions replaced
whole), two unused entries.

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`lf.trie.trie_parent_cycle`](#lf-trie-trie_parent_cycle) | 0x004BCBE7 | guard | console | **retire** -> retired (HK1b) | 1 |
| [`lf.trie.trie_insert_lock`](#lf-trie-trie_insert_lock) | 0x004C36D0 | detour | console | **retire** | 2 |
| [`lf.trie.pool_pop1_guard`](#lf-trie-pool_pop1_guard) | 0x0041A1FC | guard | console | **fix** | 3 |
| [`lf.trie.pool_pop2_guard`](#lf-trie-pool_pop2_guard) | 0x0041A306 | guard | console | **fix** | 2 |
| [`lf.trie.pool_count_guard`](#lf-trie-pool_count_guard) | 0x00427406 | guard | console | **fix** | 2 |
| [`lf.trie.pool_collect_guard`](#lf-trie-pool_collect_guard) | 0x00427510 | guard | console | **fix** | 1 |
| [`lf.trie.trie_unlink_guard`](#lf-trie-trie_unlink_guard) | 0x004C36A1 | guard | console | **retire** | 2 |
| [`lf.trie.sp_trie_find_guard`](#lf-trie-sp_trie_find_guard) | 0x004C3ABC | guard | console | **retire** | 0 |
| [`lf.trie.sp_trie_ins_guard`](#lf-trie-sp_trie_ins_guard) | 0x004C37BB | guard | console | **fix** | 1 |
| [`lf.trie.sp_node_walk_guard`](#lf-trie-sp_node_walk_guard) | 0x004BCBE0 | detour | console | **fix** | 3 |
| [`lf.trie.trie_unlink2_guard`](#lf-trie-trie_unlink2_guard) | 0x004C3678 | guard | console | **fix** -> fixed (HK1b) | 2 |
| [`lf.trie.trie_find_ptr_guard`](#lf-trie-trie_find_ptr_guard) | 0x004C3AA0 | guard | console | **retire** | 1 |
| [`lf.trie.trie_leaf_guard`](#lf-trie-trie_leaf_guard) | 0x004BCBC2 | guard | console | **fix** | 1 |
| [`lf.trie.trie_next_cycle_guard`](#lf-trie-trie_next_cycle_guard) | 0x004BCBA3 | guard | console | **retire** | 1 |
| [`lf.trie.trie_ins_ptr_guard`](#lf-trie-trie_ins_ptr_guard) | 0x004C37A0 | guard | console | **fix** | 1 |
| [`lf.trie.trie_key_4bcb5d_guard`](#lf-trie-trie_key_4bcb5d_guard) | 0x004BCB5D | guard | console | **retire** -> retired (HK1b) | 1 |
| [`lf.trie.trie_append_key_guard`](#lf-trie-trie_append_key_guard) | 0x004BCB30 | detour | console | **fix** | 2 |
| [`lf.trie.trie_find_lock`](#lf-trie-trie_find_lock) | 0x004C3A80 | detour | console | **retire** | 1 |
| [`lf.trie.trie_remove_lock`](#lf-trie-trie_remove_lock) | 0x004C3B10 | detour | console | **retire** | 1 |
| [`lf.trie.sp_list_4968_guard`](#lf-trie-sp_list_4968_guard) | 0x004968C0 | guard | console | **retire** | 1 |
| [`lf.trie.sp_pool_4cf9_guard`](#lf-trie-sp_pool_4cf9_guard) | 0x004CF9A2 | guard | console | **fix** | 2 |
| [`lf.trie.sp_trie_4c8950_guard`](#lf-trie-sp_trie_4c8950_guard) | 0x004C8950 | guard | console | **retire** | 1 |
| [`lf.trie.sp_trie_4c89b0_guard`](#lf-trie-sp_trie_4c89b0_guard) | 0x004C89B0 | guard | console | **fix** | 1 |
| [`lf.trie.sp_trie_4c8a10_guard`](#lf-trie-sp_trie_4c8a10_guard) | 0x004C8A10 | guard | console | **retire** | 0 |
| [`lf.trie.sp_trie_4c8a70_guard`](#lf-trie-sp_trie_4c8a70_guard) | 0x004C8A70 | guard | console | **retire** -> retired (HK1b) | 1 |
| [`lf.trie.sp_trie_4c8ad0_guard`](#lf-trie-sp_trie_4c8ad0_guard) | 0x004C8AD0 | detour | console | **retire** | 2 |
| [`lf.trie.sp_trie_4c8c80_guard`](#lf-trie-sp_trie_4c8c80_guard) | 0x004C8C80 | detour | console | **retire** | 2 |
| [`lf.trie.sp_4cf9a6_guard`](#lf-trie-sp_4cf9a6_guard) | 0x004CF9A6 | guard | console | **retire** | 1 |

## Trail, site by site

<a id="lf-trie-trie_parent_cycle"></a>

### `lf.trie.trie_parent_cycle`: 0x004BCBE7 (guard)

**What it is.** Node path walk: a node that is its own parent ends the recursion.

- **Site:** in DC0's function 0x004BCBE0, 40 bytes, +0x7; original `8B 4E 0C 85 C9`; patch: E9 <rel32 to trie_parent_cycle_entry>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x4BCBE0 (esi = node).
- **What it must preserve:** yes (treats a self-parent as no parent)
- **Callers and reach:** 0x4BCBE0 is wholly replaced by detour_trie_build_path, which never runs the trampoline; the trampoline is only reachable through ORIG_NODE_WALK, whose caller vo.rs detour_node_walk is never installed
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [esi + 0xc] / test ecx, ecx; DC0: containing function 0x004BCBE0, 23 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Dead code: 0x4BCBE7 is never executed (see callers).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: the HK1c table test (no host constant at the address); live L2: levelfix 274/274 on BFBC1, 37/37 on BF1943
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1b):** retired (HK1b).
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted (a lock or a path rebuild with no reject path, or dead code: see HK1b-5); changed 2026-11-28 by HK1b: removed (dead: never executed) - its consts, naked entry and install block are gone; levelfix::install's expected counts are 274 (BFBC1) and 37 (BF1943).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1259`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_parent_cycle`.

<a id="lf-trie-trie_insert_lock"></a>

### `lf.trie.trie_insert_lock`: 0x004C36D0 (detour)

**What it is.** Serialises every trie insert in the process behind one global re-entrant spin lock.

- **Site:** in DC0's function 0x004C36D0, 933 bytes, at its start; original `83 EC 10 53 8B 5C 24 20`; patch: E9 <rel32 to detour_trie_insert_lock> + 3 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = trie, 3 stack args, ret 0xC); detour fastcall with 3 stack args - matches.
- **What it must preserve:** yes: trampoline copies sub esp,0x10 / push ebx / mov ebx,[esp+0x20] (no relative branch)
- **Callers and reach:** 2 (itself, recursive; 0x4C8950 the case-insensitive wrapper with 8-16 callers)
- **Why it exists:** root cause **data**: No engine race was shown: DICE locks the registry trie with its own reader/writer lock (0x50EC30 shared / 0x50EC70 exclusive around 0x4C89B0 / 0x4C8950 in 0x449210); the corruption signatures point at overwritten memory (TRIE_RC).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: sub esp, 0x10 / push ebx / mov ebx, dword ptr [esp + 0x20]; DC0: containing function 0x004C36D0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - One global lock for all trie instances, a busy spin with no yield (std::hint::spin_loop): a preempted holder stalls every other thread at full CPU.
  - Masks nothing a race would cause; if the root is memory corruption the lock only changes timing.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; changed d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted (a lock or a path rebuild with no reject path, or dead code: see HK1b-5).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1270`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_insert_lock`.

<a id="lf-trie-pool_pop1_guard"></a>

### `lf.trie.pool_pop1_guard`: 0x0041A1FC (guard)

**What it is.** Pool pop: a bad head (range/alignment/IsBadWritePtr) drops the free list and refills; a bad next pointer truncates the list.

- **Site:** in DC0's function 0x0041A150, 278 bytes, +0xAC; original `8B 7E 20 8B 07`; patch: E9 <rel32 to pool_pop1_guard_entry>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x41A150 (esi = pool, flags of cmp [esp+0x10],0 live for je at 0x41A204).
- **What it must preserve:** yes: pushfd/popfd keeps the flags; eax/ecx/edx saved around the probe; refill path joins 0x41A1E3 (DICE's refill)
- **Callers and reach:** 3 (0x41A370, 0x41A5D0, 0x420AD0): pool allocation
- **Why it exists:** root cause **data**: Small-block pool free lists (0x41A150 / 0x41A270 pop, 0x4273A0 count + collect when trimming) holding non-pointers: heap corruption written by something else (the same ASCII patterns as the trie guards). The pool itself is DICE's, used by every allocation; stock BFBC2 never faults.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edi, dword ptr [esi + 0x20] / mov eax, dword ptr [edi]; DC0: containing function 0x0041A150, 3 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The host is linked /LARGEADDRESSAWARE (build.rs), so valid heap may lie at or above 0x7FFF0000 (and between 0x01D31000 and 0x02000000); those slabs are treated as corrupt and their free lists dropped (a leak that grows each pop).
  - Blocks on the dropped list are leaked; the corruption that caused it goes on unreported.
  - IsBadWritePtr probes by writing; see the opfor_is_bad_* notes.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1281`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.pool_pop1_guard`.

<a id="lf-trie-pool_pop2_guard"></a>

### `lf.trie.pool_pop2_guard`: 0x0041A306 (guard)

**What it is.** As POOL_POP1_GUARD, plus a "next within 1 MB of the head or not 0x??0101??" heuristic.

- **Site:** in DC0's function 0x0041A270, 248 bytes, +0x96; original `8B 46 20 8B 08`; patch: E9 <rel32 to pool_pop2_guard_entry>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x41A270 (flags of cmp [esp+0x1C],0 live for jne at 0x41A30E).
- **What it must preserve:** yes: pushfd/popfd; refill joins 0x41A2ED
- **Callers and reach:** 1 (0x41AFB0): batch pool allocation
- **Why it exists:** root cause **data**: Small-block pool free lists (0x41A150 / 0x41A270 pop, 0x4273A0 count + collect when trimming) holding non-pointers: heap corruption written by something else (the same ASCII patterns as the trie guards). The pool itself is DICE's, used by every allocation; stock BFBC2 never faults.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esi + 0x20] / mov ecx, dword ptr [eax]; DC0: containing function 0x0041A270, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The host is linked /LARGEADDRESSAWARE (build.rs), so valid heap may lie at or above 0x7FFF0000 (and between 0x01D31000 and 0x02000000); those slabs are treated as corrupt and their free lists dropped (a leak that grows each pop).
  - The 1 MB / 0x0101 heuristic can reject a valid next pointer (a list spanning two slabs more than 1 MB apart whose bytes 1-2 are 01 01).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1292`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.pool_pop2_guard`.

<a id="lf-trie-pool_count_guard"></a>

### `lf.trie.pool_count_guard`: 0x00427406 (guard)

**What it is.** Counts a free list, stopping at a pointer that is out of range, ASCII ("obje", "data") or unreadable.

- **Site:** in DC0's function 0x004273A0, 1204 bytes, +0x66; original `8B 00 83 C5 01`; patch: E9 <rel32 to pool_count_guard_entry>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop in 0x4273A0 (eax = node, ebp = count).
- **What it must preserve:** yes: CONT 0x42740B is the test/jne that loops back into the guard; DONE 0x42740F stores the count
- **Callers and reach:** 2 (0x427870, 0x427960): pool trim
- **Why it exists:** root cause **data**: Small-block pool free lists (0x41A150 / 0x41A270 pop, 0x4273A0 count + collect when trimming) holding non-pointers: heap corruption written by something else (the same ASCII patterns as the trie guards). The pool itself is DICE's, used by every allocation; stock BFBC2 never faults.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [eax] / add ebp, 1; DC0: containing function 0x004273A0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The host is linked /LARGEADDRESSAWARE (build.rs), so valid heap may lie at or above 0x7FFF0000 (and between 0x01D31000 and 0x02000000); those slabs are treated as corrupt and their free lists dropped (a leak that grows each pop).
  - Must stay identical to POOL_COLLECT_GUARD's predicate or the collect overruns the counted array (they are identical today, but IsBadWritePtr can change between the two walks).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1303`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.pool_count_guard`.

<a id="lf-trie-pool_collect_guard"></a>

### `lf.trie.pool_collect_guard`: 0x00427510 (guard)

**What it is.** Collects the same free list into an array, with the same stop rule.

- **Site:** in DC0's function 0x004273A0, 1204 bytes, +0x170; original `89 01 8B 00 83 C1 04`; patch: E9 <rel32 to pool_collect_guard_entry> + 2 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop in 0x4273A0 (ecx = output array, eax = node).
- **What it must preserve:** yes
- **Callers and reach:** as POOL_COUNT_GUARD
- **Why it exists:** root cause **data**: Small-block pool free lists (0x41A150 / 0x41A270 pop, 0x4273A0 count + collect when trimming) holding non-pointers: heap corruption written by something else (the same ASCII patterns as the trie guards). The pool itself is DICE's, used by every allocation; stock BFBC2 never faults.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov dword ptr [ecx], eax / mov eax, dword ptr [eax] / add ecx, 4; DC0: containing function 0x004273A0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The host is linked /LARGEADDRESSAWARE (build.rs), so valid heap may lie at or above 0x7FFF0000 (and between 0x01D31000 and 0x02000000); those slabs are treated as corrupt and their free lists dropped (a leak that grows each pop).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1314`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.pool_collect_guard`.

<a id="lf-trie-trie_unlink_guard"></a>

### `lf.trie.trie_unlink_guard`: 0x004C36A1 (guard)

**What it is.** Sibling chain walk: a null next ends the walk without relinking.

- **Site:** in DC0's function 0x004C3600, 201 bytes, +0xA1; original `8B 40 04 39 70 04`; patch: E9 <rel32 to trie_unlink_guard_entry> + 1 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop in 0x4C3600 (esi = node removed, edi = replacement).
- **What it must preserve:** flow yes; CONT 0x4C36A7 is the jne back into the guard
- **Callers and reach:** 2 (0x4C36D0 insert, 0x4C3B10 remove)
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [eax + 4] / cmp dword ptr [eax + 4], esi; DC0: containing function 0x004C3600, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Skipping leaves the parent's sibling chain still pointing at esi, which the function then clears (+4, +0xC zeroed): a dangling/garbled subtree instead of a crash.
  - A cyclic sibling chain that never reaches esi still loops forever.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1325`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_unlink_guard`.

<a id="lf-trie-sp_trie_find_guard"></a>

### `lf.trie.sp_trie_find_guard`: 0x004C3ABC (guard)

**What it is.** Trie find: a node whose key pointer is below 0x10000 is passed over.

- **Site:** in DC0's function 0x004C3A80, 134 bytes, +0x3C; original `8B D7 8B C5 2B D5`; patch: E9 <rel32 to sp_trie_find_guard_entry> + 1 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x4C3A80 (edi = node key, ebp = search key).
- **What it must preserve:** yes: skip 0x4C3AD8 moves to the next sibling at the same depth
- **Callers and reach:** 1 (0x4C89B0)
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edx, edi / mov eax, ebp / sub edx, ebp; DC0: containing function 0x004C3A80, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1336`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_find_guard`.

<a id="lf-trie-sp_trie_ins_guard"></a>

### `lf.trie.sp_trie_ins_guard`: 0x004C37BB (guard)

**What it is.** Trie insert: a node key pointer outside 0x10000..0x7FFF0000 is passed over.

- **Site:** in DC0's function 0x004C36D0, 933 bytes, +0xEB; original `8B CB 89 5C 24 10`; patch: E9 <rel32 to sp_trie_ins_guard_entry> + 1 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x4C36D0 (ebx = node key).
- **What it must preserve:** yes: skip 0x4C37F1 moves to the next sibling
- **Callers and reach:** as TRIE_INSERT_LOCK
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, ebx / mov dword ptr [esp + 0x10], ebx; DC0: containing function 0x004C36D0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Upper bound 0x7FFF0000 rejects valid key strings in the LAA host's upper 2 GB: inserts would then add duplicate nodes.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1347`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_ins_guard`.

<a id="lf-trie-sp_node_walk_guard"></a>

### `lf.trie.sp_node_walk_guard`: 0x004BCBE0 (detour)

**What it is.** Replaces DICE's recursive "write a node's full key" with an iterative one: at most 64 ancestors, cycle detection, each key bounded by the end pointer DICE ignores, under the global trie lock.

- **Site:** in DC0's function 0x004BCBE0, 40 bytes, at its start; original `8B 44 24 04 56 8B F1`; patch: E9 <rel32 to detour_trie_build_path> + 2 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = node, out, end; ret 8); detour fastcall(node, edx, out, end) - matches (0x4BCC05 ret 8).
- **What it must preserve:** yes; the trampoline is unused by this detour (see TRIE_PARENT_CYCLE)
- **Callers and reach:** 23 per DC0 (resource registry 0x449350 / 0x4409B0, shader DB 0x9A3xxx / 0x9AFxxx / 0x9911xx, many unconfirmed): callers pass out and out + buffer size (e.g. 1024 bytes)
- **Why it exists:** root cause **engine**: DICE's 0x4BCBE0 / 0x4BCB30 never check the end pointer the callers pass (latent overflow) and recurse without a depth limit; with sane data neither matters.
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esp + 4] / push esi / mov esi, ecx; DC0: containing function 0x004BCBE0, 23 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - trie_node_valid rejects nodes at or above 0x7FFF0000 (LAA host) and probes nodes above 0x60000000 with IsBadWritePtr on every node: valid high nodes cut the path short, giving a wrong (truncated) name with no log.
  - A legal chain deeper than 64 nodes is silently truncated.
  - Takes the global spin lock (TRIE_INSERT_LOCK issues).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted (a lock or a path rebuild with no reject path, or dead code: see HK1b-5); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot); changed 2026-11-28 by HK1b: vo.rs detour_node_walk, never installed, is removed.
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1358`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_node_walk_guard`.

<a id="lf-trie-trie_unlink2_guard"></a>

### `lf.trie.trie_unlink2_guard`: 0x004C3678 (guard)

**What it is.** Child re-parenting loop: a misaligned or out-of-range child pointer ends the unlink.

- **Site:** in DC0's function 0x004C3600, 201 bytes, +0x78; original `89 78 0C 8B 40 04`; patch: E9 <rel32 to trie_unlink2_guard_entry> + 1 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop in 0x4C3600 (eax = child, edi = new parent).
- **What it must preserve:** no: on a bad child it jumps to 0x4C36AC, skipping the parent relink block 0x4C3682-0x4C36AB as well as the rest of the loop
- **Callers and reach:** 2 (0x4C36D0, 0x4C3B10)
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov dword ptr [eax + 0xc], edi / mov eax, dword ptr [eax + 4]; DC0: containing function 0x004C3600, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Wrong skip target: should end the loop at 0x4C3682 (relink the parent) instead of 0x4C36AC; as written the new node is never linked in and the old one stays referenced by its parent.
  - Accepts only 0x02000000..0x50000000: any valid node above 0x50000000 (possible once the address space fills, and anywhere in the LAA upper half) is called corrupt and the tree is damaged by the guard itself.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines); HK1b: static (the exe addresses re-read: the targets above); live L2: the site's hit line, and no new CRASH at its function
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1b):** fixed (HK1b).
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot); changed 2026-11-28 by HK1b: a bad child ends the child loop at 0x4C3682 (the parent relink still runs) instead of 0x4C36AC; the 0x50000000 cap is the large-address-aware PTR_END with the readable check.
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1373`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_unlink2_guard`.

<a id="lf-trie-trie_find_ptr_guard"></a>

### `lf.trie.trie_find_ptr_guard`: 0x004C3AA0 (guard)

**What it is.** Trie find: a node pointer that is misaligned, below 16 MB or unprobeable is "not found".

- **Site:** in DC0's function 0x004C3A80, 134 bytes, +0x20; original `3B F3 74 56 F6 46 08 01`; patch: E9 <rel32 to trie_find_ptr_guard_entry> + 3 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop head in 0x4C3A80 (esi = node, ebx = 0).
- **What it must preserve:** yes: re-implements cmp esi,ebx / je 0x4C3AFA (the rel8 je is re-done; the trampoline is never executed); notfound 0x4C3AFA is DICE's
- **Callers and reach:** 1 (0x4C89B0)
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); relative branch in the replaced bytes: 004C3AA2 je 0x4c3afa (re-implemented by the naked entry; the trampoline is not executed); replaced bytes: cmp esi, ebx / je 0x4c3afa / test byte ptr [esi + 8], 1; DC0: containing function 0x004C3A80, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Nodes below 0x01000000 are rejected without a probe; the LAA host can place heap there only below the mapped image, so low risk.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1384`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_find_ptr_guard`.

<a id="lf-trie-trie_leaf_guard"></a>

### `lf.trie.trie_leaf_guard`: 0x004BCBC2 (guard)

**What it is.** Next-leaf descent: a node below 16 MB or unprobeable returns 0.

- **Site:** in DC0's function 0x004BCB90, 71 bytes, +0x32; original `8B C1 83 E0 FC 8B 48 08`; patch: E9 <rel32 to trie_leaf_guard_entry> + 3 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop in 0x4BCB90 (ecx = tagged node pointer); plain ret, result in eax.
- **What it must preserve:** flow yes
- **Callers and reach:** 29 per DC0 (iteration: TreeIncrement users in the registry and shader DB)
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, ecx / and eax, 0xfffffffc / mov ecx, dword ptr [eax + 8]; DC0: containing function 0x004BCB90, 29 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Returns 0, not an end sentinel: callers compare the result with the trie's end node and then read [result+0x10], so 0 is taken as a found node and faults one step later.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1395`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_leaf_guard`.

<a id="lf-trie-trie_next_cycle_guard"></a>

### `lf.trie.trie_next_cycle_guard`: 0x004BCBA3 (guard)

**What it is.** Parent climb: a parent below 0x10000, self or a 2-cycle ends the climb.

- **Site:** in DC0's function 0x004BCB90, 71 bytes, +0x13; original `8B 51 0C 85 D2`; patch: E9 <rel32 to trie_next_cycle_guard_entry>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x4BCB90 (ecx = node).
- **What it must preserve:** yes: re-does the load and test; DONE 0x4BCBD4 returns the current node as DICE does at the root
- **Callers and reach:** as TRIE_LEAF_GUARD
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edx, dword ptr [ecx + 0xc] / test edx, edx; DC0: containing function 0x004BCB90, 29 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Longer cycles still loop forever.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1406`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_next_cycle_guard`.

<a id="lf-trie-trie_ins_ptr_guard"></a>

### `lf.trie.trie_ins_ptr_guard`: 0x004C37A0 (guard)

**What it is.** Trie insert: a bad child pointer ends the sibling scan (ebp = 0) and inserts there.

- **Site:** in DC0's function 0x004C36D0, 933 bytes, +0xD0; original `F6 45 08 01 75 05`; patch: E9 <rel32 to trie_ins_ptr_guard_entry> + 1 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop head in 0x4C36D0 (ebp = child node).
- **What it must preserve:** yes: re-implements test/jne exactly (ZERO 0x4C37A6, ONE 0x4C37AB; the rel8 jne is re-done; the insert trampoline copies only the prologue)
- **Callers and reach:** as TRIE_INSERT_LOCK
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); relative branch in the replaced bytes: 004C37A4 jne 0x4c37ab (re-implemented by the naked entry; the trampoline is not executed); replaced bytes: test byte ptr [ebp + 8], 1 / jne 0x4c37ab; DC0: containing function 0x004C36D0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Upper bound 0x7FFF0000 rejects valid LAA nodes: the scan stops early and a duplicate key is inserted.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1417`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_ins_ptr_guard`.

<a id="lf-trie-trie_key_4bcb5d_guard"></a>

### `lf.trie.trie_key_4bcb5d_guard`: 0x004BCB5D (guard)

**What it is.** appendKey: a bad key pointer writes an empty key.

- **Site:** in DC0's function 0x004BCB30, 92 bytes, +0x2D; original `8B 11 8B C2 8D 70 01`; patch: E9 <rel32 to trie_key_4bcb5d_guard_entry> + 2 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x4BCB30 (ecx = node).
- **What it must preserve:** yes as written (null path writes "" and returns ret 8)
- **Callers and reach:** none at run time: 0x4BCB30 is replaced whole by detour_trie_append_key, which never jumps back into the function
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edx, dword ptr [ecx] / mov eax, edx / lea esi, [eax + 1]; DC0: containing function 0x004BCB30, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Dead code: installed before TRIE_APPEND_KEY_GUARD replaces the whole function; never executed.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines); HK1b: as lf.trie.trie_parent_cycle
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1b):** retired (HK1b).
- **History:** added 3f79ebe 2026-11-26 fix(bfbc1): resolve SP_01_GreenAcres post-ingame freeze and live spawn crashes (levelfix 231/231); changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot); changed 2026-11-28 by HK1b: removed (dead: never executed) - its consts, naked entry and install block are gone; levelfix::install's expected counts are 274 (BFBC1) and 37 (BF1943).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1428`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_key_4bcb5d_guard`.

<a id="lf-trie-trie_append_key_guard"></a>

### `lf.trie.trie_append_key_guard`: 0x004BCB30 (detour)

**What it is.** Bounded replacement of DICE's appendKey (copies up to the end pointer, at most 512 chars).

- **Site:** in DC0's function 0x004BCB30, 92 bytes, at its start; original `F6 41 08 01 56`; patch: E9 <rel32 to detour_trie_append_key>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = node, out, end; ret 8); detour fastcall - matches.
- **What it must preserve:** yes (full replacement; the 4-char inline and pointer key cases reproduced)
- **Callers and reach:** 2 (0x4BCBE0 now replaced, 0x4C3600 unlink)
- **Why it exists:** root cause **engine**: DICE's appendKey ignores the end pointer (latent overflow).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: test byte ptr [ecx + 8], 1 / push esi; DC0: containing function 0x004BCB30, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - trie_node_valid rejects nodes at or above 0x7FFF0000: a valid high node writes an empty key (wrong names, no log).
  - Keys longer than 512 chars are cut silently.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted (a lock or a path rebuild with no reject path, or dead code: see HK1b-5); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1439`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_append_key_guard`.

<a id="lf-trie-trie_find_lock"></a>

### `lf.trie.trie_find_lock`: 0x004C3A80 (detour)

**What it is.** Global trie lock around find.

- **Site:** in DC0's function 0x004C3A80, 134 bytes, at its start; original `83 EC 08 53 55`; patch: E9 <rel32 to detour_trie_find_lock>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(2 stack args, ret 8); detour fastcall - matches.
- **What it must preserve:** yes: trampoline copies sub esp,8 / push ebx / push ebp
- **Callers and reach:** 1 (0x4C89B0)
- **Why it exists:** root cause **data**: No engine race was shown: DICE locks the registry trie with its own reader/writer lock (0x50EC30 shared / 0x50EC70 exclusive around 0x4C89B0 / 0x4C8950 in 0x449210); the corruption signatures point at overwritten memory (TRIE_RC).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: sub esp, 8 / push ebx / push ebp; DC0: containing function 0x004C3A80, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - As TRIE_INSERT_LOCK.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted (a lock or a path rebuild with no reject path, or dead code: see HK1b-5).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1450`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_find_lock`.

<a id="lf-trie-trie_remove_lock"></a>

### `lf.trie.trie_remove_lock`: 0x004C3B10 (detour)

**What it is.** Global trie lock around remove.

- **Site:** in DC0's function 0x004C3B10, 418 bytes, at its start; original `8B 54 24 08 83 EC 08`; patch: E9 <rel32 to detour_trie_remove_lock> + 2 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(2 stack args, ret 8); detour fastcall - matches.
- **What it must preserve:** yes: trampoline copies mov edx,[esp+8] / sub esp,8
- **Callers and reach:** 2 (itself, 0x4C8A10)
- **Why it exists:** root cause **data**: No engine race was shown: DICE locks the registry trie with its own reader/writer lock (0x50EC30 shared / 0x50EC70 exclusive around 0x4C89B0 / 0x4C8950 in 0x449210); the corruption signatures point at overwritten memory (TRIE_RC).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov edx, dword ptr [esp + 8] / sub esp, 8; DC0: containing function 0x004C3B10, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - As TRIE_INSERT_LOCK.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added d667854 2026-11-26 Enforce Trie bounds/locking and stabilize BFBC1 SP_01_GreenAcres past ingame-00; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counters - not counted (a lock or a path rebuild with no reject path, or dead code: see HK1b-5).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1461`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.trie_remove_lock`.

<a id="lf-trie-sp_list_4968_guard"></a>

### `lf.trie.sp_list_4968_guard`: 0x004968C0 (guard)

**What it is.** Resource reference list walk: a bad node, +8 or +8->+0x1C ends the walk.

- **Site:** in DC0's function 0x00496880, 318 bytes, +0x40; original `8B 46 0C 85 C0`; patch: E9 <rel32 to sp_list_4968_guard_entry>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function loop in 0x496880 (esi = list node; two exclusive locks held via 0x50EC70).
- **What it must preserve:** yes: exit 0x4969A2 releases both locks through DICE's scope ends; eax is dead at the loop head
- **Callers and reach:** 2 (0x4969C0 orphan, 0x49CED0)
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esi + 0xc] / test eax, eax; DC0: containing function 0x00496880, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The rest of the list is not visited (reference counts not dropped: leaks).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1472`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_list_4968_guard`.

<a id="lf-trie-sp_pool_4cf9_guard"></a>

### `lf.trie.sp_pool_4cf9_guard`: 0x004CF9A2 (guard)

**What it is.** Vector insert: a bad end pointer (ASCII, misaligned, unprobeable) aborts the insert.

- **Site:** in DC0's function 0x004CF980, 257 bytes, +0x22; original `85 C0 74 0B 8B 48 F8`; patch: E9 <rel32 to sp_pool_4cf9_guard_entry> + 2 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x4CF980, EASTL vector<8-byte>::insert (thiscall, 2 args, ret 8; returns an iterator).
- **What it must preserve:** partly: the good path re-does the 8-byte move; the bad path pops edi/esi/ebx and returns with ret 8 but eax = the bad end pointer
- **Callers and reach:** 1 (0x4D3510, which has 12 callers)
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); relative branch in the replaced bytes: 004CF9A4 je 0x4cf9b1 (re-implemented by the naked entry; the trampoline is not executed); replaced bytes: test eax, eax / je 0x4cf9b1 / mov ecx, dword ptr [eax - 8]; DC0: containing function 0x004CF980, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Returns the corrupt end pointer as the insert's iterator: the caller dereferences it.
  - Its 7-byte patch covers 0x4CF9A2-0x4CF9A8, so SP_4CF9A6_GUARD (installed later at 0x4CF9A6) never matches its bytes and never installs.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1483`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_pool_4cf9_guard`.

<a id="lf-trie-sp_trie_4c8950_guard"></a>

### `lf.trie.sp_trie_4c8950_guard`: 0x004C8950 (guard)

**What it is.** Case-insensitive insert wrapper: a this below 0x10000 returns a null iterator.

- **Site:** in DC0's function 0x004C8950, 94 bytes, at its start; original `8B 44 24 08 81 EC 00 04 00 00`; patch: E9 <rel32 to sp_trie_4c8950_guard_entry> + 5 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = trie, out, name; ret 8) at the entry.
- **What it must preserve:** yes: re-does mov eax,[esp+8] / sub esp,0x400; null path writes 0 to *out and ret 8
- **Callers and reach:** 8-16 (resource registry 0x449210, 0x4DA610, 0x4DBBE0, shader DB 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70)
- **Why it exists:** root cause **data**: ecx = 0x38: a caller passes &null->trie (the trie at +0x38 of an absent object; e.g. 0x9AF51B / 0x9B008E take [vector element]+0x38 in the shader-database layer, 0x9ADE3D [esi+0x38]). The owning object is missing for BFBC1 levels whose PC databases are unreferenced (bfbc1.md).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / install: reference the PC (Dx9/10/11) databases from every BFBC1 level so the shader-database objects exist
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esp + 8] / sub esp, 0x400; DC0: containing function 0x004C8950, 16 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - DICE's wrapper also copies the name into a 1024-byte stack buffer with no bound; a name of 1024+ chars overflows the stack, which this guard does not cover.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 26d94fa 2026-11-26 Guard Trie::find (0x004C8950) against null-parent this=0x38 during SP level load; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1494`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_4c8950_guard`.

<a id="lf-trie-sp_trie_4c89b0_guard"></a>

### `lf.trie.sp_trie_4c89b0_guard`: 0x004C89B0 (guard)

**What it is.** Case-insensitive find: a this below 0x10000 returns 0.

- **Site:** in DC0's function 0x004C89B0, 90 bytes, at its start; original `8B 44 24 04 81 EC 00 04 00 00`; patch: E9 <rel32 to sp_trie_4c89b0_guard_entry> + 5 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = trie, name; ret 4).
- **What it must preserve:** yes: re-does the 2 instructions; null returns 0
- **Callers and reach:** 28 per DC0
- **Why it exists:** root cause **data**: ecx = 0x38: a caller passes &null->trie (the trie at +0x38 of an absent object; e.g. 0x9AF51B / 0x9B008E take [vector element]+0x38 in the shader-database layer, 0x9ADE3D [esi+0x38]). The owning object is missing for BFBC1 levels whose PC databases are unreferenced (bfbc1.md).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / install: reference the PC (Dx9/10/11) databases from every BFBC1 level so the shader-database objects exist
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esp + 4] / sub esp, 0x400; DC0: containing function 0x004C89B0, 28 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Returns 0, while callers compare with the trie's end node (e.g. 0x449282 cmp eax,[esi+0x1C]); 0 is taken as found and [0+0x10] is read.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added a03c870 2026-11-26 fix(bfbc1): guard all 5 sibling Trie methods against null-parent this pointers; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1505`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_4c89b0_guard`.

<a id="lf-trie-sp_trie_4c8a10_guard"></a>

### `lf.trie.sp_trie_4c8a10_guard`: 0x004C8A10 (guard)

**What it is.** Case-insensitive remove: a this below 0x10000 returns 0.

- **Site:** in DC0's function 0x004C8A10, 83 bytes, at its start; original `8B 44 24 04 81 EC 00 04 00 00`; patch: E9 <rel32 to sp_trie_4c8a10_guard_entry> + 5 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = trie, name; ret 4).
- **What it must preserve:** yes
- **Callers and reach:** 10 per DC0
- **Why it exists:** root cause **data**: ecx = 0x38: a caller passes &null->trie (the trie at +0x38 of an absent object; e.g. 0x9AF51B / 0x9B008E take [vector element]+0x38 in the shader-database layer, 0x9ADE3D [esi+0x38]). The owning object is missing for BFBC1 levels whose PC databases are unreferenced (bfbc1.md).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / install: reference the PC (Dx9/10/11) databases from every BFBC1 level so the shader-database objects exist
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esp + 4] / sub esp, 0x400; DC0: containing function 0x004C8A10, 10 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added a03c870 2026-11-26 fix(bfbc1): guard all 5 sibling Trie methods against null-parent this pointers; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters').
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1516`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_4c8a10_guard`.

<a id="lf-trie-sp_trie_4c8a70_guard"></a>

### `lf.trie.sp_trie_4c8a70_guard`: 0x004C8A70 (guard)

**What it is.** Null-this guard on an unreferenced trie method.

- **Site:** in DC0's function 0x004C8A70, 94 bytes, at its start; **DC0 does not confirm this function**; original `8B 44 24 04 81 EC 00 04 00 00`; patch: E9 <rel32 to sp_trie_4c8a70_guard_entry> + 5 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx, 1 arg; ret 4).
- **What it must preserve:** yes
- **Callers and reach:** 0: DC0 marks 0x4C8A70 UNCONFIRMED (found by prologue, nothing references it); no direct call or pointer to it in the exe
- **Why it exists:** root cause **data**: ecx = 0x38: a caller passes &null->trie (the trie at +0x38 of an absent object; e.g. 0x9AF51B / 0x9B008E take [vector element]+0x38 in the shader-database layer, 0x9ADE3D [esi+0x38]). The owning object is missing for BFBC1 levels whose PC databases are unreferenced (bfbc1.md).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / install: reference the PC (Dx9/10/11) databases from every BFBC1 level so the shader-database objects exist
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov eax, dword ptr [esp + 4] / sub esp, 0x400; DC0: containing function 0x004C8A70, 0 callers, status ok, confirmed False.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Hooks a function nothing references: dead.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: as lf.trie.trie_parent_cycle
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1b):** retired (HK1b).
- **History:** added a03c870 2026-11-26 fix(bfbc1): guard all 5 sibling Trie methods against null-parent this pointers; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: removed (dead: never executed) - its consts, naked entry and install block are gone; levelfix::install's expected counts are 274 (BFBC1) and 37 (BF1943).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1527`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_4c8a70_guard`.

<a id="lf-trie-sp_trie_4c8ad0_guard"></a>

### `lf.trie.sp_trie_4c8ad0_guard`: 0x004C8AD0 (detour)

**What it is.** Trie clear: null-this check plus the global trie lock.

- **Site:** in DC0's function 0x004C8AD0, 223 bytes, at its start; original `83 EC 0C 53 56 8B F1`; patch: E9 <rel32 to detour_trie_clear_lock> + 2 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = trie, 2 args; ret 8); detour_trie_clear_lock fastcall(this, edx, a, b) - matches.
- **What it must preserve:** yes: trampoline copies sub esp,0xC / push ebx / push esi / mov esi,ecx
- **Callers and reach:** 2 (0x4496C0, 0x9C25F0 which clears tries at +0x20 / +0x38 / +0x50 of a shader-database object)
- **Why it exists:** root cause **data**: ecx = 0x38: a caller passes &null->trie (the trie at +0x38 of an absent object; e.g. 0x9AF51B / 0x9B008E take [vector element]+0x38 in the shader-database layer, 0x9ADE3D [esi+0x38]). The owning object is missing for BFBC1 levels whose PC databases are unreferenced (bfbc1.md).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / install: reference the PC (Dx9/10/11) databases from every BFBC1 level so the shader-database objects exist
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: sub esp, 0xc / push ebx / push esi / mov esi, ecx; DC0: containing function 0x004C8AD0, 2 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The naked sp_trie_4c8ad0_guard_entry written for this site is unused; the Rust detour is installed instead.
  - Global spin lock (TRIE_INSERT_LOCK issues).
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added a03c870 2026-11-26 fix(bfbc1): guard all 5 sibling Trie methods against null-parent this pointers; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the unused naked entry sp_trie_4c8ad0_guard_entry is removed (the Rust detour stays).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1538`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_4c8ad0_guard`.

<a id="lf-trie-sp_trie_4c8c80_guard"></a>

### `lf.trie.sp_trie_4c8c80_guard`: 0x004C8C80 (detour)

**What it is.** Trie compact: null-this check plus the global trie lock.

- **Site:** in DC0's function 0x004C8C80, 335 bytes, at its start; original `81 EC F4 00 00 00`; patch: E9 <rel32 to detour_trie_compact_lock> + 1 x 90.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** thiscall(ecx = trie, 0 args, plain ret); detour fastcall(this, edx) - matches.
- **What it must preserve:** yes: trampoline copies sub esp,0xF4
- **Callers and reach:** 7 (0x98F6F0, 0x98FAD0, 0x98FE00, 0x9C7F20, 0x9C8120, 0x9C8370, 0x9D3D70 shader DB)
- **Why it exists:** root cause **data**: ecx = 0x38: a caller passes &null->trie (the trie at +0x38 of an absent object; e.g. 0x9AF51B / 0x9B008E take [vector element]+0x38 in the shader-database layer, 0x9ADE3D [esi+0x38]). The owning object is missing for BFBC1 levels whose PC databases are unreferenced (bfbc1.md).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / install: reference the PC (Dx9/10/11) databases from every BFBC1 level so the shader-database objects exist
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: sub esp, 0xf4; DC0: containing function 0x004C8C80, 7 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - The naked sp_trie_4c8c80_guard_entry is unused.
  - Global spin lock.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added a03c870 2026-11-26 fix(bfbc1): guard all 5 sibling Trie methods against null-parent this pointers; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the unused naked entry sp_trie_4c8c80_guard_entry is removed (the Rust detour stays).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1549`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_trie_4c8c80_guard`.

<a id="lf-trie-sp_4cf9a6_guard"></a>

### `lf.trie.sp_4cf9a6_guard`: 0x004CF9A6 (guard)

**What it is.** Second guard on the same vector insert.

- **Site:** in DC0's function 0x004CF980, 257 bytes, +0x26; original `8B 48 F8 89 08`; patch: E9 <rel32 to sp_4cf9a6_guard_entry>.
- **Gate:** era: bf1943+bfbc1 (trie::install returns unless the start mode is a console port) (era `console`).
- **Convention:** mid-function in 0x4CF980.
- **What it must preserve:** n/a: never installed
- **Callers and reach:** as SP_POOL_4CF9_GUARD
- **Why it exists:** root cause **data**: The trie functions are DICE's shared radix trie (resource registry 0x449210 under its reader/writer lock at +0x2C; the shader databases 0x9C3A30 / 0x9C3F60 / 0x9C4490 / 0x9D3D70). Stock BFBC2 never faults here. The faults appear only with BFBC1 data and carry ASCII ("obje", "data") and 0x0101 patterns in pointers: overwritten memory, not a race. Likely causes: names overflowing DICE's unbounded path build (0x4BCBE0 -> 0x4BCB30 ignore the end pointer) and misread databases (bfbc1.md: mp_beachhead_day1 keeps the Xbox shaders partition, two big-endian Xbox databases typed Dx9).
- **The fix that would retire it:** the BFBC1 conversion pipeline (battlefield-opfor BFBC1 CLI toolchain, DBX conversion) / shader DB staging: no big-endian or Xbox database typed as a PC one; resource and shader names within DICE's lengths; then prove with a build where these guards count zero hits
- **Evidence:** spec rules MOD-FIX-2 (`<suite>/spec/engine/module.md`); replaced bytes: mov ecx, dword ptr [eax - 8] / mov dword ptr [eax], ecx; DC0: containing function 0x004CF980, 1 callers, status ok, confirmed True.
- **OPFOR:** absent (OPFOR C++ has no BFBC1 / console-port guards)
- **Risks and defects found by HK0:**
  - Never installs: 0x4CF9A6 lies inside SP_POOL_4CF9_GUARD's 7-byte patch (0x4CF9A2-0x4CF9A8), installed first, so bytes_match fails; the install count is short by one on every console-era start.
- **How it is verified:** static: entry vs replaced bytes and CONT/SKIP checked against the disassembly; live: count hits on a BFBC1 level before and after the converter fix (a guard with zero hits after the fix is retired); HK1b: live L2 - the host log's 'levelfix hit 0x........ <id>: N' lines; HK1b: cargo test opfor-host levelfix::ptr::tests; live L2: no guard hit for valid memory above 0x7FFF0000 (the hit lines)
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 68d3323 2026-11-26 Initial Battlefield OPFOR Rust workspace: host, VFS, launcher, Setup.exe, and pure-Rust BFBC1/BF1943 CLI toolchain; changed 911dea4 2026-11-27 Port runtime features, Stock-MP Bots Layer, console aimer CLI, modularize levelfix, and wire MIT xenolith crates; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1b: hit counter - its reject path calls levelfix::hits (opfor_guard_hit / note_hit); the count is logged at each level start and at exit (levelfix.md, 'Hit counters'); changed 2026-11-28 by HK1b: the pointer test is levelfix::ptr's large-address-aware rule (PTR_MIN 0x10000 .. PTR_END 0xFFFE0000): the old 0x7FFF0000 cap and the 0x400000 / 0x01000000 / 0x02000000 floors are gone, and no range below 0x60000000 is trusted without the readable check (opfor_is_bad_* or, where the guard had none, opfor_ptr_bad_slot).
- **Code:** `crates/opfor-host/src/levelfix/trie.rs:1560`. **Table record:** `<suite>/spec/engine/patch_sites/levelfix_trie.toml`, id `lf.trie.sp_4cf9a6_guard`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/levelfix_trie.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
