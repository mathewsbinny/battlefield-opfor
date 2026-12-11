---
title: Eras and game modes
type: explanation
audience: developer
status: current
owner: host
last-reviewed: 2026-12-11
---
# Eras and game modes

This page explains how the BFBC2 engine tells games ("eras") and game modes apart, and how bfo's host extends the
engine's two eras to the four engine modes and five playable eras it runs. Read it before you add a mode, an era or
a site that reads the era.

## The problem
The engine knows two eras, BFBC2 and Vietnam, and five game-mode ids. bfo runs BFBC2, Vietnam, BFBC1 and BF1943 on
it, and later BF1943+. Each game needs its own menus, HUD, tips, icons and career, and no game's data may load in
another. The engine reads the era at dozens of code sites, so the host must give each site an answer for every era.

## How it works

### Game modes
- DICE ships 10 `GameModeData` partitions with 5 mode ids: `conquest`, `rush` (Gold Rush), `squadrush`, `tdm`
  (Squad Deathmatch) and `singleplayer`, plus 4 matchmaking query ids. Vietnam reuses BFBC2's ids
  (`<suite>/spec/engine/gamemodes.md`, GMD-*).
- The executable compares the mode id with five literals at 26 sites. A mode-kind object tells Squad Deathmatch,
  Squad Rush and "the rest" apart.
- The query id decides the stats category; the menu catalogue is keyed by mode id; the persistence template is SP or
  MP only.
- **A new mode is data:** a cloned mode partition with a stock query id. A new mode id needs code only for its own
  HUD and loading behaviour.
- Console Onslaught is Conquest-style flag capture with the mode id `onslaught`; the host makes the UI's "conquest"
  check also accept "onslaught" (`<suite>/spec/engine/onslaught.md`, ONS-*).

### The engine's era value
- The engine holds one era value in the UI manager (the current one at +0xC8C8C, the requested one at +0xC8C90).
  DICE's code knows two values: 0 BFBC2 and 1 Vietnam.
- The era follows the loaded level's `MatchmakingModID` tag, read by the tag parser at 0x8FF330. There is no profile
  setting for it.
- The setter at 0x75FCB0 stores the era, posts presence, reloads the menu configuration and sends `gameModChange`.
  Switching to Vietnam passes a sign-in gate.
- DICE's main_nav movie already has frames for four eras (`BFBC2`, `BFBC2Nam`, `BFBC2Beach`, `BFBC2143`).
- The field is a plain dword and no array is indexed by it. Only two sites use an 8-bit bound, so up to 125 eras fit
  (ERA-N-4).

### The native-era table
The host gives each engine mode its own era value (`<suite>/spec/engine/eras.md`, ERA-NAT-*, ERA-SITE-*, ERA-UI-*;
`<suite>/spec/engine/eras_n.md`, ERA-N-*):

| Value | Engine mode | Level tag | Main-menu label |
|---|---|---|---|
| 0 | BFBC2 | `BC2` | `BFBC2` |
| 1 | Vietnam | `VIETNAM` | `BFBC2Nam` |
| 2 | BF1943 | `PACIFIC` | `BFBC2143` |
| 3 | BFBC1 | `BC1` (the older `BFBC1` is also read) | `BFBC2Beach` |

- `crates/opfor-host/src/era_table.rs` installs the patch set at start: the setter's sign-in gate is skipped for eras
  2 and 3 (a cave at 0x75FCC0), the setter's labels come from the table, and the menu configuration (0x75AEA7), HUD
  configuration (0x7584A8) and tips sites read the active era's row. Every patch checks the original bytes first.
- Vietnam's ten licence and ownership ranges stay byte for byte (ERA-LIC-2). Eras 2 and 3 have no entitlement gate.
- The host's parser detour (`detour_parse_game_mod`, `crates/opfor-host/src/hooks.rs`) reads each level's own tag
  and hands the engine that era. A level with no tag, or the stock `BC2` tag, loaded in a BF1943 or BFBC1 session
  keeps the session's era, because the console games run some stock data.
- `[bf1943] engine_mode = 1` in `config/opfor.ini` makes BF1943 levels load on engine mode 1 (Vietnam's) instead of
  2. It is a fallback for diagnosis only.

### Playable eras
A playable era is what Setup installs, the hub lists and the career is kept under (`EraId`,
`crates/opfor-vfs/src/modes.rs`). Each runs on one engine mode:

| Era id | Shown as | Engine mode | Module | Career folder |
|---|---|---|---|---|
| `bfbc2` | Battlefield: Bad Company 2 | 0 | `modules/bfbc2` | `user/` |
| `vietnam` | BFBC2: Vietnam | 1 | `modules/vietnam` | `user/` |
| `bf1943` | Battlefield 1943 | 2 | `modules/bf1943` | `user/bf1943` |
| `bf1943plus` | Battlefield 1943+ | 2 | `modules/bf1943plus`, an overlay on `modules/bf1943` | `user/bf1943plus` |
| `bfbc1` | Battlefield: Bad Company | 3 | `modules/bfbc1` | `user/bfbc1` |

- **BF1943 Vanilla** (`bf1943`) is BF1943 as shipped: its own three kits and weapon values. It is the BF1943 of v1.
- **BF1943+** (`bf1943plus`) is a later era on the same engine mode: four kits a side and BFBC2-convention weapon
  values. Its module holds only the bundles it changes; the router reads every other bundle from Vanilla's. Setup's
  `bf1943plus-overlay` step builds it. Open work is tracked as `BF43-ERA-02`.

## Design choices
- **Native era values, not a shared mode.** Earlier builds ran BF1943 and BFBC1 under Vietnam's value and redirected
  its asset names. A value per engine mode gives each game its own menu, HUD and tips without touching Vietnam's
  licence code.
- **A host-owned table.** One row per era (tag, label, resources, tracker page, policy) feeds every patched site, so
  a further era is mostly data (ERA-N-*).
- **Overlay eras.** BF1943+ shares Vanilla's unchanged bundles instead of copying them, which saves disk space and
  keeps one source of truth for BF1943's data.

## Limits
- Online matchmaking only knows `BC2` and `VIETNAM`; the other tags are offline only.
- A tag of another length than the stock 3 or 7 bytes needs a code cave in the tag builders.
- BF1943+ is not part of v1 (`BF43-ERA-02`).

## See also
- Spec: `<suite>/spec/engine/gamemodes.md`, `<suite>/spec/engine/eras.md`, `<suite>/spec/engine/eras_n.md`,
  `<suite>/spec/engine/levels.md` (LVL-*), `<suite>/spec/engine/onslaught.md`.
- Code: `crates/opfor-host/src/era_table.rs`, `crates/opfor-host/src/hooks.rs`, `crates/opfor-vfs/src/modes.rs`.
- Games: [BFBC2](../eras/bfbc2.md), [Vietnam](../eras/vietnam.md), [BFBC1](../../../eras/bfbc1.md),
  [BF1943](../../../eras/bf1943-pacific-war.md), [Onslaught](../eras/onslaught.md).
