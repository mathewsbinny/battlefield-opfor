---
title: BFBC2 (era 0)
type: explanation
audience: developer
status: current
owner: eras
last-reviewed: 2026-12-11
---

# BFBC2 (era 0)

BFBC2 is the base era: the player's own PC game, build 795745, run offline by the host. Every other era is built on
top of it. This page explains what the era holds and how its offline layer works.

## Content

- 13 single-player missions, with DICE's Kynapse path data.
- 14 multiplayer maps in Conquest, Rush, Squad Rush and Squad Deathmatch (about 25 Rush and Conquest variants).
- Setup stages the game read-only under `engine/`. bfo never writes the player's install, its settings or its
  registry key; proving that at run time is `SETUP-04`.
- The staged copy leaves out Project Rome's own xinput and Nexus DLLs.

## How the offline layer works

- **One process.** The host starts multiplayer rounds in-process through the engine's start queue (0x951E00), with
  the network guard holding all traffic local. See [../engine/offline-network.md](../engine/offline-network.md).
- **User data.** Documents, the registry key and the game's named objects are redirected to the era's own folder,
  `<Documents>\Battlefield OPFOR\BFBC2\` (`[paths] userdata`). BFBC2 and Vietnam share it. On first use the base
  game's settings and key bindings are copied in once (`crates/opfor-host/src/userdata.rs`).
- **Menus.** `opfor-cli bfbc2-menus` patches the stock main-menu bundle into the BFBC2 module, served in the BFBC2
  era only. The same patched menu is built for Vietnam (`--era vietnam`). The Dog Tags tab of My Stats is hidden by
  `crates/opfor-cli/menus/bfbc2/mp_stats_dog_tags.patch`.
- **Offline Matches.** The panel lists the era's levels from `config/maps.ini`, plus one Onslaught record per
  installed Onslaught map. JOIN GAME never reaches the engine's online matchmaking: a named map starts that map's
  level for the chosen mode; All maps picks one of the era's levels of that mode at random
  (`crates/opfor-host/src/server_browser.rs`).
- **Catalogue hooks.** 0x95178F keeps a level name with no digit, 0x956C2F gives Conquest and Air Superiority rows their
  own catalogue name, and 0x9421F0 appends the Onslaught records (BFBC2 era only).

## The campaign

- **Menu path.** The campaign pages `sp_newgame` and `sp_my_campaign` are not gated. DICE's main_nav router gates
  exactly five multiplayer pages; `bfbc2-menus` checks that on the stock movie and that none is left after the patch
  (MENU-RT-8, `<suite>/spec/engine/menus.md`).
- **Start types.** `newSP` and `startSingleplayer` queue a start of type 3, `continueSP` one of type 4. The start queue
  0x951E00 runs both and sets the UI manager's single-player byte. The host passes these commands to the engine
  untouched in this era.
- **Save.** `GameSettings.bin` lives in the era's user-data folder. A save is written only while the local soldier
  lives, and each save finalises the stats (CAMP-SAVE-4, `<suite>/spec/engine/campaign.md`).
- **Stats.** Campaign stats go to `user/stats_campaign.txt`. The career in `user/stats.txt` is written only by the
  finalise at a multiplayer round's end, never at a checkpoint and never from the campaign (PERS-SAVE-2,
  `<suite>/spec/engine/persistence.md`; `crates/opfor-host/src/persistence.rs`). See
  [../engine/persistence.md](../engine/persistence.md).

## Open work

- `HOST-08`: the PC spawn and kit screen has no pad path, so a pad player cannot deploy.
- `HOST-14`: after leaving a tank the soldier keeps firing until the next mouse click.
- `MENU-10`: real focus navigation by pad in the PC menus, replacing the stick-driven virtual mouse.
- `MENU-12`: the Xbox 360 Limited Edition front end as the console menu set for BFBC2 and Vietnam.
- `SETUP-04`: prove at run time that nothing writes the player's install, settings, saves or registry key.
- `BOT-12`: bots in every mode, Conquest, Rush, Squad Rush and Squad Deathmatch included.
- `REL-02`: licensing fixes, held until the end.

## See also

- [vietnam.md](vietnam.md) and [onslaught.md](onslaught.md): the content built on this era.
- [../engine/eras-and-game-modes.md](../engine/eras-and-game-modes.md): how eras are switched.
- `<suite>/spec/engine/gameplay.md` (GAME-*), `<suite>/spec/engine/campaign.md` (CAMP-*).
