# Wake stretched building textures: sampler repair - 2026-11-12

> **KB1 (2026-11-28):** current as a record (C5, C7; built, not re-checked in game). Its Kurogane section is stale: the Kurogane is built from BF1943's own data since 2026-11-13. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_BUILDING_SAMPLERS_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The user clarified that the buildings have stretched or incorrectly applied textures before taking damage. The underlying files, material-slot lists and both LODs had appeared correct in isolated previews. A sampler-addressing conversion defect is now reproduced and repaired for BeachHouse_t02 and MIL_Bunker_t01v01.

## Confirmed cause

The shared Xenos translator emitted every ordinary texture fetch through sampler 1. The project copied sampler descriptors from the native donor. Several house materials therefore sampled repeating roof/wall textures through the donor's linear-clamp sampler 1, even though their source descriptors use wrapping. In the game, coordinates outside the texture's edge repeated the edge pixel instead of tiling. Some other materials already wrapped, explaining why only selected surfaces were wrong.

The old preview concealed this mismatch: its renderer supplied a default wrapping sampler and the preview never emitted the installed descriptor records. It also invoked an older native-folder executable instead of the toolkit's current renderer. After making the preview use the actual sampler records and canonical renderer locator, the unmodified installed shaders reproduce the stretched bands and flat roof color.

Old shader with actual installed samplers (`<opfor>/work/ww2/runtime-followup-20261112/house-real-samplers-before.png`)

Corrected source addressing with actual samplers (`<opfor>/work/ww2/runtime-followup-20261112/house-real-samplers-after.png`)

## Producer and shared-tool corrections

The shared translator now accepts an explicit texture-register-to-sampler mapping for Sample, SampleBias and SampleLevel, including cube fetches. Existing callers retain the original default unless they supply a mapping. The project reads the source's per-texture wrap/clamp records, allocates PC sampler slots and writes matching descriptors into both the shader and material parameter blocks. Source ambient-occlusion clamp behavior and repeating surface-map wrap behavior are preserved separately.

This opt-in currently covers the two audited building families, comprising 13 material entries. Only observed point/anisotropic filter patterns and wrap/clamp address values are accepted; unsupported patterns fail instead of being guessed. The PC anisotropic descriptors use the native quality limit of 16. This is not a complete decoder for every source sampler encoding.

The source-aware build gate now rejects the old donor addressing setup. The faithful preview binds the installed states, so the same false-positive preview cannot silently mask this regression again. Rebuilds use the producer implementation; the prepared-database migration is not required on a clean build.

A second converter defect was also fixed: texture format lookup ignored native textures, so native L8 resources could miss source-channel adaptation. Lookup now includes stock resources, caches names case-insensitively and gives explicit converted output precedence. Tests cover those cases. Initial byte comparisons found eight source/native texture differences; decoded level-zero pixels are identical for seven, and the remaining rust mask has a higher native resolution. Those comparisons did not establish a bad source texture. No texture replacement or down-resolution was performed. The sampled building shaders' L8-only differential fixtures showed no pixel differences; the addressing fixtures below establish the demonstrated building defect.

## Verification

GPU comparisons use the actual old sampler descriptors, source wrap/clamp behavior and nonuniform textures with out-of-range UVs. RoofTiles, Wood_Gm and Concrete_RGBm have respectively 31, 18 and seven mismatches out of 64 samples with old addressing. Correct addressing matches source execution for all 192 samples, with finite output and no kill mismatch.

The rebuild preserves program keys, vertex bytecode and unrelated material parameters. It changes 104 DX10 and 52 DX11 pixel-program records. Four BeachHouse_t02 and nine military-bunker world placements reference these model families in the placement ledger; these are asset-coverage counts, not thirteen individually observed playtest outcomes. The source-to-PC vertex/UV audit across both building LODs reports matching input data.

The normal installer passes. Independent installed read-back confirms only the two intended shader databases differ from the previous package; all 4,848 other entries are byte-identical. Source sampler validation passes on the installed databases, and all program keys and vertex bytecode remain. DX9 is unchanged. AA effect/recoil/dependency checks still pass. Project quick suite: 157 passed, six slow checks skipped. Shared toolkit quick suite: 64/64 passed. Shared pixel-accuracy suite: 13 tests passed. Generated databases and the preceding installed level/record were backed up.

Runtime confirmation on the final installed game build is still required. The live-observation helper repeatedly exited during initialization; no replacement screen-capture automation or camera input was used. The before/after images are diagnostic renders with actual descriptors, not game screenshots.

## Kurogane: still open

Seven spawn entities reference the native Kurogane, mostly through the Japanese team branch; team-specific source/PC selection agrees. Saved keyboard controls include W for forward, S for braking/reverse, A/D steering, F1 driver seat and F11 seat cycling. Source spawn transforms are unchanged and nearest terrain samples do not show a large height discrepancy. These checks do not establish the failed vehicle's occupied seat, input state, damage or collision clearance. No vehicle physics/camera retuning was justified or applied. On a repeat, testing F1 followed by W distinguishes a seat-selection problem from a stuck or non-responsive driver vehicle.

Evidence: work/ww2/runtime-followup-20261112, especially sampler-gpu-proof.json, sampler-rebuild.json, installed-verification.json, building-vertex-audit.json and active-land-keyboard-bindings.json.

Final level SHA-256: `281c25af5e6ecc990be6719acdf67e802a84e635fcf2239bdcd79465be2c3a9f`.

## Evidence folder removed 2026-11-13

`work/ww2/runtime-followup-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
