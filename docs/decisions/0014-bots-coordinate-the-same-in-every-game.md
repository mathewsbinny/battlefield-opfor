---
title: 0014. Bots coordinate the same way in every game; what they show follows the game
type: decision
audience: developer
status: accepted
owner: bots
last-reviewed: 2026-12-11
decided: 2026-12-05
---
# 0014. Bots coordinate the same way in every game; what they show follows the game

## Context
BFBC2 shows squad orders, a request wheel and spot markers on screen. BFBC1 and BF1943 have no such display. Bots in
every game still need orders and spotting to play as a team. On 2026-12-05 the user ruled on the display and on
squad rules, and on 2026-12-07 confirmed the BF1943 Vanilla case.

## Decision
- Bots use orders and spotting internally in every game, so their teamwork is equally good everywhere.
- In BFBC1 and BF1943 Vanilla the player chooses the display in Setup and the hub. **Faithful** (the default) shows
  nothing extra. **BFBC2-style** shows orders, the request wheel and spot markers.
- A bot squad leader hands the lead to a human who joins the squad. A setting in `opfor.ini` turns this off.
- Only a squad's own leader can order it, as in BFBC2.
- In Air Superiority, spare bots man the carrier's anti-aircraft guns.
- Release acceptance runs at DICE's full round lengths, plus one shortened smoke pass.

## Consequences
- The display choice is `BOT-14`; the coordination work is `BOT-11` and `BOT-12`.
- Bot behaviour must stay believable: bots are never perfect and never know what they could not see (`BOT-19` to
  `BOT-26`).
- See [bots](../dev/reference/bots.md).

## Alternatives considered
- Show nothing and skip coordination in the console games: rejected. Bots would play worse there than in BFBC2.
