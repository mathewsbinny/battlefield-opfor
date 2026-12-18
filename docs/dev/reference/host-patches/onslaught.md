---
title: "Host patches: Onslaught"
type: reference
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Host patches: Onslaught

Covers: onslaught: the server rows and the stopwatch HUD.

**Static only:** checked against the executable and its decompiled database, not in a live run. 3 sites: 3 keep.

The BFBC2-era Onslaught ports: the server browser's row mode text (0x956C61, ONSLAUGHT / AIR SUPERIORITY), the
browser's engine calls, and the Onslaught stopwatch's HUD events (ONS-*). All three are correct; the row stub calls
0x12FBB40, the real target behind the 0xF7C5C0 thunk. The retired OPFOR DLL's two browser redirects (0x956C2F, 0x95178F) and its
`multiplayerMaps` builder hook (0x9421F0) are not ported: see [opfor-only.md](sites-to-port.md).

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`ons.server_browser.row_mode_text`](#ons-server_browser-row_mode_text) | 0x00956C61 | call_redirect | all | **keep** | 1 |
| [`ons.server_browser.engine_calls`](#ons-server_browser-engine_calls) | 0x00956A80 | engine_call | all | **keep** | 1 |
| [`ons.onslaught_hud.mode_owner`](#ons-onslaught_hud-mode_owner) | 0x0092AB10 | engine_call | all | **keep** | 1 |

## Trail, site by site

<a id="ons-server_browser-row_mode_text"></a>

### `ons.server_browser.row_mode_text`: 0x00956C61 (call_redirect)

**What it is.** The offline server list shows ONSLAUGHT / AIR SUPERIORITY / GOLD RUSH / CAMPAIGN instead of the catalogue's mode name for the host's own rows.

- **Site:** in DC0's function 0x00956A80 (AddServerRow), 903 bytes, +0x1E1; 53 E8 59 59 62 00 (push ebx / call 0xF7C5C0 MakeString); patch: E9 <rel32 to a stub> + 1 x 90; stub: push ebx / push edi / call row_mode_text / add esp,8 / push eax / call 0x12FBB40 / jmp 0x956C67.
- **Gate:** always; only rows whose record +0xE0 holds the host id OPFR (era `all`).
- **Convention:** mid-function: ebx = the row's mode text, edi = the server record (first stack arg of AddServerRow, loaded at 0x956A93); MakeString is cdecl and the caller pops later.
- **What it must preserve:** leaves one pushed argument, as the original; eax = the MakeString result; ecx / edx are scratch across the original cdecl call too. The original call's rel32 is not copied: the stub calls 0x12FBB40, the target of the thunk 0xF7C5C0 - equivalent
- **Callers and reach:** 1 per DC0: WriteServerRows 0x958BF0
- **Why it exists:** root cause **data**: the level catalogue has no mode name for Onslaught / Air Superiority (GMD-CAT-1)
- **The fix that would retire it:** give the Onslaught / Air Superiority layers their own catalogue mode names; then retire
- **Evidence:** spec rules MOD-BRWS-1 (`<suite>/spec/engine/module.md`), NET-SB-2 (`<suite>/spec/engine/network.md`); exe 0x956C5D-0x956C67; exe 0xF7C5C0: jmp 0x12FBB40.
- **Risks and defects found by HK0:**
  - The retired OPFOR DLL's companion redirects 0x956C2F and 0x95178F (and the 0x9421F0 maps builder) are not ported.
- **How it is verified:** live: the offline browser list
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/server_browser.rs:606`. **Table record:** `<suite>/spec/engine/patch_sites/onslaught.toml`, id `ons.server_browser.row_mode_text`.

<a id="ons-server_browser-engine_calls"></a>

### `ons.server_browser.engine_calls`: 0x00956A80 (engine_call)

**What it is.** Builds the offline server list and queues local starts the way the menus do.

- **Site:** in DC0's function 0x00956A80 (AddServerRow), 903 bytes, at its start; n/a; patch: n/a.
- **Gate:** server browser commands; BFBC1 quick match / host / campaign (era `all`).
- **Convention:** AddServerRow / WriteServerRows thiscall(ui, ptr, int; ret 8); ServerRecord ctor 0x5ECF60 / dtor 0x5ED370 thiscall ret; QueueStartRequest 0x956E10 thiscall(ui, req; ret 4); StartRequest ctor 0x75DF60 / dtor 0x75EAB0; string assign 0x4014C0 / 0x425080 (ret 4), dtor 0x401470; event acquire 0x920360, add 0x588910 / 0x588940 (ret 4), queue 0x9299B0 (ret 4), MakeBool 0xF7C600 cdecl.
- **What it must preserve:** every host function type matches the ret N found in the exe
- **Callers and reach:** host only (fill_server_list, queue_start, send_query_end)
- **Why it exists:** root cause **n/a**: engine API use
- **Evidence:** spec rules MOD-BRWS-1 (`<suite>/spec/engine/module.md`), MOD-HOST-1 (`<suite>/spec/engine/module.md`), NET-SB-1 (`<suite>/spec/engine/network.md`); exe ret forms per function (conv scan).
- **Risks and defects found by HK0:**
  - A 0xF0-byte server record and a 0x110-byte StartRequest live on the Rust stack; sizes are fixed constants, not checked against the ctor (a static assert against 0x5ECF60 / 0x75DF60 would do).
- **How it is verified:** static
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/server_browser.rs:263`. **Table record:** `<suite>/spec/engine/patch_sites/onslaught.toml`, id `ons.server_browser.engine_calls`.

<a id="ons-onslaught_hud-mode_owner"></a>

### `ons.onslaught_hud.mode_owner`: 0x0092AB10 (engine_call)

**What it is.** Detects an Onslaught match and sends coopRoundTime / coopOldBestRoundTime to the HUD once a second.

- **Site:** in DC0's function 0x0092AB10 (spec_UI_s_mode_owner), 16 bytes, at its start; n/a; patch: n/a.
- **Gate:** per UI frame, only while the mode name is "onslaught" (era `all`).
- **Convention:** thiscall(ecx = UI manager) -> owner (plain ret); owner +0x6C = the mode name string {begin, end}.
- **What it must preserve:** host fastcall(ui, null): matches
- **Callers and reach:** host per UI frame; events through 0x920360 / 0x588910 / 0x588940 / 0x9299B0 / 0xF7C600
- **Why it exists:** root cause **n/a**: host feature (console Onslaught clock)
- **Evidence:** spec rules GMD-READ-1 (`<suite>/spec/engine/gamemodes.md`), ONS-END-1 (`<suite>/spec/engine/onslaught.md`), ONS-MODE-3 (`<suite>/spec/engine/onslaught.md`); exe 0x92AB10: call 0x920750 / [eax+0x20].
- **Risks and defects found by HK0:**
  - The clock starts on the first UI frame that reports onslaught, which may be during loading rather than at round start.
- **How it is verified:** live: an Onslaught round time against a stopwatch
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/onslaught_hud.rs:100`. **Table record:** `<suite>/spec/engine/patch_sites/onslaught.toml`, id `ons.onslaught_hud.mode_owner`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/onslaught.toml`; the host is checked against it by `cargo test -p opfor-host patch_sites` (the vendored `patch_sites.rs`, regenerated by `crates/opfor-host/tools/regen_patch_sites.ps1`).
- The HK0 report: ../../research/rounds/HK0_REPORT_2026-11-27.md.
- DC0, the private decompiled database: `<suite>/tools/exedb/README.md` (addresses only are quoted here).
