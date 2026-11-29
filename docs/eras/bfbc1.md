# Battlefield: Bad Company (era 3 planned)

**Status:** all 8 Gold Rush multiplayer maps and all 7 single-player missions boot into gameplay in battlefield-opfor
(2026-11-26), converted from the user's Xbox 360 disc (Gold Edition) through xenolith and the suite. Not playtested end
to end. Open: the menus' console services, the Gunrack and 3D minimap, shaders on one map, VO, SP path data wiring, MP
bots. Checked 2026-11-28 (KB1).

BFBC1 runs today under the engine's era value 1 (Vietnam's), with the host redirecting the names it needs; its own
era value 3 (`BC1`, label `BFBC2Beach`) comes with GM2 ([../engine/eras-and-game-modes.md](../engine/eras-and-game-modes.md)).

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
- [BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](../research/bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) (v2.1, 2026-11-26), [BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](../research/bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md) (v1.0, 2026-11-23).
- `README.md` (this repository's); battlefield-opfor commits of 2026-11-26 and 2026-11-27 (bfo-fix, bfo-fix2, bfo-fix3:
  c85202f, 7de94c9); fix round 4's branch (6d1784d).
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md), [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md), [MC0 report](../research/rounds/MC0_REPORT_2026-11-27.md), [XB3D0 report](../research/rounds/XB3D0_REPORT_2026-11-27.md), [EP0 report](../research/rounds/EP0_REPORT_2026-11-27.md), [HK0 report](../research/rounds/HK0_REPORT_2026-11-27.md) (2026-11-27).
- `<xenolith>/docs/API_REFERENCE.md` (the BFBC1 upgraders), `<xenolith>/engines/frostbite/src/bfbc1/` (`hpd.rs`,
  `terrain.rs`, `mod.rs`).
- The installed module `modules/bfbc1/` (counted 2026-11-28).
