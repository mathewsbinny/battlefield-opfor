# Input: pads, keyboard and mouse, aim assist

**Status:** **written**; checked 2026-11-28 (KB1). The PC side is static RE; the console layouts and look curves were
tested in game in project-opfor-bfbc2; aim assist was never seen working. INP0 to INP6 are **queued** (suite ROADMAP,
2026-11-28).

## Current truth: the engine
- **One pad.** The PC reads a single DirectInput "global pad" (data at 0x0150A470). Its initialisation (0x7E7D50)
  picks a profile by USB id; its update (0x7CC4A0, one caller: the client input 0x7D2480) fills 18 buttons and 4
  axes, with both triggers on one axis.
- **XInput is present but dead:** a full XInput device exists in the executable but is never created; no code drives
  rumble.
- **Three data layers:** device to concept (concept partitions), concept to action (mapping partitions per player
  entry), and the input configuration (four user maps, the controls screen's layout). 50 entry input actions, 77
  input concepts. User bindings are XML files used only when their version is 11 or more.
- **Tuning is data:** dead zones and curves per device entry and per vehicle axis, camera sensitivities,
  `HaloAimerData` (7 instances; its `Suck*` aim-assist terms are zero on PC) and `SoldierAutoAimData`. The AimAssist
  setting is hidden. The sensitivity sliders go through the setters 0x7CC820 / 0x7CC840 and store a float with no
  clamp.

## The games' aimers (decoded from each game's data)
`DefaultHaloAimer` has the same partition and instance GUIDs in all three games.

| Game | Input curve | Yaw / pitch speed | Acceleration | Aim assist |
|---|---|---|---|---|
| BFBC2 PC | 0.3x + 0.4x^4 + 0.3x^8 | 50 / 105 | none | off |
| BFBC2 Xbox | 0.1x + 0.4x^2 | 3.5 / 2.5 | 1.5x above 90 % stick | on |
| BF1943 | 0.3x + 0.4x^4 + 0.3x^8 (linear when zoomed) | 4 / 1.5 | none | on |
| BFBC1 | 0.3x + 0.7x^4 | 4.5 / 1.5 | none | on, the same terms as BF1943 |

BF1943 and BFBC1 also have a prone pose (BFBC2 does not), and their own pad layouts: BF1943 8 soldier presets plus
plane, bombing raid, vehicle and mounted-gun curves; BFBC1 Xbox and PS3 maps plus vehicle and laser-designator inputs,
and its own weapon model (Y melee, RB toggles main weapon and launcher, LB cycles kit items).

**To confirm (INP0, queued):** BF1943's ported `ww2_common` holds a `DefaultHaloAimer` with yaw = pitch = 5000. If it
wins the shared GUIDs, the aimer swap never fires in BF1943 and its mouse turn rate is not BFBC2's. A related port
defect is recorded in [DBXPORT_DEEP_AUDIT.md](../research/opfor/DBXPORT_DEEP_AUDIT.md) defect 3 (the hand-held WW2
weapons got the generic aimer; fixed by the suite's dbxport rewrite, 2026-11-09).

## What exists
### project-opfor-bfbc2 (C++ module, tested in game to 2026-10-26)
MOD-IN-1, a replacement of the pad update (separate triggers, radial dead zones, LT tap-or-hold aim, Y toggle, a menu
pad with a virtual mouse); stick curve presets; console layouts written into the user files; device prompts. Aim
assist was built, but the aimer instances were never found in memory. Not done: rumble, the console's 16 presets per
control type, PlayStation pads. State and next steps: [CONTROLLER_PLAN.md](../plans/opfor/CONTROLLER_PLAN.md).

### battlefield-opfor (`crates/opfor-host`, checked against main 2026-11-28)
- **Sony pads** (`controller.rs`): DualShock 3, DualShock 4, DualSense and DualSense Edge (USB vendor `054C`) found
  through Win32 Raw Input and their HID reports translated to an XInput state, without DS4Windows or Steam Input. An
  `XInputGetState` hook serves that state, but it does not reach gameplay, which reads the DirectInput pad.
- **Prompts** (`prompts.rs`): live switching between keyboard and mouse (Win32), Xbox 360 (Xenon) and PlayStation
  (PS3) prompts as input arrives; `controller_prompts = auto | xbox | ps3` in `config/opfor.ini` (default `auto`).
- **Aimer swap** (`padaimer.rs`): the user extracts the console aimer from their own Xbox 360 disc,
  `opfor-cli extract-console-aimer --pc <PC mp_common level-00.fbrb> --xbox <Xbox mp_common level-00.fbrb>`, into
  `config/opfor_console_aimer.ini` (never shipped). A background thread finds the live `HaloAimerData` instances by
  their PC values in private read-write memory, every 3 s until found, and checks each instance still holds what it
  wrote before writing again (the fix OPFOR made after its code audit's M5). While a pad is active it writes the
  console curve, speeds, acceleration and `Suck*` terms; with keyboard and mouse it restores the saved PC values. One
  set serves every era.
- **Menu tree reader** (`probes.rs`): finds the live APT `menuMC` root from the pointer chain starting at 0x01BE9C5C,
  for controller-aware menu inspection.
- BFBC1's and BF1943's input references are rewritten onto BFBC2's PC soldier, vehicle and air concepts and mappings
  at install (`opfor-cli era-ui-input-parity --era bfbc1 | bf1943`, `crates/opfor-cli/src/era_parity.rs`).
- **Missing:** the MOD-IN-1 pad read, the bindings writer, the HUD key names.

### The in-match pad (HOST-02, live 2026-12-06)
- `pad.rs` feeds the global pad (0x0150A470) from the pad update detour (0x7CC4A0); `opfor_vfs::inputmap` writes the
  era's pad rows into the user input maps on an era folder's first use (keyboard and mouse rows are left alone).
- The right stick is shaped by the host to the era's console curve and speed and sent as a look value per rad/s:
  0.001 per 1.75 rad/s in BFBC2 and BF1943, 100 times that in BFBC1 (measured live; both axes alike). Soldier look
  rows are unscaled; vehicle right-stick rows scale the value back to 0 - 1. `[input] look_speed` multiplies it.
- BFBC2 / Vietnam: Back held 300 ms is the scoreboard (`ConceptScoreboard` gets the pad row next to Tab).
- Proven live with the virtual pad: BFBC2 MP_005 (move, look, fire, reload, grenade, aim, scoreboard, Humvee and tank
  drive, turret look); BF1943 Wake (spawn by A, look, enter and drive a landing craft with LT); BFBC1 Harbour (move,
  look, fire, enter a Humvee; driving did not move it).

## The controller look in the menus (CUI0 and the rulings, 2026-11-28)
- **What the PC already has:** the whole Xbox and PlayStation button-art library (`platform_buttons`, frame labels
  `Xenon` and `Ps3`; `Win32` has no label and plays on into the `Ps3` frame), so the art switch is a string
  (`extern.platform`), not an asset swap. PlayStation art needs exactly `Ps3` (the host wrote `PS3`: CUI-PS3FIX).
- **What the PC lacks:** a controller settings page (the Xbox settings movie's controls tab, schemes, vibration and
  stick presets have no PC twin; PC controls live in the main and HUD movies).
- **Design (CUI0):** one host-owned device state (`ui_state.rs`) drives three small switches: art and prompt text, the
  controls page variant, and the console-only strings; menus supply only variant content, no bundle is swapped at
  run time. Rounds CUI1 (platform string and refresh), CUI2 (key names), CUI3 (console-look strings), CUI-ART.
- **Rulings (the user, 2026-11-28):** BFBC1 and BF1943 show BFBC2's key-cap art for keyboard and mouse; a controls
  page per device (pad and keyboard / mouse); the reconnect dialog is ported; Achievements appear as trophies;
  PlayStation pads show the PS3 art; the Hub gets a "Controller button art" setting (Automatic, Xbox, PlayStation,
  Keyboard / mouse), read by the host.

## The plan (ruled 2026-11-27)
Standard scheme first (BFBC2's Xbox layout and aimer in every era, on the MOD-IN-1 pad read), then each game's own
scheme as the per-era default with a `scheme = faithful | standard` switch; keyboard and mouse always BFBC2 PC's aimer
with no assist. Each game's data comes from the user's own discs and is never shipped. Unproven: whether the PC's
aimer code applies `Suck*` at all (INP0). Rounds INP0 to INP6 in [../plans/bfo-phase.md](../plans/bfo-phase.md).
Keyboard and mouse in the console menus: XBM7, by translating mouse and keys to pad events (0xF82020).

### Console menus by keyboard and pad (MENU-07, 2026-12-07)
The engine's UI action table (0x8FE2D0, jump table 0x8FE38C) gives the APT codes: A 0x12E, B 0x12F, X 0x130,
Y 0x131, D-pad 0x0E / 0x0F / 0x01 / 0x02, Start 0x12D, Back 0x12C, LT 0x132, RT 0x133, LB 0x134, RB 0x135, RS 0x137
(BFBC1's movies call the shoulder codes `lt2` / `rt2` / `lt1` / `rt1`). Until MENU-07, Q / E sent LT / RT under the
names LB / RB, and nothing sent LB / RB, Start or RS.

| Key / mouse | Pad | Code |
|---|---|---|
| Enter, Space | A | 0x12E |
| Esc, Backspace, right click | B | 0x12F |
| R / F | X / Y | 0x130 / 0x131 |
| Arrows, W A S D, wheel | D-pad | 0x0E / 0x0F / 0x01 / 0x02 |
| Q / E | LB / RB | 0x134 / 0x135 |
| Page Up / Page Down, Z / C | LT / RT | 0x132 / 0x133 |
| Tab | Back | 0x12C |
| F1 | Start | 0x12D |
| V, middle click | RS | 0x137 |

- The left button is the pointer's (MENU-06). Only the D-pad keys auto-repeat.
- A translated key is swallowed in the front-end menus: the game's own window procedure never sees it. In the in-game
  console menu it still reaches the game, because the game's own Esc / Tab handling opens and closes that menu.
- The pad (HOST-02): LB / RB, Start / Back and the right stick's click reach their codes. The triggers count as pressed
  past XInput's threshold (30) and send LT / RT. The left stick works as the D-pad.
- BFBC1's `savedGames` is the engine's own list (menu getter 0x76EC30; the native `querySavedGames` 0x76AE90 reads the
  profile's saved-game header). DICE's SP page (main_nav) offers RESUME GAME only when that list has an entry, and
  otherwise opens NEW CAMPAIGN. The host used to answer it with two fixture rows. These enabled RESUME without a save,
  the failed load left the movie's `eatAllNonPopupEvents(true)` on, and the menu ignored all input until a restart
  (VR4's dead-lock). The movie's failed-load path (`continueSPEnd`) never turns the eater off, so a save the engine
  lists but cannot load would still lock the page. That is DICE's own path, and was not seen live.

## Sources
- Round results of 2026-11-28, by round name: CUI0, XBM34-0.
- `<suite>/spec/engine/input.md` (INP-*, 13 rules), `<suite>/spec/engine/soldier.md` (SOLD-*: aim assistance),
  `<suite>/spec/engine/menus.md` (MENU-RT-5: key events 0xF82020).
- `<suite>/ROADMAP.md` row INP0 - INP6 (the ruling of 2026-11-27).
- [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md) question 2 (2026-11-27).
- [CONTROLLER_PLAN.md](../plans/opfor/CONTROLLER_PLAN.md) (state 2026-10-26),
  [BFBC2_CONSOLE_RESEARCH.md](../research/opfor/BFBC2_CONSOLE_RESEARCH.md) (2026-10-14 to 2026-10-31),
  [CPP_CODE_AUDIT.md](../research/opfor/CPP_CODE_AUDIT.md) M5 (2026-11-09).
- battlefield-opfor `crates/opfor-host/src/controller.rs`, `prompts.rs`, `padaimer.rs`, `probes.rs`,
  `crates/opfor-cli/src/main.rs` (`extract-console-aimer`). The loose `docs/CONTROLLER_AIM_ASSIST.md` (KB0) was folded
  into this article in KB1 (2026-11-28).
