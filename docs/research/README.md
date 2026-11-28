# Research reports

Dated research, kept as the sources of the topic articles. A report is frozen: when a fact changes, the topic article
changes and cites the newer source. Each entry says where the full report lives.

## Round reports (2026-11-27, static research for battlefield-opfor)
The reports were written outside every repository (`<rounds>/<round>/REPORT.md`) and those were the only copies, so
KB0 copied them in full into [rounds/](rounds/) (paths rewritten, content unchanged). Their scratch folders hold
EA-derived dumps and stay private. The summaries carry the findings with their later status (what was fixed since).

| Round | Summary | Full report | Subject |
|---|---|---|---|
| XBM0 | [xbm0-summary.md](rounds/xbm0-summary.md) | [rounds/XBM0_REPORT_2026-11-27.md](rounds/XBM0_REPORT_2026-11-27.md) | BF1943's and BFBC1's Xbox menus in the PC engine, input per era, the in-engine 4-blade hub |
| MC0 | [mc0-summary.md](rounds/mc0-summary.md) | [rounds/MC0_REPORT_2026-11-27.md](rounds/MC0_REPORT_2026-11-27.md) | the menu command process of BFBC2 PC, BF1943 Xbox and BFBC1 Xbox; how to author the menus |
| XB3D0 | [xb3d0-summary.md](rounds/xb3d0-summary.md) | [rounds/XB3D0_REPORT_2026-11-27.md](rounds/XB3D0_REPORT_2026-11-27.md) | the Gunrack, BFBC1's 3D minimap, the native list screens, removing Live and sign-in |
| CA0 | [ca0-summary.md](rounds/ca0-summary.md) | [rounds/CA0_REPORT_2026-11-27.md](rounds/CA0_REPORT_2026-11-27.md) | a shader and asset audit of battlefield-opfor's BFBC1 and BF1943 content |
| MV0 | [mv0-summary.md](rounds/mv0-summary.md) | [rounds/MV0_REPORT_2026-11-27.md](rounds/MV0_REPORT_2026-11-27.md) | what project-opfor-bfbc2 still has that battlefield-opfor needs |
| HK0 | (the report is its own summary) | [rounds/HK0_REPORT_2026-11-27.md](rounds/HK0_REPORT_2026-11-27.md) | every guard, hook, patch and probe audited against DC0; the suite's patch-site table; the host-patching trail |
| EP0 | (no report found) | era parity viability: each era's own gameplay data model through engine patching; settled BF1943's ranks at 50 (**to confirm**: its findings are not written up; scratch at `<rounds>/ep0/scratch` only) |

## Live runs (2026-11-27)
The coordinator's approved verification runs of battlefield-opfor (`<rounds>/bfo-live/scratch`: logs, samples,
screenshots; no written summary). What they found is recorded in the fix rounds' commits:
- BF1943 hung at boot after `changeResolution('15')`: a render-dispatch deadlock inside DXGI (bfo-fix: DXGI's sent
  messages serviced on the window thread, WndProc never blocks; bfo-fix2: the display mode never changed at boot, the
  window thread's queue pumped while it waits).
- BF1943's black screen: a stalled intro list (bfo-fix2: the intro watchdog and the first console handshake answers).
- BFBC1's menu hang: NaN loops in EventManager (bfo-fix2: NaN-safe loops, a no-mouse test variant).
- BFBC1's main menu config name, BF1943's `pacific_menuConfig`, BFBC1's bundle stacking, the router's cross-era
  fall-through, BFBC1's font map (bfo-fix2, from CA0).

## The suite's research rounds
Recorded in `<suite>/rust/BENCHMARKS.md` (one section per round) and the spec chapters they wrote. The ones this KB
relies on most:

| Round | Date | Result | Where |
|---|---|---|---|
| GM0 | 2026-11-27 | game modes and eras: 26 mode-id compares, 33 + 8 era reads, the era follows the level | `spec/engine/gamemodes.md` |
| GM1 | 2026-11-27 | a decision per era read, 45 patch ranges, Vietnam's 10 kept ranges | `spec/engine/eras.md` |
| GM4 | 2026-11-27 | N eras (up to 125), the tracker pages, the host era table design | `spec/engine/eras_n.md` |
| DC0 | 2026-11-27 | the private decompiled database: 98,130 functions, classes from reflection | BENCHMARKS "DC0", `tools/decomp/` |
| NET2 | 2026-11-23 | the network layer to 25 rules (no BENCHMARKS section) | `spec/engine/network.md` |
| AIS, AIS-rest | 2026-11-22 | the bot AI specification, 57 rules | `spec/engine/bot_ai.md` |
| SPG, SPG2-4 and their rests | 2026-11-22 to 2026-11-27 | the specification's gap passes, 50 systems covered | `spec/COVERAGE.md` |
| NKS, NKS-deep A-E | 2026-11-22 to 2026-11-27 | the Kynapse generator measured and read | `spec/transforms/kynapse_generation.md` |
| TG0 | 2026-11-23 | terrain generator feasibility, 32 rules | `spec/transforms/terrain_gen.md` |

## project-opfor-bfbc2's research (moved here in KB0)
65 dated investigations from October and November 2026, mostly the Pacific War port:
[opfor/README.md](opfor/README.md). Eight left out for hygiene are summarised in
[opfor/left-out-summaries.md](opfor/left-out-summaries.md).

## Other document sets
- **The BFBC1 and unified-client specifications** (`<bfbc>/*.md`, 2026-11-23 to 2026-11-26; project-opfor-bfbc is
  not a git repository, so these were the only copies): copied in full in KB0, summarised in
  [../architecture/retired-and-planned.md](../architecture/retired-and-planned.md) and [../eras/bfbc1.md](../eras/bfbc1.md).
  Several of their statements are stale or disagree ([../issues/contradictions.md](../issues/contradictions.md)).

  | Specification | Date |
  |---|---|
  | [bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md) (BFBC1 as shipped) | v1.0, 2026-11-23 |
  | [bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) | v2.1, 2026-11-26 |
  | [bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) | v1.0, 2026-11-24 |
  | [bfbc/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md](bfbc/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md) | v1.0, 2026-11-24 |
  | [bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md) | 2026-11-26 |
- **The retired BF1943 repositories' documents** (`<archive>/project-opfor-bf1943/docs`,
  `<archive>/operation-rising-sun/docs`, 144 documents, to 2026-11-05): summarised in
  [../architecture/retired-and-planned.md](../architecture/retired-and-planned.md).
- **xenolith's documents** (`<xenolith>/docs/`): [../architecture/xenolith.md](../architecture/xenolith.md).
