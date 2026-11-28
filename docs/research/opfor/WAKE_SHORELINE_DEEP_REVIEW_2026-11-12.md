# Wake shoreline, terrain and placement review - 2026-11-12

> **KB1 (2026-11-28):** current (C6; seen fixed 2026-11-12). The seabed height gates of the donor terrain programs remain open. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

## Confirmed black-patch mechanism and correction

The two source shoreline-wave materials export RGB multiplied by their vertex fade and export that fade as opacity. A fully faded sample is RGBA zero. Conversion had kept the opaque PC donor state (0x180, 0x7f), despite the source state being (0x981, 0x7f). An archived Wake RenderDoc capture independently shows blending disabled on the wave draw. With this state, the shader can overwrite the visible beach with black at its fading edges.

`wake_shore.py` now restores the source state for the main DX10/11 programs of those two translated materials. The same state occurs in native PC transparent effects. The helper validates both source and donor states, preserves shader code and program identities, and leaves unrelated materials and DX9 unchanged. Generated databases contain 16 corrected DX10 records and eight DX11 records. There are 16 source wave-overlay placements. GPU fade fixtures confirm finite output and zero RGB/alpha at full fade. This establishes a real conversion defect and black-writing mechanism; it does not identify every reported black pixel without a new frame capture.

## What the shore is supposed to contain

The source heightfield is 2048 by 2048 samples over a 2048-metre square. Water is at y=215. The 128 by 128 terrain patch grid uses 16-metre cells and 34 material combinations. All installed patch-index maps match the source exactly. Of 287 cells crossing the water plane, 204 use either grass/sand/destruction/seafloor or grass/cliffs/sand/destruction/seafloor. The coast is authored as mixed beach, vegetation, rock and shallow seabed, with scrolling wave geometry over it.

The deep-ocean Grey-only placeholder occupies zero cells in the coastal buffer. It does not explain beach black patches. The Grey/SeaFloor combination occupies 713 buffer cells but no cells actually crossing the water plane. A source-shader height sweep also shows depth-dependent seabed shading. The sweep uses declared lighting and texture fixtures; it is not a reconstructed game frame.

The coastal buffer includes all water-crossing cells expanded by four 16-metre cells in all eight directions: 1,894 cells. This is a square buffer, not an exact 64-metre distance contour. Every terrain cell, layer combination and mask address is recorded in the CSV (`<opfor>/work/ww2/shoreline-deep-audit-20261111/all-terrain-cells.csv`).

Source terrain, patch IDs and object positions; dots are objects, not black patches (`<opfor>/work/ww2/shoreline-deep-audit-20261111/shoreline-source-map.png`)

## Object and overlay placement

The audit compares 1,329 source object references. Inside the buffer, all 1,175 model references remain present with unchanged transforms. The one excluded source reference is the intentionally removed source sky dome. Twenty-two coastal blueprint references use intentional BFBC2 replacements; placement preservation does not establish that those replacement models look identical. The full reference/transform ledger is object-placement-audit.json (`<opfor>/work/ww2/shoreline-deep-audit-20261111/object-placement-audit.json`).

Both shoreline-wave meshes retain source positions, UVs, indices, normals and tangents, and their placements are unchanged. Sixty quad decals for oil, tracks, trash, leaves or wetness are disabled; disabled draws cannot be the current black-writing source. Twenty road/dark-track groups remain active across the two detail sets. These intentionally dark surfaces should not be confused with absent terrain.

## Remaining fidelity gaps

Some terrain shaders still use native Isla Inocentes donor code. Its seabed height gates around 65.6/65.2 do not match Wake's water level 215 or source transitions around 213.5/212/213/206. These shader semantics remain a real fidelity gap. No unverified byte patch was applied to those constants. Terrain geometry and patch-map preservation do not prove full source terrain shading equivalence.

A post-install playtest must still check residual beach patches, the camera-following shadow, and the appearance of native replacement objects. Archived captures are evidence of the earlier renderer state, not proof of the final frame. See the installed verification JSON and build logs in the evidence directory for the final package checks.

## Final installed validation

The normal installer passes. Independent read-back confirms 16 DX10/eight DX11 wave main records carry the source blend state, with their pixel code unchanged. All existing shader keys and vertex programs remain, DX9 is byte-identical, and the complete terrain bundle is byte-identical to the pre-pass baseline. The installed atlas matches the proved 628-emitter build. All 145 quick regressions pass, six slow checks skipped. Detailed installed verification (`<opfor>/work/ww2/shoreline-deep-audit-20261111/installed-final-verification.json`).

## Playtest confirmation

In the next playtest the user reported that the black beach spots and the water color/shoreline blending were fixed. This is runtime confirmation of those reported symptoms. It does not establish resolution of the separate following shadow or every donor terrain shading difference. New flag, bunker, building and vehicle observations are tracked in [the playtest follow-up](WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md).

## Evidence folder removed 2026-11-13

`work/ww2/shoreline-deep-audit-20261111` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
