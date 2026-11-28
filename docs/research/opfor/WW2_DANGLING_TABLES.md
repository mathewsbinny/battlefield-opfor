> Origin: project-opfor-bfbc2 `research/WW2_DANGLING_TABLES.md`, last changed in commit 7e5a4e3 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. These are the per-row tables of [WW2_SUBSTITUTION_AUDIT.md](WW2_SUBSTITUTION_AUDIT.md) (2026-11-09); read them with that audit's KB1 note. The data they describe was rebuilt after the rewritten dbxport (OPFOR 83e4c81, 2026-11-09), and the WW2 oracles were regenerated cleanly in WW2-ORC1 (2026-11-23). The rows were not re-checked as a set. Current truth: [PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md).

| source partition (bundle) | instance | field | target | why |
|---|---|---|---|---|
| levels/wake_island_s/emittersystem.dbx (wake_level) | 30062f74-bf90-4829-3eac-44e7f3793fea | Emitter.EmitterSystemAsset.HavokMeshes[12].HavokAsset | objects/mesh_particles/generic/construction/stoneblock_m_02_havok/cc1a6801-f683-11dd-9d56-f9c8ed4b7d40 | masked by nam/ww2_common deleted marker |
| levels/wake_island_s/emittersystem.dbx (wake_level) | 30062f74-bf90-4829-3eac-44e7f3793fea | Emitter.EmitterSystemAsset.HavokMeshes[4].HavokAsset | objects/mesh_particles/specific/weapons/meshparticle_sw_tow_01_havok/ca969113-9dc5-11dc-a225-dcde76417ef3 | masked by nam/ww2_common deleted marker |
| levels/wake_island_s/emittersystem.dbx (wake_level) | 30062f74-bf90-4829-3eac-44e7f3793fea | Emitter.EmitterSystemAsset.HavokMeshes[6].HavokAsset | objects/mesh_particles/specific/weapons/meshparticle_sw_kornet_havok/b3cb52cf-9dc3-11dc-900d-8d1bd757b630 | masked by nam/ww2_common deleted marker |
| levels/wake_island_s.dbx (wake_level) | f0c26f8c-90cd-4382-b115-381754f0a13b | Entity.ReferenceObjectData.MeshShaderSet | objects/beach_objects/sandcastle/sandcastle_mesh/c7f75269-572d-4058-9304-b74dce1ecab9 | guid not in partition (in ww2c_level) |
| objects/objects/propanetank/propanetank.dbx (wake_level) | 57ca344e-b7fe-4166-a514-3110e3658dae | Entity.ReferenceObjectData.ReferencedObject | objects/objects/propanetank/propanetank_ladder/1a67a16e-1c61-4529-970c-6d0e2a717fa4 | partition absent |
| objects/street_objects/fencemetalbarbwire_00_t02v01_br/fencemetalbarbwire_00_t02v01_br.dbx (wake_level) | 95f721e1-2af5-4f40-bc90-cf3647f2baac | Entity.ReferenceObjectData.ReferencedObject | objects/street_objects/roadsigns/signforwirefence_01/signforwirefence_01/3ac1e9f0-c983-47b8-968f-0fbb7c853c94 | partition absent |
| objects/vehicles/beach/jap_zero_fighter/zero_fighter.dbx (wake_level) | 639044fe-01cb-4c59-adba-efd722d8eb55 | GameSharedResources.PlayerEntryComponentData.AnimTree | objects/vehicles/beach/jap_zero_fighter/jap_zero_fighter_driveranimtree/6233733b-309f-4a14-b8e4-71abf33692a4 | partition absent |
| objects/vehicles/beach/us_corsair/corsair.dbx (wake_level) | 6eaeeee2-cb05-47cf-b7cb-b16cf7e233c6 | GameSharedResources.PlayerEntryComponentData.AnimTree | objects/vehicles/beach/us_corsair/us_corsair_driveranimtree/3c2ccd59-6b88-4ad6-9dbb-54a8ff883f11 | partition absent |
| objects/objects/box_medium/box_medium_mesh.dbx (wake_level) | 50d0867c-02e0-11dc-8526-d93b5141cb6e | Render.RigidMeshAsset.ShaderSets[3] | objects/objects/box_medium/box_medium_darker/09b8ac98-b7e3-4359-8219-cbb29e4b0440 | partition absent |

### Emitter texture refs (atlas class), by target

| target texture | refs | example source |
|---|---|---|
| textures/effects/weapons/muzzleflash_generic02 | 37 | fx/weapons/muzzleflashes/specific/emitter_ww2_30cal/em_muzz_ww2_30cal_firearm.dbx |
| textures/effects/weapons/muzzleflashgeneric_01_c | 29 | fx/weapons/muzzleflashes/specific/emitter_ww2_30cal/em_muzz_ww2_30cal_firecore.dbx |
| textures/effects/smoke/smokespeed_02 | 15 | fx/explostions/gasexplosions/emitter_xxl/em_gasexplosion_xxl_speedsmoke_01.dbx |
| textures/effects/smoke/smokearrow1 | 15 | fx/ambient/levelspecific/mp04/emitters/em_ambwar_mp04_artillery_speedsmoke.dbx |
| textures/effects/fire/fireflame_05_c | 14 | fx/firesmoke/heavyfire/emitter_s/em_heavyfire_fire_s_01.dbx |
| textures/effects/water/water_spray_02 | 8 | fx/ambient/levelspecific/mp05/emitters/em_ambwar_mp05_waterimpact_arm_01.dbx |
| textures/effects/nature/anim_leaf_4x4 | 6 | emitters/destruction/specific/vegetation/trees/beech/emitter_beech_leavesexplosion_01.dbx |
| textures/effects/sparks/sparks_03_c | 6 | emitters/weapons/muzzleflashes/s/_emittertemplates/emittertemplate_muzzlefire_s_01.dbx |
| textures/effects/smoke/smokesoft_08_c | 6 | fx/impacts/character/emitter_death/em_impact_character_bloodclouds_01_death.dbx |
| textures/effects/water/water_spray | 4 | fx/vietnam/ambient/nam_mp02/emitters/em_amb_nam_mp02_watersplash_xs_directional_01.dbx |
| textures/effects/nature/firtreebranch_c | 4 | emitters/destruction/specific/vegetation/trees/acaia/emitter_acaia_leaf_01.dbx |
| textures/effects/nature/dirtarm_01 | 4 | emitters/destruction/generic/house/emitter_housedestruction_bigsmokearms_01.dbx |
| textures/effects/smoke/smokesoft_01_c | 4 | emitters/weapons/rockettrails/emitter_handgrenade_trail.dbx |
| textures/effects/debris/metalsharpnel_01_c | 4 | fx/explostions/gasexplosions/emitter_m/em_gasexplosion_metalshrapnel_m_quad_01.dbx |
| textures/meshparticles/smoketracermap_02 | 4 | fx/weapons/projecticles/tracers/emitter_generic_s/em_tracers_generic_smoketrail_01.dbx |
| textures/effects/debris/glassshardcloud_01_c | 3 | fx/destruction/generic/objects/glass/emitters/em_glass_glassbreakshardsmoke_01.dbx |
| textures/effects/smoke/bloodsplat_02 | 3 | fx/impacts/character/emitter_death/em_impact_character_bloodsplat_02_death.dbx |
| textures/effects/smoke/bloodsplat_01 | 3 | fx/impacts/character/emitter_death/em_impact_character_bloodsplat_01_death.dbx |
| textures/effects/sparks/impactsparks_02_c | 3 | fx/impacts/concrete/emitter_xs/em_impact_concrete_shards_xs_02.dbx |
| textures/effects/sparks/impactsparks_01_c | 3 | fx/impacts/metal/emitter_s_thick/em_impact_metalthick_sparks_s_03.dbx |
| textures/effects/debris/debrissoft_01_4x1_c | 2 | emitters/destruction/generic/vegetation/tree/emitter_destruction_tree_splinter_01.dbx |
| textures/effects/nature/firtreebranch_small_c | 2 | emitters/destruction/specific/vegetation/trees/acaia/emitter_acaia_leaf_02.dbx |
| textures/effects/debris/grasscloud_01_c | 2 | emitters/destruction/generic/house/emitter_housedestruction_spritedebris_01.dbx |
| textures/effects/sparks/sparks_01_c | 2 | emitters/gameplay/misc/emitter_ambient_flies_01.dbx |
| textures/effects/water/waterwakes_01_c | 2 | fx/vehicles/waterinteraction/waterstreaks/frontstreaks/emitter_s/em_waterstreaks_front_spray_s.dbx |
| textures/effects/fire/fireflames_04_c | 2 | emitters/vehicles/damage/damagecritical/emitter_damagecritical_m_fire_01.dbx |
| textures/effects/smoke/smoketrail_c | 2 | fx/weapons/trails/emitter_antitank/em_trails_antitank_trailsmoke_02.dbx |
| textures/effects/weapons/missile | 1 | fx/ambient/levelspecific/mp04/emitters/em_ambwar_mp04_cruisebattery_rocket_parent.dbx |
| textures/effects/debris/debris_05_2x2_c | 1 | emitters/destruction/generic/vegetation/tree/emitter_destruction_tree_movingparts_01.dbx |
| textures/effects/trails/smoketrail | 1 | fx/weapons/trails/emitter_mortar/em_trails_mortar_trailsmoke_01.dbx |
| textures/effects/debris/snow_chunks | 1 | fx/impacts/generic/emitter_m/em_impact_generic_dirtlumps_m_02.dbx |

### Mesh-set resources: LOD settings and shader entries

| mesh set | kind | shader / LOD name | missing in |
|---|---|---|---|
| objects/beach_objects/vegetation/fill_tree/Fill_Tree_Mesh | (LOD settings) | Objects/Beach_Objects/Vegetation/Vegetation_Lod1 | no partition in any loaded bundle |
| objects/beach_objects/vegetation/fill_tree/Fill_Tree_Mesh | CompositeMeshSet | Objects/Beach_Objects/Vegetation/Shaders/Bark | Dx9 |
| objects/beach_objects/vegetation/fill_tree/Fill_Tree_Mesh | CompositeMeshSet | Objects/Beach_Objects/Vegetation/Shaders/Tree_Cut | Dx9 |
| objects/beach_objects/wakes/wake_1/wake_1_Mesh | RigidMeshSet | Objects/Beach_Objects/Wakes/Shaders/iwo_scroll | Dx9/10/11 |
| objects/beach_objects/wakes/wake_2/wake_2_Mesh | RigidMeshSet | Objects/Beach_Objects/Wakes/Shaders/iwo_scroll | Dx9/10/11 |
| Objects/Objects/Boat_House/Boat_House_Mesh | CompositeMeshSet | Objects/Objects/Boat_House/Shaders/WallsBase_BLUE | Dx9/10/11 |
| Objects/Objects/Boat_House/Boat_House_Mesh | CompositeMeshSet | Objects/Objects/Boat_House/Shaders/WallsBase_BLUE_LOD1 | Dx9/10/11 |
| Objects/Objects/Boat_House/Boat_House_Mesh | CompositeMeshSet | Objects/Objects/Boat_House/Shaders/WallsBase_BLUE_LOD2 | Dx9/10/11 |
| Objects/Objects/Boat_House/Boat_House_Mesh | CompositeMeshSet | Objects/Objects/Boat_House/Shaders/WallsBase_RED | Dx9/10/11 |
| Objects/Objects/Boat_House/Boat_House_Mesh | CompositeMeshSet | Objects/Objects/Boat_House/Shaders/WallsBase_RED_LOD1 | Dx9/10/11 |
| Objects/Objects/Boat_House/Boat_House_Mesh | CompositeMeshSet | Objects/Objects/Boat_House/Shaders/WallsBase_RED_LOD2 | Dx9/10/11 |
| Objects/Objects/FenceCattle_00deg/FenceCattle_00deg_Mesh | RigidMeshSet | Shaders/Root/BC2/Materials/_Keep_Shader_Green | Dx9/10/11 |
| Objects/Objects/FenceCattle_05deg/FenceCattle_05deg_Mesh | RigidMeshSet | Shaders/Root/BC2/Materials/_Keep_Shader_Green | Dx9/10/11 |
| Objects/Objects/FenceCattle_10deg/FenceCattle_10deg_Mesh | RigidMeshSet | Shaders/Root/BC2/Materials/_Keep_Shader_Green | Dx9/10/11 |
| Objects/Objects/FenceCattle_15deg/FenceCattle_15deg_Mesh | RigidMeshSet | Shaders/Root/BC2/Materials/_Keep_Shader_Green | Dx9/10/11 |
| Objects/Objects/FenceCattleEnd/FenceCattleEnd_Mesh | CompositeMeshSet | Shaders/Root/BC2/Materials/_Keep_Shader_Green | Dx9/10/11 |
| objects/vegetation/middlegrowth/boulder_10/Boulder_10_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_coral | Dx9/10/11 |
| objects/vegetation/middlegrowth/boulder_10/Boulder_10_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_10/Boulder_10_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/boulder_11/Boulder_11_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_coral | Dx9/10/11 |
| objects/vegetation/middlegrowth/boulder_11/Boulder_11_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_11/Boulder_11_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/boulder_12/Boulder_12_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_coral | Dx9/10/11 |
| objects/vegetation/middlegrowth/boulder_12/Boulder_12_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_12/Boulder_12_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/boulder_13/Boulder_13_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_coral | Dx9/10/11 |
| objects/vegetation/middlegrowth/boulder_13/Boulder_13_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_13/Boulder_13_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/boulder_14/Boulder_14_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_14/Boulder_14_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/boulder_15/Boulder_15_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_15/Boulder_15_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/boulder_16/Boulder_16_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_16/Boulder_16_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/boulder_17/Boulder_17_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/boulder_17/Boulder_17_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/cliff_01/Cliff_01_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/cliff_01/Cliff_01_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| objects/vegetation/middlegrowth/cliff_02/Cliff_02_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_guadal | Dx9 |
| objects/vegetation/middlegrowth/cliff_02/Cliff_02_Mesh | RigidMeshSet | Objects/Vegetation/Shaders/Boulder_iwo | Dx9 |
| Objects/Vegetation/Middlegrowth/MEBush_01/MEBush_01_Mesh | TreeMeshSet | BILLBOARD:Objects/Vegetation/Shaders/Bush/Billboard_MEBush | Dx9/10/11 |
| Objects/Vegetation/Trees/Acacia_01/Acacia_01_Mesh | TreeMeshSet | BILLBOARD:Objects/Vegetation/Shaders/Acacia/Billboard_01 | Dx9/10/11 |
| Objects/Vegetation/Trees/PalmTree_01/PalmTree_01_Mesh | TreeMeshSet | BILLBOARD:Objects/Vegetation/Shaders/PalmTree/Billboard_01 | Dx9/10/11 |
| Objects/Vegetation/Trees/PalmTree_02/PalmTree_02_Mesh | TreeMeshSet | BILLBOARD:Objects/Vegetation/Shaders/PalmTree/Billboard_02 | Dx9/10/11 |
| Objects/Vegetation/Trees/PalmTree_03/PalmTree_03_Mesh | TreeMeshSet | BILLBOARD:Objects/Vegetation/Shaders/PalmTree/Billboard_03 | Dx9/10/11 |
| Objects/Vegetation/Trees/PalmTreeSmall_01/PalmTreeSmall_01_Mesh | TreeMeshSet | BILLBOARD:Objects/Vegetation/Shaders/PalmTreeSmall/Billboard_01 | Dx9/10/11 |
| Objects/Weapons/Handheld/Vietnam/NAM_shg_870/NAM_shg_870_Mesh | SkinnedMeshSet | Objects/Weapons/Handheld/Vietnam/Common/Accessories_main | Dx9/10/11 |
| Objects/Weapons/Handheld/Vietnam/NAM_shg_870/NAM_shg_870_Mesh | SkinnedMeshSet | Objects/Weapons/Handheld/Vietnam/Common/Bullets | Dx9/10/11 |
| Objects/Weapons/Handheld/Vietnam/NAM_shg_870/NAM_shg_870_Mesh | SkinnedMeshSet | objects/weapons/handheld/vietnam/nam_shg_870/rem870_main | Dx9/10/11 |
