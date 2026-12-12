//! BF1943's kit weapons get their weapon presentation (BF43-FIX-11).
//!
//! BFBC2's deploy screen (`Menu/igm_mp`, the 4-card screen BF1943+ shows) fills a kit's weapon slots from
//! `extern.kitWeapons` / `kitPrimaryWeapon`: the HUD getter (0x778750 - 0x7788A2) builds one row per kit weapon
//! (0x94E260) keyed by the weapon's own `SoldierWeaponData.Name` and looks it up (0x93C4D0) in the shared UI config's
//! weapon map by `UIWeaponData.WeaponName` (the map 0x9381F0 builds from `Menu/shared_config`'s `WeaponData`; its
//! `UnlockID` map is the other lookup, 0x93C550). The row's name and picture come from the entry found; with none,
//! the slot draws empty (MENU-WPN-1: a ported weapon needs its own entry). Era 2 (BF1943) reads only the base
//! `WeaponData` list (the host's era table falls back to it, `rust_weapons_map`).
//!
//! The WW2 rebuild names its weapons for themselves (`WW2 Garand`, `WW2 TNT`, ...), names no `WeaponData` entry
//! has, so every BF1943 kit weapon slot was empty. [`apply_weapon_presentation`] gives each weapon either BF1943 kit
//! set carries an entry of its own in the BF1943 module's `Menu/shared_config` (`async/startup-00.fbrb`): a copy of
//! the entry of the weapon's `PersistentWeapon` (its `Persistence` reference's `Id`, the `UnlockID` the game's own
//! entries carry), with `WeaponName` set to the weapon's `Name`. The donor is looked up in the list of the weapon's
//! own source game first (`WeaponDataVietnam` for the Vietnam donors, `WeaponData` for the rest), then the other one,
//! so the Vietnam gadgets keep Vietnam's entries (TNT, blowtorch, syringe, mortar, M2). Live, the slots now show the
//! names, but the pictures (the Vietnam donors' too) still draw as white boxes: a separate gap. The entries are a property of
//! the module's weapons, not of the kit set: both sets use these weapons, and the kit-set switch leaves the startup
//! bundle as it is.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use opfor_vfs::kitsets::KitSet;
use x360_frostbite::dbx::edit::{EditDbx, NodeId};

use crate::bfbc1::{FbrbEntry, read_fbrb, write_fbrb};

/// The base weapon presentation list (the one era 2 reads).
const BASE_LIST: &[u8] = b"WeaponData";
/// Vietnam's weapon presentation list.
const VIETNAM_LIST: &[u8] = b"WeaponDataVietnam";

/// One kit weapon: its partition, its `SoldierWeaponData.Name` and its `PersistentWeapon.Id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeaponIdent {
    pub partition: String,
    pub name: String,
    pub unlock_id: String,
}

impl WeaponIdent {
    /// The donor lists to search, the weapon's own source game's first.
    fn donor_lists(&self) -> [&'static [u8]; 2] {
        if self
            .partition
            .replace('\\', "/")
            .to_ascii_lowercase()
            .contains("/vietnam/")
        {
            [VIETNAM_LIST, BASE_LIST]
        } else {
            [BASE_LIST, VIETNAM_LIST]
        }
    }
}

/// What [`apply_weapon_presentation`] did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PresentationReport {
    /// Kit weapons whose name already has an entry.
    pub already_ok: usize,
    /// Entries added (or, with `check`, missing).
    pub added: usize,
    /// `--check` findings.
    pub mismatches: Vec<String>,
    /// Kit weapons that could not be given an entry (a partition the install lacks, an unknown `PersistentWeapon`,
    /// no donor entry): left as they are, never invented.
    pub warnings: Vec<String>,
}

fn key(partition: &str) -> String {
    partition.replace('\\', "/").to_ascii_lowercase()
}

/// Every weapon partition either BF1943 kit set carries (weapons by slot and weapon unlocks), sorted, once each.
#[must_use]
pub fn kit_weapon_partitions(sets: &[KitSet]) -> Vec<String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for set in sets {
        for team in &set.teams {
            for kit in &team.kits {
                for p in kit
                    .weapons
                    .iter()
                    .map(|w| &w.partition)
                    .chain(kit.unlocks.iter().map(|u| &u.partition))
                {
                    out.entry(key(p)).or_insert_with(|| p.clone());
                }
            }
        }
    }
    out.into_values().collect()
}

fn text_of(d: &EditDbx, n: NodeId, field: &[u8]) -> Option<String> {
    d.child(n, field)
        .and_then(|f| d.text(f))
        .map(|t| String::from_utf8_lossy(t).into_owned())
}

/// A weapon partition's `SoldierWeaponData.Name` and its `Persistence` reference (`<partition>/<guid>`), or `None`
/// when it holds no weapon data.
///
/// # Errors
/// A partition that does not parse.
pub fn weapon_identity(dbx: &[u8]) -> Result<Option<(String, String)>, String> {
    let d = EditDbx::parse(dbx).map_err(|e| format!("dbx parse: {e}"))?;
    let Some(inst) = d.of_type(b".SoldierWeaponData").into_iter().next() else {
        return Ok(None);
    };
    let Some(name) = text_of(&d, inst, b"Name") else {
        return Ok(None);
    };
    let Some(r) = d
        .child(inst, b"Persistence")
        .and_then(|f| d.attr(f, b"ref"))
        .map(|r| String::from_utf8_lossy(r).into_owned())
        .filter(|r| r != "null")
    else {
        return Ok(None);
    };
    Ok(Some((name, r)))
}

/// The `Id` of the `PersistentWeapon` a `Persistence` reference (`<partition>/<guid>`) names, read from `entries`.
fn persistent_id(entries: &[FbrbEntry], index: &HashMap<String, usize>, r: &str) -> Option<String> {
    let r = key(r);
    let (partition, guid) = r.rsplit_once('/')?;
    let e = entries.get(*index.get(partition)?)?;
    let d = EditDbx::parse(&e.data).ok()?;
    let inst = d.instance(guid.as_bytes(), |g| g.to_ascii_uppercase())?;
    text_of(&d, inst, b"Id")
}

fn dbx_index(entries: &[FbrbEntry]) -> HashMap<String, usize> {
    entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            key(&e.name)
                .strip_suffix(".dbx")
                .map(|p| (p.to_string(), i))
        })
        .collect()
}

/// The `UISharedConfigAsset` instance and its list `list` (an array of `UIWeaponData` complexes).
fn weapon_list(d: &EditDbx, list: &[u8]) -> Option<NodeId> {
    let inst = d.of_type(b".UISharedConfigAsset").into_iter().next()?;
    d.child(inst, list)
}

fn items(d: &EditDbx, list: Option<NodeId>) -> Vec<NodeId> {
    list.and_then(|l| d.children(l))
        .map(<[NodeId]>::to_vec)
        .unwrap_or_default()
}

/// The `WeaponName` of each entry of the base list: what the engine's by-name weapon map holds for era 2.
///
/// # Errors
/// A shared config that does not parse.
pub fn presented_names(shared_config: &[u8]) -> Result<Vec<String>, String> {
    let d = EditDbx::parse(shared_config).map_err(|e| format!("shared_config: dbx parse: {e}"))?;
    let list = weapon_list(&d, BASE_LIST);
    Ok(items(&d, list)
        .into_iter()
        .filter_map(|it| text_of(&d, it, b"WeaponName"))
        .collect())
}

/// The shared config with an entry for each weapon in `weapons` whose name has none (`Ok((None, _))` when every one
/// has), and the weapons no donor was found for.
///
/// # Errors
/// A shared config that does not parse or write, or one without a `WeaponData` list.
pub fn add_weapon_presentation(
    shared_config: &[u8],
    weapons: &[WeaponIdent],
) -> Result<(Option<Vec<u8>>, Vec<String>), String> {
    let mut d =
        EditDbx::parse(shared_config).map_err(|e| format!("shared_config: dbx parse: {e}"))?;
    let base = weapon_list(&d, BASE_LIST).ok_or("shared_config: no WeaponData list")?;
    let mut present: Vec<String> = items(&d, Some(base))
        .into_iter()
        .filter_map(|it| text_of(&d, it, b"WeaponName"))
        .collect();
    let mut no_donor = Vec::new();
    let mut added = Vec::new();
    for w in weapons {
        if present.iter().any(|n| n == &w.name) {
            continue;
        }
        let donor = w.donor_lists().into_iter().find_map(|list| {
            items(&d, weapon_list(&d, list))
                .into_iter()
                .find(|&it| text_of(&d, it, b"UnlockID").as_deref() == Some(w.unlock_id.as_str()))
        });
        let Some(donor) = donor else {
            no_donor.push(format!(
                "{} ({}: unlock id {})",
                w.name, w.partition, w.unlock_id
            ));
            continue;
        };
        let copy = d.clone_node(donor);
        let field = d
            .child(copy, b"WeaponName")
            .ok_or("shared_config: a WeaponData entry without WeaponName")?;
        d.set_text(field, w.name.as_bytes())
            .map_err(|e| format!("shared_config: set WeaponName: {e}"))?;
        added.push(copy);
        present.push(w.name.clone());
    }
    if added.is_empty() {
        return Ok((None, no_donor));
    }
    d.children_mut(base)
        .map_err(|e| format!("shared_config: WeaponData: {e}"))?
        .extend(added);
    let out = d
        .write()
        .map_err(|e| format!("shared_config: write: {e}"))?;
    Ok((Some(out), no_donor))
}

/// The kit weapons' identities, read from the first of `level_bundles` holding each weapon partition and from
/// `startup` (the `PersistentWeapon` ids), in partition order, one per name.
fn kit_weapons(
    partitions: &[String],
    level_bundles: &[PathBuf],
    startup: &[FbrbEntry],
) -> Result<(Vec<WeaponIdent>, Vec<String>), String> {
    let startup_index = dbx_index(startup);
    let mut found: BTreeMap<String, (String, String)> = BTreeMap::new();
    for bundle in level_bundles {
        if found.len() == partitions.len() {
            break;
        }
        let (_, entries) = read_fbrb(bundle)?;
        let index = dbx_index(&entries);
        for p in partitions {
            let k = key(p);
            if found.contains_key(&k) {
                continue;
            }
            if let Some(&i) = index.get(&k)
                && let Some(id) = weapon_identity(&entries[i].data)
                    .map_err(|e| format!("{}:{p}: {e}", bundle.display()))?
            {
                found.insert(k, id);
            }
        }
    }
    let mut out: Vec<WeaponIdent> = Vec::new();
    let mut problems = Vec::new();
    for p in partitions {
        let Some((name, r)) = found.get(&key(p)) else {
            problems.push(format!("{p}: not in any BF1943 level bundle"));
            continue;
        };
        let Some(unlock_id) = persistent_id(startup, &startup_index, r) else {
            problems.push(format!(
                "{p}: its PersistentWeapon {r} is not in the startup bundle"
            ));
            continue;
        };
        if out.iter().any(|w| &w.name == name) {
            continue;
        }
        out.push(WeaponIdent {
            partition: p.clone(),
            name: name.clone(),
            unlock_id,
        });
    }
    Ok((out, problems))
}

/// Give (or with `check`, verify) every weapon of BF1943 Vanilla's kit set a weapon presentation entry in the BF1943
/// module's `Menu/shared_config` (`modules/bf1943/async/startup-00.fbrb`), reading the weapons from
/// `level_bundles`. Nothing to do without that startup bundle. Since BF43-ERA-01 Vanilla's startup gets Vanilla's
/// weapons only; BF1943+'s overlay copy gets the Pacific War's ([`apply_weapon_presentation_to`], BF43-ERA-02).
///
/// # Errors
/// A bundle or partition that cannot be read or written.
pub fn apply_weapon_presentation(
    opfor: &Path,
    level_bundles: &[PathBuf],
    check: bool,
) -> Result<PresentationReport, String> {
    let startup = opfor
        .join("modules")
        .join("bf1943")
        .join("async")
        .join("startup-00.fbrb");
    apply_weapon_presentation_to(
        &startup,
        &[opfor_vfs::kitsets::bf1943_vanilla()],
        level_bundles,
        check,
    )
}

/// [`apply_weapon_presentation`] for the weapons of `sets`, into the startup bundle `startup`.
///
/// # Errors
/// A bundle or partition that cannot be read or written.
pub fn apply_weapon_presentation_to(
    startup: &Path,
    sets: &[KitSet],
    level_bundles: &[PathBuf],
    check: bool,
) -> Result<PresentationReport, String> {
    let mut rep = PresentationReport::default();
    if !startup.is_file() || level_bundles.is_empty() {
        return Ok(rep);
    }
    let partitions = kit_weapon_partitions(sets);
    let (ver, mut entries) = read_fbrb(startup)?;
    let (weapons, problems) = kit_weapons(&partitions, level_bundles, &entries)?;
    let label = startup.display().to_string();
    rep.warnings
        .extend(problems.into_iter().map(|p| format!("{label}: {p}")));
    let Some(sc) = entries
        .iter()
        .position(|e| key(&e.name) == "menu/shared_config.dbx")
    else {
        rep.mismatches
            .push(format!("{label}: no Menu/shared_config.dbx"));
        return Ok(rep);
    };
    let names = presented_names(&entries[sc].data)?;
    let (new, no_donor) = add_weapon_presentation(&entries[sc].data, &weapons)?;
    rep.already_ok = weapons.iter().filter(|w| names.contains(&w.name)).count();
    // the ones an entry can be made for (a weapon without a donor is a warning, not a mismatch)
    let missing = weapons.len() - rep.already_ok - no_donor.len();
    rep.warnings.extend(
        no_donor
            .into_iter()
            .map(|w| format!("{label}: no weapon presentation donor for {w}")),
    );
    if let Some(bytes) = new {
        rep.added = missing;
        if check {
            rep.mismatches.push(format!(
                "{label}: Menu/shared_config has no weapon presentation for {missing} BF1943 kit weapon(s)"
            ));
        } else {
            entries[sc].data = bytes;
            write_fbrb(startup, ver, &entries, true)?;
        }
    }
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use x360_frostbite::dbx::{self, DbxFile, Element};

    fn entry(f: &mut DbxFile, name: &str, unlock: &str, texture: &str) -> Element {
        let kids = vec![
            Element::text(f, "field", &[("name", "WeaponName")], name),
            Element::text(f, "field", &[("name", "UnlockID")], unlock),
            // the picture is a reference, as DICE's entries hold it
            Element::text(f, "field", &[("ref", texture), ("name", "Texture")], ""),
            Element::text(
                f,
                "field",
                &[("name", "NameSID")],
                &format!("NAME_{unlock}"),
            ),
        ];
        Element::container(f, "complex", &[], kids)
    }

    /// A `UISharedConfigAsset` like the BF1943 module's: the base list with BFBC2's Garand and C4, Vietnam's with
    /// its TNT under the same unlock id as the C4.
    fn shared_config() -> Vec<u8> {
        let mut f = DbxFile::default();
        let base = vec![
            entry(&mut f, "Garand", "m1", "awards/images/garand/0001"),
            entry(&mut f, "DTN-4", "c4", "awards/images/c4/0002"),
        ];
        let nam = vec![entry(&mut f, "TNTV", "c4", "awards/images/tntv/0003")];
        let base = Element::container(&mut f, "array", &[("name", "WeaponData")], base);
        let nam = Element::container(&mut f, "array", &[("name", "WeaponDataVietnam")], nam);
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "110552A8-4B59-42E3-A8B1-DC5A97521F9D"),
                ("type", "GameSharedResources.UISharedConfigAsset"),
            ],
            vec![base, nam],
        );
        let part = Element::container(&mut f, "partition", &[], vec![inst]);
        f.roots.push(part);
        dbx::write(&f).expect("write test dbx")
    }

    fn ident(partition: &str, name: &str, id: &str) -> WeaponIdent {
        WeaponIdent {
            partition: partition.into(),
            name: name.into(),
            unlock_id: id.into(),
        }
    }

    fn entry_of(sc: &[u8], name: &str) -> Option<(String, String)> {
        let d = EditDbx::parse(sc).unwrap();
        items(&d, weapon_list(&d, BASE_LIST))
            .into_iter()
            .find(|&it| text_of(&d, it, b"WeaponName").as_deref() == Some(name))
            .map(|it| {
                let tex = d
                    .child(it, b"Texture")
                    .and_then(|t| d.attr(t, b"ref"))
                    .unwrap();
                (
                    text_of(&d, it, b"UnlockID").unwrap(),
                    String::from_utf8_lossy(tex).into_owned(),
                )
            })
    }

    /// BF43-FIX-11: the WW2 weapons' own names had no entry, so the by-name lookup (0x93C4D0) found nothing and
    /// BF1943+'s deploy screen drew every kit weapon slot empty; each gets its donor's entry under its own name.
    #[test]
    fn kit_weapons_get_an_entry_under_their_own_name() {
        let sc = shared_config();
        let weapons = [
            ident(
                "Objects/Weapons/Handheld/Beach/M1Garand/M1Garand_WW2",
                "WW2 Garand",
                "m1",
            ),
            ident(
                "Objects/Weapons/Handheld/Vietnam/NAM_Gadget_TNT/NAM_Gadget_TNT_WW2",
                "WW2 TNT",
                "c4",
            ),
        ];
        // the defect: neither name is presented
        let before = presented_names(&sc).unwrap();
        assert!(!before.iter().any(|n| n == "WW2 Garand" || n == "WW2 TNT"));

        let (out, no_donor) = add_weapon_presentation(&sc, &weapons).unwrap();
        assert!(no_donor.is_empty());
        let out = out.expect("entries added");
        assert_eq!(
            presented_names(&out).unwrap(),
            ["Garand", "DTN-4", "WW2 Garand", "WW2 TNT"]
        );
        // a BFBC2-sourced weapon takes BFBC2's entry, a Vietnam donor's Vietnam's (its own picture)
        assert_eq!(
            entry_of(&out, "WW2 Garand").unwrap(),
            ("m1".into(), "awards/images/garand/0001".into())
        );
        assert_eq!(
            entry_of(&out, "WW2 TNT").unwrap(),
            ("c4".into(), "awards/images/tntv/0003".into())
        );
        // the donors are left as they were
        assert_eq!(
            entry_of(&out, "Garand").unwrap(),
            ("m1".into(), "awards/images/garand/0001".into())
        );

        // idempotent: a second run changes nothing
        let (again, _) = add_weapon_presentation(&out, &weapons).unwrap();
        assert!(again.is_none());
    }

    #[test]
    fn a_weapon_without_a_donor_is_reported_not_invented() {
        let sc = shared_config();
        let (out, no_donor) =
            add_weapon_presentation(&sc, &[ident("Objects/X/Y", "WW2 Nothing", "zz")]).unwrap();
        assert!(out.is_none());
        assert_eq!(no_donor.len(), 1);
        assert!(no_donor[0].contains("WW2 Nothing"));
    }

    #[test]
    fn both_kit_sets_weapons_are_collected_once() {
        let sets: Vec<KitSet> = opfor_vfs::kitsets::BF1943_KIT_SETS
            .iter()
            .filter_map(|id| opfor_vfs::kitsets::by_id(id))
            .collect();
        let parts = kit_weapon_partitions(&sets);
        let lower: Vec<String> = parts.iter().map(|p| key(p)).collect();
        let mut dedup = lower.clone();
        dedup.dedup();
        assert_eq!(lower, dedup, "sorted, once each");
        for p in [
            "objects/weapons/handheld/beach/m1garand/m1garand_ww2",
            "objects/weapons/handheld/vietnam/nam_gadget_tnt/nam_gadget_tnt_ww2",
            "objects/weapons/handheld/vietnam/nam_smg_ppsh/nam_smg_ppsh_ww2",
        ] {
            assert!(lower.iter().any(|l| l == p), "{p}");
        }
    }

    #[test]
    fn weapon_identity_reads_name_and_persistence() {
        let mut f = DbxFile::default();
        let kids = vec![
            Element::text(&mut f, "field", &[("name", "Name")], "WW2 Garand"),
            Element::text(
                &mut f,
                "field",
                &[
                    (
                        "ref",
                        "persistence/weapons/c3d43a19-e664-40ae-aca8-a1a80211ccb6",
                    ),
                    ("name", "Persistence"),
                ],
                "",
            ),
        ];
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "3B95A0DB-C458-5192-934F-A77FEA946389"),
                ("type", "GameSharedResources.SoldierWeaponData"),
            ],
            kids,
        );
        let part = Element::container(&mut f, "partition", &[], vec![inst]);
        f.roots.push(part);
        let bytes = dbx::write(&f).unwrap();
        assert_eq!(
            weapon_identity(&bytes).unwrap(),
            Some((
                "WW2 Garand".into(),
                "persistence/weapons/c3d43a19-e664-40ae-aca8-a1a80211ccb6".into()
            ))
        );
    }
}
