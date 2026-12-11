---
title: Menus and APT
type: explanation
audience: developer
status: current
owner: menus
last-reviewed: 2026-12-11
---
# Menus and APT

This page explains how BFBC2's menus work (EA APT movies driven by the engine), how bfo makes the stock BFBC2 menus
work offline and with a controller, and how it converts the Xbox 360 menus of BFBC1 and BF1943. Read it before you
write a menu patch, a route table or a host command handler.

## The problem
The stock menus gate most screens behind EA's online sign-in, and their pad navigation is switched off on PC. The
console games' menus were built for the Xbox 360: other byte order, other engine commands, and Xbox Live screens. The
APT interpreter has no bounds checks, so a patch that breaks one of its layout rules crashes or hangs the game.

## How it works

### The format
- BFBC2's menus are EA APT movies, not Scaleform: BIGF archives holding `.apt`, `.const` and `.geo` members
  (`<suite>/spec/formats/apt.md`, APT-*; `<suite>/spec/formats/bigf.md`). DICE's files have 4-byte aligned members and
  a header equal to the index length.
- `Apt Data:74` is the version on PC and on both consoles; only the byte order differs. BF1943's and BFBC1's Xbox
  menus use no opcode outside the PC's handler table.
- Every movie is 1280 x 720 and uses `TextManagerComponent` with localisation keys.

### The interpreter
- A 185-entry handler table with no bound check; 132 opcodes have handlers. Written code must use only those.
- **Patching rules.** Each `PushData` list is referenced exactly once (the loader converts lists in place); patches
  contain no 00 bytes; function lengths are kept; there is no End opcode inside a function body (APT-CODE-5); each
  body decodes to exactly its stated size; branch targets stay in their stream; constant indices stay in range; edits
  are append-only, so the suite's `aptcheck verify` shows no decode shift.
- **Class registration is first-wins.** The same class names (`dice.Dialog`, TextManager, UISound, Joystick, List,
  CrossHair, EventManager) hide different code in each game. Never load one game's movies beside another game's root.
- The PC framework is `se.river.rome.*` with the Tweener library. The consoles use `dice.MenuCommon`, JoypadEvent,
  JoyMaster, GameArrayMaster and YMenu.
- The PC main menu is a page host (main_nav loads page movies). The consoles keep every screen as frame labels inside
  main_nav and common_screens.

### Engine to movie
- **Commands** (FSCommands) go through GetURL / GetURL2. The name-to-id table at 0x143C898 has 574 entries.
  Handlers: the main menu 0x77BC10, the HUD 0x7764F0, the shared one 0x95E680, the loading screen 0x753540.
- **Values** (`extern.*`) come from getters: the main menu 0x76EC30, the HUD 0x777B30, the generic one 0x95A1B0.
- **Events** to the movies go through 0x929A70 (simple) and 0x920360, 0x588910 / 0x588940 and 0x9299B0 (with
  values), drained once a frame. The per-frame UI hook is 0x92A160.
- `extern.isLive` means "inside the engine". bfo never changes it.

### The flow
All three games run: boot, legal, `legalDone`, wait for the engine event `exitIntroState`, splash and attract,
Start, sign-in and profile, main menu, screens, level start, loading (`gameIsReady`, `enterInGame`), HUD, pause, end
of round, `doExitLevel`, front end.
- `exitIntroState` is sent by 0x760270 only after the screen's intro movie list has played to the end. The host's
  intro watchdog (`crates/opfor-host/src/intro_watchdog.rs`) ends a stalled list.
- The consoles also wait on `userLogin`, then `settingsLoaded`. The PC never sends `userLogin` (its sender 0x94F490
  has no caller), so the host sends both, once per era.
- **The console list protocol is synchronous:** setArray, setArrayCount, setArrayIndex(0), refreshArray; the movie
  then reads `extern[name]` at once and again on `activeArrayReady`. An undefined array value hangs a movie, so the
  host always answers with an array.
- The PC APT runtime lacks `addProperty`, `getTextWidth`, `setNewTextFormat`, `XMLSocket` and `ASSetPropFlags`. An
  `.length` or `[0]` on an undefined extern crashes a movie.
- The HUD's five movies are named by the game mode. The loading picture is
  `Awards/images/loadingScreens/<description Name minus _NAME>`.

### The stock BFBC2 menus offline
`opfor-cli bfbc2-menus [--era bfbc2|vietnam]` patches the stock main-menu bundle and writes the result to the era's
module (`crates/opfor-cli/src/games/bfbc2/bfbc2_menus.rs`):
1. It reads `engine\Package\menu\main\mainmenu-00.fbrb`, which it never changes.
2. It applies the twelve menu patch files in `crates/opfor-cli/menus/bfbc2/`, then bfo's own two
   (`mp_stats_dog_tags.patch`, `main_nav_offline_join.patch`), with `opfor_apt::patch` (every expected byte is checked
   first, appended strings are 4-byte aligned, all or nothing).
3. With `OPFOR_APTCHECK` set it gates each movie on the suite's `aptcheck`.
4. It writes `modules/<era>/menu/main/mainmenu-00.fbrb`. The VFS serves that bundle for that era only; the path is a
   stock bundle source, so it needs no `package.mft` entry.

Setup runs it for BFBC2 and, when its module is set up, for Vietnam. What the patches do:
- the EA sign-in gates (`mainRoot.goOnlineAnd`) are removed per call site: main_nav's page router and side tabs, the
  server browser, Redeem Code, and the Offline Matches panel's JOIN GAME;
- Play Now and Server Browser become OFFLINE MATCHES and AD-HOC MATCHES; Leaderboards leaves the Multiplayer
  dropdown; the Friends tab and box move off screen;
- the account dialog becomes PLAYER PROFILE (caption, labels, the clan tag in clear text, the online check boxes off
  screen);
- unknown game-mode keys are shown as written (ONSLAUGHT);
- the Weapons & Gadgets and stats movies take the engine's path instead of their mock data;
- My Stats' Dog Tags tab is hidden (`mp_stats_dog_tags.patch` drops it from the tab array and shifts the tab layout
  one index);
- the controller navigation map (below).

No licence, ownership or promotional-code logic is touched. The tool also checks that DICE's main_nav router gates
none of the five multiplayer pages after the patch (`73 87 00 00 03` at 0x1AB6C, 0x1AB80, 0x1AB94, 0x1ABB4,
0x1ABC8).

### The controller navigation map
Every stock movie that builds a `dice.Joystick` chooses its button map from `this.isLive`. On PC that is false, so
the map is the keyboard one and a pad cannot move through the menu. Each patch file's "Controller menus" line changes
one operand (`AF 07` to `AF 05`) so the map is chosen from `this.eventDispatcher`, which is always set. The movie then
uses `GAME_BUTTON_EVENTS`, the console pad codes the host's pad bridge sends. `extern.isLive` itself is untouched.

The same files empty the Player Profile dialog's `menuCheckboxes` list: its Remember me and Auto login boxes are off
screen, so pad navigation must skip them. The removed `PushData` lists stay unreferenced, and `checkboxValues` (sent
on submit) is unchanged. The device prompts and the pad bridge are in [input](../../../engine/input.md).

### The console menus (BFBC1, BF1943)
`opfor-cli console-menus --game bfbc1|bf1943 --in <Xbox menu or HUD .fbrb> [--out <file>] [--report <json>]`
converts each movie to the PC byte order and applies the game's route table
(`crates/opfor-cli/menus/console/<game>.routes`). Every FSCommand a movie sends is one of:

| Route | Meaning |
|---|---|
| `pass` | the PC engine has the command |
| `host` | sent unchanged; the host serves it |
| `keep` | kept by ruling (ownership checks, achievements, quick match) |
| `rename` | renamed to the PC's name (BF1943 `quit` to `quitgame`, `startMusic` to `startBackgroundMovie`) |
| `drop` | Xbox Live, party, marketplace, storage and the tutorial: retargeted to `consoleTrace` (id 0x8C, no case) |
| `defer` | routed by the host's registry at run time, where the movie's constant pool cannot take a new slot |

- BFBC1's movies send literal `"FSCommand:<name>"` URLs; BF1943's mostly go through main_root's
  `_root.fscommandProxy(name, args)`. The scan (`opfor_apt::console`, `opfor_apt::movie`) walks every action stream
  with a small abstract stack, so a send is resolved exactly or reported as dynamic.
- **Edits are append-only and keep every offset:** a constant repointed to an appended string, an inline operand
  repointed, a `PushData` entry pointed at a new constant, or a pool-pushed name given its own new pool slot, so other
  uses of a shared constant never change.
- **The gate:** every movie passes the checker on every stream, has no unrouted command, has no dropped or renamed
  send left (except `defer`), and keeps every byte outside the edited operands.

Fonts on the console menus need three more fixes, all run by Setup:
- `opfor-cli era-startup-fonts` routes a per-era `async/startup-00.fbrb`, so the console font families register
  before `menu/shared/fonts_us-00.fbrb` mounts.
- `opfor-cli era-fix-font-borders` writes `BorderSize = 3` into the console `UIFontData`: BFBC1 and BF1943 baked a
  3-pixel glyph border into their atlases, and the PC constructor defaults it to 0, which clipped every glyph.
- The host detours the text builder at 0x00FA3410 for BF1943, which names its real font as `font:<name>` inside the
  style string (`crates/opfor-host/src/console_menu_hooks.rs`). **Verified live.**

### What the console menus keep
By the console-menu ruling: Xbox Live buttons are removed and EA sign-in gates answered, never ownership checks; the
native list screens are fed by the host; the achievements blade (as trophies) and quick match are kept. The Gunrack
and BFBC1's 3D minimap are implemented ([UI 3D scenes](ui-3d-scenes.md)).

### Weapon names on screen
A weapon's name, description, abbreviation and kill message come from the startup bundle's
`Menu/shared_config.dbx`, keyed by the weapon's `Name`. A weapon with no entry has no text, and two weapons that
share a `Name` share the text, so a ported weapon needs its own entry (MENU-WPN-1, **static only**).

## Design choices
- **Patch bytes, never rebuild movies.** Every edit is checked against the expected bytes and keeps every offset, so
  the suite's checker can prove nothing else moved.
- **Answer gates in the host, not in the movie.** Sign-in and presence are answered locally; ownership and licence
  checks are never answered or bypassed.
- **One game's movies only.** First-wins class registration makes mixed menus unsafe, so every menu bundle is
  era-isolated by the router.

## Limits
- Each game's levels must be reachable from its own menus and server browser; that proof is tracked as `MENU-09`.
- Onslaught's Xbox front end is not ported; Onslaught runs from DICE's PC main menu with a host-fed page.

## See also
- Spec: `<suite>/spec/engine/menus.md` (MENU-*), `<suite>/spec/formats/apt.md`, `<suite>/spec/engine/hud.md`
  (HUD-*), `<suite>/spec/engine/loading.md` (LOAD-*).
- Code: `crates/opfor-apt/src/`, `crates/opfor-cli/menus/`, `crates/opfor-host/src/console_menu.rs`,
  `crates/opfor-host/src/console_menu_hooks.rs`.
- [Offline network](offline-network.md), [input](../../../engine/input.md),
  [level reachability](../../reference/level-reachability.md).
