# Input: pads, keyboard and mouse, aim assist

**Status:** **written**. The PC side is static RE; the console layouts and look curves were tested in game in
project-opfor-bfbc2; aim assist was never seen working. INP0 to INP6 are **queued**.

## Current truth: the engine
- **One pad.** The PC reads a single DirectInput "global pad" (0x0150A470). Its initialisation (0x7E7D50) picks a
  profile by USB id; its update (0x7CC4A0) fills 18 buttons and 4 axes, with both triggers on one axis.
- **XInput is present but dead:** a full XInput device exists in the executable but is never created; no code drives
  rumble.
- **Three data layers:** device to concept (concept partitions), concept to action (mapping partitions per player
  entry), and the input configuration (four user maps, the controls screen's layout). 50 entry input actions, 77
  input concepts. User bindings are XML files used only when their version is 11 or more.
- **Tuning is data:** dead zones and curves per device entry and per vehicle axis, camera sensitivities,
  `HaloAimerData` (7 instances; its `Suck*` aim-assist terms are zero on PC) and `SoldierAutoAimData`. The AimAssist
  setting is hidden. The sensitivity sliders go through 0x7CC820 / 0x7CC840 and store a float with no clamp.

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

**To verify:** BF1943's ported `ww2_common` holds a `DefaultHaloAimer` with yaw = pitch = 5000. If it wins the shared
GUIDs, the aimer swap never fires in BF1943 and its mouse turn rate is not BFBC2's (INP0).

## What exists
- **project-opfor-bfbc2:** MOD-IN-1, a replacement of the pad update (separate triggers, radial dead zones, LT
  tap-or-hold aim, Y toggle, a menu pad); stick curve presets; console layouts written into the user files; device
  prompts. Aim assist built but the aimer instances were never found in memory.
- **battlefield-opfor:** native Sony pads (DS3, DS4, DualSense) translated to an XInput state; an `XInputGetState`
  hook (it does not reach gameplay, which reads the DirectInput pad); live prompt switching between Win32, Xenon and
  PS3; an aimer swap that finds the live aimers by their PC values and writes the user-extracted Xbox values while a
  pad is active (one set for all eras); BFBC1's input references rewritten onto BFBC2's PC actions. Missing: the
  MOD-IN-1 pad read, the bindings writer, the HUD key names.

## The plan (ruled 2026-11-27)
Standard scheme first (BFBC2's Xbox layout and aimer in every era, on the MOD-IN-1 pad read), then each game's own
scheme as the per-era default with a `scheme = faithful | standard` switch; keyboard and mouse always BFBC2 PC's aimer
with no assist. Unproven: whether the PC's aimer code applies `Suck*` at all. Rounds INP0 to INP6 in
[../plans/bfo-phase.md](../plans/bfo-phase.md). Keyboard and mouse in the console menus: XBM7, by translating mouse and
keys to pad events (0xF82020).

## Sources
- `<suite>/spec/engine/input.md` (INP-*, 13 rules), `<suite>/spec/engine/soldier.md` (SOLD-*: aim assistance).
- [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md) question 2.
- [CONTROLLER_PLAN.md](../plans/opfor/CONTROLLER_PLAN.md), [BFBC2_CONSOLE_RESEARCH.md](../research/opfor/BFBC2_CONSOLE_RESEARCH.md).
- [../CONTROLLER_AIM_ASSIST.md](../CONTROLLER_AIM_ASSIST.md).
