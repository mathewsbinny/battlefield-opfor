---
title: Architecture
type: explanation
audience: developer
status: current
owner: host
last-reviewed: 2026-12-12
applies-to: BFBC2Game.exe 795745
---
# Architecture

This page explains how battlefield-opfor (bfo) is put together: the programs it builds, how a match starts, how the
engine host runs BFBC2's engine, and why it is built this way. Read it before you change a crate boundary, the install
layout or the host's loader.

## The problem
bfo runs five games (BFBC2, Vietnam, BFBC1, BF1943 and Onslaught) on one engine: the BFBC2 PC executable,
`BFBC2Game.exe` build 795745 (Frostbite 1.5). BFBC1 (2008) and BF1943 (2009) are Xbox 360 games on earlier Frostbite
versions. Their data shares the engine's lineage: the same reflection classes for almost every type, the same APT
menu runtime, the same 147-bone skeleton. So converted console data can run on the PC engine, as long as something
routes each game's files, fixes what the engine lacks, and keeps the games apart.

That something cannot change the player's BFBC2 install, cannot ship EA's files, and cannot go online.

## How it works

### The programs
| Program | Crate | Bits | Role |
|---|---|---|---|
| `Setup.exe` | `opfor-setup` | 64 | the installer GUI; builds and runs `opfor-cli install` command lines |
| `opfor-cli.exe` | `opfor-cli` | 64 | the install steps: stage the BFBC2 runtime, port the console games, write manifests and caches |
| `xenolith.exe` | (xenolith repository) | 64 | the Xbox 360 to PC conversion kit, run by `opfor-cli` as a separate process |
| `OPFOR.exe` | `opfor-launcher` | 64 | the hub: a tile per game, settings, profile; writes `config/launch.ini` and starts the engine host |
| `OPFOREngine.exe` | `opfor-host` | 32 | the engine host: maps `BFBC2Game.exe` into its own process and runs it |
| `opfor_bots.dll` | `opfor-bots` | 32 | the bot code, loaded by the engine host from its own folder |

Two libraries are shared: `opfor-vfs` (the per-game file router, the mode table, the manifest merge, config reading;
no external dependencies, so it builds for both targets) and `opfor-bots-abi` (the boundary between the host and the
bot DLL). `opfor-apt` reads and writes the engine's APT menu files. [Crates](../reference/crates.md) lists them all.

### The install
```text
<install>/
  Setup.exe  OPFOR.exe  OPFOREngine.exe
  utility/      opfor-cli.exe, xenolith.exe
  config/       opfor.ini, display.ini, maps.ini, launch.ini (written by the hub)
  engine/       the staged BFBC2 runtime: frostbite.bin (the game's exe, unmodified), Dist/, Output/, Package/
  modules/<era>/  each game's converted or separated files (bfbc1, bf1943, vietnam, onslaught, hub, ...)
  cache/        the merged package.mft, bundleManifest, startup and overlay bundles
  ledger/       the install ledger, the step cache, pre-install.tsv
  user/         profile, stats, logs
```

Setup copies what the engine needs from the player's BFBC2 folder into `engine/` and never writes to that folder. Every
file an install step writes is recorded in the ledger (`xenolith-ledger`), with the bytes it replaced, so a repair or
uninstall can put each file back. The game's own settings and key bindings go to
`<documents>/Battlefield OPFOR/<game>`, through the host's user-data redirect (`crates/opfor-host/src/userdata.rs`).

### Starting a match
```text
OPFOR.exe --writes--> config/launch.ini (game, mode, level, profile)
    |
    +--starts--> OPFOREngine.exe
                   1. loads opfor_bots.dll
                   2. reads launch.ini, sets up logging and the file router
                   3. maps engine/frostbite.bin at 0x00400000 and resolves its imports, with bfo's overrides
                   4. installs the patches for the chosen game
                   5. jumps to the game's entry point
```

### The engine host
`BFBC2Game.exe` has no relocations, so it runs only at its fixed base, 0x00400000. It has no SafeSEH table, nine bytes
of static TLS and no TLS callbacks, and it links the CRT dynamically (`MSVCR80`). That makes it a clean target for
manual mapping. The host (`crates/opfor-host/src/pe_loader.rs`) reserves the game's range, copies its sections in,
fills its import table and sets each section's protection, all before the game runs one instruction.

The host links at `/BASE:0x00100000` with `/FIXED`, `/DYNAMICBASE:NO`, `/LARGEADDRESSAWARE` and `/SAFESEH:NO`
(`crates/opfor-host/build.rs`). Its code and statics sit below 0x00400000; a BSS arena covers the game's range. The
room left below the game's image is checked by `crates/opfor-host/tools/host_headroom.ps1` in CI. The bot code lives
in `opfor_bots.dll` (preferred base 0x10000000) so the host stays small.

The import overrides are where bfo takes control:
- file calls go through the `opfor-vfs` router, which serves each game's files from `modules/<era>/` and `cache/`
  in front of `engine/`;
- network calls go through the offline network guard (`net_guard.rs`), which keeps every socket on the loopback
  address ([offline network](engine/offline-network.md#the-network-guard));
- window creation gets bfo's icon and title;
- the user-data lookups go to the per-game folders.

After the imports, the host patches engine code: era menus, input and aim assist, persistence, the start queue, and
the level-fix guards that keep converted data from crashing the engine. Every patched address is listed in
[host patches](../reference/host-patches/README.md).

### The retired proxy
Before the host mapped the game itself, an injected `dinput8.dll` proxy (the `opfor-dll` crate) did this work from
inside stock `BFBC2Game.exe`. It is retired and gone from the workspace. The host now loads `DINPUT8` only from the
system folder (`pe_loader::loads_from_system32`), and Setup deletes a deployed proxy when, and only when, it is bfo's
own build (`crates/opfor-cli/src/engine_stage.rs`).

## Design choices
- **Map the game, don't inject into it.** A proxy DLL only reacts after the game owns startup, its window and its
  boot order, so every change fights the game's timing. Mapping the exe gives bfo the process from the first
  instruction, and keeps the renderer, physics, destruction and audio untouched.
- **No recompilation.** Rewriting or relinking the 19 MB exe is years of work; mapping it keeps every known address
  valid.
- **32-bit host, 64-bit tools.** The game is 32-bit code, so its host must be too. Everything that converts data runs
  in 64-bit programs with no memory ceiling.
- **Per-game modules over shared files.** Each game's files sit in their own module and the router serves them by
  game, so games never overwrite each other and a game can be removed alone.
- **xenolith as a separate process.** Its XMA2 decoder is LGPL; running it as its own program keeps bfo MIT
  ([decision 0011](../../decisions/0011-mit-licence-with-an-lgpl-process-boundary.md)).

See also [decision 0001](../../decisions/0001-bfo-builds-its-own-install-from-the-players-files.md) and
[decision 0005](../../decisions/0005-the-hub-may-go-online-the-engine-stays-offline.md).

## Limits
- The engine is the PC build only: a console feature the PC engine lacks needs a host patch or stays missing.
- The host's image must fit below 0x00400000; code that grows it moves to `opfor_bots.dll`.

## See also
- [Repositories](repositories.md)
- [The BFBC2 engine](engine/README.md)
- [Build and test](../tutorials/build-and-test.md)
