# Plans

Round plans by family, with sizes and order. Sizes: XS, S, M, L, XL as the reports give them. The suite's
`ROADMAP.md` is the master queue for suite rounds; this page groups the families and adds battlefield-opfor's.

**Status:** written; checked 2026-11-28 (KB1) against the branches and merges of the four repositories.

## The overall order (2026-11-28)
1. **The OR rounds** (OPFOR's pipeline in Rust; suite): OR15 merged (2026-11-27, 0.37.0); OR13 (0.38.0) and OR16
   **issued**, beside the Python exit PX1 and DP1 (goldens).
2. **XM, the xenolith migration** (suite, xenolith, battlefield-opfor), planned by XM0 (2026-11-27) as XM1-XM11: XM1
   (battlefield-opfor hygiene) and XM2 (xenolith CI and the MIT-only build) **issued**; XM3-XM11 after OR13, OR16,
   PX1, DP1, DA0 and SC1's SM3 work are merged ([../architecture/README.md](../architecture/README.md)).
3. **battlefield-opfor's phase:** safety and isolation (MV0's list, mostly done in bfo-fix3; the licence logic
   deferred to the end), the suite's ledger and installer, content built from xenolith's pipelines, BFBC1 proven
   against DICE's PC data, the guards triaged; then the families in [bfo-phase.md](bfo-phase.md).

In parallel, under the suite's priority order: the editor (E6, AUT, CM, RD1, VW), NavKit parity (NKS-deep, NKM),
the spec (SPG*-rest), PX2-PX7 (PY1 and Tests in Rust among them), IN1-rest, PR1c, and the RE oracles (DC0 done; ER,
RC, RCX).

Outside that order, at the coordinator's call (2026-11-28):
- **Done:** fix rounds bfo-fix, bfo-fix2, bfo-fix3; research rounds XBM0, MC0, XB3D0, CA0, MV0, EP0, XM0; HK0 (its
  KB trail merged; its suite half, the patch-site table, on the suite's unmerged `hk0` branch); DOC1 (OPFOR's
  documents out, in every repository); KB0.
- **Issued:** bfo-fix4, HK1 (HK0's fix plan), SC1 (shader coverage, battlefield-opfor `bfo-shaders` and xenolith
  `sc1`), DA0 (the data root; suite and battlefield-opfor), TR0 (the complete task list), KB1 (this audit).
- **Queued:** TK0 (the progress trackers, [../tasks/TASKS.md](../tasks/TASKS.md) among them, as one generated system).

## Families
| Family | Rounds | Repository | Plan | State |
|---|---|---|---|---|
| OR | OR1-OR16 | suite, OPFOR | `<suite>/rust/BENCHMARKS.md` "OR9", "The plan" | OR1-OR12, OR14, OR15 done; OR13, OR16 issued |
| XM | XM0-XM11 | xenolith, suite, bfo | [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md), [../architecture/README.md](../architecture/README.md) | XM0 done; XM1, XM2 issued; XM3-XM11 queued |
| PX | PX1-PX7 | suite | ROADMAP rows PX1 - PX7 | PX1 issued; PX2-PX7 queued |
| DA, DP, DOC | DA0, DP1, DOC1 | suite, bfo, OPFOR | ROADMAP Done row DOC1; the branches' BENCHMARKS sections | DOC1 done; DA0, DP1 issued |
| bfo-fix | bfo-fix, bfo-fix2, bfo-fix3, bfo-fix4 | bfo | the merge commits | 1-3 done; bfo-fix4 issued |
| KB, TR, TK | KB0, KB1, TR0, TK0 | bfo (docs), `<rounds>/tr0` | [../README.md](../README.md) | KB0 done; KB1, TR0 issued; TK0 queued |
| GM | GM0-GM4, GM0-rest | suite (research), bfo (GM2, GM3) | `spec/engine/gamemodes.md`, `eras.md`, `eras_n.md` | GM0, GM1, GM4 done; GM0-rest, GM2, GM3 queued |
| EP | EP0 | research | [EP0 report](../research/rounds/EP0_REPORT_2026-11-27.md) | done |
| HK | HK0, HK1a-c, HK2-HK4, HK-R1 - R7 | suite (the table), bfo | [HK0 report section 5](../research/rounds/HK0_REPORT_2026-11-27.md#5-the-fix-plan-hk1-onward) | HK0 done (bfo merged 38085e2; the suite's `hk0` branch unmerged); HK1 issued (HK1a-2 to HK1a-4 committed); the rest queued |
| UI | UI0-UI7 | suite (UI0-UI3), bfo (UI4-UI7) | ROADMAP row UI0 - UI7 | queued |
| XBM | XBM1-XBM7 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| INP | INP0-INP6 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| HUB | HUB0-HUB5 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| GRK (Gunrack) | GRK0-GRK4 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| MMAP (3D minimap) | MMAP0-MMAP2 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| LS (list screens) | LS0-LS7 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| LV (Live and sign-in removal) | LV0-LV4 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| SC (shader coverage) | SC1 | bfo / xenolith | [bfo-phase.md](bfo-phase.md) | SC1 issued: xenolith's `x360-frostbite-shaders` crate and CLI coverage commands, SM3 samplers in the translator, opfor-cli building the shader databases in the install (work in progress) |
| ER, RC, RCX, NKM | ER0-ERn, RC0-RC3, RCX0-RCXn, NKM0-NKMn | suite | ROADMAP rows | queued |
| AUT, CM, RD, VW, E6, TG5 | | suite (editor) | ROADMAP rows | queued |

### Name clashes (settled)
XB3D0 proposed **GR0-GR4** (Gunrack) and **MM0-MM2** (3D minimap), which reused codes of finished suite rounds: GR1-GR4 (the GUIs
folded into the editor) and MM1 / MM1-rest (the mod manager). XBM0's IN0-IN6 were already renamed INP0-INP6 for the same
reason. Settled by the user on 2026-11-27 (battlefield-opfor commit 2a737f9): **GRK0-GRK4** and **MMAP0-MMAP2**
([../decisions/README.md](../decisions/README.md)).

## The suite's plans kept here (moved in KB2)
Plans that lived in the suite's architecture record and specification, moved here in round KB2 (2026-11-28); each
keeps an origin line, and the suite a pointer. Their state is in each document's status line.

| Plan | From (suite) | What |
|---|---|---|
| [map-editor.md](map-editor.md) | `bfbc2-map-editor/EDITOR_ARCHITECTURE.md` 3.9, 3.10 "Later", 4, 5, 7, 10 | the editor's UX draft, the deferred features, stage 2 and 3, the old order of work, the open questions, the three planned AI workspaces |
| [terrain-generator.md](terrain-generator.md) | `spec/transforms/terrain_gen.md` section 7 | the terrain generator's rounds TG1 - TG5 (the verdict per part stays the rule TGEN-PLAN-1) |
| [navkit-gaps.md](navkit-gaps.md) | `spec/transforms/kynapse_generation.md`, "The NavKit gap list" | NavKit's gaps to DICE's generator in priority order, each with its round |

## project-opfor-bfbc2's plans (moved in KB0)
| Plan | Date | State |
|---|---|---|
| [opfor/CONTROLLER_PLAN.md](opfor/CONTROLLER_PLAN.md) | to 2026-10-26 | the pad read and layouts done; aim assist, rumble, presets, PS pads open; superseded by INP0-INP6 |
| [opfor/STOCK_MP_AI_PLAN.md](opfor/STOCK_MP_AI_PLAN.md) | 2026-10-21, tool 2026-10-26 | two maps authored and validated offline; play test pending; later goals in its section 11 |
| [opfor/WW2_PORT_PLAN.md](opfor/WW2_PORT_PLAN.md) | from 2026-10-31 | phases A-F with a running status log; current truth in PACIFIC_GAP_ANALYSIS |
| [opfor/WW2_KITS.md](opfor/WW2_KITS.md) | 2026-11-05 | the WW2 classes, kits and vehicles per side |
| [opfor/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md](opfor/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md) | 2026-11-14 | 26 of 41 effects ported; edge models; the minimap |
| [opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md) | 2026-11-15 | **on hold**; 24-35 days |
| [opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md](opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) | 2026-11-16 | planning only; WW2 navmesh planning **on hold** |
| [opfor/RUST_PORT_PLAN.md](opfor/RUST_PORT_PLAN.md) | 2026-11-17 draft | port only once proven identical; carried out by the OR rounds |

