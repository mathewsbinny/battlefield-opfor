# Persistence: unlocks, licences, the stats listener, the profile identity

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 5 sites: 3 keep, 2 fix.

The offline career (PERS-*, MOD-PERS-1): `Unlocks::compute` (0x8639D0), `Unlocks::applyLicenses` (0x8527D0), the
stats listener's commit slot (a run-time vtable slot), the client's join message (0x55DFB0, name and clan tag) and
the offline identity slot (0x1433B3C).

**HK0's findings.**
- 0x8527D0 calls its grant with "unlock all" in every era: every licensed item (progression, SPECACT, Limited
  Edition, Veteran, kit shortcuts) and all five promo bits, skipping OPFOR's item +0x3C filter and the rank-table
  check, with no per-level gate and no `[redeemed]` record. That breaks the Vietnam licence and WW2 licence rulings.
  OPFOR's behaviour is right: Vietnam items only on the opt-in, every licence item only on WW2 levels.
- The listener slot `*(*0x1566B68) + 0x20` is written without checking what it holds; it sits in a shared vtable, and
  the saved original is a once-only cell, so a later listener of another class would get the first class's method.
  Its only caller is the finalizer 0x84CB90 (at 0x84CBF6): redirect that call (0x84CBF4) instead.
- With no profile.ini the default clan tag is "OPFOR", five characters, past the game's four-character rule.

## Hooks DC0 shows we need but do not have

- **OPFOR's [unlocks] all_progression: a second stats object (alloc 0x420DB0, ctor 0x7E9960 with service+0x24 definitions, size 0x140F8) with every kit-score bucket (mgr+0x12F8, 11 entries) at 1e8, run through Unlocks::compute; 0x7D6BF0 stats get for the join log** 0x007E9960 / 0x00420DB0 / 0x007D6BF0: absent in bfo (replaced by the unconditional unlock-all in apply_licenses)
- **OPFOR CheckPromoBits: confirms u12 is bit 7 in the rank table before any promo bit is set; [redeemed] keys in profile.ini record redeemed codes** unlocks manager +0x1324 / +0x1328 (rank table, stride 0x3C): absent: bfo sets the five promo bits unconditionally and the redeem dialog records nothing
- **OPFOR grants licence items per hosted level: 'nam' with [patches] vietnam, every licence item on WW2 levels only, nothing extra on a stock level after a WW2 one** n/a (PersistenceLevelStarted / PersistenceFindServer): absent: bfo has no per-level / per-era licence policy
- **MOD-IN-1: the global pad update (6 bytes): XInput in the console layout, IDB_Rtopleft / IDB_Rtopright, returns to 0x7D2509** 0x007CC4A0: absent in bfo (the pad is read by DICE's DirectInput path)
- **MOD-IN-1: joystick yaw / pitch scale setters (player input vtable 0x142F418 slots +0x4C / +0x50; field +0xB4 / +0xB8) held at 1 while a pad is in use, OPFOR applying the console formula itself (Sensitivity3/4/5 via 0x80D0C0)** 0x007CC820 / 0x007CC840: absent; and padaimer always gets scale 1.0
- **MOD-IN-1: pad events and a virtual mouse in the menus through the Apt manager** 0x00F82020 / 0x00F82050 / 0x01BE9C5C: not found in bfo's sources
- **MOD-IN-1: interaction-prompt and hint key names name the pad binding while the pad is in use** 0x0059F6C0 / 0x00758800: absent in bfo
- **FLEXnet licence code 0x11D743B resolves WS2_32 / WSOCK32 / icmp.dll functions by name (strings 0x152CC08-0x152CD3C): connect, send, gethostbyname, getservbyname, IcmpSendEcho ...** GetProcAddress-resolved (icmp.dll!IcmpSendEcho -> iphlpapi): IcmpSendEcho is not in the guarded table (only IcmpSendEcho2); everything else it resolves forwards to guarded ws2_32 exports (wsock32 connect/sendto/gethostbyname are forwarders)

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`pers.persistence.unlocks_compute`](#pers-persistence-unlocks_compute) | 0x008639D0 | detour | all | **keep** | 2 |
| [`pers.persistence.apply_licenses`](#pers-persistence-apply_licenses) | 0x008527D0 | detour | all | **fix** | 5 |
| [`pers.persistence.listener_commit_slot`](#pers-persistence-listener_commit_slot) | run-time: *(*(0x01566B68)) + 0x20 | vtable_slot | all | **fix** | 4 |
| [`pers.profile.client_send_join`](#pers-profile-client_send_join) | 0x0055DFB0 | detour | all | **keep** | 2 |
| [`pers.profile.identity_slot`](#pers-profile-identity_slot) | 0x01433B3C | vtable_slot | all | **keep** | 1 |

## Trail, site by site

<a id="pers-persistence-unlocks_compute"></a>

### `pers.persistence.unlocks_compute`: 0x008639D0 (detour)

**What it is.** On the join call (stats null) fills the player's stats object from user/stats.txt through 0x848AC0 (find) / 0x7D26C0 (set) and runs the unlock computation with it; also arms the stats-commit slot hook.

- **Site:** in DC0's function 0x008639D0 (Unlocks::compute), 387 bytes, at its start; original `81 EC 68 01 00 00`; patch: E9 <rel32 to detour_unlocks_compute> + 1 x 90 (trampoline: the sub esp,168h verbatim, no relative branch).
- **Gate:** always (era `all`).
- **Convention:** thiscall(ecx=unlocks manager, 2 stack args player, stats; ret 8) - detour is fastcall(mgr, edx, player, stats) with callee cleanup: matches.
- **What it must preserve:** ecx/stack args passed through; callee-saved registers by the Rust ABI; yes
- **Callers and reach:** 3 per DC0: the server join 0x865D70 (stats = null: defaults only), 0x866000, and the stats-service answer handler 0x86BEB0 (stats filled)
- **Why it exists:** root cause **engine**: offline the EA stats service never answers, so 0x86BEB0 never runs compute with real stats
- **Evidence:** spec rules MOD-PERS-1 (`<suite>/spec/engine/module.md`), PERS-JOIN-1 (`<suite>/spec/engine/persistence.md`); DC0 0x8639D0 Unlocks::compute ret 8 at 0x863B50; persistence.md / module.md MOD-PERS-1 row 0x8639D0.
- **OPFOR:** src/dll/persistence.cpp:306 UnlocksComputeDetour - same core; bfo lacks all_progression (MaxStats: 0x420DB0 alloc + 0x7E9960 ctor), the promo-bit check against the rank table (mgr+0x1324/+0x1328) and the 0x7D6BF0 diagnostic reads
- **Risks and defects found by HK0:**
  - No fault containment: a bad player pointer reads player+0x20 as a C string with no bound (from_ansi_ptr caps at 4096) - OPFOR's version is no safer here, but the bfo host has no SEH at all.
  - The local-player test is by name ('Human player' or the profile name); a bot carrying the profile name would also get the human's stats (same in OPFOR).
- **How it is verified:** static: prologue bytes match (sites_raw); live: 'persist: loaded N local stats' then unlock bits on the kit screens after a join
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/persistence.rs:146`. **Table record:** `<suite>/spec/engine/patch_sites/persistence.toml`, id `pers.persistence.unlocks_compute`.

<a id="pers-persistence-apply_licenses"></a>

### `pers.persistence.apply_licenses`: 0x008527D0 (detour)

**What it is.** After the original, sets unlock bits in the state (+0x94 words, +0x9C count, +0xA4 changed).

- **Site:** in DC0's function 0x008527D0 (Unlocks::applyLicenses), 427 bytes, at its start; original `83 EC 08 83 7C 24 0C 00`; patch: E9 <rel32 to detour_apply_licenses> + 3 x 90 (trampoline: sub esp,8 / cmp [esp+0Ch],0 verbatim; no relative branch; the copied cmp reads esp+0xC relative to the trampoline's own esp, which equals the original's: correct).
- **Gate:** always (no ini, no era test) (era `all`).
- **Convention:** thiscall(ecx=licence table, 3 stack args player, stats, state; ret 0Ch); detour fastcall with 3 stack args: matches.
- **What it must preserve:** yes
- **Callers and reach:** 1 per DC0: Unlocks::compute 0x8639D0
- **Why it exists:** root cause **n/a**: policy hook, not a fault
- **Evidence:** spec rules ERA-LIC-1 (`<suite>/spec/engine/gamemodes.md`), MOD-PERS-1 (`<suite>/spec/engine/module.md`), PERS-LIC-1 (`<suite>/spec/engine/persistence.md`); code comment persistence.rs:418 'Unlock all ... by default across every era'; OPFOR persistence.cpp:346-399, 469-492 (PersistenceLevelStarted per level); memory: vietnam-owned-ruling, ww2-license-ruling.
- **OPFOR:** src/dll/persistence.cpp:401 ApplyLicensesDetour - DIFFERS: OPFOR grants only 'nam' items ([patches] vietnam, default on) or, on a WW2 level only, every licence item; promos only when redeemed and only after CheckPromoBits confirmed u12 = bit 7
- **Risks and defects found by HK0:**
  - grant_licensed(table, state, None, true) unlocks EVERY item in every category in every era - progression items included and every licence item (SPECACT kits, Limited Edition, Veteran, kit shortcut packs): this contradicts the user's rulings (Vietnam owned ruling: SPECACT etc. stay excluded; WW2 licence ruling: the stock game grants no licence items) and the module's own doc comment ('nam on Vietnam, WW2 weapons on 1943').
  - With unlock_all the item+0x3C test OPFOR makes (only items that are unlock entries) is skipped, so items whose +0x4C bit field is not an unlock bit can still set bits below bit_count.
  - The five promo bits (3, 11, 19, 15, 7) are set unconditionally and never verified against the rank table (OPFOR CheckPromoBits: u12 must be bit 7) - a different Weapons.dbx order sets wrong bits.
  - No [redeemed] record and no [unlocks] all_progression switch: the Redeem Code dialog is cosmetic.
  - No fault containment around the category / item walk (OPFOR wraps it in SEH and GuardEnter).
- **How it is verified:** static review; live: stock BFBC2 level, SPECACT kit items must stay locked; Vietnam: nam items unlocked; WW2 level: licence items unlocked
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/persistence.rs:157`. **Table record:** `<suite>/spec/engine/patch_sites/persistence.toml`, id `pers.persistence.apply_licenses`.

<a id="pers-persistence-listener_commit_slot"></a>

### `pers.persistence.listener_commit_slot`: run-time: *(*(0x01566B68)) + 0x20 (vtable_slot)

**What it is.** Writes the local player's stats to user/stats.txt at round end before the original upload call.

- **Site:** the listener class's commit method (not known statically; the listener is registered at run time into server singleton 0x1566B18 +0x50); patch: 4-byte pointer to detour_stats_commit, written by write_code on the first Unlocks::compute.
- **Gate:** installed at run time, first join (from inside detour_unlocks_compute) (era `all`).
- **Convention:** thiscall(ecx=listener, 2 stack args stats, flag=1) from stats finalize 0x84CB90 at 0x84CBF6 (mov eax,[edx+20h]; call eax); detour fastcall(listener, edx, stats, flag) cleans 8: matches.
- **What it must preserve:** yes
- **Callers and reach:** the only call through +0x20 found: stats finalize 0x84CB90 (6 callers: save 0x687EC0, 0x84F2E0, 0x853AA0, 0x858560, 0x858590, 0x86FAD0), once per stats object whose +0x140F0 changed flag is set
- **Why it exists:** root cause **n/a**.
- **A better hook:** Either verify the slot (value inside .text, log the vtable address) and key ORIG_COMMIT by vtable, or move the hook to a fixed point: the call site 0x84CBF4 (8B CF FF D0: mov ecx,edi / call eax) in stats finalize 0x84CB90, which sees every committed stats object (esi+0x18) - a call redirect needs no run-time vtable write.
- **Evidence:** spec rules MOD-PERS-1 (`<suite>/spec/engine/module.md`), MOD-HOOK-3 (`<suite>/spec/engine/module.md`); exe 0x84CB90: listener = singleton(0x547BF0)+0x50, push 1 / push stats / call [vtbl+0x20] at 0x84CBEC-0x84CBF6; module.md open question: 'The persistence listener slot ... written without checking what they held (MOD-HOOK-3)'.
- **OPFOR:** src/dll/persistence.cpp:210 HookStatsCommit - same idea; OPFOR clears the saved original when the write fails
- **Risks and defects found by HK0:**
  - The slot's current value is never checked: no test that it points into the exe's code (0x401000-0x1400000) or that it is not already our detour; a different listener object (another class, or a later server's) would get its slot overwritten blindly.
  - The write patches the class vtable in .rdata, i.e. every object of that class, and ORIG_COMMIT keeps the first class's method forever (OnceLock): if a later session registers a listener of another class, its commit calls the first class's method with the wrong this.
  - ORIG_COMMIT is set before the write and never cleared if write_code fails, so the hook is never retried and the stats are never saved (OPFOR resets g_commitOriginal).
  - save_stats walks the stats map (+0xA0 first node, +0x9C anchor, node +0x10 name, +0x14 value) with no fault containment (OPFOR: SEH around ReadStatsRaw).
- **How it is verified:** live: 'persist: hooked stats commit vtable slot' then 'persist: saved N stats' at round end; static: log the slot's previous value
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/persistence.rs:191`. **Table record:** `<suite>/spec/engine/patch_sites/persistence.toml`, id `pers.persistence.listener_commit_slot`.

<a id="pers-profile-client_send_join"></a>

### `pers.profile.client_send_join`: 0x0055DFB0 (detour)

**What it is.** Sets client+0x1604 (player name String) and the online profile's clan tag (0x59EDD0 on *(0x15713D8+0x54)) from user/profile.ini before the join message is built; also marks the scene InMatch.

- **Site:** in DC0's function 0x0055DFB0 (Client::sendJoin), 1140 bytes, at its start; original `55 8B EC 83 E4 F8`; patch: E9 <rel32> + 1 x 90 (trampoline push ebp / mov ebp,esp / and esp,-8 verbatim: position independent).
- **Gate:** always (era `all`).
- **Convention:** thiscall(ecx=client), no stack args, plain ret (0x55E429); detour fastcall(client, edx): matches.
- **What it must preserve:** yes
- **Callers and reach:** 0 direct per DC0 (a virtual method)
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-PERS-1 (`<suite>/spec/engine/module.md`), NET-JOIN-1 (`<suite>/spec/engine/network.md`); exe 0x55E429 ret (no stack args); network.md:94 join built from client+0x1604.
- **OPFOR:** src/dll/profile.cpp:133 ClientSendJoinDetour - same
- **Risks and defects found by HK0:**
  - The default clan tag when profile.ini has none is "OPFOR" (5 characters, never passed through clean_tag), breaking the game's own 4-character rule the module enforces elsewhere; OPFOR's default is empty.
  - An invalid dialog name becomes 'Player' instead of keeping the previous name (OPFOR keeps it and logs the rejection).
- **How it is verified:** live: 'profile: Client::sendJoin as <name> [<tag>]' and the scoreboard tag
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/profile.rs:181`. **Table record:** `<suite>/spec/engine/patch_sites/persistence.toml`, id `pers.profile.client_send_join`.

<a id="pers-profile-identity_slot"></a>

### `pers.profile.identity_slot`: 0x01433B3C (vtable_slot)

**What it is.** Replaces 'Human player' in the offline identity's out+8 name with the profile name.

- **Site:** the slot must hold 0x00841930; 30 19 84 00 (0x00841930); patch: pointer to detour_identity, only when the slot holds 0x00841930.
- **Gate:** always (era `all`).
- **Convention:** thiscall(ecx=self, 2 stack args arg, out; ret 8 at 0x84199C) -> bool; detour fastcall(self, edx, arg, out): matches.
- **What it must preserve:** yes
- **Callers and reach:** virtual (0 direct); used by the server's player records and the scoreboard
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-CNT-1 (`<suite>/spec/engine/module.md`), MOD-PERS-1 (`<suite>/spec/engine/module.md`); exe slot 0x1433B3C holds 0x841930 (only reference to 0x841930); string 'Human player' 0x1433338.
- **OPFOR:** src/dll/profile.cpp:105-130 IdentityDetour - same, including the slot-value check
- **Risks and defects found by HK0:**
  - The NUL is written at out+8+n with n up to 0x80 (out+0x88) - safe only because clean_name caps names at 20; strncpy_s(0x81) in OPFOR is the bound.
- **How it is verified:** static: slot value; live: scoreboard shows the profile name
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/profile.rs:196`. **Table record:** `<suite>/spec/engine/patch_sites/persistence.toml`, id `pers.profile.identity_slot`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/persistence.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
