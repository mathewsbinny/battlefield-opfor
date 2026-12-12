---
title: Input
type: explanation
audience: developer
status: current
owner: input
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Input

This page explains how the BFBC2 PC engine reads pads, keyboard and mouse, how its aim assist is tuned, and what the
engine host changes so each game plays with a pad the way its console original did. Read it before you touch the pad
path, the input maps or the aimer swap.

## The problem
BFBC2 for PC was patched for keyboard and mouse: DICE's PC patch unbound every pad entry, and the engine reads one
DirectInput pad only. The console games (BFBC2 Xbox, BF1943, BFBC1) each have their own pad layout, look curve and aim
assist. bfo must give every game a working pad, with its own console feel, without shipping any game's data.

The engine rules behind this page are in `<suite>/spec/engine/input.md` (INP-*), `<suite>/spec/engine/soldier.md`
(SOLD-*, aim assistance) and `<suite>/spec/engine/menus.md` (MENU-RT-5, key events at 0xF82020).

## How it works

### The engine
- **One pad.** The PC reads a single DirectInput "global pad" (data at 0x0150A470). Its update (0x7CC4A0, called from
  the client input at 0x7D2480) fills 18 button floats and four axes, with both triggers on one axis.
- **XInput is present but unused:** an XInput device exists in the executable but is never created, and no code drives
  rumble.
- **Three data layers:** device to concept (concept partitions), concept to action (mapping partitions per player
  entry), and the input configuration (four user maps, the controls screen's layout). There are 50 entry input
  actions and 77 input concepts. User bindings are XML files, used only when their version is 11 or more.
- **Tuning is data:** dead zones and curves per device entry and per vehicle axis, camera sensitivities,
  `HaloAimerData` (its `Suck*` aim-assist terms are zero on PC) and `SoldierAutoAimData`. The sensitivity sliders go
  through the setters 0x7CC820 and 0x7CC840 and store a float with no clamp.

### The games' aimers
Decoded from each game's data. `DefaultHaloAimer` has the same partition and instance GUIDs in all three games.

| Game | Input curve | Yaw / pitch speed | Acceleration | Aim assist |
|---|---|---|---|---|
| BFBC2 PC | 0.3x + 0.4x^4 + 0.3x^8 | 50 / 105 | none | off |
| BFBC2 Xbox | 0.1x + 0.4x^2 | 3.5 / 2.5 | 1.5x above 90 % stick | on |
| BF1943 | 0.3x + 0.4x^4 + 0.3x^8 (linear when zoomed) | 4 / 1.5 | none | on |
| BFBC1 | 0.3x + 0.7x^4 | 4.5 / 1.5 | none | on, the same terms as BF1943 |

BF1943 and BFBC1 also have a prone pose (BFBC2 does not) and their own pad layouts: BF1943 has 8 soldier presets plus
plane, bombing raid, vehicle and mounted-gun curves; BFBC1 has Xbox and PS3 maps, vehicle and laser-designator inputs,
and its own weapon model (Y melee, RB toggles main weapon and launcher, LB cycles kit items).

### The pad in play
`crates/opfor-host/src/pad.rs` makes one pad read serve the game and the host's menus:

```text
virtual pad ([dev] virtual_pad) | first XInput slot | PlayStation pad (raw input)
        |
        v
input_scheme: radial dead zones, split triggers, stick and button presets
        |
        v
detour of the pad update 0x7CC4A0 --> global pad 0x0150A470 --> the engine's own merge and bindings
```

- The client input skips the pad update when no DirectInput device exists (`je` at 0x7D24F9). The host makes that
  jump a no-op and detours the update: an XInput, Sony or virtual state fills the floats; else the original runs when
  a DirectInput device exists; else the pad reads idle.
- **Bindings:** each era's console layout is written into the era's user input maps (`opfor_vfs::inputmap`) on the
  era folder's first use in a run. Rows the player bound are kept; keyboard and mouse rows are left alone.
- **Look:** the right stick is shaped by the host to the era's console curve and speed (`look_tuning` in
  `crates/opfor-vfs/src/inputmap.rs`). `[input] look_speed` in `config/opfor.ini` multiplies it.
- **Inventory cycle:** the console games cycle weapons with one press, but the PC concept steps once per frame while
  held, so a press becomes a one-frame pulse on a pad slot the PC pad never uses.
- **Scoreboard:** in BFBC2 and Vietnam, Back tapped is spot / order and Back held for 300 ms is the scoreboard.
  BF1943 and BFBC1 use both pulse slots for the inventory, so their Back carries the scoreboard itself.
- **Scheme and presets** (`input_scheme.rs`): `[input] scheme = faithful | standard` (each game's own layout, or
  BFBC2's Xbox layout everywhere; default `faithful`), plus stick and button presets. Keyboard and mouse always use
  BFBC2 PC's aimer with no assist.

### PlayStation pads
`controller.rs` finds DualShock 3, DualShock 4, DualSense and DualSense Edge pads (USB vendor `054C`) through Win32
Raw Input and translates their reports to an XInput state, without DS4Windows or Steam Input.

### Button prompts
`prompts.rs` patches the engine's `extern.platform` string at 0x95B7D3 and switches it on each UI frame between
`Win32` (keyboard and mouse), `Xenon` (Xbox) and `Ps3` (PlayStation) as input arrives. The PC already holds the whole
Xbox and PlayStation button-art library (`platform_buttons`, frame labels `Xenon` and `Ps3`), so the switch is a
string, not an asset swap. `controller_prompts = auto | xbox | ps3` in `config/opfor.ini` fixes the choice (default
`auto`). Art already on screen does not refresh until its movie reads `extern.platform` again.

### The aimer swap
`padaimer.rs` gives a pad the console aimer:
1. The player extracts it from their own Xbox 360 disc:
   `opfor-cli extract-console-aimer --pc <PC mp_common level-00.fbrb> --xbox <Xbox mp_common level-00.fbrb>`, which
   writes `config/opfor_console_aimer.ini`. It is never shipped.
2. A background thread finds the live `HaloAimerData` instances by their PC values in private read-write memory,
   every 3 s until found, and checks each still holds what it wrote before writing again.
3. While a pad is active it writes the console curve, speeds, acceleration and `Suck*` terms; with keyboard and mouse
   it restores the saved PC values.

Whether the PC's aimer code applies `Suck*` at all is not proven (**static only**).

### Console-era input data
At install, BFBC1's and BF1943's input references are rewritten onto BFBC2's PC soldier, vehicle and air concepts and
mappings (`opfor-cli era-ui-input-parity --era bfbc1 | bf1943`, `crates/opfor-cli/src/era_parity.rs`).

## Design choices
- **Feed the engine's own pad.** Filling the global pad keeps DICE's merge, bindings and vehicle code; nothing
  downstream needs a patch.
- **Each game's feel from the player's own disc.** The console aimers and layouts are game data, so they are read from
  the player's files and never shipped ([decision 0012](../../../decisions/0012-never-ship-ea-content.md)).
- **One device state drives the look.** The host-owned device state (`ui_state.rs`) decides art, prompt text and
  controls page together. See [decision 0009](../../../decisions/0009-v1-controller-support.md).

## Limits
- The PC has no controller settings page: the Xbox settings movie's controls tab, schemes, vibration and stick presets
  have no PC twin.
- BF1943's ported `ww2_common` holds a `DefaultHaloAimer` with yaw = pitch = 5000. If it wins the shared GUIDs, the
  aimer swap never fires in BF1943 and its mouse turn rate is not BFBC2's (**static only**).

## See also
- [Input patch sites](../../reference/host-patches/input.md)
- [Menus and APT](menus-and-apt.md)
