# Goal: more Frostbite games

**Status:** written; checked 2026-11-28 (KB1). Not started; the planning round MG0 is **queued** for after the BFBC2 editor is complete.

## What
Ruled 2026-11-22: extend the suite and the editor to Medal of Honor (2010, multiplayer: Frostbite 1.5, the closest to
BFBC2), Battlefield: Bad Company (Frostbite 1.0, console only), Battlefield 3 and Medal of Honor: Warfighter
(Frostbite 2: superbundles, EBX / RES / chunks), Battlefield 4 (Frostbite 3). Suggested order: MOH 2010 MP, BFBC1,
BF3, MOH WF, BF4.

Meanwhile game-specific code stays behind a game layer and the editor core stays game-agnostic. xenolith's
ecosystem roadmap plans a game-agnostic `frostbite-tool-suite` with game profiles (bfbc1, bf1943, bfbc2, moh2010);
XM0's target structure (2026-11-27) instead puts the shared Frostbite code in xenolith's `engines/frostbite-core`,
which is where a game layer for the other games would start.

BFBC1 is already a battlefield-opfor era for play ([../eras/bfbc1.md](../eras/bfbc1.md)); the multi-game goal is about
the editor and suite authoring for it.

## Sources
- The ruling of 2026-11-22 ([../decisions/README.md](../decisions/README.md)).
- `<suite>/ROADMAP.md` row MG0; `<xenolith>/docs/ECOSYSTEM_ROADMAP.md`; [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md).
