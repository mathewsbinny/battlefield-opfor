# Goal: a standalone offline BFBC2 client

**Status:** **completed** in project-opfor-bfbc2 (the C++ `dinput8.dll` module); battlefield-opfor's host has part of
it, and the rest is listed for the move (MV0). In-game tests paused since 2026-11-20. Checked 2026-11-28 (KB1).

## What
A client built from reverse-engineered knowledge of the user's own BFBC2 PC copy (build 795745):
- the single-player campaign;
- offline multiplayer in one process, with no separate server, through the engine's own `hostMultiplayerLocal` path
  ([../engine/network-offline.md](../engine/network-offline.md));
- online play through the community's Project Rome stays possible, but OPFOR's copy of the game leaves Rome out;
- the original install is never modified: OPFOR runs from its own copy, with its own Documents folder, registry key
  and mutex, so it can run beside the base game.

## Why
The online services are gone. The user wants the game playable offline, against bots, without touching the
installed original.

## What exists
In project-opfor-bfbc2 (all tested in game before the pause unless noted):
- the network guard (loopback only), offline MP in one process, menus for Offline Matches, Ad-Hoc Matches, Player
  Profile and Redeem Code;
- Vietnam reachable offline (on by default since 2026-11-22);
- unlocks from local stats, promo codes, stats recording (built; a full-round test is still pending);
- the user-data separation (Documents, registry, mutex).

In battlefield-opfor's host (`OPFOREngine.exe`): MV0 (2026-11-27) counted 21 of 83 features equivalent, 26 partly
there, 18 missing and to move. Since then (bfo-fix3, merged 2026-11-27):
- the network guard matches imports by resolved address, ordinals included, so the Winsock hooks apply (5c978fd);
- the user-data redirect hooks the game's real lookup, with per-era folders under `<Documents>\Battlefield OPFOR\`,
  the registry key in the user hive and `-OPFOR` object names (7de94c9);
- the start-queue hook and the `[dev]` trigger are back (18058ba), and Rome's DLLs are no longer staged (d4b6e51).

On branch `sp2` (round SP-2, 2026-11-28, not merged, static only): OPFOR's 12 BFBC2 menu patches and the catalogue
hooks (MV0 rank 9), so the BFBC2 blade's menu opens its pages without the EA sign-in and the account dialog is the
Player Profile; and the stats hand-overs fixed (a campaign save no longer rewrites the career; the campaign's stats in
`user\stats_campaign.txt`).

**The single-player campaign** (DQ7's checklist, 2026-11-28): the menu path `sp_newgame` / `sp_my_campaign` ->
`newSP` / `continueSP` / `startSingleplayer` -> the start queue 0x951E00 with type 3 (4 for a continue) is ungated
and passed to the engine untouched; the save is `GameSettings.bin` in `<Documents>\Battlefield OPFOR\BFBC2\BFBC2\`
(the base game's copied in once on first use, kept by the user's ruling); mission loading by a type-3 start and the AI
start worked in OPFOR; weather, server voice-over and controller states are settled statically; cutscenes likely
work; the next mission's order is open (a data question). Details: [../eras/bfbc2.md](../eras/bfbc2.md).

The same branch hides My Stats' Dog Tags tab (its own patch file) and builds the patched menu for the Vietnam era too.

Still missing: the Onslaught menu picture and loading text; OPFOR's licence logic (deferred to
the end of the project); and the live checks (no traffic in a match, which Documents folder the BFBC2 era writes, the
campaign run in DQ7's order 3 -> 7 -> 5 -> 2 -> 4 -> 1).

## Where it is tracked
- MV0's ranked move list, with each item's later status: [mv0-summary.md](../research/rounds/mv0-summary.md).
- The battlefield-opfor phase of the three-repo plan: [../plans/README.md](../plans/README.md).
- Tasks: [../tasks/TASKS.md](../tasks/TASKS.md).

## Sources
- The user's outline, 2026-10-12 (goal 1).
- `<opfor>/README.md`, `<private>/opfor-research/DEVELOPMENT_NOTES.md` sections 2 and 4.
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md) (2026-11-27); [DQ7 report](../research/rounds/DQ7_REPORT_2026-11-28.md)
  (2026-11-28); round SP-2 (branch `sp2`).
- battlefield-opfor commits 5c978fd, 7de94c9, 18058ba, d4b6e51 (bfo-fix3, merged 2026-11-27 as 4036e32).
- `<suite>/spec/engine/network.md` (NET-*), `<suite>/spec/engine/module.md` (MOD-*).
