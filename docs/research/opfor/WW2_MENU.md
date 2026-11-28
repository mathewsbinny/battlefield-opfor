# WW2 main menu: a "PACIFIC WAR" mode beside Vietnam's

> Origin: project-opfor-bfbc2 `research/WW2_MENU.md`, last changed in commit 06b5331 2026-11-08, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. It describes project-opfor-bfbc2's PACIFIC WAR button on BFBC2's own main menu (2026-11-06 / 08), which is still how OPFOR shows the mode. Since:
> - OPFOR's menu tools run on the suite's Rust movie API (round OR14, 2026-11-27: `pacific_main_nav` / `pacific_main_root`);
> - the `.opfor-pacificmenu-orig` backup gave way to the install ledger (DF2, contradiction K21), with the mod manager's `pacific-menus` mod as the switch;
> - OPFOR's team texts read IMPERIAL JAPANESE NAVY (`names.py`), not the IMPERIAL NAVY proposed here;
> - battlefield-opfor routes BF1943's native Xbox menu instead (bfo-fix).
>
> Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md), section "Menus and HUD".

> **KB3 (2026-11-28):** battlefield-opfor's menus follow the console-menu ruling (2026-11-27: Xbox Live buttons
> removed at conversion, EA sign-in gates removed but never ownership checks, the native list screens fed) and the
> online-features ruling (2026-11-28). BF1943 loads its own HUD config and icons on bfo-fix4 (4f4a663, **pending**).
> Current truth: [menus and APT](../../engine/menus-apt.md), [the Pacific War era
> article](../../eras/bf1943-pacific-war.md).

Status (2026-11-06, evening): **installed and checked in game.** The PACIFIC WAR button shows under VIETNAM, switching
to it shows the landing-photo background and the selector's third frame (BAD COMPANY 2 / VIETNAM), and a match
started from it loads (the menu unload no longer crashes). The first `--apply` had crashed at 0x13046DA when the
menu unloaded: the suite's aptgraft attached an empty frames node to every sprite without frames whenever it looked
one up, written as a pointer to the next node instead of 0, and the engine's movie unload (0x1304690) reads a first
frame through any non-zero frames pointer - fixed in aptgraft (`Movie.frames(create=False)` attaches nothing).
In game on the WW2 maps the team names are Pacific War's (wake_ui.py: the WW2 common bundles' in-game movies). The
tools:
- `src\tools\ww2\menu_art.py` (`extract` / `button` / `background`): the art.
- `src\tools\ww2\menu_install.py` (`--plan` / `--apply` / `--revert` / `--step`): the install.
- `src\tools\ww2\menu_layers.py` and `menu_renders.py`: the layered alternatives.

Mockups go to `work\ww2\preview\menu`.

**The user's final choice (2026-11-06, the logo and label revised 2026-11-08):**
- **The label (2026-11-08, replaces the marker label):** "★ PACIFIC WAR ★" in white condensed capitals with a thin
  black edge like VIETNAM's (`menu_art.outlined_label`, 107 x 22). A version on a black streak
  (`streak_label`) was installed first and dropped: the user wanted no streak behind the button.
- **The top-left logo (2026-11-08, the user's design 2, after BATTLEFIELD 1943's logo):** DICE's "BATTLEFIELD /
  BAD COMPANY 2" with VIETNAM replaced by a second black marker streak - DICE's own BAD COMPANY 2 streak with its
  letters painted out - carrying "★ PACIFIC WAR ★" (`menu_art.logo`, 302 x 113). The lettering is Bahnschrift Bold
  Condensed (Windows' own font, rendered into the picture at build time; nothing of the font is shipped), the
  closest condensed face to 1943's. Design 1 (the streak in BAD COMPANY 2's place) was not chosen.
- **The earlier label (2026-11-06):** the plain marker PACIFIC WAR label (`menu_art.label`), no longer installed.
- **The background:** menu_art.py's single treated landing photo, `pacific_war_background_1282x722.png`, as of
  commit 4f35950.
- **The layered versions** (menu_layers.py / menu_renders.py, below) are kept as alternatives and are not used.
- **Determinism:** menu_art.py rebuilds the chosen pictures (background, label, logo) exactly. `menu_art.CHOSEN` holds their pixels'
  SHA-256, and `menu_art.chosen()` refuses to hand over a picture that differs. The landing photo is kept in
  `work\ww2\menu_sources\landing_lcvp_pd.png`; `PW_PHOTO` overrides that path.
- **The mode:** a real third mode in the `BFBC2143` slot. The DLL side is commit 71124e6 (`src\dll\gamemode.cpp`):
  - changeGameMod 3 maps to engine mode 1 plus OPFOR's Pacific flag;
  - the gameModChange label is `BFBC2143`;
  - `extern.opforPacific` / `extern.opforGameMod` are exposed;
  - `extern.gameMod` stays 1 in Pacific War.

## The install (menu_install.py)

`--plan` builds into `work\ww2\menu_install\plan` and changes nothing. `--apply` installs into
`game\Package\menu\main\mainmenu-00.fbrb`:
- It keeps a backup, `.opfor-pacificmenu-orig`, under the stage rules of `console_common`.
- It enables a guarded step in `build_menus.bat`, so a menu rebuild keeps the edits. The step runs only while
  `work\ww2\menu_install\enabled` exists.

`--revert` puts the backup back and disables the step.

What the plan of 2026-11-06 changes (main_nav, char ids as built on the installed bundle):

| element | change |
|---|---|
| new characters | image 513 + shape 514 (the background: a 1282 x 722 quad at Vietnam's base bounds (0, 72)); image 515 + shape 516 (the label: 107 x 22 at (15.5, 65), where Vietnam's sits); image 517 + shape 518 (the logo: 302 x 113 at Vietnam's logo's corner (42, 24), shape 476) |
| gameModBackground 438 | frame 2 `BFBC2143` places the background at depth 1, as frame `BFBC2` places its base. No parallax: `enableParallaxBackground()` then calls `enable` on an undefined clip, which AVM1 ignores |
| gameModSelector 443 | frame `BFBC2`: a second button `BFBC2143_button` with the PACIFIC WAR label, 30 px under Vietnam's (`ROW`: check in game). Frame `BFBC2Nam` keeps it (DICE reaches frame 1 through frame 0) and gets a buttonPressed that knows all three names. New frame 2 `BFBC2143`: a button to BFBC2 (with the BC2 logo) and one to Vietnam (with the VIETNAM label). buttonPressed sends changeGameMod 3 / 1 / 0 by the button's name |
| bgBar 466 | its empty `BFBC2143` frame shows Vietnam's frame's art (char 465): **fallback, no Pacific War art** |
| loggo_mc 477 | its empty `BFBC2143` frame places the Pacific War logo (shape 518) as frame `BFBC2Nam` places Vietnam's (char 476). Confirmed in game by the user 2026-11-08 |
| sprites 48 / 53 / 58 / 63, pageHeaders 444 | label `BFBC2143` on their `BFBC2Nam` frame: **Vietnam's content** |
| `MainMenu.gameModChanged`, the start page's continue-button listener | their test for the label `BFBC2Nam` also runs for `BFBC2143` (Vietnam's menu entries, the continue button hidden) |
| setGameMod | load-time pick: an empty label with `extern.opforGameMod == 3` gives `BFBC2143`, with the continue button hidden as for Vietnam. Every other load-time test (`extern.gameMod == 1`) gives Vietnam's content |
| map panel (sprite 73) | unchanged: `pm_image` shows Vietnam's `Awards/images/Levels/NAM_ANY` in Pacific War (**fallback**) |
| main_nav_textures_Win32 | atlas0 (4096 x 4096 DXT5) has room. The background goes at (424, 3368), the label at (1712, 4068), the logo at (1824, 3976), with atlas_meta entries. Read-back colour error: 2.5 / 255 for the background, 5.9 / 255 for the label, 1.5 / 255 for the logo |

main_root: `getGModStringExtensino` returns `"_PW"` when `extern.opforGameMod == 3`, giving the team names
`MP_LOADING_TEAM_PW_CQ_1` and `_2`.
- This edit is made only when those texts exist in the game's localization. They don't yet, so the plan leaves
  main_root alone, and Pacific War shows Vietnam's team names (US ARMY / NORTH VIETNAMESE ARMY).
- **To add:** `MP_LOADING_TEAM_PW_CQ_1 = "US MARINES"` and `MP_LOADING_TEAM_PW_CQ_2 = "IMPERIAL NAVY"`, BF1943's
  names, in every language. They belong in `names.py texts()`, the one writer of the language files.

Checks, run by the tool on every build:
- `aptcheck check` on main_nav: OK.
- `aptcheck verify`: only decode-shift. The keep layout moves the grown code nodes (the root frame action,
  `gameModChanged`, the listener) to the end and zeroes their old place. verify is made for in-place patches.
- A semantic dump diff with offsets left out: only the elements above differ.
- The movie reads back.

## Which menu

The Vietnam-capable main menu is the **Package** copy:
`work\aptgraft\bundles\Package\menu\main\mainmenu-00\Menu` (main_nav.res, main_root.res, main_popups.res,
main_nav_textures_Win32). The Dist copy is older than Vietnam and has no mode switch.

## How DICE's BFBC2 / Vietnam switch works

- **The state is `extern.gameMod`.** 0 = BFBC2, 1 = Vietnam. The engine sets it. The movies only read it.
- **The switch is an FSCommand.** The mode button calls `fscommand("changeGameMod", ...)`. main_root's
  `changeFromNamMod` sends it back to 0. The engine then swaps the mode and raises
  `_root.gameEvents` "gameModChange".
- **Every mode-aware sprite has two frame labels, `BFBC2` and `BFBC2Nam`.** The movie does
  `gotoAndStop(extern.gameMod == 1 ? "BFBC2Nam" : "BFBC2")`.
- **`setGameMod()` in main_nav** (dump offset 01AD24) does three things:
  - In Nam mode it hides the start page's BFBC2-only entries (`m_startPage` ... `continue_btn_wrapper`).
  - It moves the selector and the background to the right frames.
  - It calls `se.river.rome.MainMenu.gameModChanged`, which walks `menuItems` for "BFBC2Nam" variants.

### The selector: char 443 `gameModSelector`, placed at x 70, y 146

| frame | button (char 36) | label art |
|---|---|---|
| `BFBC2` | `BFBC2Nam_button`: `setValue(" ")`, `offsetText`, `alignText left`, `setColor 0xFFFFFF`, `iconState ">"`, `init` | char 440, a shape filled with atlas image **439**: the hand-lettered "VIETNAM" (77 x 22) |
| `BFBC2Nam` | `BFBC2_button`: `init(buttonToBFBC2Nam)` | char 442, a shape filled with image **441**: the "BAD COMPANY 2" logo (164 x 15) |

The button shows the *other* mode's name. The label is a bitmap, not text, so "PACIFIC WAR" needs a new
image. No font has to be installed.

### The background: char 438 `gameModBackground`

| frame | base | parallax sprite |
|---|---|---|
| `BFBC2` | char 391, image **390** (1282 x 722) | char 413: 6 layers, images 392 / 395 / 398 / 401 / 404 / 407 at scale 0.91 |
| `BFBC2Nam` | char 415, image **414** (1282 x 722) | char 437, 7 named layers: nam_heli1 (416, at 701,0), nam_heli2 (419, at 59,99), nam_heli3 (422, at 264.85,252.05), nam_airplane (425, at 784.85,285.05), nam_jeep (428, at 0,399), nam_soldier2 (431, at 679,399), nam_soldier1 (434, at 312,80). Driven by `enable()` / `parallaxEnabled` / `tweenTime` |
| **`BFBC2143`** (frame 2) | **empty** | none |

**DICE left a third frame labelled `BFBC2143` in the background sprite, and it is empty.** That looks like an
unused slot for a Battlefield 1943 mode. It is the natural place to put ours.

### The textures

- **The atlas.** All of the art above is in `main_nav_textures_Win32\atlas0.res`: 2048 x 4096, DXT5, one mip.
- **The UVs.** `atlas_meta.dbx` maps each TextureFile id to its MinU / MaxU / MinV / MaxV.
- **The format.** The Package menu atlas has a plain header. The async award / menu bundles carry a
  `RES\x02` wrapper.

## DICE planned more modes

main_nav already has slots for modes 2 and 3:

- **`bgBar` (sprite 466) and `loggo_mc` (sprite 477)** have four frames: `BFBC2`, `BFBC2Nam`, `BFBC2Beach`
  and `BFBC2143`.
  - `BFBC2Beach` re-uses BFBC2's bar art, or shows nothing.
  - `BFBC2143` is empty.
- **`gameModBackground` (438)** has a third frame, `BFBC2143`, which is empty.
- **The bgBar listener in sprite 471** already tests `extern.gameMod` for 1, 2 and 3. It places `home_btn` for
  each value.

So the movie expects mode 2 to be "Beach" and mode 3 to be "1943". **Ours should be mode 3, label
`BFBC2143`.** That way it uses the slots that are already there.

**The engine sends the frame label itself.** No ActionScript broadcasts "gameModChange". The listeners take the
event's argument as a frame label: `gotoAndStop(label)` and `setGameMod(label)`. Only when the label is empty
do they work it out from `extern.gameMod`. For mode 3, the engine side has to:
- send `"BFBC2143"` with the event, and
- set `extern.gameMod = 3`.

The engine-side research is separate.

## The menu side of a third mode

Every place in the menus that depends on the mode, and what each one needs for state 3:

| where | what it does now | what mode 3 needs |
|---|---|---|
| main_nav root `setGameMod` (01AD24) | an empty label becomes `BFBC2Nam` if gameMod is 1, otherwise `BFBC2`. Nam hides `continue_btn_wrapper` | add 3 -> `BFBC2143`. Hide continue the way Nam does (the decision depends on what the engine side finds) |
| gameModBackground 438 | frames `BFBC2` / `BFBC2Nam` (base + parallax) / `BFBC2143` (empty) | fill frame 2: base char + parallaxBackground sprite (below) |
| gameModSelector 443 | frame `BFBC2`: a button to Nam (`changeGameMod 1`) + the VIETNAM label. Frame `BFBC2Nam`: a button to BFBC2 (`changeGameMod 0`) + the BC2 logo | a third frame `BFBC2143`: the BC2 logo + a button to mode 0. Frames 0 and 1 also get a second button with the PACIFIC WAR label (`changeGameMod 3`). That needs a second button instance and its `init` code, because each frame has only one button now |
| sprites 48 / 53 / 58 / 63 (in 64) | gameModChange -> `gotoAndStop(label)`. At load, `gameMod == 1` -> `BFBC2Nam` | a `BFBC2143` frame in each, plus the load test for 3 |
| pageHeaders 444 | frames `BFBC2` / `BFBC2Nam` | a `BFBC2143` frame |
| bgBar 466, loggo_mc 477 | `BFBC2143` frames exist but are empty | our bar art and logo in them (a "Pacific War" logo: `menu_art.label` at logo size) |
| sprite 471 (`over_bigButton` listener) | handles gameMod 1, 2 and 3 already | nothing, unless 3 wants Nam's `home_btn` offset (+170) |
| sprites 69 / 73 / 75 / 118 / 480 / 481 | listeners: header, the map panel's `pm_image` (`Awards/images/Levels/NAM_ANY` when gameMod is 1), resize, the start page's continue button, `fixColors` | 73: a Pacific War "any map" picture. 118: the continue button test. The rest follow the label |
| `se.river.rome.MainMenu.gameModChanged` | walks `menuItems` for "BFBC2Nam" variants | treat `BFBC2143` the way it treats Nam, or as its own variants (the menu entries to show in our mode) |
| main_root `resetBGColor` (gameModChange) | the background colour for each mode | a colour for 3 |
| main_root `getGModStringExtensino` | returns `"_NAM"` if gameMod is 1, otherwise `""`. Used for the team names `MP_LOADING_TEAM<ext>_CQ_n` | return e.g. `"_PW"` for 3, and add the `MP_LOADING_TEAM_PW_CQ_1..3` strings (US Marines / Imperial Japanese Army) |
| main_root `changeFromNamMod` / the redeem dialog | `changeGameMod 0` | unchanged (they go back to BFBC2) |

## The layered Pacific War background

Vietnam's background is stored as follows (calibrated in `layers\vietnam_composite_end*.png`, which reproduces
the Vietnam menu):

- **The base:** shape 415 has bounds (0, 72) - (1282, 794) and shows image 414, 1282 x 722.
- **The parallax:** parallaxBackground 437 is placed at (-27, 80) inside gameModBackground. gameModBackground
  is at root (-0.85, -73.55). A layer at root (x, y) therefore sits at (x + 27.85, y - 6.45) in 437's space.
- **The layers:** seven named sprites in 437. Each one holds a shape whose origin is its image's top-left corner.
- **The motion:** at load, `startAnim` tweens each layer through its `<name>AnimArray`. That is two keyframes,
  each `[dx, dy, xscale %, yscale %, tweenTime = 40 s]`, with caurina Tweener easeInOutQuad, looping forever.
  The moves are relative and cancel out. Scaling is about the top-left corner.

The user's direction (2026-11-06, second pass):
- Drop the Japanese rifleman (and his photo) entirely.
- Push toward Vietnam's key art: a hero Marine from the game's own model, Corsairs and Zeros overhead, the
  game's own landing craft, fire glow, and a punchier grade.
- Keep the buttons' side clear.

Ours is a base plus 14 layers (`menu_layers.LAYOUT`, root coordinates):

| layer | made from | at (root) | keyframes (dx, dy, scale %) |
|---|---|---|---|
| pw_base 1282 x 722 | BFBC2's menu clouds (image 390, mirrored, read at build time) with the corners sunk and a bright core; the landing photo's sea and sand; a smoky shore band; an orange fire glow on the shore | (base) | none |
| pw_plume 300 x 470 | procedural black oil smoke, lit orange from below | 790, 110 | (12,-6,91) / (-12,6,94) |
| pw_lcvp_far / pw_lcvp_near | BFBC2's LCVP (`gen_landingcraft_mesh`) rendered, sat in the water with a white wash | 1010, 410 / 760, 418 | Vietnam's airplane-like drift |
| pw_smoke_far | procedural smoke | 300, 440 | (30,-5,91) / (-30,5,94) |
| pw_fire 720 x 150 | procedural fires along the shore | 590, 500 | (-6,0,91) / (6,0,93) |
| pw_marines | the landing photo's front runners (GrabCut) | 900, 460 | (25,-3,91) / (-25,3,92) |
| pw_zero_far | sp_01's flying Zero prop rendered | 1130, 250 | (-15,-3,91) / (15,3,92) |
| pw_corsair_far | sp_01's flying Corsair prop rendered, belly up | 600, 0 | (-20,35,91) / (20,-35,94) |
| pw_zero_hit 494 x 330 | the Zero diving, with a procedural smoke trail and fire | 700, 80 | (-20,35,91) / (20,-35,94) |
| pw_corsair_near 510 x 459 | the Corsair banking in pursuit (heli1's role) | 800, -15 | (20,25,91) / (-20,-25,96) |
| pw_marine_mid 190 x 301 | `us_rifelman` posed by the Garand's 3p `standdeploy` (end), with `m1garand_mesh3p` | 1060, 405 | (-5,-3,91) / (5,3,93) |
| pw_smoke_near / pw_smoke_front | procedural smoke | 180, 515 / 250, 590 | Vietnam-like |
| pw_hero 298 x 1007 | `us_infantry` posed the same way with the Garand, three-quarter front, an orange rim light from the fire | 430, 165 | (0,15,80) / (0,-15,86) (soldier1's) |

How the renders are made (`menu_renders.py`):

- **Skinning.** The Beach Marines are skinned with ske01 over their four blend weights. The pose is a 3p weapon
  animation sampled at its last frame; bones it leaves out keep their bind pose. The weapon's 3p mesh is skinned
  with the same skeleton, so it sits in the hands.
- **Two reader fixes over meshview** for these characters:
  - The character vertex layouts carry a 4-half colour before the UVs. meshview reads that as the UVs.
  - The texture picker took `DirtMap_01_C` as the colour map. Ours prefers `*_Color` / `*_diffuse`.
- **The Thompson can't be used.** It has only a 1p mesh, which floats off the 3p hands.
- **The aircraft** are sp_01's flying props: rigid, gear up.
- **The Sherman** (`us_shermanm4_tank_mesh`) didn't read cleanly (one part, a decal texture), so it isn't used.

**Honest state.**
- **What works:**
  - The composition and the motion now follow Vietnam's.
  - The Marines, Corsairs and Zeros are the game's own models, and they read well.
  - The colour has more punch than before: dark teal corners, a bright core, an orange glow.
- **What doesn't work yet:**
  - The hero's eyes render as dark sockets: the eye cards need their alpha, which this renderer ignores.
  - His pose (rifle at the ready, pointing down) is stiffer than Vietnam's walking soldier.
  - The procedural fires read as separate candle flames, not a burning beach.
  - The landing craft are small, empty grey hulls.
  - The B&W photo Marines sit uneasily next to the colour renders.
  - Vietnam's art is painted over: hand-made dirt, light bloom, a fire-lit hero. Ours is a technical composite
    and still looks it. Closing that gap needs a paint-over pass, or better rendering: alpha cards, shadows,
    real fire sprites.

Installing this background needs:
- the 15 images in the atlas (a second atlas page, about 2.3 Mpx in total), and
- a sprite tree copied from 437, with its shapes / sprites and `startAnim` / `tweenBg` / `tweenComplete`
  re-pointed at the `pw_*` names and arrays.

## Mockups

In `work\ww2\preview\menu`:
- **The logo and label (2026-11-08):** `pacific_war_logo.png` (installed), `pacific_war_label_plain_a.png`
  (installed label), `pacific_war_logo_mockup*.png` / `pacific_war_button_mockup*.png` (the sheets the user chose from).
- **The earlier label:**
  - `pacific_war_label.png`: the plain marker label, 120 x 22 (installed 2026-11-06 to 2026-11-08).
  - `pacific_war_label_with_dabs.png`: the variant with the dabs, not used.
  - `pacific_war_button.png`: a comparison sheet.
- **The renders:** `renders\*.png` (the hero, the mid Marine, two Corsairs, two Zeros, two LCVPs, RGBA).
  `renders\_renders_sheet.png` shows them together.
- **The layered background:**
  - `layers\pw_base_1282x722.png` and `layers\pw_*.png`: each layer alone.
  - `layers\pw_layers_alone.png`: every layer on a checkerboard.
  - `layers\pw_composite_end0.png` / `pw_composite_end1.png`: both ends of the 40 s motion.
  - `layers\pw_composite_menu_area.png`: the composite with the buttons' area marked.
  - `pacific_war_background_layered.png`: ours at both ends beside Vietnam's.
- **The earlier single-photo version:** `pacific_war_background*.png`, superseded.

## Sources and licences

- **The landing photo** (sea, sand, the photo Marines): a US government WWII photograph, public domain.
- **The Marines, Corsairs, Zeros and LCVPs:** BFBC2's own models and textures, rendered from the user's game at
  build time.
- **The clouds:** BFBC2's own menu clouds, also read from the user's game at build time.
- Nothing of EA's is committed.
- **The fonts:** Permanent Marker by Font Diner, Apache 2.0, for the earlier marker label; Bahnschrift (Windows'
  own font) for the logo and the current label, rendered into the pictures at build time from the user's Windows.
- **The logo's BATTLEFIELD / BAD COMPANY 2 and streak:** DICE's own logo art, read from the user's game at build time.
- The rifleman photo is no longer used.
