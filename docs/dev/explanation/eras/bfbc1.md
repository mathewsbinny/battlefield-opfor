# Battlefield: Bad Company (era 3 planned)

**Status:** all 8 Gold Rush multiplayer maps and all 7 single-player missions boot into gameplay in battlefield-opfor
(2026-11-26), converted from the user's Xbox 360 disc (Gold Edition) through xenolith and the suite. Not playtested end
to end. Open: the menus' console services, the Gunrack and 3D minimap, shaders on one map, VO, SP path data wiring, MP
bots. Checked 2026-11-28 (KB1).

BFBC1 runs today under the engine's era value 1 (Vietnam's), with the host redirecting the names it needs; its own
era value 3 (`BC1`, label `BFBC2Beach`) comes with GM2 ([../engine/eras-and-game-modes.md](../engine/eras-and-game-modes.md)).

## Rendering (render audit, 2026-12-04)
[render-audit-2026-12-04.md](render-audit-2026-12-04.md) (round AUD-BC1): of 5,765 unique shader entries per API,
38.2% (Dx9) and 44.8% (Dx10 / 11) are translated and verified offline. Two play blockers: no water on any level or
API (RX-BC1-2) and terrain holes on 9 levels from a translated patch input layout D3D11 refuses (RX-BC1-1); then the
emitters' faithful default (RX-BC1-3), Dx9 terrain with a two-pass detour for Harbour (RX-BC1-4), 23 black meshes
(RX-BC1-5), Dx9 meshes and donors (RX-BC1-6, RX-BC1-7), layouts (RX-BC1-8) and BFBC1's own WorldRenderSettings
(RX-BC1-9). The in-game "no terrain / black meshes" of VR4-BC1-3 is mostly runtime: offline renders of the same
bundles draw terrain and lit objects.

## BC1FIX1 (2026-12-03): the frame freeze and the deploy crash
- **Freeze (VR4-BC1-2):** all nine VR4 freezes (SP_06 - SP_08, Harbour, Ignition, Monastery, the menu's quick match)
  are one lock-order deadlock in DICE's own frame, not the terrain / ShaderStateCache guards: the `renderDispatch` job
  takes the display object's lock (0x1572A60, vtable +0x18) at 0x5CA178 and, inside it, the UI layer's draw 0x8FEB30
  spins until the `uiUpdate` job is done; `uiUpdate`'s HUD update (0x785140 -> 0x94F4E0) takes the same lock at
  0x94F9CB every frame. In all three dumps the lock's owner is the dispatch's worker and the `uiUpdate` worker waits on
  it; the main thread waits for the dispatch. Fix: `opfor-host` `render_sync.rs` runs 0x8FEB30's wait before the lock
  (detour at 0x5CA178, every era; `render_sync: ...` counts the frames that needed it). The 0xB85900 / 0xB85920 guards
  were balanced (663 / 663 hits) and are not involved.
- **Deploy crash (VR4-BC1-1):** BFBC1's kit screen sends `FSCommand:selectWeapon` with one part (its kit's weapon
  choice); BFBC2's HUD case 0x776A2F splits at commas and `atoi`s the second part unconditionally (0x776A8A), reading
  past the one part (VR4's targets 0x14, 0x2, `sp_s`, `MG3_`). `era_ui.rs` now acknowledges, without passing on, any of
  the six two-part HUD commands (`zoomMinimap`, `addEvent`, `selectWeapon`, `selectGadget`, `setVignette`,
  `selectFlynnCrateWeapon`) sent with fewer than two parts in BFBC1 / BF1943, and keeps BFBC1's weapon choice for when
  BFBC1's own kits land (VR4 blocker 6).
- **Quick match (BC1-MENU-01, round LIVE-CRASH1):** Multiplayer > Play Now sends `startQuickMatch "0"` (unranked) or
  `"1"` (ranked). The host matched that flag as a level name, and "0" is in `Levels/SP_01_GreenAcres`, so the campaign
  started. `server_browser.rs` now sends BFBC1's quick match the same way as the other eras': one of the era's Gold
  Rush maps from `maps.ini`, hosted locally. A number is never matched as a map name, and the host / join commands keep
  to multiplayer levels.

## Status 2026-12-03 (audit; supersedes the "not yet proven live" notes below)
- **FIX7b's live runs (2026-11-28 night):** the menu handshake works: after `startPressed` the host sends `userLogin`
  then `settingsLoaded`, and BFBC1 shows the auto-save notice, the intro credits and runs `querySavedGames` (input not
  yet proven: the `newSP 0` that followed came without a deliberate press). A second `startPressed` gets no handshake
  (sent once per era) and one run hung in host code after `startPressed` (dump kept). The level crash at 0x547FFB was
  **not** fixed by lower-casing the references (B2): every `LevelData.Objects` entry still read null on Harbour Day 1
  and SP_01. The lowered bundles were kept (DICE's form).
- **2026-12-01 / 02 (converter and host work):** xenolith's BFBC1 port gained reference and class fixes
  (InputMapping references injected, `CameraEntityData` dropped, the HPD C-portal null fixed, the Xbox
  `WorldRenderSettings` dropped, `ResultAnimTreeData` / `SoldierAnimTree3P` upgraded, `RegroupOrderEntityData` mapped to
  `AreaOrderEntityData`, `GoldNuggets` to `Consumables`), and 251 obsolete level guards were retired. The
  [guard-retirement manifest](../engine/host-patching/guard-retirement-manifest.md) records **15/15 BFBC1 and 4/4 BF1943
  levels verified** live under its zero-hit protocol, with 25 BFBC1-only guards still firing (two converter gaps).
- **Not re-verified by the audit:** no live run was made on 2026-12-03. The next live block should confirm the 15
  BFBC1 levels load into gameplay, menu input, and the hang after `startPressed`.

## Live run and the fixes that followed (rounds VR3, FIX7b, XBM6-0, AUD-CV1; 2026-11-28)
- **VR3 (live):** the title screen draws (no black screen) and answers `readyToLogin`, but after `startPressed` no menu
  page appears (2 of 2, input has no effect); Harbour Day 1 and SP_01 crash in the level load at 0x547FFB (the earlier
  APT faults at 0x130CE33 / 0x131AECE are gone after the DefineFunction2 fix: 144 bundles checked, 41 rewritten).
- **Cause of the menu stall (FIX7b B1, fixed in code, not yet proven live):** BFBC1's main page waits for the event
  `userLogin` (then `settingsLoaded`) after `startPressed`, and the PC executable never sends it (its sender, 0x94F490,
  has no caller). The host's handshake was BF1943-only; `profile.rs` now sends both for BFBC1, once per era.
- **Cause of the level crash (FIX7b B2, fixed in code, not yet proven live):** 0x547FD0, called from the AI server
  level load 0x574FB0, scans the level's object list for the terrain entity and finds every entry null. The Xbox
  partitions write reference values in upper case; DICE's PC data is all lower case and the PC loader resolves none of
  the upper-case ones. New `opfor-cli console-refs-case` lowers every reference (instance GUIDs and texts kept);
  `port-bfbc1` runs it after the function-header fix; applied to the install's 80 bundles (28,219 partitions,
  1,474,960 references, re-check 0). New faults may appear once objects resolve: the 239 BFBC1-only level guards were
  added while every object was null.
- **The campaign flow (XBM6-0, static):** level order, next-level change, checkpoints, fail / restart / continue and
  gold pickups are native PC and the data converted intact (`NextLevelToRun` chain SP_01, 02, 03, 05, 06, 07, 08; no
  SP_04). What blocks a playable campaign: the host intercepts `newSP` and `continueSP` (the difficulty is lost, the
  save ignored) and answers `querySavedGames` itself (the list stays empty); a failed continue never answers the
  menu; the mission-select rows (`mapCompletionName`, BFBC1's own `mapCompletion` layout) are not served; the 85
  cutscene bundles are not ported; BFBC1's per-mission movies and persistence template are not staged. Plan: XBM6
  (core), LS3, XBM6-CUT, XBM6-PERS, then a user-approved live run.
- **Conversion audit (AUD-CV1, AUD-FIX1):** of BFBC1's items, 414 are defect-found, 129 unchecked, 20 not applicable,
  2 proven correct. Textures: 1,618 installed, 0 header problems, 120 of 120 sampled byte-identical to the converter's
  output of their Xbox source; meshes 1,545 of 1,596 identical part tables and index buffers (51 strips equal by
  triangle set). **The BC1-DICE finding:** 902 BFBC1 assets (266 textures, 636 meshes) were dropped because DICE's PC
  game has a same-named copy, and the copies often differ: of 200 sampled meshes 182 have different geometry, of 150
  sampled textures 68 show a different picture (the PC copies are often twice the size). Whether to keep DICE's later
  versions or port BFBC1's own under an era path is the user's call (AUD-D1; round BC1-DICE). UG-LAYOUT (xenolith
  e8abaca) puts BFBC1 vertex layouts in DICE's form (stride rule, instanced undergrowth), so BFBC1 meshes and their
  shader databases must be re-ported together.

## Content
- 7 SP missions (SP_01 to SP_08, no SP_04), 30 gold bars, 29 collectible weapons.
- 8 Gold Rush maps (`mp_beachhead_day1` to `mp_monastery_day2`); Conquest was post-launch.
- 5 kits (Assault, Demolition, Recon, Specialist, Support) against BFBC2's 4; BFBC2's `KitCategory` enum already holds
  all five in BFBC1's order (EP0). 25 named ranks plus unranked; no health regeneration (an auto-injector instead); a
  laser designator; about 70 % of vehicles and 85 % of weapons shared with BFBC2.
- Its menus: EA APT, 7 movies, 436 Xbox textures, the Gunrack 3D scene.
- Oasis is a map of both games, as separate versions (the user, 2026-11-28; contradiction K7, settled). BFBC1's is
  `MP_Ignition_Day1`: its level description names `LOADING_MP_OASIS_NAME`, while `MP_Beachhead_Day1`'s names
  `LOADING_MP_HARVEST_NAME` (Harvest Day). BFBC2's is the level `BC1_Oasis` (`Levels/BC1_Oasis_CQ`, `_GR`, `_SR`,
  `_SDM`). battlefield-opfor's "Oasis" labels and `opfor-cli port-bfbc1 --mode oasis` install `mp_beachhead_day1`,
  which is Harvest Day (defect B36 in [../issues/README.md](../issues/README.md)).

## Conversion parity (porting spec v2.1, 2026-11-26)
FbRB identical; DBX 12,382 of 12,382 partitions parse, 526 of 529 classes exist in BFBC2Game.exe (missing
`Audio.ValueRef`, `LevelReferencedAssetsData`, `RegroupOrderEntityData`); Havok 4.6.1, 221 of 226 packfiles to 5.5.0;
skeleton bone names 147 of 147; textures 835 / 835, meshes 403 / 403, soot 524 / 524; shader DB v117 round trips.
Terrain: 256 x 256 and 512 x 512 sub-tiles and the `0x29` / `0x2D` to `0x31` height-field header expansion are
implemented in xenolith (`engines/frostbite/src/bfbc1/terrain.rs`).

## What runs
- Native SP start type 3; the 305 MB VO bundle mounts; loading music; 9 Bink movies upgraded; native SP loader
  movies and MP loading screens.
- Path data: the HPD v1 files are converted to v2 (`xenolith upgrade-hpd`); the install holds 14 (13 SP, plus
  `mp_beachhead_day1` infantry; 2026-11-28). Whether they load live is untested.
- Guards: HK0 (2026-11-27) counts 275 level-fix sites on main, all installed when the host starts in BFBC1 (7 in every
  era, 29 shared with BF1943, 239 BFBC1 only), most added on 2026-11-26 while bringing up SP_01. 246 of them trace to
  our converted data, so each is a converter fix to make; the README's "272 / 272" is the older count
  ([../engine/host-patching/levelfix.md](../engine/host-patching/levelfix.md)).
- 6,320 English strings merged into the overlay; era-isolated fonts (bfo-fix2 merged its `us_fonts` proxies onto the
  stock font map).
- Names: since bfo-fix3 (c85202f) the host's mode table gives BFBC1 BFBC2's stock `hudConfig`, `icons0` /
  `icons_data` and `GameTips` at the era-1 lookups, since BFBC1 has no `nam_*` or `bc1_*` assets; its menu config is
  `menuConfig` (bfo-fix2).
- Saves: its own folder, `<Documents>\Battlefield OPFOR\BFBC1\`, through the game's real lookup (bfo-fix3).

## Open defects
- **Menus:** the injected mouse code's 6 End opcodes (APT-CODE-5) were rebuilt in bfo-fix; the EventManager NaN hang
  made NaN-safe in bfo-fix2; the menu config name fixed in bfo-fix2. Still open: the console services (profile
  handshake, lists, storage; XBM3 / XBM4), and the saved-games list, probably empty (a profile hook bypasses the
  engine case; LS3). Fix round 4 (**issued**) moves the game window to the engine's own message-pump thread for
  BFBC1's in-menu hang (6d1784d).
- **Gunrack:** donor shaders and Xbox-format meshes, draws nothing (CA0 rank 1, XB3D0 A); GRK0-GRK4 **queued**, SC1
  (**issued**) builds its shader databases. **3D minimap:** its scenes are SrpXenon only with no entries (MMAP0-MMAP2
  **queued**); the descriptions' minimap texture now names the level's own (bfo-fix3).
- **mp_beachhead_day1** (the `--mode oasis` install): its shaders partition is still the Xbox one, its PC databases
  are unreferenced, and two big-endian Xbox databases are typed Dx9 (CA0 rank 2).
- **Bundles:** `package.mft` blocks stack on the common bundles (bfo-fix2); cross-era leaks fixed by the router
  (bfo-fix2) and per-era `package-<era>.mft` (bfo-fix3).
- **References:** BFBC1's Xbox partitions write their `ref` values upper case; DICE's PC data writes them lower case
  (suite REF-FORM-2), and the PC loader resolved none of the port's: all 7,577 `LevelData.Objects` of SP_01 read null
  (the `lf.vo.*` level-walk guards skipped each one) and the AI level load's terrain search faulted at 0x547FFB
  (VR3). FIX7b: `port-bfbc1` lowers every reference; `opfor-cli console-refs-case` repairs an installed module.
- **VO:** 6,449 of 6,570 Waves are 44-byte stubs.
- **Input:** BFBC1's own aimer and pad layouts dropped; BFBC2's are used (INP rounds).
- **SP:** inject the path data's sector offsets so the HPDs load live, then playtest. SP missions themselves are out
  of the authoring scope; their guards are not. **MP bots:** none yet.

## Sources
- Round results of 2026-11-28, by round name: VR3, FIX7b, XBM6-0, XBM34-0, AUD-CV1, AUD-FIX1.
- [BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](../research/bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) (v2.1, 2026-11-26), [BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](../research/bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md) (v1.0, 2026-11-23).
- `README.md` (this repository's); battlefield-opfor commits of 2026-11-26 and 2026-11-27 (bfo-fix, bfo-fix2, bfo-fix3:
  c85202f, 7de94c9); fix round 4's branch (6d1784d).
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md), [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md), [MC0 report](../research/rounds/MC0_REPORT_2026-11-27.md), [XB3D0 report](../research/rounds/XB3D0_REPORT_2026-11-27.md), [EP0 report](../research/rounds/EP0_REPORT_2026-11-27.md), [HK0 report](../research/rounds/HK0_REPORT_2026-11-27.md) (2026-11-27).
- `<xenolith>/docs/API_REFERENCE.md` (the BFBC1 upgraders), `<xenolith>/engines/frostbite/src/bfbc1/` (`hpd.rs`,
  `terrain.rs`, `mod.rs`).
- The installed module `modules/bfbc1/` (counted 2026-11-28).
