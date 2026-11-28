# XBM0: Xbox menus, input and the in-engine hub (2026-11-27)

> Summary of [XBM0 report](XBM0_REPORT_2026-11-27.md) (static research; nothing launched). Its scratch dumps stay private.
>
> **KB1 (2026-11-28), later status of the known-state items:** K1 fixed (bfo-fix, 4e201a2: the mouse hit-test
> rebuilt). K2 / K2b: BF1943's own Xbox main menu is routed, switchable and de-duplicated (bfo-fix, ffb7490), with
> `pacific_menuConfig` in its bundle (bfo-fix2, 5293621). K3 still holds. K4: the parser detour still forces the
> active era on main; HK1 (**issued**, HK1a-3) makes it parse each level's own tag. K5 still open on main
> (`opfor-vfs` ModeId 2 / 3, the host's `menu_code()` 3 / 4). K6 still open (era_ui detours 0x753540). K7 fixed
> (bfo-fix, 22c2477). None of XBM1-XBM7, INP0-INP6 or HUB0-HUB5 has started.

## Known state, confirmed and extended
- **K1** BFBC1's ported main_root, main_nav and settings carried 6 errors, all End opcodes inside the injected mouse
  code (APT-CODE-5); every other movie and the pristine Xbox movies are clean. (Rebuilt in bfo-fix.)
- **K2** BF1943's "native" main menu bundle was BFBC2's movie set re-skinned; a hybrid bundle had BF1943's main_nav
  and others converted with two injected commands. **K2b** the router could not load the hybrid (a dead branch).
- **K3** the staged engine binary is stock, so every address applies.
- **K4** `hub_active` drives no hub; when false the parser detour forces the active era on every level (ERA-OPF-2);
  `opforEnterMode` has no handler.
- **K5** era numbers disagree: ModeId 2 / 3, `menu_code()` 3 / 4, hub layout "2" / "4".
- **K6** era_ui hooks the loading screen's handler (0x753540), not the HUD's (0x7764F0).
- **K7** the BIGF writer did not use DICE's layout (fixed in bfo-fix).

## Question 1: the original Xbox menus
Both games' menus fit the PC engine as they are (APT 74, no foreign opcode, aptcheck clean). BF1943: 10 movies, 56
externs read, 67 commands, 22 events. BFBC1: 7 movies, 78 externs, 69 commands, 26 events, plus the Gunrack scene.
Each gap was classed against the PC engine as E (the engine does it), E* (answers with BFBC2's data: override), R
(rename), H (host emulates), P (patch), D (drop). Design: one command registry at the menu callback, one value
registry over the three getters, one event-sender module, console services per era, each game's menu bundle under
its own name with name thunks at the two sites that write the bundle name, BF1943's font textures found and
converted, DICE's BIGF layout. Rounds XBM1-XBM7 ([../plans/bfo-phase.md](../../plans/bfo-phase.md)). Live runs L1-L6
needed.

## Question 2: input
The PC engine's one DirectInput pad, the dead XInput device, tuning as data; battlefield-opfor's Sony pad bridge,
prompts and aimer swap; the games' aimers decoded ([../engine/input.md](../../engine/input.md)). Recommendation: the
standard scheme (B) first, then each game's own (A) as the per-era default with a switch. Rounds IN0-IN6, renamed
INP0-INP6 because IN1 is the installer. Live runs L7-L10.

## Question 3: the hub
OPFOR.exe's `ui_hub()` style (four blades, accents, plates). The router is built once; era hooks are installed only for
the first era. What re-runs on an era change (the setter, HUD config and icons via the next level) and what does not
(the main-menu bundle, boot content such as fonts, the weapon maps, input). Design: a changeable router, era hooks
always installed and switched at run time, a bundle-name thunk, a front-end reload with no level (soft restart as the
fallback); hub v0 drawn by the host overlay, v1 an APT hub movie from OPFOR's own art; back to the hub by remapping
each game's own quit (BFBC1 by a chord). Rounds HUB0-HUB5. Live runs L11-L15.

## Overall order
XBM1, GM2, UI0 + HUB0 and IN0 first; then XBM2, IN1, IN2; then HUB1 + HUB3; then XBM3, XBM5, XBM7, XBM4, XBM6; then
HUB2, IN3-IN5; then HUB4, HUB5 after the suite's UI1-UI3.

## Note
Its "25 ranks" for BF1943 is wrong: 50 (PERS-WW2-2; MC0 finding 9; EP0).
