---
title: "Host patches: level-fix guards"
type: reference
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Host patches: level-fix guards

Covers: level-fix guards: what they are, why they exist, how they retire.

**Static only:** checked against the executable and its decompiled database, not in a live run. 275 sites in `crates/opfor-host/src/levelfix/`:
retire 203, fix 47, replace 15, keep 10. The sites, one by one:
[levelfix-vo.md](levelfix-vo.md) (148), [levelfix-havok.md](levelfix-havok.md) (53),
[levelfix-net.md](levelfix-net.md) (32), [levelfix-trie.md](levelfix-trie.md) (28),
[levelfix-render-ui.md](levelfix-render-ui.md) (14).

## What they are
The engine was written for DICE's data. Levels converted from other builds (BFBC1 from the Xbox 360, BF1943 from the
Xbox 360, the console Onslaught ports) reach engine paths with nulls and shapes DICE's data never produced, and the
engine faults. A level-fix guard is a hook at the faulting instruction or function that skips the work, substitutes
a default, or returns early when the condition holds. Most are mid-function guards: a jump to a naked entry that
re-does the replaced instructions, tests, and goes on to the original continuation or a skip label.

## How they are installed
`levelfix::install(initial_mode)` runs once at host start, before the engine's first instruction, from the era the
host starts in. That gives three gating levels:

| Era | Count | Guards |
|---|---|---|
| Every era | 7 | the static-model-group part set-up 0x8F4720, the voice-over walk 0x6EA340, the texture bindings 0x9BC68E / 0x9BC661, the string compare 0x4304D0, and the helpers |
| BF1943 and BFBC1 | 29 | the trie and pool guards, the voice-over list walk |
| BFBC1 alone | 239 | everything else, most added on 2026-11-26 while bringing up BFBC1's first single-player level (SP_01) |

An era switch inside the process (the in-game era menu) does not change the set. Nearly all the BFBC1 guards sit on
generic paths (animation, physics, resources, soldiers, the HUD), so they also run on BFBC1's multiplayer maps. Only
0xE6A710 (AI) looks single-player-only in practice. Single-player missions are out of scope by the authoring ruling;
the guards are not.

## Why they exist: the root causes (HK0)
Read from DC0's callers, 246 of the 275 come from **our converted data**, 6 from **fragile engine code**, and 20 are
**unknown**. Under the conversion-depth rule each data guard is a symptom: the converter must be fixed, and the
guard retired once a build proves the fix.

| Class | Where | The fix |
|---|---|---|
| The BFBC1 soldiers' CharacterPhysics is null; the constructor 0xB110E0 builds the character anyway, and 17 guards follow | havok | the BFBC1 DBX upgrade: a full CharacterPhysicsData, or BFBC2's DefaultSoldierPhysics; one check at the factory 0xB12330 meanwhile |
| The AI settings holder [0x18903E8] has null sub-objects in the BFBC1 port; our own kill switch 0xEFB240 leaves the Kynapse world without nav data | vo | ship a complete PC `AI/Settings`; remove the kill switch |
| BFBC1 ANT animation: one missing-asset chain | vo | the BFBC1 animation conversion |
| Havok packfiles the 4.6.1 -> 5.5.0 port fails (5 of 226), passed through unconverted | havok | the packfile port |
| Unresolved references: blueprints, model groups, vehicle / rotor / wheel / weapon components, soldier data, weather, sounds | vo, net, havok | the suite's reference and closure checks run on BFBC1 output |
| No shader-database layer for BFBC1 levels; texture handles never resolved in WW2 / console shader entries | render, trie | stage PC shader databases; check program texture records against the level's textures |
| Memory overwrite (ASCII text in trie node pointers), not a race: DICE's trie lock is in place | trie | find the writer |

## Hit counters (round HK1b, 2026-11-28)
Every guard with a reject path counts it. `crates/opfor-host/src/levelfix/hits.rs`:
- **Naked guards:** each reject path (the `push {skip}` / `{exit}` / `{zero}` / `{null_ret}` / `{notfound}` exits,
  the early `ret` of an entry that also has a `push {cont}` exit, and a hand-checked label in 40 irregular entries)
  runs `call {hit}` first. `opfor_guard_hit` keeps every register and the flags and passes its return address to
  `note_hit`, which charges the registered entry holding that address. `hooks::install_detour` registers every
  entry with its exe site, so the count belongs to a site.
- **Rust guards** (`detour_*` in havok, net, render, vo) call `hits::note_hit(<their own fn>)` on their reject
  branch.
- **Logged** non-zero, cumulative for the session: at every level start (`start_queue`, "levelfix hits (before
  '<level>')") and at exit (an `atexit` handler, written synchronously: "levelfix hit 0x<site> <id>: N").
- **Not counted:** the texture-view checks (0x9BC68E / 0x9BC661), the Onslaught string compare 0x4304D0 (an
  extension), the trie locks and the path rebuild (no reject path), and the dead parent-cycle guard (HK1b-5).

The L2 run reads these lines: a guard retires when an L3 run of the same levels shows no line for it.

## What is wrong with them today
- **None counted its hits** (until HK1b, above).
- **They rejected valid memory** (fixed in HK1b). The host is large-address-aware, yet many guards treated pointers at
  or above 0x7FFF0000, and some below 0x01000000 or 0x400000, as bad. Now one rule, `levelfix/ptr.rs`: a pointer is
  plausible in `PTR_MIN` 0x10000 .. `PTR_END` 0xFFFE0000 (the asm guards use the two constants as operands, the Rust
  guards `ptr::plausible` / `in_user_range`), and every plausible pointer is then asked whether it is readable: the
  old "below 0x60000000 is trusted" fast path is gone, and the 7 guards that had only a range test call
  `ptr::opfor_ptr_bad_slot` (registers and flags kept). 28 asm guards and 3 Rust ones changed; test
  `levelfix::ptr::tests`.
- **Some break the engine's bookkeeping:** wrong skip labels, leaks, a skipped load-depth decrement, a skipped
  resolved flag, an undefined return register. Each is listed in its site's section.
- **Blanket guards on shared helpers.** These sit on the null-this array getter 0x13FC1F0, the resource-proxy load
  0x459530, the free wrappers, stricmp, the transform getter 0xAA72E0 and hkpWorld::removeEntity 0xCB22B0. Each
  should move to the caller that passes the null.
- **The IsBad*Ptr helpers are risky.** They are racy, and they swallow guard pages.
- **The vectored exception handler logs too much.** It is registered first, so it logs every first-chance fault,
  including the IsBad*Ptr probes.

## How they retire
1. **HK1b** gives every guard a hit counter, fixes the mechanical bugs, and removes the dead guards.
2. **L2** is a live run of SP_01, a Gold Rush map and a BF1943 map. It gives the hit list: which guards fire at all.
3. **Fix the converter.** Each class above gets its fix in the suite / xenolith, proven by a build.
4. **Retire the guard.** When an L3 run shows zero hits, retire the guards of that class. Each keeps its table record
   (`status = "retired"`) and its trail section, with the retirement in its history.

## Sources
- `<suite>/spec/engine/module.md` MOD-FIX-1 (the retired OPFOR DLL's guards), MOD-FIX-2 (these), MOD-SITE-1 (the table);
  `<suite>/spec/engine/crashes.md`; `<suite>/spec/engine/loading.md` (LOAD-PART-4), `rendering.md` (RNDR-DRAW-6/7),
  `levels.md` (LEVEL-MG-3, LEVEL-OBJ-2).
- The table: `<suite>/spec/engine/patch_sites/levelfix_*.toml`.
- ../../research/rounds/HK0_REPORT_2026-11-27.md.
