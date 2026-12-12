---
title: 0015. A full uninstall restores the folder as it was before the install
type: decision
audience: developer
status: accepted
owner: setup
last-reviewed: 2026-12-12
decided: 2026-12-11
---
# 0015. A full uninstall restores the folder as it was before the install

## Context
Setup writes every ported file through the `xenolith-ledger` store, under one owner per era, so an era's uninstall
removes what that era added. The core steps did not: staging the engine, the cache bootstrap, the input maps, the hub
and the BFBC2 menus wrote outside the ledger, and the engine itself writes logs, flags and work files. An
`--era all` uninstall therefore left files behind, and it could not tell a file the player had before Setup ran from
one Setup made. On 2026-12-11 the user ruled that a full uninstall must return the install folder to its state before
the install, with an option to keep the player's settings and saves.

## Decision
`opfor-cli uninstall --era all` (or `install --uninstall --era all`) leaves the install folder exactly as it was
before Setup first ran in it. It rests on three parts, in `crates/opfor-cli/src/install_restore.rs`:

- **Ledger ownership.** Every file the installer writes has an owner in the ledger. An era's ported content belongs to
  `opfor:<era>` (`opfor:vietnam`, `opfor:bfbc1`, `opfor:bf1943`, `opfor:bf1943plus`, `opfor:onslaught`). A core step
  that writes outside the ledger records what it wrote under its own owner, `opfor:core:<step>` (`stage-engine`,
  `bootstrap-cache`, `input-maps`, `build-hub`, `bfbc2-menus`, `sync-cache`). A file no owner held is adopted with the
  bytes it had before the install; a file another owner already held is restated on top, and its prior stays.
- **The pre-install record.** The first install run writes `ledger\pre-install.tsv` (format `opfor-preinstall/1`)
  before any step writes. It lists the folders and files under the folders the installer and the engine write
  (`engine`, `cache`, `modules`, `work`, `user`), each file with its bytes (pre-images in
  `ledger\pre-install\<sha256>.bin`), and the settings files of `config\` with their bytes or as absent.
- **The full uninstall.** Every file the ledger holds goes back to what was there before its first owner (removed
  when nothing was). Everything under the swept folders that the record does not list is removed, the listed files
  get their recorded bytes back, the settings files too, new folders go, and `ledger\` itself is removed last.

`--keep-settings` (only with `--era all`) leaves the player's settings and saves exactly as they are: the five
settings files of `config\` (`opfor.ini`, `display.ini`, `maps.ini`, `launch.ini`, `opfor_console_aimer.ini`) and
everything under `user\` except its logs. An era's own uninstall never touches settings, so `--keep-settings` with
any other `--era` is an error.

## Consequences
- Nothing outside the install folder is touched: the player's BFBC2 install is never written (see
  [0001](0001-bfo-builds-its-own-install-from-the-players-files.md)), and the per-era game settings under
  `Documents\Battlefield OPFOR\<era>` (the default `[paths] userdata`) stay.
- A new core step that writes outside the ledger must be added to the step capture (`capture_spec`), or a full
  uninstall leaves its files behind.
- An install made before the pre-install record existed is a legacy install: what it left under the swept folders is
  treated as the installer's or the game's, so a full uninstall removes it.
- Players: [repair or uninstall](../user/how-to/repair-or-uninstall.md).

## Alternatives considered
- Delete the install folder: rejected. The player may have put their own files there, and it loses saves.
- Uninstall only what the ledger holds: rejected. It leaves the core steps' and the engine's files behind.
