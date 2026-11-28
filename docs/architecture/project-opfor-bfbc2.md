# project-opfor-bfbc2 (Project OPFOR BFBC2)

**Status:** written; checked 2026-11-28 (KB1).

**Current truth (2026-11-28, main b588d81).** The original mod, started 2026-10-12: a standalone BFBC2 client in its
own copy of the game (made without Project Rome; the base install untouched), driven by a C++ `dinput8.dll` module,
with Python pipelines for the WW2 (Pacific War), Onslaught, menus and controller tools. Its pipelines have moved into
the suite's Rust in the OR rounds (OR13 and OR16 still **issued**); its client role moves to battlefield-opfor. It
has no remote.

## What it holds
- The core module (`src/dll`): start-up hooks, the network guard, user-data separation, the offline MP path, the
  online gates, the offline server browser, persistence (profile, unlocks, stats, promo codes), the Pacific mode, the
  pad read (MOD-IN-1), button prompts, the aimer, probes (off by default since 2026-11-09), NavKit developer tools.
- `src/menus/*.patch`: 12 BFBC2 menu patches.
- `src/tools/ww2`, `src/tools/onslaught`, `opforcore` (the ledger), `controller`, `testrun`.
- An install ledger for every write into its game copy (DF2, 2026-11-21) and the mod manager (MM1, 2026-11-22).
- Documents, since DOC1 (2026-11-27): a short `README.md` (layout, build and install, where the documentation went),
  `CREDITS.md`, and `DEVELOPMENT_NOTES.md`, which stays until OR13 merges (a copy also sits at
  `<private>/opfor-research/DEVELOPMENT_NOTES.md`; on 2026-11-28 the two copies differ). Every other document moved into this
  knowledge base in KB0 and was deleted there in DOC1 (62 files); the table:
  [../research/opfor/MIGRATION.md](../research/opfor/MIGRATION.md). The old README body is kept as
  [OPFOR_README.md](../research/opfor/OPFOR_README.md).
- The decompiler-derived research (`research/notes`, the Ghidra scripts, the RE references) left the repository in
  DOC1 for `<private>/opfor-research/` (266 files). An untracked `research/` folder (models, the Ghidra project)
  remains on disk.

## Its retirement (MV0, 2026-11-27; XM0's XM11)
| Part | Plan | State (2026-11-28) |
|---|---|---|
| `src/dll/*` | port the behaviour to battlefield-opfor's host, then retire; keep navgen / navsample / navquery / probes as host `[dev]` features | network guard, user data, start-queue hook, missing guards ported (bfo-fix3); licence logic deferred; menus, input, persistence hardening queued |
| `src/dll/tests` | port to Rust tests | queued |
| `src/launcher`, `build*.bat`, `setup_game.bat`, `mapedit_install.py`, `menuart.py` | retire | queued |
| `src/menus/*.patch` | move to battlefield-opfor as data | queued |
| `src/tools/ww2/*`, its tests and oracles | the WW2 subproject on xenolith | XM7 |
| `src/tools/onslaught/*` and the import scripts | OR13, then the xenolith pipeline | OR13 **issued**; XM6 |
| `opforcore` | retire after OR15 | OR15 merged (one install ledger in the suite); retirement queued |
| `controller/*` | Rust (INP2) | queued |
| `testrun/*` | the suite harness, retargeted at battlefield-opfor | queued |
| `research/*.md` | sources for the spec and the WW2 subproject | done: in this KB (KB0) and `<private>` (DOC1) |
| `research/notes/*`, Ghidra scripts | the private decompiled-database repository only | done (DOC1) |
| `CREDITS.md` | copy to battlefield-opfor | done (KB0, bfo-fix3) |
| top-level plans and logs | condensed into battlefield-opfor's docs and the spec | moved in KB0; condensing continues (KB1) |
| branch `ww2/air-raid` | merge into the WW2 subproject | not merged (`<rounds>/airraid`); the air raid is **on hold** |
| the repository | tag, archive bundle, RETIRED record once nothing reads the OPFOR path | XM11 |

## Sources
- `<opfor>/README.md`, `<opfor>/CREDITS.md`, `<opfor>/DEVELOPMENT_NOTES.md`, `git log` (DOC1: 8cb152d, 476500a,
  merge b588d81).
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md); [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md) (XM11).
- `<suite>/ROADMAP.md` Done row DOC1.
