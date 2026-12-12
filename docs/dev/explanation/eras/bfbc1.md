---
title: BFBC1
type: explanation
audience: developer
status: current
owner: bfbc1
last-reviewed: 2026-12-12
---
# BFBC1

This page explains how bfo plays Battlefield: Bad Company (BFBC1, Xbox 360) on the BFBC2 PC engine: what is
converted, what the host patches for it, and where the open work is tracked. Read it before you change the BFBC1
port or a host hook that only fires in BFBC1.

## The problem
BFBC1 was never released on PC. Its levels, menus, shaders and sound are Xbox 360 formats, and the BFBC2 engine
crashes or stalls where BFBC1's data or menu flow differs from BFBC2's. bfo converts the player's own disc (Gold
Edition) through xenolith and the suite, and patches the engine where BFBC1 behaves differently. Each game matches
its original ([ADR 0004](../../../decisions/0004-each-game-matches-its-original.md)).

## How it works

### Era and mode
BFBC1 is era `bfbc1` on native engine mode 3 (`ModeId::Bfbc1`, matchmaking id `BC1`, label `BFBC2Beach`;
`crates/opfor-vfs/src/modes.rs`). The host's era table (`crates/opfor-host/src/era_table.rs`) supplies its labels and
resource names. BFBC1 has no `nam_*` or `bc1_*` HUD assets, so the mode table gives it BFBC2's stock `hudConfig`,
`icons0` / `icons_data` and `GameTips`. See [eras and game modes](../engine/eras-and-game-modes.md).

### Content
- 7 single-player missions (SP_01 to SP_08; there is no SP_04), 30 gold bars, 29 collectible weapons.
- 8 Gold Rush maps (`mp_beachhead_day1` to `mp_monastery_day2`).
- 5 kits (Assault, Demolition, Recon, Specialist, Support); BFBC2's `KitCategory` enum already holds all five in
  BFBC1's order.
- 25 named ranks plus unranked; no health regeneration (an auto-injector instead); a laser designator.
- Its menus: EA APT movies, Xbox textures and the Gunrack 3D scene.
- BFBC1's "Oasis" is `MP_Ignition_Day1` (its level description names `LOADING_MP_OASIS_NAME`). BFBC2's Oasis is a
  separate level, `BC1_Oasis`.

### Conversion
- FbRB bundles convert unchanged; every DBX partition parses, and 526 of 529 classes exist in `BFBC2Game.exe` (the
  missing three are `Audio.ValueRef`, `LevelReferencedAssetsData` and `RegroupOrderEntityData`, which the converter
  maps or drops). **static only**
- Havok 4.6.1 packfiles are upgraded to 5.5.0; textures, meshes and shader databases are converted by xenolith. Terrain
  sub-tiles and the height-field header expansion are in xenolith (`engines/frostbite/src/bfbc1/terrain.rs`).
- **References:** BFBC1's Xbox partitions write `ref` values in upper case; DICE's PC data writes them lower case
  (`REF-FORM-2`, `<suite>/spec/model/references.md`), and the PC loader resolves only the lower-case form. `port-bfbc1` lowers every
  reference; `opfor-cli console-refs-case [--check] [--era bfbc1]` repairs an installed module
  (`crates/opfor-cli/src/refs_case.rs`).
- **Path data:** the HPD v1 files are converted to v2 (`xenolith upgrade-hpd`).
- **Vertex layouts** follow DICE's form, so BFBC1 meshes and their shader databases must be re-ported together.
- 902 BFBC1 assets were dropped because DICE's PC game has a same-named copy, and the copies often differ. Whether to
  keep DICE's later versions or port BFBC1's own is the user's call (`BC1-DICE`).

### Menu flow
- BFBC1's main page waits for the events `userLogin`, then `settingsLoaded`, after `startPressed`. The PC executable
  never sends them, so the host does (`crates/opfor-host/src/console_menu.rs`, sent through the engine's event sender
  0x00929A70 in `console_menu_hooks.rs`).
- Multiplayer > Play Now sends `startQuickMatch` with a ranked flag and no map. The host hosts one of the era's Gold
  Rush maps from `maps.ini` locally, as in the other eras, and never matches a number as a map name
  (`crates/opfor-host/src/server_browser.rs`).

### Host fixes that only BFBC1 needs
- **Deploy crash:** BFBC1's kit screen sends `FSCommand:selectWeapon` with one part, while BFBC2's HUD case
  (0x776A2F) reads a second part unconditionally. `era_ui` (`crates/opfor-host/src/era_ui.rs`) acknowledges, without
  passing on, any of six two-part HUD commands (`zoomMinimap`, `addEvent`, `selectWeapon`, `selectGadget`,
  `setVignette`, `selectFlynnCrateWeapon`) sent with fewer than two parts in BFBC1 and BF1943.
- **Frame freeze:** a lock-order deadlock in DICE's own frame between `renderDispatch` (the display lock taken at
  0x5CA178) and `uiUpdate`'s HUD update (0x94F9CB). BFBC1 hits it often; stock BFBC2 has it too. `render_sync`
  (`crates/opfor-host/src/render_sync.rs`) runs the UI layer's wait before the lock, in every era (see the
  [decision 0017](../../../decisions/0017-render-sync-fix-in-every-era.md)).
- **Level-fix guards:** most of the host's level-fix guards install only when the host starts in BFBC1. Most trace to
  converted data, so each one is a converter fix to make, after which the guard is retired
  ([level-fix guards](../../reference/host-patches/levelfix.md),
  [guard retirement](../../reference/host-patches/guard-retirement.md),
  [retire a host guard](../../how-to/retire-a-host-guard.md)).

### Saves
BFBC1 has its own user-data folder, `<Documents>\Battlefield OPFOR\BFBC1\`, found through the game's real lookup
(`crates/opfor-host/src/userdata.rs`).

## Limits
Open work is tracked in the task registry ([tasks](../../../tasks/TASKS.md)):
- **Rendering:** water and terrain on every level and API, emitters, Dx9 terrain for Harbour, black meshes, layouts
  and BFBC1's own `WorldRenderSettings` (`RX-BC1-1` to `RX-BC1-9`).
- **Menus:** the console services (profile, lists, storage), the saved-games list, the Gunrack 3D scene and the 3D
  minimap.
- **Campaign:** the difficulty and save on `newSP` / `continueSP`, the mission-select rows, the cutscene bundles and
  BFBC1's per-mission movies. Single-player missions are outside the authoring scope; their guards are not.
- **Voice-over:** most of BFBC1's Waves arrive as 44-byte stubs. **static only**
- **Input:** BFBC1's own aimer and pad layouts are not used yet; BFBC2's are.
- **Bots:** no multiplayer bots yet; the converted path data is not proven to load live.

## See also
- [BFBC1 as shipped](../../reference/bfbc1-as-shipped.md): the Xbox 360 game this port follows.
- [Eras](README.md).
- `<xenolith>/engines/frostbite/src/bfbc1/` (the BFBC1 upgraders: `hpd.rs`, `terrain.rs`, `mod.rs`).
