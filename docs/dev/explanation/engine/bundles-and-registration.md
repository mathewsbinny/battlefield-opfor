---
title: Bundles and level registration
type: explanation
audience: developer
status: current
owner: engine
last-reviewed: 2026-12-11
---
# Bundles and level registration

This page explains how the engine finds a level's data in bundles, what registers a level, and how bfo's virtual file
system (VFS) serves each game's modules without changing the stock install. The step-by-step procedure is in
[register a new level](../../how-to/register-a-new-level.md).

## The problem
bfo adds levels from four games to one BFBC2 engine, and it never writes into the stock `engine/` tree. The engine
loads levels from stacks of bundles listed in two registration files. A level that is registered but missing, or
present but not registered, crashes the game. One game's registrations must also not leak into another game.

## How it works

### Partitions, bundles and stacks
- A partition is one `.dbx`; a bundle (`.fbrb`) is an archive of partitions (`<suite>/spec/formats/fbrb.md`,
  FBRB-*).
- A level loads a stack of bundles. The first copy of a partition wins, and the `Package` copy beats the `Dist` copy.
  `*deleted*` markers (tombstones) hide shared data, so a level made from another must provide again what its base
  hides (`<suite>/spec/model/bundles.md`, PART-*, BNDL-*, PREC-*).

### The two registration files
- **`package.mft`** (in `Dist\win32\`) lists each source bundle with its target stack: the level's own bundles plus
  its overlay, `mp_common`, `sp_common` or `nam_common`, and the voice-over bundle. Its signature is not checked.
- **`bundleManifest`** is a flat list of the `Dist` bundles, one line per bundle.
- **The level description** goes into the startup bundle (`Package\async\startup-00.fbrb`). Without it the game
  crashes during load at state 13.
- The server checksums every registered level on both load paths. A registered bundle that is missing crashes it
  (`<suite>/spec/model/registration.md`, REG-*, CSUM-*). A new level therefore needs its entries on both the server
  and the client, under new names only.
- Install order: copy the bundles first and write the registration last; on removal, remove the registration first
  (`<suite>/spec/transforms/install.md`, XINST-*).

Level folders: `Dist\win32\levels\<level>`, `Package\levels\<level>`, `Output\win32\ai\levels\<level>` (path data).

### What bfo does
The router in `crates/opfor-vfs/src/router.rs` redirects the engine's file requests:

```text
engine\Dist\win32\package.mft      -> cache\package-<era>.mft  (the active era's)
engine\Dist\win32\bundleManifest   -> cache\bundleManifest
engine\Package\async\startup-00.fbrb -> modules\<era>\async\startup-00.fbrb, else cache\startup-00.fbrb
engine\Package\<rel>               -> modules\<active era>\<rel>, then the other enabled modules
engine\Output\win32\<rel>          -> modules\<active era>\<rel>, then the other enabled modules
engine\Dist\win32\<rel>            -> modules\<era>\dist\<rel> (a module's base layer)
anything else                      -> the untouched engine\ tree
```

Era-isolated paths (menus, HUD, fonts, the startup bundle) are served from the active era's module only and never
fall through to another module.

`opfor-cli sync-cache` writes the files under `cache/`:
- `cache/package.mft` (every module) and one `cache/package-<era>.mft` per era: the stock text plus the era's own
  module and the era-neutral ones (`merge_package_mft`, `crates/opfor-vfs/src/manifest.rs`). BF1943's `ww2_common`
  stacks and BFBC1's `mp_common` stacks are therefore never registered in another era. Every line ends in CRLF, as the
  stock file's do.
- `cache/bundleManifest`: every enabled module's base-layer bundle (`modules/<era>/dist/<rel>`, served as
  `Dist\win32\<rel>`), one line each, as `<rel without -00.fbrb>`, a zero GUID and `1` (`merge_bundle_manifest`).
- the level descriptions of every installed BFBC1, BF1943 and Onslaught level in `cache/startup-00.fbrb` and the
  per-era `modules/<era>/async/startup-00.fbrb`, through `xenolith register-level` for any that are missing
  (`ensure_installed_levels_registered`, `crates/opfor-cli/src/port.rs`).
- the era tags (`MatchmakingModID`) on the console level descriptions, and no tombstones in `cache/startup-00.fbrb`,
  so the stock minimap overlay is not hidden in every era.

Two module bundles are served but not registered: a module's base layer (registered with its `Package` bundle) and
BF1943's ported menu `menu/main/mainmenu-bf1943-x360.fbrb`, served as `menu/main/mainmenu-00.fbrb`
(`is_registered_bundle`).

## Design choices
- **The stock install stays stock.** Modules and `cache/` hold everything bfo adds; `engine/` is never written. A
  repair or an uninstall only has to rebuild `cache/`.
- **One manifest per era.** Per-era files stop one game's stacks from loading in another, at the cost of rebuilding
  each file whenever a module changes. `sync-cache` does that on every install, repair and era toggle.
- **Base layer plus patch.** A level built the way DICE builds levels (a base bundle plus a patch bundle) keeps its
  base under `modules/<era>/dist/`, so `engine\Dist\win32` stays stock.

## Limits
- The registration is rebuilt by `sync-cache`. A bundle copied into `modules/` by hand is not registered until it
  runs.
- The router matches paths, not contents: a module file with a stock name always wins over the stock copy for that
  era.

## See also
- [Register a new level](../../how-to/register-a-new-level.md).
- Spec: `<suite>/spec/model/bundles.md`, `<suite>/spec/model/registration.md`, `<suite>/spec/formats/fbrb.md`,
  `<suite>/spec/engine/streaming.md` (STRM-*), `<suite>/spec/transforms/install.md`.
- Code: `crates/opfor-vfs/src/router.rs`, `crates/opfor-vfs/src/manifest.rs`, `crates/opfor-cli/src/main.rs`
  (`sync-cache`).
- [Level reachability](../../reference/level-reachability.md).
