---
title: "Host patches: host core"
type: reference
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Host patches: host core

Covers: host core: the mapping, the frame hook, the menu dispatcher, the start queue.

**Static only:** checked against the executable and its decompiled database, not in a live run (ONS-LEAK-1's and ONS-FOCUS-1's sites were also run live). 27 sites: 20 keep, 4 fix, 3 retire.

The host's own machinery: the image mapping and TLS index, the in-memory transport, the scoring minimum, the UI
manager's per-frame flag update (0x92A160, the host's frame callback), the main-menu FSCommand dispatcher (0x77BC10),
the start-request queue (0x951E00), the engine functions the host calls by address, and the host's import overrides
that are not the network guard or the user-data redirect (the VFS's file functions, OutputDebugStringA,
SwitchToThread, the Bink open, CreateWindowExA).

**HK0's findings.** The transport stub and the five scoring-minimum patches are byte for byte the retired OPFOR DLL's and correct.
The frame hook's main-menu pointer is never cleared, though 0x909710 deletes that screen and nulls UI +0x82B24 when a
level loads: read [UI + 0x82B24] each frame and check its vtable (0x142B4E8) instead. The quit path calls
`process::exit` mid-frame, which skips the persistence save. The TLS index write makes the exe's 9 TLS bytes share
the host's TLS block; the exe's one TLS user (0x5185F0) then sees its init flag set with a null pointer (latent: it
falls back to processor 0). Three of the host's file and window import overrides name functions the exe does not
import (retire them), and the A-API overrides pass UTF-8 to an ANSI call (non-ASCII paths break).

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`core.hooks.transport_select`](#core-hooks-transport_select) | 0x0054AF2C | call_redirect | all | **keep** | 1 |
| [`core.hooks.min_player_checks`](#core-hooks-min_player_checks) | 0x00865F36 (+4) | byte_patch | all | **keep** | 4 |
| [`core.hooks.ui_flags`](#core-hooks-ui_flags) | 0x0092A160 | detour | all | **fix** -> fixed (HK1a) | 3 |
| [`core.hooks.main_menu_dispatcher`](#core-hooks-main_menu_dispatcher) | 0x0077BC10 | detour | all | **keep** -> fixed (HK1a) | 2 |
| [`core.hooks.engine_call_stop_movies_a`](#core-hooks-engine_call_stop_movies_a) | 0x007438B0 | engine_call | console | **keep** | 1 |
| [`core.hooks.engine_call_attraction_end`](#core-hooks-engine_call_attraction_end) | 0x00743A30 | engine_call | console | **keep** | 1 |
| [`core.hooks.engine_call_send_menu_event`](#core-hooks-engine_call_send_menu_event) | 0x00929A70 | engine_call | console | **keep** | 0 |
| [`core.hooks.engine_call_make_int`](#core-hooks-engine_call_make_int) | 0x00F7C5D0 | engine_call | all | **keep** | 0 |
| [`core.start_queue.process_start_requests`](#core-start_queue-process_start_requests) | 0x00951E00 | detour | dev | **keep** | 2 |
| [`core.stats_screens.value_builders`](#core-stats_screens-value_builders) | 0x00F7C610 | engine_call | all | **keep** | 2 |
| [`core.display_mode.adapter_modes`](#core-display_mode-adapter_modes) | 0x01572A60 | scanner | all | **keep** | 0 |
| [`core.wndthread.switch_to_thread`](#core-wndthread-switch_to_thread) | 0x01405268 | iat | all | **keep** | 0 |
| [`core.dx_overlay.present_slot`](#core-dx_overlay-present_slot) | runtime | vtable_slot | console | **keep** | 2 |
| [`core.main.tls_index`](#core-main-tls_index) | 0x0187AC7C | data_write | all | **fix** -> retired (HK1a) | 2 |
| [`core.hooks.exe_tls_user`](#core-hooks-exe_tls_user) | 0x005185F0 | detour | all | **keep** (HK1a) | 0 |
| [`core.pe_loader.map`](#core-pe_loader-map) | 0x00400000 | data_write | all | **keep** | 4 |
| [`in.imports.createfilea`](#in-imports-createfilea) | 0x014052EC | iat | all | **fix** | 2 |
| [`in.imports.createfilew`](#in-imports-createfilew) | 0x01405154 | iat | all | **keep** | 0 |
| [`in.imports.getfileattributesa`](#in-imports-getfileattributesa) | 0x014052A4 | iat | all | **fix** | 1 |
| [`in.imports.getfileattributesw`](#in-imports-getfileattributesw) | not imported | iat | all | **retire** | 1 |
| [`in.imports.getfileattributesexw`](#in-imports-getfileattributesexw) | not imported | iat | all | **retire** | 1 |
| [`in.imports.outputdebugstringa`](#in-imports-outputdebugstringa) | 0x0140533C | iat | all | **keep** | 1 |
| [`in.imports.switchtothread`](#in-imports-switchtothread) | 0x01405268 | iat | all | **keep** | 0 |
| [`in.imports.binkopen`](#in-imports-binkopen) | 0x01405A64 | iat | all | **keep** | 1 |
| [`in.imports.createwindowexa`](#in-imports-createwindowexa) | 0x014058AC | iat | all | **keep** | 0 |
| [`in.imports.createwindowexw`](#in-imports-createwindowexw) | not imported | iat | all | **retire** | 1 |
| [`core.output_ref.find_output`](#core-output_ref-find_output) | 0x009E07F0 | detour | all | **keep** (ONS-LEAK-1) | 1 |
| [`core.fullscreen_focus.enter_retry`](#core-fullscreen_focus-enter_retry) | 0x009EEB95 | detour | all | **keep** (ONS-FOCUS-1) | 3 |

## Trail, site by site

<a id="core-hooks-transport_select"></a>

### `core.hooks.transport_select`: 0x0054AF2C (call_redirect)

**What it is.** With the session's local flag set, the client picks the in-memory link (mode 0) instead of a socket transport, so the offline multiplayer host runs inside one process.

- **Site:** in DC0's function 0x0054AEE0 (spec_createClient), 207 bytes, +0x4C; original `84 DB 74 04 33 ED EB 0E 33 D2 38 54 24 1C 0F 95 C2 83 C2 01 8B EA`; patch: E9 <rel32 to a 33-byte VirtualAlloc stub> + 17 x 90; the stub: test bl,bl / jnz inmem / cmp byte [esp+18h],0 / jnz inmem / xor edx,edx / cmp [esp+1Ch],dl / setnz dl / inc edx / mov ebp,edx / jmp 0x54AF42; inmem: xor ebp,ebp / jmp 0x54AF42.
- **Gate:** always (retired OPFOR DLL: ini [patches] local_inmemory_transport=1, default 1) (era `all`).
- **Convention:** mid-function in Session::createClient (registers live: ebx = single-player byte, ebp = the transport mode being chosen, esp-relative flags at +0x18 (local, session +0xD4) and +0x1C (+0xD5)).
- **What it must preserve:** ebp gets the transport mode, edx is left as the original leaves it on each path; esp unchanged (jmp, not call). `inc edx` instead of `add edx,1` leaves CF untouched, and nothing at 0x54AF42 reads flags. The replaced bytes hold two rel8 branches, but they are re-implemented in the stub, not copied: correct.
- **Callers and reach:** 1 per DC0: Session::startLocalSession 0x565450
- **Why it exists:** root cause **engine**: the PC client only offers a socket transport for a hosted MP session; the in-memory mode exists (single player uses it) but only behind the single-player byte
- **Evidence:** spec rules MOD-HOST-1 (`<suite>/spec/engine/module.md`), NET-SES-3 (`<suite>/spec/engine/network.md`); DC0 0x54AEE0 spec_createClient, sole caller 0x565450; bytes verified equal in frostbite.bin; spec network.md NET-SES-3 lines 52-60.
- **Risks and defects found by HK0:**
  - No ini opt-out: the retired OPFOR DLL and MOD-HOST-1 document `[patches] local_inmemory_transport`; the host applies it unconditionally (low impact, it is always wanted offline).
- **How it is verified:** static: disassemble the stub bytes in hooks.rs:448-471 against the original; live: offline host log shows a local session with no socket bind
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:438`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.transport_select`.

<a id="core-hooks-min_player_checks"></a>

### `core.hooks.min_player_checks`: 0x00865F36, 0x0086FD12, 0x00842E6A, 0x00842E9A, 0x0083B591 (byte_patch)

**What it is.** Removes the "fewer than 4 clients: no scoring / stats" rule so offline matches with bots score as a full server.

- **Site:** in DC0's function 0x00865D70 (spec_join_handler), 494 bytes, +0x1C6; original `83 F8 04 73`; patch: 83 F8 00 73 at each (cmp eax,0 makes the unsigned jae always taken).
- **Gate:** always (retired OPFOR DLL: ini [patches] offline_scoring=1) (era `all`).
- **Convention:** mid-function, after call 0x53F430 (client count); flags only.
- **What it must preserve:** flags-only change, operand byte only: yes
- **Callers and reach:** 0x865F36 in 0x865D70 (caller 0x653930); 0x86FD12 in 0x86FAD0 (0 static callers); 0x842E6A in 0x842E50 and 0x842E9A in 0x842E80 (0 static callers each, vtable use); 0x83B591 lies outside any DC0 function
- **Why it exists:** root cause **engine**: the server counts only network clients (bots are not clients), so offline it always sees 1
- **A better hook:** one patch at the count 0x53F430's callers is what it is; an alternative is answering the count with clients + bots, but that changes other readers
- **Evidence:** spec rules MOD-PATCH-1 (`<suite>/spec/engine/module.md`); exe: each site is call 0x53F430 / cmp eax,4 / jae; spec module.md:131.
- **Risks and defects found by HK0:**
  - No ini opt-out (the retired OPFOR DLL's offline_scoring).
  - `installed += 1` is counted when all five bytes match, even if a write fails (patch_verified results are dropped).
  - Duplicated in crates/opfor-dll/src/gamemode.rs (the proxy DLL).
  - 0x83B591 is in no DC0 function: flag for DC0.
- **How it is verified:** static; live: kill / score counters in an offline match (killprobe)
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:538`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.min_player_checks`.

<a id="core-hooks-ui_flags"></a>

### `core.hooks.ui_flags`: 0x0092A160 (detour)

**What it is.** The host's per-frame callback after the engine's flag update: server browser timers, Onslaught clock, stats events, pad poll, prompts, held changeResolution, the intro watchdog, the custom era menu's deploy / switch / quit, autostart and the engine-ready signal.

- **Site:** in DC0's function 0x0092A160 (UiFlags), 761 bytes, at its start; original `56 8B F1 80 BE 2A 3F 0C 00 00`; patch: E9 <rel32 to detour_ui_flags> + 5 x 90; trampoline = the 10 bytes + jmp 0x92A16A.
- **Gate:** always (era `all`).
- **Convention:** thiscall(ecx = UI manager), no stack args, plain ret; detour fastcall(ecx, edx): matches.
- **What it must preserve:** the copy ends on an instruction boundary (push esi / mov esi,ecx / cmp byte [esi+0xC3F2A],0) with no relative branch; trampoline safe
- **Callers and reach:** 1 per DC0: 0x959900 (the UI manager update, main thread)
- **Why it exists:** root cause **n/a**: a scheduling anchor, not a fix
- **Evidence:** spec rules MOD-BRWS-1 (`<suite>/spec/engine/module.md`); exe 0x909710-0x90974B: virtual delete of [ui+0x82B24], then +0x82B24 = 0; exe 0x951D8F: the screen (0x1D50 bytes, vtable 0x142B4E8) stored at ui+0x82B24; UiFlags itself tests ui+0x82B24 at 0x92A1A1.
- **Risks and defects found by HK0:**
  - MENU_SELF (the main-menu screen captured in the dispatcher) is never cleared: 0x909710 deletes that screen and nulls ui+0x82B24 on level load, so the per-frame era-switch dispatch, the held changeResolution, the intro watchdog and run_main_menu_command can call 0x77BC10 / 0x7438B0 on a freed object. Read [ui+0x82B24] (vtable 0x142B4E8) each frame instead.
  - Exit from the custom menu calls std::process::exit(0) inside the engine frame: no engine shutdown, no persistence save, and the async logger thread may drop the last lines.
  - The era-switch branch sends changeGameMod "0" for anything but Vietnam (correct only because pending_mode_switch is BFBC2 or Vietnam today).
- **How it is verified:** static; live: switch era from the in-game menu while in a match, then quit (no crash, stats saved); HK1a: cargo test opfor-host persistence::tests::the_stats_text_round_trips; exe 0x56FB97 tests [0x155CFEC] and posts WM_CLOSE (0x10); live L1: switch era from the in-game menu in a match (log 'the main-menu screen is gone (level load): menuSelf dropped', no call), then Exit Game logs 'stats saved, engine quit flag raised (ok=true)' followed by 'Frostbite exited with code'
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1a):** fixed (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: every call into the main-menu screen (the era switch, the held changeResolution, the intro watchdog, the dev command, autostart) goes through hooks::live_menu_self (hooks.rs:321): [[0x19A4CA8] + 0x82B24] with the vtable 0x142B4E8, read under levelfix::seh, and MENU_SELF is dropped when the level load frees the screen; Exit Game saves the stats (persistence::flush_stats) and raises the engine's quit flag 0x155CFEC instead of process::exit mid-frame, so the frame posts WM_CLOSE (0x56FB97) and the engine shuts down.
- **Code:** `crates/opfor-host/src/hooks.rs:613`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.ui_flags`.

<a id="core-hooks-main_menu_dispatcher"></a>

### `core.hooks.main_menu_dispatcher`: 0x0077BC10 (detour)

**What it is.** The main menu's FSCommand entry: logs every command, captures the screen pointer, holds an early changeResolution, routes profile / persistence / server-browser / console-shim commands, else calls the original.

- **Site:** in DC0's function 0x0077BC10 (main_menu_command_dispatcher), 7328 bytes, at its start; original `81 EC 08 0A 00 00`; patch: E9 <rel32 to detour_main_menu_disp> + 1 x 90.
- **Gate:** always (era `all`).
- **Convention:** thiscall(ecx = main-menu screen, name, args; ret 8); detour fastcall(ecx, edx, name, args): matches.
- **What it must preserve:** no relative branch in the copy; trampoline safe
- **Callers and reach:** 0 static callers (found by orphan): main-menu vtable 0x142B4E8 slot +0x30 (0x142B518); also called by the host itself (dev trigger, era switch, intro watchdog, held resolution)
- **Why it exists:** root cause **n/a**: command routing anchor
- **A better hook:** XBM0 / MC0: the menu callback 0xFA5380 (pointer 0x1BEAAF8) sees every movie's commands before the screens; the per-era command table should move there, keeping this detour only for main-menu cases
- **Evidence:** spec rules MENU-HUD-5 (`<suite>/spec/engine/menus.md`), MENU-RT-7 (`<suite>/spec/engine/menus.md`), MENU-RT-8 (`<suite>/spec/engine/menus.md`), MOD-BRWS-1 (`<suite>/spec/engine/module.md`), NET-SES-1 (`<suite>/spec/engine/network.md`); exe ret 8; exe 0x77C17B-0x77C1DC and 0x77C21A-0x77C278: split on "," (0x5175F0), then reads the second element without a count check.
- **Risks and defects found by HK0:**
  - requestLBList / requestFLList with an empty or comma-less argument over-read the split result at 0x77C16F / 0x77C20E (XB3D0 C); the detour is the place to shim them and does not yet.
  - MENU_SELF is captured here but never released (see core.hooks.ui_flags).
- **How it is verified:** static; live: BF1943 leaderboard page with an empty request; HK1a: see core.hooks.ui_flags; HK1a: cargo test opfor-host hooks::tests::list_requests_always_carry_two_fields; exe 0x77C1D2 / 0x77C271 read fields 0 and 1 with no count check, 0x5175F0 returns no fields for an empty string; live L1: the BF1943 leaderboard page logs 'requestLBList('') has fewer than two fields; sent as '0,0''
- **Verdict (HK0):** **keep**, confidence high.
- **Status (HK1a):** fixed (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the host's own calls into the dispatcher use hooks::live_menu_self (never a freed screen); changed 2026-11-28 by HK1a: requestLBList / requestFLList with fewer than two non-empty fields (strtok 0x5175F0 drops empty ones; an empty argument gives none) are padded to two ('0' for a missing field) before the original reads [v] and [v + 0xC] (hooks::pad_list_request, hooks.rs:969); after BFBC1's era_ui shim, which still drops them there.
- **Code:** `crates/opfor-host/src/hooks.rs:587`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.main_menu_dispatcher`.

<a id="core-hooks-engine_call_stop_movies_a"></a>

### `core.hooks.engine_call_stop_movies_a`: 0x007438B0 (engine_call)

**What it is.** Stops the intro / attract movies, as 0x760270 does before it steps the index past the list.

- **Site:** in DC0's function 0x007438B0, 183 bytes, at its start; n/a (called, not patched); patch: n/a.
- **Gate:** console eras only (BF1943, BFBC1), on a forced intro end (era `console`).
- **Convention:** thiscall(ecx = main-menu screen), no stack args; ends in a tail jmp to 0x90C150.
- **What it must preserve:** host calls it as fastcall(screen, null): matches
- **Callers and reach:** 6 per DC0, among them the intro sender 0x760270 (call at 0x760390 with ecx = the screen), 0x7439B0, attractionEnd 0x743A30, 0x75FE70, the main-menu dispatcher
- **Why it exists:** root cause **data**: the console eras' intro list holds an entry that never reports finished (a missing PC movie, or the background movie BF1943 starts before legal)
- **The fix that would retire it:** stage the console menus with the PC intro list entries that exist (or none), so the list ends by itself; then retire the forced path
- **Evidence:** spec rules MENU-RT-8 (`<suite>/spec/engine/menus.md`); exe 0x76038E-0x7603B2: stop_a(screen), stop_b(screen), index += 1, send exitIntroState.
- **Risks and defects found by HK0:**
  - Called with MENU_SELF, which can be a freed screen (see core.hooks.ui_flags); read ui+0x82B24 instead.
- **How it is verified:** live: L-MC1 (watch ui+0x82CC8 after legalDone on BF1943)
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 2c46139 (BF1943 menu: intro-list watchdog); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: called with hooks::live_menu_self (the live screen or none).
- **Code:** `crates/opfor-host/src/hooks.rs:289`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.engine_call_stop_movies_a`.

<a id="core-hooks-engine_call_attraction_end"></a>

### `core.hooks.engine_call_attraction_end`: 0x00743A30 (engine_call)

**What it is.** Ends the attract state and sends attractionEnd, the second half of 0x760270's list end.

- **Site:** in DC0's function 0x00743A30 (attractionEnd), 56 bytes, at its start; n/a; patch: n/a.
- **Gate:** console eras only, on a forced intro end (era `console`).
- **Convention:** thiscall(ecx = main-menu screen), no stack args, ret.
- **What it must preserve:** matches the host's fastcall(screen, null)
- **Callers and reach:** 3 per DC0: 0x749DA0, the intro sender 0x760270 (0x760397), the main-menu dispatcher
- **Why it exists:** root cause **data**: as stop_movies_a
- **The fix that would retire it:** as stop_movies_a
- **Evidence:** spec rules MENU-RT-8 (`<suite>/spec/engine/menus.md`); exe 0x760395.
- **Risks and defects found by HK0:**
  - Same stale-screen risk (MENU_SELF).
- **How it is verified:** live: L-MC1
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 2c46139; audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: called with hooks::live_menu_self.
- **Code:** `crates/opfor-host/src/hooks.rs:290`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.engine_call_attraction_end`.

<a id="core-hooks-engine_call_send_menu_event"></a>

### `core.hooks.engine_call_send_menu_event`: 0x00929A70 (engine_call)

**What it is.** Sends a no-argument menu event (exitIntroState, unlockInfo, queryBegin) to the movies.

- **Site:** in DC0's function 0x00929A70 (SendMenuEvent), 309 bytes, at its start; n/a; patch: n/a.
- **Gate:** intro watchdog (console eras), stats_screens unlockInfo, server_browser queryBegin (era `console`).
- **Convention:** thiscall(ecx = UI manager [0x19A4CA8], 1 stack arg = event name, ret 4).
- **What it must preserve:** host fastcall(ui, null, name): matches; ecx must be the UI manager, not the screen: the host passes ui
- **Callers and reach:** 64 per DC0 (every simple engine event: 0x7603B2 exitIntroState, 0x75FE42 showNamRedeemPopup ...)
- **Why it exists:** root cause **n/a**: the engine's own event path
- **A better hook:** factor every host sender (server_browser, onslaught_hud, stats_screens, hooks) into one event module (XBM0 1.3 step 3)
- **Evidence:** spec rules MENU-EVT-1 (`<suite>/spec/engine/menus.md`), MENU-EVT-2 (`<suite>/spec/engine/menus.md`), MOD-HOST-1 (`<suite>/spec/engine/module.md`); exe ret 4, prologue sub esp,0Ch / push ebp / mov ebp,ecx.
- **Risks and defects found by HK0:** none.
- **How it is verified:** static
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:291`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.engine_call_send_menu_event`.

<a id="core-hooks-engine_call_make_int"></a>

### `core.hooks.engine_call_make_int`: 0x00F7C5D0 (engine_call)

**What it is.** Builds the int values the host returns from the getter.

- **Site:** in DC0's function 0x00F7C5D0 (MakeInt), 5 bytes, at its start; n/a; patch: n/a.
- **Gate:** the extern getter, stats_screens (era `all`).
- **Convention:** cdecl(int) -> APT value handle; a thunk to 0x12F1F90 (plain ret).
- **What it must preserve:** host cdecl(i32) -> u32: matches
- **Callers and reach:** 62 per DC0 (the menu getters)
- **Why it exists:** root cause **n/a**: engine value constructor
- **Evidence:** spec rules MENU-EVT-4 (`<suite>/spec/engine/menus.md`), MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0xF7C5D0: jmp 0x12F1F90.
- **Risks and defects found by HK0:** none.
- **How it is verified:** static
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:40`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.engine_call_make_int`.

<a id="core-start_queue-process_start_requests"></a>

### `core.start_queue.process_start_requests`: 0x00951E00 (detour)

**What it is.** Notes every queued start (the Onslaught stopwatch reset, the level-start log) and runs the [dev] level / autostart / F9 trigger before the engine consumes the queue (UI +0x82CD0, 0x110-byte requests).

- **Site:** in DC0's function 0x00951E00 (offline_host_request_hostMultiplayerLocal), 1853 bytes, at its start; 81 EC EC 01 00 00 (8-byte signature with 53 55 verified); patch: E9 <rel32 to detour_process_start_requests> + 1 x 90.
- **Gate:** always; the dev trigger only with ini [dev] level (era `dev`).
- **Convention:** thiscall(ecx = UI manager), no stack args, plain ret; detour fastcall(ecx, edx): matches.
- **What it must preserve:** no relative branch in the copy; trampoline safe
- **Callers and reach:** 1 per DC0: 0x959900 (UI update, main thread, every frame)
- **Why it exists:** root cause **n/a**: the one place every start passes
- **Evidence:** spec rules BOT-DIF-4 (`<suite>/spec/engine/bot_ai.md`), CAMP-SAVE-1 (`<suite>/spec/engine/campaign.md`), MOD-HOST-1 (`<suite>/spec/engine/module.md`), NET-SES-1 (`<suite>/spec/engine/network.md`), SET-BIN-1 (`<suite>/spec/engine/settings.md`); exe 0x95253C plain ret.
- **Risks and defects found by HK0:**
  - The per-level licence decision (WW2 licence items only on WW2 levels) is deliberately deferred (TODO); until then persistence.rs grants licences globally (MV0 finding 3).
  - F9 uses GetAsyncKeyState bit 0 (the "pressed since last call" bit, shared process-wide), which can miss or double a press.
- **How it is verified:** live: [dev] autostart log lines
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 18058ba (start-queue hook); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/start_queue.rs:202`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.start_queue.process_start_requests`.

<a id="core-stats_screens-value_builders"></a>

### `core.stats_screens.value_builders`: 0x00F7C610 (engine_call)

**What it is.** Builds playerStats, unlockGrid, vehicleGrid and weaponProficiency rows from the host's stats.

- **Site:** in DC0's function 0x00F7C610 (MakeArray), 5 bytes, at its start; n/a; patch: n/a.
- **Gate:** only while the online stats holder ui+0xC38D4 is null (offline) (era `all`).
- **Convention:** MakeArray cdecl(count, values*) (thunk to 0x12F6E90); MakeString 0xF7C5C0, MakeInt 0xF7C5D0, MakeFloat 0xF7C5E0 (float on the stack), MakeBool 0xF7C600, Not defined 0xF7C620 all cdecl; shared config 0x920860 thiscall(ui) ret; weapon data lookup 0x93C550 thiscall(ui, String*) ret 4.
- **What it must preserve:** types match the exe
- **Callers and reach:** host, from the extern getter detour
- **Why it exists:** root cause **engine**: the PC stats screens read EA's online holder
- **Evidence:** spec rules MOD-PERS-1 (`<suite>/spec/engine/module.md`), MENU-EVT-4 (`<suite>/spec/engine/menus.md`); exe 0x90CAC0: the engine's own list builder calls MakeArray(7, row) per row, then MakeArray(n, rows).
- **Risks and defects found by HK0:**
  - unlockGrid answers every item unlocked, SPECACT and promo weapons included (licence ruling).
  - Reads the online singleton 0x15713D8 +0x54 -> +0x2860 (veteran) with only a null check.
- **How it is verified:** live: the stats pages offline
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/stats_screens.rs:138`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.stats_screens.value_builders`.

<a id="core-display_mode-adapter_modes"></a>

### `core.display_mode.adapter_modes`: 0x01572A60 (scanner)

**What it is.** Lets the host decide whether a changeResolution asks for the current mode (drop) or comes during boot (hold until settled).

- **Site:** n/a (reads [0x1572A60] and calls its vtable +0xA4; reads [0x1570EA0] +0xA0 / +0xA4 / +0xA8); patch: n/a.
- **Gate:** changeResolution commands only (era `all`).
- **Convention:** display object thiscall slot +0xA4 -> pointer to a {begin, end} vector of 32-byte modes.
- **What it must preserve:** called on the main thread from the dispatcher detour, as the engine's own call at 0x95B892
- **Callers and reach:** the engine reads the same: 0x95B892 / 0x960F1C (settings getters) for +0xA4; 0x56B765 and 0x5EEDBA for the settings mode
- **Why it exists:** root cause **engine**: a console menu sends changeResolution during boot; DXGI then waits on the window thread, which spins on the render job
- **The fix that would retire it:** the BF1943 menu staging could drop its boot-time changeResolution
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`); exe 0x95B892: mov ecx,[0x1572A60] / call [vtable+0xA4].
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: BF1943 boot with a stored resolution
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 1a87039; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/display_mode.rs:126`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.display_mode.adapter_modes`.

<a id="core-wndthread-switch_to_thread"></a>

### `core.wndthread.switch_to_thread`: 0x01405268 (iat)

**What it is.** Runs the window thread's message pump while it waits on the render job, so DXGI's mode-change work on that thread can finish (the BF1943 boot deadlock).

- **Site:** import `kernel32!SwitchToThread`; patch: hook_switch_to_thread.
- **Gate:** always (era `all`).
- **Convention:** stdcall() -> BOOL.
- **What it must preserve:** always ends in the real SwitchToThread; pumps only on the window thread, not nested, at most 64 messages, re-posts WM_QUIT
- **Callers and reach:** 4 call sites in the exe, all job waits: 0x508C95, 0x508CD1, 0x508D15, 0x508D51 (and an unused import thunk 0xC5529E)
- **Why it exists:** root cause **engine**: the main thread owns the window but spins on the render job while Present waits on that thread
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`); IAT slot 0x1405268 users: only the four waits.
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: changeResolution during the BF1943 boot
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 f121e1c; changed 2026-11-27 1a87039 (full pump instead of sent messages); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/wndthread.rs:192`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.wndthread.switch_to_thread`.

<a id="core-dx_overlay-present_slot"></a>

### `core.dx_overlay.present_slot`: runtime (vtable_slot)

**What it is.** The host's DX11 overlay menus (BF1943 / BFBC1 custom era menus) are drawn over the engine's frame.

- **Site:** dxgi IDXGISwapChain::Present (vtable slot 8); patch: detour_present.
- **Gate:** installed on the game window's creation; draws for the custom BF1943 / BFBC1 menus (era `console`).
- **Convention:** stdcall(swapchain, sync, flags) -> HRESULT.
- **What it must preserve:** calls the saved Present always; draws only while the custom era menu is active
- **Callers and reach:** every Present in the process (the vtable belongs to dxgi.dll's swap-chain class, shared by all swap chains)
- **Why it exists:** root cause **n/a**: host overlay; not an exe site
- **A better hook:** the engine's own present call (the render job) or the XBM0 console-menu route that makes the overlay unnecessary
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`); dx_overlay.rs:482-596; HOOK_INSTALLED guards a second install.
- **Risks and defects found by HK0:**
  - Writes a slot of dxgi.dll's shared vtable from a throw-away D3D11 device created inside the engine's CreateWindowEx: every other swap chain (and other overlays' hooks) goes through it.
  - Never reached on the Dx9 renderer, so the custom menus are invisible there.
- **How it is verified:** live: custom menu on Dx10 / Dx11, and its absence on Dx9
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/dx_overlay.rs:580`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.dx_overlay.present_slot`.

<a id="core-main-tls_index"></a>

### `core.main.tls_index`: 0x0187AC7C (data_write)

**What it is.** Binds the exe's static TLS to slot 0, the host exe's own TLS block.

- **Site:** original `00 00 00 00`; patch: 00 00 00 00 (written before entry).
- **Gate:** always (era `all`).
- **Convention:** the exe's _tls_index; its TLS template 0x1C48000-0x1C48009 (9 zero bytes, no callbacks).
- **What it must preserve:** n/a
- **Callers and reach:** the only TLS user in .text is 0x5185F0 (no static references; not a DC0 function): block +8 = "initialised" byte, +4 = cached GetCurrentProcessorNumber pointer, called when non-null
- **Why it exists:** root cause **n/a**: manual mapping has no loader TLS setup
- **A better hook:** give the exe a block of its own: place FROSTBITE_TLS_SLOT0 first in .tls (a .tls$AAA section) or hook the one user 0x5185F0 to call GetCurrentProcessorNumber directly
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`); frostbite.bin TLS directory: AddressOfIndex 0x187AC7C, template 9 bytes, callbacks 0; exe 0x5185F0-0x51863F; OPFOREngine.exe (engine dir build) TLS template: 00x8 FF FF FF FF ....
- **Risks and defects found by HK0:**
  - Slot 0 is the host's whole TLS block, whose first bytes are Rust's thread locals, not FROSTBITE_TLS_SLOT0 (the main.rs comment claims .tls$AAA; nothing places it there). The built OPFOREngine.exe template has FF FF FF FF at +8, so the exe reads "initialised" with a null pointer and gets processor 0; any host write to bytes +4..+8 makes the exe call that value as a function.
  - Latent: 0x5185F0 has no static reference, so it may be dead code; prove it before relying on that.
- **How it is verified:** static: dump the host .tls layout; or log [fs:0x2C][0] +4 / +8 at boot; HK1a: the host log 'exe TLS: the TLS user 0x005185F0 replaced (GetCurrentProcessorNumber): true'; the HK1c table test
- **Verdict (HK0):** **fix**, confidence medium.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the write (0 over 0) and the FROSTBITE_TLS_SLOT0 thread local are removed; the index stays as mapped and the exe's one TLS reader 0x5185F0 is replaced (core.hooks.exe_tls_user), so no exe code reads the host's TLS block.
- **Code:** `crates/opfor-host/src/main.rs:66 356`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.main.tls_index`.

<a id="core-hooks-exe_tls_user"></a>

### `core.hooks.exe_tls_user`: 0x005185F0 (detour)

**What it is.** The exe's one static-TLS user, replaced by a host function that returns `GetCurrentProcessorNumber()`.

- **Site:** in no DC0 function (bytes DC0 left unanalysed; no static references); original `A1 7C AC 87 01` (`mov eax, [0x187AC7C]`, the `_tls_index` load); patch: E9 <rel32 to exe_current_processor>.
- **Gate:** always (era `all`).
- **Convention:** no arguments, the processor number in eax, plain ret; the host function is `extern "C" fn() -> u32`.
- **What it must preserve:** ebx / esi / edi / ebp; the trampoline is never called.
- **Callers and reach:** none found statically (HK0); possibly dead code, replaced either way.
- **Why it exists:** root cause **n/a**: the host maps the exe by hand, so the exe gets no TLS block; its `_tls_index` (0x187AC7C) stays 0, the host's own block, whose first bytes are Rust's thread locals (see `core.main.tls_index`).
- **Evidence:** exe 0x5185F0 - 0x518642: `fs:[0x2C][_tls_index]`, +8 an "initialised" byte, +4 the cached GetProcAddress(kernel32, GetCurrentProcessorNumber), called when non-null, else 0.
- **Risks and defects:** none known; the processor number is what the original returns once its cache is filled.
- **How it is verified:** static: the prologue match (host log `exe TLS: the TLS user 0x005185F0 replaced (GetCurrentProcessorNumber): true`); the HK1c table test checks the address and prologue.
- **Verdict (HK1a):** **keep**, confidence medium.
- **History:** added 2026-11-28 by HK1a (it takes over the TLS index write's purpose).
- **Code:** `crates/opfor-host/src/hooks.rs:676`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.hooks.exe_tls_user`.

<a id="core-pe_loader-map"></a>

### `core.pe_loader.map`: 0x00400000 (data_write)

**What it is.** Maps BFBC2Game.exe 795745 at 0x400000 inside OPFOREngine.exe and fills its IAT (with the network guard routed by resolved address and the VFS / window overrides by name).

- **Site:** the host's zero BSS arena (FROSTBITE_ARENA); patch: frostbite.bin's headers and 9 sections at their native addresses, imports resolved with the host overrides, section protections.
- **Gate:** always (era `all`).
- **Convention:** n/a.
- **What it must preserve:** no relocations needed (native base, no reloc directory); BSS tails rely on the arena being zero
- **Callers and reach:** main.rs:339, before every hook
- **Why it exists:** root cause **n/a**: the host design
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`); frostbite.bin: no BASERELOC, no LOAD_CONFIG, no delay imports, TLS 9 bytes, .rsrc 0x1849000.
- **Risks and defects found by HK0:**
  - Nothing checks that the arena actually spans 0x400000-0x1D13000: VirtualProtect succeeds on any host page, so a linker change would map the exe over host data silently (main.rs only logs the arena address).
  - The header page stays PAGE_READWRITE.
  - The exe's TLS template and directory are not applied (see core.main.tls_index).
  - hInstance / GetModuleHandle(NULL) is the host image, so the exe's resource lookups (LoadIconA 0x56B825, FindResourceA 0x732FA6, LoadImageA 0x767015) search the host's .rsrc, not the exe's 0x1849000: intended for the icon, unverified for the rest.
- **How it is verified:** static: add an arena-range assert; check what 0x732FA6 loads; HK1a: opfor-host pe_loader::tests::dinput8_always_comes_from_the_system; live L1: 'note: engine\dinput8.dll is ignored' when a stale copy is present, and no proxy lines
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the exe's DINPUT8 import is loaded with LOAD_LIBRARY_SEARCH_SYSTEM32 (pe_loader::loads_from_system32), so a dinput8.dll beside the host (the retired opfor-dll proxy, a wrapper) never loads; main.rs logs a note when one is present.
- **Code:** `crates/opfor-host/src/pe_loader.rs:61`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.pe_loader.map`.

<a id="in-imports-createfilea"></a>

### `in.imports.createfilea`: 0x014052EC (iat)

**What it is.** VFS: era / module file redirect and hiding

- **Site:** import `KERNEL32.dll!CreateFileA`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - A redirected target is passed back to CreateFileA as UTF-8 bytes (CString from to_string_lossy): a non-ASCII install or Documents path opens the wrong file; call CreateFileW with the wide target instead.
  - from_ansi_ptr decodes the game's ANSI path as UTF-8 (lossy) before routing: non-ASCII game paths do not match the router.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:108`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.createfilea`.

<a id="in-imports-createfilew"></a>

### `in.imports.createfilew`: 0x01405154 (iat)

**What it is.** VFS redirect (wide)

- **Site:** import `KERNEL32.dll!CreateFileW`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:109`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.createfilew`.

<a id="in-imports-getfileattributesa"></a>

### `in.imports.getfileattributesa`: 0x014052A4 (iat)

**What it is.** VFS existence checks

- **Site:** import `KERNEL32.dll!GetFileAttributesA`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - Same UTF-8-to-ANSI target problem as CreateFileA.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:110`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.getfileattributesa`.

<a id="in-imports-getfileattributesw"></a>

### `in.imports.getfileattributesw`: not imported (iat)

**What it is.** VFS existence checks (wide)

- **Site:** import `KERNEL32.dll!GetFileAttributesW`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - BFBC2Game.exe does not import GetFileAttributesW: the override never matches (dead).
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:111`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.getfileattributesw`.

<a id="in-imports-getfileattributesexw"></a>

### `in.imports.getfileattributesexw`: not imported (iat)

**What it is.** VFS (wide, extended)

- **Site:** import `KERNEL32.dll!GetFileAttributesExW`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - Not imported by the exe: dead override.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:112`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.getfileattributesexw`.

<a id="in-imports-outputdebugstringa"></a>

### `in.imports.outputdebugstringa`: 0x0140533C (iat)

**What it is.** engine debug strings to the host log ('fb-dbg:')

- **Site:** import `KERNEL32.dll!OutputDebugStringA`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - MOD-FIX-1 lists 0x140533C as a levelfix diag slot (logged with callers) in the retired OPFOR DLL; in bfo levelfix::diag does not claim it, so this one wins - fine, but the caller address the retired OPFOR DLL logged is lost.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:113`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.outputdebugstringa`.

<a id="in-imports-switchtothread"></a>

### `in.imports.switchtothread`: 0x01405268 (iat)

**What it is.** the window thread services DXGI's sent messages while the render-job spin yields (wndthread.rs)

- **Site:** import `KERNEL32.dll!SwitchToThread`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 f121e1c; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:115`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.switchtothread`.

<a id="in-imports-binkopen"></a>

### `in.imports.binkopen`: 0x01405A64 (iat)

**What it is.** skip the stock intro movies in BF1943 / BFBC1

- **Site:** import `binkw32.dll!_BinkOpen@8`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - Era read at each call from hooks::STATE (fine); returns null for skipped movies - the caller must accept a failed open (it does for missing files).
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:118`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.binkopen`.

<a id="in-imports-createwindowexa"></a>

### `in.imports.createwindowexa`: 0x014058AC (iat)

**What it is.** window title / icon branding, dx_overlay window registration

- **Site:** import `USER32.dll!CreateWindowExA`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:136`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.createwindowexa`.

<a id="in-imports-createwindowexw"></a>

### `in.imports.createwindowexw`: not imported (iat)

**What it is.** branding (wide)

- **Site:** import `USER32.dll!CreateWindowExW`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - Not imported by the exe: dead override.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **retire**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:137`. **Table record:** `<suite>/spec/engine/patch_sites/host_core.toml`, id `in.imports.createwindowexw`.

<a id="core-output_ref-find_output"></a>

### `core.output_ref.find_output`: 0x009E07F0 (detour)

**What it is.** The D3D11 renderer's containing-output lookup, replaced so it no longer leaks DXGI outputs (round
ONS-LEAK-1). Not in HK0: added after it.

- **Site:** DC0's function 0x009E07F0 (FindContainingOutput), 304 bytes, at its start; original `83 EC 70 53 56`; patch: E9 <rel32 to
  find_output_entry>. The original is never called.
- **Gate:** always (era `all`; the renderer is shared). A prologue mismatch is logged and DICE's lookup stays.
- **Convention:** thiscall(ecx = renderer), no stack arguments, plain ret, result in `al`. All four callers ignore
  `al`.
- **What it must preserve:** the same output kept at renderer +0x74. The walk uses the adapter at +0x70, the window
  at +0x160, `EnumOutputs` and `GetDesc` (`DesktopCoordinates` at desc +0x40). The window centre is truncated toward
  zero and tested half-open; with no match, output 0 is kept. +0x74 holds exactly one reference. The next lookup or
  the destructor 0x9F4070 releases it.
- **Callers and reach:** 0x9E0FE8 (swap-chain create), 0x9EEB00 (present: the mode and resize path), 0x9EEBA9
  (present: the per-frame fullscreen retry), 0x9FBF30 (renderer init). The host log's `output_ref:` line counts the
  calls per site.
- **Why it exists:** root cause **engine**. DICE's lookup never releases the outputs that do not hold the window
  centre. It also AddRefs the one it keeps on top of `EnumOutputs`' reference, so every call leaks at least one
  12,808-byte output. The present (0x9EEA30) calls it every frame while the window counts as active (0x155D024) but
  `SetFullscreenState` (0x9D801E) fails. That is the state of a game started behind another window: memory grew by
  1-2 MB a second, in BFBC2 as in Onslaught, until the 32-bit process ran out of memory.
- **Evidence:** two full dumps 260 s apart held +26,725 DXGI output objects (+342 MB) and nothing else that grew. A
  DXGI probe (`[debug] dxgi_output_probe`) counted 40-95 lookups a second in that state. The independent review
  REVIEW-LEAK1 disassembled 0x9E07F0-0x9E091F and its four call sites and found the references balanced.
- **Risks and defects:**
  - DICE's per-frame fullscreen retry no longer runs behind another window: `core.fullscreen_focus.enter_retry`
    (ONS-FOCUS-1) holds it until the game is in the foreground.
- **How it is verified:** `cargo test -p opfor-host output_ref`; live: ONS_MP_002 behind another window, 69,367
  lookups, memory flat (0.006 MB/s).
- **History:** added 2026-12-18 by ONS-LEAK-1; reviewed by REVIEW-LEAK1.
- **Code:** `crates/opfor-host/src/output_ref.rs:31`. **Table record:**
  `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.output_ref.find_output`.

<a id="core-fullscreen_focus-enter_retry"></a>

### `core.fullscreen_focus.enter_retry`: 0x009EEB95 (detour)

**What it is.** The present's enter-fullscreen branch, which now runs only while the game window is in the
foreground (round ONS-FOCUS-1). Not in HK0: added after it.

- **Site:** in DC0's function 0x009EEA30 (the D3D11 renderer's present, 738 bytes), not at its start; original
  `84 DB 74 38 8B CE` (`test bl, bl` / `je 0x9EEBD1` / `mov ecx, esi`); patch: E9 <rel32 to enter_entry> + 90.
- **Gate:** always (era `all`; the renderer is shared). A byte mismatch is logged and DICE's branch stays.
- **Convention:** mid-function: esi = renderer, bl = DICE's enter decision. The stub re-implements the `je` and the
  `mov`; `pushad` / `popad` around the host call, so every register is DICE's on both exits.
- **What it must preserve:** DICE's decision when it does not enter (bl = 0 goes to 0x9EEBD1 as before), and its
  enter path when the game is in the foreground (0x9EEB9B with ecx = esi). The leave branch (0x9EEB6A), the
  mode-change path (0x9EEADC - 0x9EEB65, which calls 0x9E1150 twice per mode change: windowed at 0x9EEAE7 /
  0x9EEAF2, then with the state +0x184 already holds at 0x9EEB5F / 0x9EEB65) and the frame pacing are untouched.
- **Callers and reach:** 0x9EEA30 runs once per presented frame on the window's thread. bl is set when the renderer
  is not fullscreen (+0x184 = 0), the active flag 0x155D024 is set and the settings ask for fullscreen (settings
  +0x35). The host log's `fullscreen_focus:` lines say when the retry is held or runs again, and the exit report
  counts the frames.
- **Why it exists:** root cause **engine**. The active flag only says the window is its own thread's active window.
  A game started while another program holds the foreground still gets `WM_ACTIVATE(WA_ACTIVE)`, so
  `SetFullscreenState` (0x9D801E) failed every frame and the present retried every frame. Each retry released the
  views, looked up the containing output (0x9E07F0, the ONS-LEAK-1 leak) and rebuilt the depth buffer: 40-95
  retries a second, 234,204 in one 28-minute ONS-LEAK-1 run. Now the retry also needs `GetForegroundWindow()` to be
  the game window (0x155D020). A background run (`OPFOR_BACKGROUND_WINDOW`) never enters fullscreen.
- **Evidence:** ONS-FOCUS-1 disassembled 0x9EEA30 - 0x9EED11 from BFBC2Game.exe 795745: the only reads of the
  active flag are the enter and leave decisions, and nothing jumps into the 6 patched bytes.
- **Risks and defects:**
  - With the game in the foreground nothing changes: a fullscreen switch that fails for another reason still
    retries every frame, as DICE's does.
  - `GetForegroundWindow` can return no window during an activation change: that frame waits, the next decides again.
  - The trampoline `install_detour` allocates is never used (one allocation per process).
- **How it is verified:** `cargo test -p opfor-host fullscreen_focus`; the bytes by the pending-site test against
  the game image; live: see ONS-FOCUS-1's results.
- **History:** added 2026-12-18 by ONS-FOCUS-1.
- **Code:** `crates/opfor-host/src/fullscreen_focus.rs:37`. **Table record:**
  `<suite>/spec/engine/patch_sites/host_core.toml`, id `core.fullscreen_focus.enter_retry`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/host_core.toml`; the host is checked against it by `cargo test -p opfor-host patch_sites` (the vendored `patch_sites.rs`, regenerated by `crates/opfor-host/tools/regen_patch_sites.ps1`).
- The HK0 report: ../../research/rounds/HK0_REPORT_2026-11-27.md.
- DC0, the private decompiled database: `<suite>/tools/exedb/README.md` (addresses only are quoted here).
