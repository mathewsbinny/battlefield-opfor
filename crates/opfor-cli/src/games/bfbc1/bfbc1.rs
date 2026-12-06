//! Pure-Rust BFBC1 Singleplayer & UI Parity Toolchain for Project OPFOR:
//! - `bfbc1-ui-parity`: Era-isolated BFBC1 fonts (`modules/bfbc1/menu/shared/fonts_us-00.fbrb`),
//!   additive BFBC1 English localization merge (`cache/overlay-00.fbrb`), and per-level BFBC1 SP
//!   loading music (`modules/bfbc1/levels/sp_*/loader-00.fbrb`).
//! - `bfbc1-movies`: Read-only Xbox 360 XDVDFS ISO extraction + 64B -> 72B Frostbite 1.5
//!   `RES\x02BinkTexture` header upgrade for all 9 BFBC1 campaign & intro/credits movies.
//! - `bfbc1-navmeshes`: Read-only Xbox 360 ISO extraction + `xenolith upgrade-hpd` conversion
//!   for all 13 BFBC1 Kynogon HPD v1 -> Frostbite 1.5 HPD v2 navmeshes.
#![deny(unsafe_code)]

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use x360_containers::xiso;
use x360_frostbite::fbrb::{Bundle, BundleEntry, Layout};

const BFBC1_CAMPAIGN_MOVIES: &[&str] = &[
    "output/xenon/movies/greenacres.res",
    "output/xenon/movies/zabograd.res",
    "output/xenon/movies/crossroads.res",
    "output/xenon/movies/parcourse.res",
    "output/xenon/movies/hotzone.res",
    "output/xenon/movies/pow.res",
    "output/xenon/movies/ghosttown.res",
    "output/xenon/movies/intro.res",
    "output/xenon/movies/credits.res",
];

pub(crate) const BFBC1_MP_LEVELS: &[&str] = &[
    "mp_beachhead_day1",
    "mp_beachhead_day2",
    "mp_harbour_day1",
    "mp_harbour_day2",
    "mp_ignition_day1",
    "mp_ignition_day2",
    "mp_monastery_day1",
    "mp_monastery_day2",
];

pub(crate) const BFBC1_SP_LEVELS: &[&str] = &[
    "sp_01_greenacres",
    "sp_02_traitor_of_zabograd",
    "sp_03_crossroads",
    "sp_05_par_for_the_course",
    "sp_06_hot_zone",
    "sp_07_pow",
    "sp_08_ghost_town",
];

const BFBC1_SP_MOVIE_MAP: &[(&str, &str)] = &[
    ("sp_01_greenacres", "greenacres.res"),
    ("sp_02_traitor_of_zabograd", "zabograd.res"),
    ("sp_03_crossroads", "crossroads.res"),
    ("sp_05_par_for_the_course", "parcourse.res"),
    ("sp_06_hot_zone", "hotzone.res"),
    ("sp_07_pow", "pow.res"),
    ("sp_08_ghost_town", "ghosttown.res"),
];

const BFBC1_SP_PREFIX_MAP: &[(&str, &str)] = &[
    ("sp_01_", "sp_01_greenacres"),
    ("sp_02_", "sp_02_traitor_of_zabograd"),
    ("sp_03_", "sp_03_crossroads"),
    ("sp_05_", "sp_05_par_for_the_course"),
    ("sp_06_", "sp_06_hot_zone"),
    ("sp_07_", "sp_07_pow"),
    ("sp_08_", "sp_08_ghost_town"),
];

// ---------------------------------------------------------------------------
// Read-only Xbox 360 XDVDFS ISO reader (delegating to `x360-containers::xiso`)
// ---------------------------------------------------------------------------

pub struct IsoIndex {
    pub files: BTreeMap<String, (u64, u64)>,
}

pub fn index_iso(iso_path: &Path) -> Result<IsoIndex, String> {
    let mut fp =
        File::open(iso_path).map_err(|e| format!("open ISO {}: {e}", iso_path.display()))?;
    let base = xiso::find_partition(&mut fp).map_err(|e| {
        format!(
            "not a recognized Xbox 360 XDVDFS ISO ({e}): {}",
            iso_path.display()
        )
    })?;
    let (root_sector, root_size) = xiso::root(&mut fp, base)
        .map_err(|e| format!("read XDVDFS root: {e}"))?
        .ok_or_else(|| format!("truncated XDVDFS root descriptor: {}", iso_path.display()))?;
    let (entries, _) = xiso::walk(&mut fp, base, root_sector, root_size, b"")
        .map_err(|e| format!("walk XDVDFS directory tree: {e}"))?;
    let mut files = BTreeMap::new();
    for (raw_path, sector, size) in entries {
        let rel = String::from_utf8_lossy(&raw_path).to_ascii_lowercase();
        files.insert(
            rel,
            (base + u64::from(sector) * xiso::SECTOR, u64::from(size)),
        );
    }
    Ok(IsoIndex { files })
}

pub(crate) fn copy_iso_range(
    fp: &mut File,
    offset: u64,
    size: u64,
    out: &mut File,
) -> Result<(), String> {
    fp.seek(SeekFrom::Start(offset))
        .map_err(|e| format!("ISO seek: {e}"))?;
    let mut remaining = size;
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    while remaining > 0 {
        let want = (remaining as usize).min(buf.len());
        fp.read_exact(&mut buf[..want])
            .map_err(|e| format!("ISO read: {e}"))?;
        out.write_all(&buf[..want])
            .map_err(|e| format!("write: {e}"))?;
        remaining -= want as u64;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Frostbite FbRB v2 bundles: frostbite-core's reader and packer (through `x360-frostbite::fbrb`, round XM3)
// ---------------------------------------------------------------------------

/// One bundle entry: its name, type, flags, data and the size2 it was read with (kept while the data is unchanged,
/// FBRB-ENT-5).
pub(crate) type FbrbEntry = BundleEntry;

pub(crate) fn read_fbrb(path: &Path) -> Result<(u32, Vec<FbrbEntry>), String> {
    let raw = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let b = Bundle::parse(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((b.version, b.entries))
}

/// Writes `entries` as a bundle, its payload zipped (a level's form) or stored (`compress_payload` false: the
/// streaming and overlay bundles' form, without DICE's padding).
pub(crate) fn write_fbrb(
    path: &Path,
    version: u32,
    entries: &[FbrbEntry],
    compress_payload: bool,
) -> Result<(), String> {
    let b = Bundle {
        version,
        layout: Layout {
            zipped: compress_payload,
            ..Layout::default()
        },
        entries: entries.to_vec(),
    };
    let bytes = b
        .to_bytes()
        .map_err(|e| format!("encode {}: {e}", path.display()))?;
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
    }
    fs::write(path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

// ---------------------------------------------------------------------------
// Frostbite Localization binary parser & serializer
// ---------------------------------------------------------------------------

type LocBinTable = (Vec<u8>, BTreeMap<u32, Vec<u8>>);

fn parse_loc_bin(b: &[u8]) -> Result<LocBinTable, String> {
    if b.len() < 20 {
        return Err("localization binary too small".into());
    }
    let magic = u32::from_le_bytes(b[0..4].try_into().unwrap());
    if magic != 0x0003_9000 {
        return Err(format!("unexpected localization magic {magic:#010x}"));
    }
    let count = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
    let table_off = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let str_off = u32::from_le_bytes(b[16..20].try_into().unwrap()) as usize;
    let base = 8usize;
    let tag = b[20..base + table_off].to_vec();

    let mut entries = BTreeMap::new();
    for i in 0..count {
        let pos = base + table_off + i * 8;
        let h = u32::from_le_bytes(b[pos..pos + 4].try_into().unwrap());
        let off = u32::from_le_bytes(b[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let s_start = base + str_off + off;
        let s_end = b[s_start..]
            .iter()
            .position(|&c| c == 0)
            .map(|n| s_start + n)
            .unwrap_or(b.len());
        entries.insert(h, b[s_start..s_end].to_vec());
    }
    Ok((tag, entries))
}

pub(crate) fn build_loc_bin(tag: &[u8], entries: &BTreeMap<u32, Vec<u8>>) -> Vec<u8> {
    let count = entries.len() as u32;
    let table_off = (12 + tag.len()) as u32;
    let str_off = table_off + count * 8;

    let mut table = Vec::with_capacity(entries.len() * 8);
    let mut str_blob = Vec::new();
    for (&h, text) in entries {
        let off = str_blob.len() as u32;
        table.extend_from_slice(&h.to_le_bytes());
        table.extend_from_slice(&off.to_le_bytes());
        str_blob.extend_from_slice(text);
        str_blob.push(0);
    }

    let mut body = Vec::with_capacity(12 + tag.len() + table.len() + str_blob.len());
    body.extend_from_slice(&count.to_le_bytes());
    body.extend_from_slice(&table_off.to_le_bytes());
    body.extend_from_slice(&str_off.to_le_bytes());
    body.extend_from_slice(tag);
    body.extend_from_slice(&table);
    body.extend_from_slice(&str_blob);

    let mut out = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(&0x0003_9000u32.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

// ---------------------------------------------------------------------------
// CLI flag helper
// ---------------------------------------------------------------------------

pub(crate) fn flag_val(args: &[String], flag: &str) -> Option<PathBuf> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| PathBuf::from(&w[1]))
}

// ---------------------------------------------------------------------------
// Command 1: `bfbc1-ui-parity`
// ---------------------------------------------------------------------------

pub fn cmd_bfbc1_ui_parity(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let bfbc2 = flag_val(args, "--bfbc2")
        .unwrap_or_else(|| PathBuf::from(r"C:\Games\Battlefield Bad Company 2"));
    let iso = flag_val(args, "--iso").or_else(|| crate::datapath::bfbc1_iso(default_root));

    let xenolith = opfor.join("utility").join("xenolith.exe");
    let bfbc1_overlay_x360 = opfor
        .join("work")
        .join("bfbc1")
        .join("extracted")
        .join("dist")
        .join("xenon")
        .join("build_overlay-00.fbrb");
    let bc2_pkg_fonts = bfbc2
        .join("Package")
        .join("menu")
        .join("shared")
        .join("fonts_us-00.fbrb");
    let out_bfbc1_fonts = opfor
        .join("modules")
        .join("bfbc1")
        .join("menu")
        .join("shared")
        .join("fonts_us-00.fbrb");
    let cache_overlay = opfor.join("cache").join("overlay-00.fbrb");

    // Extract build_overlay-00.fbrb & HUD bundles from ISO if not already unpacked
    if let Some(ref iso_path) = iso
        && iso_path.is_file()
    {
        let idx = index_iso(iso_path)?;
        let mut fp = File::open(iso_path).map_err(|e| e.to_string())?;
        if !bfbc1_overlay_x360.is_file()
            && let Some(&(off, sz)) = idx.files.get("dist/xenon/build_overlay-00.fbrb")
        {
            if let Some(parent) = bfbc1_overlay_x360.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out = File::create(&bfbc1_overlay_x360).map_err(|e| e.to_string())?;
            copy_iso_range(&mut fp, off, sz, &mut out)?;
            println!("[fonts] Extracted dist/xenon/build_overlay-00.fbrb from ISO ({sz} B)");
        }
        // Also extract & port BFBC1 SP + MP HUD bundles (`hud_singleplayer-00.fbrb`, `hud_multiplayer-00.fbrb`)
        for (iso_rel, mod_rel) in [
            (
                "dist/xenon/menu/hud/hud_singleplayer-00.fbrb",
                "menu/hud/hud_singleplayer-00.fbrb",
            ),
            (
                "dist/xenon/menu/hud/hud_multiplayer-00.fbrb",
                "menu/hud/hud_multiplayer-00.fbrb",
            ),
        ] {
            let dst_mod = opfor
                .join("modules")
                .join("bfbc1")
                .join(mod_rel.replace('/', "\\"));
            // ported on every run, so a re-port after a xenolith change replaces an old conversion (APT-REPORT-01: the
            // HUDs converted before BF43-FIX-10 kept static text the game cannot draw)
            if let Some(&(off, sz)) = idx.files.get(iso_rel) {
                let tmp_raw = std::env::temp_dir().join(format!(
                    "opfor_bc1_hud_raw_{}_{}.fbrb",
                    std::process::id(),
                    dst_mod.file_name().unwrap_or_default().to_string_lossy()
                ));
                let mut out_f = File::create(&tmp_raw).map_err(|e| e.to_string())?;
                copy_iso_range(&mut fp, off, sz, &mut out_f)?;
                drop(out_f);
                if let Some(parent) = dst_mod.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                let res = Command::new(&xenolith)
                    .args([
                        "port-fbrb",
                        "--game",
                        "bfbc1",
                        "--platform",
                        "x360",
                        &tmp_raw.display().to_string(),
                        &dst_mod.display().to_string(),
                    ])
                    .output()
                    .map_err(|e| format!("run xenolith port-fbrb on {iso_rel}: {e}"))?;
                let _ = fs::remove_file(&tmp_raw);
                if !res.status.success() {
                    return Err(format!(
                        "xenolith port-fbrb failed on {iso_rel}: {}",
                        String::from_utf8_lossy(&res.stderr)
                    ));
                }
                println!(
                    "[hud] Extracted & ported {iso_rel} -> {}",
                    dst_mod.display()
                );
            }
        }
    }

    // 1. Port BFBC1 build_overlay-00.fbrb to PC via xenolith
    let tmp_ported = std::env::temp_dir().join(format!(
        "opfor_bfbc1_overlay_pc_{}.fbrb",
        std::process::id()
    ));
    let out = Command::new(&xenolith)
        .args([
            "port-fbrb",
            "--game",
            "bfbc1",
            "--platform",
            "x360",
            &bfbc1_overlay_x360.display().to_string(),
            &tmp_ported.display().to_string(),
        ])
        .output()
        .map_err(|e| format!("run xenolith port-fbrb: {e}"))?;
    if !out.status.success() {
        let _ = fs::remove_file(&tmp_ported);
        return Err(format!(
            "xenolith port-fbrb failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    println!("[fonts] {}", String::from_utf8_lossy(&out.stdout).trim());

    // 2. Build modules/bfbc1/menu/shared/fonts_us-00.fbrb
    let (ver_bc2, bc2_entries) = read_fbrb(&bc2_pkg_fonts)?;
    let (_, bfbc1_entries) = read_fbrb(&tmp_ported)?;
    let _ = fs::remove_file(&tmp_ported);

    let bc2_count = bc2_entries.len();
    let mut merged_fonts = bc2_entries;
    let mut existing_lower: HashSet<String> = merged_fonts
        .iter()
        .map(|e| e.name.to_ascii_lowercase())
        .collect();
    let mut added_fonts = 0usize;
    let mut bfbc1_loc_bin: Option<Vec<u8>> = None;

    for e in bfbc1_entries {
        let low = e.name.to_ascii_lowercase();
        if low.ends_with("localization/bin/language_english_normal.bin") {
            bfbc1_loc_bin = Some(e.data);
            continue;
        }
        let clean = if low.starts_with("output/xenon/") {
            e.name["output/xenon/".len()..].to_owned()
        } else {
            e.name
        };
        let clow = clean.to_ascii_lowercase();
        if (clow.starts_with("fonts/us/")
            || clow == "fonts/us_fonts.dbx"
            || clow == "fonts/font_pattern.dbx"
            || clow == "fonts/font_pattern.res")
            && existing_lower.insert(clow)
        {
            merged_fonts.push(FbrbEntry::new(clean, e.type_name, e.data).with_flags(e.flags));
            added_fonts += 1;
        }
    }

    write_fbrb(&out_bfbc1_fonts, ver_bc2, &merged_fonts, true)?;
    println!(
        "[fonts] Wrote {} ({} entries: {} BC2 + {} BFBC1)",
        out_bfbc1_fonts.display(),
        merged_fonts.len(),
        bc2_count,
        added_fonts
    );

    // SETUP-G3: fold `bfbc1-fonts-merge` so BFBC1's `Fonts/us_fonts.dbx` keeps all 13 stock proxies
    // plus BFBC1's 4 proxies and `MemoryReportGroup`.
    let stock_startup = [
        bfbc2
            .join("Dist")
            .join("win32")
            .join("async")
            .join("startup-00.fbrb"),
        opfor
            .join("engine")
            .join("Dist")
            .join("win32")
            .join("async")
            .join("startup-00.fbrb"),
    ]
    .into_iter()
    .find(|p| p.is_file());
    if let Some(stock_st) = stock_startup {
        crate::bfbc1_fonts::merge_file(&stock_st, &out_bfbc1_fonts, &out_bfbc1_fonts)?;
        // Also build per-era modules/bfbc1/async/startup-00.fbrb so Fonts/us_fonts.dbx and
        // BFBC1 font descriptors mount before menu/shared/fonts_us-00.fbrb, and patch
        // BorderSize=3 on console *_meta.dbx partitions (stripping duplicate us_fonts from fonts_us).
        let base_startup = opfor.join("cache").join("startup-00.fbrb");
        let era_startup_out = opfor
            .join("modules")
            .join("bfbc1")
            .join("async")
            .join("startup-00.fbrb");
        if base_startup.is_file() {
            crate::bfbc1_fonts::build_era_startup_fonts(
                &base_startup,
                &stock_st,
                &out_bfbc1_fonts,
                &out_bfbc1_fonts,
                &era_startup_out,
            )?;
        }
        let stock_dist_fonts = [
            bfbc2.join("Dist").join("win32").join("menu").join("shared").join("fonts_us-00.fbrb"),
            opfor.join("engine").join("Dist").join("win32").join("menu").join("shared").join("fonts_us-00.fbrb"),
        ]
        .into_iter()
        .find(|p| p.is_file());
        if let Some(stock_df) = stock_dist_fonts {
            crate::bfbc1_fonts::fix_font_borders_file(&out_bfbc1_fonts, &stock_df, 3, true)?;
        }
    } else {
        println!(
            "[fonts] warning: stock Dist/win32/async/startup-00.fbrb not found; skipped bfbc1-fonts-merge"
        );
    }

    // 3. Additive merge of BFBC1 English localization strings into cache/overlay-00.fbrb
    let bfbc1_loc = bfbc1_loc_bin.ok_or("BFBC1 language_english_normal.bin not found")?;
    let (_, bfbc1_strings) = parse_loc_bin(&bfbc1_loc)?;
    let (ver_ov, mut ov_entries) = read_fbrb(&cache_overlay)?;
    let mut merged_count = 0usize;
    let mut total_count = 0usize;
    for e in &mut ov_entries {
        if e.name
            .eq_ignore_ascii_case("localization/bin/language_english_normal.bin")
        {
            let (tag, mut cur) = parse_loc_bin(&e.data)?;
            let before = cur.len();
            for (h, s) in &bfbc1_strings {
                cur.entry(*h).or_insert_with(|| s.clone());
            }
            merged_count = cur.len() - before;
            total_count = cur.len();
            e.data = build_loc_bin(&tag, &cur);
        }
    }
    write_fbrb(&cache_overlay, ver_ov, &ov_entries, false)?;
    println!(
        "[loc] Updated {}: +{merged_count} BFBC1 English strings (total {total_count})",
        cache_overlay.display()
    );

    // 4. Wire per-level BFBC1 SP loading music into loader-00.fbrb
    let mut swapped = 0usize;
    for lvl in BFBC1_SP_LEVELS {
        let ldir = opfor.join("modules").join("bfbc1").join("levels").join(lvl);
        let ui_fbrb = ldir.join("ui").join("singleplayer-00.fbrb");
        let loader_fbrb = ldir.join("loader-00.fbrb");
        if !(ui_fbrb.is_file() && loader_fbrb.is_file()) {
            continue;
        }
        let (_, ui_entries) = read_fbrb(&ui_fbrb)?;
        let Some(wave) = ui_entries
            .into_iter()
            .find(|e| e.type_name == "Wave" && e.name.to_ascii_lowercase().contains("loading"))
        else {
            continue;
        };
        let (ver_ld, mut ld_entries) = read_fbrb(&loader_fbrb)?;
        let mut did_swap = false;
        for e in &mut ld_entries {
            if e.type_name == "Wave" && e.name.to_ascii_lowercase().contains("loading_music") {
                e.data = wave.data.clone();
                did_swap = true;
            }
        }
        if did_swap {
            write_fbrb(&loader_fbrb, ver_ld, &ld_entries, true)?;
            swapped += 1;
            println!(
                "[loader] {lvl}: wired {} ({} B) -> loader-00.fbrb",
                wave.name,
                wave.data.len()
            );
        }
    }
    println!(
        "[loader] Updated {swapped}/{} BFBC1 SP loader-00.fbrb bundles",
        BFBC1_SP_LEVELS.len()
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Command 2: `bfbc1-movies`
// ---------------------------------------------------------------------------

pub fn cmd_bfbc1_movies(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let iso = flag_val(args, "--iso")
        .or_else(|| crate::datapath::bfbc1_iso(default_root))
        .ok_or("usage: opfor-cli bfbc1-movies --iso <bfbc1.iso> [--opfor <dir>]")?;
    let out_dir = opfor.join("modules").join("bfbc1").join("movies");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let mut fb15_hdr = [0u8; 72];
    fb15_hdr[..15].copy_from_slice(b"RES\x02BinkTexture");

    let idx = index_iso(&iso)?;
    let mut fp = File::open(&iso).map_err(|e| format!("open ISO: {e}"))?;
    let mut extracted = 0usize;

    for rel in BFBC1_CAMPAIGN_MOVIES {
        let Some(&(off, sz)) = idx.files.get(*rel) else {
            println!("[movies] MISSING on ISO: {rel}");
            continue;
        };
        let name = Path::new(rel).file_name().unwrap();
        let dest = out_dir.join(name);
        if dest.is_file() && fs::metadata(&dest).map(|m| m.len()).unwrap_or(0) == sz + 8 {
            println!(
                "[movies] SKIP (already up-to-date): {}",
                name.to_string_lossy()
            );
            extracted += 1;
            continue;
        }
        fp.seek(SeekFrom::Start(off)).map_err(|e| e.to_string())?;
        let mut hdr64 = [0u8; 64];
        fp.read_exact(&mut hdr64).map_err(|e| e.to_string())?;
        if &hdr64[..15] != b"RES\x02BinkTexture" {
            return Err(format!("unexpected header in {rel}"));
        }
        let mut peek = [0u8; 4];
        fp.read_exact(&mut peek).map_err(|e| e.to_string())?;
        if &peek != b"BIKi" && &peek != b"KB2i" {
            return Err(format!("expected BIKi after 64B header in {rel}"));
        }
        let mut out = File::create(&dest).map_err(|e| e.to_string())?;
        out.write_all(&fb15_hdr).map_err(|e| e.to_string())?;
        out.write_all(&peek).map_err(|e| e.to_string())?;
        copy_iso_range(&mut fp, off + 68, sz - 68, &mut out)?;
        println!(
            "[movies] Extracted + upgraded header (64B->72B): {} ({} KB)",
            name.to_string_lossy(),
            (sz + 8) / 1024
        );
        extracted += 1;
    }
    println!(
        "[movies] Done: {extracted}/{} movies ready in {}",
        BFBC1_CAMPAIGN_MOVIES.len(),
        out_dir.display()
    );
    wire_bfbc1_sp_loader_movies(&opfor)?;
    Ok(())
}

/// Replace the BFBC2 donor `BinkMemory` movie inside each BFBC1 SP level's `loader-00.fbrb`
/// with the raw `BIKi` stream from that mission's native BFBC1 movie (`modules/bfbc1/movies/*.res`).
pub fn wire_bfbc1_sp_loader_movies(opfor: &Path) -> Result<(), String> {
    let movies_dir = opfor.join("modules").join("bfbc1").join("movies");
    let mut updated = 0usize;
    for &(lv, movie_file) in BFBC1_SP_MOVIE_MAP {
        let movie_path = movies_dir.join(movie_file);
        let loader_path = opfor
            .join("modules")
            .join("bfbc1")
            .join("levels")
            .join(lv)
            .join("loader-00.fbrb");
        if !(movie_path.is_file() && loader_path.is_file()) {
            continue;
        }
        let movie_bytes =
            fs::read(&movie_path).map_err(|e| format!("read {}: {e}", movie_path.display()))?;
        if movie_bytes.len() <= 76 || &movie_bytes[..15] != b"RES\x02BinkTexture" {
            continue;
        }
        let raw_bink = &movie_bytes[72..];
        if &raw_bink[..4] != b"BIKi" && &raw_bink[..4] != b"KB2i" {
            continue;
        }
        let (ver, mut entries) = read_fbrb(&loader_path)?;
        let mut changed = false;
        for e in &mut entries {
            if e.type_name == "BinkMemory"
                && (e.data.len() != raw_bink.len() || e.data.get(..16) != raw_bink.get(..16))
            {
                e.data = raw_bink.to_vec();
                changed = true;
            }
        }
        if changed {
            write_fbrb(&loader_path, ver, &entries, true)?;
            updated += 1;
            println!(
                "[loader] {lv}: embedded native BFBC1 movie {movie_file} ({} KB) into loader-00.fbrb",
                raw_bink.len() / 1024
            );
        }
    }
    println!(
        "[loader] Native BFBC1 SP loading movies updated: {updated}/{}",
        BFBC1_SP_MOVIE_MAP.len()
    );
    Ok(())
}

fn extract_loading_screens_block(xml: &str) -> Option<String> {
    let start = xml.find("<array name=\"LoadingScreens\">")?;
    let rest = &xml[start..];
    let end_rel = rest.find("</array>")?;
    Some(rest[..end_rel + "</array>".len()].to_owned())
}

fn patch_mp_description_loading_screens(xml: &str, loading_screens_block: &str) -> String {
    let mut out = xml.to_owned();
    // Replace empty or existing LoadingScreens array with BFBC1's native LoadingScreens block
    if let Some(s) = out.find("<array name=\"LoadingScreens\"") {
        if let Some(rel_sc) = out[s..].find("/>")
            && out[s..s + rel_sc].find('>').is_none()
        {
            out.replace_range(s..s + rel_sc + 2, loading_screens_block);
        } else if let Some(rel_end) = out[s..].find("</array>") {
            out.replace_range(s..s + rel_end + "</array>".len(), loading_screens_block);
        }
    }
    // Clear donor LoadingMovie ref -> null so Frostbite displays LoadingScreens textures
    if let Some(end_idx) = out.find("\" name=\"LoadingMovie\"")
        && let Some(start_idx) = out[..end_idx].rfind("ref=\"")
    {
        out.replace_range(start_idx + 5..end_idx, "null");
    }
    out
}

/// Replace BFBC2's donor `MP01_CQ.res` BinkMovie in all 8 BFBC1 MP `loader-00.fbrb` bundles
/// with each map's native BFBC1 static loading textures (`MP*_b`, `MP*_m`, `MP*_map`, `MP*_map2`)
/// from `ui/multiplayer-00.fbrb`, and update `LoadingScreens` / clear `LoadingMovie` in
/// `cache/startup-00.fbrb` and each level's `level-00.fbrb` description DBX.
pub fn wire_bfbc1_mp_loader_screens(opfor: &Path) -> Result<(), String> {
    let startup_path = opfor.join("cache").join("startup-00.fbrb");

    let dbx_to_xml = crate::dbxio::to_xml;

    let mut startup_loaded = if startup_path.is_file() {
        Some(read_fbrb(&startup_path)?)
    } else {
        None
    };
    let mut startup_dirty = false;
    let mut updated_loaders = 0usize;

    for &lv in BFBC1_MP_LEVELS {
        let lv_dir = opfor.join("modules").join("bfbc1").join("levels").join(lv);
        let ui_path = lv_dir.join("ui").join("multiplayer-00.fbrb");
        let loader_path = lv_dir.join("loader-00.fbrb");
        if !(ui_path.is_file() && loader_path.is_file()) {
            continue;
        }
        let (_, ui_entries) = read_fbrb(&ui_path)?;
        let ui_prefix = format!("levels/{lv}/ui/");
        let desc_key = format!("levels/{lv}_description.dbx");

        // 1. Collect native BFBC1 loading screen textures + their .dbx descriptors from ui/multiplayer-00.fbrb
        let screen_entries: Vec<FbrbEntry> = ui_entries
            .iter()
            .filter(|e| {
                let nl = e.name.to_ascii_lowercase();
                nl.starts_with(&ui_prefix) && (e.type_name == "ITexture" || nl.ends_with(".dbx"))
            })
            .cloned()
            .collect();

        // Extract BFBC1's native <array name="LoadingScreens">...</array> block
        let screens_block = ui_entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(&desc_key))
            .and_then(|e| dbx_to_xml(&e.data).ok())
            .and_then(|xml| extract_loading_screens_block(&xml));

        // 2. Rebuild loader-00.fbrb: strip BFBC2 donor BinkMemory, keep native Wave + add BFBC1 screen textures
        let (lver, old_loader) = read_fbrb(&loader_path)?;
        let mut new_loader: Vec<FbrbEntry> = old_loader
            .into_iter()
            .filter(|e| {
                let nl = e.name.to_ascii_lowercase();
                e.type_name != "BinkMemory" && !nl.starts_with(&ui_prefix)
            })
            .collect();
        let added_screens = screen_entries.len();
        new_loader.extend(screen_entries);
        write_fbrb(&loader_path, lver, &new_loader, true)?;
        updated_loaders += 1;

        // 3. Patch LoadingScreens & clear LoadingMovie in cache/startup-00.fbrb + level-00.fbrb
        if let Some(ref block) = screens_block {
            if let Some((_, ref mut st_ents)) = startup_loaded {
                for e in st_ents.iter_mut() {
                    if e.name.eq_ignore_ascii_case(&desc_key) {
                        let xml = dbx_to_xml(&e.data)?;
                        let patched = patch_mp_description_loading_screens(&xml, block);
                        if patched != xml {
                            e.data = crate::dbxio::reimport(&patched, &e.data)?;
                            startup_dirty = true;
                        }
                    }
                }
            }
            let level_path = lv_dir.join("level-00.fbrb");
            if level_path.is_file() {
                let (lv_ver, mut lv_ents) = read_fbrb(&level_path)?;
                let mut lv_dirty = false;
                for e in &mut lv_ents {
                    if e.name.eq_ignore_ascii_case(&desc_key) {
                        let xml = dbx_to_xml(&e.data)?;
                        let patched = patch_mp_description_loading_screens(&xml, block);
                        if patched != xml {
                            e.data = crate::dbxio::reimport(&patched, &e.data)?;
                            lv_dirty = true;
                        }
                    }
                }
                if lv_dirty {
                    write_fbrb(&level_path, lv_ver, &lv_ents, true)?;
                }
            }
        }
        println!(
            "[loader] {lv}: native BFBC1 MP loader-00.fbrb ({added_screens} screen assets, 0 donor BinkMemory)"
        );
    }

    if startup_dirty && let Some((st_ver, st_ents)) = startup_loaded {
        write_fbrb(&startup_path, st_ver, &st_ents, true)?;
        println!(
            "[loader] Updated {} with BFBC1 MP LoadingScreens",
            startup_path.display()
        );
    }

    println!(
        "[loader] Native BFBC1 MP loading screens wired: {updated_loaders}/{}",
        BFBC1_MP_LEVELS.len()
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Command 4: `bfbc1-mainmenu` (Native BFBC1 mainmenu-00.fbrb + PC 3D Gunrack)
// ---------------------------------------------------------------------------

pub fn cmd_bfbc1_mainmenu(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let iso = flag_val(args, "--iso")
        .or_else(|| crate::datapath::bfbc1_iso(default_root))
        .ok_or(
            "usage: opfor-cli bfbc1-mainmenu --iso <bfbc1.iso> --bfbc2 <bfbc2_dir> [--opfor <dir>]",
        )?;
    let bfbc2 = flag_val(args, "--bfbc2").ok_or(
        "usage: opfor-cli bfbc1-mainmenu --iso <bfbc1.iso> --bfbc2 <bfbc2_dir> [--opfor <dir>]",
    )?;
    let xenolith = opfor.join("utility").join("xenolith.exe");
    if !xenolith.is_file() {
        return Err(format!("xenolith.exe not found at {}", xenolith.display()));
    }

    let idx = index_iso(&iso)?;
    let &(off, sz) = idx
        .files
        .get("dist/xenon/menu/main/mainmenu-00.fbrb")
        .ok_or("dist/xenon/menu/main/mainmenu-00.fbrb not found on BFBC1 ISO")?;

    let pid = std::process::id();
    let tmp_raw = std::env::temp_dir().join(format!("opfor_bc1_mm_raw_{pid}.fbrb"));
    let tmp_port = std::env::temp_dir().join(format!("opfor_bc1_mm_port_{pid}.fbrb"));

    {
        let mut fp = File::open(&iso).map_err(|e| format!("open ISO: {e}"))?;
        let mut out = File::create(&tmp_raw).map_err(|e| format!("create tmp: {e}"))?;
        copy_iso_range(&mut fp, off, sz, &mut out)?;
    }

    let out_port = Command::new(&xenolith)
        .args([
            "port-fbrb",
            "--game",
            "bfbc1",
            "--platform",
            "x360",
            &tmp_raw.display().to_string(),
            &tmp_port.display().to_string(),
        ])
        .output()
        .map_err(|e| format!("run xenolith port-fbrb: {e}"))?;
    if !out_port.status.success() {
        let _ = fs::remove_file(&tmp_raw);
        let _ = fs::remove_file(&tmp_port);
        return Err(format!(
            "xenolith port-fbrb mainmenu failed: {}",
            String::from_utf8_lossy(&out_port.stderr)
        ));
    }

    // The ported bundle without the console's loose Xenos shaders; the Gunrack scenes' shader databases are built
    // next, per scene, by `xenolith gunrack-shaders` (round SC1: each scene's own Dx9 / Dx10 / Dx11 databases for
    // exactly its meshes, translated from its Xbox database, replacing the copy of mp_012gr's whole-level ones).
    let (ver, entries) = read_fbrb(&tmp_port)?;
    let mut out_entries = Vec::with_capacity(entries.len());
    let mut stripped = 0usize;
    for e in entries {
        if matches!(
            e.type_name.as_str(),
            "XenonVertexShader" | "XenonPixelShader"
        ) {
            stripped += 1;
            continue;
        }
        out_entries.push(e);
    }
    write_fbrb(&tmp_port, ver, &out_entries, true)?;

    let dest = opfor
        .join("modules")
        .join("bfbc1")
        .join("menu")
        .join("main")
        .join("mainmenu-00.fbrb");
    if let Some(p) = dest.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let cache = opfor.join("work").join("shader_donors");
    let out_sh = Command::new(&xenolith)
        .args([
            "gunrack-shaders".to_owned(),
            tmp_raw.display().to_string(),
            tmp_port.display().to_string(),
            bfbc2.display().to_string(),
            cache.display().to_string(),
            dest.display().to_string(),
        ])
        .output()
        .map_err(|e| format!("run xenolith gunrack-shaders: {e}"))?;
    let _ = fs::remove_file(&tmp_raw);
    let _ = fs::remove_file(&tmp_port);
    if !out_sh.status.success() {
        return Err(format!(
            "xenolith gunrack-shaders failed: {}",
            String::from_utf8_lossy(&out_sh.stderr)
        ));
    }
    let log = String::from_utf8_lossy(&out_sh.stdout);
    let kept = log.lines().filter(|l| l.contains("kept on donor")).count();
    // XBM9: convert BFBC1 MenuConfigAsset / HudConfigAsset in place.
    let x9 = crate::xbm9::convert_bundle_file("bfbc1", &dest, &dest, false)?;
    println!(
        "[mainmenu] Wrote {} ({} entries before the Gunrack databases, stripped {stripped} Xenon shaders; Gunrack: {} lines, {kept} entries kept on donor; XBM9: {} menu configs)",
        dest.display(),
        out_entries.len(),
        log.lines().count(),
        x9.menu_configs_converted,
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Command 3: `bfbc1-navmeshes`
// ---------------------------------------------------------------------------

pub fn cmd_bfbc1_navmeshes(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let force = args.iter().any(|a| a == "--force");
    let iso = flag_val(args, "--iso")
        .or_else(|| crate::datapath::bfbc1_iso(default_root))
        .ok_or("usage: opfor-cli bfbc1-navmeshes --iso <bfbc1.iso> [--opfor <dir>]")?;
    let xenolith = opfor.join("utility").join("xenolith.exe");
    let out_base = opfor.join("modules").join("bfbc1");

    let idx = index_iso(&iso)?;
    let hpd_rels: Vec<(String, u64, u64)> = idx
        .files
        .iter()
        .filter(|(k, _)| k.starts_with("output/xenon/ai/") && k.ends_with(".hpd"))
        .map(|(k, &(off, sz))| (k.clone(), off, sz))
        .collect();
    println!("[hpd] Found {} BFBC1 navmesh files on ISO", hpd_rels.len());

    let mut fp = File::open(&iso).map_err(|e| format!("open ISO: {e}"))?;
    let mut converted = 0usize;
    let tmp_in = std::env::temp_dir().join(format!("opfor_hpd_in_{}.hpd", std::process::id()));

    for (rel, off, sz) in &hpd_rels {
        let sub = &rel["output/xenon/".len()..];
        let dest = out_base.join(sub.replace('/', "\\"));
        if !force
            && dest.is_file()
            && let Ok(mut f) = File::open(&dest)
        {
            let mut magic = [0u8; 12];
            if f.read_exact(&mut magic).is_ok() && &magic == b"Kynogon HPD\0" {
                println!("  {sub}: SKIP (already HPD v2)");
                converted += 1;
                continue;
            }
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        {
            let mut out = File::create(&tmp_in).map_err(|e| e.to_string())?;
            copy_iso_range(&mut fp, *off, *sz, &mut out)?;
        }
        let out = Command::new(&xenolith)
            .args([
                "upgrade-hpd",
                &tmp_in.display().to_string(),
                &dest.display().to_string(),
            ])
            .output()
            .map_err(|e| format!("run xenolith upgrade-hpd: {e}"))?;
        let _ = fs::remove_file(&tmp_in);
        if !out.status.success() {
            return Err(format!(
                "xenolith upgrade-hpd failed on {sub}: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        println!("  {sub}: {}", String::from_utf8_lossy(&out.stdout).trim());
        converted += 1;
    }
    println!(
        "[hpd] Done: {converted}/{} BFBC1 navmeshes upgraded to HPD v2.",
        hpd_rels.len()
    );

    // Bridge every BFBC1 level (SP and MP) that has a converted HPD: replace legacy 8-byte FB 1.0
    // `PathDataDefinition.res` with Frostbite 1.5 `Levels/<lvl>/Precomputed/{Infantry,Vehicle}/SectorOffsets.dbx`
    // (`GameSharedResources.PathdataSectorOffsets`) so `0x00F20A33` opens `/PathData.hpd` (SETUP-G3).
    let tmp_dbx =
        std::env::temp_dir().join(format!("opfor_sector_offsets_{}.dbx", std::process::id()));
    let hpd_levels = bfbc1_levels_with_hpd(&out_base);
    let mut patched_levels = 0usize;
    for target in &hpd_levels {
        let lvl = &target.level;
        let level_fbrb = &target.level_fbrb;
        let layers_to_add = &target.layers;
        let (ver, mut entries) = read_fbrb(level_fbrb)?;
        let before = entries.len();
        entries.retain(|e| {
            e.type_name != "PathDataDefinition"
                && !e.name.to_ascii_lowercase().ends_with("/sectoroffsets.dbx")
        });
        let removed = before - entries.len();

        for (layer, hpd_path) in layers_to_add {
            let (xoff, zoff) = compute_hpd_sector_offsets(hpd_path).unwrap_or((0, 0));
            let xoff_s = xoff.to_string();
            let zoff_s = zoff.to_string();
            let out = Command::new(&xenolith)
                .args([
                    "make-sector-offsets",
                    lvl.as_str(),
                    *layer,
                    &xoff_s,
                    &zoff_s,
                    &tmp_dbx.display().to_string(),
                ])
                .output()
                .map_err(|e| format!("run xenolith make-sector-offsets: {e}"))?;
            if !out.status.success() {
                let _ = fs::remove_file(&tmp_dbx);
                return Err(format!(
                    "xenolith make-sector-offsets failed for {lvl}/{layer}: {}",
                    String::from_utf8_lossy(&out.stderr)
                ));
            }
            let dbx_data = fs::read(&tmp_dbx).map_err(|e| format!("read tmp dbx: {e}"))?;
            let _ = fs::remove_file(&tmp_dbx);
            let entry_path = format!("Levels/{lvl}/Precomputed/{layer}/SectorOffsets.dbx");
            entries.push(FbrbEntry::new(entry_path, "<non-resource>", dbx_data));
            println!("  [sectoroffsets] {lvl}/{layer}: XOffset={xoff}, ZOffset={zoff}");
        }
        write_fbrb(level_fbrb, ver, &entries, true)?;
        patched_levels += 1;
        println!(
            "[hpd] {lvl}/level-00.fbrb: removed {removed} legacy PathDataDefinition, injected {} SectorOffsets.dbx",
            layers_to_add.len()
        );
    }
    println!(
        "[hpd] Patched {patched_levels}/{} BFBC1 level-00.fbrb bundles with PathdataSectorOffsets.",
        hpd_levels.len()
    );
    Ok(())
}

struct HpdLevelTarget {
    level: String,
    level_fbrb: PathBuf,
    layers: Vec<(&'static str, PathBuf)>,
}

/// Discover every installed BFBC1 level (SP and MP) that has both `levels/<lvl>/level-00.fbrb`
/// and at least one converted HPD under `ai/levels/<lvl>/{infantry,vehicle}/pathdata.hpd`.
fn bfbc1_levels_with_hpd(out_base: &Path) -> Vec<HpdLevelTarget> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut candidates: Vec<String> = Vec::new();
    for &lvl in BFBC1_SP_LEVELS.iter().chain(BFBC1_MP_LEVELS.iter()) {
        if seen.insert(lvl.to_ascii_lowercase()) {
            candidates.push(lvl.to_owned());
        }
    }
    if let Ok(rd) = fs::read_dir(out_base.join("levels")) {
        let mut extra: Vec<String> = rd
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
            .filter(|n| seen.insert(n.clone()))
            .collect();
        extra.sort();
        candidates.extend(extra);
    }

    let mut out = Vec::new();
    for lvl in candidates {
        let level_fbrb = out_base.join("levels").join(&lvl).join("level-00.fbrb");
        if !level_fbrb.is_file() {
            continue;
        }
        let mut layers: Vec<(&'static str, PathBuf)> = Vec::new();
        for layer in ["Infantry", "Vehicle"] {
            let hpd = out_base
                .join("ai")
                .join("levels")
                .join(&lvl)
                .join(layer.to_ascii_lowercase())
                .join("pathdata.hpd");
            if hpd.is_file() {
                layers.push((layer, hpd));
            }
        }
        if !layers.is_empty() {
            out.push(HpdLevelTarget {
                level: lvl,
                level_fbrb,
                layers,
            });
        }
    }
    out
}

/// Computes `(XOffset, ZOffset)` on Frostbite's 100 m sector grid from a Kynogon HPD v2 file's
/// sector AABBs, ignoring sentinel/non-finite bounds (`|v| > 1e5`).
fn compute_hpd_sector_offsets(hpd_path: &Path) -> Result<(i32, i32), String> {
    let data = fs::read(hpd_path).map_err(|e| format!("read {}: {e}", hpd_path.display()))?;
    if data.len() < 0x9C || !data.starts_with(b"Kynogon HPD\0") {
        return Err(format!("not an HPD v2 file: {}", hpd_path.display()));
    }
    let cnt = u32::from_le_bytes(data[0x14..0x18].try_into().unwrap()) as usize;
    let mut min_x = i32::MAX;
    let mut min_z = i32::MAX;
    for i in 0..cnt {
        let ep = 0x9C + i * 48;
        if ep + 28 > data.len() {
            break;
        }
        let mut b = [0.0f32; 6];
        for (k, slot) in b.iter_mut().enumerate() {
            let o = ep + 4 + k * 4;
            *slot = f32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        }
        if b.iter().any(|v| !v.is_finite() || v.abs() > 1e5) {
            continue;
        }
        let gx = ((b[0] + b[1]) / 200.0).floor() as i32;
        let gz = ((b[4] + b[5]) / 200.0).floor() as i32;
        if gx < min_x {
            min_x = gx;
        }
        if gz < min_z {
            min_z = gz;
        }
    }
    if min_x == i32::MAX || min_z == i32::MAX {
        Ok((0, 0))
    } else {
        Ok((min_x, min_z))
    }
}

// ---------------------------------------------------------------------------
// Command 5: `bfbc1-cutscenes` (`XBM6-CUT`)
// ---------------------------------------------------------------------------

/// Pure-Rust RFC 1321 MD5 returning 32 lowercase hex characters.
/// Matches Frostbite 1.5 `0x0062D8B0` (`async/<level>/cutscene/c_<md5("cutscene_" + lower_name)>`).
pub fn md5_hex(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];

    let mut msg = input.to_vec();
    let bit_len = (input.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    let mut a0: u32 = 0x6745_2301;
    let mut b0: u32 = 0xefcd_ab89;
    let mut c0: u32 = 0x98ba_dcfe;
    let mut d0: u32 = 0x1032_5476;

    for chunk in msg.as_chunks::<64>().0 {
        let mut m = [0u32; 16];
        for (i, slot) in m.iter_mut().enumerate() {
            *slot = u32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | ((!b) & d), i),
                16..=31 => ((d & b) | ((!d) & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | (!d)), (7 * i) % 16),
            };
            let temp = d;
            d = c;
            c = b;
            let sum = a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]);
            b = b.wrapping_add(sum.rotate_left(S[i]));
            a = temp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }

    let mut digest = [0u8; 16];
    digest[0..4].copy_from_slice(&a0.to_le_bytes());
    digest[4..8].copy_from_slice(&b0.to_le_bytes());
    digest[8..12].copy_from_slice(&c0.to_le_bytes());
    digest[12..16].copy_from_slice(&d0.to_le_bytes());

    let mut out = String::with_capacity(32);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Compute DICE's PC async cutscene bundle path (`STRM-ASYNC-1`, `0x0062D980`) for a BFBC1
/// Xbox cutscene bundle stem (e.g. `"sp_01_cutscene1"` ->
/// `"async/levels/sp_01_greenacres/cutscene/c_<md5>-00.fbrb"`).
#[must_use]
pub fn bfbc1_cutscene_pc_rel_path(xbox_stem: &str) -> Option<String> {
    let lower = xbox_stem.trim().to_ascii_lowercase();
    let stem = lower.strip_suffix("-00.fbrb").unwrap_or(&lower);
    let level = BFBC1_SP_PREFIX_MAP
        .iter()
        .find(|(prefix, _)| stem.starts_with(prefix))
        .map(|(_, lvl)| *lvl)?;
    let hash_input = format!("cutscene_{stem}");
    let digest = md5_hex(hash_input.as_bytes());
    Some(format!("async/levels/{level}/cutscene/c_{digest}-00.fbrb"))
}

/// Stage all 85 BFBC1 Xbox cutscene async bundles under DICE's PC `async/levels/<sp>/cutscene/c_<md5>-00.fbrb`
/// names (`XBM6-CUT`), converting each bundle through `xenolith port-fbrb --bfbc1`.
pub fn cmd_bfbc1_cutscenes(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let force = args.iter().any(|a| a == "--force");
    let source_dir = flag_val(args, "--source");
    let iso = flag_val(args, "--iso").or_else(|| crate::datapath::bfbc1_iso(default_root));
    let xenolith = flag_val(args, "--xenolith")
        .unwrap_or_else(|| opfor.join("utility").join("xenolith.exe"));
    if !xenolith.is_file() {
        return Err(format!("xenolith.exe not found at {}", xenolith.display()));
    }

    let bc1_root = opfor.join("modules").join("bfbc1");
    let mut manifest_rows = Vec::new();
    let mut converted = 0usize;
    let mut skipped = 0usize;

    let mut jobs: Vec<(String, PathBuf, bool)> = Vec::new();
    let tmp_dir = std::env::temp_dir().join(format!("opfor_bc1_cut_{}", std::process::id()));

    if let Some(src) = source_dir {
        let entries = fs::read_dir(&src).map_err(|e| format!("read {}: {e}", src.display()))?;
        for ent in entries.flatten() {
            let p = ent.path();
            if p.is_file() {
                let name = ent.file_name().to_string_lossy().to_ascii_lowercase();
                if let Some(stem) = name.strip_suffix("-00.fbrb") {
                    jobs.push((stem.to_string(), p, false));
                }
            }
        }
    } else if let Some(iso_path) = iso {
        fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
        let idx = index_iso(&iso_path)?;
        let mut fp = File::open(&iso_path).map_err(|e| format!("open ISO: {e}"))?;
        for (rel, &(off, sz)) in &idx.files {
            if rel.starts_with("dist/xenon/async/cutscene/") && rel.ends_with("-00.fbrb") {
                let file_name = Path::new(rel).file_name().unwrap().to_string_lossy();
                let stem = file_name
                    .strip_suffix("-00.fbrb")
                    .unwrap_or(&file_name)
                    .to_string();
                let tmp_in = tmp_dir.join(file_name.as_ref());
                let mut out = File::create(&tmp_in).map_err(|e| e.to_string())?;
                copy_iso_range(&mut fp, off, sz, &mut out)?;
                jobs.push((stem, tmp_in, true));
            }
        }
    } else {
        return Err(
            "usage: opfor-cli bfbc1-cutscenes (--source <xenon/async/cutscene> | --iso <bfbc1.iso>) [--opfor <dir>] [--force]"
                .to_string(),
        );
    }

    jobs.sort_by(|a, b| a.0.cmp(&b.0));
    if jobs.is_empty() {
        return Err("no BFBC1 cutscene bundles found in source".to_string());
    }

    for (stem, in_path, is_tmp) in &jobs {
        let Some(pc_rel) = bfbc1_cutscene_pc_rel_path(stem) else {
            if *is_tmp {
                let _ = fs::remove_file(in_path);
            }
            continue;
        };
        let dest = bc1_root.join(pc_rel.replace('/', "\\"));
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        if !force && dest.is_file() && fs::metadata(&dest).map(|m| m.len()).unwrap_or(0) > 0 {
            let sz = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
            manifest_rows.push(format!("{stem}\t{pc_rel}\t{sz}"));
            skipped += 1;
            if *is_tmp {
                let _ = fs::remove_file(in_path);
            }
            continue;
        }
        let out = Command::new(&xenolith)
            .args([
                "port-fbrb",
                "--game",
                "bfbc1",
                "--platform",
                "x360",
                &in_path.display().to_string(),
                &dest.display().to_string(),
            ])
            .output()
            .map_err(|e| format!("run xenolith port-fbrb on {stem}: {e}"))?;
        if *is_tmp {
            let _ = fs::remove_file(in_path);
        }
        if !out.status.success() {
            return Err(format!(
                "xenolith port-fbrb failed for cutscene {stem}: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let sz = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
        manifest_rows.push(format!("{stem}\t{pc_rel}\t{sz}"));
        converted += 1;
    }

    let _ = fs::remove_dir_all(&tmp_dir);
    let manifest_path = bc1_root.join("async").join("cutscenes.tsv");
    if let Some(parent) = manifest_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut body = String::from("# xbox_stem\tpc_rel_path\tsize_bytes\n");
    for row in &manifest_rows {
        body.push_str(row);
        body.push('\n');
    }
    fs::write(&manifest_path, body).map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
    println!(
        "[bfbc1-cutscenes] Done: {converted} converted, {skipped} up-to-date ({} total) -> {}",
        manifest_rows.len(),
        manifest_path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_hex_matches_rfc1321_and_cutscene_path() {
        assert_eq!(md5_hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        let rel = bfbc1_cutscene_pc_rel_path("SP_01_Cutscene1-00.fbrb").unwrap();
        assert!(rel.starts_with("async/levels/sp_01_greenacres/cutscene/c_"));
        assert!(rel.ends_with("-00.fbrb"));
        assert_eq!(rel.len(), "async/levels/sp_01_greenacres/cutscene/c_".len() + 32 + 8);
        assert!(bfbc1_cutscene_pc_rel_path("unknown_bundle").is_none());
    }

    #[test]
    fn bfbc1_levels_with_hpd_discovers_sp_and_mp_levels() {
        let root = std::env::temp_dir().join(format!("opfor_g3_hpd_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (lvl, layers) in [
            ("sp_01_greenacres", &["infantry", "vehicle"][..]),
            ("mp_ignition_day1", &["infantry"][..]),
            ("mp_beachhead_day1", &[][..]),
        ] {
            let lv_dir = root.join("levels").join(lvl);
            fs::create_dir_all(&lv_dir).unwrap();
            fs::write(lv_dir.join("level-00.fbrb"), b"stub").unwrap();
            for l in layers {
                let hpd_dir = root.join("ai").join("levels").join(lvl).join(l);
                fs::create_dir_all(&hpd_dir).unwrap();
                fs::write(hpd_dir.join("pathdata.hpd"), b"stub").unwrap();
            }
        }
        let got = bfbc1_levels_with_hpd(&root);
        let summary: Vec<(String, Vec<&str>)> = got
            .into_iter()
            .map(|t| (t.level, t.layers.into_iter().map(|(n, _)| n).collect()))
            .collect();
        assert_eq!(
            summary,
            vec![
                ("sp_01_greenacres".to_string(), vec!["Infantry", "Vehicle"]),
                ("mp_ignition_day1".to_string(), vec!["Infantry"]),
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }
}
