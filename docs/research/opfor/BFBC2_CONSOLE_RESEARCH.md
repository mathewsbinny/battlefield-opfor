# BFBC2 console research – Xbox 360 Limited Edition

> Origin: project-opfor-bfbc2 `research/BFBC2_CONSOLE_RESEARCH.md`, last changed in commit 8a66088 2026-10-31, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current as data findings (2026-10-14 to 2026-10-31); the tooling is stale. The disc reader is
> the suite's Rust now (`rust/bc2-formats/src/xiso.rs`, `bc2-cli` readers; the Python `xiso.py` remains as a library),
> `<Toolkit>` means the folder that holds the suite (`<projects>`), and the related `BFBC2_DECOMP_RESEARCH.md` and
> `BFBC2_NAPISAL_RESEARCH.md` are private research now (`<private>/opfor-research/research/`, summarised in
> [left-out-summaries.md](left-out-summaries.md)). The console aimer values of section 5 are in
> [input.md](../../engine/input.md); the AI data of section 4 in [ai-navkit.md](../../engine/ai-navkit.md).

Analysis of the user's own Xbox 360 copy of Battlefield: Bad Company 2 Limited Edition
(status 2026-10-14), compared with the PC client. The disc image was read read-only; only data files
were extracted, the console executables were not touched. Extracts: `work\xbox\` (files),
`work\levelcmp\` (MP level data of both platforms). Related: `BFBC2_DECOMP_RESEARCH.md` (PC
engine), `BFBC2_NAPISAL_RESEARCH.md` (Onslaught port).

Console data is EA content: OPFOR uses it as a reference, or imports values from the user's own
console copy at setup – it is not bundled with OPFOR.

---

## 1. Disc image and tool

- Image: `<bfbc2-install> Limited Edition (XBOX 360)\Battlefield Bad Company 2
  Limited Edition (XBOX 360).iso`, 7.3 GB (7 838 695 424 bytes), redump-style XGD2.
- 7-Zip sees only the UDF video partition at the start (90 MB). The game partition is XDVDFS at
  offset `0xFD90000`.
- OPFOR tool `<Toolkit>\bfbc2-tool-suite\bfbc2-console-readers\xiso\xiso.py` (Python, read-only): `list <iso> [filter]`,
  `extract <iso> <outdir> [filter]`. Volume descriptor "MICROSOFT*XBOX*MEDIA" at sector 32 of the
  partition; directory entries form a binary tree (u16 left, u16 right in dwords, u32 sector, u32 size,
  u8 attributes, u8 name length, name; 4-byte aligned; little-endian). Tries partition offsets 0,
  0xFD90000 (XGD2), 0x2080000 (XGD3), 0x18300000 (XGD1).

## 2. Contents (693 files)

| Path | Contents |
|---|---|
| `Default.xex`, `Game.xex`, `Splash.xex` | Console executables (encrypted; not needed – the PC exe has the same engine code) |
| `dist\xenon\` | Bundles: `levels\` (launch MP maps mp_001 … mp_012 incl. variants, `mp_common`, campaign sp_* and `sp_common`), `async\` (443 files), `menu\` (main menu, EULAs, fonts), `streaming_sounds`, `streaming_vo_<lang>` (de, en, es, fr, it, pl, ru), `vo`, `build_overlay`, `config.zz`, `bundleManifest` |
| `Output\xenon\ai\levels\` | Path data for the 13 campaign levels (25 files) |
| `Output\xenon\levels\sp_006\aerialheightmap.res`, `Output\xenon\movies\` | |
| `454108A801100000` | PIRS package "Battlefield: Bad Company 2 LTD Edition Theme" (dashboard theme) |
| `$SystemUpdate\` | Console system update |
| `package.mft`, `nxeart` | |

Not on the disc (later downloads): Onslaught, Vietnam, the BC1 maps, Cold War / Heavy Metal
(MP_SP_*), title updates. If the user's console still has the Onslaught DLC, its package
(`Content\0000000000000000\454108A8\00000002\`) would add the original Onslaught levels and path
data, including Nelson Bay, which Napisal did not port.

## 3. Formats

- `.fbrb` and binary DBX are the same as on PC; OPFOR's FbrbTool and DbxEdit read Xbox files
  unchanged.
- **Path data is platform-independent:** all 25 `pathdata.hpd` files on the disc are byte-identical
  to the PC files (same SHA-256). Console path data such as Onslaught's works on PC without
  conversion.

## 4. AI data (`sp_common`)

- `AI/Behaviours` and `AI/Weapons` are byte-identical to PC (`AI/Animations`, `Formations`,
  `Orders`, `Squads`, `Vehicles` were not compared).
- `AI/Settings` and `AI/Difficulty` differ only in the uninitialised 4th vector component (PC
  `-431602080`, Xbox `0`); every real value is the same. Difficulty profiles on both platforms:

| | Normal | Hard | Casual |
|---|---|---|---|
| HumanHealthModifier | 1 | 1 | 1.25 |
| EnemiesHealthModifier | 0.35 | 0.4 | 0.25 |
| AccuracyIncreaseTimeModifier | 2 | 0.5 | 3 |
| Start accuracy (standing / crouching) | 1 / 1 | 50 / 50 | 0 / 0 |
| Final accuracy (standing / crouching) | 0.9 / 0.9 | 1 / 1 | 0.75 / 0.75 |
| VehicleDamageModifier | 1 | 1 | 0.75 |
| HumanInCriticalHealth / damage modifier | 0.3 / 0.75 | 0.3 / 1 | 0.24 / 0.5 |
| CriticalHealthJesusModeTimeModifier | 0.34 | 0.15 | 1.67 |
| ReadinessReactionTimeMultiplier | 1 | 0.5 | 1.5 |
| HelicopterHoverTimeMultiplier | 1.3 | 0.5 | 2 |
| StickyBoxModifier / SnapBoxModifier | 1/1/1 / 3/2/3 | 1/1/1 / 2/2/2 | 1/1/1 / 4/2/4 |
| SuckZoomModifier / UsePitchZoomSnap | 1.5 / true | 1 / true | 2 / true |

## 5. Multiplayer soldier data (`mp_common`)

8 446 DBX files on Xbox; 1 402 differ from PC or exist only on Xbox (mostly animation trees and
influence maps). The ones that matter for controller play:

**`Objects/Soldiers/Common/DefaultHaloAimer` – aim controller (the PC has the console aim assist
zeroed):**

| Field | PC | Xbox 360 |
|---|---|---|
| `SuckYaw` / `SuckPitch` | 0 / 0 | 1 / 1 |
| `SuckZoomingMultiplier` | 0 | 8 |
| `SuckSoftZone` | 0 | 1 |
| `SuckUserInputMultiplier` | 0 | 0.8 |
| `SuckOwnSpeedInfluence` / `SuckTargetSpeedInfluence` | 0 / 0 | 0.3 / 0.3 |
| `SuckStartInputThreshold` | 0 | 0.1 |
| `SuckDistanceFallOff` | 0/0 | 0.5/0.8 |
| `InputPolynomial` | 0.3/0/0/0.4/0/0/0/0.3 | 0.1/0.4/0/0/0/0/0/0 |
| `ZoomedInputPolynomial` | 1/0/0/0/0/0/0/0 | 0.1/1.2/0/0/0/0/0/0 |
| `YawSpeed` / `PitchSpeed` | 50 / 50 | 3.5 / 2.5 |
| `UseYawAcceleration` / `UsePitchAcceleration` | false / false | true / true |
| `AccelerationInputThreshold` / `Multiplier` / `Damping` | 1 / 0 / 0 | 0.9 / 1.5 / 1 |

(The file holds several aimer entries with the same pattern; 216 changed lines in total.)

**Soldier input:** console soldiers (e.g. `Objects/Soldiers/RU/Assault`) reference
`InputActionMaps = Objects/Soldiers/Common/DefaultSoldierInput` (Xbox-only file,
`EntryInputActionMapData`, `ActionMapSettingsScheme` 1, actions EiaThrottle, EiaStrafe, EiaYaw,
EiaPitch, EiaFire, EiaZoom, EiaJump, EiaChangePose, EiaToggleParachute, EiaReload, EiaSprint,
EiaScoreboardMenu, EiaSwitchPrimaryWeapon, EiaGrenadeLauncher, EiaStaticGadget,
EiaDynamicGadget1/2 …) and an empty `InputCurves` array; PC soldiers reference
`InputConceptDefinition = input/bfbc2soldierinputconcepts` and
`InputMapping = input/inputmappings/bfbc2soldierinputmapping`, plus `FakeCollisionData`.

**`DefaultWeaponSwitching`:** a different (pad) scheme for switching weapons and gadgets (645 changed
lines; e.g. console cycles with `EiaSwitchPrimaryWeapon` where PC uses `EiaDynamicGadget1/2`).

**`DefaultSoldierPhysics`:** console `AccelerationGain` 0.1 / `DecelerationGain` 0.8 (PC 0.2 / 0.4,
0.3), no `LimitStrafeVelocity`, no per-state `StrafeDecelerationGain` overrides.

## 6. Multiplayer levels

The main level data of all 19 launch MP levels on the disc (mp_001, mp_001sr, mp_002, mp_003,
mp_004, mp_004sdm, mp_005, mp_005sr, mp_006, mp_006cq, mp_006sdm, mp_007, mp_007sdm, mp_008,
mp_009cq, mp_009gr, mp_009sdm, mp_012gr, mp_012sr) was compared with the PC versions:
- Same object counts in every level; `HasAI` false, `HasFlyingAI` false, no `PathfindingTypes`, no
  `SpawnPointManager`, same `PathObjectCount`.
- Same spawn, team and objective entities (`SoldierSpawnEntityData` with the same `PlayerType`
  values, `AlternateSpawnEntityData`, `VehicleSpawnEntityData`, `SquadData`, `TeamEntityData`,
  `AutoTeamEntityData`, `HumanPlayerEntityData`, `LifeCounterEntityData`,
  `MissionObjectiveEntityData`).
- The console disc therefore adds nothing for MP AI; the MP spawn system it shares with the PC is
  described in `BFBC2_DECOMP_RESEARCH.md` §12.

## 7. Relevance for OPFOR

- Navigation: console path data can be used on PC as is (and probably was, by Napisal).
- Goal 2 (controllers): the console values of `DefaultHaloAimer` (aim assist and stick curves),
  `DefaultSoldierPhysics` (movement feel) and the pad schemes are the reference for OPFOR's
  controller mode; they apply together with the per-soldier aim-assist flag (+0x46,
  `BFBC2_DECOMP_RESEARCH.md` §10).
- AI difficulty values are already identical on PC.

## 8. Xbox 360 DLC update packages (user's files, 2026-10-15)

`Battlefield Bad Company 2 Limited Edition (XBOX 360)\Battlefield Bad Company 2 (3 DLCs Pack
prototype)\454108A8\00000002\` holds three Xbox Live content packages (STFS `LIVE`, read with
`<Toolkit>\bfbc2-tool-suite\bfbc2-console-readers\stfs\stfs.py info|list|extract`; read-only, no keys involved):

| Package | Size | Content |
|---|---|---|
| "Battlefield Bad Company 2 Update" | 272 MB | MP levels mp_001…mp_012 (updated), menus, fonts, `game.xex` |
| "Update #2" | 496 MB | the above + **Onslaught: ons_mp_002, ons_mp_004, ons_mp_005, ons_mp_008** with `ai/levels/*/infantry|vehicle/pathdata.hpd`, new weapons (G3, Saiga, M1 Garand) |
| "Update #3" | 1.77 GB | the above + Vietnam (nam_common, nam_mp_002…007), BC1 Harvest Day / Oasis, mp_sp_002/005 |

`DLC VIP prototype` holds only a 56 KB "VIP Access" licence package – an entitlement, not content; not
used. Onslaught path data in Update #2 and #3 is identical, and identical to Napisal's PC files for the
three maps he ported; `ons_mp_008` (Nelson Bay: infantry 1,872,532 B, vehicle 253,636 B) is the one he
did not have. Level bundles in the packages are console builds (not loadable on PC as they are); the
platform-independent parts (path data, level logic) are the useful reference.

The console level bundles carry the path data's `Precomputed/Infantry|Vehicle/SectorOffsets` (2026-10-20):
ons_mp_002 -3,-7 (Update #3 `levels/ons_mp_002/level-00.fbrb`, unpacked to `work\xbox_dlc\o2` for reference),
ons_mp_005 -9,-4, ons_mp_008 -3,-5 (infantry; its vehicle asset -2,-5). The PC ports lack them; OPFOR's
`[dev] sector_offsets` supplies the values at run time.

## 9. Console resources on PC (2026-10-27 to 10-31)

The console Onslaught content not on PC was converted with the suite's `bfbc2-console-convert` (its `FORMAT.md`):
- **Havok physics:** byte-swapped by the class layouts read from `BFBC2Game.exe`; all 400 files console and PC share
  convert to the PC file (or differ only in values the game does not read).
- **Textures:** Xenos-tiled blocks moved into PC order (DXT1 / 3 / 5, BC5, cube maps); 420 convert, 188 of the shared
  ones are the same picture re-encoded. Console formats 3 and 5 (the PC's 8- and 32-bit masks / decals) are another
  compressed encoding, not converted.
- **Meshes and mesh sets:** console-only element formats 0x2B (signed 11:11:10 normals) and 0x0D (reversed unsigned
  bytes) become PC half4; each part is written in the vertex layout of the PC material it draws with.
- **The Mark V patrol boat** (Valparaiso Onslaught; PC has only a static distant ship) is built this way on OPFOR's
  copy (`DEVELOPMENT_NOTES.md` section 4).
- **Console input data** (DefaultSoldierInput, LandVehicleInput: action maps with console Buttons arrays) does not
  load on PC; the ports give those seats PC input instead.

