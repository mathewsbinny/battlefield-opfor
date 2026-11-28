# Wake terrain colour investigation - 2026-11-11

> **KB1 (2026-11-28):** current as a record (C7, C8); the remaining coastal black patches were seen fixed on 2026-11-12 (C1 + C6, [WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md](WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md)). Full BF1943 terrain shading equivalence is still not claimed: Wake's 34 patch entries are translated on Dx10 / 11 since 2026-11-12 (OPFOR c45fcb4), which postdates this review's "BFBC2 adapters". Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

## Outcome

Confirmed and corrected three conversion/adaptation problems: optional weathering altered source ground artwork; packed concrete channels were bound as ordinary RGB albedo; and exposure compensation amplified bottom hemisphere light relative to the key light. This is a correction of demonstrated inputs and lighting ratios, not a claim that native BFBC2 terrain shaders now reproduce every BF1943 terrain operation. Runtime confirmation of overall appearance and the remaining coastal black patches is still required.

## Terrain provenance

The island heightfield, material map, patch layout/mask atlas, visual terrain, visual water and water mesh are converted from BF1943. The installer packages 18 converted terrain resources. The surface shaders are BFBC2 adapters: Isla Inocentes terrain shaders, BFBC2 water/road shaders, and two donor undergrowth mesh families (beach grass and fern). The island is not a replacement BFBC2 heightfield.

## Source colour and texture findings

Original terrain diffuse headers retain their source sRGB flag. Wake_Intensitymap is linear (flag zero), not inadvertently sRGB-decoded. Its bytes match fresh BF1943 conversion exactly. Grass and sand also match fresh conversion exactly. Gravel hard, gravel mud and rock differ because the optional grime pass modified their output; the shared packed concrete resource had been weathered too. The texture comparison covers complete resource bytes, with decoded level-zero differences recorded separately in texture-comparison.json.

The terrain adapter now names six dedicated SourceGround textures produced directly from BF1943 data on every build. Five retain fresh conversion bytes, all source mips and original flags. They bypass the optional weathering pass; object/vehicle weathering and original shared resources are preserved. DirtYard, Destr and Cliffs therefore regain their source artwork without removing optional weathering from unrelated assets. SourceGround grass and sand are visually unchanged.

### Packed concrete

Concrete_01_RGB is sRGB DXT5 with an empty blue colour channel. In the source terrain shader its red and green channels are inputs to colour reconstruction, not final RGB. The base reconstruction is linear R * G * (5.781, 6.741, 7.117), before separate procedural detail and intensity modulation. All six source main-pass concrete programs contain that tint, across three patch entries. Previously the PC donor sampled the packed resource as final RGB, leaving the blue component zero and producing an inappropriate yellow/green input.

The ground-only concrete alias reconstructs that base for every source mip into linear RGBA16F. This avoids clipping HDR values, an extra sRGB decode and lossy BC recompression. It refuses an unexpected source format, nonempty packed blue channel or changed source tint. Original packed data remains available to source-translated shaders. Native donor consumers sample its colour components. A GPU arithmetic fixture checks the reconstructed colour and complete mip chain.

This bake is a base-albedo adaptation, not the complete original procedural shader: the original detail modulation, intensity blend and blend/filter ordering are not reproduced by this bake. Multiplication before filtering differs from the source's multiplication after sampling. The native donor still performs its own layer blending and lighting. These are remaining fidelity limitations, not silently treated as exact equivalence. The inspected source grass shader also contains height-dependent palette operations; copying its diffuse texture alone does not reproduce those operations. Replacing the full terrain shader path requires mapping its dynamic terrain constants and mask bindings, whose layouts differ from the donor (recorded in terrain-constant-layouts.json).

Terrain texture inputs before and after; not an in-game frame (`<opfor>/work/ww2/terrain-colour-20261111/terrain-inputs-before-after.png`)

## Lighting normalization defect

The earlier weather adapter reduced the sunny-day key intensity from 6 to 4 and compensated exposure from 1..1.2 to 1.5..1.8. TopColor was reduced separately, but BottomColorIntensity stayed at 0.8. At the compensated exposure bounds that makes bottom hemisphere light 1.5 times its source contribution relative to sunlight. It is a concrete change in lighting balance that can flatten contrast; it does not by itself prove the cause of every muted colour reported in-game.

normalise_outdoor_light now uses one common factor constrained by both key intensity and TopColor limits, applies it to key/top/bottom/enlighten lighting, and uses the inverse factor for exposure. Sunny-day factor is 2/3; BottomColorIntensity becomes approximately 0.533333. The source key/top/bottom ratios are retained. Sun-disc gain receives the same scale as before; saturation, contrast, brightness and gamma are preserved. Sunny-day source/installed Saturation is (1, 0.95, 0.95), MiddleGray is 0.03: this investigation did not add a saturation boost or change MiddleGray.

A regression verifies exposed key/top/bottom values equal the input values within float tolerance, preserves the fourth colour lane and checks idempotence. The regenerated weather fields are derived from source data, not repeatedly scaled from previous converted outputs.

Fog/haze limits, BFBC2's different lighting model and tone-mapping response remain compatibility assumptions. Matching BFBC2 parameter ranges alone does not prove original BF1943 appearance.

## Coastal black patches

Earlier capture evidence identified shoreline wake_scroll draws binding shadow/reflection resources over material slots and writing black over the coast. That defect was repaired in the earlier build. This audit reads the installed Dx11 database: both wake_1/wake_2 entries, all eight main program records, have engine texture tables matching the compiled shader resources. They have material textures at t0/t1/t2 and no shadow/reflection engine binding. The earlier binding defect has not returned.

There is no new post-fix capture identifying every remaining black patch. This investigation does not establish a new cause or claim those remaining patches are fixed. A current in-game draw/capture is needed to distinguish shoreline overlay, terrain material/mask, water or shadow contributions. Shader-table verification alone cannot establish the actual runtime resources bound to a particular pixel.

## Validation and installation

133 project quick tests passed, zero failed, six skipped, including four new terrain/light tests. New module and tests pass Ruff. Generated Dx9/10/11 databases pass structural checks. Ground retargeting preserves all shader code, program IDs, keys and unrelated parameter references; shared blocks are copied before patch-only replacement. Existing Willys/visibility/shadow fixes are preserved. Before-generated and before-install backups are under work/ww2/terrain-colour-20261111.

The normal installer completed successfully (verify: ok). Read-back of the actual installed bundle confirms all six ground aliases match their generated resources, all 34 Wake terrain patch entries on each of Dx9/10/11 have only the expected texture-field changes, and every shader code blob, program ID and key is preserved. Other material parameter references are unchanged. The terrain bundle itself is byte-identical to the preceding installed build: this pass changes its surface inputs and weather, not the island geometry or masks.

Sunny-day BottomColorIntensity reads back as 0.53333336; Saturation remains (1, 0.95, 0.95). ViewDistance 10000 / WorldViewDistance 20000 and carrier-cradle shell Health 99999 are preserved. Preserved shader code also retains the Willys wheel, visibility and shadow-atlas corrections.

Installed level SHA-256: `1badb487b984d8b549e3f0ac044fdca2a8f49df679de8e975f72f5e8fde91039`.

Evidence: work/ww2/terrain-colour-20261111/post-install-verification.json and rebuild-install.log. No game was launched. Next playtest should compare the runway/concrete, gravel/rock ground patterns, shadowed ground and coastal patches. Full BF1943 terrain shader equivalence and a verified diagnosis of every remaining black patch are still outstanding.

## Evidence folder removed 2026-11-13

`work/ww2/terrain-colour-20261111` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
