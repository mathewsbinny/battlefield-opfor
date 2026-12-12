---
title: Run the game-data tests
type: how-to
audience: developer
status: current
owner: ci
last-reviewed: 2026-12-12
---
# Run the game-data tests

Use this to run the tests that read a real install or real game files. `cargo test` and CI never run them; they are
marked `#[ignore = "game: <what it reads>"]` and listed as ignored.

## Before you start
- A passing build ([build and test](../tutorials/build-and-test.md)).
- A battlefield-opfor checkout with an install in it (`engine/`, `modules/`). This page calls it `<root>`.

## Steps
1. Point the tier at the install. In PowerShell, from the repository root:

   ```powershell
   $env:BFO_ROOT = '<root>'
   ```

2. List which tests will be skipped:

   ```powershell
   pwsh tools/game_tier.ps1 -List
   ```

   Each test that reads one particular file also needs its own variable, named in its ignore reason (for example
   `OPFOR_BFBC2_MENU` for a stock `mainmenu-00.fbrb`, `OPFOR_ICONS_STOCK`, `OPFOR_CONSOLE_MENU_BFBC1`). A test whose
   variable is unset is printed as `SKIPPED <test> (set <variable>)`.
3. Set the variables of the tests you want, then run the tier:

   ```powershell
   pwsh tools/game_tier.ps1
   ```

   It runs `cargo test --locked --workspace -- --ignored --exact`, minus the skipped tests.

## Check that it worked
The run ends with `test result: ok` for every test binary. Inside the tier a missing input fails its test with the
variable to set (`opfor_vfs::game_tier`): no test passes without reading its data.

## Add a data-dependent test
1. Mark it `#[ignore = "game: <what it reads>"]`.
2. Read its inputs through `opfor_vfs::game_tier::{root, path, var}`.
3. If it reads a variable of its own, add its full test path and the variable to the `$inputs` table in
   `tools/game_tier.ps1`.

## If something goes wrong
| Symptom | Cause | Fix |
|---|---|---|
| `set BFO_ROOT to a battlefield-opfor checkout with its install` | `BFO_ROOT` is unset or not a folder | set it as in step 1 |
| a test fails naming a variable | the variable is set but its file is missing, or it is unset for a test not in `$inputs` | point the variable at the file, or add the test to `$inputs` |
