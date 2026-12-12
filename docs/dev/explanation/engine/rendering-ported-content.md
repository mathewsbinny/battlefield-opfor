---
title: Rendering ported content
type: explanation
audience: developer
status: current
owner: rendering
last-reviewed: 2026-12-12
---
# Rendering ported content

This page explains why ported Xbox 360 content draws wrongly in BFBC2's PC renderer, the defect classes found on
BF1943's Wake Island, the rule that now prevents each one, and what is still open for BF1943 Vanilla. Read it before
you change a shader, texture or level converter for a ported game. The renderer and the shader translator are
explained in [rendering and shaders](rendering-and-shaders.md).

## The problem
When BF1943's Wake Island was first drawn by BFBC2's renderer, almost every visual fault came from a few causes. Each
was a place where the port kept something of a BFBC2 donor that did not fit BF1943's code or data. Fixing one symptom
at a time would have hidden the class; so each class has one rule, applied in the converter that produces the data.

## How it works

### Defect classes and their rules
| # | Class | What went wrong | The rule now |
|---|---|---|---|
| C1 | Donor binding tables | Translated programs kept the donor's engine texture table, which bound the shadow map and reflection cube over live material slots; the shoreline waves wrote black over the beach. | Tables are generated from the compiled code's resource declarations (`XSH-BIND-1`). |
| C2 | Shadow atlas | BF1943 samples one cascade map at its own UVs; BFBC2's Dx10 / 11 objects read a three-quadrant atlas. | An opt-in shadow-atlas adapter. |
| C3 | Visibility palette | BF1943's `boneMatrices` / `boneVectors` are either transforms or a palette whose `.x` is a visibility flag; replacing both with world rows hid objects when they rotated. | World-row substitution only for matrix constants. |
| C4 | Program choice by offset | A program picked by element offsets only drew the Zero's propeller inside the plane. | Programs are picked by fetch format too (`XSH-FETCH-1`). |
| C5 | Sampler addressing | Every fetch went through one sampler with the donor's states, so repeating textures clamped (stretched roofs and walls). | Per-texture sampler routing from BF1943's wrap / clamp records; donor addressing is rejected. |
| C6 | Render state | Translated code kept the donor's opaque state, so blended overlays (shore waves, bunker dirt, sky dome) drew opaque. | BF1943's state is restored per entry; opaque overlays are rejected. |
| C7 | Texture meaning | Packed channels (for example `Concrete_01_RGB`) were treated as colour; native L8 textures missed channel adaptation. | Source art is protected by default; packed textures are reconstructed per mip. |
| C8 | Lighting units | The weather adapter scaled some lights and not others. | One common factor on every light, its inverse on exposure. |
| C9 | Donor water and sky | The ocean and sky came from BFBC2 maps. | BF1943's own ocean programs and sky domes, translated. |
| C10 | Particle atlases | Emitters were authored against other atlases than the one shipped. | One merged atlas pair, with the emitters re-pointed. |
| C11 | Address-register timing | `MAXA` / `MAXAS` set a0 before the co-issued half read it: arms drew as shards, tracks tore. | Fixed in the suite's translator. |
| C12 | Shared decals | A shared vehicle decal layer printed lettering on wheel rims. | A part mask on the affected entry. |
| C13 | UI map passes | The combat-area overlay blacked out the pause map outside the play area. | The host skips the overlay (0x00921CF7) and draws Wake's ocean extension (0x00921CDB) on WW2 maps (`crates/opfor-host/src/eras/pacific.rs`). |

The pattern behind all of them is the conversion-depth rule: every repair lives in its producer (the suite or
xenolith), never in a hand-patched output, and is proven against DICE's or BF1943's own data
([ADR 0004](../../../decisions/0004-each-game-matches-its-original.md)).

### The graphics API for ported games
The BFBC1 and BF1943 era folders' `settings.ini` keep `DxVersion=auto`, which the game resolves to Dx11, then Dx10,
then Dx9 (renderer start-up 0x5EF3B0). The host writes `auto` when it prepares the folder over a missing or invalid
value and over a Dx9 copied from the base game's settings; it never writes an explicit 11 or 10. A value the player
set later is kept; on Dx9 the Hub's era page and the host log show a one-line notice. The rules are in
`opfor_vfs::gfx` (`crates/opfor-vfs/src/gfx.rs`); see
[ADR 0008](../../../decisions/0008-ported-games-default-to-dx10-and-dx11.md).

## Limits
Still open for BF1943 Vanilla. **static only**: none of these has been re-checked in game since the port moved to
bfo.
- **Terrain detail:** the installer disables BF1943's spline and quad decals (roads, tracks, wet patches) because the
  donor paths drew across the sky. Restoring them needs BF1943's decal materials handled properly.
- **Seabed shading:** some terrain programs are still donors whose seabed height gates do not match Wake's water level.
- **The extended hut's concrete base:** BF1943's BeachHouse_t02 names a StoneGround partition that no shipped bundle
  defines; the t01 base is installed as a documented fallback.
- **Seated occupants** sit misaligned in some vehicles; no cause is established.
- **Unconfirmed in game:** the shadow atlas (C2), building textures (C5) and flag hoisting (C11).
- **Effects BFBC2 cannot express:** BF1943's aircraft-only flak proximity list (`VehicleDetonationTargets`) and the
  emitters' `ClipScaleAlphaThreshold` and `OnCollisionSpeedThreshold`.
- **Donors and Dx9:** emitters, WaterOcean, weather programs and Dx9 sampler allocation are tracked as `RX-BF43-1` to
  `RX-BF43-6`; making Dx9 faithful is `GFX-02`.

## See also
- [BF1943](../eras/bf1943.md) and [BFBC1](../eras/bfbc1.md).
- [Shader databases](../shader-databases.md).
- `<suite>/spec/transforms/shaders.md` (XSH-*), `<suite>/spec/formats/shaderdb.md` (SHDB-*).
