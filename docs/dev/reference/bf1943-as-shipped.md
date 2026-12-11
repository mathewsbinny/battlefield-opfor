# Battlefield 1943 (XBLA, Xbox 360) — Deep System & Software Specification and BFBC2 Port Gap Analysis

> Origin: project-opfor-bfbc (not a git repository; the only copy): `BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md`, sha256 6a71ccf89f43..., copied in round KB0 (2026-11-27); absolute paths rewritten to the placeholders in `docs/README.md`, the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. Its BF1943 description (sections 2 to 4) holds. Stale: the target client is
> battlefield-opfor's host, not project-opfor-bfbc2's `dinput8.dll` (K10); its port-status counts (147 items) and
> gap table describe project-opfor-bfbc2's Pacific War on 2026-11-24, not battlefield-opfor's install (CA0 found
> that install newer, with Dx9 translations; K1). Still true: gap G1, no path data and no bots on any BF1943 map
> (the installed `modules/bf1943` has no `ai` folder, 2026-11-28; K14). Its height-field header `0x2D` is right for
> BFBC1 / BF1943's standard tiles; BFBC1 also has compact `0x29` headers (K6). Current truth:
> [../../eras/bf1943-pacific-war.md](../../eras/bf1943-pacific-war.md).

> **KB3 (2026-11-28):** pointers brought to tonight's state. Its gap list G1-G22 is being split into cards and the
> umbrella dropped (review decision BFBC-G). The air raid becomes a battlefield-opfor host round on the rehosted
> engine's entity factory (BFBC-M4) for BF1943's entity classes (AIRRAID); the DLL-side Pacific systems (repair, gear,
> LCVP, VO) move to bfo's HK2 / AIRRAID scope (PAC-SYSTEMS); hk1's HK1a-7 (**pending**) puts fault guards on the
> host's WW2 handlers. Shaders: the hand-held weapons keep their donors as the in-game default, with Dx9 / Dx10 / Dx11
> translations as switchable output (K26, the user, 2026-11-28; under SC1). Still true: no BF1943 bots (G1; WW2-NAV on
> hold, rescoped to bfo and the suite NavKit's WW2 mode). BF1943 loads its own HUD config and icon set on bfo-fix4
> (4f4a663, **pending**; defect B13). Current truth:
> [../../eras/bf1943-pacific-war.md](../../eras/bf1943-pacific-war.md),
> [../../issues/README.md](../../issues/README.md).

**Document version:** 1.0 (Binary-Verified Engineering Specification & Port Gap Audit)  
**Date:** 2026-11-24  
**Source artifact:** `<bf1943-install>\945CD965D6B2B2584A9C06CE16F38A075A6D390558` (verified extraction: `<projects>\operation-rising-sun\work\extracted`)  
**Target client:** `<opfor>` (Project OPFOR BFBC2 — PC Frostbite 1.5, build 795745, "Pacific War" mode)  
**Conversion stack:** `<xenolith>` & `<suite>`  
**Companion documents:** [BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](../../research/bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) and OPFOR's [PACIFIC_GAP_ANALYSIS.md](../../research/opfor/PACIFIC_GAP_ANALYSIS.md)

---

## 1. Executive Summary

**Battlefield 1943** (July 2009, Xbox Live Arcade) sits squarely between **Battlefield: Bad Company 1** (June 2008, Frostbite 1.0) and **Battlefield: Bad Company 2** (March 2010, Frostbite 1.5). Direct binary inspection of all **85 FbRB bundles** (`9,211` DBX partitions, `228,439` instances, `469` Havok packfiles, `1,510` textures, `12,826` audio waves, `69` APT UI movies) confirms:

- **Format & Schema Continuity:** BF1943 shares BFBC1's **Havok 4.6.1-r1**, **Dx9ShaderDatabase v117**, **TerrainHeightfield `0x2D` header**, **MeshSet v42**, **SootMesh v18**, and **BF1943 `Wave` header**, while already adopting Frostbite 1.5's **shared-common bundle split** (`levels-common-00.fbrb`) and **post-`Audio.ValueRef` audio graph** (0 `Audio.ValueRef` instances vs. BFBC1's 4,931).
- **DBX Class Match vs. `BFBC2Game.exe`:** **`497 / 515` classes (96.5%)** and **`227,286 / 228,439` instances (99.5%)** exist verbatim in `BFBC2Game.exe`. The **18 missing classes** are the exact root cause of every custom DLL hook and remaining gap in OPFOR's Pacific War port (`TeamVehicleProjectileEntityData`, `AirRaidEffectsData`, `ScorePartComponentData`, `RepairStationEntityData`, `DmzEntityData`, `LandingGearEntryComponentData`, `CarHornComponentData`, `HotZoneEntityData`, `AwardGrid*`, etc.).
- **Current OPFOR BFBC2 Port Status (147 tracked items):** **85 Ported**, **26 Stand-in**, **19 Partial**, **6 Missing**, **11 N/A**. Core asset conversion (maps, terrain, sky, textures, meshes, soldiers, vehicles, weapons, audio, DX10/11 shaders) is **~90% complete**; the remaining high-impact gaps are **AI/bots + NavKit pathdata (`G1`)**, **fixed-wing/vehicle AI (`G2`)**, **Air Raid merge & Guadalcanal/Iwo Jima bunkers (`G3`)**, **BF1943 career/awards (`G15`)**, **DX9 shader port (`G22`, deferred)**, and **human in-game QA verification** of recently built features.

---

## 2. Build, Container, and Platform Identity

| Property | Measured Value |
|---|---|
| **Container** | Xbox 360 **STFS (`LIVE`)** package (`ContentType = 0x000D0000`, Xbox Live Arcade) |
| **Package size** | `586,448,896` bytes (~559.3 MB) |
| **Title ID / Media ID** | `0x5841097E` / `0x588DC151` (Version/Base: `262 / 262`) |
| **Display name** | `Battlefield 1943` |
| **Extracted payload** | 90 files (`582,754,796` bytes): 85 `.fbrb`, 1 `default.xex`, 1 `config.zz`, 2 `.png`, 1 `.xml` |
| **Executable** | `default.xex` (`4,800,512` bytes, XEX2; original PE `Frost.Game_Xenon_Retail.exe`) |
| **Linked XDK libraries** | `XNET`, `XONLINE`, `XGRAPHC`, `XMP`, `LIBCPMT`, `XAPILIB`, `XBOXKRNL`, `XAUD`, `D3DX9`, `D3D9LTCG` |
| **Network identity** | Version `RETAIL429432`, Protocol `54`, Title ID `7`, Client/Server ports `1001`/`1003`, Max ghosts `8192`, Max clients `24` |
| **Concurrency** | Xenon job threads `1, 2, 3, 5` enabled; `0, 4` disabled (identical to BFBC1) |
| **Levels shipped (5)** | `wake_island_s` (Conquest), `guadal_canal` (Conquest), `iwo_jima_s` (Conquest), `coral_sea` (Air Superiority), `tutorial` (SP training) |
| **Factions & Kits** | US Marines vs. Imperial Navy (`ru` internally); 3 kits/side (Rifleman, Infantry, Scout), 22 handheld weapons, 10 vehicles + carriers/bunkers |

---

## 3. Engine & Middleware Comparison Across the Frostbite 1.x Trilogy

| Layer / Format | BFBC1 (June 2008, Frostbite 1.0) | BF1943 (July 2009, Frostbite 1.0+/1.5-early) | BFBC2 (March 2010, Frostbite 1.5 PC) |
|---|---|---|---|
| **Container** | XGD2 / XDVDFS ISO (7.84 GB, 258 `.fbrb`) | STFS `LIVE` XBLA (559 MB, 85 `.fbrb`) | Loose Win32 `.fbrb` + `package.mft` |
| **Bundle Topology** | Self-contained per level (~136 MB each) | **Hybrid common split** (`levels-common-00.fbrb` + per-level `reduced-level-00.fbrb`) | Full common split (`mp_common` / `sp_common` + per-level `level-00.fbrb`) |
| **FbRB Index** | v2, 24-byte stride | v2, 24-byte stride | v2, 24-byte stride |
| **DBX Binary** | `{binary}` BE; 526/529 classes in BC2 (99.4%); has `Audio.ValueRef` (4,931) | `{binary}` BE; **497/515 classes in BC2 (96.5% / 99.5% insts)**; `Audio.ValueRef` already removed | `{binary}` LE; adds `Hardcore*`, `Radiosity*`, `Specializations`, `DestructibleLocalPathfindingParts` |
| **Network Protocol** | Protocol `52` (`V0.53.312850`), TitleId `4`, 24p | Protocol `54` (`RETAIL429432`), TitleId `7`, 24p | PC Frostbite 1.5 Plasma/Theater, 32p |
| **Havok Physics** | **`Havok-4.6.1-r1`** (v4, BE, `__types__` present) | **`Havok-4.6.1-r1`** (v4, BE, 469 packfiles) | **`Havok-5.5.0-r1`** (v5, LE, `hkp*` rename, +40B AABB cache in `hkpRigidBody`) |
| **RAD Granny 2** | DICE v10 wrapper; `ske01` = 147 bones (**0.0 mm** delta vs BC2) | DICE v10 wrapper; `ske01` = 147 bones (**142/147 within 1 mm**; 5 face bones differ 2.9–3.16 cm vs BC2; 0 parent diffs) | DICE v10 wrapper (LE); `ske01` = 147 bones |
| **Shaders** | `Dx9ShaderDatabase` **v117** (Xenos) + `IrradianceVolume` | `Dx9ShaderDatabase` **v117** (7 files, Xenos) + `IrradianceVolume` (5) | `Dx9/10/11ShaderDatabase` **v120** + `RadiosityMesh`/`RadiosityAlbedoTexture` |
| **Textures** | 92-byte BE v3 `XenonTexture`; formats `{0,1,2,3,5,9,10,18,19}` | 92-byte BE v3 `XenonTexture` (1,510); adds **`13` (`Rgba16f`, ×6)** & **`20` (`Bc5`, ×17)** | 92-byte LE v3 `ITexture` (linear) |
| **MeshSets & Soot** | Rigid/Skinned/Composite/Tree **v42**; Soot **v18** | Rigid (383)/Skinned (64)/Composite (151)/Tree (17) **v42**; Soot (1,035) **v18** | Same v42 (`RigidMeshSet` adds flag byte) / Soot v18 |
| **Terrain Heightfield** | `0x2D` header; `2048` main + `128` & **`256`** sub-tiles | `0x2D` header; `2048` main (5) + `128` sub-tiles (24) — **no 256 sub-tiles** | `0x31` header (+4 bytes); `1024`/`2048` main + `128` sub-tiles |
| **Audio (`Wave`)** | `f32` BE rate @ `0x00` + SNR/XMA2 | `f32` BE rate @ `0x00` + SNR/XMA2 (12,826 waves; 96.7% at 48 kHz) | `flags_id` LE @ `0x00` + SPS/EA-XAS v1 |
| **UI (`SwfMovie`)** | EA APT `BIGF` (`.apt`/`.const`/`.geo`) BE | EA APT `BIGF` (69 movies) BE + `UIAnimatedTextureData*` | EA APT `BIGF` LE |
| **AI Navigation** | Kynapse `1.3f` LE `.hpd` (13 SP files) | **None** (0 `.hpd` files; MP-only + scripted tutorial) | Kynapse `Kynogon` `.hpd` + `PathdataSectorOffsets` |

---

## 4. Complete BF1943 Asset & DBX Schema Audit

### 4.1 Full 85-Bundle Resource Inventory (Excluding `streaming_sounds-00.fbrb`)

- **Total DBX partitions:** `9,211` (100% parsed cleanly by `bfbc2core.dbx`), `228,439` instances, `515` unique classes.
- **Bulk resources:** `Wave` (12,826), `XenonTexture` (1,510), `MeshData` (1,209), `SootMesh` (1,035), `GrannyAnimation` (787), `HavokPhysicsData` (468), `RigidMeshSet` (383), `CompositeMeshSet` (151), `AnimTreeInfo` (121), `DeltaAnimation` (118), `XenonPixelShader` (99), `SwfMovie` (69), `SkinnedMeshSet` (64), `AimAnimation` (47), `OccluderMesh` (38), `GrannyModel` (31), `TerrainHeightfield` (29), `TreeMeshSet` (17), `XenonVertexShader` (12), `Dx9ShaderDatabase` (7), `Terrain`/`TerrainMaterialMap`/`VisualWater`/`VisualTerrain`/`WaterMesh`/`IrradianceVolume` (5 each), `ImpulseResponse` (2), `RagdollResource` (1), `WeatherSystem` (1).

### 4.2 All 18 BF1943-Only DBX Classes (Absent from `BFBC2Game.exe`)

| Class | Instances | Role in BF1943 | Status in OPFOR BFBC2 Port |
|---|---:|---|---|
| `UI.UIAnimatedTextureDataInfo` | 480 | Animated HUD/menu texture sprites | Dropped / replaced by BFBC2 HUD |
| `UI.UIAnimatedTextureDataGroup` | 309 | Groups for animated UI textures | Dropped / replaced by BFBC2 HUD |
| `GameSharedResources.AwardGridNode` | 266 | Postcard / stamp award progression tree | **GAP (`G15`)** — planned DLL career/award engine |
| `GameSharedResources.RepairStationEntityData` | 22 | Carrier/airfield vehicle repair zones | **Bridged (`S5`)** via `DamageAreaTriggerEntityData` (negative rate) + DLL `repair.cpp` |
| `GameSharedResources.CarHornComponentData` | 19 | Vehicle horn component (hold-to-honk) | **Bridged (`V1/V3/V4/V7`)** via M151 horn weapon + DLL `horn.cpp` (fire-once vs hold) |
| `GameSharedResources.DmzEntityData` | 14 | Uncapturable base DMZ polygons | **Bridged (`M6/S8`)** via per-team combat-area cutouts (`TEAM_AREAS`) |
| `GameSharedResources.AirRaidEffectsData` | 6 | Bomber siren / air-raid effects | **GAP (`G3`)** — implemented on unmerged `ww2/air-raid` branch |
| `GameSharedResources.ScorePartComponentData` | 6 | Per-part vehicle scoring (shooting down raid bombers) | **GAP (`G3`/`V16`)** — registered by DLL on unmerged `ww2/air-raid` branch |
| `GameSharedResources.LevelReferencedAssetsData` | 5 | Level asset manifest | Safely dropped (BFBC2 uses `package.mft` / `LevelData`) |
| `GameSharedResources.HotZoneEntityData` | 5 | Dynamic action/hot-zone region | N/A for HUD; outlines preserved in `hotzones.json` for bots (`M7`) |
| `GameSharedResources.LiveSessionEntityData` | 4 | Xbox Live session controller | N/A (offline client) |
| `GameSharedResources.TrialValidatorEntityData` | 4 | XBLA 30-minute trial timer | N/A |
| `GameSharedResources.TeamVehicleProjectileEntityData` | 4 | Air-raid bunker firing 3 controllable bombers as a projectile | **GAP (`G3`)** — registered & run by DLL on unmerged `ww2/air-raid` branch |
| `GameSharedResources.SplashFlow` | 2 | XBLA splash screen sequence | N/A |
| `GameSharedResources.LandingGearEntryComponentData` | 2 | Retractable fighter landing gear (height/pitch/roll gated) | **Bridged (`S11`)** via `EiaDynamicGadget2` + DLL `gear.cpp` (built, awaiting human test) |
| `GameSharedResources.HudVehicleTrackerData` | 2 | Air-raid / vehicle HUD tracker | Partial (bomber/bunker minimap frames on `ww2/air-raid` branch) |
| `GameSharedResources.InputCurveData` | 2 | Console stick response curve | Replaced by OPFOR's `opfor_console_aimer.ini` |
| `GameSharedResources.AwardGridAsset` | 1 | Root container for BF1943 award grid | **GAP (`G15`)** |

### 4.3 Side-by-Side DBX Field-Level Schema Diff (BF1943 vs. BFBC2 PC)

| DBX Class | BF1943 Fields | BFBC2 Fields | Shared | Removed in BFBC2 | Added in BFBC2 |
|---|---:|---:|---:|---|---|
| **`RigidMeshAsset`** | 34 | 39 | 34 (100%) | *(none)* | `HighPriorityOccluderMesh`, `MemoryReportGroup`, `RadiosityAlbedoTexture`, `RadiosityMesh`, `UndergrowthShadowEnable` |
| **`CompositeMeshAsset`** | 37 | 41 | 37 (100%) | *(none)* | `HighPriorityOccluderMesh`, `MemoryReportGroup`, `RadiosityAlbedoTexture`, `RadiosityMesh` |
| **`SoldierWeaponData`** | 22 | 28 | 22 (100%) | *(none)* | `AltDeployId`, `LoadOnDemand`, `MeshShaderSetNumberOverride`, `SpecializationWeapons`, `Specializations`, `SwitchToPreviousWeaponAfterFire` |
| **`FiringFunctionData`** | 21 | 17 | 16 (76%) | `AmmoCrateReloadDelay`, `AttackOnWeaponSwitch`, `AutoFireDelay`, `AutoFireOnActivetWeapon`, `SwitchToPreviousWeapon` | `ProjectileFireSound` |
| **`VehicleEntityData`** | 57 | 57 | 48 (84%) | `AllowNeutralTeamChange`, `AllowSpawnNextToVehicle`, `ConstructiblePreviewData`, `EnterExitFadeInTime`, `EnterExitFadeWaitTime`, `ExitCameraSwitchDelay`, `GiveScore`, `SpottedTime`, `UpsideDownAngel` | `ActiveSpottedTime`, `ImpulseScale`, `ImpulseThreshold`, `IsSpottedWhenDamaged`, `NeedMoreHealthPercentage`, `PassiveSpottedTime`, `SelfDestructIfAbandoned`, `ThrowOutUpsideDownPassengers`, `UpsideDownAngle` |
| **`LevelData`** | 38 | 49 | 33 (87%) | `IconFarScaleDist`, `IconTargetMinScale`, `IsTutorial`, `TriggerAnimTree`, `WaypointAnimTree` | `BloodEffect`, `DataConnections`, `Descriptor`, `DestructibleLocalPathfindingParts`, `Hardcore*Modifier` (×3), `MaxLocalPathfindingObjects`, `MemoryReportGroup`, `PathObjectCount`, `StartLevelWithSoundFaded`, `SubtitleAsset`, `TrashShaderIndex`, `UseBC2SP09ShadowHack`, `VoiceOverAnimTree`, `WaypointAnimations` |

---

## 5. Comprehensive Gap Analysis: BF1943 → OPFOR BFBC2 ("Pacific War")

Cross-referencing our binary audit with OPFOR's [PACIFIC_GAP_ANALYSIS.md](../../research/opfor/PACIFIC_GAP_ANALYSIS.md) (147 items tracked as of 2026-11-20: **85 Ported, 26 Stand-in, 19 Partial, 6 Missing, 11 N/A**) reveals five distinct categories of remaining gaps:

### 5.1 Major Open Feature & Engine Gaps (Blocking Full Parity)

| ID | Gap | Severity | Effort | Root Cause & Current State |
|---|---|---|---|---|
| **G1** | **Navmeshes & Infantry/Water Bots (All 4 Maps)** | **Critical** | L | BF1943 ships 0 `.hpd` files (`HasAI`/`HasFlyingAI` false). Every map needs NavKit `pathdata.hpd` (including water nav on Wake/Iwo Jima for LCVPs/swimming), `stockmp` AI spawner/order layer, and bot runtime. |
| **G2** | **Vehicle & Fixed-Wing Plane AI** | **Critical** | L | Project-wide OPFOR goal; BFBC2 has **no fixed-wing AI** in the engine. Completely blocks offline bot play on **Coral Sea (Air Superiority)** and limits Wake/Guadalcanal/Iwo Jima combined arms. |
| **G3** | **Air Raid Mechanic & Bunkers (Wake, Guadalcanal, Iwo Jima)** | **High** | M–L | `TeamVehicleProjectileEntityData`, `AirRaidEffectsData`, `ScorePartComponentData`, B-25/Ki-21 bombers, air-raid cockpit, bomb-sight HUD, and Wake's bunker live on the unmerged **`ww2/air-raid`** branch (`opfor-airraid` worktree) and have **never been run in game**. Guadalcanal's and Iwo Jima's bunkers are not started. |
| **G15** | **BF1943 Awards, Postcards, Stamps & Career** | **Medium** | M–L | `AwardGridAsset`/`AwardGridNode` don't exist in BFBC2, and BFBC2's career save drops AI kills. Requires a dedicated OPFOR DLL award/career engine tracking BF1943 ranks, postcards, stamps, and Xbox achievements as trophies. |
| **G22** | **DirectX 9 Shader Port** | **Medium** *(deferred)* | L (24–35d) | BF1943's translated shaders target **DX10/DX11** only. DX9 requires SM3 output from `x360-xenos-shader` (hitting 16-sampler limits on 33 patches and single shadow cascade). Deferred by user ruling (DX10/11 players unaffected). |

### 5.2 Content, Audio, and Conversion Fidelity Gaps

1. **Handheld Weapon Sounds (`A10`, Partial):** K98, Springfield, and Wrench use BF1943's own `bsfx` waves; however, M1 Garand, Thompson, M1911, Type 5, and Type 100 keep BFBC2's campaign recordings, Nambu pistol uses MP412's, both bazookas use Carl Gustaf's, and rifle grenades use BFBC2's Garand launcher (BF1943 has distinct `firefx` for all of them).
2. **Front-End UI Sounds (`A11`, Stand-in):** BF1943's 6 UI waves (`bsfx_ui_febackwards`, `feforward`, `fescroll`, `fetick`, `logos`, `popup`) are not ported; menus play `bc2_menu_*` because BFBC2's menu UI sound lookup has not been decoded.
3. **US Bazooka Mask Rendering (`G23`, On Hold):** BF1943's US bazooka mask paint rendering is awaiting user decision; Japanese bazooka currently uses BFBC2's 1-LOD `m18_jap` stand-in instead of BF1943's 4-LOD mesh.
4. **Car Horn Behavior (`V16` / `G20`):** BF1943's `CarHornComponentData` is hold-to-honk; OPFOR's M151 horn weapon / `horn.cpp` workaround fires once per press.
5. **US Battle Chatter (`A6`):** IJN Japanese battle chatter (`VO_SP_JP_Generic`) and VO events are wired, while US battle chatter awaits user ruling.
6. **Stand-in UI & Rules (Intentional / Low Priority):** 4-class kits (user choice over BF1943's 3-class rules), Vietnam HUD/deploy kit pictures (`KIT_*_NAM`), Vietnam `namconquest` mode base, BFBC2 undergrowth (grass/fern), BFBC2 soldier base animations & `Eyes` face map, and BFBC2/Vietnam TNT stand-ins for US/JP explosive packs. (Tutorial is intentionally excluded.)

### 5.3 Unverified In-Game Items & Open Runtime Faults

Because in-game testing was paused on 2026-11-20, several **already-built** systems remain unverified by a human playtest:
- **Landing gear (`S11`)**: `G`-key toggle with 60 m server-thread height cast, pitch/roll/speed limits.
- **Repair stations (`S5`)**: Armed at round start on Wake/Coral Sea, actual vehicle healing not yet observed.
- **Coral Sea aerial flag capture (`S2`)**: Loads in `AirSuperiority`, capturing from the air not yet verified.
- **Vehicle & VO audio (`G20`, `A6`, `A9`)**: Horns, Chi-Ha engine set, plane low-health warning, .30 cal report, round won/lost, multikill, and Japanese IJN VO lines built but not yet heard in-game.
- **Translated DX10/11 shaders (`M14`, `G12`)**: Guadalcanal/Iwo Jima sky domes, waving flags, moving Sherman tracks, and 3P BF1943 soldiers (after the `MAXA`/`MAXAS` `a0` timing fix).
- **Undetermined engine behaviors:** Whether BFBC2 draws a pickup mesh on BF1943's kit-bag death drops (`UseWeaponMesh=false`), and whether outline point `Height` enforces BF1943's 1,300 m combat-area ceiling.
- **Open crash fault:** One unreproduced crash after a plane death on Coral Sea (`0x00F30005`, render path, 2026-11-14; enhanced stack return-address logging added 2026-11-15 to catch recurrence).
- **Known `dbxport` technical debt (from [DBXPORT_DEEP_AUDIT.md](../../research/opfor/DBXPORT_DEEP_AUDIT.md)):** `BoneFakePhysicsData.BoneId` remapping (16 wrong bone IDs on K98/Springfield/Type 38), nested recoil hoisting, relocated `defaulthaloaimer` GUID resolution (affecting controller aim assist on 6 ported handhelds), and `Empty CONTAINER` arrays.

### 5.4 Porting Accuracy Assessment: Confirmed Pipeline Mistakes vs. Oracle-Verified Strengths

- **Oracle-Verified Binary Accuracy:** The low-level conversion stack (`xenolith` + `bfbc2-tool-suite`) is near bit-exact: `2,654/2,654` shared Granny animations match DICE byte-for-byte, `62/62` Kurogane Havok objects pair at `0.0 m` vertex error, shared models match DICE's files, and the `MAXA`/`MAXAS` `a0` shader translator fix resolved skinning/flag/track distortion offline.
- **Confirmed Mistakes & Accuracy Debt (Fixable):**
  1. **`dbxport` (11 defects, [DBXPORT_DEEP_AUDIT.md](../../research/opfor/DBXPORT_DEEP_AUDIT.md)):** `BoneFakePhysicsData.BoneId` never remapped (16 wrong bone IDs on K98/Springfield/Type 38); relocated `defaulthaloaimer` GUIDs dropped on 6 handhelds (degrading controller aim assist); recoil hoisting preserved nonzero recoil DICE zeroed on 13 firings; `drop_untemplated` dropped valid classes (`MeshShaderSetAsset`); `ONE_TO_ARRAY` silent drop; `bool → int32` float-bit bug (`1065353216`); 21 empty `CONTAINER` arrays instead of `TEXT`.
  2. **`havokport` ([WW2_FIELD_PARITY_AUDIT.md](../../research/opfor/WW2_FIELD_PARITY_AUDIT.md)):** `ShapesSubpart.translation.w` and `hkExtendedMeshShape` AABB `w` left at `0` on Wake's 3,003 subparts (DICE writes `1.0` / non-zero); 4.6.1 MOPP codes unverified by raycast parity (104/273 byte-equal); 47/88 shared objects have DICE-reauthored physics materials.
  3. **Visual/Audio Polish ([WW2_VISUAL_PARITY.md](../../research/opfor/WW2_VISUAL_PARITY.md)):** Ported props/vehicles have detail/dirt/mask layers on only 6% / 4% of entries vs. DICE's 66–77% / 23–29%; handheld weapon sounds mixed between BF1943 and BFBC2 recordings; 6 front-end UI waves unported.
- **Eliminating UI Stand-Ins via the 4-Mode Modular APT Hub:** Adopting a top-level 4-mode APT Hub (BFBC1, BFBC2, BF1943, Vietnam) with a BE→LE APT movie converter and per-mode `FSCommand`/`extern.*` DLL bridge would allow BF1943 to run its own original menus, HUD, fonts, movies, and front-end UI sounds (`U1`, `U6`, `U7`, `U9`, `A11`) instead of relying on Vietnam stand-ins, alongside normalized KB+M and DICE-intended controller support.

---

## 6. Strategic Takeaway: BF1943 Lessons Applied to BFBC1

Comparing the two console ports side by side shows that **BFBC1 actually has fewer missing engine classes than BF1943** (**3 missing classes** vs. **18 missing classes**!) and **even closer skeleton geometry** (**0.0 mm** vs. **3.16 cm** facial delta):
- Every hard infrastructure problem solved for BF1943 — Havok 4.6.1 → 5.5.0 (`x360-havok::port`), XMA2 → EA-XAS (`x360-xma` + `wavport`), Xenos → DX10/11 HLSL (`x360-xenos-shader`, including the `MAXA`/`MAXAS` address-register fix), Granny bone renumbering, `AimAnimation` conversion, `MeshSet` v42 / `MeshData` relayout, `gamemode.cpp` sub-mode routing, and `game\opfor\ledger` + `bfbc2 mods` — transfers **directly** to BFBC1.
- Fixing the remaining shared `dbxport` audit defects (`BoneId` remapping, relocated GUID resolver, `EMPTY_ARRAY` as `TEXT`) benefits **both** Pacific War (BF1943) and any future BFBC1 module simultaneously.
