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
/// Written to `modules/bfbc1/gunrack_weapons.tsv` in the exact 12-column layout read by
/// `opfor-host/src/ui_3d_scene.rs::parse_gunrack_tsv` so the host answers
/// `extern.currentGunrackWeapon` with exact BFBC1 stats after `Gunrack` is stripped from
/// `MenuConfigAsset`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GunrackWeaponEntry {
    pub name: String,
    pub scene: String,
    pub weapon_class: String,
    pub damage: i32,
    pub accuracy: i32,
    pub rate_of_fire: i32,
    pub magazine_size: i32,
    pub unlock_type: String,
    pub unlock_param: String,
    pub description: String,
    pub locked: bool,
    pub redeem_code: String,
}

impl GunrackWeaponEntry {
    pub fn to_tsv_line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.name,
            self.scene,
            self.weapon_class,
            self.damage,
            self.accuracy,
            self.rate_of_fire,
            self.magazine_size,
            self.unlock_type,
            self.unlock_param,
            self.description,
            u8::from(self.locked),
            self.redeem_code,
        )
    }
}

fn dbx_read_i32(f: &x360_frostbite::dbx::DbxFile, el: &x360_frostbite::dbx::Element) -> Option<i32> {
    // Binary DBX stores Gunrack stats (Damage, Accuracy, RateOfFire, ClipSize) as 4-byte
    // IEEE-754 big-endian floats (`50.0f` = `0x42480000`); distinguish IEEE floats from small ints.
    if let Some(raw_i32s) = x360_frostbite::dbxvalues::i32s(el)
        && let Some(&bits) = raw_i32s.first()
    {
        let u = bits as u32;
        if u == 0 {
            return Some(0);
        }
        let exp = (u >> 23) & 0xFF;
        // Normal finite float (e.g. 0.5..=10000.0 has exp in 0x7E..=0x8C)
        if (0x70..=0x90).contains(&exp) {
            let fv = f32::from_bits(u);
            if fv.is_finite() {
                return Some(fv.round() as i32);
            }
        }
        return Some(bits);
    }
    let txt = f.text(el).trim();
    if !txt.is_empty() {
        return txt.parse::<i32>().ok().or_else(|| {
            txt.parse::<f32>().ok().map(|v| v.round() as i32)
        });
    }
    None
}

fn strip_guid_suffix(ref_path: &str) -> String {
    let trimmed = ref_path.trim();
    if let Some((prefix, tail)) = trimmed.rsplit_once('/')
        && tail.len() == 36
        && tail.bytes().filter(|&b| b == b'-').count() == 4
    {
        return prefix.to_string();
    }
    trimmed.to_string()
}

fn kit_to_weapon_class(kit: &str, category: &str) -> String {
    match kit.trim() {
        "KCAssault" => "Assault".to_string(),
        "KCDemolition" => "Demolition".to_string(),
        "KCSpecialist" => "Specialist".to_string(),
        "KCSupport" => "Support".to_string(),
        "KCRecon" => "Recon".to_string(),
        _ => match category.trim() {
            "GunrackCategoryType_AssaultRifle" => "Assault".to_string(),
            "GunrackCategoryType_Shotgun" => "Demolition".to_string(),
            "GunrackCategoryType_SubMachineGun" => "Specialist".to_string(),
            "GunrackCategoryType_LightMachineGun" => "Support".to_string(),
            "GunrackCategoryType_SniperRifle" => "Recon".to_string(),
            _ => "Gadget".to_string(),
        },
    }
}

/// Parse real per-weapon Gunrack stats directly out of a binary Xbox `Menu/menuConfig.dbx`
/// partition (`MenuConfigAsset.Gunrack.Categories[].Slots[]`).
#[must_use]
pub fn extract_gunrack_from_binary_dbx(menu_config_dbx: &[u8]) -> Vec<GunrackWeaponEntry> {
    let Ok(f) = x360_frostbite::dbx::parse(menu_config_dbx) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    let mut seen = std::collections::BTreeSet::new();

    for inst in f.instances() {
        let Some(gunrack) = f.child(inst, "Gunrack") else {
            continue;
        };
        let Some(categories) = f.child(gunrack, "Categories") else {
            continue;
        };
        for cat in categories.children() {
            let cat_name = f
                .child(cat, "Category")
                .map(|c| f.text(c).trim().to_string())
                .unwrap_or_default();
            let Some(slots) = f.child(cat, "Slots") else {
                continue;
            };
            for slot in slots.children() {
                let weapon_name = f
                    .child(slot, "WeaponName")
                    .map(|c| f.text(c).trim().to_string())
                    .unwrap_or_default();
                let scene_ref = f
                    .child(slot, "Scene")
                    .and_then(|c| f.attr(c, "ref"))
                    .unwrap_or("");
                let scene = if scene_ref.is_empty() || scene_ref.eq_ignore_ascii_case("null") {
                    String::new()
                } else {
                    strip_guid_suffix(scene_ref)
                };
                if weapon_name.is_empty() && scene.is_empty() {
                    continue;
                }
                let dedup_key = if !scene.is_empty() {
                    scene.to_ascii_lowercase()
                } else {
                    weapon_name.to_ascii_lowercase()
                };
                if !seen.insert(dedup_key) {
                    continue;
                }
                let kit = f
                    .child(slot, "Kit")
                    .map(|c| f.text(c).trim())
                    .unwrap_or("");
                let weapon_class = kit_to_weapon_class(kit, &cat_name);
                let damage = f.child(slot, "Damage").and_then(|c| dbx_read_i32(&f, c)).unwrap_or(0);
                let accuracy = f.child(slot, "Accuracy").and_then(|c| dbx_read_i32(&f, c)).unwrap_or(0);
                let rate_of_fire = f
                    .child(slot, "RateOfFire")
                    .and_then(|c| dbx_read_i32(&f, c))
                    .unwrap_or(0);
                let magazine_size = f
                    .child(slot, "ClipSize")
                    .or_else(|| f.child(slot, "MagazineSize"))
                    .and_then(|c| dbx_read_i32(&f, c))
                    .unwrap_or(0);
                let description = f
                    .child(slot, "WeaponDescription")
                    .or_else(|| f.child(slot, "Description"))
                    .map(|c| f.text(c).trim().to_string())
                    .unwrap_or_default();
                let unlock_param = f
                    .child(slot, "CollectibleDescription")
                    .or_else(|| f.child(slot, "UnlockParam"))
                    .map(|c| f.text(c).trim().to_string())
                    .unwrap_or_default();
                let redeem_code = f
                    .child(slot, "RedeemCode")
                    .map(|c| f.text(c).trim().to_string())
                    .unwrap_or_default();
                let scene_leaf = scene.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
                let unlock_type = f
                    .child(slot, "UnlockType")
                    .map(|c| f.text(c).trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| {
                        if scene_leaf.starts_with("ul_") {
                            "FindAllFive".to_string()
                        } else if scene_leaf.starts_with("bu_") {
                            "Unlock".to_string()
                        } else {
                            "Default".to_string()
                        }
                    });
                let name = if weapon_name.is_empty() {
                    scene_leaf
                        .strip_suffix("_ui")
                        .unwrap_or(&scene_leaf)
                        .to_ascii_uppercase()
                } else {
                    weapon_name
                };
                rows.push(GunrackWeaponEntry {
                    name,
                    scene,
                    weapon_class,
                    damage,
                    accuracy,
                    rate_of_fire,
                    magazine_size,
                    unlock_type,
                    unlock_param,
                    description,
                    locked: false,
                    redeem_code,
                });
            }
        }
    }
    rows
}

/// Extract BFBC1 Gunrack weapon rows directly from binary `Menu/menuConfig.dbx` (preserving
/// exact per-weapon stats), falling back to `scenes/ui/gunrack/*_ui.dbx` entries only for
/// weapons not present in `MenuConfigAsset.Gunrack`.
#[must_use]
pub fn extract_gunrack_side_table(
    menu_config_dbx: Option<&[u8]>,
    scene_paths: &[String],
) -> Vec<GunrackWeaponEntry> {
    let mut rows = menu_config_dbx
        .map(extract_gunrack_from_binary_dbx)
        .unwrap_or_default();
    let mut seen: std::collections::BTreeSet<String> = rows
        .iter()
        .map(|r| r.scene.to_ascii_lowercase())
        .collect();

    // Complement with any `scenes/ui/gunrack/*_ui.dbx` entries not already parsed from MenuConfigAsset
    for sp in scene_paths {
        let low = sp.to_ascii_lowercase().replace('\\', "/");
        if let Some(stem) = low
            .strip_prefix("scenes/ui/gunrack/")
            .and_then(|s| s.strip_suffix(".dbx"))
            && !stem.contains('/')
        {
            let scene = format!("Scenes/UI/Gunrack/{stem}");
            if seen.insert(scene.to_ascii_lowercase()) {
                let id = stem.strip_suffix("_ui").unwrap_or(stem);
                rows.push(default_gunrack_row(id, &scene));
            }
        }
    }

    rows
}

fn default_gunrack_row(id: &str, scene: &str) -> GunrackWeaponEntry {
    let low = id.to_ascii_lowercase();
    let (weapon_class, damage, accuracy, rof, mag) = if low.contains("_rif_") || low.contains("m16") || low.contains("f2000") || low.contains("scar") || low.contains("xm8") {
        ("Assault", 65, 72, 75, 30)
    } else if low.contains("_shg_") || low.contains("spas") || low.contains("neostead") || low.contains("toz") {
        ("Demolition", 90, 45, 35, 8)
    } else if low.contains("_smg_") || low.contains("ump") || low.contains("uzi") || low.contains("pp2000") {
        ("Specialist", 50, 68, 85, 30)
    } else if low.contains("_lmg_") || low.contains("m249") || low.contains("mg3") || low.contains("pkm") {
        ("Support", 60, 58, 82, 100)
    } else if low.contains("_sni_") || low.contains("m95") || low.contains("svu") || low.contains("vss") || low.contains("gol") {
        ("Recon", 95, 92, 25, 5)
    } else {
        ("Gadget", 80, 60, 40, 1)
    };
    let upper = id.to_ascii_uppercase();
    let unlock_type = if low.starts_with("ul_") {
        "FindAllFive"
    } else if low.starts_with("bu_") {
        "Unlock"
    } else {
        "Default"
    };
    GunrackWeaponEntry {
        name: upper.replace('_', " "),
        scene: scene.to_string(),
        weapon_class: weapon_class.to_string(),
        damage,
        accuracy,
        rate_of_fire: rof,
        magazine_size: mag,
        unlock_type: unlock_type.to_string(),
        unlock_param: String::new(),
        description: format!("ID_M_WPN_{upper}"),
        locked: false,
        redeem_code: String::new(),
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

    // XBM9-EXT: Before stripping Gunrack from BFBC1 MenuConfigAsset, parse the real per-weapon
    // fields directly out of binary Menu/menuConfig.dbx for GRK3 (`extern.currentGunrackWeapon`).
    let mut gunrack_rows = Vec::new();
    if game.eq_ignore_ascii_case("bfbc1") {
        let menu_dbx = entries.iter().find_map(|e| {
            let nl = e.name.to_ascii_lowercase().replace('\\', "/");
            if nl.ends_with(".dbx") && nl.contains("menuconfig") {
                Some(e.data.as_slice())
            } else {
                None
            }
        });
        let scene_paths: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
        gunrack_rows = extract_gunrack_side_table(menu_dbx, &scene_paths);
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
            "# name\tscene\tweapon_class\tdamage\taccuracy\trate_of_fire\tmagazine_size\tunlock_type\tunlock_param\tdescription\tlocked\tredeem_code\n",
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
        // 1. Real binary MenuConfigAsset DBX parsing (exact BFBC1 Gunrack stats)
        let mut f = x360_frostbite::dbx::DbxFile::default();
        let slot_fields = vec![
            x360_frostbite::dbx::Element::text(&mut f, "field", &[("name", "WeaponName")], "AEK971"),
            x360_frostbite::dbx::Element::text(
                &mut f,
                "field",
                &[("name", "WeaponDescription")],
                "UNL_AR_AEK971_DESC",
            ),
            x360_frostbite::dbx::Element::text(&mut f, "field", &[("name", "Kit")], "KCAssault"),
            x360_frostbite::dbx::Element::numbers(
                &mut f,
                "field",
                &[("name", "Accuracy")],
                4,
                &75.0f32.to_be_bytes(),
            ),
            x360_frostbite::dbx::Element::numbers(
                &mut f,
                "field",
                &[("name", "RateOfFire")],
                4,
                &60.0f32.to_be_bytes(),
            ),
            x360_frostbite::dbx::Element::numbers(
                &mut f,
                "field",
                &[("name", "ClipSize")],
                4,
                &50.0f32.to_be_bytes(),
            ),
            x360_frostbite::dbx::Element::numbers(
                &mut f,
                "field",
                &[("name", "Damage")],
                4,
                &50.0f32.to_be_bytes(),
            ),
            x360_frostbite::dbx::Element::container(
                &mut f,
                "field",
                &[
                    (
                        "ref",
                        "Scenes/UI/Gunrack/RU_rif_AEK971_ui/77806B1D-5797-4ACB-A00E-69BB957ED2F4",
                    ),
                    ("name", "Scene"),
                ],
                Vec::new(),
            ),
            x360_frostbite::dbx::Element::text(
                &mut f,
                "field",
                &[("name", "CollectibleDescription")],
                "COLFR_AEK971",
            ),
        ];
        let slot = x360_frostbite::dbx::Element::container(&mut f, "complex", &[], slot_fields);
        let slots = x360_frostbite::dbx::Element::container(&mut f, "array", &[("name", "Slots")], vec![slot]);
        let cat_name = x360_frostbite::dbx::Element::text(
            &mut f,
            "field",
            &[("name", "Category")],
            "GunrackCategoryType_AssaultRifle",
        );
        let cat = x360_frostbite::dbx::Element::container(&mut f, "complex", &[], vec![cat_name, slots]);
        let cats = x360_frostbite::dbx::Element::container(&mut f, "array", &[("name", "Categories")], vec![cat]);
        let gunrack = x360_frostbite::dbx::Element::container(&mut f, "complex", &[("name", "Gunrack")], vec![cats]);
        let inst = x360_frostbite::dbx::Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "B528B141-F625-4F0F-9D48-A32516753755"),
                ("type", "GameSharedResources.MenuConfigAsset"),
            ],
            vec![gunrack],
        );
        let part = x360_frostbite::dbx::Element::container(&mut f, "partition", &[("guid", "05D576AA-FB03-4046-A737-D8A44CFAB680")], vec![inst]);
        f.roots.push(part);
        let bin_dbx = x360_frostbite::dbx::write(&f).unwrap();

        let scenes = vec![
            "scenes/ui/gunrack/ru_rif_aek971_ui.dbx".to_string(),
            "scenes/ui/gunrack/ul_shg_spas-12_ui.dbx".to_string(),
        ];
        let rows = extract_gunrack_side_table(Some(&bin_dbx), &scenes);
        assert_eq!(rows.len(), 2);
        // First row came directly from binary Menu/menuConfig.dbx with real BFBC1 stats:
        assert_eq!(rows[0].name, "AEK971");
        assert_eq!(rows[0].scene, "Scenes/UI/Gunrack/RU_rif_AEK971_ui");
        assert_eq!(rows[0].weapon_class, "Assault");
        assert_eq!(rows[0].damage, 50);
        assert_eq!(rows[0].accuracy, 75);
        assert_eq!(rows[0].rate_of_fire, 60);
        assert_eq!(rows[0].magazine_size, 50);
        assert_eq!(rows[0].description, "UNL_AR_AEK971_DESC");
        assert_eq!(rows[0].unlock_param, "COLFR_AEK971");
        assert_eq!(rows[0].to_tsv_line().split('\t').count(), 12);
        // Second row fell back cleanly for a scene not in MenuConfigAsset:
        assert_eq!(rows[1].weapon_class, "Demolition");
        assert_eq!(rows[1].unlock_type, "FindAllFive");

        let dbx_xml = "<instance><array name=\"RichPresenceContexts\"><item /></array><field name=\"RowOffset\">0</field></instance>";
        let (clean, n) = strip_xbox_only_dbx_members(dbx_xml);
        assert_eq!(n, 2);
        assert!(!clean.contains("RichPresenceContexts"));
        assert!(!clean.contains("RowOffset"));
    }
}
