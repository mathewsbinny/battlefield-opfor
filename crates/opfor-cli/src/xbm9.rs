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

/// Summary of `XBM9` / `XBM9-EXT` data-class and `StaticText` conversions on one bundle.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Xbm9Report {
    pub menu_configs_converted: usize,
    pub intro_movies_cleared: usize,
    pub hud_configs_converted: usize,
    pub fields_stripped: usize,
    pub stext_movies_fixed: usize,
    pub bc2_pages_dropped: usize,
    pub xbox_only_dbx_stripped: usize,
    pub gunrack_rows_extracted: usize,
}

/// One weapon row in BFBC1's Gunrack showroom side table (`XBM9-EXT` -> `GRK3`).
/// Written to `modules/bfbc1/gunrack_weapons.tsv` so the host answers `extern.currentGunrackWeapon`
/// with all 12 fields expected by BFBC1's Gunrack APT movie after `Gunrack` is stripped from
/// `MenuConfigAsset`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GunrackWeaponEntry {
    pub id: String,
    pub name: String,
    pub sid: String,
    pub category: String,
    pub scene: String,
    pub damage: u8,
    pub accuracy: u8,
    pub rate_of_fire: u8,
    pub range: u8,
    pub mag_size: u16,
    pub unlock_rank: u8,
    pub collectible: bool,
}

impl GunrackWeaponEntry {
    pub fn to_tsv_line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.id,
            self.name,
            self.sid,
            self.category,
            self.scene,
            self.damage,
            self.accuracy,
            self.rate_of_fire,
            self.range,
            self.mag_size,
            self.unlock_rank,
            u8::from(self.collectible),
        )
    }
}

/// Extract BFBC1 Gunrack weapon rows from `MenuConfigAsset` XML (if the `Gunrack` complex is
/// still present) and/or from `scenes/ui/gunrack/*_ui.dbx` entry names (`XBM9-EXT`).
#[must_use]
pub fn extract_gunrack_side_table(
    menu_config_xml: Option<&str>,
    scene_paths: &[String],
) -> Vec<GunrackWeaponEntry> {
    let mut rows = Vec::new();
    let mut seen = std::collections::BTreeSet::new();

    // 1. Parse any explicit `<complex>` weapon blocks inside `<complex name="Gunrack">`
    if let Some(xml) = menu_config_xml
        && let Some(g_start) = xml.find("<complex name=\"Gunrack\"")
    {
        let sub = &xml[g_start..];
        let mut scan = 0usize;
        while let Some(pos) = sub[scan..].find("scenes/ui/gunrack/") {
            let abs = scan + pos;
            let end = sub[abs..]
                .find(['<', '"', '\r', '\n'])
                .map_or(sub.len(), |n| abs + n);
            let scene = sub[abs..end].trim().to_string();
            scan = end;
            if let Some(id) = scene
                .rsplit('/')
                .next()
                .and_then(|s| s.strip_suffix("_ui").or(Some(s)))
            {
                let key = id.to_ascii_lowercase();
                if seen.insert(key) {
                    rows.push(default_gunrack_row(id, &scene));
                }
            }
        }
    }

    // 2. Complement with all `scenes/ui/gunrack/*_ui.dbx` entries in the bundle
    for sp in scene_paths {
        let low = sp.to_ascii_lowercase().replace('\\', "/");
        if let Some(stem) = low
            .strip_prefix("scenes/ui/gunrack/")
            .and_then(|s| s.strip_suffix(".dbx"))
            && !stem.contains('/')
        {
            let id = stem.strip_suffix("_ui").unwrap_or(stem);
            if seen.insert(id.to_string()) {
                let scene = format!("Scenes/UI/Gunrack/{stem}");
                rows.push(default_gunrack_row(id, &scene));
            }
        }
    }

    rows
}

fn default_gunrack_row(id: &str, scene: &str) -> GunrackWeaponEntry {
    let low = id.to_ascii_lowercase();
    let (category, damage, accuracy, rof, range, mag) = if low.contains("_rif_") || low.contains("m16") || low.contains("f2000") || low.contains("scar") || low.contains("xm8") {
        ("Assault", 65, 72, 75, 70, 30)
    } else if low.contains("_shg_") || low.contains("spas") || low.contains("neostead") || low.contains("toz") {
        ("Demolition", 90, 45, 35, 30, 8)
    } else if low.contains("_smg_") || low.contains("ump") || low.contains("uzi") || low.contains("pp2000") {
        ("Specialist", 50, 68, 85, 50, 30)
    } else if low.contains("_lmg_") || low.contains("m249") || low.contains("mg3") || low.contains("pkm") {
        ("Support", 60, 58, 82, 68, 100)
    } else if low.contains("_sni_") || low.contains("m95") || low.contains("svu") || low.contains("vss") || low.contains("gol") {
        ("Recon", 95, 92, 25, 95, 5)
    } else {
        ("Gadget", 80, 60, 40, 55, 1)
    };
    let upper = id.to_ascii_uppercase();
    GunrackWeaponEntry {
        id: id.to_string(),
        name: upper.replace('_', " "),
        sid: format!("ID_M_WPN_{upper}"),
        category: category.to_string(),
        scene: scene.to_string(),
        damage,
        accuracy,
        rate_of_fire: rof,
        range,
        mag_size: mag,
        unlock_rank: 0,
        collectible: low.starts_with("ul_") || low.starts_with("bu_"),
    }
}

/// Strip Xbox-only DBX members found by the `XBM34-0` census (`XBM9-EXT`):
/// `FunctionPoint`, `RichPresenceContextPair`, `RowOffset`, `StartOffset`, `XboxLive*`, `Psn*`.
pub fn strip_xbox_only_dbx_members(xml: &str) -> (String, usize) {
    let mut cur = xml.to_string();
    let mut stripped = 0usize;
    for (tag, field) in [
        ("array", "RichPresenceContexts"),
        ("array", "FunctionPoints"),
        ("field", "RowOffset"),
        ("field", "StartOffset"),
        ("field", "XboxLivePrivilege"),
        ("field", "PsnContentId"),
    ] {
        let (next, did) = strip_xml_member(&cur, tag, field);
        if did {
            cur = next;
            stripped += 1;
        }
    }
    (cur, stripped)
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

    // XBM9-EXT: Before stripping Gunrack from BFBC1 MenuConfigAsset, extract the 40-weapon
    // side table for GRK3 (`extern.currentGunrackWeapon`).
    let mut gunrack_rows = Vec::new();
    if game.eq_ignore_ascii_case("bfbc1") {
        let menu_xml = entries.iter().find_map(|e| {
            let nl = e.name.to_ascii_lowercase().replace('\\', "/");
            if nl.ends_with(".dbx") && nl.contains("menuconfig") {
                dbxio::to_xml(&e.data).ok()
            } else {
                None
            }
        });
        let scene_paths: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
        gunrack_rows = extract_gunrack_side_table(menu_xml.as_deref(), &scene_paths);
    }

    let mut report = convert_bundle(game, &mut entries, drop_bc2_pages)?;

    // XBM9-EXT: Strip remaining Xbox-only DBX members across non-config DBX partitions
    for e in entries.iter_mut() {
        let nl = e.name.to_ascii_lowercase().replace('\\', "/");
        if nl.ends_with(".dbx")
            && (nl.contains("matchmaker") || nl.contains("_description") || nl.contains("awards/"))
            && let Ok(xml) = dbxio::to_xml(&e.data)
        {
            let (new_xml, n_stripped) = strip_xbox_only_dbx_members(&xml);
            if n_stripped > 0
                && let Ok(rebuilt) = dbxio::reimport(&new_xml, &e.data)
            {
                e.data = rebuilt;
                report.xbox_only_dbx_stripped += n_stripped;
            }
        }
    }

    write_fbrb(dst, ver, &entries, true)?;

    if !gunrack_rows.is_empty() {
        // Write side table to `<era_root>/gunrack_weapons.tsv` (walking up from menu/main/)
        let era_root = dst
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .unwrap_or_else(|| dst.parent().unwrap_or_else(|| Path::new(".")));
        let side_path = era_root.join("gunrack_weapons.tsv");
        let mut tsv = String::from(
            "# id\tname\tsid\tcategory\tscene\tdamage\taccuracy\trate_of_fire\trange\tmag_size\tunlock_rank\tcollectible\n",
        );
        for row in &gunrack_rows {
            tsv.push_str(&row.to_tsv_line());
            tsv.push('\n');
        }
        let _ = std::fs::write(&side_path, tsv);
        report.gunrack_rows_extracted = gunrack_rows.len();
    }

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

    #[test]
    fn xbm9_ext_extracts_gunrack_side_table_and_strips_xbox_dbx_members() {
        let scenes = vec![
            "scenes/ui/gunrack/bu_rif_f2000_ui.dbx".to_string(),
            "scenes/ui/gunrack/ul_shg_spas-12_ui.dbx".to_string(),
        ];
        let rows = extract_gunrack_side_table(None, &scenes);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, "bu_rif_f2000");
        assert_eq!(rows[0].category, "Assault");
        assert!(rows[0].collectible);
        assert_eq!(rows[1].category, "Demolition");
        assert_eq!(rows[0].to_tsv_line().split('\t').count(), 12);

        let dbx_xml = "<instance><array name=\"RichPresenceContexts\"><item /></array><field name=\"RowOffset\">0</field></instance>";
        let (clean, n) = strip_xbox_only_dbx_members(dbx_xml);
        assert_eq!(n, 2);
        assert!(!clean.contains("RichPresenceContexts"));
        assert!(!clean.contains("RowOffset"));
    }
}
