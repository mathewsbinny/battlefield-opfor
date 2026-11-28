# Wake water fidelity - 2026-11-12

> **KB1 (2026-11-28):** current (C9, built). Dx9 keeps a donor in OPFOR's pipeline; battlefield-opfor's install has an out-of-tree Dx9 build ([rendering-shaders.md](../../engine/rendering-shaders.md)). Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The previous ocean used a native Atacama pixel shader with donor color behavior. Correctly converted geometry alone did not make that water faithful to BF1943. The updated DX10/11 adapter ports Wake's two original ocean color-program variants and four original texture resources, preserving the native PC vertex/depth programs and all program keys and IDs. DX9 retains its donor renderer.

Source water geometry converts exactly: 6,965 vertices, 13,784 triangles and a 416,332-byte PC vertex resource. Position and UV bits are preserved; packed source normals/tangents match independently decoded values. The source WaterMesh index conversion is exact. Four materials exist, but the actual draw range uses Wake_Water at y=215.

The texture aliases under Textures/Water/SourceWake preserve fresh source conversion, including full mip chains, format and color-space flags: the linear RGBA16F environment cube, normal map and two L8 wave/diffuse maps. Source sampling uses the L8 red channel. Native clamp sampling is retained for height/cube inputs and wrap sampling for repeating normal/wave/diffuse inputs.

BFBC2 supplies linear scene depth; BF1943's shader expects projected depth. The adapter reconstructs projected depth before the source operations, uses the corresponding source depth constants, and replaces the source 1280x720 pixel-center assumption with runtime inverse screen size. Native water parameter records retain their hashes and components while their registers are relocated. Both the program and shader parameter headers distinguish total constant registers from the first material register; these values are checked against compiled shader reflection.

GPU comparisons for each source color variant pass all 128 fixture samples exactly, with finite output and no kill mismatch. Fixtures vary scene depth and nonuniform textures and include point lighting. Database checks preserve all vertex code, non-target color code and depth programs. These are shader-operation and package checks, not a guarantee of identical full-frame lighting, reflection capture, tone mapping or terrain-underwater interaction.

Evidence: water audit directory (`<opfor>/work/ww2/aa-water-weathering-20261111/water`). Remaining terrain donor height gates are documented in the [shoreline review](WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md).

Final installed read-back passes for all four source water resources, eight DX10/four DX11 color-program records, runtime height/depth slots and both parameter-header register conventions. Existing vertex/depth and unrelated pixel code remain. The normal installer passes; the final game build has not yet been visually playtested. Installed verification (`<opfor>/work/ww2/shoreline-deep-audit-20261111/installed-final-verification.json`).

## Evidence folders removed 2026-11-13

`work/ww2/aa-water-weathering-20261111`, `work/ww2/shoreline-deep-audit-20261111` were deleted on 2026-11-13 to free disk space (the user's call). They held diagnostic copies, renders and backups only; no build step or tool reads them, and the findings above are the record. The paths and hashes above are historical.
