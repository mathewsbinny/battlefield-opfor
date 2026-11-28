# Onslaught: getting Napisal's maps and their bots working in OPFOR

> Origin: project-opfor-bfbc2 `ONSLAUGHT_PROCEDURE.md`, last changed in commit ec26965 2026-11-21, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** historical, for project-opfor-bfbc2's game copy. What changed since:
> - The three Napisal-level fixes this procedure describes (sector offsets, the AI template, combat squads) are Rust
>   in the suite since OR13 (`bc2_install::onslaught::{sectoroff, napisal, squads}`, the suite's `or13` branch, not
>   yet merged); OPFOR's `import_onslaught.bat` keeps the command line, the ledger and the clean-up.
> - Backups: the `*.opfor-orig` files named here were replaced by the install ledger in DF2 (2026-11-21);
>   `opforcore/migrate.py` folds old ones into it (contradiction K21, settled).
> - Nelson Bay's objective A is an Onslaught capture point, not a Rush M-COM (ONS-MODE-1; K20, settled).
> - battlefield-opfor does not run this procedure: it copies OPFOR's pre-staged Onslaught files (MV0 rank 7).
>
> Current truth: [../eras/onslaught.md](../eras/onslaught.md).

This is the procedure that took Napisal's Onslaught maps from "the AI are buggy" to bots that move, take
objectives and fire in normal play. It was worked out on **ONS_MP_002 (Valparaiso)** and confirmed on **ONS_MP_004
(Isla Inocentes)** between 2026-10-15 and 2026-10-21. Since 2026-10-21, `import_onslaught.bat` applies all of it.
The full evidence (every run, hash and dead end) is in `MP_APPLICATION_LOG.md`. This document is the short path
through it.

Napisal (BBC2 ModPack) ported the console Onslaught DLC to PC: the PC multiplayer level, plus an AI layer, plus
DICE's console path data. OPFOR imports his levels from the user's own install and builds on his work (see
`CREDITS.md`). The game mode of these levels is **Rush** (`gamemodes/goldrush`). "Onslaught" is where the AI set-up
and path data come from.

## Status per map (2026-10-21)

| Map | Sector offsets (asset, by the import) | AI template (by the import) | Played with the fixes |
|---|---|---|---|
| ONS_MP_002 Valparaiso | infantry -3,-7, vehicle -3,-7 | grunt template packed, then 148 spawners swapped | **bots move, take objectives, fire** (stage 1; 2026-10-21) |
| ONS_MP_004 Isla Inocentes | -3,-5 both | 69 spawners swapped (sp_common is loaded; 2 null templates left alone) | **bots move, advance, fire** (stage 1; 2026-10-21) |
| ONS_MP_005GR Atacama | infantry -9,-4, vehicle -9,-3 (each read from its own asset) | 84 spawners swapped (sp_common is loaded) | **bots move, advance, fire; friendly AI fight on the player's team** (stage 1; 2026-10-21) |
| ONS_MP_008 Nelson Bay (OPFOR's own console port) | its bundle carries the assets (-3,-5 / -2,-5, read correctly) | DICE's console templates already; skipped | **enemy bots fire; level faults**: objective A is not an M-COM and can't be captured, one building indestructible (2026-10-21) |

"Stage 1" means the first M-COM set only. The swap also covers the spawners that later Rush stages switch on, but
no test has reached a second stage yet (still so on 2026-10-26).

Since 2026-10-24 the imported maps can also be started from the menus: one Onslaught row per map in Ad-Hoc Matches,
and the mode ONSLAUGHT in Offline Matches (`DEVELOPMENT_NOTES.md` section 2, "Offline Server Browser").

## What was wrong: three problems, in the order they were found

1. **The levels are not registered with the engine.** Copying the folders alone is not enough: the engine needs
   each level's bundles in `package.mft` and `bundleManifest`, and its level description in the startup bundle.
   Without the description, the game crashes during load. Isla Inocentes also references stock campaign data
   that none of its own bundles carries.
2. **The path data has no sector offsets.** The path data is DICE's own console file, byte-identical to the Xbox
   360 DLC. DICE's console level bundles carry a small `Precomputed/<Kind>/SectorOffsets` asset that tells the
   runtime how the file numbers its 100 m sectors. Napisal's PC bundles do not carry it, so the runtime uses 0,0.
   On ONS_MP_002, every AI route request starting in one sector then fails, and those soldiers freeze at their
   spawn.
3. **The AI spawners have no working AI template.** All of Napisal's AI spawners use
   `objects/soldiers/templates/defaultsoldier`. That template's sensing is a placeholder: its debug text is
   "FAIL No Template", and it has combat field of view 0 and no alert range. The result is soldiers who turn to
   face you and never fire. DICE's own AI spawners use real AI templates. On ONS_MP_002 the template does not even
   resolve, because it lives in `sp_common`, which that level does not load.

## Before you start

- OPFOR's game copy, made by `setup_game.bat` (`<OPFOR>\game`). Work only on this copy, never on the base game.
- The user's own Napisal install (BBC2 ModPack v5; default `<napisal-install>`). It is only read, never
  changed.
- **Python 3** and the toolkit next to OPFOR (`<Toolkit>\bfbc2-tool-suite`: FbrbTool, DbxEdit, NavKit's path-data
  reader), or set `OPFOR_TOOLKIT`. The import stops with a message if Python is missing. The suite's Rust core is
  required since 2026-11-18 (FbrbTool's and DbxEdit's commands run in it): `python rust\build_native.py --download`
  in the suite fetches it and, since 2026-11-20, its `bin\bfbc2.exe`, which the import's bundle merges use when it
  is there (else `fbrbtool.py`).
- OPFOR ships no EA content. Every file below comes from the user's own installs, or is written by OPFOR, and
  stays in their game copy.

## Procedure

### Step 1: import

```
import_onslaught.bat ["C:\path\to\BFBC2 Napisal"] [--force-napisal]
```

Run it once, before any console port. A level that is console-ported already (`src\tools\onslaught\console_port.py`
built it: `work\onslaught\build_<level>\out\Levels\<LEVEL>.dbx` exists, or its
`game\Package\levels\<level>\level-00.fbrb.opfor-linux-orig`) is refused, and nothing is copied: Napisal's level,
terrain and level-00 bundles would replace the port's while its own ingame / loader bundles stayed, and every
console stage's `.opfor-last` record would stop matching, so none of them could be reverted. `--force-napisal`
imports it anyway; then build the console port again.

It does everything, in this order:

1. It copies Valparaiso, Isla Inocentes and Atacama into `game\`: the level bundles, the overlays
   (`Package\levels\ons_mp_*`) and the path data (`Output\win32\ai\levels\ons_mp_*`).
2. It registers them: their `package.mft` and `bundleManifest` entries (`src\tools\merge_manifests.ps1`) and
   their level descriptions in the startup bundle (`src\tools\merge_startup.ps1`). The startup step adds or
   updates the three descriptions in the current bundle and keeps everything else, including Nelson Bay's.
3. It adds, for Isla Inocentes, a small bundle of the stock `sp_005` data that level references
   (`src\tools\campaign_fill.ps1`).
4. **Sector offsets** (`src\tools\onslaught\apply_sector_offsets.py`). For each level and kind (Infantry,
   Vehicle), it writes a `PathdataSectorOffsets` asset, then appends it to the level's Dist and Package bundles as
   `Levels/<LEVEL>/Precomputed/<Kind>/SectorOffsets.dbx`. How the values are found and how the asset is written
   is under "How the fixes work".
5. **AI template** (`src\tools\onslaught\apply_ai_template.py`). For each level, it reads the bundles that the
   level loads from its own `package.mft` block, and chooses a path:
   - **`sp_common` not loaded (ONS_MP_002):** pack + swap. It packs DICE's campaign grunt template and its sensing
     and behaviour (three files from the user's own `sp_common`) into the level's bundles, then swaps the template.
   - **`sp_common` loaded (ONS_MP_004, ONS_MP_005GR):** swap only. The grunt template already resolves.
   - **No spawner on DefaultSoldier (ONS_MP_008):** skip.

   The swap sets `Template` on **every** AI spawner that uses DefaultSoldier, whether or not it is enabled at
   level start. Most disabled ones are switched on by the level's events for later Rush stages. The new value is
   `objects/soldiers/templates/spawntemplate_enemy_grunt/2eedbef1-52de-4b20-819c-e71097c15cbe`. Kits, spawn
   radius, spawn delay and every other field stay as Napisal set them.

**Keep the path data that comes with the maps.** It is DICE's console file. A NavKit build of ONS_MP_002 is
playable, but it is not at parity yet (`MP_APPLICATION_LOG.md`, "(f) run 2").

Both fix scripts record every bundle they change in the install ledger (`game\opfor\ledger`, owners
`sectoroff:<level>` and `combata:<level>`; before round DF2: `*.opfor-sectoroff-orig`, `*.opfor-combata-orig` and
`*-applied`, which `src\tools\opforcore\migrate.py` moves into the ledger). Running them again leaves a fixed bundle as it is. Running the import again
copies Napisal's originals back and applies both fixes again, with the same result byte for byte.

### Step 2: play

Start OPFOR and pick the map from the Server Browser ("Onslaught" row). No `[dev]` option is needed.

For a test run with the developer trigger and per-bot counters:

```
[debug]
probes=1
[dev]
level=Levels/ONS_MP_002
autostart=1
sector_offsets=0,0        ; leave it at 0,0 - the assets do this now
unit_counters_dump=1      ; optional: per-bot route counters in the log
```

In `game\logs\opfor.log` you should see, at level load, two lines like
`probe AI: sector offsets X value=-3` / `Z value=-7`, one per kind, read from the asset object. There should be
**no** `override ... (asset was 0,0)` line. In game, the bots leave their spawns, advance on the objectives and
fire.

### Undoing a fix (testing only)

```
python src\tools\onslaught\apply_ai_template.py --revert --level <lv>       (first, if both are applied)
python src\tools\onslaught\apply_sector_offsets.py --revert --level <lv>
```

A revert runs only when the bundle's `-applied` record is there and matches the bundle (since 2026-11-09, Python
code audit M17; `apply_combat_squads.py` keeps such a record now too). It checks every bundle before it restores
any, so it refuses whole if one bundle changed after that script's apply. `--force` reverts an install made before
the records were kept. Revert in the reverse order of applying:
the template comes first, because the import applies it last. `--plan` on either script shows what it would do,
without changing anything. `--clean` deletes the cached unpacks in `work\` (about 0.8 GB). They are rebuilt on
the next run.

## How the fixes work

**Sector offsets.**
- **The value** is read from the installed path data's own sector ids. For each sector, take
  floor(sector centre / 100) minus the sector's grid id; use the most common result. This reproduces all 27
  SectorOffsets assets DICE shipped on PC (infantry and vehicle).
- **The extent rule is wrong for vehicle files.** The rule is floor(lowest path-data coordinate / 100) - 1, and
  NavKit uses it for levels with no asset. It is right for every infantry file, but wrong for 7 of 13 vehicle
  files, including ONS_MP_002's: the rule gives -2,-7, while DICE's asset and the file say -3,-7.
- **The asset is written by OPFOR**, not taken from console data. `DbxEdit import` takes the field types
  (4-byte integers) from a reference asset in the user's own sp_004_B bundle. That reference stays in `work\`.
- **Proven on all three maps**, with the developer override off: the runtime reads -3,-7 (ONS_MP_002) and -3,-5
  (ONS_MP_004) from the asset. On ONS_MP_005GR, the only map where the kinds differ, the infantry load reads -9,-4
  and the vehicle load -9,-3, each from its own asset.

**AI template.** DICE's campaign grunt template:
- sensing: alert 48, readiness raise 128, view 25/40/55, field of view multipliers 3.5 (ready) and 6 (combat);
- behaviour: 2-3 bursts, accuracy 1.

It is a PC asset, already proven in the campaign. DICE's console Onslaught templates are close (alert 24, view
35/50/55), but they would need console data, so they are a parity follow-up.

## Pitfalls we hit, so you don't have to

- **Napisal writes XML attributes in a different order from DICE.** He writes `type` before `guid`, and `name`
  before `ref`. A parser that expects DICE's order reads his levels as nearly empty. An earlier diff wrongly
  concluded "DICE's AI spawners set no kit or template" for this reason (commit 2d7acbd, corrected in c67eb03).
  Read attributes by name: `core/bfbc2core/xmlinst.py`.
- **`DbxEdit setfield` cannot change a reference.** It reports success, but it writes the value as text. Use
  `copyfield` from an instance that already holds the wanted reference.
- **`DbxEdit import` gives new fields no type from `--types`.** A new instance's integer fields came out as
  floats. Import under the reference asset's own GUIDs, so the types carry over, then `replace` / `partguid` to
  the real GUIDs.
- **Don't graft template instances into the level file.** The spawners' ref points at an external partition, so
  grafting leaves it pointing at nothing. Pack the partitions as their own bundle entries.
- **Check what a level actually loads** (its `BundleSource game:levels/<lv>/level-00.fbrb` block in
  `package.mft`). ONS_MP_002 loads `nam_common`, not `sp_common`. The other ONS maps load `sp_common`.
- **The asset's name.** The engine builds `<level>/Precomputed/<Kind>/SectorOffsets` (string at 0x014A93D0), but
  DICE's own assets write `precomputed` in lower case and still work. So the lookup either ignores case or goes by
  the bundle entry path. The script writes `Levels/<LEVEL>/Precomputed/<Kind>/SectorOffsets` for both the Name and
  the entry. Don't "fix" the case difference.
- **Tolerate errors the original already has.** Napisal's ONS_MP_005GR level file has 4 `DbxEdit check` errors
  before any edit (3 cutscene vehicles and 1 sequence event refer to instances not in the file). The template
  script accepts an edited file only if its errors are exactly the original's. Don't tighten this back to
  "0 errors".
- **Swap by template, not by "Enabled".** Most AI spawners start disabled and are switched on by events for later
  stages. A swap on the enabled ones only would leave later waves on the placeholder.
- **Things that were not the cause:**
  - squad entities with a combat readiness level (test B, `apply_combat_squads.py`: no change);
  - `force_ai`, which only matters for stock MP levels whose data says HasAI false.

## The console ports (2026-10-29 to 10-31)

Beside Napisal's Rush ports, all four maps now also build as **console ports**: the console Onslaught level from
the user's own Xbox 360 Update #3 package on the PC map's Linux dedicated-server level, with DICE's `onslaught` mode
(capture points in sequence, no M-COMs), the console soldier classes and kits, the Onslaught stopwatch on the HUD,
and on Valparaiso the console-only Mark V patrol boat. One command per map:

```
python src\tools\onslaught\console_port.py <ons level> --xbox <Xbox Update #3 package> --linux <Linux server levels folder> [--from N]
```

It needs a backup of Napisal's ports first (`work\backups\napisal_ons_*`; the console port replaces his level of
the same name). The 13 stages, their reasons and the status per map are in `DEVELOPMENT_NOTES.md` §4 ("Console
Onslaught ports"). All four are load-tested, none played yet (2026-10-31). Known faults: Isla Inocentes' road and
stop signs crash the renderer when drawn; the explosive objects are disabled on all four.

**The install ledger (round DF2, 2026-11-21).** Every stage now records its writes in `game\opfor\ledger` (owner
`<stage>:<level>`; DEVELOPMENT_NOTES.md section 3, "The install model"): one journalled, atomic commit per run, the
bundle before it kept once, a revert refused while a later stage's layer was built on it. The marker rules below are
the history; `src\tools\opforcore\migrate.py --apply` moves the old markers into the ledger.

**Records per stage (2026-11-09, Python code audit C3, H3, H4, M11-M14).** Each stage records itself as the bundle's
last writer (`<bundle>.opfor-last`) and writes shared files atomically (a temporary file, then a rename;
`console_common.write_atomic` / `copy_atomic`). A backup is refused when the file matches no recorded state (not the
`.opfor-last` record, not the stage's backup, no `-applied` record): that would put a truncated or unrecorded file
over the good backup.
- `console_onslaught` (stage 1) records its writes as stage `onslaught`, and `console_linux_base` treats a level-00
  it wrote last as a new first stage, so stage-1 fixes reach the game.
- `console_hud` builds on the bundle as it is and keeps a record per entry, so the work of `strip_deleted` and
  `console_loading` in ingame-00 / loader-00 survives.
- `console_loading` keeps one backup and record per level in the shared startup bundle (stage `loading:<level>`), so
  one level's revert no longer undoes the others'.
- `console_loading` puts the loading movie's partition into startup-00 beside the description that names it
  (712b8f1). The installed game still has the old layout until `console_loading` is applied again.
- `console_loadset` edits package.mft last.

## Not done yet

- **Play tests of the console ports** (above), and of the Mark V.
- **A later Rush stage with the fixes.** Show that the bots switched on after the first M-COM set also fire.
- **Nelson Bay's level faults** (OPFOR's console port, not the bot fixes): objective A is not an M-COM, reads as a
  collision object and can't be captured; one building is indestructible and can't be entered. The cull-tree, mode
  and load-set stages (2026-10-29) address both; not yet played.
- **Combat quality:**
  - cover use (not observed yet);
  - whether fire is sustained across units;
  - a combat tracer for the details.
- **Full Onslaught parity (user goal):** the console objective set and DICE's `onslaught` mode, the console soldier
  classes and kits - built by the console ports (above), to be play-tested; Napisal's Rush ports keep the PC M-COMs.
  Still to come: folding the console port into the import step. See `STOCK_MP_AI_PLAN.md` §11 for every bot on the
  scoreboard and randomised multiplayer kits.
- **Path data on these maps:** NavKit parity with DICE's file (the route split at (83, 254), and the carved
  objective sites).
- **Bots named on the scoreboard.** Today even the local human shows as "Human player".

## Where the evidence is

- `MP_APPLICATION_LOG.md`:
  - sector offsets: "STEP 1 / STEP 3" (2026-10-20), "The SectorOffsets question is closed", and "SectorOffsets
    asset instead of the override";
  - combat: "Combat - why the AI aim and never fire", "Combat test (B)", "Test (A)", "Combat test (A')", the
    per-map audit, and "Import with both fixes" / "ONS_MP_004".
- `research\BFBC2_NAPISAL_RESEARCH.md` §9: the import, and what a level from another install needs.
- `DEVELOPMENT_NOTES.md` §4 "Onslaught" and §7: tools, known issues.
- The toolkit's `bfbc2-dbx-tools\README.md`: the DbxEdit commands and their two known limitations.
