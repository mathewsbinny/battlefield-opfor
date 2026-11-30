//! `XBM9` — Console menu & HUD data-class converter (`MenuConfigAsset`, `HudConfigAsset`,
//! `UIHudConfig`, `UINametag`) + full-bundle BFBC1 `StaticText` endian swap.
//!
//! Converts Xbox 360 BF1943 and BFBC1 menu/HUD DBX configs to the PC build-795745 schema:
//! - **BF1943 `MenuConfigAsset`**: empties `IntroMovies` so Frostbite emits `exitIntroState`
//!   without needing the intro watchdog (`LX-B1`), strips Xbox-only fields not in the PC schema.
//! - **BFBC1 `MenuConfigAsset`**: preserves `CreditsData` and music, strips Xbox-only
//!   `Gunrack` / `LevelMovies` / `TutorialMovies` fields not in the PC schema.
//! - **Both eras (`HudConfigAsset`, `UIHudConfig`, `UINametag`)**: strips unknown Xbox-only
//!   fields cleanly while preserving all PC-valid members.
//! - **BFBC1 `StaticText` swap**: applies `era_parity::fix_apt_stext_endian` to **every**
//!   `SwfMovie` in the bundle (not just `main_root`/`main_nav`/`settings`).

use std::path::Path;

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};
use crate::dbxio;
use crate::era_parity;

/// Summary of `XBM9` data-class and `StaticText` conversions on one bundle.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Xbm9Report {
    pub menu_configs_converted: usize,
    pub intro_movies_cleared: usize,
    pub hud_configs_converted: usize,
    pub fields_stripped: usize,
    pub stext_movies_fixed: usize,
    pub bc2_pages_dropped: usize,
}

/// Remove a named XML block (`<array name="X">...</array>`, `<complex name="X">...</complex>`,
/// or `<field name="X">...</field>` / self-closing) from DBX XML.
fn strip_xml_member(xml: &str, tag: &str, name: &str) -> (String, bool) {
    let open_prefix = format!("<{tag} name=\"{name}\"");
    let Some(start) = xml.find(&open_prefix) else {
        return (xml.to_string(), false);
    };
    let rest = &xml[start..];
    let Some(tag_end) = rest.find('>') else {
        return (xml.to_string(), false);
    };
    // Self-closing `<tag name="..." />`
    if rest[..tag_end].ends_with('/') {
        let end = start + tag_end + 1;
        let mut out = String::with_capacity(xml.len());
        out.push_str(&xml[..start]);
        out.push_str(xml[end..].trim_start_matches(['\r', '\n']));
        return (out, true);
    }
    let close_pat = format!("</{tag}>");
    // Handle nested same-tag elements safely
    let mut depth = 1usize;
    let mut scan = start + tag_end + 1;
    let open_any = format!("<{tag}");
    while depth > 0 && scan < xml.len() {
        let next_close = xml[scan..].find(&close_pat);
        let next_open = xml[scan..].find(&open_any);
        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                // Verify it's not self-closing
                let abs_o = scan + o;
                if let Some(gt) = xml[abs_o..].find('>') {
                    if !xml[abs_o..abs_o + gt].ends_with('/') {
                        depth += 1;
                    }
                    scan = abs_o + gt + 1;
                } else {
                    break;
                }
            }
            (_, Some(c)) => {
                depth -= 1;
                scan = scan + c + close_pat.len();
            }
            _ => return (xml.to_string(), false),
        }
    }
    if depth != 0 {
        return (xml.to_string(), false);
    }
    let mut out = String::with_capacity(xml.len());
    out.push_str(&xml[..start]);
    out.push_str(xml[scan..].trim_start_matches(['\r', '\n']));
    (out, true)
}

/// Replace `<array name="X">...</array>` with an empty `<array name="X" />`.
pub fn clear_xml_array(xml: &str, name: &str) -> (String, bool) {
    let open_prefix = format!("<array name=\"{name}\"");
    let Some(start) = xml.find(&open_prefix) else {
        return (xml.to_string(), false);
    };
    let rest = &xml[start..];
    let Some(tag_end) = rest.find('>') else {
        return (xml.to_string(), false);
    };
    if rest[..tag_end].ends_with('/') {
        // Already empty
        return (xml.to_string(), false);
    }
    let (stripped, ok) = strip_xml_member(xml, "array", name);
    if !ok {
        return (xml.to_string(), false);
    }
    let mut out = String::with_capacity(stripped.len() + 32);
    out.push_str(&stripped[..start]);
    out.push_str(&format!("<array name=\"{name}\" />\n"));
    out.push_str(&stripped[start..]);
    (out, true)
}

/// Convert a console `MenuConfigAsset` DBX XML to PC build-795745 schema (`XBM9`).
pub fn convert_menu_config_xml(game: &str, xml: &str) -> (String, bool, usize) {
    let mut cur = xml.to_string();
    let mut intro_cleared = false;
    let mut stripped = 0usize;

    if game.eq_ignore_ascii_case("bf1943") {
        let (next, cleared) = clear_xml_array(&cur, "IntroMovies");
        cur = next;
        intro_cleared = cleared;
        for (tag, field) in [
            ("array", "TrialMovies"),
            ("array", "TutorialMovies"),
            ("array", "AttractMovies"),
            ("field", "IsTrial"),
        ] {
            let (next, did) = strip_xml_member(&cur, tag, field);
            if did {
                cur = next;
                stripped += 1;
            }
        }
    } else if game.eq_ignore_ascii_case("bfbc1") {
        for (tag, field) in [
            ("array", "Gunrack"),
            ("array", "GunrackWeapons"),
            ("array", "LevelMovies"),
            ("array", "TutorialMovies"),
            ("complex", "Gunrack"),
        ] {
            let (next, did) = strip_xml_member(&cur, tag, field);
            if did {
                cur = next;
                stripped += 1;
            }
        }
    }

    (cur, intro_cleared, stripped)
}

/// Convert `HudConfigAsset`, `UIHudConfig`, or `UINametag` DBX XML to PC schema (`XBM9`).
pub fn convert_hud_config_xml(xml: &str) -> (String, usize) {
    let mut cur = xml.to_string();
    let mut stripped = 0usize;
    for (tag, field) in [
        ("field", "XenonSafeArea"),
        ("field", "Ps3SafeArea"),
        ("array", "XenonIcons"),
    ] {
        let (next, did) = strip_xml_member(&cur, tag, field);
        if did {
            cur = next;
            stripped += 1;
        }
    }
    (cur, stripped)
}

/// Leftover BFBC2 PC page movies that do not belong in a clean BFBC1 bundle (`XBM9`).
const BFBC2_ONLY_PAGES: &[&str] = &[
    "menu/server_browser.res",
    "menu/add_friend.res",
    "menu/wag.res",
    "menu/sp_my_campaign.res",
    "menu/rank_unlock.res",
];

/// Run the `XBM9` conversion pass over a bundle's entries in place.
pub fn convert_bundle(
    game: &str,
    entries: &mut Vec<FbrbEntry>,
    drop_bc2_pages: bool,
) -> Result<Xbm9Report, String> {
    let mut report = Xbm9Report::default();

    if game.eq_ignore_ascii_case("bfbc1") && drop_bc2_pages {
        let before = entries.len();
        entries.retain(|e| {
            let nl = e.name.to_ascii_lowercase().replace('\\', "/");
            !BFBC2_ONLY_PAGES.contains(&nl.as_str())
        });
        report.bc2_pages_dropped = before - entries.len();
    }

    for e in entries.iter_mut() {
        let nl = e.name.to_ascii_lowercase().replace('\\', "/");

        // 1. MenuConfigAsset / HudConfigAsset / UIHudConfig / UINametag DBX conversion
        if nl.ends_with(".dbx")
            && (nl.contains("menuconfig")
                || nl.contains("hudconfig")
                || nl.contains("uihudconfig")
                || nl.contains("nametag"))
            && let Ok(xml) = dbxio::to_xml(&e.data)
        {
            if nl.contains("menuconfig") {
                let (new_xml, cleared, stripped) = convert_menu_config_xml(game, &xml);
                if new_xml != xml
                    && let Ok(rebuilt) = dbxio::reimport(&new_xml, &e.data)
                {
                    e.data = rebuilt;
                    report.menu_configs_converted += 1;
                    if cleared {
                        report.intro_movies_cleared += 1;
                    }
                    report.fields_stripped += stripped;
                }
            } else {
                let (new_xml, stripped) = convert_hud_config_xml(&xml);
                if new_xml != xml
                    && let Ok(rebuilt) = dbxio::reimport(&new_xml, &e.data)
                {
                    e.data = rebuilt;
                    report.hud_configs_converted += 1;
                    report.fields_stripped += stripped;
                }
            }
        }

        // 2. XBM9: BFBC1 StaticText big-endian swap applied to EVERY SwfMovie in the bundle
        if game.eq_ignore_ascii_case("bfbc1")
            && e.type_name == "SwfMovie"
            && let Ok(fixed) = era_parity::fix_apt_stext_endian(&e.data)
            && fixed != e.data
        {
            e.data = fixed;
            report.stext_movies_fixed += 1;
        }
    }

    Ok(report)
}

/// `opfor-cli xbm9-convert --game bf1943|bfbc1 --in <in.fbrb> --out <out.fbrb> [--drop-bc2-pages]`
pub fn cmd_xbm9_convert(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli xbm9-convert --game bf1943|bfbc1 --in <in.fbrb> --out <out.fbrb> [--drop-bc2-pages]";
    let game = args
        .windows(2)
        .find(|w| w[0] == "--game")
        .map(|w| w[1].to_ascii_lowercase())
        .ok_or(usage)?;
    let src = flag_val(args, "--in").ok_or(usage)?;
    let dst = flag_val(args, "--out").ok_or(usage)?;
    let drop_bc2 = args.iter().any(|a| a == "--drop-bc2-pages");

    convert_bundle_file(&game, &src, &dst, drop_bc2).map(|r| {
        println!(
            "[xbm9] {} -> {}: menuConfig={} (introMovies_cleared={}), hudConfig={}, fields_stripped={}, stext_movies={}, bc2_pages_dropped={}",
            src.display(),
            dst.display(),
            r.menu_configs_converted,
            r.intro_movies_cleared,
            r.hud_configs_converted,
            r.fields_stripped,
            r.stext_movies_fixed,
            r.bc2_pages_dropped,
        );
    })
}

pub fn convert_bundle_file(
    game: &str,
    src: &Path,
    dst: &Path,
    drop_bc2_pages: bool,
) -> Result<Xbm9Report, String> {
    let (ver, mut entries) = read_fbrb(src)?;
    let report = convert_bundle(game, &mut entries, drop_bc2_pages)?;
    write_fbrb(dst, ver, &entries, true)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bf1943_menu_config_clears_intro_movies_and_strips_trial() {
        let xml = r#"<partition>
  <instance guid="1" type="GameSharedResources.MenuConfigAsset">
    <array name="IntroMovies">
      <item ref="Movies/UIMALogos" />
      <item ref="Movies/UIMADolby" />
    </array>
    <field name="IsTrial">true</field>
    <field name="BackgroundMusic">sound/menu</field>
  </instance>
</partition>"#;
        let (out, cleared, stripped) = convert_menu_config_xml("bf1943", xml);
        assert!(cleared);
        assert_eq!(stripped, 1);
        assert!(out.contains(r#"<array name="IntroMovies" />"#));
        assert!(!out.contains("Movies/UIMALogos"));
        assert!(!out.contains("IsTrial"));
        assert!(out.contains("BackgroundMusic"));
    }

    #[test]
    fn bfbc1_menu_config_strips_xbox_only_gunrack_and_level_movies() {
        let xml = r#"<partition>
  <instance guid="1" type="GameSharedResources.MenuConfigAsset">
    <array name="CreditsData"><item>DICE</item></array>
    <array name="LevelMovies"><item>Movies/sp1</item></array>
    <array name="Gunrack"><item>M16</item></array>
  </instance>
</partition>"#;
        let (out, cleared, stripped) = convert_menu_config_xml("bfbc1", xml);
        assert!(!cleared);
        assert_eq!(stripped, 2);
        assert!(out.contains("CreditsData"));
        assert!(!out.contains("LevelMovies"));
        assert!(!out.contains("Gunrack"));
    }
}
