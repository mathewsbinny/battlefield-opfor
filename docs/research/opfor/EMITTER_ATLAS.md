# Wake's emitter atlases: the mismatch and the merged-atlas fix (2026-11-09)

> **KB1 (2026-11-28):** current as a design record (C10). The code paths it names are project-opfor-bfbc2's and the suite's Python of 2026-11-09; the suite has since moved its converters to Rust (OR rounds), and the scratch pictures it cites were never kept. Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/EMITTER_ATLAS.md`, last changed in commit eb0195c 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Wake's particles drew the wrong images: wood splinters as blurry blobs, concrete sparks as glass shards. The cause is
that the level's emitters point into other levels' particle atlases. The fix builds one merged atlas pair holding
every image Wake's emitters were authored with, and re-points the emitters into it. It is merged in OPFOR main as
`f9c8385` ("Merge atlas/merged") and in the suite as `98310fe` (`emitteratlas.py`).

**Code:**
- Suite: `bfbc2-bf1943-import\emitteratlas.py` (the format, the merge and the proof; its docstring is the spec).
- OPFOR: `src\tools\ww2\emitter_atlas.py` (picks the emitters and their authoring atlases, runs the suite module,
  writes `work\ww2\emitter_atlas`), `src\tools\ww2\wake_install.py` (`emitter_atlas()`, the install swap),
  `src\tools\ww2\rebuild_all.py` (runs it last), `src\tools\tests\test_emitter_atlas.py`.
- Commits: `3af9de4` (emitter_atlas.py, rebuild_all), `beca8d4` (wake_install swap and tests), merged by `f9c8385`.

**Scratch** (session scratchpad, read-only work):
- `...\scratchpad\physmat\a5\`: the A5 investigation that found the bug (`A5_atlas_mismatch.png`, the emitter dumps in
  `em\`, `em_mp005\`, the crops, the `tex\` images, `fx_impact_*_xs.xml`).
- `...\scratchpad\atlas\`: `inv.py` (inventory of the staged emitters), `drive.py` (a scratch build and proof),
  `proof.py` (the A5 sheet and format checks), `swaptest.py`, `nm*.py`, `mips.py`, `rects.py`, the `al_*.png` /
  `nm_*.png` atlas renders, `out1\` (the scratch build) and `sheets\`.

Here `...\scratchpad` is
`<scratch>`.

## 1. The bug

BFBC2 draws every particle of a level from two per-level atlases:
- `Levels/<level>/emittertexturealpha.res`: 8-bit, format 10 (L8);
- `Levels/<level>/emittertexturenormals.res`: BC5.

Each emitter stores where its image sits in them: the `TextureInfo` of its `Emitter.UpdateTextureCoordsData`
(`TextureOriginU/V`, `AnimationStepU/V`, the `Nm…` equivalents for the normals, the frame count and columns). DICE's
pipeline wrote those fields per level, against that level's own atlas.

Wake ships **mp_005's** atlases (wake_install ROOT_FILES), but its emitters come from elsewhere:
- stock emitters the closure takes from the first bundle with a level copy, which is **bc1_harvest_day_cq**'s for most;
- BF1943 ports, which point into **BF1943 Wake's** atlases.

So most particles sampled a rectangle of mp_005's atlas that holds some other image. emitter_atlas.py's docstring
records the size of it: of the emitters with an mp_005 copy, 361 of 441 pointed elsewhere than mp_005's copy, and 168
emitters had no mp_005 copy at all.

**Picture:**
`<scratch>\physmat\a5\A5_atlas_mismatch.png`.
The top row is what Wake sampled (the install's UVs, copied from bc1_harvest_day_cq, on mp_005's atlas); the bottom
row is the image mp_005's own copy of each emitter points at. Across the twelve concrete / wood impact emitters, for
example, `wood_splinters_xs_01` drew soft blobs instead of splinter chips, and `concrete_sparks_xs_01` drew four glass
shards instead of a spark spray.

## 2. The fix

**emitter_atlas.py** (OPFOR):
1. **The emitters the level reaches:** wake_install's own closure, read only, on our builds as `wake_install --plan`
   prepares them (REMAP applied in memory as patch_ours would write it; the level as edit_level makes it).
2. **Each emitter's authoring atlas:**
   - a stock emitter: the level its bundle entry is named under;
   - one of ours: BF1943 Wake's when its texture fields equal BF1943 Wake's copy's, else the BFBC2 level whose copy
     has the same fields. An emitter that matches none stops the run.
3. **The merged atlases** and the emitters re-pointed into them (the suite's `emitteratlas.build`).
4. **The proof** (`emitteratlas.prove`): every emitter's image read back through its new fields against its source's
   (levels 0–1 equal, or correlating at least 0.99). Every partition's element tree must be unchanged except for the
   texture fields. Any failure stops the run.

**The merge** (suite emitteratlas.py; a "unit" is an alpha texel or a 4 × 4 normals block):
- Each drawn rectangle (all its flipbook frames) is widened to DICE's 8-unit grid and by 8 more units each side: a
  cell. Its core is the rectangle widened by 2 texels.
- Cells are deduplicated largest first: a cell whose core lies inside a kept cell (of the same source, or of any
  source at an 8-unit offset with identical levels 0..1) is drawn from that one.
- Kept cells are packed first-fit on the 8-unit grid into the size of the `like` atlas (mp_005's), then larger sizes
  if needed.
- Levels 0..3 are the cells' own levels copied; deeper alpha levels are DICE's rounded 2 × 2 mean
  (`(a+b+c+d+2)//4`, measured exact on every texel of mp_005's and bc1_harvest_day_cq's 11 levels).
- Fields are re-pointed: origin + the cell's move; steps scaled by the source / merged size ratio (powers of two, so
  exact in float32). Frame counts and columns stay; nothing else in the partition changes.
- Fields with no image (origin 0 with step 0 or 1) are left as they are.

## 3. Inventory

From the run's `report.txt` (`work\ww2\emitter_atlas\report.txt`, 2026-11-09 22:43) and commit `3af9de4`:
- **Closure:** 4,059 files; **607 emitter partitions** with drawn texture fields (503 stock, 104 ours).
- **By authoring atlas (13 sources):**

| Source atlas | Emitters |
|---|---|
| bc1_harvest_day_cq | 403 |
| BF1943 Wake (`bf1943:wake_island_s`) | 104 |
| sp_01 | 29 |
| bc1_oasis_cq | 26 |
| nam_mp_002cq | 9 |
| bc1_harvest_day_gr | 8 |
| mp_005gr | 6 |
| nam_mp_003cq | 6 |
| mp_004sdm | 5 |
| mp_004 | 4 |
| bc1_oasis_gr | 4 |
| nam_mp_003r | 2 |
| mp_002sr | 1 |
| **Total** | **607** (other than bc1_harvest_day_cq and BF1943: 100) |

So the "403 / 104 / 100" split is confirmed by the report.

**Cells:**
- alpha: 129 cells from 13 sources, 60 kept (69 found inside others);
- normals: 30 cells from 13 sources, 4 kept (26 found inside others);
- 619 texture fields left as they are (no image).

The earlier scratch build (`...\scratchpad\atlas\out1`, from `drive.py` on `inv.json`, the staged install's 681
emitter partitions) counted 609 emitters with drawn images: bc1_harvest_day_cq 400, BF1943 104, others 105. It
predates the closure-based selection; the 607 above is the shipped number.

## 4. Atlas formats

| Atlas | Format | Size | Mip levels | Bytes | Notes |
|---|---|---|---|---|---|
| mp_005's alpha (what Wake shipped before) | 10 (L8) | 2048 × 2048 | 11 | — | DICE's largest (55 of 74 level atlases are this size) |
| mp_005's normals | 20 (BC5) | 1024 × 512 | 9 | — | 69 of 74 levels; nam_mp_006's is 1024 × 1024 |
| **Merged alpha** | 10 (L8) | 2048 × 2048 | 11 | 5,592,500 | 82 % used; mp_005's format, size and levels |
| **Merged normals** | 20 (BC5) | 1024 × 1024 | 10 | 1,398,204 | 81 % used. It needs nam_mp_006's size: nam_mp_002cq's water spray samples its whole 1024 × 512 normal atlas |

The mp_005 sizes and mip counts are from the suite module's docstring (measured on DICE's atlases), not re-measured
here; their byte sizes are not in the notes. The scratch renders of the two source levels' atlases are
`...\scratchpad\atlas\al_mp_005.png`, `al_bc1_harvest_day_cq.png` (alpha) and `nm_mp_005.png`,
`nm_bc1_harvest_day_cq.png` (normals).

## 5. Proof numbers

From the shipped run (`report.txt`):

| Channel | Images | Pass (levels 0–1) | Equal texel for texel | Rest |
|---|---|---|---|---|
| alpha | 801 | 801 | 801 | — |
| normals | 780 | 780 | 602 | correlating at least 0.9999 |

- Partitions: 607; element trees unchanged except for the texture fields: 607.
- The normals that are not texel-exact are an encoder effect: DICE's own levels' normal atlases differ in 0.03 % of
  their blocks inside images every level shares (suite docstring).

**Deeper levels (scratch run only).** The scratch build in `out1\proof.json` (1,593 image uses from 609 emitters, all
passing; 806 alpha uses all exact at levels 0–1, 787 normals uses, 601 exact) also compared levels 2 and below:
- alpha levels 2 and 3: every image equal; level 4: 654 of 769 equal; level 5: 497 of 633; level 6: 217 of 441;
  level 7: 162 of 207. Below level 3 the alpha levels are recomputed as means over the packed atlas, so texels near a
  cell edge can take in its new neighbours;
- normals levels 2–7: every image equal; level 8: 0 of 2 equal.

The shipped run's deep-level numbers are in its `proof.json` but were not summarised in the notes.

**Picture of the fix:**
`<scratch>\atlas\sheets\A5_atlas_merged.png`
(made by `proof.py`). Three rows for the A5 dozen: Wake before (the install's fields on mp_005's atlas), the authoring
atlas, and the merged atlas through the re-pointed fields. Eleven of the twelve read "source = merged: equal";
`concrete_shards_xs_01` is a mesh particle (ParticleMesh) and has no atlas image. The same folder holds
`merged_alpha.png` and `merged_normals.png`, renders of the merged atlases. This sheet was made from a scratch build
(`out1`), not from the shipped `work\ww2\emitter_atlas`.

Other pictures in `...\scratchpad\physmat\a5\`: `A5_comparison.png` and `A5_object.png` (the wire faces question, see
PHYSICS_MATERIALS.md A5), `A5_effects.png`, `scene_a.png`, `scene_b.png`, `lamp.png`, `wires_shaders.png`,
`concreteblock.png`. The research `notes\` folder holds no images, so none were copied there.

## 6. The install swap

`wake_install.emitter_atlas(take, report)` runs in `build()` right after `fetch_stock(take)`, i.e. after the closure
has decided what the level takes and the stock sources have been read:
1. **No build** (`work\ww2\emitter_atlas\manifest.json` missing): it ships mp_005's atlases and reports that emitters
   authored against other atlases draw the wrong images.
2. **Each `.dbx` the install takes:**
   - in the manifest and its SHA-1 equals the manifest's `sha1_in` (the bytes emitter_atlas.py saw): swapped for the
     re-pointed copy;
   - in the manifest but the SHA-1 differs: **stale** ("changed since the build");
   - not in the manifest but it has drawn texture fields: **stale** ("not in the build").
3. Any stale emitter stops the install: run emitter_atlas.py again.
4. The two merged atlases replace mp_005's level-root files; if either is not a level-root file the install takes, the
   install stops.
5. The report line names the atlas sizes and the number of emitters re-pointed.

`test_emitter_atlas.py` covers the swap, both refusals, the no-build case and the step's place in rebuild_all, which
runs emitter_atlas.py last (after every build whose emitters it reads).
