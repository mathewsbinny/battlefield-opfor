# Battlefield: Bad Company (Frostbite 1.0) — Deep System & Software Specification and OPFOR BFBC2 Porting Viability Assessment

> Origin: project-opfor-bfbc (not a git repository; the only copy): `BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md`, sha256 1d279e800861..., copied in round KB0 (2026-11-27); absolute paths rewritten to the placeholders in `docs/README.md`, the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale; v2.1 layered results over v1-era text, so its sections disagree with each
> other. What holds: the measured parity figures of 1.2 and the boot results of 1.1. What does not:
> - **Path data (1.2 item 10, 3.5):** the v1 HPD files are converted to v2 by `xenolith upgrade-hpd`
>   (`<xenolith>/engines/frostbite/src/bfbc1/hpd.rs`). That BFBC2Game.exe loads v1 natively is not shown: the exe
>   references the "Kynogon InPlace Mesh" string, nothing more, and the suite's HPD chapter documents only v2. 3.5's
>   "do not write a converter" is superseded. The install holds 14 files: 13 SP plus `mp_beachhead_day1` infantry
>   (2026-11-28). Live loading is untested (contradiction K4, settled).
> - **Terrain:** 256 x 256 sub-tiles and the `0x29` / `0x2D` to `0x31` header expansion are implemented
>   (`<xenolith>/engines/frostbite/src/bfbc1/terrain.rs`, `mod.rs`); the to-do lists in 5.3 and 6 are stale (K5, K6).
> - **The client (5.1, 5.2):** written for project-opfor-bfbc2's `src/dll/`; the target is battlefield-opfor's
>   host, and its `dinput8.dll` pass-through (`crates/opfor-dll`) is being removed by HK1 (K10).
> - **Guards:** "272 / 272" was the count on 2026-11-26; HK0 counts 275 level-fix sites on main (K3).
> - **Oasis** is `mp_beachhead_day1` here; the behaviour spec says `MP_Ignition_Day1` (K7, open).
>
> Current truth: [../../eras/bfbc1.md](../../eras/bfbc1.md).

> **KB3 (2026-11-28):** the Oasis point is settled (K7, 2026-11-28): BFBC1's Oasis is `MP_Ignition_Day1`; the
> `mp_beachhead_day1` this spec and Setup's Oasis mode install is Harvest Day (defect B36). BFBC1 now loads its stock
> HUD config, icons and tips (bfo-fix3 c85202f; B13). bfo-fix4 (**pending**) drops one more nested level-fix guard
> (c44175f) and moves the game window to the engine's message-pump thread (6d1784d, BFBC1's InMenu hang); hk1
> (**pending**) removes `opfor-dll` (863d3ca). The Gunrack and the 3D minimap are rounds GRK0-GRK4 and MMAP0-MMAP2
> (renamed 2026-11-27). Current truth: [../../eras/bfbc1.md](../../eras/bfbc1.md),
> [../../issues/README.md](../../issues/README.md).

**Document version:** 2.1 (Updated with Live Porting & Runtime Implementation Results)  
**Date:** 2026-11-26  
**Source artifact:** `Battlefield - Bad Company (USA) (En,Fr) (Gold Edition).iso` (SHA-256: `44EDF84A558BF7C2D73C6F89B7CCA2B81D1698B183798BC7A65137CFE8354FDA`)  
**Target client:** `<bfo>` (Battlefield OPFOR — rehosted PC Frostbite 1.5, build 795745)  
**Conversion stack:** `<xenolith>` (Rust Xbox 360 → PC porting toolkit) & `<suite>` (`bfbc2.exe`, `bfbc2core`, NavKit)  
**Companion document:** [BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md) (v1.0 high-level behavioral/gameplay spec)

---

## 1. Executive Summary & Viability Verdict

### 1.1 Overall Verdict: **PORTED & BOOTING (7/7 SP Campaign Missions + 8/8 Gold Rush MP Maps)**

Direct binary probing and live end-to-end porting of the shipped Xbox 360 Gold Edition ISO via `xenolith` into `battlefield-opfor` (`OPFOREngine.exe`, Frostbite 1.5 build 795745) confirms **all 8 launch Gold Rush MP maps and all 7 SP campaign missions** port cleanly and boot into gameplay:

| Porting Scope | Status | Toolchain Reuse | Implemented & Remaining Notes |
|---|---|---:|---|
| **Multiplayer (Gold Rush, 8 launch maps, weapons, vehicles, audio, UI)** | **8/8 Ported & Booting** | **~90%** | `256×256` & `512×512` terrain upgrader, `Audio.ValueRef` lowering, `<item ref="null"/>` array pruning, PC EA-XAS `streaming_sounds-00.fbrb`, and DX9/10/11 ShaderDBs implemented. Remaining for offline bot play: NavKit `.hpd` generation + Stock-MP AI spawners/orders. |
| **Modular OPFOR Client Integration (`bfbc1` mode + `Setup.exe`)** | **Complete** | **~95%** | Native 4-era VFS (`opfor-vfs`), `OPFOR.exe` 4-Blade Hub, `Setup.exe` (`opfor-setup`) with `Oasis`/`MpAll`/`SpAll`/`Full` modes, era-isolated `MorganSnLining` fonts (`menu/shared/fonts_us-00.fbrb`), +6,320 additive English localization strings (`cache/overlay-00.fbrb`), and per-era save isolation under `Documents\Project OPFOR\BFBC1\`. |
| **Singleplayer Campaign (7 missions, AI, cutscenes, VO, loading music)** | **7/7 Booting (`START_TYPE_SINGLEPLAYER = 3`)** | **~85%** | All 7 SP missions boot under real SP mode (`START_TYPE_SINGLEPLAYER = 3`), mount 305 MB `vo/en-00.fbrb`, play per-level `SP01`–`SP08` loading music, have all 9 campaign Bink movies upgraded (`64B → 72B` `RES\x02BinkTexture`), and all 13 Kynogon `.hpd` navmeshes upgraded from v1 → v2 via `xenolith upgrade-hpd`. Remaining: `PathdataSectorOffsets` (`SectorOffsets.dbx`) injection to activate live `.hpd` loading + end-to-end mission playtesting. |

### 1.2 Headline Empirical Findings (All Directly Measured)

1. **Container & Bundle Parity (100%):** FbRB index **version 2** with **24-byte entry stride** — byte-compatible with `bfbc2.exe fbrbtool`.
2. **DBX Binary & Class Parity (99.4% of classes / 97.6% of instances):** Across **12,382** `.dbx` partitions (`mp_beachhead_day1` + `sp_01_greenacres`), **12,382 / 12,382 (100%)** parsed with `bfbc2core.dbx`. Out of **529** unique Frostbite 1.0 classes, **526 (99.4%)** exist verbatim in `BFBC2Game.exe` TypeInfo (`200,242 / 205,177` instances). Only **3** classes are absent: `Audio.ValueRef` (4,931), `LevelReferencedAssetsData` (2), and `RegroupOrderEntityData` (2, SP-only).
3. **Havok Physics Parity (Havok 4.6.1 → 5.5.0):** **100%** of `HavokPhysicsData` (226/226 in MP) and `RagdollResource` use **`Havok-4.6.1-r1`** (packfile v4, layout `(4,0,0,1)`) — the **exact same SDK version as BF1943**, already supported by `xenolith`'s `x360-havok::port` (`havokport.convert`). **97.8%** (221/226) are supported with a multi-shape 5.5.0 template; only 5/226 hit an edge-case value check.
4. **Skeleton & Animation Parity (147 / 147 bones):** `Characters/Skeletons/ske01.res` has **exact 147-for-147 bone-name parity** with BFBC2's `ske01` (0 missing, 0 extra; reordered, 8 at identical index). `x360-granny::convert::to_pc` and `x360-frostbite::aimanim::to_pc` convert BFBC1 skeletons, animations, and aim poses cleanly.
5. **Texture Parity (100%):** All **835 / 835** `XenonTexture` assets in `mp_beachhead_day1` use the exact **92-byte big-endian v3 header** and format codes `{0, 1, 2, 3, 5, 9, 10, 18, 19}` — 100% covered by `x360-frostbite::texture::convert` (`x360-xenos-texture`).
6. **Mesh & Soot Parity (100%):** **403 / 403** MeshSets (`RigidMeshSet`, `SkinnedMeshSet`, `CompositeMeshSet`, `TreeMeshSet`, all v42) and **524 / 524** `SootMesh` (v18) parse cleanly.
7. **Shader Database Parity (100% round-trip):** `Dx9ShaderDatabase` (**version 117 / `0x75`**, 11.0 MB per level: 803 VS, 2,758 PS, 8,577 programs, 1,839 entries) parses and round-trips **byte-for-byte identically** in `bfbc2.exe shaderdb --dx 9 info`. Raw Xenos shader blobs (`102a1100` / `102a1101`) match `x360-xenos-shader`.
8. **Audio Parity (100% container/codec):** `Wave` resources use the **exact BF1943 layout** (IEEE-754 `f32` BE sample rate at offset `0x00`, SNR/XMA2 segments). `bfbc2.exe audio bf1943` (backed by `x360-xma` + `x360-frostbite::wavport`) decodes XMA2 and encodes PC EA-XAS on the first try.
9. **UI Parity (EA APT, not Scaleform):** `SwfMovie` `.res` files are **EA `BIGF` APT archives** (`.apt`, `.const`, `.geo`), identical in format to BFBC2. `bfbc2.exe apt info` decodes BFBC1's `hud_root.res` (1280×720, 55 frames, 7,841 constants, 445 shapes, 208 sprites) cleanly.
10. **Two Concrete Format Deltas Resolved:**
    - **Terrain sub-tiles (`TerrainHeightfield`):** `256×256` & `512×512` sub-tile support + `0x29`/`0x2D` → `0x31` header expansion is now implemented in `xenolith` (`x360-frostbite::bfbc1::upgrade_heightfield`).
    - **AI Navigation (`pathdata.hpd`):** BFBC1 uses little-endian Kynogon HPD v1 (`0x3FA66666` = `1.3f`, 20-byte edges, trailing `"Kynogon InPlace Mesh"` — natively supported by `BFBC2Game.exe` at `0x0134EDD3`/`0x0134F748`). Direct lossless v1 → v2 conversion (`"Kynogon HPD\0"` v2.2, 12-byte compacted edges) is implemented in `xenolith upgrade-hpd` across all 13 SP `.hpd` files.

---

## 2. System Architecture & Platform Identity

### 2.1 Target Build & Disc Container

| Property | Value |
|---|---|
| **Disc image** | Xbox 360 XGD2 / XDVDFS (`MICROSOFT*XBOX*MEDIA` at `0x0FDA0000`, partition offset `0x0FD90000`) |
| **Disc size / payload** | 7,835,492,352 bytes total; 6,611,555,424 bytes across 305 files in 89 directories |
| **Executable** | `default.xex` (13,316,096 bytes; XEX2; original PE `Frost.Game_Xenon_Retail.exe`) |
| **Title ID / Media ID** | `0x454107F9` / `0x75F7BA6A` (Version 8, Disc 1/1) |
| **Image base / Entry** | `0x82000000` / `0x8291F8C0` |
| **Linked XDK libraries** | `XNET`, `XONLINE`, `XMP`, `LIBCPMT`, `XAPILIB`, `XBOXKRNL`, `XAUD`, `D3DX9`, `XGRAPHC`, `D3D9LTCG` |
| **Network identity** | Protocol `52`, string `V0.53.312850`, Title/Net ID `4`, max clients `24`, max ghosts `8192` |
| **SKU flags** | `Client.IsSpecialEdition true` (Gold Edition), `Client.IsNorthAmerica true`, languages `EN`, `FR` |
| **Engine generation** | Frostbite 1.0 (Xbox 360 Xenon big-endian, PowerPC 3-core / 6-hardware-thread job system) |

### 2.2 Disc Partition & Bundle Architecture

```text
disc:/
├── default.xex                                  # Encrypted/compressed XEX2 executable
├── dist/xenon/
│   ├── config.zz                                # Standard ZIP: Game.cfg, XenonGame.cfg, Scripts/Game/*.lua
│   ├── build_overlay-00.fbrb                    # 5.3 MB: dataversion.dbx + 12 RES\x02-wrapped font textures
│   ├── streaming_sounds-00.fbrb                 # 1.39 GB: mounted at /sound/streaming/
│   ├── vo-00.fbrb                               # 474 KB: shared VO index
│   ├── async/
│   │   ├── startup-00.fbrb                      # 557 KB: LevelListQuery, awards, UI shaders, 99 PS / 12 VS
│   │   ├── ondemand_awards-00.fbrb              # 187.5 MB: mounted at /async/awards/
│   │   ├── ondemand_sounds-00.fbrb              # 5.7 MB: mounted at /sound/ondemand/
│   │   ├── cutscene/<sp_level>_*-00.fbrb        # 85 on-demand SP cutscene & locked-VO bundles
│   │   └── weapon/<weapon_name>-00.fbrb         # 72 on-demand handheld weapon bundles (1P mesh + 1P anims)
│   ├── levels/
│   │   ├── mp_<name>_day{1,2}/                  # 8 launch Gold Rush MP levels (4 themes × 2 days)
│   │   │   ├── level-00.fbrb                    # 124–143 MB: DBX, meshes, textures, Havok, Granny, Wave, Shaders
│   │   │   ├── terrain-00.fbrb                  # 10.1–10.6 MB: heightfields, mask atlas, visual terrain/water
│   │   │   ├── ui/{multiplayer,singleplayer}-00.fbrb
│   │   │   └── vo/{en,fr}-00.fbrb               # 6,570 Wave headers (streaming refs)
│   │   └── sp_0{1,2,3,5,6,7,8}_<name>/          # 7 singleplayer campaign levels (same layout)
│   └── menu/
│       ├── main/mainmenu-00.fbrb                # 62.3 MB: main menu APT movies, atlases, UI DBX
│       ├── hud/hud_{multiplayer,singleplayer}-00.fbrb
│       └── shared/fonts_{us,fr}-00.fbrb
└── Output/xenon/
    ├── ai/levels/sp_*/{infantry,vehicle}/pathdata.hpd   # 13 Kynapse nav files (sp_06 has infantry only)
    ├── levels/*/aerialheightmap.res
    └── movies/*.res                             # 31 pre-rendered Bink/movie resources (incl. 9 Gold extras)
```

> **Architectural contrast with BFBC2 PC:** BFBC1 has **no `mp_common` / `sp_common` split** in `dist/xenon/levels/` — each level's `level-00.fbrb` is largely self-contained (121–143 MB per level, carrying its own soldiers, vehicles, shared props, `ske01.res`, `ragdoll01.res`, and `Shaders/Single.res`), with only handheld 1P weapon bundles (`async/weapon/*.fbrb`), streaming sounds (`streaming_sounds-00.fbrb`), and SP cutscenes (`async/cutscene/*.fbrb`) split out. When porting to OPFOR BFBC2, shared BFBC1 assets (soldiers, kits, weapons, vehicles, `ske01`, shared props) should be deduplicated into a **`bfbc1_common`** bundle (mirroring OPFOR's `ww2_common` for BF1943) to avoid duplicating ~100 MB per level.

---

## 3. Binary Format & Subsystem Specification (Frostbite 1.0 vs. Frostbite 1.5 / Xenolith)

Every subsystem below was empirically verified against `mp_beachhead_day1` (MP), `sp_01_greenacres` (SP), `startup-00`, `build_overlay-00`, `us_rif_xm8-00`, `hud_multiplayer-00`, and `sp_01_greenacres/vehicle/pathdata.hpd`.

### 3.1 Summary Compatibility Matrix

| Subsystem | BFBC1 Format & Version | Empirical Test Result | Xenolith / Suite Crate | Porting Effort |
|---|---|---|---|---|
| **Disc ISO** | XGD2 / XDVDFS (`MICROSOFT*XBOX*MEDIA`) | 305 files indexed | `x360-containers::xiso` | **Ready (0 work)** |
| **Bundle (`.fbrb`)** | `FbRB` v2, 24-byte entry stride, gzip idx + payload | 100% unpacked via `bfbc2.exe fbrbtool` | `bfbc2core` / `fbrbtool` | **Ready (0 work)** |
| **Metadata (`.dbx`)** | `{binary}` DBX, big-endian numbers | **12,382 / 12,382 (100%)** parsed; **526 / 529 classes (99.4%)** in `BFBC2Game.exe` | `bfbc2core::dbx`, `dbxport` | **Medium** (field alignment + `Audio.ValueRef` lowering) |
| **Textures (`XenonTexture`)** | 92-byte BE v3 header; formats `{0,1,2,3,5,9,10,18,19}` | **835 / 835 (100%)** valid; live convert OK | `x360-xenos-texture`, `x360-frostbite::texture` | **Ready** (strip `RES\x02` on 12 font textures) |
| **MeshSets** | `Rigid`/`Skinned`/`Composite`/`Tree` v42 (`0x2a`) | **403 / 403 (100%)** parsed (`Rigid`/`Skinned` `flag=False`, `Composite`/`Tree` `flag=True`) | `x360-frostbite::mesh*`, `meshset.py` | **Low** (re-encode PC vertex layouts via `meshport`) |
| **MeshData & Soot** | BE vertex/index buffers; `SootMesh` v18 (`0x12`) | **524 / 524 (100%)** `SootMesh` OK | `x360-frostbite::mesh`, `terrain::soot_mesh` | **Low** |
| **Shaders** | `Dx9ShaderDatabase` **v117 (`0x75`)**; Xenos `102a1100`/`102a1101` | **100%** byte-identical round-trip (803 VS, 2,758 PS, 8,577 progs) | `x360-xenos-shader`, `shaderdb` | **Low–Medium** (reuse Pacific War DX10/11 Xenos→HLSL translator + shaderdb merge) |
| **Physics (`HavokPhysicsData`)** | **`Havok-4.6.1-r1`**, file v4, layout `(4,0,0,1)` | **226 / 226** detected; **97.8%** (221/226) supported by `havokport` | `x360-havok::port` (`4.6.1 → 5.5.0`) | **Low** (supply multi-shape 5.5.0 template; inspect 5 edge cases) |
| **Ragdoll (`RagdollResource`)** | Raw **`Havok-4.6.1-r1`** packfile (`ragdoll01.res`) | 1/1 detected; `BFBC2` already has `ragdoll01` | `x360-havok::port` (or reuse PC `ragdoll01`) | **Ready** |
| **Skeletons & Animations** | Granny 2 BE, DICE wrapper v10 (`0x0a`); `ske01` = **147 bones** | **147 / 147 bone names match BFBC2**; `granny.to_pc` OK | `x360-granny::convert` | **Ready** (bone-index remap table in `to_pc` + `BoneFakePhysicsData`) |
| **Aim Poses (`AimAnimation`)** | Version 1 BE pointer header (`0x1c` + bone table + quads) | Live `aimanim.to_pc` OK (`poses=25, bones=22`) | `x360-frostbite::aimanim` | **Ready** (with `ske01` bone renumbering) |
| **Anim Trees (`AnimTreeInfo`)** | Compiled pointer dump v6 (`0x06`) | Cannot be endian-swapped blindly | Clone BFBC2 PC `.res` + swap anim slots | **Medium** (proven in BF1943 weapon/seat ports) |
| **Terrain & Water** | `VisualTerrain` v49, `VisualWater` v10, `WaterMesh` v1, `MaterialMap`, `Heightfield` (`0x2D` hdr) | `MaterialMap`/`VisualTerrain`/`VisualWater`/`WaterMesh` **100% OK**; `Heightfield` **37/49 OK** | `x360-frostbite::terrain` | **Low** (add **256×256** sub-tile support in `terrain.rs`) |
| **Audio (`Wave`)** | BF1943 layout (`f32` BE rate @ `0x00` + SNR/XMA2) | Live `bfbc2.exe audio bf1943` → PC EA-XAS OK | `x360-xma`, `x360-frostbite::{wave,wavport}` | **Low** (same pipeline as BF1943; `streaming_sounds` offset binding) |
| **UI (`SwfMovie`)** | EA APT `BIGF` (`.apt`, `.const`, `.geo`) BE | `bfbc2.exe apt info hud_root.res` **100% OK** | `bfbc2-console-readers::apt`, `aptgraft` | **Medium** (re-author/graft into PC BFBC2 menu/HUD) |
| **AI Pathdata (`.hpd`)** | Kynogon HPD v1 (`1.3f` LE, 20-byte edges, `"Kynogon InPlace Mesh"`) | **13/13 SP HPDs upgraded losslessly** to HPD v2 (`"Kynogon HPD\0"` v2.2, 12-byte edges) | `x360-frostbite::bfbc1::upgrade_kynogon_hpd` (`xenolith upgrade-hpd`) | **Converted** (needs `SectorOffsets.dbx` wiring for live SP mount; MP bots still need BC2 NavKit) |

---

### 3.2 Deep Dive: DBX Schema & Class Compatibility

A full scan of `mp_beachhead_day1/level-00.fbrb` (5,856 `.dbx` files, 97,589 instances, 471 classes) and `sp_01_greenacres/level-00.fbrb` (6,526 `.dbx` files, 107,588 instances, 525 classes; 529 combined unique classes, 58 SP-only) against `BFBC2Game.exe` TypeInfo strings yielded:

- **Parse success:** `12,382 / 12,382` (100.0%). Binary `{binary}` DBX encoding (string table, varints, GUIDs, big-endian number arrays) is **identical** across Frostbite 1.0 (BFBC1) and Frostbite 1.5 (BF1943 / BFBC2).
- **Class match:** `526 / 529` classes (**99.4%**) and `200,242 / 205,177` instances (**97.6%**) match `BFBC2Game.exe` verbatim!
- **The 3 absent classes:**
  1. `Audio.ValueRef` (4,931 instances): Frostbite 1.0 audio-node parameter link object. In Frostbite 1.5 (BFBC2), audio parameter references are flattened or routed through `SoundGraphData` / `AudioGraphParameter`. Must be handled in `dbxport` (either lowered to BFBC2 audio graph references or replaced with BFBC2 donor sound-graph templates while keeping converted BFBC1 `WaveAsset`s).
  2. `GameSharedResources.LevelReferencedAssetsData` (2 instances): Top-level asset reference list; BFBC2 uses `LevelData` / bundle manifests directly — safely droppable during `dbxport`.
  3. `GameSharedResources.RegroupOrderEntityData` (2 instances, **SP-only**): Singleplayer squad-regroup AI order; can be remapped to a BFBC2 `OrderEntityData` / `FollowOrderEntityData` equivalent during SP porting.
- **Confirmed preserved BFBC1 gameplay classes in `BFBC2Game.exe`:**
  - Destruction: `HealthStateData` (2,139), `MaterialRelationTerrainDestructionData` (42), `TreeHealthStateData` (33)
  - Support strikes & gadgets: `ArtilleryStrikeEntityData` (13), `ArtilleryStrikeFiringEffectsData` (1), `LaserDesignatorEffectsData` (1), `MortarStrikeFiringEffectsData` (1)
  - Gold Rush / awards: `ArmDisarmAwardEntityData` (2)
  - AI: `AIVehicleBehaviourData` (13), `OrderReadiness` (12), `OrderSettings` (1), `AIVehicleTypes` (1), `AISettingsData` (1)
- **Known field-level schema work (same class as BF1943 `dbxport`):**
  - `Mesh1p` / `Mesh3p` → `Meshes1p` / `Meshes3p` array wrapping;
  - `EIA*` → `Eia*` input-action enum renaming;
  - `BoneFakePhysicsData.BoneId` / `SoldierIKData` bone-index remapping from BFBC1 `ske01` order to BFBC2 `ske01` order;
  - `MeshAsset` new BFBC2 fields (`MemoryReportGroup`, `HighPriorityOccluderMesh`, `RadiosityMesh`, `RadiosityAlbedoTexture`);
  - Emitter atlas UV remapping and vehicle `InputMapping` assignment;
  - All of these are **already solved** in `bfbc2-tool-suite`'s `dbxport` (designed for BF1943 → BFBC2) and only require BFBC1-specific donor rules and `Audio.ValueRef` handling.

---

### 3.3 Deep Dive: Havok 4.6.1 → 5.5.0 Physics Porting

- **Observed format:** Every `HavokPhysicsData` (226/226 in `mp_beachhead_day1`, 203/203 in `sp_01_greenacres`) and `RagdollResource` (`ragdoll01.res`) embeds a standard big-endian **`Havok-4.6.1-r1`** binary packfile (`57 e0 e0 57 10 c0 c0 10`, file version `4`, layout `(4, 0, 0, 1)`).
- **Xenolith compatibility:** `xenolith/middleware/havok/src/port.rs` (`x360-havok::port`) was built specifically to restructure `Havok-4.6.1-r1` (Xbox 360) into `Havok-5.5.0-r1` (PC) — renaming `hk*` → `hkp*`, dropping `hkSpatialRigidBodyDeactivator`, expanding `hkpRigidBody` (inserting the 40-byte cached bounding volume and shifting motion fields +48 bytes), rewriting shape subpart w-lanes (`aabb_w`), and converting wrapper material run tables.
- **Empirical batch test (`mp_beachhead_day1`, all 226 `HavokPhysicsData`):**
  - `136 / 226` converted immediately with a single static-prop 5.5.0 template (`RigidModelGroupEntity_HavokAsset.res`).
  - `85 / 226` failed **solely** because that single template lacked `hkpListShape`, `hkpBoxShape`, `hkpSphereShape`, `hkpConvexTranslateShape`, or `hkpConvexTransformShape` — supplying a standard multi-shape BFBC2 vehicle/building template brings coverage to **`221 / 226` (97.8%)**.
  - `5 / 226` (2.2%) triggered a velocity/value sanity guard in `havokport` — trivial to inspect and whitelist/handle in `x360-havok::port`.
- **Note on `__types__`:** Unlike BF1943 (whose stripped Havok packfiles omitted `__types__`), BFBC1 packfiles retain `hkClass` / `hkClassMember` / `hkClassEnum` reflection strings, making any remaining 4.6.1 struct verification even easier!

---

### 3.4 Deep Dive: Graphics — Textures, Meshes, Shaders, Terrain & Destruction 1.0

1. **Textures (`XenonTexture` → PC `ITexture`):**
   - 92-byte BE header (`ver=3`, `type ∈ {0=2D, 1=Cube}`, `fmt ∈ {0, 1, 2, 3, 5, 9, 10, 18, 19}`), followed by 32×32 Xenos tiled payload.
   - `x360-xenos-texture` + `x360-frostbite::texture::convert` handles **100%** of level textures with zero code changes.
   - Exception: 12 font textures in `build_overlay-00.fbrb` are prefixed with a 64-byte `RES\x02XenonTexture...` wrapper (trivially stripped if ever needed; PC BFBC2 already ships PC fonts).
2. **Meshes (`MeshData`, `*MeshSet`, `SootMesh`, `OccluderMesh`):**
   - All four MeshSet kinds (`RigidMeshSet`, `SkinnedMeshSet`, `CompositeMeshSet`, `TreeMeshSet`) use version `42` (`0x2a`) and parse 100% cleanly (`403 / 403`).
   - `RigidMeshSet` and `SkinnedMeshSet` omit the per-LOD flag byte (`flag=False`, matching BF1943); `CompositeMeshSet` and `TreeMeshSet` include it (`flag=True`).
   - `SootMesh` uses version `18` (`0x12`) and converts 100% cleanly (`524 / 524`).
   - `MeshData` vertices are big-endian with Xbox 360 packed normals (`DEC3N` / `UBYTE4N`) — `x360-frostbite::meshconv` re-lays them into PC BFBC2 vertex layouts (half-floats, little-endian, triangle-strip unrolling).
3. **Shaders (`Dx9ShaderDatabase` v117 & Xenos Microcode):**
   - `Levels/MP_Beachhead_Day1/Shaders/Single.res` (11.0 MB) is version `117` (`0x75`, flag `0`), containing 803 vertex shaders, 2,758 pixel shaders, 8,577 programs, 53 vertex layouts, and 1,839 mesh-shader entries (420 meshes).
   - `bfbc2.exe shaderdb --dx 9 info` parses, validates ("checks: consistent"), and re-serializes it **byte-for-byte identically**.
   - Standalone `XenonVertexShader` (`102a1101`) and `XenonPixelShader` (`102a1100`) and embedded Xenos blobs are standard XDK containers handled by `x360-xenos-shader` (microcode disasm + DX10/11 HLSL translator, already proven on BF1943 soldiers/props in OPFOR BFBC2).
   - **Recommended strategy (matching Pacific War):** For standard materials (vehicles, weapons, buildings, props), clone matching BFBC2 PC shader entries via `shaderdb` and rebind BFBC1 textures; for BFBC1-unique materials (e.g., `MatMask` destruction shaders or unique character/terrain shaders), translate Xenos microcode to DX10/11 HLSL via `x360-xenos-shader`.
4. **Terrain & Water (`terrain-00.fbrb`):**
   - **Main tiles vs. sub-tiles:** In Frostbite 1.x, `Heightfield-000.res` is the **main tile** (`N = 1024` or `2048` 16-bit heights covering the playable combat area with a full multi-level LOD/physics quadtree tail), while `Heightfield-001.res`..`Heightfield-048.res` are **sub-tiles** (`N = 64`, `128`, or in BFBC1 also `256`) representing the surrounding out-of-bounds terrain skirt (distant mountains/horizon ridges) with a compact min/max quadtree (`4 * quadtree_nodes(N)` bytes).
   - `MP_BeachHead` main heightfield is `2048 × 2048` (`[-1024, 1024]` X/Z, `[0, 650]` Y) with the `0x2D`-byte Frostbite 1.0 / BF1943 header.
   - `TerrainMaterialMap` (1/1), `VisualTerrain` v49 (1/1), `VisualWater` v10 (1/1), and `WaterMesh` v1 (1/1) all convert **100% cleanly** via `x360-frostbite::terrain`.
   - **Exact binary match for BFBC1's `256×256` sub-tiles:** `mp_beachhead_day1` has 49 `TerrainHeightfield` tiles: 1 main (`2048`), 36 sub-tiles (`128`, all 37 OK), and **12 sub-tiles of size `256`** (`132,481` bytes each = `0x2D` (45) header + `2 × 256²` (131,072) heights + `4 × 341` (1,364) quadtree nodes — an **exact byte-for-byte match** to `sub_heightfield()`). Extending `xenolith/engines/frostbite/src/terrain.rs` from `if n == 64 || n == 128` to `if n == 64 || n == 128 || n == 256` converts **49/49 (100%)** directly with no need to regenerate terrain. *(Fallback: if `BFBC2Game.exe`'s runtime hardcodes sub-tile `N <= 128`, a 2× box/stride downsample from `256 → 128` + quadtree rebuild is ~20 lines of code.)*
5. **Destruction 1.0 (`MatMaskSkeleton` + `CompositeMeshSet`):**
   - BFBC1 implements micro-destruction (blowable walls, roofs, cover, fences, trees) using `CompositeMeshSet` + `GrannyModel` `MatMaskSkeleton` (e.g., `EUR_12x12_MatMaskSkeleton.res`) + `HealthStateData`, without BFBC2's Destruction 2.0 full-building collapse (`DestructionController`).
   - Because BFBC2's Frostbite 1.5 engine is a **strict superset** of Destruction 1.0 (BFBC2 still uses `CompositeMeshSet`, `MatMaskSkeleton`, `HealthStateData`, and `TreeHealthStateData`), BFBC1 buildings can be ported directly as Destruction 1.0 composite structures without needing to author Destruction 2.0 collapse states!

---

### 3.5 Deep Dive: Animation, Audio, UI, and AI Navigation

1. **Skeletons & Animations (`GrannyModel`, `GrannyAnimation`, `DeltaAnimation`, `AimAnimation`, `AnimTreeInfo`):**
   - `Characters/Skeletons/ske01.res` has **147 bones**, with **100% name match** (`147 / 147`) to BFBC2's `ske01` (same body, fingers, weapon `jntWpn_*`, kit `kitJoint*`, ragdoll `PhysJnt_*`, facial `FJ_*`, and `cameraBase`/`cameraJoint` bones). Only the array ordering differs (`same_index=8`), which `x360-granny::convert::to_pc(data, Some(&bone_map))` and `x360-frostbite::aimanim::renumber` handle automatically.
   - **Compiled `AnimTreeInfo` (`.res`, v6):** Like BF1943, these are runtime pointer dumps and cannot be endian-swapped directly. Porting follows OPFOR's proven BF1943 recipe: clone the closest BFBC2 PC weapon/vehicle `AnimTreeInfo` `.res`, swap the `AnimationAsset` slots in the DBX tree with converted BFBC1 Granny animations, and patch slot durations/IK flags.
2. **Audio (`Wave`, `ImpulseResponse`, `streaming_sounds-00.fbrb`):**
   - BFBC1 `Wave` uses the **exact BF1943 header** (`f32` BE sample rate at `0x00`: `44100.0`, `48000.0`, `11025.0`, followed by `w04`, `channels`, `total`, `loop_start`, `loop_end`, `flags_id`, and 3 segments of SNR/XMA2).
   - `bfbc2.exe audio bf1943` (backed by `x360-xma` + `x360-frostbite::wavport`) already converts BFBC1 `Wave` resources to PC EA-XAS cleanly.
   - Streamed VO/music (`vo/en-00.fbrb` has 6,570 52-byte header-only `Wave` entries referencing `streaming_sounds-00.fbrb`, 1.39 GB) require resolving stream offsets from `streaming_sounds-00.fbrb` during conversion (`--stream` flag in `audio.py` / `wavport.rs`).
3. **UI (`SwfMovie` / EA APT):**
   - All HUD and menu movies (`hud_root.res`, `hud_crosshair.res`, `hud_popups.res`, `igm_mp.res`, `mainmenu-00.fbrb`) are EA `BIGF` archives containing `.apt`, `.const`, `.geo`, backed by 92-byte `XenonTexture` atlases (`atlas0.res`) and `atlas_meta.dbx`.
   - `bfbc2.exe apt info` decodes them natively. Rather than porting BFBC1's entire Xbox 360 main menu, OPFOR's modular approach grafts only needed HUD elements (e.g., Gold Crate icons, 5th-kit icon, BFBC1 crosshairs/minimap art, menu background/logo frame) into OPFOR's PC APT menus using `aptgraft`.
4. **AI Navigation (`pathdata.hpd`):**
   - Disc contains 13 `.hpd` files across the 7 SP missions (none for MP, as BFBC1 MP had no bots).
   - Header starts with `66 66 a6 3f` (`1.3f` LE), an earlier Kynapse version rejected by `bfbc2.exe hpdtool`.
   - **Solution:** Do **not** write a Kynapse 1.3 → BFBC2 `.hpd` converter. Use `bfbc2-tool-suite`'s **BC2 NavKit** (`bfbc2.exe navkit`) to generate BFBC2-native `pathdata.hpd` + `PathdataSectorOffsets` directly from the ported BFBC1 level collision meshes — this also immediately enables **offline MP bots** on all 8 BFBC1 Gold Rush maps using OPFOR's `bfbc2-stockmp-ai` layer!

---

## 4. Gameplay & Feature Delta Analysis (BFBC1 vs. BFBC2 PC)

| Gameplay System | BFBC1 (Frostbite 1.0) | BFBC2 PC (Frostbite 1.5) | Porting / Modularization Strategy |
|---|---|---|---|
| **MP Game Mode** | **Gold Rush** (8 launch maps: Oasis, Harvest Day, End of the Line, Over and Out, Valley Run, Ascension, Final Ignition, Deconstruction — mapped to `mp_{beachhead,harbour,ignition,monastery}_day{1,2}`) | **Rush** (internally `gamemodes/goldrush`!) | **Direct fit.** BFBC2's Rush mode *is* Gold Rush internally. Port BFBC1 Gold Crate models/destruction/arm-disarm logic onto `gamemodes/goldrush`. (Conquest can be added via `mapexport` / custom flag layouts.) |
| **MP Classes / Kits** | **5 kits:** Assault, Demolition, Recon, Specialist, Support | **4 kits:** Assault, Engineer, Medic, Recon | **Option A (Recommended Phase 1):** 4 kits with Specialist/Demolition merged or selectable via weapon loadout (zero UI breakage). **Option B (Full Parity):** 5-kit selector via APT `spawn` menu graft + `dinput8.dll` kit-index hook. |
| **Health & Healing** | **No health regen**; Assault carries **LIFE-2 Auto-Injector**; Support throws Medkit | Auto health regen after delay; Medic throws Medkit | Disable soldier regen in BFBC1 `SoldierEntityData` (`RegenerationRate = 0`); port `autoinjector-00.fbrb` as a self-heal gadget (or DLL hook on fire to restore health). |
| **Artillery & Laser Designator** | Recon **Laser Designator** (guides missile); Support **Mortar Strike**; map **Artillery** | Recon **Mortar Strike**; `ArtilleryStrikeEntityData` & `LaserDesignatorEffectsData` still in `BFBC2Game.exe`! | Reuse BFBC2 Mortar Strike for Support; test/wire `LaserDesignator` & `ArtilleryStrikeEntityData` (already present in TypeInfo; fallback: UAV/guided-missile entity). |
| **Vehicles** | M1A2, T-90, Black Eagle, M3A3 Bradley, BMD-3, 2T Stalker, BMD-3 AA, Vodnik, Cobra 4WD, HMMWV, CAV, M939, Golf Cart, Mi-28, AH-64, Ka-52, Black Hawk, Mi-24, Patrol Boat, Mark V | Shares **~70%** of these vehicles (M1A2, T-90, M3A3, BMD-3, Vodnik, HMMWV, CAV, Mi-28, AH-64, Black Hawk, Mi-24, PBR, Mark V via Onslaught!) | **Massive shortcut:** Reuse PC BFBC2 vehicles where identical (re-skinning/tuning as needed), and port BFBC1-exclusive vehicles (**Black Eagle, 2T Stalker, Cobra 4WD, M939 truck, Golf Cart, Ka-52**) through the proven `xenolith` + `havokport` + `meshport` + `dbxport` pipeline! |
| **Weapons (72 bundles)** | XM8, AEK-971, AN-94, F2000, M16A2, AUG, HK416, SCAR-L, 9A-91, AKS-74U, UZI, PP-2000, UMP, M60, MG3, MG36, PKM, QJY-88, Minimi, M24, SV98, GOL, M95, QBU-88, VSS, SVU, 870, SPAS-12, SPAS-15, USAS-12, Neostead, Saiga, TOZ-194, M9, MP-443, MP-412, M136, RPG-7, Carl Gustaf, Tracer Dart, C4, AT Mine, Power Tool, Auto-Injector, Laser Designator | Shares **~85%** of BFBC1's arsenal natively on PC! | **Massive shortcut:** Reuse BFBC2 PC weapons where identical (applying BFBC1 firing/ballistics/sound DBX tuning), and port BFBC1-exclusive weapons/gadgets (**SPAS-15, QJY-88, Auto-Injector, Laser Designator, BFBC1 iron-sight/model variants**) via `bfbc1_weapons`! |
| **Singleplayer Campaign** | 7 missions (`sp_01_greenacres` → `sp_08_ghost_town`), 85 cutscene bundles, 30 gold bars, 29 weapon collectibles | 13 SP missions with same Frostbite sequence/cutscene/AI framework | **Phase 3 (after MP):** Regenerate `.hpd` via NavKit, port SP levels + cutscene bundles, remap `RegroupOrderEntityData` (2 instances), wire campaign mission launcher in OPFOR menu/DLL. |

---

## 5. Modular Integration Architecture for `project-opfor-bfbc2`

`project-opfor-bfbc2` already has a battle-tested modular client architecture built for **Pacific War (BF1943)**. Adding **Battlefield: Bad Company 1** as a fourth selectable mode (`BFBC2`, `Vietnam`, `Pacific War`, **`Bad Company 1`**) fits cleanly with minimal invasive changes:

### 5.1 Client DLL (`src/dll/`)

1. **Generalize `gamemode_rules.h` & `gamemode.cpp`:**
   - Currently `g_pacific` is a `bool` riding on engine mode `1` (`VIETNAM`) with `kModPacific = 3` (`"BFBC2143"`).
   - Replace `bool g_pacific` with `enum class SubMode { None, Pacific, Bfbc1 };` (mode ID `4` or DICE's unused slot `2` = `"BFBC2Beach"` repurposed, or a clean 8-char label `"BFBC2BC1"` — **8 characters**, matching `sizeof(kLabelVietnam)` so `kNamLabelPushes` at `0x0075FDB7` works without changing instruction length!).
   - Persist in `profile.ini` under `[gamemode] submode=none|pacific|bfbc1` (keeping legacy `pacific=1` fallback).
   - Route `MatchmakingModID = BFBC1` in `server_browser.cpp` (`0x9421F0` `multiplayerMaps` hook) so:
     - **Bad Company 1** mode lists only `BFBC1` maps (and optionally SP missions);
     - **BFBC2**, **Vietnam**, and **Pacific War** lists remain completely isolated and untouched.
   - Route `MenuConfigName` (`bc1_menuConfig` for BFBC1 main-menu music), `GameTipsFor` (`Menu/GameTips/bc1_GameTips`), and `AwardSting` (BFBC1 award/rank stings) using the exact same verified marker-checked hooks already in `gamemode.cpp`.
2. **Optional BFBC1 Gameplay Hooks (gated on `MapContext::Bfbc1`):**
   - Auto-Injector heal hook (if not purely data-driven via `Medkit` self-heal radius);
   - 5th-kit selector / spawn-screen hook (if Option B is chosen for full 5-kit parity);
   - Offline local stats / Gold Bar & Weapon Collectible tracking in `persistence.cpp` (isolated section in `stats.txt` / `profile.ini`).

### 5.2 Mod Manager & Install Ledger (`game/opfor/ledger` & `bfbc2 mods`)

- Register **`bfbc1`** and **`bfbc1-menus`** as first-class mods in `bfbc2 mods` (alongside `ww2`, `pacific-menus`, `vietnam`, `onslaught`, `mapedit`, `base`).
- Every write into `game\` goes through `bc2-install` (`bfbc2 install`) and the atomic, journalled **`game\opfor\ledger`**, so users can run:
  - `bfbc2 mods disable bfbc1` / `bfbc2 mods enable bfbc1` — instant byte-for-byte toggle without rebuilding or disturbing BFBC2, Vietnam, Onslaught, or Pacific War!
- **Copyright / Distribution Rule (matching OPFOR's BF1943 & Onslaught policy):** Zero EA/DICE assets are shipped or committed. All BFBC1 assets are extracted and converted locally from the user's own Xbox 360 ISO via `x360-containers::xiso` into `work\bfbc1\` and installed into `game\`.

### 5.3 Build & Conversion Pipeline (`src/tools/bfbc1/` + `xenolith`)

Mirroring `src/tools/ww2/rebuild_all.py`:
1. **`xenolith` Enhancements (small, targeted):**
   - `engines/frostbite/src/terrain.rs`: add **256×256** sub-terrain `TerrainHeightfield` tile support (12/49 tiles in `mp_beachhead_day1`).
   - `middleware/havok/src/port.rs`: inspect and resolve the **5/226** `Havok-4.6.1-r1` edge-case packfiles; expose a multi-shape 5.5.0 template bundle.
   - `engines/frostbite/src/texture.rs`: optional `RES\x02XenonTexture` 64-byte prefix strip (if font textures are ever imported).
2. **`bfbc2-tool-suite` Enhancements:**
   - `dbxport`: add BFBC1 donor table and `Audio.ValueRef` lowering/stripping pass (4,931 instances); add `LevelReferencedAssetsData` drop and `RegroupOrderEntityData` remap.
   - `bfbc1import`: thin ISO-reading adapter over `x360-containers::xiso` (analogous to `bf1943import.py` over STFS).
3. **OPFOR `src/tools/bfbc1/` Pipeline:**
   - Stage 1: Extract & inventory user's BFBC1 ISO → `work/bfbc1/extracted/`.
   - Stage 2: Convert shared assets (`bfbc1_common`: soldiers, `ske01`, BFBC1-exclusive weapons/vehicles/gadgets, shared props, audio waves) via `xenolith` (`texture`, `meshconv`, `havok::port`, `granny::to_pc`, `aimanim::to_pc`, `wavport`).
   - Stage 3: Convert level bundles (`mp_beachhead_day1` first as vertical slice — *Oasis*!) including terrain (`terrain-00.fbrb`), Destruction 1.0 `CompositeMeshSet` + `MatMaskSkeleton`, DBX (`dbxport`), shaders (`shaderdb` + `x360-xenos-shader`), and NavKit `pathdata.hpd` for offline bots.
   - Stage 4: Register in `package.mft`, `bundleManifest`, `startup-00.fbrb` (`MatchmakingModID = BFBC1`), and `maps.ini` via `bfbc2 install` + ledger.

### 5.4 Modular 4-Mode APT Hub Architecture (Expanded Client Vision)

Rather than forcing BFBC1 and BF1943 inside BFBC2/Vietnam's `main_nav` and 4-kit HUD, OPFOR BFBC2 can adopt a **top-level 4-Mode APT Hub**:

- **Hub Screen (4 Mode Tiles):** Clicking **BFBC1**, **BFBC2**, **BF1943**, or **Vietnam** transitions into that title's own menu experience. BFBC2 and Vietnam remain stock except their side mode-switch tab is replaced by a styled **"Back to Hub"** button matching each game's design language.
- **Faithful Per-Game UI for BFBC1 & BF1943:** Because all four games run on the **same EA APT (`BIGF` `.apt`/`.const`/`.geo`) UI runtime**, BFBC1 and BF1943 can run their own original menus, HUDs, minimaps, movies, fonts, and menu sounds/music — naturally unlocking BFBC1's **5-kit deploy UI** and **Singleplayer Campaign menu**.
- **Required Engineering Pieces:**
  1. **Xbox 360 BE → PC LE APT Converter:** Extend `bfbc2-console-readers/apt.py` (currently read-only) to byte-swap `.apt`, `.const`, and `.geo` (32-bit fields, floats, and 4-byte-aligned AVM1 immediates) into PC little-endian `SwfMovie` bundles, plus KB+M prompt swaps.
  2. **Per-Mode `FSCommand` & `extern.*` DLL Bridge:** Extend OPFOR's existing `0x76EC30` (extern getter) and `0x77D866` (`FSCommand` dispatcher) hooks in `src/dll/` to translate BFBC1/BF1943 menu commands and extern queries into OPFOR's offline server browser, campaign launcher, profile/stats, and settings.
  3. **5-Kit Engine Verification:** Confirm via Ghidra/DLL whether `BFBC2Game.exe`'s server/client kit-selection structs accept kit index `4` natively or require a small bounds patch alongside BFBC1's 5-kit APT deploy screen.
  4. **Normalized Controls & Native Controller Support:** Standardize `InputAction` mappings across all 4 modes and complete DICE-intended gamepad support (building on OPFOR's existing `CONTROLLER_PLAN.md`, `padaimer.cpp`, and `prompts.cpp` for automatic KB+M ↔ controller prompt switching).

### 5.5 BF1943 Pipeline Fixes vs. Remaining BFBC1-Specific Adapters

Fixing the audited BF1943 pipeline defects (`dbxport` Stage 1 rewrite: `BoneId` remapping, global GUID resolver, strict schema gate, `TEXT` empty arrays; `havokport` `w`-lane fixes + multi-shape 5.5.0 template) eliminates ~85–90% of systemic porting bugs, but **five BFBC1-specific adapters are still required**:
1. `Audio.ValueRef` lowering/donor pass (4,931 instances; already absent in BF1943).
2. `256×256` `TerrainHeightfield` sub-tile support in `xenolith/engines/frostbite/src/terrain.rs`.
3. Resolution of the 5/226 `Havok-4.6.1-r1` edge-case packfiles in `mp_beachhead_day1`.
4. XDVDFS ISO extraction (`x360-containers::xiso`) + shared-asset deduplication into `bfbc1_common` + `RES\x02` prefix stripping on font/Bink resources.
5. BFBC1 gameplay/campaign specifics (5 kits, Auto-Injector/no-regen, Laser Designator/Artillery, Kynapse `1.3f` `.hpd` regeneration via NavKit, `RegroupOrderEntityData`, and 85 SP cutscene bundles).

---

## 6. Recommended Phased Roadmap

1. **Phase 0 — Toolchain Prerequisites (1–2 days):**
   - Add `256×256` sub-tile support in `xenolith/engines/frostbite/src/terrain.rs`.
   - Resolve the 5/226 Havok 4.6.1 edge cases in `xenolith/middleware/havok/src/port.rs`.
   - Implement `Audio.ValueRef` lowering in `dbxport`.
   - Generalize `project-opfor-bfbc2/src/dll/gamemode.{h,cpp}` from `bool g_pacific` to `SubMode { None, Pacific, Bfbc1 }` with label `"BFBC2BC1"`.
2. **Phase 1 — Vertical Slice: 1 Multiplayer Map (`mp_beachhead_day1` / *Oasis*) + Core Arsenal:**
   - Port *Oasis* (`level-00` + `terrain-00` + `ui/multiplayer-00` + `vo/en-00`), reuse shared PC BFBC2 weapons/vehicles where identical, port BFBC1-exclusive assets, generate NavKit `pathdata.hpd` for offline Gold Rush bots, and verify in-game load, Destruction 1.0, shaders, and audio.
3. **Phase 2 — Full Launch Multiplayer (All 8 Gold Rush Maps, Exclusive Vehicles/Weapons, Menus):**
   - Port remaining 7 launch MP maps (`mp_beachhead_day2`, `mp_harbour_day{1,2}`, `mp_ignition_day{1,2}`, `mp_monastery_day{1,2}`), BFBC1-exclusive vehicles (Black Eagle, 2T Stalker, Cobra 4WD, Golf Cart, Ka-52), Auto-Injector & Laser Designator, BFBC1 menu art/music (`bfbc1-menus`), and optional 5-kit UI.
4. **Phase 3 — Singleplayer Campaign (7 Missions, `sp_01` → `sp_08`):**
   - Regenerate infantry & vehicle `pathdata.hpd` via BC2 NavKit for all 7 SP maps; port 85 on-demand cutscene bundles; remap `RegroupOrderEntityData`; test mission progression, checkpoints, dialogue/lip-sync, and collectibles (30 gold bars, 29 weapons).

---

## 7. Risk Register

| Risk | Severity | Likelihood | Mitigation |
|---|---|---|---|
| **`Audio.ValueRef` DBX audio graph differences** | Medium | High | 4,931 instances in MP+SP; lower to BFBC2 `SoundGraphData` or bind converted BFBC1 `WaveAsset`s onto BFBC2 donor sound graphs (same pattern as Pacific War vehicle/weapon sounds). |
| **Destruction 1.0 `MatMaskSkeleton` / `CompositeMeshSet` shader & DBX edge cases** | Medium | Medium | Test on 1 building in *Oasis* first; BFBC2 still natively supports `CompositeMeshSet` + `MatMaskSkeleton` + `HealthStateData`; translate any BFBC1-only MatMask Xenos shader via `x360-xenos-shader`. |
| **5-kit UI vs. BFBC2's 4-kit deploy screen** | Low–Medium | High | Ship Phase 1 with 4 kits (merging Specialist/Demolition weapons cleanly), then add 5th-kit APT graft + DLL hook in Phase 2. |
| **SP Kynapse `.hpd` incompatibility & scripted sequences** | Medium–High | High | Regenerate `.hpd` with BC2 NavKit (already 98.2% DICE parity on BFBC2's 13 SP missions); defer SP to Phase 3 after MP vertical slice is proven. |
| **Shader permutations (DX9 vs. DX10/11)** | Medium | Medium | Reuse OPFOR's Pacific War shader strategy: clone BFBC2 PC shader entries for common materials and translate BFBC1-only Xenos shaders to DX10/11 HLSL via `x360-xenos-shader`. |
