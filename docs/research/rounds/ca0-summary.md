# CA0: shader and asset audit of battlefield-opfor's BFBC1 and BF1943 content (2026-11-27)

> Summary of [CA0 report](CA0_REPORT_2026-11-27.md) (read-only). Method: each shader classified by its compiler string (DICE's PC
> shaders HLSL 9.27.952.3022, our pipeline's 10.1).

**Caveat:** battlefield-opfor's installed BF1943 levels (2026-11-26) are newer than OPFOR's game copy and contain Dx9
translations and translated soldiers on Dx10 / 11; the BFBC1 shader databases hold about 5,800 translated shaders
from a tool not in battlefield-opfor's HEAD. Provenance settled by SC1 (2026-11-27): out-of-tree scripts run from
a session scratch folder patched the installed bundles; no repository reproduces them yet
([../engine/rendering-shaders.md](../../engine/rendering-shaders.md#23-who-built-the-installed-databases)).

**Status checked 2026-11-28 (KB1).** The shader ranking is round SC1's work list (**issued**); the table's State
column below is current to battlefield-opfor main `38085e2`.

## Shaders, ranked by need
1. The BFBC1 Gunrack: donor databases, 0 of 41 mesh sets with an entry; invisible on every API.
2. BFBC1 mp_beachhead_day1: an Xbox shaders partition, unreferenced PC databases, two big-endian Xbox files typed Dx9.
3. BF1943 hand-held weapons: 82 donor entries per level, 6 translated.
4. BF1943 soldiers on Dx9: 42 donor entries.
5. Wake water: Dx9 donor, mixed on Dx11.
6. BFBC1 minimap shader collections: Xbox only, no entries.
7. Rifle-grenade projectiles and effects: 4 donors per level.
8. Coral and Wake vegetation and architecture stragglers.

Fine already: terrain, strips and decals, sky, most vegetation, vehicles and aircraft (rotor, propeller and glass kept
as donors on purpose), ported architecture, BFBC1's ported meshes. Donors by design: the undergrowth mask, stock water,
undergrowth models, post-processing, twin architecture.

## Format and asset mismatches
| # | Issue | Severity | Fix | State |
|---|---|---|---|---|
| 1 | era 1 loads Vietnam-named assets in BF1943 and BFBC1; only menu config and tips redirected, only for BF1943 | crash or wrong render | per-era name tables (GM2) | fixed in bfo-fix3 (c85202f: `era_names.rs`, the mode table) |
| 2 | BFBC1 has no `nam_menuConfig` and no `bc1_menuConfig` | crash or hang at the main menu | add the config and the redirect | fixed in bfo-fix2 (dcb259d) |
| 3 | BFBC1 has no `nam_GameTips`, `nam_hudConfig`, `icons_nam*` | crash at loading or the HUD | as #1 | fixed in bfo-fix3 (c85202f) |
| 4 | BF1943 `ww2_common/ingame` replaced by a copy that lost the HUD config, root, icons, compass, tips, tdm atlas | crash or wrong HUD | install OPFOR's ww2_common ingame | fixed in bfo-fix3 (c85202f: rebuilt only from the conversion's own base, refused if it lacks the assets) |
| 5 | BFBC1 package.mft blocks with one target each | crash | add the stack targets | fixed in bfo-fix2 (4aabbda) |
| 6 | cross-era router leaks | wrong UI, risky | isolate per era | fixed: router (14739c5, bfo-fix2) and per-era `package-<era>.mft` (c85202f, bfo-fix3) |
| 7 | BF1943's native bundle pairs a stock BFBC2 main_root with BF1943's main_nav, no `pacific_menuConfig` | hang | add the config; pair the root | config fixed (5293621); root to confirm |
| 8 | the BF1943 fallback menu | none found | host side | - |
| 9 | BFBC1 `us_fonts` with 4 proxies against 13 | missing text | merge | fixed in bfo-fix2 (a2710b4) |
| 10 | APT atlases use Xbox texture names | missing HUD and loading images | rename | tool added in bfo-fix3 (c85202f: `opfor-cli rename-xenon-atlases`); applied to the install **to confirm** |
| 11 | BFBC1 VO stubbed: 6,449 of 6,570 Waves are 44-byte headers | silent VO | port the stream data | open |
| 12 | install records out of date | ledger | OR15 | OR15 merged in the suite (0.37.0, 2026-11-27); the install not re-audited since |
| 13 | a tombstone in the shared startup bundle hides the stock minimap overlay in every era | wrong overlay | keep out of the shared startup | fixed in bfo-fix3 (c85202f: sync-cache drops the tombstones) |
| 14 | bundleManifest gaps; package.mft LF-only lines and a non-`-00` name | low | normalise | partly fixed in bfo-fix3 (c85202f: CRLF; BF1943's x360 main menu no longer registered); the bundleManifest gaps open |
| 15 | BFBC1 descriptions point their minimap texture at a scene | cosmetic | patch the startup copies | fixed in bfo-fix3 (c85202f) |
| 16 | deployment files present | ok | - | - |

## For ER0
The loaders' tolerance of null menu / HUD / icon assets; what a package.mft block's targets are; what happens when a
big-endian Xbox database typed Dx9 loads; whether the APT atlas lookup is platform-suffixed.
