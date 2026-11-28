# Goals

The project's goals, one article per goal: what it is, why the user wants it, its status and where its work is
tracked. The scope rulings that shape each goal are in [../decisions/README.md](../decisions/README.md).

**Status:** written; checked 2026-11-28 (KB1).

| Goal | Since | Status (2026-11-28) | Article |
|---|---|---|---|
| A standalone offline BFBC2 client (SP, offline MP in one process, original game untouched) | 2026-10-12 | **completed** in project-opfor-bfbc2; being moved into battlefield-opfor | [offline-client.md](offline-client.md) |
| Controllers and aim assist | 2026-10-12 | partly done; the INP rounds are **queued** | [controllers.md](controllers.md) |
| Bots in offline multiplayer, then vehicle AI | 2026-10-12 | partly done (Onslaught, two stock maps offline); much **queued** | [bots.md](bots.md) |
| One client for four eras, with an in-engine hub | 2026-11-24 | BFBC1 and BF1943 boot; native eras, menus and hub **queued** | [four-era-client.md](four-era-client.md) |
| The Pacific War (BF1943 content) as an optional add-on | 2026-10-30 | maps play; bots, air raid, Dx9 and awards open | [pacific-war.md](pacific-war.md) |
| A faithful Xbox Onslaught port, independent of third-party work | 2026-11-19 | four console ports exist; independence **queued** | [onslaught.md](onslaught.md) |
| NavKit: DICE-equal path data | 2026-10-16 | build fully in Rust; parity work **queued** (NKS-deep, NKM) | [navkit-parity.md](navkit-parity.md) |
| The map editor and authoring | 2026-11-16 | E1 to E5, E7 done; E6, AUT, CM, RD **queued** | [map-editor.md](map-editor.md) |
| The tool suite in Rust, faithful to DICE rather than to Python | 2026-11-17 | most ported; OR15 merged (0.37.0); OR13, OR16, PX1 **issued**; PX2-PX7 and PY1 **queued** | [rust-and-fidelity.md](rust-and-fidelity.md) |
| A formal engine specification | 2026-11-19 | 1,675 rules on main (1,007 verified); layers 3 and 4 grow per round; the patch-site table on HK0's suite branch | [specification.md](specification.md) |
| A static x64 recompilation of BFBC2Game.exe | 2026-11-27 | DC0 (the decompiled database) done; RCX **queued** | [x64-recompilation.md](x64-recompilation.md) |
| More Frostbite games (MOH 2010, BFBC1, BF3, MOH WF, BF4) | 2026-11-22 | not started; MG0 **queued** | [multi-game.md](multi-game.md) |
| Public releases | 2026-11-17 | **on hold**: last, and only after asking the user | [releases.md](releases.md) |

## How the goals depend on each other
- The offline client is the base. Every other player-facing goal runs inside it.
- The suite's tools make the content: conversions, path data, levels. The three-repo plan
  ([../architecture/README.md](../architecture/README.md)) moves the shared formats into xenolith and the client into
  battlefield-opfor.
- Bots need path data (NavKit) and AI layers (stock-MP authoring). The Pacific War's bots also need vehicle and plane AI.
- The four-era client needs native eras (GM2, GM3), the original menus (XBM), input per era (INP) and the hub (HUB).

## Sources
- The user's outline of 2026-10-12 (goals 1 to 3), and the dated rulings in [../decisions/README.md](../decisions/README.md).
- `<suite>/ROADMAP.md`: the priority order of 2026-11-19 and the queue.
- `<opfor>/README.md`, `<private>/opfor-research/DEVELOPMENT_NOTES.md`.
- `<xenolith>/docs/ECOSYSTEM_ROADMAP.md`.
