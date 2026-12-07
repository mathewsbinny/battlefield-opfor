//! BF1943's kits in the installed BF1943 level bundles (BF43-FIX-03, BF43-SETUP-03).
//!
//! BF1943's own deploy screen (`Menu/igm_mp_cq`, ported from the Xbox 360 HUD bundle) builds its kit list from
//! `extern.kits`, which the HUD getter answers (case 0x778553) with one `[SoldierEntityData.Name, index]` pair per
//! kit of the player's `TeamData`. The movie keeps only the names `Infantry`, `Rifleman` and `Scout` (BF1943's own
//! kits' names) and sends `selectKit(<index>)` from them. The retired Pacific War's four BFBC2-style kits
//! (`KIT_ASSAULT_NAM`, `KIT_ENGINEER_NAM`, `KIT_MEDIC_NAM`, `KIT_RECON_NAM`) are shown by the 4-card deploy path
//! instead (BFBC2's deploy screen, `era_parity`).
//!
//! [`apply_kit_set`] writes a kit set ([`opfor_vfs::kitsets`]) into one level bundle: each kit's soldier partition
//! gets the kit's name, its weapons by slot and its weapon unlocks (none for BF1943's own kits), and each team's
//! `Kits` list becomes the set's kits in order. Idempotent: a bundle already holding the set is left as it is. The
//! two BF1943 sets switch both ways: a soldier partition in the canonical form (a fresh string table, as the WW2
//! rebuild writes them) is written back in that form, so the Pacific set written over Vanilla gives the Pacific
//! War's bytes back. [`capture_kit_set`] reads a bundle's kit set (`opfor-cli kitset-capture`).

use std::collections::HashMap;
use std::path::Path;

use opfor_vfs::kitsets::{Kit, KitSet, KitTeam, KitUnlock, KitWeapon, WEAPON_SLOTS};
use x360_frostbite::dbx::edit::{EditDbx, NodeId};
use x360_frostbite::dbx::{CONTAINER, NUMBERS, TEXT};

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

/// One `WeaponUnlocks` complex as BFBC2 stores it: `Weapon` (a reference), `WeaponSlot` (a 4-byte number),
/// `IsSelectable` and `IsBundledWithSelectable` (bools).
fn new_unlock(d: &mut EditDbx, weapon_ref: &str, u: &KitUnlock) -> NodeId {
    let weapon = d.new_node(
        b"field",
        TEXT,
        &[(b"ref", weapon_ref.as_bytes()), (b"name", b"Weapon")],
        b"",
        Vec::new(),
    );
    let mut slot = vec![0x01, 0x04];
    slot.extend_from_slice(&u32::from(u.slot).to_be_bytes());
    let slot = d.new_node(b"field", NUMBERS, &[(b"name", b"WeaponSlot")], b"", slot);
    let flag = |d: &mut EditDbx, name: &[u8], v: bool| {
        d.new_node(
            b"field",
            BOOL,
            &[(b"name", name)],
            b"",
            vec![0x01, u8::from(v)],
        )
    };
    let selectable = flag(d, b"IsSelectable", u.selectable);
    let bundled = flag(d, b"IsBundledWithSelectable", u.bundled);
    let c = d.new_node(b"complex", CONTAINER, &[], b"", Vec::new());
    if let Ok(kids) = d.children_mut(c) {
        *kids = vec![weapon, slot, selectable, bundled];
    }
    c
}

/// The kind of a bool value (the high four bits of its head byte).
const BOOL: u8 = 6;

/// Sets `WeaponUnlocks` to `unlocks` (an empty array when there are none). Unlocks already as wanted are kept.
fn set_unlocks(
    d: &mut EditDbx,
    arr: NodeId,
    unlocks: &[KitUnlock],
    refs: &[String],
) -> Result<(), String> {
    if unlocks.is_empty() {
        return d
            .make_text(arr, b"")
            .map_err(|e| format!("empty array: {e}"));
    }
    let have: Vec<NodeId> = d.children(arr).unwrap_or_default().to_vec();
    let current = read_unlocks(d, arr);
    let same = current.len() == unlocks.len()
        && current
            .iter()
            .zip(unlocks.iter().zip(refs))
            .all(|((r, u0), (u, want))| {
                r == want
                    && u0.slot == u.slot
                    && u0.selectable == u.selectable
                    && u0.bundled == u.bundled
            });
    if same && !have.is_empty() {
        return Ok(());
    }
    d.make_container(arr)
        .map_err(|e| format!("WeaponUnlocks: {e}"))?;
    let kids: Vec<NodeId> = unlocks
        .iter()
        .zip(refs)
        .map(|(u, r)| new_unlock(d, r, u))
        .collect();
    *d.children_mut(arr)
        .map_err(|e| format!("WeaponUnlocks: {e}"))? = kids;
    Ok(())
}

/// `(weapon reference, unlock)` of each `WeaponUnlocks` complex (the unlock's partition left empty).
fn read_unlocks(d: &EditDbx, arr: NodeId) -> Vec<(String, KitUnlock)> {
    let mut out = Vec::new();
    for &c in d.children(arr).unwrap_or_default() {
        let weapon = d
            .child(c, b"Weapon")
            .and_then(|f| d.attr(f, b"ref"))
            .map(|r| String::from_utf8_lossy(r).into_owned())
            .unwrap_or_default();
        let slot = d
            .child(c, b"WeaponSlot")
            .map(|f| d.raw(f))
            .and_then(|r| r.get(2..6).and_then(|b| <[u8; 4]>::try_from(b).ok()))
            .map_or(0, u32::from_be_bytes);
        let flag = |name: &[u8]| {
            d.child(c, name)
                .map(|f| d.raw(f))
                .is_some_and(|r| r.get(1).copied() == Some(1))
        };
        out.push((
            weapon,
            KitUnlock {
                slot: u8::try_from(slot).unwrap_or(u8::MAX),
                partition: String::new(),
                selectable: flag(b"IsSelectable"),
                bundled: flag(b"IsBundledWithSelectable"),
            },
        ));
    }
    out
}

/// Whether `dbx` is in the canonical form (a fresh string table, `dbx::write` of its own parse).
fn is_canonical(dbx: &[u8]) -> bool {
    x360_frostbite::dbx::parse(dbx)
        .ok()
        .and_then(|f| x360_frostbite::dbx::write(&f).ok())
        .is_some_and(|w| w == dbx)
}

/// `out` in the canonical form.
fn canonical(out: &[u8]) -> Result<Vec<u8>, String> {
    let f = x360_frostbite::dbx::parse(out).map_err(|e| format!("dbx reparse: {e}"))?;
    x360_frostbite::dbx::write(&f).map_err(|e| format!("dbx write: {e}"))
}

/// The kit's soldier partition with the kit's name, weapons and unlocks. `Ok(None)` when it already has them.
/// A partition in the canonical form is written in that form (so the strings an earlier set added go again).
pub fn write_soldier(
    dbx: &[u8],
    kit: &Kit,
    weapon_refs: &[String],
    unlock_refs: &[String],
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
    match d.child(soldier, b"WeaponUnlocks") {
        Some(unlocks) => set_unlocks(&mut d, unlocks, &kit.unlocks, unlock_refs)?,
        None if !kit.unlocks.is_empty() => {
            return Err("SoldierEntityData without WeaponUnlocks".into());
        }
        None => {}
    }
    let mut out = d.write().map_err(|e| format!("dbx write: {e}"))?;
    if out != dbx && is_canonical(dbx) {
        out = canonical(&out)?;
    }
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
        // each kit's own weapons first among its choices (BF43-TR2, `Kit::unlocks_default_first`)
        let kit = &Kit {
            unlocks: kit.unlocks_default_first(),
            ..kit.clone()
        };
        let i = *index
            .get(&key(&kit.soldier))
            .ok_or_else(|| format!("kit {}: {}.dbx is not in the bundle", kit.name, kit.soldier))?;
        kit_refs.push(asset_ref(entries, index, &kit.soldier, b".SoldierAsset")?);
        let weapon_ref = |p: &str| asset_ref(entries, index, p, b".SoldierWeaponAsset");
        let weapon_refs = kit
            .weapons
            .iter()
            .map(|w| weapon_ref(&w.partition))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("kit {} of {}: {e}", kit.name, team.team))?;
        let unlock_refs = kit
            .unlocks
            .iter()
            .map(|u| weapon_ref(&u.partition))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("kit {} of {}: unlock: {e}", kit.name, team.team))?;
        match write_soldier(&entries[i].data, kit, &weapon_refs, &unlock_refs)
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

/// The name the bundle gives partition `lower` (its entry name without `.dbx`).
fn partition_name(entries: &[FbrbEntry], index: &HashMap<String, usize>, lower: &str) -> String {
    index.get(lower).map_or_else(
        || lower.to_string(),
        |&i| {
            let n = entries[i].name.replace('\\', "/");
            n[..n.len() - 4].to_string()
        },
    )
}

/// The partition a reference (`<partition>/<guid>`) names, lower case.
fn ref_partition(r: &str) -> String {
    r.rsplit_once('/')
        .map_or(r, |(p, _)| p)
        .to_ascii_lowercase()
}

/// The kit set the bundle's `teams` hold, in the form [`apply_kit_set`] writes back: each team's `Kits`, each kit's
/// soldier `Name`, its weapons by slot and its weapon unlocks (no source kit).
///
/// # Errors
/// A team or kit partition missing or unreadable.
pub fn capture_kit_set(
    entries: &[FbrbEntry],
    id: &str,
    teams: &[String],
) -> Result<KitSet, String> {
    let index = dbx_index(entries);
    let mut set = KitSet {
        id: id.to_string(),
        teams: Vec::new(),
    };
    for team in teams {
        let t = *index
            .get(&key(team))
            .ok_or_else(|| format!("{team}.dbx is not in the bundle"))?;
        let d = EditDbx::parse(&entries[t].data).map_err(|e| format!("{team}: {e}"))?;
        let inst = d
            .of_type(b".TeamData")
            .into_iter()
            .next()
            .ok_or_else(|| format!("{team}: no TeamData"))?;
        let kits = d.child(inst, b"Kits").ok_or("TeamData without Kits")?;
        let mut kt = KitTeam {
            team: partition_name(entries, &index, &key(team)),
            kits: Vec::new(),
        };
        for &item in d.children(kits).unwrap_or_default() {
            let soldier = ref_partition(&String::from_utf8_lossy(
                d.attr(item, b"ref").unwrap_or_default(),
            ));
            let s = *index
                .get(&soldier)
                .ok_or_else(|| format!("{team}: kit {soldier} is not in the bundle"))?;
            kt.kits
                .push(read_kit(entries, &index, &soldier, &entries[s].data)?);
        }
        set.teams.push(kt);
    }
    Ok(set)
}

fn read_kit(
    entries: &[FbrbEntry],
    index: &HashMap<String, usize>,
    soldier: &str,
    dbx: &[u8],
) -> Result<Kit, String> {
    let d = EditDbx::parse(dbx).map_err(|e| format!("{soldier}: {e}"))?;
    let s = d
        .of_type(b".SoldierEntityData")
        .into_iter()
        .next()
        .ok_or_else(|| format!("{soldier}: no SoldierEntityData"))?;
    let name = d
        .child(s, b"Name")
        .and_then(|n| d.text(n))
        .map(|t| String::from_utf8_lossy(t).into_owned())
        .unwrap_or_default();
    let mut weapons = Vec::new();
    if let Some(w) = d.child(s, b"Weapons") {
        for (slot, &item) in d.children(w).unwrap_or_default().iter().enumerate() {
            let r = d.attr(item, b"ref").unwrap_or(b"null");
            if r != b"null" {
                weapons.push(KitWeapon {
                    slot: u8::try_from(slot).unwrap_or(u8::MAX),
                    partition: partition_name(
                        entries,
                        index,
                        &ref_partition(&String::from_utf8_lossy(r)),
                    ),
                });
            }
        }
    }
    let unlocks = d
        .child(s, b"WeaponUnlocks")
        .map(|u| read_unlocks(&d, u))
        .unwrap_or_default()
        .into_iter()
        .map(|(r, mut u)| {
            u.partition = partition_name(entries, index, &ref_partition(&r));
            u
        })
        .collect();
    Ok(Kit {
        name,
        soldier: partition_name(entries, index, soldier),
        source: None,
        weapons,
        unlocks,
    })
}

/// `opfor-cli kitset-capture --bundle <level-00.fbrb> [--id <kit set id>] [--team <TeamData partition>]...`: the
/// kit set a level bundle holds, printed in the kit-set file form (partition names only). The teams default to
/// BF1943's two (`Objects/Teams/WW2_US`, `Objects/Teams/WW2_JP`).
pub fn cmd_kitset_capture(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli kitset-capture --bundle <level-00.fbrb> [--id <id>] [--team <partition>]...";
    let bundle = crate::bfbc1::flag_val(args, "--bundle").ok_or(usage)?;
    let id = crate::bfbc1::flag_val(args, "--id").map_or_else(
        || "captured".to_string(),
        |p| p.to_string_lossy().into_owned(),
    );
    let mut teams: Vec<String> = args
        .windows(2)
        .filter(|w| w[0] == "--team")
        .map(|w| w[1].clone())
        .collect();
    if teams.is_empty() {
        teams = vec!["Objects/Teams/WW2_US".into(), "Objects/Teams/WW2_JP".into()];
    }
    let (_, entries) = crate::bfbc1::read_fbrb(Path::new(&bundle))?;
    let set = capture_kit_set(&entries, &id, &teams)?;
    print!("{}", set.to_text());
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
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
    pub(crate) fn soldier(asset_guid: &str, name: &str) -> Vec<u8> {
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

    pub(crate) fn weapon(guid: &str) -> Vec<u8> {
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

    pub(crate) fn team(refs: &[&str]) -> Vec<u8> {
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

    pub(crate) fn entry(name: &str, data: Vec<u8>) -> BundleEntry {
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

    /// A synthetic BF1943 level bundle holding every partition `sets` name (each team's `TeamData`, each kit's
    /// soldier, each slot's and unlock's weapon), each with its own asset GUID; each team lists one placeholder kit
    /// (SETUP-09).
    pub(crate) fn level_bundle_for(sets: &[KitSet]) -> Vec<FbrbEntry> {
        let mut seen = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        let mut n = 0u32;
        let mut guid = || {
            n += 1;
            format!("{n:08X}-0000-0000-0000-000000000000")
        };
        for set in sets {
            for t in &set.teams {
                if seen.insert(key(&t.team)) {
                    let placeholder = team(&["objects/soldiers/unset/00"]);
                    out.push(entry(&format!("{}.dbx", t.team), placeholder));
                }
                for k in &t.kits {
                    if seen.insert(key(&k.soldier)) {
                        out.push(entry(
                            &format!("{}.dbx", k.soldier),
                            soldier(&guid(), "KIT_UNSET"),
                        ));
                    }
                    let weapons = k.weapons.iter().map(|w| &w.partition);
                    for p in weapons.chain(k.unlocks.iter().map(|u| &u.partition)) {
                        if seen.insert(key(p)) {
                            out.push(entry(&format!("{p}.dbx"), weapon(&guid())));
                        }
                    }
                }
            }
        }
        out
    }

    const SET: &str = "kitset t\nteam Objects/Teams/WW2_US\n\
        kit Infantry Objects/Soldiers/WW2_US/Demolition Objects/Soldiers/US/Support\nslot 0 objects/weapons/gun\nslot 8 Objects/Weapons/Nade\n\
        kit Rifleman Objects/Soldiers/WW2_US/Assault Objects/Soldiers/US/Assault\nslot 0 Objects/Weapons/Gun\n\
        kit Scout Objects/Soldiers/WW2_US/Recon Objects/Soldiers/US/Specialist\nslot 7 Objects/Weapons/Nade\n\
        team Objects/Teams/WW2_JP\nkit Infantry Objects/Soldiers/WW2_JP/Demolition X\nslot 0 Objects/Weapons/Gun\n";

    pub(crate) fn refs(dbx: &[u8], inst_type: &[u8], array: &[u8]) -> Vec<String> {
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
