# Goal: the Pacific War (BF1943 content) as an optional add-on

**Status:** written; checked 2026-11-28 (KB1).
- **Ported:** all four maps, playing in project-opfor-bfbc2 (Wake Island, Guadalcanal, Iwo Jima; Coral Sea with Air
  Superiority). Of 147 tracked items, 85 are ported, 26 stand-in, 19 partial, 6 missing and 11 not applicable
  (2026-11-20, unchanged since).
- **battlefield-opfor:** boots BF1943 as its mode 2.
- **Open:** bots and path data, vehicle and plane AI, the air raid, the Dx9 shaders and the award engine. The whole
  Pacific War queue is **on hold** in the user's priority order of 2026-11-19.

## What
- Port BF1943's content, from the user's own XBLA copy, into the BFBC2 PC engine as its own mode, the Pacific War.
- A standalone subproject: never part of the OPFOR core, and installers must let users opt out.
- Faithful to BF1943 where the user ruled so (the air raid exactly as BF1943's; BF1943's ranks; its own career), and
  to BFBC2's conventions where the user ruled so (weapon balance).

## Why
A side goal since 2026-10-30 that grew into a full port. BF1943 is console only (Xbox 360 and PS3), and its servers
are gone.

## Rulings that shape it
- Standalone subproject, opt-out (2026-11-09).
  - In project-opfor-bfbc2 the opt-out is the suite's mod manager (round MM1, 2026-11-22). `bfbc2 mods disable ww2`
    (and `pacific-menus`) takes the Pacific War out of the game copy on the install ledger and keeps its files
    staged.
  - It has been proved on scratch copies only, not yet against a real install (`<opfor>/README.md`).
  - In battlefield-opfor, Setup makes BF1943 optional. The XBLA file is optional, and porting it is a checkbox
    ("Port Battlefield 1943 (XBLA STFS)", `crates/opfor-setup/src/main.rs`).
- Licence items granted on WW2 levels only (2026-11-06).
- Weapon balance follows DICE's BFBC2 conventions: damage and falloff, sway, zoom, ammo, gravity, animation sets
  (2026-11-09).
- The air raid with exact fidelity, through DLL and reverse-engineering work rather than substitutes (2026-11-12).
- **Queue order** (2026-11-13): the air raid, then repair stations, then Air Superiority / Coral Sea. The last two
  were done 2026-11-14, so only the air raid is left on that list. The suite's `ROADMAP.md` "On hold" still lists
  all three (stale, contradiction K17).
- The tutorial left out completely (2026-11-15).
- **Awards** (2026-11-15):
  - a separate career and BF1943's 50 ranks;
  - BF1943's 12 hidden Xbox achievements as trophies;
  - our own stars system;
  - awards that need missing content are shown.
- **WW2 navmesh planning** (2026-11-15): still planning, don't start. The AI toolkit gets a WW2 mode so WW2 levels
  never get modern kits. **On hold.**
- Planes are single-seaters for bot routing (2026-11-16): bot pilots dogfight and attack, and bail out or fly back
  to repair when damaged.
- **The BF1943 repositories retired** (2026-11-27): project-opfor-bf1943 and operation-rising-sun are archived.
  BF1943 is covered here. bf1943-tool-suite was retired and archived too (2026-12-10).
- **The three-repo plan** (2026-11-27): the WW2 pipeline moves from project-opfor-bfbc2 into xenolith, and
  battlefield-opfor is rebuilt on it.

All in [../decisions/README.md](../decisions/README.md).

## Status and gaps
See [../eras/bf1943-pacific-war.md](../eras/bf1943-pacific-war.md).

## Sources
- [../decisions/pacific-war-career.md](../decisions/pacific-war-career.md) (the Pacific War career's plan and the user's
  decisions of 2026-11-15, moved from the suite's persistence chapter in KB2).
- [PACIFIC_GAP_ANALYSIS.md](../research/opfor/PACIFIC_GAP_ANALYSIS.md) (the item-by-item state, 2026-11-20),
  [WW2_PORT_PLAN.md](../plans/opfor/WW2_PORT_PLAN.md), [WW2_AWARDS_COMPARISON_2026-11-15.md](../research/opfor/WW2_AWARDS_COMPARISON_2026-11-15.md)
  (section 6.3, the award decisions), [PACIFIC_BOUNDARY_AUDIT.md](../research/opfor/PACIFIC_BOUNDARY_AUDIT.md) (the
  add-on boundary, 2026-11-09).
- [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) (2026-11-24).
- `<suite>/spec/transforms/ww2.md` (XWW2-*), `<suite>/spec/transforms/shaders.md` (XSH-*), `<suite>/ROADMAP.md`
  "On hold".
