# Shader databases for ported content

Every ported level and menu scene draws through its own PC shader databases (`<Name>/Dx9_Single.res`,
`Dx10_Single.res`, `Dx11_Single.res`), named by a DICE-style `shaders.dbx` (render paths `ShaderRenderPath_Dx9/10/11`).
They are built during the install by `utility/xenolith.exe` (crate `x360-frostbite-shaders`, round SC1) from the Xbox
360 databases: the console shaders translated (Xenos microcode -> HLSL -> `d3dcompiler_47`, which ships with Windows) for
Dx9 (shader model 3), Dx10 and Dx11, over PC entries merged or cloned from stock BFBC2 levels.

| Step | Runs | Builds |
|---|---|---|
| `opfor-cli port-bfbc1` | `xenolith bfbc1-level-shaders` per level | the level's databases and its minimap scene's |
| `opfor-cli bfbc1-mainmenu` | `xenolith gunrack-shaders` | one set per Gunrack scene (40 weapons) |
| `opfor-cli port-bf1943`, `opfor-cli bf1943-level-shaders` | `xenolith bf1943-level-shaders` per installed level | the WW2 pipeline's databases with BF1943's shaders translated |

What stays on DICE's shaders on purpose: materials DICE shares (the stock water `Shaders/Water*`, post-processing, the
undergrowth mask), rotors / propellers / glass on vehicles (they need engine values BFBC2 does not send), and a program
the hardware model cannot hold (a Dx9 terrain patch past shader model 3's 32 temporaries; a material whose pixel
shader reads more than 40 interpolated values). The build reports every entry kept on its donor and why.

## BF1943 levels: DICE's own meshes and BF1943's textures (RX-BF43-4 / RX-BF43-7)

A BF1943 level draws many of DICE's own meshes: the hedgehogs, `House_06_8x8`, the `ConcreteShard` mesh particle and
most of the ~750 meshes the level's stack (level, `ww2_common`, `mp_common`) resolves to DICE's `mp_common` copy.
`bf1943-level-shaders` is given DICE's `mp_common` with `--dice`. A mesh whose resolved copy is DICE's (or is
byte-identical to it, LOD data included, or keeps DICE's LOD data and every one of DICE's shader sets) keeps DICE's
shaders, which are the ground truth for it. No BF1943 material of a similar name is put on it.

Before this, nothing named the twins. The translator gave the hedgehogs BF1943's material, and that material binds
BF1943 textures (`Textures/Street_Objects/Metal_Hedgehog_t01v01_C`, ...) that no bundle of the stack holds, so the
hedgehogs drew black.

The textures BF1943's own materials bind that the stack does not hold still have to resolve. The step passes
port-fbrb's conversion of the user's own XBLA data (`modules/bf1943/ported/.../<level>/reduced-level-00.fbrb` and
`levels-common-00.fbrb`) with `--textures-from`, and xenolith copies each missing texture into the level. It prints
`textures: N copied ..., M still unresolved`; the unresolved ones belong to DICE entries of meshes the level never
loads. bfo ships none of these files: they are made on the user's machine from the user's own copy.

## `ww2_weapon_shaders` (`config/opfor.ini`, `[bf1943]`)

| Value | The WW2 hand-held weapons |
|---|---|
| `donor` (default) | their working DICE donor shaders, exactly as installed: these setups can aim down sights in first person |
| `translated` | BF1943's own shaders for every hand-held weapon entry, rifle-grenade projectile and scope / glass part, on Dx9, Dx10 and Dx11 (the BF1943 weapons cannot aim down sights in first person) |

`opfor-cli bf1943-level-shaders --ww2-weapon-shaders donor|translated` overrides the file for one run. The step always
starts from the level as the WW2 pipeline installed it (kept as `level-00.fbrb.ww2base` beside it on the first run),
so switching back to `donor` restores the donors. Re-run the step after changing the setting.
