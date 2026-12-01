//! `LOC1` — BF1943 localisation merge (`LANGUAGE_ENGLISH_NORMAL.BIN`).
//!
//! Extracts BF1943's `Localization/bin/language_english_normal.bin` from BF1943's Xbox 360
//! `build_overlay-00.fbrb` (supporting both Xbox big-endian `0x00900300` and PC little-endian
//! `0x00039000` tables), scans BF1943's menu movies for `ID_*` localization keys, and
//! additively merges every missing BF1943 string into `cache/overlay-00.fbrb`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::bfbc1::{FbrbEntry, build_loc_bin, flag_val, read_fbrb, write_fbrb};

/// Frostbite localization table: `(tag_bytes, hash -> utf8/latin1 bytes)`.
pub type LocTable = (Vec<u8>, BTreeMap<u32, Vec<u8>>);

/// Parse a Frostbite `LANGUAGE_*_NORMAL.BIN` in either PC little-endian (`0x0003_9000`)
/// or Xbox 360 big-endian (`0x0090_0300`) byte order.
pub fn parse_loc_bin_any_endian(b: &[u8]) -> Result<LocTable, String> {
    if b.len() < 20 {
        return Err("localization binary too small".into());
    }
    let magic_le = u32::from_le_bytes(b[0..4].try_into().unwrap());
    let big_endian = match magic_le {
        0x0003_9000 => false,
        0x0090_0300 => true,
        other => return Err(format!("unexpected localization magic {other:#010x}")),
    };
    let read_u32 = |off: usize| -> u32 {
        let arr: [u8; 4] = b[off..off + 4].try_into().unwrap();
        if big_endian {
            u32::from_be_bytes(arr)
        } else {
            u32::from_le_bytes(arr)
        }
    };

    let count = read_u32(8) as usize;
    let table_off = read_u32(12) as usize;
    let str_off = read_u32(16) as usize;
    let base = 8usize;
    if base + table_off > b.len() || base + str_off > b.len() {
        return Err("localization binary header offsets out of bounds".into());
    }
    let tag = b[20..base + table_off].to_vec();

    let mut entries = BTreeMap::new();
    for i in 0..count {
        let pos = base + table_off + i * 8;
        if pos + 8 > b.len() {
            break;
        }
        let h = read_u32(pos);
        let off = read_u32(pos + 4) as usize;
        let s_start = base + str_off + off;
        if s_start >= b.len() {
            continue;
        }
        let s_end = b[s_start..]
            .iter()
            .position(|&c| c == 0)
            .map(|n| s_start + n)
            .unwrap_or(b.len());
        entries.insert(h, b[s_start..s_end].to_vec());
    }
    Ok((tag, entries))
}

/// Frostbite UI localization key hash (`h = 0xFFFF_FFFF; h = h * 33 + b`, verified against
/// `SPLASH_COPYRIGHT` -> `0x5071CD62` in BFBC2 `language_english_normal.bin`).
#[must_use]
pub fn loc_key_hash(key: &str) -> u32 {
    let mut h: u32 = 0xFFFF_FFFF;
    for &b in key.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(u32::from(b));
    }
    h
}

/// Fallback English strings for console splash/menu keys absent from stock PC `overlay-00.fbrb`
/// and Xbox `build_overlay-00.fbrb` (`XBM-POLISH`).
const CONSOLE_FALLBACK_STRINGS: &[(&str, &str)] = &[
    ("SPLASH_PRESSTART", "PRESS START"),
    ("MENU_TITLE_ACHIEVE", "ACHIEVEMENTS"),
    ("MENU_TITLE_ARCADE", "XBOX LIVE ARCADE"),
];

/// Extract ASCII `ID_*` localization keys referenced by a `SwfMovie` `.res` blob.
#[must_use]
pub fn scan_movie_id_keys(res_bytes: &[u8]) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut i = 0usize;
    while i + 4 < res_bytes.len() {
        if &res_bytes[i..i + 3] == b"ID_" {
            let start = i;
            i += 3;
            while i < res_bytes.len()
                && (res_bytes[i].is_ascii_alphanumeric() || res_bytes[i] == b'_')
            {
                i += 1;
            }
            if i - start >= 5
                && let Ok(s) = std::str::from_utf8(&res_bytes[start..i])
            {
                keys.insert(s.to_string());
            }
        } else {
            i += 1;
        }
    }
    keys
}

/// Report from `merge_bf1943_loc`.
#[derive(Debug, Default, Clone)]
pub struct LocMergeReport {
    pub bf1943_strings: usize,
    pub added_strings: usize,
    pub total_strings: usize,
    pub movie_keys_scanned: usize,
    pub movie_keys_resolved: usize,
}

/// Additively merge BF1943's English localization table from `bf1943_overlay`
/// (`build_overlay-00.fbrb`) into `cache_overlay` (`cache/overlay-00.fbrb`).
pub fn merge_bf1943_loc(
    bf1943_overlay: &Path,
    cache_overlay: &Path,
    movies_bundle: Option<&Path>,
) -> Result<LocMergeReport, String> {
    let (_, src_entries) = read_fbrb(bf1943_overlay)?;
    let loc_entry = src_entries
        .iter()
        .find(|e| {
            e.name
                .to_ascii_lowercase()
                .ends_with("localization/bin/language_english_normal.bin")
        })
        .ok_or_else(|| {
            format!(
                "language_english_normal.bin not found in {}",
                bf1943_overlay.display()
            )
        })?;

    let (_, bf43_strings) = parse_loc_bin_any_endian(&loc_entry.data)?;
    let (ver_ov, mut ov_entries) = read_fbrb(cache_overlay)?;
    let mut report = LocMergeReport {
        bf1943_strings: bf43_strings.len(),
        ..Default::default()
    };

    let mut merged_table: Option<BTreeMap<u32, Vec<u8>>> = None;
    for e in &mut ov_entries {
        if e.name
            .eq_ignore_ascii_case("localization/bin/language_english_normal.bin")
        {
            let (tag, mut cur) = parse_loc_bin_any_endian(&e.data)?;
            let before = cur.len();
            for (h, s) in &bf43_strings {
                cur.entry(*h).or_insert_with(|| s.clone());
            }
            for &(k, v) in CONSOLE_FALLBACK_STRINGS {
                cur.entry(loc_key_hash(k))
                    .or_insert_with(|| v.as_bytes().to_vec());
            }
            report.added_strings = cur.len() - before;
            report.total_strings = cur.len();
            e.data = build_loc_bin(&tag, &cur);
            merged_table = Some(cur);
            break;
        }
    }

    let Some(table) = merged_table else {
        return Err(format!(
            "localization/bin/language_english_normal.bin not found in {}",
            cache_overlay.display()
        ));
    };

    write_fbrb(cache_overlay, ver_ov, &ov_entries, false)?;

    if let Some(mb) = movies_bundle
        && mb.is_file()
    {
        let (_, m_entries): (u32, Vec<FbrbEntry>) = read_fbrb(mb)?;
        let mut all_keys = BTreeSet::new();
        for e in &m_entries {
            if e.type_name == "SwfMovie" {
                all_keys.extend(scan_movie_id_keys(&e.data));
            }
        }
        report.movie_keys_scanned = all_keys.len();
        report.movie_keys_resolved = all_keys
            .iter()
            .filter(|k| table.contains_key(&loc_key_hash(k)))
            .count();
    }

    Ok(report)
}

/// `opfor-cli bf1943-loc-merge --in <build_overlay-00.fbrb> --overlay <cache/overlay-00.fbrb> [--movies <mainmenu.fbrb>]`
pub fn cmd_bf1943_loc_merge(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli bf1943-loc-merge --in <build_overlay-00.fbrb> --overlay <cache/overlay-00.fbrb> [--movies <mainmenu.fbrb>]";
    let src = flag_val(args, "--in").ok_or(usage)?;
    let ov = flag_val(args, "--overlay").ok_or(usage)?;
    let movies = flag_val(args, "--movies");
    let r = merge_bf1943_loc(&src, &ov, movies.as_deref())?;
    println!(
        "[loc1] Merged {}: +{} BF1943 English strings (source={}, total={}; movie keys resolved={}/{})",
        ov.display(),
        r.added_strings,
        r.bf1943_strings,
        r.total_strings,
        r.movie_keys_resolved,
        r.movie_keys_scanned
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_le_and_be_localization_tables() {
        let mut map = BTreeMap::new();
        map.insert(loc_key_hash("ID_BF1943_PLAY"), b"PLAY".to_vec());
        map.insert(loc_key_hash("ID_BF1943_QUIT"), b"QUIT".to_vec());
        let le = build_loc_bin(b"EN\0\0", &map);
        let (tag_le, parsed_le) = parse_loc_bin_any_endian(&le).unwrap();
        assert_eq!(tag_le, b"EN\0\0");
        assert_eq!(parsed_le, map);

        // Construct an equivalent big-endian table
        let mut be = le.clone();
        for chunk in [0usize, 4, 8, 12, 16] {
            let v = u32::from_le_bytes(be[chunk..chunk + 4].try_into().unwrap());
            be[chunk..chunk + 4].copy_from_slice(&v.to_be_bytes());
        }
        let table_off = 8 + 12 + 4;
        for i in 0..map.len() * 2 {
            let p = table_off + i * 4;
            let v = u32::from_le_bytes(be[p..p + 4].try_into().unwrap());
            be[p..p + 4].copy_from_slice(&v.to_be_bytes());
        }
        let (_, parsed_be) = parse_loc_bin_any_endian(&be).unwrap();
        assert_eq!(parsed_be, map);
    }

    #[test]
    fn scans_id_keys_from_movie_bytes() {
        let blob = b"\x00ID_MAIN_PLAY\x00foo\x00ID_MAIN_OPTIONS\x00ID_\x00";
        let keys = scan_movie_id_keys(blob);
        assert!(keys.contains("ID_MAIN_PLAY"));
        assert!(keys.contains("ID_MAIN_OPTIONS"));
        assert_eq!(keys.len(), 2);
    }
}
