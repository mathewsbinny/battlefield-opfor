# AI and NavKit

**Status:** **stub**. Scope and sources only; a later KB round writes it. The goal articles
[../goals/bots.md](../goals/bots.md) and [../goals/navkit-parity.md](../goals/navkit-parity.md) carry the current
summary.

## Scope
- DICE's AI frame: time-sliced sensing, decisions and behaviours; urgencies; the AI proxy per player.
- The control boundary: the AI input object pushed each frame like remote human input; the 13 actions DICE's AI sends.
- Perception, combat knobs, difficulty (offline MP runs at Normal), what DICE's AI never does (vehicles boarding,
  revive, resupply, mode state).
- The 15 AI order classes and the level event graph that issues them.
- What a bot level needs (HasAI, a real template, orders, path data and sector offsets).
- Kynapse path data: the HPD format, what it means, what the executable does with it.
- NavKit's build, apply, sampling and parity measures against DICE's 35 files; DICE's generator as measured (KYG).
- The stock-MP AI layer and the Onslaught AI templates.
- The retired BF1943 rsnav / rsbot work as background.

## Sources
- `<suite>/spec/engine/ai.md` (AI-*), `<suite>/spec/engine/bot_ai.md` (BOT-*, 57 rules; its play-test plan and
  "Reverse engineering still needed"), `<suite>/spec/engine/kynapse_runtime.md` (KYRT-*),
  `<suite>/spec/model/ai_orders.md` (AIO-*), `<suite>/spec/formats/hpd.md`, `<suite>/spec/formats/kynapse.md`,
  `<suite>/spec/formats/navsample.md`, `<suite>/spec/transforms/kynapse_generation.md` (KYG-*),
  `<suite>/spec/transforms/navkit.md`, `<suite>/spec/transforms/stockmp.md`.
- `<suite>/rust/BENCHMARKS.md` sections NK3-NK6, NKG1-NKG3, NKS, NKS-rest, NKS-rest2, NKS-deep B-E, A1, A2.
- [STOCK_MP_AI_PLAN.md](../plans/opfor/STOCK_MP_AI_PLAN.md), [MP_APPLICATION_LOG.md](../research/opfor/MP_APPLICATION_LOG.md), `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 6,
  `<private>/opfor-research/research/AUDIT.md`, [WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md).
- [../STOCK_MP_AI.md](../STOCK_MP_AI.md).
- `<archive>/project-opfor-bf1943/docs/`, `<archive>/operation-rising-sun/docs/` (BF1943 navigation and bots).
