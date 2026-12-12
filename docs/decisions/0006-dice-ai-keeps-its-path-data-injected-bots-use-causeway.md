---
title: 0006. DICE's AI keeps its own path data; bots bfo adds use causeway
type: decision
audience: developer
status: accepted
owner: bots
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0006. DICE's AI keeps its own path data; bots bfo adds use causeway

## Context
The BFBC2 campaign and Onslaught use DICE's AI, which runs on Kynapse path data (`.hpd`). bfo also adds bots to
multiplayer, where DICE shipped none. For a time the plan was to rebuild `.hpd` files with a reverse-engineered
builder (NavKit) that matched DICE's output. The user retired that goal and started causeway, a modern navigation
mesh library, for bfo's own bots. On 2026-12-04 they ruled which AI uses which data, and on 2026-12-05 that DICE's AI
in the campaign and Onslaught stays untouched.

## Decision
- DICE's AI (the campaign, Onslaught's enemies) runs on DICE's own `.hpd` path data, as shipped. bfo, nemesis and the
  host only observe it; they never steer it.
- Every bot bfo injects runs on causeway navigation data (`.cwnav`) and is driven by nemesis. In Onslaught that means
  the player's friendly squadmates only.
- NavKit and k-navbuild retire once causeway covers every path; they are archived in the suite, not deleted.

## Consequences
- `opfor-bots` must gate which players it drives, so DICE's AI players are left alone: `ONS-BOT-01`.
- The retirement of NavKit and k-navbuild is `NAV-02`.
- See [bot navigation](../architecture/causeway-navigation.md) and [DICE AI](../dev/explanation/engine/dice-ai.md).

## Alternatives considered
- Rebuild `.hpd` for every level and drive all bots through DICE's AI: rejected. Parity with DICE's builder was
  costly, and DICE's AI was never built for multiplayer bots.
- Replace DICE's AI in the campaign with nemesis: rejected. It would break the original campaign behaviour.
