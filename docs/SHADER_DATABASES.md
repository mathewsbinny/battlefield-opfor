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

## `ww2_weapon_shaders` (`config/opfor.ini`, `[bf1943]`)

| Value | The WW2 hand-held weapons |
|---|---|
| `donor` (default) | their working DICE donor shaders, exactly as installed: these setups can aim down sights in first person |
| `translated` | BF1943's own shaders for every hand-held weapon entry, rifle-grenade projectile and scope / glass part, on Dx9, Dx10 and Dx11 (the BF1943 weapons cannot aim down sights in first person) |

`opfor-cli bf1943-level-shaders --ww2-weapon-shaders donor|translated` overrides the file for one run. The step always
starts from the level as the WW2 pipeline installed it (kept as `level-00.fbrb.ww2base` beside it on the first run),
so switching back to `donor` restores the donors. Re-run the step after changing the setting.
