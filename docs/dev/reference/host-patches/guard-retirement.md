---
title: "Host patches: level-fix guard retirement"
type: reference
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Host patches: level-fix guard retirement

The level-fix guards still installed, the retirement bucket (`HK-R1` to `HK-R7`) each belongs to, and the rule for
retiring one. Use it with [retire a host guard](../../how-to/retire-a-host-guard.md).

251 guards are retired (BFBC1 292 to 41, BF1943 39 to 15, BFBC2 and Vietnam 12). The 25 BFBC1-only guards left still
fire until the Frostbite 1.0 to 1.5 converter fixes land.

All `opfor-host/src/levelfix/` guards are instrumented with `levelfix/hits.rs` (`opfor_guard_hit` / `note_hit` / `report_lines`). No guard may be deleted until its owning converter fix is staged and live run **`L3`** reports **0 hits** for that site across BFBC2, Vietnam, BF1943, and BFBC1.

## Inventory by Source Module (41 Active Detours; 251 Retired through `753b270`)

| Module | Original | Active | Primary Retirement Buckets |
|---|---:|---:|---|
| `levelfix/havok.rs` | 53 | 1 | `R1` character physics, `R3` Havok packfiles, `R5` BFBC1 ref closure (universal `PART_SETUP` kept) |
| `levelfix/vo.rs` | 151 | 18 | `R2` AI settings, `R4` ANT animation, `R5` BFBC1 ref closure, `R7` stock-map AI data (`VO_WALK` + 17 BFBC1) |
| `levelfix/net.rs` | 31 | 0 | `R5` BFBC1 ref closure, `R7` stock-map AI / net object init (all retired) |
| `levelfix/trie.rs` | 25 | 4 | 21 zero-hit crash stopgaps retired (`753b270`); 3 concurrency locks + BFBC1-only `POOL_POP2_GUARD` kept |
| `levelfix/render.rs` | 11 | 11 | `R6` shader-database / render-bucket staging (3 universal SRV/tex + 8 BFBC1) |
| `levelfix/ui.rs` | 4 | 1 (+1 probe) | `SP_F9CAA0_GUARD` retired (`753b270`); universal `STR_EQ` + diagnostic `MOVIE_PART` kept |
| `levelfix/mod.rs` | 2 | 2 | Permanent host safety (DXGI SRV release / CreateSRV lifecycle hooks; not retired) |
| `levelfix/diag.rs` | 6 | 6 | Universal level-load guards / diagnostic probes |

## Retirement Buckets (`R1`–`R7`)

| Bucket | Scope | Converter / Suite Owner | Retirement Gate |
|---|---|---|---|
| **R1** | Character physics null-deref guards (`havok.rs`) | `xenolith` BFBC1/BF1943 physics schema (`DbxSchemaRules::bfbc1_to_fb15`) | Converter resolves character physics refs + `L3` 0 hits |
| **R2** | AI settings & soldier/bot component guards (`vo.rs`) | `bc2-formats` / `opfor-cli` AI settings & `Server.IsAiEnabled` data | Converter emits valid AI settings + `L3` 0 hits |
| **R3** | Havok packfile & shape-bounds guards (`havok.rs`) | `xenolith` Havok big-endian -> PC packfile & w-lane fixes (`C9`) | Validated Havok packfiles pass `bc2-install` closure + `L3` 0 hits |
| **R4** | ANT animation bank & trie guards (`trie.rs`, `vo.rs`) | `xenolith` ANT / animation bank conversion | Clean ANT banks + `L3` 0 hits |
| **R5** | BFBC1 reference closure (~100 guards across `havok.rs`, `vo.rs`, `net.rs`, `trie.rs`, `ui.rs`) | `opfor-cli console-refs-case` (`B46`) + `bc2-formats` `LEVEL-MG-3` + `bc2-install` closure gate | Zero dangling refs in BFBC1 bundles + `L3` 0 hits |
| **R6** | Shader-database & render-bucket guards (`render.rs`) | `xenolith bfbc1-level-shaders` / `bf1943-level-shaders` (`SC1`) | All Dx9/Dx10/Dx11 shader DBs present + `L3` 0 hits |
| **R7** | Stock-map AI data & route guards (`vo.rs`, `net.rs`) | `opfor-cli stockmp_ai` / `bfbc2 navvehicle` / `bfbc2 navwalk` | Validated NavKit navmeshes & AI layers + `L3` 0 hits |

## Live Verification Protocol (`L3`)

1. Run `OPFOREngine.exe` across BFBC2, Vietnam, BF1943 (Wake/Coral Sea), and BFBC1 (Oasis/Harbour/SP_01) with `levelfix/hits.rs` logging enabled.
2. Inspect `levelfix hits (exit): ...` in `opfor_host.log`.
3. Only guards with `0` hits across all eras whose converter bucket (`R1`–`R7`) is landed are eligible for removal in a follow-up commit.

## DC0 Root-Cause Map of Final 25 BFBC1-Only Guards (2026-12-02)

Every remaining BFBC1-only active guard clusters into **two** Frostbite 1.0 → 1.5 converter gaps (verified via `bc2tools exedb`):

1. **`VisualTerrain` / `WorldRenderer` `ShaderStateCache` Cluster (8 guards):**
   - `0x00B85900` (`Mutex::lock`), `0x00B85920` (`Mutex::unlock`), `0x00BB48D0` (`ShaderStateCache::get`), `0x00BB5830` (`ShaderStateCache::getWithBounds`), `0x00A13FCE` (`0x00A138D0` `VisualTerrain::drawTiles` lock/bind site), `0x00A073E7` (`0x00A073E0` `TerrainStreamingTree::renderNode`), `0x00BB15D2` & `0x00BB19ED` (`0x00BB0EA0` `WorldRenderer::buildRenderPasses`, called by `0x00BB4D80`).
   - Callers: `VisualTerrain::0x00A16500`, `0x00A138D0`, `0x00BB4D80`.
   - BC1FIX1 (2026-12-03): the BFBC1 frame freeze VR4 tied to this cluster is not caused by it. All its dumps show the
     render dispatch / `uiUpdate` lock-order deadlock on the display lock (0x5CA178 vs 0x94F9CB; fixed by
     `render_sync.rs`); the 0x00B85900 / 0x00B85920 pair hit 663 / 663 times (balanced). The cluster stays a converter gap.
   - Root cause: When a BFBC1 Frostbite 1.0 terrain shader fails to resolve in the Frostbite 1.5 DX11 shader database, `VisualTerrain`'s `ShaderStateCache` pointer (`+0x70`) and terrain streaming-tree render context (the second argument, `+4`) remain null, cascading into `Mutex::lock`/`ShaderStateCache::get` and `WorldRenderer::buildRenderPasses`. Retirement requires full Frostbite 1.0 → 1.5 terrain shader-state synthesis in `xenolith`.
2. **BFBC1 Shader/Material Parameter Binding Cluster (6 guards):**
   - `0x0098BD66` (`RENDER_PARAM_GUARD`, caller `0x009C8400`), `0x009A00E4` (`RENDER_TEX_SLOT_GUARD`, caller `0x009BC230 spec_state_flush`), `0x009A12C0`, `0x009C10A0`, `0x009C28A9`, `0x009CBEE0`.
   - Root cause: BFBC1 mesh `ShaderParameterBlock`s omit vector/texture parameter slots bound by Frostbite 1.5 DX11 shaders.
3. **SP Cutscene / AI / Refcount Edge Guards (11 guards):**
   - Cutscene `AnimTree` (`0x0089DDF2`, `0x008A4292`), `SP_AI_ESI14_GUARD` (`0x005ACE57`), `SP_REFCOUNT_INC_GUARD` (`0x00A326DC`), `SP_LOOP_RECURSION_GUARD` (`0x00F5A440`), `SP_STATE_TABLE_GUARD` (`0x0079C150`), etc.
