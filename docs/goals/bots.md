# Goal: bots in offline multiplayer, then vehicle AI

**Status:** partly done. Bots move and fire on the Onslaught levels (first stage verified, 2026-10-21) and on two
stock maps validated offline. Much is **queued**: the play tests, combat squads, scoreboard, vehicles, the Pacific
War's bots.

## What
- Bots that replace human players in offline multiplayer: spawning, navigation, team cooperation, goal-oriented
  play (capture flags, arm and defend M-COMs).
- Then bots that use vehicles: ground vehicles, boats, helicopters and, for the Pacific War, planes.
- On every base map and mode (about 25 Rush and Conquest variants on 14 stock maps).

## Why
Offline play is the project's reason to exist, and without bots offline multiplayer is empty.

## What is known
- BFBC2's client contains DICE's whole campaign AI. It starts when the level has `HasAI` and the server allows AI.
  Stock multiplayer levels ship without an AI layer: no `HasAI`, no orders, no path data, no sector offsets.
- A working AI level needs four things: `HasAI`, a real AI template (the campaign grunt, not the placeholder
  `DefaultSoldier` that aims and never fires), area orders at the objectives, and Kynapse path data with its sector
  offsets ([../STOCK_MP_AI.md](../STOCK_MP_AI.md)).
- DICE's AI drives its soldier like a remote human through an input object, reads no game-mode state, never boards
  vehicles (it is seated at spawn), never revives or resupplies, and scores nothing offline. OPFOR's patch makes a
  human's kill of a bot score; bot kills still do not reach the career save.
- Two ways forward (spec `bot_ai.md`): drive DICE's AI through orders and spawners (the stock-MP layer), or make our
  own decisions and write DICE's input object before its per-frame push.

Details: [../engine/ai-navkit.md](../engine/ai-navkit.md).

## Where it is tracked
AIS-rest2, A2-rest, A3, NKG-rest, NKS-deep, NKM0-NKMn in the suite queue; Pacific War bots under WW2 navmesh
planning (**on hold**). See [../tasks/TASKS.md](../tasks/TASKS.md).

## Sources
- The user's outline, 2026-10-12 (goal 3).
- [STOCK_MP_AI_PLAN.md](../plans/opfor/STOCK_MP_AI_PLAN.md), [MP_APPLICATION_LOG.md](../research/opfor/MP_APPLICATION_LOG.md), [ONSLAUGHT_PROCEDURE.md](../procedures/ONSLAUGHT_PROCEDURE.md),
  `<private>/opfor-research/research/AUDIT.md`.
- `<suite>/spec/engine/bot_ai.md` (BOT-*), `<suite>/spec/engine/ai.md` (AI-*), `<suite>/spec/model/ai_orders.md`
  (AIO-*), `<suite>/spec/transforms/stockmp.md` (XSMP-*).
