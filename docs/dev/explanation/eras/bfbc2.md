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
- **Ported in SP-2** (branch `sp2`, 2026-11-28, not merged, **static only**): OPFOR's 12 menu patches (MV0-9) through
  `opfor-cli bfbc2-menus` (the stock bundle from `engine\` patched into `modules/bfbc2/menu/main/mainmenu-00.fbrb`, which
  the VFS serves in the BFBC2 era only), and the catalogue hooks (0x95178F digitless names, 0x956C2F row mode name,
  0x9421F0 the Offline Matches panel's Onslaught records). Not ported: the Onslaught mode picture and loading-screen
  text. My Stats' Dog Tags tab is hidden by battlefield-opfor's own `mp_stats_dog_tags.patch`; the same patched menu
  is built for the Vietnam era (`--era vietnam`).
- **Still open:** input (MOD-IN-1, curves, HUD key names, bindings), the PERS-SCORE-2 kill fix,
  `[unlocks] all_progression`, the 51 diagnostic probes (to become `[dev]` features).

Ranked list: [mv0-summary.md](../../../research/rounds/mv0-summary.md).

## The first live run of the toolchain (round VR3, 2026-11-28)
- **Passed:** the campaign (New Campaign, SP_01 Operation Aurora's intro, first-person play, the pause menu, EXIT GAME
  back to the main menu, exit 0 after 446 s, `stats.txt` byte-identical before and after); a multiplayer round started
  through the dev trigger (Levels/MP_001: deploy, about 60 s of movement, exit through the game menu, exit 0,
  `stats.txt` written at the round end and not rewritten on quit). The crash report, the stats rule, the exit
  report and the menu-config log checks (V4, V7, V8, V9) are confirmed fixed.
- **Fails:** Offline Matches' JOIN GAME (V5, half-fixed). The profile dialog is gone, but the panel sends
  `startFindServer` with the level field `any` and the mode in the third field (`any,0,CONQUEST`), so the request goes
  to the engine's own matchmaking, which reads a null server list at 0x5FD30A (inside 0x5FD2C0) and crashes, 2 of 2.
  FIX7a is routing the join to a hosted local level. A crash through the engine's main-loop handler also ends with exit
  code 0, so a launcher cannot tell it from a quit (A2).
- The network guard blocked the crash reporter's DNS lookup. Source: VR3's results; FIX7b's results (V4, V7, V8, V9).

## The single-player campaign in battlefield-opfor (DQ7, SP-2; 2026-11-28, static only)
- **Menu path:** the campaign pages `sp_newgame` / `sp_my_campaign` are not gated: DICE's main_nav page router gates
  exactly five multiplayer pages (`PushTrue; SetRegister 3` at main_nav.apt 0x1AB6C, 0x1AB80, 0x1AB94, 0x1ABB4,
  0x1ABC8), and `bfbc2-menus` checks that on the stock movie and that none is left after the patch. `newSP` (0x7600F0,
  the `Client.Level` setting) and `startSingleplayer` (0x77BC93) queue a start of type 3, `continueSP` (0x75FFA0, the
  save's `body`) one of type 4; the start queue 0x951E00 runs both (cases 3 / 4) and sets the UI manager's
  single-player byte (+0x82CC0). The host passes these commands to the engine untouched in the BFBC2 era. The Login
  button and the account dialog read PLAYER PROFILE with the patches (main_nav, main_root, main_popups).
- **Save:** `GameSettings.bin` in `<Documents>\Battlefield OPFOR\BFBC2\BFBC2\`; on the era folder's first use the base
  game's file is copied in once (kept by the user's ruling, 2026-11-28). A save is written only while the local soldier
  lives, and each save finalizes the stats (CAMP-SAVE-4).
- **Stats:** the campaign's go to `user\stats_campaign.txt`, the career in `user\stats.txt` only at a multiplayer
  round's end ([../engine/network-offline.md](../engine/offline-network.md#the-stats-hand-overs-and-the-save-location)).
- **Mission load, AI start, weather, server voice-over, controller states:** worked in OPFOR or settled statically
  (DQ7). Cutscenes likely work; the next mission's order is a data question.
- The live order for a verification run: DQ7's 3 -> 7 -> 5 (with a `stats.txt` diff) -> 2 -> 4 -> 1
  ([DQ7 report](../../../research/rounds/DQ7_REPORT_2026-11-28.md)).

## Sources
- `<opfor>/README.md` (now [OPFOR_README.md](../../../research/opfor/OPFOR_README.md)),
  [../plans/opfor/STOCK_MP_AI_PLAN.md](../../../plans/opfor/STOCK_MP_AI_PLAN.md).
- [MV0 report](../../../research/rounds/MV0_REPORT_2026-11-27.md); battlefield-opfor's bfo-fix3 commits (merge 4036e32).
- [DQ7 report](../../../research/rounds/DQ7_REPORT_2026-11-28.md); round SP-2 (branch `sp2`); `<suite>/spec/engine/menus.md`
  MENU-RT-8, `<suite>/spec/engine/persistence.md` PERS-SAVE-2, `<private>/pseudo/0095.c` (0x951E00).
- `<suite>/spec/engine/gameplay.md` (GAME-*), `<suite>/spec/engine/campaign.md` (CAMP-*).
