# Battlefield OPFOR (`battlefield-opfor/`)

Standalone, pure-Rust modular 4-era client (**Battlefield 1943**, **BFBC2: Vietnam**, **Battlefield: Bad Company 1**, **Battlefield: Bad Company 2**) organized under the **Option B Per-Era `modules/` VFS Architecture**, with a native 4-Blade OPFOR Hub (`OPFOR.exe`) and rehosted 32-bit Frostbite host (`engine/OPFOREngine.exe`).

## Directory Layout

```text
battlefield-opfor/
├── OPFOR.exe                 # 64-bit Rust 4-Blade OPFOR Hub launcher (original BF1943/Vietnam/BFBC1/BFBC2 logos)
├── Setup.exe                 # 64-bit pure-Rust Setup & Console Porting Wizard (`opfor-setup`)
├── OPFOREngine.exe           # 32-bit pure-Rust Frostbite host (`opfor-host`)
├── opfor-cli.exe             # 64-bit pure-Rust CLI (install, preflight, bootstrap-cache, write-manifests, vietnam-toggle, setup-bfbc2, port-bf1943, port-bfbc1, bfbc1-*, era-ui-input-parity, verify-module, bundle-hashes, sync-cache, build-hub, apt-info)
├── config/                   # opfor.ini, display.ini, maps.ini, opfor.ico, launch.ini.example (launch.ini: created from it, gitignored)
├── user/                     # profile.ini, launch.ini, stats.txt, logs/
├── cache/                    # Auto-merged package.mft, bundleManifest, startup-00.fbrb, overlay-00.fbrb (+6,320 BFBC1 EN strings)
├── ledger/                   # state.toml, step-cache.json (per-step SHA-256 cache), opfor/ (`xenolith-ledger` `opfor-ledger/1` ownership & recovery store), pre-install.tsv + pre-install/ (the folder before the first install, for the uninstall)
├── engine/                   # Rehosted 32-bit engine runtime:
│   ├── OPFOREngine.exe       # Mirror of 32-bit pure-Rust host (`opfor-host`)
│   ├── frostbite.bin         # Stock Frostbite 1.5 engine payload (clean, unmodified)
│   └── Dist/ Output/ Package/# Clean stock BFBC2 PC data (untouched)
├── modules/                  # Self-contained per-era modules routed via Win32 IAT VFS
│   ├── hub/                  # 4-Blade Hub art & extracted transparent logos (`logo_bfbc2.png`, `logo_vietnam.png`)
│   ├── bf1943/               # Battlefield 1943 module (4 Pacific maps, native APT mainmenu/ingame, 52 menu PNGs, 4 UI WAVs, 8 Eurostile bitmap fonts)
│   ├── vietnam/              # BFBC2: Vietnam (`levels/nam_*` cleanly separated from engine/Package)
│   ├── bfbc1/                # Battlefield: Bad Company 1 module (8 Gold Rush MP + 7 SP missions, native APT mainmenu/Gunrack/ingame,
│   │                         # era-isolated MorganSnLining fonts, PC EA-XAS `streaming_sounds-00.fbrb`, 9 campaign Bink movies,
│   │                         # native SP loader movies & MP static loading screens, 13 HPD v2 navmeshes)
│   └── onslaught/            # Onslaught Co-op module
├── utility/                  # Pure-Rust porting & setup binaries (`opfor-cli.exe`, `xenolith.exe`)
└── crates/                   # Pure-Rust workspace
    ├── opfor-vfs/            # Option B VFS path router (era-isolated HUD/APT menus, `menu/shared/`, `streaming_sounds-00.fbrb`, `output/win32/`), 4-mode table, `package.mft` merger
    ├── opfor-apt/            # EA APT BIGF reader/writer (shared by `opfor-cli`), BE->LE `.const` converter, Hub generator
    ├── opfor-host/           # 32-bit `OPFOREngine.exe` (native APT main menus + FSCommand/XBL blade shims, 3-way KBM/Xbox/PS3 prompts & HID bridge, BF1943 Air Raid, Type 3 SP launcher, per-era save isolation, modular era-gated `levelfix/` guards)
    ├── opfor-launcher/       # 64-bit `OPFOR.exe` 4-Blade Hub
    ├── opfor-setup/          # 64-bit `Setup.exe` GUI wizard (pure-Rust native Win32 dialogs; stages BFBC2 read-only, ports BFBC1 MP/SP/UI/Movies/Navmeshes & BF1943)
    └── opfor-cli/            # 64-bit `opfor-cli.exe` (pure-Rust staging, porting, UI/input parity, and cache/hub toolchain)
```

## Key Features
- **4-Blade OPFOR Hub (`OPFOR.exe`) & Pure-Rust Setup Wizard (`Setup.exe`):** Uses original extracted transparent logos across all four blades with standardized bottom metadata plates (`Battlefield 1943` / `4 Maps`, `Battlefield: Bad Company 2 Vietnam` / `5 Maps`, `Battlefield: Bad Company` / `7 Missions · 8 Maps`, `Battlefield: Bad Company 2` / `13 Missions · 14 Maps`). `Setup.exe` orchestrates `utility/opfor-cli.exe` and `utility/xenolith.exe` with zero Python or PowerShell dependencies, supporting `Oasis`, `MpAll`, `SpAll`, and `Full` BFBC1 porting modes (automatically running mainmenu/Gunrack staging, fonts/localization, SP loader movies & MP loading screens, campaign Bink movie extraction, Kynogon HPD v1 → v2 navmesh conversion, and era UI/input parity).
- **Per-Era Savegame & Career Stats Isolation (`opfor-host/src/{imports,persistence,era_table}.rs`):** Redirects `SHGetFolderPathA/W(CSIDL_PERSONAL)` under `Documents\Battlefield OPFOR\` (`BFBC1\`, `BF1943\`, `BFBC2\`; `[paths] userdata` in `config\opfor.ini` changes the folder) and isolates per-era career & campaign stats (`user/bfbc1/`, `user/bf1943/`, while keeping BC2/Vietnam under `user/`) via `EP2`–`EP4` `EraRow` dispatch and atomic writes.
- **Native APT Menus & 3-Way KBM / Xbox / PS3 Input Parity (`opfor-host` & `opfor-cli`):** Both **BFBC1** and **BF1943** run their native EA APT `mainmenu-00.fbrb` and era-isolated `ingame-00.fbrb` bundles with device-aware `WM_SETCURSOR` handling, main-menu `FSCommand` and Xbox Live blade shims, and live 3-way KBM / Xbox / PlayStation prompt switching backed by a Win32 HID bridge.
- **Battlefield 1943 Air Raid & Pacific Gameplay (`OPFOREngine.exe`):** Exports all 52 extracted BF1943 RGBA PNGs, 4 RAM-cached UI WAVs, and 8 literal `EurostileLTStd-BoldCn` bitmap fonts with kerning pairs; registers native `TeamVehicleProjectileEntityData`, `AirRaidEffectsData`, and `ScorePartComponentData` runtime DBX classes with live `HudVehicleTrackerData` & `ScorePartComponentData` instance tracking; implements Tank Horn `[H]`, Aircraft Landing Gear `[G]` with 60 m ground-height probe, LCVP cradle release, airfield repair stations, and bunker auto-fire using lock-free mode/probe atomics.
- **Battlefield: Bad Company 1 Campaign & Multiplayer (`modules/bfbc1/`):**
  - **All 7 SP campaign missions** (`sp_01_greenacres`, `sp_02_traitor_of_zabograd`, `sp_03_crossroads`, `sp_05_par_for_the_course`, `sp_06_hot_zone`, `sp_07_pow`, `sp_08_ghost_town`) boot into live gameplay under native `START_TYPE_SINGLEPLAYER = 3` (stripping the double `"Levels/"` prefix), with authentic no-health-regen soldier tuning, native per-level SP loader movies & `SP01`–`SP08` PC EA-XAS loading music, 305 MB `vo/en-00.fbrb` voiceover, 9 extracted campaign & intro/credits Bink movies (64B → 72B Frostbite 1.5 header), and all 13 Kynogon HPD v1 → v2 navmeshes staged under `modules/bfbc1/ai/levels/`.
  - **All 8 Gold Rush MP maps** (`mp_beachhead_day1` through `mp_monastery_day2`) ported with native BFBC1 MP static loading screens (`loader-00.fbrb` & `startup-00.fbrb`, 0 donor `BinkMemory`), PC `MeshData`, Havok `4.6.1 → 5.5.0`, `AnimTreeInfo` v6 BE→LE, PC EA-XAS `Wave`s + era-isolated `streaming_sounds-00.fbrb`, GUID-protected `mp_common` overrides, and PC DX9/10/11 ShaderDBs.
  - **BFBC1 UI & Menu Parity:** Native APT `mainmenu-00.fbrb` + Gunrack staged by `Setup.exe`, era-isolated `MorganSnLining` US fonts (`modules/bfbc1/menu/shared/fonts_us-00.fbrb`, 38 entries), and +6,320 additive BFBC1 English localization strings merged into `cache/overlay-00.fbrb` (13,670 total strings).
- **Era-Gated Runtime Compatibility Guards & Hit Telemetry (`opfor-host/src/levelfix/{mod,hits,trie,havok,net,ui,render,vo}.rs`):** Installs only the guards required for the active era and instruments active detours with `levelfix/hits.rs` cumulative hit counters for `L3` zero-hit retirement ([docs/engine/host-patching/guard-retirement-manifest.md](docs/engine/host-patching/guard-retirement-manifest.md)). Through `73af5ab`, 251 obsolete guards have been retired (BFBC1 292 → 41, BF1943 39 → 15, BFBC2/Vietnam 12; 15/15 BFBC1 + 4/4 BF1943 levels verified), avoiding unnecessary overhead on stock PC eras.
- **Controller Aim Assist, MultiKill VO & AI Runtime (`opfor-host`):** Includes console `HaloAimerData` aim-assist swapping (`padaimer.rs`, [docs/engine/input.md](docs/engine/input.md)), BF1943 MultiKill VO call-out carrier (`voprobe.rs`), offline promo-code unlocks ([docs/engine/persistence.md](docs/engine/persistence.md#promotional-unlock-codes)), and `[dev]`/`[debug]` AI runtime hooks (`force_ai`, `sector_offsets`, `unit_counters`, `kill_probe`, `vo_probe`, live APT `menutree`).
- **Stock-MP Bots Layer (`opfor-cli/src/stockmp_ai.rs`):** Pure-Rust, in-memory `apply-ai-template`, `apply-sector-offsets`, and `author-stockmp-ai` commands that author non-destructive AI bot layers (`HasAI = true`, campaign grunt templates, `SSAiPlayer` spawners, `AreaOrder`s, and `SectorOffsets`) into `modules/stockmp/` without modifying `engine/` ([docs/engine/ai-navkit.md](docs/engine/ai-navkit.md)).
- **Asset Porting Stack (`../xenolith` → `utility/xenolith.exe`):** Pure-Rust Xbox 360 → PC porting toolkit supporting XEX2, STFS, XISO, `FbRB`, `{binary}` DBX (`dbx-to-xml`, `xml-to-dbx`, BFBC1 schema migration & `<item ref="null"/>` array pruning), `XenonTexture` (incl. `RES\x02` & 3D volumes), `*MeshSet`/`MeshData`, Terrain (incl. BFBC1 `256×256` & `512×512`), Havok `4.6.1 → 5.5.0`, `AnimTreeInfo` v6, Granny 2, `AimAnimation`, EA APT, XMA2 → EA-XAS (`Wave` + `streaming_sounds`), GUID-aware `dedup-fbrb`, `unwrap-bink`, `upgrade-hpd` (Kynogon HPD v1 → v2), `make-sector-offsets`, `register-level`, and Xenos → Dx9/Dx10/Dx11 shader compilation.

## Ecosystem & Standalone Packaging
- **End Users:** Download the prebuilt zip from **GitHub Releases** (published automatically by `.github/workflows/release.yml` on `v*` tags or manual `workflow_dispatch`), extract it, and run **`Setup.exe`** with your own legal copies of BFBC2 PC, BFBC1 Xbox 360 ISO, and/or BF1943 XBLA. The release zip bundles `Setup.exe`, `OPFOR.exe`, `OPFOREngine.exe`, `utility/opfor-cli.exe`, `utility/xenolith.exe`, `config/`, `assets/`, and licences. **No `bfbc2-tool-suite`, Python, or .NET/C# runtime is required.**
- **Re-porting an era after a xenolith change (round PORT-FRESH1):** put the new `utility/xenolith.exe` (built from
  the rev pinned in `crates/opfor-cli/Cargo.toml`, `--no-default-features --features frostbite,xma`) and
  `utility/opfor-cli.exe` in place, then
  `utility\opfor-cli.exe install --only bfbc1,bf1943 --bfbc2 <BFBC2> --bfbc1-iso <iso> --bf1943-xbla <pkg>`.
  `--only` runs just those eras' steps (plus preflight, `gm3-data`, `console-movies`, `sync-cache`, and `mp-navmeshes` to re-wire BFBC1's MP
  navmeshes); the step cache re-runs every step whose tool changed. `console-movies` refuses the install while any
  BFBC1 / BF1943 / Onslaught movie has static text the game cannot draw (a conversion older than xenolith 20036d4;
  `opfor-cli stext-check` lists them). Manifests, menus and the other modules are left
  alone. BF1943 levels: an install that already holds a WW2 pipeline level keeps it (`level-00.fbrb.ww2base`) and
  only rebuilds its shader databases. A fresh install assembles the 24 WW2-built bundles (the levels' rebuild
  bases, ww2_common, the on-demand awards) from `assets/bf1943/recipes` (round BF43-SETUP-01: every entry from the
  stock BFBC2 folder, the XBLA port, or the made store `work/bf1943/made`, each checked by SHA-1); until the WW2
  producers are ported to Rust the made store must be filled (`opfor-cli bf1943-recipe made` from an earlier
  install), else `port-bf1943` stops after the XBLA port and names the producers missing.
  Times measured on the 15 GB development PC (2026-12-04): BFBC1 about 4.6 min per level (all 15: about 70 min),
  its era steps about 13 min, streaming sounds 2-3 min (needs about 5 GB of free RAM: xenolith builds the 3.2 GB
  bundle in memory); BF1943 re-import about 17 min (level shaders about 3 min per level).
- **Uninstall (round UNINSTALL-RESTORE):** `utility\opfor-cli.exe uninstall --era all` (the same as
  `install --uninstall --era all`, and Setup's Uninstall with *All Eras*) returns the folder to exactly what it was before
  Setup first ran in it: every file an install step wrote is in the install ledger (the core steps `stage-engine`,
  `bootstrap-cache`, `input-maps`, `build-hub`, `bfbc2-menus` and `sync-cache` record theirs under their own owners,
  `opfor:core:<step>`), so each goes back to the bytes it had before the install, or is removed when it is new; what
  the first install found under `engine\`, `cache\`, `modules\`, `work\` and `user\` and the `config\` settings
  files is recorded in `ledger\pre-install.tsv` (with copies of their bytes), so everything the engine and the eras
  wrote there since goes too (logs, flags, work files) and the recorded files come back; `ledger\` itself is removed
  last. `--keep-settings` (Setup's *Keep settings & saves* box, ticked by default) keeps the player's settings and
  saves exactly as they are: `config\opfor.ini`, `config\display.ini`, `config\maps.ini`, `config\launch.ini`,
  `config\opfor_console_aimer.ini`, and everything under `user\` except `user\logs\` (`profile.ini`, `stats.txt`,
  `stats_campaign.txt` and each era's folder of them, `eras\`, `base_bfbc2\`, `onslaught_times.ini`). The stock BFBC2
  folder is never written, and the game's own settings and key bindings under
  `Documents\Battlefield OPFOR\<era>` (the default `[paths] userdata`) are outside the folder and stay. `--dry-run`
  counts what it would do and writes nothing. An install made before this round gets
  its pre-install record at its next install or repair: its `engine\`, `cache\`, `modules\` and `user\` are then taken
  as the installer's and the game's, its `work\` is left as it is, and `config\` comes back to what it was at that run;
  with no record at all, `config\` and `work\` are left as they are.
- **Uninstall one era (round UNINSTALL-ERAS):** `opfor-cli uninstall --era bfbc1|bf1943|bf1943plus|onslaught|vietnam`
  leaves the folder as an install without that era would have it. Every era port step (the BFBC1, BF1943 and
  Onslaught steps) records what it wrote under its own owner, `opfor:<era>:<step>`; the core steps that write into
  the eras' modules (`gm3-data`, `console-movies`, `mp-navmeshes`, `mp-bots`, and `sync-cache`'s level registrations)
  record a write under `modules\<era>\` as that era's (`opfor:bfbc1:mp-navmeshes`) and the rest as the core's. A
  step that rewrites a file another era or the core holds (the shared `cache\` startup and localization bundles,
  `cache\bundleManifest`, another era's startup) puts a layer on it, so the uninstall gives the file back as the
  other owner left it; where another era's layer sits on top (BF1943's kit set over BFBC1's level registration), the
  era's own change is taken out entry by entry (bundles) or line by line (text) and the rest is kept (if both eras
  changed the same entry the uninstall stops before writing anything and names the era to take out first). A file
  the era made goes with what other eras put on it, the era's manifest is left as an install without it writes it
  (`enabled = false`), the folders it leaves empty go, and `sync-cache` runs again. An install made before this
  round adopts an era's module files at the next repair of that era; until then `--era all` still removes them.
- **Ecosystem Architecture:** `battlefield-opfor` stays 100% MIT-licensed while keeping `utility/xenolith.exe` as the separate LGPL-2.1 process boundary for XMA2 audio decoding. See `docs/ECOSYSTEM_ROADMAP.md` in the xenolith repository for the shared `xenolith` MIT format foundation and the planned game-agnostic `frostbite-tool-suite` (supporting native BFBC2/OPFOR, BF1943, BFBC1, and MoH 2010 MP map & mod authoring).

## Build & Test Commands

`rust-toolchain.toml` pins the toolchain (Rust 1.100.0 with the `i686-pc-windows-msvc` target); rustup installs it on
the first cargo command. `.github/workflows/checks.yml` runs the checks below on GitHub: the lock without a patch,
fmt (`rustfmt.toml`: max_width 120, as the sibling repos), clippy, the tests, the `--locked` 64-bit build and the
32-bit host / dll build; its `test-i686` job runs the 32-bit tests of opfor-host and opfor-bots (the shipped
OPFOREngine.exe and opfor_bots.dll are 32-bit: the SEH guards, net_guard's in-place offline proof and the other
`target_arch = "x86"` tests run only there).

```powershell
# Run all unit tests (64-bit), then the 32-bit host and bot tests
cargo test
cargo test --target i686-pc-windows-msvc -p opfor-host -p opfor-bots

# Build 64-bit Hub launcher, Setup wizard, and CLI
cargo build --release -p opfor-launcher -p opfor-setup -p opfor-cli

# Build the 32-bit engine host (the old dinput8.dll proxy, opfor-dll, was retired in round HK1a;
# Setup removes a deployed copy, and the host loads the system's DINPUT8),
# with its bot code, opfor_bots.dll (round HOST-11), which ships beside OPFOREngine.exe; then check the room the
# host image has left below the game's image (at least 256 KB)
cargo build --release --target i686-pc-windows-msvc -p opfor-host -p opfor-bots
pwsh crates/opfor-host/tools/host_headroom.ps1
```

### Game-data tests (the BFO_ROOT tier)

Tests that need a real install or game files are marked `#[ignore = "game: <what it reads>"]`, so `cargo test` and CI
list them as **ignored** rather than letting them return early and pass. They run only on request, against an install:

```powershell
$env:BFO_ROOT = 'C:\path\to\battlefield-opfor'   # a checkout with its install (engine\, modules\)
pwsh tools/game_tier.ps1                          # = cargo test --locked --workspace -- --ignored, minus the skips
```

- `BFO_ROOT` is required; tests that read only the install (the baked MP_005 `.cwnav` of the causeway real-level
  tests, the pending patch sites' `engine\frostbite.bin`) take their data from it.
- Tests that read one particular file also need their own variable, named in the ignore reason (for example
  `OPFOR_BFBC2_MENU=<stock mainmenu-00.fbrb>`, `OPFOR_ICONS_STOCK`, `OPFOR_CONSOLE_MENU_BFBC1`). `game_tier.ps1`
  skips a test whose variable is unset and prints it as `SKIPPED`; `-List` prints the skips without running.
- Inside the tier a missing input fails the test with the variable to set (`opfor_vfs::game_tier`); nothing passes
  without reading its data.
- A new data-dependent test: `#[ignore = "game: ..."]`, inputs through `opfor_vfs::game_tier::{root, path, var}`,
  and a line in `tools/game_tier.ps1` if it reads a variable of its own.

### Building against a local xenolith checkout

`opfor-cli` depends on xenolith's crates by git, pinned to one `rev` in `crates/opfor-cli/Cargo.toml`, and the
committed `Cargo.lock` resolves them from that git source. A clean clone builds with `cargo build --locked`.

To try uncommitted xenolith changes, put a patch in `.cargo/config.toml` (gitignored, never committed):

```toml
[patch."https://github.com/<owner>/xenolith.git"]   # the URL in crates/opfor-cli/Cargo.toml
x360-containers = { path = "../xenolith/platform/x360-containers" }
x360-frostbite = { path = "../xenolith/engines/frostbite" }
xenolith-ledger = { path = "../xenolith/platform/xenolith-ledger" }
```

With the patch on, cargo rewrites `Cargo.lock` with path entries (the `x360-*` packages lose their `source` line).
**Never commit that lock.** Before committing:

1. remove or rename `.cargo/config.toml` (and check that no parent folder has one);
2. `git checkout Cargo.lock` (or, after a real dependency change, let cargo re-resolve it without the patch);
3. `cargo metadata --locked --format-version 1 > NUL` must succeed, and `cargo test -p opfor-cli --test lockfile`
   must pass. The test fails on a lock written with the patch, so `cargo test` catches it too; CI runs both.

To take new xenolith code for good, it must be on xenolith's public remote first; then bump the `rev` in
`crates/opfor-cli/Cargo.toml` and run `cargo update -p x360-containers -p x360-frostbite -p xenolith-ledger` without the patch.
