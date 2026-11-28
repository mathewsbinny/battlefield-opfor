# WW2 Dx9 shader port: plan (2026-11-15)

> **KB1 (2026-11-28):** still deferred, and overtaken in practice: battlefield-opfor's installed BF1943 levels carry an out-of-tree Dx9 SM3 translation (2026-11-26), and round SC1 is adding an SM3 mode to xenolith's translator. The measurements in sections 1, 2 and 8 stand; decisions D1 - D3 have no recorded ruling. Current truth: [../../engine/rendering-shaders.md](../../engine/rendering-shaders.md#24-the-dx9-port).

> Origin: project-opfor-bfbc2 `research/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md`, last changed in commit 4a0b259 2026-11-15, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **Status: deferred (the user, 2026-11-15: "DX9 can wait for now").** Nothing here is built. The findings (DICE's
> Dx9 conventions, the SM3 limits BF1943's programs break, the feasibility compile) are kept for when it resumes;
> the user's calls in section 9 are open.

Goal: on BFBC2's Dx9 renderer, the Pacific War levels draw with BF1943's own shader code, as Dx10 / Dx11 already do.
Today Dx9 draws DICE donor programs with BF1943's textures swapped in by role. The Dx9 gaps that follow from this:

- no ground normal maps;
- 6-7 layer patches drawn with fewer layers;
- DICE's layer blend instead of BF1943's;
- wet decals that draw nothing;
- black caustics;
- no translated sky, water or soldiers.

This is a plan only. No code was changed. Every number below was measured on 2026-11-15 from the built databases and
BF1943's source with throwaway scripts outside the repository. Each statement is tagged:

- **[verified]**: measured or read in code today.
- **[inferred]**: reasoned from that data, not yet proven.
- **[unknown]**: needs RE or an in-game test.

## 1. What Dx9 programs look like in BFBC2's databases

Measured on `work\ww2\wake\levels\wake_island_s\shaders\Dx9_Single.res`: 1,723 VS, 4,668 PS, 27,397 programs (the
Dx10 file has 27,229 and Dx11 17,281).

| Topic | Dx9 (DICE) | Dx10 / 11 (what the translator emits today) |
|---|---|---|
| Shader model | **[verified]** All shaders are SM3: every VS is `vs_3_0` (token 0xfffe0300) and every PS is `ps_3_0`. DICE compiled them with fxc 9.27.952.3022. There is no SM2. | vs/ps_4_0 and vs/ps_5_0 |
| Code blob | **[verified]** A flag byte, then D3D9 tokens (FORMAT.md section 4). The flag is 1 on only 16 VS: the emitters' `sampler_particleVertexShadowMap` vertex-texture shaders ("created only when the device has the capability"). | DXBC |
| Constants | **[verified]** `c<N>` registers from the CTAB. The binding-table register is `c<N>` (pcbuild docstring, FORMAT.md section 2). Highest register end: VS c212, PS c20. Own-block byte 0x18 equals the CTAB float4 end in 5,720 of 6,391 shaders. | `$Globals` offset / 16 |
| Engine constant names | **[verified]** The same names as Dx10, with two exceptions. (1) The terrain's named block constants (`posScale`, `posOffset`, `heightmapScaleAndOffsetXZ`, `heightmapDecalOffsetY`, the dynamic-mask parameters) never appear by name. They sit inside the `constants` array at the register the block record gives, which is exactly BF1943's Xbox convention. (2) **No Dx9 shader declares `outdoorLightShadowTransform1` or `2`**: only `...0`. On Dx10, 1,154 DICE VS declare all three. | named `$Globals` variables (pcbuild.ENGINE_NAMED) |
| Samplers | **[verified]** `s0` is the shadow map (`outdoorLightShadowmapTexture`, 4,360 PS) and the reflection cube is usually `s1`. Register (resource) tables have the same records as Dx10: id 38 kind 0x40 slot 0, id 39 kind 0x42 slot 1 (`02000000264000ff274201ff`). PS use at most 16 samplers (s0-s15). | `t<N>` plus separate SamplerStates |
| Vertex input | **[verified]** Section 4 ends in a D3DVERTEXELEMENT9 list, all usage TEXCOORD (5) with the usage index as the semantic (as on Dx10). Measured mapping from PC layout format to D3DDECLTYPE: 1→FLOAT1, 2→FLOAT2, 3→FLOAT3, 4→FLOAT4, 6→FLOAT16_2 or FLOAT16_4, 7/8→FLOAT16_4, 12→UBYTE4 (integer, read as 0..255 floats), 15→SHORT2, 19→SHORT2N, 21→SHORT4N. `pcbuild.dx9_decl` already writes this list. | input signature plus D3D11 element descs (`pcbuild.dx11_layout`) |
| Skinning | **[verified]** `float4x3 boneMatrices[60]` (180 registers, e.g. c18-c197), with the binding record count 60 (0x3c). Indices are UBYTE4 × 3 into `mova a0`, then `dp4 rX, v, c18[a0.x]`. Character VS: 4 bones (`a0.xyzw`). Vehicle and weapon kind 1: 1 bone. | `float4 boneMatrices[180]` indexed by int `a0`, bone_div 3 |
| Instancing | **[verified]** Stream 1 carries three FLOAT4 rows at offsets 0/16/32. Their usage indices come straight after the vertex's own (5-7, 6-8, 7-9 or 8-10, depending on the layout). The world matrix is rebuilt from them in the VS, as `INSTANCE_PRELUDE` does. (`wake_install.half_instance_input` already rewrites Dx9 edge-model rows to FLOAT16_4.) | TEXCOORD13-15, per-instance input elements |
| Shadow sampling | **[verified]** There are two DICE idioms. Objects: four `texldp` taps around the shadow coordinate (offsets ±`outdoorLightShadowmapSizeAndInvSize.zw`), averaged with `dp4 ... 0.25`. That is hardware depth comparison (PCF). Terrain and characters: one `texld` on s0, then `add r, -z, r.wxyz; cmp` and bilinear weights from `frac(uv * size)`. **[inferred]** That code gives the right answer whether the sampler returns four raw depths (Fetch4) or hardware 0/1 comparison results, so DICE wrote it to be vendor-agnostic. | raw depth `Load` plus the console's own compare (`xshadowuv` atlas) |
| Terrain patches | **[verified]** Dx9 patches use fragment `MainBuffer`, not `MainVTex`. **The height is a vertex stream, not a vertex-texture fetch.** The declaration is: stream 0 SHORT2 grid (TEXCOORD0), stream 1 SHORT2N height (TEXCOORD1, used as `v1.x*0.5+0.5`), stream 2 SHORT4N mask atlas (TEXCOORD2). Depth-pass VS chain: `mov, mad (height), mad (posScale/posOffset), dp4 x4`. The PS still samples `sampler_heightmap` (for normals) plus the mask-tile and dynamic-mask maps. | `MainVTex`; height fetched with `sample_l` in the VS (`pc_patch_position`) |
| Terrain strips | **[verified]** VS chain: `mad (w=1), add (heightmapDecalOffsetY), dp4 x4`. The declaration is the strip layout (FLOAT3, FLOAT2, FLOAT16_4). | `add, dp4 x4` |
| Fog | **[verified]** No constant or sampler name exists only in Dx9 (other than the two samplers named as textures on Dx10). **[inferred]** Fog and the transparency fade (`transparentStartAndEndAndClamp`, in DICE's Dx9 VS as on Dx10) reach shaders the same way on both renderers, so fog needs no Dx9-specific work beyond what Dx10 does. | same |
| Depth buffer (water) | **[verified]** DICE's Dx9 water PS samples `sampler_DepthBuffer` with `texld` at `(vPos + c13.x) * invScreenSize`: a half-pixel offset and a plain texture read. **[unknown]** Which format the engine creates for it (R32F linear, or INTZ). | `Load` on a linear depth texture |

**BF1943's side** (Wake's `single.res`: 735 VS, 815 PS) **[verified]**:

- The current translator accepts 728 VS and all 815 PS (the 7 refusals are the patch-VS tf22 and nested jumps it already refuses on Dx10).
- Temporaries: VS up to 20, PS up to 31.
- Constant registers end at VS c223 and PS c254 (literals sit high).
- Xenos instructions per shader: VS up to 264, PS up to 336.
- Relative addressing: 4,758 `c[a0]` reads in the VS (bones), 1,244 `maxas` and no `aL`.
- Predication: 11,327 predicated VS ALU ops, 8,055 PS; 1,681 `cond_exec_pred` blocks and 337 `cond_jmp`.
- Fetches: 7,881 `tfetch2D`, 272 `tfetchCube`, 800 `getWeights2D`, 71 `setTexLOD`, no gradient fetches. Only 5 VS fetch a texture (the patch height map). 63 PS read the screen position.
- Shadow idiom: 592 PS do 4 point-filtered `tfetch2D` of raw depth (±0.5 texel offsets) plus `getWeights2D` plus `sgt ref, depth` plus a weighted sum (a 2×2 PCF in code). 52 PS do this four times (16 taps).

## 2. Hard limits SM3 imposes on BF1943's code

| Limit | Who exceeds it | What to do |
|---|---|---|
| 16 PS samplers (s0-s15) **[verified]** | **33 terrain patch entries** (11 Wake, 10 Iwo Jima, 12 Guadalcanal; Coral Sea none) declare 17-22 samplers: 12-17 material textures plus the shadow map, height map, mask tile and two dynamic-mask maps. These are the 6-7 layer patches that already show today's Dx9 gap. | Section 4, phase 5: pack textures at build time (decision point D2). |
| 10 PS input registers (v0-v9) plus vPos/vFace **[verified]** | 4 PS read 11 interpolators: `Bricks_t01` and `TemplateWall_t02` (Wake, Iwo Jima, Guadalcanal). | Pack component-wise when the 11 do not all use 4 components (check the VS export masks); otherwise keep the donor for those two. |
| 12 VS output registers **[verified]** | VS write at most 11 interpolators plus the position. | Fits. |
| 256 VS / 224 PS float constants | Literals become `def` registers; the compiler allocates them. Bones take 180 registers plus about 20 engine registers. | Expected to fit (DICE's own skinned VS end at c197-c212). Proven by the compile survey (section 3). |
| Instruction slots | **[verified by the probe, section 8]** PS fit: max 470 slots. 40 of 703 VS exceed 512 (max 718); fxc accepts them for vs_3_0. **[inferred]** Current drivers allow 32,768. The translations run 3-5× DICE's instruction counts, which costs performance. | Check the caps on the test GPU. Optionally emit plain `*` where xdiff shows IEEE and legacy multiply agree. |
| No integers or bit ops | `asuint` / `asfloat` (the back-face sign bit in PsParamGen and the debug probe), `int a0`, `GetDimensions`, `Load`, `uint` loops | See section 3. |
| No NaN / inf literals **[verified]** | fxc refuses them (error X4579) after constant folding, e.g. `1.0 / 0.0` folded from a literal. | Clamp-folded helpers (FLT_MAX, never inf) in the SM3 helper block. |

## 3. Changes to the suite translator (`bfbc2-shader-tools`)

All of this is new code paths. The Dx10 / Dx11 output must stay byte-identical; a regression test compares it.

### 3.1 `xenos_hlsl.py`: an SM3 back end

Add `Interface.target = 'sm4' | 'sm3'` (default `sm4`). `_Emitter` keeps the IR walk (ALU, predicates, CF) and swaps
the target-specific parts:

1. **Declarations.**
   - `Texture2D/TextureCube name : register(tN)` plus `SamplerState` becomes `sampler2D/samplerCUBE name : register(sN)`.
   - On SM3 the sampler state belongs to the sampler register, so `sampler_registers` (the BF1943 sampler map from `wake_samplers`) must map to the **same** register as the texture. Sampler-state records in the parameter block then carry BF1943's states per register, exactly as the Dx9 block format already does (FORMAT.md section 1).
   - Engine constants keep their names; pcbuild reads the registers from the CTAB.
2. **Constant arrays and a0.**
   - Declare `boneMatrices` as `float4 boneMatrices[180]` (DICE uses float4x3[60], but the register span and the bind count/3 are the same).
   - Keep `a0` as a float: SM3 relative addressing is `mova` from a float, which the compiler emits for `arr[(int)x]`. Change `pending_a0` to emit `a0 = clamp(floor(x + 0.5), -256, 255)` as a float and index with `[a0 + k]`.
   - The co-issue ordering fix (`alu`, 2026-11-15) carries over unchanged.
3. **Texture fetch** (`fetch`):
   - `Sample` becomes `tex2D` or `texCUBE`.
   - `SampleLevel` becomes `tex2Dlod(s, float4(uv, 0, lod))`.
   - `SampleBias` becomes `tex2Dbias`.
   - Every VS fetch is explicit-LOD `tex2Dlod`.
   - **Texture sizes (`tdim`, `tsizeLod`) do not exist in SM3.** Bake them in: wake_translate already reads every BF1943 texture's header (`texture_header`), so pass `Interface.texture_sizes = {sampler register: (w, h, mips)}`. Engine textures take engine constants: the shadow map `outdoorLightShadowmapSizeAndInvSize`, the depth buffer `invScreenSize`, and the height map `heightmapPixelSizeAndAspect` (to verify per entry).
   - **Exact texel loads** (point fetches, `Load`): `tex2Dlod` at the texel centre `(floor(uv*size + off) + 0.5) / size`, clamped, mip from `tsizeLod`'s rule. **[inferred]** This is exact only when the bound sampler is point-filtered or the coordinate is exactly a texel centre at an explicit integer LOD. Both hold for a centred `tex2Dlod`, but xdiff must prove it per shader (section 6).
   - `getWeights2D` keeps `frac(uv*size - 0.5 + off)` with the baked size.
   - Unnormalized coordinates divide by the baked size.
4. **Shadow map: the main design point.**
   - Dx10 reads raw depth and runs BF1943's compare. Dx9 cannot read raw depth from a hardware shadow map: on NVIDIA and modern AMD/Intel, `tex2D` on a D24 comparison texture returns the compare result. **[inferred]** from DICE's `texldp` PCF and the project's earlier finding; **[unknown]** which format and vendor path BFBC2 picks on the test machine. Phase 0 settles it.
   - Planned design, *compare fusion*:
     1. Mark the registers a shadow `tfetch2D` writes.
     2. Track them through the IR to their only consumer: the `sgt` / `sge` / `setp` against the reference depth (in the 592 + 52 PS: `sgt r3, ref.xxxx, r15`).
     3. At that compare, emit per tap `c_i = tex2Dproj(shadow, float4(uv_i_centre, ref, 1)).x` and replace `sgt(ref, depth_i)` with `1 - c_i`. Hardware LESSEQUAL `ref <= depth` gives "lit"; BF1943's `ref > depth` gives "shadowed". The tie case agrees.
     4. Keep `getWeights2D` and BF1943's own weighted sum, so the filter is still BF1943's.
     5. Refuse the shader (TranslateError: the entry keeps its donor) when the fetched depth has any other use. The pattern survey (section 7, phase 1) counts how many do.
   - Cascades: on Dx9 only `outdoorLightShadowTransform0` is ever bound by DICE's shaders. BF1943's VS computes the three cascades from Transform0/1/2 (the Dx10 path packs them into the atlas with `xshadowuv`). **[unknown]** whether the Dx9 renderer fills indices 1 and 2 when a binding table asks, and what Transform0's atlas covers on Dx9. Phase 0 RE item R2. The fallback is a Dx9 `xshadowuv9` that maps every cascade through Transform0, as DICE's Dx9 shaders do.
   - The alternative if fusion is not robust: replace BF1943's shadow term with DICE's terrain idiom, which is vendor-agnostic. That is a fidelity compromise and needs the user's ruling (D1).
5. **Pixel inputs.** `SV_Position` becomes `VPOS`: integer pixel coordinates with no +0.5, so `floor()` already matches. `SV_IsFrontFace` becomes `VFACE` (float, sign = facing).
   - PsParamGen's "x sign bit on back faces" becomes `r.x = frontFace < 0 ? -(r.x + 0) : r.x`. That fails for x = 0 (no -0 test), so use `-max(r.x, 1e-30)` and xdiff it.
   - **[unknown]** D3D9's VFACE sign follows the cull-mode winding; check one double-sided BF1943 material in game.
6. **Outputs.** `SV_Target<k>` becomes `COLOR<k>`, the VS position becomes `POSITION`, and interpolators keep `TEXCOORD<k>` (D3D9 links VS and PS by semantic).
7. **Control flow.** The predicate and `if` structure is unchanged. Two SM3 restrictions apply:
   - Gradient fetches inside dynamic branches. Emit `[flatten]` on predicate `if`s that contain an implicit-LOD fetch, or hoist the fetch: BF1943's fetches have no side effects, so fetching unconditionally and selecting is legal.
   - `discard` inside branches becomes `clip()`.
8. **Helpers.** An SM3 helper block without `GetDimensions`, `asuint` or inf literals.
   - **[unknown]** Whether D3D9 GPUs keep IEEE NaN behaviour for `isnan` / `isinf` guards. Keep the guards (the compiler accepts them) but treat them as best effort.
   - Optional speed mode: plain `*` for `xmul` where xdiff shows no difference (measure before choosing).
9. **Vertex inputs.** On SM3 every input is float (`UBYTE4` arrives as 0..255 floats), so `INT_FORMATS` collapses to float4. The instance rows can keep TEXCOORD13-15 (legal on D3D9: usage index ≤ 15, 16 VS input registers); the declaration is ours.

### 3.2 `pcbuild.py`: Dx9 building blocks

Most of the reflection already exists: `ctab9`, `consts_dx9`, `dx9_decl`, and `compile_hlsl(..., 'vs_3_0')`.

Add:

- `named_registers9` and `globals_registers9`: the same as the DXBC versions, from the CTAB (registers of the engine-named constants, and the float4 end for block bytes 0x18 / 0x19).
- `engine_texture_slots9`: sampler registers of `sampler_<name>` engine textures.
- `resource_table_dx9(code)`: section-3 records from the CTAB sampler registers. Same id / kind / slot encoding as `resource_table_dxbc`. Verified: DICE's Dx9 tables are the same 4-byte records.
- `shader_blob9(code, vtf=False)`: the flag byte (1 only if the VS samples a texture) plus the tokens.
- `DECL9 = {1: 0, 2: 1, 3: 2, 4: 3, 6: 15|16, 7: 16, 8: 16, 12: 5, 15: 6, 19: 9, 21: 10}`: the measured map from section 1, beside `DXGI`. For format 6, copy the template program's own declaration type for that offset. DICE uses both FLOAT16_2 and FLOAT16_4.

### 3.3 `shaderdb.py`

Nothing new: Dx9 parse and write round-trip already (FORMAT.md section 5). The `Shader.tail` for Dx9 is the D3DVERTEXELEMENT9 list.

## 4. Project changes (`src\tools\ww2`)

### 4.1 `wake_translate.translate_db`: become dx-generic

- **Profiles.** Pick the compiler profile per renderer: `('vs_3_0', 'ps_3_0')` for dx 9 (line 699). Build the `Interface` with `target='sm3'`, `texture_sizes`, and the Dx9 shadow mode.
- **Wiring.** Element selection (`element_map`, `by_role`, `vertex_elements`) is layout-based and identical: section-7 layouts and mesh parts are shared by Dx9 and Dx11 for most GUIDs (FORMAT.md section 5). Build declaration types from `DECL9`, and write the tail with `P.dx9_decl(...)` instead of `P.dx11_layout`. Instance rows are `(1, 16*j, FLOAT4, 13+j)`.
- **Binding tables.** Use `consts_dx9` and the CTAB first register. Bone divisor 3 for kinds 1 and 4, as now.
- **Parameter blocks.** On Dx9, `own_block` and `program_block` take the CTAB end and first named register. The sampler-state records are keyed by **sampler register**, which on Dx9 is also the texture register, so `wake_samplers.parameter_block` applies unchanged. Check that `wake_samplers.source_samplers` gives each texture register its own state record: no sharing of one SamplerState across several textures as `sampler1` does on Dx10.
- **Resource table.** `resource_table_index` dispatches to the dx9 or dxbc builder.
- **Terrain patches on Dx9** (`patch_inputs`, `pc_patch_position`):
  - `patch_inputs` needs a D3DVERTEXELEMENT9 reader for Dx9 template tails.
  - The patch VS must not fetch the height map. It reads the height from stream 1 (`TEXCOORD1.x*0.5+0.5`), as DICE's MainBuffer VS do. Add `pc_patch_position9`, which emits DICE's Dx9 chain: `mad`, `mad (posScale / posOffset)`, `dp4` x4.
  - Replace BF1943's tf22 height fetch, which feeds BF1943's own interpolators, by the same stream value. New `Interface.vertex_fetch_override = {fetch const: 'expression'}`, so the translator emits the expression instead of `tex2Dlod`.
  - **[inferred]** The SHORT2N height and the R16 height-map texel are the same normalized height; a Phase 4 preview proves it against the height map.
- **Strips.** `pc_strip_position9`: `mad`, `add`, `dp4` x4 (verified DICE chain).
- **Keys.** `TERRAIN_FRAGMENTS[('patch', 9)]` (MainBuffer) is already there. `PATCH_LAYOUTS[9]` is already in `wake_shaders`.
- **`main()`.** Today it loops `for dx in (10, 11)` and runs only `foreign_entries(retexture=True)` on Dx9. Make it `(9, 10, 11)`. The Dx9 start point becomes `Dx9_Single.res.cloned`, mirroring Dx10 / Dx11. Keep the Dx9 retexture path as the fallback for entries the translation refuses (`failed`).

### 4.2 Other producers

- `wake_sky.build_level` and `validate_databases`: `for dx in (10, 11)` becomes `(9, 10, 11)`. `sky_states` already writes BF1943's state words, which use the same encoding on all PC renderers (**[verified]** for Dx10 / 11; **[inferred]** for Dx9, check DICE's Dx9 program records).
- `wake_water.adapt_database`: today `if dx not in (10, 11): return 0`.
  - `pixel_source` needs an SM3 depth fetch: `tex2D(DepthBuffer, (vPos + 0.5) * invScreenSize)`, mirroring DICE's Dx9 water (verified idiom).
  - Keep BF1943's own half-texel `SCREEN_OFFSET`: D3D9 has the same pixel-centre convention as the Xenos. **[inferred]** The Dx10 version cancels it.
  - Dx9 native template: `nam_mp_005cq`'s Dx9 water entry.
- `ww2_char_shaders.translate`, called from `wake_install.shader_dbs` (line 1451, `if dx in (10, 11)`): add 9. Skinning works with the a0 change; the soldiers' 4-bone `UBYTE4` indices arrive as floats on Dx9 (DICE: `mul r4, c3.w(=3), v1; mova a0, r4`).
- `fidelity_checks.check_terrain_runtime`: drop `if dx != 9`. Add `POSITION_CHAINS9 = {'patch': ('mad', 'mad', 'dp4' x4), 'strip': ('mad', 'add', 'dp4' x4)}` and a `position_path` variant that parses D3D9 disassembly (`dp4 o0.x, r0, c0`: the destination is `oPos` / `o0` and the swizzles differ from SM4).
- `fidelity_checks.check_terrain_patches`: extend `RQ.origin(...) == 'translated'` to Dx9. `renderqa.origin` already tells DICE's compiler string (9.27) from d3dcompiler_47's.
- `wake_install.shader_dbs`, `fix_layouts`, `autoclone`: these decide entries on Dx9 *before* translation (see the memory note "fix_layouts decides on Dx9"). Once Dx9 is translated, the same guard that protects Dx10 / 11 translated entries must protect Dx9's.

## 5. Offline verification

`shaderview.exe` is Direct3D 11 only **[verified]** (`native\shaderview.cpp`: `#include <d3d11.h>`, a WARP option).
**There is no Dx9 equivalent.** Plan:

1. **`shaderview9.exe`** (new, suite `native\`): the same job-file format, on Direct3D 9Ex (`d3d9.h` ships with the Windows SDK) with a hidden window on the GPU.
   - No WARP exists for D3D9, and the D3D9 reference rasterizer needs the old DirectX SDK. Results are GPU-dependent, so record the adapter in each report.
   - Commands map one to one: `decl` from D3DVERTEXELEMENT9, `cb` becomes `SetVertex/PixelShaderConstantF` from the binding records, `tex` / `texres` create D3DFMT textures (the game's own formats), `samp` sets per-register sampler states, `vtex` uses D3DVERTEXTEXTURESAMPLER0.
   - Shadow map: create a **D24 depth texture with comparison**, as the engine does on Dx9 (format confirmed in phase 0), so the compare-fusion path is exercised for real.
   - About 2 days.
2. **`xdiff.py --dx9`**: the differential test against `xenos_exec.py`, driving shaderview9.
   - This is the main correctness gate for every SM3-specific emission: baked sizes, texel-centre loads, VFACE, a0, the shadow fusion (feed a ramp depth map, the reference running BF1943's raw compare).
   - Target: the same "exact" share as Dx11's run (record today's Dx11 baseline first).
3. **`wake_preview.py --dx 9` / `renderqa`**: render a translated Dx9 entry beside its Dx11 translation. Pixel diff: expect differences only from filtering and sRGB-path differences, listed per entry.
4. **Structural gate**: `fidelity_checks` on all three renderers (fragments, position chains, sampler records, no donor-compiled patch shaders), plus `shaderdb.py info` checks.
5. **Compile survey** (cheap, first): compile every BF1943 VS / PS of the four levels through the SM3 back end. Tabulate refusals, instruction slots, constants and samplers. The throwaway prototype from today is described in section 8.

**In game.** Switch the renderer with `DxVersion=9` in the user's `Documents\BFBC2\settings.ini` (the user's is `auto`, so Dx11, per the memory notes).

- **RenderDoc cannot capture D3D9**, so the unattended NaN scripts do not carry over. Use apitrace (`d3d9` trace / `d3dretrace` state dumps) or legacy PIX for Windows (DXSDK June 2010).
- Use `[dev] virtual_pad` and screenshots for the unattended runs, as now.

## 6. Phased order and effort

Effort assumes one person working as on the Dx10 translation. "Day" means a focused working day. Phases 0-2 are
prerequisites; phases 3-8 each end with a working, installable state (entries the translation refuses keep today's
donor path, so nothing regresses).

| Phase | Work | Effort | Exit criteria |
|---|---|---|---|
| **0. RE and facts** | R1: the Dx9 shadow-map format and sampler state per vendor (BFBC2Game.exe shadow-map creation on the Dx9 path; apitrace a Dx9 frame of a stock level). R2: whether the Dx9 renderer fills `outdoorLightShadowTransform1/2` and how Transform0's atlas is laid out. R3: how the Dx9 renderer applies sRGB (`D3DSAMP_SRGBTEXTURE` from the texture header flag?) and how it loads L8 (`D3DFMT_L8` replicates the channel like the Xenos, so the Dx10 `xxxw` fix must be off on Dx9). R4: the depth-buffer texture format for water. | 2-4 days | Each item verified with an address or a capture, written into this doc. |
| **1. SM3 back end** | Section 3.1 / 3.2 in the suite. Dx10 / 11 output byte-identical (test). The compile survey over the 4 levels. | 4-6 days | 100% of the shaders the Dx11 path translates compile for SM3, except a counted list (samplers > 16, interpolators > 10, shadow-pattern refusals). |
| **2. shaderview9 + xdiff --dx9** | Section 5.1 / 5.2. | 3-4 days | The xdiff exact share on SM3 is within 1 point of Dx11's, and every differing shader is explained. |
| **3. One static mesh** | wake_translate on Dx9 for one entry set: the carrier (the old `DEFAULT_FILTERS`), rigid and instanced. Decl, binding, blocks, keys. In game: Dx9, Wake, look at the carrier and a few instanced crates. | 2-3 days | Previews match Dx11; draws in game; shadows on it look right (the compare-fusion proof). |
| **4. All objects, skinned and composite** | `Objects/ -Objects/Weapons` on Dx9: kind 1 (vehicles), kind 9 (destructible composites, `bones_as_world`), palms (Overgrowth `LODFade` fragments), foreign entries (Cliff_02, the fill tree's bark, the dragon teeth's LOD 1, which today have no Dx9 program at all). | 3-4 days | `wake_audit` on Dx9 the same as Dx11 (no FETCH / MISMATCH); in game a vehicle with a moving turret, a destroyed building, palms. |
| **5. Terrain patches and strips** | Stream height (`pc_patch_position9`, the vertex-fetch override), Dx9 position chains in the gate, strips. **D2, the 33 patches over 16 samplers**: (a) channel-pack pairs of single- or two-channel layer maps into one texture at build time, rewriting the fetch swizzles (exact if stored uncompressed; DXT re-encoding is lossy); (b) the shadow map and dynamic-mask maps cannot move; (c) the last resort keeps those 33 on DICE donors as now. Needs the user's ruling. | 4-7 days (2 without packing) | No z-fighting up close on Dx9 (the 2026-11-12 flicker test); ground normal maps, BF1943's layer blend, caustics and wet decals on Dx9. |
| **6. Water and sky** | wake_water SM3 depth path; wake_sky on Dx9 for the 4 levels. | 2-3 days | Wake shore and absorption match Dx11 at the same viewpoint; every level's dome drawn with BF1943's state. |
| **7. Soldiers and arms** | ww2_char_shaders on Dx9 (35 entries), with the WAKE_TEST_BONES previews ported to shaderview9. | 2 days | Arms with the Garand and the TNT detonator correct in game on Dx9 (the Dx11 2026-11-15 check repeated). |
| **8. All levels and gate** | `ww2_level_build` translate step and `rebuild_all` for Dx9; `fidelity_checks` 3-renderer; the Pacific gap analysis's Dx9 rows. | 2 days | Full rebuild green; QA sweep on Dx9. |

Total: roughly **24-35 working days**. Phase 5's packing decision is the main variable. Phases 0-2 (about 9-14 days)
are worth doing before committing: they settle the three real unknowns (the shadow path, cascades, and instruction
limits).

## 7. Risks

1. **The shadow path differs per GPU vendor.** DICE's own Dx9 shaders hedge (section 1). If the engine uses Fetch4 / R32F on some hardware, compare fusion returns raw depths there. Mitigation: emit DICE's vendor-agnostic form, `(fetched - ref >= 0)` reading either a depth or a 0/1 result. **[inferred]** That is correct for both, at the cost of exact equality semantics. Prove it with shaderview9 on both formats.
2. **Single cascade on Dx9.** If the Dx9 renderer has one shadow transform, BF1943's three-cascade selection has nothing to select. Shadows become DICE's Dx9 resolution and range: an engine limit, not a translation choice. Document it as a stand-in in the gap analysis.
3. **Instruction slots and speed.** The probe shows the PS fit and 40 VS exceed 512 slots, which drivers probably accept. The translations are 3-5× DICE's instruction counts, and Dx9 is the renderer of the weakest machines, so measure frame time on Dx9 against DICE's donors in phase 3. Fallback: fewer guards where xdiff allows.
4. **More than 16 samplers.** 33 patch entries (D2 above). Without packing they stay on donors: today's Dx9 gap shrinks but does not close.
5. **sRGB and L8 handling differ** between the Dx9 and Dx10 renderers (R3). Wrong guesses brighten or darken textures uniformly. Previews alone cannot see it because shaderview9 binds what we tell it; only the in-game comparison against DICE's own Dx9 materials can.
6. **Driver behaviour** for `0 * inf`, NaN and denormals on SM3 is less defined than SM4's IEEE rules. xdiff on one GPU does not prove all GPUs.
7. **Tooling.** No RenderDoc on D3D9. apitrace or PIX setup is extra work; budgeted in phase 0.
8. **Build order.** wake_install decides entries on Dx9 first (`fix_layouts`, donor-level choice). Making Dx9 translated means those decisions must not overwrite Dx9 translations, as already happened once on Dx10 / 11.

## 8. Today's measurements and how to repeat them

The scripts lived in `%TEMP%\dx9plan\` (not kept in the repository).

- **DICE Dx9 survey**: parse `Dx9_Single.res` with `S.ShaderDb.parse(data, 9)`; per shader, `P.ctab9(code[1:])` and `P.disassemble(code[1:])` (the flag byte stripped). That gives the shader models, registers, sampler idioms, declarations and position chains in section 1.
- **BF1943 survey**: `xenos.parse_shader` over Wake's `single.res`, then the counts in section 1. A per-entry pass over all four levels finds the sampler and interpolator overflows in section 2.
- **SM3 compile prototype**: today's translations, mechanically rewritten into SM3 syntax (regex: `tex2D` / `tex2Dlod`, `VPOS` / `VFACE`, placeholder 256×256 sizes, no `asuint`), compiled with `pcbuild.compile_hlsl(..., 'vs_3_0' / 'ps_3_0')`. It is a feasibility probe, not the back end. It took about 45 minutes for 1,550 shaders: SM3 compiles of the guarded code are slow, so cache compiled code by HLSL hash in the real build.

  **Results (Wake, default interface):**

  | | Compiled | Failed | Not translated |
  |---|---|---|---|
  | VS | 703 | 25 | 7 |
  | PS | 512 | 303 | |

  **Failures, by cause:**

  | Count | Error | Cause |
  |---|---|---|
  | 164 | X3013 `tex2D` | The probe's regex (cube and two-argument cases): a probe artifact, not a translator limit. |
  | 62 | X3014 | The probe's `SampleLevel` rewrite: a probe artifact. |
  | 69 PS + 25 VS | X4579 NaN / inf literals | Real: the helper and literal folding needs SM3-safe forms (section 2). |
  | 8 PS | X4510 / X4509, more than 16 samplers | Real: the terrain patches (section 2). |

  **Instruction slots of what compiled:**

  | | Median | p90 | Max | Over 512 |
  |---|---|---|---|---|
  | PS | 210 | 357 | 470 | 0 |
  | VS | 252 | 318 | 718 | 40 |

  fxc accepted the 40 VS over 512 for vs_3_0. **[inferred]** Current drivers allow 32,768 per the D3D9 caps; check on the test machine. For comparison, DICE's own Dx9 shaders have medians of 46 (VS) and 75 (PS).

## 9. Decisions for the user

- **D1**: shadows on Dx9. Option (a): BF1943's own filter with hardware compares substituted per tap (planned). Option (b): DICE's Dx9 shadow term spliced in, which is simpler but is DICE's filter.
- **D2**: the 33 over-16-sampler terrain patches. Option (a): channel-pack textures at build time (uncompressed: exact but more memory; recompressed: smaller but lossy). Option (b): keep them on donors.
- **D3**: start with phases 0-2 only (about 2-3 weeks of work to know the cost exactly), or commit to the whole port now.
