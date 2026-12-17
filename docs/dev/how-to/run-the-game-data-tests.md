---
title: Run the game-data tests
type: how-to
audience: developer
status: current
owner: ci
last-reviewed: 2026-12-16
---
# Run the game-data tests

Use this to run the tests that read a real install or real game files. `cargo test` and CI never run them; they are
marked `#[ignore = "game: <what it reads>"]` and listed as ignored.

## Before you start
- A passing build ([build and test](../tutorials/build-and-test.md)).
- The data the tests read. Each input has a default, so on a machine that has the data no variable is needed:

| Input | Variable | Default |
|---|---|---|
| the install | `BFO_ROOT` | the checkout you run from, when it holds an install (`engine/`, `modules/`) |
| the stock BFBC2 folder | `OPFOR_BFBC2_DIR` | the installer's default, `<system drive>\Games\Battlefield Bad Company 2` |
| the suite's data root | `BFBC2_DATA` | the `_data` folder above the checkout, as the bfbc2-tool-suite's data registry finds it |
| a test's own file | named in its ignore reason, for example `OPFOR_BFBC2_MENU` | a file of the install, the stock game or the data root, named in the test's comment |

A variable you set must name something that exists, or its test fails.

## Steps
1. If the data is not where the defaults look, set the variables. In PowerShell, from the repository root:

   ```powershell
   $env:BFO_ROOT = '<a battlefield-opfor checkout with its install>'
   ```

2. Run the tier:

   ```powershell
   pwsh tools/game_tier.ps1
   ```

   It runs `cargo test --locked --workspace -- --ignored --show-output`. `-List` lists the tests instead.

## Check that it worked
The run ends with `test result: ok` for every test binary. Each test prints the file it read
(`game tier: <variable> unset, reading <file>`). A test whose data is nowhere prints
`game tier: SKIPPED: <why>` and passes. To prove that nothing was skipped, run `pwsh tools/game_tier.ps1 -Strict`:
a skip then fails its test.

## Add a data-dependent test
1. Mark it `#[ignore = "game: <what it reads>"]`.
2. Read its inputs through `opfor_vfs::game_tier`: `input` / `inputs` with defaults from `in_root`, `in_stock` or
   `in_data`, and return when they give `None` (they printed the skip). `root` and `path` are for tests that need
   the install and fail without it.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| `game tier: SKIPPED: <variable> is unset and none of its defaults exists` | the data is not where the defaults look | set the variable to the file |
| `set BFO_ROOT to a battlefield-opfor checkout with its install` | a test that needs the install found none | set `BFO_ROOT` as in step 1 |
| a test fails naming a variable | the variable is set but its file is missing | point the variable at the file |
