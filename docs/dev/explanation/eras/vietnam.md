---
title: BFBC2 Vietnam (era 1)
type: explanation
audience: developer
status: current
owner: eras
last-reviewed: 2026-12-11
---

# BFBC2 Vietnam (era 1)

Vietnam is DICE's own BFBC2 DLC, era 1 in the engine. bfo plays it offline from the player's install, as an opt-in
module. It shares BFBC2's executable, user-data folder and menu patches.

## Content

- 5 multiplayer maps (`levels/nam_*`).
- The `nam` licence weapons, Vietnam's own HUD config, icons, tips and menu config (`nam_*` assets), and its announcer
  voice-over.
- The data is a module, `modules/vietnam/`, staged by Setup from the player's install. `opfor-cli vietnam-toggle
  --enable|--disable` writes the era's mode manifest and refreshes the merged `cache/package.mft`
  (`crates/opfor-cli/src/setup_bootstrap.rs`).

## How the era switch works

The engine's era setter (0x75FCC0) normally asks for an EA sign-in before it switches to Vietnam. The host replaces
that gate with a cave (ERA-NAT-4, `<suite>/spec/engine/eras.md`; `crates/opfor-host/src/era_table.rs`):

| Era | Gate behaviour |
|---|---|
| 0 (BFBC2) | DICE's path, unchanged. |
| 1 (Vietnam) | Switches when the player is signed in or when the host's Vietnam flag is set. The flag defaults to whether the Vietnam module is present. |
| 2 and above | Switches at once, no sign-in. |

Vietnam's ownership checks are kept byte for byte: no host patch may overlap the 10 kept ranges, the redeem pop-up
(0x75FE32) and `playerHasLicenseToNam` included (ERA-LIC-2). The era value itself is not a licence gate (ERA-LIC-1).

**Verified live**: a Vantage Point round (`NAM_MP_002CQ`) started through the dev trigger deploys with the Vietnam
kit, shows Vietnam branding in the game menu, returns to the Vietnam main menu and exits cleanly.

## Open work

- `NAV-VIETNAM-01`: causeway bakes for every Vietnam level, so bots leave spawn. The stock `.hpd` is a placeholder with
  13 nodes.
- `NAM-BOT-01`: Nemesis bots on every Vietnam map, and the maps restored to playability.
- `TOOL-04`: `nam_mp_002cq` is prepared without weather.
- `HOST-08`, `MENU-10`, `MENU-12`: pad deploy, pad focus navigation and the console menu set, shared with BFBC2.
- `REL-02`: licensing fixes, held until the end.

## See also

- [bfbc2.md](bfbc2.md): the base era.
- [../engine/eras-and-game-modes.md](../engine/eras-and-game-modes.md): how eras are switched.
- `<suite>/spec/engine/eras.md` (ERA-LIC-1, ERA-LIC-2, ERA-NAT-4).
