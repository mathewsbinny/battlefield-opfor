//! BF1943's US fonts as a Package-only overlay for BFBC2 PC (`modules/bf1943/menu/shared/fonts_us-00.fbrb`).
//!
//! BF1943's own `dist/xenon/menu/shared/fonts_us-00.fbrb` holds font descriptors only: 19 `.dbx`
//! entries, no texture, plus its `fonts/us_fonts.dbx` collection and `localization/us_loc.dbx`. Its
//! font textures (`*_texture.res`) and the missing `*_meta.dbx` / `*_texture.dbx` live in
//! `dist/xenon/build_overlay-00.fbrb` under `Output/xenon/Fonts/us/`. Copied as it was, the bundle
//! mounted fonts without textures and replaced the stock `Fonts/us_fonts.dbx`, and the game
//! overflowed its stack.
//!
//! The overlay built here:
//! - starts from the stock `Package/menu/shared/fonts_us-00.fbrb` (the router serves this file in
//!   place of it for BF1943, so every stock Package entry is kept, byte for byte);
//! - adds each BF1943 font `F` complete: `Fonts/us/F.dbx`, `F_meta.dbx`, `F_texture.dbx` and the
//!   `F_texture.res` texture (Xbox 360 `XenonTexture` converted to PC `ITexture`), plus
//!   `Fonts/font_pattern` when a font refers to it;
//! - never carries a font collection (`*_fonts.dbx`) or localization entry, so the stock
//!   `Fonts/us_fonts.dbx` (Dist `async/startup-00.fbrb`) and `Localization/us_loc.dbx` stay in force.
//!
//! The Dist copy of `menu/shared/fonts_us-00.fbrb` passes through to stock (router,
//! `is_era_isolated_dist_rel`); this file is only ever mounted as the Package overlay.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};

const BUILD_OVERLAY_PREFIX: &str = "output/xenon/";
const FONT_DIR: &str = "fonts/us/";
const PATTERN: &str = "fonts/font_pattern";

/// What [`build_overlay`] added.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FontsReport {
    pub stock_entries: usize,
    pub fonts: Vec<String>,
    pub textures: usize,
    pub dropped: Vec<String>,
}

/// The overlay's entries and what was added.
pub type Overlay = (Vec<FbrbEntry>, FontsReport);

/// Xbox 360 `XenonTexture` -> PC `ITexture`.
pub type TextureConvert = dyn Fn(&[u8]) -> Result<Vec<u8>, String>;

fn lower(s: &str) -> String {
    s.to_ascii_lowercase()
}

/// A BF1943 entry under its PC name: `Output/xenon/Fonts/...` loses its build-overlay prefix.
fn pc_name(name: &str) -> String {
    let l = lower(name);
    if l.starts_with(BUILD_OVERLAY_PREFIX) {
        name[BUILD_OVERLAY_PREFIX.len()..].to_string()
    } else {
        name.to_string()
    }
}

/// A font descriptor: `fonts/us/<F>.dbx` that is not a `_meta` / `_texture` part.
fn font_stem(lname: &str) -> Option<&str> {
    let stem = lname.strip_prefix(FONT_DIR)?.strip_suffix(".dbx")?;
    (!stem.contains('/') && !stem.ends_with("_meta") && !stem.ends_with("_texture")).then_some(stem)
}

fn contains_ci(hay: &[u8], needle: &str) -> bool {
    let n = needle.as_bytes();
    hay.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

/// Build the overlay from the stock Package bundle's entries, BF1943's `fonts_us-00` entries and its
/// `build_overlay-00` entries. `convert` turns an Xbox 360 `XenonTexture` into a PC `ITexture`.
pub fn build_overlay(
    stock_package: &[FbrbEntry],
    bf_fonts: &[FbrbEntry],
    bf_build_overlay: &[FbrbEntry],
    convert: &TextureConvert,
) -> Result<Overlay, String> {
    let mut report = FontsReport {
        stock_entries: stock_package.len(),
        ..FontsReport::default()
    };
    // BF1943's parts by PC name; the shipping fonts bundle wins over the build overlay
    let mut parts: HashMap<String, FbrbEntry> = HashMap::new();
    for e in bf_build_overlay.iter().chain(bf_fonts) {
        let name = pc_name(&e.name);
        let l = lower(&name);
        if !(l.starts_with(FONT_DIR) || l.starts_with(PATTERN)) {
            continue;
        }
        parts.insert(
            l,
            FbrbEntry {
                name,
                ext: e.ext.clone(),
                flags: e.flags,
                data: e.data.clone(),
            },
        );
    }
    for e in bf_fonts {
        let l = lower(&e.name);
        if !l.starts_with(FONT_DIR) {
            report.dropped.push(e.name.clone());
        }
    }

    let mut stems: Vec<String> = parts
        .keys()
        .filter_map(|k| font_stem(k).map(str::to_string))
        .collect();
    stems.sort();
    stems.dedup();
    if stems.is_empty() {
        return Err("no BF1943 font descriptors (fonts/us/<font>.dbx) found".into());
    }

    let mut added: BTreeMap<String, FbrbEntry> = BTreeMap::new();
    let mut textures = 0usize;
    let mut take = |key: &str, added: &mut BTreeMap<String, FbrbEntry>| -> Result<(), String> {
        let e = parts
            .get(key)
            .ok_or_else(|| format!("BF1943 font part {key} is missing"))?;
        let mut e = e.clone();
        if e.ext == "XenonTexture" {
            e.data = convert(&e.data).map_err(|m| format!("{key}: {m}"))?;
            e.ext = "ITexture".into();
            textures += 1;
        } else if key.ends_with(".res") && e.ext != "ITexture" {
            return Err(format!("{key}: expected a texture, found {}", e.ext));
        }
        added.insert(key.to_string(), e);
        Ok(())
    };
    let mut needs_pattern = false;
    for f in &stems {
        for part in [
            format!("{FONT_DIR}{f}.dbx"),
            format!("{FONT_DIR}{f}_meta.dbx"),
            format!("{FONT_DIR}{f}_texture.dbx"),
            format!("{FONT_DIR}{f}_texture.res"),
        ] {
            take(&part, &mut added)?;
        }
        for part in [
            format!("{FONT_DIR}{f}.dbx"),
            format!("{FONT_DIR}{f}_meta.dbx"),
        ] {
            needs_pattern |= added
                .get(&part)
                .is_some_and(|e| contains_ci(&e.data, "font_pattern"));
        }
    }
    if needs_pattern {
        take(&format!("{PATTERN}.dbx"), &mut added)?;
        take(&format!("{PATTERN}.res"), &mut added)?;
    }
    report.textures = textures;
    report.fonts = stems;

    // stock Package entries first, untouched; BF1943's after them, never replacing one
    let mut out: Vec<FbrbEntry> = stock_package.to_vec();
    let stock_names: HashMap<String, usize> = out
        .iter()
        .enumerate()
        .map(|(i, e)| (lower(&e.name), i))
        .collect();
    for (key, e) in added {
        if let Some(&i) = stock_names.get(&key) {
            if out[i].data == e.data {
                continue;
            }
            return Err(format!(
                "{}: a BF1943 font part would replace the stock entry",
                e.name
            ));
        }
        out.push(e);
    }
    check_overlay(&out)?;
    Ok((out, report))
}

/// The rules the overlay must keep: no font collection or localization entry, and every font
/// texture descriptor has its texture.
pub fn check_overlay(entries: &[FbrbEntry]) -> Result<(), String> {
    let names: HashMap<String, &FbrbEntry> = entries.iter().map(|e| (lower(&e.name), e)).collect();
    for (l, e) in &names {
        if l.ends_with("_fonts.dbx") || l.starts_with("localization/") {
            return Err(format!(
                "{}: the overlay must not replace a stock font collection or localization",
                e.name
            ));
        }
        // (the stock Package bundle holds metas only, no texture descriptor)
        if let Some(stem) = l.strip_suffix("_texture.dbx") {
            let res = format!("{stem}_texture.res");
            if !names
                .get(&res)
                .is_some_and(|t| t.ext == "ITexture" && !t.data.is_empty())
            {
                return Err(format!("{}: no ITexture {res}", e.name));
            }
        }
    }
    Ok(())
}

/// `opfor-cli bf1943-fonts --stock-package <engine/Package/menu/shared/fonts_us-00.fbrb>
///  --bf1943-fonts <dist/xenon/menu/shared/fonts_us-00.fbrb> --bf1943-overlay <dist/xenon/build_overlay-00.fbrb>
///  --out <fonts_us-00.fbrb>`
pub fn cmd_bf1943_fonts(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli bf1943-fonts --stock-package <fbrb> --bf1943-fonts <fbrb> --bf1943-overlay <fbrb> --out <fbrb>";
    let stock = flag_val(args, "--stock-package").ok_or(usage)?;
    let fonts = flag_val(args, "--bf1943-fonts").ok_or(usage)?;
    let overlay = flag_val(args, "--bf1943-overlay").ok_or(usage)?;
    let out = flag_val(args, "--out").ok_or(usage)?;
    build_overlay_file(&stock, &fonts, &overlay, &out).map(|_| ())
}

/// [`build_overlay`] on bundle files, written to `out` and read back.
pub(crate) fn build_overlay_file(
    stock: &Path,
    fonts: &Path,
    overlay: &Path,
    out: &Path,
) -> Result<FontsReport, String> {
    let (ver, stock_e) = read_fbrb(stock)?;
    let (_, fonts_e) = read_fbrb(fonts)?;
    let (_, overlay_e) = read_fbrb(overlay)?;
    let convert = |b: &[u8]| x360_frostbite::texture::convert(b).map_err(|e| e.to_string());
    let (entries, report) = build_overlay(&stock_e, &fonts_e, &overlay_e, &convert)?;
    write_fbrb(out, ver, &entries, true)?;
    let (_, back) = read_fbrb(out)?;
    if back.len() != entries.len()
        || back
            .iter()
            .zip(&entries)
            .any(|(a, b)| a.name != b.name || a.ext != b.ext || a.data != b.data)
    {
        return Err(format!(
            "{}: the written bundle does not read back as written",
            out.display()
        ));
    }
    check_overlay(&back)?;
    println!(
        "[bf1943-fonts] {} : {} stock Package entries + {} BF1943 fonts ({}) with {} textures; left out: {}",
        out.display(),
        report.stock_entries,
        report.fonts.len(),
        report.fonts.join(", "),
        report.textures,
        if report.dropped.is_empty() {
            "nothing".to_string()
        } else {
            report.dropped.join(", ")
        }
    );
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(name: &str, ext: &str, data: &[u8]) -> FbrbEntry {
        FbrbEntry {
            name: name.into(),
            ext: ext.into(),
            flags: 0,
            data: data.to_vec(),
        }
    }

    fn fake_convert(b: &[u8]) -> Result<Vec<u8>, String> {
        let mut v = b"PC:".to_vec();
        v.extend_from_slice(b);
        Ok(v)
    }

    fn inputs() -> (Vec<FbrbEntry>, Vec<FbrbEntry>, Vec<FbrbEntry>) {
        let stock = vec![e("Fonts/us/font4_meta.dbx", "<non-resource>", b"stockmeta")];
        let fonts = vec![
            e("fonts/us/normal_medium.dbx", "<non-resource>", b"nm"),
            e("fonts/us_fonts.dbx", "<non-resource>", b"collection"),
            e(
                "fonts/us/normal_medium_meta.dbx",
                "<non-resource>",
                b"nm-meta",
            ),
            e(
                "fonts/us/normal_medium_texture.dbx",
                "<non-resource>",
                b"nm-tex",
            ),
            e("localization/us_loc.dbx", "<non-resource>", b"loc"),
            e("fonts/us/headline_large.dbx", "<non-resource>", b"hl"),
        ];
        let overlay = vec![
            e(
                "Output/xenon/Fonts/us/normal_medium_texture.res",
                "XenonTexture",
                b"x-nm",
            ),
            e(
                "Output/xenon/Fonts/us/headline_large_meta.dbx",
                "<non-resource>",
                b"hl-meta font_pattern",
            ),
            e(
                "Output/xenon/Fonts/us/headline_large_texture.dbx",
                "<non-resource>",
                b"hl-tex",
            ),
            e(
                "Output/xenon/Fonts/us/headline_large_texture.res",
                "XenonTexture",
                b"x-hl",
            ),
            e(
                "Output/xenon/Fonts/font_pattern.dbx",
                "<non-resource>",
                b"pat",
            ),
            e(
                "Output/xenon/Fonts/font_pattern.res",
                "XenonTexture",
                b"x-pat",
            ),
            e(
                "Output/xenon/Fonts/jp/normal_medium_texture.res",
                "XenonTexture",
                b"jp",
            ),
            e(
                "Output/xenon/Fonts/us_fonts.dbx",
                "<non-resource>",
                b"collection",
            ),
        ];
        (stock, fonts, overlay)
    }

    #[test]
    fn builds_complete_fonts_on_the_stock_package() {
        let (stock, fonts, overlay) = inputs();
        let (out, r) = build_overlay(&stock, &fonts, &overlay, &fake_convert).unwrap();
        assert_eq!(out[0].name, "Fonts/us/font4_meta.dbx");
        assert_eq!(out[0].data, b"stockmeta");
        assert_eq!(r.fonts, ["headline_large", "normal_medium"]);
        assert_eq!(r.textures, 3);
        let names: Vec<String> = out.iter().map(|x| lower(&x.name)).collect();
        for want in [
            "fonts/us/normal_medium_texture.res",
            "fonts/us/headline_large_texture.res",
            "fonts/font_pattern.res",
            "fonts/us/headline_large_meta.dbx",
        ] {
            assert!(
                names.iter().any(|n| n == want),
                "{want} missing from {names:?}"
            );
        }
        assert!(!names.iter().any(|n| n.ends_with("us_fonts.dbx")
            || n.starts_with("localization/")
            || n.contains("/jp/")));
        let tex = out
            .iter()
            .find(|x| lower(&x.name) == "fonts/us/normal_medium_texture.res")
            .unwrap();
        assert_eq!(tex.ext, "ITexture");
        assert_eq!(tex.data, b"PC:x-nm");
        assert_eq!(r.dropped, ["fonts/us_fonts.dbx", "localization/us_loc.dbx"]);
    }

    #[test]
    fn refuses_a_font_without_its_texture() {
        let (stock, fonts, mut overlay) = inputs();
        overlay.retain(|x| !x.name.ends_with("normal_medium_texture.res"));
        let err = build_overlay(&stock, &fonts, &overlay, &fake_convert)
            .err()
            .unwrap();
        assert!(err.contains("normal_medium_texture.res"), "{err}");
    }

    #[test]
    fn check_refuses_collections_and_textureless_descriptors() {
        let bad = [e("Fonts/us_fonts.dbx", "<non-resource>", b"x")];
        assert!(check_overlay(&bad).is_err());
        let bad = [
            e("fonts/us/a_meta.dbx", "<non-resource>", b"m"),
            e("fonts/us/a_texture.dbx", "<non-resource>", b"t"),
        ];
        assert!(check_overlay(&bad).is_err());
    }
}
