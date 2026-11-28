# Wake visibility and remaining fidelity gaps - 2026-11-11

> **KB1 (2026-11-28):** partly stale. The 14-map value comparison stands. Wake's values changed the same day (ViewDistance 10,000, WorldViewDistance 20,000). Of its open gaps: the black coast was seen fixed (2026-11-12); the boat release is superseded (throttle release, 2026-11-15); the measured-visibility audit, the following shadow and the unsupported AA / emitter fields are still open. Current truth: [the ledger](../../engine/rendering-ported-content.md).

> **KB3 (2026-11-28):** the boat's throttle release is OPFOR DLL code, to be carried to the battlefield-opfor host
> (review decision PAC-SYSTEMS). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md`, last changed in commit b774cd1 2026-11-12, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Read-only analysis of the current installed-build staging and native PC game assets. No game assets, converter source or installed settings were changed for this comparison. Raw evidence: `work/ww2/view-distance-audit-20261111`.

## Comparison method

Resolved each level's weather entity, Settings.ActiveState, WeatherSystem.States entry and exact state GUID. Compared Wake with ten base-game map IDs (mp_001 through mp_008, mp_009cq and mp_012cq), plus Oasis, Harvest Day and two Vietnam maps. These are initially selected weather states, not runtime measurements of any subsequent event-driven weather transition. Native index reads stock assets; Wake reads current install staging. Renderer field names and stored numbers below do not establish their exact runtime culling semantics or engine/user quality multipliers.

## Active-state values

| Map ID | ViewDistance | WorldViewDistance | LOD scale | Overgrowth LOD scale | Transparent fade end | Low-res shadow multiplier |
|---|---:|---:|---:|---:|---:|---:|
| wake_island_s | 5000 | 6000 | 1.1 | 1.1 | 800 | 2 |
| mp_001 | 150 | 8000 | 1 | 1 | 200 | 3 |
| mp_002 | 150 | 2500 | 1 | 1 | 2000 | 3 |
| mp_003 | 10000 | 10000 | 1 | 1 | 2000 | 3 |
| mp_004 | 450 | 2000 | 1.1 | 1.1 | 2000 | 3 |
| mp_005 | 10000 | 20000 | 1 | 1 | 2000 | 3 |
| mp_006 | 10000 | 10000 | 1 | 1 | 2000 | 3 |
| mp_007 | 10000 | 10000 | 1 | 1 | 2000 | 3 |
| mp_008 | 300 | 5000 | 1 | 1 | 20000 | 3 |
| mp_009cq | 10000 | 20000 | 1 | 1 | 2000 | 3 |
| mp_012cq | 85 | 3500 | 1 | 1 | 2500 | 1 |
| bc1_oasis_cq | 10000 | 20000 | 1 | 1 | 2000 | 3 |
| bc1_harvest_day_cq | 130 | 3400 | 1.1 | 1 | 1000 | 3 |
| nam_mp_002cq | 30 | 1300 | 1.1 | 1.1 | 100 | 1 |
| nam_mp_003cq | 50 | 4500 | 1.1 | 1.1 | 100 | 3 |

Wake's ViewDistance 5,000, WorldViewDistance 6,000 and transparent fade end 800 match BF1943's original sunny_day values. The original source state has no LodDistanceScale or OvergrowthLodDistanceScale fields; the PC state's 1.1 scales are compatibility/template values, not copied source fields.

The ten-map base-game sample has WorldViewDistance 2,000-20,000, median 9,000. Across all fourteen native maps the range is 1,300-20,000, median 6,500. Wake is within the native range and close to the mixed sample median, below the larger world-distance settings. Comparing only against mp_004 (2,000) would misleadingly suggest Wake is universally three times longer-ranged. There is no single typical native view distance.

The core maps' ViewDistance field ranges from 85 to 10,000; it must not be equated to one hard cutoff for everything visible. Wake's 1.1 LOD scales are within native practice (most core samples use 1.0). The raw +10% does not by itself prove +10% of actual visible distance. Its transparent fade end 800 is earlier than the core median 2,000, although native values range 200-20,000. Individual emitters and meshes impose additional limits.

Wake ShadowViewDistance is -1, as on many native states. This is not proof of unlimited shadows; camera/default settings and engine quality still need tracing. Its low-resolution shadow multiplier is 2 versus 3 on most sampled maps (some use 1). The same ApplyFog=false appears on every sampled initial state, so that field alone does not establish an absence of fog or quantify visibility.

## Per-asset checks

- Installed beachhouse_t02_mesh points to systems/mesh/beachhouselodsettings_1: first thresholds 70 and 120, not the generic default 50 and 100. The previously documented lost-reference bug is not present in this checked asset.
- Landing craft settings store 100 / 150 / 200 / 1,000 for the first four distances, with four mesh LODs. These are authored LOD fields, not evidence that the entire boat disappears at exactly 1,000.
- The generic PC LOD asset stores 50 / 100 / 150 / 200 / 250. Model-specific overrides, screen area, map scales and quality settings prevent treating that as a map-wide cutoff.
- Loaded effect data contains CullDistance, MaxSpawnDistance, MinScreenArea, MeshCullingDistance and particle light fade limits. Atlas image fidelity and graph closure do not prove these thresholds or billboard transitions behave like BF1943.

## Gaps still open

1. No end-to-end measured visibility/LOD/billboard audit yet: representative trees, buildings, carriers, moving vehicles and effects need observations at known distances and matched game quality settings, including aircraft altitude and zoom. Shader/layout coverage is a prerequisite, not proof of correct transition distances.
2. Remaining coastline/bridge black regions and following shadow need another runtime check after the latest shadow repair. Building/vehicle destruction must be retested; the bazooka crash is not declared conclusively resolved.
3. Source-only emitter collision processors and aircraft-only AA proximity filtering are not reproduced. The AA arming adjustment still needs gameplay confirmation.
4. Arisaka and other firing/bolt/reload audio must be heard in-game. On-demand wave metadata and valid graphs do not verify every runtime request/event.
5. Plane free-look/flight and landing craft release remain runtime checks; the boat sleep change is explicitly a mitigation candidate rather than restored source throttle behavior.
6. Some imported materials still use PC donor shaders; some groundcover and cloud data are deliberate native substitutes, and lighting uses compatibility range adjustments rather than a fully reconstructed BF1943 lighting model. These remain source-fidelity limits even where assets load and render correctly.

Increasing one global view-distance field is not a demonstrated fix for black patches, wrong textures, billboard glitches or camera-relative shadows. The next visibility investigation should measure the individual transition that fails before adjusting that asset or its renderer settings.


## Subsequent installed follow-up

See [Wake follow-up fixes](WAKE_FOLLOWUP_FIXES_2026-11-11.md): the requested maximum view distances are now installed, the static visibility-palette bug has been corrected, the carrier-cradle indestructibility threshold is fixed, and saved vehicle profiles now provide F11 seat cycling. Earlier values/statuses in this report describe the preceding snapshot. Runtime and Willys-specific uncertainties are recorded in the follow-up.
