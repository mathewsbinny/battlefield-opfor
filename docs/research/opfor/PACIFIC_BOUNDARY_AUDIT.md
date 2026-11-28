# Pacific War boundary audit, 2026-11-09

> Origin: project-opfor-bfbc2 `research/PACIFIC_BOUNDARY_AUDIT.md`, last changed in commit 366ef83 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. The separation ruling it serves (2026-11-09) stands. Its inventory is project-opfor-bfbc2's of 2026-11-09 (45 scripts, `src\dll`, the `.opfor-*-orig` backups). Since then:
> - most WW2 code calls the suite's Rust (rounds OR1 to OR15);
> - the backups gave way to the install ledger (DF2);
> - the opt-out is the suite's mod manager (`bfbc2 mods disable ww2`, round MM1, 2026-11-22);
> - the three-repo plan (2026-11-27) moves the pipeline into xenolith.
>
> The add-on folder of its section 6 was not built as designed: the tools are still under `src\tools\ww2`. Current truth: [the Pacific War goal](../../goals/pacific-war.md).

A read-only audit of where the WW2 side project ("Pacific War": BF1943's Wake Island, weapons and vehicles) touches
OPFOR core, and a plan to make it a separate add-on folder that can be left out.

**What was done.** I read the source, the docs and the game copy's backup and ledger files. I also hashed seven
shared game files to compare them with their `.opfor-last` records. Nothing was built, installed or launched. No
script under `src\tools` was run. This file is the only write in the repo. The scratch script
`ww2deps.py` and its output `ww2deps.txt` are in
`<scratch>\boundary\`.

**Conventions.**
- Paths are relative to the OPFOR root unless they start with `suite\` (`<suite>`).
- "ww2/x.py" means `src\tools\ww2\x.py`.
- "Measured" means read from code or files. "Inferred" means my reading, not run.
- "ARCH" is the suite's `ARCHITECTURE_AUDIT.md` (since 2026-11-28 `<suite>/docs/archive/ARCHITECTURE_AUDIT.md`).

---

## 1. Inventory of the WW2 surface

### 1.1 Size

| Area | What | Size |
|---|---|---|
| Tools | `src\tools\ww2\*.py` | 45 scripts, 17,265 lines; `wake_install.py` alone is 2,416 |
| Research | `research\WW2_KITS.md`, `WW2_MENU.md`, `WW2_PORT_PLAN.md`, `WW2_THIRD_MODE.md`, `WW2_VISUAL_PARITY.md`, `BF1943_WW2_ASSETS.md` | 6 docs, 1,445 lines |
| Research scripts | `research\notes\havok461\hk_*.py`, `hk461.py` | 6 scripts, 241 lines (BF1943 Havok 4.6.1 study; they hard-code `<bf1943-suite>`, `hk461.py:3`, `hk_pair.py:3`) |
| Free models | `research\ww2 models\` (git-ignored, `.gitignore:32`) | 6 CC-BY models |
| DLL | `src\dll\gamemode.cpp` (168), `gamemode.h` (25), `gamemode_rules.h` (95), `src\dll\tests\gamemode_rules_test.cpp` (87) | 375 lines, plus hooks in 5 other files (1.3) |
| Work outputs | `work\ww2` | 4.1 GB, 44 sub-folders |
| | `work\bf1943` | 19 MB (suite `bf1943import` outputs) |
| Game copy | `game\Package\levels\wake_island_s` | 270 MB |
| | `game\Package\levels\ww2_common` | 356 MB |
| | 7 shared files changed, with 7 `.opfor-wake-orig` / `.opfor-pacificmenu-orig` backups, 1 `.opfor-manifestfix-orig`, 7 `.opfor-last` records | section 3 |

### 1.2 Classification key

- **(a) pure WW2:** moves into the add-on folder.
- **(b) core with WW2 baked in:** needs an extension point.
- **(c) generic:** belongs in the suite (ARCH section 5 and the M-steps).

### 1.3 Files and entries

**Tools, `src\tools\ww2` (45 files)**

| Group | Files | Class |
|---|---|---|
| BF1943 ports | `bf1943_weapons`, `bf1943_vehicles`, `bf1943_objects`, `bf1943_jp_bazooka`, `wake_level`, `material_grid`, `wake_ambience`, `wake_vo`, `animswap`, `anims` | (a), with (c) parts: `wake_level.port_sounds` → suite soundport (M9); `material_grid` `Grid` / `clone` / `redirect` → gridport + `dbx.clone_instance` (M9); `wake_level._numbers` → `dbx.set_numbers` (M2); `wake_level.twins` remap walk → `dbx.remap_refs` (M9); the shared port loop in vehicles / objects / weapons → `AssetPorter` (M9); `animswap.write` → `paths.write_entry` (M7) |
| Weapons and kits | `attachments`, `weapons`, `kits`, `melee`, `scopes`, `rifle_grenades`, `rg_projectiles`, `type38`, `type100`, `shingunto`, `winchester`, `winchester1897`, `duplicates`, `gltf`, `detail_layers` | (a); `attachments` is also the suite bootstrap for 30 files (ARCH 1.5) and holds `posed` (→ anim-tools, ARCH 5) |
| Shaders and looks | `wake_shaders`, `wake_translate`, `grime`, `grime_models`, `grime_sheet`, `minimap` | (a), using suite shader-tools |
| UI, names, pictures | `names`, `pictures`, `weapon_icons`, `type95_icon`, `wake_ui` | (a) |
| Menu | `menu_art`, `menu_layers`, `menu_renders`, `menu_install` | (a); `menu_install` is wired into core (2.2) |
| Install | `wake_install` | (a), but it holds two core concerns: the bundleManifest repair of an Onslaught line (`wake_install.py:2110-2115`, 2155-2161, 2393-2397) is **(b)**; the bundle-patch and registration helpers (`patch_bundle` 2240, `register` 2127, `build_ww2_common` 2201) are generic **(c) / core** (2.4) |
| Preview and audit | `wake_preview`, `weapon_preview`, `wake_audit`, `wake_probe` | (a) |

**Research and docs**

| Item | Where | Class |
|---|---|---|
| `research\WW2_*.md` (5), `research\BF1943_WW2_ASSETS.md` | research | (a) |
| `research\notes\havok461\*.py` | research | (a); the format findings already feed suite `havokport` |
| `DEVELOPMENT_NOTES.md` | line 11 (doc index), lines 1190-1663 (the "WW2 side project" section, about 470 lines), 1720 (status line), 1932 (overall weights) | (a) for the section; (b) for the index / status lines (they become a pointer) |
| `README.md` | lines 118-123 (stale: it still says "not installed - the map is still to choose") | (b): a one-line pointer to the add-on |
| `CREDITS.md` | lines 14-26: the 6 CC-BY models | (a) |
| `research\README.md` | line 14 | (b) pointer |
| `research\BFBC2_DECOMP_RESEARCH.md` | line 558 heading ("...the Mark V, WW2 weapons") | core doc; leave it |
| `.gitignore` | lines 31-32 (`research/ww2 models/`) | (a): goes into `pacific\.gitignore` |
| Font `work\ww2\fonts\PermanentMarker-Regular.ttf` | read by `ww2/menu_art.py:91` | (a); **not credited** in CREDITS.md (Apache 2.0) |

**DLL sources and hooks**

| Item | Evidence | Class |
|---|---|---|
| `gamemode.cpp` / `.h` / `gamemode_rules.h` | whole files | (b): general sub-mode machinery plus Pacific constants (section 4) |
| `gamemode_rules_test.cpp` | `src\dll\tests\`, built by hand (its line 3); `build\gamemode_rules_test.exe` | (b) |
| `opfor.cpp` | `#include "gamemode.h"` (20); `InstallGameMode` called always (277); `PersistenceLevelStarted` (178); `[dev] start_args` comment gives `changeGameMod 3` (55) | (b) |
| `server_browser.cpp` | include (30-31); browser filter `PacificActive` / `IsPacificLevel` / `ShowInBrowser` (348-354, 376); multiplayerMaps record filter `ForRecord`, `NotePacificLevel`, tag `PACIFIC` (482-499); hook kept installed for Pacific's sake (667) | (b) |
| `stats_screens.cpp` | `GameModeExtern` answered first in the extern getter (601); the getter hook installed even with screens off, for Pacific (626) | (b) |
| `persistence.cpp` / `.h` | the WW2 licence ruling: `g_ww2Level` (335), grant every licence item on a Pacific level (330-333, 383-393), `PersistenceLevelStarted` → `IsPacificLevel` (457-459); option comment (17-18); `persistence.h:11` | (b): generic "per-level licence policy" with a Pacific value |
| `levelfix.cpp` | Wake-motivated guards: partition-load probe (260-300), null kit-key guard (305-336), team-kit probe (343), texture-binding guard (555-560) | core, generic (they guard any level). Only the comments name Wake. Keep in core. |
| `build.bat` | compiles `gamemode.cpp` (line 19) | (b): fine to keep if gamemode.cpp becomes generic |

**Build scripts, menus and launcher**

| Item | Evidence | Class |
|---|---|---|
| `build_menus.bat` | lines 51-52 run `src\tools\ww2\menu_install.py --step` when `work\ww2\menu_install\enabled` exists | (b): **a core → WW2 edge** |
| `menu_install.py --apply` | **edits `build_menus.bat` itself** to insert those lines (`ww2/menu_install.py:607-619`, 642-645) | (a) code that rewrites a core file |
| `src\menus\*.patch` | no WW2 content (grep for `BFBC2143`, `opforGameMod`, `_PW`: none) | core |
| Launcher | `src\launcher\launcher.cpp` is 39 lines with no ini or mode handling | core; no WW2 today |
| `setup_game.bat`, `testrun.bat`, `import_onslaught.bat` | no WW2 references | core |
| Onslaught, menus, testrun tools | no import of ww2 modules (grep of every tracked file outside `src\tools\ww2`) | core |

**Ini keys and profile entries**

| Key | Where it is set or read | Notes |
|---|---|---|
| `opfor.ini [gamemode] pacific_war` | read at `gamemode.cpp:145`; **default 1** | in no ini template (`src\common\opfor.ini` has no `[gamemode]`) |
| `opfor.ini [gamemode] pacific_levels` | read at `gamemode.cpp:152`; default `Levels/WAKE_ISLAND_S` | in no template |
| `opfor.ini [dev] level` | written by `wake_install.py:2297-2310 set_ini`; `game\opfor.ini:14` is now `Levels/WAKE_ISLAND_S` (template: `MP_005GR`) | |
| `opfor.ini [dev] start_command` / `start_args` | `opfor.cpp:55`, 117-119; WW2_THIRD_MODE.md documents `start_args=3` | generic |
| `opfor.ini [patches] vietnam` | a prerequisite: `gamemode.cpp:149`; `game\opfor.ini:52` = 1, template = 0 (`src\common\opfor.ini:50`) | core |
| `profile.ini [gamemode] pacific` | written at `gamemode.cpp:87`, read at 156; **`game\profile.ini:9` is `pacific=1` now** | |
| `maps.ini` | none | |

**Work outputs and markers**

- `work\ww2\*`: 44 folders (`install`, `install_ports`, `menu_install`, `wake`, ...).
- `work\ww2\menu_install\enabled`: the menu build switch, `{"bundle_sha": "0b4cf25d..."}`.
- `work\bf1943\`: suite import outputs.
- **Shared with core:** `ww2/menu_art.py:26` reads `work\aptgraft\bundles\...\mainmenu-00\Menu` (1.8 GB, core's aptgraft work area). Every ww2 script that builds a `meshview.Index` writes its pickle to `work\tools_out` (ARCH 7).

**Tests**

- C++: `gamemode_rules_test.cpp`, 67 checks (WW2_THIRD_MODE.md section 3).
- Python: the ww2 folder has none.
- Suite tests use BF1943 / Wake data, which is fine: `suite\bfbc2-console-convert\tests\test_terrain.py:78-99`, `suite\bfbc2-bf1943-import\tests\test_dbxport.py:128`, `suite\bfbc2-shader-tools\tests\test_shaderdb.py:395`, `suite\bfbc2-mesh-viewer\tests\test_meshview_index.py:47` (the `opfor-wake-installed.json` skip rule).

---

## 2. Dependency directions

### 2.1 WW2 → OPFOR core (allowed in the target layering, but each one must go through the interface)

| Edge | Evidence | What it needs |
|---|---|---|
| Root derived from the file's location | `ww2/attachments.py:47`, `ww2/menu_art.py:22`, `ww2/menu_install.py:54` (`HERE/../../..`); 33 more files use `at.OPFOR`; `console_common.py:9` (the same from `src\tools\onslaught`) | the OPFOR root. Breaks on any move to a folder of a different depth. |
| Hard-coded `work\ww2` | 53 sites in 35 files (`os.path.join(at.OPFOR, 'work', 'ww2', ...)`), e.g. `wake_install.py:62`, `wake_level.py:47-48`, `wake_preview.py:36`, `material_grid.py:192` (reads `work\ww2\install`) | the add-on's work folder |
| Imports a core tool module | `wake_install.py:50-51` (`sys.path` to `..\onslaught`, `import console_common as cc`); `menu_install.py:56-59` (`console_common` and `src\tools\menus\onslaught_art`); `wake_vo.py:33-35` (`cc = wi.cc`) | `cc.OPFOR`, `GAME`, `SUITE`, `FBRB`, `DBX`, `run`, `sha`, and the stage ledger `take_backup` / `wrote` / `check_revert` / `keep_markers` / `source_bundle`. From onslaught_art: `atlas_infos`, `dds_decode`, `dxt5_encode` (`menu_install.py:457-501`). |
| `cc.GAME` | `wake_install.py:64-68` (PKG, STARTUP, MFT, BM, INI), 101-107, 166-168, 356, 697, 1888-1889, 2181, 2277-2278; `wake_vo.py:45` | game copy location |
| `game\` by literal | `names.py:38` (startup), `duplicates.py:105`, `type95_icon.py:180`, `wake_ui.py:36`, `weapon_icons.py:52`; `bf1943_objects.py:104,185`, `bf1943_vehicles.py:176,249`, `wake_level.py:429,549` read `game\BFBC2Game.exe` | game copy, read-only in builds |
| Core executables | `menu_install.py:70` and `menu_art.py:62` use `tools\DbxEdit.exe` (built by build_menus.bat); `attachments.py:58` uses the suite's copy instead | a tools locator |
| Core work data | `menu_art.py:26` reads `work\aptgraft\bundles` | an aptgraft unpack of the menu bundle |
| **Reads core's backup naming** | `names.py:40-45` builds from `<bundle>.opfor-wake-orig` when it exists ("the bundles before our names went in") | the ledger's "file without my contribution" |
| Naming rules of core levels | `wake_install.py:159` skips `levels/ons_`, `opfor_`, `ww2_common`, `wake_island_s` as donors | the list of OPFOR-installed level folders |
| Installed game state as build input | `menu_install.py:427-430 texts_present` reads the installed localization (`bc2loc.load('english', OPFOR)`), so the menu step's output depends on whether Wake's overlay is installed; `wake_install.build` reads every stock bundle as installed (`stock_bundles` 146-161), including bundles core stages changed | the build is not hermetic (risk R4) |
| Vietnam content | nam_common bundles (`wake_install.py:89-107`), NAM_MP_002CQ description (`wake_install.py:1792-1801`), Vietnam patch required (`gamemode.cpp:149`) | Vietnam is core (opt-in, see memory "Vietnam owned ruling") |

### 2.2 OPFOR core → WW2 (these must be cut)

| # | Edge | Evidence |
|---|---|---|
| E1 | `build_menus.bat` runs `src\tools\ww2\menu_install.py` when `work\ww2\menu_install\enabled` exists | `build_menus.bat:51-52` |
| E2 | The WW2 installer **writes** that line into `build_menus.bat` | `ww2/menu_install.py:607-619`, 642-645 |
| E3 | The DLL hard-codes Pacific War: mode 3, label `BFBC2143`, tag `PACIFIC`, default level `Levels/WAKE_ISLAND_S`, default `pacific_war=1`, externs `opforPacific` / `opforGameMod` | `gamemode_rules.h:41-46`; `gamemode.cpp:129-136`, 145, 152 |
| E4 | Server browser and multiplayerMaps filters call Pacific functions | `server_browser.cpp:348-354`, 482-499 |
| E5 | The extern getter answers Pacific externs first; its hook is installed for Pacific's sake | `stats_screens.cpp:601`, 626 |
| E6 | The WW2 licence ruling in core persistence | `persistence.cpp:330-335`, 383-393, 457-459 |
| E7 | `opfor.cpp` always installs the game mode | `opfor.cpp:20`, 277 |
| E8 | Docs: DEVELOPMENT_NOTES section 1190-1663, README 118-123, CREDITS 14-26 | |

E1 and E2 break the build when the folder is absent (section 5). E3 to E7 compile without the folder but run Pacific
logic whether or not Pacific content exists (section 4).

### 2.3 Suite ↔ WW2

- **Suite → WW2: none in code.** There are only docstrings: `suite\bfbc2-menu-tools\aptgraft.py:42`, 780; `suite\bfbc2-bf1943-import\effectport.py:4`.
- **One protocol the add-on must keep:** `suite\bfbc2-mesh-viewer\meshview.py:58-67` skips level folders that hold an
  `opfor-*-installed.json` record. Wake writes `opfor-wake-installed.json` (`wake_install.py:70`) and
  `opfor-ww2common-installed.json` (2183). If the add-on stops writing them, the mesh viewer's index will treat Wake's
  bundles as stock. ARCH M3 turns this rule into an argument.
- **WW2 → suite:** ARCH section 1.5 covers it (30 files use meshview, 29 shaderdb, 14 private accesses).
- **The BF1943 source:** `suite\bfbc2-bf1943-import\bf1943import.py:71-75 default_source()` is
  `$BF1943_XENON` or `<suite's parent>\operation-rising-sun\work\extracted\dist\xenon`.

### 2.4 Code in the WW2 installer that is really core or suite

- **The install / stage ledger** is core. It lives in `src\tools\onslaught\console_common.py:53-99` but is used by WW2.
- **Registration** (`wake_install.py:2117-2161`) duplicates `console_onslaught.py:445-470` and
  `src\tools\merge_manifests.ps1`. DESIGN 4.9 ("bfbc2-asset-builder", in the OPFOR repo) and backlog item 8
  (DEVELOPMENT_NOTES.md:1707, "Bundle manager") already plan to absorb these.
- **Bundle patching** in place: `patch_bundle` 2240, `build_ww2_common` 2201. These belong to suite core `fbrb` (ARCH M7: `fbrb.manifest`, `paths.write_entry`).
- **DDS / atlas helpers** from `onslaught_art` belong in the suite (console-convert `texture` or menu-tools).

---

## 3. Shared game files the WW2 install changes

### 3.1 What changes

| File | Writer | Change | Backup today | Ledger state now |
|---|---|---|---|---|
| `game\Dist\win32\package.mft` | `wake_install.register` (2127-2152) | 5 BundleSource blocks for `levels/wake_island_s/{level,terrain,ingame,loader,vo/en}`, targets ww2_common / mp_common / mp1_common vo (`mft_blocks` 2117, TARGETS 88-96). 9 `wake_island_s` lines are in the file now. | `.opfor-wake-orig`, plus stock `.opfor-orig` (console_onslaught) and `.opfor-loadset-orig` | `.opfor-last` = `wake`, matches |
| `game\Dist\win32\bundleManifest` | same, 2153-2161 | 5 lines `levels/wake_island_s/<kind>\t0000...\t1`; **also repairs another tool's line** (`levels/ons_mp_005gr/terrain`, missing its third field) | `.opfor-wake-orig`, `.opfor-manifestfix-orig`, `.opfor-orig` | `wake`, matches |
| `game\Package\async\startup-00.fbrb` | `install_shared` → `patch_bundle` (2282-2290, 2240-2274) | adds `Levels/WAKE_ISLAND_S_description.dbx` (MatchmakingModID PACIFIC, Licenses nam, checked at 2333-2338); **replaces `Menu/shared_config.dbx`** (names.py: WW2 entries in both WeaponData and WeaponDataVietnam, `names.py:256-262`); adds `Awards/images/weapons/WW2/size2/*` | `.opfor-wake-orig`; also `.opfor-orig`, `.opfor-loading-orig`, `.opfor-loading-applied` (Onslaught) | `wake`, matches |
| `game\Dist\win32\overlay-00.fbrb` | same | **replaces** `Localization/bin/language_<lang>_normal.bin` for every language (WW2 weapon / team names added) | `.opfor-wake-orig` | `wake`, matches |
| `game\Package\async\ondemand_awards-00.fbrb` | same | adds `Awards/images/weapons/WW2/*.res` | `.opfor-wake-orig` | `wake`, matches |
| `game\opfor.ini` | `set_ini` 2297-2310 | `[dev] level=Levels/WAKE_ISLAND_S` | `.opfor-wake-orig` (whole file) | `wake`, matches |
| `game\Package\menu\main\mainmenu-00.fbrb` | `menu_install --apply` (636-650); also `build_menus.bat:52-56` on every menu build | main_nav (Pacific button, background, logo, label alias), main_root (`_PW` suffix, only if the texts are installed), atlas0 | `.opfor-pacificmenu-orig`; pristine `original\Package\menu\main\mainmenu-00.fbrb` (`build_menus.bat:23-27`) | `pacificmenu`, matches `enabled`'s sha |
| `game\Package\levels\wake_island_s\` | `install` 2350-2356 | owned folder, record `opfor-wake-installed.json` (sha per bundle) | n/a | |
| `game\Package\levels\ww2_common\` | 2357-2361 | owned folder: nam_common's three bundles with WW2 replacements, record `opfor-ww2common-installed.json` | n/a | |
| `game\profile.ini` | the DLL (`gamemode.cpp:87`) | `[gamemode] pacific` | none | `pacific=1` now |
| mp_common overlays | none: Wake's overrides go into its own bundles and `ww2_common` (`wake_install.py:72-76` SKIP comment; `wake_ui.py:80-82`). `duplicates.py`'s HUD movies are deliberately not installed (`wake_install.py:73-75`). | | | |

The match check was a sha256 of each file against the second field of its `.opfor-last`. All seven match today.

### 3.2 How backup and revert work today

- **The stage ledger** (`console_common.py:53-99`):
  - Each stage keeps `<file>.opfor-<stage>-orig`.
  - `<file>.opfor-last` holds `"<stage> <sha>"` of the last writer.
  - `take_backup` overwrites the stage's backup with the current file **unless** the stage is the last writer (lines 89-93).
  - `check_revert` refuses when another stage wrote after (96-99).
- **`wake_install --revert`** (2369-2397):
  1. Checks each Wake / ww2_common bundle's sha against the record. If they match, it **`rmtree`s
     `wake_island_s` and `ww2_common` first** (2376, 2384).
  2. Then, for each of STARTUP, OVERLAY, ONDEMAND, MFT, BM and INI, it calls `check_revert`. That raises
     `SystemExit` on a mismatch; otherwise it copies the **whole backup file** over the current file (2386-2391).
  3. Finally it re-applies the manifest repair (2393-2397).
- **`menu_install --revert`** (652-662): `check_revert`, copy the backup back, delete `enabled`. The `build_menus.bat`
  line stays as a no-op.

### 3.3 Other writers of the same files

| Writer | Files | Uses the stage ledger? |
|---|---|---|
| `console_onslaught.py:445-485` (registration of a console port) | package.mft, bundleManifest, startup-00 | **No.** It keeps a stock `.opfor-orig` once and never calls `cc.wrote`. |
| `import_onslaught.bat` → `merge_manifests.ps1`, `merge_startup.ps1`, `campaign_fill.ps1` | package.mft, bundleManifest, startup-00 | **No** (no `.opfor-last` / `take_backup` in any `.ps1`) |
| `console_loading.py:148-167` | startup-00 (and the level's bundles) | yes, stage `loading` |
| `console_loadset.py:224-284` | package.mft (whole-file `MFT_ORIG`, own logic), level bundle | partly. Its revert says "restore by hand" when the mft has other changes (284). |
| `console_port.py:64-71` | package.mft (removes blocks) | no |
| `build_menus.bat` | mainmenu-00 (rebuilt from `original\` and copied, line 56) | **No** |
| `testrun.py:15-18`, 35-38, 106, 333; suite `navkit.py:344-353` | opfor.ini, changed and restored byte for byte around a run | own copy |
| `setup_game.bat:13-16` | everything under Dist / Package (robocopy `/E`: changed files are overwritten with stock, extra files kept) | **No** |
| suite stockmp (`stockmp.py:43-153`), navkit (`navkit.py:659-702`) | per-level bundles / path data | own backups; they do not touch the files above |

### 3.4 Ordering hazards (measured from the code; none was run)

- **H1. Install Wake → a non-ledger writer → uninstall Wake leaves a broken registration.**
  - The non-ledger writer can be console_onslaught, the import `.ps1`s or setup_game.
  - It changes startup / mft / bundleManifest without updating `.opfor-last`.
  - `wake_install --revert` then deletes `wake_island_s` and `ww2_common` (2376, 2384), and only afterwards hits
    `check_revert(STARTUP)`, which exits.
  - package.mft and bundleManifest still register five Wake bundles that no longer exist. Memory
    "new-level-registration" records this kind of mismatch as the checksum crash.
- **H2. Install Wake → Onslaught `console_loading --apply` → uninstall Wake has the same result.**
  - `console_loading` takes its backup *with* Wake's description in it, and becomes the startup's last writer.
  - Wake's revert removes the bundles and then refuses at startup.
  - A later `console_loading --revert` puts back a startup that still describes Wake.
- **H3. Install Wake → anything else writes package.mft → re-apply Wake → uninstall Wake.**
  - Wake is not the last writer, so `take_backup` (console_common.py:89-93) **overwrites `.opfor-wake-orig` with a file
    that already holds Wake's blocks**.
  - The later revert "restores" Wake's own registration while deleting its bundles.
- **H4. opfor.ini edited after the Wake install.** The user, testrun or navkit can edit it. The revert then restores
  five files and refuses at INI. `[dev] level` keeps naming a level that is gone, so F9 starts nothing. The
  whole-file restore would also throw away the user's later ini edits if it were forced.
- **H5. Menus.**
  - `build_menus.bat` rebuilds mainmenu from `original\` and installs it with no ledger record.
  - If the rebuilt bytes differ from menu_install's, `menu_install --revert` is refused.
  - If `src\tools\ww2` is missing while `work\ww2\menu_install\enabled` exists (true today), build_menus fails at
    line 52 (`|| exit /b 1`), so **no menu build works**.
  - The step's output also depends on whether Wake's overlay is installed (`texts_present`). Installing Wake after
    the menus leaves main_root without `_PW` until the menus are rebuilt.
- **H6. Re-running `setup_game.bat`.**
  - It resets the shared files to stock and leaves `wake_island_s`, `ww2_common`, every backup and every
    `.opfor-last`.
  - Every later revert is refused, and the stale backups describe a state that no longer exists.
- **H7. The manifest repair is owned by nobody.** Wake repairs an Onslaught stage's bundleManifest line and keeps
  the repair on revert (2393-2397). Without the add-on, nobody repairs it.
- **H8. Stale profile flag** (section 4.3).

The hazards share one root cause: uninstall restores *whole files* from a per-stage snapshot. It is not a removal
of the stage's own contributions. It also deletes bundles before it knows the registration can be undone.

---

## 4. DLL and runtime

### 4.1 What the code does

- **The design.** Pacific War is "engine mod 1 (Vietnam) plus an OPFOR flag" (WW2_THIRD_MODE.md section 3;
  `gamemode_rules.h:29-32`).
- **The setter hook** at 0x75FCB0 (`gamemode.cpp:76-90`): `MapRequest` (`gamemode_rules.h:58-62`) turns 3 or 2 into
  engine mod 1 with the flag on. 0 clears the flag. A 1 from the menu clears it; a 1 from a login / UI-message replay
  keeps it.
- **The label.** The two pushes at 0x75FDB7 are redirected to OPFOR's buffer, `BFBC2Nam` / `BFBC2143` (92-107).
- **The flag** is saved in `profile.ini [gamemode] pacific` (87) and loaded at start (156).
- **Externs:** `opforPacific`, `opforGameMod` (127-138).
- **Level lists:**
  - `IsPacificLevel` matches `pacific_levels` (default `Levels/WAKE_ISLAND_S`, 152) or a level seen with
    MatchmakingModID `PACIFIC` (113-125).
  - The multiplayerMaps filter `ForRecord`: in Pacific War, Pacific's levels are shown as VIETNAM and Vietnam's are
    dropped. Elsewhere Pacific's levels are tagged PACIFIC, which no engine tag matches (`gamemode_rules.h:106-115`).
  - The browser filter `ShowInBrowser` (118).
- **Licences.** On a Pacific level every licence item is granted (`persistence.cpp:330-335`, 391-393, 457-459).

### 4.2 What `g_installed` means

- `g_installed` is set at `gamemode.cpp:162` only when `[gamemode] pacific_war` is not 0 (145) **and** the setter
  hook installed (158-161).
- It gates `PacificActive` (111) and `GameModeExtern` (128).
- **It does not gate** `IsPacificLevel` / `NotePacificLevel` (113-125). The multiplayerMaps hook calls those always
  (`server_browser.cpp:492-494`), and so does persistence (`persistence.cpp:458`). So with `pacific_war=0` and Wake
  installed, a Wake start (via `[dev] level`) still grants every licence item. Wake also stays hidden from both
  lists, which is correct.

### 4.3 Pacific content absent, mode enabled (the defaults)

- **The hooks still install.** With `pacific_war=1` by default, the setter hook installs and the label pushes are
  patched on every OPFOR start (log "Pacific War ready"). The stock menu has no Pacific button, so nothing sends 3
  except `[dev] start_command=changeGameMod` / `start_args=3`.
- **Behaviour with the flag off** is unchanged for BFBC2 and Vietnam.
  - The only Pacific level by default is `Levels/WAKE_ISLAND_S`. It is not in any list when absent.
  - The extra hooks are the setter detour and the label patch.
- **The stale flag (inferred, high confidence).** The engine's start-up writer 0x775D0A sets mod 1 from the profile's
  `gameMod=VIETNAM` *without calling the setter* (WW2_THIRD_MODE.md section 1, "Writers that bypass the setter").
  `g_pacific` comes from `profile.ini` (156), and `Effective(flag, 1)` is true. So:
  - A player who last used Pacific War, then removed it, starts in Vietnam with Pacific War active.
  - Offline Matches drops Vietnam's records, and there are no Pacific records to show: an empty list.
  - The Server Browser lists only Pacific levels, so it is empty too.
  - It recovers when the player presses the Vietnam button (a menu 1 clears the flag).
  - `game\profile.ini:9` is `pacific=1` today.
- **The menu bundle.** If the menu step is left installed after the content is removed, the PACIFIC WAR button sends
  `changeGameMod 3`, which leads to the same empty lists.

### 4.4 Core machinery vs Pacific specifics

| General "extra sub-mode / level list" machinery (core) | Pacific-specific data (the add-on) |
|---|---|
| The setter detour that maps extra menu values to an engine mod plus a sub-mode id; refused-switch handling (`Effective`) | menu value 3 (and alias 2); engine mod 1 |
| The label redirect (same-length label buffer) | label `BFBC2143` |
| Sub-mode persistence in profile.ini | key name `pacific` |
| Menu externs answering the sub-mode | extern names `opforPacific`, `opforGameMod` values |
| Level ownership by MatchmakingModID tag or a configured list; the multiplayerMaps re-tag / drop rules; the browser filter (`gamemode_rules.h` is already pure and generic in shape) | tag `PACIFIC`; levels `Levels/WAKE_ISLAND_S` |
| A per-level licence policy hook in persistence | the ruling "every licence item on WW2 levels" (2026-11-06) |
| Prerequisite checks (`[patches] vietnam`) | "requires the Vietnam patch" |

`gamemode_rules.h` is already pure and unit-tested. The change is to feed its constants from data, not to rewrite it.

---

## 5. Menus, launcher and build

- **How Pacific War appears in the menu** (`ww2/menu_install.py` docstring 15-39; research/WW2_MENU.md):
  - a PACIFIC WAR button in gameModSelector frames BFBC2 / BFBC2Nam, and a new frame BFBC2143 with buttons to BFBC2
    and Vietnam;
  - the background, label and logo in DICE's empty BFBC2143 frames;
  - label aliases so `BFBC2Nam` tests also pass for `BFBC2143`;
  - load-time pick on `extern.opforGameMod == 3`;
  - main_root `_PW` team names;
  - pictures in atlas0.
  - Installed by `--apply` into `mainmenu-00.fbrb`, and by `build_menus.bat:52` on every rebuild while `enabled`
    exists.
- **Launcher:** no Pacific setting. The launcher (39 lines) has no settings UI at all.
- **build.bat:** compiles `gamemode.cpp` and has no Python step, so it works without `src\tools\ww2`.
- **build_menus.bat:**
  - Without `work\ww2\menu_install\enabled`, it works.
  - **With it (the state today) and without `src\tools\ww2`, it fails at line 52, so no menu build works.**
  - Also, `menu_install --apply` rewrites `build_menus.bat` (E2), so a fresh copy of core can be changed by the
    add-on's installer.
- **setup_game.bat, testrun.bat, import_onslaught.bat:** no WW2 dependency.

**Would a build without the WW2 folder work today?**
- The DLL and launcher build. The menus build only if the `enabled` marker is also gone.
- At run time, the DLL still runs the Pacific mode logic (4.3).
- The game copy still holds Wake (626 MB plus the shared-file changes). No tool outside the add-on can uninstall it.

---

## 6. Proposed design

### 6.1 The add-on folder

Name: **`pacific\`** at the repo root. That is the user-facing name, and it leaves room for more WW2 maps.

```
pacific\
  addon.ini              id=pacific, name=Pacific War, version, requires (core version, [patches] vietnam=1,
                         BF1943 source); [runtime] (the DLL data, 6.3); [menus] step=menus\step.py
  README.md              what it is, how to build / install / uninstall; the content rules (6.6)
  CREDITS.md             the 6 CC-BY models (from CREDITS.md 14-26) and the Permanent Marker font
  NOTES.md               DEVELOPMENT_NOTES.md lines 1190-1663, moved
  .gitignore             research/ww2 models/
  build.bat              runs the WW2 builds in their documented order, post-steps included (6.7 step P0)
  install.bat / uninstall.bat   wake + menu, through the core ledger
  tools\                 the 45 scripts; later split into port\, weapons\, level\, menu\, install\, preview\
    opfor_env.py         the only bootstrap: finds OPFOR core (addon folder's parent, or $OPFOR_ROOT) and imports
                         opforcore; replaces HERE/../../.. and the sys.path lines to src\tools\onslaught / menus
  menus\step.py          today's menu_install --step entry
  research\              WW2_*.md, BF1943_WW2_ASSETS.md, notes\havok461\
  tests\                 the add-on's own tests (6.7)
```

- **Work output:** `work\pacific\`, from `opforcore.paths.work('pacific')`. The first move keeps `work\ww2` as the
  configured value, so the hash comparison sees the same tree. The rename is a separate, later step.
- **Game-side identity:** every game file the add-on owns or changes is recorded under owner `pacific` in the core
  ledger (6.2). Its level folders keep their `opfor-*-installed.json` records, which the suite's mesh viewer reads
  (2.3).
- **DLL:** no plugin DLL. Pacific's runtime is **data** read by core's generic sub-mode code. A second DLL would need
  its own hooks, an ABI and its own build, all for about 170 lines of logic that is generic already.

### 6.2 The core extension interface

A new core Python package, `src\tools\opforcore\`, used by core tools and add-ons alike. It is the start of DESIGN
4.9's asset builder and backlog item 8.

**`opforcore.paths`**
- `OPFOR`, `GAME`, `SUITE`, `TOOLS`, `work(owner)`, `exe('DbxEdit')`.
- It delegates to suite `bfbc2core.paths` once ARCH M1 lands.

**`opforcore.addons`, the registry**
- Repo side: an add-on is any top-level folder with an `addon.ini`. Core never names one; it lists them with a glob.
- Game side, written only by the ledger on install: `game\opfor\addons\<id>.ini`. It is a copy of the add-on's
  `[runtime]` section plus `installed=<ledger txn id>`.
- The DLL and `build_menus.bat` read only the game side. So "registered" means *installed in this game copy*, not
  "the folder exists".
- A user switch without uninstalling: `opfor.ini [addons] <id>=0`.

**`opforcore.ledger`: contributions instead of whole-file backups**
- Store: `game\opfor\ledger\<owner>.json`, plus `game\opfor\ledger\<owner>\` for the original bytes of entries an
  owner replaced.
- An install is a transaction of typed contributions. Each one records what was there before and what the owner
  wrote (a sha):

  | Op | Install | Uninstall (only if the current value still equals the owner's) |
  |---|---|---|
  | `mft_block(source, targets)` | add the block keyed by its BundleSource | remove that block |
  | `manifest_line(line)` | add the line | remove the line |
  | `bundle_add(bundle, name, type, data)` | add the entry | remove the entry |
  | `bundle_replace(bundle, name, data)` | keep the old entry's bytes, write the new ones | put the old bytes back |
  | `ini_set(file, section, key, value)` | keep the old value | restore it |
  | `own_tree(path)` | copy the folder, record a sha per file | remove the folder |

- **Uninstall is plan-then-apply.** It checks every contribution first. If one has a conflict (someone changed it
  since), it reports and changes nothing. Then it applies the removals with **registration first, files last**.
  That fixes H1 to H3.
- **It tolerates writers that are not on the ledger** (console_onslaught, the `.ps1`s, setup_game): it edits the
  file as it is now and removes only its own blocks, lines or entries. So any order of install A, install B and
  uninstall A is clean as long as A's own contributions were not touched. If they were, the uninstall refuses and
  says which ones.
- `base(file, without=owner)` gives "this file without the owner's contributions". It replaces `names.py`'s reading
  of `.opfor-wake-orig` (2.1) and `source_bundle` for redo builds.
- `adopt(owner, backup_suffix)` is a one-time migration. It computes the contributions of an existing install from
  `<file>.<suffix>` against the current file and the install records, then deletes the old backups.
- `status()` lists the owners, their contributions and any drift. setup_game re-runs (H6) show up here.
- **Conflicts between owners:** two owners replacing the same entry is refused at install, unless one declares an
  explicit priority. Today `Menu/shared_config.dbx` and the `language_*` files are replaced only by Pacific.
- **Core repairs become a core owner.** The bundleManifest third-field repair (H7) moves out of
  `wake_install.py` into core's Onslaught registration, as owner `core:onslaught`.
- The bundle ops use the suite's `fbrb` and FbrbTool. ARCH M7's `fbrb.manifest` and `write_entry` are the natural
  base.

**DLL keyed off the registry**
- At start, `InstallGameMode` (renamed to something like `InstallSubModes`) reads `game\opfor\addons\*.ini`. For
  each `[runtime]` with `submode=` it takes: `menu_value=3`, `menu_alias=2`, `engine_mod=1`, `label=BFBC2143`,
  `tag=PACIFIC`, `levels=Levels/WAKE_ISLAND_S`, `profile_key=pacific`, `extern_flag=opforPacific`,
  `licence_policy=all`, `requires=patches.vietnam`.
- **With no registered sub-mode:**
  - no setter hook and no label patch;
  - `IsSubModeLevel` is false;
  - every server_browser and persistence branch behaves as stock OPFOR;
  - a stale `profile.ini` flag for an unregistered sub-mode is ignored and reset to 0, which fixes 4.3.
- `[gamemode] pacific_war` goes away. The default becomes "off unless registered", with `[addons] pacific=0` as the
  user switch.
- `gamemode_rules.h` keeps its pure functions with the constants as parameters. The unit test gains cases for "no
  sub-mode registered" and "stale flag".
- `IsPacificLevel` is gated by registration too (4.2).
- The licence ruling stays the user's ruling. It becomes `licence_policy=all` in Pacific's data, so core has a
  policy switch but no WW2 rule.

**Menu hooks**
- `build_menus.bat` replaces lines 51-52 with a generic loop. For each `game\opfor\addons\*.ini` with
  `menu_step=` whose add-on folder exists and is not switched off, it runs that step on `%WORK%\mainmenu`. If the
  folder is missing, it prints one line and goes on.
- `menu_install.py` stops editing `build_menus.bat`. Its `--apply` becomes "register the menu step and rebuild the
  menus"; `--revert` becomes "unregister and rebuild". The rebuild starts from `original\`, so no mainmenu backup is
  needed at all.
- The `texts_present` coupling (H5) goes away when the step reads the add-on's own built names (`work\...\names`), not
  the installed localization. The other way is to make the install always rebuild the menus after the overlay.

**Launcher and installer opt-out**
- **Install flow:** setup_game → build → build_menus → import_onslaught (core) → *optionally* `pacific\install.bat`.
  Core never calls into an add-on. Pacific needs the user's own BF1943 extraction anyway, so **opt-in** is natural.
- **Launcher:** a small "Add-ons" list read from `game\opfor\addons\*.ini`, with a checkbox per add-on for
  `opfor.ini [addons] <id>`, and an "Uninstall" button that runs the add-on's `uninstall.bat`. The launcher today has
  no UI beyond start, so this is new work. It can wait until after the boundary is cut.
- **Leaving the folder out of a distribution:** a packaging script that copies the repo without any top-level folder
  holding `addon.ini`. A sparse checkout also works (`git sparse-checkout set --no-cone "/*" "!/pacific/"`).

### 6.3 Content rules

- The add-on is built only from the user's own BF1943 copy (`operation-rising-sun` extraction via `$BF1943_XENON` or
  the sibling path, `bf1943import.py:71-75`) and the user's own BFBC2 / Vietnam install.
- No EA or BF1943 data, no built bundle and no extracted texture is ever tracked. `work\`, `game\` and
  `research\ww2 models\` stay ignored. The add-on's `.gitignore` repeats the rules.
- The tracked parts are source code, docs and credits. The third-party CC-BY models and the Apache font stay
  local (ignored) but credited. Their licences would allow tracking them; keep them out for size and simplicity.
- A check worth adding to the core-absent test: `git ls-files pacific` holds only `.py`, `.md`, `.ini`, `.bat`,
  `.json` and `.txt`.

### 6.4 Migration order

**Guards**
- **G1:** the suite quick tier, `python run_tests.py quick` in the suite.
- **G3' (the WW2 rebuild comparison, extended from ARCH G3):**
  1. On an unchanged game copy and with the same installed stages, run every WW2 build in the documented order
     (WW2_PORT_PLAN.md:54-59: bf1943_weapons, bf1943_vehicles, bf1943_objects, wake_level, wake_shaders --clone,
     winchester1897, type38, rifle_grenades, rg_projectiles, shingunto, scopes, attachments, weapons, melee,
     duplicates, type100, kits, names).
  2. Then `grime.py --apply`, then `pictures.py`.
  3. **Then the post-steps:** `wake_ambience.py`, `wake_shaders.py` (the full run), and
     `wake_translate.py Objects/ -Objects/Weapons` (WW2_VISUAL_PARITY.md:139). Also the later builds wake_install's
     `OURS` list names: `material_grid`, `bf1943_jp_bazooka`, `type38`, `vo`, `anims` (`wake_install.py:77-79`).
  4. Then `wake_install.py --plan` and `menu_install.py --plan`.
  5. Hash every file under the work folder. Without the post-steps the outputs falsely differ.
  6. Confirm first: the plan modes write only under `work\`. The write paths of `register`, `install_shared`,
     `patch_bundle` and `set_ini` are guarded by `write` (2145-2146, 2268-2269, 2306); I did not trace every function
     `build()` calls.
- **G-DLL:** `gamemode_rules_test.exe`, all checks pass.
- **G-order:** the order tests (6.5).
- **G-absent:** the core-absent test (6.5).

**Steps.** "M" marks interaction with the suite's ARCH 8.3 plan.

| Step | What | Verify | M |
|---|---|---|---|
| **P0** | Baseline. Write `tools\rebuild_all.py` (still in `src\tools\ww2`), which runs the order above, and a hasher that writes `work\ww2_hashes.json` (exclusions: logs, timing lines). Run it twice. Record the sha of the 7 shared game files and of the two level folders. | Two runs give identical hashes. Any file that differs between runs is non-deterministic: list it and exclude or normalise it before going on. | Run before M8 (template order) so that M8 differences are not confused with moves. |
| **P1** | `src\tools\opforcore\paths.py` and `ledger.py`, additive, no callers yet. `console_common.py` re-exports `OPFOR` / `GAME` / `SUITE` / `run` / `sha` from it. | Unit tests on scratch copies of the 6 shared files in `work\ledgertest\` (about 60 MB): A+B install / uninstall in all six orders, plus a foreign write in between; byte-equal to the start. The Onslaught tools still import `console_common`. | **M1**: `paths` wraps `bfbc2core.paths` when it exists. **M7**: bundle ops on `fbrb.manifest` / `write_entry`. |
| **P2** | Cut core → WW2: the `build_menus.bat` registry loop (E1); the DLL reads the registry, generic sub-mode data (E3-E7); `adopt` writes `game\opfor\addons\pacific.ini` for the current install. | build_menus without the registry file gives today's no-step mainmenu sha; with it, today's sha (`0b4cf25d...`). G-DLL plus the new cases. User test: the log says sub-modes off without registration; with it, the WW2_THIRD_MODE.md section 3 test points 1-7. | none |
| **P3** | The WW2 scripts use `opforcore.paths` / `opfor_env.py`: no `HERE/../../..`, no `sys.path` into `src\tools\onslaught` or `menus`, `work\ww2` from `paths.work`. Move `atlas_infos` / `dds_decode` / `dxt5_encode` to a shared place (suite, or `opforcore` until then). | G3' identical to P0. | **M1, M3** (put `bfbc2-shader-tools` on the path explicitly, ARCH M3's recommended follow-up). Do not combine with M8. |
| **P4** | `git mv src\tools\ww2 pacific\tools`, research docs and havok461 to `pacific\research`, the DEVELOPMENT_NOTES section to `pacific\NOTES.md`, the credits split. | G3' identical. G-absent passes with `pacific\` renamed away. | none |
| **P5** | Wake and the menu on the ledger: `wake_install` registers contributions (no `.opfor-wake-orig`, no `[dev] level` write unless asked); `menu_install` registers its step (no `.opfor-pacificmenu-orig`); `names.py` uses `ledger.base`. Run `adopt` on the current game copy first. | `--plan` outputs identical to P0 (G3'). G-order on scratch copies, then on `game\` by the user. | **M7** |
| **P6** | Launcher add-on list and switch; `pacific\install.bat` / `uninstall.bat`; README pointer. | User test: switch off, restart → stock lists; switch on → Pacific War works. | none |
| **P7** | Suite moves on the add-on's code, one per commit: privates → public (M2), structured reports (M6), soundport / gridport / AssetPorter (M9), aptgraft names kept (M11). | G1 plus G3' each time. | **M2, M6, M8, M9, M11** |

Later and optional: rename `work\ww2` to `work\pacific` (a 4.1 GB move or rebuild, then G3' against the moved
baseline), and migrate console_onslaught and the import `.ps1`s onto the ledger.

### 6.5 Tests

**G-absent: OPFOR core with the add-on folder absent**
1. **Static.** A script, `src\tools\check_core.py`, fails if any tracked file outside `pacific\` mentions `pacific\`,
   `src\tools\ww2`, `work\ww2` or imports a Pacific module. After P2 it also fails if a DLL source holds the literals
   `PACIFIC`, `WAKE_ISLAND`, `BFBC2143` or `opforPacific`.
2. **Build.**
   - `build.bat` with an option to build into `build\` without copying into `game\`, so the check never touches the
     game.
   - `build_menus.bat` with a no-install option, run with no registry file and with a registry file whose add-on
     folder is missing.
   - `gamemode_rules_test.exe`.
3. **Run (user).** With no `game\opfor\addons\pacific.ini`:
   - the log says no sub-mode;
   - Offline Matches in BFBC2 and Vietnam match before P2, with Onslaught rows present;
   - with `profile.ini pacific=1` planted, Vietnam's lists are still full.

**G-order: Wake with an Onslaught level, both orders**
- Use a stage that writes the same files: `console_loading` (startup-00) or a `console_onslaught` registration
  (package.mft, bundleManifest, startup-00).
- Sequences:
  - (A) Wake install → ONS apply → Wake uninstall → ONS revert.
  - (B) ONS apply → Wake install → ONS revert → Wake uninstall.
  - (C) Wake install → ONS apply → Wake install again → Wake uninstall → ONS revert.
- Pass:
  - after each full sequence the 7 shared files equal the pre-test snapshot byte for byte;
  - mid-sequence, the other party's registration is intact (blocks, lines and entries counted);
  - no bundle is deleted while its registration remains.
- Run on scratch copies first, then once on `game\` with a game start of both levels (user).

**G1:** the suite quick tier on every step that touches the suite (P1 if it uses `bfbc2core`, P3, P7).

---

## 7. Risks and open questions

**Risks**
- **R1. The current install's state.** `adopt` must reconstruct Pacific's contributions from `.opfor-wake-orig`
  against today's files. That works only while every `.opfor-last` still matches, which is true today (3.1). Any
  other tool run before P5 can make adoption ambiguous. Take the P0 snapshot before anything else.
- **R2. Whole-entry replacements.** `Menu/shared_config.dbx` and `language_<lang>_normal.bin` are replaced whole. If
  core ever changes either (Onslaught texts, core weapon names), the two owners conflict on one entry. They then need
  a merge, not a replace: names.py's own edit applied onto the current entry.
- **R3. Pacific's changes show outside Pacific War.** The WW2 weapon entries go into *both* WeaponData and
  WeaponDataVietnam (`names.py:256-262`), and the names into every language. They are additive, but they are global
  while installed.
- **R4. Non-hermetic builds.** The WW2 builds read the installed game copy (2.1). G3' is valid only on an identical
  game state. A core stage installed between baseline and comparison makes the hashes differ for reasons unrelated
  to the move.
- **R5. Rebuild determinism is unknown** (P0 measures it). The pickles and reports may embed paths or times.
- **R6. The order of the post-steps is written down in no single place.** WW2_PORT_PLAN.md:54-59 stops at
  pictures.py. wake_ambience, wake_translate and the later `OURS` builds are documented per script only.
- **R7. Moving 45 scripts that build sys.path by hand** (91 `sys.path` lines, ARCH 1.5): P3 before P4 keeps the move
  itself mechanical.

**Questions for the user**
1. **Name and place:** is `pacific\` at the repo root right? Should it also hold future WW2 maps, or should each map
   be its own add-on?
2. **Opt-in or opt-out by default:** the proposal is opt-in. Core never installs Pacific; the user runs
   `pacific\install.bat`, which needs their BF1943 extraction anyway.
3. **DLL:** data-driven generic sub-modes in core (proposed), or a separate Pacific plugin DLL?
4. **Ledger scope:** only Pacific and the menu step now, with the Onslaught stages and the import `.ps1`s later? Or
   all core installers in the same round (DESIGN 4.9, backlog item 8)?
5. **`[dev] level`:** should installing Wake still point `opfor.ini [dev] level` at Wake, or leave the user's dev
   level alone?
6. **The licence ruling:** keep "every licence item on WW2 levels" as Pacific's data (`licence_policy=all`)?
7. **work folder:** rename `work\ww2` to `work\pacific` (4.1 GB) now, later, or never?
8. **Credits:** add the Permanent Marker font (Apache 2.0) to the credits; it is used for the menu label.
9. **Post-step order for G3':** confirm the full order, including which `wake_shaders` / `wake_translate`
   invocations count as final.
10. **The stale flag:** `game\profile.ini` has `pacific=1` now. Should the DLL fix (ignore and reset when
    unregistered) land before anything else, as a small safety step?

**Not determined (read-only audit)**
- No build, install or run was made, so the hazards H1 to H7 are traced from the code, not reproduced.
- I did not trace every function under `wake_install.build()` for writes outside `work\`.
- I did not check whether a `build_menus.bat` run today reproduces mainmenu sha `0b4cf25d...`.
