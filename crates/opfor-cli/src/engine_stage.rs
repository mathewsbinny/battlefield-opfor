//! The engine binaries `setup-bfbc2` / `setup-engine` stage into `engine/`.
//!
//! `OPFOREngine.exe` (`opfor-host`) maps the Frostbite payload itself and looks for it as
//! `engine/frostbite.bin` first, then `engine/BFBC2Game.exe` (`opfor-host` `find_payload`). Setup
//! therefore stages:
//! - the user's stock `BFBC2Game.exe` as `engine/frostbite.bin` (never as `OPFOREngine.exe`);
//! - the built host `OPFOREngine.exe` from the OPFOR distribution (`--host`, else the OPFOR root,
//!   else `utility/`).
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

/// The outcome for `frostbite.bin`, `OPFOREngine.exe` and a stale `dinput8.dll`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineStageReport {
    pub payload: Staged,
    pub host: Staged,
    pub stale_proxy: StaleProxy,
    pub replaced_stock_host: bool,
}

/// Where the built binaries come from.
#[derive(Debug, Clone, Default)]
pub struct BinarySources {
    pub host: Option<PathBuf>,
}

impl BinarySources {
    /// `--host`, else `<opfor>/OPFOREngine.exe`, else `<opfor>/utility/OPFOREngine.exe`.
    #[must_use]
    pub fn discover(opfor_root: &Path, host: Option<PathBuf>) -> Self {
        let find = |explicit: Option<PathBuf>, name: &str| {
            explicit.or_else(|| {
                [opfor_root.join(name), opfor_root.join("utility").join(name)]
                    .into_iter()
                    .find(|p| p.is_file())
            })
        };
        Self {
            host: find(host, "OPFOREngine.exe"),
        }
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

    let stale_proxy = remove_stale_proxy(engine_dir).map_err(|e| err("dinput8.dll", e))?;

    Ok(EngineStageReport {
        payload,
        host,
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
    match r.stale_proxy {
        StaleProxy::Absent => {}
        StaleProxy::Removed => {
            println!("[engine] dinput8.dll: removed the retired opfor-dll proxy (the host maps the game itself)")
        }
        StaleProxy::Foreign => println!(
            "[engine] dinput8.dll: not OPFOR's, left in place (the host loads the system's DINPUT8 regardless)"
        ),
    }
    if r.replaced_stock_host {
        println!("[engine] replaced an OPFOREngine.exe that was a copy of the stock BFBC2Game.exe");
    }
}

// --- SHA-256 (FIPS 180-4), for the retired builds' digests --------------------------------------

const K: [u32; 64] = [
    0x428a_2f98, 0x7137_4491, 0xb5c0_fbcf, 0xe9b5_dba5, 0x3956_c25b, 0x59f1_11f1, 0x923f_82a4, 0xab1c_5ed5,
    0xd807_aa98, 0x1283_5b01, 0x2431_85be, 0x550c_7dc3, 0x72be_5d74, 0x80de_b1fe, 0x9bdc_06a7, 0xc19b_f174,
    0xe49b_69c1, 0xefbe_4786, 0x0fc1_9dc6, 0x240c_a1cc, 0x2de9_2c6f, 0x4a74_84aa, 0x5cb0_a9dc, 0x76f9_88da,
    0x983e_5152, 0xa831_c66d, 0xb003_27c8, 0xbf59_7fc7, 0xc6e0_0bf3, 0xd5a7_9147, 0x06ca_6351, 0x1429_2967,
    0x27b7_0a85, 0x2e1b_2138, 0x4d2c_6dfc, 0x5338_0d13, 0x650a_7354, 0x766a_0abb, 0x81c2_c92e, 0x9272_2c85,
    0xa2bf_e8a1, 0xa81a_664b, 0xc24b_8b70, 0xc76c_51a3, 0xd192_e819, 0xd699_0624, 0xf40e_3585, 0x106a_a070,
    0x19a4_c116, 0x1e37_6c08, 0x2748_774c, 0x34b0_bcb5, 0x391c_0cb3, 0x4ed8_aa4a, 0x5b9c_ca4f, 0x682e_6ff3,
    0x748f_82ee, 0x78a5_636f, 0x84c8_7814, 0x8cc7_0208, 0x90be_fffa, 0xa450_6ceb, 0xbef9_a3f7, 0xc671_78f2,
];

pub(crate) fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0xa54f_f53a, 0x510e_527f, 0x9b05_688c, 0x1f83_d9ab, 0x5be0_cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, c) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*c);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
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
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(sha256_hex(long), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }

    #[test]
    fn stages_payload_and_host_then_is_idempotent() {
        let t = tmp("fresh");
        let (bfbc2, engine, src) = layout(&t);
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!((r.payload, r.host, r.stale_proxy), (Staged::Copied, Staged::Copied, StaleProxy::Absent));
        assert_eq!(fs::read(engine.join("frostbite.bin")).unwrap(), b"STOCK-PAYLOAD");
        assert_eq!(fs::read(engine.join("OPFOREngine.exe")).unwrap(), b"BUILT-HOST-v2");
        assert!(!engine.join("dinput8.dll").exists(), "the proxy is never deployed");
        assert!(!engine.join("BFBC2Game.exe").exists());
        let again = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!((again.payload, again.host), (Staged::UpToDate, Staged::UpToDate));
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
        assert!(RETIRED_PROXY_SHA256.iter().all(|d| d.len() == 64 && d.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())));
    }

    #[test]
    fn keeps_a_newer_host() {
        let t = tmp("newer");
        let (bfbc2, engine, src) = layout(&t);
        write(&engine.join("OPFOREngine.exe"), b"LIVE-REBUILT-HOST-v3");
        set_mtime(src.host.as_ref().unwrap(), SystemTime::now() - Duration::from_secs(3600));
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(r.host, Staged::KeptNewer);
        assert_eq!(fs::read(engine.join("OPFOREngine.exe")).unwrap(), b"LIVE-REBUILT-HOST-v3");
    }

    #[test]
    fn replaces_a_host_that_is_the_stock_exe_even_when_newer() {
        let t = tmp("stockhost");
        let (bfbc2, engine, src) = layout(&t);
        write(&engine.join("OPFOREngine.exe"), b"STOCK-PAYLOAD");
        set_mtime(src.host.as_ref().unwrap(), SystemTime::now() - Duration::from_secs(3600));
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(r.host, Staged::Copied);
        assert!(r.replaced_stock_host);
        assert_eq!(fs::read(engine.join("OPFOREngine.exe")).unwrap(), b"BUILT-HOST-v2");
    }

    #[test]
    fn refuses_the_stock_exe_as_host_and_warns_without_sources() {
        let t = tmp("refuse");
        let (bfbc2, engine, _) = layout(&t);
        let bad = BinarySources { host: Some(bfbc2.join("BFBC2Game.exe")) };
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
            stage_engine_binaries(&t.0.join("nope"), &t.0.join("engine"), &BinarySources::default()).is_err()
        );
    }
}
