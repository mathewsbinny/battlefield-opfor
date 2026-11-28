# Plans

Round plans by family, with sizes and order. Sizes: XS, S, M, L, XL as the reports give them. The suite's
`ROADMAP.md` is the master queue for suite rounds; this page groups the families and adds battlefield-opfor's.

## The overall order (2026-11-27)
1. **The OR rounds** (OPFOR's pipeline in Rust; suite): OR13 and OR15 **issued**, OR16 (**to confirm**).
2. **XM, the xenolith migration** (suite and xenolith): the shared format crates one at a time, the suite's versions;
   the WW2, Onslaught and BFBC1 port pipelines as `engines/frostbite/ports/*`, oracle tests gated on a game path; the
   suite then depends on xenolith. Not yet broken into rounds.
3. **battlefield-opfor's phase:** safety and isolation (MV0's ranked list), the suite's ledger and installer, content
   built from xenolith's pipelines, BFBC1 proven against DICE's PC data, the 272 guards triaged; then the families in
   [bfo-phase.md](bfo-phase.md).

In parallel, under the suite's priority order: the editor (E6, AUT, CM, RD1, VW), NavKit parity (NKS-deep, NKM),
the spec (SPG*-rest), PY1, Tests in Rust, IN1, PR1c, and the RE oracles (DC0 done; ER, RC, RCX).

Fix rounds on battlefield-opfor (bfo-fix, bfo-fix2 done; bfo-fix3 **issued**) and research rounds (XBM0, MC0, XB3D0,
CA0, MV0, EP0 done; SC1 **issued**) run outside that order at the coordinator's call.

## Families
| Family | Rounds | Repository | Plan | State |
|---|---|---|---|---|
| OR | OR1-OR16 | suite, OPFOR | `<suite>/rust/BENCHMARKS.md` "OR9", "The plan" | OR1-OR12, OR14 done; OR13, OR15 issued; OR16 to confirm |
| XM | (xenolith migration) | xenolith, suite | [../architecture/README.md](../architecture/README.md) | queued |
| GM | GM0-GM4, GM0-rest | suite (research), bfo (GM2, GM3) | `spec/engine/gamemodes.md`, `eras.md`, `eras_n.md` | GM0, GM1, GM4 done; GM0-rest, GM2, GM3 queued |
| EP | EP0 | research | (no report found) | done (to confirm) |
| HK | HK0, HK1a-c, HK2-HK4, HK-R1 - R7 | suite (the table), bfo | [HK0 report section 5](../research/rounds/HK0_REPORT_2026-11-27.md#5-the-fix-plan-hk1-onward) | HK0 done (branch `hk0`, unmerged); the rest queued |
| UI | UI0-UI7 | suite (UI0-UI3), bfo (UI4-UI7) | ROADMAP row UI0 - UI7 | queued |
| XBM | XBM1-XBM7 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| INP | INP0-INP6 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| HUB | HUB0-HUB5 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| GRK (Gunrack) | GRK0-GRK4 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| MMAP (3D minimap) | MMAP0-MMAP2 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| LS (list screens) | LS0-LS7 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| LV (Live and sign-in removal) | LV0-LV4 | bfo | [bfo-phase.md](bfo-phase.md) | queued |
| SC (shader coverage) | SC1 | bfo / suite | [bfo-phase.md](bfo-phase.md) | SC1 issued (to confirm scope) |
| ER, RC, RCX, NKM | ER0-ERn, RC0-RC3, RCX0-RCXn, NKM0-NKMn | suite | ROADMAP rows | queued |
| AUT, CM, RD, VW, E6, TG5 | | suite (editor) | ROADMAP rows | queued |

### Name clashes (settled)
XB3D0 proposed **GR0-GR4** (Gunrack) and **MM0-MM2** (3D minimap), which reused codes of finished suite rounds: GR1-GR4 (the GUIs
folded into the editor) and MM1 / MM1-rest (the mod manager). XBM0's IN0-IN6 were already renamed INP0-INP6 for the same
reason. Settled 2026-11-27: **GRK0-GRK4** and **MMAP0-MMAP2**.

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

Renamed by the user's decision (2026-11-27): the Gunrack rounds are **GRK0-GRK4** and the 3D-minimap rounds **MMAP0-MMAP2**.
