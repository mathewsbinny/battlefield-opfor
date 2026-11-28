# Current Wake donors, substitutions and omissions audit (2026-11-12)

> **KB1 (2026-11-28):** partly stale. Since superseded: horns built and the planes' warning sound built (2026-11-15), repair stations ported (2026-11-14), the Kurogane from BF1943's data (2026-11-13), the sky on BF1943's own dome (2026-11-12 / 15), soldiers on BF1943's translated shaders on Dx10 / 11 (2026-11-15). Still open: the disabled terrain decals, the hut children, seat alignment; the air raid is on hold. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> **KB3 (2026-11-28):** the air raid is no longer only on hold: it becomes a battlefield-opfor host round on the
> rehosted engine's entity factory (BFBC-M4) for BF1943's entity classes, keeping its branch as reference (review
> decision AIRRAID; exact BF1943 fidelity). The hand-held weapons keep donor shaders as the default, translations
> switchable (K26, 2026-11-28). Current truth: [the ledger](../../engine/rendering-ported-content.md), [the Pacific
> War era article](../../eras/bf1943-pacific-war.md).

> Origin: project-opfor-bfbc2 `research/WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

This is an audit, not a new asset repair. No converter source, game assets, settings or installed bundles were changed by this pass. The current installed level is the bridge/fence sampler build, SHA-256 `133ac66b24daee6ba45d4a9ed5972d5c4b061adb511fda30620c45780dd85377`.

## Main conclusions

The project is a hybrid source port and native BFBC2 adaptation. It does not yet reproduce every source object, material or function. Broad statements that all converted visuals/functions are verified would be unjustified.

The clearest current omissions are the concrete-base/stove/chimney/shutter children of the extended hut; disabled terrain detail decals; the air-raid bunker spawner; vehicle horns; and source repair-station entities. Several are recorded in detailed logs or installer rules but do not fail the top-level fidelity gate. They are not all genuinely silent in the source code, but the user-facing build result does not adequately expose their fidelity cost.

The seat problem is now clarified by the user as **seated/crouched but misaligned**. The driver/pilot clips are not simply standing clips. Proper seat placement remains unverified and unresolved. See [the focused seat analysis](WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md).

## Scope and evidence

The diagnostic inspects 30 current producer JSON reports, the installed level's DX11 database, the latest translation wiring and current source assets. It compares 740 same-name source/custom partitions against the actual highest-priority loaded partition bytes, batching reads from the installed level and its common/startup bundles. Deleted markers are respected. Loaded means available to this map, not necessarily a visible placed instance or an executed runtime path. The GUID comparison covers same-name inputs; renamed partitions and fully replaced graphs require separate semantic mapping and are not certified by this comparison.

The raw report contains 4,632 template-selection lines, 10,484 added-field lines, 28 substitution lines, 46 left-out-instance lines, 1,219 other left-out lines and 57 nulling lines. These are log records, NOT unique object or defect counts. Many record schema adaptation or an initial conversion subsequently repaired. The audit checks current references before treating them as active substitutions.

A source/PC GUID comparison also produces thousands of differences. These must not be reported as thousands of missing objects: 6,619 concern reconstructed material-grid records, 773 concern reconstructed animation graphs, 79 are single-asset GUID replacement cases, and 16 concern replaced voice-trigger graphs. Of 84 residual unmatched instance IDs, 40 are dialog nodes in a different current common voice partition and 12 are records in rebuilt Garand variants; they require semantic mapping rather than a claim that visible assets vanished. The raw classifications are available for review. This is not a proof that every source object outside this scope survives.

## Whole-object replacements

The current producer explicitly maps nine building families to native BFBC2 assets. The level build report records 23 placements using these replacements. They have native geometry, destruction and shader dependencies; this is stronger substitution than using a native serialization template for a source mesh.

| BF1943 family | Current native replacement |
| --- | --- |
| Hangar_t01 | Buildings/Hangar |
| BeachHouse_t01 | Buildings/House_12_14x8 |
| Storeroom_t01 | Buildings/Storeroom |
| Airtower_t01 | Buildings/Airtower |
| Guardtower_t01 | Buildings/Guardtower |
| Warehouse_t01 | Buildings/IND_Warehouse |
| Factory_t01 | Buildings/IND_Factory, with the configured frame offset |
| RepairPlatform_t01 | Buildings/RepairPlatform |
| Bunker_1 | Buildings/Bunker_1 |

The existing two window .30-cal placements use the native campaign 30cal_window asset with the recently repaired multiplayer input pair. The Type 95 boat is a renamed native wooden rowboat, not a recovered BF1943-specific hull. The Daihatsu is a renamed LCVP. Both duplicate boat configurations have producer outputs but were not included in the last installed Wake vehicle inventory. The native Kurogane and Chi-Ha are also reused as complete native vehicles.

Terrain heightfield/geometry comes from BF1943, but the terrain surface rendering still uses BFBC2 adapters. The two undergrowth mesh stand-ins are native MP_004 grass and SP_01 fern; the installer applies their native parameter blocks at 38 recorded terrain uses. The sky panorama/static atmosphere setup uses Laguna Alta assets. Native seafloor/terrain-layer behavior and packed-concrete base-albedo adaptation remain fidelity limits documented in the terrain review. The latest water rendering is a source-shader adaptation and should not be described merely as an unchanged native water donor.

## Material and texture donors

Thirty-nine mesh paths are explicitly configured to retain DICE shaders in `src/tools/ww2/twin_shaders.json`. These include palm meshes, construction/wood/metal debris, neutral flag, jetty meshes, pillbox, crates/furniture/pallets, aircraft, Kurogane, Bofors, .30 cal, Chi-Ha body/tracks and the large antenna. This is a configuration count, not 39 separately observed placements. The full list with reasons is in the source configuration and the JSON summary.

Sixty-four explicit clone-manifest entries identify native donor materials for custom assets, including the soldiers and weapon adaptations. A clone manifest describes origin; its existence alone does not establish that all donor code or textures survive a later translation. Soldier materials still deliberately use native campaign shading with source/custom texture mappings and some flat normal/white/specular resources.

The audit selects 579 installed material entries for the import review: entries with a same-name source definition, explicit clone-manifest targets, or native replacement-building prefixes. Of these, 150 have fully matched source-translation **vertex** wiring, five have mixed vertex provenance and 424 do not match the inspected translated-vertex fingerprints. These counts are NOT equivalent to 424 bad donors. Native building replacements account for 150 of the last category, explicit clone materials for 64, and source-defined materials without a matched translated vertex for 210. Terrain, particle, weapon and deliberately retained native paths are represented. The separate source-water adapter can retain a native vertex path while adapting source pixel behavior. Vertex provenance does not certify complete pixel/render-state/texture fidelity.

Within that material scope, referenced texture names classify as:

* 188 names present among producer resources;
* 123 reused native names that also exist in the source;
* 99 native/engine/adapter names without a same-name source resource.

These categories report name/provenance availability, not a full pixel-equivalence test or a count of wrong textures. Producer-resource presence is not a whole-resource byte proof for each file. Native same-name reuse can be valid, higher resolution or visually different; it must be evaluated individually. Examples include Kurogane_D/N, Bofors_D/N, 30cal_D/N, ChiHa_NM, VehicleDecals, Garand and M1911 texture resources. The shared flat Unoccluded map is still referenced by the Sherman cockpit glass donor; flat soldier normal/white maps remain in selected eye/leaf materials.

All import-scope material entries (`<opfor>/work/ww2/seat-provenance-20261112/shader-import-scope.csv`) and all import-scope texture references (`<opfor>/work/ww2/seat-provenance-20261112/texture-import-scope.csv`) list each entry/name rather than relying on examples. The complete loaded-database inventories are also available as `shader-provenance.csv` and `texture-provenance.csv`.

## Objects and functionality omitted or suppressed

### Extended hut children

Nine Entity.ReferenceObjectData children are absent from the converted BeachHouse_t02 blueprint:

* one t02 StoneGround concrete base;
* one stove;
* one chimney;
* six shutter placements referencing one shutter asset.

All nine are reported in the detailed object conversion log. These are nine child instances / four target asset names, not nine entire buildings. The missing concrete-base target cannot be found by name or GUID in the inspected source set. The smaller hut's base exists but has a different footprint; it was not substituted blindly. This remains a candidate related to the user's missing concrete perimeter and falling through, pending identification of the actual affected hut and its object-set/collision state.

### Terrain detail

The current installed terrain has null material references on 27 spline-decal records and 69 quad-decal records, plus null spline references on the 27 spline records. The installer explicitly disables these unsupported paths. The material names cover Wake dirt road and dark track, trash, wet patches, leaves, oil puddles and tyre tracks. It also zeroes 60 baked quad-decal render strips in the VisualTerrain. These counts are different representations of detail and must not be added together as unique missing objects. Ordinary terrain geometry and base layers remain.

This is a significant appearance/fidelity gap, even though the disabled paths once prevented malformed donor geometry/shaders from drawing across the sky. Restoring it requires correct source decal/material handling, not simply enabling the currently incompatible records.

### World gameplay and vehicle features

The source air-raid bunker VehicleSpawnEntityData is omitted because `objects/vehicles/beach/bombingraid/airraidbunker_wake` is unavailable. Generated B-25/Ki-21 assets do not mean the gameplay chain is installed or complete. Three source RepairStationEntityData instances are removed as unsupported classes; this is distinct from handheld wrench repair. CarHornComponentData is removed from the Willys, Sherman and LCVP. Aircraft source HUD-tracker components are removed. Source hot-zone/DMZ/session/trial classes are adapted or omitted; some functions have separate local replacements, so an absent source class is not by itself proof that the whole feature vanished.

The original skydome placement is removed by an explicit installer rule and the panorama is replaced. Forty source dialog-node GUIDs are not present in the currently loaded common VO partition; the native/custom voice setup requires semantic coverage review, not a blanket conclusion that those 40 lines are silent.

The two aircraft currently point their low-health warning sound at a null-sound effect. This is a real active substitution. In contrast, the detailed logs' old AA native firing/tracer replacements and bare Mi-24/PBR pilot/driver trees are superseded: current AA references use repaired source effects, and aircraft/LCVP use cloned trees with source clips. The .30-cal tripod's KORD-window pose tree remains an active donor.

### Missing auxiliary rendering resources

The installer reports nine mesh flags disabled where no corresponding resource is available: several boulder/cliff occluders, the imported hut occluder, and bunker occluder/irradiance flags. These are auxiliary render features, not nine deleted visible meshes. Current install unresolved-reference counts remain four custom and 69 stock; these refer to partitions/dependencies and are not an object-loss count.

## What is and is not silent

The nine hut child omissions and the source gameplay-class removals are mostly explicit in detailed logs. Terrain detail suppression, sky replacement, undergrowth and missing auxiliary-resource changes are explicit installer rules or report lines. However, an overall successful install/fidelity gate currently does not communicate their severity or completeness to the user. That is a real reporting/acceptance gap.

Old conversion logs can also falsely suggest a donor remains after a later repair. Therefore a high-level audit should use final installed references, display missing physical children/disabled feature families prominently, and label exemptions. This pass produces that evidence but does not change the release policy or silently enable incompatible content.

## Priorities

1. Identify and restore the concrete-perimeter collision/asset path for the affected hut.
2. Reproduce the confirmed seated-but-misaligned symptom in a known driver seat; compare the same native vehicle with the custom soldier and a native soldier before changing offsets.
3. Recover source terrain decal/material paths and the deliberately suppressed baked strips.
4. Review explicit pose/whole-object donors and the silent aircraft warning sound, then the source repair-station/air-raid chains.
5. Make final omissions and active substitutions part of a persistent, severity-labelled build manifest, separate from compatibility schema defaults and historical conversion steps.

Evidence directory: `work/ww2/seat-provenance-20261112`. Key machine-readable files: `asset-summary.json`, `conversion-records.csv`, `world-object-omissions.csv`, `missing-instances.json`, `nulled-references.json`, `clone-manifests.json`, shader/texture CSVs, `pose-metrics.json`, `source-native-pose-comparison.json` and `kurogane-anchor-comparison.json`. The diagnostic scripts are retained for repeatable read-only audits. No new game rebuild or source-code test run was needed because this pass changes only audit artifacts.

## Evidence folder removed 2026-11-13

`work/ww2/seat-provenance-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
