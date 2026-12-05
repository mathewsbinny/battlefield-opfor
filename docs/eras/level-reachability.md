# Level reachability: every level from each era's own menus (MENU-09)

**Status:** static pass done 2026-12-04 (round MENU-09). The live pass with RenderDoc evidence is below, or marked
"not run" if it is still waiting for the live slot. The matrix (era x level x mode x menu path: listed / loads /
spawns, with evidence paths) is the round's `results.json`. This page is the summary.

## How a level gets into a menu
A level is reachable only if all three of these hold:
1. **Installed:** the VFS serves its `levels/<lvl>/level-00.fbrb`. The router looks in the active era's module, then
   the era-neutral modules (`hub`, `onslaught`, `stockmp`), then `engine\Package`. A level's `Dist` half comes from
   `modules/<id>/dist/` or `engine\Dist\win32`.
2. **Registered:**
   - The era's served `cache/package-<era>.mft` has a `BundleSource game:levels/<lvl>/level-00.fbrb`.
   - Every non-common `BundleTarget game:<rel>` of that source is listed in `cache/bundleManifest`. DICE's stock
     file lists exactly the `Dist` bundles; the commons are not in it.
   - The served startup bundle has `Levels/<LVL>_description`. That bundle is `modules/<era>/async/startup-00.fbrb`
     or `cache/startup-00.fbrb`, and it feeds the engine catalogue and the level lookup.
   - A level that is listed but not registered crashes or hangs in the load.
3. **Listed:** some menu path offers it. The lists come from these places:

| Era | Menu path | List source |
|---|---|---|
| BFBC2, Vietnam | Offline / Ad-Hoc server list | `config/maps.ini` rows of the era (`server_browser.rs` `fill_server_list`; campaign rows left out) |
| BFBC2, Vietnam | Offline Matches panel | the engine catalogue (startup descriptions) for map + mode; JOIN GAME is hosted locally (`panel_join_level`) |
| BFBC2, Vietnam, BFBC1, BF1943 | Play Now / quick match | a random MP level of the era (`panel_levels`; Onslaught excluded) |
| BFBC2 | Campaign | DICE's native pages (`sp_newgame`, `sp_my_campaign`), driven by the save; `SP_xxx_B` halves by in-level transition |
| BFBC1 | PREFERRED MAP, server list, join / host | `console_lists.rs` `mapList` / `serverList`, built from the era's `maps.ini` rows (MENU-09); a row index starts that row |
| BFBC1 | NEW CAMPAIGN / RESUME / PREVIOUS MISSIONS | `newSP` -> SP_01; `continueSP` -> the save; the replay list is empty (BC1-MENU-02) |
| BF1943 | PLAY NOW, PLAY AIR SUPERIORITY, CREATE PRIVATE MATCH | quick match; `startCoralSea`; console `mapList` (4 rows) |
| Onslaught (BFBC2 era) | server list, Offline Matches ONSLAUGHT records, host-fed Onslaught page | the `Onslaught=` rows of `maps.ini` whose level is installed |

The game modes in `maps.ini` were checked against each level's own description, read from its `gamemodes/<x>`
reference. DICE's internal names are `goldrush` = Rush, `teamdeathmatch` = Squad Deathmatch, and Vietnam's `nam*`
modes. All 73 MP rows of BFBC2, Vietnam, BFBC1 and BF1943 match (Coral Sea's description names both
`airsuperiority` and `conquest`). The Onslaught stand-ins' descriptions are Rush (Conquest on ONS_MP_005).

## Result (static, 2026-12-04)
| Era | Installed | Listed in a menu | Registered | Notes |
|---|---|---|---|---|
| BFBC2 | 41 MP + 13 SP | all | all | 4 `_B` mission halves are reached by in-level transition |
| Vietnam | 20 | all | all | |
| BFBC1 | 8 Gold Rush + 7 SP | all (after MENU-09) | all | SP_02 to SP_08 only by campaign progression until BC1-MENU-02; spawn blocker BC1-FIX-04 on some maps |
| BF1943 | 4 | all | all | spawn blocker BF43-FIX-03 |
| Onslaught | 4 + 1 | 4 | 4 after `sync-cache` with MENU-09 | ONS_MP_005GR: not a faithful level, stand-in only, left out of the menus (ONS-PORT-05) |

### Gaps fixed by MENU-09 (branch `menu-09`)
- **BFBC1 PREFERRED MAP and server list** offered 4 of the 8 Gold Rush maps (DICE's fixture rows). `load_maps_ini` was
  never called, and it parsed keys that `maps.ini` does not have. The console lists are now built from the era's
  `maps.ini` rows (`console_lists::map_rows_from_matches`).
- **BFBC1 join / host by row index** (`hostMultiplayer`, `joinMultiplayer`, `joinSession` with a number or nothing)
  always started Beachhead Day1. They now start the selected row of the list page.
- **BFBC1 server browser** listed the 7 campaign missions as multiplayer rows. Campaign rows are left out.
- **Onslaught bases not in `bundleManifest`:** since FIX7b, `package.mft` stacks each Onslaught level on its base with
  `BundleTarget game:levels/ons_*/...`, but the engine's `Dist` bundle list (`cache/bundleManifest`) did not name
  them. `opfor-cli sync-cache` now adds every module base-layer bundle (`opfor_vfs::merge_bundle_manifest`).

### Open, with owners
- BFBC1 PREVIOUS MISSIONS list empty: **BC1-MENU-02**.
- ONS_MP_005GR (the community mod's own level) is not listed and not registered, on purpose. The Onslaught rows
  carry mode key RUSH, but ONS_MP_005's description is Conquest. Both: **ONS-PORT-05**. Faithful port: **ONS-PORT-01**.
- BF1943 no spawn: **BF43-FIX-03**. BFBC1 stuck on kit selection: **BC1-FIX-04**.
- ONS_MP_005GR is still in the merged `package.mft`, because the Onslaught module ships its bundles. Since this
  change, `sync-cache` also names its 3 base bundles in `bundleManifest`, by the same generic rule. It has no
  `maps.ini` row, so no menu offers it. Whether to drop it from the module: **ONS-PORT-05**.

## Result (live, 2026-12-04, worktree build of `menu-09`)
Each level was started once through the dev autostart (`[dev] level` / `start_type`) in a worktree live root. The
host log was followed to the in-level marker, then a screenshot and a RenderDoc capture were taken about 75 s in.
There were 98 sessions; the evidence is in round MENU-09's `sessions/` and `results.json`.

| Era | Levels run | Loads | Screen at about 75 to 90 s |
|---|---|---|---|
| BFBC2 MP | 41 | 41 | SELECT SPAWN POINT in each mode's layout (Conquest, Rush, Squad Rush, SQDM) |
| BFBC2 SP | 13 | 13 | game world on 7; black on SP_005, SP_007, SP_008, SP_01, SP_02, SP_03 (in match, no crash; the captures still draw 490 to 1215 calls; probably the intro movie or a fade, which no key could skip) |
| Vietnam | 20 | 20 | SELECT SPAWN POINT |
| BFBC1 MP | 8 | 8 | in-game menu (ENTER BATTLE) |
| BFBC1 SP | 7 | 0 | **crash in the load**: a null+0x24 read at eip `0x58FA09` (SP_01, 02, 03, 07) or `0x5AC4DD` (SP_05, 06, 08). It also happens without RenderDoc. Proposed: a dedicated crash round. |
| BF1943 | 4 | 4 | CHOOSE KIT / AUTO-SPAWN. The loading screen names the donor level ("PORT VALDEZ"), and Coral Sea shows "Missing GM tag: airsuperiority" (proposed: BF43-LOADSCREEN) |
| Onslaught | 4 | 4 | SELECT SPAWN POINT (US ARMY), after `sync-cache` added the base bundles |

Not tested live: spawning (`spawns` is null) and walking the menu pages. A Windows Firewall prompt for the
worktree's `OPFOREngine.exe` held input focus for the whole run; answering it was left to the user. The host only
sends keys to a focused game, so the menu paths rest on the static model above. The captures were triggered
through RenderDoc's target control, which needs no focus.

## Reproduce
`_rounds/menu-09/scripts/static_scan.py <bfo root> static.json` (read-only, about 40 s), then `build_results.py`.
Live (needs `LIVE.lock`): `setup_live.sh up`, `mkplans.py`, `batch.sh <deadline epoch>`, `setup_live.sh down`,
then `rdrun.sh`, `collect_live.py . visual.json` and `build_results.py`.

## Sources
- Round MENU-09's `results.json` and `static.json`.
- `crates/opfor-host/src/server_browser.rs`, `console_lists.rs`, `console_menu.rs`, `eras/onslaught_hud.rs`.
- `crates/opfor-vfs/src/router.rs`, `manifest.rs`.
- Rounds VR4 (2026-12-03), USER-01-prep (BFBC1 menu tree) and FIX7b.
