---
title: Build and test battlefield-opfor
type: tutorial
audience: developer
status: current
owner: docs
last-reviewed: 2026-12-11
---
# Build and test battlefield-opfor

In this tutorial you go from a fresh clone to a full build and a passing test run, the same checks CI runs. It takes
about 30 to 60 minutes the first time, most of it compiling. At the end you have the 64-bit programs, the 32-bit
engine host and bot library, a passing headroom check, a passing test run and a clean docs check.

## What you need

- Windows 10 or 11, 64-bit, with several GB of free disk space for the `target/` build folder.
- Git.
- rustup (from rustup.rs). You don't need to install a Rust version yourself: rustup reads `rust-toolchain.toml`.
- The Visual Studio Build Tools with the "Desktop development with C++" workload. Rust's `msvc` targets use its linker.
- PowerShell 7 (`pwsh`) for the headroom script. Windows PowerShell 5.1 also runs it.
- No game files. Nothing in this tutorial needs BFBC2 or any console game.

`<repo>` below is the folder you clone into. Run every command from `<repo>` in PowerShell.

## 1. Clone the repository

```powershell
git clone https://github.com/<owner>/battlefield-opfor.git <repo>
cd <repo>
```

`<owner>` is the GitHub account that hosts the repository.

## 2. Install the pinned toolchain

`rust-toolchain.toml` pins Rust 1.100.0 with the `rustfmt` and `clippy` components and two targets:
`x86_64-pc-windows-msvc` (the hub, Setup and `opfor-cli`) and `i686-pc-windows-msvc` (the engine host and the bot
library, which run inside the 32-bit game). The first `cargo` command installs all of it:

```powershell
cargo --version
```

You should see:

```text
info: syncing channel updates for '1.100.0-x86_64-pc-windows-msvc'
...
cargo 1.100.0 (...)
```

## 3. Build the 64-bit workspace

```powershell
cargo build --locked --workspace
```

`--locked` makes cargo use the committed `Cargo.lock` as it is. The first build also fetches the pinned xenolith crates
from git. It ends with:

```text
   Compiling opfor-cli v0.1.0 (<repo>\crates\opfor-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4m 12s
```

The programs are in `target/debug/`: `OPFOR.exe` (the hub), `Setup.exe` and `opfor-cli.exe`.

## 4. Build the 32-bit engine host and bot library

The engine host (`OPFOREngine.exe`, crate `opfor-host`) loads the 32-bit `BFBC2Game.exe` into its own process, so it is
32-bit too. The bot code (`opfor_bots.dll`, crate `opfor-bots`) loads into the same process.

```powershell
cargo build --release --locked --target i686-pc-windows-msvc -p opfor-host -p opfor-bots
```

Build the release profile here: the headroom check in the next step reads the release build, and the debug host is
too large to run. The files are in `target/i686-pc-windows-msvc/release/`.

## 5. Check the host's headroom

The host's code and data must end below address `0x00400000`, where the game's image is mapped. The script reads the
link map the build wrote next to the exe and checks that at least 256 KB are left.

```powershell
pwsh crates/opfor-host/tools/host_headroom.ps1 -MinBytes 262144
```

You should see one line like this, and exit code 0:

```text
host image (statics) ends at 0x003B1000; headroom below 0x00400000: 323,584 bytes (316 KB); minimum 262,144 bytes
```

Your address and byte count will differ. If the headroom is under the minimum, the script fails: the host grew too
large, and code must move out of it (usually into `opfor-bots`).

## 6. Run the tests

```powershell
cargo test --locked --workspace
```

This runs every crate's unit and integration tests on the 64-bit target. It includes the lockfile test, which fails if
`Cargo.lock` was written with a local xenolith patch. It ends with a summary per test binary:

```text
test result: ok. 412 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 3.21s
```

The counts differ from build to build. Tests marked ignored need game data, which you don't have here. That is
expected.

## 7. Run clippy

```powershell
cargo clippy --locked --all-targets -p opfor-vfs -p opfor-apt -p opfor-cli -p opfor-launcher -p opfor-setup -p opfor-bots-abi -- -D warnings
cargo clippy --locked --all-targets --target i686-pc-windows-msvc -p opfor-host -p opfor-bots -- -D warnings
```

Every crate is clippy-clean, and CI fails on any warning. `opfor-host` and `opfor-bots` are checked as 32-bit code,
as they ship. Where a lint is allowed, an `#[allow(..., reason = "...")]` says why.

## 8. Check the docs

```powershell
cargo run --locked -p docs-check -- --hygiene docs README.md CREDITS.md CONTRIBUTING.md CHANGELOG.md assets tools/docs-check
```

The checker reads `.docs-check.toml` at the repository root. It must report 0 problems. Warnings, such as a page whose
review date is old, do not fail the run.

## What you built

You built every program bfo ships, from the same lock file CI uses. You checked the host image's size limit, ran the
tests and checked the docs. These are the checks a change must pass before it merges.

## Next steps

- [Contributing](../../../CONTRIBUTING.md): the full list of checks, branches and merging.
- [Crates](../reference/crates.md): what each crate is and what it builds.
- [Build against a local xenolith checkout](../how-to/build-against-local-xenolith.md): try xenolith changes before
  they are published.
