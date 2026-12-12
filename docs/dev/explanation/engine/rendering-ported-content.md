# Rendering ported content: the Wake defect ledger

**Status:** written in KB1 (2026-11-28) from the Wake Island reviews of 2026-11-06 to 2026-11-15. The fixes were
made in project-opfor-bfbc2's Python pipeline (`<opfor>/src/tools/ww2/`) and the suite's translator, and carried into
the Rust core by rounds OR3a - OR3c (2026-11-22 / 23). No in-game check has been made since 2026-11-20.

When BF1943's Wake Island was first drawn by BFBC2's renderer, almost every visual fault came from a small number of
causes, each a place where the port kept something of the BFBC2 donor that did not fit BF1943's code or data. This
article lists those classes once, with the rule that now prevents each one, and the state of every symptom the
user reported. The dated reports stay as the sources, with their numbers and evidence. The renderer itself and the
translator are described in [rendering-shaders.md](rendering-and-shaders.md).

States: **seen fixed** (the user saw it fixed in game), **built** (installed and checked offline, never seen in
game), **open**, **superseded** (later work replaced the approach).

## 1. Defect classes

| # | Class | What went wrong | The fix and the rule now | State |
|---|---|---|---|---|
| C1 | Donor binding tables | Translated programs kept the donor's engine texture table, which bound the shadow map (id 38) and reflection cube (id 39) over live material slots: 146 Dx10 / 11 pixel records in 45 entries; the shoreline waves wrote black over the beach (RenderDoc frame 14374, draw 1848). | Tables generated from the compiled code's resource declarations (XSH-BIND-1). | built 2026-11-11; the black beach seen fixed 2026-11-12 (with C6) |
| C2 | Shadow atlas | BF1943 samples one cascade map at its own UVs; BFBC2's Dx10 / 11 objects read a three-quadrant atlas. A carrier-shaped shadow followed the camera. | The opt-in `pc_shadow_atlas` adapter (666 pixel records per database). | built 2026-11-11; the moving shadow **open** (not re-checked) |
| C3 | Visibility palette | BF1943's `boneMatrices` / `boneVectors` are either transforms or a palette whose `.x` is a visibility flag; the kind-9 path replaced both with world rows, so rotating an object could hide it (87 vertex shaders, 65 entries, 18 meshes: lamps, fences, huts, the bridge, antennas, vegetation). | World-row substitution only for matrix constants; a static visibility palette in the preview. | built 2026-11-11 |
| C4 | Program choice by offset | A program was picked by element offsets only; the Zero's propeller fetched its part index from a texture coordinate and drew inside the plane (49 layout records of 20 objects). | Programs picked by fetch format too (XSH-FETCH-1); `wake_audit` verdict FETCH. | built 2026-11-08 |
| C5 | Sampler addressing | The translator sent every fetch through sampler 1 and the project copied the donor's sampler states, so repeating textures clamped: stretched roofs and walls (beach houses, bunkers), dark bands on the bridge and corrugated fences, the stilt foundations (three of their materials live in Iwo Jima's database). | Per-texture sampler routing from BF1943's wrap / clamp records; the fidelity gate rejects donor addressing and searches every source level. | built 2026-11-12; **open** in game |
| C6 | Render state | Translated code kept the donor's opaque state `0x180`: the shoreline waves (BF1943 `0x981`), the bunker dirt overlay (`0x4183`, a pale rectangle under the openings), the sky dome (`0x981`). | BF1943's state restored per entry (`wake_shore`, the bunker adapter, `wake_sky`); the gate rejects opaque overlays. | seen fixed 2026-11-12 (beach, bunker) |
| C7 | Texture meaning | The optional grime pass repainted BF1943 source art (29 files); `Concrete_01_RGB` is two packed channels, not colour; native L8 textures missed channel adaptation. | Source art protected by default (four opt-in custom items); a linear RGBA16F concrete base reconstructed per mip; stock textures in the format lookup. | built 2026-11-11 / 12 |
| C8 | Lighting units | The weather adapter cut the key light 6 to 4 and raised exposure but left the bottom light, 1.5 times too strong relative to the sun. | One common factor on key, top, bottom and Enlighten light, its inverse on exposure (`normalise_outdoor_light`). | built 2026-11-11 |
| C9 | Donor water and sky | The ocean used Atacama's colour shader; the sky was Laguna Alta's panorama with extra cloud planes. | Wake's two ocean colour programs on native vertex and depth programs (128 of 128 fixture samples exact); BF1943's own dome and texture ("Option B"), then every map's dome translated. | water built 2026-11-12; Option B accepted by the user 2026-11-12; all domes 2026-11-15 |
| C10 | Particle atlases | Wake shipped mp_005's emitter atlases, but its emitters were authored against 13 other atlases (361 of 441 pointed elsewhere). | One merged atlas pair and the emitters re-pointed, proven image by image (`emitteratlas`, 2026-11-09). | built 2026-11-09 |
| C11 | Address-register timing | `MAXA` / `MAXAS` set a0 before the co-issued half read it: the first-person arms drew as shards, the flags' corners spiked, the Sherman's tracks tore. | Suite `7fc8903` (2026-11-15). | built 2026-11-15 (offline per-bone test palette) |
| C12 | Shared decals | The shared VehicleDecals layer printed lettering on the Willys' road-wheel rims. | A wheel-part mask on the one Willys metal entry (Dx10 / 11). | built 2026-11-11 |
| C13 | UI map passes | The combat-area overlay blacked out the pause map outside the play area; the image's clamped edges streaked. | The host's overlay skip (0x921CF7) and the Wake ocean state (0x921CDB), both in [rendering-shaders.md](rendering-and-shaders.md#3-host-side-render-patches); the ocean shader rebuilt as an `AlphaTexture` clone on 2026-11-13. | seen working 2026-11-13 (unattended check) |

The pattern behind all of them is the conversion-depth rule: every repair lives in its producer, and
`fidelity_checks.py`, the last step of OPFOR's `rebuild_all`, rejects each class's known bad state before any hash is
recorded ([CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md](../research/opfor/CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md)).

## 2. Still open (last record; no in-game check since 2026-11-20)
- **Terrain detail.** The installer disables 27 spline decals, 69 quad decals and 60 baked quad strips (roads, tracks,
  wet patches, oil, leaves) because the donor paths drew across the sky. Restoring them needs BF1943's decal
  materials handled properly.
- **Seabed shading.** Some terrain programs are still Isla Inocentes donors whose seabed height gates (about 65 m) do
  not match Wake's water level (215 m).
- **The extended hut's concrete base.** BF1943's BeachHouse_t02 names a StoneGround partition (GUID
  `15ec2cd2-5631-4cba-bfbe-5f0ab431db24`) that no shipped bundle defines, checked across all 85 bundles and 9,211 DBX
  copies. The t01 base is installed as a documented fallback (smaller footprint); fit and walkability unconfirmed.
- **Occupants seated but misaligned**, with no cause established (clip comparisons rule out corrupt clips);
  needs a controlled seat test.
- **The moving carrier-shaped shadow** (C2), **building textures before damage** (C5), and **flag hoisting** (C11)
  are unconfirmed in game.
- **Effects BFBC2 cannot express:** BF1943's aircraft-only flak proximity list (`VehicleDetonationTargets`), the
  emitters' `ClipScaleAlphaThreshold` and `OnCollisionSpeedThreshold`.
- **Dx9** draws donors in OPFOR's pipeline (see [rendering-shaders.md](rendering-and-shaders.md#24-the-dx9-port)).
  GFX-01 / GFX-01b (2026-12-07, the user's ruling: the setting stays `auto`): the BFBC1 and BF1943 era folders'
  `settings.ini` keep `DxVersion=auto`, which the game resolves to Dx11, then Dx10, then Dx9 (renderer start-up
  0x5EF3B0: `SelectedRenderer_None` and `Dx11` try the Dx11 renderer 0x5EED40, then Dx10 0x5EEF60, then Dx9
  0x5EF190). The host writes `auto` when it prepares the folder over a missing or invalid value and over a Dx9 copied
  from the base game's settings on first use; it never writes an explicit 11 or 10. A 9, 10 or 11 the player set later
  is kept; on Dx9 the Hub's era page and the host log show a one-line notice (also for BFBC2's folder when the
  Onslaught levels are installed). BFBC2 and Vietnam are unchanged.
  Rules: `opfor_vfs::gfx`; the notice goes when GFX-02 makes Dx9 faithful.
- **Look.** Wake's ambient effects (BF1943's clouds, fog and flies; BFBC2's mist and ambient-war set pieces) and the
  ported props' missing detail and dirt layers ([WW2_VISUAL_PARITY.md](../research/opfor/WW2_VISUAL_PARITY.md)
  sections 1 and 3) are improvement ideas, not defects; some clouds and fog came back with the effects port of
  2026-11-14 ([WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md](../plans/opfor/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md)).

## 3. Superseded statements in the reviews
Later work replaced these; the reviews still say the older thing.

| The review says | Now | Since |
|---|---|---|
| The carrier's landing craft are released on entry (the cradle's health cut from 100000 to 99999; standstill sleep disabled as a candidate) | The LCVP launches on the driver's throttle, as in BF1943 (OPFOR's DLL raises BF1943's event from the spawner; seen on Iwo Jima's carrier) | 2026-11-15 |
| Car horns removed from the Willys, Sherman and LCVP | Horns built (a driver horn weapon on the jeeps and LCVP; H on the tanks through the DLL) | 2026-11-15 |
| Three repair stations removed as unsupported | Ported on DICE's damage-area trigger with a negative rate | 2026-11-14 |
| The aircraft's low-health warning plays a null sound | The planes' warning built | 2026-11-15 |
| The Kurogane is DICE's native vehicle | Built from BF1943's own data | 2026-11-13 |
| The sky is Laguna Alta's panorama with Atacama's cloud planes | BF1943's own dome and translated programs (C9) | 2026-11-12 / 15 |
| The air-raid bunker spawner is omitted | The air raid is on its own branch, on hold in the Pacific War queue | 2026-11-19 (priority order) |
| Dx9 is not part of any update | Still true in OPFOR's pipeline; battlefield-opfor's install carries an out-of-tree Dx9 translation ([rendering-shaders.md](rendering-and-shaders.md#23-who-built-the-installed-databases)) | 2026-11-26 |

The hashes, test counts and `work/ww2/...` evidence folders the reviews cite are historical: the folders were deleted
on 2026-11-13 by the user's call, and the levels have been rebuilt many times since (WW2-ORC1, 2026-11-23).

## 4. The reviews, by class

| Report | Date | Classes and items |
|---|---|---|
| [WW2_VISUAL_PARITY.md](../research/opfor/WW2_VISUAL_PARITY.md) | 2026-11-06 / 08 | C4; detail layers, texture sizes, ambient effects, weather values; DICE's own conversions as ground truth |
| [EMITTER_ATLAS.md](../research/opfor/EMITTER_ATLAS.md) | 2026-11-09 | C10 |
| [WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md](../research/opfor/WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md) | 2026-11-11 | C1, C2; destruction half-instance programs; billboards |
| [WAKE_FOLLOWUP_FIXES_2026-11-11.md](../research/opfor/WAKE_FOLLOWUP_FIXES_2026-11-11.md) | 2026-11-11 | C3; view distance 10 km / 20 km; the cradle (superseded); F11 seat cycling |
| [WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md](../research/opfor/WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md) | 2026-11-11 | weather and LOD values against 14 stock maps |
| [WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md](../research/opfor/WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md) | 2026-11-11 | C7, C8 |
| [WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md](../research/opfor/WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md) | 2026-11-11 | C12 |
| [AA_WATER_WEATHERING_REVIEW_2026-11-11.md](../research/opfor/AA_WATER_WEATHERING_REVIEW_2026-11-11.md) | 2026-11-11 | C7 (weathering), C9 (water), C6 (shore) |
| [AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md](../research/opfor/AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md) | 2026-11-11 | the Bofors' recoil, muzzle, tracer and audio roots; unsupported emitter fields |
| [EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md](../research/opfor/EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md) | 2026-11-11 | audio `AudioConnections` rebuilt; AA arming; palm debris; fighter cameras; PC prompts |
| [WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md](../research/opfor/WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md) | 2026-11-12 | C9 (water) |
| [WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md](../research/opfor/WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md) | 2026-11-12 | C6 (waves); the shore's terrain cells; seabed gates (open) |
| [WAKE_SKY_COMPARISON_2026-11-12.md](../research/opfor/WAKE_SKY_COMPARISON_2026-11-12.md) | 2026-11-12 | C9 (sky): the hybrid against BF1943 |
| [WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md](../research/opfor/WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md) | 2026-11-12 | C9, C6 (sky state) |
| [WAKE_BUILDING_SAMPLERS_2026-11-12.md](../research/opfor/WAKE_BUILDING_SAMPLERS_2026-11-12.md) | 2026-11-12 | C5 (buildings), C7 (L8 lookup) |
| [WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md](../research/opfor/WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md) | 2026-11-12 | C5 (bridge, fence, foundations); the hut floor (open) |
| [WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md](../research/opfor/WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md) | 2026-11-12 | the t01 concrete fallback; occupant height (open) |
| [WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md](../research/opfor/WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md) | 2026-11-12 | the t02 base is an unresolved shipped reference |
| [WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md](../research/opfor/WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md) | 2026-11-12 | C6 (bunker); flags' skeleton and animation; the user's runtime confirmations |
| [WAKE_PAUSE_MAP_EDGES_2026-11-12.md](../research/opfor/WAKE_PAUSE_MAP_EDGES_2026-11-12.md) | 2026-11-12 / 13 | C13 (the ocean extension) |
| [WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md](../research/opfor/WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md) | 2026-11-12 | C13 (the overlay skip) |
| [WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md](../research/opfor/WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md) | 2026-11-12 | C13 (gated on the level, not the menu mode) |
| [WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md](../research/opfor/WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md) | 2026-11-12 | the donor and omission inventory behind section 2 |
| [CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md](../research/opfor/CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md) | 2026-11-12 | the producer rule and the fidelity gate |

Vehicle-seat and input reviews, not rendering, recorded with the rest of the Wake work:
[WAKE_VEHICLE_SEATED_POSE_2026-11-12.md](../research/opfor/WAKE_VEHICLE_SEATED_POSE_2026-11-12.md) (the soldiers'
third-person eye joints and eye mask), [WAKE_ALL_VEHICLE_POSE_AUDIT_2026-11-12.md](../research/opfor/WAKE_ALL_VEHICLE_POSE_AUDIT_2026-11-12.md)
(13 configurations, 32 seat entries, nothing missing),
[WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md](../research/opfor/WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md)
(seated but misaligned) and [WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md](../research/opfor/WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md)
(the .30 cal's null input concept; exits present). Their current state is in
[../eras/bf1943-pacific-war.md](../eras/bf1943.md) and the gap analysis.

## Sources
- The reports in section 4 (frozen; each carries a KB1 note on what is no longer true).
- [PACIFIC_GAP_ANALYSIS.md](../research/opfor/PACIFIC_GAP_ANALYSIS.md), its entries of 2026-11-13 to 2026-11-15 (the
  superseded rows); [QA_SWEEP_2026-11-14.md](../research/opfor/QA_SWEEP_2026-11-14.md).
- [WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md](../plans/opfor/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md).
- `<suite>/spec/transforms/shaders.md` (XSH-*), `<suite>/spec/formats/shaderdb.md` (SHDB-RS-1).
- Suite commit `7fc8903b` (2026-11-15); project-opfor-bfbc2 commits `c45fcb4`, `8deebdb`, `c5e442c` (2026-11-12 to
  15).
