# Willys wheel appearance follow-up - 2026-11-11

> **KB1 (2026-11-28):** current as a record (C12, built, not seen in game). Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The user clarified that the remaining wheel issue is cosmetic texture appearance, not wheel position or steering. The investigation and fix below therefore leave vehicle physics, wheel transforms, steering and texture artwork unchanged.

## Findings

The installed Willys_DM diffuse and Willys_NM normal resources are byte-identical to fresh conversion of the original BF1943 files, including all 11 mip levels. The metal/rubber materials bind the same named textures on the same sampler registers as the source. The exhaustive check reads 120,236 source/PC vertex rows across all four declared LODs; the translated wheel/metal/rubber inputs pass with no mismatches. This extends the earlier sampled audit and rules out a detected raw UV conversion or wrong-main-texture assignment in these data.

A close-up reproduces white ammunition/vehicle lettering on the metal wheel rims. A temporary render with the shared VehicleDecals texture replaced by zero removes that lettering and exposes the intended rim artwork. A base-color diagnostic also shows the correct wheel atlas region. The shared decal atlas has small PC/source compression differences but the same layout; replacing it globally would alter other vehicles and body markings unnecessarily.

The confirmed appearance mechanism is the shared vehicle marking layer reaching road-wheel metal. This does not establish exactly what the original BF1943 executable would have shown under its own renderer; the implemented change is a scoped BFBC2 cosmetic adaptation to restore the wheel artwork requested by the user, not a claim that the original texture was corrupt.

## Scoped correction

Only the Willys-MB_Metal entry receives a decal mask. The producer derives the four road-wheel part indices from BF1943's composite meshset and checks consistency across all LODs (currently 6, 7, 8, 9). The vertex shader carries a wheel flag in the world-position export's otherwise-zero w component. The pixel wrapper saves that flag and restores the original zero input before executing the original lighting code; only the VehicleDecals sampler contribution is multiplied by the inverse mask.

Body parts retain their vehicle markings. Tire material, diffuse/normal maps, geometry, physics and the other vehicle materials are unchanged. This adapter applies to translated Dx10/Dx11 shaders; Dx9 retains the existing native donor path. It targets the four articulated road-wheel parts, not an arbitrary texture-space rectangle or the whole shared atlas.

The compiler cache distinguishes this entry from other materials sharing source shader programs, preventing the adaptation from leaking to other assets. Rebuild selection and program comparisons confirm only the Willys metal entry changes: eight main program records on Dx10 and four on Dx11; program IDs and keys are preserved. The main/depth distinction is preserved. Source producer support is in wake_translate.py.

## Validation

- 129 project tests pass, zero fail, six skipped.
- Two focused regressions include a GPU check that body decal contribution is preserved, wheel decal contribution is removed and the original pixel input w is restored. Unexpected interfaces are refused.
- All four LODs have zero mixed wheel/body-mask triangles: 352, 312, 176 and 20 masked triangles respectively.
- Close-up normal-lighting before/after renders remove the misplaced lettering. Source producer database previews are compared with each other; their lighting differs from the fully installed database, so they are not mixed as a before/after pair.
- The first simplified base-color diagnostic omitted unused interstage declarations and produced a flat result. It is not evidence of a game defect. The corrected diagnostic preserves the complete interface and samples the intended rim artwork.
- The new test passes Ruff. A full wake_translate.py Ruff scan reports 23 existing findings in unchanged code; no broad lint cleanup was included.

Artifacts: work/ww2/willys-wheel-texture-20261111, including texture-comparison.json, all-vertices-audit.json, triangle-mask-validation.json, shader-change-verification.json and diagnostic renders. Before-install copies/hashes and before-translation databases are preserved there. Installation verification is recorded below.

## Installed verification

The normal installer completed successfully. A read-back of the installed bundle confirms only the Willys metal shader entry changes (eight main program records on Dx10, four on Dx11), with all program IDs and keys preserved. All other shader entries are unchanged from the pre-install bundle. Wake ViewDistance 10000 / WorldViewDistance 20000 and carrier-cradle shell Health 99999 remain installed.

Installed level SHA-256: `78035b599debdcabe73f9608a420d7483d25b0b64591697f306c76dac4b60064`.

The installed close-up has clean road-wheel rims while retaining the body markings. These two previews both use installed databases and the same preview setup. In-game confirmation remains pending; the game was not launched.

Before: misplaced wheel lettering (`<opfor>/work/ww2/willys-wheel-texture-20261111/wheel-before-closeup.png`)

Installed: corrected road-wheel rim (`<opfor>/work/ww2/willys-wheel-texture-20261111/wheel-installed-closeup.png`)

Read-back evidence: `work/ww2/willys-wheel-texture-20261111/post-install-verification.json`.

## Evidence folder removed 2026-11-13

`work/ww2/willys-wheel-texture-20261111` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
