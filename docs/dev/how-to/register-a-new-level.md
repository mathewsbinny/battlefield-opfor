---
title: Register a new level
type: how-to
audience: developer
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Register a new level

Use this when you add a level to a bfo module, for example a ported console level or a map exported from the
suite's editor. At the end the level is registered for its game only, and the engine loads it without a checksum
crash.

The background is in [bundles and level registration](../explanation/engine/bundles-and-registration.md).

## Before you start
- A bfo install folder, called `<install>` below, with Setup's core steps done (`engine/` staged, `cache/` built).
- The level's bundles, already in the PC format, under a name no stock or other module level uses.
- The game (era) the level belongs to: `bfbc2`, `vietnam`, `bf1943`, `bf1943plus` or `bfbc1`. The module folder is
  `<install>\modules\<era>`.
- Close the game and the hub (`OPFOR.exe`) first.

## Steps
1. Copy the level's bundles into the module, at the same relative paths the engine uses under `engine\`:
   - `Package\levels\<level>\...` goes to `modules\<era>\levels\<level>\...`;
   - a `Dist` base bundle (`Dist\win32\levels\<level>\...`) goes to `modules\<era>\dist\levels\<level>\...`;
   - path data (`Output\win32\ai\levels\<level>\...`) goes to `modules\<era>\ai\levels\<level>\...`.

   Copy the bundles before any registration exists. A registered bundle that is missing crashes the server's level
   checksum.
2. Make sure the level description (`Levels/<level>_description`) exists. For BFBC1, BF1943 and Onslaught levels,
   `sync-cache` adds a missing one through `xenolith register-level`. For a level from another source, register its
   description in the startup bundle with the tool that built the level.
3. Rebuild the registration files from a PowerShell window in `<install>`:

   ```powershell
   .\utility\opfor-cli.exe sync-cache
   ```

   It writes `cache\package.mft`, `cache\package-<era>.mft`, `cache\bundleManifest` and the startup bundles, and
   prints one line per file, for example:

   ```text
   Merged cache/package.mft: 412 stock sources + 96 module sources.
   cache/bundleManifest: registered 2 module base-layer bundle(s).
   startup-00.fbrb: registered 1 missing level description(s).
   ```

4. If the level should appear in the hub's map list, add a section for it to `config\maps.ini`: `name=` is the
   label, and every other key is a game mode whose value is the level path (`Levels/<level>`).

## Check that it worked
- `cache\package-<era>.mft` has a `BundleSource` block for each of the level's `Package` bundles, and the other
  eras' `package-<other>.mft` files do not.
- Every `Dist` base bundle has a line in `cache\bundleManifest`.
- The level starts from the hub, or directly with the developer trigger ([start a level directly](start-a-level-directly.md)).
  The host log (`<install>\user\logs\opfor_host.log`) shows the level load without a checksum fault.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| The game crashes during load at session state 13 | the level description is not in the startup bundle | register the description (step 2), then run `sync-cache` again |
| The server crashes on its level checksum | a registered bundle is missing, or a bundle was registered under a name another level uses | check the copied paths (step 1); rename the level's bundles to unique names |
| The level loads in the wrong game, or another game's data appears in it | the bundles are in the wrong module folder | move them to `modules\<era>` and run `sync-cache` |
| The level is missing from the hub | no `config\maps.ini` section | add one (step 4) |

## See also
- [Bundles and level registration](../explanation/engine/bundles-and-registration.md).
- [Level reachability](../reference/level-reachability.md): which levels each game's menus can start.
- Spec: `<suite>/spec/model/registration.md` (REG-*, CSUM-*), `<suite>/spec/transforms/install.md` (XINST-*).
