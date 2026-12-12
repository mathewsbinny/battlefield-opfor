---
title: Crates
type: reference
audience: developer
status: current
owner: docs
last-reviewed: 2026-12-11
---
# Crates

This page lists every crate in the battlefield-opfor workspace: its target, what it builds and what it does. The values
come from each crate's `Cargo.toml` and its crate documentation (`src/lib.rs` or `src/main.rs`); the workspace members
are listed in the root `Cargo.toml`.

## Programs and libraries

| Crate | Path | Target | Builds | What it does |
|---|---|---|---|---|
| `opfor-launcher` | `crates/opfor-launcher` | 64-bit | `OPFOR.exe` | The hub: one window with a tile per game, the per-game menus, and the launch of the engine host with `config/launch.ini`. |
| `opfor-setup` | `crates/opfor-setup` | 64-bit | `Setup.exe` | The installer GUI. Builds `opfor-cli install` command lines (install, repair, per-game uninstall) and runs them; reads the player's BFBC2 install without changing it. |
| `opfor-cli` | `crates/opfor-cli` | 64-bit | `opfor-cli.exe` | The command-line tool behind Setup: staging the stock BFBC2 runtime, porting the console games through `xenolith.exe`, menu and UI fixes, navigation data and bot layers, cache and manifest upkeep. See [command-line reference](cli.md). |
| `opfor-host` | `crates/opfor-host` | 32-bit (`i686-pc-windows-msvc`) | `OPFOREngine.exe` | The engine host. Maps `BFBC2Game.exe` (build 795745) into its own process below its image, routes file access per game, and installs the per-game patches and guards (`src/levelfix/`), input, menus, persistence and the offline network guard. |
| `opfor-bots` | `crates/opfor-bots` | 32-bit (`i686-pc-windows-msvc`) | `opfor_bots.dll` (`cdylib`) | The bot code, loaded into the host's process: the nemesis bridge, causeway navigation and events, the legacy Kynogon route graph, squads, seats, the roster and the `[dev]` AI runtime hooks. It lives outside the host so the host's image stays below `0x00400000`. |
| `opfor-bots-abi` | `crates/opfor-bots-abi` | 32-bit and 64-bit (shipped inside the 32-bit host and DLL) | library | The boundary between `opfor-host` and `opfor-bots`: the types and entry points both sides share. |
| `opfor-vfs` | `crates/opfor-vfs` | 32-bit and 64-bit | library | The shared core with no external dependencies: the per-game file router, the game-mode table, module manifest discovery, the `package.mft` and bundle-manifest merge, config reading, input maps, and the `opfor-cli` option table (`cli_spec`) that Setup also checks. |
| `opfor-apt` | `crates/opfor-apt` | 64-bit | library | Reader and writer for EA's APT menu archives (`BIGF` `.apt`, `.const`, `.geo`), the Xbox 360 big-endian to PC little-endian conversion, menu patch files, and the hub's layout and chrome generator. Used by `opfor-cli`. |

## Tools

| Crate | Path | Target | Builds | What it does |
|---|---|---|---|---|
| `docs-check` | `tools/docs-check` | 64-bit | `docs-check.exe` | The docs checker: links and anchors, hygiene, front matter, file names, forbidden folders, control characters, generated-file banners. Configured by `.docs-check.toml`. See [write docs](../how-to/write-docs.md). |

## External crates pinned by git

| Used by | Crates | Pinned in |
|---|---|---|
| `opfor-cli` | xenolith: `x360-containers`, `x360-frostbite`, `xenolith-ledger` | `crates/opfor-cli/Cargo.toml` (one `rev` for all three) |
| `opfor-bots` | nemesis: `nemesis-proto`, `nemesis-core`, `nemesis-nav`, `nemesis-ai` | `crates/opfor-bots/Cargo.toml` |
| `opfor-bots` | causeway: `causeway-format`, `causeway-runtime`, `causeway-steer`, `causeway-nemesis`, `causeway-build` | `crates/opfor-bots/Cargo.toml` |

`opfor-launcher` and `opfor-setup` draw their windows with `eframe`. `opfor-vfs`, `opfor-apt` and `opfor-bots-abi` have
no external dependencies.

## See also

- [Build and test](../tutorials/build-and-test.md): the commands that build each target.
- [Build against a local xenolith checkout](../how-to/build-against-local-xenolith.md).
