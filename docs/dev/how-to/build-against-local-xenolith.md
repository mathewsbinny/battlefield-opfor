---
title: Build against a local xenolith checkout
type: how-to
audience: developer
status: current
owner: setup
last-reviewed: 2026-12-11
---
# Build against a local xenolith checkout

Use this when you change xenolith and want to try the change in bfo before it is published. You get a bfo build that
uses your local xenolith crates, without committing anything that would break a clean clone.

## Before you start

- A working bfo build ([build and test](../tutorials/build-and-test.md)).
- A xenolith checkout beside your bfo clone. `<repo>` is your bfo clone; `<xenolith>` is the xenolith checkout. The
  example below assumes `<xenolith>` is `../xenolith` relative to `<repo>`.

## How the dependency is pinned

`opfor-cli` uses three xenolith crates: `x360-containers`, `x360-frostbite` and `xenolith-ledger`.
`crates/opfor-cli/Cargo.toml` takes them from xenolith's git repository at one fixed `rev`. The committed `Cargo.lock`
resolves them from that git source, so a clean clone builds with `cargo build --locked`.

`opfor-bots` pins its nemesis and causeway crates the same way (`crates/opfor-bots/Cargo.toml`), and the same patch
technique works for them, but the lockfile test checks only the xenolith crates.

A local override goes in `.cargo/config.toml`. That file is in `.gitignore`, and CI fails if one is ever committed.

## Steps

1. Create `<repo>/.cargo/config.toml` with a patch for the xenolith git URL. Copy the URL exactly as it appears in
   `crates/opfor-cli/Cargo.toml`:

   ```toml
   [patch."https://github.com/<owner>/xenolith.git"]
   x360-containers = { path = "../xenolith/platform/x360-containers" }
   x360-frostbite = { path = "../xenolith/engines/frostbite" }
   xenolith-ledger = { path = "../xenolith/platform/xenolith-ledger" }
   ```

2. Build and test as usual, without `--locked`:

   ```powershell
   cargo build --workspace
   cargo test --workspace
   ```

   Cargo now builds the three crates from `<xenolith>`. It also rewrites `Cargo.lock` with path entries: the `x360-*`
   and `xenolith-ledger` packages lose their `source = "git+..."` line.

3. When you are done, undo the patch before you commit anything:
   1. Delete or rename `.cargo/config.toml`. Check that no parent folder of `<repo>` has a `.cargo/config.toml` either.
   2. Restore the lock:

      ```powershell
      git checkout Cargo.lock
      ```

## Check that it worked

With the patch removed, both of these must succeed:

```powershell
cargo metadata --locked --format-version 1 > $null
cargo test --locked -p opfor-cli --test lockfile
```

The lockfile test (`crates/opfor-cli/tests/lockfile.rs`) fails on a lock written with the patch. While a patch is
active, the test checks the committed lock (`git show HEAD:Cargo.lock`) instead of the working copy, so a plain
`cargo test` also catches a patched lock that was committed. CI runs both commands.

## Take a xenolith change for good

1. Push the change to xenolith's public remote first. bfo can only pin a revision that a clean clone can fetch.
2. Without the patch, set the new `rev` on all three crates in `crates/opfor-cli/Cargo.toml`. They must share one
   revision.
3. Update the lock:

   ```powershell
   cargo update -p x360-containers -p x360-frostbite -p xenolith-ledger
   ```

4. Run the checks in [Contributing](../../../CONTRIBUTING.md#checks-before-a-merge). The release workflow builds
   `xenolith.exe` from the same pinned revision, so the bump also changes what a release ships.

## If something goes wrong

| Symptom | Cause | Fix |
|---|---|---|
| `cargo build --locked` fails with "the lock file needs to be updated" | the lock was written with the patch on | remove the patch, then `git checkout Cargo.lock` |
| The lockfile test fails | an `x360-*` package in the lock has no git source, or the three `rev` values differ | remove the patch and restore the lock; give all three crates one `rev`; never commit a patched lock |
| CI fails at "No local xenolith patch" | `.cargo/config.toml` was committed | remove it from the commit (`git rm --cached .cargo/config.toml`) |
| Cargo ignores the patch | the URL in `[patch."..."]` differs from the one in `crates/opfor-cli/Cargo.toml` | copy the URL exactly |
