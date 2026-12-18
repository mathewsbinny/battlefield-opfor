---
title: Retire a host guard
type: how-to
audience: developer
status: current
owner: host
last-reviewed: 2026-12-11
---
# Retire a host guard

Use this when a converter fix has removed the cause of a level-compatibility guard in the engine host, and you want to
delete the guard. You get a smaller host that patches fewer sites in `BFBC2Game.exe`, with evidence that the guard was
no longer needed.

## Background

The engine host (`OPFOREngine.exe`, crate `opfor-host`) installs **guards** in `crates/opfor-host/src/levelfix/`:
detours at sites in the game's executable that skip a null or invalid object instead of crashing. Most exist because
ported console data was not yet converted correctly. When the converter is fixed, the guard should stop firing and go.

Each module has an `install(mode)` function that installs only the guards the running era needs:

| Module | Guards for |
|---|---|
| `levelfix/havok.rs` | Havok physics, destruction, part setup |
| `levelfix/vo.rs` | voice-over, audio mix, AI, blueprints, campaign missions |
| `levelfix/net.rs` | network objects, entity and component setup |
| `levelfix/trie.rs` | trie locking, bounds and pools |
| `levelfix/render.rs` | shader resource views, shaders, post effects, mesh LOD |
| `levelfix/ui.rs` | string compare, in-game UI, resource manager |
| `levelfix/diag.rs` | level-load guards and diagnostic probes |

The current list of active guards, their retirement buckets and the converter work each one waits for is the
[guard retirement manifest](../reference/host-patches/guard-retirement.md).

## How hit counting works

`crates/opfor-host/src/levelfix/hits.rs` counts how often each guard takes its reject path.
- A guard written in assembly calls `opfor_guard_hit` on its reject path. That call keeps every register and passes its
  return address to `note_hit`, which maps it to the guard's registered site. Every detour installed through
  `hooks::install_detour` is registered with its executable site.
- A guard written in Rust calls `note_site` with its site.
- The host writes the counts to `<install>\user\logs\opfor_host.log` at every level start and at exit. Counts are
  cumulative for the session, and only guards that hit are listed:

  ```text
  levelfix hits (exit): 2 guard(s) hit, 41 registered, 0 unmatched
  levelfix hit 0x00B85900 <site-id>: 663
  levelfix hit 0x00B85920 <site-id>: 663
  ```

  `<install>` is the bfo install folder. `<site-id>` is the site's id in the patch-site table. A guard that is
  registered but missing from the list had zero hits.

## Before you start

- The converter fix that removes the guard's cause is merged, and the affected eras were re-ported with it
  ([re-port an era](re-port-an-era.md)).
- A live test run is approved. Guards are retired only on live evidence.

## Steps

1. Run the host on every era the guard is installed for: BFBC2, Vietnam, BF1943 and BFBC1, as its `install(mode)`
   decides. Load each level that used to trigger it, and play until the point where it used to fire.
2. After each session, read the `levelfix hits (exit)` lines in `opfor_host.log`. Copy the logs you rely on; they are
   your evidence.
3. Check the guard's site against the lines. The guard is eligible only if:
   - its site has **0 hits** in every era it is installed for; and
   - the converter work of its bucket in the manifest has landed.
4. Delete the guard in its module: the detour function, its naked entry if it has one, its constants, and the
   `install_detour` call in `install(mode)`. If the function then installs nothing for an era, keep the era check
   simple rather than leaving dead branches.
5. Retire the site in the tool suite's patch-site table (`<suite>/spec/engine/patch_sites/<module>.toml`, in a suite
   branch): set its `status = "retired"` and add a `retired` line saying when, in which commit or round and why (and
   `superseded_by` when another site replaces it). Keep the record; never edit `patch_sites.rs` by hand.
   `crates/opfor-host/src/patch_sites.rs` is vendored from that table; regenerate it and commit it with the change.
   `cargo test -p opfor-host patch_sites` compares the host's constants with the vendored table, and the suite's CI
   (`bc2tools patch-sites --check --bfo`) fails when the vendored file and the table disagree.
6. Update the [guard retirement manifest](../reference/host-patches/guard-retirement.md): the module's active
   count and the guard's row.
7. Build the 32-bit host and run the checks in [Contributing](../../../CONTRIBUTING.md#checks-before-a-merge). The
   headroom check should show more room than before.

## Check that it worked

Run one session per affected era with the new host. The log's `registered` count drops by the number of guards you
removed, the level loads and plays, and no new crash record appears in `<install>\user\logs\opfor_crash.log`.

## If something goes wrong

| Symptom | Cause | Fix |
|---|---|---|
| The level crashes at the old site after the guard is gone | the cause is not fully fixed in the converter, or an era was not re-ported | put the guard back; reopen the converter work with the crash record as evidence |
| A hit line shows `?` as the id | the site is not in the vendored patch-site table | add the site to the suite's table and regenerate `patch_sites.rs` |
| `unmatched` is above 0 | a reject path called the hit counter from an entry that was not registered | register the entry through `hooks::install_detour`, or call `note_site` with the site |

## Limits

- After the table record changes, run `crates/opfor-host/tools/regen_patch_sites.ps1` (it calls the suite's
  `bc2tools patch-sites --rust`) and let `cargo test -p opfor-host patch_sites` confirm the host against it.
- The diagnostic movie probe and the render dispatch's lock-order fix are reported with the hit counts but are not
  guards. They are never retired this way.
