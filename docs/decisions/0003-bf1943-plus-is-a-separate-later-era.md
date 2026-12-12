---
title: 0003. BF1943 is Vanilla only in v1; BF1943+ becomes its own era later
type: decision
audience: developer
status: accepted
owner: setup
last-reviewed: 2026-12-11
decided: 2026-12-07
---
# 0003. BF1943 is Vanilla only in v1; BF1943+ becomes its own era later

## Context
On 2026-12-04 the user defined two forms of BF1943: **Vanilla** (faithful to BF1943, three kits, BF1943's balance)
and **BF1943+** (BFBC2 balance, four kits, extra weapons and gadgets). The first implementation switched one `bf1943`
module between two kit sets. That made every BF1943 change testable twice, mixed about 5,900 BF1943+-only entries into
the shared recipes, and spread about 250 references across 20 files. On 2026-12-06 the user moved BF1943+ to the
medium term, and on 2026-12-07 they ruled that it becomes a separate era.

## Decision
In v1 the `bf1943` era is BF1943 Vanilla only. BF1943+ becomes its own era later, `bf1943plus`: an overlay on Vanilla
with its own module, recipes, kits, career and entries in the hub and the server browser. It shares unchanged bundles
with Vanilla by hash through the install ledger.

Vanilla content follows BF1943's own data:
- BF1943's original weapons and gadgets only; no stand-ins from other games;
- BF1943's own pause-menu music, or silence where the original has none;
- the BF1943+ weapon pictures and kit cards stay out;
- the rebuilt minimap keeps its edge repair, a documented cosmetic difference.

## Consequences
- The Vanilla / BF1943+ kit-set switch is frozen and hidden from Setup, the hub, `era-tags` and the launcher. The
  BF1943+ code stays behind a non-shipping flag; it is not deleted: `BF43-ERA-01`.
- New BF1943+ work targets the future `bf1943plus` era: `BF43-ERA-02` (medium term).
- Setup's install-time Vanilla / BF1943+ choice is dropped.

## Alternatives considered
- Keep one era with a kit-set switch: rejected for the test cost and the mixed recipes above.
- Ship both forms in v1: rejected; BF1943+ does not gate v1.
