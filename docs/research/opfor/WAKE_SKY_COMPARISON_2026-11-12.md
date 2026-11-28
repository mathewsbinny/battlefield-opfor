# Wake hybrid sky versus original BF1943 — 2026-11-12

> **KB1 (2026-11-28):** superseded by [WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md](WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md): the hybrid it measures was replaced by BF1943's own dome the same day. Kept for its BF1943 / hybrid value tables. Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_SKY_COMPARISON_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The source artwork and render path differ substantially from the installed hybrid. The user's flatter, brighter-blue description is consistent with these differences. This is an asset/configuration/shader comparison, not a matched-camera full-frame comparison or GPU performance benchmark. No game assets or conversion code were changed.

Source and donor panorama inputs (`<opfor>/work/ww2/sky-comparison-20261112/sky-texture-comparison.png`)

The image above shows decoded RGB inputs, not screenshots. The source shader uses texture alpha and a colorScale input, and the hybrid uses separate masking, panoramic UV selection, additional clouds and HDR processing. Their final on-screen brightness cannot be read directly from the raw PNGs. In particular, the hybrid's PanoramicUVMaxY is 0.256, so the full donor photograph is not displayed as an unmodified rectangle around the horizon.

## Observed differences

| Component | Original BF1943 Wake | Installed hybrid |
|---|---|---|
| Main authored sky image | `Objects/Beach_Objects/skydome/textures/sky_1`: saturated blue gradient, small white horizon clouds | Laguna Alta `MP03_Sky_01`: much greyer, with more cloud structure and a warm bright region in the complete input image |
| Image representation | 2048 × 512, DXT5, sRGB flag, 12 mip levels | 2048 × 512, DXT5, sRGB flag, one mip level |
| Authored skydome | Placed original mesh; about 6.6 km wide and 3.09 km high in local bounds | Original placement explicitly removed by installer |
| Source skydome color shader | Two inspected visible-color variants sample the sky RGB and alpha with time-dependent distortion and multiply by colorScale | Replaced by native weather/panorama rendering; these source color programs are not the current visible-sky implementation |
| Cloud-plane enable | `VolumetricCloudsEnable=false` | Explicitly changed to true |
| Extra cloud-plane parameters | Present in the original schema, but that rendering path is disabled for Wake | Atacama/MP_005 day cloud-plane block, with linear mask 0.3–0.6 and parallax scale 64 |
| Panoramic layer | No PanoramicCloudLayer in source static/dynamic cloud data | Laguna Alta texture plus separate alpha texture and donor panoramic UV mapping |
| Atmosphere | Source DynamicSkyData and weather settings; original lighting-model field is Lmt3Point | Source dynamic sky values mostly retained, with adapted lighting/exposure/haze and native static cloud/outdoor-light/fog setup |

The source shader's water-wave texture name is an actual distortion input, not evidence that the sky material was incorrectly bound to water: it offsets sky UVs using time-dependent terms. Thus the original is not completely motionless. Its apparent flatness is primarily image-based cloud presentation; the source dome is curved geometry, not a flat plane. The engine also has atmospheric DynamicSkyData, so the source sky should not be described as having no atmosphere model.

## Color and brightness

The source and donor use the same nominal texture dimensions, DXT5 format and sRGB flag. The large visible difference in the decoded artwork is real; replacing the saturated blue image with a greyer panorama changes the intended palette before accounting for other rendering differences.

The currently selected state is index 0, Sunny_Day, in both source and installed weather system. Its settings show:

| Setting | Source | Hybrid |
|---|---|---|
| HazeColor RGB | 0.651 / 1.066 / 1.100 | 0.6143073 / 1.00591636 / 1.038 |
| Outdoor TopColor RGB | 0.937 / 1.359 / 1.494 | 0.624666631 / 0.905999959 / 0.996 |
| KeyColorIntensity | 6 | 4 |
| BottomColorIntensity | 0.8 | 0.533333361 |
| Exposure range | 1–1.2 | 1.5–1.80000007 |
| Sun Gain | 1.6 | 1.06666672 |
| Fog RGB | 1 / 1 / 1 | 0.819 / 0.819 / 0.819 |
| MiddleGray | 0.03 | 0.03 |
| Saturation RGB | 1 / 0.95 / 0.95 | Same |
| Gamma RGB | 2.2 / 2.2 / 2.2 | Same |
| Contrast RGB | 1.1 / 1.1 / 1.1 | Same |

The common outdoor-light scaling preserves the key/top/bottom ratios and raises the exposure range to compensate. Haze scaling preserves its hue. Neither operation proves identical sky appearance after different cloud blending and HDR processing. The existing normalization is a compatibility heuristic based on native-map ranges, not a derived proof of equivalent renderer units; values above one are not inherently invalid HDR colors. Removing Lmt3Point from the schema also does not by itself establish an exact brightness error.

The source alpha varies (1–169), and its visible-color shader uses RGB × sampled alpha × colorScale before later processing. Therefore the raw blue panorama's brightness must not be substituted for the final source output. A matched runtime or full-sky GPU comparison is required to quantify each contribution to the observed brightness difference.

Most strongly supported explanation: original blue/cloud artwork was replaced, and an additional cloud-rendering path was deliberately enabled. Lighting/exposure adaptation is another potential contributor, but this is not explained by a changed Sunny_Day saturation or MiddleGray setting. Several other weather states do have MiddleGray adaptation; that does not explain the active Sunny_Day state.

## Is BFBC2's design superior?

BFBC2 exposes an integrated panoramic cloud layer with separate texture/mask and mapping controls, in addition to cloud-plane/weather controls. That is more convenient and flexible for layered sky/weather authoring than this particular BF1943 level's mesh-based sky presentation.

However, the source already has cloud-plane, atmospheric sky and weather data. The presence of a field named "VolumetricCloudPlane" does not establish true fully volumetric ray-marched clouds, nor an exclusive BFBC2 capability. Wake intentionally disables that path in the source. More layering is a different visual choice, not proof of greater realism or better art direction. Both inspected primary images are the same resolution, and the source has more mip levels. No performance or complete physical-accuracy superiority was established.

For fidelity to BF1943, the original saturated tropical sky is the reference. BFBC2 can be the host renderer while preserving that artwork and its source compositing/animation behavior. A future fidelity pass should evaluate the original dome/material versus a native panorama adapter with matching projection, alpha, colorScale and exposure, initially with added donor cloud planes disabled. Extra cloud depth should be an intentional enhancement evaluated after the reference is matched; simply replacing the panorama name or increasing saturation does not reproduce the source shader.

## Evidence

Artifacts: `work/ww2/sky-comparison-20261112/`: source/installed weather XML, `measured-field-differences.json`, decoded panoramas/alpha, source shader disassembly and texture bindings, `panorama-metadata.json`, scripts and `provenance.json`.

The original sky texture is present in Wake and Wake tutorial bundles, with matching SHA256 `87ce0527f69deac76cc50e80ec6254de21931256a564927bcf62fee422b4b2cb`. Installed level SHA256: `2ac430ac9288ab2f7190dc1dfcd2241056b8d3b75affea694693fc9abe16c99b`.

## Evidence folder removed 2026-11-13

`work/ww2/sky-comparison-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
