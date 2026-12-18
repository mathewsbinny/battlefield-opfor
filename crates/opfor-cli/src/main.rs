//! Pure-Rust CLI for Project OPFOR (`battlefield-opfor/`):
//! - `setup-engine` / `setup-bfbc2` : Stages stock BFBC2 -> `engine/` cleanly (read-only on source)
//! - `build-havok-template`         : Synthesizes PC Havok 5.5.0 template from BFBC2
//! - `port-bf1943` / `port-bfbc1`   : Pure-Rust console porting drivers (via `xenolith.exe`)
//! - `bfbc1-ui-parity` / `bfbc1-mainmenu` / `bfbc1-movies` / `bfbc1-sp-loaders` /
//!   `bfbc1-mp-loaders` / `bfbc1-navmeshes` : Pure-Rust BFBC1 parity pipeline
//! - `era-ui-input-parity`          : Era-isolated APT menus, minimaps, icons & KBM/gamepad parity
//! - `sync-cache` / `build-hub` / `apt-info` : Cache manifest merger, Hub chrome builder, APT inspector
//! - `ww2-assets`                   : Reassembles and verifies `assets/ww2` against its manifest

mod console_aimer;
mod console_menus;
mod datapath;
mod dbxio;
mod engine_stage;
mod era_kit_minimap;
mod era_parity;
mod era_tags;
mod fn2_fix;
mod games;
mod gm3_data;
mod input_maps;
mod install;
mod level_cache;
mod mapedit_install;
mod port;
mod preflight;
mod refs_case;
mod setup_bootstrap;
mod split_store;
mod stext_guard;
mod suite_cli;
mod verify_module;
mod xbox_copy;

pub(crate) use games::bf1943::{
    bf1943_menu, deploy1943, fonts1943, icons1943, kits1943, loc1, plus1943, recipe_cli, recolour1943, weaponicon1943,
    weapons1943, weaponvalues1943, ww2_assets, xbm5, xbm9,
};

pub(crate) use games::bfbc1::{bfbc1, bfbc1_fonts, bfbc1_ui, level_gamemode};
pub(crate) use games::bfbc2::{bfbc2_menus, stockmp_ai};

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use opfor_apt::hub::{HubPalette, write_hub_chrome_tga, write_hub_layout_toml};
use opfor_vfs::{discover_modules, merge_bundle_manifest, merge_package_mft};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return ExitCode::from(1);
    }

    let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let res = dispatch(&root, &args);

    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

fn dispatch(root: &Path, args: &[String]) -> Result<(), String> {
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Err("missing command".to_string());
    };
    // SETUP-09: an option a command does not take is an error, never ignored (the group aliases forward to a leaf
    // command, which is checked when the forwarded call arrives here)
    if !matches!(cmd, "-h" | "--help" | "help" | "bfbc2" | "bfbc1" | "bf1943") {
        opfor_vfs::cli_spec::check(cmd, &args[1..])?;
    }
    match cmd {
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        "bfbc2" => {
            let sub = args
                .get(1)
                .map(String::as_str)
                .ok_or_else(|| "usage: opfor-cli bfbc2 <setup|menus> ...".to_string())?;
            let mapped = match sub {
                "setup" => "setup-bfbc2",
                "menus" => "bfbc2-menus",
                other => return Err(format!("unknown bfbc2 subcommand `{other}`")),
            };
            let mut forwarded = Vec::with_capacity(args.len().saturating_sub(1));
            forwarded.push(mapped.to_owned());
            forwarded.extend(args.iter().skip(2).cloned());
            dispatch(root, &forwarded)
        }
        "bfbc1" => {
            let sub = args.get(1).map(String::as_str).ok_or_else(|| {
                "usage: opfor-cli bfbc1 <port|streaming|ui-parity|mainmenu|movies|cutscenes|sp-loaders|mp-loaders|navmeshes|level-gamemode|menu-fix|fonts-merge> ...".to_string()
            })?;
            let mapped = match sub {
                "port" => "port-bfbc1",
                "streaming" => "port-bfbc1-streaming",
                "ui-parity" => "bfbc1-ui-parity",
                "mainmenu" => "bfbc1-mainmenu",
                "movies" => "bfbc1-movies",
                "cutscenes" => "bfbc1-cutscenes",
                "sp-loaders" => "bfbc1-sp-loaders",
                "mp-loaders" => "bfbc1-mp-loaders",
                "navmeshes" => "bfbc1-navmeshes",
                "level-gamemode" => "bfbc1-level-gamemode",
                "menu-fix" => "bfbc1-menu-fix",
                "fonts-merge" => "bfbc1-fonts-merge",
                "era-ui" => "bfbc1-era-ui",
                other => return Err(format!("unknown bfbc1 subcommand `{other}`")),
            };
            let mut forwarded = Vec::with_capacity(args.len().saturating_sub(1));
            forwarded.push(mapped.to_owned());
            forwarded.extend(args.iter().skip(2).cloned());
            dispatch(root, &forwarded)
        }
        "bf1943" => {
            let sub = args.get(1).map(String::as_str).ok_or_else(|| {
                "usage: opfor-cli bf1943 <port|level-shaders|icons-fix|menu-fix|hud-fix|native-menu|fonts|loc-merge|navmeshes> ...".to_string()
            })?;
            let mapped = match sub {
                "port" => "port-bf1943",
                "level-shaders" => "bf1943-level-shaders",
                "icons-fix" => "bf1943-icons-fix",
                "menu-fix" => "bf1943-menu-fix",
                "hud-fix" => "bf1943-hud-fix",
                "native-menu" => "bf1943-native-menu",
                "fonts" => "bf1943-fonts",
                "loc-merge" => "bf1943-loc-merge",
                "navmeshes" => "bf1943-navmeshes",
                other => return Err(format!("unknown bf1943 subcommand `{other}`")),
            };
            let mut forwarded = Vec::with_capacity(args.len().saturating_sub(1));
            forwarded.push(mapped.to_owned());
            forwarded.extend(args.iter().skip(2).cloned());
            dispatch(root, &forwarded)
        }
        "setup-engine" => {
            let src = args
                .get(1)
                .filter(|a| !a.starts_with("--"))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Games\Battlefield Bad Company 2"));
            let sources = engine_stage::BinarySources::discover(root, bfbc1::flag_val(args, "--host"));
            cmd_setup_engine(root, &src, &sources)
        }
        "version" => {
            // what Setup compares with its own before it runs this CLI (SETUP-09)
            println!("{}", opfor_vfs::cli_spec::identity_line(env!("CARGO_PKG_VERSION")));
            Ok(())
        }
        "sync-cache" => cmd_sync_cache(root),
        "build-hub" => cmd_build_hub(root),
        "stext-check" => stext_guard::cmd_stext_check(root, &args[1..]),
        "apt-info" => match args.get(1) {
            Some(p) => cmd_apt_info(Path::new(p)),
            None => Err("usage: opfor-cli apt-info <file.res>".to_string()),
        },
        "setup-bfbc2" => port::cmd_setup_bfbc2(root, &args[1..]),
        "build-havok-template" => port::cmd_build_havok_template(&args[1..]),
        "port-bf1943" => port::cmd_port_bf1943(root, &args[1..]),
        "port-onslaught" => port::cmd_port_onslaught(root, &args[1..]),
        "bf1943-level-shaders" => port::cmd_bf1943_level_shaders(root, &args[1..]),
        "port-bfbc1" => port::cmd_port_bfbc1(root, &args[1..]),
        "port-bfbc1-streaming" => port::cmd_port_bfbc1_streaming(root, &args[1..]),
        "bfbc1-ui-parity" => bfbc1::cmd_bfbc1_ui_parity(root, &args[1..]),
        "bfbc1-mainmenu" => bfbc1::cmd_bfbc1_mainmenu(root, &args[1..]),
        "bfbc1-movies" => bfbc1::cmd_bfbc1_movies(root, &args[1..]),
        "bfbc1-cutscenes" => bfbc1::cmd_bfbc1_cutscenes(root, &args[1..]),
        "bfbc1-sp-loaders" => bfbc1::wire_bfbc1_sp_loader_movies(root),
        "bfbc1-mp-loaders" => bfbc1::wire_bfbc1_mp_loader_screens(root),
        "bfbc1-navmeshes" => bfbc1::cmd_bfbc1_navmeshes(root, &args[1..]),
        "bfbc1-level-gamemode" => level_gamemode::cmd_bfbc1_level_gamemode(root, &args[1..]),
        "era-tags" => era_tags::cmd_era_tags(root, &args[1..]),
        "kitset-capture" => kits1943::cmd_kitset_capture(&args[1..]),
        "gm3-data" => gm3_data::cmd_gm3_data(root, &args[1..]),
        "era-ui-input-parity" => era_parity::cmd_era_ui_input_parity(root, &args[1..]),
        "apt-mouse-fix" => era_parity::cmd_apt_mouse_fix(&args[1..]),
        "rename-xenon-atlases" => era_parity::cmd_rename_xenon_atlases(&args[1..]),
        "startup-strip-tombstones" => era_parity::cmd_strip_tombstones(&args[1..]),
        "bfbc1-menu-fix" => era_parity::cmd_bfbc1_menu_fix(&args[1..]),
        "bfbc2-menus" => bfbc2_menus::cmd_bfbc2_menus(root, &args[1..]),
        "console-menus" => console_menus::cmd_console_menus(&args[1..]),
        "apt-fn2-fix" => fn2_fix::cmd_apt_fn2_fix(root, &args[1..]),
        "console-refs-case" => refs_case::cmd_console_refs_case(root, &args[1..]),
        "bf1943-icons-fix" => icons1943::cmd_bf1943_icons_fix(root, &args[1..]),
        "bf1943-menu-fix" => bf1943_menu::cmd_bf1943_menu_fix(root, &args[1..]),
        "bf1943-hud-fix" => era_parity::cmd_bf1943_hud_fix(root, &args[1..]),
        "bf1943-native-menu" => era_parity::cmd_bf1943_native_menu(&args[1..]),
        "bf1943-fonts" => fonts1943::cmd_bf1943_fonts(&args[1..]),
        "bf1943-loc-merge" => loc1::cmd_bf1943_loc_merge(&args[1..]),
        "xbm9-convert" => xbm9::cmd_xbm9_convert(&args[1..]),
        "xbm5-stage" => xbm5::cmd_xbm5_stage(&args[1..]),
        "bfbc1-fonts-merge" => bfbc1_fonts::cmd_bfbc1_fonts_merge(&args[1..]),
        "era-startup-fonts" => bfbc1_fonts::cmd_era_startup_fonts(&args[1..]),
        "bfbc1-era-ui" => bfbc1_ui::cmd_bfbc1_era_ui(root, &args[1..]),
        "era-fix-font-borders" => bfbc1_fonts::cmd_era_fix_font_borders(&args[1..]),
        "apply-ai-template" => stockmp_ai::cmd_apply_ai_template(root, &args[1..]),
        "apply-sector-offsets" => stockmp_ai::cmd_apply_sector_offsets(&args[1..]),
        "bf1943-navmeshes" => stockmp_ai::cmd_bf1943_navmeshes(root, &args[1..]),
        "mp-navmeshes" => stockmp_ai::cmd_mp_navmeshes(root, &args[1..]),
        "mp-bots" => stockmp_ai::cmd_mp_bots(root, &args[1..]),
        "author-stockmp-ai" => stockmp_ai::cmd_author_stockmp_ai(root, &args[1..]),
        "extract-console-aimer" => console_aimer::cmd_extract_console_aimer(root, &args[1..]),
        "extract-console-aimers" => console_aimer::cmd_extract_console_aimers(root, &args[1..]),
        "patch-module-aimers" => console_aimer::cmd_patch_module_aimers(root, &args[1..]),
        "ww2-assets" => ww2_assets::cmd_ww2_assets(root, &args[1..]),
        "bf1943-recipe" => recipe_cli::cmd_bf1943_recipe(&args[1..]),
        "bf1943-assemble" => recipe_cli::cmd_bf1943_assemble(root, &args[1..]),
        "bf1943-weapon-audit" => weaponvalues1943::cmd_bf1943_weapon_audit(root, &args[1..]),
        "verify-module" => verify_module::cmd_verify_module(root, &args[1..]),
        "capture-baseline" => verify_module::cmd_capture_baseline(root, &args[1..]),
        "bundle-hashes" => verify_module::cmd_bundle_hashes(&args[1..]),
        "preflight" => preflight::cmd_preflight(root, &args[1..]),
        "bootstrap-cache" => setup_bootstrap::cmd_bootstrap_cache(root, &args[1..]),
        "write-manifests" => setup_bootstrap::cmd_write_manifests(root, &args[1..]),
        "vietnam-toggle" => setup_bootstrap::cmd_vietnam_toggle(root, &args[1..]),
        "suite-check" => suite_cli::cmd_suite_check(root, &args[1..]),
        "causeway-bake" => suite_cli::cmd_causeway_bake(root, &args[1..]),
        "causeway-bakes" => suite_cli::cmd_causeway_bakes(root, &args[1..]),
        "mapedit-install" => mapedit_install::cmd_mapedit_install(root, &args[1..]),
        "mapedit-uninstall" => mapedit_install::cmd_mapedit_uninstall(root, &args[1..]),
        "mapedit-list" => mapedit_install::cmd_mapedit_list(root, &args[1..]),
        "input-maps" => input_maps::cmd_input_maps(root, &args[1..]),
        "install" => install::cmd_install(root, &args[1..]),
        "uninstall" => install::cmd_uninstall(root, &args[1..]),
        other => Err(format!("unknown command `{other}`")),
    }
}

fn print_usage() {
    eprintln!(
        "opfor-cli: the Battlefield OPFOR toolchain (pure Rust)\n\
         usage:\n\
           opfor-cli setup-engine [\"C:\\Games\\Battlefield Bad Company 2\"] [--host <OPFOREngine.exe>]\n\
           opfor-cli setup-bfbc2 --bfbc2 <dir> --opfor <dir> [--host <OPFOREngine.exe>]\n\
           opfor-cli version   (prints the CLI's option-table fingerprint, which Setup checks)\n\
           opfor-cli build-havok-template <bfbc2_dir> <tpl.res>\n\
           opfor-cli port-bf1943 --xbla <pkg> --bfbc2 <dir> --opfor <dir> [--ww2-weapon-shaders donor|translated]\n\
           opfor-cli bf1943-level-shaders [--opfor <dir>] [--xenon <dir>] [--levels a,b] [--ww2-weapon-shaders donor|translated]\n\
           opfor-cli port-bfbc1 --iso <bfbc1.iso> --bfbc2 <dir> --opfor <dir> [--mode oasis|mp|sp|all]\n\
           opfor-cli port-bfbc1-streaming [--opfor <dir>] [--xenolith <exe>] [--out <file>]\n\
           opfor-cli bfbc1-ui-parity --opfor <dir> --bfbc2 <dir> [--iso <bfbc1.iso>]\n\
           opfor-cli bfbc1-mainmenu --iso <bfbc1.iso> --opfor <dir>\n\
           opfor-cli bfbc1-movies --iso <bfbc1.iso> [--opfor <dir>]\n\
           opfor-cli bfbc1-sp-loaders\n\
           opfor-cli bfbc1-mp-loaders\n\
           opfor-cli bfbc1-navmeshes --iso <bfbc1.iso> [--opfor <dir>]\n\
           opfor-cli bfbc1-level-gamemode [--check] [--opfor <dir>]\n\
           opfor-cli era-tags [--check] [--era bfbc1|bf1943|bf1943plus] [--opfor <dir>]   (bf1943plus: build BF1943+'s overlay on Vanilla)\n\
           opfor-cli kitset-capture --bundle <level-00.fbrb> [--id <id>] [--team <TeamData partition>]...   (the kit set a level holds, as a .kits file)\n\
           opfor-cli gm3-data [--check] [--opfor <dir>]\n\
           opfor-cli era-ui-input-parity --era <bfbc1|bf1943> --opfor <dir>\n\
           opfor-cli apt-mouse-fix <in.fbrb> <out.fbrb>   (OPFOR_APTCHECK=<suite bfbc2.exe> gates on aptcheck)\n\
           opfor-cli stext-check [--opfor <dir>] [--staging] [--json <file>] [<bundle or folder> ...]   (console movies' static text)\n\
           opfor-cli bfbc1-menu-fix --in <mainmenu-00.fbrb> --out <file> [--no-mouse] [--pristine <xbox mainmenu-00.fbrb>]\n\
           opfor-cli bfbc2-menus [--opfor <dir>] [--era bfbc2|vietnam] [--in <stock mainmenu-00.fbrb>] [--out <file>]\n\
           opfor-cli console-menus --game bfbc1|bf1943 --in <xbox menu .fbrb> [--out <file>] [--report <json>]\n\
           opfor-cli bf1943-native-menu --in <mainmenu-bf1943-x360.fbrb> --out <file>\n\
           opfor-cli apt-fn2-fix [--check] [--opfor <dir>] [<bundle.fbrb>...]   (converted movies' DefineFunction2 headers)\n\
           opfor-cli console-refs-case [--check] [--opfor <dir>] [--era bfbc1[,bf1943]] [<bundle.fbrb>...]   (converted partitions' references lower case, DICE's form)\n\
           opfor-cli bf1943-icons-fix [--check] [--opfor <dir>]   (BF1943's minimap icon classes as DICE's PC ones)\n\
           opfor-cli bf1943-menu-fix [--check] [--opfor <dir>] [<mainmenu-bf1943-x360.fbrb>]   (row texts, purchase row)\n\
           opfor-cli bf1943-hud-fix [--check] [--opfor <dir>]   (aliased HUD movies' members named for their entry)\n\
           opfor-cli rename-xenon-atlases <in.fbrb> <out.fbrb>\n\
           opfor-cli startup-strip-tombstones <in.fbrb> <out.fbrb>\n\
           opfor-cli bf1943-fonts --stock-package <fbrb> --bf1943-fonts <fbrb> --bf1943-overlay <build_overlay-00.fbrb> --out <fbrb>\n\
           opfor-cli bfbc1-fonts-merge --stock <Dist async/startup-00.fbrb> --bfbc1 <fonts_us-00.fbrb> --out <fbrb>\n\
           opfor-cli bfbc1-era-ui [--opfor <dir>] [--check]\n\
           opfor-cli apply-ai-template --bundle <level-00.fbrb> [--opfor <dir>] [--pack-grunt]\n\
           opfor-cli apply-sector-offsets --bundle <level-00.fbrb> --level <LEVEL> --hpd <PathData.hpd> [--layer Infantry|Vehicle]\n\
           opfor-cli author-stockmp-ai --level <mp_002> [--opfor <dir>] [--bots-per-team 8]\n\
           opfor-cli extract-console-aimer --pc <mp_common/level-00.fbrb|DefaultHaloAimer.dbx> --xbox <bundle|DefaultHaloAimer.dbx> [--set bfbc2|bf1943|onslaught|bfbc1] [--knife <file>] [--out config/<set ini>]\n\
           opfor-cli extract-console-aimers [--opfor <dir>] [--bfbc2 <dir>] [--bfbc2-xbox <iso|god|stfs|dir|bundle>] [--bf1943-xbox <p>] [--onslaught-xbox <p>] [--bfbc1-xbox <p>]   (each game's pad aimer from the player's discs)\n\
           opfor-cli patch-module-aimers [--opfor <dir>] [--bfbc2 <dir>] [--check]   (BF1943 / Onslaught / BFBC1 levels take BFBC2 PC's aimer: DICE's patched copy)\n\
           opfor-cli ww2-assets [--assets <assets/ww2>] [--out <dir>]   (verify / reassemble the WW2 source files)\n\
           opfor-cli bf1943-recipe derive|made --install <modules/bf1943> --out <dir> [--bfbc2 <dir>] [--recipes <dir>] [--targets a,b]
           opfor-cli bf1943-assemble [--opfor <dir>] --bfbc2 <dir> [--recipes <dir>] [--made <dir>] [--force] [--targets a,b] [--fill]
           opfor-cli bf1943-weapon-audit <level-00.fbrb> [--source <levels-common-00.fbrb>] [--json <file>]   (BF1943 Vanilla weapons vs BF1943's own values)
           opfor-cli verify-module <module> [--module-dir <dir>] [--cache-dir <dir>] [--oracles <dir>] [--json <file>] [--detail]\n\
           opfor-cli capture-baseline <module> [--module-dir <dir>] [--out <oracles_dir>]\n\
           opfor-cli bundle-hashes <bundle.fbrb> [--prefix <oracle folder>] [--out <file.json>]\n\
           opfor-cli preflight --bfbc2 <dir> [--opfor <dir>] [--xenolith <exe>] [--bfbc1-iso <iso>] [--bf1943-xbla <pkg>] [--min-disk-gb <n>] [--json]\n\
           opfor-cli bootstrap-cache [--opfor <dir>] [--force]\n\
           opfor-cli write-manifests [--opfor <dir>] [--era bfbc2|vietnam|bf1943|bfbc1|all]\n\
           opfor-cli vietnam-toggle --enable|--disable [--opfor <dir>]\n\
           opfor-cli input-maps [--opfor <dir>] [--out <dir>]   (per-user input map bases from the staged engine, HOST-02)\n\
           opfor-cli suite-check [--opfor <dir>] [--suite-cli <bfbc2.exe>] [--json]\n\
           opfor-cli causeway-bake <level> [--era bfbc2] [--opfor <dir>] [--suite-cli <bfbc2.exe>]\n\
           opfor-cli causeway-bakes [--era bfbc2,vietnam,bfbc1,bf1943|all] [--levels a,b] [--force] [--threads <n>] [--keep-prepared] [--opfor <dir>]   (every MP level's causeway bake)\n\
           opfor-cli install --bfbc2 <dir> [--opfor <dir>] [--bfbc1-iso <iso>] [--bf1943-xbla <pkg>] [--bfbc2-xbox <iso|god|stfs|dir|bundle>] [--bfbc1-mode oasis|mp|sp|all] [--no-vietnam] [--no-bfbc1] [--no-bf1943] [--only bfbc1,bf1943,..] [--repair] [--dry-run] [--json]\n\
           opfor-cli install --status [--opfor <dir>] [--json]\n\
           opfor-cli uninstall [--era vietnam|bfbc1|bf1943|bf1943plus|onslaught|core|all] [--keep-settings] [--opfor <dir>] [--dry-run]   (also install --uninstall; all: the folder as before the install)\n\
           opfor-cli sync-cache\n\
           opfor-cli build-hub\n\
           opfor-cli apt-info <SwfMovie.res>"
    );
}

fn cmd_setup_engine(root: &Path, src: &Path, sources: &engine_stage::BinarySources) -> Result<(), String> {
    if !src.join("BFBC2Game.exe").is_file() {
        return Err(format!("BFBC2Game.exe not found in {}", src.display()));
    }
    let engine = root.join("engine");
    let vietnam_levels = root.join("modules").join("vietnam").join("levels");
    fs::create_dir_all(&engine).map_err(|e| e.to_string())?;
    fs::create_dir_all(&vietnam_levels).map_err(|e| e.to_string())?;

    let report = engine_stage::stage_engine_binaries(src, &engine, sources)?;
    engine_stage::print_report(&report, &engine, sources);

    // the runtime files only, as setup-bfbc2 (fix5: port::stage_runtime's explicit list; the Vietnam levels go to
    // modules\vietnam\levels)
    println!(
        "Staging the stock runtime from {} -> {} ...",
        src.display(),
        engine.display()
    );
    let c = port::stage_runtime(src, root)?;
    println!(
        "  {} files copied, {} up to date, {} Vietnam level files, {} left out (under: {})",
        c.copied,
        c.up_to_date,
        c.vietnam,
        c.skipped,
        c.skipped_roots.join(", ")
    );

    cmd_sync_cache(root)?;
    Ok(())
}

pub(crate) fn cmd_sync_cache(root: &Path) -> Result<(), String> {
    let modules = discover_modules(&root.join("modules")).map_err(|e| e.to_string())?;
    println!("Discovered {} modules:", modules.len());
    let mut ledger = String::from("# Battlefield OPFOR: module ledger state\n\n");
    for m in &modules {
        let has_bundles = m.has_content_bundles();
        println!(
            "  - {:10} | enabled={:<5} | bundles={:<5} | {}",
            m.id, m.enabled, has_bundles, m.name
        );
        ledger.push_str(&format!(
            "[[module]]\nid = \"{}\"\nenabled = {}\nhas_bundles = {}\nmatchmaking_mod_id = \"{}\"\n\n",
            m.id, m.enabled, has_bundles, m.matchmaking_mod_id
        ));
    }

    let ledger_path = root.join("ledger").join("state.toml");
    if let Some(p) = ledger_path.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    fs::write(&ledger_path, ledger).map_err(|e| e.to_string())?;

    let stock_mft = root.join("engine").join("Dist").join("win32").join("package.mft");
    let cache_mft = root.join("cache").join("package.mft");
    if stock_mft.is_file() {
        let (base, added) = merge_package_mft(&stock_mft, &modules, &cache_mft).map_err(|e| e.to_string())?;
        println!("Merged cache/package.mft: {base} stock sources + {added} module sources.");
    } else {
        println!("Skipped cache/package.mft (engine/Dist/win32/package.mft not yet installed).");
    }
    // the modules' base layers (served as Dist\win32) in the engine's Dist bundle list, as package.mft's
    // `BundleTarget game:` lines name them (MENU-09: the Onslaught bases)
    let bm_added =
        merge_bundle_manifest(&root.join("cache").join("bundleManifest"), &modules).map_err(|e| e.to_string())?;
    if bm_added > 0 {
        println!("cache/bundleManifest: registered {bm_added} module base-layer bundle(s).");
    }
    // Ensure all installed console/addon levels (BFBC1, BF1943, Onslaught) are registered across
    // cache/startup-00.fbrb and per-era startup bundles (self-heals after --repair or era toggles).
    let reg = port::ensure_installed_levels_registered(root)?;
    if reg > 0 {
        println!("startup-00.fbrb: registered {reg} missing level description(s).");
    }
    // Always ensure MatchmakingModID (PACIFIC / BC1) is stamped onto all console level descriptions
    // in cache/startup-00.fbrb and per-era startup bundles (even after fresh registration or --repair).
    let tag_rep = era_tags::stamp_root(root, None, false)?;
    if tag_rep.entries_updated > 0 {
        println!(
            "era-tags: stamped {} level description(s) across startup/level bundles.",
            tag_rep.entries_updated
        );
    }
    // the shared startup overlay holds no tombstones (CA0 #13)
    let startup = root.join("cache").join("startup-00.fbrb");
    if startup.is_file() {
        let n = era_parity::strip_tombstones_file(&startup, &startup)?;
        println!("cache/startup-00.fbrb: {n} tombstones dropped.");
    }
    Ok(())
}

pub(crate) fn cmd_build_hub(root: &Path) -> Result<(), String> {
    let hub_dir = root.join("modules").join("hub");
    let pal = HubPalette::default();
    let tga = hub_dir.join("hub_chrome.tga");
    let layout = hub_dir.join("hub_layout.toml");
    write_hub_chrome_tga(&tga, &pal).map_err(|e| e.to_string())?;
    write_hub_layout_toml(&layout).map_err(|e| e.to_string())?;
    println!("Built 4-Blade Hub assets:");
    println!("  {}", tga.display());
    println!("  {}", layout.display());
    Ok(())
}

fn cmd_apt_info(path: &Path) -> Result<(), String> {
    let raw = fs::read(path).map_err(|e| e.to_string())?;
    let entries = opfor_apt::bigf::parse(&raw)?;
    println!("{}: BIGF archive ({} entries)", path.display(), entries.len());
    let apt_len = entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with(".apt"))
        .map(|e| e.data.len())
        .unwrap_or(0);
    for e in &entries {
        println!("  {:32} {:8} bytes", e.name, e.data.len());
        if e.name.to_ascii_lowercase().ends_with(".const")
            && apt_len > 0
            && let Ok(ci) = opfor_apt::swap::inspect_const(&e.data, apt_len)
        {
            println!(
                "    -> endian={}, movie_offset=0x{:x}, constants={}",
                if ci.big_endian { "BE (Xbox 360)" } else { "LE (PC)" },
                ci.movie_offset,
                ci.count
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod cli_spec_tests {
    //! SETUP-09: the option table (`opfor_vfs::cli_spec`) matches what the commands parse.
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    use opfor_vfs::cli_spec::{self, COMMANDS};

    /// `"name" => module::function(` arms of `dispatch` (leaf commands only; the group aliases map to strings).
    fn dispatch_arms() -> Vec<(String, Option<String>)> {
        let src = include_str!("main.rs");
        let body = &src[src.find("fn dispatch(").unwrap()..src.find("fn print_usage(").unwrap()];
        let mut out = Vec::new();
        let mut in_group = false;
        for line in body.lines() {
            let t = line.trim();
            // the alias tables inside the `bfbc2` / `bfbc1` / `bf1943` arms
            if t.starts_with("let mapped = match sub") {
                in_group = true;
            }
            if in_group {
                if t.starts_with("};") {
                    in_group = false;
                }
                continue;
            }
            let Some(rest) = t.strip_prefix('"') else {
                continue;
            };
            let Some((name, tail)) = rest.split_once("\" => ") else {
                continue;
            };
            if name.contains('"') || matches!(name, "bfbc2" | "bfbc1" | "bf1943") {
                continue;
            }
            let func = tail
                .split('(')
                .next()
                .and_then(|p| p.rsplit("::").next())
                .filter(|f| f.starts_with("cmd_"))
                .map(str::to_string);
            out.push((name.to_string(), func));
        }
        out
    }

    fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                rust_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }

    /// The options each function reads from its `args` (outside its file's tests): `flag_val(args, "--x")`,
    /// `flag_str`, `has_flag`, `a == "--x"`, `w[0] == "--x"`.
    fn parsed_options() -> BTreeMap<String, BTreeSet<String>> {
        let mut files = Vec::new();
        rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            let mut func = String::new();
            for line in text.lines() {
                let t = line.trim_start();
                if t.starts_with("#[cfg(test)]") {
                    break;
                }
                if let Some(i) = t.find("fn ")
                    && (i == 0 || t[..i].ends_with(' '))
                    && !t.starts_with("//")
                {
                    let name: String = t[i + 3..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if !name.is_empty() {
                        func = name;
                    }
                }
                let reads = [
                    "flag_val(args, \"--",
                    "flag_str(args, \"--",
                    "has_flag(args, \"--",
                    "a == \"--",
                    "w[0] == \"--",
                ];
                for pat in reads {
                    let mut rest = t;
                    while let Some(i) = rest.find(pat) {
                        let lit = &rest[i + pat.len() - 2..];
                        let end = lit[1..].find('"').map_or(lit.len(), |e| e + 1);
                        out.entry(func.clone()).or_default().insert(lit[..end].to_string());
                        rest = &lit[end..];
                    }
                }
            }
        }
        out
    }

    #[test]
    fn every_dispatched_command_has_an_option_table_and_back() {
        let arms = dispatch_arms();
        let names: BTreeSet<&str> = arms.iter().map(|(n, _)| n.as_str()).collect();
        for (name, _) in &arms {
            assert!(cli_spec::spec(name).is_some(), "`{name}` has no cli_spec entry");
        }
        for c in COMMANDS {
            assert!(
                names.contains(c.name),
                "cli_spec lists `{}`, which dispatch lacks",
                c.name
            );
        }
        assert!(arms.len() > 60, "parsed {} arms", arms.len());
    }

    #[test]
    fn every_option_a_command_reads_is_in_its_table() {
        let parsed = parsed_options();
        let all: BTreeSet<&str> = COMMANDS
            .iter()
            .flat_map(|c| c.values.iter().chain(c.switches).copied())
            .collect();
        // each command function's own options are in that command's table
        let mut checked = 0;
        for (name, func) in dispatch_arms() {
            let Some(func) = func else { continue };
            let spec = cli_spec::spec(&name).unwrap();
            for opt in parsed.get(&func).into_iter().flatten() {
                assert!(
                    spec.values.contains(&opt.as_str()) || spec.switches.contains(&opt.as_str()),
                    "`{name}` ({func}) reads `{opt}`, which cli_spec does not list for it"
                );
                checked += 1;
            }
        }
        assert!(checked > 100, "checked {checked}");
        // and every option any helper reads is accepted by some command
        for (func, opts) in &parsed {
            for opt in opts {
                assert!(
                    all.contains(opt.as_str()) || opt == "--help",
                    "{func} reads `{opt}`, which no command's cli_spec entry lists"
                );
            }
        }
    }

    #[test]
    fn dispatch_refuses_an_option_the_command_does_not_take() {
        let root = std::env::temp_dir();
        let args: Vec<String> = ["era-tags", "--kitsets", "bf1943-pacific", "--opfor", "x"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let err = super::dispatch(&root, &args).unwrap_err();
        assert!(err.contains("does not take option `--kitsets`"), "{err}");
        // through a group alias too
        let args: Vec<String> = ["bf1943", "navmeshes", "--froce"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let err = super::dispatch(&root, &args).unwrap_err();
        assert!(
            err.contains("`opfor-cli bf1943-navmeshes` does not take option `--froce`"),
            "{err}"
        );
        // `version` takes nothing and prints the identity
        assert!(super::dispatch(&root, &["version".to_string()]).is_ok());
        assert!(super::dispatch(&root, &["version".to_string(), "--x".to_string()]).is_err());
    }
}

#[cfg(test)]
mod encoding_tests {
    //! CODE-BUGS1: no UTF-8 text that was once read as Windows-1252 and saved again (the usage banner and the ledger
    //! header carried "\u{e2}\u{20ac}\u{201d}" for an em dash).
    use std::path::{Path, PathBuf};

    /// The second character of a two-byte UTF-8 sequence whose bytes were read as Windows-1252: 0x80-0xBF as that
    /// code page prints them.
    fn cp1252_continuation(c: char) -> bool {
        matches!(c, '\u{a0}'..='\u{bf}')
            || "\u{20ac}\u{201a}\u{192}\u{201e}\u{2026}\u{2020}\u{2021}\u{2c6}\u{2030}\u{160}\u{2039}\u{152}\u{17d}\
                \u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{2dc}\u{2122}\u{161}\u{203a}\u{153}\u{17e}\
                \u{178}"
                .contains(c)
    }

    /// The first mis-encoded spot in `text`: "\u{e2}\u{20ac}" (the lead of every U+2000-U+203F character, dashes and
    /// quotes) or "\u{c2}" / "\u{c3}" before a Windows-1252 continuation.
    fn mojibake(text: &str) -> Option<usize> {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        chars.windows(2).find_map(|w| {
            let ((at, a), (_, b)) = (w[0], w[1]);
            let bad =
                (a == '\u{e2}' && b == '\u{20ac}') || (matches!(a, '\u{c2}' | '\u{c3}') && cp1252_continuation(b));
            bad.then_some(at)
        })
    }

    fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                rust_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }

    #[test]
    fn the_detector_finds_a_mis_encoded_dash() {
        assert_eq!(mojibake("a \u{e2}\u{20ac}\u{201d} b"), Some(2));
        assert_eq!(mojibake("caf\u{c3}\u{a9}"), Some(3));
        assert_eq!(mojibake("a \u{2014} b, caf\u{e9}, \u{c3}x"), None);
    }

    #[test]
    fn no_source_file_in_the_workspace_is_mis_encoded() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        rust_files(&crates, &mut files);
        assert!(
            files.len() > 50,
            "the workspace's crates were not found from {}",
            crates.display()
        );
        let bad: Vec<String> = files
            .iter()
            .filter_map(|f| {
                let text = std::fs::read_to_string(f).ok()?;
                let at = mojibake(&text)?;
                let line = text[..at].lines().count();
                Some(format!("{}:{line}", f.display()))
            })
            .collect();
        assert!(bad.is_empty(), "UTF-8 read as Windows-1252 and saved again: {bad:?}");
    }
}
