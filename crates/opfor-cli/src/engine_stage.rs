//! The engine binaries `setup-bfbc2` / `setup-engine` stage into `engine/`.
//!
//! `OPFOREngine.exe` (`opfor-host`) maps the Frostbite payload itself and looks for it as
//! `engine/frostbite.bin` first, then `engine/BFBC2Game.exe` (`opfor-host` `find_payload`). Setup
//! therefore stages:
//! - the user's stock `BFBC2Game.exe` as `engine/frostbite.bin` (never as `OPFOREngine.exe`);
//! - the built host `OPFOREngine.exe` and the built `dinput8.dll` (`opfor-dll`) from the OPFOR
//!   distribution (`--host` / `--dinput8`, else the OPFOR root, else `utility/`).
//!
//! A copy is skipped when the destination already holds the same bytes (idempotent), and a host or
//! proxy in `engine/` newer than the one being deployed is kept. An `engine/OPFOREngine.exe` that is
//! byte-identical to the stock `BFBC2Game.exe` (what earlier setups wrote) is always replaced.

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

/// The outcome for `frostbite.bin`, `OPFOREngine.exe` and `dinput8.dll`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineStageReport {
    pub payload: Staged,
    pub host: Staged,
    pub dinput8: Staged,
    pub replaced_stock_host: bool,
}

/// Where the built binaries come from.
#[derive(Debug, Clone, Default)]
pub struct BinarySources {
    pub host: Option<PathBuf>,
    pub dinput8: Option<PathBuf>,
}

impl BinarySources {
    /// `--host` / `--dinput8`, else `<opfor>/<name>`, else `<opfor>/utility/<name>`.
    #[must_use]
    pub fn discover(opfor_root: &Path, host: Option<PathBuf>, dinput8: Option<PathBuf>) -> Self {
        let find = |explicit: Option<PathBuf>, name: &str| {
            explicit.or_else(|| {
                [opfor_root.join(name), opfor_root.join("utility").join(name)]
                    .into_iter()
                    .find(|p| p.is_file())
            })
        };
        Self {
            host: find(host, "OPFOREngine.exe"),
            dinput8: find(dinput8, "dinput8.dll"),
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

/// Stage the payload, host and proxy into `engine_dir` from the stock install `bfbc2_dir`.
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

    let dinput8 = match &sources.dinput8 {
        Some(src) if src.is_file() => deploy(src, &engine_dir.join("dinput8.dll"), true, false)
            .map_err(|e| err("dinput8.dll", e))?,
        _ => Staged::NoSource,
    };

    Ok(EngineStageReport {
        payload,
        host,
        dinput8,
        replaced_stock_host: stock_host && host == Staged::Copied,
    })
}

/// Print a report line per binary; a missing host or proxy is a warning, not an error.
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
                println!("[engine] warning: {name} not deployed ({from}; pass --host / --dinput8)")
            }
        }
    };
    show("frostbite.bin (stock BFBC2Game.exe)", &r.payload, None);
    show("OPFOREngine.exe", &r.host, sources.host.as_ref());
    show("dinput8.dll", &r.dinput8, sources.dinput8.as_ref());
    if r.replaced_stock_host {
        println!("[engine] replaced an OPFOREngine.exe that was a copy of the stock BFBC2Game.exe");
    }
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

    /// stock install, OPFOR root with the built host and proxy, an empty engine/
    fn layout(t: &Tmp) -> (PathBuf, PathBuf, BinarySources) {
        let bfbc2 = t.0.join("bfbc2");
        let opfor = t.0.join("opfor");
        write(&bfbc2.join("BFBC2Game.exe"), b"STOCK-PAYLOAD");
        write(&opfor.join("OPFOREngine.exe"), b"BUILT-HOST-v2");
        write(&opfor.join("utility").join("dinput8.dll"), b"BUILT-PROXY");
        let src = BinarySources::discover(&opfor, None, None);
        (bfbc2, opfor.join("engine"), src)
    }

    #[test]
    fn stages_payload_host_and_proxy_then_is_idempotent() {
        let t = tmp("fresh");
        let (bfbc2, engine, src) = layout(&t);
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(
            (r.payload, r.host, r.dinput8),
            (Staged::Copied, Staged::Copied, Staged::Copied)
        );
        assert_eq!(
            fs::read(engine.join("frostbite.bin")).unwrap(),
            b"STOCK-PAYLOAD"
        );
        assert_eq!(
            fs::read(engine.join("OPFOREngine.exe")).unwrap(),
            b"BUILT-HOST-v2"
        );
        assert_eq!(
            fs::read(engine.join("dinput8.dll")).unwrap(),
            b"BUILT-PROXY"
        );
        assert!(!engine.join("BFBC2Game.exe").exists());
        let again = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!(
            (again.payload, again.host, again.dinput8),
            (Staged::UpToDate, Staged::UpToDate, Staged::UpToDate)
        );
    }

    #[test]
    fn keeps_a_newer_host_and_proxy() {
        let t = tmp("newer");
        let (bfbc2, engine, src) = layout(&t);
        write(&engine.join("OPFOREngine.exe"), b"LIVE-REBUILT-HOST-v3");
        write(&engine.join("dinput8.dll"), b"LIVE-PROXY");
        let old = SystemTime::now() - Duration::from_secs(3600);
        set_mtime(src.host.as_ref().unwrap(), old);
        set_mtime(src.dinput8.as_ref().unwrap(), old);
        let r = stage_engine_binaries(&bfbc2, &engine, &src).unwrap();
        assert_eq!((r.host, r.dinput8), (Staged::KeptNewer, Staged::KeptNewer));
        assert_eq!(
            fs::read(engine.join("OPFOREngine.exe")).unwrap(),
            b"LIVE-REBUILT-HOST-v3"
        );
        assert_eq!(fs::read(engine.join("dinput8.dll")).unwrap(), b"LIVE-PROXY");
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
            dinput8: None,
        };
        assert!(stage_engine_binaries(&bfbc2, &engine, &bad).is_err());
        assert!(!engine.join("OPFOREngine.exe").exists());
        let none = BinarySources::default();
        let r = stage_engine_binaries(&bfbc2, &engine, &none).unwrap();
        assert_eq!(
            (r.payload, r.host, r.dinput8),
            (Staged::Copied, Staged::NoSource, Staged::NoSource)
        );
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
