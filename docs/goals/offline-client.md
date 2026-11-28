# Goal: a standalone offline BFBC2 client

**Status:** **completed** in project-opfor-bfbc2 (the C++ `dinput8.dll` module); battlefield-opfor's host has part of
it, and the rest is listed for the move (MV0). In-game tests paused since 2026-11-20.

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

In battlefield-opfor's host (`OPFOREngine.exe`), per MV0 (2026-11-27):
- 21 of 83 features equivalent, 26 partly there, 18 missing and to move;
- the Winsock part of the network guard never applies (ordinal imports bypass the override) - the top fix, being
  worked on in the fix round 3 (**issued**, to confirm the scope);
- the Documents redirect probably misses the game's real lookup, and the registry, mutex and window-name
  redirects are missing;
- OPFOR's 12 BFBC2 menu patches are not applied, so the BFBC2 blade shows the stock menu with its online login.

## Where it is tracked
- MV0's ranked move list: [../research/2026-11-27-mv0.md](../research/2026-11-27-mv0.md).
- The battlefield-opfor phase of the three-repo plan: [../plans/README.md](../plans/README.md).
- Tasks: [../tasks/TASKS.md](../tasks/TASKS.md).

## Sources
- The user's outline, 2026-10-12 (goal 1).
- `<opfor>/README.md`, `<private>/opfor-research/DEVELOPMENT_NOTES.md` sections 2 and 4.
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md) (2026-11-27).
- `<suite>/spec/engine/network.md` (NET-*), `<suite>/spec/engine/module.md` (MOD-*).
