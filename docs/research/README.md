# Research reports

Dated research, kept as the sources of the topic articles. A report is frozen: when a fact changes, the topic article
changes and cites the newer source. Each entry says where the full report lives.

## Round reports (2026-11-27, static research for battlefield-opfor)
Eight rounds: XBM0, MC0, XB3D0, CA0, MV0, HK0, EP0 and XM0 (XM0's copied in KB2). Their full reports, a summary of each with its findings' later
status, and a KB1 verdict per report are indexed in [rounds/README.md](rounds/README.md). (KB0's index said EP0 had
no report; the coordinator's condensed copy has been in [rounds/EP0_REPORT_2026-11-27.md](rounds/EP0_REPORT_2026-11-27.md)
since the KB0 follow-up.) WW2B0 (2026-11-28, the Pacific War's assets) is indexed there too:
[rounds/WW2B0_REPORT_2026-11-28.md](rounds/WW2B0_REPORT_2026-11-28.md).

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

## The suite's research narratives (moved here in KB2)
Dated write-ups that lived in the suite beside its tools and specification (2026-10-26 to 2026-11-28), with the spec
rules that cited them re-pointed here: [suite/README.md](suite/README.md). The navigation research among them is in
[navigation/README.md](navigation/README.md).

## project-opfor-bfbc2's research (moved here in KB0)
52 dated investigations from October and November 2026, mostly the Pacific War port, each with a KB1 verdict
(2026-11-28), and the project's old README body ([opfor/OPFOR_README.md](opfor/OPFOR_README.md)):
[opfor/README.md](opfor/README.md). Its eight plans are in [../plans/](../plans/README.md) (`plans/opfor/`), its
Onslaught procedure in [../procedures/](../procedures/README.md). Eight left out for hygiene are summarised in
[opfor/left-out-summaries.md](opfor/left-out-summaries.md).

## Other document sets
- **The BFBC1 and unified-client specifications** (`<bfbc>/*.md`, 2026-11-23 to 2026-11-26; project-opfor-bfbc is
  not a git repository, so these were the only copies): copied in full in KB0, summarised in
  [../architecture/retired-and-planned.md](../architecture/retired-and-planned.md) and [../eras/bfbc1.md](../eras/bfbc1.md).
  Several of their statements are stale or disagree ([../issues/contradictions.md](../issues/contradictions.md)).

  | Specification | Date | KB1 verdict (2026-11-28) |
  |---|---|---|
  | [bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md) (BFBC1 as shipped) | v1.0, 2026-11-23 | current: BFBC1 as shipped (K7 open) |
  | [bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) | v2.1, 2026-11-26 | partly stale: HPD, terrain, the client, 275 guards |
  | [bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) | v1.0, 2026-11-24 | partly stale: its counts are OPFOR's install; the client (K10) |
  | [bfbc/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md](bfbc/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md) | v1.0, 2026-11-24 | superseded as a plan; kept as the hub-design source |
  | [bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md) | 2026-11-26 | partly stale: Havok 5.5.0, four eras, 275 guards, opfor-dll retiring |
- **The retired BF1943 repositories' documents** (`<archive>/project-opfor-bf1943/docs`,
  `<archive>/operation-rising-sun/docs`, 144 documents, to 2026-11-05): summarised in
  [../architecture/retired-and-planned.md](../architecture/retired-and-planned.md).
- **xenolith's documents** (`<xenolith>/docs/`): [../architecture/xenolith.md](../architecture/xenolith.md).
- **bf1943-tool-suite** (`<bf1943-suite>`, on hold, frozen since 2026-11-06): a reference to its peculiarities (the
  big-endian NavKit, the Xenia kit, the xex tools, guestmem, rsnvtool, DbxEdit's BF1943 rules) and the unique content
  with proposed homes, [bf1943-tool-suite.md](bf1943-tool-suite.md) (KB4, 2026-11-28).
