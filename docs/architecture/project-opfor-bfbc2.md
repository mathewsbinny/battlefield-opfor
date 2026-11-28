# project-opfor-bfbc2 (Project OPFOR BFBC2)

**Current truth (2026-11-27).** The original mod, started 2026-10-12: a standalone BFBC2 client in its own copy of the
game (made without Project Rome; the base install untouched), driven by a C++ `dinput8.dll` module, with Python
pipelines for the WW2 (Pacific War), Onslaught, menus and controller tools. Its pipelines have moved into the suite's
Rust in the OR rounds; its client role moves to battlefield-opfor.

## What it holds
- The core module (`src/dll`): start-up hooks, the network guard, user-data separation, the offline MP path, the
  online gates, the offline server browser, persistence (profile, unlocks, stats, promo codes), the Pacific mode, the
  pad read (MOD-IN-1), button prompts, the aimer, probes (off by default since 2026-11-09), NavKit developer tools.
- `src/menus/*.patch`: 12 BFBC2 menu patches.
- `src/tools/ww2`, `src/tools/onslaught`, `opforcore` (the ledger), `controller`, `testrun`.
- An install ledger for every write into its game copy (DF2, 2026-11-21) and the mod manager (MM1, 2026-11-22).
- Documents: README, DEVELOPMENT_NOTES (the long engineering notes), CONTROLLER_PLAN, STOCK_MP_AI_PLAN,
  MP_APPLICATION_LOG, ONSLAUGHT_PROCEDURE, README_UNLOCKS, CREDITS, and `research/*.md` (65 dated investigations).
  **All of these moved into this knowledge base in KB0** (2026-11-27): research to
  [../research/opfor/](../research/opfor/README.md), plans to [../plans/opfor/](../plans/README.md), the Onslaught
  procedure to [../procedures/](../procedures/README.md), the old README to [opfor-readme.md](opfor-readme.md),
  CREDITS to the repository root; eight with decompiler patterns were summarised instead. The table:
  [../research/opfor/MIGRATION.md](../research/opfor/MIGRATION.md). The originals stay in project-opfor-bfbc2 until the
  user reviews the table.
- `research/notes` holds decompiler output and is private: it belongs in the private decompiled-database repository
  and is never a source for this knowledge base.

## Its retirement (MV0, 2026-11-27)
| Part | Plan |
|---|---|
| `src/dll/*` | port the behaviour to battlefield-opfor's host, then retire; keep navgen / navsample / navquery / probes as host `[dev]` features |
| `src/dll/tests` | port to Rust tests |
| `src/launcher`, `build*.bat`, `setup_game.bat`, `mapedit_install.py`, `menuart.py` | retire |
| `src/menus/*.patch` | move to battlefield-opfor as data |
| `src/tools/ww2/*`, its tests and oracles | the WW2 subproject on xenolith |
| `src/tools/onslaught/*` and the import scripts | OR13, then the xenolith pipeline |
| `opforcore` | retire after OR15 |
| `controller/*` | Rust (INP2) |
| `testrun/*` | the suite harness, retargeted at battlefield-opfor |
| `research/*.md` | sources for the spec and the WW2 subproject |
| `research/notes/*`, Ghidra scripts | the private decompiled-database repository only |
| `CREDITS.md` | copy to battlefield-opfor now |
| top-level plans and logs | condensed into battlefield-opfor's docs and the spec (this knowledge base starts that) |
| branch `ww2/air-raid` | merge into the WW2 subproject |

## Sources
- `<opfor>/README.md`, `<private>/opfor-research/DEVELOPMENT_NOTES.md`, `<opfor>/CREDITS.md`.
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md).
