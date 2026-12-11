# Menus and APT

**Status:** **written**, **static only** except where noted; checked 2026-11-28 (KB1). The menu viewer and editor
(UI0 to UI3) and the host's registries (XBM2 = UI4) are **queued**.

## Current truth

### The format
- BFBC2's menus are EA APT movies, not Scaleform: BIGF archives holding `.apt`, `.const` and `.geo` members. DICE's
  files have 4-byte aligned members and a header equal to the index length (battlefield-opfor's writer was fixed to
  this layout in bfo-fix).
- `Apt Data:74` on PC and on both consoles' menus; only the byte order differs. BF1943's and BFBC1's Xbox menus use
  no opcode outside the PC's handler table and pass the suite's `aptcheck` with no findings.
- Every movie is 1280 x 720 and uses TextManagerComponent with localisation keys.

### The interpreter
- A 185-entry handler table with no bound check; 132 opcodes have handlers. Written code must use only those.
- Patching rules learned the hard way: each PushData list is referenced exactly once (the loader converts lists in
  place); patches contain no 00 bytes; function lengths are kept; no End opcode inside a function body; each body
  decodes to exactly its stated size; branch targets stay in their stream; constant indices stay in range; edits are
  append-only so `aptcheck verify` shows no decode shift. BFBC1's injected mouse code broke the End rule (APT-CODE-5)
  and was rebuilt in bfo-fix.
- Class registration is first-wins: the same class names (`dice.Dialog`, TextManager, UISound, Joystick, List,
  CrossHair, EventManager) hide different code in each game (PC's Dialog has 157 methods; BF1943's and BFBC1's
  differ in 81 and 68). Never load one era's movies beside another era's root.
- The PC framework is `se.river.rome.*` (an engine interface of 193 methods) with the Tweener library; the consoles
  use `dice.MenuCommon`, JoypadEvent, JoyMaster, GameArrayMaster and YMenu.
- The PC main menu is a page host (main_nav loads page movies); the consoles keep every screen as frame labels inside
  main_nav and common_screens.

### Engine to movie
- Commands (FSCommands) go through GetURL / GetURL2. The name-to-id table at 0x143C898 has 574 entries. Handlers: the
  main menu 0x77BC10, the HUD 0x7764F0, the shared 0x95E680, the loading screen 0x753540; the menu callback 0xFA4930
  sits behind a pointer at 0x1BEAAF8.
- Values (`extern.*`) come from getters: the main menu 0x76EC30, the HUD 0x777B30, the generic 0x95A1B0. Value
  constructors: int 0xF7C5D0, string 0xF7C5C0, float 0xF7C5E0; arrays through MakeArray 0xF7C610.
- Events to the movies go through 0x929A70 (simple) and 0x920360, 0x588910 / 0x588940, 0x9299B0 (with values),
  drained once a frame. The per-frame UI hook is 0x92A160.
- `extern.isLive` means "inside the engine"; it is never changed.

### The flow
All three games: boot, legal, `legalDone`, wait for the engine event `exitIntroState`, splash and attract, Start,
sign-in / profile, main menu, screens, level start, loading (`gameIsReady`, `enterInGame`), HUD, pause, end of round,
`doExitLevel`, front end.
- `exitIntroState` is sent by 0x760270 only after the screen's intro movie list has played to the end. BF1943's black
  screen was a stalled intro list; bfo-fix2 added a host watchdog.
- The consoles also wait on `userLogin` then `settingsLoaded`, for which the PC has senders (0x94F490, 0x94C1D0) with
  unproven timing; bfo-fix2 sends the first console handshake answers.
- The console list protocol is synchronous: setArray, setArrayCount(512), setArrayIndex(0), refreshArray, then the
  movie reads `extern[name]` at once and again on `activeArrayReady`. An undefined array value hangs a movie (the
  EventManager loop counts down an undefined length); always answer with an array. BFBC1's NaN hang came from this
  idiom; bfo-fix2 made those loops NaN-safe.
- The HUD's five movies are named by the game mode. The loading picture is
  `Awards/images/loadingScreens/<description Name minus _NAME>`.

### What the original Xbox menus need (MC0, XBM0)
The normalised command set, BFBC2 PC's names canonical: pass most commands; rename at conversion (`startCoralSea` to
`hostMultiplayer` with Coral Sea, `startMusic` to `startBackgroundMovie`, BF1943 `quit` to `quitgame`); remove Xbox
Live screens and buttons at conversion; make constant externs (`isTrial` 0, `hasCoralSea` 1,
`canChangeStorageDevice` 0, ...); answer the EA sign-in gate in the host (presence answered locally, no ownership
check touched); emulate the list commands, the award, dog-tag and server-filter commands and the Gunrack set in the
host. New host commands: `opforEnterMode`, `opforHub`.

What stays on the console menus (ruled 2026-11-27, the console-menu offline ruling): Xbox Live buttons are removed and
EA sign-in gates answered, never ownership checks; the native list screens are fed by the host; the achievements
blade (as trophies) and quick match are kept; leaderboards and dog tags are hidden until their list rounds (LS4,
LS7) feed them. The Gunrack and BFBC1's 3D minimap are implemented ([ui-3d-scenes.md](ui-3d-scenes.md)).

Note on addresses: DC0's function index has no function starting at the HUD handler 0x7764F0 (nor at the session
handler 0x56A890 in [network-offline.md](offline-network.md)); both are jump-table handlers the decompiler did not
split out. The spec's evidence lines (`spec/engine/menus.md`, `network.md`) cite them, and the patch-site table
records them.

### The console services and start routes (XBM34-0, XBM6-0; 2026-11-28, static only)
- **Census.** XBM34-0 traced 135 console service rows (BFBC1 40, BF1943 75, Onslaught 20): 41 the host must feed, 60
  removals, 17 level-start paths. The services are planned as XBM3 (per-era profile handshake, saves, per-era profile
  folder, progress values, trophies overlay, the platform string per pad family) and XBM4B (the list pages' start
  routes). Findings that change earlier text:
  - the PC never sends `userLogin` (sender 0x94F490, no caller); `settingsLoaded` has a PC sender (0x94C1D0) gated
    on a UI byte; the host must send both, once per era, after `readyToLogin` / `startPressed`;
  - BFBC1's `startPressed` waits on that handshake (a stall seen live in VR3; [../issues/README.md](../../../issues/README.md) B45);
  - the PC APT runtime lacks `addProperty` (script getters and setters never run), `getTextWidth`, `setNewTextFormat`,
    `XMLSocket` and `ASSetPropFlags`; an `.length` or `[0]` on an undefined extern is the menu-editor crash class
    (B51);
  - Onslaught's Xbox menu reads 169 externs answered / 14 not, 90 FSCommands / 14, 97 events / 22 never sent; real
    gaps are `startPeerHostedGame` / `startFindPeerHostedGame`, `mod` / `changeMod`, the Onslaught level list and the
    co-op best-time values;
  - the DBX census of console classes against the PC's: BFBC1 5 missing / 9 instanced as PC value types / 59 differing
    / 60 identical, BF1943 7 / 8 / 46 / 60, Onslaught 0 / 7 / 6 / 70; the console persistence and award partitions
    would fault at 0x49EA77 if loaded (only the PC startup copies are used today).
- **Onslaught front end (ruled 2026-11-28):** DICE's PC main menu plus a host-fed Onslaught page now; the Xbox DLC
  front end later (reasons in [../eras/onslaught.md](../eras/onslaught.md)).
- **BFBC1's campaign (XBM6-0):** the menu's start routes are traced; the blockers are listed in
  [../eras/bfbc1.md](../../../eras/bfbc1.md) and B52.
- **Decisions the trace left:** BF1943 ranks 26 to 50 (open since XBM1); keyboard and mouse in console-era menus show
  Xbox art until UI7 adds PC prompts.

### The console-call rewrite pass (XBM1)
Since round XBM1 (branch `xbm1`, 2026-11-28, **static only**), `opfor-cli console-menus --game bfbc1|bf1943 --in
<Xbox menu or HUD .fbrb> [--out] [--report] [--dump]` converts each movie to the PC byte order (xenolith's swap) and
applies the game's route table (`crates/opfor-cli/menus/console/<game>.routes`): every FSCommand the movies send is
`pass` (the PC has the case), `host <round>` (sent unchanged, the host serves it), `keep` (ruling: ownership checks,
achievements, Quick Match), `rename` (BF1943 `quit` -> `quitgame`, `startMusic` -> `startBackgroundMovie`) or `drop`
(Xbox Live, party, marketplace, storage, the tutorial: retargeted to `consoleTrace`, id 0x8C, no case).
- **How the movies send commands:** BFBC1 with literal `"FSCommand:<name>"` URLs; BF1943 mostly through main_root's
  `_root.fscommandProxy(name, args)` (and the Conquest HUD root's own), whose first argument is the name. The scan
  (`opfor_apt::console`) walks every top-level stream of the movie (`opfor_apt::movie`: frame, clip-event and init
  actions of the root and every sprite) with a small abstract stack, so a send is resolved exactly or reported as
  dynamic. Dynamic sends (each proxy's own `"FSCommand:" + name`, the debug menus, BFBC1's dialog dispatcher,
  BF1943's squad status hook and in-game squad menu) are accepted per movie by count and routed at run time by XBM2's
  registry with the same table.
- **Edits, append-only and offset-preserving:** a literal URL constant's value repointed to an appended string; an
  inline operand repointed; a `PushData` entry pointed at a new constant (the `.const` entry table copied to the end
  with one more entry); a pool-pushed name given its own new pool slot (the pool list copied to the end of `.apt`,
  the `ConstantPool` operand repointed, the push's index retargeted), so other uses of a shared constant are never
  changed. Where `EA_PushConstant`'s u8 index cannot reach a new slot (BF1943 main_root's pool is past 256), the send
  is `defer`red to the host registry by the route table.
- **The gate:** every movie passes the checker on every stream, has no unrouted command, no dropped or renamed-away
  send left (except `defer`), exactly the accepted dynamic sends, every original constant and every resolved value
  unchanged except the routed ones, and no `.apt` byte changed outside an editable operand; with `OPFOR_APTCHECK` the
  suite's `aptcheck check` runs too. On the pristine BFBC1 menu and HUD bundles and BF1943's menu and three HUD bundles
  the pass makes 120 edits and the gate is clean; the suite's `aptcheck verify` reports no decode shift.
- The structures the console menus need beyond commands (externs, events, data classes, list models, 3D scenes) and
  the round plan are in `_rounds/xbm1/track.json` (kept outside the repos), from the XBM-T0 trace.

### Console menu font rendering (verified live via RenderDoc, 2026-11-30)
Both BFBC1 and BF1943 now boot cleanly to their native Xbox main menus with crisp, unclipped typography (RenderDoc
verified, `battlefield-opfor` commits `cad81a8` and `b143807`):
1. **Per-era `Package/async/startup-00.fbrb` font maps (`opfor-vfs/src/router.rs`, `opfor-cli era-startup-fonts`):**
   Frostbite loads `Fonts/us_fonts.dbx` (`UIFontMapAsset`) from `async/startup-00.fbrb` before `menu/shared/fonts_us-00.fbrb`
   mounts. Routing `modules/<era>/async/startup-00.fbrb` registers console font families (`MorganSnLining`, `Impact`,
   `Eurostile LT Std Condensed`, `Artbrush`, `Century Schoolbook`, etc.) without affecting PC BFBC2 or Vietnam.
2. **`BorderSize = 3` on console `UIFontData` (`*_meta.dbx`) (`opfor-cli era-fix-font-borders`):** BFBC1 and BF1943 baked
   a 3-pixel glyph border into their font atlases without serializing `BorderSize`; BFBC2 PC's `UIFontData` constructor
   defaults `BorderSize` to `0`, clipping 3 px off the right and bottom of every glyph in `0x00F9A670`. Injecting
   `<field name="BorderSize">3</field>` fixes all glyph clipping on both eras.
3. **BF1943 `font:<name>` style-string resolution (`console_menu_hooks.rs` @ `0x00FA3410`):** BF1943's `TextManagerComponent`
   passes the real font family via `font:<name>;...` inside the `style` string while leaving `TextFormat.font` at
   `"MorganSnLining"`, which BFBC2 PC's style parser ignores. Detouring `AptTextRenderer::buildText` (`0x00FA3410`) for
   BF1943 extracts `font:<name>` and passes it to `FontBank::findFont` (`0x00F8D390`).
4. **Fresh-install wiring:** `bfbc1-ui-parity` / `bfbc1-mainmenu` (`bfbc1.rs`) and `port-bf1943` (`port.rs`) run
   `era-startup-fonts`, `era-fix-font-borders`, `XBM5`, `LOC1`, and `XBM9` automatically on a clean install.
5. **Known follow-ups observed live (`XBM-POLISH`):**
   - BFBC1 hits a caught main-loop `__except` fault at `0x0041B07D` (`target=0x1B010104`, 4-byte small-block pool) during
     `startBackgroundMovie` -> `0x00FA3410` style tokenization (exposed once BFBC1 fonts resolve; game keeps running).
   - Missing splash/menu localization keys (`SPLASH_PRESSTART` on both eras, `MENU_TITLE_ACHIEVE` / `MENU_TITLE_ARCADE` on
     BF1943) and BF1943's `TRIAL EXPIRED.` badge (`isTrial` / `isTrialExpired` extern wiring).

### Weapon names on screen
A weapon's name, description, abbreviation and kill message come from the startup bundle's `Menu/shared_config.dbx`,
keyed by the weapon's `Name`; a weapon with no entry has no text, and two weapons sharing a `Name` share the text, so a
ported weapon needs its own entry (MENU-WPN-1, **static only**; moved from the suite's menu tools README into the spec
in KB2, 2026-11-28).

### OPFOR's menu patches
project-opfor-bfbc2 patches main_nav, main_popups, main_root, server_browser and the Weapons & Gadgets / stats movies
(12 patch files) to remove online gates per call site and add Offline Matches, Ad-Hoc Matches, Player Profile and
Redeem Code. battlefield-opfor applies them since round SP-2 (branch `sp2`, 2026-11-28, **static only**):
- `opfor-cli bfbc2-menus [--era bfbc2|vietnam]` (run by `setup-bfbc2` after staging, for the BFBC2 era and, when its
  module is set up, the Vietnam era: Vietnam's menus are offline the same way) reads the stock
  `engine\Package\menu\main\mainmenu-00.fbrb` (never changed), applies the twelve files (kept unchanged in
  `crates/opfor-cli/menus/bfbc2/`, built into the tool) and then battlefield-opfor's own `mp_stats_dog_tags.patch` with
  `opfor_apt::patch` (the format of OPFOR's `build_menus.bat` and the suite's `bfbc2 aptpatch`, MENU-PATCH-1: every
  expected byte checked first, appended strings 4-byte aligned, all or nothing), gates each movie on `aptcheck` when
  `OPFOR_APTCHECK` is set, and writes `modules/<era>/menu/main/mainmenu-00.fbrb` (plus `modules/bfbc2/manifest.toml`
  when missing). The VFS serves that bundle for that era only; the path is a stock bundle source, so no `package.mft`
  entry.
- It also checks the campaign pages: DICE's main_nav router gates exactly the five multiplayer pages (`73 87 00 00
  03` at 0x1AB6C, 0x1AB80, 0x1AB94, 0x1ABB4, 0x1ABC8) and none is left after the patch; `sp_newgame` /
  `sp_my_campaign` were never gated.
- Against the console-menu ruling: the EA sign-in gates go, leaderboards leave the Multiplayer dropdown, no licence,
  ownership or promo logic is touched (Redeem Code only opens without the sign-in). **Dog tags** are hidden by
  `mp_stats_dog_tags.patch` (the user's ruling of 2026-11-27): My Stats' tab bar builds `tab_btnArray` = [your_stats,
  awards, vehicle_stats, dog_tags] (mp_stats.apt 0x218A8), which the pad and keyboard walk by its length; the patch
  drops dog_tags from the array, shifts `setupTabBtn`'s anchor (0x2133C) and `positionBtns`' right-alignment
  (0x2147C - 0x214DE) down one index, points `markLast` (0x217AB) at vehicle_stats, and moves the dog_tags button off
  screen (its PlaceObject's y at 0x2DB4). The Onslaught mode picture and the loading screen's Onslaught text (OPFOR's
  other two menu-build steps) are not ported.

## Sources
- Round results of 2026-11-28, by round name: XBM34-0, XBM6-0, VR3, CUI0.
- `<suite>/spec/engine/menus.md` (MENU-*, 42 rules: MENU-WPN-1, MENU-RT-2, MENU-RT-5, MENU-RT-7, MENU-EVT-1, MENU-EVT-2,
  MENU-DLG-1, MENU-ED-*), `<suite>/spec/formats/apt.md` (APT-*, including APT-CODE-5), `<suite>/spec/formats/bigf.md`,
  `<suite>/spec/engine/hud.md` (HUD-*), `<suite>/spec/engine/loading.md` (LOAD-*).
- [XBM0 report](../../../research/rounds/XBM0_REPORT_2026-11-27.md) question 1, [MC0 report](../../../research/rounds/MC0_REPORT_2026-11-27.md) (2026-11-27).
- `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 3 (APT, the menu build), [WW2_MENU.md](../../../research/opfor/WW2_MENU.md).
- battlefield-opfor commits 4e201a2, 22c2477, 2c46139, 5575f3a (2026-11-27).
