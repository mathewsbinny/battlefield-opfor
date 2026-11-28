# Round reports

The final reports of the research rounds run for battlefield-opfor, with a summary for each that carries its findings'
later status. A report is frozen: its body is not edited, and a `KB1` note under its title says what is no longer true.
A summary is kept current: when a later round fixes a finding, the summary's status column says so.

The reports were written outside every repository (`<rounds>/<round>/REPORT.md`) and those were the only copies, so
KB0 (XM0's: KB2) copied them in full (paths rewritten, content unchanged; 2026-11-27). EP0 wrote no file: its report is the round's
final message, condensed by the coordinator. The rounds' scratch folders hold EA-derived dumps and stay private.

| Round | Date | Subject | Report | Summary (later status) | KB1 verdict (2026-11-28) |
|---|---|---|---|---|---|
| XBM0 | 2026-11-27 | BF1943's and BFBC1's Xbox menus in the PC engine, input per era, the in-engine 4-blade hub | [XBM0_REPORT_2026-11-27.md](XBM0_REPORT_2026-11-27.md) | [xbm0-summary.md](xbm0-summary.md) | partly stale: its 25 ranks are 50 (S1); IN codes are now INP |
| MC0 | 2026-11-27 | the menu command process of BFBC2 PC, BF1943 Xbox and BFBC1 Xbox; how to author the menus | [MC0_REPORT_2026-11-27.md](MC0_REPORT_2026-11-27.md) | [mc0-summary.md](mc0-summary.md) | partly stale: bfo-fix2 fixes; the UI decisions made |
| XB3D0 | 2026-11-27 | the Gunrack, BFBC1's 3D minimap, the native list screens, removing Live and sign-in | [XB3D0_REPORT_2026-11-27.md](XB3D0_REPORT_2026-11-27.md) | [xb3d0-summary.md](xb3d0-summary.md) | current; its section D decided 2026-11-27; GR / MM renamed GRK / MMAP |
| CA0 | 2026-11-27 | a shader and asset audit of battlefield-opfor's BFBC1 and BF1943 content | [CA0_REPORT_2026-11-27.md](CA0_REPORT_2026-11-27.md) | [ca0-summary.md](ca0-summary.md) | current as a record; most defects fixed by bfo-fix3 (c85202f); provenance settled by SC1 (K1) |
| MV0 | 2026-11-27 | what project-opfor-bfbc2 still has that battlefield-opfor needs | [MV0_REPORT_2026-11-27.md](MV0_REPORT_2026-11-27.md) | [mv0-summary.md](mv0-summary.md) | partly stale: bfo-fix3 closed items 1, 3, 4, 5, 6; licensing deferred to the end |
| HK0 | 2026-11-27 | every guard, hook, patch and probe audited against DC0; the suite's patch-site table; the host-patching trail | [HK0_REPORT_2026-11-27.md](HK0_REPORT_2026-11-27.md) | the report is its own summary; current truth in [../../engine/host-patching/README.md](../../engine/host-patching/README.md) | current; the patch-site table is only on the suite's `hk0` branch; HK1 and bfo-fix4 change sites |
| EP0 | 2026-11-27 | era parity viability: each era's own gameplay data model through engine patching; BF1943's ranks settled at 50 | [EP0_REPORT_2026-11-27.md](EP0_REPORT_2026-11-27.md) | the report is its own summary | current (static); EP1-EP4 not started |
| XM0 | 2026-11-27 | how well the four repositories are decoupled, the target structure (the three-repo plan), safe fixes; the plan XM1-XM11 | [XM0_REPORT_2026-11-27.md](XM0_REPORT_2026-11-27.md) | the report is its own summary; current truth in [../../architecture/README.md](../../architecture/README.md) | copied in KB2 (2026-11-28), not audited by KB1: current as the plan; XM1 and XM2 issued, XM3-XM11 queued ([../../plans/README.md](../../plans/README.md)) |
| DQ7 | 2026-11-28 | the BFBC2 single-player campaign in the host, statically: the save body, the weather start, server voice-over, the stats hand-overs, the character controller; the single-player checklist | [DQ7_REPORT_2026-11-28.md](DQ7_REPORT_2026-11-28.md) | the report is its own summary; current truth in [../../eras/bfbc2.md](../../eras/bfbc2.md) and [../../engine/network-offline.md](../../engine/network-offline.md) | copied in SP-2 (2026-11-28): current; its commit-detour defect fixed on branch `sp2` (B43), its menu step (row 1) ported there |
| WW2B0 | 2026-11-28 | the Pacific War's assets: what battlefield-opfor's BF1943 module holds, what may ship, how Setup builds it | [WW2B0_REPORT_2026-11-28.md](WW2B0_REPORT_2026-11-28.md) (written by WW2B1 from the round's `inventory.json`) | the report is its own summary | current; WW2B1 and WW2B2 done the same day |

**Not kept:** the reports of the suite's weather and lighting research rounds WX0 and WX1 (2026-11-21), with WX0's
`weather_inventory.json`, were written into a session scratchpad; round KB2 (2026-11-28) found no copy left in any
scratchpad or round folder. The suite's `spec/engine/lighting.md` and `weather.md` cite them as `[data: research
round WX0 / WX1 ...]` lines that keep the counts; the rules stand on those and on their other evidence.

Where their findings now live: [menus and APT](../../engine/menus-apt.md), [3D UI scenes](../../engine/ui-3d-scenes.md),
[rendering](../../engine/rendering-shaders.md), [bundles](../../engine/bundles-registration.md),
[eras and game modes](../../engine/eras-and-game-modes.md), [persistence](../../engine/persistence.md),
[host patching](../../engine/host-patching.md), [the BFBC1 era](../../eras/bfbc1.md),
[the four-era client](../../goals/four-era-client.md), [the bfo phase plan](../../plans/bfo-phase.md).

## Sources
`<rounds>/<round>/REPORT.md` (the originals); [../opfor/MIGRATION.md](../opfor/MIGRATION.md) (the copy record).
