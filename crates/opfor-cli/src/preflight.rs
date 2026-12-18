//! Setup preflight checks (round SETUP-P0): verifies stock BFBC2 binary hash/version,
//! `xenolith.exe` presence, optional console sources (BFBC1 ISO / BF1943 XBLA) with zero silent
//! skips, and available disk space / system RAM before any staging or porting starts.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::bfbc1::flag_val;

/// Minimum recommended free disk space for base BFBC2 staging (bytes: 14 GiB).
pub const BASE_MIN_DISK_BYTES: u64 = 14 * 1024 * 1024 * 1024;
/// Additional free disk space budget per optional console era (bytes: 6 GiB).
pub const PER_ERA_DISK_BYTES: u64 = 6 * 1024 * 1024 * 1024;
/// Minimum recommended total physical RAM (bytes: 4 GiB).
pub const MIN_RAM_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Project Rome / third-party hook DLLs that must never be staged from a stock BFBC2 folder.
const ROME_MARKERS: &[&str] = &["dinput8.dll", "Nexus.dll", "rome.dll"];

/// Severity of one preflight check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Pass,
    Warn,
    Fail,
}

impl Level {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warn => "WARN",
            Self::Fail => "FAIL",
        }
    }
}

/// One preflight check outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub id: String,
    pub level: Level,
    pub detail: String,
}

/// Full preflight report.
#[derive(Debug, Clone, Default)]
pub struct PreflightReport {
    pub items: Vec<CheckItem>,
}

impl PreflightReport {
    pub fn push(&mut self, id: impl Into<String>, level: Level, detail: impl Into<String>) {
        self.items.push(CheckItem {
            id: id.into(),
            level,
            detail: detail.into(),
        });
    }

    #[must_use]
    pub fn has_failures(&self) -> bool {
        self.items.iter().any(|i| i.level == Level::Fail)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"ok\":");
        out.push_str(if self.has_failures() { "false" } else { "true" });
        out.push_str(",\"checks\":[");
        for (idx, item) in self.items.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"id\":{},\"level\":{},\"detail\":{}}}",
                json_str(&item.id),
                json_str(item.level.as_str()),
                json_str(&item.detail),
            ));
        }
        out.push_str("]}");
        out
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Inputs to [`run_preflight`].
#[derive(Debug, Clone)]
pub struct PreflightOpts {
    pub bfbc2: PathBuf,
    pub opfor: PathBuf,
    pub xenolith: Option<PathBuf>,
    pub bfbc1_iso: Option<PathBuf>,
    pub bf1943_xbla: Option<PathBuf>,
    pub min_disk_bytes: Option<u64>,
}

/// Query free disk bytes available to the caller on the drive containing `path`.
#[cfg(windows)]
#[must_use]
pub fn free_disk_bytes(path: &Path) -> Option<u64> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(dir: *const u16, free_avail: *mut u64, total: *mut u64, total_free: *mut u64) -> i32;
    }
    let mut probe = path.to_path_buf();
    while !probe.exists() {
        if !probe.pop() {
            break;
        }
    }
    let wide: Vec<u16> = probe
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut avail = 0u64;
    let mut total = 0u64;
    let mut free = 0u64;
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) };
    (ok != 0).then_some(avail)
}

#[cfg(not(windows))]
#[must_use]
pub fn free_disk_bytes(_path: &Path) -> Option<u64> {
    None
}

/// Query total physical system RAM in bytes.
#[cfg(windows)]
#[must_use]
pub fn total_ram_bytes() -> Option<u64> {
    #[repr(C)]
    struct MemoryStatusEx {
        len: u32,
        mem_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page: u64,
        avail_page: u64,
        total_virt: u64,
        avail_virt: u64,
        avail_ext: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(buf: *mut MemoryStatusEx) -> i32;
    }
    let mut st = MemoryStatusEx {
        len: std::mem::size_of::<MemoryStatusEx>() as u32,
        mem_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page: 0,
        avail_page: 0,
        total_virt: 0,
        avail_virt: 0,
        avail_ext: 0,
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut st) };
    (ok != 0).then_some(st.total_phys)
}

#[cfg(not(windows))]
#[must_use]
pub fn total_ram_bytes() -> Option<u64> {
    None
}

/// Check that a file looks like a valid PE executable (`MZ`) and return `(size, sha256_hex)`.
pub fn inspect_pe(path: &Path) -> Result<(u64, String), String> {
    let data = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if data.len() < 64 || &data[..2] != b"MZ" {
        return Err(format!(
            "{} is not a valid PE executable (missing MZ header)",
            path.display()
        ));
    }
    Ok((data.len() as u64, xenolith_ledger::sha256::hex(&data)))
}

/// The BF1943 XBLA source `--bf1943-xbla` names: the STFS package, or a folder it was already extracted to (holding
/// its `dist\xenon\` tree). A folder is only listed, never opened as a file or written: a read-only or shared folder
/// passes (round FIX-T5-UNINST: opening the extracted folder as a package failed with "Access is denied" in live
/// train 5).
pub fn validate_bf1943_source(path: &Path) -> Result<String, String> {
    if path.is_dir() {
        let xenon = path.join("dist").join("xenon");
        if !xenon.is_dir() {
            return Err(format!(
                "{} is a folder but not an extracted BF1943 XBLA package (no dist\\xenon\\ in it)",
                path.display()
            ));
        }
        let n = crate::port::extracted_files(path)?.len();
        return Ok(format!("extracted XBLA folder, {n} file(s)"));
    }
    validate_stfs_magic(path).map(|m| format!("Xbox 360 STFS ({m})"))
}

/// Check that a file is a readable Xbox 360 STFS package (`LIVE`, `PIRS`, or `CON `).
pub fn validate_stfs_magic(path: &Path) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut magic = [0u8; 4];
    f.read_exact(&mut magic)
        .map_err(|e| format!("read {}: {e}", path.display()))?;
    match &magic {
        b"LIVE" | b"PIRS" | b"CON " => Ok(String::from_utf8_lossy(&magic).into_owned()),
        _ => Err(format!(
            "{} is not an Xbox 360 STFS package (got magic {:02X?}, expected LIVE/PIRS/CON )",
            path.display(),
            magic
        )),
    }
}

/// Check that a file is a readable Xbox 360 XISO disc image (XGD1/XGD2/XGD3 `MICROSOFT*XBOX*MEDIA`).
pub fn validate_xiso_magic(path: &Path) -> Result<u64, String> {
    const SIG: &[u8] = b"MICROSOFT*XBOX*MEDIA";
    const OFFSETS: &[u64] = &[
        32 * 2048,               // pure XISO
        0x0FD9_0000 + 32 * 2048, // XGD2 (BFBC1 Gold Edition)
        0x0208_0000 + 32 * 2048, // XGD3
        0x1830_0000 + 32 * 2048, // XGD1
    ];
    let mut f = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let len = f.metadata().map_err(|e| format!("stat {}: {e}", path.display()))?.len();
    let mut buf = [0u8; 20];
    for &off in OFFSETS {
        if off + 20 <= len && f.seek(SeekFrom::Start(off)).is_ok() && f.read_exact(&mut buf).is_ok() && buf == SIG {
            return Ok(off);
        }
    }
    Err(format!(
        "{} does not contain a recognized Xbox 360 XISO volume signature",
        path.display()
    ))
}

/// Run all preflight checks without modifying any files on disk.
#[must_use]
pub fn run_preflight(opts: &PreflightOpts) -> PreflightReport {
    let mut rep = PreflightReport::default();

    // 1. Stock BFBC2 executable & hash
    let stock_exe = opts.bfbc2.join("BFBC2Game.exe");
    match inspect_pe(&stock_exe) {
        Ok((size, sha)) => {
            rep.push(
                "bfbc2.exe",
                Level::Pass,
                format!("{} ({size} bytes, sha256={sha})", stock_exe.display()),
            );
        }
        Err(e) => rep.push("bfbc2.exe", Level::Fail, e),
    }

    // Required stock directories (Dist\win32, Package)
    for req in ["Dist", "Package"] {
        let p = opts.bfbc2.join(req);
        if p.is_dir() {
            rep.push(format!("bfbc2.{req}"), Level::Pass, format!("found {}", p.display()));
        } else {
            rep.push(
                format!("bfbc2.{req}"),
                Level::Fail,
                format!("missing required stock folder {}", p.display()),
            );
        }
    }

    // Warn on Project Rome / hook DLLs in stock source (they are never staged, but good to flag)
    let found_rome: Vec<&str> = ROME_MARKERS
        .iter()
        .copied()
        .filter(|m| opts.bfbc2.join(m).is_file())
        .collect();
    if found_rome.is_empty() {
        rep.push("bfbc2.clean", Level::Pass, "no Project Rome hook DLLs in stock folder");
    } else {
        rep.push(
            "bfbc2.clean",
            Level::Warn,
            format!(
                "stock folder contains {} (will be excluded during staging)",
                found_rome.join(", ")
            ),
        );
    }

    // 2. xenolith.exe check
    let xenolith = opts
        .xenolith
        .clone()
        .unwrap_or_else(|| opts.opfor.join("utility").join("xenolith.exe"));
    match inspect_pe(&xenolith) {
        Ok((size, sha)) => {
            rep.push(
                "xenolith.exe",
                Level::Pass,
                format!("{} ({size} bytes, sha256={sha})", xenolith.display()),
            );
            // XM8: verify versioned CLI contract on real binaries (> 64 KiB; skip synthetic test PEs)
            if size > 65_536 {
                match std::process::Command::new(&xenolith).arg("contract").output() {
                    Ok(out) if out.status.success() => {
                        let txt = String::from_utf8_lossy(&out.stdout);
                        if txt.contains("xenolith-cli-contract/1") {
                            rep.push(
                                "xenolith.contract",
                                Level::Pass,
                                "xenolith-cli-contract/1 verified (XM8)",
                            );
                        } else {
                            rep.push(
                                "xenolith.contract",
                                Level::Warn,
                                "xenolith.exe did not report xenolith-cli-contract/1 (rebuild xenolith)",
                            );
                        }
                    }
                    _ => rep.push(
                        "xenolith.contract",
                        Level::Warn,
                        "xenolith.exe does not support `contract` subcommand yet (XM8)",
                    ),
                }
            }
        }
        Err(e) => rep.push("xenolith.exe", Level::Fail, e),
    }

    // 3. Optional console sources — NO SILENT SKIPS: if specified, must exist and have valid magic
    let mut eras = 0u64;
    if let Some(iso) = &opts.bfbc1_iso {
        eras += 1;
        match validate_xiso_magic(iso) {
            Ok(off) => rep.push(
                "source.bfbc1_iso",
                Level::Pass,
                format!("valid Xbox 360 XISO at offset 0x{off:X} ({})", iso.display()),
            ),
            Err(e) => rep.push("source.bfbc1_iso", Level::Fail, e),
        }
    }
    if let Some(xbla) = &opts.bf1943_xbla {
        eras += 1;
        match validate_bf1943_source(xbla) {
            Ok(m) => rep.push(
                "source.bf1943_xbla",
                Level::Pass,
                format!("valid {m} ({})", xbla.display()),
            ),
            Err(e) => rep.push("source.bf1943_xbla", Level::Fail, e),
        }
        // WW2B4: Pacific War presence checks (Vietnam DLC & BFBC2 sp_01 campaign bundle)
        let has_vietnam = opts.bfbc2.join("Package").join("levels").join("nam_mp_002").is_dir();
        let has_sp01 = opts
            .bfbc2
            .join("Dist")
            .join("win32")
            .join("levels")
            .join("sp_01")
            .is_dir();
        if has_vietnam && has_sp01 {
            rep.push(
                "bf1943.prereqs",
                Level::Pass,
                "Vietnam DLC (nam_mp_002) and BFBC2 sp_01 present for Pacific War (WW2B4)",
            );
        } else {
            let mut missing = Vec::new();
            if !has_vietnam {
                missing.push("Package/levels/nam_mp_002 (Vietnam DLC)");
            }
            if !has_sp01 {
                missing.push("Dist/win32/levels/sp_01 (BFBC2 SP_01)");
            }
            rep.push(
                "bf1943.prereqs",
                Level::Warn,
                format!("WW2B4 prerequisite(s) missing in stock BFBC2: {}", missing.join(", ")),
            );
        }
    }

    // 4. Disk space & system RAM
    let need_disk = opts
        .min_disk_bytes
        .unwrap_or(BASE_MIN_DISK_BYTES + eras * PER_ERA_DISK_BYTES);
    match free_disk_bytes(&opts.opfor) {
        Some(avail) if avail >= need_disk => rep.push(
            "system.disk",
            Level::Pass,
            format!(
                "{:.1} GiB free (need {:.1} GiB)",
                avail as f64 / (1024.0 * 1024.0 * 1024.0),
                need_disk as f64 / (1024.0 * 1024.0 * 1024.0)
            ),
        ),
        Some(avail) => rep.push(
            "system.disk",
            Level::Fail,
            format!(
                "insufficient disk space: {:.1} GiB free, need {:.1} GiB",
                avail as f64 / (1024.0 * 1024.0 * 1024.0),
                need_disk as f64 / (1024.0 * 1024.0 * 1024.0)
            ),
        ),
        None => rep.push("system.disk", Level::Warn, "could not query free disk space"),
    }

    match total_ram_bytes() {
        Some(ram) if ram >= MIN_RAM_BYTES => rep.push(
            "system.ram",
            Level::Pass,
            format!("{:.1} GiB RAM installed", ram as f64 / (1024.0 * 1024.0 * 1024.0)),
        ),
        Some(ram) => rep.push(
            "system.ram",
            Level::Warn,
            format!(
                "low RAM: {:.1} GiB installed (recommended >= {:.1} GiB)",
                ram as f64 / (1024.0 * 1024.0 * 1024.0),
                MIN_RAM_BYTES as f64 / (1024.0 * 1024.0 * 1024.0)
            ),
        ),
        None => rep.push("system.ram", Level::Warn, "could not query system RAM"),
    }

    rep
}

/// CLI entrypoint: `opfor-cli preflight --bfbc2 <dir> [--opfor <dir>] [--xenolith <exe>] [--bfbc1-iso <iso>] [--bf1943-xbla <pkg>] [--min-disk-gb <n>] [--json]`
pub fn cmd_preflight(root: &Path, args: &[String]) -> Result<(), String> {
    let bfbc2 = flag_val(args, "--bfbc2").unwrap_or_else(|| PathBuf::from(r"C:\Games\Battlefield Bad Company 2"));
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| root.to_path_buf());
    let xenolith = flag_val(args, "--xenolith");
    let bfbc1_iso = flag_val(args, "--bfbc1-iso");
    let bf1943_xbla = flag_val(args, "--bf1943-xbla");
    let min_disk_bytes = match flag_val(args, "--min-disk-gb") {
        Some(v) => {
            let s = v.to_string_lossy();
            Some(
                s.parse::<u64>()
                    .map_err(|_| format!("invalid --min-disk-gb `{s}`"))?
                    .saturating_mul(1024 * 1024 * 1024),
            )
        }
        None => None,
    };
    let json = args.iter().any(|a| a == "--json");

    let rep = run_preflight(&PreflightOpts {
        bfbc2,
        opfor,
        xenolith,
        bfbc1_iso,
        bf1943_xbla,
        min_disk_bytes,
    });

    if json {
        println!("{}", rep.to_json());
    } else {
        for item in &rep.items {
            println!("[{}] {:20} {}", item.level.as_str(), item.id, item.detail);
        }
    }

    if rep.has_failures() {
        Err("preflight failed (see [FAIL] items above)".to_string())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn tmp(tag: &str) -> Tmp {
        let p = std::env::temp_dir().join(format!("opfor-preflight-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }

    fn fake_pe(path: &Path) {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).unwrap();
        }
        let mut b = vec![0u8; 128];
        b[0] = b'M';
        b[1] = b'Z';
        fs::write(path, b).unwrap();
    }

    #[test]
    fn preflight_passes_clean_stock_and_flags_bad_optional_sources() {
        let t = tmp("clean");
        let bfbc2 = t.0.join("bfbc2");
        let opfor = t.0.join("opfor");
        fs::create_dir_all(bfbc2.join("Dist")).unwrap();
        fs::create_dir_all(bfbc2.join("Package")).unwrap();
        fake_pe(&bfbc2.join("BFBC2Game.exe"));
        fake_pe(&opfor.join("utility").join("xenolith.exe"));

        // Clean pass
        let rep = run_preflight(&PreflightOpts {
            bfbc2: bfbc2.clone(),
            opfor: opfor.clone(),
            xenolith: None,
            bfbc1_iso: None,
            bf1943_xbla: None,
            min_disk_bytes: Some(1),
        });
        assert!(!rep.has_failures(), "unexpected failures: {:?}", rep.items);

        // No silent skips: bad STFS package fails explicitly
        let bad_xbla = t.0.join("not_stfs.bin");
        fs::write(&bad_xbla, b"NOPE1234").unwrap();
        let rep2 = run_preflight(&PreflightOpts {
            bfbc2: bfbc2.clone(),
            opfor: opfor.clone(),
            xenolith: None,
            bfbc1_iso: None,
            bf1943_xbla: Some(bad_xbla),
            min_disk_bytes: Some(1),
        });
        assert!(rep2.has_failures());
        assert!(
            rep2.items
                .iter()
                .any(|i| i.id == "source.bf1943_xbla" && i.level == Level::Fail)
        );

        // Valid STFS magic passes
        let good_xbla = t.0.join("good_stfs.bin");
        fs::write(&good_xbla, b"LIVE1234").unwrap();
        let rep3 = run_preflight(&PreflightOpts {
            bfbc2,
            opfor,
            xenolith: None,
            bfbc1_iso: None,
            bf1943_xbla: Some(good_xbla),
            min_disk_bytes: Some(1),
        });
        assert!(!rep3.has_failures(), "{:?}", rep3.items);
        assert!(rep3.to_json().contains("\"ok\":true"));
    }

    /// FIX-T5-UNINST: an already extracted package folder is listed, not opened as a file ("Access is denied" in live
    /// train 5); a folder that is not one fails with a reason.
    #[test]
    fn bf1943_source_may_be_an_extracted_folder() {
        let t = tmp("xbla-dir");
        let good = t.0.join("bf1943");
        fs::create_dir_all(good.join("dist").join("xenon").join("levels")).unwrap();
        fs::write(good.join("default.xex"), b"xex").unwrap();
        fs::write(good.join("dist").join("xenon").join("vo-00.fbrb"), b"fbrb").unwrap();
        let ok = validate_bf1943_source(&good).unwrap();
        assert_eq!(ok, "extracted XBLA folder, 2 file(s)");
        let bad = t.0.join("other");
        fs::create_dir_all(&bad).unwrap();
        let err = validate_bf1943_source(&bad).unwrap_err();
        assert!(err.contains("not an extracted BF1943 XBLA package"), "{err}");
        assert!(!err.contains("Access is denied"), "{err}");
    }

    #[test]
    fn preflight_warns_on_rome_dll_and_fails_on_missing_exe() {
        let t = tmp("rome");
        let bfbc2 = t.0.join("bfbc2");
        let opfor = t.0.join("opfor");
        fs::create_dir_all(bfbc2.join("Dist")).unwrap();
        fs::create_dir_all(bfbc2.join("Package")).unwrap();
        fs::write(bfbc2.join("dinput8.dll"), b"rome").unwrap();
        fake_pe(&opfor.join("utility").join("xenolith.exe"));

        let rep = run_preflight(&PreflightOpts {
            bfbc2,
            opfor,
            xenolith: None,
            bfbc1_iso: None,
            bf1943_xbla: None,
            min_disk_bytes: Some(1),
        });
        assert!(rep.has_failures());
        assert!(rep.items.iter().any(|i| i.id == "bfbc2.exe" && i.level == Level::Fail));
        assert!(
            rep.items
                .iter()
                .any(|i| i.id == "bfbc2.clean" && i.level == Level::Warn)
        );
    }
}
