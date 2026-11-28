# Goal: one client for four eras, with an in-engine hub

**Status:** BFBC1 (all 8 Gold Rush maps, all 7 SP missions) and BF1943 (4 maps) boot in battlefield-opfor's host.
Native eras (GM2, GM3), the original Xbox menus (XBM), input per era (INP) and the in-engine hub (HUB, UI) are
**queued** for the battlefield-opfor phase, after the OR rounds and the xenolith migration. Until GM2, BF1943 and
BFBC1 run under Vietnam's era value with name redirects ([../engine/eras-and-game-modes.md](../engine/eras-and-game-modes.md)).
Checked 2026-11-28 (KB1).

## What
One client, battlefield-opfor, running four eras in the BFBC2 PC engine:

| Era value (ERA-NAT-1) | Era | Level tag | Menu label |
|---|---|---|---|
| 0 | BFBC2 | `BC2` | `BFBC2` (DICE's) |
| 1 | BFBC2 Vietnam | `VIETNAM` | `BFBC2Nam` (DICE's) |
| 2 | Battlefield 1943 (Pacific War) | `PACIFIC` | `BFBC2143` |
| 3 | Battlefield: Bad Company | `BC1` | `BFBC2Beach` |

- The game switches between each era's menus, UI, HUD and visuals, and each era keeps its own gameplay data model
  through engine patching (BFBC1's five kits, BF1943's three classes and 50 ranks).
- Each console game's original Xbox menu runs unmodified apart from byte order and textures / audio, with Xbox Live
  removed and EA sign-in gates removed (never ownership checks).
- An in-engine 4-blade hub in OPFOR.exe's style leads to each game's own menu and back.

## Why
The user wants each game whole and faithful, not a reskin of BFBC2: its menus, its HUD, its rules.

## Design choices already made
- Native eras, not a mapping onto the engine's 0 / 1 (ruled 2026-11-27). GM2 is built on GM4's host era table, one
  row per era, so a further era is a table row plus data (up to 125 eras).
- Option 1 of MC0: faithful Xbox menus plus host emulation and a conversion-time rewrite pass; a stripped PC menu
  (option 2) is rejected; our own script (option 3) only for new screens such as the hub.
- The Gunrack and BFBC1's 3D minimap are implemented on the engine's own UI 3D scene system, not dropped (rounds
  GRK0-GRK4 and MMAP0-MMAP2, renamed from GR / MM on 2026-11-27).
- On the console menus (2026-11-27): Xbox Live buttons removed, EA sign-in gates answered by the host, ownership
  checks never touched, the native list screens fed by the host; the achievements blade (as trophies) and quick
  match kept; leaderboards and dog tags hidden until their list rounds (LS4, LS7) feed them.

## Where it is tracked
[../plans/bfo-phase.md](../plans/bfo-phase.md): GM2, GM3, XBM1-7, INP0-6, HUB0-5, UI0-7, and XB3D0's GRK, MMAP, LS
(list-screen) and LV (Live-removal) rounds. EP0's rounds EP1-EP4 (each era's own gameplay data model, with GM2) are
in its [report](../research/rounds/EP0_REPORT_2026-11-27.md) and not yet in the phase plan.

## Sources
- [OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md](../research/bfbc/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md) (2026-11-24).
- `<suite>/spec/engine/eras.md`, `eras_n.md`, `gamemodes.md` (rounds GM1, GM4, GM0).
- [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md), [MC0 report](../research/rounds/MC0_REPORT_2026-11-27.md), [XB3D0 report](../research/rounds/XB3D0_REPORT_2026-11-27.md) (2026-11-27).
- The rulings of 2026-11-27 in [../decisions/README.md](../decisions/README.md).
