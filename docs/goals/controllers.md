# Goal: controllers and aim assist

**Status:** partly done. The pad read and console layout work in project-opfor-bfbc2; aim assist was never seen
working. battlefield-opfor has Sony pad support, prompts and an aimer swap, but not the pad read. The INP rounds are
**queued**.

## What
- XInput controllers with the console layout, and an optional aim assist, in the offline client.
- PlayStation controllers where possible (native Sony HID in battlefield-opfor, no DS4Windows needed).
- For the four-era client (ruled 2026-11-27): a standard scheme first (BFBC2's Xbox layout and aimer in every era),
  then each game's own scheme as the per-era default, with a `scheme = faithful | standard` switch. Each game's data
  comes from the user's own discs and is never shipped. Keyboard and mouse always use BFBC2 PC's aimer, with no
  assist.

## Why
The user plays with a controller. The console games were designed for one, and the PC build's pad support is thin:
one DirectInput pad, both triggers on one axis, and a look curve about 30 times faster than the console's on a full
stick.

## What exists
- project-opfor-bfbc2 (`input.cpp`, the MOD-IN-1 pad read): console on-foot layout, analog triggers, LT tap-or-hold
  aim, stick curve presets, a virtual mouse for menus, device-following prompts. Not done: aim assist seen working,
  rumble, presets, PlayStation pads.
- battlefield-opfor (`opfor-host`): Sony pads translated to an XInput state, three-way prompts, an aimer swap between
  console and PC values (one set for all eras). Missing: the MOD-IN-1 pad read, so the XInput hook does not reach
  gameplay, which reads the DirectInput pad.

Details: [../engine/input.md](../engine/input.md).

## Where it is tracked
INP0 to INP6 ([../plans/bfo-phase.md](../plans/bfo-phase.md)); MV0's move list rank 10.

## Sources
- The user's outline, 2026-10-12 (goal 2); the input ruling in `<suite>/ROADMAP.md` row INP0 - INP6 (2026-11-27).
- [CONTROLLER_PLAN.md](../plans/opfor/CONTROLLER_PLAN.md) (state 2026-10-26).
- [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md) question 2 (2026-11-27).
- [../CONTROLLER_AIM_ASSIST.md](../CONTROLLER_AIM_ASSIST.md).
- `<suite>/spec/engine/input.md` (INP-*), `<suite>/spec/engine/soldier.md` (SOLD-*).
