# Contributing to Battlefield OPFOR

This page is for developers who change battlefield-opfor (bfo). It says how to build and test, which checks a change
must pass before it merges, how branches and merges work, how to write documentation, and how releases are made.

In the commands below, `<repo>` is your clone of this repository. Commands are for PowerShell.

## Build and test

`rust-toolchain.toml` pins the toolchain (Rust 1.100.0, with the `x86_64-pc-windows-msvc` and `i686-pc-windows-msvc`
targets). rustup installs it on the first `cargo` command.

```powershell
cargo build --locked --workspace
cargo build --locked --target i686-pc-windows-msvc -p opfor-host -p opfor-bots
cargo test --locked --workspace
```

The 32-bit build produces the engine host (`OPFOREngine.exe`) and the bot library (`opfor_bots.dll`). Everything else
is 64-bit. The step-by-step version, with the expected output, is the tutorial
[build and test](docs/dev/tutorials/build-and-test.md). The crates are listed in [crates](docs/dev/reference/crates.md).

To build against a local xenolith checkout instead of the pinned git revision, follow
[build against a local xenolith checkout](docs/dev/how-to/build-against-local-xenolith.md).

## Checks before a merge

`.github/workflows/checks.yml` runs these on every push and pull request, on Windows. Run the same commands locally
before you ask for a merge.

| Check | Command | Gating |
|---|---|---|
| No committed `.cargo/config.toml` or `.cargo/config` | (file check) | yes |
| `Cargo.lock` resolves without a local patch | `cargo metadata --locked --format-version 1` and `cargo test --locked -p opfor-cli --test lockfile` | yes |
| Formatting | `cargo fmt --all --check` | reported, not yet gating |
| 64-bit workspace build | `cargo build --locked --workspace` | yes |
| 32-bit host and bots build | `cargo build --locked --target i686-pc-windows-msvc -p opfor-host -p opfor-bots` | yes |
| Host headroom below the game's image (at least 256 KB) | `cargo build --release --locked --target i686-pc-windows-msvc -p opfor-host -p opfor-bots`, then `./crates/opfor-host/tools/host_headroom.ps1 -MinBytes 262144` | yes |
| Clippy on the clippy-clean crates | `cargo clippy --locked --all-targets -p opfor-vfs -p opfor-apt -p opfor-cli -p opfor-launcher -p opfor-setup -p opfor-bots-abi -- -D warnings` | yes |
| Clippy on the host and bots (32-bit) | `cargo clippy --locked --all-targets --target i686-pc-windows-msvc -p opfor-host -p opfor-bots` | reported, not yet gating |
| Tests | `cargo test --locked --workspace` | yes |
| Documentation | `cargo run --locked -p docs-check -- --hygiene docs README.md CREDITS.md CONTRIBUTING.md CHANGELOG.md assets tools/docs-check` | yes |
| Release LGPL notices (the check `release.yml` runs, against good and bad bundles) | `./tools/release_notices.ps1 -SelfTest` | yes |

The workflow file is the source of truth: if this table and `checks.yml` disagree, `checks.yml` wins, and this table
needs a fix.

Two local rules that CI cannot see:
- `config/launch.ini` is created from `config/launch.ini.example` on a developer's checkout. It is local state: never
  commit it.
- Never commit a `Cargo.lock` written while a local xenolith patch was active. The lockfile test catches it.

## Branches and merging

- Work on a branch, never on `main`. Give it a short lower-case name, usually the task code (for example `host-03`).
- Keep commits small and focused. A move or rename is its own commit with no content change, so git's rename detection
  can carry other branches' edits into the moved file.
- Merge `main` into your branch before you ask for a merge, and run the checks again.
- Commit messages: a short summary line, a blank line, then what changed and why. The repository owner is the sole
  author of every commit: add no co-author or tool attribution lines.
- Open work is tracked as tasks in the tool suite's task registry, not in this repository.
  [docs/tasks/TASKS.md](docs/tasks/TASKS.md) is generated from that registry by `bc2tools tasks`: never edit it by hand.

## Documentation

Docs live under `docs/` and follow one standard: the Diátaxis types (tutorial, how-to, reference, explanation) plus
numbered decision records in `docs/decisions/`. Player pages go in `docs/user/`, developer pages in `docs/dev/`. Every
page starts with YAML front matter. [Write docs](docs/dev/how-to/write-docs.md) explains where a page goes, its front
matter, its name and its style.

The docs checker is the `docs-check` crate in `tools/docs-check`. Its configuration is `.docs-check.toml` at the
repository root. Run it before every docs change:

```powershell
cargo run --locked -p docs-check -- --hygiene docs README.md CREDITS.md CONTRIBUTING.md CHANGELOG.md assets tools/docs-check
```

It checks relative links and heading anchors, the hygiene rules below, front matter, file names, forbidden folders,
control characters (tabs and form feeds), and the banners of generated files. It warns when a page's `last-reviewed`
date is old. It must report 0 problems.

### What never goes in the docs

This repository is public.
- **No EA content:** no game files, no extracted strings or bytecode dumps, no decompiled code or pseudo-C. Engine
  facts as addresses and plain-language descriptions are fine; the tool suite's specification publishes the same.
- **No decompiler output:** nothing from the private decompiled databases. The suite's lookup tool (`bc2tools exedb`)
  may be used to check an address; its output is never pasted here. No decompiler auto-names (`FUN_`, `DAT_`, `LAB_`,
  `param_` and similar): the checker rejects them.
- **No personal details:** no user names, e-mail addresses, real names or absolute paths into a user profile. Refer to
  the project owner as "the user" (they / them). Write GitHub URLs with `<owner>` in place of the account name.
- **No generated binaries.** Docs are plain Markdown. Images, when needed, are PNG files under
  `docs/<audience>/images/`.

## Releases and versions

`.github/workflows/release.yml` builds the release bundle and publishes it as a GitHub Release.
- It runs on a pushed tag that starts with `v` (for example `v0.1.0`), or by hand (`workflow_dispatch`, which names the
  release `prerelease-<short commit>` unless you give a tag).
- A tag containing `-alpha`, `-beta`, `-rc` or `-pre` is published as a pre-release.
- It builds the 64-bit `OPFOR.exe`, `Setup.exe` and `opfor-cli.exe`, the 32-bit `OPFOREngine.exe` and `opfor_bots.dll`,
  and `xenolith.exe` from the exact xenolith revision pinned in `crates/opfor-cli/Cargo.toml`.
- `xenolith.exe` is built with XMA audio support, which is LGPL-2.1-or-later. It ships as a separate program, and its
  licence text is bundled under `THIRD_PARTY_LICENSES/`. The rest of bfo is MIT.
- `utility/bfbc2.exe` from the tool suite's latest release is optional. It statically links the same decoder, so it is
  bundled only when that release carries its `LGPL-2.1.txt` and `THIRD-PARTY-NOTICES.txt` and its SHA-256 matches.
- The zip's `THIRD-PARTY-NOTICES.txt` has one section per program that links the decoder: the decoder, its licence,
  the exact source URL and commit, and the relinking note. `tools/release_notices.ps1 -Stage` fails the release if a
  bundled program lacks them.

No release tag exists yet. Before you tag a release, add the release's section to [CHANGELOG.md](CHANGELOG.md): move
the "Unreleased" entries under a heading with the new version and date.
