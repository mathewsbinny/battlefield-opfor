//! Pure-Rust staging and batch porting drivers for Project OPFOR (`opfor-cli`):
//! - `setup-bfbc2`: Stage user's read-only PC BFBC2 install into `engine/` + extract Hub logos.
//! - `build-havok-template`: Synthesize unified multi-shape PC Havok 5.5.0 template from BFBC2.
//! - `port-bf1943`: Read-only Xbox 360 XBLA STFS extractor + batch `xenolith port-fbrb` + Hub logo.
//! - `port-bfbc1`: Read-only Xbox 360 ISO batch porting driver (MP/SP/Oasis/All) using `xenolith`.
#![deny(unsafe_code)]

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::bfbc1::{FbrbEntry, copy_iso_range, flag_val, index_iso, read_fbrb, write_fbrb};

const HAVOK_MAGIC: [u8; 8] = [0x57, 0xE0, 0xE0, 0x57, 0x10, 0xC0, 0xC0, 0x10];

const MP_LEVELS: &[&str] = &[
    "mp_beachhead_day1",
    "mp_beachhead_day2",
    "mp_harbour_day1",
    "mp_harbour_day2",
    "mp_ignition_day1",
    "mp_ignition_day2",
    "mp_monastery_day1",
    "mp_monastery_day2",
];

const SP_LEVELS: &[&str] = &[
    "sp_01_greenacres",
    "sp_02_traitor_of_zabograd",
    "sp_03_crossroads",
    "sp_05_par_for_the_course",
    "sp_06_hot_zone",
    "sp_07_pow",
    "sp_08_ghost_town",
];

fn flag_str(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn run_xenolith(xenolith: &Path, args: &[String]) -> Result<String, String> {
    let out = Command::new(xenolith)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {}: {e}", xenolith.display()))?;
    if !out.status.success() {
        return Err(format!(
            "xenolith {} failed (exit {:?}): {}",
            args.first().map_or("", String::as_str),
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn copy_if_size_differs(src: &Path, dst: &Path) -> Result<bool, String> {
    let sm = fs::metadata(src).map_err(|e| format!("stat {}: {e}", src.display()))?;
    if let Ok(dm) = fs::metadata(dst)
        && dm.is_file()
        && dm.len() == sm.len()
    {
        return Ok(false);
    }
    if let Some(p) = dst.parent() {
        fs::create_dir_all(p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
    }
    fs::copy(src, dst).map_err(|e| format!("copy {} -> {}: {e}", src.display(), dst.display()))?;
    Ok(true)
}

// ---------------------------------------------------------------------------
// 1. `setup-bfbc2` (replaces utility/setup_bfbc2.py)
// ---------------------------------------------------------------------------

/// The stock root files the host needs in `engine\`, copied as they are. `BFBC2Game.exe` is not one of them: it is
/// staged as `engine\frostbite.bin` (`engine_stage`), never over `engine\OPFOREngine.exe`. Everything else in the
/// game folder's root (the updater, the uninstaller, `UpdateHistory.log`, Project Rome's files) stays out.
pub const RUNTIME_ROOT_FILES: &[&str] = &[
    "binkw32.dll",
    "D3DCompiler_42.dll",
    "D3DX9_42.dll",
    "d3dx10_42.dll",
    "d3dx11_42.dll",
    "database.dbmanifest",
    "dfe",
    "dialoglogo128x128.jpg",
    "InstallationData.xml",
    "winui.dll",
];

/// The runtime folders under `Package\` (with the `.fbrb` bundles at its root).
const PACKAGE_DIRS: &[&str] = &["async", "levels", "menu"];

/// Where one file of the stock folder goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Staging {
    /// `engine\<same path>`
    Engine,
    /// `modules\vietnam\levels\<this path>` (a `Package\levels\nam_*` level: the Vietnam module)
    Vietnam(PathBuf),
    /// not a runtime file of the base game
    Skip,
}

/// The rule for a path relative to the stock folder (fix5: an explicit list instead of whole folders). The root's
/// [`RUNTIME_ROOT_FILES`]; `Dist\win32\**` and `Output\win32\**` (stray folders beside `win32`, such as an audit's
/// output, stay out); `Package\` `.fbrb` bundles and its `async`, `menu` and `levels` folders, the `nam_*` levels
/// going to the Vietnam module. Anything else (`Support\`, an editor's folder, the updater) is skipped.
#[must_use]
pub fn staging_of(rel: &Path) -> Staging {
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    match parts.as_slice() {
        [name] if RUNTIME_ROOT_FILES.iter().any(|f| f.eq_ignore_ascii_case(name)) => Staging::Engine,
        [top, win, _, ..] if (top == "dist" || top == "output") && win == "win32" => Staging::Engine,
        [pkg, name] if pkg == "package" && name.ends_with(".fbrb") => Staging::Engine,
        [pkg, levels, lv, _, ..] if pkg == "package" && levels == "levels" && lv.starts_with("nam_") => {
            Staging::Vietnam(rel.components().skip(2).collect())
        }
        [pkg, dir, _, ..] if pkg == "package" && PACKAGE_DIRS.contains(&dir.as_str()) => Staging::Engine,
        _ => Staging::Skip,
    }
}

/// What [`stage_runtime`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct StageCounts {
    pub copied: usize,
    pub up_to_date: usize,
    pub vietnam: usize,
    /// files left out, and the root names they sat under (`BFBC2Updater.exe`, `Output`, `Support` ...)
    pub skipped: usize,
    pub skipped_roots: Vec<String>,
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for ent in fs::read_dir(dir).map_err(|e| format!("readdir {}: {e}", dir.display()))? {
        let ent = ent.map_err(|e| e.to_string())?;
        let ft = ent.file_type().map_err(|e| e.to_string())?;
        if ft.is_dir() {
            walk_files(&ent.path(), out)?;
        } else if ft.is_file() {
            out.push(ent.path());
        }
    }
    Ok(())
}

/// Copy the stock folder's runtime files into `<opfor>\engine` (and the Vietnam levels into its module) by
/// [`staging_of`]; a file whose size already matches is left alone. The game exe is skipped (`engine_stage`).
pub fn stage_runtime(src: &Path, opfor: &Path) -> Result<StageCounts, String> {
    let engine = opfor.join("engine");
    let vietnam = opfor.join("modules").join("vietnam").join("levels");
    let mut files = Vec::new();
    walk_files(src, &mut files)?;
    files.sort();
    let mut c = StageCounts::default();
    for p in files {
        let rel = p.strip_prefix(src).map_err(|e| e.to_string())?;
        if rel.as_os_str().eq_ignore_ascii_case("BFBC2Game.exe") {
            continue;
        }
        let dst = match staging_of(rel) {
            Staging::Engine => engine.join(rel),
            Staging::Vietnam(sub) => {
                c.vietnam += 1;
                vietnam.join(sub)
            }
            Staging::Skip => {
                c.skipped += 1;
                let root = rel
                    .components()
                    .next()
                    .map(|x| x.as_os_str().to_string_lossy().into_owned())
                    .unwrap_or_default();
                if !c.skipped_roots.contains(&root) {
                    c.skipped_roots.push(root);
                }
                continue;
            }
        };
        if copy_if_size_differs(&p, &dst)? {
            c.copied += 1;
        } else {
            c.up_to_date += 1;
        }
    }
    Ok(c)
}

pub fn cmd_setup_bfbc2(default_root: &Path, args: &[String]) -> Result<(), String> {
    let bfbc2_dir =
        flag_val(args, "--bfbc2").ok_or("usage: opfor-cli setup-bfbc2 --bfbc2 <bfbc2_dir> --opfor <opfor_dir>")?;
    let opfor_dir = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());

    if !bfbc2_dir.join("BFBC2Game.exe").is_file() {
        return Err(format!("BFBC2Game.exe not found in {}", bfbc2_dir.display()));
    }

    let engine_dir = opfor_dir.join("engine");
    fs::create_dir_all(&engine_dir).map_err(|e| e.to_string())?;
    println!(
        "[BFBC2] Staging PC runtime from {} -> {} (original untouched)...",
        bfbc2_dir.display(),
        engine_dir.display()
    );

    // only the runtime files the host needs (fix5: a full stock folder added 154 files / 574 MiB - the updater, the
    // uninstaller, stray folders - by copying the root and whole folders); the stock exe becomes frostbite.bin below
    let counts = stage_runtime(&bfbc2_dir, &opfor_dir)?;
    let (copied, skipped) = (counts.copied, counts.up_to_date);
    if counts.vietnam > 0 {
        println!(
            "[BFBC2] {} Vietnam level files -> modules\\vietnam\\levels\\",
            counts.vietnam
        );
    }
    if counts.skipped > 0 {
        println!(
            "[BFBC2] left out {} files that are not the base game's runtime (under: {})",
            counts.skipped,
            counts.skipped_roots.join(", ")
        );
    }
    let sources = crate::engine_stage::BinarySources::discover(&opfor_dir, flag_val(args, "--host"));
    let report = crate::engine_stage::stage_engine_binaries(&bfbc2_dir, &engine_dir, &sources)?;
    crate::engine_stage::print_report(&report, &engine_dir, &sources);
    println!("[BFBC2] Done: {copied} files staged, {skipped} already up-to-date. Original BFBC2 untouched.");

    let xenolith = opfor_dir.join("utility").join("xenolith.exe");
    let pkg_menu = bfbc2_dir
        .join("Package")
        .join("menu")
        .join("main")
        .join("mainmenu-00.fbrb");
    let hub_dir = opfor_dir.join("modules").join("hub");
    if xenolith.is_file() && pkg_menu.is_file() {
        fs::create_dir_all(&hub_dir).map_err(|e| e.to_string())?;
        for (sprite_id, out_name) in [("473", "logo_bfbc2.png"), ("475", "logo_vietnam.png")] {
            let dst_logo = hub_dir.join(out_name);
            match run_xenolith(
                &xenolith,
                &[
                    "export-atlas-sprite".into(),
                    pkg_menu.display().to_string(),
                    "menu/main_nav_textures_win32".into(),
                    sprite_id.into(),
                    dst_logo.display().to_string(),
                ],
            ) {
                Ok(msg) => println!("[Hub] {msg}"),
                Err(e) => println!("[Hub] warning: could not extract {out_name}: {e}"),
            }
        }
    }
    if let Err(e) = enrich_onslaught_loader_ingame(&bfbc2_dir, &opfor_dir) {
        println!("[Onslaught] warning: could not enrich loader/ingame bundles: {e}");
    }
    // the BFBC2 and Vietnam eras' menu (round SP-2): the menu patches on the staged stock bundle, into
    // modules\bfbc2\ and, when the Vietnam module is set up, modules\vietnam\ (the same offline menu in both)
    for era in ["bfbc2", "vietnam"] {
        if era == "vietnam"
            && !opfor_dir
                .join("modules")
                .join("vietnam")
                .join("manifest.toml")
                .is_file()
        {
            continue;
        }
        let args = [
            "--opfor".to_string(),
            opfor_dir.display().to_string(),
            "--era".to_string(),
            era.to_string(),
        ];
        if let Err(e) = crate::bfbc2_menus::cmd_bfbc2_menus(&opfor_dir, &args) {
            println!("[BFBC2] warning: the menu patches were not applied for the {era} era: {e}");
        }
    }
    Ok(())
}

/// Ensure all pre-staged Onslaught levels (`modules/onslaught/levels/ons_mp_*`) have
/// native PC `Loading_Music_MP_0x_Wave.{res,dbx}` in `loader-00.fbrb` and
/// `Levels/MP_00x/UI/minimapTexture.res` in `ingame-00.fbrb` sourced from stock PC BFBC2.
fn enrich_onslaught_loader_ingame(bfbc2_dir: &Path, opfor_dir: &Path) -> Result<(), String> {
    let ons_root = opfor_dir.join("modules").join("onslaught").join("levels");
    if !ons_root.is_dir() {
        return Ok(());
    }
    let ons_pairs = [
        ("ons_mp_002", "mp_002", "loading_music_mp_02_wave"),
        ("ons_mp_004", "mp_004", "loading_music_mp_04_wave"),
        ("ons_mp_005", "mp_005", "loading_music_mp_05_wave"),
        ("ons_mp_005gr", "mp_005", "loading_music_mp_05_wave"),
        ("ons_mp_008", "mp_008", "loading_music_mp_08_wave"),
    ];
    let mut updated = 0usize;
    for (ons_lv, base_mp, music_stem) in ons_pairs {
        let ldir = ons_root.join(ons_lv);
        if !ldir.is_dir() {
            continue;
        }
        let dst_loader = ldir.join("loader-00.fbrb");
        if dst_loader.is_file() {
            let (ver, mut ents) = read_fbrb(&dst_loader)?;
            let mut seen: HashSet<String> = ents.iter().map(|e| e.name.to_ascii_lowercase()).collect();
            let mut changed = false;
            for src_dir in [
                bfbc2_dir.join("Dist").join("win32").join("levels").join(base_mp),
                bfbc2_dir.join("Package").join("levels").join(base_mp),
                bfbc2_dir.join("Package").join("levels").join(format!("{base_mp}cq")),
            ] {
                let src_loader = src_dir.join("loader-00.fbrb");
                if !src_loader.is_file() {
                    continue;
                }
                if let Ok((_, src_ents)) = read_fbrb(&src_loader) {
                    for e in src_ents {
                        let nl = e.name.to_ascii_lowercase();
                        if nl.contains(music_stem) && (nl.ends_with(".res") || nl.ends_with(".dbx")) && seen.insert(nl)
                        {
                            ents.push(e);
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                write_fbrb(&dst_loader, ver, &ents, true)?;
                updated += 1;
            }
        }
        let dst_ingame = ldir.join("ingame-00.fbrb");
        if dst_ingame.is_file() {
            let (ver, mut ents) = read_fbrb(&dst_ingame)?;
            let mut seen: HashSet<String> = ents.iter().map(|e| e.name.to_ascii_lowercase()).collect();
            let mut changed = false;
            for src_dir in [
                bfbc2_dir.join("Dist").join("win32").join("levels").join(base_mp),
                bfbc2_dir.join("Package").join("levels").join(base_mp),
            ] {
                let src_ingame = src_dir.join("ingame-00.fbrb");
                if !src_ingame.is_file() {
                    continue;
                }
                if let Ok((_, src_ents)) = read_fbrb(&src_ingame) {
                    for e in src_ents {
                        let nl = e.name.to_ascii_lowercase();
                        if e.type_name == "ITexture" && nl.ends_with("/ui/minimaptexture.res") && seen.insert(nl) {
                            ents.push(e);
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                write_fbrb(&dst_ingame, ver, &ents, true)?;
                updated += 1;
            }
        }
    }
    if updated > 0 {
        println!("[Onslaught] Enriched {updated} loader/ingame bundle(s) with native PC music & minimaps.");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 2. `build-havok-template` (replaces utility/build_havok_template.py)
// ---------------------------------------------------------------------------

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn extract_le_classnames(blob: &[u8]) -> Vec<(String, u32)> {
    let Some(m) = find_bytes(blob, &HAVOK_MAGIC) else {
        return Vec::new();
    };
    if m + 64 > blob.len() || blob[m + 0x11] != 1 {
        return Vec::new();
    }
    let num_secs = u32::from_le_bytes(blob[m + 20..m + 24].try_into().unwrap()) as usize;
    for si in 0..num_secs {
        let so = m + 64 + si * 48;
        if so + 48 > blob.len() {
            break;
        }
        let tag_raw = &blob[so..so + 19];
        let tag_end = tag_raw.iter().position(|&b| b == 0).unwrap_or(19);
        if &tag_raw[..tag_end] == b"__classnames__" {
            let abs_off = u32::from_le_bytes(blob[so + 20..so + 24].try_into().unwrap()) as usize;
            let loc_off = u32::from_le_bytes(blob[so + 24..so + 28].try_into().unwrap()) as usize;
            let mut o = m + abs_off;
            let end = blob.len().min(o + loc_off);
            let mut out = Vec::new();
            while o + 5 < end && blob[o + 4] == 0x09 {
                let sig = u32::from_le_bytes(blob[o..o + 4].try_into().unwrap());
                let Some(rel_z) = blob[o + 5..end].iter().position(|&b| b == 0) else {
                    break;
                };
                let z = o + 5 + rel_z;
                let name = String::from_utf8_lossy(&blob[o + 5..z]).into_owned();
                out.push((name, sig));
                o = z + 1;
            }
            return out;
        }
    }
    Vec::new()
}

pub fn build_havok_template(bfbc2_dir: &Path, out_path: &Path) -> Result<usize, String> {
    let mut candidates = Vec::new();
    for base in [
        bfbc2_dir.join("Dist").join("win32").join("levels"),
        bfbc2_dir.join("Package").join("levels"),
    ] {
        if let Ok(rd) = fs::read_dir(&base) {
            let mut dirs: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|x| x.path())).collect();
            dirs.sort();
            for lv in dirs {
                let f = lv.join("level-00.fbrb");
                if f.is_file() {
                    candidates.push(f);
                }
            }
        }
    }

    let mut merged: BTreeMap<String, u32> = BTreeMap::new();
    let mut scanned = 0usize;
    for fbrb in &candidates {
        if let Ok((_, entries)) = read_fbrb(fbrb) {
            scanned += 1;
            for e in entries {
                if (e.type_name == "HavokPhysicsData" || e.type_name == "RagdollResource")
                    && e.data.len() >= 64
                    && find_bytes(&e.data, b"Havok-5.5.0").is_some()
                {
                    for (name, sig) in extract_le_classnames(&e.data) {
                        merged.entry(name).or_insert(sig);
                    }
                }
            }
        }
    }
    if merged.is_empty() {
        return Err(format!(
            "No PC Havok 5.5.0 packfiles found under {}",
            bfbc2_dir.display()
        ));
    }
    for extra in [
        "hkpSphereShape",
        "hkpConvexTransformShape",
        "hkpCapsuleShape",
        "hkpCylinderShape",
        "hkpTriangleShape",
    ] {
        merged.entry(extra.to_owned()).or_insert(0);
    }

    let mut cn_buf = Vec::new();
    for (name, sig) in &merged {
        cn_buf.extend_from_slice(&sig.to_le_bytes());
        cn_buf.push(0x09);
        cn_buf.extend_from_slice(name.as_bytes());
        cn_buf.push(0x00);
    }
    while cn_buf.len() % 16 != 0 {
        cn_buf.push(0xFF);
    }

    let cn_abs_off: u32 = 128;
    let cn_len = cn_buf.len() as u32;
    let mut hdr = [0u8; 64];
    hdr[0..8].copy_from_slice(&HAVOK_MAGIC);
    hdr[12..16].copy_from_slice(&5u32.to_le_bytes());
    hdr[16] = 4;
    hdr[17] = 1;
    hdr[19] = 1;
    hdr[20..24].copy_from_slice(&1u32.to_le_bytes());
    hdr[40..54].copy_from_slice(b"Havok-5.5.0-r1");

    let mut sec = [0u8; 48];
    sec[0..14].copy_from_slice(b"__classnames__");
    sec[19] = 0xFF;
    sec[20..24].copy_from_slice(&cn_abs_off.to_le_bytes());
    for i in 0..6 {
        let o = 24 + i * 4;
        sec[o..o + 4].copy_from_slice(&cn_len.to_le_bytes());
    }

    let mut tpl = Vec::with_capacity(128 + cn_buf.len());
    tpl.extend_from_slice(&hdr);
    tpl.extend_from_slice(&sec);
    tpl.resize(128, 0);
    tpl.extend_from_slice(&cn_buf);

    if let Some(p) = out_path.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    fs::write(out_path, &tpl).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    println!(
        "Built Havok 5.5.0 master template ({} unique classes from {scanned} BFBC2 bundles, {} bytes) -> {}",
        merged.len(),
        tpl.len(),
        out_path.display()
    );
    Ok(merged.len())
}

pub fn cmd_build_havok_template(args: &[String]) -> Result<(), String> {
    if args.len() < 2 {
        return Err("usage: opfor-cli build-havok-template <bfbc2_dir> <out_file>".into());
    }
    build_havok_template(Path::new(&args[0]), Path::new(&args[1]))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// 3. `port-bf1943` (replaces utility/port_bf1943.py; STFS via `x360-containers::stfs`)
// ---------------------------------------------------------------------------

fn extract_stfs(pkg_path: &Path, out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let fp = File::open(pkg_path).map_err(|e| format!("open STFS {}: {e}", pkg_path.display()))?;
    let mut pkg = x360_containers::stfs::Package::open(fp)
        .map_err(|e| format!("Not a valid Xbox 360 STFS package ({e}): {}", pkg_path.display()))?;
    if !matches!(pkg.header.magic.as_slice(), b"LIVE" | b"PIRS" | b"CON ") {
        return Err(format!("Not an Xbox 360 STFS package: {}", pkg_path.display()));
    }

    let entries = pkg.entries.clone();
    let mut extracted = Vec::new();
    for rec in &entries {
        if rec.dir {
            continue;
        }
        let rel = String::from_utf8_lossy(&rec.path);
        let mut dst = out_dir.to_path_buf();
        for part in rel.split('/').filter(|p| !p.is_empty()) {
            dst.push(part);
        }
        if let Ok(m) = fs::metadata(&dst)
            && m.is_file()
            && m.len() == u64::from(rec.size)
        {
            extracted.push(dst);
            continue;
        }
        if let Some(p) = dst.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let bytes = pkg
            .read(
                u64::from(rec.start),
                u64::from(rec.count),
                rec.consecutive,
                u64::from(rec.size),
            )
            .map_err(|e| format!("read STFS entry {rel}: {e}"))?;
        fs::write(&dst, &bytes).map_err(|e| format!("write {}: {e}", dst.display()))?;
        extracted.push(dst);
    }
    Ok(extracted)
}

/// Every file under `dir` (sorted). Only lists: nothing is opened, so a read-only or shared folder is fine.
///
/// # Errors
/// A folder that cannot be listed.
pub fn extracted_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).map_err(|e| format!("list {}: {e}", d.display()))? {
            let e = e.map_err(|e| format!("list {}: {e}", d.display()))?;
            let ft = e
                .file_type()
                .map_err(|err| format!("stat {}: {err}", e.path().display()))?;
            if ft.is_dir() {
                stack.push(e.path());
            } else if ft.is_file() {
                out.push(e.path());
            }
        }
    }
    out.sort();
    Ok(out)
}

/// An already extracted XBLA package (`--xbla <folder>`) brought into `out_dir` as [`extract_stfs`] leaves it: each
/// file read (read access only: the source folder may be read-only or shared with another process) and written
/// beside the others unless the same-sized copy is there already. The source is never written; when it IS `out_dir`,
/// its files are taken as they are. The copies get no attributes from the source, so a read-only source never makes a
/// read-only copy a later run cannot replace (round FIX-T5-UNINST).
///
/// # Errors
/// A source file that cannot be read, a copy that cannot be written.
pub fn mirror_extracted(src: &Path, out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let same = match (fs::canonicalize(src), fs::canonicalize(out_dir)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    let files = extracted_files(src)?;
    if same {
        return Ok(files);
    }
    let mut out = Vec::with_capacity(files.len());
    for f in files {
        let rel = f.strip_prefix(src).map_err(|e| e.to_string())?;
        let dst = out_dir.join(rel);
        let len = fs::metadata(&f)
            .map_err(|e| format!("stat {}: {e}", f.display()))?
            .len();
        if !fs::metadata(&dst).is_ok_and(|m| m.is_file() && m.len() == len) {
            if let Some(p) = dst.parent() {
                fs::create_dir_all(p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
            }
            let bytes = fs::read(&f).map_err(|e| format!("read {}: {e}", f.display()))?;
            fs::write(&dst, &bytes).map_err(|e| format!("write {}: {e}", dst.display()))?;
        }
        out.push(dst);
    }
    Ok(out)
}

/// Stage 3's menu export: `xenolith export-bf1943-menu` writes BF1943's menu art, fonts and UI sounds into
/// `modules\bf1943\` from `xbla`, the STFS package or the folder it was extracted into (xenolith reads either, only
/// reading: round FIX-T6-MISC, train 6's os error 5), then the Hub gets the logo.
///
/// # Errors
/// xenolith failed, or the logo could not be copied.
pub(crate) fn export_bf1943_menu(xenolith: &Path, xbla: &Path, opfor_dir: &Path) -> Result<(), String> {
    let mod_dir = opfor_dir.join("modules").join("bf1943");
    let msg = run_xenolith(
        xenolith,
        &[
            "export-bf1943-menu".into(),
            xbla.display().to_string(),
            mod_dir.display().to_string(),
        ],
    )?;
    println!("  {msg}");
    install_bf1943_hub_logo(opfor_dir)
}

/// The Hub's BF1943 logo from the menu export's `art\x360\bf1943_logo.png`, when the export made one.
///
/// # Errors
/// The copy failed.
pub(crate) fn install_bf1943_hub_logo(opfor_dir: &Path) -> Result<(), String> {
    let logo_src = opfor_dir
        .join("modules")
        .join("bf1943")
        .join("art")
        .join("x360")
        .join("bf1943_logo.png");
    if logo_src.is_file() {
        let hub_logo = opfor_dir.join("modules").join("hub").join("logo_bf1943.png");
        if let Some(p) = hub_logo.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::copy(&logo_src, &hub_logo).map_err(|e| e.to_string())?;
        println!("[Hub] Installed BF1943 logo -> {}", hub_logo.display());
    }
    Ok(())
}

pub fn cmd_port_bf1943(default_root: &Path, args: &[String]) -> Result<(), String> {
    let xbla = flag_val(args, "--xbla")
        .ok_or("usage: opfor-cli port-bf1943 --xbla <file|extracted folder> --bfbc2 <dir> --opfor <dir>")?;
    let bfbc2_dir = flag_val(args, "--bfbc2")
        .ok_or("usage: opfor-cli port-bf1943 --xbla <file|extracted folder> --bfbc2 <dir> --opfor <dir>")?;
    let opfor_dir = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());

    let xenolith = opfor_dir.join("utility").join("xenolith.exe");
    let bfbc2_exe = bfbc2_dir.join("BFBC2Game.exe");
    if !xenolith.is_file() {
        return Err(format!("Missing {}", xenolith.display()));
    }
    if !bfbc2_exe.is_file() {
        return Err(format!("BFBC2Game.exe not found in {}", bfbc2_dir.display()));
    }

    let work_dir = opfor_dir.join("work").join("bf1943");
    let raw_dir = work_dir.join("extracted");
    let mod_dir = opfor_dir.join("modules").join("bf1943");
    fs::create_dir_all(&raw_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&mod_dir).map_err(|e| e.to_string())?;

    let files = if xbla.is_dir() {
        println!(
            "[Stage 1/3] Taking the already extracted BF1943 XBLA package (read-only): {}",
            xbla.display()
        );
        crate::preflight::validate_bf1943_source(&xbla)?;
        mirror_extracted(&xbla, &raw_dir)?
    } else {
        println!(
            "[Stage 1/3] Extracting BF1943 XBLA STFS package (read-only): {}",
            xbla.display()
        );
        extract_stfs(&xbla, &raw_dir)?
    };
    let mut fbrbs: Vec<PathBuf> = files
        .iter()
        .filter(|p| {
            p.extension().is_some_and(|e| e.eq_ignore_ascii_case("fbrb"))
                && !p
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().contains("streaming_sounds"))
        })
        .cloned()
        .collect();
    fbrbs.sort();
    println!("  Extracted {} files ({} FbRB bundles).", files.len(), fbrbs.len());

    println!("[Stage 2/3] Synthesizing PC Havok 5.5.0 master template from BFBC2 (read-only)...");
    let havok_tpl = work_dir.join("havok_550_master_template.res");
    build_havok_template(&bfbc2_dir, &havok_tpl)?;

    println!(
        "[Stage 2/3] Porting {} BF1943 FbRB bundles via xenolith.exe...",
        fbrbs.len()
    );
    for (idx, src) in fbrbs.iter().enumerate() {
        let rel = src.strip_prefix(&raw_dir).map_err(|e| e.to_string())?;
        let dst = mod_dir.join("ported").join(rel);
        if let Some(p) = dst.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let out = run_xenolith(
            &xenolith,
            &[
                "port-fbrb".into(),
                "--game".into(),
                "bf1943".into(),
                "--platform".into(),
                "x360".into(),
                "--havok-exe".into(),
                bfbc2_exe.display().to_string(),
                "--havok-template".into(),
                havok_tpl.display().to_string(),
                src.display().to_string(),
                dst.display().to_string(),
            ],
        )?;
        println!("  [{}/{}] {}: {out}", idx + 1, fbrbs.len(), rel.display());
    }

    // BF43-SETUP-01: the WW2-built bundles (the four levels' rebuild bases and small bundles, ww2_common, the
    // on-demand awards) assembled from their recipes where they are not installed yet: every entry from the player's
    // stock BFBC2 folder, from the XBLA bundles just ported, or from the made store (the entries only the retired WW2
    // rebuild made, filled by their producers as they are ported to Rust). A fresh install stops here, naming the
    // producers still missing, instead of failing later on a level without PC shader databases.
    let recipes = flag_val(args, "--recipes").unwrap_or_else(|| crate::recipe_cli::default_recipes(&opfor_dir));
    if recipes.is_dir() {
        let made = flag_val(args, "--made").unwrap_or_else(|| crate::recipe_cli::default_made(&opfor_dir));
        // BF43-FRESH: the made entries whose producers are ported, made from the player's own files first
        println!("[Stage 2/3] Making the ported WW2 rebuild entries from the player's files (bf1943-made)...");
        let ported_dist = mod_dir.join("ported").join("dist").join("xenon");
        crate::recipe_cli::fill_made(
            &xenolith,
            &bfbc2_dir,
            &raw_dir.join("dist").join("xenon"),
            &ported_dist,
            &ported_dist.join("menu").join("hud").join("hud_multiplayer_cq-00.fbrb"),
            &recipes,
            &made,
        )?;
        println!("[Stage 2/3] Assembling the WW2-built BF1943 bundles from their recipes...");
        let rep = crate::recipe_cli::assemble_module(&opfor_dir, &bfbc2_dir, &recipes, &made, false, &[])?;
        println!(
            "  [BF1943 assemble] {} written ({} identical to the recipes' reference), {} already installed",
            rep.written.len(),
            rep.identical,
            rep.kept.len()
        );
        if let Some((t, n, w)) = rep.mismatched.first() {
            return Err(format!(
                "BF1943 assemble: {} entries differ from their recipes (first: {t}: {n}: {w})",
                rep.mismatched.len()
            ));
        }
        if !rep.missing.is_empty() {
            return Err(crate::recipe_cli::missing_message(&rep, &made));
        }
    } else {
        println!("  [BF1943 assemble] no recipes at {}: skipped", recipes.display());
    }

    // BF1943's US fonts: a Package-only overlay on the stock Package fonts bundle, with the font
    // textures from build_overlay-00 and never BF1943's own us_fonts.dbx (crate::fonts1943).
    let fonts_out = mod_dir.join("menu").join("shared").join("fonts_us-00.fbrb");
    match crate::fonts1943::build_overlay_file(
        &bfbc2_dir
            .join("Package")
            .join("menu")
            .join("shared")
            .join("fonts_us-00.fbrb"),
        &raw_dir
            .join("dist")
            .join("xenon")
            .join("menu")
            .join("shared")
            .join("fonts_us-00.fbrb"),
        &raw_dir.join("dist").join("xenon").join("build_overlay-00.fbrb"),
        &fonts_out,
    ) {
        Ok(r) => {
            println!("  [BF1943] Built {} ({} fonts)", fonts_out.display(), r.fonts.len());
            // Fix BorderSize=3 on BF1943 console *_meta.dbx partitions and build per-era
            // modules/bf1943/async/startup-00.fbrb with merged Fonts/us_fonts.dbx + descriptors.
            let stock_dist_fonts = bfbc2_dir
                .join("Dist")
                .join("win32")
                .join("menu")
                .join("shared")
                .join("fonts_us-00.fbrb");
            if stock_dist_fonts.is_file()
                && let Err(e) = crate::bfbc1_fonts::fix_font_borders_file(&fonts_out, &stock_dist_fonts, 3, false)
            {
                println!("  [BF1943] warning: era-fix-font-borders failed: {e}");
            }
            let base_startup = opfor_dir.join("cache").join("startup-00.fbrb");
            // Ensure all 4 BF1943 levels are registered in cache/startup-00.fbrb before building
            // modules/bf1943/async/startup-00.fbrb; missing LevelDescription entries crash
            // Frostbite's spec_loading_screen_s_root (0x0074EA9F) when loading from Play Now.
            if base_startup.is_file() {
                for lv in ["WAKE_ISLAND_S", "GUADAL_CANAL", "IWO_JIMA_S", "CORAL_SEA"] {
                    let mut reg: Vec<String> = vec![
                        "register-level".into(),
                        base_startup.display().to_string(),
                        lv.into(),
                        "MP_012CQ".into(),
                    ];
                    // BF43-FIX-06: the level's own title (`CORALSEA2`, ...) from its Xbox description, not the
                    // donor's PORT VALDEZ (`era_tags::BF1943_TITLES` repairs older installs the same way)
                    let own = raw_dir
                        .join("dist")
                        .join("xenon")
                        .join("levels")
                        .join(lv.to_ascii_lowercase())
                        .join("ui")
                        .join("multiplayer-00.fbrb");
                    if own.is_file() {
                        reg.extend(["--desc-from".into(), own.display().to_string()]);
                    }
                    let _ = run_xenolith(&xenolith, &reg);
                }
            }
            let stock_startup = bfbc2_dir
                .join("Dist")
                .join("win32")
                .join("async")
                .join("startup-00.fbrb");
            let era_startup_src = raw_dir.join("dist").join("xenon").join("async").join("startup-00.fbrb");
            let era_startup_out = mod_dir.join("async").join("startup-00.fbrb");
            if base_startup.is_file()
                && stock_startup.is_file()
                && era_startup_src.is_file()
                && let Err(e) = crate::bfbc1_fonts::build_era_startup_fonts(
                    &base_startup,
                    &stock_startup,
                    &era_startup_src,
                    &fonts_out,
                    &era_startup_out,
                )
            {
                println!("  [BF1943] warning: era-startup-fonts failed: {e}");
            }
        }
        Err(e) => println!("  [BF1943] warning: BF1943 fonts not built ({e}); BF1943 uses the stock fonts"),
    }

    // Stage ported BF1943 HUD bundles into modules/bf1943/menu/hud/
    for (src_rel, dst_rel) in [
        (
            "dist/xenon/menu/hud/hud_multiplayer_cq-00.fbrb",
            "menu/hud/hud_multiplayer_cq-00.fbrb",
        ),
        (
            "dist/xenon/menu/hud/hud_multiplayer-00.fbrb",
            "menu/hud/hud_multiplayer-00.fbrb",
        ),
        (
            "dist/xenon/menu/hud/hud_singleplayer-00.fbrb",
            "menu/hud/hud_singleplayer-00.fbrb",
        ),
    ] {
        let s = mod_dir.join("ported").join(src_rel.replace('/', "\\"));
        let d = mod_dir.join(dst_rel.replace('/', "\\"));
        if s.is_file() {
            if let Some(p) = d.parent() {
                let _ = fs::create_dir_all(p);
            }
            let _ = fs::copy(&s, &d);
            println!("  [BF1943] Staged {} -> {}", src_rel, d.display());
        }
    }

    // Stage BF1943's native main menu (`menu/main/mainmenu-bf1943-x360.fbrb`) directly from the
    // pristine Xbox 360 bundle via XBM5 + XBM9 (console-menus rewrite, MenuConfigAsset conversion,
    // Xbox-only DBX filtering), falling back to the older ported path if the raw menu is absent.
    let native_dst = mod_dir.join(opfor_vfs::router::BF1943_NATIVE_MENU_REL.replace('/', "\\"));
    let pristine_xbox_menu = raw_dir
        .join("dist")
        .join("xenon")
        .join("menu")
        .join("main")
        .join("mainmenu-00.fbrb");
    if pristine_xbox_menu.is_file() {
        match crate::xbm5::stage_bf1943_mainmenu(&pristine_xbox_menu, &opfor_dir, &native_dst) {
            Ok(r) => println!(
                "  [BF1943] XBM5 staged native menu -> {} ({} entries, {} movies rewritten, {} edits, {} intros cleared)",
                native_dst.display(),
                r.total_entries,
                r.movies_rewritten,
                r.total_edits,
                r.intro_movies_cleared,
            ),
            Err(e) => return Err(format!("XBM5 stage_bf1943_mainmenu failed: {e}")),
        }
    } else {
        let ported_native_menu = mod_dir
            .join("ported")
            .join("dist")
            .join("xenon")
            .join("menu")
            .join("main")
            .join("mainmenu-00.fbrb");
        if ported_native_menu.is_file() {
            if let Some(p) = native_dst.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            fs::copy(&ported_native_menu, &native_dst).map_err(|e| format!("stage {}: {e}", native_dst.display()))?;
            let fallback = mod_dir.join("menu").join("main").join("mainmenu-00.fbrb");
            let from = fallback.is_file().then_some(fallback.as_path());
            crate::era_parity::prepare_bf1943_native_menu(&native_dst, &native_dst, from)?;
            println!("  [BF1943] Staged native menu -> {}", native_dst.display());
        }
    }

    // LOC1: merge BF1943 English localization strings from build_overlay-00.fbrb into cache/overlay-00.fbrb.
    let bf1943_overlay = raw_dir.join("dist").join("xenon").join("build_overlay-00.fbrb");
    let cache_overlay = opfor_dir.join("cache").join("overlay-00.fbrb");
    if bf1943_overlay.is_file() && cache_overlay.is_file() {
        match crate::loc1::merge_bf1943_loc(
            &bf1943_overlay,
            &cache_overlay,
            native_dst.is_file().then_some(native_dst.as_path()),
        ) {
            Ok(r) => println!(
                "  [BF1943] LOC1 merged +{} English strings into {} (total: {})",
                r.added_strings,
                cache_overlay.display(),
                r.total_strings,
            ),
            Err(e) => println!("  [BF1943] warning: LOC1 localization merge failed: {e}"),
        }
    }

    println!("[Stage 3/3] Exporting BF1943 Hub logo, menu art, fonts, and UI SFX...");
    export_bf1943_menu(&xenolith, &xbla, &opfor_dir)?;
    // Zero-state level staging (XM10 / WW2B5): when `modules/bf1943/levels/<lv>/` does not yet
    // exist on a clean install, seed each level and `ww2_common` from the converted `ported/`
    // XBLA bundles and stock `mp_common` overlays so shaders, SCR4b, CV12b, and era-parity run
    // end-to-end without requiring a pre-existing legacy OPFOR install.
    let ported_levels = mod_dir.join("ported").join("dist").join("xenon").join("levels");
    let stock_mp_common = opfor_dir
        .join("engine")
        .join("Dist")
        .join("win32")
        .join("levels")
        .join("mp_common");
    let copy_if_missing = |src: &Path, dst: &Path| -> Result<(), String> {
        if !dst.is_file() && src.is_file() {
            if let Some(p) = dst.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            fs::copy(src, dst).map_err(|e| format!("stage {} -> {}: {e}", src.display(), dst.display()))?;
        }
        Ok(())
    };
    let ww2_common_dir = mod_dir.join("levels").join("ww2_common");
    copy_if_missing(
        &ported_levels.join("levels-common-00.fbrb"),
        &ww2_common_dir.join("level-00.fbrb"),
    )?;
    copy_if_missing(
        &stock_mp_common.join("ingame-00.fbrb"),
        &ww2_common_dir.join("ingame-00.fbrb"),
    )?;
    copy_if_missing(
        &stock_mp_common.join("loader-00.fbrb"),
        &ww2_common_dir.join("loader-00.fbrb"),
    )?;
    for lv in BF1943_LEVELS {
        let src_lv = ported_levels.join(lv);
        let dst_lv = mod_dir.join("levels").join(lv);
        let src_level = if src_lv.join("level-00.fbrb").is_file() {
            src_lv.join("level-00.fbrb")
        } else {
            src_lv.join("reduced-level-00.fbrb")
        };
        copy_if_missing(&src_level, &dst_lv.join("level-00.fbrb"))?;
        copy_if_missing(&src_lv.join("terrain-00.fbrb"), &dst_lv.join("terrain-00.fbrb"))?;
        copy_if_missing(
            &src_lv.join("vo").join("en-00.fbrb"),
            &dst_lv.join("vo").join("en-00.fbrb"),
        )?;
        copy_if_missing(&stock_mp_common.join("ingame-00.fbrb"), &dst_lv.join("ingame-00.fbrb"))?;
        copy_if_missing(&stock_mp_common.join("loader-00.fbrb"), &dst_lv.join("loader-00.fbrb"))?;
    }

    let weapons = ww2_weapon_shaders(&opfor_dir, args)?;
    translate_bf1943_levels(&opfor_dir, &raw_dir, &xenolith, &[], weapons)?;
    // SCR4b: port BF1943 native 2-part undergrowth meshes into each installed BF1943 level
    let xb_levels_dir = if raw_dir.join("dist").join("xenon").join("levels").is_dir() {
        raw_dir.join("dist").join("xenon").join("levels")
    } else {
        raw_dir.join("levels")
    };
    let xb_levels_common = xb_levels_dir.join("levels-common-00.fbrb");
    if xb_levels_common.is_file() {
        for lv in BF1943_LEVELS {
            let xb_lv = {
                let a = xb_levels_dir.join(lv).join("level-00.fbrb");
                if a.is_file() {
                    a
                } else {
                    xb_levels_dir.join(lv).join("reduced-level-00.fbrb")
                }
            };
            let pc_lv = mod_dir.join("levels").join(lv).join("level-00.fbrb");
            if xb_lv.is_file() && pc_lv.is_file() {
                let tmp_ug = pc_lv.with_extension("fbrb.scr4btmp");
                match run_xenolith(
                    &xenolith,
                    &[
                        "port-bf1943-undergrowth".into(),
                        xb_levels_common.display().to_string(),
                        xb_lv.display().to_string(),
                        pc_lv.display().to_string(),
                        tmp_ug.display().to_string(),
                    ],
                ) {
                    Ok(ug_msg) => {
                        if tmp_ug.is_file() {
                            fs::rename(&tmp_ug, &pc_lv)
                                .map_err(|e| format!("rename {} -> {}: {e}", tmp_ug.display(), pc_lv.display()))?;
                        }
                        println!("  [SCR4b] {lv}: {ug_msg}");
                    }
                    Err(e) => {
                        let _ = fs::remove_file(&tmp_ug);
                        println!("  [SCR4b] {lv} warning: {e}");
                    }
                }
            }
        }
    }
    // CV12b: port BF1943's native soldier sound chains & EA-XMA waves into ww2_common/level-00.fbrb
    let pc_ww2_common = mod_dir.join("levels").join("ww2_common").join("level-00.fbrb");
    if xb_levels_common.is_file() && pc_ww2_common.is_file() {
        let tmp_ww2 = pc_ww2_common.with_extension("fbrb.cv12tmp");
        let snd_msg = run_xenolith(
            &xenolith,
            &[
                "port-bf1943-soldier-sounds".into(),
                xb_levels_common.display().to_string(),
                pc_ww2_common.display().to_string(),
                tmp_ww2.display().to_string(),
            ],
        )?;
        fs::rename(&tmp_ww2, &pc_ww2_common)
            .map_err(|e| format!("rename {} -> {}: {e}", tmp_ww2.display(), pc_ww2_common.display()))?;
        println!("  {snd_msg}");
    }
    // the converted movies' DefineFunction2 headers (xenolith's byte-order swap exchanges register count and flags)
    let mut bundles = Vec::new();
    walk_files(&mod_dir, &mut bundles)?;
    bundles.retain(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("fbrb")));
    crate::fn2_fix::fix_bundles(&bundles, false)?;
    // BF43-FIX-06: the MP loading screen's game-mode tag for BF1943's Air Superiority (`airsuperiority` ->
    // MP_GAMEMODE_AIRSUPERIORITY_NAME, laid out as Conquest), on the headers fixed above; idempotent
    for b in [
        mod_dir.join("levels").join("ww2_common").join("loader-00.fbrb"),
        mod_dir.join("menu").join("main").join("mainmenu-00.fbrb"),
    ] {
        if b.is_file() {
            match run_xenolith(
                &xenolith,
                &[
                    "bf1943".into(),
                    "loading-screen".into(),
                    b.display().to_string(),
                    b.display().to_string(),
                ],
            ) {
                Ok(msg) => println!("  [BF43-FIX-06] {}: {msg}", b.display()),
                Err(e) => println!("  [BF43-FIX-06] {} warning: {e}", b.display()),
            }
        }
    }
    // ERA-TAGS: stamp MatchmakingModID = PACIFIC onto all BF1943 level descriptions + startup (and, BF43-FIX-06,
    // the levels' own titles)
    let tag_rep = crate::era_tags::stamp_root(&opfor_dir, Some("bf1943"), false)?;
    println!(
        "  era-tags (PACIFIC): {} checked, {} updated",
        tag_rep.entries_checked, tag_rep.entries_updated
    );
    // PAD-AIM-ERA: a pad plays BF1943 with BF1943's own Xbox aimer (from the player's levels-common)
    crate::console_aimer::extract_set_after_port(
        &opfor_dir,
        Some(bfbc2_dir.as_path()),
        opfor_vfs::AimerSet::Bf1943,
        Some(xb_levels_dir.as_path()),
    );
    println!("[Stage 3/3] BF1943 installed cleanly into {}", mod_dir.display());
    Ok(())
}

/// `opfor-cli port-onslaught --source <dir|stfs> --bfbc2 <dir> [--opfor <dir>]`
///
/// Zero-state Onslaught porting pipeline (`SETUP-ONS1` / `ONS-HAND1`):
/// 1. Accepts either an extracted Xbox `levels/` folder (holding `ons_mp_002/level-00.fbrb`)
///    or a raw Xbox 360 STFS DLC package file (or folder of STFS packages), extracting STFS
///    packages read-only into `work/onslaught/extracted/`.
/// 2. Seeds any missing `modules/onslaught/levels/ons_mp_00{2,4,5,8}/{terrain-00,ingame-00,loader-00,level-00}.fbrb`
///    from stock BFBC2 `Dist/win32/levels/mp_00{2,4,5,8}/` + `xenolith port-fbrb --game bfbc2 --platform x360`.
/// 3. Runs `xenolith port-onslaught` to translate Dx9/Dx10/Dx11 shader databases + Mark V / ONS-SIGN1.
pub fn cmd_port_onslaught(default_root: &Path, args: &[String]) -> Result<(), String> {
    let source = flag_val(args, "--source")
        .or_else(|| flag_val(args, "--onslaught-dir"))
        .ok_or("usage: opfor-cli port-onslaught --source <dir|stfs> --bfbc2 <dir> [--opfor <dir>]")?;
    let bfbc2_dir = flag_val(args, "--bfbc2").unwrap_or_else(|| PathBuf::from(r"C:\Games\Battlefield Bad Company 2"));
    let opfor_dir = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let xenolith = opfor_dir.join("utility").join("xenolith.exe");
    if !xenolith.is_file() {
        return Err(format!("missing {}", xenolith.display()));
    }

    // Resolve Xbox levels directory: direct dir, `<dir>/levels`, or extract STFS package(s).
    let xb_levels_dir = if source.join("ons_mp_002").is_dir() {
        source.clone()
    } else if source.join("levels").join("ons_mp_002").is_dir() {
        source.join("levels")
    } else {
        let extract_dir = opfor_dir.join("work").join("onslaught").join("extracted");
        fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;
        if source.is_file() {
            println!(
                "[onslaught] Extracting Xbox STFS package (read-only): {}",
                source.display()
            );
            let _ = extract_stfs(&source, &extract_dir)?;
        } else if source.is_dir()
            && let Ok(rd) = fs::read_dir(&source)
        {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_file() {
                    let _ = extract_stfs(&p, &extract_dir);
                }
            }
        }
        let cand_a = extract_dir.join("dist").join("xenon").join("levels");
        let cand_b = extract_dir.join("levels");
        if cand_a.join("ons_mp_002").is_dir() {
            cand_a
        } else if cand_b.join("ons_mp_002").is_dir() {
            cand_b
        } else {
            source.clone()
        }
    };

    let stock_levels = bfbc2_dir.join("Dist").join("win32").join("levels");
    let pc_ons_levels = opfor_dir.join("modules").join("onslaught").join("levels");
    fs::create_dir_all(&pc_ons_levels).map_err(|e| e.to_string())?;

    // Seed missing PC Onslaught level directories from stock BFBC2 base halves + xenolith port-fbrb
    for (ons_lv, stock_lv) in [
        ("ons_mp_002", "mp_002"),
        ("ons_mp_004", "mp_004"),
        ("ons_mp_005", "mp_005"),
        ("ons_mp_008", "mp_008"),
    ] {
        let dst_dir = pc_ons_levels.join(ons_lv);
        fs::create_dir_all(&dst_dir).map_err(|e| e.to_string())?;
        let stock_dir = stock_levels.join(stock_lv);
        for sub in ["terrain-00.fbrb", "ingame-00.fbrb", "loader-00.fbrb"] {
            let dst = dst_dir.join(sub);
            let src = stock_dir.join(sub);
            if !dst.is_file() && src.is_file() {
                fs::copy(&src, &dst).map_err(|e| format!("stage {} -> {}: {e}", src.display(), dst.display()))?;
            }
        }
        let dst_level = dst_dir.join("level-00.fbrb");
        let xb_level = xb_levels_dir.join(ons_lv).join("level-00.fbrb");
        if !dst_level.is_file() && xb_level.is_file() {
            let msg = run_xenolith(
                &xenolith,
                &[
                    "port-fbrb".into(),
                    "--game".into(),
                    "bfbc2".into(),
                    "--platform".into(),
                    "x360".into(),
                    xb_level.display().to_string(),
                    dst_level.display().to_string(),
                ],
            )?;
            println!("  [onslaught] {ons_lv}: {msg}");
        }
    }

    let msg = run_xenolith(
        &xenolith,
        &[
            "port-onslaught".into(),
            xb_levels_dir.display().to_string(),
            stock_levels.display().to_string(),
            pc_ons_levels.display().to_string(),
        ],
    )?;
    println!("{msg}");

    // PAD-AIM-ERA: the mouse plays an Onslaught level with BFBC2 PC's aimer as BFBC2's stock levels have it (DICE's
    // patched copy); a pad with Onslaught's own Xbox aimer (title update u3's mp2_common)
    crate::console_aimer::patch_module_aimers(&opfor_dir, &["onslaught"], Some(bfbc2_dir.as_path()))?;
    crate::console_aimer::extract_set_after_port(
        &opfor_dir,
        Some(bfbc2_dir.as_path()),
        opfor_vfs::AimerSet::Onslaught,
        Some(xb_levels_dir.as_path()),
    );

    // Enrich newly staged Onslaught loader-00.fbrb / ingame-00.fbrb bundles on fresh installs
    // (stage-engine runs before onslaught-port creates modules/onslaught/levels/ons_mp_*).
    if let Err(e) = enrich_onslaught_loader_ingame(&bfbc2_dir, &opfor_dir) {
        println!("  [onslaught] warning: could not enrich loader/ingame bundles: {e}");
    }

    // Stage extracted Onslaught Kynogon HPD v2 navmeshes (present inside 454108A800000003)
    // into `modules/onslaught/ai/levels/ons_mp_*/{infantry,vehicle}/pathdata.hpd`.
    if let Some(ai_src_root) = xb_levels_dir.parent().map(|p| p.join("ai").join("levels"))
        && ai_src_root.is_dir()
    {
        let ai_dst_root = opfor_dir.join("modules").join("onslaught").join("ai").join("levels");
        let mut staged_hpds = 0usize;
        for ons_lv in ["ons_mp_002", "ons_mp_004", "ons_mp_005", "ons_mp_008"] {
            for layer in ["infantry", "vehicle"] {
                let src = ai_src_root.join(ons_lv).join(layer).join("pathdata.hpd");
                let dst = ai_dst_root.join(ons_lv).join(layer).join("pathdata.hpd");
                if src.is_file() {
                    if let Some(p) = dst.parent() {
                        fs::create_dir_all(p).map_err(|e| e.to_string())?;
                    }
                    fs::copy(&src, &dst).map_err(|e| format!("stage {} -> {}: {e}", src.display(), dst.display()))?;
                    staged_hpds += 1;
                }
            }
        }
        if staged_hpds > 0 {
            println!("  [onslaught] Staged {staged_hpds} Onslaught HPD navmesh file(s).");
        }
    }
    let reg = ensure_installed_levels_registered(&opfor_dir)?;
    if reg > 0 {
        println!("  [onslaught] Registered {reg} missing level description(s) in startup bundles.");
    }
    Ok(())
}

/// Ensures every installed console/addon level (`bfbc1`, `bf1943`, `onslaught`) has its
/// `Levels/<name>_description.dbx` and `LevelListQuery.dbx` entry registered across
/// `cache/startup-00.fbrb` and any existing per-era `modules/<era>/async/startup-00.fbrb`.
///
/// Idempotent: inspects existing entries first and only invokes `xenolith register-level`
/// for missing descriptions, so fresh installs, `--repair` runs, and `sync-cache` always
/// preserve complete cross-era startup parity.
pub fn ensure_installed_levels_registered(opfor_dir: &Path) -> Result<usize, String> {
    let xenolith = opfor_dir.join("utility").join("xenolith.exe");
    if !xenolith.is_file() {
        return Ok(0);
    }

    // Collect (level_name, donor) pairs for every installed level across bfbc1, bf1943, onslaught.
    let mut want: Vec<(&'static str, &'static str)> = Vec::new();
    let bc1_levels = opfor_dir.join("modules").join("bfbc1").join("levels");
    for (folder, reg_name, donor) in [
        ("mp_beachhead_day1", "mp_beachhead_day1", "MP_012GR"),
        ("mp_beachhead_day2", "mp_beachhead_day2", "MP_012GR"),
        ("mp_harbour_day1", "mp_harbour_day1", "MP_012GR"),
        ("mp_harbour_day2", "mp_harbour_day2", "MP_012GR"),
        ("mp_ignition_day1", "mp_ignition_day1", "MP_012GR"),
        ("mp_ignition_day2", "mp_ignition_day2", "MP_012GR"),
        ("mp_monastery_day1", "mp_monastery_day1", "MP_012GR"),
        ("mp_monastery_day2", "mp_monastery_day2", "MP_012GR"),
        ("sp_01_greenacres", "sp_01_greenacres", "SP_02"),
        ("sp_02_traitor_of_zabograd", "sp_02_traitor_of_zabograd", "SP_02"),
        ("sp_03_crossroads", "sp_03_crossroads", "SP_02"),
        ("sp_05_par_for_the_course", "sp_05_par_for_the_course", "SP_02"),
        ("sp_06_hot_zone", "sp_06_hot_zone", "SP_02"),
        ("sp_07_pow", "sp_07_pow", "SP_02"),
        ("sp_08_ghost_town", "sp_08_ghost_town", "SP_02"),
    ] {
        if bc1_levels.join(folder).join("level-00.fbrb").is_file() {
            want.push((reg_name, donor));
        }
    }

    let bf1943_levels = opfor_dir.join("modules").join("bf1943").join("levels");
    for (folder, reg_name, donor) in [
        ("wake_island_s", "WAKE_ISLAND_S", "MP_012CQ"),
        ("guadal_canal", "GUADAL_CANAL", "MP_012CQ"),
        ("iwo_jima_s", "IWO_JIMA_S", "MP_012CQ"),
        ("coral_sea", "CORAL_SEA", "MP_012CQ"),
    ] {
        if bf1943_levels.join(folder).join("level-00.fbrb").is_file() {
            want.push((reg_name, donor));
        }
    }

    let ons_levels = opfor_dir.join("modules").join("onslaught").join("levels");
    for (folder, reg_name, donor) in [
        ("ons_mp_002", "ONS_MP_002", "MP_002"),
        ("ons_mp_004", "ONS_MP_004", "MP_004"),
        ("ons_mp_005", "ONS_MP_005", "MP_005"),
        ("ons_mp_008", "ONS_MP_008", "MP_008"),
    ] {
        if ons_levels.join(folder).join("level-00.fbrb").is_file() {
            want.push((reg_name, donor));
        }
    }

    if want.is_empty() {
        return Ok(0);
    }

    let startups = [
        opfor_dir.join("cache").join("startup-00.fbrb"),
        opfor_dir
            .join("modules")
            .join("bfbc1")
            .join("async")
            .join("startup-00.fbrb"),
        opfor_dir
            .join("modules")
            .join("bf1943")
            .join("async")
            .join("startup-00.fbrb"),
    ];

    let mut registered = 0usize;
    for st in startups {
        if !st.is_file() {
            continue;
        }
        let Ok((_, entries)) = read_fbrb(&st) else {
            continue;
        };
        let have: std::collections::HashSet<String> = entries.iter().map(|e| e.name.to_ascii_lowercase()).collect();
        for &(reg_name, donor) in &want {
            let key = format!("levels/{}_description.dbx", reg_name.to_ascii_lowercase());
            if !have.contains(&key) {
                run_xenolith(
                    &xenolith,
                    &[
                        "register-level".into(),
                        st.display().to_string(),
                        reg_name.into(),
                        donor.into(),
                    ],
                )?;
                registered += 1;
            }
        }
        if want.iter().any(|&(n, _)| n == "CORAL_SEA") && ensure_coral_sea_air_superiority(&st)? {
            registered += 1;
        }
    }
    Ok(registered)
}

/// Ensures `GameModes/AirSuperiority.dbx` exists in `startup_path` (cloned from
/// `GameModes/NamConquest.dbx` with `ModeID = airsuperiority`, `MatchmakingQueryID = CONQUEST`)
/// and wires `Levels/CORAL_SEA_description.dbx`'s `GameMode` ref to it.
fn ensure_coral_sea_air_superiority(startup_path: &Path) -> Result<bool, String> {
    use x360_frostbite::dbx::edit::{EditDbx, NodeId};

    const AS_PART_GUID: &str = "A1B2C3D4-1943-4A53-8001-C0A15EA00001";
    const AS_INST_GUID: &str = "A1B2C3D4-1943-4A53-8002-C0A15EA00002";

    fn walk(d: &EditDbx, n: NodeId, out: &mut Vec<NodeId>) {
        out.push(n);
        if let Some(children) = d.children(n) {
            for &c in children {
                walk(d, c, out);
            }
        }
    }

    let (ver, mut entries) = read_fbrb(startup_path)?;
    let mut dirty = false;

    let mode_guid_lower = if let Some(existing) = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("GameModes/AirSuperiority.dbx"))
    {
        let d = EditDbx::parse(&existing.data).map_err(|e| format!("AirSuperiority dbx: {e}"))?;
        d.partition()
            .and_then(|p| d.attr(p, b"primaryInstance"))
            .map(|g| String::from_utf8_lossy(g).to_ascii_lowercase())
            .unwrap_or_else(|| AS_INST_GUID.to_ascii_lowercase())
    } else {
        let Some(donor) = entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case("GameModes/NamConquest.dbx"))
            .cloned()
        else {
            return Ok(false);
        };
        let mut d = EditDbx::parse(&donor.data).map_err(|e| format!("NamConquest dbx: {e}"))?;
        if let Some(p) = d.partition() {
            d.set_attr(p, b"guid", AS_PART_GUID.as_bytes())
                .map_err(|e| format!("set part guid: {e}"))?;
            d.set_attr(p, b"primaryInstance", AS_INST_GUID.as_bytes())
                .map_err(|e| format!("set primaryInstance: {e}"))?;
        }
        if let Some(&inst) = d.instances().first() {
            d.set_attr(inst, b"guid", AS_INST_GUID.as_bytes())
                .map_err(|e| format!("set inst guid: {e}"))?;
            d.set_attr(inst, b"id", b"AirSuperiority")
                .map_err(|e| format!("set inst id: {e}"))?;
            for (field, val) in [
                (&b"Name"[..], &b"GameModes/AirSuperiority"[..]),
                (b"ModeID", b"airsuperiority"),
                (b"MatchmakingQueryID", b"CONQUEST"),
                (b"Description", b"MP_GAMEMODE_AIRSUPERIORITY_NAME"),
            ] {
                if let Some(ch) = d.child(inst, field) {
                    d.set_text(ch, val)
                        .map_err(|e| format!("set {}: {e}", String::from_utf8_lossy(field)))?;
                }
            }
        }
        let bytes = d.write().map_err(|e| format!("write AirSuperiority: {e}"))?;
        let mut entry = donor;
        entry.name = "GameModes/AirSuperiority.dbx".into();
        entry.data = bytes;
        entries.push(entry);
        dirty = true;
        AS_INST_GUID.to_ascii_lowercase()
    };

    let want_ref = format!("gamemodes/airsuperiority/{mode_guid_lower}");
    if let Some(coral) = entries
        .iter_mut()
        .find(|e| e.name.eq_ignore_ascii_case("Levels/CORAL_SEA_description.dbx"))
    {
        let mut d = EditDbx::parse(&coral.data).map_err(|e| format!("CORAL_SEA desc dbx: {e}"))?;
        let mut nodes = Vec::new();
        for &r in d.roots() {
            walk(&d, r, &mut nodes);
        }
        let mut changed_ref = false;
        for n in nodes {
            if d.attr(n, b"name").is_some_and(|v| v == b"GameMode") {
                let cur = d
                    .attr(n, b"ref")
                    .map(|v| String::from_utf8_lossy(v).to_ascii_lowercase())
                    .unwrap_or_default();
                if cur != want_ref {
                    d.set_attr(n, b"ref", want_ref.as_bytes())
                        .map_err(|e| format!("set Coral Sea GameMode ref: {e}"))?;
                    changed_ref = true;
                }
            }
        }
        if changed_ref {
            coral.data = d.write().map_err(|e| format!("write CORAL_SEA_description: {e}"))?;
            dirty = true;
        }
    }

    if dirty {
        write_fbrb(startup_path, ver, &entries, true)?;
    }
    Ok(dirty)
}

/// The four BF1943 maps.
const BF1943_LEVELS: [&str; 4] = ["coral_sea", "guadal_canal", "iwo_jima_s", "wake_island_s"];

/// Round SC1: every installed BF1943 level's PC databases with BF1943's own shaders translated on Dx9, Dx10 and
/// Dx11 (`xenolith bf1943-level-shaders`: objects with their hand-held weapons, soldiers, level parts, terrain
/// strips and patches; rotors, propellers and glass kept on their BFBC2 donor). The levels themselves come from
/// the WW2 pipeline; a level not installed is skipped.
fn translate_bf1943_levels(
    opfor_dir: &Path,
    raw_dir: &Path,
    xenolith: &Path,
    only: &[String],
    weapons: bool,
) -> Result<(), String> {
    let mod_levels = opfor_dir.join("modules").join("bf1943").join("levels");
    let win32 = opfor_dir.join("engine").join("Dist").join("win32");
    let mp_common = win32.join("levels").join("mp_common").join("level-00.fbrb");
    let mut shared: Vec<String> = Vec::new();
    let ww2_common = mod_levels.join("ww2_common").join("level-00.fbrb");
    if ww2_common.is_file() {
        shared.push(ww2_common.display().to_string());
    }
    if mp_common.is_file() {
        // DICE's own mp_common: the meshes a level draws as DICE's copies (hash or field proof) keep DICE's shaders
        // and textures (RX-BF43-4/-7: no BF1943 material, and no BF1943 texture, on a DICE twin). An xenolith
        // without --dice reads the flag as a bundle it cannot open and the path after it as shared, as before.
        shared.push("--dice".into());
        shared.push(mp_common.display().to_string());
    }
    let startup = win32.join("async").join("startup-00.fbrb");
    if startup.is_file() {
        shared.push(startup.display().to_string());
    }
    for lv in BF1943_LEVELS {
        if !only.is_empty() && !only.iter().any(|o| o.eq_ignore_ascii_case(lv)) {
            continue;
        }
        let pc = mod_levels.join(lv).join("level-00.fbrb");
        // BF1943's Xbox levels ship as reduced-level-00.fbrb
        let xdir = raw_dir.join("dist").join("xenon").join("levels").join(lv);
        let xbox = ["reduced-level-00.fbrb", "level-00.fbrb"]
            .iter()
            .map(|n| xdir.join(n))
            .find(|p| p.is_file())
            .unwrap_or_else(|| xdir.join("reduced-level-00.fbrb"));
        if !pc.is_file() || !xbox.is_file() {
            println!("  [BF1943 shaders] {lv}: not installed or no Xbox level, skipped");
            continue;
        }
        // always from the WW2 pipeline's level as it installed it (kept beside it on the first run), so a change of
        // ww2_weapon_shaders back to donor restores the donors
        let base = mod_levels.join(lv).join("level-00.fbrb.ww2base");
        if !base.is_file() {
            fs::copy(&pc, &base).map_err(|e| format!("keep {}: {e}", base.display()))?;
        }
        let mut a: Vec<String> = vec![
            "bf1943-level-shaders".into(),
            xbox.display().to_string(),
            base.display().to_string(),
            pc.display().to_string(),
        ];
        a.extend(shared.iter().cloned());
        // RX-BF43-7: the BF1943 textures the level's materials bind that its stack (level, ww2_common, mp_common)
        // does not hold come from port-fbrb's conversion of the user's own XBLA data (stage 2), copied into the
        // level by xenolith; nothing of EA's ships with bfo
        let ported = mod_levels
            .parent()
            .unwrap_or(&mod_levels)
            .join("ported")
            .join("dist")
            .join("xenon")
            .join("levels");
        for from in [
            ported.join(lv).join("level-00.fbrb"),
            ported.join(lv).join("reduced-level-00.fbrb"),
            ported.join("levels-common-00.fbrb"),
        ] {
            if from.is_file() {
                a.push("--textures-from".into());
                a.push(from.display().to_string());
            }
        }
        if weapons {
            a.push("--weapons".into());
        }
        let out = run_xenolith(xenolith, &a)?;
        for l in out
            .lines()
            .filter(|l| l.contains(" programs | ") || l.starts_with("DICE twins:") || l.starts_with("textures:"))
        {
            println!("  [BF1943 shaders] {lv} {l}");
        }
        let kept = out.lines().filter(|l| l.contains("kept on donor")).count();
        println!("  [BF1943 shaders] {lv}: {kept} entries kept on donor");
    }
    Ok(())
}

/// `bf1943-level-shaders [--levels a,b] [--opfor <dir>] [--ww2-weapon-shaders donor|translated]`: [`translate_bf1943_levels`] alone, over the Xbox data
/// `port-bf1943` extracted (`work/bf1943/extracted`, or `--xenon <dir>` holding `dist/xenon/levels`).
pub fn cmd_bf1943_level_shaders(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor_dir = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let raw_dir = flag_val(args, "--xenon").unwrap_or_else(|| opfor_dir.join("work").join("bf1943").join("extracted"));
    let xenolith = opfor_dir.join("utility").join("xenolith.exe");
    let only: Vec<String> = flag_str(args, "--levels")
        .map(|s| {
            s.split(',')
                .map(|x| x.trim().to_owned())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let weapons = ww2_weapon_shaders(&opfor_dir, args)?;
    translate_bf1943_levels(&opfor_dir, &raw_dir, &xenolith, &only, weapons)
}

/// The `ww2_weapon_shaders` setting (`config/opfor.ini` `[bf1943]`, or `--ww2-weapon-shaders donor|translated`):
/// `donor` (the default) leaves the WW2 hand-held weapons on their DICE donor shaders exactly as installed - those
/// can aim down sights in first person; `translated` installs BF1943's own shaders for every hand-held weapon
/// entry, rifle-grenade projectile and scope / glass part, on Dx9, Dx10 and Dx11 (the user's KB K26 ruling,
/// 2026-11-28). True for `translated`.
fn ww2_weapon_shaders(opfor_dir: &Path, args: &[String]) -> Result<bool, String> {
    let from_ini = || -> Option<String> {
        let text = fs::read_to_string(opfor_dir.join("config").join("opfor.ini")).ok()?;
        let mut section = String::new();
        for line in text.lines() {
            let l = line.trim();
            if let Some(sec) = l.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                section = sec.trim().to_ascii_lowercase();
            } else if section == "bf1943"
                && let Some((k, v)) = l.split_once('=')
                && k.trim() == "ww2_weapon_shaders"
            {
                return Some(
                    v.split('#')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .trim_matches('"')
                        .to_ascii_lowercase(),
                );
            }
        }
        None
    };
    let v = flag_str(args, "--ww2-weapon-shaders")
        .map(|s| s.to_ascii_lowercase())
        .or_else(from_ini);
    match v.as_deref() {
        None | Some("donor") => Ok(false),
        Some("translated") => Ok(true),
        Some(other) => Err(format!("ww2_weapon_shaders = {other}: expected donor or translated")),
    }
}

// ---------------------------------------------------------------------------
// 4. `port-bfbc1` (replaces utility/port_bfbc1.py + register_bfbc1_level.py + bind_pc_shaders.py)
// ---------------------------------------------------------------------------

fn collect_referenced_sns_keys(raw_levels: &[PathBuf]) -> HashSet<String> {
    let mut keys = HashSet::new();
    for lp in raw_levels {
        let Ok((_, entries)) = read_fbrb(lp) else {
            continue;
        };
        for e in entries {
            if e.type_name != "Wave" || e.data.len() < 40 {
                continue;
            }
            let nl = e.name.replace('\\', "/").to_ascii_lowercase();
            let Some(stem) = nl.strip_suffix("_wave.res") else {
                continue;
            };
            let mut o = 28usize;
            for seg_i in 0..3 {
                if o + 4 > e.data.len() {
                    break;
                }
                let n = u32::from_be_bytes(e.data[o..o + 4].try_into().unwrap()) as usize;
                o += 4;
                if n == 0 {
                    continue;
                }
                if n == 8 {
                    keys.insert(format!("{stem}_wavedatasns_{seg_i}.res"));
                    if seg_i == 1 {
                        keys.insert(format!("{stem}_wavedatasns.res"));
                    }
                }
                o += n + ((4 - n % 4) % 4);
                if o + 4 > e.data.len() {
                    break;
                }
                let m = u32::from_be_bytes(e.data[o..o + 4].try_into().unwrap()) as usize;
                o += 4 + m + ((4 - m % 4) % 4);
            }
        }
    }
    keys
}

/// Resolve the BFBC1 level list for `--mode` / `--levels`.
///
/// B36 / CV9: BFBC1's Oasis is `mp_ignition_day1` (`MP_Ignition_Day1`), not `mp_beachhead_day1`.
pub(crate) fn bfbc1_levels_for_mode(mode: &str, levels_arg: &str) -> Vec<String> {
    if !levels_arg.trim().is_empty() {
        levels_arg
            .split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        match mode.to_ascii_lowercase().as_str() {
            "oasis" => vec!["mp_ignition_day1".into()],
            "mp" => MP_LEVELS.iter().map(|&s| s.to_owned()).collect(),
            "sp" => SP_LEVELS.iter().map(|&s| s.to_owned()).collect(),
            _ => MP_LEVELS
                .iter()
                .chain(SP_LEVELS.iter())
                .map(|&s| s.to_owned())
                .collect(),
        }
    }
}

/// `opfor-cli port-bfbc1`: ports BFBC1's levels from the disc image through `xenolith.exe`, each level's sub-steps
/// skipped when the per-level cache (`ledger\level-cache.json`, [`crate::level_cache`], round ISK-2) holds them current:
/// - **raw**: an extracted Xbox bundle is used only when its SHA-256 equals the disc entry's (it was size only);
/// - **terrain**, **vo**: one `port-fbrb` each, keyed on the raw bundle and `port-fbrb`'s stage versions;
/// - **group** (level-00, the ui bundles, loader/ingame, the description in `cache\startup-00.fbrb`): keyed first on
///   the `port-fbrb` step's inputs; when they changed, `port-fbrb` runs and its output hash decides (early cutoff:
///   dedup, shaders and loader are skipped when it is unchanged and the rest of the inputs are too);
/// - **streaming** (module): the streaming bundle, keyed on the raw streams and every level's raw wave bundles.
///
/// Every skip also needs the installed outputs to hash to the recorded final SHA-256. `--rebuild bfbc1[:<lv>,...]`
/// (`streaming` names the streaming bundle) or `OPFOR_NO_STEP_CACHE=1` forces runs. The log has one `[timing]` line
/// per part that ran.
pub fn cmd_port_bfbc1(default_root: &Path, args: &[String]) -> Result<(), String> {
    use crate::level_cache::{self as lc, Force, LevelCache, Versions};

    let iso_path = flag_val(args, "--iso")
        .or_else(|| crate::datapath::bfbc1_iso(default_root))
        .ok_or("usage: opfor-cli port-bfbc1 --iso <bfbc1.iso> --bfbc2 <dir> --opfor <dir> [--mode oasis|mp|sp|all] [--levels a,b] [--skip-streaming] [--rebuild bfbc1[:<level>,...]]")?;
    let bfbc2_dir = flag_val(args, "--bfbc2").ok_or("missing --bfbc2 <dir>")?;
    let opfor_dir = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let mode = flag_str(args, "--mode").unwrap_or_else(|| "oasis".into());
    let levels_arg = flag_str(args, "--levels").unwrap_or_default();
    let skip_streaming = has_flag(args, "--skip-streaming");
    let force = Force::from_args(args, "bfbc1")?;

    let xenolith = opfor_dir.join("utility").join("xenolith.exe");
    let bfbc2_exe = bfbc2_dir.join("BFBC2Game.exe");
    let win32 = bfbc2_dir.join("Dist").join("win32");
    let mp_common = win32.join("levels").join("mp_common").join("level-00.fbrb");
    let sp_common = win32.join("levels").join("sp_common").join("level-00.fbrb");
    if !xenolith.is_file() {
        return Err(format!("Missing {}", xenolith.display()));
    }
    if !bfbc2_exe.is_file() {
        return Err(format!("BFBC2Game.exe not found in {}", bfbc2_dir.display()));
    }

    let work_dir = opfor_dir.join("work").join("bfbc1");
    let raw_dir = work_dir.join("extracted");
    let mod_dir = opfor_dir.join("modules").join("bfbc1");
    fs::create_dir_all(&raw_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&mod_dir).map_err(|e| e.to_string())?;

    let t_all = Instant::now();
    let versions = Versions::resolve(&xenolith)?;
    println!("[cache] {}", versions.summary);
    if force.all {
        println!("[cache] every BFBC1 level forced (--rebuild / {}=1)", lc::ENV_NO_CACHE);
    } else if !force.items.is_empty() {
        println!(
            "[cache] forced: {}",
            force.items.iter().cloned().collect::<Vec<_>>().join(", ")
        );
    }
    let mut cache = LevelCache::load(&opfor_dir);

    println!("[Stage 1/3] Indexing BFBC1 ISO (read-only): {}", iso_path.display());
    let iso_idx = index_iso(&iso_path)?;
    println!("  Indexed {} files on Xbox 360 disc.", iso_idx.files.len());

    let levels = bfbc1_levels_for_mode(&mode, &levels_arg);

    // the raw Xbox bundles: reused only when their content is the disc entry's (ISK-2 R7: it was size only)
    let streaming_rel = "dist/xenon/streaming_sounds-00.fbrb";
    let streaming_path = raw_dir.join(streaming_rel.replace('/', "\\"));
    let t_raw = Instant::now();
    let mut raw_sha: BTreeMap<String, String> = BTreeMap::new();
    {
        let mut wanted: Vec<String> = Vec::new();
        if !skip_streaming {
            wanted.push(streaming_rel.to_owned());
        }
        for lv in &levels {
            for sub in BFBC1_RAW_SUBS {
                wanted.push(format!("dist/xenon/levels/{lv}/{sub}"));
            }
        }
        let mut fp = File::open(&iso_path).map_err(|e| format!("open ISO: {e}"))?;
        let mut extracted = 0usize;
        for rel in wanted {
            let Some(&(off, sz)) = iso_idx.files.get(&rel) else {
                continue;
            };
            let dst = raw_dir.join(rel.replace('/', "\\"));
            let want = cache.memo_range(&iso_path, off, sz)?;
            let current =
                dst.is_file() && fs::metadata(&dst).is_ok_and(|m| m.len() == sz) && lc::sha_file(&dst)? == want;
            if !current {
                if let Some(p) = dst.parent() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                let mut out = File::create(&dst).map_err(|e| e.to_string())?;
                copy_iso_range(&mut fp, off, sz, &mut out)?;
                drop(out);
                let got = lc::sha_file(&dst)?;
                if got != want {
                    return Err(format!("{}: extracted {got}, the disc entry is {want}", dst.display()));
                }
                extracted += 1;
            }
            raw_sha.insert(rel, want);
        }
        println!(
            "  [timing] raw {:.1}s ({} bundle(s) checked, {extracted} extracted)",
            t_raw.elapsed().as_secs_f64(),
            raw_sha.len()
        );
    }

    let havok_tpl = work_dir.join("havok_550_master_template.res");
    if !havok_tpl.is_file() {
        println!("[Stage 2/3] Synthesizing PC Havok 5.5.0 master template from BFBC2...");
        build_havok_template(&bfbc2_dir, &havok_tpl)?;
    }

    let startup_fbrb = opfor_dir.join("cache").join("startup-00.fbrb");
    let donors_dir = opfor_dir.join("work").join("shader_donors");
    let pid = std::process::id();
    let tmp_port = std::env::temp_dir().join(format!("opfor_bfbc1_port_{pid}.fbrb"));
    let tmp_dedup = std::env::temp_dir().join(format!("opfor_bfbc1_dedup_{pid}.fbrb"));

    // the inputs every level shares, hashed once (BFBC2's files through the memo)
    let shared = Bfbc1Shared {
        bfbc2_exe: cache.memo_file(&bfbc2_exe)?,
        havok_template: lc::sha_file(&havok_tpl)?,
        mp_common: cache.memo_file(&mp_common)?,
        sp_common: if sp_common.is_file() {
            Some(cache.memo_file(&sp_common)?)
        } else {
            None
        },
        tex: [
            ("tex:sp_common", sp_common.clone()),
            ("tex:mp_common", mp_common.clone()),
            ("tex:startup", win32.join("async").join("startup-00.fbrb")),
            ("tex:overlay", win32.join("overlay-00.fbrb")),
            (
                "donor:sp_02_loader",
                win32.join("levels").join("sp_02").join("loader-00.fbrb"),
            ),
            (
                "donor:sp_02_ingame",
                win32.join("levels").join("sp_02").join("ingame-00.fbrb"),
            ),
            (
                "donor:mp_001_loader",
                win32.join("levels").join("mp_001").join("loader-00.fbrb"),
            ),
            (
                "donor:mp_001_ingame",
                win32.join("levels").join("mp_001").join("ingame-00.fbrb"),
            ),
        ]
        .into_iter()
        .map(|(k, p)| cache.memo_file(&p).map(|h| (k.to_owned(), h)))
        .collect::<Result<Vec<_>, _>>()?,
    };
    let mut donors = shader_donors_id(&mut cache, &donors_dir)?;
    // outputs whose recorded final state was verified this run (the post passes leave them alone)
    let mut settled_skips: HashSet<PathBuf> = HashSet::new();
    let mut ran_any = false;

    println!(
        "[Stage 2/3] Porting {} BFBC1 level(s) via xenolith.exe...",
        levels.len()
    );
    for (idx, lv) in levels.iter().enumerate() {
        let t_lv = Instant::now();
        let lv_mod_dir = mod_dir.join("levels").join(lv);
        fs::create_dir_all(&lv_mod_dir).map_err(|e| e.to_string())?;
        let raw_lv_dir = raw_dir.join("dist").join("xenon").join("levels").join(lv);
        let raw_rel = |sub: &str| format!("dist/xenon/levels/{lv}/{sub}");
        let out_rel = |sub: &str| format!("levels/{lv}/{sub}");
        let forced = force.hits(lv);
        println!("\n=== [{}/{}] {lv} ===", idx + 1, levels.len());

        // terrain-00 and vo/en-00: one port-fbrb each, read by nothing else in the port
        for (sub_id, sub) in [("terrain", "terrain-00.fbrb"), ("vo", "vo/en-00.fbrb")] {
            let Some(rsha) = raw_sha.get(&raw_rel(sub)).cloned() else {
                cache.remove_sub("bfbc1", lv, sub_id);
                continue;
            };
            let key = lc::bundle_key(&versions, sub_id, &rsha);
            let rec = cache.sub("bfbc1", lv, sub_id);
            if !forced && rec.is_some_and(|r| r.key == key && lc::finals_ok(r, &mod_dir)) {
                if rec.is_some_and(|r| r.settled) {
                    settled_skips.insert(lc::under(&mod_dir, &out_rel(sub)));
                }
                println!("  {sub}: cached");
                continue;
            }
            let dst = lv_mod_dir.join(sub.replace('/', "\\"));
            if let Some(p) = dst.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let t = Instant::now();
            let out = run_xenolith(
                &xenolith,
                &[
                    "port-fbrb".into(),
                    "--game".into(),
                    "bfbc1".into(),
                    "--platform".into(),
                    "x360".into(),
                    raw_lv_dir.join(sub.replace('/', "\\")).display().to_string(),
                    dst.display().to_string(),
                ],
            )?;
            let ms = elapsed_ms(t);
            println!("  {sub}: {out}");
            println!("  [timing] {lv} {sub_id} {:.1}s", ms as f64 / 1000.0);
            ran_any = true;
            let rel = out_rel(sub);
            cache.set_sub(
                "bfbc1",
                lv,
                sub_id,
                lc::SubRec {
                    key,
                    outputs: lc::hash_outputs(&mod_dir, &[rel])?,
                    timings_ms: BTreeMap::from([("port-fbrb".to_owned(), ms)]),
                    ..lc::SubRec::default()
                },
            );
            cache.save(&opfor_dir)?;
        }

        let raw_lvl = raw_lv_dir.join("level-00.fbrb");
        if let Some(lvl_sha) = raw_sha.get(&raw_rel("level-00.fbrb")).cloned() {
            let is_sp = lv.starts_with("sp_");
            let donor = if is_sp { "SP_02" } else { "MP_012GR" };
            // SP levels stack on `sp_common/level-00.fbrb` (opfor-vfs/src/manifest.rs), while MP
            // levels stack on `mp_common/level-00.fbrb`. Deduplicating SP levels against `mp_common`
            // stripped `mp_common`-only vehicle Havok assets (`ah60_havok.res`, `f18_havok.res`,
            // `m1a2`, `t90`) that `sp_common` lacks, leaving null vehicle physics bodies at runtime.
            let (dedup_common, common_sha) = match (&shared.sp_common, is_sp) {
                (Some(h), true) => (&sp_common, h.clone()),
                _ => (&mp_common, shared.mp_common.clone()),
            };
            let port_key = lc::port_key(&versions, &lvl_sha, &shared.bfbc2_exe, &shared.havok_template);

            // what register-level would write for this level now (on a copy: the shared startup is left alone
            // unless the group runs)
            let reg_desc = if startup_fbrb.is_file() {
                Some(registered_desc(&xenolith, &startup_fbrb, lv, donor)?)
            } else {
                None
            };
            let inputs = lc::GroupInputs {
                level: lv.clone(),
                common: common_sha,
                shared: shared.tex.clone(),
                ui_raw: ["ui/singleplayer-00.fbrb", "ui/multiplayer-00.fbrb"]
                    .iter()
                    .map(|s| {
                        (
                            format!("raw:{s}"),
                            raw_sha.get(&raw_rel(s)).cloned().unwrap_or_else(|| "none".into()),
                        )
                    })
                    .collect(),
            };
            let group_key = |port_out: &str, desc: Option<&[u8]>, donors: &str| {
                lc::group_key(&versions, &inputs, port_out, desc, donors)
            };
            let rec = cache.sub("bfbc1", lv, "group").cloned();
            let desc_now = lc::desc_sha(&startup_fbrb, lv);
            let finals = rec
                .as_ref()
                .is_some_and(|r| r.desc_sha256 == desc_now && lc::finals_ok(r, &mod_dir));
            let mut timings: BTreeMap<String, u64> = BTreeMap::new();
            let mut skip_group = false;
            let mut port_out: Option<String> = None;
            if !forced
                && finals
                && let Some(r) = &rec
                && r.port_key.as_deref() == Some(port_key.as_str())
                && let Some(po) = &r.port_out_sha256
                && r.key == group_key(po, reg_desc.as_deref(), &donors)
            {
                skip_group = true;
                println!("  level-00, ui, loader/ingame: cached");
            } else {
                let t = Instant::now();
                let out_lvl = run_xenolith(
                    &xenolith,
                    &[
                        "port-fbrb".into(),
                        "--game".into(),
                        "bfbc1".into(),
                        "--platform".into(),
                        "x360".into(),
                        "--havok-exe".into(),
                        bfbc2_exe.display().to_string(),
                        "--havok-template".into(),
                        havok_tpl.display().to_string(),
                        raw_lvl.display().to_string(),
                        tmp_port.display().to_string(),
                    ],
                )?;
                timings.insert("port-fbrb".into(), elapsed_ms(t));
                println!("  level-00 port: {out_lvl}");
                let po = lc::sha_file(&tmp_port)?;
                println!(
                    "  [timing] {lv} level-00 port-fbrb {:.1}s",
                    timings["port-fbrb"] as f64 / 1000.0
                );
                if !forced
                    && finals
                    && versions.early_cutoff(lc::PORT_FBRB_STAGES)
                    && rec
                        .as_ref()
                        .is_some_and(|r| r.key == group_key(&po, reg_desc.as_deref(), &donors))
                {
                    skip_group = true;
                    let _ = fs::remove_file(&tmp_port);
                    println!(
                        "  level-00 port output unchanged ({}): early cutoff, dedup / shaders / loader skipped",
                        &po[..12]
                    );
                    if let Some(mut r) = rec.clone() {
                        r.port_key = Some(port_key.clone());
                        r.port_out_sha256 = Some(po.clone());
                        cache.set_sub("bfbc1", lv, "group", r);
                        cache.save(&opfor_dir)?;
                    }
                }
                port_out = Some(po);
            }

            if skip_group {
                if rec.as_ref().is_some_and(|r| r.settled) {
                    for rel in rec.iter().flat_map(|r| r.outputs.keys()) {
                        settled_skips.insert(lc::under(&mod_dir, rel));
                    }
                }
            } else {
                ran_any = true;
                let po = port_out.unwrap_or_default();
                // the ui bundles (loader/ingame reads them)
                let t = Instant::now();
                for sub in ["ui/singleplayer-00.fbrb", "ui/multiplayer-00.fbrb"] {
                    let raw_sub = raw_lv_dir.join(sub.replace('/', "\\"));
                    if raw_sha.contains_key(&raw_rel(sub)) && raw_sub.is_file() {
                        let dst_sub = lv_mod_dir.join(sub.replace('/', "\\"));
                        if let Some(p) = dst_sub.parent() {
                            fs::create_dir_all(p).map_err(|e| e.to_string())?;
                        }
                        let out_sub = run_xenolith(
                            &xenolith,
                            &[
                                "port-fbrb".into(),
                                "--game".into(),
                                "bfbc1".into(),
                                "--platform".into(),
                                "x360".into(),
                                raw_sub.display().to_string(),
                                dst_sub.display().to_string(),
                            ],
                        )?;
                        println!("  {sub}: {out_sub}");
                    }
                }
                timings.insert("ui".into(), elapsed_ms(t));

                let t = Instant::now();
                let mut desc_dbx: Option<Vec<u8>> = None;
                if startup_fbrb.is_file() {
                    let reg_out = run_xenolith(
                        &xenolith,
                        &[
                            "register-level".into(),
                            startup_fbrb.display().to_string(),
                            lv.clone(),
                            donor.into(),
                        ],
                    )?;
                    println!("  startup: {reg_out}");
                    let (_, st_entries) = read_fbrb(&startup_fbrb)?;
                    let want = format!("levels/{lv}_description.dbx");
                    desc_dbx = st_entries
                        .into_iter()
                        .find(|e| e.name.eq_ignore_ascii_case(&want))
                        .map(|e| e.data);
                }
                timings.insert("register".into(), elapsed_ms(t));

                let t = Instant::now();
                let out_dedup = run_xenolith(
                    &xenolith,
                    &[
                        "dedup-fbrb".into(),
                        tmp_port.display().to_string(),
                        dedup_common.display().to_string(),
                        tmp_dedup.display().to_string(),
                    ],
                )?;
                println!("  level-00 dedup: {out_dedup}");
                timings.insert("dedup".into(), elapsed_ms(t));

                let t = Instant::now();
                let lv_bundle = lv_mod_dir.join("level-00.fbrb");
                strip_and_write_level(lv, &tmp_dedup, desc_dbx.as_deref(), &lv_bundle)?;
                let _ = fs::remove_file(&tmp_port);
                let _ = fs::remove_file(&tmp_dedup);
                timings.insert("strip".into(), elapsed_ms(t));

                // Round SC1: the level's own PC databases, rebuilt from its Xbox database (BFBC2 donors merged for its
                // meshes, its parts on their PC layouts, its shaders translated on Dx9 / Dx10 / Dx11) and named by a
                // DICE-style shaders.dbx; every console database stripped. The stock donor databases are cached once in
                // work\shader_donors, the folder bfbc1-mainmenu's Gunrack build uses too (round PORT-FRESH1: the two
                // identical 1 GB caches, work\bfbc1\shader_donors and work\shader_donors, are one).
                let t = Instant::now();
                let out_sh = run_xenolith(
                    &xenolith,
                    &[
                        "bfbc1-level-shaders".into(),
                        raw_lvl.display().to_string(),
                        lv_bundle.display().to_string(),
                        bfbc2_dir.display().to_string(),
                        donors_dir.display().to_string(),
                        lv_bundle.display().to_string(),
                    ],
                )?;
                for l in out_sh.lines().filter(|l| l.contains(" programs | ")) {
                    println!("  shaders {l}");
                }
                let kept = out_sh.lines().filter(|l| l.contains("kept on donor")).count();
                println!("  shaders: {kept} entries kept on donor");
                timings.insert("shaders".into(), elapsed_ms(t));
                // the step fills the donor cache when it lacks a donor: key the record on what it read
                donors = shader_donors_id(&mut cache, &donors_dir)?;

                // Author native PC loader-00.fbrb (BFBC1 ported loading music + PC Bink fallback)
                // and ingame-00.fbrb (BFBC1 ported minimap ITexture + .dbx) instead of stock placeholders.
                let t = Instant::now();
                if let Err(e) = author_bfbc1_loader_ingame(lv, &lv_mod_dir, &bfbc2_dir, &startup_fbrb, &xenolith) {
                    println!("  warning: native loader/ingame authoring failed ({e}), falling back to donor copy");
                    let donor_sub = if is_sp { "sp_02" } else { "mp_001" };
                    let standalone_donor = win32.join("levels").join(donor_sub);
                    for sub in ["loader-00.fbrb", "ingame-00.fbrb"] {
                        let dst_sub = lv_mod_dir.join(sub);
                        let src_sub = standalone_donor.join(sub);
                        if !dst_sub.is_file() && src_sub.is_file() {
                            fs::copy(&src_sub, &dst_sub).map_err(|e| e.to_string())?;
                        }
                    }
                }
                timings.insert("loader".into(), elapsed_ms(t));
                // port-fbrb's line was printed when it ran
                for (part, ms) in timings.iter().filter(|(p, _)| p.as_str() != "port-fbrb") {
                    println!("  [timing] {lv} {part} {:.1}s", *ms as f64 / 1000.0);
                }

                let outputs: Vec<String> = BFBC1_GROUP_OUTPUTS.iter().map(|s| out_rel(s)).collect();
                cache.set_sub(
                    "bfbc1",
                    lv,
                    "group",
                    lc::SubRec {
                        key: group_key(&po, desc_dbx.as_deref(), &donors),
                        outputs: lc::hash_outputs(&mod_dir, &outputs)?,
                        port_key: Some(port_key),
                        port_out_sha256: Some(po),
                        desc_sha256: lc::desc_sha(&startup_fbrb, lv),
                        settled: false,
                        timings_ms: timings,
                    },
                );
                cache.save(&opfor_dir)?;
            }
        } else {
            cache.remove_sub("bfbc1", lv, "group");
        }

        bundle_manifest_add_level(&opfor_dir, lv, &lv_mod_dir)?;
        println!("  [timing] {lv} total {:.1}s", t_lv.elapsed().as_secs_f64());
    }

    let mut streaming_rec: Option<lc::SubRec> = None;
    if !skip_streaming && streaming_path.is_file() {
        let lvls_dir = raw_dir.join("dist").join("xenon").join("levels");
        let mut waves: Vec<(String, String)> = Vec::new();
        for wb in bfbc1_wave_bundles(&lvls_dir) {
            let rel = wb
                .strip_prefix(&raw_dir)
                .map_or_else(|_| wb.display().to_string(), |r| r.display().to_string())
                .replace('\\', "/")
                .to_ascii_lowercase();
            let h = match raw_sha.get(&rel) {
                Some(h) => h.clone(),
                None => lc::sha_file(&wb)?,
            };
            waves.push((rel, h));
        }
        let key = lc::streaming_key(
            &versions,
            &raw_sha.get(streaming_rel).cloned().unwrap_or_default(),
            &waves,
        );
        let rec = cache.sub("bfbc1", lc::MODULE_ITEM, "streaming").cloned();
        if !force.hits("streaming") && rec.as_ref().is_some_and(|r| r.key == key && lc::finals_ok(r, &mod_dir)) {
            println!("\n  streaming_sounds-00: cached");
            if rec.as_ref().is_some_and(|r| r.settled) {
                settled_skips.insert(mod_dir.join("streaming_sounds-00.fbrb"));
            }
        } else {
            let t = Instant::now();
            port_bfbc1_streaming(
                &xenolith,
                &raw_dir,
                &streaming_path,
                &mod_dir.join("streaming_sounds-00.fbrb"),
            )?;
            let ms = elapsed_ms(t);
            println!("  [timing] streaming {:.1}s", ms as f64 / 1000.0);
            ran_any = true;
            let r = lc::SubRec {
                key,
                outputs: lc::hash_outputs(&mod_dir, &["streaming_sounds-00.fbrb".to_owned()])?,
                timings_ms: BTreeMap::from([("streaming".to_owned(), ms)]),
                ..lc::SubRec::default()
            };
            cache.set_sub("bfbc1", lc::MODULE_ITEM, "streaming", r.clone());
            cache.save(&opfor_dir)?;
            streaming_rec = Some(r);
        }
    }

    // the in-place passes, on every module bundle except the ones whose settled final state was just verified
    let t_post = Instant::now();
    let mut bundles = Vec::new();
    walk_files(&mod_dir, &mut bundles)?;
    bundles.retain(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("fbrb")));
    bundles.retain(|p| !settled_skips.contains(p));
    // the converted movies' DefineFunction2 headers (xenolith's byte-order swap exchanges register count and flags)
    crate::fn2_fix::fix_bundles(&bundles, false)?;
    // the Xbox partitions' upper-case references in DICE's PC form, lower case (FIX7b: the PC loader resolved none
    // of them, so every LevelData.Objects entry read null and the AI level load faulted at 0x547FFB)
    crate::refs_case::fix_bundles(&bundles, false)?;
    // ERA-TAGS: stamp MatchmakingModID = BC1 onto all BFBC1 level descriptions + startup
    let tag_rep = crate::era_tags::stamp_root(&opfor_dir, Some("bfbc1"), false)?;
    println!(
        "  era-tags (BC1): {} checked, {} updated",
        tag_rep.entries_checked, tag_rep.entries_updated
    );
    // PAD-AIM-ERA-2: the mouse plays a BFBC1 level with BFBC2 PC's aimer as BFBC2's stock levels have it (DICE's
    // patched copy; BFBC1 reads the same DefaultHaloAimer instances through the same code). PAD-AIM-ERA: a pad plays
    // BFBC1 with BFBC1's own Xbox aimer (from the player's level bundles)
    crate::console_aimer::patch_module_aimers(&opfor_dir, &["bfbc1"], Some(bfbc2_dir.as_path()))?;
    crate::console_aimer::extract_set_after_port(
        &opfor_dir,
        Some(bfbc2_dir.as_path()),
        opfor_vfs::AimerSet::Bfbc1,
        Some(raw_dir.as_path()),
    );
    println!(
        "  [timing] post-passes {:.1}s ({} bundle(s), {} settled skipped)",
        t_post.elapsed().as_secs_f64(),
        bundles.len(),
        settled_skips.len()
    );

    // the final state: every output of this run's levels hashed after the passes, the descriptions with them
    let t_fin = Instant::now();
    let descs = lc::desc_shas(&startup_fbrb);
    for lv in &levels {
        for sub in lc::BFBC1_SUBS {
            if let Some(mut r) = cache.sub("bfbc1", lv, sub).cloned() {
                let rels: Vec<String> = r.outputs.keys().cloned().collect();
                r.outputs = lc::hash_outputs(&mod_dir, &rels)?;
                if *sub == "group" {
                    r.desc_sha256 = descs.get(lv.as_str()).cloned();
                }
                r.settled = true;
                cache.set_sub("bfbc1", lv, sub, r);
            }
        }
    }
    if let Some(mut r) = streaming_rec {
        // the passes read the streaming bundle but never rewrite it; hash it again only if they did
        let p = mod_dir.join("streaming_sounds-00.fbrb");
        if !settled_skips.contains(&p) {
            r.outputs = lc::hash_outputs(&mod_dir, &["streaming_sounds-00.fbrb".to_owned()])?;
        }
        r.settled = true;
        cache.set_sub("bfbc1", lc::MODULE_ITEM, "streaming", r);
    }
    cache.save(&opfor_dir)?;
    println!(
        "  [timing] final hashes {:.1}s; port total {:.1}s ({})",
        t_fin.elapsed().as_secs_f64(),
        t_all.elapsed().as_secs_f64(),
        if ran_any { "ported" } else { "everything cached" }
    );
    println!(
        "\n[Stage 3/3] BFBC1 ({mode}) installed cleanly into {}",
        mod_dir.display()
    );
    Ok(())
}

/// The raw Xbox bundles of a BFBC1 level `port-bfbc1` extracts.
const BFBC1_RAW_SUBS: [&str; 5] = [
    "level-00.fbrb",
    "terrain-00.fbrb",
    "vo/en-00.fbrb",
    "ui/singleplayer-00.fbrb",
    "ui/multiplayer-00.fbrb",
];

/// A level's level-00 group outputs (those that exist are recorded).
const BFBC1_GROUP_OUTPUTS: [&str; 5] = [
    "level-00.fbrb",
    "loader-00.fbrb",
    "ingame-00.fbrb",
    "ui/singleplayer-00.fbrb",
    "ui/multiplayer-00.fbrb",
];

/// The hashes every BFBC1 level's keys share.
struct Bfbc1Shared {
    bfbc2_exe: String,
    havok_template: String,
    mp_common: String,
    sp_common: Option<String>,
    /// BFBC2's files the shader and loader steps read: `(key name, sha256 or "missing")`.
    tex: Vec<(String, String)>,
}

fn elapsed_ms(t: Instant) -> u64 {
    u64::try_from(t.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// One id for the shader donor cache (`work\shader_donors`): its files' names and hashes.
fn shader_donors_id(cache: &mut crate::level_cache::LevelCache, dir: &Path) -> Result<String, String> {
    let mut k = crate::level_cache::Key::new("shader-donors");
    if let Ok(rd) = fs::read_dir(dir) {
        let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
        files.sort();
        for f in files {
            let name = f
                .file_name()
                .map(|n| n.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            k.put(&name, cache.memo_file(&f)?);
        }
    }
    Ok(k.finish())
}

/// The description `xenolith register-level` writes for `lv` now, made on a copy of the startup bundle.
fn registered_desc(xenolith: &Path, startup: &Path, lv: &str, donor: &str) -> Result<Vec<u8>, String> {
    let tmp = std::env::temp_dir().join(format!("opfor_bfbc1_register_{}.fbrb", std::process::id()));
    fs::copy(startup, &tmp).map_err(|e| format!("copy {}: {e}", startup.display()))?;
    let res = run_xenolith(
        xenolith,
        &[
            "register-level".into(),
            tmp.display().to_string(),
            lv.to_owned(),
            donor.to_owned(),
        ],
    )
    .and_then(|_| read_fbrb(&tmp));
    let _ = fs::remove_file(&tmp);
    let (_, entries) = res?;
    let want = format!("levels/{lv}_description.dbx");
    entries
        .into_iter()
        .find(|e| e.name.eq_ignore_ascii_case(&want))
        .map(|e| e.data)
        .ok_or_else(|| format!("register-level wrote no {want}"))
}

/// level-00's final form from the deduplicated bundle: console and stale shader databases stripped, the registered
/// description swapped in and its GameMode set.
fn strip_and_write_level(lv: &str, dedup: &Path, desc_dbx: Option<&[u8]>, out: &Path) -> Result<(), String> {
    let (ver, entries) = read_fbrb(dedup)?;
    let target_desc_key = format!("levels/{lv}_description.dbx");
    // SETUP-SH1: strip console/stale shader databases without appending `mp_012gr` donor DBs;
    // `xenolith bfbc1-level-shaders` below builds the level's own Dx9/Dx10/Dx11 shader DBs
    // and DICE-style `shaders.dbx` directly from the level's `shaders.dbx` GUIDs.
    let mut out_entries = Vec::with_capacity(entries.len());
    let mut stripped = 0usize;
    for e in entries {
        if matches!(
            e.type_name.as_str(),
            "XenonVertexShader"
                | "XenonPixelShader"
                | "ShaderDatabase"
                | "Dx9ShaderDatabase"
                | "Dx10ShaderDatabase"
                | "Dx11ShaderDatabase"
        ) {
            stripped += 1;
            continue;
        }
        if e.name.eq_ignore_ascii_case(&target_desc_key)
            && let Some(dbytes) = desc_dbx
        {
            out_entries.push(FbrbEntry::new(e.name, e.type_name, dbytes.to_vec()).with_flags(e.flags));
            continue;
        }
        out_entries.push(e);
    }
    // BFBC1's LevelDescription has no GameMode: the running level's description takes the registered one's
    // (0x74EAB3 read a null GameMode at load, fix5 D2)
    if let Some(dbytes) = desc_dbx {
        let set = crate::level_gamemode::fix_entries(lv, &mut out_entries, dbytes)?;
        println!(
            "  level-00 GameMode: {}",
            if set {
                "set from the registered description"
            } else {
                "already set"
            }
        );
    }
    write_fbrb(out, ver, &out_entries, true)?;
    println!(
        "  level-00 final: {} entries (stripped_shaders={stripped})",
        out_entries.len()
    );
    Ok(())
}

/// Adds a ported level's bundles to `cache\bundleManifest` (each key once).
fn bundle_manifest_add_level(opfor_dir: &Path, lv: &str, lv_mod_dir: &Path) -> Result<(), String> {
    let bm_path = opfor_dir.join("cache").join("bundleManifest");
    if !bm_path.is_file() {
        return Ok(());
    }
    let text = fs::read_to_string(&bm_path).map_err(|e| e.to_string())?;
    let mut bm_lines: Vec<String> = text.lines().map(ToOwned::to_owned).collect();
    let mut seen: HashSet<String> = bm_lines
        .iter()
        .filter_map(|l| l.split('\t').next().map(|k| k.trim().to_ascii_lowercase()))
        .filter(|k| !k.is_empty())
        .collect();
    let mut added = false;
    for (sub_key, fbrb_rel) in [
        ("level", "level-00.fbrb"),
        ("terrain", "terrain-00.fbrb"),
        ("ingame", "ingame-00.fbrb"),
        ("loader", "loader-00.fbrb"),
        ("ui/multiplayer", "ui/multiplayer-00.fbrb"),
        ("ui/singleplayer", "ui/singleplayer-00.fbrb"),
        ("vo/en", "vo/en-00.fbrb"),
    ] {
        if lv_mod_dir.join(fbrb_rel.replace('/', "\\")).is_file() {
            let key = format!("levels/{lv}/{sub_key}");
            if seen.insert(key.clone()) {
                bm_lines.push(format!("{key}\t00000000-0000-0000-0000-000000000000\t1"));
                added = true;
            }
        }
    }
    if added {
        fs::write(&bm_path, format!("{}\n", bm_lines.join("\n"))).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Every extracted Xbox bundle of every BFBC1 level that can hold `Wave` resources: `level-00.fbrb` plus each
/// bundle under the level's `vo\` (the voice-over, `vo\en-00.fbrb`) and `ui\` folders. Terrain bundles hold none.
///
/// Round CV2 (bfo B21): the streaming filter and the SNR headers were read from `level-00` only, while every VO
/// `Wave` lives in `vo\en-00`, so none of the 19,607 `sound/vo` streams was ported and the VO played silent.
fn bfbc1_wave_bundles(lvls_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(lvls_dir) else {
        return out;
    };
    for ent in rd.flatten() {
        let lv = ent.path();
        let main = lv.join("level-00.fbrb");
        if main.is_file() {
            out.push(main);
        }
        for sub in ["vo", "ui"] {
            let Ok(sd) = fs::read_dir(lv.join(sub)) else {
                continue;
            };
            for f in sd.flatten() {
                let p = f.path();
                if p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("fbrb")) {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out
}

/// Stage 2b: the PC `streaming_sounds-00.fbrb` from the Xbox one, keeping every stream a level's `Wave` points at
/// (level, VO and UI bundles) and transcoding EA-XMA to PC EA-XAS through `xenolith port-streaming-sounds` (the
/// LGPL `x360-xma` decoder behind xenolith's `xma` feature).
fn port_bfbc1_streaming(xenolith: &Path, raw_dir: &Path, streaming_path: &Path, out: &Path) -> Result<(), String> {
    let lvls_dir = raw_dir.join("dist").join("xenon").join("levels");
    let wave_bundles = bfbc1_wave_bundles(&lvls_dir);
    let wanted = collect_referenced_sns_keys(&wave_bundles);
    let (ver_s, ss_entries) = read_fbrb(streaming_path)?;
    let filtered: Vec<FbrbEntry> = ss_entries
        .into_iter()
        .filter(|e| wanted.contains(&e.name.replace('\\', "/").to_ascii_lowercase()))
        .collect();
    let vo = filtered
        .iter()
        .filter(|e| e.name.replace('\\', "/").to_ascii_lowercase().starts_with("sound/vo/"))
        .count();
    println!(
        "\n[Stage 2/3] Filtering streaming_sounds: {} keys referenced by {} level / VO / UI bundles, {} entries kept ({} sound/vo)...",
        wanted.len(),
        wave_bundles.len(),
        filtered.len(),
        vo
    );
    let sub_sns = std::env::temp_dir().join(format!("opfor_filtered_sns_{}.fbrb", std::process::id()));
    if let Err(e) = write_fbrb(&sub_sns, ver_s, &filtered, false) {
        let _ = fs::remove_file(&sub_sns);
        return Err(e);
    }
    // PORT-FRESH1: free the ~1.4 GB of kept streams before xenolith starts; xenolith builds the ~3.2 GB PC bundle
    // in one allocation, and with the commit charge near its limit that allocation failed (`memory allocation of
    // 3178627072 bytes failed`); holding these streams too only adds to the charge
    drop(filtered);
    drop(wanted);
    let mut cmd: Vec<String> = vec!["port-streaming-sounds".into()];
    for lp in &wave_bundles {
        cmd.push("--waves".into());
        cmd.push(lp.display().to_string());
    }
    cmd.push(sub_sns.display().to_string());
    cmd.push(out.display().to_string());
    let res = run_xenolith(xenolith, &cmd);
    let _ = fs::remove_file(&sub_sns);
    let out_ss = res?;
    println!("  streaming_sounds-00: {out_ss}");
    Ok(())
}

/// `opfor-cli port-bfbc1-streaming [--opfor <dir>] [--out <file>]`: rerun only stage 2b of `port-bfbc1` on the
/// already extracted Xbox bundles (`work\bfbc1\extracted`), into `modules\bfbc1\streaming_sounds-00.fbrb` or `--out`.
pub fn cmd_port_bfbc1_streaming(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor_dir = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let xenolith = flag_val(args, "--xenolith").unwrap_or_else(|| opfor_dir.join("utility").join("xenolith.exe"));
    if !xenolith.is_file() {
        return Err(format!("Missing {}", xenolith.display()));
    }
    let raw_dir = opfor_dir.join("work").join("bfbc1").join("extracted");
    let streaming_path = raw_dir.join("dist").join("xenon").join("streaming_sounds-00.fbrb");
    if !streaming_path.is_file() {
        return Err(format!("Missing {} (run port-bfbc1 first)", streaming_path.display()));
    }
    let out = flag_val(args, "--out")
        .unwrap_or_else(|| opfor_dir.join("modules").join("bfbc1").join("streaming_sounds-00.fbrb"));
    port_bfbc1_streaming(&xenolith, &raw_dir, &streaming_path, &out)
}

fn extract_primary_guid_via_xenolith(_xenolith: &Path, dbx_bytes: &[u8]) -> Option<String> {
    let parsed = x360_frostbite::dbx::parse(dbx_bytes).ok()?;
    parsed
        .partition()
        .and_then(|p| parsed.attr(p, "primaryInstance"))
        .map(str::to_ascii_lowercase)
}

fn replace_xml_field_ref(xml: &str, field_name: &str, new_ref: &str) -> String {
    let needle = format!("\" name=\"{field_name}\"");
    let Some(end_idx) = xml.find(&needle) else {
        return xml.to_owned();
    };
    let prefix = &xml[..end_idx];
    let Some(start_idx) = prefix.rfind("ref=\"") else {
        return xml.to_owned();
    };
    let mut out = String::with_capacity(xml.len() + new_ref.len());
    out.push_str(&xml[..start_idx + 5]);
    out.push_str(new_ref);
    out.push_str(&xml[end_idx..]);
    out
}

fn author_bfbc1_loader_ingame(
    lv: &str,
    lv_mod_dir: &Path,
    bfbc2_dir: &Path,
    startup_fbrb: &Path,
    xenolith: &Path,
) -> Result<(), String> {
    let is_sp = lv.starts_with("sp_");
    let ui_bundle = lv_mod_dir.join("ui").join(if is_sp {
        "singleplayer-00.fbrb"
    } else {
        "multiplayer-00.fbrb"
    });
    let level_bundle = lv_mod_dir.join("level-00.fbrb");

    // 1. Build native PC loader-00.fbrb from BFBC1's ported loading music + native loading media
    //    - MP: embed BFBC1's static loading screen textures (`Levels/<lv>/UI/*`) from ui/multiplayer-00.fbrb
    //          (zero BFBC2 donor BinkMemory movies!)
    //    - SP: embed SP_02 BinkMemory slot placeholder (replaced by native BFBC1 SP movie in `bfbc1-movies`)
    let mut music_ref: Option<String> = None;
    let mut mp_screens_block: Option<String> = None;
    let mut loader_entries: Vec<FbrbEntry> = Vec::new();
    if ui_bundle.is_file() {
        let (_, ui_ents) = read_fbrb(&ui_bundle)?;
        let wave_opt = ui_ents
            .iter()
            .find(|e| e.type_name == "Wave" && e.name.to_ascii_lowercase().contains("load"))
            .or_else(|| {
                ui_ents
                    .iter()
                    .find(|e| e.type_name == "Wave" && e.name.to_ascii_lowercase().contains("music"))
            });
        if let Some(w) = wave_opt {
            let stem = w.name[..w.name.len().saturating_sub(4)].to_ascii_lowercase();
            let dbx_want = format!("{stem}.dbx");
            loader_entries.push(FbrbEntry::new(w.name.clone(), w.type_name.clone(), w.data.clone()));
            if let Some(wd) = ui_ents.iter().find(|e| e.name.eq_ignore_ascii_case(&dbx_want)) {
                if let Some(g) = extract_primary_guid_via_xenolith(xenolith, &wd.data) {
                    music_ref = Some(format!("{stem}/{g}"));
                }
                loader_entries.push(FbrbEntry::new(wd.name.clone(), wd.type_name.clone(), wd.data.clone()));
            }
        }
        if !is_sp {
            let ui_prefix = format!("levels/{lv}/ui/");
            for e in &ui_ents {
                let nl = e.name.to_ascii_lowercase();
                if nl.starts_with(&ui_prefix) && (e.type_name == "ITexture" || nl.ends_with(".dbx")) {
                    loader_entries.push(e.clone());
                }
            }
            let desc_want = format!("levels/{lv}_description.dbx");
            if let Some(d_ent) = ui_ents.iter().find(|e| e.name.eq_ignore_ascii_case(&desc_want))
                && let Ok(xml) = crate::dbxio::to_xml(&d_ent.data)
                && let Some(s) = xml.find("<array name=\"LoadingScreens\">")
                && let Some(e_rel) = xml[s..].find("</array>")
            {
                mp_screens_block = Some(xml[s..s + e_rel + "</array>".len()].to_owned());
            }
        }
    }
    if is_sp {
        let donor_loader = bfbc2_dir
            .join("Dist")
            .join("win32")
            .join("levels")
            .join("sp_02")
            .join("loader-00.fbrb");
        if donor_loader.is_file() {
            let (_, d_ents) = read_fbrb(&donor_loader)?;
            if let Some(bink) = d_ents.into_iter().find(|e| e.type_name == "BinkMemory") {
                loader_entries.push(bink);
            }
        }
    }
    if !loader_entries.is_empty() {
        write_fbrb(&lv_mod_dir.join("loader-00.fbrb"), 2, &loader_entries, true)?;
    }

    // 2. Build native PC ingame-00.fbrb from BFBC1's ported minimap ITexture + .dbx
    let mut minimap_ref: Option<String> = None;
    let mut ingame_entries: Vec<FbrbEntry> = Vec::new();
    if level_bundle.is_file() {
        let (_, lv_ents) = read_fbrb(&level_bundle)?;
        if let Some(mm) = lv_ents.iter().find(|e| {
            let nl = e.name.to_ascii_lowercase();
            e.type_name == "ITexture" && nl.contains("minimap") && !nl.contains("tile")
        }) {
            let stem = mm.name[..mm.name.len().saturating_sub(4)].to_ascii_lowercase();
            let dbx_want = format!("{stem}.dbx");
            ingame_entries.push(FbrbEntry::new(mm.name.clone(), mm.type_name.clone(), mm.data.clone()));
            let mm_dbx = lv_ents
                .iter()
                .find(|e| e.name.eq_ignore_ascii_case(&dbx_want))
                .or_else(|| {
                    lv_ents.iter().find(|e| {
                        let nl = e.name.to_ascii_lowercase();
                        nl.ends_with(".dbx") && nl.contains("minimap") && !nl.contains("tile") && !nl.contains("mesh")
                    })
                });
            if let Some(md) = mm_dbx {
                let mstem = md.name[..md.name.len().saturating_sub(4)].to_ascii_lowercase();
                if let Some(g) = extract_primary_guid_via_xenolith(xenolith, &md.data) {
                    minimap_ref = Some(format!("{mstem}/{g}"));
                }
                ingame_entries.push(FbrbEntry::new(md.name.clone(), md.type_name.clone(), md.data.clone()));
            }
        }
    }
    if !ingame_entries.is_empty() {
        write_fbrb(&lv_mod_dir.join("ingame-00.fbrb"), 2, &ingame_entries, true)?;
    }

    // 3. Patch Music, MinimapTexture & MP LoadingScreens refs in startup-00.fbrb's levels/<lv>_description.dbx
    if startup_fbrb.is_file() && (music_ref.is_some() || minimap_ref.is_some() || mp_screens_block.is_some()) {
        let desc_key = format!("levels/{lv}_description.dbx");
        let (ver, mut st_ents) = read_fbrb(startup_fbrb)?;
        let mut patched = false;
        for e in &mut st_ents {
            if !e.name.eq_ignore_ascii_case(&desc_key) {
                continue;
            }
            if let Ok(orig) = crate::dbxio::to_xml(&e.data) {
                let mut xml = orig.clone();
                if let Some(ref mr) = music_ref {
                    xml = replace_xml_field_ref(&xml, "Music", mr);
                }
                if let Some(ref mmr) = minimap_ref {
                    xml = replace_xml_field_ref(&xml, "MinimapTexture", mmr);
                }
                if let Some(ref sb) = mp_screens_block {
                    if let Some(s) = xml.find("<array name=\"LoadingScreens\"") {
                        if let Some(rel_sc) = xml[s..].find("/>")
                            && xml[s..s + rel_sc].find('>').is_none()
                        {
                            xml.replace_range(s..s + rel_sc + 2, sb);
                        } else if let Some(rel_end) = xml[s..].find("</array>") {
                            xml.replace_range(s..s + rel_end + "</array>".len(), sb);
                        }
                    }
                    xml = replace_xml_field_ref(&xml, "LoadingMovie", "null");
                }
                if xml != orig
                    && let Ok(rebuilt) = crate::dbxio::reimport(&xml, &e.data)
                {
                    e.data = rebuilt;
                    patched = true;
                }
            }
        }
        if patched {
            write_fbrb(startup_fbrb, ver, &st_ents, true)?;
        }
    }
    println!(
        "  loader/ingame: authored native BFBC1 PC bundles (loader={} entries, ingame={} entries)",
        loader_entries.len(),
        ingame_entries.len()
    );
    Ok(())
}

#[cfg(test)]
mod staging_tests {
    use super::{Staging, stage_runtime, staging_of};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn s(p: &str) -> Staging {
        staging_of(Path::new(p))
    }

    #[test]
    fn only_the_runtime_files_are_staged() {
        for p in [
            "binkw32.dll",
            "D3DX9_42.DLL",
            "winui.dll",
            "InstallationData.xml",
            "dfe",
            r"Dist\win32\package.mft",
            r"Dist\win32\levels\mp_001\level-00.fbrb",
            r"Output\win32\movies\intro.bik",
            r"Package\vo-00.fbrb",
            r"Package\async\x-00.fbrb",
            r"Package\menu\main\mainmenu-00.fbrb",
            r"Package\levels\mp_012gr\level-00.fbrb",
        ] {
            assert_eq!(s(p), Staging::Engine, "{p}");
        }
        assert_eq!(
            s(r"Package\levels\nam_mp_002cq\level-00.fbrb"),
            Staging::Vietnam(PathBuf::from(r"nam_mp_002cq\level-00.fbrb"))
        );
        // the updater, the uninstaller, Project Rome / Nexus, stray folders, the stock exe (staged as frostbite.bin)
        for p in [
            "BFBC2Updater.exe",
            "unins000.exe",
            "unins000.dat",
            "UpdateHistory.log",
            "dinput8.dll",
            "xinput1_3.dll",
            "Nexus.dll",
            "Register.txt",
            "BFBC2Game.exe",
            r"Output\aircraft-audit-2026-11-12\report.txt",
            r"Dist\notes.txt",
            r"Support\EA Help\index.htm",
            r".vscode\settings.json",
            r"Package\readme.txt",
            r"Package\editor\x.dbx",
        ] {
            assert_eq!(s(p), Staging::Skip, "{p}");
        }
    }

    #[test]
    fn a_full_stock_folder_stages_the_list_only() {
        let root = std::env::temp_dir().join(format!("opfor_fix5_stage_{}", std::process::id()));
        let src = root.join("stock");
        let opfor = root.join("opfor");
        let files = [
            "BFBC2Game.exe",
            "BFBC2Updater.exe",
            "unins000.exe",
            "binkw32.dll",
            "winui.dll",
            r"Dist\win32\package.mft",
            r"Output\win32\ai\x.hpd",
            r"Output\wake-terrain-regression-2026-11-12\a.png",
            r"Package\vo-00.fbrb",
            r"Package\levels\mp_001\level-00.fbrb",
            r"Package\levels\nam_common\level-00.fbrb",
            r"Support\help.htm",
        ];
        for f in files {
            let p = src.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, f.as_bytes()).unwrap();
        }
        let c = stage_runtime(&src, &opfor).unwrap();
        assert_eq!((c.copied, c.up_to_date, c.vietnam, c.skipped), (7, 0, 1, 4), "{c:?}");
        let mut staged = Vec::new();
        let mut stack = vec![opfor.clone()];
        while let Some(d) = stack.pop() {
            for e in fs::read_dir(&d).unwrap().flatten() {
                if e.path().is_dir() {
                    stack.push(e.path());
                } else {
                    staged.push(e.path().strip_prefix(&opfor).unwrap().display().to_string());
                }
            }
        }
        staged.sort();
        assert_eq!(
            staged,
            [
                r"engine\Dist\win32\package.mft",
                r"engine\Output\win32\ai\x.hpd",
                r"engine\Package\levels\mp_001\level-00.fbrb",
                r"engine\Package\vo-00.fbrb",
                r"engine\binkw32.dll",
                r"engine\winui.dll",
                r"modules\vietnam\levels\nam_common\level-00.fbrb",
            ]
        );
        // a second run copies nothing
        let again = stage_runtime(&src, &opfor).unwrap();
        assert_eq!((again.copied, again.up_to_date), (0, 7));
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod bfbc1_streaming_tests {
    use super::bfbc1_wave_bundles;
    use std::fs;

    #[test]
    fn the_wave_bundles_take_the_vo_and_ui_bundles_with_level_00() {
        let root = std::env::temp_dir().join(format!("opfor_cv2_waves_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let files = [
            "sp_01/level-00.fbrb",
            "sp_01/terrain-00.fbrb",
            "sp_01/vo/en-00.fbrb",
            "sp_01/ui/singleplayer-00.fbrb",
            "sp_01/ui/notes.txt",
            "mp_01/level-00.fbrb",
            "mp_01/vo/en-00.fbrb",
        ];
        for f in files {
            let p = root.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"x").unwrap();
        }
        let got: Vec<String> = bfbc1_wave_bundles(&root)
            .iter()
            .map(|p| p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"))
            .collect();
        assert_eq!(
            got,
            [
                "mp_01/level-00.fbrb",
                "mp_01/vo/en-00.fbrb",
                "sp_01/level-00.fbrb",
                "sp_01/ui/singleplayer-00.fbrb",
                "sp_01/vo/en-00.fbrb",
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn bfbc1_oasis_mode_selects_mp_ignition_day1() {
        // B36 / CV9: Oasis in BFBC1 is MP_Ignition_Day1, not MP_Beachhead_Day1.
        assert_eq!(
            super::bfbc1_levels_for_mode("oasis", ""),
            vec!["mp_ignition_day1".to_string()]
        );
        assert_eq!(super::bfbc1_levels_for_mode("mp", "").len(), 8);
        assert_eq!(super::bfbc1_levels_for_mode("sp", "").len(), 7);
        assert_eq!(super::bfbc1_levels_for_mode("all", "").len(), 15);
        assert_eq!(
            super::bfbc1_levels_for_mode("oasis", "MP_Harbour_Day1, sp_01_greenacres"),
            vec!["mp_harbour_day1", "sp_01_greenacres"]
        );
    }
}
