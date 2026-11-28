# BFBC2 (era 0)

**Status:** written; checked 2026-11-28 (KB1). The base game, from the user's PC install (build 795745), staged
read-only by `Setup.exe`. Its offline layer works in project-opfor-bfbc2 and is partly moved into battlefield-opfor
(MV0 counted 21 of 83 features equivalent on 2026-11-27; bfo-fix3 has moved four more groups since, below).

## Content
- 13 single-player missions (with DICE's Kynapse path data), 14 multiplayer maps in Conquest, Rush, Squad Rush and
  Squad Deathmatch (about 25 Rush and Conquest variants).
- The game copy used by OPFOR leaves out Project Rome's files; battlefield-opfor's staging stopped copying Rome's
  xinput and Nexus DLLs in bfo-fix3 (d4b6e51).

## What works offline (project-opfor-bfbc2)
Offline MP in one process, Offline / Ad-Hoc Matches, the Player Profile, unlocks from local stats, promo codes,
all-progression, the network guard, separate user data. Bots: two stock maps authored and validated offline
(Atacama Conquest, 16 bots; Valparaiso Rush, 40 bots over 5 stages), waiting for a play test.

## Gaps in battlefield-opfor (MV0, updated 2026-11-28)
- **Closed by bfo-fix3** (2026-11-27): the Winsock guard (now matched by resolved address, ordinals included), the
  user-data redirects (Documents, registry, named objects), the start-queue hook (0x951E00), OPFOR's missing engine
  guards.
- **Deferred to the end** by the user: the licence logic.
- **Still open:** the 12 menu patches (the BFBC2 blade shows the stock menu with its online login), the Ad-Hoc list
  and catalogue hooks, input (MOD-IN-1, curves, HUD key names, bindings), the PERS-SCORE-2 kill fix,
  `[unlocks] all_progression`, the 51 diagnostic probes (to become `[dev]` features).

Ranked list: [../research/2026-11-27-mv0.md](../research/2026-11-27-mv0.md).

## Sources
- `<opfor>/README.md` (now [../architecture/opfor-readme.md](../architecture/opfor-readme.md)),
  [../plans/opfor/STOCK_MP_AI_PLAN.md](../plans/opfor/STOCK_MP_AI_PLAN.md).
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md); battlefield-opfor's bfo-fix3 commits (merge 4036e32).
- `<suite>/spec/engine/gameplay.md` (GAME-*), `<suite>/spec/engine/campaign.md` (CAMP-*).
