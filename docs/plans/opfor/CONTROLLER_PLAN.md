# Controller support and aim assist (Goal 2)

> Origin: project-opfor-bfbc2 `CONTROLLER_PLAN.md`, last changed in commit be1b85f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. The state is project-opfor-bfbc2's of 2026-10-26 (only audit fixes since,
> 2026-11-09). The plan for battlefield-opfor replaced its next steps: the input ruling of 2026-11-27 (standard
> scheme first, then each game's own with a `scheme = faithful | standard` switch) and rounds INP0 - INP6
> (**queued**). battlefield-opfor already has PlayStation pads, which this plan left for later. Current truth:
> [input.md](../../engine/input.md), [controllers.md](../../goals/controllers.md).

Status 2026-10-26: **in progress.** On foot and in vehicles an Xbox-type (XInput) pad plays with the console layout;
the menus (a virtual mouse, also in game) and the look response are user-tested; button prompts are built (play test
pending); aim assist waits for the aimer instances in memory; presets, rumble and PlayStation pads come later.

The user's decisions:
- the console's own pad layouts and presets (all 16 per control type selectable later, with live switching);
- when a controller is in use: console aim assist, console stick response (curves, speeds, acceleration) and the
  console's soldier acceleration / deceleration; with mouse and keyboard the PC values stay; switching between the two
  at any time;
- menus usable with a pad, console style: a highlight moved with the D-pad / stick (changed by the user on
  2026-10-25: a virtual mouse instead, section 3 item 1);
- button prompts that follow the device in use (keyboard / mouse or controller art);
- rumble, as on console;
- PlayStation pads too - through XInput translation, or natively (DirectInput / HID, USB and Bluetooth). The user
  will supply PS3 console files for the PlayStation prompts and tuning.
- Personal layout choices (2026-10-23): RS click = crouch toggle (the game's `ToggleCrouch` option); LT = aim with
  tap-to-keep / hold; Y = primary / sidearm toggle; D-pad left / right = previous / next item, up / down = gadget
  slots 3 / 4. (BFBC2 has no prone stance.)

All console data comes from the user's own discs through an OPFOR import step, like the Onslaught data. None of it is
shipped with OPFOR.

## 1. State (2026-10-26)

| Area | State |
|---|---|
| Pad read (XInput) | **Works.** `src/dll/input.cpp` replaces the game's pad update (see 2.2): every button separate, analog triggers, radial dead zones |
| On-foot layout | **Works** (console default + the personal choices above); bindings from the import step (section 4) |
| Vehicles | Land vehicles and helicopters bound to the console defaults (Car / SimpleHeli layouts); seat switching on A added; play test pending |
| Look response | **Stick curve (built and user-tested 2026-10-25):** OPFOR inverts the game's PC aimer curve per axis so the turn rate follows a console-like preset at the console's speeds (`[pad_aim]`: console / dynamic / linear / expo, F7 cycles, F8 / F6 cycle the speed 0 - 100 % in 5 % steps; a HUD notice shows each switch); joystick sliders as the console's (1.5 s + 0.5, per-axis factors) |
| Console aim tuning | Built (`src/dll/padaimer.cpp`, import `game\opfor_console_aimer.ini`); **the aimer instances are not found in memory yet** - next probe in a match. Off while `[pad_aim] mode=curve` (the curve works on the PC aimer); still needed for aim assist (`Suck*`) |
| Device switching | Pad vs mouse / keyboard from low-level hooks (Windows counts pad input in `GetLastInputInfo`); appears to work (user, 2026-10-25; to be double-checked) |
| Menus | Dialogs navigate natively; the menus are told a controller is connected; every page: a virtual mouse - either stick moves the cursor, A clicks / drags, B = Esc then MAIN; D-pad and LB / RB off (user-tested 2026-10-25, main menu and in-game menus, section 3) |
| Rumble | Not yet: no PC code drives a pad's motors (section 2.4) |
| Button prompts | Built 2026-10-26, play test pending (`src/dll/prompts.cpp`, section 3 item 3): with the pad in use the HUD's key prompts (interaction, hints, vote hint, SP tooltips) name the pad's button and `extern.platform` answers "Xenon" (Xbox button art); keys again with mouse / keyboard. Not covered: the HUD's fixed PC texts (inventory slot numbers 1 - 5) |
| Presets (16 per control type) | Not yet (data imported; selection and live switching to build) |
| PlayStation pads | Not yet |

## 2. Findings

### 2.1 PC versus console data

- **XInput is imported** (`XINPUT1_3` `XInputGetState` / `SetState` / `GetCapabilities`); `GameSettings.ini [GstInput]`
  has `Vibration`, five control schemes (`Scheme0..4InputType`, `Sensitivity0..5`, `Scheme*FlipY`).
- **PC pad layouts are partial:** `Input/BFBC2*InputConcepts` set a pad binding for 14 of 43 on-foot concepts, 12 of 41
  land, 11 of 42 air. The per-user files (`Documents\Project OPFOR\BFBC2\input\{infantry,land,air,shared}.dbx`, plain
  XML, `EntryInputActionMapData`, `IampXenon`, version 11) hold one `InputActionsData` per concept with keyboard / mouse
  / pad entries; a concept may have several pad entries, a `NegateValue` one being an axis's minus half.
- **The PC controls mean PC things:** `SelectInventoryItem1..5` are the 1-5 slot keys, `CyclePrimaryInventory` is the
  mouse-wheel scroll (keys 0 / 9), `SelectInventoryItem6` the grenade (F), `ChangePose` crouch (Ctrl),
  `ChangeVehicle` enter / exit / interact (E). Matching PC concepts to console actions by name alone gave wrong
  inventory bindings; the generator overrides them (section 4).
- **Console layouts** (`work\xbox`): soldier `Objects/Soldiers/Common/DefaultSoldierInput`, vehicles
  `Objects/Vehicles/Common/Input/` Car, Land, Tank, Heli, SimpleHeli, Gunner, Drone (+ SpecialCAV). Each has a base map
  and 16 maps: the console options' 4 button presets x 4 stick presets (soldier: Default / Alternate / Lefty / Alternate
  Lefty x Default / Southpaw / Legacy / Legacy Southpaw; land: Normal / Left / Drive / Drive Lefty; air: Default /
  Lefty / Triggers / Left Triggers); map 0 is the default. Tanks, cars, quads and the tank gunner seats use Car (= Land);
  helicopters SimpleHeli. The console's `Int*` control names (`IntButtonDown` ...) are in the PC exe too.
- **Console sensitivity:** one slider per control type, applied as `slider x 1.5 + 0.5` (0.5x - 2x; the shared scheme
  code at `0x81AD2F`); console options also had invert look / flight, aim assist and vibration.
- **Aim tuning** (`Objects/Soldiers/Common/DefaultHaloAimer`, 7 instances, same guids on both platforms):
  PC `InputPolynomial` 0.3x + 0.4x^4 + 0.3x^8 at speed 50 / 105, no acceleration, aim assist (`Suck*`) zero; console
  0.1x + 0.4x^2 (on the squared stick) at 3.5 / 2.5, acceleration 1.5x beyond 90 % stick, aim assist on. A full stick on
  the PC tuning turns about 30x the console's - no stick scaling fixes that, hence the console tuning while a pad is in
  use. `HaloAimerData` layout from the type info (`0x01C21FD0`): see `padaimer.cpp`.
- **Soldier physics** (`DefaultSoldierPhysics`): Xbox AccelerationGain 0.1 / DecelerationGain 0.8, PC 0.2 / 0.4 (to
  apply with the pad, not done yet).

### 2.2 The PC pad path

- The game reads pads through one **"global pad"** (`0x0150A470`). Its init (`0x7E7D50`) takes the first DirectInput
  joystick and picks a button profile by USB id - Microsoft Xbox 360 (`045E:028E`), four Logitech pads, or a generic
  (Logitech Dual Action) layout. Through DirectInput an Xbox-type pad puts both triggers on one axis. The user's GameSir
  (`3537:100F`) got the generic profile: Start fired, Back aimed, the triggers turned, the D-pad was dead.
- Its update (`0x7CC4A0`) fills 18 button floats in `IDB_` order (`+0x00`; enum from `0x146C4BC`) and four stick axes
  (`+0x68`); the client input (`0x7D2480`, a player-input vtable method) merges them. The `IDB_` names, by the Logitech
  profile: D-pad `Lup` / `Ldown` / `Lleft` / `Lright`; `Rup` = Y, `Rdown` = A, `Rleft` = X, `Rright` = B;
  `Ltrigger` / `Rtrigger` = LT / RT, `Ltrigger2` / `Rtrigger2` = LB / RB; `alt` = Back, `start` = Start (the game opens
  its in-game menu on it); `Rtopleft` / `Rtopright` (the console's white / black) unused - OPFOR uses them for the LT
  tap / hold aim and Y's sidearm half.
- The PC exe also holds a complete XInput device (vtable `0x142F948`, constructor `0x7D6890` never called, controls
  `0x7C3870`, rumble `0x7BA120`) - the console path, not connected. `Client.UseGlobalGamePadInput` changes nothing
  useful.
- The joystick sliders (`joy_sensitive` / `joy_yaw_factor` / `joy_pitch_factor` = `Sensitivity3/4/5`) reach the player
  input as a yaw / pitch scale (setters `0x7CC820` / `0x7CC840`, fields `+0xB4` / `+0xB8`, 0.5 - 1.5) that the game
  applies to **both** sticks. With a pad OPFOR holds them at 1 and applies the console formula itself.

### 2.3 Menus

- The menus are EA APT movies. Twelve main-menu movies carry `dice.Joystick`, the console's pad dispatcher: it maps key
  codes to event names (`buttondown`, `dpadup`, `laleft` ...) and fires them to listeners. It picks
  `GAME_BUTTON_EVENTS` (the console pad codes: A/B/X/Y 302-305, D-pad 37-40, ...) when `this.isLive`
  (= `extern.isLive`) and `PC_BUTTON_EVENTS` (letter keys) otherwise - the same class on Xbox. OPFOR's menu patches make
  the test read `this.eventDispatcher` (always set) instead, so the console map is always used; **`extern.isLive` itself
  is untouched** (it stays off limits).
- The engine side: UI screens push pad events into Apt as key events `{code, 0 press / 1 release, device 2}` through
  `0xF82020` on the Apt manager `[0x019A4CA8]` (codes from `0x8FE2D0`: A `0x12E`, B `0x12F`, X `0x130`, Y `0x131`,
  Start `0x12D`, Back `0x12C`, LT / RT `0x132` / `0x133`, LB / RB `0x134` / `0x135`, RS `0x137`, D-pad `0x0E` / `0x0F` /
  `0x01` / `0x02`, analogs `0x1F5` / `0x1F6`). The UI manager's "pad present" flag `+0xC3F29` (never set on PC) makes
  the game tell the movies `controllerConnected` (`0x92A160`). OPFOR sets it and pushes the pad's events each UI frame.
- **The PC menus have little pad navigation left:** only the dialog class (`dice.Dialog`: up / down, A, B) and `start`
  handlers. The tab bar, the start page and most pages are PC mouse layouts built at run time; some pages (Options
  lists) have the PC `KeyboardManager` steering (up / down, Enter, Esc, Tab) once a list has focus. Hence the plan in
  section 3. OPFOR's own menu changes checked against pad navigation: the Leaderboards removal and the renames are
  safe; the Player Profile dialog's off-screen checkboxes are taken out of its pad list.
- The menu cursor position is `0xF82050` setMousePos (menu coordinates 1280 x 720) - setting it shows the hovered
  button's highlight (verified). Correction (2026-10-24): mouse buttons do go through `0xF82020`. The game's mouse
  handler (`0x9092A0`) converts the window position (`0x909060`), calls setMousePos, then sends an Apt event {code
  0 left / 2 right, state 0 press / 1 release, device 1}; the wheel goes the same way. (The earlier watch missed it.)

### 2.4 Rumble

- No PC code drives a pad's motors: the XInput device's motor setters (`0x7CC010` / `0x7CC050`), its output
  (`0x7BA120`) and the on / off switch (`0x7BA010`) have no callers.
- The data exists: `RumbleFiringData` (weapon `FiringFunctionData.Rumble` +0x2C: duration, high, low),
  `CharacterRumbleData` (`DefaultSoldierPhysics` Rumble: low 0.3, high 0.6, 0.2 s, impulse clamp 300 - same on PC),
  `VehicleRumbleData` (e.g. AH60: speed threshold, radius 30, low 0.2, high 0.7, impulse modifiers). A memory watch on
  the soldier block saw no reads; rumble will be driven by OPFOR from game events with these values.

## 3. Next steps

1. **Menus: a virtual mouse - built and user-tested 2026-10-25 ("works fine")** (`input.cpp`, "Menu cursor on the pad").
   **Decision (user, 2026-10-25):** the focus ring is dropped for a virtual mouse. The main menu and its Vietnam twin
   differ, the Options pages mix sliders, checkboxes and dropdowns, and the in-game menus are other movies again. A
   ring over the live items (2026-10-24 / 25) aimed wrong on some buttons, ran through several Options items per
   press, and did not handle the dropdowns. The mouse is what every PC page understands. Now:
   - either stick moves the cursor (the stronger one; 150 - 1200 menu px/s by deflection); the real mouse takes over
     when it moves; the Windows cursor follows (the menu stretched over the client area);
   - A = the left mouse button (Apt event, device 1). Holding it drags sliders and scroll bars. With a dialog open
     (main_popups' `numDialogs`) A and B are the pad's own, for dice.Dialog;
   - B = the menus' Esc (Apt key 0x13: closes a list or popup). Then, off the start page, MAIN (home_btn,
     mainRoot.goHome: the PC menus' back);
   - X, Y, Start, Back, LT / RT = the console pad's keys. The D-pad and LB / RB do nothing in the menus (user,
     2026-10-25: the cursor does it all; the D-pad's arrow keys moved the Options pages' keyboard focus).
   B's MAIN is found live (`menutree.cpp`, the tab's face: hitArea, else textureClip / white_field), so the Vietnam
   layout's MAIN is clicked where it is.
   Kept from the ring work: the live menu tree reader (`menutree.cpp`). The F11 menu snapshot and the toolkit's
   offline menu viewer that found the facts below were removed once the virtual mouse worked (user, 2026-10-25).
   Facts found on the way: sharedGraphics' big_buttonV2 has an unscaled 100 x 100 square as its first shape (the face
   is textureClip, quit_btn's white_field); the start page buttons sit at (1022, 146 / 177 / 208), 222 x 26; the
   Vietnam switch's button at gameModSelector + (-28, 64), 260 x 22 (live origin 70, 146); Vietnam moves MAIN to
   x 494 and hides item_0. Still open: the in-game menus' dialog count (their own bundles).
2. **Look response (user, 2026-10-25: "gentle like console", and try dynamic curves) - built, user-tested ("works
   perfectly"; the first play test ended on linear at 30 %; the default stays console at 100 % until the user picks
   one). The HUD notice uses the game's server-message row (DEVELOPMENT_NOTES "HUD events"). Details:** in a match, F7
   cycles the `[pad_aim]` presets (console: 0.1s^2 + 0.4s^4, zoomed 0.1s^2 + 1.2s^4, the console's x1.5 acceleration
   beyond 90 %; dynamic: a smoothstep S-curve; linear; expo: s^3 - all with the console's top speed), F8 / F6 cycle the
   speed (0 - 100 % in 5 % steps, wrapping; each switch shown on the HUD as a server message, multiplayer only); the log keeps each switch. Open questions it answers: whether the PC aimer also applies its curve when
   zoomed (the zoomed presets assume so), and whether the game adds a dead zone of its own (a full stick is only
   u ~ 0.07 after the inversion; `game_deadzone` compensates). Then the console aim tuning for aim assist: find the
   7 `HaloAimerData` instances in memory (probe from their curve values in a match). The last used curve and speed
   are saved to `[pad_aim]` curve / speed in opfor.ini on each switch and loaded at start (user, 2026-10-25).
3. In-game menus (spawn screen, Esc menu, scoreboard - other bundles): the virtual mouse works there too (user-tested
   2026-10-25). Vehicle play test, soldier physics with the pad.
   **Button prompts follow the device (user, 2026-10-25):** prompts switch between keyboard and pad when the device
   in use changes. **Built 2026-10-26 (offline research and compile check; play test pending)** - `prompts.cpp`,
   `[input] prompts=auto|pc|pad` (default auto), `pad_prompt_names=xbox|engine`. Findings (details in
   DEVELOPMENT_NOTES "Button prompts"):
   - `extern.platform` is "Win32" on PC: every screen's extern getter (main menu `0x76EC30`, HUD `0x777B30`,
     `0x76E780`) falls through to the UI manager's `0x95A1B0`, case `push "Win32"` at `0x95B7D3`. The movies read it
     only where console button art is placed (`ControllerButton` `GotoFrame2(extern.platform)`: "Win32" has no label,
     so the PC shows the Ps3 art) - the in-game menu frame's button bar (menu_common: SP collectibles menu) and
     main_popups' dialog icons (one rank dialog). hud_root's cutscene plate has no button art on PC; its
     controllerDisconnected dialog is for "Ps3" / undefined only; collectibles test "Ps3" only. So "Xenon" is safe.
   - The PC's key prompts are engine strings: the interaction prompt (`extern.curIntActionParam`, "ENTER" + key) from
     `0x59F6C0` (first binding on mouse, then keyboard, then pad), hints / vote hint / SP tooltips from `0x758800`
     (keyboard, else mouse, else pad). They are enum names ("IDK_E", "IDB_Rdown") that the text field localizes
     (the localization has them: "E", "RDOWN"). The movie hides its `ControllerButton` in the interaction prompt.
   - Built: `extern.platform` answers "Xenon" while the pad is in use (the push's immediate switched each UI frame);
     `0x59F6C0` / `0x758800` hooked to name the pad's binding then (A / B / X / Y and the D-pad through names the PC
     localization has, `IDK_A` -> "A", `IDK_ArrowUp` -> "UP", `IDB_start` -> "START"; LB / RB / LT / RT / LS / RS /
     BACK as plain text). The device in use is now tracked in the menus too (`input.cpp`, UI frame).
   - Refresh: button art picks its frame when placed (a page opened again shows the new art); the key texts are asked
     for when a prompt appears (the next prompt shows the new device). A forced refresh of a prompt on screen
     (`uInt` 1 needs to know an interaction is shown) is not done.
   - Not covered (movie-side PC texts, would need a level-bundle patch path): the inventory panel's slot numbers
     (`invPC` keyName 1 - 5), the PC-only text hints ("Socialize button (default Q)" variants come from the
     localization by platform key).
   ON HOLD - needs playtest (steps in DEVELOPMENT_NOTES "Button prompts").
4. Presets with live switching; rumble from game events; the button prompts' play test (item 3); PlayStation pads.

## 4. Files

- `src/dll/input.cpp` - the pad read, the joystick sliders, Y toggle, LT tap / hold, device in use, menus with the pad
  (`[input]` in `opfor.ini`: `xinput_pad`, `menu_pad`, `log_pad`); `PadInUse()` for the prompts. Also the virtual
  pad for unattended tests (`[dev] virtual_pad`: slot 0 read from a file; menus only - DEVELOPMENT_NOTES "Unattended
  play tests").
- `src/dll/prompts.cpp` - button prompts follow the device in use (`[input] prompts`, `pad_prompt_names`):
  `extern.platform` "Xenon" / "Win32", the HUD's key names from the pad's bindings.
- `src/dll/menutree.cpp` - the live menu tree (positions, visibility).
- `src/dll/ui_frame.cpp` - the per-frame UI hook (shared by input.cpp, prompts.cpp, server_browser.cpp and
  stats_screens.cpp).
- `src/dll/padaimer.cpp` - console aim tuning while the pad is in use.
- `src/tools/controller/` - the import step: `console_layouts.py` (the console layouts from `work\xbox`),
  `make_pad_bindings.py` (writes the console layouts into the per-user binding files; overrides for the PC inventory
  controls and the DLL's extra buttons; adds missing pad entries and concepts), `make_console_aimer.py` (writes
  `game\opfor_console_aimer.ini` from the PC and Xbox `DefaultHaloAimer`).
- `src/menus/*.patch` - the `dice.Joystick` map choice in 12 movies, the Player Profile dialog's pad list (built by
  `build_menus.bat`).
