# Battlefield: Bad Company (era 3 planned)

**Status:** all 8 Gold Rush multiplayer maps and all 7 single-player missions boot into gameplay in battlefield-opfor
(2026-11-26), converted from the user's Xbox 360 disc (Gold Edition) through xenolith and the suite. Not playtested end
to end. Open: the menus' console services, the Gunrack and 3D minimap, shaders on one map, VO, SP path data wiring, MP
bots.

## Content
- 7 SP missions (SP_01 to SP_08, no SP_04), 30 gold bars, 29 collectible weapons.
- 8 Gold Rush maps (`mp_beachhead_day1` to `mp_monastery_day2`); Conquest was post-launch.
- 5 kits (Assault, Demolition, Recon, Specialist, Support) against BFBC2's 4; 25 named ranks; no health regeneration
  (an auto-injector instead); a laser designator; about 70 % of vehicles and 85 % of weapons shared with BFBC2.
- Its menus: EA APT, 7 movies, 436 Xbox textures, the Gunrack 3D scene.

## Conversion parity (porting spec v2.1, 2026-11-26)
FbRB identical; DBX 12,382 of 12,382 partitions parse, 526 of 529 classes exist in BFBC2Game.exe (missing
`Audio.ValueRef`, `LevelReferencedAssetsData`, `RegroupOrderEntityData`); Havok 4.6.1, 221 of 226 packfiles to 5.5.0;
skeleton bone names 147 of 147; textures 835 / 835, meshes 403 / 403, soot 524 / 524; shader DB v117 round trips.

## What runs
- Native SP start type 3; the 305 MB VO bundle mounts; loading music; 9 Bink movies upgraded; 13 HPD navmeshes upgraded
  v1 to v2; native SP loader movies and MP loading screens.
- 272 era-gated guards (Frostbite 1.0 to 1.5 boundaries: Trie bounds and locking, a ghost bitstream desync, a resource
  manager spin-wait, a UI fallback); the three-repo plan asks for their triage.
- 6,320 English strings merged into the overlay; era-isolated fonts; saves under its own Documents folder.

## Open defects
- **Menus:** BFBC1's ported movies carried 6 End opcodes inside the injected mouse code (APT-CODE-5; rebuilt in
  bfo-fix); the NaN hang in EventManager loops (made NaN-safe in bfo-fix2); its menu config name (fixed in bfo-fix2);
  the console services (profile handshake, lists, storage) XBM3 / XBM4; the saved-games list probably empty (a profile
  hook bypasses the engine case).
- **Gunrack:** donor shaders and Xbox-format meshes, draws nothing (CA0 rank 1, XB3D0 A). **3D minimap:** its scenes
  are SrpXenon only with no entries; the descriptions point the minimap texture at a scene name.
- **mp_beachhead_day1** (the Oasis-mode install): its shaders partition is still the Xbox one, its PC databases are
  unreferenced, and two big-endian Xbox databases are typed Dx9 (CA0 rank 2).
- **Bundles:** package.mft blocks now stack on the common bundles (bfo-fix2); cross-era router leaks partly fixed.
- **VO:** 6,449 of 6,570 Waves are 44-byte stubs.
- **Missing era assets:** no `nam_GameTips`, `nam_hudConfig`, `icons_nam*` for era-1 lookups (CA0 #3) until GM2 / GM3
  give BFBC1 its own.
- **Input:** BFBC1's own aimer and pad layouts dropped; BFBC2's are used.
- **SP:** inject the path data's sector offsets so the HPDs load live, then playtest; **MP bots:** none yet.

## Sources
- [BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](../research/bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) (v2.1), [BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](../research/bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md).
- `README.md` (this repository's); battlefield-opfor commits of 2026-11-26 and 2026-11-27.
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md), [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md), [MC0 report](../research/rounds/MC0_REPORT_2026-11-27.md), [XB3D0 report](../research/rounds/XB3D0_REPORT_2026-11-27.md).
- `<xenolith>/docs/API_REFERENCE.md` (the BFBC1 upgraders).
