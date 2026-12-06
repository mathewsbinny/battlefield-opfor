//! Stamp real era `MatchmakingModID` tags onto ported console `LevelDescription` partitions
//! (`ERA-TAGS` / `ERA-NAT-1` / `ERA-NAT-3`).
//!
//! Ported BFBC1 and BF1943 level descriptions were originally cloned from BFBC2 donor descriptions
//! and therefore carried `MatchmakingModID = BC2`. `opfor-host`'s `detour_parse_game_mod`
//! (`0x008FF330`) and `opfor-vfs`'s `ModeId::from_level_tag` natively parse all four era tags:
//! - `BC2` (BFBC2)
//! - `VIETNAM` (BFBC2: Vietnam)
//! - `PACIFIC` (BF1943 — 4 levels)
//! - `BC1` (BFBC1 — 15 levels: 8 MP + 7 SP)
//!
//! This module stamps `BC1` on all 15 BFBC1 levels and `PACIFIC` on all 4 BF1943 levels across
//! both `LevelDescriptionAsset.Description` (`levels/<lv>_description.dbx`) and
//! `LevelData.LevelDescription` (`levels/<lv>.dbx`) in the level bundles and startup bundles,
//! leaving stock BFBC2 and Vietnam entries untouched.
//!
//! In the BF1943 level bundles it also writes BF1943 Vanilla's kit set (`opfor_vfs::kitsets`, BF43-FIX-03): the
//! teams list BF1943's own three kits, whose names BF1943's deploy screen matches (`kits1943`). Every weapon of
//! either BF1943 kit set gets its weapon presentation entry in the BF1943 startup's `Menu/shared_config`
//! (`weapons1943`, BF43-FIX-11). Vanilla's kit weapons carry BF1943's own values (ammo, damage, sway, zoom, read from
//! the player's levels-common); BF1943+ gets the rebuild's BFBC2-convention values back from each level's `.ww2base`
//! (`weaponvalues1943`, BF43-FIX-05).

use std::path::{Path, PathBuf};

use x360_frostbite::dbx::TEXT;
use x360_frostbite::dbx::edit::{EditDbx, NodeId};

use crate::bfbc1::{flag_val, read_fbrb, write_fbrb};
use crate::kits1943::apply_kit_set;
use crate::weaponvalues1943::{Source, apply_vanilla_values, restore_base_values};
use opfor_vfs::kitsets::KitSet;

/// The 15 ported BFBC1 levels (8 MP + 7 SP) that carry `MatchmakingModID = BC1`.
pub const BFBC1_LEVELS: [&str; 15] = [
    "mp_beachhead_day1",
    "mp_beachhead_day2",
    "mp_harbour_day1",
    "mp_harbour_day2",
    "mp_ignition_day1",
    "mp_ignition_day2",
    "mp_monastery_day1",
    "mp_monastery_day2",
    "sp_01_greenacres",
    "sp_02_traitor_of_zabograd",
    "sp_03_crossroads",
    "sp_05_par_for_the_course",
    "sp_06_hot_zone",
    "sp_07_pow",
    "sp_08_ghost_town",
];

/// The 4 ported BF1943 levels that carry `MatchmakingModID = PACIFIC`.
pub const BF1943_LEVELS: [&str; 4] = [
    "coral_sea",
    "guadal_canal",
    "iwo_jima_s",
    "wake_island_s",
];

/// Return the canonical `MatchmakingModID` era tag (`"BC1"` or `"PACIFIC"`) for a bundle entry
/// path (`levels/<lv>.dbx` or `levels/<lv>_description.dbx`), or `None` for stock BFBC2 / Vietnam
/// or non-level entries.
#[must_use]
pub fn era_tag_for_level_entry(entry_name: &str) -> Option<&'static str> {
    let lower = entry_name.replace('\\', "/").to_ascii_lowercase();
    let rest = lower.strip_prefix("levels/")?;
    let stem = rest.strip_suffix(".dbx")?;
    let level = stem.strip_suffix("_description").unwrap_or(stem);
    if BFBC1_LEVELS.contains(&level) {
        Some("BC1")
    } else if BF1943_LEVELS.contains(&level) {
        Some("PACIFIC")
    } else {
        None
    }
}

/// Every `Description` (under `*.LevelDescriptionAsset`) or `LevelDescription` (under
/// `*.LevelData`) complex in the partition.
fn description_complexes(d: &EditDbx) -> Vec<NodeId> {
    let mut out = Vec::new();
    for inst in d.instances() {
        let ty = d.attr(inst, b"type").unwrap_or_default();
        if ty.ends_with(b".LevelDescriptionAsset")
            && let Some(desc) = d.child(inst, b"Description")
        {
            out.push(desc);
        } else if ty.ends_with(b".LevelData")
            && let Some(desc) = d.child(inst, b"LevelDescription")
        {
            out.push(desc);
        }
    }
    out
}

/// Ensure every `LevelDescription` / `Description` complex in a binary DBX partition has
/// `<field name="MatchmakingModID">{expected_tag}</field>`.
///
/// Returns `Ok(None)` when the partition is already stamped with `expected_tag` (zero-drift),
/// or `Ok(Some(bytes))` with the updated binary DBX when modified.
pub fn set_matchmaking_mod_id(dbx: &[u8], expected_tag: &str) -> Result<Option<Vec<u8>>, String> {
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("dbx parse: {e}"))?;
    let descs = description_complexes(&d);
    if descs.is_empty() {
        return Ok(None);
    }
    let want = expected_tag.as_bytes();
    let mut changed = false;
    for desc in descs {
        if let Some(field) = d.child(desc, b"MatchmakingModID") {
            if d.text(field) != Some(want) {
                d.set_text(field, want)
                    .map_err(|e| format!("set MatchmakingModID: {e}"))?;
                changed = true;
            }
        } else {
            let field = d.new_node(
                b"field",
                TEXT,
                &[(b"name", b"MatchmakingModID")],
                want,
                Vec::new(),
            );
            d.children_mut(desc)
                .map_err(|e| format!("append MatchmakingModID: {e}"))?
                .push(field);
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    d.write()
        .map(Some)
        .map_err(|e| format!("dbx write: {e}"))
}

/// Clear the donor's `LoadingMovie` reference (`ref="null"`) in every `LevelDescriptionAsset.Description` of
/// the partition (VR4-BF43-1).
///
/// BF1943's own level descriptions (`levels/<lv>_description.dbx` in the Xbox 360 `ui/multiplayer-00.fbrb`)
/// carry no loading movie: their loading screen is the `LoadingScreens` still (`load_image_<lv>`). The BFBC2 donor
/// the descriptions are cloned from (`MP_012CQ`, `xenolith register-level`) names
/// `levels/mp_012/ui/mp12_cq`, a Bink movie in MP_012's own bundles, which no BF1943 session mounts. The loading
/// screen opens it (0x920220 -> 0x919020 -> 0xF82100 -> the movie resource's open 0x982B00) and builds its Bink
/// player (0x9803F0) on the null stream it gets: a null read at 0x980480, 2 s into every BF1943 level load. BFBC1's
/// port clears the same donor field (`port.rs`).
///
/// Returns `Ok(None)` when no description names a movie, `Ok(Some(bytes))` with the updated binary DBX otherwise.
pub fn clear_loading_movie(dbx: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("dbx parse: {e}"))?;
    let mut changed = false;
    for inst in d.instances() {
        let ty = d.attr(inst, b"type").unwrap_or_default();
        if !ty.ends_with(b".LevelDescriptionAsset") {
            continue;
        }
        let Some(desc) = d.child(inst, b"Description") else {
            continue;
        };
        let Some(field) = d.child(desc, b"LoadingMovie") else {
            continue;
        };
        if d.attr(field, b"ref").is_some_and(|r| r != b"null") {
            d.set_attr(field, b"ref", b"null")
                .map_err(|e| format!("clear LoadingMovie: {e}"))?;
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    d.write().map(Some).map_err(|e| format!("dbx write: {e}"))
}

/// The era fix-ups of one console level entry: its `MatchmakingModID` tag and, for BF1943, no donor loading movie
/// ([`clear_loading_movie`]). `Ok(None)` when the entry already has both.
pub fn fix_level_entry(dbx: &[u8], tag: &str) -> Result<Option<Vec<u8>>, String> {
    let stamped = set_matchmaking_mod_id(dbx, tag)?;
    if tag != "PACIFIC" {
        return Ok(stamped);
    }
    let base = stamped.as_deref().unwrap_or(dbx);
    match clear_loading_movie(base)? {
        Some(cleared) => Ok(Some(cleared)),
        None => Ok(stamped),
    }
}

/// BF43-FIX-06: the title keys of each BF1943 level's own description (`Description.Name` / `Description` of
/// `levels/<lv>_description.dbx` in its Xbox 360 `ui/multiplayer-00.fbrb`; the installed localization holds them).
/// `xenolith register-level` cloned the descriptions from BFBC2's `MP_012CQ`, so installs made before FIX-06 load
/// every BF1943 level as `MP_012_NAME` (PORT VALDEZ). `port-bf1943` now reads them from the Xbox data
/// (`register-level --desc-from`); this table repairs the installs already made, and the two agree.
pub const BF1943_TITLES: [(&str, &str, &str); 4] = [
    ("coral_sea", "CORALSEA2", ""),
    ("guadal_canal", "GUADALCANAL2", ""),
    ("iwo_jima_s", "IWOJIMA2", ""),
    ("wake_island_s", "WAKEISLAND2", ""),
];

/// A BF1943 level description entry's own title keys (`levels/<lv>_description.dbx`), from [`BF1943_TITLES`].
#[must_use]
pub fn bf1943_title(entry_name: &str) -> Option<(&'static str, &'static str)> {
    let lower = entry_name.replace('\\', "/").to_ascii_lowercase();
    let level = lower
        .strip_prefix("levels/")?
        .strip_suffix("_description.dbx")?;
    BF1943_TITLES
        .iter()
        .find(|(lv, ..)| *lv == level)
        .map(|(_, name, desc)| (*name, *desc))
}

/// `Description.Name` / `Description.Description` of every `LevelDescriptionAsset` set to `name` / `description`.
/// `Ok(None)` when they already are.
pub fn set_title(dbx: &[u8], name: &str, description: &str) -> Result<Option<Vec<u8>>, String> {
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("dbx parse: {e}"))?;
    let mut changed = false;
    for inst in d.instances() {
        let ty = d.attr(inst, b"type").unwrap_or_default();
        if !ty.ends_with(b".LevelDescriptionAsset") {
            continue;
        }
        let Some(desc) = d.child(inst, b"Description") else {
            continue;
        };
        for (field, value) in [(&b"Name"[..], name), (&b"Description"[..], description)] {
            if let Some(f) = d.child(desc, field)
                && d.kind(f) == TEXT
                && d.text(f) != Some(value.as_bytes())
            {
                d.set_text(f, value.as_bytes()).map_err(|e| {
                    format!("set Description.{}: {e}", String::from_utf8_lossy(field))
                })?;
                changed = true;
            }
        }
    }
    if !changed {
        return Ok(None);
    }
    d.write().map(Some).map_err(|e| format!("dbx write: {e}"))
}

/// [`fix_level_entry`], and a BF1943 description's own title ([`bf1943_title`], BF43-FIX-06).
pub fn fix_named_level_entry(
    entry_name: &str,
    dbx: &[u8],
    tag: &str,
) -> Result<Option<Vec<u8>>, String> {
    let fixed = fix_level_entry(dbx, tag)?;
    let Some((name, desc)) = bf1943_title(entry_name).filter(|_| tag == "PACIFIC") else {
        return Ok(fixed);
    };
    match set_title(fixed.as_deref().unwrap_or(dbx), name, desc)? {
        Some(titled) => Ok(Some(titled)),
        None => Ok(fixed),
    }
}

#[derive(Debug, Default)]
pub struct BundleReport {
    pub checked: usize,
    pub already_ok: usize,
    pub updated: usize,
    pub mismatches: Vec<String>,
}

/// The values a BF1943 level's kit weapons get with its kit set (BF43-FIX-05).
pub enum WeaponValues<'a> {
    /// BF1943 Vanilla: BF1943's own values, from the player's levels-common.
    Vanilla(&'a Source),
    /// BF1943+ (the Pacific set): the WW2 rebuild's values, from the level's `.ww2base`.
    Base,
}

/// Stamp (or check) all matching console level DBX entries inside a single `.fbrb` bundle, and write `kits` (an
/// era's kit set, BF43-FIX-03) into its teams and soldiers and `weapons` into its kit weapons when given.
pub fn stamp_bundle(
    bundle_path: &Path,
    filter_tag: Option<&str>,
    check: bool,
    kits: Option<&KitSet>,
    weapons: Option<&WeaponValues<'_>>,
) -> Result<BundleReport, String> {
    let (ver, mut entries) = read_fbrb(bundle_path)?;
    let mut rep = BundleReport::default();
    let mut dirty = false;

    for e in &mut entries {
        let Some(tag) = era_tag_for_level_entry(&e.name) else {
            continue;
        };
        if let Some(ft) = filter_tag
            && tag != ft
        {
            continue;
        }
        rep.checked += 1;
        match fix_named_level_entry(&e.name, &e.data, tag) {
            Ok(Some(bytes)) => {
                rep.updated += 1;
                if check {
                    rep.mismatches
                        .push(format!("{}:{} (want {tag})", bundle_path.display(), e.name));
                } else {
                    e.data = bytes;
                    dirty = true;
                }
            }
            Ok(None) => {
                rep.already_ok += 1;
            }
            Err(err) => {
                return Err(format!("{}:{}: {err}", bundle_path.display(), e.name));
            }
        }
    }

    if let Some(set) = kits {
        let k = apply_kit_set(&mut entries, set)
            .map_err(|e| format!("{}: kit set {}: {e}", bundle_path.display(), set.id))?;
        rep.checked += k.updated + k.already_ok;
        rep.already_ok += k.already_ok;
        rep.updated += k.updated;
        if k.updated > 0 {
            if check {
                rep.mismatches.push(format!(
                    "{}: {} team / kit partitions differ from kit set {}",
                    bundle_path.display(),
                    k.updated,
                    set.id
                ));
            } else {
                dirty = true;
            }
        }
    }

    if let Some(w) = weapons {
        let (what, v) = match w {
            WeaponValues::Vanilla(src) => (
                "BF1943's own values",
                apply_vanilla_values(&mut entries, src, check)
                    .map_err(|e| format!("{}: weapon values: {e}", bundle_path.display()))?,
            ),
            WeaponValues::Base => {
                let base = bundle_path.with_extension("fbrb.ww2base");
                if base.is_file() {
                    let (_, b) = read_fbrb(&base)?;
                    (
                        "the .ww2base values",
                        restore_base_values(&mut entries, &b, check),
                    )
                } else {
                    eprintln!(
                        "  warning: {}: no .ww2base, the kit weapons keep their values",
                        bundle_path.display()
                    );
                    (
                        "the .ww2base values",
                        crate::weaponvalues1943::ValueReport::default(),
                    )
                }
            }
        };
        rep.checked += v.updated + v.already_ok;
        rep.already_ok += v.already_ok;
        rep.updated += v.updated;
        if v.updated > 0 {
            if check {
                rep.mismatches.push(format!(
                    "{}: {} kit weapon partitions differ from {what}",
                    bundle_path.display(),
                    v.updated
                ));
            } else {
                dirty = true;
                println!(
                    "  [weapons] {}: {} kit weapon partitions given {what}",
                    bundle_path.display(),
                    v.updated
                );
            }
        }
    }

    if dirty && !check {
        write_fbrb(bundle_path, ver, &entries, true)?;
    }
    Ok(rep)
}

#[derive(Debug, Default)]
pub struct RunReport {
    pub bundles_scanned: usize,
    pub entries_checked: usize,
    pub entries_ok: usize,
    pub entries_updated: usize,
    pub mismatches: Vec<String>,
}

fn collect_level_bundles(levels_dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(levels_dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path().join("level-00.fbrb"))
        .filter(|p| p.is_file())
        .collect();
    paths.sort();
    out.extend(paths);
}

/// Stamp (or verify with `check = true`) all console level bundles and startup bundles under
/// `opfor`. `filter_era` may be `None` (both eras), `Some("bfbc1")`, or `Some("bf1943")`.
///
/// BF1943's kit set (BF43-SETUP-03): `kit_set` (`bf1943-vanilla` or `bf1943-pacific`), or `None` for the one the
/// install records (`modules/bf1943/manifest.toml`, [`opfor_vfs::kitsets::installed_bf1943`]). Its kits go into the
/// BF1943 level bundles, its deploy screen into the BF1943 ingame bundles ([`crate::deploy1943`]), and its id and
/// kit count into the manifest.
pub fn stamp_root(
    opfor: &Path,
    filter_era: Option<&str>,
    check: bool,
    kit_set: Option<&str>,
) -> Result<RunReport, String> {
    let kit_set_id = match kit_set {
        Some(id) => opfor_vfs::kitsets::BF1943_KIT_SETS
            .into_iter()
            .find(|k| k.eq_ignore_ascii_case(id.trim()))
            .ok_or_else(|| {
                format!(
                    "unknown --kitset `{id}` (expected {})",
                    opfor_vfs::kitsets::BF1943_KIT_SETS.join(" or ")
                )
            })?,
        None => opfor_vfs::kitsets::installed_bf1943(opfor),
    };
    let filter_tag = match filter_era {
        None => None,
        Some("bfbc1") => Some("BC1"),
        Some("bf1943") => Some("PACIFIC"),
        Some(other) => {
            return Err(format!(
                "unknown --era `{other}` (expected bfbc1 or bf1943)"
            ));
        }
    };

    let mut targets: Vec<PathBuf> = Vec::new();
    let mut kit_targets: Vec<PathBuf> = Vec::new();
    if matches!(filter_era, None | Some("bfbc1")) {
        collect_level_bundles(&opfor.join("modules").join("bfbc1").join("levels"), &mut targets);
        let bc1_startup = opfor
            .join("modules")
            .join("bfbc1")
            .join("async")
            .join("startup-00.fbrb");
        if bc1_startup.is_file() {
            targets.push(bc1_startup);
        }
    }
    if matches!(filter_era, None | Some("bf1943")) {
        // the BF1943 kit set's kits: Vanilla's three a side (BF43-FIX-03) or the Pacific War's four (BF43-SETUP-03)
        collect_level_bundles(
            &opfor.join("modules").join("bf1943").join("levels"),
            &mut kit_targets,
        );
        targets.extend(kit_targets.iter().cloned());
        let ww2_startup = opfor
            .join("modules")
            .join("bf1943")
            .join("async")
            .join("startup-00.fbrb");
        if ww2_startup.is_file() {
            targets.push(ww2_startup);
        }
    }
    let cache_startup = opfor.join("cache").join("startup-00.fbrb");
    if cache_startup.is_file() {
        targets.push(cache_startup);
    }

    let set = opfor_vfs::kitsets::by_id(kit_set_id).ok_or("a shipped kit set")?;
    // the kit weapons' values: BF1943's own for Vanilla (the player's levels-common), the rebuild's for BF1943+
    let source = if kit_set_id == opfor_vfs::kitsets::BF1943_VANILLA && !kit_targets.is_empty() {
        match Source::find(opfor) {
            Some(p) => Some(Source::load(&p)?),
            None => {
                eprintln!(
                    "  warning: BF1943's levels-common (work/bf1943/extracted or modules/bf1943/ported) not found:                      Vanilla's kit weapons keep their values"
                );
                None
            }
        }
    } else {
        None
    };
    let weapons = match &source {
        Some(src) => Some(WeaponValues::Vanilla(src)),
        None if kit_set_id == opfor_vfs::kitsets::BF1943_VANILLA => None,
        None => Some(WeaponValues::Base),
    };
    let mut total = RunReport::default();
    for path in &targets {
        let kits = kit_targets.contains(path).then_some(&set);
        let w = if kits.is_some() {
            weapons.as_ref()
        } else {
            None
        };
        let rep = stamp_bundle(path, filter_tag, check, kits, w)?;
        total.bundles_scanned += 1;
        total.entries_checked += rep.checked;
        total.entries_ok += rep.already_ok;
        total.entries_updated += rep.updated;
        total.mismatches.extend(rep.mismatches);
    }
    if matches!(filter_era, None | Some("bf1943")) {
        // the kit set's deploy screen: BF1943's own for Vanilla, BFBC2's 4-card one for the Pacific War
        let d = crate::deploy1943::apply_deploy_screens(opfor, kit_set_id, check)?;
        total.bundles_scanned += d.updated + d.already_ok;
        total.entries_checked += d.updated + d.already_ok;
        total.entries_ok += d.already_ok;
        total.entries_updated += d.updated;
        total.mismatches.extend(d.mismatches);
        // every kit weapon of either set has its weapon presentation (name, picture) under its own name, or BFBC2's
        // deploy screen draws its slot empty (BF43-FIX-11); the same for both sets, so the switch leaves it be
        let w = crate::weapons1943::apply_weapon_presentation(opfor, &kit_targets, check)?;
        total.entries_checked += w.already_ok + w.added;
        total.entries_ok += w.already_ok;
        total.entries_updated += w.added;
        total.mismatches.extend(w.mismatches);
        for warning in &w.warnings {
            eprintln!("  warning: {warning}");
        }
        // the manifest names the installed kit set (the host's and launcher's kit count follow it)
        let manifest = opfor.join("modules").join("bf1943").join("manifest.toml");
        if let Ok(text) = std::fs::read_to_string(&manifest) {
            let want = opfor_vfs::kitsets::with_manifest_kit_set(&text, &set);
            if want != text {
                total.entries_updated += 1;
                if check {
                    total.mismatches.push(format!(
                        "{}: does not name kit set {kit_set_id}",
                        manifest.display()
                    ));
                } else {
                    xenolith_ledger::atomic::write(&manifest, &[want.as_bytes()])
                        .map_err(|e| format!("write {}: {e}", manifest.display()))?;
                }
            } else {
                total.entries_ok += 1;
            }
            total.entries_checked += 1;
        }
    }
    Ok(total)
}

/// `opfor-cli era-tags [--check] [--era bfbc1|bf1943] [--kitset bf1943-vanilla|bf1943-pacific] [--opfor <dir>]`
/// (`--kitset`: the BF1943 kit set to install; without it, the one the install records)
pub fn cmd_era_tags(default_root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let opfor = flag_val(args, "--opfor")
        .map_or_else(|| default_root.to_path_buf(), PathBuf::from);
    let era = flag_val(args, "--era").map(|p| p.to_string_lossy().to_ascii_lowercase());

    let kit_set = flag_val(args, "--kitset").map(|p| p.to_string_lossy().into_owned());
    let rep = stamp_root(&opfor, era.as_deref(), check, kit_set.as_deref())?;
    if check {
        println!(
            "era-tags --check: {} bundles scanned, {} entries checked, {} ok, {} mismatched",
            rep.bundles_scanned, rep.entries_checked, rep.entries_ok, rep.entries_updated
        );
        if !rep.mismatches.is_empty() {
            for m in &rep.mismatches {
                eprintln!("  mismatch: {m}");
            }
            return Err(format!(
                "{} level description(s) or BF1943 kit set parts differ from their era's (MatchmakingModID tag, kits, deploy screen, manifest)",
                rep.mismatches.len()
            ));
        }
    } else {
        println!(
            "era-tags: {} bundles scanned, {} entries checked, {} already ok, {} updated",
            rep.bundles_scanned, rep.entries_checked, rep.entries_ok, rep.entries_updated
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use x360_frostbite::dbx::{self, DbxFile, Element};

    fn make_desc_dbx(inst_type: &str, complex_name: &str, mod_id: Option<&str>) -> Vec<u8> {
        let mut f = DbxFile::default();
        let mut children = Vec::new();
        children.push(Element::text(&mut f, "field", &[("name", "Name")], "Levels/Test"));
        if let Some(tag) = mod_id {
            children.push(Element::text(
                &mut f,
                "field",
                &[("name", "MatchmakingModID")],
                tag,
            ));
        }
        let desc = Element::container(&mut f, "complex", &[("name", complex_name)], children);
        let inst = Element::container(
            &mut f,
            "instance",
            &[("guid", "00000000-0000-0000-0000-000000000001"), ("type", inst_type)],
            vec![desc],
        );
        let part = Element::container(&mut f, "partition", &[], vec![inst]);
        f.roots.push(part);
        dbx::write(&f).expect("write test dbx")
    }

    #[test]
    fn classifies_all_19_console_levels_and_ignores_stock() {
        for lv in BFBC1_LEVELS {
            assert_eq!(
                era_tag_for_level_entry(&format!("levels/{lv}_description.dbx")),
                Some("BC1"),
                "{lv}"
            );
            assert_eq!(
                era_tag_for_level_entry(&format!("Levels/{lv}.dbx")),
                Some("BC1"),
                "{lv}"
            );
        }
        for lv in BF1943_LEVELS {
            assert_eq!(
                era_tag_for_level_entry(&format!("Levels/{lv}_description.dbx")),
                Some("PACIFIC"),
                "{lv}"
            );
            assert_eq!(
                era_tag_for_level_entry(&format!("levels/{lv}.dbx")),
                Some("PACIFIC"),
                "{lv}"
            );
        }
        for stock in [
            "levels/mp_001_description.dbx",
            "levels/mp_012gr.dbx",
            "levels/nam_mp_002_description.dbx",
            "levels/sp_01_greenacres/sublevel.dbx",
            "objects/weapons/m16.dbx",
        ] {
            assert_eq!(era_tag_for_level_entry(stock), None, "{stock}");
        }
    }

    #[test]
    fn stamps_existing_field_and_inserts_missing_field_idempotently() {
        // 1. Existing BC2 tag in LevelDescriptionAsset -> BC1
        let raw_asset = make_desc_dbx(
            "GameSharedResources.LevelDescriptionAsset",
            "Description",
            Some("BC2"),
        );
        let stamped = set_matchmaking_mod_id(&raw_asset, "BC1")
            .unwrap()
            .expect("should update BC2 -> BC1");
        let parsed = EditDbx::parse(&stamped).unwrap();
        let desc = parsed.child(parsed.instances()[0], b"Description").unwrap();
        let field = parsed.child(desc, b"MatchmakingModID").unwrap();
        assert_eq!(parsed.text(field), Some(&b"BC1"[..]));
        // Second pass is a zero-drift no-op
        assert_eq!(set_matchmaking_mod_id(&stamped, "BC1").unwrap(), None);

        // 2. Missing MatchmakingModID in LevelData.LevelDescription -> inserted as PACIFIC
        let raw_level = make_desc_dbx("GameSharedResources.LevelData", "LevelDescription", None);
        let stamped_lv = set_matchmaking_mod_id(&raw_level, "PACIFIC")
            .unwrap()
            .expect("should insert PACIFIC");
        let parsed_lv = EditDbx::parse(&stamped_lv).unwrap();
        let desc_lv = parsed_lv
            .child(parsed_lv.instances()[0], b"LevelDescription")
            .unwrap();
        let field_lv = parsed_lv.child(desc_lv, b"MatchmakingModID").unwrap();
        assert_eq!(parsed_lv.text(field_lv), Some(&b"PACIFIC"[..]));
        assert_eq!(set_matchmaking_mod_id(&stamped_lv, "PACIFIC").unwrap(), None);
    }

    /// A `LevelDescriptionAsset` partition as `xenolith register-level` clones it from MP_012CQ: tag `BC2` and the
    /// donor's `LoadingMovie` reference.
    fn make_donor_desc(inst_type: &str, movie_ref: &str) -> Vec<u8> {
        let mut f = DbxFile::default();
        let children = vec![
            Element::text(&mut f, "field", &[("name", "Name")], "Levels/WAKE_ISLAND_S"),
            Element::text(
                &mut f,
                "field",
                &[("name", "LoadingMovie"), ("ref", movie_ref)],
                "",
            ),
            Element::text(&mut f, "field", &[("name", "MatchmakingModID")], "BC2"),
        ];
        let desc = Element::container(&mut f, "complex", &[("name", "Description")], children);
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "00000000-0000-0000-0000-000000000002"),
                ("type", inst_type),
            ],
            vec![desc],
        );
        let part = Element::container(&mut f, "partition", &[], vec![inst]);
        f.roots.push(part);
        dbx::write(&f).expect("write test dbx")
    }

    fn loading_movie_ref(dbx: &[u8]) -> Vec<u8> {
        let d = EditDbx::parse(dbx).unwrap();
        let desc = d.child(d.instances()[0], b"Description").unwrap();
        let field = d.child(desc, b"LoadingMovie").unwrap();
        d.attr(field, b"ref").unwrap().to_vec()
    }

    #[test]
    fn bf1943_descriptions_lose_the_donor_loading_movie_idempotently() {
        let donor_ref = "levels/mp_012/ui/mp12_cq/178f1ad3-ccdd-455c-8337-7d7c5464b12f";
        let raw = make_donor_desc("GameSharedResources.LevelDescriptionAsset", donor_ref);
        assert_eq!(loading_movie_ref(&raw), donor_ref.as_bytes());

        let fixed = fix_level_entry(&raw, "PACIFIC")
            .unwrap()
            .expect("tag and movie both change");
        assert_eq!(loading_movie_ref(&fixed), b"null");
        let d = EditDbx::parse(&fixed).unwrap();
        let desc = d.child(d.instances()[0], b"Description").unwrap();
        let tag = d.child(desc, b"MatchmakingModID").unwrap();
        assert_eq!(d.text(tag), Some(&b"PACIFIC"[..]));
        // a second pass changes nothing
        assert_eq!(fix_level_entry(&fixed, "PACIFIC").unwrap(), None);

        // an already-tagged description whose only fault is the movie is still fixed
        let tagged = set_matchmaking_mod_id(&raw, "PACIFIC").unwrap().unwrap();
        let movie_only = fix_level_entry(&tagged, "PACIFIC")
            .unwrap()
            .expect("movie cleared");
        assert_eq!(loading_movie_ref(&movie_only), b"null");
    }

    #[test]
    fn bf1943_descriptions_get_their_own_title_idempotently() {
        let mut f = DbxFile::default();
        let children = vec![
            Element::text(&mut f, "field", &[("name", "Name")], "MP_012_NAME"),
            Element::text(&mut f, "field", &[("name", "Description")], "MP_012_DESC"),
            Element::text(&mut f, "field", &[("name", "MatchmakingModID")], "PACIFIC"),
        ];
        let desc = Element::container(&mut f, "complex", &[("name", "Description")], children);
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "00000000-0000-0000-0000-000000000004"),
                ("type", "GameSharedResources.LevelDescriptionAsset"),
            ],
            vec![desc],
        );
        let part = Element::container(&mut f, "partition", &[], vec![inst]);
        f.roots.push(part);
        let raw = dbx::write(&f).unwrap();

        assert_eq!(
            bf1943_title("Levels\\Wake_Island_S_description.dbx"),
            Some(("WAKEISLAND2", ""))
        );
        assert_eq!(bf1943_title("levels/wake_island_s.dbx"), None);
        assert_eq!(bf1943_title("levels/mp_012_description.dbx"), None);
        let fixed = fix_named_level_entry("levels/coral_sea_description.dbx", &raw, "PACIFIC")
            .unwrap()
            .expect("titled");
        let d = EditDbx::parse(&fixed).unwrap();
        let desc = d.child(d.instances()[0], b"Description").unwrap();
        assert_eq!(
            d.text(d.child(desc, b"Name").unwrap()),
            Some(&b"CORALSEA2"[..])
        );
        assert_eq!(
            d.text(d.child(desc, b"Description").unwrap()),
            Some(&b""[..])
        );
        assert_eq!(
            fix_named_level_entry("levels/coral_sea_description.dbx", &fixed, "PACIFIC").unwrap(),
            None
        );
        // the BFBC1 descriptions are not touched by the BF1943 table
        let bc1 = set_matchmaking_mod_id(&raw, "BC1").unwrap().unwrap();
        assert_eq!(
            fix_named_level_entry("levels/mp_01_description.dbx", &bc1, "BC1").unwrap(),
            None
        );
    }

    #[test]
    fn bfbc1_and_level_data_keep_their_loading_movie() {
        let donor_ref = "levels/mp_012/ui/mp12_gr/00000000-0000-0000-0000-000000000003";
        // BFBC1's port owns its own LoadingMovie handling (port.rs); era-tags only stamps BC1
        let raw = make_donor_desc("GameSharedResources.LevelDescriptionAsset", donor_ref);
        let fixed = fix_level_entry(&raw, "BC1").unwrap().expect("tag changes");
        assert_eq!(loading_movie_ref(&fixed), donor_ref.as_bytes());
        // the clear touches only LevelDescriptionAsset partitions
        let level_data = make_donor_desc("GameSharedResources.LevelData", donor_ref);
        assert_eq!(clear_loading_movie(&level_data).unwrap(), None);
        assert!(clear_loading_movie(&fixed).unwrap().is_some());
    }
}
