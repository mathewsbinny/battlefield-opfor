//! Setup end to end (round TEST-GAPS1): `opfor-cli install`'s core scope run through the installer's own steps on a
//! synthetic stock BFBC2 tree, then re-planned (cached), repaired after a deleted output, interrupted mid-commit
//! (ledger crash recovery) and uninstalled (`--uninstall --era all`): the folder ends byte for byte as it was before the
//! install, or with only the player's settings and saves left (`--keep-settings`, round UNINSTALL-RESTORE); the game
//! tier runs the same on the real stock game into a temporary folder.
//!
//! Out of scope here: the steps that need EA data to do anything (`bfbc2-menus` needs the stock main menu bundle,
//! `input-maps` DICE's input partitions in `startup-00.fbrb`, `mp-navmeshes` / `mp-bots` / `gm3-data` /
//! `console-movies` and every era port need levels or console sources). The game tier adds `input-maps` and
//! `bfbc2-menus`.

use super::*;
use crate::bfbc1::{FbrbEntry, read_fbrb, write_fbrb};

struct Tmp(PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tmp(tag: &str) -> Tmp {
    let p = std::env::temp_dir().join(format!("opfor-e2e-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Tmp(p)
}

/// Every file under `root`, relative, `/`-separated.
fn files_under(root: &Path) -> BTreeSet<String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.insert(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(root, root, &mut out);
    out
}

fn put(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// A stub PE: `MZ` and padding (preflight reads the header and hashes it; under 64 KiB, so no `contract` run).
fn stub_pe(tag: &[u8]) -> Vec<u8> {
    let mut b = b"MZ".to_vec();
    b.resize(128, 0);
    b.extend_from_slice(tag);
    b
}

const STOCK_MFT: &str = "// synthetic stock package.mft\nBundleSource Dist/win32/overlay-00.fbrb\n";
const TOMBSTONE: &str = "Levels/Gone/gone.dbx";

/// A synthetic stock BFBC2 folder: the exe, a runtime DLL, the four Dist / Package files bootstrap-cache seeds,
/// `package.mft`, and files staging must leave out (the updater, `Support\`).
fn synthetic_stock(bfbc2: &Path) {
    put(&bfbc2.join("BFBC2Game.exe"), &stub_pe(b"stock"));
    put(&bfbc2.join("binkw32.dll"), b"bink");
    put(&bfbc2.join("BFBC2Updater.exe"), &stub_pe(b"updater"));
    put(&bfbc2.join("Support").join("readme.txt"), b"not runtime");
    let win32 = bfbc2.join("Dist").join("win32");
    put(&win32.join("package.mft"), STOCK_MFT.as_bytes());
    put(
        &win32.join("bundleManifest"),
        b"overlay\t00000000-0000-0000-0000-000000000000\t1\n",
    );
    for name in ["build_overlay-00.fbrb", "overlay-00.fbrb"] {
        write_fbrb(
            &win32.join(name),
            2,
            &[FbrbEntry::new("Test/overlay.dbx", "<non-resource>", b"o".to_vec())],
            false,
        )
        .unwrap();
    }
    // the stock startup bundle carries a tombstone: sync-cache drops it from the cache copy (CA0 #13)
    write_fbrb(
        &bfbc2.join("Package").join("async").join("startup-00.fbrb"),
        2,
        &[
            FbrbEntry::new("Test/plain.dbx", "<non-resource>", b"plain".to_vec()),
            FbrbEntry::marker(TOMBSTONE),
        ],
        false,
    )
    .unwrap();
}

fn opts_for(bfbc2: &Path, opfor: &Path, host: Option<PathBuf>) -> InstallOpts {
    InstallOpts {
        bfbc2: bfbc2.to_path_buf(),
        opfor: opfor.to_path_buf(),
        host,
        bfbc1_iso: None,
        bf1943_xbla: None,
        onslaught_dir: None,
        bfbc2_xbox: None,
        bfbc1_mode: "all".into(),
        ww2_weapon_shaders: "donor".into(),
        enable_vietnam: true,
        enable_bfbc1: false,
        enable_bf1943: false,
        enable_onslaught: false,
        enable_bf1943plus: false,
        only: Vec::new(),
        repair: false,
        rebuild: Vec::new(),
        dry_run: false,
        json: false,
    }
}

/// Preflight with the installer's checks (disk floor lowered for the fixture: CI runners' C: may hold less than the
/// 14 GiB a real install needs).
fn preflight(opts: &InstallOpts, min_disk: Option<u64>, xenolith: Option<PathBuf>) {
    let rep = run_preflight(&PreflightOpts {
        bfbc2: opts.bfbc2.clone(),
        opfor: opts.opfor.clone(),
        xenolith,
        bfbc1_iso: None,
        bf1943_xbla: None,
        min_disk_bytes: min_disk,
    });
    let fails: Vec<_> = rep.items.iter().filter(|i| i.level == Level::Fail).collect();
    assert!(fails.is_empty(), "preflight: {fails:?}");
}

/// Runs `ids` as `run_plan` does: each step (with the pre-install record and the core steps' capture), then its input
/// hash cached.
fn run_steps(opts: &InstallOpts, ids: &[&str]) {
    let mut cache = StepCache::load(&opts.opfor);
    for &id in ids {
        run_step(id, opts).unwrap_or_else(|e| panic!("{id}: {e}"));
        let spec = INSTALL_GRAPH.iter().find(|s| s.id == id).unwrap();
        cache
            .entries
            .insert(id.to_string(), step_hash_and_outputs(spec, opts).0);
        cache.save(&opts.opfor).unwrap();
    }
}

fn action(opts: &InstallOpts, id: &str) -> StepAction {
    let plan = plan_install(opts, &StepCache::load(&opts.opfor)).unwrap();
    plan.iter().find(|s| s.spec.id == id).unwrap().action
}

/// A folder's files (relative path, bytes) and folders.
type Tree = (BTreeMap<String, Vec<u8>>, BTreeSet<String>);

/// Every file under `root` with its bytes, and every folder.
fn tree(root: &Path) -> Tree {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>, dirs: &mut BTreeSet<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if p.is_dir() {
                dirs.insert(rel);
                walk(root, &p, files, dirs);
            } else {
                files.insert(rel, fs::read(&p).unwrap());
            }
        }
    }
    let (mut files, mut dirs) = (BTreeMap::new(), BTreeSet::new());
    walk(root, root, &mut files, &mut dirs);
    (files, dirs)
}

/// The files that differ between two trees (added, removed or changed).
fn differing(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> BTreeSet<String> {
    a.keys()
        .chain(b.keys())
        .filter(|k| a.get(*k) != b.get(*k))
        .cloned()
        .collect()
}

/// Every owner the installer records files under.
fn owners() -> Vec<&'static str> {
    let mut o: Vec<&str> = [
        EraScope::Core,
        EraScope::Vietnam,
        EraScope::Bfbc1,
        EraScope::Bf1943,
        EraScope::Bf1943Plus,
        EraScope::Onslaught,
    ]
    .iter()
    .map(|s| s.ledger_owner())
    .collect();
    o.push(crate::plus1943::LEDGER_OWNER);
    o.extend(restore::CAPTURE_OWNERS);
    o
}

fn ledger_files(opfor: &Path) -> Vec<String> {
    let led = open_ledger(opfor).unwrap();
    owners().iter().flat_map(|o| led.owner_files(o).unwrap()).collect()
}

const MANIFESTS: [&str; 5] = [
    "modules/bfbc2/manifest.toml",
    "modules/vietnam/manifest.toml",
    "modules/bfbc1/manifest.toml",
    "modules/bf1943/manifest.toml",
    "modules/onslaught/manifest.toml",
];

/// The core steps that run on synthetic data, in graph order.
const CORE_SYNTHETIC: [&str; 5] = [
    "stage-engine",
    "write-manifests",
    "bootstrap-cache",
    "build-hub",
    "sync-cache",
];

const SHIPPED_OPFOR_INI: &[u8] = b"[paths]\r\nengine = engine\r\n";
const OWN_HUB_LAYOUT: &[u8] = b"# a Hub layout that was there before the install\n";

/// What a fresh bfo folder brings (xenolith, the built host, the shipped `config\` files), plus one file the install
/// replaces (`modules\hub\hub_layout.toml`, written by build-hub) and an empty folder: both must come back.
fn synthetic_bfo(opfor: &Path) {
    put(&opfor.join("utility").join("xenolith.exe"), &stub_pe(b"xenolith"));
    put(&opfor.join("utility").join("OPFOREngine.exe"), &stub_pe(b"host"));
    put(&opfor.join("config").join("opfor.ini"), SHIPPED_OPFOR_INI);
    put(&opfor.join("config").join("display.ini"), b"[display]\nwidth = 1280\n");
    put(
        &opfor.join("modules").join("hub").join("hub_layout.toml"),
        OWN_HUB_LAYOUT,
    );
    fs::create_dir_all(opfor.join("modules").join("mine")).unwrap();
}

/// What playing writes after the install: the Hub's settings, the host's saves, logs and flags.
const PLAYED_SETTINGS: [&str; 6] = [
    "config/display.ini",
    "config/launch.ini",
    "config/opfor.ini",
    "user/eras/bf1943/console_state.ini",
    "user/profile.ini",
    "user/stats.txt",
];

fn play(opfor: &Path) {
    put(&opfor.join("config").join("display.ini"), b"[display]\nwidth = 1920\n");
    put(&opfor.join("config").join("launch.ini"), b"name = Player\n");
    put(
        &opfor.join("config").join("opfor.ini"),
        b"[paths]\r\nengine = engine\r\n[dev]\r\nx = 1\r\n",
    );
    put(&opfor.join("user").join("profile.ini"), b"[profile]\nname=Player\n");
    put(&opfor.join("user").join("stats.txt"), b"score=250\n");
    put(&opfor.join("user/eras/bf1943/console_state.ini"), b"[state]\n");
    put(&opfor.join("user/logs/opfor_host.log"), b"log\n");
    put(&opfor.join("cache").join("engine_ready.flag"), b"ready\n");
}

/// A core install of the synthetic stock tree into a synthetic bfo folder: (options, the folder before the install).
fn core_install(t: &Tmp) -> (InstallOpts, Tree) {
    let (bfbc2, opfor) = (t.0.join("bfbc2"), t.0.join("opfor"));
    synthetic_stock(&bfbc2);
    synthetic_bfo(&opfor);
    let before = tree(&opfor);
    let opts = opts_for(&bfbc2, &opfor, None);
    preflight(&opts, Some(1), None);
    run_steps(&opts, &CORE_SYNTHETIC);
    (opts, before)
}

#[test]
fn a_synthetic_core_install_caches_repairs_recovers_and_uninstalls() {
    let t = tmp("core");
    let (bfbc2, opfor) = (t.0.join("bfbc2"), t.0.join("opfor"));
    synthetic_stock(&bfbc2);
    synthetic_bfo(&opfor);
    let (before_files, before_dirs) = tree(&opfor);
    let opts = opts_for(&bfbc2, &opfor, None);

    // fresh install
    preflight(&opts, Some(1), None);
    run_steps(&opts, &CORE_SYNTHETIC);
    let engine = opfor.join("engine");
    assert_eq!(
        fs::read(engine.join("frostbite.bin")).unwrap(),
        stub_pe(b"stock"),
        "payload = the stock exe"
    );
    assert_eq!(
        fs::read(engine.join("OPFOREngine.exe")).unwrap(),
        stub_pe(b"host"),
        "the built host"
    );
    assert!(engine.join("binkw32.dll").is_file());
    assert!(
        !engine.join("BFBC2Updater.exe").exists() && !engine.join("Support").exists(),
        "not runtime: left out"
    );
    for m in MANIFESTS {
        assert!(opfor.join(m).is_file(), "{m}");
    }
    let led_files = ledger_files(&opfor);
    for m in MANIFESTS {
        assert!(led_files.iter().any(|f| f == m), "{m} is ledger-owned: {led_files:?}");
    }
    // UNINSTALL-RESTORE: every file the core steps wrote is ledger-owned (the pre-install record and the step cache are
    // the installer's own state, removed last)
    let owned: BTreeSet<String> = led_files.iter().map(|f| f.to_ascii_lowercase()).collect();
    let unowned: Vec<String> = files_under(&opfor)
        .into_iter()
        .filter(|f| !before_files.contains_key(f) && !f.starts_with("ledger/"))
        .filter(|f| !owned.contains(&f.to_ascii_lowercase()))
        .collect();
    assert!(unowned.is_empty(), "written outside the ledger: {unowned:?}");
    let led = open_ledger(&opfor).unwrap();
    assert_eq!(
        led.holders("modules/hub/hub_layout.toml").unwrap(),
        ["opfor:core:build-hub"]
    );
    assert_eq!(
        fs::read(led.original("modules/hub/hub_layout.toml").unwrap().unwrap()).unwrap(),
        OWN_HUB_LAYOUT,
        "the replaced file's bytes are kept"
    );
    assert!(
        led.holders("ledger/state.toml").unwrap() == ["opfor:core:sync-cache"]
            && led.holders("cache/package.mft").unwrap() == ["opfor:core:sync-cache"]
    );
    // sync-cache rewrote bootstrap-cache's startup overlay (the tombstone dropped): restated, not taken over
    assert_eq!(
        led.holders("cache/startup-00.fbrb").unwrap(),
        ["opfor:core:bootstrap-cache"]
    );
    assert!(
        led.status().unwrap().iter().all(|l| l.ends_with(" ok")),
        "{:?}",
        led.status().unwrap()
    );
    drop(led);
    let mft = fs::read_to_string(opfor.join("cache").join("package.mft")).unwrap();
    // the stock lines first (the merge may change line endings)
    assert!(mft.lines().zip(STOCK_MFT.lines()).all(|(a, b)| a == b), "{mft:?}");
    for seed in [
        "startup-00.fbrb",
        "build_overlay-00.fbrb",
        "bundleManifest",
        "overlay-00.fbrb",
    ] {
        assert!(opfor.join("cache").join(seed).is_file(), "{seed}");
    }
    // the shared startup overlay holds no tombstone; the staged stock bundle keeps it
    let names = |p: &Path| -> Vec<(String, String)> {
        read_fbrb(p)
            .unwrap()
            .1
            .into_iter()
            .map(|e| (e.name, e.type_name))
            .collect()
    };
    let cache_startup = names(&opfor.join("cache").join("startup-00.fbrb"));
    assert!(cache_startup.iter().all(|(n, _)| n != TOMBSTONE), "{cache_startup:?}");
    assert!(cache_startup.iter().any(|(n, _)| n == "Test/plain.dbx"));
    let staged = names(&engine.join("Package").join("async").join("startup-00.fbrb"));
    assert!(
        staged.iter().any(|(n, t)| n == TOMBSTONE && t == "*deleted*"),
        "{staged:?}"
    );
    for f in ["hub_layout.toml", "hub_chrome.tga"] {
        assert!(opfor.join("modules").join("hub").join(f).is_file(), "{f}");
    }
    // input-maps needs DICE's input partitions: not run here, and the post-install check says so
    assert_eq!(missing_input_bases(&opfor).len(), opfor_vfs::inputmap::USER_MAPS.len());

    // a re-plan: the steps with outputs are cached
    for id in ["stage-engine", "write-manifests", "bootstrap-cache", "build-hub"] {
        assert_eq!(action(&opts, id), StepAction::SkipCached, "{id}");
    }
    assert_eq!(action(&opts, "preflight"), StepAction::Run, "preflight always runs");
    assert_eq!(action(&opts, "bfbc1-port"), StepAction::SkipOptOut);

    // repair: a deleted output re-runs its step, which puts it back
    let overlay = opfor.join("cache").join("overlay-00.fbrb");
    let overlay_bytes = fs::read(&overlay).unwrap();
    fs::remove_file(&overlay).unwrap();
    assert_eq!(action(&opts, "bootstrap-cache"), StepAction::Run);
    run_steps(&opts, &["bootstrap-cache"]);
    assert_eq!(fs::read(&overlay).unwrap(), overlay_bytes);
    assert_eq!(action(&opts, "bootstrap-cache"), StepAction::SkipCached);
    let manifest = opfor.join("modules/vietnam/manifest.toml");
    let manifest_bytes = fs::read(&manifest).unwrap();
    fs::remove_file(&manifest).unwrap();
    assert_eq!(action(&opts, "write-manifests"), StepAction::Run);
    run_steps(&opts, &["write-manifests"]);
    assert_eq!(
        fs::read(&manifest).unwrap(),
        manifest_bytes,
        "a ledger-owned file deleted by hand is rewritten"
    );

    // ledger crash recovery: a commit that dies at its first game-file write is rolled back by the next open
    let bfbc2_manifest = opfor.join("modules/bfbc2/manifest.toml");
    let good = fs::read(&bfbc2_manifest).unwrap();
    {
        let mut led = open_ledger(&opfor).unwrap();
        led.set_hook(Some(Box::new(|label: &str| {
            if label.starts_with("game ") {
                Err(xenolith_ledger::ledger::Interrupt::Crash)
            } else {
                Ok(())
            }
        })));
        let r = led.install(
            EraScope::Core.ledger_owner(),
            &[("modules/bfbc2/manifest.toml".to_string(), b"half-written".to_vec())],
            false,
            "TEST-GAPS1 crash",
            false,
        );
        assert!(matches!(r, Err(xenolith_ledger::ledger::LedgerError::Crashed)), "{r:?}");
    }
    let root = opfor.join("ledger").join("opfor");
    assert!(root.join(".txn.json").is_file(), "the crash leaves the journal");
    // the crashed process is gone: its lock names a pid that does not exist
    fs::write(
        root.join(".lock"),
        br#"{"pid": 4000000000, "started": "2026-12-11T00:00:00Z"}"#,
    )
    .unwrap();
    drop(open_ledger(&opfor).unwrap());
    assert!(!root.join(".txn.json").exists() && !root.join(".lock").exists());
    assert_eq!(
        fs::read(&bfbc2_manifest).unwrap(),
        good,
        "rolled back to the committed manifest"
    );

    // a dry run writes nothing
    play(&opfor);
    let played = tree(&opfor);
    let dry = uninstall_eras(&opfor, "all", false, true).unwrap();
    assert!(dry[0].contains("would be"), "{dry:?}");
    assert_eq!(tree(&opfor), played, "a dry run changed the folder");

    // uninstall everything: the folder is as it was before the install, byte for byte
    let actions = uninstall_eras(&opfor, "all", false, false).unwrap();
    println!("{actions:?}");
    let (after_files, after_dirs) = tree(&opfor);
    let diff = differing(&before_files, &after_files);
    assert!(
        diff.is_empty(),
        "uninstall --era all left the folder different: {diff:?}"
    );
    assert_eq!(after_dirs, before_dirs, "folders");
    assert_eq!(
        fs::read(opfor.join("modules/hub/hub_layout.toml")).unwrap(),
        OWN_HUB_LAYOUT,
        "the replaced original is back"
    );
    assert!(!opfor.join("ledger").exists(), "the ledger goes last");
}

/// `--keep-settings`: everything the install wrote goes, the settings and saves stay exactly as the player left them,
/// and nothing else differs from the folder before the install (the logs and the engine's flag go).
#[test]
fn uninstall_keep_settings_leaves_only_the_settings_and_saves() {
    let t = tmp("keep");
    let (opts, (before_files, _)) = core_install(&t);
    let opfor = opts.opfor.clone();
    play(&opfor);
    let (played, _) = tree(&opfor);
    let mut args: Vec<String> = ["uninstall", "--era", "all", "--keep-settings", "--opfor"]
        .iter()
        .map(|a| (*a).to_string())
        .collect();
    args.push(opfor.display().to_string());
    opfor_vfs::cli_spec::check("uninstall", &args[1..]).unwrap();
    crate::dispatch(&t.0, &args).unwrap();
    let (after, _) = tree(&opfor);
    let diff = differing(&before_files, &after);
    assert_eq!(
        diff.iter().map(String::as_str).collect::<Vec<_>>(),
        PLAYED_SETTINGS,
        "only the settings and saves differ from the folder before the install"
    );
    for f in &diff {
        assert_eq!(after.get(f), played.get(f), "{f} is kept as the player left it");
        assert!(restore::is_setting(f), "{f}");
    }
    for gone in ["user/logs/opfor_host.log", "cache/engine_ready.flag"] {
        assert!(!opfor.join(gone).exists(), "{gone}");
        assert!(!restore::is_setting(gone));
    }
    assert!(!opfor.join("ledger").exists());
    // the same list through the install command's switch
    assert!(opfor_vfs::cli_spec::check("install", &["--uninstall".into(), "--keep-settings".into()]).is_ok());
}

/// `--era core` goes through the ledger alone: the core steps' owners revert what they wrote, the replaced Hub layout
/// comes back, the eras' manifests stay.
#[test]
fn uninstall_core_reverts_the_core_steps_through_the_ledger() {
    let t = tmp("corescope");
    let (opts, (before_files, _)) = core_install(&t);
    let opfor = opts.opfor.clone();
    let msgs = uninstall_eras(&opfor, "core", false, false).unwrap();
    for owner in restore::CAPTURE_OWNERS {
        assert!(msgs.iter().any(|m| m.starts_with(owner)), "{owner}: {msgs:?}");
    }
    let led = open_ledger(&opfor).unwrap();
    for owner in restore::CAPTURE_OWNERS {
        assert!(led.owner_files(owner).unwrap().is_empty(), "{owner}");
    }
    assert!(!opfor.join("engine").join("frostbite.bin").exists());
    assert!(!opfor.join("cache").join("package.mft").exists());
    assert!(!opfor.join("modules/bfbc2/manifest.toml").exists());
    assert!(
        opfor.join("modules/vietnam/manifest.toml").is_file(),
        "an era's manifest is the era's"
    );
    assert_eq!(
        fs::read(opfor.join("modules/hub/hub_layout.toml")).unwrap(),
        before_files["modules/hub/hub_layout.toml"]
    );
    assert!(!opfor.join("modules/hub/hub_chrome.tga").exists());
}

/// Game tier: the same core install on the real stock game (read only) into a temporary folder on the system drive,
/// with the install's built host and xenolith; `input-maps` and `bfbc2-menus` run too. The stock folder is
/// `OPFOR_BFBC2_DIR`, else the installer's default `<system drive>\Games\Battlefield Bad Company 2`
/// (`opfor_vfs::game_tier::stock_bfbc2`). Copies about 6 GB.
#[test]
#[ignore = "game: BFO_ROOT (engine/OPFOREngine.exe, utility/xenolith.exe) + stock BFBC2 (OPFOR_BFBC2_DIR, default: the installer's)"]
fn a_core_install_from_the_stock_game_installs_and_uninstalls() {
    if opfor_vfs::game_tier::default_root().is_none() {
        return opfor_vfs::game_tier::skip(
            "no install (BFO_ROOT, or this checkout's): the host and xenolith come from it",
        );
    }
    let Some(bfbc2) = opfor_vfs::game_tier::stock_bfbc2() else {
        return opfor_vfs::game_tier::skip("no stock BFBC2 (OPFOR_BFBC2_DIR, or the installer's default folder)");
    };
    let host = opfor_vfs::game_tier::path("OPFOR_HOST_EXE", "engine/OPFOREngine.exe");
    let xenolith = opfor_vfs::game_tier::path("OPFOR_XENOLITH_EXE", "utility/xenolith.exe");
    let stock_before = files_under(&bfbc2).len();

    let t = tmp("game");
    let opfor = t.0.join("opfor");
    // xenolith is checked where it is, not copied: Windows Defender quarantined a copy of xenolith.exe under %TEMP%
    // mid-run (os error 225), which changed every step's input hash. Without utility\xenolith.exe the steps skip
    // only the Hub logo export and the console-level registration (no console levels here).
    fs::create_dir_all(&opfor).unwrap();
    let before = files_under(&opfor);
    let opts = opts_for(&bfbc2, &opfor, Some(host.clone()));
    preflight(&opts, None, Some(xenolith));
    run_steps(
        &opts,
        &[
            "stage-engine",
            "write-manifests",
            "bootstrap-cache",
            "input-maps",
            "build-hub",
            "bfbc2-menus",
            "sync-cache",
        ],
    );
    assert_eq!(
        fs::read(opfor.join("engine/frostbite.bin")).unwrap(),
        fs::read(bfbc2.join("BFBC2Game.exe")).unwrap()
    );
    assert_eq!(
        fs::read(opfor.join("engine/OPFOREngine.exe")).unwrap(),
        fs::read(&host).unwrap()
    );
    for m in [
        "engine/Dist/win32/package.mft",
        "cache/package.mft",
        "cache/startup-00.fbrb",
    ] {
        assert!(opfor.join(m).is_file(), "{m}");
    }
    assert!(
        missing_input_bases(&opfor).is_empty(),
        "{:?}",
        missing_input_bases(&opfor)
    );
    assert!(
        opfor.join("modules/bfbc2/menu/main/mainmenu-00.fbrb").is_file(),
        "the offline menu"
    );
    for id in [
        "stage-engine",
        "write-manifests",
        "bootstrap-cache",
        "input-maps",
        "build-hub",
        "bfbc2-menus",
    ] {
        assert_eq!(action(&opts, id), StepAction::SkipCached, "{id}");
    }

    // stage-engine's own bfbc2-menus run wrote modules/bfbc2/manifest.toml before write-manifests: it is the
    // stage-engine owner's now, under write-manifests' layer, so the uninstall removes it (TEST-GAPS1's finding)
    let led = open_ledger(&opfor).unwrap();
    assert_eq!(
        led.holders("modules/bfbc2/manifest.toml").unwrap(),
        ["opfor:core:stage-engine", "opfor:core"]
    );
    assert!(led.original("modules/bfbc2/manifest.toml").unwrap().is_none());
    drop(led);
    let installed = files_under(&opfor).len();
    let actions = uninstall_eras(&opfor, "all", false, false).unwrap();
    println!("{installed} file(s) installed; {actions:?}");
    let left: BTreeSet<String> = files_under(&opfor).difference(&before).cloned().collect();
    assert!(
        left.is_empty(),
        "uninstall --era all left {} file(s): {left:?}",
        left.len()
    );
    assert_eq!(tree(&opfor).1, BTreeSet::new(), "no folder is left");
    assert_eq!(files_under(&bfbc2).len(), stock_before, "the stock folder is untouched");
}
