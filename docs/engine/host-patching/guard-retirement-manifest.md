# Levelfix Guard Retirement Manifest (`HK-R1-R7`)

Status: **251 obsolete guards retired (`2ce86a9` + `753b270`, 2026-12-01/02; BFBC1 292 → 41, BF1943 39 → 15, BFBC2/Vietnam 12; 15/15 BFBC1 + 4/4 BF1943 levels verified); remaining 25 BFBC1-only guards actively firing pending Frostbite 1.0 → 1.5 converter fixes**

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
