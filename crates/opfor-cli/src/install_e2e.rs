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
    let recorded = all_owners(&opfor);
    let msgs = uninstall_eras(&opfor, "core", false, false).unwrap();
    // every core step owner that recorded files (input-maps does not run on synthetic data)
    for owner in restore::CAPTURE_OWNERS {
        if recorded.iter().any(|o| o == owner) {
            assert!(msgs.iter().any(|m| m.starts_with(owner)), "{owner}: {msgs:?}");
        }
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

// ---------------------------------------------------------------------------------- era ports (round UNINSTALL-ERAS)

/// Sets (or adds) one entry of a bundle, making the bundle when it is missing, written as the era steps write bundles.
fn fbrb_set(path: &Path, name: &str, data: &[u8]) {
    let (ver, mut entries, zipped) = if path.is_file() {
        let b = x360_frostbite::fbrb::Bundle::parse(&fs::read(path).unwrap()).unwrap();
        (b.version, b.entries, b.layout.zipped)
    } else {
        (2, Vec::new(), true)
    };
    match entries.iter_mut().find(|e| e.name == name) {
        Some(e) => e.data = data.to_vec(),
        None => entries.push(FbrbEntry::new(name, "<non-resource>", data.to_vec())),
    }
    write_fbrb(path, ver, &entries, zipped).unwrap();
}

/// Appends `line` once (a step run again, as a repair runs it, writes what it wrote the first time).
fn append(path: &Path, line: &str) {
    let mut t = fs::read_to_string(path).unwrap_or_default();
    if t.contains(line) {
        return;
    }
    t.push_str(line);
    put(path, t.as_bytes());
}

/// The era steps (and the core steps writing into the eras' modules) that need console sources or levels, stood in
/// for: each writes what its real step writes, as a function of the folder and the options: its era's module files,
/// the shared `cache\` bundles (the level registrations, the localization overlay, the bundle manifest), a core entry
/// (era-tags' kit set), the other era's startup (the console levels' registration), the eras' navmeshes.
const STAND_INS: [&str; 15] = [
    "bfbc1-port",
    "bfbc1-ui-parity",
    "bfbc1-mainmenu",
    "bfbc1-movies",
    "bfbc1-cutscenes",
    "bfbc1-mp-loaders",
    "bfbc1-navmeshes",
    "bf1943-port",
    "bf1943-era-parity",
    "era-tags-bf1943",
    "bfbc1-era-parity",
    "gm3-data",
    "bf1943-navmeshes",
    "mp-navmeshes",
    "mp-bots",
];

fn stand_in(id: &str, opts: &InstallOpts) {
    let m = |rel: &str| opts.opfor.join(rel);
    let startup = m("cache/startup-00.fbrb");
    match id {
        "bfbc1-port" => {
            fbrb_set(
                &m("modules/bfbc1/levels/sp_01/level-00.fbrb"),
                "Levels/SP_01/SP_01.dbx",
                b"bc1 level",
            );
            fbrb_set(&startup, "Levels/SP_01/Description.dbx", b"bc1 description");
            append(
                &m("cache/bundleManifest"),
                "levels/sp_01/level\t11111111-0000-0000-0000-000000000000\t1\n",
            );
        }
        "bfbc1-ui-parity" => {
            fbrb_set(
                &m("modules/bfbc1/menu/shared/fonts_us-00.fbrb"),
                "Fonts/us_fonts.dbx",
                b"bc1 fonts",
            );
            fbrb_set(
                &m("modules/bfbc1/async/startup-00.fbrb"),
                "Fonts/us_fonts.dbx",
                b"bc1 fonts",
            );
            fbrb_set(&m("cache/overlay-00.fbrb"), "Localization/bc1.bin", b"bc1 strings");
        }
        "bfbc1-mainmenu" => fbrb_set(
            &m("modules/bfbc1/menu/main/mainmenu-00.fbrb"),
            "Menu/Main.dbx",
            b"bc1 menu",
        ),
        "bfbc1-movies" => put(&m("modules/bfbc1/movies/intro.res"), b"bc1 movie"),
        "bfbc1-cutscenes" => put(&m("modules/bfbc1/async/cutscenes.tsv"), b"cut01\tsp_01\n"),
        "bfbc1-mp-loaders" => {
            fbrb_set(&startup, "Levels/SP_01/Description.dbx", b"bc1 description + loader");
            fbrb_set(
                &m("modules/bfbc1/levels/sp_01/level-00.fbrb"),
                "Levels/SP_01/Loader.dbx",
                b"loader",
            );
        }
        "bfbc1-navmeshes" => put(
            &m("modules/bfbc1/ai/levels/sp_01_greenacres/infantry/pathdata.hpd"),
            b"bc1 navmesh",
        ),
        "bf1943-port" => {
            fbrb_set(
                &m("modules/bf1943/levels/wake_island_s/level-00.fbrb"),
                "Levels/Wake/Wake.dbx",
                b"wake",
            );
            fbrb_set(
                &m("modules/bf1943/menu/shared/fonts_us-00.fbrb"),
                "Fonts/us_fonts.dbx",
                b"ww2 fonts",
            );
            fbrb_set(
                &m("modules/bf1943/menu/main/mainmenu-00.fbrb"),
                "Menu/Main.dbx",
                b"ww2 menu",
            );
            fbrb_set(&startup, "Levels/WAKE_ISLAND_S/Description.dbx", b"wake description");
            fbrb_set(&m("cache/overlay-00.fbrb"), "Localization/ww2.bin", b"ww2 strings");
            append(
                &m("cache/bundleManifest"),
                "levels/wake_island_s/level\t22222222-0000-0000-0000-000000000000\t1\n",
            );
            // the console levels are registered in every console era's startup too (port.rs)
            let bc1 = m("modules/bfbc1/async/startup-00.fbrb");
            if bc1.is_file() {
                fbrb_set(&bc1, "Levels/WAKE_ISLAND_S/Description.dbx", b"wake description");
            }
        }
        "bf1943-era-parity" => fbrb_set(
            &m("modules/bf1943/levels/mp_common/ingame-00.fbrb"),
            "Ui/Hud.dbx",
            b"ww2 hud",
        ),
        "era-tags-bf1943" => {
            fbrb_set(&startup, "Test/plain.dbx", b"plain + bf1943-vanilla kit set");
            // as the real step does since FIX-T5-UNINST: its manifest lines through the ledger
            let rel = "modules/bf1943/manifest.toml";
            let mut text = fs::read_to_string(m(rel)).unwrap_or_default();
            if !text.contains("kit_stamped") {
                text.push_str("kit_stamped = true\r\n");
                manifests::write(&opts.opfor, rel, text.as_bytes(), "era-tags stand-in").unwrap();
            }
        }
        "bfbc1-era-parity" => {
            fbrb_set(
                &startup,
                "Levels/SP_01/Description.dbx",
                b"bc1 description + loader + parity",
            );
            fbrb_set(
                &m("modules/bfbc1/menu/main/mainmenu-00.fbrb"),
                "Menu/Parity.dbx",
                b"bc1 parity",
            );
        }
        "gm3-data" => {
            for (era, name) in [
                ("bf1943", "Menu/GameTips/pacific_GameTips.dbx"),
                ("bfbc1", "Menu/GameTips/bc1_GameTips.dbx"),
            ] {
                let menu = m(&format!("modules/{era}/menu/main/mainmenu-00.fbrb"));
                if menu.is_file() {
                    fbrb_set(&menu, name, b"tips");
                }
            }
        }
        "bf1943-navmeshes" => {
            put(
                &m("modules/bf1943/ai/levels/wake_island_s/infantry/pathdata.hpd"),
                b"wake navmesh",
            );
            fbrb_set(
                &m("modules/bf1943/levels/wake_island_s/level-00.fbrb"),
                "Ai/SectorOffsets.dbx",
                b"offsets",
            );
        }
        "mp-navmeshes" => {
            put(
                &m("modules/bfbc2/ai/levels/mp_001/infantry/pathdata.hpd"),
                b"mp_001 navmesh",
            );
            if opts.enable_bfbc1 {
                put(
                    &m("modules/bfbc1/ai/levels/mp_01/infantry/pathdata.hpd"),
                    b"bc1 mp navmesh",
                );
                fbrb_set(
                    &m("modules/bfbc1/levels/sp_01/level-00.fbrb"),
                    "Ai/Pathfinding.dbx",
                    b"wired",
                );
            }
        }
        "mp-bots" => fbrb_set(
            &m("modules/stockmp/levels/mp_001/level-00.fbrb"),
            "Ai/Bots.dbx",
            b"bots",
        ),
        other => panic!("no stand-in for {other}"),
    }
}

/// A synthetic bfo folder `sub` with BFBC1 and / or BF1943 chosen (the synthetic stock tree shared).
fn era_opts(t: &Tmp, sub: &str, bfbc1: bool, bf1943: bool) -> InstallOpts {
    let (bfbc2, opfor) = (t.0.join("bfbc2"), t.0.join(sub));
    if !bfbc2.is_dir() {
        synthetic_stock(&bfbc2);
    }
    synthetic_bfo(&opfor);
    // no xenolith: sync-cache's console-level registration (run by xenolith) is the real game's, not this fixture's
    fs::remove_file(opfor.join("utility").join("xenolith.exe")).unwrap();
    let mut o = opts_for(&bfbc2, &opfor, None);
    o.enable_bfbc1 = bfbc1;
    o.enable_bf1943 = bf1943;
    o
}

/// The install graph in order, as `run_plan` runs it: the core steps that run on synthetic data, the stand-ins for
/// the chosen eras' steps (each through the installer's capture), the rest (input-maps, bfbc2-menus, console-movies)
/// left out.
fn era_install(opts: &InstallOpts) {
    era_install_with(opts, |id, o| {
        stand_in(id, o);
        Ok(())
    })
    .unwrap_or_else(|(id, e)| panic!("{id}: {e}"));
}

/// [`era_install`] with the stood-in steps' work given (`work(id, opts)`). As `run_plan`, it stops at the first step
/// that fails: `Err((step, error))`, that step not cached.
fn era_install_with(
    opts: &InstallOpts,
    work: impl Fn(&str, &InstallOpts) -> Result<(), String>,
) -> Result<(), (String, String)> {
    era_install_until(opts, None, work)
}

/// [`era_install_with`], stopping (Ok) before step `stop_before` when given.
fn era_install_until(
    opts: &InstallOpts,
    stop_before: Option<&str>,
    work: impl Fn(&str, &InstallOpts) -> Result<(), String>,
) -> Result<(), (String, String)> {
    let mut cache = StepCache::load(&opts.opfor);
    let stop = stop_before.map(|s| INSTALL_GRAPH.iter().position(|g| g.id == s).expect("a step"));
    for (i, spec) in INSTALL_GRAPH.iter().enumerate() {
        if stop.is_some_and(|s| i >= s) {
            break;
        }
        let chosen = match spec.era {
            EraScope::Bfbc1 => opts.enable_bfbc1,
            EraScope::Bf1943 => opts.enable_bf1943,
            EraScope::Onslaught => opts.enable_onslaught,
            EraScope::Bf1943Plus => opts.enable_bf1943plus,
            EraScope::Core | EraScope::Vietnam => true,
        };
        let id = spec.id;
        if !chosen {
            continue;
        }
        let res = if CORE_SYNTHETIC.contains(&id) {
            run_step(id, opts)
        } else if STAND_INS.contains(&id) {
            run_step_with(id, opts, || work(id, opts))
        } else {
            continue;
        };
        res.map_err(|e| (id.to_string(), e))?;
        cache
            .entries
            .insert(id.to_string(), step_hash_and_outputs(spec, opts).0);
        cache.save(&opts.opfor).unwrap();
    }
    Ok(())
}

/// The installed folder: every file and folder but the installer's own state (`ledger\`, whose records and step
/// cache name what was installed when), and the module state `ledger\state.toml` that sync-cache writes.
fn installed(root: &Path) -> (Tree, Option<Vec<u8>>) {
    let (files, dirs) = tree(root);
    let keep = |k: &String| !(k == "ledger" || k.starts_with("ledger/"));
    (
        (
            files.into_iter().filter(|(k, _)| keep(k)).collect(),
            dirs.into_iter().filter(keep).collect(),
        ),
        fs::read(root.join("ledger/state.toml")).ok(),
    )
}

/// Every contribution is the file as recorded (a layer under another is "buried", never changed outside the ledger
/// or missing).
fn assert_consistent(led: &xenolith_ledger::ledger::Ledger) {
    let st = led.status().unwrap();
    assert!(
        st.iter().all(|l| l.ends_with(" ok") || l.contains(" buried under ")),
        "{st:?}"
    );
}

fn all_owners(opfor: &Path) -> Vec<String> {
    open_ledger(opfor).unwrap().records().unwrap().into_keys().collect()
}

/// Installs core + BFBC1 + BF1943, takes `gone` out, and checks the folder against an install of core + the other era
/// alone (byte for byte, files and folders); then `--era all` returns it to the folder before the install.
fn one_era_out(gone: &str) {
    let t = tmp(&format!("eras-{gone}"));
    let a = era_opts(&t, "a", true, true);
    let (before_files, before_dirs) = tree(&a.opfor);
    era_install(&a);
    let opfor = a.opfor.clone();

    // every file the install wrote is held by an owner
    let led = open_ledger(&opfor).unwrap();
    let mut owned = BTreeSet::new();
    for o in all_owners(&opfor) {
        owned.extend(led.owner_files(&o).unwrap().into_iter().map(|f| f.to_ascii_lowercase()));
    }
    let unowned: Vec<String> = files_under(&opfor)
        .into_iter()
        .filter(|f| !before_files.contains_key(f) && !f.starts_with("ledger/"))
        .filter(|f| !owned.contains(&f.to_ascii_lowercase()))
        .collect();
    assert!(unowned.is_empty(), "written outside the ledger: {unowned:?}");
    // the shared startup bundle: the core's seed, BFBC1's registration, BF1943's on top, BFBC1's parity over both
    assert_eq!(
        led.holders("cache/startup-00.fbrb").unwrap(),
        [
            "opfor:core:bootstrap-cache",
            "opfor:bfbc1:bfbc1-port",
            "opfor:bf1943:bf1943-port",
            "opfor:bfbc1:bfbc1-era-parity"
        ]
    );
    assert_eq!(
        led.holders("modules/bfbc1/async/startup-00.fbrb").unwrap(),
        ["opfor:bfbc1:bfbc1-ui-parity", "opfor:bf1943:bf1943-port"],
        "BF1943's registration in BFBC1's startup is BF1943's layer"
    );
    assert_eq!(
        led.holders("modules/bfbc1/ai/levels/mp_01/infantry/pathdata.hpd")
            .unwrap(),
        ["opfor:bfbc1:mp-navmeshes"],
        "a core step's write into an era's module is the era's"
    );
    assert_eq!(
        led.holders("modules/bfbc2/ai/levels/mp_001/infantry/pathdata.hpd")
            .unwrap(),
        ["opfor:core:mp-navmeshes"]
    );
    assert_eq!(
        led.holders("modules/bf1943/menu/main/mainmenu-00.fbrb").unwrap(),
        ["opfor:bf1943:bf1943-port"],
        "gm3-data's rewrite restated by the era's owner"
    );
    assert_consistent(&led);
    drop(led);

    // a dry run changes nothing
    let full = tree(&opfor);
    let dry = uninstall_eras(&opfor, gone, false, true).unwrap();
    assert!(dry.iter().any(|l| l.contains("would be")), "{dry:?}");
    assert_eq!(tree(&opfor), full, "a dry run changed the folder");

    let msgs = uninstall_eras(&opfor, gone, false, false).unwrap();
    println!("{msgs:?}");
    assert!(
        msgs.iter().any(|l| l.contains("separated")),
        "a buried layer was separated: {msgs:?}"
    );
    let led = open_ledger(&opfor).unwrap();
    assert!(
        all_owners(&opfor)
            .iter()
            .all(|o| !o.starts_with(&format!("opfor:{gone}:"))),
        "{:?}",
        all_owners(&opfor)
    );
    assert_consistent(&led);
    drop(led);

    // the reference: core + the other era alone
    let b = era_opts(&t, "b", gone != "bfbc1", gone != "bf1943");
    era_install(&b);
    let ((a_files, a_dirs), a_state) = installed(&opfor);
    let ((b_files, b_dirs), b_state) = installed(&b.opfor);
    let diff = differing(&a_files, &b_files);
    assert!(
        diff.is_empty(),
        "--era {gone} left the folder unlike an install without it: {diff:?}"
    );
    assert_eq!(a_dirs, b_dirs, "folders");
    assert_eq!(a_state, b_state, "ledger/state.toml");

    // then everything: back to the folder before the install
    uninstall_eras(&opfor, "all", false, false).unwrap();
    let (after_files, after_dirs) = tree(&opfor);
    let diff = differing(&before_files, &after_files);
    assert!(diff.is_empty(), "--era all after --era {gone}: {diff:?}");
    assert_eq!(after_dirs, before_dirs, "folders");
}

#[test]
fn uninstalling_bfbc1_leaves_core_and_bf1943_as_installed_without_it() {
    one_era_out("bfbc1");
}

#[test]
fn uninstalling_bf1943_leaves_core_and_bfbc1_as_installed_without_it() {
    one_era_out("bf1943");
}

/// An install from before this round: BFBC1's files are there but unrecorded. A BF1943 step that registers its levels
/// in BFBC1's startup adopts that file over its bytes from before the step, so `--era bf1943` gives BFBC1's startup back
/// (not removed), and BF1943's own files go.
#[test]
fn uninstalling_an_era_gives_back_another_eras_unrecorded_file() {
    let t = tmp("eras-legacy");
    let opts = era_opts(&t, "a", false, true);
    era_install(&opts);
    let bc1_startup = opts.opfor.join("modules/bfbc1/async/startup-00.fbrb");
    fbrb_set(&bc1_startup, "Fonts/us_fonts.dbx", b"bc1 fonts from an earlier install");
    let bc1_before = fs::read(&bc1_startup).unwrap();
    run_step_with("bf1943-port", &opts, || {
        stand_in("bf1943-port", &opts);
        Ok(())
    })
    .unwrap();
    assert_ne!(
        fs::read(&bc1_startup).unwrap(),
        bc1_before,
        "the stand-in registered Wake there"
    );
    let led = open_ledger(&opts.opfor).unwrap();
    assert_eq!(
        led.holders("modules/bfbc1/async/startup-00.fbrb").unwrap(),
        ["opfor:bf1943:bf1943-port"]
    );
    drop(led);
    uninstall_eras(&opts.opfor, "bf1943", false, false).unwrap();
    assert_eq!(
        fs::read(&bc1_startup).unwrap(),
        bc1_before,
        "BFBC1's startup as it was before the BF1943 step"
    );
    assert!(!opts.opfor.join("modules/bf1943/levels").exists());
}

// ------------------------------------------------------------------------------------- live train 5 (FIX-T5-UNINST)

/// An already extracted BF1943 XBLA package (`dist\xenon\` tree) made read-only, files and folder, with a handle on one
/// file that lets others read it and nothing more (another process holding it). Returns that handle.
fn locked_extracted_xbla(dir: &Path) -> fs::File {
    let files = [
        "default.xex",
        "dist/xenon/levels/wake_island_s/level-00.fbrb",
        "dist/xenon/async/startup-00.fbrb",
    ];
    for f in files {
        put(&dir.join(f), f.as_bytes());
    }
    for p in files
        .iter()
        .map(|f| dir.join(f))
        .chain([dir.to_path_buf(), dir.join("dist"), dir.join("dist/xenon")])
    {
        let mut perm = fs::metadata(&p).unwrap().permissions();
        perm.set_readonly(true);
        fs::set_permissions(&p, perm).unwrap();
    }
    let mut o = fs::OpenOptions::new();
    o.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(1); // FILE_SHARE_READ only: no writer, no delete
    }
    o.open(dir.join("dist/xenon/levels/wake_island_s/level-00.fbrb"))
        .unwrap()
}

/// Lets the temporary folder be removed again.
fn unlock_tree(dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            unlock_tree(&p);
        }
        if let Ok(m) = fs::metadata(&p) {
            let mut perm = m.permissions();
            #[allow(
                clippy::permissions_set_readonly_false,
                reason = "Windows: clears the read-only attribute"
            )]
            perm.set_readonly(false);
            let _ = fs::set_permissions(&p, perm);
        }
    }
    if let Ok(m) = fs::metadata(dir) {
        let mut perm = m.permissions();
        #[allow(
            clippy::permissions_set_readonly_false,
            reason = "Windows: clears the read-only attribute"
        )]
        perm.set_readonly(false);
        let _ = fs::set_permissions(dir, perm);
    }
}

/// What the tools before FIX-T5-UNINST did: BF1943's manifest rewritten in place by `era-tags`, `write-manifests` or the
/// opt-out toggle, outside the ledger (the warm install's `modules\bf1943\manifest.toml` in live train 5): one of the
/// texts our tools write, other than the file there.
fn rewrite_manifest_outside_the_ledger(opfor: &Path) {
    let rel = "modules/bf1943/manifest.toml";
    let path = opfor.join(rel);
    let cur = fs::read(&path).unwrap();
    let ours = manifests::own_renders(rel)
        .into_iter()
        .find(|r| *r != cur)
        .expect("a text of ours other than the file there");
    xenolith_ledger::atomic::write(&path, &[ours.as_slice()]).unwrap();
    let led = open_ledger(opfor).unwrap();
    assert!(
        led.status()
            .unwrap()
            .iter()
            .any(|l| l.contains("modules/bf1943/manifest.toml") && l.contains("changed outside the ledger")),
        "the fixture reproduces train 5's drift"
    );
}

/// `install --repair --only bf1943` as `run_plan` runs it: the planned steps that run here (the core synthetic ones,
/// the stand-ins), each through the installer's capture.
fn repair_only_bf1943(opts: &InstallOpts) {
    let mut o = opts.clone();
    o.only = vec![EraScope::Bf1943];
    o.repair = true;
    let mut cache = StepCache::load(&o.opfor);
    for step in plan_install(&o, &cache).unwrap() {
        let id = step.spec.id;
        if step.action != StepAction::Run {
            continue;
        }
        if CORE_SYNTHETIC.contains(&id) {
            run_step(id, &o).unwrap_or_else(|e| panic!("{id}: {e}"));
        } else if STAND_INS.contains(&id) {
            run_step_with(id, &o, || {
                stand_in(id, &o);
                Ok(())
            })
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        } else {
            continue;
        }
        cache
            .entries
            .insert(id.to_string(), step_hash_and_outputs(&step.spec, &o).0);
        cache.save(&o.opfor).unwrap();
    }
}

/// Live train 5's sequence, offline: a BF1943 source that is an already extracted, read-only and held folder passes
/// the preflight and is read into the port's work folder; BF1943's manifest rewritten by our own tools outside the
/// ledger (as the installs before this round left it) no longer blocks a repair (UNINSTALL-RESTORE plan B's
/// `write-manifests`), `install --repair --only bf1943` (UNINSTALL-ERAS plan C step 2) or `uninstall --era bf1943`
/// (step 6); the folder then equals an install of the core and BFBC1 alone, byte for byte.
#[test]
fn train5_install_repair_then_uninstall_bf1943_with_a_locked_extracted_source() {
    let t = tmp("train5");
    let xbla = t.0.join("extracted").join("bf1943");
    let held = locked_extracted_xbla(&xbla);
    let mut a = era_opts(&t, "a", true, true);
    a.bf1943_xbla = Some(xbla.clone());

    // (a) the preflight lists the folder; the port reads it into its work folder, twice (the copies are writable)
    let rep = run_preflight(&PreflightOpts {
        bfbc2: a.bfbc2.clone(),
        opfor: a.opfor.clone(),
        xenolith: None,
        bfbc1_iso: None,
        bf1943_xbla: a.bf1943_xbla.clone(),
        min_disk_bytes: Some(1),
    });
    let src = rep.items.iter().find(|i| i.id == "source.bf1943_xbla").unwrap();
    assert_eq!(src.level, Level::Pass, "{}", src.detail);
    assert!(
        src.detail.contains("extracted XBLA folder, 3 file(s)"),
        "{}",
        src.detail
    );
    let work = t.0.join("work-extracted");
    for _ in 0..2 {
        let got = crate::port::mirror_extracted(&xbla, &work).unwrap();
        assert_eq!(got.len(), 3);
    }
    assert_eq!(
        fs::read(work.join("dist/xenon/async/startup-00.fbrb")).unwrap(),
        b"dist/xenon/async/startup-00.fbrb"
    );
    assert!(!fs::metadata(work.join("default.xex")).unwrap().permissions().readonly());
    fs::remove_dir_all(&work).unwrap();

    // install core + BFBC1 + BF1943
    let (before_files, before_dirs) = tree(&a.opfor);
    era_install(&a);
    assert_consistent(&open_ledger(&a.opfor).unwrap());

    // UNINSTALL-RESTORE plan B: our own unrecorded rewrite, then a full repair's write-manifests
    rewrite_manifest_outside_the_ledger(&a.opfor);
    run_steps(&a, &["write-manifests"]);
    assert_consistent(&open_ledger(&a.opfor).unwrap());

    // UNINSTALL-ERAS plan C: the rewrite again, `install --repair --only bf1943`, then `era-tags` once more by an old tool
    rewrite_manifest_outside_the_ledger(&a.opfor);
    repair_only_bf1943(&a);
    rewrite_manifest_outside_the_ledger(&a.opfor);

    // step 5: a dry run changes nothing (the ledger's records included)
    let full = tree(&a.opfor);
    let dry = uninstall_eras(&a.opfor, "bf1943", false, true).unwrap();
    assert!(dry.iter().any(|l| l.contains("would be recorded")), "{dry:?}");
    assert_eq!(tree(&a.opfor), full, "a dry run changed the folder");

    // step 6
    let msgs = uninstall_eras(&a.opfor, "bf1943", false, false).unwrap();
    assert!(
        msgs.iter()
            .any(|l| l.contains("modules/bf1943/manifest.toml was written by opfor-cli outside the ledger: recorded")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter().any(|l| l.contains("written with enabled = false")),
        "{msgs:?}"
    );
    assert_consistent(&open_ledger(&a.opfor).unwrap());
    let manifest = fs::read_to_string(a.opfor.join("modules/bf1943/manifest.toml")).unwrap();
    assert!(manifest.contains("enabled = false"), "{manifest}");

    // byte for byte an install of core + BFBC1 alone
    let b = era_opts(&t, "b", true, false);
    era_install(&b);
    let ((a_files, a_dirs), a_state) = installed(&a.opfor);
    let ((b_files, b_dirs), b_state) = installed(&b.opfor);
    let diff = differing(&a_files, &b_files);
    assert!(diff.is_empty(), "--era bf1943 after the repairs: {diff:?}");
    assert_eq!(a_dirs, b_dirs, "folders");
    assert_eq!(a_state, b_state, "ledger/state.toml");

    // then everything: back to the folder before the install
    uninstall_eras(&a.opfor, "all", false, false).unwrap();
    let (after_files, after_dirs) = tree(&a.opfor);
    let diff = differing(&before_files, &after_files);
    assert!(diff.is_empty(), "--era all: {diff:?}");
    assert_eq!(after_dirs, before_dirs, "folders");

    // the source was only read
    assert_eq!(
        fs::read(xbla.join("default.xex")).unwrap(),
        b"default.xex",
        "the extracted source is unchanged"
    );
    drop(held);
    unlock_tree(&t.0);
}

/// A genuine outside edit of a manifest (a line the user typed) is still refused, by the repair's write-manifests and
/// by the single-era uninstall alike; nothing is written.
#[test]
fn a_hand_edited_manifest_is_still_refused() {
    let t = tmp("hand-edit");
    let a = era_opts(&t, "a", false, true);
    era_install(&a);
    let path = a.opfor.join("modules/bf1943/manifest.toml");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("# my own note\r\n");
    put(&path, text.as_bytes());

    let err = run_step("write-manifests", &a).unwrap_err();
    assert!(err.contains("changed outside the ledger"), "{err}");
    let err = uninstall_eras(&a.opfor, "bf1943", false, false).unwrap_err();
    assert!(err.contains("changed outside the ledger"), "{err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), text, "the edit is kept");
    let err = crate::setup_bootstrap::toggle_bf1943(&a.opfor, false).unwrap_err();
    assert!(err.contains("changed outside the ledger"), "{err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), text, "the edit is kept");
}

/// The manifest writers outside an install (`write-manifests`, `vietnam-toggle`, the opt-out toggle) record what they
/// write: the ledger stays consistent and the next repair and uninstall go through.
#[test]
fn manifest_writers_outside_an_install_go_through_the_ledger() {
    let t = tmp("writers");
    let a = era_opts(&t, "a", false, true);
    era_install(&a);
    crate::setup_bootstrap::toggle_vietnam(&a.opfor, false).unwrap();
    crate::setup_bootstrap::toggle_bf1943(&a.opfor, false).unwrap();
    crate::setup_bootstrap::toggle_bf1943(&a.opfor, true).unwrap();
    crate::setup_bootstrap::cmd_write_manifests(
        &a.opfor,
        &[
            "--opfor".into(),
            a.opfor.display().to_string(),
            "--era".into(),
            "bfbc2".into(),
        ],
    )
    .unwrap();
    assert_consistent(&open_ledger(&a.opfor).unwrap());
    run_steps(&a, &["write-manifests"]);
    uninstall_eras(&a.opfor, "bf1943", false, false).unwrap();
    assert_consistent(&open_ledger(&a.opfor).unwrap());
}

// ------------------------------------------------------------------------------------ live train 6 (FIX-T6-MISC)

/// An extracted BF1943 XBLA folder holding a main menu bundle (when `menu`), made read-only (files and folders), with a
/// handle on one file that lets others only read it. Returns that handle.
fn read_only_extracted_xbla(dir: &Path, menu: bool) -> fs::File {
    let mut files: Vec<(&str, Vec<u8>)> = vec![
        ("default.xex", b"xex".to_vec()),
        ("dist/xenon/levels/wake_island_s/level-00.fbrb", b"wake".to_vec()),
    ];
    if menu {
        files.push((
            "dist/xenon/menu/main/mainmenu-00.fbrb",
            x360_frostbite::fbrb::build(&[("Menu/Main.dbx", "<non-resource>", b"xbox menu")], false),
        ));
    }
    for (f, b) in &files {
        put(&dir.join(f), b);
    }
    let mut dirs = BTreeSet::new();
    for (f, _) in &files {
        let mut p = dir.join(f);
        while let Some(parent) = p.parent().map(Path::to_path_buf) {
            if !parent.starts_with(dir) {
                break;
            }
            dirs.insert(parent.clone());
            p = parent;
        }
    }
    for p in files.iter().map(|(f, _)| dir.join(f)).chain(dirs) {
        let mut perm = fs::metadata(&p).unwrap().permissions();
        perm.set_readonly(true);
        fs::set_permissions(&p, perm).unwrap();
    }
    let mut o = fs::OpenOptions::new();
    o.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(1); // FILE_SHARE_READ only
    }
    o.open(dir.join("dist/xenon/levels/wake_island_s/level-00.fbrb"))
        .unwrap()
}

/// `bf1943-port`'s stages, the real ones where they run offline without EA data:
/// - Stage 1 (real): the source checked as the preflight checks it, then read into `work\bf1943\extracted`
///   (`port::mirror_extracted`);
/// - Stage 2 (stood in, [`stand_in`]): `xenolith port-fbrb` needs the real BFBC2 and BF1943 bundles;
/// - Stage 3 (real): the menu export over the source folder itself, as train 6 ran it. With `OPFOR_E2E_XENOLITH` naming
///   a built `xenolith.exe` it is `port::export_bf1943_menu` (the exe's `export-bf1943-menu`, as the port runs it);
///   otherwise the same xenolith code in process (`menu_export::export_bf1943_menu_assets`, the function that exe
///   command calls), then the Hub logo as the port installs it.
fn real_bf1943_port(opts: &InstallOpts) -> Result<(), String> {
    let xbla = opts.bf1943_xbla.clone().ok_or("bf1943-port requires --bf1943-xbla")?;
    crate::preflight::validate_bf1943_source(&xbla)?;
    let raw = opts.opfor.join("work").join("bf1943").join("extracted");
    let files = crate::port::mirror_extracted(&xbla, &raw)?;
    println!("  Extracted {} files", files.len());
    stand_in("bf1943-port", opts);
    if let Some(exe) = std::env::var_os("OPFOR_E2E_XENOLITH")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
    {
        return crate::port::export_bf1943_menu(&exe, &xbla, &opts.opfor);
    }
    let m = opts.opfor.join("modules").join("bf1943");
    let rep =
        x360_frostbite::menu_export::export_bf1943_menu_assets(&xbla, &m.join("art").join("x360"), &m.join("sfx"))
            .map_err(|e| format!("xenolith export-bf1943-menu failed: {e}"))?;
    println!(
        "  Exported BF1943 menu assets: {} PNGs, {} WAVs",
        rep.pngs_exported, rep.wavs_exported
    );
    crate::port::install_bf1943_hub_logo(&opts.opfor)
}

/// The port's work folder (`work\bf1943\`, the mirrored source: not recorded, kept by a single-era uninstall as with
/// an STFS package) taken away, with `work\` when it is left empty.
fn drop_port_work(opfor: &Path) {
    let w = opfor.join("work").join("bf1943");
    assert!(
        w.join("extracted").is_dir(),
        "the port read its source into its work folder"
    );
    fs::remove_dir_all(&w).unwrap();
    let _ = fs::remove_dir(opfor.join("work"));
}

fn modules_bf1943_left(opfor: &Path) -> Vec<String> {
    files_under(opfor)
        .into_iter()
        .filter(|f| f.starts_with("modules/bf1943/") && f != "modules/bf1943/manifest.toml")
        .collect()
}

/// Live train 6's plan C offline: `--bf1943-xbla` is a read-only extracted folder (one file held by another handle),
/// the port's real stages read it (the menu export too: train 6's os error 5), the install completes, and
/// `uninstall --era bf1943` leaves the folder as an install of the core and BFBC1 alone; the source is unchanged.
#[test]
fn train6_the_real_port_stages_read_a_read_only_extracted_folder_and_uninstall_bf1943_takes_them_out() {
    let t = tmp("train6");
    let xbla = t.0.join("extracted").join("bf1943");
    let held = read_only_extracted_xbla(&xbla, true);
    let source_before = tree(&xbla);
    let mut a = era_opts(&t, "a", true, true);
    a.bf1943_xbla = Some(xbla.clone());
    let (before_files, before_dirs) = tree(&a.opfor);

    era_install_with(&a, |id, o| {
        if id == "bf1943-port" {
            real_bf1943_port(o)
        } else {
            stand_in(id, o);
            Ok(())
        }
    })
    .unwrap_or_else(|(id, e)| panic!("{id}: {e}"));
    assert!(a.opfor.join("modules/bf1943/art/x360").is_dir(), "the menu export ran");
    assert!(a.opfor.join("modules/bf1943/sfx").is_dir(), "the menu export ran");
    let led = open_ledger(&a.opfor).unwrap();
    assert!(
        led.owner_files("opfor:bf1943:bf1943-port").unwrap().len() >= 3,
        "{:?}",
        led.owner_files("opfor:bf1943:bf1943-port")
    );
    assert_consistent(&led);
    drop(led);

    let full = tree(&a.opfor);
    uninstall_eras(&a.opfor, "bf1943", false, true).unwrap();
    assert_eq!(tree(&a.opfor), full, "a dry run changed the folder");
    let msgs = uninstall_eras(&a.opfor, "bf1943", false, false).unwrap();
    assert!(
        msgs.iter()
            .any(|l| l.starts_with("opfor:bf1943:bf1943-port") && l.contains("reverted")),
        "{msgs:?}"
    );
    assert_eq!(modules_bf1943_left(&a.opfor), Vec::<String>::new());
    assert_consistent(&open_ledger(&a.opfor).unwrap());

    drop_port_work(&a.opfor);
    let b = era_opts(&t, "b", true, false);
    era_install(&b);
    let ((a_files, a_dirs), a_state) = installed(&a.opfor);
    let ((b_files, b_dirs), b_state) = installed(&b.opfor);
    let diff = differing(&a_files, &b_files);
    assert!(diff.is_empty(), "--era bf1943 after the real port stages: {diff:?}");
    assert_eq!(a_dirs, b_dirs, "folders");
    assert_eq!(a_state, b_state, "ledger/state.toml");

    uninstall_eras(&a.opfor, "all", false, false).unwrap();
    let (after_files, after_dirs) = tree(&a.opfor);
    let diff = differing(&before_files, &after_files);
    assert!(diff.is_empty(), "--era all: {diff:?}");
    assert_eq!(after_dirs, before_dirs, "folders");

    assert_eq!(tree(&xbla), source_before, "the extracted source is unchanged");
    assert!(fs::metadata(xbla.join("default.xex")).unwrap().permissions().readonly());
    drop(held);
    unlock_tree(&t.0);
}

/// A port step that fails part way (Stage 3's menu export, as in train 6, after Stage 2 wrote BF1943's module files,
/// its level registration into the shared startup bundle and BFBC1's startup) stops the install, but what it wrote is
/// recorded: `uninstall --era bf1943` then leaves the folder as an install of the core and BFBC1 up to that step (and
/// the uninstall's own sync-cache) leaves it, and `--era all` as it was before the install. Before FIX-T6-MISC the
/// capture never ran and every one of those files stayed.
#[test]
fn train6_a_port_step_that_fails_part_way_is_recorded_and_uninstall_bf1943_takes_it_out() {
    let t = tmp("train6-fail");
    let xbla = t.0.join("extracted").join("bf1943");
    // an extracted folder without the main menu: the preflight and Stage 1 take it, Stage 3's export stops
    let held = read_only_extracted_xbla(&xbla, false);
    let mut a = era_opts(&t, "a", true, true);
    a.bf1943_xbla = Some(xbla.clone());
    let (before_files, before_dirs) = tree(&a.opfor);

    let (id, err) = era_install_with(&a, |id, o| {
        if id == "bf1943-port" {
            real_bf1943_port(o)
        } else {
            stand_in(id, o);
            Ok(())
        }
    })
    .unwrap_err();
    assert_eq!(id, "bf1943-port");
    assert!(
        err.contains("export-bf1943-menu") && err.contains("mainmenu-00.fbrb"),
        "{err}"
    );
    assert!(
        !StepCache::load(&a.opfor).entries.contains_key("bf1943-port"),
        "a failed step is not cached"
    );

    let led = open_ledger(&a.opfor).unwrap();
    let port = led.owner_files("opfor:bf1943:bf1943-port").unwrap();
    for f in [
        "modules/bf1943/levels/wake_island_s/level-00.fbrb",
        "modules/bf1943/menu/main/mainmenu-00.fbrb",
    ] {
        assert!(
            port.iter().any(|p| p.eq_ignore_ascii_case(f)),
            "{f} not recorded: {port:?}"
        );
    }
    assert_eq!(
        led.holders("cache/startup-00.fbrb").unwrap(),
        [
            "opfor:core:bootstrap-cache",
            "opfor:bfbc1:bfbc1-port",
            "opfor:bf1943:bf1943-port"
        ],
        "the failed step's registration is its layer"
    );
    assert_eq!(
        led.holders("modules/bfbc1/async/startup-00.fbrb").unwrap(),
        ["opfor:bfbc1:bfbc1-ui-parity", "opfor:bf1943:bf1943-port"]
    );
    assert_consistent(&led);
    drop(led);
    assert!(!modules_bf1943_left(&a.opfor).is_empty());

    let msgs = uninstall_eras(&a.opfor, "bf1943", false, false).unwrap();
    assert!(
        msgs.iter()
            .any(|l| l.starts_with("opfor:bf1943:bf1943-port") && l.contains("reverted")),
        "{msgs:?}"
    );
    assert_eq!(modules_bf1943_left(&a.opfor), Vec::<String>::new(), "{msgs:?}");
    assert_consistent(&open_ledger(&a.opfor).unwrap());

    // the reference: core + BFBC1 up to the same step, then the sync-cache the uninstall runs
    drop_port_work(&a.opfor);
    let b = era_opts(&t, "b", true, false);
    era_install_until(&b, Some("bf1943-port"), |id, o| {
        stand_in(id, o);
        Ok(())
    })
    .unwrap();
    run_steps(&b, &["sync-cache"]);
    let ((a_files, a_dirs), a_state) = installed(&a.opfor);
    let ((b_files, b_dirs), b_state) = installed(&b.opfor);
    let diff = differing(&a_files, &b_files);
    assert!(diff.is_empty(), "--era bf1943 after a failed port: {diff:?}");
    assert_eq!(a_dirs, b_dirs, "folders");
    assert_eq!(a_state, b_state, "ledger/state.toml");

    uninstall_eras(&a.opfor, "all", false, false).unwrap();
    let (after_files, after_dirs) = tree(&a.opfor);
    let diff = differing(&before_files, &after_files);
    assert!(diff.is_empty(), "--era all: {diff:?}");
    assert_eq!(after_dirs, before_dirs, "folders");
    drop(held);
    unlock_tree(&t.0);
}

/// Not only the era ports: a core step that fails part way (`mp-navmeshes`, after writing the stock levels' navmesh
/// and BFBC1's) has its writes recorded under its owners, and `uninstall --era core` / `--era bfbc1` take them out.
#[test]
fn a_core_step_that_fails_part_way_is_recorded_too() {
    let t = tmp("core-fail");
    let a = era_opts(&t, "a", true, false);
    era_install_until(&a, Some("mp-navmeshes"), |id, o| {
        stand_in(id, o);
        Ok(())
    })
    .unwrap();
    let err = run_step_with("mp-navmeshes", &a, || {
        stand_in("mp-navmeshes", &a);
        Err("mp-navmeshes stopped part way".into())
    })
    .unwrap_err();
    assert_eq!(err, "mp-navmeshes stopped part way");
    let led = open_ledger(&a.opfor).unwrap();
    assert_eq!(
        led.holders("modules/bfbc2/ai/levels/mp_001/infantry/pathdata.hpd")
            .unwrap(),
        ["opfor:core:mp-navmeshes"]
    );
    assert_eq!(
        led.holders("modules/bfbc1/ai/levels/mp_01/infantry/pathdata.hpd")
            .unwrap(),
        ["opfor:bfbc1:mp-navmeshes"]
    );
    assert_consistent(&led);
    drop(led);
    uninstall_eras(&a.opfor, "bfbc1", false, false).unwrap();
    assert!(
        !a.opfor
            .join("modules/bfbc1/ai/levels/mp_01/infantry/pathdata.hpd")
            .exists()
    );
    uninstall_eras(&a.opfor, "core", false, false).unwrap();
    assert!(
        !a.opfor
            .join("modules/bfbc2/ai/levels/mp_001/infantry/pathdata.hpd")
            .exists()
    );
}

// ------------------------------------------------------------------------------------ live train 7 (FIX-T7-UNINST)

const WAKE_DESC: &str = "Levels/WAKE_ISLAND_S_description.dbx";

/// Wake's level description as `register-level` writes it: titled `title`, with the `nam` licence and the kick flag set.
fn wake_description(title: &str) -> Vec<u8> {
    use x360_frostbite::dbx::{self, DbxFile, Element};
    let mut f = DbxFile::default();
    let name = Element::text(&mut f, "field", &[("name", "Name")], title);
    let nam = Element::text(&mut f, "item", &[], "nam");
    let lics = Element::container(&mut f, "array", &[("name", "Licenses")], vec![nam]);
    let kick = Element::text(&mut f, "field", &[("name", "KickIfLicenseMissing")], "true");
    let desc = Element::container(&mut f, "complex", &[("name", "Description")], vec![name, lics, kick]);
    let inst = Element::container(
        &mut f,
        "instance",
        &[
            ("guid", "00000000-0000-0000-0000-000000000043"),
            ("type", "GameSharedResources.LevelDescriptionAsset"),
        ],
        vec![desc],
    );
    let part = Element::container(&mut f, "partition", &[], vec![inst]);
    f.roots.push(part);
    dbx::write(&f).unwrap()
}

/// The stand-ins with the writes train 7's plan C stacked on one entry of `cache\startup-00.fbrb`: bf1943-port
/// registers Wake again (`port.rs`'s `register-level`, titled `title`), then gm3-data, a core step, cleans the licences
/// of the console level descriptions there with its own ERA-LIC-3 scrub (sync-cache's era-tags stamp them later).
fn train7_work(title: &'static str) -> impl Fn(&str, &InstallOpts) -> Result<(), String> {
    move |id, o| {
        stand_in(id, o);
        let startup = o.opfor.join("cache/startup-00.fbrb");
        match id {
            "bf1943-port" => fbrb_set(&startup, WAKE_DESC, &wake_description(title)),
            "gm3-data" => {
                let desc = entry_of(&startup, WAKE_DESC).expect("Wake registered");
                if let Some(clean) = crate::gm3_data::strip_console_licenses(&desc)? {
                    fbrb_set(&startup, WAKE_DESC, &clean);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn entry_of(bundle: &Path, name: &str) -> Option<Vec<u8>> {
    let (_, entries) = read_fbrb(bundle).unwrap();
    entries.into_iter().find(|e| e.name == name).map(|e| e.data)
}

/// `install --repair --only bf1943` as `run_plan` runs it, with the stood-in steps' work given.
fn repair_only_bf1943_with(opts: &InstallOpts, work: &dyn Fn(&str, &InstallOpts) -> Result<(), String>) {
    let mut o = opts.clone();
    o.only = vec![EraScope::Bf1943];
    o.repair = true;
    for step in plan_install(&o, &StepCache::load(&o.opfor)).unwrap() {
        let id = step.spec.id;
        if step.action != StepAction::Run {
            continue;
        }
        if CORE_SYNTHETIC.contains(&id) {
            run_step(id, &o).unwrap_or_else(|e| panic!("{id}: {e}"));
        } else if STAND_INS.contains(&id) {
            run_step_with(id, &o, || work(id, &o)).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
    }
}

/// Live train 7's plan C offline. The warm install is an install from before UNINSTALL-ERAS: BF1943 is in, Wake is
/// registered in `cache\startup-00.fbrb` and cleaned, and the ledger records none of it. `install --repair --only
/// bf1943` then stacks bf1943-port's registration of Wake (adopting the shared startup) under gm3-data's clean (the
/// core's layer), and `uninstall --era bf1943` refused: "cache/startup-00.fbrb: opfor:bf1943:bf1943-port's change
/// cannot be taken out from under opfor:core:gm3-data (entry Levels/WAKE_ISLAND_S_description.dbx changed again
/// later)". Now it takes BF1943 out, both when the clean gives the entry its bytes from before the repair back and
/// when the repair registered it otherwise (a newer port): the entry is BF1943's, so it goes back to those bytes.
#[test]
fn train7_uninstall_bf1943_after_a_repair_over_an_unrecorded_install_separates_gm3s_clean() {
    for (tag, again) in [("same", "WAKE ISLAND"), ("newer", "WAKE ISLAND (BF43-FIX-06)")] {
        let t = tmp(&format!("train7-{tag}"));
        let mut a = era_opts(&t, "a", false, true);
        // the repair plans bf1943-port only with a source (stood in, never read)
        a.bf1943_xbla = Some(t.0.join("extracted").join("bf1943"));
        era_install_with(&a, train7_work("WAKE ISLAND")).unwrap_or_else(|(id, e)| panic!("{id}: {e}"));
        let startup = a.opfor.join("cache/startup-00.fbrb");
        let wake_before = entry_of(&startup, WAKE_DESC).unwrap();
        assert_eq!(
            crate::gm3_data::strip_console_licenses(&wake_before).unwrap(),
            None,
            "the install cleaned Wake's licences"
        );
        // an install from before UNINSTALL-ERAS: its step cache and module state there, nothing recorded (a legacy
        // install: the repair's pre-install record lists only the settings)
        fs::remove_dir_all(a.opfor.join("ledger/opfor")).unwrap();
        fs::remove_file(a.opfor.join("ledger/pre-install.tsv")).unwrap();
        assert!(a.opfor.join("ledger/step-cache.json").is_file());
        let startup_before = fs::read(&startup).unwrap();

        repair_only_bf1943_with(&a, &train7_work(again));
        let led = open_ledger(&a.opfor).unwrap();
        let holders = led.holders("cache/startup-00.fbrb").unwrap();
        assert_eq!(
            holders[..2],
            ["opfor:bf1943:bf1943-port", "opfor:core:gm3-data"],
            "{tag}: train 7's stack"
        );
        drop(led);
        let wake_repaired = entry_of(&startup, WAKE_DESC).unwrap();
        assert_eq!(wake_repaired == wake_before, tag == "same", "{tag}");

        let full = tree(&a.opfor);
        let dry = uninstall_eras(&a.opfor, "bf1943", false, true).unwrap_or_else(|e| panic!("{tag}: dry run: {e}"));
        assert_eq!(tree(&a.opfor), full, "{tag}: a dry run changed the folder");
        assert!(dry.iter().any(|l| l.contains("would be separated")), "{tag}: {dry:?}");
        let msgs = uninstall_eras(&a.opfor, "bf1943", false, false).unwrap_or_else(|e| panic!("{tag}: {e}"));
        assert!(
            msgs.iter().any(|l| l.contains("separated from under another era")),
            "{tag}: {msgs:?}"
        );
        assert!(
            all_owners(&a.opfor).iter().all(|o| !o.starts_with("opfor:bf1943:")),
            "{tag}"
        );
        assert_consistent(&open_ledger(&a.opfor).unwrap());
        // Wake's entry as it was before the repair; the startup's other entries as gm3-data and the core left them
        assert_eq!(entry_of(&startup, WAKE_DESC).unwrap(), wake_before, "{tag}");
        let names = |b: &[u8]| -> Vec<String> {
            x360_frostbite::fbrb::Bundle::parse(b)
                .unwrap()
                .entries
                .into_iter()
                .map(|e| e.name)
                .collect()
        };
        assert_eq!(names(&fs::read(&startup).unwrap()), names(&startup_before), "{tag}");
        assert_eq!(modules_bf1943_left(&a.opfor), Vec::<String>::new(), "{tag}");
        drop(t);
    }
}
