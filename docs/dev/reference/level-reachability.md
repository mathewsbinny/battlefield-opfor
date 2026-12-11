---
title: Level reachability
type: reference
audience: developer
status: current
owner: eras
last-reviewed: 2026-12-11
---

# Level reachability

Which levels each era's own menus can start, and the three conditions a level must meet to be reachable. Proving every
path live is `MENU-09`.

## The three conditions

A level is reachable only if all three hold.

1. **Installed.** The VFS serves its `levels/<lvl>/level-00.fbrb`. The router looks in the active era's module, then
   the era-neutral modules (`hub`, `onslaught`, `stockmp`), then `engine/Package`. A level's `Dist` half comes from
   the module's base layer or from `engine/Dist/win32` (`crates/opfor-vfs/src/router.rs`).
2. **Registered.**
   - The era's served `cache/package-<era>.mft` has a `BundleSource game:levels/<lvl>/level-00.fbrb`.
   - Every non-common `BundleTarget game:<rel>` of that source is listed in `cache/bundleManifest`. DICE's stock file
     lists exactly the `Dist` bundles; the commons are not in it. `opfor-cli sync-cache` adds every module base-layer
     bundle (`merge_bundle_manifest`, `crates/opfor-vfs/src/manifest.rs`).
   - The served startup bundle has `Levels/<LVL>_description`. That bundle is `modules/<era>/async/startup-00.fbrb` or
     `cache/startup-00.fbrb`; it feeds the engine catalogue and the level lookup.
   - A level that is listed but not registered crashes or hangs in the load.
3. **Listed.** Some menu path offers it.

## Menu paths

| Era | Menu path | List source |
|---|---|---|
| BFBC2, Vietnam | Offline / Ad-Hoc server list | the era's `config/maps.ini` rows, campaign rows left out (`fill_server_list`, `crates/opfor-host/src/server_browser.rs`) |
| BFBC2, Vietnam | Offline Matches panel | the engine catalogue (startup descriptions) for map and mode; JOIN GAME is hosted locally (`panel_join_level`) |
| BFBC2, Vietnam, BFBC1, BF1943 | Play Now / quick match | a random multiplayer level of the era, Onslaught left out (`panel_levels`) |
| BFBC2 | Campaign | DICE's own pages (`sp_newgame`, `sp_my_campaign`), driven by the save; the `SP_xxx_B` halves by in-level transition |
| BFBC1 | PREFERRED MAP, server list, join / host | `mapList` / `serverList` built from the era's `maps.ini` rows (`map_rows_from_matches`, `crates/opfor-host/src/console_lists.rs`); a row index starts that row |
| BFBC1 | NEW CAMPAIGN / RESUME / PREVIOUS MISSIONS | `newSP` starts SP_01; `continueSP` the save; the replay list is empty (`BC1-MENU-02`) |
| BF1943 | PLAY NOW, PLAY AIR SUPERIORITY, CREATE PRIVATE MATCH | quick match; `startCoralSea`; the console `mapList` (4 rows) |
| Onslaught (BFBC2 era) | server list, Offline Matches ONSLAUGHT records | the `Onslaught=` rows of `maps.ini` whose level is installed |

## Game modes in `maps.ini`

Each row's mode was checked against the level's own description, read from its `gamemodes/<x>` reference. DICE's
internal names: `goldrush` is Rush, `teamdeathmatch` is Squad Deathmatch, and Vietnam has its own `nam*` modes. All 73
multiplayer rows of BFBC2, Vietnam, BFBC1 and BF1943 match. Coral Sea's description names both `airsuperiority` and
`conquest`.

The Onslaught rows carry mode key RUSH, but ONS_MP_005's description is Conquest. The faithful port settles this
(`ONS-PORT-01`).

## Static result

| Era | Installed | Listed | Registered | Notes |
|---|---|---|---|---|
| BFBC2 | 41 MP + 13 SP | all | all | 4 `_B` mission halves are reached by in-level transition |
| Vietnam | 20 | all | all | |
| BFBC1 | 8 Gold Rush + 7 SP | all | all | SP_02 to SP_08 only by campaign progression (`BC1-MENU-02`) |
| BF1943 | 4 | all | all | |
| Onslaught | 4 | 4 | 4, after `sync-cache` | |

## Live result

**Verified live**: each level was started once through the dev autostart (`[dev] level` / `start_type`), followed in
the host log to the in-level marker, then screenshotted and captured in RenderDoc about 75 s in. See
[../how-to/start-a-level-directly.md](../how-to/start-a-level-directly.md).

| Era | Levels run | Loads | Screen at about 75 to 90 s |
|---|---|---|---|
| BFBC2 MP | 41 | 41 | SELECT SPAWN POINT in each mode's layout (Conquest, Rush, Squad Rush, Squad Deathmatch) |
| BFBC2 SP | 13 | 13 | game world on 7; black on SP_005, SP_007, SP_008, SP_01, SP_02, SP_03, in the match with no crash (probably the intro movie or a fade) |
| Vietnam | 20 | 20 | SELECT SPAWN POINT |
| BFBC1 MP | 8 | 8 | in-game menu (ENTER BATTLE) |
| BFBC1 SP | 7 | 0 | crash in the load (null+0x24 read at 0x58FA09 or 0x5AC4DD); fixed since by `BC1-FIX-06`, not rerun here |
| BF1943 | 4 | 4 | CHOOSE KIT / AUTO-SPAWN; the no-spawn fault is fixed since by `BF43-FIX-03`; the loading screen named the donor level, and its text is still open (`BF43-UI-01`) |
| Onslaught | 4 | 4 | SELECT SPAWN POINT (US ARMY) |

Not yet run live: spawning, and walking the menu pages themselves. The host sends keys only to a focused game, so the
menu paths rest on the static model above until `MENU-09` finishes.

## Open work

- `MENU-09`: every path proven live with RenderDoc captures.
- `BC1-MENU-02`: BFBC1's empty PREVIOUS MISSIONS list.
- `BC1-FIX-04`: BFBC1 Monastery Day2, Ignition Day1 and quick match stay on kit selection.
- `BF43-UI-01`: BF1943 loading-screen text.
- `ONS-PORT-01`: the Onslaught rows' mode key.

## See also

- [../explanation/engine/bundles-and-registration.md](../explanation/engine/bundles-and-registration.md): how
  registration works.
- [../explanation/eras/bfbc2.md](../explanation/eras/bfbc2.md), [../explanation/eras/onslaught.md](../explanation/eras/onslaught.md).
- `crates/opfor-host/src/console_menu.rs`, `crates/opfor-host/src/eras/onslaught_hud.rs`.
