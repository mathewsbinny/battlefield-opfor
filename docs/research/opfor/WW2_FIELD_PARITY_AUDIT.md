# WW2 port audit: props, terrain, sky/weather and Havok, field by field against DICE (2026-11-09)

> Origin: project-opfor-bfbc2 `research/WW2_FIELD_PARITY_AUDIT.md`, last changed in commit 4d03444 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. The Havok w-lane defect (its Havok difference 2) was fixed the same day: DICE's rule is now reproduced bit-identically on all 299 model-group shapes ([HAVOK_AABB_W.md](HAVOK_AABB_W.md), suite commit 364c206). Still open as of 2026-11-28, not re-checked: the 47-pair physics-material remap (the user's call; see [PHYSICS_MATERIALS.md](PHYSICS_MATERIALS.md), [MATERIAL_SLOTS_RE.md](MATERIAL_SLOTS_RE.md)) and the 4.6.1 MOPP code. Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md).

This audit was read-only. Scripts and raw outputs are in the session scratchpad `parity\`; the outputs are in `parity\out` (havok_parity.json, props_fair.txt, veh_fair.txt, weather_rows.txt, terrain_hf.json, …).

DICE's side comes from `meshview.Index`, which reads stock bundles only. Floats were compared as binary values. The `-431602080` that shows in w lanes is DICE's padding fill, not a difference.

## Area 4: Havok

**Compared:**
- All 88 Havok files both games ship. Each was converted with the current `havokport.convert` and paired with DICE's object by object, walking pointers. Plain fields were checked to 1e-3. Also compared: vertex and index arrays, shape and triangle subparts, MOPP bytes, the wrapper material tables and motion state.
- The snapshot's 65 files, as a sanity sweep.
- Wake's 4 model-group havokassets, against mp_004 and mp_005.

**Verdict: the 4.6.1 → 5.5.0 field conversion is correct.**
- **Kurogane:** 62 of 62 objects pair. Vertices are 0.0 m apart, and inertia, centre of mass, radius and motion type are equal.
- **Zero and Corsair:** equal, except for subparts DICE merged.
- **Many props:** 0 bad fields, among them palmtree_01, gen_bomb, cruiseplatform, the garden furniture, razorwire and the small jetties.
- **ufloat8 velocity bytes:** correct (127 = 202.8, 82 = 10.21).
- **Not converted:** 6 `mesh_particles/havokobjects` files. The class-name template lacks `hkpBoxShape`, which is a template choice, not a converter fault.

**Differences:**
1. **DICE gave 47 of the 88 shared objects different physics materials.** Examples:
   - ladders: Metal → Metal + Metal_Seethrough;
   - harbour fences: ChickenWire → Metal_Seethrough;
   - box_medium, gardenchair, pallet and pileplanks → Wood_Banger;
   - jetties: Brick → Bridge;
   - oil drum → Metal + Metal_Light;
   - Zero: Aircraft_Airframe / Invisible → Metal_Light;
   - Bofors: gains Stationary_Metal_AA.

   This is DICE's re-authoring. Our BF1943-only objects keep BF1943's materials; all 35 resolve in the merged grid. The effect in game is on bullet penetration and banger destruction.
   - Optional fix (the user's call): a 47-pair remap applied to the wrapper hashes and `PartInfoDatas.MaterialName`.
   - Proof: `hk_wrapmat.py`.
2. **Wake's model-group havok has w = 0 where DICE writes other values.**
   - `ShapesSubpart.translation.w` is 0 on all 3,003 subparts; DICE writes 1.0 on every subpart of mp_004 and mp_005.
   - `hkExtendedMeshShape.aabbCenter.w` and `aabbHalfExtents.w` are 0; DICE has about 1, and 0.8 to 13.5 respectively.
   - Root cause: `havokport.py:388` (`shape_subparts_to_550`) keeps 4.6.1's 0, and `havokport.py:76` `AABB_W` doesn't include `hkExtendedMeshShape`. No shared file uses subparts, so the oracle never caught it.
   - Fix: w = 1.0 on translations, add the type to `AABB_W`, and derive halfExtents.w the way DICE does.
   - Proof: `hk_groups2.py`.
3. **The MOPP code is still BF1943's 4.6.1 build.**
   - On the Kurogane, the geometry is identical to DICE's, but only 4 of 12 MOPP codes are byte-equal. Across all files it's 104 of 273.
   - That points to the builder version (`havokport.py:213` sets only buildType).
   - Proof needed: decode or rebuild the MOPP code, and ray-cast both against the same triangles.
4. **DICE re-exports.** These are DICE data and only matter for copies Wake doesn't use:
   - sandbags are dynamic, 50 kg;
   - the Bofors' collision is more detailed and its centre of mass moved;
   - the Chi-Ha's collision was rebuilt;
   - the pillbox, fence and jetty vertices moved 0.09 to 1.1 m.
5. **Exporter leftovers, to ignore:** `HavokMaterial.hashName`, `embeddedTrianglesSubpart.userData`.

**Fine:** every snapshot file decodes, the quaternions are unit, no dynamic body has an inverse mass of 0, and motion and quality types match DICE's conventions.

## Area 1: props and objects (DBX)

**Compared:**
- **props_fair:** 256 shared object partitions, ported with the current dbxport on bf1943_objects' pool *minus* the same-named partition, then compared by GUID. Results:

  | Fields | Count |
  |---|---|
  | Same | 16,352 |
  | Differ because BF1943's value differs | 566 |
  | Differ because of a template value | 286 |
  | DICE-only | 434 |
  | Ours-only | 130 |

- **veh_fair:** the 50 shared vehicle partitions (12,626 fields the same). Also the snapshot's Zero, Corsair, Bofors and Kurogane directly against DICE's (6,555 the same).
- **objs_now:** the snapshot's 221 BF1943-only object partitions, re-ported with the current code.
- **schema:** each instance's field set checked against BFBC2's field set for its class.

**Differences, ranked by impact:**

1. **Template references substituted into ported objects.**
   - `beachhouse_t02.dbx` is placed on Wake. All 9 of its sub-object placements point to `objects/objects/boat_house/boat_house_base`, where BF1943 placed 6 shutters, a stove, a chimney and stone ground.
   - 40 `MeshShaderSetAsset.SurfaceShaders[].Shader` references in 15 meshes point to `objects/objects/boat_house/shaders/wallsbase`:
     - beachhouse_t02 ×8, poleground ×6, wreck_t01 ×5, wreck_t02 ×5;
     - com_bridge_t07 ×4, radarbunker ×2, godray02 ×2;
     - antennas, bouy, locker, signpost.
   - **Root cause:**
     - `bf1943_objects.py:110-112`: resolve() only accepts paths containing `/shaders/`, so `shaders_beach/...` and `.../shader/...` fail, as do objects nobody ports.
     - `dbxport.py:241`: when resolving fails, dbxport substitutes the template's value.
     - `bf1943_objects.py:137`: no `required=dbxport.REQUIRED`.
   - The same mechanism is behind the Sherman's horn, the missing engine sounds, and the substituted seat `PlayerEntryComponentData.AnimTree` (Zero, Corsair, LCVP, .30 cal). It also explains the substituted B-25 and Ki-21 `WeaponFiring` ×3 and `CameraComponentData.Mesh`.
   - **Fix:**
     - treat shader-folder targets that exist in neither game as shader-database names, as wake_level's `shader()` does;
     - pass `required` and `prune`;
     - have dbxport null or drop an unresolvable reference instead of copying the template's.
   - **Proof:** `objs_now` reports 0 substituted Shader, ReferencedObject and LodSettings, and no `boat_house` references remain.
2. **Ported LOD settings are unused.**
   - `systems/mesh/beachhouselodsettings_1`, `edgemodellodsetting` and `vegetation_lod1` are written, but the 5 mesh references were replaced with `defaultmeshlodsettings` (50/100 m instead of BF1943's 70/120 m).
   - Root cause: `bf1943_objects.py:164` ports the LOD settings after the partitions.
   - Fix: add the LOD-settings set to `ported` first.
3. **BF1943 enum spellings survive outside the hint fields.**
   - The Zero and Corsair have `SuppressVehicleInput[].ActionToSuppress` = `EIAPitch` / `EIARoll`; DICE has `EiaThrottle`. Enums resolve by name, so these suppress nothing.
   - The same goes for `EIUndefined` and `EIAThrottle` in the Daihatsu and in the Type 38, K98 and Springfield variants.
   - Root cause: `dbxport.py:146-149` `_values` only translates HintAction and HintLine.
   - Fix: apply EIA → Eia to every field whose template value is an EntryInputAction.
   - Proof: no `>EIA` or `EIUndefined` remains.
4. **One template per type fills fields from the wrong role.** `dbxport.py:53` takes the first instance of each type.
   - `FireInputAction`: the Zero's guns get EiaUndefined and its bombs EiaFire, the reverse of DICE's.
   - Camera Pitch/YawInputAction: EiaCameraPitch/Yaw where DICE has EiaPitch/EiaRoll.
   - The driver's `InputMapping` lands on the Kurogane's and Bofors' gunner seats.
   - `ActiveSpottedTime` is 20, where DICE's beach vehicles have 8.
   - Gas cylinders: `CoreRadius` 0.5 instead of 0, and `DisableStaticEntityOcclusion` false instead of true.
   - The Willys, Sherman, LCVP, B-25 and Ki-21 inherit these from the first vehicle in the pool; `gunner_input` only repairs the seats.
   - Fix: pick templates by role (InputAction, slot, seat), or at least report added fields whose value varies across the pool.
5. **Types kept with BF1943's schema because the pool has no donor for them.**
   - With the current code:
     - SkinnedMeshAsset ×5 and EdgeModelMeshData ×5, missing BFBC2 fields;
     - SkeletonAsset ×3, missing LODSettings;
     - the radar dish's AnimationAsset, AnimTreeData and ResultAnimTreeData. BFBC2 ships anim trees compiled, so the radar dish likely doesn't spin.
   - The Bofors' and .30 cal tripod's `WeaponData` lacks ReloadBehavior, AimHighIndirectPath and UseInaccuracyAtCloseRange, which affects bots.
   - Root cause: the pool at `bf1943_objects.py:46-53` names `wires/wire_13m_windy`, which holds no SkinnedMeshAsset. There are no edge-model, skeleton or anim-tree donors, and the vehicle pools have no WeaponData donor.
   - Fix: add a donor per missing type, and fail on "no BFBC2 template" instead of warning.
6. **The snapshot's bf1943_objects output is stale.**
   - The partitions date from 11-05, and 12 of 221 differ from what the current code writes.
   - `objects.json` is overwritten by every run, so a single-object run left it with 3 partitions.
   - Note: P0's rebuild re-runs it with `--wake`.
7. **Minor:** derived PartComponentName1/2 where DICE leaves them empty (8); OcclusionTexture and Sectorization substituted to null (9 and 1).

**DICE's own edits:** Wake deliberately keeps BF1943's values here.
- **Zero:** bullet damage 35 vs 30, rate of fire 400 vs 500, shot start 0 vs 15 m, auto-aim, material Aircraft_Airframe vs Attack_Helo.
- **Bofors:** Stationary_Metal vs Stationary_Metal_AA.
- **Props:** ObjectSet connections and health-state effects DICE added.

**Fine:** fields that don't depend on role; the rename, nested and enum mappings; hint texts and actions; the Zero's child-component transforms; the LOD and cull distances on shared props.

## Area 2: terrain

**Compared:** Wake's heightfield, material map, visual terrain and textures, converted in memory, against all 30 DICE terrains, decoded with the core terrain reader. The terrain DBX field ranges were compared too.

**Results:**
- **Heightfield:**
  - 2048 samples per side, bounds ±1024 × 0 to 1000 m, 1 m cells.
  - The offsets are monotone, and the tail layout matches DICE's.
  - Heights run from 165.9 to 243.8 m (median 183).
  - Bytes 0x28 and 0x2C are 0, as on all 30 DICE levels.
- **SizeXZ:** 2048 is right by coincidence: it was filled from mp_005's template. It should be derived from the heightfield.
- **Material map:** 4096 wide, 128 blocks, 10 materials stored as 4-bit indices (DICE uses at most 7). All 10 names are in the merged grid.
- **Visual terrain:** the same structure as mp_005.
- **Terrain DBX:** within DICE's ranges.

**Open items:**
1. **Undergrowth stand-in parameters.**
   - [8:10] are 0.3 where DICE always has 1.0 (0.7 on nam_mp_005).
   - [10] and [11] are 0.1 and 55, where mp_004's grass has 0.2 and 45.
   - `wake_install.py:1760` replaces only [4:8].
   - Fix: copy the whole 12-float block from the donor.
2. **Texture header flags.**
   - The mask-tile atlas has flags 2 where DICE always has 0.
   - `texture.convert` copies BF1943's flags, while DICE's PC copies of 113 of 198 shared BF1943 textures have bit 1 set. Bit 0 (sRGB) agrees.
   - Bit 1's meaning is unknown; the impact is probably low.

**Verdict:** structurally matches DICE.

## Area 3: sky and weather

**Compared:** all 47 snapshot weather partitions against all 2,663 DICE weather partitions (348 states): each numeric field against DICE's full range, and against the 5th to 95th percentile of the 66 multiplayer states.

**Outside every DICE state:**

| Field | Wake | DICE |
|---|---|---|
| Sky light `TopColor` (sunny_day) | 0.94 / 1.36 / 1.49 | Maximum 1.0; multiplayer median about 0.3 |
| `HazeColor` blue | 1.10 | Maximum 1.04 |
| `FogColor` (sunny_day, coral_sea) | 1 / 1 / 1 | Maximum 0.98 / 0.82 / 0.85 |
| DoF far scale | 1000 and 500 | 0 to 100 (DoF is disabled in both games, so harmless) |
| Cloud plane Krim | 0.28 | 1.6 to 2 |
| Cloud plane GlowSize | 0.24 to 0.97 | 0.40 to 0.78 |
| Cloud plane WrapAmount | 6.46 | Maximum 3.0 |
| Cloud plane ParallaxScale | 10 | 32 to 64 |
| Cloud plane LinearMask | 0 / 0 | 0.3 to 0.65 |
| Volumetric clouds | Off in all 3 Wake settings | On in all 27 DICE settings |

**Inside DICE's range, but outside the multiplayer 5 to 95 % band:**

| Field | Wake | Multiplayer band |
|---|---|---|
| Key light intensity | 6 | p95 is 4 |
| Soot fade | 50 / 75 | Median 200 / 300 |
| Zmax | 0.99 | Always 1 |
| HaloGain | 0 | Median 2 |
| Saturation (guadal_canal) | 1.04 | |

**Root cause:** BF1943's values were copied 1:1, but BF1943 lit them with `StaticOutdoorLightData.LightingModel = Lmt3Point`, and dbxport dropped that field as "BF1943 only". A sky term above 1 with haze and fog at white fits a 3-point model that normalises the sky differently. DICE never goes above 1.0, so this is a model or units difference, not an art choice.

**Fix, as a translation step in wake_level:**
- Scale TopColor so its brightest channel is at most 1.0 (about ×0.67 on sunny_day), keeping the hue.
- Clamp HazeColor and FogColor into DICE's range.
- Bring key light intensity down to 4 or less, and rebalance sun gain and exposure.
- Optionally, turn volumetric clouds on with mp_005's cloud block.

**Proof:** `weather2.py` finds nothing outside DICE's range. A screenshot against mp_004 at noon needs the game, so that step is the user's.

**Fine:** every other weather field is in range, the BFBC2-only fields come from mp_005, and WeatherSystem = 72 as on all 33 DICE levels.

## Top 10 by impact

1. Template references substituted into ported objects: beach-house sub-objects become boat-house bases, and 40 surface shaders point to `wallsbase`. The same mechanism is behind the horn, the engine sounds and the seat anim trees.
2. Weather lighting copied 1:1 although the `Lmt3Point` lighting model was dropped, so the sky, haze and fog are beyond every DICE state.
3. One template per type fills role-dependent fields from the wrong role.
4. `EIA*` enum spellings survive outside the hint fields.
5. Ported LOD settings are unused.
6. Types kept with BF1943's schema because the pool has no donor (SkinnedMeshAsset, EdgeModelMeshData, SkeletonAsset, the radar dish's anim tree, the turrets' WeaponData).
7. DICE's 47 physics-material changes on shared objects (optional remap).
8. The MOPP code is 4.6.1-built; whether it's valid in 5.5 is unproven.
9. Model-group subpart and AABB w = 0.
10. The undergrowth stand-in's [8:12] parameters, and texture flag bit 1.

## Undetermined

- Whether BFBC2 binds a shader through `SurfaceShaders.Shader` or by name in the shader database. This decides whether the `wallsbase` substitutions are visible.
- Whether the 9 boat-house copies survive the install.
- The `Lmt3Point` lighting equation.
- What texture flag bit 1 and undergrowth parameters [8:10] mean.
- Whether 4.6.1 MOPP code is valid in 5.5.
- What halfExtents.w on the model-group shapes means.
- Nothing was checked in game.
