# BFBC2 (era 0)

**Status:** the base game, from the user's PC install (build 795745), staged read-only by `Setup.exe`. Its offline
layer works in project-opfor-bfbc2 and is partly moved into battlefield-opfor (MV0: 21 of 83 features equivalent).

## Content
- 13 single-player missions (with DICE's Kynapse path data), 14 multiplayer maps in Conquest, Rush, Squad Rush and
  Squad Deathmatch (about 25 Rush and Conquest variants).
- The game copy used by OPFOR leaves out Project Rome's files; battlefield-opfor's staging still copies Rome's xinput
  and Nexus DLLs (MV0, to remove).

## What works offline (project-opfor-bfbc2)
Offline MP in one process, Offline / Ad-Hoc Matches, the Player Profile, unlocks from local stats, promo codes,
all-progression, the network guard, separate user data. Bots: two stock maps authored and validated offline
(Atacama Conquest, 16 bots; Valparaiso Rush, 40 bots over 5 stages), waiting for a play test.

## Gaps in battlefield-opfor (MV0)
The Winsock guard (ordinal imports), the user-data redirects, the start-queue hook, the 12 menu patches (the BFBC2
blade shows the stock menu with its online login), the Ad-Hoc list and catalogue hooks, the licence logic, input
(MOD-IN-1, curves, HUD key names, bindings), the PERS-SCORE-2 kill fix, `[unlocks] all_progression`, the 51
diagnostic probes. Ranked list: [../research/2026-11-27-mv0.md](../research/2026-11-27-mv0.md).

## Sources
- `<opfor>/README.md` (now [../architecture/opfor-readme.md](../architecture/opfor-readme.md)),
  [../plans/opfor/STOCK_MP_AI_PLAN.md](../plans/opfor/STOCK_MP_AI_PLAN.md).
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md).
- `<suite>/spec/engine/gameplay.md` (GAME-*), `<suite>/spec/engine/campaign.md` (CAMP-*).
