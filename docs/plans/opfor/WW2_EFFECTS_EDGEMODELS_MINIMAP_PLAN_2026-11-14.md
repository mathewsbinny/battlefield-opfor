# WW2 effects, edge models and minimap objects: status and plan (2026-11-14)

> **KB1 (2026-11-28):** partly executed. Gap 1 (the out-of-bounds shelling) was ported on 2026-11-15 (OPFOR c5e442c, BF1943's `aoo_projectile` on DICE's `aoo_bullet`); the gap analysis rows it corrects were updated the same day. The remaining section 1.2 items are not recorded as done. Current truth: [../../research/opfor/PACIFIC_GAP_ANALYSIS.md](../../research/opfor/PACIFIC_GAP_ANALYSIS.md).

> Origin: project-opfor-bfbc2 `research/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md`, last changed in commit d90d39e 2026-11-14, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

This is read-only research. Nothing was written to `game\`, the game was not launched, and no project file was edited. The helper scripts and their outputs are in the session scratchpad (`scratchpad\fxplan\`, listed at the end).

**Headline.** Most of `PACIFIC_GAP_ANALYSIS.md` 1.9 (E2-E8), D2, D4, M13 and G17 dates from the 2026-11-09 snapshot and is now **out of date**:
- `bf1943_fx.py` (EFFECTS) and the per-level `ww2_level_build.py fx` step have since ported 26 of the 41 "neither game" effects.
- 22 of those 26 are staged and referenced in the Wake, Guadalcanal and Iwo Jima installs.
- The beach-house edge models are ported, installed and resolve.
- The "9 pruned minimap objects" are not map icons. They are 9 copies of one editor placeholder mesh, and DICE's own levels carry the same dangling reference.

## Sources and method

- **BF1943:**
  - the `bf1943import.Source` (`default_source()`): a byte scan of all 6,542 partitions, then `dbx.to_xml`;
  - `operation-rising-sun\work\contentresearch\` (`reachability.json`, `xml\`).
- **Our builds:**
  - `work\ww2\bf1943_fx\fx.json` (2026-11-14 09:15);
  - `guadal_canal_fx` / `iwo_jima_s_fx\fx.json`;
  - `material_grid*`;
  - `bf1943_objects\objects.json`.
- **Installs:** the staging folders `work\ww2\install`, `install_guadal_canal` and `install_iwo_jima_s` (byte search of every staged `.dbx`, plus `to_xml` on the key ones).
- **BFBC2:** `meshview.Index` of the game copy and `dbxcatalogue` (class and field lists, plus the exe's identifier names).

## 1. Effects (the 41 in neither game, from E2-E8)

Key to the Status column:
- **fx**: ported by `bf1943_fx.py`, in its `EFFECTS` list.
- **lvl**: ported by `ww2_level_build.py <level> fx`.
- **grid**: ported by `material_grid.py`.
- **W / G / I**: staged and referenced in the Wake / Guadalcanal / Iwo Jima install.

### 1.1 Ported and wired: verify in game

| BF1943 partition | Where BF1943 uses it | Status | In-game check |
|---|---|---|---|
| `effects/destruction/effect_treedestruction_01` | `fill_tree` (Guadalcanal, Iwo Jima, Coral Sea) | fx; G, I. Emitters from Coral Sea's copy (`level_copy`: Wake has none) | Destroy a fill tree on Guadalcanal: splinters, smoke and moving parts |
| `effects/destruction/generic/house/debris/metal/effect_metalrods_m_01` | `antenna_01` / `antenna_02` | fx; W, G, I | Knock an antenna down |
| `.../street_objects/roadsigns/effect_roadsignoffsetdestruction_01` | `signpost` | fx; W, G, I | Drive through a signpost |
| `.../vehicle/zero/effect_vehicle_zero_leftwing` / `_rightwing` | `zero_fighter` part health states | fx; W, G, I. D4 is closed | Shoot a Zero's wing off (AA or a .30 cal on a parked Zero) |
| `effects/detonations/detonation/artydetonation` | `zero_bombs_firing`, `corsair_bombs_firing`, BF1943's `artillery_shell` | fx; W, G, I (the bombs). SUBSTITUTION_TABLES rows 51 / 87 (`fx_vexp_air`) are fixed | Drop a Zero / Corsair bomb |
| `.../gasexplosionground/effect_gasexplosionground_l_01` | `lcvp-landingcraft_wreck` | fx; W, I | Destroy an LCVP |
| `.../gasexplosionground/effect_gasexplosionground_m_01` | `willys-mb_wreck`, `kurogane_wreck` | fx; W, G, I | Destroy a Willys |
| `effects/gameplay/positionlight/effect_poslight_big` | the level's `GameEffectEntityData` (Wake at 355.7, 239.4, 231.4) | fx; W, G, I. M13 is closed | Wake airfield tower light |
| `effects/gameplay/effect_ambient_fog_large` | `levels/guadal_canal`, `levels/iwo_jima_s` | lvl; G, I | Look for ground fog |
| `effects/gameplay/effect_clouds_02` | `levels/iwo_jima_s` | lvl; I | Iwo Jima's sky |
| `effects/tests/effect_smokeambienttest_01` | `houseeffects_fog_t01` | fx; W, G, I | Interior haze |
| `.../vegetation/trees/beech/effect_beech_branchwithleaves_01` | `beech_01` (G, I, CS) | lvl; G, I | Shoot a beech |
| `.../chassismoke/effect_chassismoke_tarmac_01`, `.../wheelsmoke/effect_wheelsmoke_tarmac_01` | `levels/<lv>/materials_xenon` (Guadalcanal, Iwo Jima) | grid; G, I | Drive a Willys on the airstrip |
| `.../waterinteraction/propellerspray/effect_propellerspray_01`, `fx/.../fx_waterint_waterspray_m`, `fx/.../fx_waterstreaks_front_m` / `_rear_m` | `lcvp-landingcraft` | fx; W, I | Drive an LCVP |
| `fx/vehicles/exhaust/large/fx_exhaust_smokez_l_planestart` | `zero_fighter`, `corsair` | fx; W, G, I | Start a plane |
| `effects/weapons/muzzleflashes/l/bofors_3p_effect` | `aa_bofors_firing` | fx; W, G, I | Fire the Bofors |
| `.../l/effect_muzzleflashgeneric_l_01`, `.../m/effect_muzzle_cannon_1p_m_01` | `m4-sherman_cannon_firing`, `type97-chiha_cannon_firing` | fx; W, G, I | Fire the Sherman cannon, 1p and 3p |
| `.../m/effect_muzzle_hmg` | Sherman / Chi-Ha coax, Zero / Corsair guns (5 partitions each), Bofors | fx; W, G, I (10 referrers) | Fire the coax and the plane guns |
| `.../s/effect_muzzleflashgeneric_3p_s_04` | the Zero / Corsair gun firings (8) | fx; W, G, I. Rows 53-60 / 94-100 (`fx_muzz_ww2_30cal`) are fixed | Plane guns in 3p |
| `.../s/effect_muzzleflashgeneric_1p_s_04`, `.../s/effect_muzzleflashgeneric_3p_s_01`, `effects/weapons/tracers/effect_tracer_beachsniper` | `k98_firing`, `springfield1903_firing` | fx; W, G, I | Fire a K98 or a Springfield |

**Tool checks.** These apply to every row above.
- `bf1943_fx.py` prints `unresolved` (`fx.json`: 5 nulled and 5 missing, all from the palm branch repair; see 1.4).
- Then run these, which already exist and run in `rebuild_all.py`:
  - `qa_checks.py --only references,emitters`, which proves every staged reference resolves and every emitter's atlas image matches;
  - `ww2_level_checks.py <lv>`.

**In game.** Use the unattended playtest recipe (memory: `[dev] virtual_pad`, keyboard SendInput), with a RenderDoc capture where a flash is too short to judge by eye.

### 1.2 Not ported or not wired: real gaps with a plan

**1. `effects/weapons/rockettrails/effect_artillery_trail`, and `artydetonation` used as the out-of-bounds shell**
- **BF1943 use.**
  - `CombatAreaTriggerEntityData.DeserterProjectile` names `objects/weapons/projectiles/aoo_projectile` (Wake, Guadalcanal, Iwo Jima, Coral Sea).
  - `aoo_projectile` names `artillery_shell`, which names `artydetonation`, `effect_detonation_l_01` and `artillery_trail`.
- **What plays now:** nothing. The installed Wake and Guadalcanal levels have `DeserterProjectile` = null.
  - BFBC2 ships no `aoo_projectile`.
  - BFBC2 does ship a partition named `objects/weapons/projectiles/artillery_shell` (`nam_mp_007cq`, DICE's own), so the same-name rule stops BF1943's from being ported.
  - The `lvl` step still ported `effect_artillery_trail` for Guadalcanal and Iwo Jima. It is an orphan there (staged nowhere), and its `textures/effects/trails/smoketrail` is in neither game (nulled).
- **DICE precedent.** Of 283 DICE combat-area `DeserterProjectile` fields, 210 are null and 73 are `objects/weapons/projectiles/aoo_bullet/aoo_bullet`.
- **Plan.** This needs the user's ruling first: BF1943's shelling, DICE's `aoo_bullet`, or keep null.
  - **BF1943's shelling:**
    1. Port `aoo_projectile` and BF1943's `artillery_shell` through the projectile path (as `rg_projectiles.py` does, on DICE's `aoo_bullet` as template).
    2. Rename BF1943's shell (for example `.../artillery_shell_pacific`): a second partition named `artillery_shell` would collide with DICE's.
    3. Re-point the reference.
    4. Have `wake_level` keep `DeserterProjectile` (it resolves once ported).
  - **Verify:** `qa_checks references`. In game, leave the combat area for 10 s: shells land with the trail and the arty blast.

**2. `effects/weapons/soundeffects/air_raid_warningsound`**
- **BF1943 use:** `airraidbunker_wake_firing` / `airraidbunker_iwo_firing` (`FireSoundEffect`).
- **Why missing:** the air-raid bunker's spawner is left out (`wake_level.REQUIRED` `VehicleSpawnEntityData: 'Vehicle'`; `ww2_level_build` "the air-raid bunker's spawner left out"). This is part of G3.
- **Plan:** when G3 ports the bunker's firing, add the partition to `bf1943_fx.EFFECTS`. `effectport` hands its sound to `port_sounds` (a sound-only EffectAsset goes down the `walk` "sound" path).
- **Verify:** `fx.json` lists it under sounds, and the siren is heard when the bunker is triggered.

**3. `effects/gameplay/effect_clouds_03`**
- **BF1943 use:** `levels/coral_sea`.
- **Why missing:** Coral Sea is not built in today's `work\ww2` (there is no `coral_sea*` folder).
- **Plan:** `python ww2_level_build.py coral_sea fx`. `step_fx` collects every `effects/` reference of the level. No code change is needed.
- **Verify:** `coral_sea_fx\fx.json`, then Coral Sea's sky in game once it is installed.

**4. `.../trackssmoke/effect_trackssmoke_tarmac_01`**
- **BF1943 use:** the Materials_Xenon grids of Guadalcanal and Iwo Jima.
- **Status:**
  - Ported (`material_grid_guadal_canal` / `material_grid_iwo_jima_s`) but **not referenced**. The staged `GUADAL_CANAL/materials_xenon` names no BF1943 `trackssmoke_*` at all, only BFBC2's `fx/vehicles/groundinteraction/tracksmoke/fx_tracksmoke_*`.
  - On Wake, `effect_trackssmoke_dirt_01` is referenced.
  - So tracked vehicles on Guadalcanal and Iwo Jima tarmac play DICE's same-role track smoke.
- **Plan:** find in `material_grid.py` why the merge keeps BFBC2's track relations on these grids (not determined here), and decide BF1943 vs DICE.
- **Verify:** byte-search the staged `materials_xenon` for `trackssmoke_tarmac`. In game, drive the Sherman on the airstrip.

**5. `.../house/debris/wood/effect_woodensplinter_fresh_01`**
- **BF1943 use:** `warehouse_t01` (Iwo Jima).
- **Status:** ported by Iwo Jima's `lvl` step but orphaned. `warehouse_t01` is a twin (`bf1943_objects.TWINS` gives `ind_warehouse`, the user's D1 ruling), so DICE's destruction plays.
- **Root cause:** `ww2_level_build.step_fx` walks every object not in BFBC2:
  ```
  elif r.startswith(('objects/', level.res)) and r not in ctx.bc2 and not r.startswith('objects/vehicles/') ...
  ```
  The twinned BF1943 buildings are not in `bc2` under their own names, so their effects are collected.
- **Fix:** skip `bf1943_objects.TWINS` keys in that walk, as `new_objects()` already does.

**6. BF1943-only emitter fields: no BFBC2 field exists**

> **Correction (2026-11-14, checked against the data):** the "debris passes through the ground" reading below is
> wrong. Of Wake's 458 emitters only 28 set `OnCollisionEnable` true, all of them `debrishavok` emitters (brick, metal,
> wood and branch chunks thrown out by destruction), each with `KillParticleOnCollision` false and a threshold of
> 10. Those emitters spawn Havok mesh particles: `Mesh` plus `Physics` (`objects/mesh_particles/havokobjects/
> block_01_havok`), and Havok collides them with the world. DICE ships the same emitters in BFBC2 (1,621
> `debrishavok` partitions: same names, same Mesh and Physics references) without the three fields, and ours keep
> BF1943's Mesh and Physics. So the debris collides in our port as in DICE's. What BF1943's on-collision setting did
> with kill off (most likely an on-impact event above 10 m/s) has no field or exe name in BFBC2. Nothing to fix and no
> ruling needed.
- Across the 28 `bf1943_fx` effects, `fx.json` records "left out (BF1943 only)" for:
  - `EmitterTemplateData.OnCollisionEnable`, `KillParticleOnCollision` and `OnCollisionSpeedThreshold` (110 emitters each);
  - `ClipScaleAlphaThreshold` (110);
  - `*.ProcessorGroup` (on every processor type).
- BFBC2's `EmitterTemplateData` field list (catalogue) has none of them. The exe's identifier table has none of the names either (checked: `OnCollisionEnable`, `KillParticleOnCollision`, `ProcessorGroup` and `ClipScaleAlphaThreshold` are all absent).
- **Effect:** debris that BF1943 kills or stops on the ground passes through it in BFBC2. These are the "legacy emitter collision processors" in `EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md`.
- **Plan:**
  1. Count the emitters whose `OnCollisionEnable` is true (not counted here).
  2. For those, follow DICE's debris (`EmittableType` mesh with `Physics` / `PhysicsData`, as BFBC2's house debris emitters do), or shorten `Lifetime` so particles die near the ground.
  3. Get a user ruling, since this changes the look.

**7. Palm and beech branch meshes: null surface-shader references (low impact, verify)**
- `fx.json` shows 5 nulls on the palm branch repair: `objects/vegetation/shaders/palmtree/bark`, `barktop`, `frond_nontreeshader`, `cut` and `cutbroken`.
- The Guadalcanal and Iwo Jima `fx.json` files show 2 more on the beech branch: `beech/bark` and `leaves_nontreeshader`.
- `effectport.port`'s `resolve` accepts only ours, BFBC2's and the default normal map:
  ```
  resolve = lambda q: q.lower() in ours or q.lower() in bc2 or q.lower() == 'textures/effects/emittersystem/defaultnormalmap'
  ```
  So shader-database names are nulled. This is the same root cause as `WW2_FIELD_PARITY_AUDIT` Area 1 item 1, which was fixed for `bf1943_objects` with `shader()`.
- The mesh `.res` names its shaders by string, and the install gives the branch mesh shader coverage, so the drawing is probably unaffected.
- **Fix:** in `effectport`, accept a `shaders?/` folder reference that is a partition in neither game as a shader name (`bf1943_objects.shader`'s rule).
- **Verify:** `fx.json` shows 0 nulled.

### 1.3 DICE's own conversion plays: no action (DICE is the ground truth)

These BF1943 effects are referenced only by objects that DICE itself ships in BFBC2 (`sp_01` / `mp2_common`), with DICE's BFBC2 `fx/` effects put in their place. Our installs use DICE's partitions, as the conversion-depth rule asks.

| BF1943 effect | Referrer: what DICE's copy plays |
|---|---|
| `effect_shellejection_s_01`, `effect_tracer_test01`, `fx/weapons/muzzleflashes/generic/fx_muzz_generic_s_3p_03` | `m1garand_firing`: `fx_shellejection_s_right`, `fx_tracer_generic_s`, `fx_muzz_us_rif(_3p)`. `type5_firing`: `fx_muzz_ru_rif(_3p)`. Thompson / Nambu 100 / M1911: `fx_shellejection_xs_right`, `fx_tracer_generic_s` |
| `effect_tracer_s_red` | `nambu_pistol_firing`: no tracer in DICE's copy |
| `effect_detonation_s_01` | `us_pineapple_gren` / `jap_type97_gren` / `m1garand_rgl` firing: `fx/explostions/detonations/generic/fx_detonation_s` |
| `effect_detonation_m_01` | `expack_firing`: `fx_detonation_l`. `m18_firing`: `fx_soundonly_s` (DICE's value) |
| `effect_riflegrenade_smoke_s`, `effect_rl_smokeburst_s_01` | `m1garand_rgl_firing`, `m18_firing`: DICE's `fx_muzz_atlauncher(_3p)` and others |
| `effect_shellejection_m_01` (with `effect_muzzle_hmg` on the .30 cal) | `stationary_hmg_30cal/30cal_firing` (DICE's `sp_01`): `fx_muzz_ww2_30cal`, `fx_shellejection_l_right` |
| `effects/firesmoke/smokepillarsoft/effect_smokepillarsoft_m_01` | `aa_bofors_wreck` (DICE's `sp_01`): `fx/firesmoke/smokepillarsoft/fx_smokepillarsoft_m`, DICE's same-name `fx/` version. **E8 is closed** |

If the user ever wants BF1943's look on these: `bf1943_weapons` already has the mechanism. Its `STAND_INS` (`bf1943_weapons.py:204`) takes the donor's `Effect` / `TrailEffect` only where BF1943's will not resolve, so adding these effects to `bf1943_fx.EFFECTS` would make the ported weapons (K98, Springfield, M18) pick them up. DICE's own weapons would need an override pass.

### 1.4 Not applicable

- `effect_shellejection_l_01` and `effect_overheat_sound`: `ru_hmg_kord_firing`, in the tutorial only.
- `effect_tracer_sniper`: `bu_sni_m95_firing`, which no level reaches.

### 1.5 Corrections to the gap analysis

| Row | Correction |
|---|---|
| E2 | 6 of 7 ported and wired. `woodensplinter` is orphaned by the twin |
| E3 | `artydetonation` and `gasexplosion` l / m are ported. Detonation s / m are DICE-replaced |
| E4 | `poslight_big`, `fog_large` and `clouds_02` are ported. `clouds_03` waits for Coral Sea |
| E5 | Propeller spray and chassis / wheel tarmac are ported. Track tarmac is not referenced |
| E6 | 9 BF1943 effects are ported. The rest are DICE-replaced, tutorial-only, or `air_raid_warningsound` (G3) |
| E7 | Plane-start and the LCVP spray / streaks are ported |
| E8 | DICE-replaced |
| D4 and M13 | Closed |

**Process note.** `ww2_level_build.step_fx` collects only references starting `effects/`:
```
if r.startswith('effects/'):
```
A BF1943-only `fx/...` effect that a new level reaches would be missed. None is missed today: the `fx/` ones are in `bf1943_fx.EFFECTS`. **Fix:** test `('effects/', 'fx/')`.

## 2. Edge models

### 2.1 What BF1943 has

**Users.** Five BF1943 buildings hold a `GameSharedResources.EdgeModelInstances`, set in `StaticModelEntityData.EdgeModels`, together with `EdgeModelGenerationSettings` and `EdgeModelLodBox` (null).

| BF1943 building | Levels (reachability) | Edge meshes | Instances | Our build |
|---|---|---|---|---|
| `objects/architecture/beach/beachhouse_t01/beachhouse_t01` | W, G, I, tutorial | `stone_t02v01`, `stone_t02v02`, `stonecorner_t02`, `innerwall_stone_t02`, `roofstrip_t03v01` | 203 | Twin: DICE's `objects/buildings/house_12_14x8`, which uses DICE's `brick_t04*` edges |
| `.../beachhouse_t02/beachhouse_t02` | W, G, I, tutorial | the same 5 | 303 | **Ported** (`bf1943_objects`) |
| `.../factory_t01/factory_t01` | W, G, I, tutorial | `brick_t04v01`, `brick_t04v02`, `brickcorner_t04` | 336 | Twin: `ind_factory` (brick_t04) |
| `.../storeroom_t01/storeroom_t01` | W, G, tutorial | the same 3 brick | 105 | Twin: `storeroom` (brick_t04) |
| `.../warehouse_t01/warehouse_t01` | I | the same 3 brick | 367 | Twin: `ind_warehouse` (brick_t04) |

**The edge-model partitions.** They are `objects/edge_models/<name>/<name>` (`EdgeModelMeshData`: Mesh, plus Settings with angle / offset ranges, `PlacementType` and Probability) and `<name>_mesh` (`RigidMeshAsset`, 3 LODs, `ZOnlyMesh` true, `LodSettings systems/mesh/defaultmeshlodsettings`, one surface shader, `OcclusionTexture`). The resources are `_mesh.res` (RigidMeshSet), `_lod0-2_data.res` and `_lod0-2_soot.res`, all in `levels/guadal_canal/reduced-level-00.fbrb`.

**Other BF1943 edge-model data.**
- `textures/edge_models/edgemodels_t01v01_df` / `t01v02_df`.
- `textures/ambient_occlusion/edgemodels_occlusion_t02`.
- `systems/mesh/edgemodellodsetting` (50 / 100 / 150 / 200 / 250 m). No mesh references it: only the `levelreferencedassetsdata` lists name it.
- `objects/architecture/edgemodelbuildersettings/stones_3` / `bricks_2` and `<building>/edgemodelvolumes`. Every building names these, but BF1943 does not ship them (they are editor-time).

### 2.2 What BFBC2 has

- **DICE ships the same three brick edge models** in `levels/mp_common/level-00.fbrb` (`brick_t04v01` / `v02`, `brickcorner_t04`). The GUIDs are identical to BF1943's (for example `brick_t04v01_mesh` `7b28d565-...`), so this is DICE's conversion of the same asset.
- DICE also ships 20 more: `brick_t01*`, `innerwall_30*`, `floorpiece_t01v01`, `roofstrip_wood*` and others.
- **There is no stone, `innerwall_stone` or `roofstrip_t03` model.**

**DICE's layout differs from BF1943's only by:**
- the field `MemoryReportGroup`;
- on the mesh: `HighPriorityOccluderMesh`, `RadiosityMesh`, `RadiosityAlbedoTexture` and `UndergrowthShadowEnable`;
- `OcclusionTexture` pointing at `textures/ambient_occlusion/edgemodels_occlusion`;
- the shader `objects/architecture/shaders/edge_models/bricks_t01`;
- **no `_soot.res`**.

**DICE's own users.** 21 DICE buildings hold `EdgeModelInstances` (for example `objects/buildings/barn/barn`; `brick_t04` is used by `ind_factory`, `storeroom`, `ind_warehouse`, `house_12_14x8`, `ind_smallfactory` and others).
- `EdgeModelLodBox` is null on all 21.
- `EdgeModelGenerationSettings.SharedSettings` / `OrientationVolumes` name `objects/buildings/edgemodelbuildersettings/...` and `.../edgemodelvolumes`, which BFBC2 does not ship either. DICE keeps those references dangling.
- **LOD.** DICE's edge meshes use `DefaultMeshLodSettings` (named in the `.res`). `objects/architecture/_lod/edge_models` (45 / 75 / 150 m, `MinScreenArea` 0.015) exists, but the edge `.res` files do not name it.

### 2.3 Our port today

The edge-model part of `beachhouse_t02` (all three installs) is ported and resolves:
- `bf1943_objects` ports `objects/edge_models/{stone_t02v01, stone_t02v02, stonecorner_t02, innerwall_stone_t02, roofstrip_t03v01}`: meshport `.res`, LODs, soot through `soot.py`, and the partitions in **BFBC2's schema** (`MemoryReportGroup` and the other fields added).
- They are staged in `install`, `install_guadal_canal` and `install_iwo_jima_s` beside DICE's `brick_t04` etc. (for the twins).
- `beachhouse_t02`'s `EdgeModelInstances.Meshes` (5 items) resolve: **staged, GUID present**. D2's "dangling" and `WW2_FIELD_PARITY_AUDIT` item 5's "EdgeModelMeshData kept with BF1943's schema" are fixed.
- `systems/mesh/edgemodellodsetting` is ported and staged but unused, as in BF1943 (where only the reference lists name it). Keeping the edge meshes on `DefaultMeshLodSettings` is right: it is BF1943's value and DICE's.

Still open:

| Item | Current | DICE | Plan |
|---|---|---|---|
| `EdgeModelGenerationSettings.SharedSettings` / `OrientationVolumes` | null (`objects.json`: "nulled ... stones_3 / edgemodelvolumes: no BFBC2 value") | dangling references to unshipped editor partitions | Harmless (editor-time). For parity, keep the reference text as DICE does: a dbxport `keep_dangling` for these two fields. **Optional** |
| `stone_t02v01_mesh` / `v02` `OcclusionTexture` | null (`edgemodels_occlusion_t02` has a staged `.res` but no partition) | DICE's points at its `edgemodels_occlusion` partition | Port `textures/ambient_occlusion/edgemodels_occlusion_t02.dbx` (BF1943 has it) through `bf1943_objects`' resolve (a `textures/` partition next to its `.res`), or point at DICE's `edgemodels_occlusion` |
| Soot | Our edge meshes carry `_lod*_Soot.res`; DICE's edge meshes have none | none | Keep: `bf1943_objects` writes soot for every BF1943 LOD, proven on 30 twins |
| Surface shader `objects/architecture/shaders/edge_models/stone_t01` | a shader-database name (`translate_wiring.json` has `innerwall_stone_t02_mesh/.../stone_t01` entries) | `bricks_t01` | Verify with `qa_checks --only shaders` (Dx9 / 10 / 11 coverage of the 5 edge mesh sets) |
| Visual check | never seen in game | | A `wake_preview.py` / renderqa still of `beachhouse_t02`: the stone rim, the corner stones, the roof strip. In game, walk to a `beachhouse_t02` on Wake |
| `beachhouse_t01` twin look | DICE's house uses brick edges where BF1943's uses stone | | User's D1 ruling; mention only |

**Proof of the closed items.** The scratchpad's `edgecheck.py` re-checks every edge reference against each staging (partition and GUID).

## 3. Minimap objects (U4 / G16: "9 objects pruned")

**What the 9 are.** BF1943's `LevelData.MinimapSettings` holds two parallel arrays (identical on Wake, Guadalcanal, Iwo Jima and Coral Sea):
- **`ObjectsToReplace` (9):** `wake_1_mesh`, `wake_2_mesh`, `cliff_01_mesh`, `fill_tree_mesh`, `trenches/straight_18m_mesh`, `cliff_02_mesh`, `cliff_03_mesh`, `sp11_godrays/godray02_mesh`, and the level's sky dome (`skydome` / `gc_` / `ij_` / `cs_skydome_mesh`).
- **`MinimapObjects` (9):** `objects/ui/minimap_objects/empty_minimap/empty_minimap_mesh/3f0de368-a181-11dc-8b67-c027f2a1c345`, nine times.

This is the editor's minimap **bake** list: when it renders the top-down minimap texture, it swaps those meshes for an empty mesh (hides wakes, cliffs, god rays and the sky dome). `GenerateMinimap` is false in all four levels, so the game never uses it. These are not icons.

- **The placeholder ships in neither game.** `reachability.json` lists it as dangling in all 5 BF1943 levels, and BFBC2 has no `objects/ui/minimap_objects`.
- **DICE does the same:** `mp_006` and `mp_006cq` keep one `MinimapObjects` item with the same dangling GUID; 72 DICE levels have the array empty.

**Why pruned.** `wake_level.build` (also run for the other levels through `ww2_level_build level`) calls:
```
data, rep = dbxport.port(dbx.write(f), T, resolve, drop_types=DROP, prune=True, required=REQUIRED, catalogue=cat, ...)
```
An array of references loses the items that will not resolve (dbxport: "Arrays of references lose the items that will not resolve"), so `MinimapObjects` became `[]`.

**Side effect.** `ObjectsToReplace` keeps 8 (cliff_03 is gone; `godray02_mesh` became `objects/levelspecific_objects/sp_11/sp11_godrays/sp11_godrays_mesh`, a substitution), so the parallel arrays now differ (8 vs 0). This is harmless with `GenerateMinimap` false.

**Plan (S, optional).**
- Clear `ObjectsToReplace` as well, which is DICE's majority shape (`ObjectsToReplace` empty), or
- keep the 9 dangling references as DICE's `mp_006cq` does.

Nothing needs importing or converting. The minimap picture itself is ported: BF1943's `textures/ui/minimap/beach/wake` etc. through `minimap.py`.

**The actual minimap icons (U4) are a separate system.**
- Entity `HudIcon` / `MapMarker` / `ShowOnMinimap` fields, drawn from the HUD icon set.
- Since 279c6e0 the DLL runs WW2 levels on Vietnam's icon set (BFBC2 `icons0` / `icons_data` absent from `ww2_common`).
- BF1943's own `menu/minimap/icons0.res` (Xenon texture), `icons_data.dbx` and `minimap_icons.dbx` exist.
- If BF1943's minimap icons are wanted (as the user ruled for the HUD vehicle pictures, `bf1943_hud_icons.py`):
  1. convert `icons0` (`texture.convert`);
  2. map `icons_data`'s entries onto Vietnam's icon IDs as a new atlas in `ww2_common`;
  3. keep the DLL's mod choice.

  This is a new item for the user to rule on, not part of the "9 objects".

## Helper scripts and outputs (scratchpad `fxplan\`)

- `srcrefs.py` / `srcrefs.json`: BF1943 referrers of the 41 effects, plus the edge-model and minimap hits.
- `referrers.py` / `revrefs.json`: reverse references over `contentresearch\xml`.
- `fxstatus.py` / `fxstatus.json`: per effect, the port step, staging and staged referrers.
- `weaponfx.py`: BF1943 vs staged effect fields of the weapons, wrecks and projectiles.
- `edges.py` / `edges.json`: BF1943 edge models and their users, and BFBC2's edge entries.
- `bc2users.py` / `bc2users.json`: DICE's 21 `EdgeModelInstances` users.
- `edgecheck.py`: the installed edge-reference check.
- `dump.py`, `x\`, `bc2x\`: XML dumps (BF1943 levels, `beachhouse_t02`, edge models; DICE's `brick_t04v01`, barn, `_lod/edge_models`).

**Side effects of this research.**
- `dump.py`'s first run wrote an `x\` folder of XML dumps into `src\tools\ww2` (a relative path after `chdir`). It was moved to the scratchpad at once; `git status` shows nothing new there.
- `dbxcatalogue.load` was run once (about 4 minutes) and may have refreshed its own cache, as every build does.
