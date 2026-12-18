---
title: Re-port an era into an existing install
type: how-to
audience: developer
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Re-port an era into an existing install

Use this after a xenolith or `opfor-cli` change that alters how a console era is ported (BFBC1, BF1943, Onslaught).
It re-runs only that era's install steps on an install you already have, and leaves the other eras, the manifests and
the menus alone.

Placeholders on this page:
- `<install>`: the bfo install folder (the one with `OPFOR.exe`, `engine/` and `modules/`).
- `<bfbc2>`: the player's PC BFBC2 install folder. It is only read, never changed.
- `<iso>`: the BFBC1 Xbox 360 disc image.
- `<pkg>`: the BF1943 Xbox Live Arcade package.

## Before you start

- A finished install at `<install>`.
- A `xenolith.exe` built from the revision pinned in `crates/opfor-cli/Cargo.toml`, with the features the release uses:

  ```powershell
  cargo build --release --locked -p xenolith --no-default-features --features frostbite,xma
  ```

  Run that in a xenolith checkout at the pinned revision.
- An `opfor-cli.exe` from the same bfo commit as the rest of the install.
- Free memory: the BFBC1 streaming-sounds step needs about 5 GB, because xenolith builds a bundle of about 3.2 GB in
  memory.

## Steps

1. Close the hub and the game.
2. Copy the new `xenolith.exe` and `opfor-cli.exe` into `<install>\utility\`.
3. Preview the plan. Open PowerShell in `<install>` and run:

   ```powershell
   .\utility\opfor-cli.exe install --only bfbc1,bf1943 --bfbc2 <bfbc2> --bfbc1-iso <iso> --bf1943-xbla <pkg> --dry-run
   ```

   It prints one line per step with its era and what it will do (`RUN`, `SKIP (cached)`, `OPT-OUT`,
   `SKIP (no source)`). Nothing is written.
4. Run the same command without `--dry-run`:

   ```powershell
   .\utility\opfor-cli.exe install --only bfbc1,bf1943 --bfbc2 <bfbc2> --bfbc1-iso <iso> --bf1943-xbla <pkg>
   ```

   Each step prints `[n/total] <step-id> ...` as it starts. Give `--opfor <install>` if you run it from another folder.

### What `--only` runs

`--only` takes a comma-separated list of eras: `vietnam`, `bfbc1`, `bf1943`, `bf1943plus`, `onslaught`. It runs:
- every step of the listed eras;
- from the shared (core) steps, only `preflight`, `gm3-data`, `console-movies` and `sync-cache`;
- `mp-navmeshes` too when `bfbc1` is listed, to re-wire BFBC1's multiplayer navigation data.

Every other step is reported as `OPT-OUT`. For Onslaught, pass its source folder with `--onslaught-dir <folder>`.

`console-movies` checks every installed console module, but with `--only` it refuses only the listed eras' movies. A
module the run left alone that still has undrawable movies gets a `[console-movies:WARN]` line naming the repair to run
(`install --only <era> --repair`); the run goes on.

### What re-runs

Each step's input hash (kept in `ledger/step-cache.json`) includes the fingerprints of `utility\xenolith.exe` and of the
running `opfor-cli.exe`. A new build of either tool therefore re-runs every planned step; an unchanged tool lets a step
with unchanged inputs be skipped as `SKIP (cached)`.

### BFBC1 levels: the per-level cache

`port-bfbc1` (run by the `bfbc1-port` step, or by hand) keeps its own cache, `ledger\level-cache.json` (round ISK-2):
- Each level's parts (`terrain`, `vo`, and the group of level-00, the ui bundles, loader/ingame and its description in
  `cache\startup-00.fbrb`) and the streaming bundle are keyed on the **content** of their inputs (the disc entries,
  BFBC2's files, the Havok template, the registered description, the shader donors) and on the **stage versions** of
  what writes them: xenolith's from `xenolith contract`, opfor-cli's own from `level_cache::OWN_STAGES`. No path or
  file time is part of a key, so copying or moving the install keeps the cache.
- A xenolith without stage versions (older than ISK-1a), a dirty xenolith build, or an opfor-cli built from changed
  sources is keyed on its executable's SHA-256 instead: such a build re-ports everything, a clean merged build only
  what its stage bumps touch.
- When only level-00's `port-fbrb` inputs changed, `port-fbrb` runs and its output hash decides: unchanged, the dedup,
  shader and loader steps are skipped (early cutoff).
- A part is skipped only if every file it installed still has the SHA-256 recorded at the end of the last port or
  install, so a hand edit or a restored backup re-ports that level.
- The log has a `[timing]` line for each part that ran, and `cached` for each part skipped.
- To force a re-port: `--rebuild bfbc1` (every level) or `--rebuild bfbc1:<level>,<level>` (`streaming` names the
  streaming bundle), on `port-bfbc1` or `install`; `--repair` forces every level; `OPFOR_NO_STEP_CACHE=1` turns every
  skip off.
- A change to one of opfor-cli's own stages bumps its version in `OWN_STAGES`, or records that it changes no output:
  `OPFOR_UPDATE_STAGE_LOCK=1 cargo test -p opfor-cli own_stage_sources` writes a `no-output-change` line into
  `crates/opfor-cli/tests/data/own_stage_sources.lock`. The test fails on a source change with neither.

### BF1943 levels

- The first shader build of a level keeps the installed `level-00.fbrb` beside it as `level-00.fbrb.ww2base`. Every
  later shader build starts from that copy, so switching `ww2_weapon_shaders` back to `donor` restores the donor
  shaders.
- A fresh BF1943 install assembles its WW2-built bundles (the levels' rebuild bases, `ww2_common`, the on-demand awards)
  from the recipes in `assets/bf1943/recipes`. Each entry comes from the stock BFBC2 folder, the XBLA port, or the made
  store `work/bf1943/made`, and is checked by SHA-1.
- Some made entries still have no Rust producer. If the made store lacks them, `port-bf1943` stops after the XBLA port
  and names the missing producers. Fill the store from an earlier install with
  `opfor-cli bf1943-recipe made --install <install>\modules\bf1943 --out <install>\work\bf1943\made`, then run again.

## Check that it worked

- The run ends without an error, and the `console-movies` step passes.
- `.\utility\opfor-cli.exe install --status` lists the files each era owns.
- Start the hub and load one level of each re-ported era.

## Approximate times

Measured on a development PC with 15 GB of memory:

| Work | Time |
|---|---|
| BFBC1, per level | about 4.6 minutes (all 15 levels: about 70 minutes) |
| BFBC1's era steps | about 13 minutes |
| BFBC1 streaming sounds | 2 to 3 minutes |
| BF1943 re-import | about 17 minutes (level shaders: about 3 minutes per level) |

## If something goes wrong

| Symptom | Cause | Fix |
|---|---|---|
| `console-movies` refuses the install | a console movie's static text cannot be drawn by the game; the movie was converted by a xenolith older than the fix | list the movies with `.\utility\opfor-cli.exe stext-check`, then re-port their era with the pinned xenolith. Never patch the output |
| `--only: unknown era` | a name outside the list above | use `vietnam`, `bfbc1`, `bf1943`, `bf1943plus` or `onslaught` |
| `port-bf1943` stops naming missing producers | the made store lacks entries that no Rust producer makes yet | fill the made store from an earlier install (see "BF1943 levels") |
| The streaming-sounds step fails with an out-of-memory error | under about 5 GB free | close other programs and run again |

## See also

- [Command-line reference](../reference/cli.md): every `opfor-cli` command and option.
- [Build against a local xenolith checkout](build-against-local-xenolith.md).
