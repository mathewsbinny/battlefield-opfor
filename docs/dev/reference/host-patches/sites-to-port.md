---
title: "Host patches: sites still to port"
type: reference
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Host patches: sites still to port

Engine sites the retired OPFOR DLL patched and battlefield-opfor's host does not patch yet, with what each does and
how to port it. Read it before you work on pad sensitivity or pad button names in prompts.

**Static only:** checked against the executable and its decompiled database, not in a live run. The host source was
searched for each address on 2026-12-12: none of the four is patched.

The other sites of the old comparison are settled. The pad update 0x7CC4A0 is ported (`crates/opfor-host/src/pad.rs`,
[input](input.md)), and so are the three server-browser sites 0x9421F0, 0x95178F and 0x956C2F
(`crates/opfor-host/src/server_browser.rs`, [eras and menus](era-menus.md)). The old dev-only probes and the
all-or-nothing signature check are not needed: the host checks every site's bytes itself ([host patches](README.md)).

## The sites

| Site | Address | Kind | What it does | Better hook |
|---|---|---|---|---|
| [`opfor.input.set_joy_yaw`](#opfor-input-set_joy_yaw) | 0x007CC820 | detour | records the joystick yaw scale for the console aim speeds | the vtable slot 0x142F464 |
| [`opfor.input.set_joy_pitch`](#opfor-input-set_joy_pitch) | 0x007CC840 | detour | the pitch twin of `set_joy_yaw` | the vtable slot 0x142F468 |
| [`opfor.input.concept_key_name`](#opfor-input-concept_key_name) | 0x0059F6C0 | detour | names the pad button in the interaction prompt | (as written) |
| [`opfor.input.bindings_key_name`](#opfor-input-bindings_key_name) | 0x00758800 | detour | names the pad button in hints and tooltips | (as written) |

Porting them is open work in the input lane of [the task list](../../../tasks/TASKS.md).

## Site by site
<a id="opfor-input-set_joy_yaw"></a>

### `opfor.input.set_joy_yaw`: 0x007CC820 (detour)

**What it is.** Records the game's joystick yaw scale (0.5-1.5) and computes the console sensitivity from Sensitivity3/4 via 0x80D0C0; with an XInput pad the field is held at 1.0 so the sensitivity goes into the aim speeds instead.

- **Site:** in DC0's function 0x007CC820, 17 bytes, at its start; original `F3 0F 10 44 24 04`; patch: E9 <rel32 to SetJoyYawStub> + 1 x 90.
- **Gate:** with the pad hook (same ini) (era `all`).
- **Convention:** thiscall(ecx = player input, 1 float stack arg), ret 4; writes the float to ecx+0xB4.
- **What it must preserve:** ecx, the stack arg; the stub also captures edi (the settings object) when the return address lies in 0x7C4790-0x7C4894. Copied bytes are one movss with no relative operand: trampoline safe
- **Callers and reach:** 0 direct callers per DC0; it is virtual: its address sits in .rdata at 0x142F464 (vtable entry), called from the joystick-settings apply function 0x7C4790
- **Why it exists:** root cause **engine**: the PC sliders scale the DirectInput stick directly; console aim speeds need the raw value
- **A better hook:** the vtable slot 0x142F464 (a data write, no trampoline) - equivalent; or read +0xB4 after the apply function returns
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`), INP-SET-1 (`<suite>/spec/engine/input.md`); DC0: 0x7CC820 confirmed, 17 bytes, found by orphan, 0 callers; dword reference to 0x7CC820 at 0x142F464 (.rdata).
- **Risks and defects found by HK0:** none.
- **How it is verified:** static; live: change the in-game stick sensitivity with a pad connected
- **Verdict:** **port**, confidence high.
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
- **Risks and defects found by HK0:**
  - DC0 does not define a function here; the bytes (movss xmm0,[esp+4] / movss [ecx+0xB8],xmm0) were checked with capstone
- **How it is verified:** static; live as set_joy_yaw
- **Verdict:** **port**, confidence high.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.input.set_joy_pitch`.

<a id="opfor-input-concept_key_name"></a>

### `opfor.input.concept_key_name`: 0x0059F6C0 (detour)

**What it is.** While the pad is in use, the interaction prompt ('ENTER' + key) names the concept's pad binding as an Xbox button instead of the keyboard key.

- **Site:** in DC0's function 0x0059F6C0, 478 bytes, at its start; original `83 EC 18 55 56 57`; patch: E9 <rel32 to ConceptKeyNameDetour> + 1 x 90.
- **Gate:** ini [input] prompts=auto\|pad (not pc) (era `all`).
- **Convention:** thiscall(ecx = binding manager 0x1570EF0, string* out, concept id), ret 8.
- **What it must preserve:** ecx, both args; the out string must be constructed when the detour answers itself (the retired OPFOR DLL built it with 0x4014C0). No relative branch in the copied prologue
- **Callers and reach:** DC0 lists 0 callers; an E8 scan finds 0x779137 and 0x77917E, both inside the HUD getter 0x777B30, which DC0 defines only partly (355 bytes, the interior an orphan 0x777C37) - the interaction-prompt case 0x7790A3
- **Why it exists:** root cause **engine**: PC prompt text prefers mouse, then keyboard, then pad bindings
- **Evidence:** spec rules MOD-IN-1 (`<suite>/spec/engine/module.md`); DC0: 0x59F6C0 confirmed, 478 bytes, callees include 0x59B940 (device key name); E8 scan: 0x779137, 0x77917E.
- **Risks and defects found by HK0:**
  - DC0's caller table misses both callers (HUD getter under-defined)
- **How it is verified:** live: approach a vehicle with a pad in use; prompt shows the Xbox button
- **Verdict:** **port**, confidence high.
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
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: a hint with a pad in use
- **Verdict:** **port**, confidence high.
- **Code:** `-`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_only.toml`, id `opfor.input.bindings_key_name`.

## See also
- [Input](input.md): the input sites the host does patch.
- `MOD-IN-1` (`<suite>/spec/engine/module.md`) and `INP-SET-1` (`<suite>/spec/engine/input.md`).
