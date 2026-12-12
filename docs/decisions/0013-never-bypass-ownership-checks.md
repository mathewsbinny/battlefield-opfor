---
title: 0013. bfo never bypasses ownership or copy-protection checks
type: decision
audience: developer
status: accepted
owner: host
last-reviewed: 2026-12-11
decided: 2026-11-27
---
# 0013. bfo never bypasses ownership or copy-protection checks

## Context
The console menus ask the player to sign in to Xbox Live or EA before many screens, and BFBC2 checks what content the
player owns. Offline play needs the sign-in prompts gone. The same code paths sit close to the game's ownership and
copy-protection checks. The user drew the line on 2026-11-27, and earlier, on 2026-10-24, for the Vietnam DLC.

## Decision
bfo removes EA sign-in prompts and gates where offline play needs it. It never removes or weakens an ownership check,
copy protection, FLEXnet or a content check. Premium items the player does not own (SPECACT, Veteran, Limited Edition,
kit packs) stay locked. Vietnam is reachable offline behind its opt-in, which is on by default and can be turned off
with `vietnam = false` in the `[modes]` section of `config/opfor.ini`.

## Consequences
- Fixes to licence logic are deferred to the end of the project by the user's ruling, and each needs the user's
  approval.
- Reverse-engineering work on licensed middleware never targets its licence checks.

## Alternatives considered
- Unlock all content offline: rejected. It would hand out items the player never bought.
