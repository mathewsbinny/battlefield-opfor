//! BF1943's kits in the installed BF1943 level bundles (BF43-FIX-03).
//!
//! BF1943's own deploy screen (`Menu/igm_mp_cq`, ported from the Xbox 360 HUD bundle) builds its kit list from
//! `extern.kits`, which the HUD getter answers (case 0x778553) with one `[SoldierEntityData.Name, index]` pair per
//! kit of the player's `TeamData`. The movie keeps only the names `Infantry`, `Rifleman` and `Scout` (BF1943's own
//! kits' names) and sends `selectKit(<index>)` from them. The levels installed from the retired Pacific War carry its
//! four BFBC2-style kits (`KIT_ASSAULT_NAM`, `KIT_ENGINEER_NAM`, `KIT_MEDIC_NAM`, `KIT_RECON_NAM`), none of which the
//! movie knows: its kit list stays empty and it sends `selectKit('undefined')`.
//!
//! [`apply_kit_set`] writes an era's kit set ([`opfor_vfs::kitsets`]) into one level bundle: each kit's soldier
//! partition gets the kit's name, its weapons by slot and no weapon unlocks, and each team's `Kits` list becomes the
//! set's kits in order. Idempotent: a bundle already holding the set is left as it is.

use std::collections::HashMap;

use opfor_vfs::kitsets::{Kit, KitSet, KitTeam, WEAPON_SLOTS};
use x360_frostbite::dbx::edit::{EditDbx, NodeId};

use crate::bfbc1::FbrbEntry;

/// What [`apply_kit_set`] did to one bundle.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct KitReport {
    /// Teams of the set found in the bundle.
    pub teams: usize,
    /// Partitions (teams and soldiers) changed.
    pub updated: usize,
    /// Partitions already as the set has them.
    pub already_ok: usize,
}

fn key(partition: &str) -> String {
    partition.replace('\\', "/").to_ascii_lowercase()
}

/// The bundle's entry index of each `.dbx` partition, by lower-case partition name.
fn dbx_index(entries: &[FbrbEntry]) -> HashMap<String, usize> {
    entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let name = key(&e.name);
            name.strip_suffix(".dbx").map(|p| (p.to_string(), i))
        })
        .collect()
}

/// `<partition>/<guid>` (lower case) of the partition's first instance of type `*<suffix>`: the form a reference to
/// it takes in another partition.
fn asset_ref(
    entries: &[FbrbEntry],
    index: &HashMap<String, usize>,
    partition: &str,
    suffix: &[u8],
) -> Result<String, String> {
    let i = *index
        .get(&key(partition))
        .ok_or_else(|| format!("{partition}.dbx is not in the bundle"))?;
    let d = EditDbx::parse(&entries[i].data).map_err(|e| format!("{partition}: dbx parse: {e}"))?;
    let inst = d.of_type(suffix).into_iter().next().ok_or_else(|| {
        format!(
            "{partition}: no {} instance",
            String::from_utf8_lossy(suffix)
        )
    })?;
    let guid = d
        .attr(inst, b"guid")
        .ok_or_else(|| format!("{partition}: instance without a guid"))?;
    Ok(format!(
        "{}/{}",
        key(partition),
        String::from_utf8_lossy(guid).to_ascii_lowercase()
    ))
}

/// Sets the children of array `arr` to `count` reference items with `refs` (an empty array when `count` is 0, as
/// `dbxbin` writes one). The first existing item is the pattern for added ones.
fn set_ref_items(d: &mut EditDbx, arr: NodeId, refs: &[String]) -> Result<(), String> {
    if refs.is_empty() {
        return d
            .make_text(arr, b"")
            .map_err(|e| format!("empty array: {e}"));
    }
    let pattern = d
        .children(arr)
        .and_then(|c| c.first().copied())
        .ok_or("an array to fill has no item to copy")?;
    let mut items: Vec<NodeId> = d.children(arr).unwrap_or_default().to_vec();
    items.truncate(refs.len());
    while items.len() < refs.len() {
        items.push(d.clone_node(pattern));
    }
    for (&item, r) in items.iter().zip(refs) {
        d.set_ref(item, r.as_bytes())
            .map_err(|e| format!("item ref: {e}"))?;
    }
    *d.children_mut(arr).map_err(|e| format!("array: {e}"))? = items;
    Ok(())
}

/// The kit's soldier partition with the kit's name, weapons and no unlocks. `Ok(None)` when it already has them.
pub fn write_soldier(
    dbx: &[u8],
    kit: &Kit,
    weapon_refs: &[String],
) -> Result<Option<Vec<u8>>, String> {
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("dbx parse: {e}"))?;
    let soldier = d
        .of_type(b".SoldierEntityData")
        .into_iter()
        .next()
        .ok_or("no SoldierEntityData instance")?;
    let name = d
        .child(soldier, b"Name")
        .ok_or("SoldierEntityData without a Name")?;
    d.set_text(name, kit.name.as_bytes())
        .map_err(|e| format!("Name: {e}"))?;
    let weapons = d
        .child(soldier, b"Weapons")
        .ok_or("SoldierEntityData without Weapons")?;
    let mut slots = vec!["null".to_string(); usize::from(WEAPON_SLOTS)];
    for (w, r) in kit.weapons.iter().zip(weapon_refs) {
        slots[usize::from(w.slot)] = r.clone();
    }
    set_ref_items(&mut d, weapons, &slots)?;
    if let Some(unlocks) = d.child(soldier, b"WeaponUnlocks") {
        set_ref_items(&mut d, unlocks, &[])?;
    }
    let out = d.write().map_err(|e| format!("dbx write: {e}"))?;
    Ok((out != dbx).then_some(out))
}

/// The team's `TeamData` partition listing `kit_refs`, in order. `Ok(None)` when it already does.
pub fn write_team(dbx: &[u8], kit_refs: &[String]) -> Result<Option<Vec<u8>>, String> {
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("dbx parse: {e}"))?;
    let team = d
        .of_type(b".TeamData")
        .into_iter()
        .next()
        .ok_or("no TeamData instance")?;
    let kits = d.child(team, b"Kits").ok_or("TeamData without Kits")?;
    set_ref_items(&mut d, kits, kit_refs)?;
    let out = d.write().map_err(|e| format!("dbx write: {e}"))?;
    Ok((out != dbx).then_some(out))
}

fn apply_team(
    entries: &mut [FbrbEntry],
    index: &HashMap<String, usize>,
    team: &KitTeam,
    rep: &mut KitReport,
) -> Result<(), String> {
    let mut kit_refs = Vec::new();
    let mut soldiers: Vec<(usize, Vec<u8>)> = Vec::new();
    for kit in &team.kits {
        let i = *index
            .get(&key(&kit.soldier))
            .ok_or_else(|| format!("kit {}: {}.dbx is not in the bundle", kit.name, kit.soldier))?;
        kit_refs.push(asset_ref(entries, index, &kit.soldier, b".SoldierAsset")?);
        let weapon_refs = kit
            .weapons
            .iter()
            .map(|w| asset_ref(entries, index, &w.partition, b".SoldierWeaponAsset"))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("kit {} of {}: {e}", kit.name, team.team))?;
        match write_soldier(&entries[i].data, kit, &weapon_refs)
            .map_err(|e| format!("{}: {e}", kit.soldier))?
        {
            Some(bytes) => soldiers.push((i, bytes)),
            None => rep.already_ok += 1,
        }
    }
    let t = index[&key(&team.team)];
    match write_team(&entries[t].data, &kit_refs).map_err(|e| format!("{}: {e}", team.team))? {
        Some(bytes) => soldiers.push((t, bytes)),
        None => rep.already_ok += 1,
    }
    rep.updated += soldiers.len();
    for (i, bytes) in soldiers {
        entries[i].data = bytes;
    }
    Ok(())
}

/// Writes `set` into a level bundle's entries: every team of the set the bundle holds (a bundle without a team's
/// `TeamData` is skipped for that team). Nothing changes when a kit, soldier or weapon partition is missing.
///
/// # Errors
/// A team present but one of its kits' soldier or weapon partitions missing or unreadable.
pub fn apply_kit_set(entries: &mut [FbrbEntry], set: &KitSet) -> Result<KitReport, String> {
    let index = dbx_index(entries);
    let mut rep = KitReport::default();
    let mut work: Vec<FbrbEntry> = entries.to_vec();
    for team in &set.teams {
        if !index.contains_key(&key(&team.team)) {
            continue;
        }
        rep.teams += 1;
        apply_team(&mut work, &index, team, &mut rep)?;
    }
    if rep.updated > 0 {
        for (dst, src) in entries.iter_mut().zip(work) {
            if dst.data != src.data {
                *dst = src;
            }
        }
    }
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use x360_frostbite::dbx::{self, DbxFile, Element};
    use x360_frostbite::fbrb::BundleEntry;

    fn part(f: &mut DbxFile, instances: Vec<Element>) -> Vec<u8> {
        let p = Element::container(f, "partition", &[], instances);
        f.roots.push(p);
        dbx::write(f).expect("write test dbx")
    }

    fn items(f: &mut DbxFile, name: &str, refs: &[&str]) -> Element {
        let kids = refs
            .iter()
            .map(|r| Element::text(f, "item", &[("ref", r)], ""))
            .collect();
        Element::container(f, "array", &[("name", name)], kids)
    }

    /// A Pacific War soldier partition: a SoldierAsset, and its SoldierEntityData with a name, 9 weapon slots and
    /// one unlock.
    fn soldier(asset_guid: &str, name: &str) -> Vec<u8> {
        let mut f = DbxFile::default();
        let asset = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", asset_guid),
                ("type", "GameSharedResources.SoldierAsset"),
            ],
            vec![],
        );
        let nm = Element::text(&mut f, "field", &[("name", "Name")], name);
        let w = items(
            &mut f,
            "Weapons",
            &[
                "a/1", "null", "a/2", "null", "null", "a/3", "null", "a/4", "a/5",
            ],
        );
        let wf = Element::text(&mut f, "field", &[("name", "Weapon"), ("ref", "a/1")], "");
        let unlock = Element::container(&mut f, "complex", &[], vec![wf]);
        let u = Element::container(&mut f, "array", &[("name", "WeaponUnlocks")], vec![unlock]);
        let data = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "0000AAAA-0000-0000-0000-000000000000"),
                ("type", "GameSharedResources.SoldierEntityData"),
            ],
            vec![nm, w, u],
        );
        part(&mut f, vec![asset, data])
    }

    fn weapon(guid: &str) -> Vec<u8> {
        let mut f = DbxFile::default();
        let other = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "FFFF0000-0000-0000-0000-000000000000"),
                ("type", "Entity.ObjectBlueprint"),
            ],
            vec![],
        );
        let w = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", guid),
                ("type", "GameSharedResources.SoldierWeaponAsset"),
            ],
            vec![],
        );
        part(&mut f, vec![other, w])
    }

    fn team(refs: &[&str]) -> Vec<u8> {
        let mut f = DbxFile::default();
        let k = items(&mut f, "Kits", refs);
        let t = Element::container(
            &mut f,
            "instance",
            &[("guid", "7777"), ("type", "GameSharedResources.TeamData")],
            vec![k],
        );
        part(&mut f, vec![t])
    }

    fn entry(name: &str, data: Vec<u8>) -> BundleEntry {
        BundleEntry::new(name, "<non-resource>", data)
    }

    fn bundle() -> Vec<FbrbEntry> {
        vec![
            entry(
                "Objects/Teams/WW2_US.dbx",
                team(&[
                    "objects/soldiers/ww2_us/assault/aa",
                    "objects/soldiers/ww2_us/demolition/dd",
                    "objects/soldiers/ww2_us/support/ss",
                    "objects/soldiers/ww2_us/recon/rr",
                ]),
            ),
            entry(
                "Objects/Soldiers/WW2_US/Assault.dbx",
                soldier("AA000000-0000-0000-0000-000000000000", "KIT_ASSAULT_NAM"),
            ),
            entry(
                "Objects/Soldiers/WW2_US/Demolition.dbx",
                soldier("DD000000-0000-0000-0000-000000000000", "KIT_ENGINEER_NAM"),
            ),
            entry(
                "Objects/Soldiers/WW2_US/Recon.dbx",
                soldier("CC000000-0000-0000-0000-000000000000", "KIT_RECON_NAM"),
            ),
            entry(
                "Objects/Soldiers/WW2_US/Support.dbx",
                soldier("BB000000-0000-0000-0000-000000000000", "KIT_MEDIC_NAM"),
            ),
            entry(
                "Objects/Weapons/Gun.dbx",
                weapon("12345678-ABCD-0000-0000-000000000000"),
            ),
            entry(
                "Objects/Weapons/Nade.dbx",
                weapon("87654321-ABCD-0000-0000-000000000000"),
            ),
        ]
    }

    const SET: &str = "kitset t\nteam Objects/Teams/WW2_US\n\
        kit Infantry Objects/Soldiers/WW2_US/Demolition Objects/Soldiers/US/Support\nslot 0 objects/weapons/gun\nslot 8 Objects/Weapons/Nade\n\
        kit Rifleman Objects/Soldiers/WW2_US/Assault Objects/Soldiers/US/Assault\nslot 0 Objects/Weapons/Gun\n\
        kit Scout Objects/Soldiers/WW2_US/Recon Objects/Soldiers/US/Specialist\nslot 7 Objects/Weapons/Nade\n\
        team Objects/Teams/WW2_JP\nkit Infantry Objects/Soldiers/WW2_JP/Demolition X\nslot 0 Objects/Weapons/Gun\n";

    fn refs(dbx: &[u8], inst_type: &[u8], array: &[u8]) -> Vec<String> {
        let d = EditDbx::parse(dbx).unwrap();
        let i = d.of_type(inst_type)[0];
        let a = d.child(i, array).unwrap();
        d.children(a)
            .unwrap_or_default()
            .iter()
            .map(|&c| String::from_utf8_lossy(d.attr(c, b"ref").unwrap()).into_owned())
            .collect()
    }

    #[test]
    fn the_team_lists_bf1943s_kits_with_their_names_and_weapons() {
        let set = KitSet::parse(SET).unwrap();
        let mut b = bundle();
        let rep = apply_kit_set(&mut b, &set).unwrap();
        // the JP team is not in this bundle; the US team and its three kits are written
        assert_eq!(
            rep,
            KitReport {
                teams: 1,
                updated: 4,
                already_ok: 0
            }
        );
        assert_eq!(
            refs(&b[0].data, b".TeamData", b"Kits"),
            [
                "objects/soldiers/ww2_us/demolition/dd000000-0000-0000-0000-000000000000",
                "objects/soldiers/ww2_us/assault/aa000000-0000-0000-0000-000000000000",
                "objects/soldiers/ww2_us/recon/cc000000-0000-0000-0000-000000000000",
            ]
        );
        let demo = EditDbx::parse(&b[2].data).unwrap();
        let s = demo.of_type(b".SoldierEntityData")[0];
        assert_eq!(
            demo.text(demo.child(s, b"Name").unwrap()),
            Some(&b"Infantry"[..])
        );
        let w = refs(&b[2].data, b".SoldierEntityData", b"Weapons");
        assert_eq!(w.len(), 9);
        assert_eq!(
            w[0],
            "objects/weapons/gun/12345678-abcd-0000-0000-000000000000"
        );
        assert_eq!(
            w[8],
            "objects/weapons/nade/87654321-abcd-0000-0000-000000000000"
        );
        assert!(w[1..8].iter().all(|r| r == "null"));
        assert!(
            demo.children(demo.child(s, b"WeaponUnlocks").unwrap())
                .unwrap_or_default()
                .is_empty()
        );
        // Support, which BF1943 has no kit for, is left as it was (no team lists it)
        assert_eq!(b[4].data, bundle()[4].data);
        // a second run changes nothing
        let again = apply_kit_set(&mut b, &set).unwrap();
        assert_eq!(
            again,
            KitReport {
                teams: 1,
                updated: 0,
                already_ok: 4
            }
        );
    }

    #[test]
    fn a_missing_weapon_changes_nothing() {
        let set = KitSet::parse(&SET.replace(
            "slot 0 Objects/Weapons/Gun\n",
            "slot 0 Objects/Weapons/Missing\n",
        ))
        .unwrap();
        let mut b = bundle();
        let before = b.clone();
        let err = apply_kit_set(&mut b, &set).unwrap_err();
        assert!(
            err.contains("Objects/Weapons/Missing.dbx is not in the bundle"),
            "{err}"
        );
        assert!(b.iter().zip(&before).all(|(x, y)| x.data == y.data));
    }

    #[test]
    fn the_shipped_vanilla_set_is_bf1943s() {
        assert_eq!(opfor_vfs::kitsets::bf1943_vanilla().kit_count(), 3);
    }
}
