# BFBC2 Vietnam (era 1)

**Status:** written; checked 2026-11-28 (KB1). Owned DLC content in the user's PC install; offline in project-opfor-bfbc2 behind `[patches] vietnam`,
on by default since 2026-11-22. In battlefield-opfor the Vietnam data is a module (`modules/vietnam/`, 31 stock DLC
files copied; acceptable only if Setup re-stages them from the user's install).

## Content
5 multiplayer maps (`levels/nam_*`), the `nam` licence weapons, Vietnam's own HUD config, icons, tips and menu config
(`nam_*` assets), its announcer voice-over.

## Rulings
- 2026-10-24: making the Vietnam menu and mode reachable offline is fine; the user owns it; it is not the same as
  unlocking SPECACT kits. Same day: the `nam` weapons are unlocked too.
- 2026-11-22: on by default; `vietnam=0` turns it off; the mod manager has a switch.
- 2026-11-27: Vietnam's licence checks stay byte for byte (ERA-LIC-2); the era setter's sign-in gate and the redeem
  popup are ownership flows behind the opt-in.
- 2026-11-27: licensing is deferred to the end, so the gaps below stay for now.

## Live (round VR3, 2026-11-28)
Vantage Point (`NAM_MP_002CQ`) through the dev trigger: deploy screen (M60, M1911, syringe), spawn and walk, the game
menu with Vietnam branding, back to the Vietnam main menu, exit 0 ("level tag VIETNAM in a Vietnam session -> engine
mod 1"). With `mode=vietnam` the first menu at boot is still the BFBC2 menu with a VIETNAM button; the Vietnam menu
appears only after a round.

## Gaps
- battlefield-opfor patches the era setter's sign-in gate (0x75FCC9) and the redeem popup (0x75FE35) unconditionally
  (`crates/opfor-host/src/hooks.rs`, checked 2026-11-28), and grants Vietnam in every era: both break the opt-in
  ruling (MV0 rank 2, XB3D0 D). The fix waits for the end (licensing deferred). GM2's cave for eras 2 / 3 removes the
  need for the unconditional gate patch; HK1's branch already makes the setter check its caller (HK1a-2).
- Vietnam's maps get bots and restoration to playability (the user, 2026-11-28; contradiction K15 in
  [../issues/contradictions.md](../../../issues/contradictions.md), settled): NavKit builds and the stock-MP AI layers for
  every Vietnam map. The stock-MP AI plan's "Vietnam out of scope" line (2026-10-21) is overtaken.

## Sources
- The rulings in [../decisions/README.md](../../../decisions/README.md).
- [../research/opfor/WW2_THIRD_MODE.md](../../../research/opfor/WW2_THIRD_MODE.md) (how the Vietnam switch works).
- `<suite>/spec/engine/eras.md` (ERA-LIC-2), [MV0 report](../../../research/rounds/MV0_REPORT_2026-11-27.md), [XB3D0 report](../../../research/rounds/XB3D0_REPORT_2026-11-27.md) section D.
