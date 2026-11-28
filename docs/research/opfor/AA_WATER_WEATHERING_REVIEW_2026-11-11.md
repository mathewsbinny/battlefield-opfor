# AA effects, water and weathering fidelity - 2026-11-11

> **KB1 (2026-11-28):** current as a record (C6, C7, C9; built). "DX9 is byte-identical" holds for OPFOR's pipeline only. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/AA_WATER_WEATHERING_REVIEW_2026-11-11.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

## Weathering: confirmed scope and corrections

The previous grime pass interpreted lower image contrast than selected BFBC2 textures as missing authored wear. That is not a reliable conversion-fidelity test: palettes, packed material channels, already authored detail maps and ordinary low-contrast source textures were all eligible. Several architectural textures gained visible repeating dark patterns or altered palette values even though their converted source data was correct.

The active producer roots contain 31 recorded, modified texture files. Twenty-nine are BF1943 files; their preserved originals all match fresh source conversion byte-for-byte, including full mip chains and format/colour-space flags. These correspond to 28 distinct game resource names (the locker texture occurs in two producer outputs). The remaining two modified files are custom Type 38 and Shin Gunto artwork. This inventory concerns generated texture resources, not a count of placed objects or currently loaded assets.

All 29 BF1943 files are now restored exactly. They include the M18/Bazooka and long-knife maps, B-25 diffuse, locker copies, the beach-house baked map, architectural wall palette, metal/corrugated/edge/stone/tile/wood maps, buoy, wooden-wall occlusion map, palm bark, packed concrete and three ground tiles. See weathering-inventory.json for the complete path list and per-file comparisons. Terrain's SourceGround aliases remain protected.

The default weather_file path now preserves source artwork. Only four explicit custom-item labels opt into cosmetic styling: M1897, Type 38/Type 30, the custom rifle-grenade artwork and Shin Gunto repaint. Existing custom styling is therefore retained without using automatic source-map eligibility as permission to repaint BF1943 assets. New unknown assets are protected by default.

A second defect was restoration from stale .orig files without checking whether the current file was still an output of this pass. restore_owned checks the current SHA-1 against the pass's recorded output history before restoring. New producer output or user edits remain untouched. Originals and sidecars were backed up before migration.

A third defect was enforcing mean darkening before clipping and BC recompression, in encoded RGB space. encode_limited checks the final decoded texture's painted, visible-texel luminance in linear colour space. It blends cosmetic changes toward the original until the 15% loss budget holds, or retains original bytes if necessary. Source texture headers and transparency are preserved. After applying the corrected pass, Type 38 linear luminance loss is 11.31% and Shin Gunto 4.96%; every restored BF1943 texture has zero byte difference from fresh conversion.

Texture input comparison; not an in-game frame (`<opfor>/work/ww2/aa-water-weathering-20261111/weathering-before-after.png`)

Tests cover source-map preservation, recorded-output restoration, protection of newer edits, final encoded linear luminance and transparency. Existing crash-safe-record and DXT1-alpha regressions also pass. These guarantees concern texture data; material shaders, lighting and runtime appearance still need separate validation.

## Effects and AA

See [AA effects and recoil investigation](AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md). Confirmed fixes restore BF1943 camera roll/FOV recoil and original firing/projectile audio/tracer graphs. Physical impulse, fire rate, speed and fuse/proximity values were already preserved. The native 0.2-second arming compatibility correction remains.

A broader pre-atlas numeric audit pairs 118 converted effect/emitter partitions with their source and compares 9,546 shared numeric fields: zero differences. A second audit also compares 6,183 text and 10,080 boolean/byte fields in the same paired partitions: zero differences. Ninety-three source emitter schemas each contain ClipScaleAlphaThreshold and OnCollisionSpeedThreshold fields absent on PC. This is a bounded audit of shared numeric fields, not proof of equivalent unsupported fields or a check of every effect the native game supplies. No speculative substitute was assigned to those fields. Atlas validation and installation status follow after the rebuild.

## Water

The previous ocean color renderer was a native Atacama donor. DX10/11 now use the original Wake color shader operations and four full source-converted resources, with native PC depth reconstruction, runtime screen size, native material field records and separate clamp/wrap samplers. Both shader variants match source execution exactly for all 128 GPU fixture samples each. Native vertex/depth code and program identities remain. DX9 retains its donor renderer. See [the water review](WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md) for evidence and limits.

## Shore terrain and placements

A separate deep audit covers all 16,384 terrain cells, 34 patch combinations and every source object reference. All 1,175 coastal model references remain at their original transforms; 22 use intentional native replacements. All installed patch maps match the source.

The two translated shoreline-wave materials had retained an opaque donor state despite exporting fading, premultiplied color and opacity. Fully faded fragments could overwrite the beach with black. The source blend state is now restored for 16 DX10 and eight DX11 main-program records. Sixteen wave-overlay placements use these meshes. GPU fade fixtures and a historical RenderDoc frame establish the faulty black-writing mechanism. New runtime validation is still required to identify residual black patches.

Some seabed terrain shaders retain donor height transitions unrelated to Wake's sea level; this remains a fidelity gap. See [the shoreline review and map](WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md).

## Effects integration follow-up

Installed-bundle verification caught a stale compatibility rule that replaced the converted first-person HMG muzzle flash with a native third-person flash. The same fallback pattern affected two source cannon effects. The installer now prefers these three converted roots when available, validates their root types, and retains the native fallback when source output is absent. The emitter atlas was rebuilt to include their dependencies: 628 partitions, 836 alpha-image proofs and 723 normal-image proofs pass. All 628 emitter trees remain unchanged outside atlas texture coordinates.

The prior installation also reported five unresolved references from custom partitions: two animation quality settings, an eye influence map, and two M1897 third-person accessory/bullet material references. These are existing audit gaps, not evidence of the shoreline black-writing mechanism. The final installer diagnostics are compared against that baseline.

The broader audit does not establish compatibility for every source-only field. Five source debris emitters enable collision behavior whose event/threshold fields have no established PC-schema equivalent. No speculative mapping was applied. The Bofors aircraft-only proximity-target restriction also remains unsupported; a close non-aircraft vehicle may affect detonation. The existing 0.2-second PC arming adjustment does not prove gating of that separate proximity path.

## Build / installation status

The FX/audio rebuild completed: 28 effect roots, 371 partitions, 227 sound partitions, 172 waves, zero failed waves. All 145 quick regression tests pass, with six slow checks skipped. Targeted Ruff checks and git diff --check pass. The final normal installer completed with verify: ok. Its unresolved-reference list remains the same five custom and 69 stock references as the prior build; DbxEdit reports zero errors and the existing 31 warnings. Bofors installed read-back passes source recoil, muzzle/audio/tracer references, all five effect-root GUIDs and 15 direct emitter/sound dependencies. Wider installed read-back passes: all four source water resources are exact; all 28 distinct restored source texture names are present and exact; all three source muzzle roots retain their primary type/GUID and instance GUIDs; installed atlases match the proved build (1,559 image proofs); eight DX10/four DX11 water color records and 16 DX10/eight DX11 wave-state records are correct. Existing program keys, all vertex code, non-water pixel code and the entire terrain bundle are preserved; DX9 is byte-identical. Detailed result: installed-final-verification.json (`<opfor>/work/ww2/shoreline-deep-audit-20261111/installed-final-verification.json`). No game was launched.

Final level bundle SHA-256: `0f09360bf83d69d3bdd8b3c2a7e0f7b15ade048e1e392106f9ae40b04a54c9be`. Backups precede both generated-output migration and installation. No in-game frame from this final build has been observed.

## Evidence folders removed 2026-11-13

`work/ww2/aa-water-weathering-20261111`, `work/ww2/shoreline-deep-audit-20261111` were deleted on 2026-11-13 to free disk space (the user's call). They held diagnostic copies, renders and backups only; no build step or tool reads them, and the findings above are the record. The paths and hashes above are historical.
