//! The engine binaries `setup-bfbc2` / `setup-engine` stage into `engine/`.
//!
//! `OPFOREngine.exe` (`opfor-host`) maps the Frostbite payload itself and looks for it as
//! `engine/frostbite.bin` first, then `engine/BFBC2Game.exe` (`opfor-host` `find_payload`). Setup
//! therefore stages:
//! - the user's stock `BFBC2Game.exe` as `engine/frostbite.bin` (never as `OPFOREngine.exe`);
//! - the built host `OPFOREngine.exe` from the OPFOR distribution (`--host`, else the OPFOR root,
//!   else `utility/`);
//! - the bot code `opfor_bots.dll` from beside that host (round HOST-11: the host loads it from its own folder;
//!   without it the host runs with the bots off and logs why).
//!
//! A copy is skipped when the destination already holds the same bytes (idempotent), and a host
//! in `engine/` newer than the one being deployed is kept. An `engine/OPFOREngine.exe` that is
//! byte-identical to the stock `BFBC2Game.exe` (what earlier setups wrote) is always replaced.
//!
//! **The legacy proxy is retired (round HK1a, 2026-11-28).** Earlier setups also copied the old
//! `opfor-dll` crate's build to `engine/dinput8.dll`; the host loaded it when it resolved the exe's
//! DINPUT8 import, and its import patches routed the host's own file and window calls a second
//! time (docs/engine/host-patching/opfor-dll.md). Setup now removes that file when, and only when,
//! it is ours: one of the known builds' SHA-256, or a PE image carrying the crate's own build
//! identity (its source path `crates\opfor-dll\src` and its log prefix `[OPFOR] `, with the
//! `DirectInput8Create` export). Any other `dinput8.dll` (a user's input wrapper) is left alone.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What happened to one staged file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Staged {
    Copied,
    UpToDate,
    /// The destination is newer than the source: kept.
    KeptNewer,
    /// No source was found: nothing written.
    NoSource,
}

/// What Setup did with an `engine/dinput8.dll`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaleProxy {
    /// There is none.
    Absent,
    /// It was the retired `opfor-dll` proxy: removed.
    Removed,
    /// It is not ours: left in place.
    Foreign,
}

/// The bot DLL's file name (`opfor_bots_abi::DLL_NAME`), beside `OPFOREngine.exe`.
pub const BOTS_DLL: &str = "opfor_bots.dll";

/// The outcome for `frostbite.bin`, `OPFOREngine.exe`, `opfor_bots.dll` and a stale `dinput8.dll`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineStageReport {
    pub payload: Staged,
    pub host: Staged,
    pub bots: Staged,
    pub stale_proxy: StaleProxy,
    pub replaced_stock_host: bool,
}

/// Where the built binaries come from.
#[derive(Debug, Clone, Default)]
pub struct BinarySources {
    pub host: Option<PathBuf>,
    /// `opfor_bots.dll` beside the host source.
    pub bots: Option<PathBuf>,
}

impl BinarySources {
    /// `--host`, else `<opfor>/OPFOREngine.exe`, else `<opfor>/utility/OPFOREngine.exe`; the bot DLL from the same
    /// folder as the host.
    #[must_use]
    pub fn discover(opfor_root: &Path, host: Option<PathBuf>) -> Self {
        let find = |explicit: Option<PathBuf>, name: &str| {
            explicit.or_else(|| {
                [opfor_root.join(name), opfor_root.join("utility").join(name)]
                    .into_iter()
                    .find(|p| p.is_file())
            })
        };
        let host = find(host, "OPFOREngine.exe");
        let bots = host
            .as_deref()
            .and_then(Path::parent)
            .map(|d| d.join(BOTS_DLL))
            .filter(|p| p.is_file());
        Self { host, bots }
    }
}

fn same_bytes(a: &Path, b: &Path) -> io::Result<bool> {
    let (ma, mb) = (fs::metadata(a)?, fs::metadata(b)?);
    if ma.len() != mb.len() {
        return Ok(false);
    }
    Ok(fs::read(a)? == fs::read(b)?)
}

fn newer(dst: &Path, src: &Path) -> io::Result<bool> {
    Ok(fs::metadata(dst)?.modified()? > fs::metadata(src)?.modified()?)
}

/// Copy through a temporary name, so a failed copy never leaves a truncated binary.
fn copy_atomic(src: &Path, dst: &Path) -> io::Result<()> {
    if let Some(p) = dst.parent() {
        fs::create_dir_all(p)?;
    }
    let tmp = dst.with_extension("opfor-tmp");
    fs::copy(src, &tmp)?;
    if dst.exists() {
        fs::remove_file(dst)?;
    }
    fs::rename(&tmp, dst)
}

/// Deploy `src` to `dst` unless `dst` holds the same bytes or is newer (`keep_newer`).
fn deploy(src: &Path, dst: &Path, keep_newer: bool, force: bool) -> io::Result<Staged> {
    if dst.is_file() {
        if same_bytes(src, dst)? {
            return Ok(Staged::UpToDate);
        }
        if keep_newer && !force && newer(dst, src)? {
            return Ok(Staged::KeptNewer);
        }
    }
    copy_atomic(src, dst)?;
    Ok(Staged::Copied)
}

/// SHA-256 of the retired proxy's builds that were deployed or staged (2026-11-24 - 2026-11-27).
const RETIRED_PROXY_SHA256: [&str; 4] = [
    "cc71fb8f955326e9a6a5d9d0a42026d0a5435adba728fc236673b2709d1e0efb",
    "70e163a83bd398d00d9c4cc3e6f02e2e145e2cde2c6956ad56d64620082f606d",
    "6f2d980cca2726f68fd201f5e65af8b1748800f5ed579af2ff5d412b6bd5476f",
    "299408185c766f07b41bbc3cd53a31dba761f275a1d99336c355b0c139c8ae8c",
];

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// The retired `opfor-dll` proxy: a known build, or a PE image with the crate's build identity.
#[must_use]
pub fn is_retired_proxy(bytes: &[u8]) -> bool {
    let digest = sha256_hex(bytes);
    if RETIRED_PROXY_SHA256.contains(&digest.as_str()) {
        return true;
    }
    bytes.starts_with(b"MZ")
        && contains(bytes, br"crates\opfor-dll\src")
        && contains(bytes, b"[OPFOR] ")
        && contains(bytes, b"DirectInput8Create")
}

/// Remove `engine_dir/dinput8.dll` when it is the retired proxy; anything else stays.
pub fn remove_stale_proxy(engine_dir: &Path) -> io::Result<StaleProxy> {
    let p = engine_dir.join("dinput8.dll");
    if !p.is_file() {
        return Ok(StaleProxy::Absent);
    }
    if !is_retired_proxy(&fs::read(&p)?) {
        return Ok(StaleProxy::Foreign);
    }
    fs::remove_file(&p)?;
    Ok(StaleProxy::Removed)
}

/// Stage the payload and the host into `engine_dir` from the stock install `bfbc2_dir`, and remove
/// the retired proxy.
pub fn stage_engine_binaries(
    bfbc2_dir: &Path,
    engine_dir: &Path,
    sources: &BinarySources,
) -> Result<EngineStageReport, String> {
    let stock = bfbc2_dir.join("BFBC2Game.exe");
    if !stock.is_file() {
        return Err(format!(
            "BFBC2Game.exe not found in {}",
            bfbc2_dir.display()
        ));
    }
    let err = |what: &str, e: io::Error| format!("{what}: {e}");

    // refuse a host source that is the stock executable before anything is written
    let host_src = sources.host.as_ref().filter(|p| p.is_file());
    if let Some(src) = host_src
        && same_bytes(src, &stock).map_err(|e| err("OPFOREngine.exe", e))?
    {
        return Err(format!(
            "{} is the stock BFBC2Game.exe, not the built OPFOR host",
            src.display()
        ));
    }

    // the payload: always the stock executable's bytes (a stock exe is never "newer")
    let payload = deploy(&stock, &engine_dir.join("frostbite.bin"), false, false)
        .map_err(|e| err("frostbite.bin", e))?;

    // the host: the built OPFOREngine.exe, never the stock executable
    let host_dst = engine_dir.join("OPFOREngine.exe");
    let stock_host = host_dst.is_file()
        && same_bytes(&stock, &host_dst).map_err(|e| err("OPFOREngine.exe", e))?;
    let host = match host_src {
        Some(src) => {
            deploy(src, &host_dst, true, stock_host).map_err(|e| err("OPFOREngine.exe", e))?
        }
        None => Staged::NoSource,
    };

    // the bot DLL with its host: replaced whenever the host was, else kept when newer (a live-rebuilt pair)
    let bots = match (host_src, sources.bots.as_ref().filter(|p| p.is_file())) {
        (Some(_), Some(src)) => deploy(
            src,
            &engine_dir.join(BOTS_DLL),
            true,
            host == Staged::Copied,
        )
        .map_err(|e| err(BOTS_DLL, e))?,
        _ => Staged::NoSource,
    };

    let stale_proxy = remove_stale_proxy(engine_dir).map_err(|e| err("dinput8.dll", e))?;

    Ok(EngineStageReport {
        payload,
        host,
        bots,
        stale_proxy,
        replaced_stock_host: stock_host && host == Staged::Copied,
    })
}

/// Print a report line per binary; a missing host is a warning, not an error.
pub fn print_report(r: &EngineStageReport, engine_dir: &Path, sources: &BinarySources) {
    let show = |name: &str, s: &Staged, src: Option<&PathBuf>| {
        let from = src.map_or_else(
            || "no source found".to_string(),
            |p| p.display().to_string(),
        );
        match s {
            Staged::Copied => println!("[engine] {name}: deployed from {from}"),
            Staged::UpToDate => println!("[engine] {name}: up to date"),
            Staged::KeptNewer => println!(
                "[engine] {name}: kept the newer copy in {}",
                engine_dir.display()
            ),
            Staged::NoSource => {
                println!("[engine] warning: {name} not deployed ({from}; pass --host)")
            }
        }
    };
    show("frostbite.bin (stock BFBC2Game.exe)", &r.payload, None);
    show("OPFOREngine.exe", &r.host, sources.host.as_ref());
    show(BOTS_DLL, &r.bots, sources.bots.as_ref());
    match r.stale_proxy {
        StaleProxy::Absent => {}
        StaleProxy::Removed => {
            println!(
                "[engine] dinput8.dll: removed the retired opfor-dll proxy (the host maps the game itself)"
            )
        }
        StaleProxy::Foreign => println!(
            "[engine] dinput8.dll: not OPFOR's, left in place (the host loads the system's DINPUT8 regardless)"
        ),
    }
    if r.replaced_stock_host {
        println!("[engine] replaced an OPFOREngine.exe that was a copy of the stock BFBC2Game.exe");
    }
}

// --- SHA-256 (FIPS 180-4, via xenolith-ledger, round XM5) ---------------------------------------

pub(crate) fn sha256_hex(data: &[u8]) -> String {
    xenolith_ledger::sha256::hex(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn tmp(tag: &str) -> Tmp {
        let p =
            std::env::temp_dir().join(format!("opfor-engine-stage-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }
    fn write(p: &Path, data: &[u8]) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }
    fn set_mtime(p: &Path, t: SystemTime) {
        fs::OpenOptions::new()
            .write(true)
            .open(p)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }

    /// stock install, OPFOR root with the built host, an empty engine/
    fn layout(t: &Tmp) -> (PathBuf, PathBuf, BinarySources) {
        let bfbc2 = t.0.join("bfbc2");
        let opfor = t.0.join("opfor");
        write(&bfbc2.join("BFBC2Game.exe"), b"STOCK-PAYLOAD");
        write(&opfor.join("OPFOREngine.exe"), b"BUILT-HOST-v2");
        let src = BinarySources::discover(&opfor, None);
        (bfbc2, opfor.join("engine"), src)
    }

    /// A stand-in for a build of the retired crate: a PE with its build identity.
    fn proxy_like() -> Vec<u8> {
        let mut b = b"MZ\x90\x00".to_vec();
        b.extend_from_slice(&[0u8; 60]);
        b.extend_from_slice(b"DirectInput8Create\0");
        b.extend_from_slice(br"crates\opfor-dll\src\lib.rs");
        b.extend_from_slice(b"\0[OPFOR] \0");
        b
    }

    #[test]
    fn sha256_matches_the_standard_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(
            sha256_hex(long),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    /// HOST-11: the bot DLL beside the host source is deployed with it, and replaced whenever the host is.
    #[test]
    fn stages_the_bot_dll_beside_the_host() {
        let t = tmp("bots");
        let (bfbc2, engine, _) = layout(&t);
        let opfor = t.0.join("opfor");
        // no DLL beside the host: nothing to deploy, the host still is
        let src = BinarySources::discover(&opfor, None);
        assert_eq!(src.bots, None);
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!((r.host, r.bots), (Staged::Copied, Staged::NoSource));
        write(&opfor.join(BOTS_DLL), b"BUILT-BOTS-v1");
        let src = BinarySources::discover(&opfor, None);
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!((r.host, r.bots), (Staged::UpToDate, Staged::Copied));
        assert_eq!(fs::read(engine.join(BOTS_DLL)).unwrap(), b"BUILT-BOTS-v1");
        let again = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(again.bots, Staged::UpToDate);
        // an explicit --host takes the DLL from its own folder
        let other = t.0.join("build");
        write(&other.join("OPFOREngine.exe"), b"BUILT-HOST-v3");
        write(&other.join(BOTS_DLL), b"BUILT-BOTS-v3");
        let src = BinarySources::discover(&opfor, Some(other.join("OPFOREngine.exe")));
        assert_eq!(src.bots.as_deref(), Some(other.join(BOTS_DLL).as_path()));
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!((r.host, r.bots), (Staged::Copied, Staged::Copied));
        assert_eq!(fs::read(engine.join(BOTS_DLL)).unwrap(), b"BUILT-BOTS-v3");
    }

    #[test]
    fn stages_payload_and_host_then_is_idempotent() {
        let t = tmp("fresh");
        let (bfbc2, engine, src) = layout(&t);
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(
            (r.payload, r.host, r.stale_proxy),
            (Staged::Copied, Staged::Copied, StaleProxy::Absent)
        );
        assert_eq!(
            fs::read(engine.join("frostbite.bin")).unwrap(),
            b"STOCK-PAYLOAD"
        );
        assert_eq!(
            fs::read(engine.join("OPFOREngine.exe")).unwrap(),
            b"BUILT-HOST-v2"
        );
        assert!(
            !engine.join("dinput8.dll").exists(),
            "the proxy is never deployed"
        );
        assert!(!engine.join("BFBC2Game.exe").exists());
        let again = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(
            (again.payload, again.host),
            (Staged::UpToDate, Staged::UpToDate)
        );
    }

    #[test]
    fn removes_the_retired_proxy_and_keeps_a_foreign_dinput8() {
        let t = tmp("proxy");
        let (bfbc2, engine, src) = layout(&t);
        write(&engine.join("dinput8.dll"), &proxy_like());
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(r.stale_proxy, StaleProxy::Removed);
        assert!(!engine.join("dinput8.dll").exists());

        // a user's own input wrapper: a PE exporting DirectInput8Create, without our build identity
        let mut foreign = b"MZ\x90\x00".to_vec();
        foreign.extend_from_slice(b"DirectInput8Create\0some-input-wrapper\0[OPFOR] \0");
        write(&engine.join("dinput8.dll"), &foreign);
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(r.stale_proxy, StaleProxy::Foreign);
        assert_eq!(fs::read(engine.join("dinput8.dll")).unwrap(), foreign);
    }

    #[test]
    fn retired_builds_are_known_by_digest_or_identity() {
        assert!(!is_retired_proxy(b"MZ not ours"));
        assert!(is_retired_proxy(&proxy_like()));
        // every digest is a well-formed lower-case SHA-256 (the deployed builds also carry the identity)
        assert!(RETIRED_PROXY_SHA256.iter().all(|d| {
            d.len() == 64
                && d.bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        }));
    }

    #[test]
    fn keeps_a_newer_host() {
        let t = tmp("newer");
        let (bfbc2, engine, src) = layout(&t);
        write(&engine.join("OPFOREngine.exe"), b"LIVE-REBUILT-HOST-v3");
        set_mtime(
            src.host.as_ref().unwrap(),
            SystemTime::now() - Duration::from_secs(3600),
        );
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(r.host, Staged::KeptNewer);
        assert_eq!(
            fs::read(engine.join("OPFOREngine.exe")).unwrap(),
            b"LIVE-REBUILT-HOST-v3"
        );
    }

    #[test]
    fn replaces_a_host_that_is_the_stock_exe_even_when_newer() {
        let t = tmp("stockhost");
        let (bfbc2, engine, src) = layout(&t);
        write(&engine.join("OPFOREngine.exe"), b"STOCK-PAYLOAD");
        set_mtime(
            src.host.as_ref().unwrap(),
            SystemTime::now() - Duration::from_secs(3600),
        );
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(r.host, Staged::Copied);
        assert!(r.replaced_stock_host);
        assert_eq!(
            fs::read(engine.join("OPFOREngine.exe")).unwrap(),
            b"BUILT-HOST-v2"
        );
    }

    #[test]
    fn refuses_the_stock_exe_as_host_and_warns_without_sources() {
        let t = tmp("refuse");
        let (bfbc2, engine, _) = layout(&t);
        let bad = BinarySources {
            host: Some(bfbc2.join("BFBC2Game.exe")),
            bots: None,
        };
        assert!(stage_engine_binaries(&bfbc2, &engine, &bad).is_err());
        assert!(!engine.join("OPFOREngine.exe").exists());
        let none = BinarySources::default();
        let r = stage_engine_binaries(&bfbc2, &engine, &none).unwrap();
        assert_eq!((r.payload, r.host), (Staged::Copied, Staged::NoSource));
        assert!(!engine.join("OPFOREngine.exe").exists());
    }

    #[test]
    fn missing_stock_exe_is_an_error() {
        let t = tmp("missing");
        assert!(
            stage_engine_binaries(
                &t.0.join("nope"),
                &t.0.join("engine"),
                &BinarySources::default()
            )
            .is_err()
        );
    }
}
