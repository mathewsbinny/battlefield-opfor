//! Module manifest parser (`modules/<id>/manifest.toml`) and `package.mft` cache merger.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::modes::{EraId, ModeId};

/// Parsed `modules/<id>/manifest.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleManifest {
    pub id: String,
    pub name: String,
    pub era_order: u32,
    pub enabled: bool,
    pub matchmaking_mod_id: String,
    pub label: String,
    pub accent_hex: String,
    pub subtitle: String,
    pub menu_config: String,
    pub hud_config: String,
    pub game_tips: String,
    pub kit_count: u8,
    /// The installed kit set (`kit_set`, BF1943 only, BF43-SETUP-03; empty when the manifest names none).
    pub kit_set: String,
    pub root_dir: PathBuf,
}

impl ModuleManifest {
    /// Parse a simple flat `key = value` TOML manifest without external deps.
    pub fn parse_str(text: &str, root_dir: PathBuf) -> Result<Self, String> {
        let mut m = Self {
            id: String::new(),
            name: String::new(),
            era_order: 99,
            enabled: true,
            matchmaking_mod_id: String::new(),
            label: String::new(),
            accent_hex: "#3475d0".to_string(),
            subtitle: String::new(),
            menu_config: "menuConfig".to_string(),
            hud_config: "hudConfig".to_string(),
            game_tips: "Menu/GameTips/GameTips".to_string(),
            kit_count: 4,
            kit_set: String::new(),
            root_dir,
        };

        for raw_line in text.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with('[') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = unquote(v.trim());
            match key {
                "id" => m.id = val,
                "name" => m.name = val,
                "era_order" => m.era_order = val.parse().unwrap_or(99),
                "enabled" => m.enabled = matches!(val.as_str(), "true" | "1" | "yes"),
                "matchmaking_mod_id" => m.matchmaking_mod_id = val,
                "label" => m.label = val,
                "accent_hex" => m.accent_hex = val,
                "subtitle" => m.subtitle = val,
                "menu_config" => m.menu_config = val,
                "hud_config" => m.hud_config = val,
                "game_tips" => m.game_tips = val,
                "kit_count" => m.kit_count = val.parse().unwrap_or(4),
                "kit_set" => m.kit_set = val,
                _ => {}
            }
        }

        if m.id.is_empty() {
            return Err("manifest missing required `id` field".to_string());
        }
        Ok(m)
    }

    /// The engine mode of the module's era (BF1943+'s module runs on BF1943's), or `None` for an era-neutral module.
    #[must_use]
    pub fn mode_id(&self) -> Option<ModeId> {
        self.era_id().map(EraId::mode)
    }

    /// The module's era (`bf1943plus` is its own, BF43-ERA-02), or `None` for an era-neutral module.
    #[must_use]
    pub fn era_id(&self) -> Option<EraId> {
        EraId::from_id(&self.id)
    }

    /// True if this module has at least one `.fbrb` bundle in its directory tree.
    #[must_use]
    pub fn has_content_bundles(&self) -> bool {
        let mut out = Vec::new();
        collect_fbrb_relpaths(&self.root_dir, &self.root_dir, &mut out);
        !out.is_empty()
    }
}

fn unquote(s: &str) -> String {
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

/// Discover all `modules/*/manifest.toml` files, sorted by `era_order` then `id`.
pub fn discover_modules(modules_root: &Path) -> io::Result<Vec<ModuleManifest>> {
    let mut out = Vec::new();
    if !modules_root.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(modules_root)? {
        let entry = entry?;
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let mf_path = dir.join("manifest.toml");
        if !mf_path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&mf_path)?;
        if let Ok(mf) = ModuleManifest::parse_str(&text, dir) {
            out.push(mf);
        }
    }
    out.sort_by(|a, b| a.era_order.cmp(&b.era_order).then_with(|| a.id.cmp(&b.id)));
    Ok(out)
}

/// Recursively collect relative forward-slash paths of all `.fbrb` bundles under `dir`.
pub fn collect_fbrb_relpaths(base: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_fbrb_relpaths(base, &p, out);
        } else if p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("fbrb"))
            && let Ok(rel) = p.strip_prefix(base)
        {
            let s = rel.to_string_lossy().replace('\\', "/");
            out.push(s);
        }
    }
}

/// Merge stock `engine/Dist/win32/package.mft` with the enabled modules' `.fbrb` bundles into
/// `cache/package.mft` (every module), and one manifest per era next to it,
/// `cache/package-<era>.mft` ([`era_mft_name`]): the stock text plus the era's own module and the era-neutral
/// ones (a module whose id names no era), so one era's blocks (BF1943's `ww2_common` stacks, BFBC1's
/// `mp_common` stacks) are never registered in another era (CA0 #6; the router serves the active era's file).
/// The stock file is not changed. Every line ends in CRLF, as the stock manifest's do (CA0 #14).
///
/// Returns `(total_existing_sources, added_module_sources)` of `cache/package.mft`.
pub fn merge_package_mft(
    stock_mft: &Path,
    modules: &[ModuleManifest],
    out_cache_mft: &Path,
) -> io::Result<(usize, usize)> {
    let stock_text = fs::read_to_string(stock_mft)?;
    let all: Vec<&ModuleManifest> = modules.iter().filter(|m| m.enabled).collect();
    let (merged, counts) = merged_text(&stock_text, &all);
    if let Some(parent) = out_cache_mft.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(out_cache_mft, merged)?;
    let dir = out_cache_mft.parent().unwrap_or_else(|| Path::new("."));
    for era in EraId::ALL {
        // an overlay era (BF1943+) only when its module is there; it registers its base era's modules too
        if era.base().is_some() && !all.iter().any(|m| m.era_id() == Some(era)) {
            let _ = fs::remove_file(dir.join(era_id_mft_name(era)));
            continue;
        }
        let ms = era_modules(&all, era);
        fs::write(
            dir.join(era_id_mft_name(era)),
            merged_text(&stock_text, &ms).0,
        )?;
    }
    Ok(counts)
}

/// The modules era `era` registers: its own layers' (an overlay era's, then its base's, BF43-ERA-02) and the
/// era-neutral ones, in that order.
fn era_modules<'a>(all: &[&'a ModuleManifest], era: EraId) -> Vec<&'a ModuleManifest> {
    let layers = era.layers();
    if layers.len() == 1 {
        // a plain era: its module and the era-neutral ones in discovery order, as before BF43-ERA-02
        return all
            .iter()
            .copied()
            .filter(|m| m.era_id().is_none_or(|e| e == era))
            .collect();
    }
    let mut out: Vec<&ModuleManifest> = Vec::new();
    // the base era's module first, so a bundle both hold is registered under the base's stacking rules
    for layer in layers.iter().rev() {
        out.extend(all.iter().copied().filter(|m| m.era_id() == Some(*layer)));
    }
    out.extend(all.iter().copied().filter(|m| m.era_id().is_none()));
    out
}

/// Register every enabled module's base layer ([`DIST_LAYER_DIR`], served as `Dist/win32/<rel>`) in
/// `cache/bundleManifest`, the engine's list of `Dist` bundles: DICE's stock file names exactly the bundles under
/// `Dist/win32` (`levels/mp_001/level`, `.../terrain`, ...), and `package.mft` stacks a level's patch bundle on its
/// base with a `BundleTarget game:<rel>` ([`merge_package_mft`], FIX7b), so the base must be listed there too
/// (MENU-09: the Onslaught bases were in `package.mft` only). Each entry is `<rel without -00.fbrb>`, a zero GUID
/// and `1`, as the stock lines are. Existing lines are kept; a missing file is left alone. Returns the lines added.
pub fn merge_bundle_manifest(
    bundle_manifest: &Path,
    modules: &[ModuleManifest],
) -> io::Result<usize> {
    let Ok(text) = fs::read_to_string(bundle_manifest) else {
        return Ok(0);
    };
    let added = bundle_manifest_additions(&text, modules);
    if added.is_empty() {
        return Ok(0);
    }
    let mut out = text;
    let eol = if out.contains("\r\n") { "\r\n" } else { "\n" };
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(eol);
    }
    for key in &added {
        out.push_str(&format!(
            "{key}\t00000000-0000-0000-0000-000000000000\t1{eol}"
        ));
    }
    fs::write(bundle_manifest, out)?;
    Ok(added.len())
}

/// The `bundleManifest` names [`merge_bundle_manifest`] adds to `text`: one per enabled module's base-layer bundle
/// not listed yet, sorted.
#[must_use]
pub fn bundle_manifest_additions(text: &str, modules: &[ModuleManifest]) -> Vec<String> {
    let listed: BTreeSet<String> = text
        .lines()
        .filter_map(|l| l.split('\t').next())
        .map(|k| k.trim().to_ascii_lowercase())
        .filter(|k| !k.is_empty())
        .collect();
    let mut add = BTreeSet::new();
    for mf in modules.iter().filter(|m| m.enabled) {
        let mut found = Vec::new();
        collect_fbrb_relpaths(&mf.root_dir, &mf.root_dir, &mut found);
        for rel in found.iter().filter(|r| is_dist_layer_rel(r)) {
            let rel = rel[DIST_LAYER_DIR.len() + 1..].to_ascii_lowercase();
            let key = rel.strip_suffix("-00.fbrb").unwrap_or(&rel).to_string();
            if !listed.contains(&key) {
                add.insert(key);
            }
        }
    }
    add.into_iter().collect()
}

/// The per-era manifest's file name in `cache/` (an engine mode's default era's).
#[must_use]
pub const fn era_mft_name(era: ModeId) -> &'static str {
    era_id_mft_name(EraId::of_mode(era))
}

/// The per-era manifest's file name in `cache/` (BF1943+ has its own, BF43-ERA-02).
#[must_use]
pub const fn era_id_mft_name(era: EraId) -> &'static str {
    match era {
        EraId::Bfbc2 => "package-bfbc2.mft",
        EraId::Vietnam => "package-vietnam.mft",
        EraId::Bf1943 => "package-bf1943.mft",
        EraId::Bf1943Plus => "package-bf1943plus.mft",
        EraId::Bfbc1 => "package-bfbc1.mft",
    }
}

/// A module bundle that is registered. A bundle the router serves under another name is not one: BF1943's ported
/// menu `menu/main/mainmenu-bf1943-x360.fbrb`, served as `menu/main/mainmenu-00.fbrb` (CA0 #14), and a module's
/// base layer under [`DIST_LAYER_DIR`] (served as `Dist/win32/<rel>`, registered with its `Package` bundle).
#[must_use]
pub fn is_registered_bundle(rel: &str) -> bool {
    !rel.eq_ignore_ascii_case(crate::router::BF1943_NATIVE_MENU_REL) && !is_dist_layer_rel(rel)
}

/// A module's `Dist/win32` layer: `modules/<id>/dist/<rel>` is the `game:<rel>` bundle the router serves for
/// `Dist\win32\<rel>`, below the module's own `<rel>` (the `package:<rel>` bundle). A level built as DICE's are,
/// a base bundle plus a patch bundle, keeps its base here so `engine\Dist\win32` stays stock (FIX7b: OPFOR's
/// Onslaught levels are such pairs; battlefield-opfor had copied only the `Package` half, so ONS_MP_002's terrain
/// waited forever for undergrowth meshes only the base holds, VR3 D1).
pub const DIST_LAYER_DIR: &str = "dist";

fn is_dist_layer_rel(rel: &str) -> bool {
    rel.len() > DIST_LAYER_DIR.len()
        && rel[..DIST_LAYER_DIR.len()].eq_ignore_ascii_case(DIST_LAYER_DIR)
        && rel.as_bytes()[DIST_LAYER_DIR.len()] == b'/'
}

/// Text lines joined with CRLF (a lone LF or CR becomes CRLF).
#[must_use]
pub fn to_crlf(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        out.push_str(body);
        if line.ends_with('\n') || line.ends_with('\r') {
            out.push_str("\r\n");
        }
    }
    out
}

fn merged_text(stock_text: &str, modules: &[&ModuleManifest]) -> (String, (usize, usize)) {
    let mut existing_sources: BTreeSet<String> = BTreeSet::new();
    for line in stock_text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("BundleSource ") {
            existing_sources.insert(rest.trim().to_ascii_lowercase());
        }
    }

    let mut module_bundles: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    // the bundles that have a base layer in their module (`dist/<rel>`)
    let mut dist_layer: BTreeSet<String> = BTreeSet::new();
    for mf in modules {
        let mut found = Vec::new();
        collect_fbrb_relpaths(&mf.root_dir, &mf.root_dir, &mut found);
        for rel in &found {
            if is_dist_layer_rel(rel) {
                dist_layer.insert(rel[DIST_LAYER_DIR.len() + 1..].to_ascii_lowercase());
            }
        }
        for rel in found.into_iter().filter(|r| is_registered_bundle(r)) {
            module_bundles.entry(rel).or_insert_with(|| mf.id.clone());
        }
    }

    let mut merged = stock_text.to_string();
    if !merged.ends_with('\n') {
        merged.push('\n');
    }

    let mut added = 0usize;
    for (rel, mod_id) in module_bundles {
        let rel_lower = rel.to_ascii_lowercase();
        let source_key = format!("game:{rel_lower}");
        if existing_sources.contains(&source_key) {
            continue;
        }
        merged.push('\n');
        merged.push_str(&format!("BundleSource game:{rel}\n"));

        // WW2 (BF1943) maps require ww2_common + mp_common mounted alongside each level bundle,
        // and mp1_common VO target for vo/en-00.fbrb.
        if (mod_id == "bf1943" || mod_id == "bf1943plus")
            && rel_lower.starts_with("levels/")
            && !rel_lower.starts_with("levels/ww2_common/")
        {
            if rel_lower.ends_with("/vo/en-00.fbrb") {
                merged.push_str("BundleTarget package:levels/mp1_common/vo/en-00.fbrb\n");
            } else if rel_lower.ends_with("/level-00.fbrb") {
                merged.push_str(&format!("BundleTarget package:{rel}\n"));
                merged.push_str("BundleTarget package:levels/ww2_common/level-00.fbrb\n");
                merged.push_str("BundleTarget game:levels/mp_common/level-00.fbrb\n");
            } else if rel_lower.ends_with("/ingame-00.fbrb") {
                merged.push_str(&format!("BundleTarget package:{rel}\n"));
                merged.push_str("BundleTarget package:levels/ww2_common/ingame-00.fbrb\n");
                merged.push_str("BundleTarget game:levels/mp_common/ingame-00.fbrb\n");
            } else if rel_lower.ends_with("/loader-00.fbrb") {
                merged.push_str(&format!("BundleTarget package:{rel}\n"));
                merged.push_str("BundleTarget package:levels/ww2_common/loader-00.fbrb\n");
                merged.push_str("BundleTarget game:levels/mp_common/loader-00.fbrb\n");
            } else {
                merged.push_str(&format!("BundleTarget package:{rel}\n"));
            }
        } else if mod_id == "bfbc1"
            && rel_lower.starts_with("levels/")
            && !rel_lower.starts_with("levels/mp_common/")
            && !rel_lower.starts_with("levels/sp_common/")
        {
            // BFBC1's level bundles were dedup-fbrb'd against their common bundle, so each level,
            // ingame and loader bundle must stack on mp_common (sp_* levels: sp_common), as the
            // bf1943 and onslaught branches do (spec REG-MFT-4)
            merged.push_str(&format!("BundleTarget package:{rel}\n"));
            let common = bfbc1_common(&rel_lower);
            for kind in ["level-00.fbrb", "ingame-00.fbrb", "loader-00.fbrb"] {
                if rel_lower.ends_with(&format!("/{kind}")) {
                    merged.push_str(&format!("BundleTarget game:levels/{common}/{kind}\n"));
                }
            }
        } else if mod_id == "onslaught" && rel_lower.starts_with("levels/") {
            merged.push_str(&format!("BundleTarget package:{rel}\n"));
            // the level's base layer (OPFOR's Dist\win32 half of the pair) under its patch bundle, and the level
            // bundle's load set as OPFOR's install registered it: mp_common, then sp_common (FIX7b)
            let has_base = dist_layer.contains(&rel_lower);
            if has_base {
                merged.push_str(&format!("BundleTarget game:{rel}\n"));
            }
            if rel_lower.ends_with("/level-00.fbrb") {
                merged.push_str("BundleTarget game:levels/mp_common/level-00.fbrb\n");
                if has_base {
                    merged.push_str("BundleTarget game:levels/sp_common/level-00.fbrb\n");
                }
            } else if rel_lower.ends_with("/ingame-00.fbrb") {
                merged.push_str("BundleTarget game:levels/mp_common/ingame-00.fbrb\n");
            } else if rel_lower.ends_with("/loader-00.fbrb") {
                merged.push_str("BundleTarget game:levels/mp_common/loader-00.fbrb\n");
            }
        } else {
            merged.push_str(&format!("BundleTarget package:{rel}\n"));
        }
        added += 1;
    }

    (to_crlf(&merged), (existing_sources.len(), added))
}

/// The common bundle a BFBC1 level stacks on: `sp_common` for the campaign (`levels/sp_*`),
/// `mp_common` for the rest.
fn bfbc1_common(rel_lower: &str) -> &'static str {
    if rel_lower.starts_with("levels/sp_") {
        "sp_common"
    } else {
        "mp_common"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfbc1_levels_stack_on_their_common_bundle() {
        let dir = std::env::temp_dir().join(format!("opfor-mft-bfbc1-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let module = dir.join("modules").join("bfbc1");
        for rel in [
            "levels/mp_harbour_day1/level-00.fbrb",
            "levels/mp_harbour_day1/ingame-00.fbrb",
            "levels/sp_07_pow/loader-00.fbrb",
            "levels/mp_common/ingame-00.fbrb",
        ] {
            let p = module.join(rel.replace('/', "\\"));
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"x").unwrap();
        }
        let stock = dir.join("package.mft");
        fs::write(&stock, "BundleSource game:levels/mp_001/level-00.fbrb\nBundleTarget package:levels/mp_001/level-00.fbrb\n").unwrap();
        let mf = ModuleManifest::parse_str(
            "id = \"bfbc1\"\nname = \"bfbc1\"\nenabled = true\n",
            module.clone(),
        )
        .unwrap();
        let out = dir.join("cache.mft");
        merge_package_mft(&stock, &[mf], &out).unwrap();
        let txt = fs::read_to_string(&out).unwrap();
        let _ = fs::remove_dir_all(&dir);
        let block = |src: &str| -> Vec<String> {
            let mut lines = txt
                .lines()
                .skip_while(|l| *l != format!("BundleSource game:{src}"));
            lines.next();
            lines
                .take_while(|l| l.starts_with("BundleTarget"))
                .map(str::to_string)
                .collect()
        };
        assert_eq!(
            block("levels/mp_harbour_day1/level-00.fbrb"),
            [
                "BundleTarget package:levels/mp_harbour_day1/level-00.fbrb",
                "BundleTarget game:levels/mp_common/level-00.fbrb"
            ]
        );
        assert_eq!(
            block("levels/mp_harbour_day1/ingame-00.fbrb"),
            [
                "BundleTarget package:levels/mp_harbour_day1/ingame-00.fbrb",
                "BundleTarget game:levels/mp_common/ingame-00.fbrb"
            ]
        );
        assert_eq!(
            block("levels/sp_07_pow/loader-00.fbrb"),
            [
                "BundleTarget package:levels/sp_07_pow/loader-00.fbrb",
                "BundleTarget game:levels/sp_common/loader-00.fbrb"
            ]
        );
        // the common bundles themselves keep one target
        assert_eq!(
            block("levels/mp_common/ingame-00.fbrb"),
            ["BundleTarget package:levels/mp_common/ingame-00.fbrb"]
        );
    }

    #[test]
    fn an_onslaught_level_with_a_base_layer_stacks_as_opfors_install() {
        let dir = std::env::temp_dir().join(format!("opfor-mft-ons-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let module = dir.join("modules").join("onslaught");
        for rel in [
            "levels/ons_mp_002/level-00.fbrb",
            "levels/ons_mp_002/terrain-00.fbrb",
            "dist/levels/ons_mp_002/level-00.fbrb",
            "dist/levels/ons_mp_002/terrain-00.fbrb",
            "levels/ons_mp_008/level-00.fbrb",
        ] {
            let p = module.join(rel.replace('/', "\\"));
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"x").unwrap();
        }
        let stock = dir.join("package.mft");
        fs::write(&stock, "BundleSource game:levels/mp_001/level-00.fbrb\nBundleTarget package:levels/mp_001/level-00.fbrb\n").unwrap();
        let mf = ModuleManifest::parse_str("id = \"onslaught\"\nenabled = true\n", module).unwrap();
        let out = dir.join("cache.mft");
        merge_package_mft(&stock, &[mf], &out).unwrap();
        let txt = fs::read_to_string(&out).unwrap();
        let _ = fs::remove_dir_all(&dir);
        let block = |src: &str| -> Vec<String> {
            let mut lines = txt
                .lines()
                .skip_while(|l| *l != format!("BundleSource game:{src}"));
            lines.next();
            lines
                .take_while(|l| l.starts_with("BundleTarget"))
                .map(str::to_string)
                .collect()
        };
        assert_eq!(
            block("levels/ons_mp_002/level-00.fbrb"),
            [
                "BundleTarget package:levels/ons_mp_002/level-00.fbrb",
                "BundleTarget game:levels/ons_mp_002/level-00.fbrb",
                "BundleTarget game:levels/mp_common/level-00.fbrb",
                "BundleTarget game:levels/sp_common/level-00.fbrb",
            ]
        );
        assert_eq!(
            block("levels/ons_mp_002/terrain-00.fbrb"),
            [
                "BundleTarget package:levels/ons_mp_002/terrain-00.fbrb",
                "BundleTarget game:levels/ons_mp_002/terrain-00.fbrb"
            ]
        );
        // without a base layer: as before
        assert_eq!(
            block("levels/ons_mp_008/level-00.fbrb"),
            [
                "BundleTarget package:levels/ons_mp_008/level-00.fbrb",
                "BundleTarget game:levels/mp_common/level-00.fbrb"
            ]
        );
        assert!(
            !txt.contains("game:dist/"),
            "the base layer is not a bundle of its own"
        );
    }

    #[test]
    fn a_base_layer_is_listed_in_the_bundle_manifest() {
        let dir = std::env::temp_dir().join(format!("opfor-bm-ons-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let module = dir.join("modules").join("onslaught");
        for rel in [
            "levels/ons_mp_002/level-00.fbrb",
            "dist/levels/ons_mp_002/level-00.fbrb",
            "dist/levels/ons_mp_002/terrain-00.fbrb",
            "levels/ons_mp_008/level-00.fbrb",
        ] {
            let p = module.join(rel.replace('/', "\\"));
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"x").unwrap();
        }
        let mf = ModuleManifest::parse_str("id = \"onslaught\"\nenabled = true\n", module).unwrap();
        let bm = dir.join("bundleManifest");
        let stock = "levels/mp_001/level\t00000000-0000-0000-0000-000000000000\t1\nlevels/ons_mp_002/terrain\t00000000-0000-0000-0000-000000000000\t1\n";
        fs::write(&bm, stock).unwrap();
        assert_eq!(
            merge_bundle_manifest(&bm, std::slice::from_ref(&mf)).unwrap(),
            1
        );
        let txt = fs::read_to_string(&bm).unwrap();
        // a second run adds nothing
        assert_eq!(merge_bundle_manifest(&bm, &[mf]).unwrap(), 0);
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(
            txt,
            format!("{stock}levels/ons_mp_002/level\t00000000-0000-0000-0000-000000000000\t1\n")
        );
    }

    #[test]
    fn each_era_gets_its_own_manifest_in_crlf() {
        let dir = std::env::temp_dir().join(format!("opfor-mft-era-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mk = |id: &str, rels: &[&str]| {
            let root = dir.join("modules").join(id);
            for rel in rels {
                let p = root.join(rel.replace('/', "\\"));
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(&p, b"x").unwrap();
            }
            ModuleManifest::parse_str(&format!("id = \"{id}\"\nenabled = true\n"), root).unwrap()
        };
        let mods = [
            mk(
                "bf1943",
                &[
                    "levels/wake_island/level-00.fbrb",
                    "menu/main/mainmenu-bf1943-x360.fbrb",
                ],
            ),
            mk("bfbc1", &["levels/mp_harbour_day1/level-00.fbrb"]),
            mk("onslaught", &["levels/ons_mp_002/level-00.fbrb"]),
        ];
        let stock = dir.join("package.mft");
        fs::write(&stock, "BundleSource game:levels/mp_001/level-00.fbrb\nBundleTarget package:levels/mp_001/level-00.fbrb\n").unwrap();
        let out = dir.join("cache").join("package.mft");
        merge_package_mft(&stock, &mods, &out).unwrap();
        let read = |n: &str| fs::read_to_string(dir.join("cache").join(n)).unwrap();
        let all = read("package.mft");
        let bfbc2 = read(era_mft_name(ModeId::Bfbc2));
        let ww2 = read(era_mft_name(ModeId::Bf1943));
        let bc1 = read(era_mft_name(ModeId::Bfbc1));
        let _ = fs::remove_dir_all(&dir);
        for t in [&all, &bfbc2, &ww2, &bc1] {
            assert!(
                t.split("\r\n")
                    .all(|l| !l.contains('\n') && !l.contains('\r')),
                "CRLF only"
            );
            assert!(
                !t.contains("mainmenu-bf1943-x360"),
                "served as mainmenu-00, not registered"
            );
            assert!(
                t.contains("levels/ons_mp_002/level-00.fbrb"),
                "era-neutral modules in every era"
            );
        }
        assert!(!bfbc2.contains("ww2_common") && !bfbc2.contains("mp_harbour"));
        assert!(
            ww2.contains("BundleTarget package:levels/ww2_common/level-00.fbrb")
                && !ww2.contains("mp_harbour")
        );
        assert!(bc1.contains("mp_harbour_day1") && !bc1.contains("ww2_common"));
        assert!(all.contains("ww2_common") && all.contains("mp_harbour_day1"));
        assert_eq!(to_crlf("a\nb\r\nc"), "a\r\nb\r\nc");
    }

    /// BF43-ERA-02: BF1943+'s manifest registers Vanilla's bundles and its own (the same names, stacked by BF1943's
    /// rules); Vanilla's never names the BF1943+ module, and without that module there is no BF1943+ manifest.
    #[test]
    fn bf1943_plus_gets_its_own_manifest_on_vanillas() {
        let dir = std::env::temp_dir().join(format!("opfor-mft-plus-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mk = |id: &str, rels: &[&str]| {
            let root = dir.join("modules").join(id);
            for rel in rels {
                let p = root.join(rel.replace('/', "\\"));
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(&p, b"x").unwrap();
            }
            ModuleManifest::parse_str(&format!("id = \"{id}\"\nenabled = true\n"), root).unwrap()
        };
        let vanilla = mk(
            "bf1943",
            &[
                "levels/wake_island_s/level-00.fbrb",
                "levels/wake_island_s/terrain-00.fbrb",
            ],
        );
        let plus = mk("bf1943plus", &["levels/wake_island_s/level-00.fbrb"]);
        assert_eq!(plus.era_id(), Some(EraId::Bf1943Plus));
        assert_eq!(plus.mode_id(), Some(ModeId::Bf1943));
        let stock = dir.join("package.mft");
        fs::write(&stock, "BundleSource game:levels/mp_001/level-00.fbrb\n").unwrap();
        let out = dir.join("cache").join("package.mft");
        let read = |n: &str| fs::read_to_string(dir.join("cache").join(n)).ok();

        merge_package_mft(&stock, std::slice::from_ref(&vanilla), &out).unwrap();
        let only_vanilla = read(era_id_mft_name(EraId::Bf1943)).unwrap();
        assert!(read(era_id_mft_name(EraId::Bf1943Plus)).is_none());

        merge_package_mft(&stock, &[vanilla, plus], &out).unwrap();
        let v = read(era_id_mft_name(EraId::Bf1943)).unwrap();
        let p = read(era_id_mft_name(EraId::Bf1943Plus)).unwrap();
        assert_eq!(
            v, only_vanilla,
            "installing BF1943+ leaves Vanilla's manifest alone"
        );
        // the same bundle names, each once, stacked on ww2_common as BF1943's levels are
        assert_eq!(p, v);
        assert_eq!(
            p.matches("BundleSource game:levels/wake_island_s/level-00.fbrb")
                .count(),
            1
        );
        assert!(p.contains("BundleTarget package:levels/ww2_common/level-00.fbrb"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_manifest_fields() {
        let txt = r#"
id = "bfbc1"
name = "Battlefield: Bad Company"
era_order = 3
enabled = true
kit_count = 5
label = "BFBC2BC1"
"#;
        let mf = ModuleManifest::parse_str(txt, PathBuf::from("modules/bfbc1")).unwrap();
        assert_eq!(mf.id, "bfbc1");
        assert_eq!(mf.era_order, 3);
        assert_eq!(mf.kit_count, 5);
        assert_eq!(mf.mode_id(), Some(ModeId::Bfbc1));
    }
}
