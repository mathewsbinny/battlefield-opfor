# Rendering and shaders

**Status:** written; checked 2026-11-28 (KB1). Almost everything here is **static only** (read from the executable,
the data or offline GPU fixtures); in-game tests have been paused since 2026-11-20. Shader round SC1 is **issued**;
its merge will change section 2.3.

How BFBC2's PC renderer (build 795745; Dx9, Dx10, Dx11) draws a level, and how the content battlefield-opfor ports
from the Xbox 360 (BF1943, BFBC1) gets shader code the PC can draw. The rules live in the suite's specification; this
article summarises them and records the project's state. What went wrong when Wake Island was first ported, and what
was fixed, is in [rendering-ported-content.md](../../../engine/rendering-ported-content.md).

## 1. The renderer in one page

**Shader databases.** A level draws only through its own three databases (`Dx9_Single.res`, `Dx10_Single.res`,
`Dx11_Single.res`), found by the level's name and listed in its `shaders.dbx` (a `ShaderDatabaseCollection` with one
`ShaderRenderPath_DxN` each) (RNDR-DB-1, SHDB-LVL-1). They hold compiled code only, no HLSL source (RNDR-DB-2). The
format: parameter blocks, binding tables, register tables, shader and program records, program keys, vertex layouts,
then the names of entries, fragments and mesh parts (SHDB-HDR-1 - SHDB-NAME-3). The three PC kinds differ only in
vertex inputs and code (SHDB-HDR-3): Dx9 is shader model 3 (`vs_3_0` / `ps_3_0`, DICE's fxc 9.27.952.3022), Dx10 and
Dx11 are DXBC (SHDB-DXBC-1). Dx9 also caps what a program may use (16 pixel samplers, 10 interpolators, `c` registers
only; RNDR-DB-3). The UI, menus and post-processing have their own databases in the shared bundles (RNDR-POST-1).

**From a mesh part to a draw.** One draw per mesh part: the entry `<mesh>/<shader>`, and in it the main-pass program
whose key matches the part's vertex layout (RNDR-DRAW-1, SHDB-KEY-1). Engine values reach a program by name, material
values by register inside the window its block header gives (RNDR-DRAW-3, RNDR-DRAW-4, RNDR-DRAW-8). Bone-placed
programs carry their world transform in the bone palette (RNDR-DRAW-5). Two faults follow from missing data and are
the commonest crashes when content is ported:
- a part whose layout has no program in its entry crashes the draw-record builder (function 0x98BCE0) at
  **0x98BD6E** (RNDR-DRAW-6; `<suite>/spec/engine/crashes.md`). A mesh with no entry at all does the same;
- a mesh set whose LOD settings do not resolve crashes at **0x8D59FB** (RNDR-DRAW-7).

**Order, depth, culling.** Three draw classes: opaque, alpha-tested, then blended farthest first (RNDR-ORD-1,
RNDR-ORD-2). The depth buffer holds view distances and is made before its first reader (RNDR-ORD-3); frustum culling
changes nothing that is drawn (RNDR-ORD-4). LODs switch at the mesh's LOD-settings distances (RNDR-LOD-1).

**Terrain.** 16 m patches, each cell's shader chosen from the patch map; on Dx10 / 11 the height comes from the
height map in the vertex shader (fragment `MainVTex`); tiled layers read the mask atlas, rule layers are computed;
roads and decals are baked strips; undergrowth has its own entries (RNDR-TERR-1 - RNDR-TERR-5). On Dx9 the patches
use fragment `MainBuffer` and the height arrives as a vertex stream (XSH-DX-1).

**Water.** Visual water range by range in world positions; water that reads the height map takes the terrain's scale
and offset; the WW2 water's alpha is its depth below the surface (RNDR-WATER-1 - RNDR-WATER-3).

**Weather, light and sky.** The level's weather entity names the active state, and the state names the light, fog,
sky and post-process values (RNDR-WTHR-1, RNDR-WTHR-5, WTH-CLS-1, WTH-CLS-2). Light colours are colour times
intensity (RNDR-WTHR-2). No object reads fog: sky and haze are one pass over the depth (RNDR-WTHR-3). The sky is the
`EnvironmentMain` shader on a dome at 0.9 of the view distance (RNDR-SKY-1, RNDR-SKY-2); how the panoramic cloud layer
composites is open (RNDR-SKY-3). Baked lighting is occlusion and irradiance volumes, not lightmaps (RNDR-LIGHT-1,
LIGHT-BAKE-1 - LIGHT-BAKE-6, LIGHT-IRR-1 - LIGHT-IRR-3); the outdoor light reaches shaders as engine parameters 30 - 37
(LIGHT-OUT-1); one point light per draw (LIGHT-PT-1). DICE's data has 28 weather systems and 355 states
(WTH-STATE-1); BF1943 shipped no night (LIGHT-SKY-4).

**Post-process and shadows.** Luminance, exposure, bloom and a filmic tonemap (RNDR-POST-2); HBAO with its settings in
the executable (RNDR-POST-3); three shadow cascades drawn with the depth-only programs (RNDR-SHAD-1). On Dx10 / 11 the
cascades share one atlas in three quadrants; on Dx9 only `outdoorLightShadowTransform0` is ever declared and the
shadow map is a hardware comparison texture (XSH-DX-1).

**Render state.** Each program carries a state word (blend, depth, cull; SHDB-RS-1). Alpha test lives in the Dx10 / 11
pixel shader, not in the render state (SHDB-RS-2, XSH-ALU-2). Several Wake defects were a donor's state word left on
translated code (the opaque `0x180` where BF1943 has `0x981` or `0x4183`; see the ledger).

**Faults not yet explained:** a jump to 0x00F30005 after a plane death on Coral Sea (RNDR-CRASH-1; not reproduced
since 2026-11-15) and a released texture view left in a slot crashing the state flush at 0x9BC68E (RNDR-CRASH-2).

## 2. Shaders for ported content

BFBC2's databases hold compiled PC code only, so content ported from the Xbox 360 needs PC programs. There are two
ways, and battlefield-opfor's installed levels use both:

| Way | What it is | Where it is used |
|---|---|---|
| **Donor** | a stock BFBC2 entry cloned under the ported mesh's name, its textures swapped to ours by role (SHDB-LVL-3, XSH-MERGE-2) | Dx9 in OPFOR's pipeline; hand-held weapons; rotors, propellers and glass on purpose (`KEEP_DONOR`); BFBC2's own models that a level places |
| **Translated** | BF1943's (or BFBC1's) Xenos microcode decoded, translated to HLSL and compiled for the PC (XSH-SCOPE-1) | Dx10 / 11 objects, terrain patches and strips, sky domes, water, soldiers; Dx9 only in the out-of-tree build (2.3) |

### 2.1 The translator
- **Where it lives.** The canonical translator is the suite's Rust crate `<suite>/rust/bc2-shader` (`hlsl.rs`; round
  E3f; the Python twin was retired on 2026-11-18 and its recorded answers are the oracle) (XSH-SCOPE-2). Its proof is
  differential: each translated program against BF1943's own microcode run by the suite's Xenos interpreter
  (`xdiff`): Wake's 815 pixel shaders, then vertex shaders and every Xbox database in round XD2 (2026-11-27;
  BENCHMARKS "XD2").
- **xenolith's copy.** xenolith has its own `x360-xenos-shader` crate (`<xenolith>/platform/x360-xenos-shader`), which
  had drifted from the suite's (XM0, 2026-11-27). Round SC1 synced its `hlsl.rs` with the suite's (xenolith `a1c0aab`,
  from suite `5c9db803`), is adding a shader-model-3 emission mode (`0b8e1e5`; `3935701` work in progress) and a
  database builder crate `x360-frostbite-shaders` (`f0e6609`), all on SC1's branch and **not merged** on 2026-11-28.
- **What it does that the console did not need:** D3D9-style multiplication, 0 times anything is 0 (XSH-ALU-1); alpha
  test moved into the pixel shader (XSH-ALU-2); a guard on every block for overlapping forward jumps (XSH-CF-1);
  binding tables generated from the compiled code, never copied from the donor (XSH-BIND-1); the terrain's named
  constants kept named (XSH-BIND-2); a program's key from the part's own layout and BF1943's mesh kind (XSH-KEY-1); a
  BF1943 program picked by fetch format, not by offset alone (XSH-FETCH-1, XSH-FETCH-2); terrain patches onto BFBC2's
  two patch layouts (XSH-PATCH-1). Most of these were a Wake defect first (see the ledger).
- **Opt-in adapters** that the Wake converter enables (`Interface` flags): the PC shadow atlas (`pc_shadow_atlas`:
  BF1943's single-cascade lookup mapped onto BFBC2's three-quadrant atlas), per-texture sampler routing (BF1943's own
  wrap or clamp per fetch instead of one donor sampler), a static visibility palette, and the Willys wheel decal mask.

### 2.2 What is translated, per content and API (2026-11-28)

| Content | Dx10 / Dx11 | Dx9 |
|---|---|---|
| BF1943 objects, architecture, vegetation, vehicles (OPFOR's `wake_translate`, run as `Objects/ -Objects/Weapons`) | translated, except rotors, propellers and glass (`KEEP_DONOR`) | donors in OPFOR's pipeline (the Dx9 port was deferred by the user on 2026-11-15); translated in battlefield-opfor's install (2.3) |
| BF1943 terrain patches (Wake's 34 entries) and strips | translated since 2026-11-12 | donors with fewer layers in OPFOR's pipeline |
| BF1943 sky domes (every map) | translated (Wake 2026-11-12, the others 2026-11-15) | donor |
| BF1943 water (Wake's two ocean colour programs) | translated pixel code on native vertex and depth programs (2026-11-12) | donor |
| BF1943 soldiers and first-person arms (35 entries) | translated since 2026-11-15 (OPFOR `8deebdb`; the arms' shards were the translator's address-register timing, suite `7fc8903`) | 42 donor entries (CA0) |
| BF1943 hand-held weapons | donors: 82 entries per level, 6 translated (CA0). The user, 2026-11-28 (K26): translate them on Dx9, Dx10 and Dx11 for completeness, as switchable output, but keep the working donor weapons with their own shaders as the in-game default (they can aim down sights in first person); the work is part of SC1 (review decision WW2-TRANSLATE) | donors (the default) |
| BF1943 rifle-grenade projectiles and effects | 4 donors per level (CA0) | donors |
| BFBC1 levels' ported meshes | about 5,800 translated shaders in the installed databases (CA0; the out-of-tree build, 2.3) | same build |
| BFBC1 Gunrack (41 mesh sets) | no entries: mp_012gr's donor databases only, so invisible on every API (CA0 rank 1; SC1's first target) | same |
| BFBC1 mp_beachhead_day1 | no PC shader path: its `shaders.dbx` is still the Xbox one, and two big-endian Xbox databases are typed Dx9 (CA0 rank 2) | same |
| BFBC1 minimap shader collections | Xbox only: 27 UI mesh sets per level with no entries (CA0 rank 6) | same |

A program's compiler string tells a donor from a translation: DICE's PC code says HLSL 9.27.952.3022, the
translator's output 10.1 (`d3dcompiler_47`) (CA0's method).

### 2.3 Who built the installed databases
- **OPFOR's pipeline** (`<opfor>/src/tools/ww2/`: `wake_shaders`, `wake_translate`, `ww2_char_shaders`, `wake_sky`,
  `wake_shore`; on the suite's Rust core since rounds OR3a - OR3c, 2026-11-22 / 23) builds Dx10 / 11 translations and
  Dx9 donors, gated by its fidelity checks (`fidelity_checks.py`, the last step of `rebuild_all`).
- **battlefield-opfor's installed BF1943 and BFBC1 levels** (written 2026-11-26) contain more than either repository
  can build: Dx9 shader-model-3 translations (Wake: 5,966 programs), the BFBC1 translations and re-translated Dx10 / 11
  entries. SC1 traced them (2026-11-27) to Python scripts run from a session scratch folder outside every repository:
  they take the suite translator's SM4 HLSL, rewrite it as SM3, and patch the installed
  `modules/bf1943/levels/*/level-00.fbrb` and the BFBC1 bundles in place. SC1 keeps copies of the scripts as
  provenance (`<rounds>/bfo-shaders/stage/provenance/`) and is moving the capability into xenolith (2.1). Until SC1
  merges, **no repository reproduces battlefield-opfor's installed shader databases**; `opfor-cli` at HEAD only copies
  mp_012gr's three donor databases into the BFBC1 levels (`crates/opfor-cli/src/port.rs`, `DONOR_LEVEL`). This
  settles the provenance question of contradiction K1 ([../issues/contradictions.md](../../../issues/contradictions.md)).

### 2.4 The Dx9 port
The plan of 2026-11-15 ([WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../../../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md))
measured what Dx9 needs and what it cannot take: SM3 only; 33 BF1943 terrain patch entries need 17 - 22 pixel samplers
(the cap is 16); 4 pixel shaders read 11 interpolators (the cap is 10); no integers, bit operations or texture-size
queries; no NaN or infinity literals; a hardware comparison shadow map instead of raw depth; only cascade 0's
transform. The user deferred it ("DX9 can wait for now", 2026-11-15), leaving decisions D1 (the shadow filter), D2
(the over-16-sampler patches) and D3 (phasing) open. The out-of-tree Dx9 build (2.3) and SC1's SM3 mode overtake the
plan in practice, but none of D1 - D3 has a recorded ruling, and how the out-of-tree build handles shadows and the
over-16-sampler patches is unreviewed (**to confirm** in SC1's report).

## 3. Host-side render patches
battlefield-opfor's host and OPFOR's module patch two render paths, both for the Pacific minimap (full records:
[host-patching/era-menus.md](../../../engine/host-patching/era-menus.md) and the suite's patch-site table, `era_menus.toml`, on the
suite's hk0 branch):
- **0x921CF7**, in the minimap draw (0x921680): skips the second quad, the `CombatAreaShader` overlay that blacked out
  everything outside the combat area, resuming at 0x921E29. Gated on the session era in the host; OPFOR gates it on
  the level's map context since 2026-11-12.
- **0x921CDB**, same function: binds a host-built state for `Systems/UI/Shaders/PacificMinimap_Wake`, which continues
  the sea past the minimap image's edge. Its first build cloned the wrong UI shader (the map pass is `AlphaTexture`,
  the map at t0 and the alpha map at t1, not `Texture`), so the game dropped the draw; fixed 2026-11-13.
- The UI's shader states are created in 0x921420, which also obtains `CombatAreaShader`.

## 4. The editor's view and what still needs a capture
The suite's game-accurate view (`bc2-render`; RNDR-VIEW-1, RNDR-VIEW-2) draws levels offline. Its known gaps (suite
BENCHMARKS R5d; R5e, the WW2 open sea drawn black) and the open spec questions (sun, exposure, the fog composite, the
panoramic clouds) need RenderDoc captures, which wait for in-game testing to resume.

## 5. Open
- SC1's result: the SM3 mode, the Gunrack and mp_beachhead_day1 databases, and a reproducible build of the installed
  levels.
- The Dx9 decisions D1 - D3 (the user's). The hand-held weapons are settled (K26, 2026-11-28): donors stay the
  default, the translations are switchable output.
- RNDR-CRASH-1, RNDR-CRASH-2, RNDR-SKY-3, and the open questions at the end of each spec chapter.
- The spec rules XSH-DX-1 and XSH-SCOPE-1 were corrected to the shaders-100% facts (Dx9 translated through xenolith's
  SM3 mode) by BFO-TIDY1a, 2026-12-04; see K27 in [../issues/contradictions.md](../../../issues/contradictions.md).

## Sources
- `<suite>/spec/engine/rendering.md` (RNDR-*, 45 rules), `<suite>/spec/engine/lighting.md` (LIGHT-*),
  `<suite>/spec/engine/weather.md` (WTH-*), `<suite>/spec/formats/shaderdb.md` (SHDB-*, XENOS-*),
  `<suite>/spec/transforms/shaders.md` (XSH-*), `<suite>/spec/engine/crashes.md`.
- `<suite>/rust/BENCHMARKS.md`: R5d, R5e, OR3a, OR3b, OR3c, XD2.
- Addresses checked on 2026-11-28 against DC0 (`bc2tools exedb --info`) and the patch-site table
  (`<suite>/spec/engine/patch_sites/era_menus.toml`, suite branch hk0): 0x98BD6E lies in the draw-record builder
  0x98BCE0; 0x921CF7, 0x921CDB and 0x921E29 in the minimap draw 0x921680; 0x921420 is a function start.
- [CA0 report](../../../research/rounds/CA0_REPORT_2026-11-27.md) (2026-11-27) and its
  [summary](../../../research/rounds/ca0-summary.md).
- SC1's branch (xenolith `a1c0aab`, `0b8e1e5`, `3935701`, `f0e6609`, `5a23ded`; battlefield-opfor `fece73e`) and its
  stage folder (2026-11-27 / 28), read only.
- project-opfor-bfbc2 commits `c45fcb4` (terrain patches, 2026-11-12), `73fe510` and `8deebdb` (soldiers, 2026-11-15),
  `4a0b259` (Dx9 deferred, 2026-11-15), `0831d0a` (OR3c, 2026-11-23).
- [WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../../../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md),
  [WW2_SHADER_AUDIO_AUDIT.md](../../../research/opfor/WW2_SHADER_AUDIO_AUDIT.md),
  [WW2_VISUAL_PARITY.md](../../../research/opfor/WW2_VISUAL_PARITY.md),
  [PACIFIC_GAP_ANALYSIS.md](../../../research/opfor/PACIFIC_GAP_ANALYSIS.md) (its 2026-11-15 entries), and the Wake reviews
  listed in [rendering-ported-content.md](../../../engine/rendering-ported-content.md).
