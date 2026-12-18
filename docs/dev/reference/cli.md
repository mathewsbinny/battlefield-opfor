---
title: opfor-cli command reference
type: reference
audience: developer
status: current
owner: setup
last-reviewed: 2026-12-12
---
# opfor-cli command reference

This page lists every `opfor-cli` command with its options and its purpose. The options are those of the command table
in `crates/opfor-vfs/src/cli_spec.rs`, which `opfor-cli` checks every call against; the purposes come from each
command's code in `crates/opfor-cli/src/`.

## How options work

- Run commands from the install folder (`<install>`), or pass `--opfor <install>`. Most commands default to the current
  folder.
- An option a command does not take, an option without its value, or an extra positional argument is an error, and
  nothing runs.
- Setup refuses an `opfor-cli.exe` whose option table differs from its own: `opfor-cli version` prints the table's
  fingerprint, and Setup compares it.
- Options shown `--x <value>` take a value; options shown `--x` alone are switches. `...` means any number of
  positional arguments.

Placeholders: `<install>` is the bfo install folder; `<bfbc2>` the player's PC BFBC2 install (read only); `<iso>` the
BFBC1 Xbox 360 disc image; `<pkg>` the BF1943 Xbox Live Arcade package; `<era>` one of `bfbc2`, `vietnam`, `bfbc1`,
`bf1943`, `bf1943plus`, `onslaught` (each command lists the ones it accepts).

## Group aliases

These forward to a leaf command below, with the remaining arguments.

| Alias | Leaf command |
|---|---|
| `bfbc2 setup`, `bfbc2 menus` | `setup-bfbc2`, `bfbc2-menus` |
| `bfbc1 port`, `streaming`, `ui-parity`, `mainmenu`, `movies`, `cutscenes`, `sp-loaders`, `mp-loaders`, `navmeshes`, `level-gamemode`, `menu-fix`, `fonts-merge`, `era-ui` | `port-bfbc1`, `port-bfbc1-streaming`, `bfbc1-ui-parity`, `bfbc1-mainmenu`, `bfbc1-movies`, `bfbc1-cutscenes`, `bfbc1-sp-loaders`, `bfbc1-mp-loaders`, `bfbc1-navmeshes`, `bfbc1-level-gamemode`, `bfbc1-menu-fix`, `bfbc1-fonts-merge`, `bfbc1-era-ui` |
| `bf1943 port`, `level-shaders`, `icons-fix`, `menu-fix`, `hud-fix`, `native-menu`, `fonts`, `loc-merge`, `navmeshes` | `port-bf1943`, `bf1943-level-shaders`, `bf1943-icons-fix`, `bf1943-menu-fix`, `bf1943-hud-fix`, `bf1943-native-menu`, `bf1943-fonts`, `bf1943-loc-merge`, `bf1943-navmeshes` |

## Install, repair and uninstall

| Command | Options | Purpose |
|---|---|---|
| `install` | `--bfbc2 <bfbc2>`, `--opfor`, `--host <OPFOREngine.exe>`, `--bfbc1-iso <iso>`, `--bf1943-xbla <pkg>`, `--onslaught-dir <dir>`, `--bfbc2-xbox <iso\|god\|stfs\|dir\|bundle>`, `--bfbc1-mode oasis\|mp\|sp\|all`, `--ww2-weapon-shaders donor\|translated`, `--only <era,...>`, `--era <era>`, `--rebuild <era>[:<level>,...]`; switches `--no-vietnam`, `--no-bfbc1`, `--no-bf1943`, `--bf1943plus`, `--no-bf1943plus`, `--no-onslaught`, `--repair`, `--dry-run`, `--json`, `--status`, `--uninstall`, `--verify` | The step-graph installer that Setup runs. Each step's inputs are hashed in `ledger/step-cache.json`, so unchanged steps are skipped; BFBC1 levels have their own per-level cache (`--rebuild` forces levels, `--repair` all). `--bfbc2-xbox` (optional) runs the `console-aimers` step: BFBC2's pad aimer ini from the player's BFBC2 Xbox 360 copy. `--only` re-ports the listed eras ([re-port an era](../how-to/re-port-an-era.md)). `--status` lists what each era owns; `--uninstall [--era vietnam\|bfbc1\|bf1943\|bf1943plus\|onslaught\|core\|all]` removes it (`bf1943` also removes BF1943+; the default is `all`); `--verify` checks installed console eras against their recorded baseline. |
| `preflight` | `--bfbc2`, `--opfor`, `--xenolith <exe>`, `--bfbc1-iso`, `--bf1943-xbla`, `--min-disk-gb <n>`; switch `--json` | Checks the BFBC2 install, the tools, the sources, disk space and memory before an install. |
| `version` | none | Prints the CLI's identity and option-table fingerprint, which Setup checks. |

## Stage the BFBC2 runtime

| Command | Options | Purpose |
|---|---|---|
| `setup-engine` | `[<bfbc2>]`, `--host <OPFOREngine.exe>` | Stages the stock BFBC2 runtime and the engine host into `engine/` (the Vietnam levels into `modules/vietnam/levels/`), then runs `sync-cache`. The source is only read. |
| `setup-bfbc2` | `--bfbc2`, `--opfor`, `--host` | The same staging, with explicit source and target folders. |
| `bootstrap-cache` | `--opfor`; switch `--force` | Seeds the `cache/` overlay files from `engine/`. |
| `write-manifests` | `--opfor`, `--era bfbc2\|vietnam\|bf1943\|bfbc1\|all` | Writes each era module's `manifest.toml` through the install ledger. |
| `vietnam-toggle` | `--opfor`; switches `--enable`, `--disable` | Turns the Vietnam module on or off. |
| `sync-cache` | none | Discovers the modules, writes `ledger/state.toml`, merges `cache/package.mft` and the bundle manifest, registers installed console levels, stamps era tags and strips tombstones from `cache/startup-00.fbrb`. |
| `input-maps` | `--opfor`, `--out <dir>` | Builds the four per-user input maps (`shared`, `infantry`, `land`, `air`) from the player's BFBC2 install, as the base the host writes each era's pad layout into. |
| `build-hub` | none | Writes the hub's chrome image and layout into `modules/hub/`. |
| `build-havok-template` | `<bfbc2> <tpl.res>` | Builds the PC Havok 5.5.0 template from BFBC2, used when porting console physics. |

## Port the console games

| Command | Options | Purpose |
|---|---|---|
| `port-bfbc1` | `--iso`, `--bfbc2`, `--opfor`, `--mode oasis\|mp\|sp\|all`, `--levels <a,b>`, `--rebuild bfbc1[:<level>,...]`; switch `--skip-streaming` | Ports BFBC1's levels from the disc image through `xenolith.exe`, skipping the parts its per-level cache (`ledger/level-cache.json`) holds current ([re-port an era](../how-to/re-port-an-era.md)). |
| `port-bfbc1-streaming` | `--opfor`, `--xenolith <exe>`, `--out <file>` | Builds BFBC1's streaming sounds bundle. |
| `port-bf1943` | `--xbla`, `--bfbc2`, `--opfor`, `--recipes <dir>`, `--made <dir>`, `--ww2-weapon-shaders donor\|translated` | Ports BF1943 from the XBLA package, assembles its WW2-built bundles from the recipes, and builds its fonts, native menu and shaders. |
| `bf1943-level-shaders` | `--opfor`, `--xenon <dir>`, `--levels <a,b>`, `--ww2-weapon-shaders donor\|translated` | Rebuilds the BF1943 levels' PC shader databases from each level's kept `level-00.fbrb.ww2base`. |
| `port-onslaught` | `--source <dir>`, `--onslaught-dir <dir>`, `--bfbc2`, `--opfor` | Ports the console Onslaught levels and translates their shader databases. |
| `bf1943-recipe` | `derive\|made`, `--install <modules/bf1943>`, `--out <dir>`, `--bfbc2`, `--recipes`, `--targets <a,b>` | `derive`: writes a recipe per WW2-built bundle of an installed module (a developer step; the recipes are committed under `assets/bf1943/recipes`). `made`: copies an installed module's made entries into a made store. |
| `bf1943-assemble` | `--opfor`, `--bfbc2`, `--recipes`, `--made`, `--targets`, `--xenolith`, `--xbla-dist <dir>`; switches `--force`, `--fill` | Assembles the WW2-built bundles from the player's BFBC2 folder, the XBLA port and the made store; `--fill` first makes the made entries whose producers are ported. |
| `ww2-assets` | `--assets <assets/ww2>`, `--out <dir>` | Verifies or reassembles the WW2 source files in `assets/ww2` against their manifest. |

## Per-game menus, UI and data fixes

Commands with a `--check` switch report what they would change and write nothing.

| Command | Options | Purpose |
|---|---|---|
| `bfbc1-ui-parity` | `--opfor`, `--bfbc2`, `--iso` | Builds BFBC1's fonts, localisation and HUD bundles. |
| `bfbc1-mainmenu` | `--opfor`, `--bfbc2`, `--iso` | Ports BFBC1's main menu and Gunrack. |
| `bfbc1-movies` | `--opfor`, `--iso` | Extracts BFBC1's campaign movies. |
| `bfbc1-cutscenes` | `--opfor`, `--iso`, `--source <dir>`, `--xenolith`; switch `--force` | Converts and stages BFBC1's cutscene bundles under DICE's PC names. |
| `bfbc1-sp-loaders` | none | Wires BFBC1's campaign loading movies. |
| `bfbc1-mp-loaders` | none | Wires BFBC1's multiplayer loading screens. |
| `bfbc1-level-gamemode` | `--opfor`; switch `--check` | Sets each installed BFBC1 level's game mode from its registered description. |
| `bfbc1-era-ui` | `--opfor`; switch `--check` | Applies BFBC1's UI and input parity and loop guards. |
| `bfbc1-menu-fix` | `--in`, `--out`, `--pristine <xbox mainmenu-00.fbrb>`; switch `--no-mouse` | Fixes BFBC1's main menu bundle for the PC. |
| `bfbc1-fonts-merge` | `--stock`, `--bfbc1`, `--out` | Merges BFBC1's fonts onto the stock startup bundle. |
| `era-startup-fonts` | `--base`, `--stock`, `--era-fonts`, `--descriptors`, `--out` | Builds an era's `async/startup-00.fbrb` overlay that registers its font families. |
| `era-fix-font-borders` | `--fonts-us`, `--stock`, `--border <n>`; switch `--strip-us-fonts` | Fixes the borders of an era's font bundle against the stock one. |
| `bf1943-native-menu` | `--in`, `--out`, `--config-from` | Builds BF1943's native Xbox 360 main menu for the PC. |
| `bf1943-menu-fix` | `--opfor`, `[<bundle>...]`; switch `--check` | Fixes BF1943's menu row texts and purchase row. |
| `bf1943-hud-fix` | `--opfor`; switch `--check` | Names BF1943's aliased HUD movies' members for their entry. |
| `bf1943-icons-fix` | `--opfor`; switch `--check` | Gives BF1943's minimap icon classes DICE's PC form. |
| `bf1943-fonts` | `--stock-package`, `--bf1943-fonts`, `--bf1943-overlay`, `--out` | Builds BF1943's US fonts overlay on the stock fonts bundle. |
| `bf1943-loc-merge` | `--in`, `--overlay`, `--movies` | Merges BF1943's localisation into the shared overlay. |
| `bf1943-weapon-audit` | `<level-00.fbrb>`, `--source <levels-common-00.fbrb>`, `--json <file>` | Compares BF1943 Vanilla's installed weapons with BF1943's own values. |
| `bfbc2-menus` | `--opfor`, `--era bfbc2\|vietnam`, `--in`, `--out` | Applies the BFBC2 menu patches (offline menus) to the stock main menu and writes the era's overlay. |
| `console-menus` | `--game bfbc1\|bf1943`, `--in`, `--out`, `--report <json>`, `--dump` | Rewrites the console-only calls in BFBC1's or BF1943's Xbox menu bundle. |
| `era-ui-input-parity` | `--era bfbc1\|bf1943`, `--opfor`, `--ww2-common-out`, `--ww2-common-base`; switch `--check-only` | Builds the era's isolated menus, minimaps, icons and keyboard / pad parity. |
| `era-tags` | `--opfor`, `--era bfbc1\|bf1943\|bf1943plus`; switch `--check` | Stamps the era's matchmaking tag onto its ported level descriptions; `bf1943plus` builds BF1943+'s overlay on Vanilla. |
| `gm3-data` | `--opfor`; switch `--check` | Registers each console era's own data set and cleans the levels' licence entries. |
| `console-refs-case` | `--opfor`, `--era bfbc1[,bf1943]`, `[<bundle>...]`; switch `--check` | Lower-cases the converted partitions' references, DICE's form. |
| `apt-fn2-fix` | `--opfor`, `[<bundle>...]`; switch `--check` | Fixes converted movies' function headers. |
| `stext-check` | `--opfor`, `--json <file>`, `[<bundle or folder>...]`; switch `--staging` | Lists console movies whose static text the game cannot draw (the install's `console-movies` step). |
| `xbm9-convert` | `--in`, `--out`, `--game bf1943\|bfbc1`; switch `--drop-bc2-pages` | Converts the console menu and HUD data classes. |
| `xbm5-stage` | `--in`, `--opfor`, `--out` | Stages BF1943's Xbox 360 main menu bundle for the PC. |
| `apt-mouse-fix` | `<in.fbrb> <out.fbrb>` | Adds mouse handling to a menu bundle. |
| `rename-xenon-atlases` | `<in.fbrb> <out.fbrb>` | Renames Xbox texture atlases to their PC names. |
| `startup-strip-tombstones` | `<in.fbrb> <out.fbrb>` | Drops tombstone entries from a startup bundle. |
| `kitset-capture` | `--bundle <level-00.fbrb>`, `--id <id>`, `--team <partition>` (repeatable) | Prints the kit set a level bundle holds, in the kit-set file form. |
| `extract-console-aimer` | `--pc <file>`, `--xbox <file>`, `--set bfbc2\|bf1943\|onslaught\|bfbc1`, `--knife <file>`, `--out <file>` | Writes one console game's pad aimer ini (default `config/opfor_console_aimer.ini`, BFBC2's) from the player's PC and Xbox 360 aimer data. |
| `extract-console-aimers` | `--opfor <dir>`, `--bfbc2 <dir>`, `--bfbc2-xbox`, `--bf1943-xbox`, `--onslaught-xbox`, `--bfbc1-xbox <path>` | Writes every console game's pad aimer ini it finds data for (the paths, or the install's `work` extracts). `--bfbc2-xbox` may also be the BFBC2 Xbox 360 disc image, a Games on Demand copy (header file or `.data` folder) or an STFS package: `mp_common`'s `level-00.fbrb` is copied into `work\bfbc2\extracted` first. |
| `patch-module-aimers` | `--opfor <dir>`, `--bfbc2 <dir>`; switch `--check` | Gives BF1943's `ww2_common`, the Onslaught levels and the BFBC1 levels BFBC2 PC's aimer as DICE's last patch has it, so the mouse aims as in BFBC2. |

## Bots and navigation data

| Command | Options | Purpose |
|---|---|---|
| `mp-navmeshes` | `--opfor`, `--era <bfbc2,vietnam,bfbc1>`, `--levels <a,b>`; switch `--force` | Builds infantry and vehicle path data for every installed multiplayer level of the selected eras. |
| `mp-bots` | `--opfor`, `--era <bfbc2,vietnam,bfbc1\|all>`, `--bots-per-team <n>`; switch `--force` | Writes the bot overlays into `modules/stockmp/` for every installed multiplayer level with path data. |
| `bfbc1-navmeshes` | `--opfor`, `--iso`; switch `--force` | Upgrades BFBC1's path data to BFBC2's format and adds its sector offsets. |
| `bf1943-navmeshes` | `--opfor`; switch `--force` | Builds and wires BF1943's path data, pathfinding types and sector offsets. |
| `author-stockmp-ai` | `--level <id>`, `--opfor`, `--bots-per-team <n>` | Writes one level's bot overlay. |
| `apply-ai-template` | `--bundle <level-00.fbrb>`, `--opfor`; switch `--pack-grunt` | Applies the bot template to a level bundle. |
| `apply-sector-offsets` | `--bundle`, `--level`, `--hpd <PathData.hpd>`, `--layer Infantry\|Vehicle` | Writes a level's sector offsets from its path data. |
| `causeway-bake` | `<level>`, `--era`, `--opfor`, `--suite-cli <exe>` | Bakes a level's causeway navigation file through the tool suite into `modules/<era>/ai/levels/<level>/`. |
| `suite-check` | `--opfor`, `--suite-cli <exe>`; switch `--json` | Checks that the tool suite's CLI is present and has the version bfo expects. |

## Map editor exports

| Command | Options | Purpose |
|---|---|---|
| `mapedit-install` | `--stage <dir>`, `--opfor`, `--level`, `--era`, `--name`, `--mode`, `--max-players`, `--description`, `--game-tips`, `--loading-music`, `--bots`; switch `--force` | Installs a level exported by the tool suite's map editor into an era module. |
| `mapedit-uninstall` | `--level`, `--era`, `--opfor` | Removes an installed map editor level. |
| `mapedit-list` | `--opfor`, `--era` | Lists the installed map editor levels. |

## Verify and inspect

| Command | Options | Purpose |
|---|---|---|
| `verify-module` | `<module>`, `--module-dir`, `--cache-dir`, `--oracles`, `--json`; switch `--detail` | Checks a module's installed bundles against its baseline oracle, entry by entry. |
| `capture-baseline` | `<module>`, `--module-dir`, `--out <oracles dir>` | Records a module's baseline oracle. |
| `bundle-hashes` | `<bundle.fbrb>`, `--prefix`, `--out <file.json>` | Prints every entry's SHA-1, and the bundle's own, in the oracle's layout. |
| `apt-info` | `<SwfMovie.res>` | Lists an APT archive's entries and, for `.const` files, their byte order. |

## See also

- [Re-port an era](../how-to/re-port-an-era.md).
- [Crates](crates.md).
