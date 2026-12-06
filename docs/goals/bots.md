# Goal: bots in offline multiplayer, then vehicle AI

**Current spec (2026-12-06):** [../engine/bots.md](../engine/bots.md) holds the rulings, per-mode behaviour and task status; the notes below are the 2026-11-28 history.

**Status:** partly done; checked 2026-11-28 (KB1). Bots move and fire on the Onslaught levels (stage 1 seen in game,
2026-10-21); the stock-MP AI layer built Atacama Conquest and Valparaiso Rush and validated them offline
(2026-10-26), with the in-game steps **on hold**. Much is **queued**: the play tests, combat squads, scoreboard,
vehicles, the Pacific War's bots.

## What
- Bots that replace human players in offline multiplayer: spawning, navigation, team cooperation, goal-oriented
  play (capture flags, arm and defend M-COMs).
- Then bots that use vehicles: ground vehicles, boats, helicopters and, for the Pacific War, planes.
- On every base map and mode (about 25 Rush and Conquest variants on 14 stock maps). Vietnam's maps are in scope
  offline (rulings of 2026-10-24 and 2026-11-22: on by default, `vietnam=0` turns it off); whether bots cover them is
  not ruled (the stock-MP plan of 2026-10-21 left Vietnam out, before those rulings).

## Why
Offline play is the project's reason to exist, and without bots offline multiplayer is empty.

## What is known
- BFBC2's client contains DICE's whole campaign AI. It starts when the level has `HasAI` and the server allows AI.
  Stock multiplayer levels ship without an AI layer: no `HasAI`, no orders, no path data, no sector offsets.
- A working AI level needs `HasAI`, `PathfindingTypes`, a real AI template (the campaign grunt, not the placeholder
  `DefaultSoldier` that aims and never fires), area orders at the objectives, and Kynapse path data with its sector
  offsets.
- DICE's AI drives its soldier like a remote human through an input object, reads no game-mode state, never boards
  vehicles (it is seated at spawn), never revives or resupplies, and scores nothing offline. OPFOR's patch makes a
  human's kill of a bot score; bot kills still do not reach the career save.
- Two ways forward (spec `bot_ai.md`, BOT-CTL-4): drive DICE's AI through orders and spawners (the stock-MP layer), or
  make our own decisions and write DICE's input object before its per-frame push. Which one waits on the AI input
  object's play test (AIS-rest2).

- Since 2026-11-28 the architecture is a hybrid ([../decisions/README.md](../decisions/README.md)), and the vehicle
  research is in: parachute spawns, the helicopter seat flags, WW2's boat and air design, Napisal's vehicle AI as a
  baseline (the section "Vehicle bots" of the article below).

Details: [../engine/ai-navkit.md](../engine/ai-navkit.md).

## Where it is tracked
In the suite queue: AIS-rest2, A2-rest, A3, NKG-rest, NKM0 - NKMn (**queued**); PX1 (**issued**: NavKit's parity and
regression tools in Rust); OR13 (**issued**: OPFOR's Onslaught AI tools in Rust). Pacific War bots under WW2 navmesh
planning (WW2-BOT0's rounds moved to a later lane behind the bots core, 2026-11-28). See [../tasks/TASKS.md](../tasks/TASKS.md).

## Sources
- The user's outline, 2026-10-12 (goal 3); the Vietnam rulings of 2026-10-24 and 2026-11-22
  ([../decisions/README.md](../decisions/README.md)).
- [STOCK_MP_AI_PLAN.md](../plans/opfor/STOCK_MP_AI_PLAN.md), [MP_APPLICATION_LOG.md](../research/opfor/MP_APPLICATION_LOG.md), [ONSLAUGHT_PROCEDURE.md](../procedures/ONSLAUGHT_PROCEDURE.md),
  `<private>/opfor-research/research/AUDIT.md`.
- `<suite>/spec/engine/bot_ai.md` (BOT-*), `<suite>/spec/engine/ai.md` (AI-*), `<suite>/spec/model/ai_orders.md`
  (AIO-*), `<suite>/spec/transforms/stockmp.md` (XSMP-*).
- `<suite>/ROADMAP.md` (read 2026-11-28).
