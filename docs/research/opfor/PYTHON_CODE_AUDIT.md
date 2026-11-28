# OPFOR Python code audit: WW2, opforcore, Onslaught, scripts (2026-11-09)

> Origin: project-opfor-bfbc2 `research/PYTHON_CODE_AUDIT.md`, last changed in commit b2a7228 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** superseded as a to-do list: C1 - C3, H1 - H7 and M1 - M17 were fixed in project-opfor-bfbc2's
> stage05/install-safety merge (39970b9, 2026-11-09) and its follow-ups (M11 - M17, M21 - M23 and the lows to
> 79edbeb). The Python it audits is being retired: OPFOR's pipeline moved to the suite's Rust in rounds OR0 - OR15
> (2026-11-21 to 2026-11-27), OR13 and PX1 are **issued**, and the install ledger is the suite's `bc2_gamefs::ledger`
> (OR15). Kept as the dated record of what each hazard was.

This audit was read-only. Snippets and fixtures are in the session scratchpad `codeaudit_py\` (core\t1.py, core\t2.py, ww2a\, ww2b\, ons\). Hazards H1–H8 from PACIFIC_BOUNDARY_AUDIT.md and the WW2_*_AUDIT findings are not repeated here.

**CONFIRMED** means reproduced or read with certainty. **LIKELY** means found by reading.

opforcore has no callers yet, so its defects are latent until wake_install migrates to it.

## Critical

### C1. Re-running `import_onslaught.bat` mixes Napisal's bundles into the console-ported levels (LIKELY)

**Where:** `import_onslaught.bat:29-46`.

**What happens:**
- robocopy /E copies over ons_mp_002's and 004's level, terrain and Package level-00, but leaves the port's own ingame-00 and loader-00.
- `merge_startup.ps1` and `campaign_fill.ps1` then edit the mixed set.
- Every console stage's `.opfor-last` record stops matching, so their reverts are refused.

README.md:107-109 and ONSLAUGHT_PROCEDURE step 1 still tell users to re-run the import.

**Fix:** refuse a console-ported level unless `--force-napisal` is given, and update the docs.

### C2. `wake_install --apply` registers the level before its bundles exist (LIKELY)

**Where:** `wake_install.py:2345-2362`.

**What happens:**
- The order is `register()` (package.mft, bundleManifest), then `install_shared()`, then `set_ini`, then the copy into `Package\levels\wake_island_s`.
- If FbrbTool errors, `patch_bundle` exits, or the game holds a bundle, the level is left registered with bundles that don't exist. That is the startup checksum crash.

**Also wrong:**
- `verify()` only appends "FAILED" to the report, and `main()` returns 0.
- `:2332` uses a bare `next()` (StopIteration if the description is missing).

**Fix:**
- Build and pack first, copy the bundles, patch the shared bundles, and register last.
- Exit 1 when verify fails.
- Use `next(..., None)`.

### C3. Shared game files are overwritten in place, and a truncated file can replace the good backup (LIKELY)

**Where:** `wake_install.py:2151, 2160, 2273, 2308, 2355, 2359`; `menu_install.py:640, 645`.

**What happens:**
- Ctrl+C, a crash or an antivirus lock can truncate startup-00, overlay-00 or mainmenu-00.
- After that, `--revert` refuses and `--apply` fails.
- For package.mft, bundleManifest and opfor.ini, a re-run's `take_backup` copies the truncated file over the good `.opfor-wake-orig`.

**Fix:**
- Write to a temp file in the same folder, then `os.replace` (as opforcore's `_write_atomic` does).
- `take_backup` refuses when the sha matches neither the record nor a known state.

## High

### H1. The bf1943_* builders never clear their output, and stale files get staged (CONFIRMED)

**Where:** `bf1943_objects.py:184/190/193`, `bf1943_weapons.py:261`, `bf1943_vehicles.py:250`, bf1943_jp_bazooka.

**What happens:** 10 files from 11-06 that are no longer built are in `work\ww2\install\level\fbrb.manifest`:
- `street_objects\wallwooden_t01v01_br\*`, the object behind the earlier 0x98BD6E crash;
- `m18_lodsettings`.

`bf1943_objects.py:140` also catches every Exception per partition and still exits 0.

**Fix:** delete files the run didn't write, and exit non-zero when anything failed.

### H2. `material_grid.py:191-200` reads its material names from the install staging (CONFIRMED)

**What happens:**
- On a fresh checkout, the materials of other BFBC2 levels that Wake's data names drop out silently.
- After an apply, the grid changes, which changes the next install: a cycle.

**Fix:** derive the names from the build roots or the level's references, and fail when the source is missing.

### H3. The console port's stage 2 builds on a stale stage-1 backup (LIKELY)

**Where:** `console_linux_base.py:145, 168, 282-283`.

**What happens:** `.opfor-linux-orig` is never refreshed after `console_onslaught.install` repacks level-00. Stage-1 fixes never reach the game.

**Fix:** drop or refresh the backup after stage 1, or use it only when `is_last`.

### H4. `console_hud` always patches its first backup and drops later stages' work (LIKELY)

**Where:** `console_hud.py:84, 119-120`.

**What happens:** `strip_deleted` (stage 1) and `console_loading` (stage 12) also write ingame-00 and loader-00, so `--from 1` or `--from 12` loses their entries.

**Fix:** use `cc.source_bundle`, `take_backup` and `keep_markers`, with idempotent patches.

### H5. opforcore: an exception mid-commit leaves a half-written game copy (CONFIRMED; latent)

**Where:** `ledger.py:700-731`.

**What happens:**
- `finally` removes `.lock`.
- A retry then records the half-write as the "prior" state, so uninstall leaves an orphaned package.mft registration.

**Fix:**
- Write a journal (`txn.json`) of each target's pre-image sha and blob before writing.
- Roll back on an exception or at the next start, or refuse.
- Keep a `.dirty` marker when the body raises.

### H6. `rebuild_all.py` step order and `--from` (CONFIRMED)

**What's wrong:**
- **Early clone step:** step 5 (`wake_shaders.py --clone`, before the full run) reads `needs_ported.txt`, which only the full run writes. On a clean `work\` it raises FileNotFoundError; otherwise it uses the previous run's databases.
- **`--from`:** it matches by prefix, so it can't reach the full `wake_shaders`. An unknown step gives a bare StopIteration, and a missing value an IndexError.
- **Missing producers:** `detail_layers.py`, `weapon_icons.py`, `wake_ui.py` and `type95_icon.py` aren't in STEPS. `detail_layers.py`'s `layered_donors.json` feeds `--clone`.

**Fix:**
- Drop the early `--clone`.
- Accept an exact or numeric `--from`.
- Add the four producers, or list their folders as not reproduced.

### H7. `names.py:194-195` reads `pictures.json` at import, but runs before `pictures.py` (CONFIRMED)

**What happens:** on a clean tree, new weapons get their template's picture. On an existing tree, the result is one run behind.

**Fix:** run names after pictures, load the file in `config()`, and fail when it is missing or stale.

## Medium

- **M1. Checks that print a failure but exit 0** (CONFIRMED):
  - `names.py:318-320`;
  - `weapons.py:340-342`;
  - the shader dry-run `check()` in `type38.py:579/687` and `shingunto.py:224/266`.

  Fix: raise SystemExit.
- **M2. `weapons.OUT` is a module-wide output folder,** reassigned from 7 modules and never restored:
  - `melee.py:44` binds `RIFLES` at import (CONFIRMED);
  - `weapons.main()` rmtrees the current `OUT`;
  - `scopes` splits its output between two folders.

  Safe only because rebuild_all runs one process per step. Fix: pass `out` explicitly.
- **M3. `grime_refs.json`** is reused without hashing its inputs (LIKELY).
- **M4. grime can lose a texture's original:** the weathered `.res` is written before `.grime.json`, neither atomically (`grime.py:315-324`, `:432-435`) (LIKELY).
- **M5. `rg_projectiles.py:44-45` writes its firings inside its own root,** so they are bundled twice as `firings/objects/...` (CONFIRMED). Fix: use a sibling folder, or a SKIP entry.
- **M6. `wake_install.port_missing` (:665-668) leaks its `skinned_to_soldier` override** when the port raises (CONFIRMED). Fix: try/finally.
- **M7. `wake_install.register` (:2129-2151) splits package.mft on blank lines,** so a foreign block appended without a blank line is merged into Wake's and dropped (CONFIRMED). Fix: parse per `BundleSource`, as opforcore does.
- **M8. `stock_index` (:175-190) caches a failed bundle read for good** (LIKELY).
- **M9. Pickle caches are keyed without the code version:** `install_templates.pkl`, `effects_cache.pickle`. An old format crashes past the narrow except (LIKELY). Fix: add a `CACHE_VERSION`.
- **M10. `wake_level` and `material_grid` never clean their output,** and stale partitions get resolved and installed (LIKELY).
- **M11. `console_loading` keeps one shared startup-00 backup for all levels,** so one level's revert undoes the others. `os.remove` raises when the record is missing (LIKELY).
- **M12. `console_loadset.apply` edits package.mft before the bundle work** (LIKELY). Fix: write the manifest last.
- **M13. `console_shader_audit.pc_pairs` catches `BaseException`,** swallowing Ctrl-C, and caches the partial result (LIKELY).
- **M14. Unpack and XML caches keyed by path only** (LIKELY):
  - `console_deps` (which also ignores DbxEdit's return codes);
  - `apply_ai_template`;
  - `console_loadset`;
  - `console_onslaught.unpack`;
  - `console_linux_base`.
- **M15. Re-running `setup_game.bat` reverts OPFOR's game copy but keeps its `.opfor-*` markers** (LIKELY):
  - no errorlevel check on the first robocopy;
  - a trailing `\` on the source path breaks the quoting (the same applies in `import_onslaught.bat`).
- **M16. `testrun.recover_ini` restores the backup over newer hand edits** (LIKELY).
- **M17. Reverts that don't check the record:** `apply_sector_offsets`, `apply_ai_template`, and `apply_combat_squads` (which never checks) (LIKELY).
- **M18. opforcore `Ledger.base()` matches the file name case-sensitively** (CONFIRMED).
- **M19. opforcore: a corrupt ledger record crashes every operation for every owner,** and there is no `forget` path (CONFIRMED).
- **M20. opforcore: a corrupt bundle raises `zlib.error` or `struct.error` instead of `BundleError`,** so it escapes the conflict handling (CONFIRMED).
- **M21. opforcore `IniText` isn't byte-exact when the last line has no newline** (CONFIRMED).
- **M22. opforcore: a UTF-8 BOM breaks `IniText`,** and `addons._read` fails on a BOM'd addon.ini, which kills the registry (CONFIRMED). Fix: utf-8-sig.
- **M23. opforcore: an mft block with an inner blank line installs but can never be uninstalled** (CONFIRMED).
- **M24. opforcore: the lock covers only the write phase,** not the planning (LIKELY).

## Low

**opforcore:**
- `adopt` with a generator for `files` keeps the backups (CONFIRMED).
- A whitespace-only separator merges mft blocks (CONFIRMED).
- `_diff('ini')` ignores keys in the head section and removed keys.
- `norm_rel` doesn't fold Windows trailing dots and spaces.
- Unclosed `open()` calls.
- `paths._suite_paths` puts the suite first on sys.path and catches only ImportError.
- `paths.exe` turns every exception into ToolNotFound.
- addon ids and the ledger's OWNER regex disagree.
- `registration_text` stores the absolute repo folder.
- Keys that differ only in case are kept twice in addon.ini.
- `run_tests` doesn't catch SystemExit.

**WW2:**
- `wake_install --revert` doesn't re-point other tools' records.
- `set_ini` is fooled by a `[` in a comment and by `level = X` (CONFIRMED).
- A shadowed `db_names` in `build()`.
- `wake_ambience` ignores DbxEdit's return code and uses fixed `%TEMP%` names.
- `menu_install.py:503` raises a numpy error instead of its intended check.
- A hard-coded case-sensitive Shin Gunto guid in `weapons.py:91-93`.
- `zoom_like` deletes `_like` after a failed import.
- Duplicate guid-rename commands.
- `gltf.load` ignores mirrored nodes and fails on non-indexed primitives (CONFIRMED).
- Broad excepts in `type38.donor_db` and `winchester1897.shader_list`.
- `scopes.unscoped` pairs parts with `zip`.
- `kits.Refs` filters on a `'_work'` substring.
- `menu_layers.py:103` defaults to a scratchpad path.
- `menu_art.py:23` ignores `OPFOR_TOOLKIT`.

**Onslaught and scripts:**
- `campaign_fill.ps1` ignores FbrbTool's exit codes and splits only on CRLF.
- `import_onslaught.bat` checks its tools only after copying.
- `build_menus.bat` takes its "pristine" backup from the patched game.
- `make_pad_bindings.py` and `make_console_aimer.py` run `main()` at import.

## Test gaps

No ww2, onslaught, controller, testrun or menus module has tests. opforcore has 31.

**opforcore:**
- crash mid-commit rolls back or blocks;
- stale lock; lock held during planning;
- corrupt record is reported;
- record with missing keys or the wrong format;
- `base()` ignores case;
- corrupt bundle is a conflict;
- bundle changed by FbrbTool between install and uninstall;
- ini with an unterminated last line round-trips;
- ini and addon.ini with a BOM;
- mft block with a blank line is rejected;
- whitespace separators;
- empty files of every kind;
- CRLF, LF and mixed newlines;
- duplicate and case-differing keys;
- duplicate bundle entry names;
- large bundles;
- adopt with a generator;
- tree file deleted, then uninstall;
- unchanged re-apply is a no-op;
- owner names with a colon;
- paths with spaces and unicode;
- run from another cwd.

**WW2:**
- rebuild step order;
- every OURS root has a producer;
- `--from` selects exactly;
- builds remove unwritten files;
- names fails without `pictures.json`;
- material_grid doesn't depend on the install folder;
- register is idempotent;
- register keeps an adjacent foreign block;
- `set_ini` cases;
- install registers last;
- `port_missing` restores its override;
- `stock_index` isn't cached after a read error;
- melee doesn't bind at import;
- edit writes to an explicit out;
- grime crash between writes;
- grime cache invalidation;
- rifle-grenade firings not double-staged;
- gltf mirrored and non-indexed;
- guid case;
- rename commands;
- kits loadout counts;
- minimap blur.

**Onslaught, scripts and testrun:**
- import refuses a console-ported level;
- linux base ignores a stale backup;
- hud builds on the current bundle;
- per-level shared revert;
- loadset failure leaves the manifest;
- revert refused without a record;
- `recover_ini` refuses a modified file;
- setup_game handles a trailing backslash and refuses an existing copy;
- `merge_manifests.ps1` idempotent with CRLF;
- `campaign_fill.ps1` with an LF manifest;
- testrun ini cases;
- bigf and dxt5 round-trips.
