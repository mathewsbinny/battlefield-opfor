---
title: Rendering and shaders
type: explanation
audience: developer
status: current
owner: render
last-reviewed: 2026-12-11
---
# Rendering and shaders

This page explains how BFBC2's PC renderer (build 795745; Direct3D 9, 10 and 11) draws a level, how content ported
from the Xbox 360 gets shader code the PC can draw, and how the graphics API is chosen. The build steps for the ported
databases are in [shader databases](../shader-databases.md); what went wrong on the first ported levels is in
[rendering of ported content](../../../engine/rendering-ported-content.md).

## The problem
A BFBC2 level draws only through compiled PC shader programs in its own databases. The Xbox 360 games ship Xenos
microcode instead, which no PC can run. A mesh part without a matching program crashes the game, and a program
copied from a look-alike BFBC2 asset draws the wrong thing. bfo must give every ported mesh faithful PC programs on
Dx9, Dx10 and Dx11.

## How it works

### Shader databases
- A level draws only through its own three databases (`Dx9_Single.res`, `Dx10_Single.res`, `Dx11_Single.res`), found
  by the level's name and listed in its `shaders.dbx` (a `ShaderDatabaseCollection` with one `ShaderRenderPath_DxN`
  each) (RNDR-DB-1, SHDB-LVL-1).
- They hold compiled code only, no HLSL source (RNDR-DB-2). The three PC kinds differ only in vertex inputs and code
  (SHDB-HDR-3): Dx9 is shader model 3 (`vs_3_0` / `ps_3_0`), Dx10 and Dx11 are DXBC (SHDB-DXBC-1).
- Dx9 caps what a program may use: 16 pixel samplers, 10 interpolators, `c` registers only (RNDR-DB-3).
- The UI, menus and post-processing have their own databases in the shared bundles (RNDR-POST-1).

### From a mesh part to a draw
One draw per mesh part: the entry `<mesh>/<shader>`, and in it the main-pass program whose key matches the part's
vertex layout (RNDR-DRAW-1, SHDB-KEY-1). Engine values reach a program by name; material values reach it by register
inside the window its block header gives (RNDR-DRAW-3, RNDR-DRAW-4, RNDR-DRAW-8). Bone-placed programs carry their
world transform in the bone palette (RNDR-DRAW-5).

Two faults follow from missing data. They are the commonest crashes in ported content
(`<suite>/spec/engine/crashes.md`):

| Fault | Cause | Rule |
|---|---|---|
| 0x98BD6E, in the draw-record builder 0x98BCE0 | a part whose layout has no program in its entry, or a mesh with no entry at all | RNDR-DRAW-6 |
| 0x8D59FB | a mesh set whose LOD settings do not resolve | RNDR-DRAW-7 |

### Order, terrain, water and sky
- **Order:** opaque, then alpha-tested, then blended farthest first (RNDR-ORD-1, RNDR-ORD-2). The depth buffer holds
  view distances and is made before its first reader (RNDR-ORD-3). LODs switch at the mesh's LOD-settings distances
  (RNDR-LOD-1).
- **Terrain:** 16 m patches, each cell's shader chosen from the patch map. On Dx10 / Dx11 the height comes from the
  height map in the vertex shader (fragment `MainVTex`); on Dx9 the patches use `MainBuffer` and the height arrives
  as a vertex stream (RNDR-TERR-1 to RNDR-TERR-5, XSH-DX-1).
- **Water:** visual water range by range in world positions; water that reads the height map takes the terrain's
  scale and offset (RNDR-WATER-1 to RNDR-WATER-3).
- **Weather, light and sky:** the level's weather entity names the active state, and the state names the light,
  fog, sky and post-process values (RNDR-WTHR-1, RNDR-WTHR-5). No object reads fog: sky and haze are one pass over
  the depth (RNDR-WTHR-3). The sky is the `EnvironmentMain` shader on a dome at 0.9 of the view distance (RNDR-SKY-1,
  RNDR-SKY-2). Baked lighting is occlusion and irradiance volumes, not lightmaps (RNDR-LIGHT-1); the outdoor light
  reaches shaders as engine parameters 30 to 37 (LIGHT-OUT-1).
- **Post-process and shadows:** luminance, exposure, bloom and a filmic tonemap (RNDR-POST-2); HBAO (RNDR-POST-3);
  three shadow cascades (RNDR-SHAD-1). On Dx10 / Dx11 the cascades share one atlas in three quadrants; on Dx9 only
  cascade 0's transform is declared and the shadow map is a hardware comparison texture (XSH-DX-1).
- **Render state:** each program carries a state word (blend, depth, cull; SHDB-RS-1). Alpha test lives in the
  Dx10 / Dx11 pixel shader, not in the render state (SHDB-RS-2).

### Shaders for ported content
Ported content gets its programs one of two ways:

| Way | What it is | Where bfo uses it |
|---|---|---|
| **Translated** | the game's own Xenos microcode decoded, translated to HLSL and compiled for the PC (XSH-SCOPE-1) | BFBC1, BF1943 and Onslaught objects, terrain, sky, water and soldiers, on Dx9, Dx10 and Dx11 |
| **DICE's own** | a stock BFBC2 entry, kept or cloned under the ported mesh's name (SHDB-LVL-3, XSH-MERGE-2) | meshes that are DICE's own copies; shared materials (stock water, post-processing); rotors, propellers and glass; BF1943's hand-held weapons by default |

- The translator is the suite's `bc2-shader` crate; xenolith's `x360-xenos-shader` and `x360-frostbite-shaders`
  crates build the databases during the install. Each translated program is proven against the game's own microcode
  run by the suite's Xenos interpreter (`xdiff`).
- What the translator adds that the console did not need: D3D9-style multiplication where 0 times anything is 0
  (XSH-ALU-1), alpha test moved into the pixel shader (XSH-ALU-2), guards on overlapping forward jumps (XSH-CF-1),
  binding tables generated from the compiled code (XSH-BIND-1), and a program key from the part's own layout
  (XSH-KEY-1).
- A program's compiler string tells a donor from a translation: DICE's PC code names HLSL 9.27.952.3022, the
  translator's output `d3dcompiler_47`.

### Host-side render patches
The host patches the minimap draw (0x921680) for BF1943 (`crates/opfor-host/src/eras/pacific.rs`):
- **0x921CF7** skips the second quad, the `CombatAreaShader` overlay that blacked out everything outside the combat
  area, resuming at 0x921E29.
- **0x921CDB** binds a host-built state for `Systems/UI/Shaders/PacificMinimap_Wake`, which continues the sea past
  the minimap image's edge. The map pass is `AlphaTexture` (the map at t0, the alpha map at t1).

The site records are in [era menus](../../../engine/host-patching/era-menus.md).

### The graphics API
The engine picks Direct3D 9, 10 or 11 at start-up from `[Graphics] DxVersion` in the era's `settings.ini` (`auto`,
`9`, `10` or `11`; SET-*). On an era folder's first use the base game's own `settings.ini` is copied in, so the
player's choice carries over. When the folder still has none, the host writes one with `DxVersion=auto`, the window
size from `config/display.ini` and VSync off (`crates/opfor-host/src/imports.rs`, `userdata.rs`).

**Planned:** the ported games (BFBC1, BF1943, Onslaught) default to Dx11, or Dx10 where the GPU lacks 11, and a
player who forces Dx9 sees a notice that Dx9 is not faithful for that game yet (`GFX-01`). Dx9 parity for the ported
games is later work (`GFX-02`).

## Design choices
- **Translate, do not substitute.** A BFBC2 look-alike's program draws a different material. Faithful rendering means
  each game's own shaders, translated, and DICE's programs only where the mesh is DICE's own.
- **Dx10 and Dx11 first.** Faithful shaders are scoped to Dx10 and Dx11 for v1; Dx9's limits (samplers,
  interpolators, shadow lookup) make some BF1943 programs fall back to donors there.
- **Prove each program.** Differential tests against the console's own microcode catch translator errors before a
  level is installed.

## Limits
- A jump to 0x00F30005 after a plane death (RNDR-CRASH-1) and a released texture view left in a slot crashing the
  state flush at 0x9BC68E (RNDR-CRASH-2) are not explained.
- How the panoramic cloud layer composites is open (RNDR-SKY-3).
- Dx9 output for the ported games is not faithful yet (`GFX-02`).

## See also
- Spec: `<suite>/spec/engine/rendering.md` (RNDR-*), `<suite>/spec/engine/lighting.md` (LIGHT-*),
  `<suite>/spec/engine/weather.md` (WTH-*), `<suite>/spec/formats/shaderdb.md` (SHDB-*),
  `<suite>/spec/transforms/shaders.md` (XSH-*), `<suite>/spec/engine/crashes.md`.
- [Shader databases](../shader-databases.md), [rendering of ported content](../../../engine/rendering-ported-content.md).
