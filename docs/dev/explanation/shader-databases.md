---
title: Shader databases for ported content
type: explanation
audience: developer
status: current
owner: render
last-reviewed: 2026-12-11
---
# Shader databases for ported content

This page explains how Setup builds the PC shader databases of every ported level and menu scene, and which entries
stay on DICE's own shaders on purpose. Read it with [rendering and shaders](engine/rendering-and-shaders.md), which
explains how the engine uses the databases.

## The problem
Every ported level and menu scene draws through its own PC shader databases (`<Name>/Dx9_Single.res`,
`Dx10_Single.res`, `Dx11_Single.res`), named by a DICE-style `shaders.dbx` with the render paths
`ShaderRenderPath_Dx9`, `ShaderRenderPath_Dx10` and `ShaderRenderPath_Dx11`. The console games ship only Xbox 360
databases, and bfo may not ship EA content, so the databases must be built on the player's machine from the player's
own copy.

## How it works
`utility/xenolith.exe` builds the databases during the install (crate `x360-frostbite-shaders`). It translates the
console shaders (Xenos microcode to HLSL, compiled with `d3dcompiler_47`, which ships with Windows) for Dx9 (shader
model 3), Dx10 and Dx11, over PC entries merged or cloned from stock BFBC2 levels.

| Step | Runs | Builds |
|---|---|---|
| `opfor-cli port-bfbc1` | `xenolith bfbc1-level-shaders` per level | the level's databases and its minimap scene's |
| `opfor-cli bfbc1-mainmenu` | `xenolith gunrack-shaders` | one set per Gunrack scene (40 weapons) |
| `opfor-cli port-bf1943`, `opfor-cli bf1943-level-shaders` | `xenolith bf1943-level-shaders` per installed level | the level's databases with BF1943's shaders translated |

The build reports every entry it keeps on a DICE donor, and why.

### What stays on DICE's shaders
- Materials DICE shares: the stock water `Shaders/Water*`, post-processing, the undergrowth mask.
- Rotors, propellers and glass on vehicles: they need engine values BFBC2 does not send.
- A program the hardware model cannot hold: a Dx9 terrain patch past shader model 3's 32 temporaries, or a material
  whose pixel shader reads more than 40 interpolated values.

### BF1943 levels: DICE's own meshes
A BF1943 level draws many of DICE's own meshes: the hedgehogs, `House_06_8x8`, the `ConcreteShard` mesh particle,
and most of the roughly 750 meshes the level's stack (level, `ww2_common`, `mp_common`) resolves to DICE's
`mp_common` copy. `bf1943-level-shaders` is given DICE's `mp_common` with `--dice`.
- A mesh whose resolved copy is DICE's keeps DICE's shaders, which are the ground truth for it. So does a mesh that
  is byte-identical to DICE's (LOD data included), or keeps DICE's LOD data and every one of DICE's shader sets.
- No BF1943 material of a similar name is put on such a mesh. A BF1943 material binds BF1943 textures that no bundle
  of the stack holds, so the mesh would draw black.

The textures that BF1943's own materials bind must still resolve. The step passes the conversion of the user's own
XBLA data (`modules/bf1943/ported/.../<level>/reduced-level-00.fbrb` and `levels-common-00.fbrb`) with
`--textures-from`, and xenolith copies each missing texture into the level. It prints
`textures: N copied ..., M still unresolved`; the unresolved ones belong to DICE entries of meshes the level never
loads. bfo ships none of these files: they are made on the user's machine from the user's own copy.

### The `ww2_weapon_shaders` setting
`config/opfor.ini` `[bf1943]` `ww2_weapon_shaders` chooses the shaders of BF1943's hand-held weapons:

| Value | The hand-held weapons |
|---|---|
| `donor` (default) | their working DICE donor shaders, exactly as installed; these setups can aim down sights in first person |
| `translated` | BF1943's own shaders for every hand-held weapon entry, rifle-grenade projectile and scope or glass part, on Dx9, Dx10 and Dx11; the BF1943 weapons cannot aim down sights in first person |

`opfor-cli bf1943-level-shaders --ww2-weapon-shaders donor|translated` overrides the file for one run. The step always
starts from the level as first installed (kept as `level-00.fbrb.ww2base` beside it on the first run), so switching
back to `donor` restores the donors. Run the step again after changing the setting.

## Design choices
- **Built on the user's machine.** The databases contain DICE's and the console games' compiled code, which bfo may
  not ship; Setup makes them from the user's own files.
- **DICE's shaders for DICE's meshes.** A mesh that is DICE's own keeps DICE's programs; a translated BF1943 material
  on it binds textures the level does not hold.
- **Donor weapons by default.** The translated weapons lose aiming down sights in first person, so the working donors
  stay the default and the translation is a switch.

## Limits
- Dx9 is not faithful for the ported games yet; see [rendering and shaders](engine/rendering-and-shaders.md).
- A database is rebuilt only when its step runs again (a re-port or `bf1943-level-shaders`).

## See also
- Code: `crates/opfor-cli/src/port.rs` (`translate_bf1943_levels`, the BFBC1 level step),
  `crates/opfor-cli/src/games/bfbc1/bfbc1.rs` (the Gunrack step).
- Spec: `<suite>/spec/formats/shaderdb.md` (SHDB-*), `<suite>/spec/transforms/shaders.md` (XSH-*).
- [UI 3D scenes](engine/ui-3d-scenes.md) for the Gunrack.
