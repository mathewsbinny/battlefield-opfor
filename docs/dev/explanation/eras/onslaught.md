---
title: Onslaught (a mode in the BFBC2 era)
type: explanation
audience: developer
status: current
owner: eras
last-reviewed: 2026-12-11
---

# Onslaught (a mode in the BFBC2 era)

Onslaught is BFBC2's Xbox 360 co-op mode: a squad takes a chain of flags against waves of AI. It never shipped on the
PC. bfo ports it from the player's own Xbox DLC file onto the matching PC multiplayer maps, and plays it in the BFBC2
era. This page explains the mode and how the port works.

## The mode

| Level | PC map |
|---|---|
| `ONS_MP_002` | Valparaiso (MP_002) |
| `ONS_MP_004` | Isla Inocentes (MP_004) |
| `ONS_MP_005` | Atacama (MP_005) |
| `ONS_MP_008` | Nelson Bay (MP_008) |

- Each level holds infantry and vehicle path data (ONS-LVL-1, `<suite>/spec/engine/onslaught.md`).
- Onslaught has no M-COMs. It is 4 to 5 capture points taken in turn under one mission entity, with a spawn-point
  manager (ONS-MODE-1). The mode id is `onslaught`; only the UI reads the name.
- Waves are spawners switched on by events (ONS-WAVE-1).
- On the PC a round ends only when the last flag is taken. The console's whole-squad-dead loss uses console-only
  fields that the port strips (ONS-END-1).

## How the port works

`opfor-cli port-onslaught --source <dir|stfs> --bfbc2 <dir>` runs as Setup's `onslaught-port` step
(`crates/opfor-cli/src/port.rs`, `crates/opfor-cli/src/install.rs`):

1. It reads an extracted Xbox `levels/` folder or the raw STFS DLC package, which it extracts read-only into
   `work/onslaught/extracted/`.
2. It seeds each level's base bundles (`terrain-00`, `ingame-00`, `loader-00`, `level-00`) under
   `modules/onslaught/levels/ons_mp_00N/` from the stock PC `Dist/win32/levels/mp_00N/`, converted by
   `xenolith port-fbrb`.
3. `xenolith port-onslaught` runs the console port and translates the Dx9, Dx10 and Dx11 shader databases and the
   Mark V boat.
4. It stages the DLC's Kynapse path data into `modules/onslaught/ai/levels/ons_mp_*/{infantry,vehicle}/pathdata.hpd`.

The console port has 14 stages, and their order matters (XCONS-STG-1, `<suite>/spec/transforms/console.md`): the
level from the console level and the PC map; Linux server gameplay; the Onslaught mode; the `mp2_common` load set;
vehicles; console soldiers and kits; shader databases; the Mark V; PC input for console seats; missing PC partitions;
cull-tree places; the loading video; the HUD; the Mark V's HUD icon. Three stages exist because unconverted data
crashed the PC game: console vehicles, console action maps, and signs with no PC vertex layout.

The port rebuilds on the Linux dedicated server's level, because the PC client's maps lack the static-group physics
parts the AI set-up looks up (ONS-PORT-4). An Onslaught level also needs its `package.mft` blocks, `bundleManifest`
lines and its description in `async/startup-00`, or the load crashes (ONS-REG-1).

## The host

- **Stopwatch.** Console Onslaught times each run, but the PC executable never sends the HUD's timer events. The host
  sends `coopRoundTime` and `coopOldBestRoundTime` while the mode id is `onslaught`, stops the clock when the local
  player's stats commit, and keeps personal bests in `user/onslaught_times.ini`
  (`crates/opfor-host/src/eras/onslaught_hud.rs`).
- **Front end.** The PC main menu stays. The Offline Matches panel lists one Onslaught record per installed map, and
  its JOIN GAME starts the level as an offline match (`crates/opfor-host/src/server_browser.rs`).

## Limits

- The console port drops DICE's night lamps, Nelson Bay's moon, the lighthouse effect and the night ambience of the
  sound areas, because their resources are console-only (ONS-PORT-3). A faithful port must convert them instead.
- The DLC is required. A PC-only edition from recipes is `ONS-PORT-06`.

## Open work

- `ONS-PORT-01`: Onslaught for the player from their own files: generated recipes on the PC levels, plus the Xbox-only
  parts when the DLC file is present.
- `SETUP-05`: Setup's Onslaught flow: detect what the player has, check the PC build, apply the recipes, port the DLC
  parts, label the edition.
- `ONS-PORT-03`: personal bests and profile flags wired to the port's own best-time UI.
- `ONS-PORT-02`: the port's hand-made state turned into data, with any hand edit recorded as a rule.
- `ONS-PORT-06`: a PC-assets edition without the DLC.
- `NAV-07`: path data for DICE's stock enemies from causeway, for the edition without the DLC.
- `ONS-BOT-01`: friendly bots to fill the co-op squad.
- `BOT-12`: bots in every mode, Onslaught co-op included.
- `HOST-09`: rerun the virtual-pad live plans, Onslaught included.
- `ONS-MENU-01` (on hold): the original Xbox front end, with the host answering `startPeerHostedGame`.

## See also

- [bfbc2.md](bfbc2.md): the era Onslaught runs in.
- `<suite>/spec/engine/onslaught.md` (ONS-*), `<suite>/spec/transforms/console.md` (XCONS-*).
