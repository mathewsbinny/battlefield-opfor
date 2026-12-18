---
title: "Host patches: input"
type: reference
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Host patches: input

Covers: input: button prompts, the pad aimer, raw input, XInput.

**Static only:** checked against the executable and its decompiled database, not in a live run. 5 sites: 3 replace, 1 fix, 1 retire.

Controller support as the host does it today: the button-prompt platform string (0x95B7D4), the pad aimer's
HaloAimerData scan, raw input for Sony pads, and the XInput override. The retired OPFOR DLL's pad update (0x7CC4A0), stick scale
setters (0x7CC820 / 0x7CC840), menu pad (0xF82020 / 0xF82050) and key names (0x59F6C0 / 0x758800) are not ported
(see [opfor-only.md](sites-to-port.md)); in game the pad is still read through DirectInput, so the XInput and Sony paths
never reach it.

**HK0's findings.**
- The prompts' push immediate is rewritten on every input-device change: point it once at a host buffer and change
  the buffer instead.
- The pad aimer's heap scan for the values 50 / 105 reads freed pages with no fault handling (an access violation
  kills the game), forces console mode off after any rescan while the pad is in use (about 30 times too fast), drops
  switches on a failed try-lock, and passes scale 1.0 so Sensitivity3/4/5 are ignored. **Replacement, a pointer walk:**
  the client soldier S (the `this` of 0x8AC980, reached each frame through 0x81AC70 -> 0x805E20); its current weapon
  W = (S + 0x260)[i] with i from 0x6CE960 on S + 0x248 (S + 0x24C when S + 0x114 bit 0 is set) and the array end at
  S + 0x264 (see 0x882640); the aiming simulation A = W + 0x2C (getter 0x7EFCA0); HaloAimerData = *(A + 0x20); check
  its vtable is 0x145EF10. The aimer math at 0x626540 reads exactly these fields. Walk every weapon on spawn or weapon
  switch, with no thread. Still open: the link from a static global to S. The stick scale setters are a different
  object (slots +0x4C / +0x50 of the client player input, vtable 0x142F418).
- `RidDeviceInfo` is 40 bytes where RID_DEVICE_INFO is 32 on x86, so Sony detection probably never fires; the Sony
  state is never cleared after unplugging.

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`in.prompts.platform_push`](#in-prompts-platform_push) | 0x0095B7D4 | byte_patch | all | **replace** | 1 |
| [`in.prompts.platform_push_runtime`](#in-prompts-platform_push_runtime) | 0x0095B7D4 | byte_patch | all | **replace** | 4 |
| [`in.padaimer.scan_heap`](#in-padaimer-scan_heap) | heap (HaloAimerData instances, vtable 0x | scanner | console | **replace** | 4 |
| [`in.controller.raw_input`](#in-controller-raw_input) | host code (no exe address) | probe | all | **fix** | 4 |
| [`in.imports.xinputgetstate`](#in-imports-xinputgetstate) | 0x01405A5C | iat | all | **retire** | 2 |

## Trail, site by site

<a id="in-prompts-platform_push"></a>

### `in.prompts.platform_push`: 0x0095B7D4 (byte_patch)

**What it is.** extern.platform answers the active input device so the Flash button art picks Xbox / PlayStation frames.

- **Site:** in DC0's function 0x0095A1B0 (spec_manager_s_generic_getter (UI manager generic extern getter)), 14243 bytes, +0x1624; 70 B6 40 01 (imm32 of push 0x140B670 'Win32' at 0x95B7D3); patch: the address of a host static string 'Win32' / 'Xenon' / 'PS3'.
- **Gate:** always (no ini: the retired OPFOR DLL has [input] prompts=auto) (era `all`).
- **Convention:** mid-function immediate; the next instruction call 0xF7C5C0 copies the string into an Apt string (so the buffer only has to live for that call).
- **What it must preserve:** n/a (data operand)
- **Callers and reach:** getter 0x95A1B0: 2 callers (main menu extern getter 0x76EC30, HUD getter 0x777B30); the 'platform' case
- **Why it exists:** root cause **n/a**.
- **A better hook:** Write the immediate ONCE to point at a host-owned static 8-byte buffer and change the buffer's contents (or keep three static strings and swap a data pointer read by a tiny hook) - no code writes after start-up.
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`); exe 0x95B7D3: 68 70 B6 40 01 / call 0xF7C5C0; 0x140B670 'Win32' is pushed by 14 other sites; only 0x95B7D4 is patched.
- **Risks and defects found by HK0:**
  - The first write happens at install (fine), but the same code bytes are rewritten again at run time on every device change (see in.prompts.platform_push_runtime).
- **How it is verified:** static: bytes; live: switch pad <-> mouse in the menu, prompts change
- **Verdict (HK0):** **replace**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/prompts.rs:36`. **Table record:** `<suite>/spec/engine/patch_sites/input.toml`, id `in.prompts.platform_push`.

<a id="in-prompts-platform_push_runtime"></a>

### `in.prompts.platform_push_runtime`: 0x0095B7D4 (byte_patch)

**What it is.** Switch the button-prompt platform while the game runs.

- **Site:** in DC0's function 0x0095A1B0 (spec_manager_s_generic_getter), 14243 bytes, +0x1624; (already patched) host string pointer; patch: pointer to 'Win32' / 'Xenon' / 'PS3' chosen per frame.
- **Gate:** run time, on every input-device change (era `all`).
- **Convention:** run-time code write from the UI frame (hooks.rs:695 -> prompts::sync_frame).
- **What it must preserve:** n/a
- **Callers and reach:** as above
- **Why it exists:** root cause **n/a**.
- **A better hook:** as in.prompts.platform_push
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - Run-time code patching (VirtualProtect + write + FlushInstructionCache) on each device flip; safe only while the getter runs on the same thread as sync_frame - a data buffer removes the question.
  - sync_frame also calls padaimer::set_pad_active(pad, 1.0, 1.0): the joystick sensitivity (Sensitivity3/4/5, the console formula the retired OPFOR DLL applies) is never passed, so the console aimer speeds ignore the player's sliders.
  - set_pad_active uses try_lock and silently drops the switch when the padaimer scan thread holds the lock; LAST_DEVICE is already updated, so the aimer stays in the wrong tuning until the next device change.
  - 'PS3' as a platform value: no evidence the PC movies have PS3 button frames (the retired OPFOR DLL only ever used Xenon); unverified.
- **How it is verified:** live: rapid pad/mouse switching; check the aimer log 'padaimer: switched to ...' follows every prompts switch
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/prompts.rs:61`. **Table record:** `<suite>/spec/engine/patch_sites/input.toml`, id `in.prompts.platform_push_runtime`.

<a id="in-padaimer-scan_heap"></a>

### `in.padaimer.scan_heap`: heap (HaloAimerData instances, vtable 0x0145EF10) (scanner)

**What it is.** Console aim assist / stick curves for pads.

- **Site:** PC HaloAimerData values (YawSpeed 50 / 105 at +0xB4, PitchSpeed +0xB8, polynomial +0x84, Suck* +0x50..+0xB0); patch: console tuning floats written into the live instances while a pad is in use, saved PC values written back on KBM.
- **Gate:** config/opfor_console_aimer.ini present (user-imported console data) (era `console`).
- **Convention:** background thread 'opfor-padaimer-scan' every 3 s: VirtualQuery walk of all private RW memory, 4-byte stride compare.
- **What it must preserve:** restores the exact saved PC values (when the instance still holds what was written)
- **Callers and reach:** n/a
- **Why it exists:** root cause **n/a**.
- **A better hook:** Pointer walk instead of the scan (DC0 + exe): the client soldier's weapon component (this of 0x8AC980, reached each frame 0x81AC70 -> 0x805E20 -> 0x8AC980) -> current weapon W = (S+0x260)[index], index from 0x6CE960 on S+0x248 (S+0x24C when S+0x114 bit 0 is set), bounds S+0x264 (see 0x882640) -> aiming simulation A = W+0x2C (getter 0x7EFCA0) -> HaloAimerData = *(A+0x20) (the runtime halo aimer at A+0x20 holds its data at +0; same object as *(*(A)+0x78), SoldierAimingSimulationData.HaloAimer, typeinfo.json offset 120); confirm *(ptr) == 0x0145EF10. The aimer math 0x626540 (callers 0x629E10, 0x62A080 <- 0x8AC4E0) reads exactly these fields (+0x6C, +0x70, +0xA4, +0xB4, +0xB8, +0xBC, +0xBD). The 7 instances are shared data (SoldierWeaponData+0x9C -> +0x78), so walking every weapon in S's weapon array (S+0x260..+0x264) reaches the ones in use; re-walk on spawn / weapon switch, no thread. Reaching S from a global was not finished in this audit (the local client soldier's owner chain above 0x81AC70). Note: the joystick yaw / pitch SCALE (setters 0x7CC820 / 0x7CC840 = vtable 0x142F418 slots +0x4C / +0x50, written by the apply method 0x7C4790 = slot +0x44 from Sensitivity3/4/5 via 0x80D0C0) lives in a different object: the client player input (vtable 0x142F418, size 0xBC, ctor 0x7CC7C0, created by 0x596C50 into owner+4), whose +0xB4 / +0xB8 multiply the global pad 0x150A470's stick values (0x150A4DC / 0x150A4E0) in the client input 0x7D2480 right after the pad update call at 0x7D2504. It is not the HaloAimerData owner; the same +0xB4/+0xB8 offsets are a coincidence.
- **Evidence:** spec rules INP-TUNE-1 (`<suite>/spec/engine/input.md`), SOLD-AIM-1 (`<suite>/spec/engine/soldier.md`), MOD-IN-1 (`<suite>/spec/engine/module.md`); exe vtable 0x145EF10 (slot 2 0x139E440 getType); exe 0x8AC9BD-0x8ACB33: ebx=0x882640(esi), aimsim=0x7EFCA0(ebx)=[ebx+0x2C], ecx for 0x8AC4E0; DC0 0x8AC4E0 reads *(this)+0x78 / +0x60 / +0x30 / +0x10 / +0x28; exe 0x7CC7FF vtable 0x142F418, 0x7CC826 [ecx+0xB4].
- **Risks and defects found by HK0:**
  - The scanner reads memory on another thread with VirtualQuery-then-dereference; a region freed between the query and the read faults, and the host has no SEH - an access violation in the scan thread kills the game.
  - Identity check is loose: any object with a vtable in 0x401000-0x1C50000 and the PC values matches; the real HaloAimerData vtable is 0x0145EF10 (stored by its constructors 0x139F0F0 / 0x139FAD0 / 0x13A0FB0) and could be compared exactly.
  - After a rescan (a level change moves the instances) console_on is forced false while the pad is still in use, and nothing re-applies the console tuning until prompts sees a device change - the pad plays with PC speeds (30x too fast) after the first level change.
  - write_tuning from the scan thread races the game thread's reads of the same floats (benign tearing only, 4-byte aligned).
- **How it is verified:** live: log the walked pointers next to the scan's results on one level; they must be the same 7 (or fewer, in use) instances
- **Verdict (HK0):** **replace**, confidence medium.
- **History:** added 2026-11-27 911dea4 (port runtime features); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/padaimer.rs:276`. **Table record:** `<suite>/spec/engine/patch_sites/input.toml`, id `in.padaimer.scan_heap`.

<a id="in-controller-raw_input"></a>

### `in.controller.raw_input`: host code (no exe address) (probe)

**What it is.** Detects Sony pads (VID 054C) for PlayStation prompts and translates their USB HID report 0x01 into an XInput-style state.

- **Site:** .
- **Gate:** always (era `all`).
- **Convention:** WM_INPUT handler on the game window (dx_overlay.rs registers RawInput usage 1/4, 1/5 with RIDEV_INPUTSINK).
- **What it must preserve:** n/a
- **Callers and reach:** dx_overlay.rs:1024
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules INP-PAD-1 (`<suite>/spec/engine/input.md`).
- **Risks and defects found by HK0:**
  - RidDeviceInfo is declared 40 bytes (4+4+16+16) but RID_DEVICE_INFO is 32 on x86 (union = the 24-byte keyboard member); cbSize = 40 makes GetRawInputDeviceInfoW(RIDI_DEVICEINFO) fail its size check, so Sony detection (and the whole translation) likely never triggers.
  - SONY_STATE is never cleared: after the pad is unplugged poll_sony_xinput keeps returning the last report (stuck sticks / buttons wherever it is consumed).
  - Only USB report 0x01 is parsed; Bluetooth DS4 (0x11) / DualSense (0x31) reports are ignored; DS3 is listed but not parsed.
  - The translated state reaches the exe only through the XInputGetState import override, which the exe's live code does not call (see in.imports.xinputgetstate): in game the Sony pad is still read through DirectInput's generic profile; the translation feeds ui_state device detection only.
- **How it is verified:** unit: size_of::<RidDeviceInfo>() == 32; live: a DS4 on USB logs PlayStation prompts
- **Verdict (HK0):** **fix**, confidence medium.
- **History:** added 2026-11-27 0838b42; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/controller.rs:298`. **Table record:** `<suite>/spec/engine/patch_sites/input.toml`, id `in.controller.raw_input`.

<a id="in-imports-xinputgetstate"></a>

### `in.imports.xinputgetstate`: 0x01405A5C (iat)

**What it is.** fall back to the translated Sony HID state when no XInput pad is on slot 0

- **Site:** import `XINPUT1_3.dll!#2 XInputGetState (by ordinal, matched through resolve_ordinal_override)`; patch: import slot resolved to the host's hook (pe_loader.rs:207).
- **Gate:** always (era `all`).
- **Convention:** stdcall, same signature as the Win32 export.
- **What it must preserve:** yes (GetLastError is whatever the real call left)
- **Callers and reach:** the exe's calls through the import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-BFO-1 (`<suite>/spec/engine/module.md`).
- **Risks and defects found by HK0:**
  - The exe reads XINPUT1_3 only from the console XInput device (IAT reads at 0xE42CE2-0xE42CEE) whose constructor 0x7D6890 has no caller (INP-PAD-1); the PC pad path is DirectInput (0x7CC4A0). The override is effectively dead for the game; bfo's own ui_state loads xinput directly.
  - ORIG is a OnceLock set from whichever xinput DLL resolves first; fine.
- **How it is verified:** static: the exe's import table (pefile); live: host log 'overrides'
- **Verdict (HK0):** **retire**, confidence medium.
- **History:** added 2026-11-27 0838b42; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/imports.rs:124`. **Table record:** `<suite>/spec/engine/patch_sites/input.toml`, id `in.imports.xinputgetstate`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/input.toml`; the host is checked against it by `cargo test -p opfor-host patch_sites` (the vendored `patch_sites.rs`, regenerated by `crates/opfor-host/tools/regen_patch_sites.ps1`).
- The HK0 report: ../../research/rounds/HK0_REPORT_2026-11-27.md.
- DC0, the private decompiled database: `<suite>/tools/exedb/README.md` (addresses only are quoted here).
