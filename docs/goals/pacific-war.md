# Goal: the Pacific War (BF1943 content) as an optional add-on

**Status:** the four maps (Wake Island, Guadalcanal, Iwo Jima, Coral Sea with Air Superiority) are ported and play in
project-opfor-bfbc2. Of 147 tracked items, 85 are ported, 26 stand-in, 19 partial, 6 missing and 11 not applicable
(2026-11-20). Open: bots, vehicle and plane AI, the air raid (built on an unmerged branch), Dx9 shaders, awards.

## What
- Port BF1943's content (from the user's own XBLA copy) into the BFBC2 PC engine as its own mode, the Pacific War.
- A standalone subproject: never part of the OPFOR core, and installers must let users opt out.
- Faithful to BF1943 where the user ruled so (the air raid exactly as BF1943; BF1943's ranks; its own career), and
  to BFBC2's conventions where the user ruled so (weapon balance).

## Why
A side goal since 2026-10-30 that grew into a full port. BF1943 is console only and its servers are gone.

## Rulings that shape it
- Standalone subproject, opt-out (2026-11-09).
- Licence items granted on WW2 levels only (2026-11-06).
- Weapon balance follows DICE's BFBC2 conventions (2026-11-09).
- Air raid exact fidelity, DLL and RE work over substitutes (2026-11-12); queue order air raid, repair stations,
  Air Superiority / Coral Sea (2026-11-13; the last two done 2026-11-14).
- Tutorial left out completely (2026-11-15).
- Awards: separate career, BF1943's 50 ranks, Xbox achievements as trophies, our own stars, gated awards shown
  (2026-11-15).
- WW2 navmesh planning: still planning, a WW2 mode in the AI toolkit so no modern kits (2026-11-15, **on hold**).

All in [../decisions/README.md](../decisions/README.md).

## Status and gaps
See [../eras/bf1943-pacific-war.md](../eras/bf1943-pacific-war.md).

## Sources
- [PACIFIC_GAP_ANALYSIS.md](../research/opfor/PACIFIC_GAP_ANALYSIS.md) (the item-by-item state), [WW2_PORT_PLAN.md](../plans/opfor/WW2_PORT_PLAN.md).
- [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) (2026-11-24).
- `<suite>/spec/transforms/ww2.md` (XWW2-*), `<suite>/spec/transforms/shaders.md` (XSH-*).
