# Plans

Round plans by family, with sizes and order. Sizes: XS, S, M, L, XL as the reports give them. The tasks themselves,
their lanes and their order are the suite's task registry's ([../tasks/TASKS.md](../tasks/TASKS.md)); this page groups
the families and points at their plans.

**Status:** written; checked 2026-11-28 (KB1); the state of each round moved to the task registry (TK0, 2026-11-28).

## The overall order (the user, 2026-11-27)
1. **The OR rounds** (OPFOR's pipeline in Rust; suite), then the Python exit PX1-PX7.
2. **XM, the xenolith migration** (suite, xenolith, battlefield-opfor), planned by XM0 (2026-11-27) as XM1-XM11; XM3
   onward after OR13, PX1, DP1, DA0 and SC1's SM3 work are merged ([../architecture/README.md](../architecture/README.md)).
3. **battlefield-opfor's phase:** safety and isolation (MV0's list; the licence logic deferred to the end), the suite's
   ledger and installer, content built from xenolith's pipelines, BFBC1 proven against DICE's PC data, the guards
   triaged; then the families in [bfo-phase.md](bfo-phase.md).

In parallel, under the suite's priority order: the editor (E6, AUT, CM, RD1, VW), NavKit parity (NKM), the spec
(SPG-rests), IN1-rest, PR1c, and the RE oracles (ER, RC, RCX).

Which rounds are running, ready, queued or done is not kept here: it is each task's lane in the suite's task registry
(`<suite>/tasks/registry.toml`), shown in [../tasks/TASKS.md](../tasks/TASKS.md) and in the suite's `ROADMAP.md`, both
generated from it (round TK0, 2026-11-28). This page keeps the families and where their plans are.

## Families
| Family | Rounds | Repository | Plan |
|---|---|---|---|
| OR | OR1-OR16 | suite, OPFOR | `<suite>/rust/BENCHMARKS.md` "OR9", "The plan" |
| XM | XM0-XM11 | xenolith, suite, bfo | [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md), [../architecture/README.md](../architecture/README.md) |
| PX | PX1-PX7 | suite | the registry's PX1-PX7 (`PYTHON_STATUS.md` by file) |
| DA, DP, DOC | DA0, DA0-apply, DP1, DP1-rest, DOC1 | suite, bfo, OPFOR | `<suite>/docs/DATA_ARCHITECTURE.md` (DA0's branch); their BENCHMARKS sections |
| bfo-fix | bfo-fix, bfo-fix2, bfo-fix3, bfo-fix4 | bfo | the merge commits |
| KB, TR, TK | KB0, KB1, KB2-KB4, TR0, TR1, TK0 | bfo (docs), suite (`tasks/`) | [../README.md](../README.md), `<suite>/tasks/README.md` |
| GM | GM0-GM4, GM0-rest | suite (research), bfo (GM2, GM3) | `spec/engine/gamemodes.md`, `eras.md`, `eras_n.md` |
| EP | EP0 | research | [EP0 report](../research/rounds/EP0_REPORT_2026-11-27.md) |
| HK | HK0, HK1a-c, HK2-HK4, HK-R1 - R7 | suite (the table), bfo | [HK0 report section 5](../research/rounds/HK0_REPORT_2026-11-27.md#5-the-fix-plan-hk1-onward) |
| UI | UI0-UI3, UI7 | suite (UI0-UI3), bfo (UI7; UI4-UI6 became XBM2 and HUB1-HUB4, TK0 decision) | the registry's UI0-UI3 and UI7 |
| XBM | XBM1-XBM7 | bfo | [bfo-phase.md](bfo-phase.md) |
| INP | INP0-INP6 | bfo | [bfo-phase.md](bfo-phase.md) |
| HUB | HUB0-HUB5 | bfo | [bfo-phase.md](bfo-phase.md) |
| GRK (Gunrack) | GRK0-GRK4 | bfo | [bfo-phase.md](bfo-phase.md) |
| MMAP (3D minimap) | MMAP0-MMAP2 | bfo | [bfo-phase.md](bfo-phase.md) |
| LS (list screens) | LS0-LS7 | bfo | [bfo-phase.md](bfo-phase.md) |
| LV (Live and sign-in removal) | LV0-LV4 | bfo | [bfo-phase.md](bfo-phase.md) |
| SC (shader coverage) | SC1, SC1-SM3 | bfo / xenolith, suite | [bfo-phase.md](bfo-phase.md) |
| CW (causeway in the host) | CW13 (offline done), its live run, CW15 (the legacy path removed) | bfo, causeway | [causeway-live-run.md](causeway-live-run.md), [../architecture/causeway-navigation.md](../architecture/causeway-navigation.md) |
| Bots (battlefield-opfor) | STOCKMP-NEXT with BOTS-SCOREBOARD, BOTS-KITS, BOTS-BREACH, BOTS-COMMAND | bfo | `<suite>/tasks/registry.toml` (the family, TK0 decision) |
| ER, RC, RCX, NKM | ER0-ERn, RC0-RC3, RCX0-RCXn, NKM0-NKMn | suite | each task's scope in the registry (`python <suite>/tasks/build.py show <code>`) |
| AUT, CM, RD, VW, E6, TG5 | | suite (editor) | each task's scope in the registry |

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

