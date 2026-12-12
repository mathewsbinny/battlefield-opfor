---
title: BF1943 as shipped
type: reference
audience: developer
status: current
owner: eras
last-reviewed: 2026-12-11
applies-to: Battlefield 1943, Xbox Live Arcade (Title ID 0x5841097E)
---
# BF1943 as shipped

This page describes Battlefield 1943 (BF1943) as DICE shipped it on Xbox Live Arcade: the package, the engine
formats, and the classes BFBC2 lacks. The faithful BF1943 Vanilla port is measured against it. The numbers come from a
binary inspection of the player's own copy (all 85 bundles parsed); **static only**.

BF1943 (July 2009) sits between Battlefield: Bad Company (BFBC1, June 2008, Frostbite 1.0) and Battlefield: Bad
Company 2 (BFBC2, March 2010, Frostbite 1.5). It shares BFBC1's Havok 4.6.1, shader database version and terrain
header, and already uses Frostbite 1.5's split of shared and per-level bundles.

## Package and platform

| Property | Value |
|---|---|
| Container | Xbox 360 STFS (`LIVE`) package, ContentType 0x000D0000 (Xbox Live Arcade) |
| Package size | 586,448,896 bytes |
| Title ID / Media ID | 0x5841097E / 0x588DC151 (version and base 262 / 262) |
| Display name | `Battlefield 1943` |
| Extracted payload | 90 files, 582,754,796 bytes: 85 `.fbrb`, `default.xex`, `config.zz`, 2 `.png`, 1 `.xml` |
| Executable | `default.xex`, 4,800,512 bytes, XEX2; original PE `Frost.Game_Xenon_Retail.exe` |
| Linked XDK libraries | XNET, XONLINE, XGRAPHC, XMP, LIBCPMT, XAPILIB, XBOXKRNL, XAUD, D3DX9, D3D9LTCG |
| Network identity | version `RETAIL429432`, protocol 54, Title ID 7, client / server ports 1001 / 1003, max ghosts 8192, max clients 24 |
| Job threads | Xenon threads 1, 2, 3 and 5 enabled; 0 and 4 disabled (as BFBC1) |
| Levels (5) | `wake_island_s` (Conquest), `guadal_canal` (Conquest), `iwo_jima_s` (Conquest), `coral_sea` (Air Superiority), `tutorial` (single-player training) |
| Factions and kits | US Marines against the Imperial Japanese Navy (`ru` internally); 3 kits a side (Rifleman, Infantry, Scout); 22 hand-held weapons; 10 vehicles plus carriers and bunkers |

## Formats across the Frostbite 1.x games

| Layer | BFBC1 (Frostbite 1.0) | BF1943 | BFBC2 PC (Frostbite 1.5) |
|---|---|---|---|
| Container | XGD2 / XDVDFS disc image, 7.84 GB, 258 `.fbrb` | STFS `LIVE`, 559 MB, 85 `.fbrb` | loose Win32 `.fbrb` plus `package.mft` |
| Bundle topology | self-contained per level (about 136 MB each) | hybrid: `levels-common-00.fbrb` plus per-level `reduced-level-00.fbrb` | full split: `mp_common` / `sp_common` plus per-level `level-00.fbrb` |
| FbRB index | v2, 24-byte stride | v2, 24-byte stride | v2, 24-byte stride |
| DBX binary | big-endian; 526 of 529 classes in BFBC2; 4,931 `Audio.ValueRef` | big-endian; 497 of 515 classes in BFBC2 (99.5% of instances); no `Audio.ValueRef` | little-endian; adds `Hardcore*`, `Radiosity*`, `Specializations`, `DestructibleLocalPathfindingParts` |
| Network | protocol 52, Title ID 4, 24 players | protocol 54, Title ID 7, 24 players | PC, 32 players |
| Havok | 4.6.1-r1 (big-endian) | 4.6.1-r1 (big-endian, 469 packfiles) | 5.5.0-r1 (little-endian, `hkp*` names, 40-byte AABB cache in `hkpRigidBody`) |
| Granny 2 | DICE v10 wrapper; `ske01` 147 bones, identical to BFBC2's | DICE v10 wrapper; `ske01` 147 bones, 142 within 1 mm of BFBC2's, 5 face bones 2.9-3.16 cm off | DICE v10 wrapper, little-endian |
| Shaders | `Dx9ShaderDatabase` v117 (Xenos) plus `IrradianceVolume` | `Dx9ShaderDatabase` v117 (7 files, Xenos) plus `IrradianceVolume` (5) | `Dx9/10/11ShaderDatabase` v120 plus `RadiosityMesh` / `RadiosityAlbedoTexture` |
| Textures | 92-byte big-endian v3 `XenonTexture`; formats 0, 1, 2, 3, 5, 9, 10, 18, 19 | the same (1,510 textures); adds format 13 (`Rgba16f`, 6) and 20 (`Bc5`, 17) | 92-byte little-endian v3 `ITexture` |
| Mesh sets, soot | v42; soot v18 | rigid 383, skinned 64, composite 151, tree 17, all v42; soot 1,035, v18 | v42 (`RigidMeshSet` adds a flag byte); soot v18 |
| Terrain height field | header 0x2D; 2048 main tiles plus 128 and 256 sub-tiles | header 0x2D; 2048 main (5) plus 128 sub-tiles (24); no 256 sub-tiles | header 0x31 (4 bytes longer); 1024 / 2048 main plus 128 sub-tiles |
| Audio `Wave` | big-endian float rate at 0x00, XMA2 | the same (12,826 waves; 96.7% at 48 kHz) | `flags_id` little-endian at 0x00, EA-XAS v1 |
| UI | EA APT `BIGF`, big-endian | EA APT `BIGF` (69 movies), big-endian, plus `UIAnimatedTextureData*` | EA APT `BIGF`, little-endian |
| AI navigation | Kynapse path data (`.hpd`, 13 single-player files) | none: no `.hpd` file (multiplayer only, plus the scripted tutorial) | Kynapse path data plus `PathdataSectorOffsets` |

BFBC1 also has compact 0x29 height-field headers beside the standard 0x2D ones.

## Bundle inventory

The 85 bundles, without `streaming_sounds-00.fbrb`:
- 9,211 DBX partitions, 228,439 instances, 515 classes.
- Resources: `Wave` 12,826, `XenonTexture` 1,510, `MeshData` 1,209, `SootMesh` 1,035, `GrannyAnimation` 787,
  `HavokPhysicsData` 468, `RigidMeshSet` 383, `CompositeMeshSet` 151, `AnimTreeInfo` 121, `DeltaAnimation` 118,
  `XenonPixelShader` 99, `SwfMovie` 69, `SkinnedMeshSet` 64, `AimAnimation` 47, `OccluderMesh` 38, `GrannyModel` 31,
  `TerrainHeightfield` 29, `TreeMeshSet` 17, `XenonVertexShader` 12, `Dx9ShaderDatabase` 7; `Terrain`,
  `TerrainMaterialMap`, `VisualWater`, `VisualTerrain`, `WaterMesh` and `IrradianceVolume` 5 each; `ImpulseResponse`
  2, `RagdollResource` 1, `WeatherSystem` 1.

## The 18 BF1943 classes BFBC2 lacks

| Class | Instances | Role in BF1943 |
|---|---:|---|
| `UI.UIAnimatedTextureDataInfo` | 480 | animated HUD and menu sprites |
| `UI.UIAnimatedTextureDataGroup` | 309 | groups of animated UI textures |
| `GameSharedResources.AwardGridNode` | 266 | the postcard and stamp award tree |
| `GameSharedResources.RepairStationEntityData` | 22 | carrier and airfield vehicle repair zones |
| `GameSharedResources.CarHornComponentData` | 19 | a vehicle horn, held to sound |
| `GameSharedResources.DmzEntityData` | 14 | uncapturable base areas |
| `GameSharedResources.AirRaidEffectsData` | 6 | marks the air raid's bomb weapons |
| `GameSharedResources.ScorePartComponentData` | 6 | per-part vehicle score (the raid's bombers) |
| `GameSharedResources.LevelReferencedAssetsData` | 5 | a level's asset manifest |
| `GameSharedResources.HotZoneEntityData` | 5 | dynamic action areas |
| `GameSharedResources.LiveSessionEntityData` | 4 | the Xbox Live session controller |
| `GameSharedResources.TrialValidatorEntityData` | 4 | the Xbox Live Arcade trial timer |
| `GameSharedResources.TeamVehicleProjectileEntityData` | 4 | the air-raid bunker's projectile that seats the shooter in three bombers |
| `GameSharedResources.SplashFlow` | 2 | the splash screen sequence |
| `GameSharedResources.LandingGearEntryComponentData` | 2 | the fighters' retractable landing gear |
| `GameSharedResources.HudVehicleTrackerData` | 2 | the air raid's and the planes' HUD tracker |
| `GameSharedResources.InputCurveData` | 2 | the console stick response curve |
| `GameSharedResources.AwardGridAsset` | 1 | the root of the award grid |

How the port carries the gameplay classes (air raid, repair stations, landing gear, horn) is in
[BF1943 gameplay systems](bf1943-gameplay-systems.md). The class differences DICE resolved between the games are in
spec rule `B43-DBX-1` (`<suite>/spec/formats/bf1943.md`).

## Field-level differences

| Class | BF1943 fields | BFBC2 fields | Shared | Only in BF1943 | Only in BFBC2 |
|---|---:|---:|---:|---|---|
| `RigidMeshAsset` | 34 | 39 | 34 | none | `HighPriorityOccluderMesh`, `MemoryReportGroup`, `RadiosityAlbedoTexture`, `RadiosityMesh`, `UndergrowthShadowEnable` |
| `CompositeMeshAsset` | 37 | 41 | 37 | none | `HighPriorityOccluderMesh`, `MemoryReportGroup`, `RadiosityAlbedoTexture`, `RadiosityMesh` |
| `SoldierWeaponData` | 22 | 28 | 22 | none | `AltDeployId`, `LoadOnDemand`, `MeshShaderSetNumberOverride`, `SpecializationWeapons`, `Specializations`, `SwitchToPreviousWeaponAfterFire` |
| `FiringFunctionData` | 21 | 17 | 16 | `AmmoCrateReloadDelay`, `AttackOnWeaponSwitch`, `AutoFireDelay`, `AutoFireOnActivetWeapon`, `SwitchToPreviousWeapon` | `ProjectileFireSound` |
| `VehicleEntityData` | 57 | 57 | 48 | `AllowNeutralTeamChange`, `AllowSpawnNextToVehicle`, `ConstructiblePreviewData`, `EnterExitFadeInTime`, `EnterExitFadeWaitTime`, `ExitCameraSwitchDelay`, `GiveScore`, `SpottedTime`, `UpsideDownAngel` | `ActiveSpottedTime`, `ImpulseScale`, `ImpulseThreshold`, `IsSpottedWhenDamaged`, `NeedMoreHealthPercentage`, `PassiveSpottedTime`, `SelfDestructIfAbandoned`, `ThrowOutUpsideDownPassengers`, `UpsideDownAngle` |
| `LevelData` | 38 | 49 | 33 | `IconFarScaleDist`, `IconTargetMinScale`, `IsTutorial`, `TriggerAnimTree`, `WaypointAnimTree` | `BloodEffect`, `DataConnections`, `Descriptor`, `DestructibleLocalPathfindingParts`, three `Hardcore*Modifier`, `MaxLocalPathfindingObjects`, `MemoryReportGroup`, `PathObjectCount`, `StartLevelWithSoundFaded`, `SubtitleAsset`, `TrashShaderIndex`, `UseBC2SP09ShadowHack`, `VoiceOverAnimTree`, `WaypointAnimations` |

## See also

- [BF1943 gameplay systems](bf1943-gameplay-systems.md).
- [BFBC1 as shipped](bfbc1-as-shipped.md).
- [The BF1943 era](../../eras/bf1943-pacific-war.md).
- Spec rules `B43-SRC-1` to `B43-HK-1` (`<suite>/spec/formats/bf1943.md`).
