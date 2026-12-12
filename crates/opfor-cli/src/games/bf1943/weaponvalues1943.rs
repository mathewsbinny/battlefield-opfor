//! BF1943 Vanilla's weapons carry BF1943's own values (BF43-FIX-05).
//!
//! The installed BF1943 levels' hand-held weapons are the WW2 rebuild's (the `.ww2base` beside each level, made by
//! the retired Python pipeline): BF1943's blueprints converted to BFBC2's schema and rebalanced to BFBC2's conventions
//! (the WW2 weapon balance ruling, which now holds for BF1943+ only). Primaries and pistols got BFBC2 magazines
//! (Garand 8 x 6, Thompson 30 x 4, Springfield 5 x 5, pistols 7 x 4) where BF1943's own data gives endless reserves
//! (`Ammo.NumberOfMagazines` -1); BFBC2 damage, drop (`Gravity` -9.81 where BF1943's bullets fly straight), rate of
//! fire, sway and zoom; gadgets that refill by themselves in BF1943 (`Ammo.AutoReplenishMagazine`: rifle grenades,
//! the Type 97 grenade) do not. BFBC2's engine honours -1 reserves on a weapon with a finite magazine (its own M1A2
//! cannon and Huey rocket pods are 1 x -1 and 4 x -1).
//!
//! [`apply_vanilla_values`] writes BF1943's own values (the player's XBLA file, `levels-common-00.fbrb`, read-only)
//! into each Vanilla kit weapon of a level bundle: from the weapon's `SoldierWeaponData` it follows the references
//! both sides share (`WeaponFiring` -> `PrimaryFire` -> `ProjectileData` -> `Explosion`, `WeaponSway`,
//! `AimingController` -> `ZoomLevels` ...) and pairs the instances they reach, then copies every value field of
//! [`VALUE_TYPES`] BF1943's instance has and the installed one has under the same path (BF1943's flat
//! `FireLogic.*Recoil*` fields are BFBC2's `FireLogic.Recoil.*`). What is not copied, by rule:
//! - presentation tied to the installed meshes, effects and sounds ([`presentation`]): effect offsets, materials,
//!   names, transforms;
//! - the PC platform's input ([`platform`]): `UseAutoAiming` (console aim assist), `ZoomType` (hold to zoom),
//!   `TriggerPullWeight`, rumble;
//! - BF1943 fields BFBC2's schema does not have (`ShotLimit`, `AutoReplenishMagazineCount` ...), listed by the audit.
//!
//! BF1943+ keeps the rebuild's BFBC2-convention values: [`restore_base_values`] puts back each partition Vanilla may
//! change from the level's `.ww2base`, so the two kit sets switch both ways byte for byte. `opfor-cli era-tags`
//! does either with the kit set; `opfor-cli bf1943-weapon-audit` writes the per-field report.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use x360_frostbite::dbx::edit::{EditDbx, NodeId};
use x360_frostbite::dbx::{CONTAINER, NUMBERS, TEXT, number_text, numbers};

use crate::bfbc1::{FbrbEntry, read_fbrb};

/// Each Vanilla kit weapon (the installed level's partition) and BF1943's own weapon it carries the values of
/// (levels-common; `Objects/Soldiers/{US,RU}/{Support,Assault,Specialist}` list them).
pub const VANILLA_SOURCES: [(&str, &str); 20] = [
    // US Support (Infantry)
    (
        "Objects/Weapons/Handheld/Beach/Thompson/Thompson_WW2",
        "Objects/Weapons/Handheld/Beach/Thompson/thompson",
    ),
    (
        "Objects/Weapons/Handheld/Beach/US_Pineapple_Gren/Mk2_Grenade",
        "Objects/Weapons/Handheld/Beach/US_Pineapple_Gren/us_pineapple_gren",
    ),
    (
        "Objects/Weapons/Handheld/Beach/M18/m18",
        "Objects/Weapons/Handheld/Beach/M18/m18",
    ),
    (
        "Objects/Weapons/Handheld/Beach/Wrench/wrench",
        "Objects/Weapons/Handheld/Beach/Wrench/wrench",
    ),
    // US Assault (Rifleman)
    (
        "Objects/Weapons/Handheld/Beach/M1Garand/M1Garand_WW2",
        "Objects/Weapons/Handheld/Beach/M1Garand/m1garand",
    ),
    (
        "Objects/Weapons/Handheld/Beach/M1Garand_rgl/M1Garand_rgl",
        "Objects/Weapons/Handheld/Beach/M1Garand_rgl/m1garand_rgl",
    ),
    (
        "Objects/Weapons/Handheld/Beach/M1Garand_Bayonet/M1Garand_Bayonet_Melee",
        "Objects/Weapons/Handheld/Beach/M1Garand_Bayonet/m1garand_bayonet",
    ),
    // US Specialist (Scout)
    (
        "Objects/Weapons/Handheld/Beach/US_Springfield1903/springfield1903",
        "Objects/Weapons/Handheld/Beach/US_Springfield1903/springfield1903",
    ),
    (
        "Objects/Weapons/Handheld/Beach/M1911A1/M1911A1_WW2",
        "Objects/Weapons/Handheld/Beach/M1911A1/m1911a1",
    ),
    (
        "Objects/Weapons/Handheld/Beach/US_LongKnife_knife/us_longknife_knife",
        "Objects/Weapons/Handheld/Beach/US_LongKnife_knife/us_longknife_knife",
    ),
    // RU (Japan) Support
    (
        "Objects/Weapons/Handheld/Beach/Nambu100/Nambu100_WW2",
        "Objects/Weapons/Handheld/Beach/Nambu100/nambu100",
    ),
    (
        "Objects/Weapons/Handheld/Beach/Jap_Type97_Gren/Type97_Grenade",
        "Objects/Weapons/Handheld/Beach/Jap_Type97_Gren/jap_type97_gren",
    ),
    (
        "Objects/Weapons/Handheld/Beach/M18/M18_jap_WW2",
        "Objects/Weapons/Handheld/Beach/M18/m18_jap",
    ),
    (
        "Objects/Weapons/Handheld/Beach/Wrench/wrench_jap",
        "Objects/Weapons/Handheld/Beach/Wrench/wrench_jap",
    ),
    // RU Assault
    (
        "Objects/Weapons/Handheld/Beach/Jap_Type5/Type5_Rifle",
        "Objects/Weapons/Handheld/Beach/Jap_Type5/type5",
    ),
    (
        "Objects/Weapons/Handheld/Beach/Type5_rgl/Type5_rgl_Type97",
        "Objects/Weapons/Handheld/Beach/type5_rgl/type5_rgl",
    ),
    (
        "Objects/Weapons/Handheld/Beach/Jap_Type5_Bayonet/Type5_Bayonet_Melee",
        "Objects/Weapons/Handheld/Beach/type5_bayonet/type5_bayonet",
    ),
    // RU Specialist
    (
        "Objects/Weapons/Handheld/Beach/K98/k98",
        "Objects/Weapons/Handheld/Beach/K98/k98",
    ),
    (
        "Objects/Weapons/Handheld/Beach/Jap_Nambu_pistol/Nambu_Pistol_WW2",
        "Objects/Weapons/Handheld/Beach/Jap_Nambu_pistol/nambu_pistol",
    ),
    (
        "Objects/Weapons/Handheld/Beach/Jap_ShinGunto_Knife/Jap_Shingunto_Knife_WW2",
        "Objects/Weapons/Handheld/Beach/Jap_ShinGunto_Knife/jap_shingunto_knife",
    ),
];

/// Vanilla kit weapons that stand in for a BF1943 weapon the installed levels do not carry, with why.
pub const STAND_INS: [(&str, &str); 1] = [(
    "Objects/Weapons/Handheld/Vietnam/NAM_gadget_TNT/NAM_Gadget_TNT_WW2",
    "BF1943's expack / expack_jap (Specialist): only in the player's levels-common, never converted into the \
     installed levels (needs the weapons producer: mesh, shaders, animations, blueprint); its firing partition \
     lives in Vietnam's bundles, so its values stay Vietnam's",
)];

/// The instance types whose values are BF1943's on Vanilla.
pub const VALUE_TYPES: [&str; 12] = [
    "WeaponFiringData",
    "FiringFunctionData",
    "BulletEntityData",
    "GrenadeEntityData",
    "MissileEntityData",
    "ExplosionPackEntityData",
    "ExplosionEntityData",
    "GunSwayData",
    "CameraRecoilData",
    "ZoomLevelData",
    "SoldierAimingSimulationData",
    "SoldierWeaponData",
];

/// Projectile types: a `ProjectileData` of one may be paired with one of another (same-named fields copied).
const PROJECTILE_TYPES: [&str; 4] = [
    "BulletEntityData",
    "GrenadeEntityData",
    "MissileEntityData",
    "ExplosionPackEntityData",
];

/// BF1943's `FireLogic` recoil fields, which BFBC2 keeps in `FireLogic.Recoil`.
const RECOIL_FIELDS: [&str; 9] = [
    "MaxRecoilAngleX",
    "MinRecoilAngleX",
    "MaxRecoilAngleY",
    "MinRecoilAngleY",
    "MaxRecoilAngleZ",
    "MinRecoilAngleZ",
    "MaxRecoilFov",
    "MinRecoilFov",
    "RecoilFollowsDispersion",
];

/// Text (enum) fields copied: their values are BFBC2's enum names too.
const ENUM_FIELDS: [&str; 5] = [
    "ForegroundBlurFilter",
    "ReloadLogic",
    "ReloadType",
    "FireLogicType",
    "FiringType",
];

/// BFBC2 PC's `DefaultHaloAimer` partition and its 7 instances (DICE's GUIDs, the same in every console game's copy).
const PC_AIMER_PARTITION: &str = "objects/soldiers/common/defaulthaloaimer";
const PC_AIMER_GUIDS: [&str; 7] = [
    "467d18bb-3bc0-457e-8190-cd5a025a7f6b",
    "bf54914a-f08d-4ee2-bdeb-a06b4c569498",
    "1e8d8669-5e17-4345-80a0-c1ffba71d227",
    "46021992-935c-4f9a-813f-1ad645c781ec",
    "94577843-4cd7-443d-90ef-9ad70130d778",
    "e7b4f721-f199-4c5e-b625-c5f2e12ac6b8",
    "ce2e9e89-e5bc-4279-bc7e-a7d10b1de8f1",
];

/// The installed (PC) `HaloAimer` reference of a BF1943 weapon's own one (PAD-AIM-ERA): a pad plays the weapon with the
/// aimer BF1943 gives it, and the mouse with BFBC2 PC's instance of the same GUID.
/// - `objects/soldiers/common/beach/defaulthaloaimer/<g>` (BF1943's infantry aimer; its 6 instances carry DICE's
///   GUIDs) and the minor `objects/soldiers/common/defaulthaloaimer/<g>`: BFBC2 PC's instance `<g>`;
/// - `objects/soldiers/common/defaultknifehaloaimer/<g>` (the bayonets and the Japanese wrench): the PC instance
///   [`BF1943_KNIFE_SLOT`](opfor_vfs::aimer_sets::BF1943_KNIFE_SLOT), which the pad's BF1943 set fills with the knife
///   aimer.
///
/// `None` for any other reference (left as installed).
#[must_use]
pub fn pc_halo_aimer_ref(bf1943_ref: &str) -> Option<String> {
    let r = bf1943_ref.replace('\\', "/").to_ascii_lowercase();
    let (part, guid) = r.rsplit_once('/')?;
    match part {
        "objects/soldiers/common/beach/defaulthaloaimer" | PC_AIMER_PARTITION => PC_AIMER_GUIDS
            .contains(&guid)
            .then(|| format!("{PC_AIMER_PARTITION}/{guid}")),
        "objects/soldiers/common/defaultknifehaloaimer" => Some(format!(
            "{PC_AIMER_PARTITION}/{}",
            opfor_vfs::aimer_sets::BF1943_KNIFE_SLOT.to_ascii_lowercase()
        )),
        _ => None,
    }
}

/// Why a field keeps the installed value although BF1943's differs: the PC platform's input.
#[must_use]
pub fn platform(path: &str) -> bool {
    let last = path.rsplit('/').next().unwrap_or(path);
    matches!(last, "UseAutoAiming" | "ZoomType" | "TriggerPullWeight")
        || path.starts_with("Rumble/")
        || path == "Rumble"
}

/// Why a field keeps the installed value although BF1943's differs: presentation tied to the installed meshes,
/// effects, sounds and materials (or the instance's identity).
#[must_use]
pub fn presentation(path: &str) -> bool {
    let last = path.rsplit('/').next().unwrap_or(path);
    path.starts_with("FireEffects")
        || path.starts_with("OverHeat/OverHeatEffect")
        || matches!(
            last,
            "Name"
                | "Enumeration"
                | "Transform"
                | "Material"
                | "Enabled"
                | "IsObsolete"
                | "VisualConvergeDistance"
                | "InitMeshHideTime"
                | "FlyBySoundRadius"
                | "FlyBySoundSpeed"
                | "Components"
        )
}

fn key(partition: &str) -> String {
    partition.replace('\\', "/").to_ascii_lowercase()
}

fn short_type(d: &EditDbx, inst: NodeId) -> String {
    let t = d.attr(inst, b"type").unwrap_or_default();
    let t = String::from_utf8_lossy(t);
    t.rsplit('.').next().unwrap_or(&t).to_string()
}

fn upper(b: &[u8]) -> Vec<u8> {
    b.to_ascii_uppercase()
}

/// A set of `.dbx` partitions by lower-case name, parsed on first use.
struct Partitions<'a> {
    bytes: HashMap<String, &'a [u8]>,
    docs: HashMap<String, EditDbx>,
}

impl<'a> Partitions<'a> {
    fn new(entries: impl Iterator<Item = (&'a str, &'a [u8])>) -> Self {
        let bytes = entries
            .filter_map(|(n, d)| key(n).strip_suffix(".dbx").map(|p| (p.to_string(), d)))
            .collect();
        Self {
            bytes,
            docs: HashMap::new(),
        }
    }

    fn doc(&mut self, partition: &str) -> Option<&mut EditDbx> {
        let k = key(partition);
        if !self.docs.contains_key(&k) {
            let d = EditDbx::parse(self.bytes.get(&k)?).ok()?;
            self.docs.insert(k.clone(), d);
        }
        self.docs.get_mut(&k)
    }
}

/// BF1943's own weapon partitions (the player's levels-common: `Objects/Weapons/` only).
pub struct Source {
    parts: Vec<(String, Vec<u8>)>,
    /// The file read.
    pub path: PathBuf,
}

impl Source {
    /// Reads BF1943's levels-common bundle (Xbox or ported form).
    ///
    /// # Errors
    /// The bundle does not read.
    pub fn load(path: &Path) -> Result<Self, String> {
        let (_, entries) = read_fbrb(path)?;
        Ok(Self::from_entries(entries, path))
    }

    fn from_entries(entries: Vec<FbrbEntry>, path: &Path) -> Self {
        let parts = entries
            .into_iter()
            .filter(|e| {
                let k = key(&e.name);
                k.starts_with("objects/weapons/") && k.ends_with(".dbx")
            })
            .map(|e| (e.name, e.data))
            .collect();
        Self {
            parts,
            path: path.to_path_buf(),
        }
    }

    /// The player's BF1943 levels-common under an install: the Xbox file port-bf1943 extracted (DICE's data as it
    /// ships), else xenolith's port of it.
    #[must_use]
    pub fn find(opfor: &Path) -> Option<PathBuf> {
        [
            opfor
                .join("work")
                .join("bf1943")
                .join("extracted")
                .join("dist")
                .join("xenon")
                .join("levels")
                .join("levels-common-00.fbrb"),
            opfor
                .join("modules")
                .join("bf1943")
                .join("ported")
                .join("dist")
                .join("xenon")
                .join("levels")
                .join("levels-common-00.fbrb"),
        ]
        .into_iter()
        .find(|p| p.is_file())
    }
}

/// What happened to one field BF1943's instance has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FieldClass {
    /// Installed value set to BF1943's.
    Copied,
    /// Already BF1943's.
    Equal,
    /// Different, kept: the PC platform's input ([`platform`]).
    Platform,
    /// Different, kept: presentation ([`presentation`]).
    Presentation,
    /// BFBC2's schema has no such field.
    NoField,
    /// A value of another kind or size, an array of another length, or an enum not copied: kept.
    Unmatched,
    /// Another BF1943 weapon wrote this shared installed instance with another value: the first one kept.
    Conflict,
}

/// One field of the audit.
#[derive(Debug, Clone)]
pub struct FieldNote {
    /// The Vanilla weapon (installed partition).
    pub weapon: String,
    /// The installed partition and instance type holding the field.
    pub at: String,
    /// The field's path in the instance.
    pub path: String,
    /// BF1943's value.
    pub bf1943: String,
    /// The installed value before.
    pub installed: String,
    /// What happened.
    pub class: FieldClass,
}

/// What [`apply_vanilla_values`] / [`restore_base_values`] did to one bundle.
#[derive(Debug, Default, Clone)]
pub struct ValueReport {
    /// Partitions changed (or, with `check`, that would change).
    pub updated: usize,
    /// Partitions already as wanted.
    pub already_ok: usize,
    /// Every field met.
    pub notes: Vec<FieldNote>,
    /// Weapons or instances that could not be paired.
    pub warnings: Vec<String>,
}

impl ValueReport {
    /// How many fields fell in `class`.
    #[must_use]
    pub fn count(&self, class: FieldClass) -> usize {
        self.notes.iter().filter(|n| n.class == class).count()
    }
}

/// A reference's target: `(partition, guid)`, the partition `own` for a local one; `None` for `null`.
fn ref_target(r: &[u8], own: &str) -> Option<(String, Vec<u8>)> {
    let r = String::from_utf8_lossy(r);
    if r.is_empty() || r.eq_ignore_ascii_case("null") {
        return None;
    }
    match r.rsplit_once('/') {
        Some((p, g)) => Some((key(p), upper(g.as_bytes()))),
        None => Some((key(own), upper(r.as_bytes()))),
    }
}

fn value_text(d: &EditDbx, n: NodeId, name: &str) -> String {
    match d.kind(n) {
        TEXT => d
            .text(n)
            .map(|t| String::from_utf8_lossy(t).into_owned())
            .unwrap_or_default(),
        NUMBERS => numbers(d.raw(n)).map_or_else(
            |_| String::from("?"),
            |(size, vals)| {
                vals.iter()
                    .map(|v| number_text(v, size, name).unwrap_or_else(|_| "?".into()))
                    .collect::<Vec<_>>()
                    .join("/")
            },
        ),
        _ => match d.raw(n) {
            [_, 0] => "false".into(),
            [_, 1] => "true".into(),
            r => format!("{r:02x?}"),
        },
    }
}

fn is_value_type(t: &str) -> bool {
    VALUE_TYPES.contains(&t)
}

fn compatible(a: &str, b: &str) -> bool {
    a == b || (PROJECTILE_TYPES.contains(&a) && PROJECTILE_TYPES.contains(&b))
}

/// A field's children with their path names: `name` attributes, unnamed items by their index (`[i]`).
fn named_children(d: &EditDbx, n: NodeId) -> Vec<(String, NodeId)> {
    let mut i = 0usize;
    d.children(n)
        .unwrap_or_default()
        .iter()
        .map(|&c| match d.attr(c, b"name") {
            Some(name) => (String::from_utf8_lossy(name).into_owned(), c),
            None => {
                i += 1;
                (format!("[{}]", i - 1), c)
            }
        })
        .collect()
}

fn find_named(list: &[(String, NodeId)], name: &str) -> Option<NodeId> {
    list.iter().find(|(n, _)| n == name).map(|&(_, c)| c)
}

/// An instance: its partition (lower case) and its upper-case guid.
type InstanceKey = (String, Vec<u8>);

/// One pairing of a BF1943 instance with an installed one, to walk.
struct Pair {
    src: (String, Vec<u8>),
    dst: (String, Vec<u8>),
}

/// The walk over one Vanilla weapon.
struct Walk<'s, 'b> {
    src: Partitions<'s>,
    dst: Partitions<'b>,
    /// Field writes by (installed partition, guid, path): BF1943's raw value and the weapon that wrote it.
    written: HashMap<(InstanceKey, String), (Vec<u8>, String)>,
    visited: BTreeSet<(String, Vec<u8>)>,
    changed: BTreeSet<String>,
    report: ValueReport,
}

impl Walk<'_, '_> {
    fn weapon(&mut self, installed: &str, bf1943: &str) {
        let weapon = installed.to_string();
        let start = |parts: &mut Partitions<'_>, p: &str| -> Option<Vec<u8>> {
            let d = parts.doc(p)?;
            let inst = d.of_type(b".SoldierWeaponData").into_iter().next()?;
            d.attr(inst, b"guid").map(upper)
        };
        let Some(dg) = start(&mut self.dst, installed) else {
            self.report
                .warnings
                .push(format!("{installed}: not in the bundle (or no SoldierWeaponData)"));
            return;
        };
        let Some(sg) = start(&mut self.src, bf1943) else {
            self.report.warnings.push(format!(
                "{installed}: BF1943's {bf1943} is not in the source (or no SoldierWeaponData)"
            ));
            return;
        };
        let mut queue = vec![Pair {
            src: (key(bf1943), sg),
            dst: (key(installed), dg),
        }];
        while let Some(p) = queue.pop() {
            self.pair(&weapon, &p, &mut queue);
        }
    }

    fn pair(&mut self, weapon: &str, p: &Pair, queue: &mut Vec<Pair>) {
        // a shared installed instance already walked from another weapon: compared only (conflicts noted)
        let compare_only = !self.visited.insert(p.dst.clone());
        let Some(sdoc) = self.src.doc(&p.src.0) else {
            return;
        };
        let Some(sinst) = sdoc.instance(&p.src.1, upper) else {
            return;
        };
        let stype = short_type(sdoc, sinst);
        // a snapshot of BF1943's side (a separate document from the installed one)
        let sdoc = sdoc.clone();
        let Some(ddoc) = self.dst.doc(&p.dst.0) else {
            return;
        };
        let Some(dinst) = ddoc.instance(&p.dst.1, upper) else {
            return;
        };
        let dtype = short_type(ddoc, dinst);
        if !compatible(&stype, &dtype) {
            self.report.warnings.push(format!(
                "{weapon}: BF1943 {stype} paired with installed {dtype} at {}: not walked",
                p.dst.0
            ));
            return;
        }
        if stype != dtype {
            self.report.warnings.push(format!(
                "{weapon}: BF1943's {stype} is an installed {dtype} at {} (same-named fields copied)",
                p.dst.0
            ));
        }
        let at = format!("{} {dtype}", p.dst.0);
        let copy = is_value_type(&stype) && stype != "SoldierWeaponData";
        let mut ctx = FieldCtx {
            weapon,
            at: &at,
            src_part: &p.src.0,
            dst_part: &p.dst.0,
            dst_guid: &p.dst.1,
            copy,
            compare_only,
            refs: Vec::new(),
            changed: false,
        };
        self.fields(&sdoc, sinst, &p.dst.0, dinst, "", &mut ctx);
        if ctx.changed {
            self.changed.insert(p.dst.0.clone());
        }
        for (s, d) in ctx.refs {
            queue.push(Pair { src: s, dst: d });
        }
    }

    #[allow(clippy::too_many_lines)]
    fn fields(&mut self, sdoc: &EditDbx, s: NodeId, dpart: &str, d: NodeId, prefix: &str, ctx: &mut FieldCtx<'_>) {
        let skids = named_children(sdoc, s);
        let dkids = match self.dst.doc(dpart) {
            Some(doc) => named_children(doc, d),
            None => return,
        };
        let s_items = skids.iter().filter(|(n, _)| n.starts_with('[')).count();
        let d_items = dkids.iter().filter(|(n, _)| n.starts_with('[')).count();
        for (name, sc) in &skids {
            let path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            if name.starts_with('[') && s_items != d_items {
                if ctx.copy && name == "[0]" {
                    self.note(ctx, &path, "array", "array", FieldClass::Unmatched);
                }
                continue;
            }
            let dc = find_named(&dkids, name).or_else(|| {
                (prefix == "FireLogic" && RECOIL_FIELDS.contains(&name.as_str()))
                    .then(|| {
                        let doc = self.dst.doc(dpart)?;
                        let recoil = doc.child(d, b"Recoil")?;
                        doc.child(recoil, name.as_bytes())
                    })
                    .flatten()
            });
            let sref = sdoc.attr(*sc, b"ref").map(<[u8]>::to_vec);
            let Some(dc) = dc else {
                if ctx.copy && sref.is_none() {
                    let v = value_text(sdoc, *sc, name);
                    self.note(ctx, &path, &v, "", FieldClass::NoField);
                }
                continue;
            };
            let Some(doc) = self.dst.doc(dpart) else {
                return;
            };
            if let Some(sr) = sref {
                if name == "HaloAimer" && ctx.copy {
                    self.halo_aimer(ctx, &path, &sr, dpart, dc);
                    continue;
                }
                // follow a reference both sides make to instances of value types
                let dr = doc.attr(dc, b"ref").map(<[u8]>::to_vec);
                if let (Some(st), Some(dt)) = (ref_target(&sr, ctx.src_part), dr.and_then(|r| ref_target(&r, dpart)))
                    && st.0.starts_with("objects/weapons/")
                    && dt.0.starts_with("objects/weapons/")
                    && self.is_value_target(&st, &dt)
                {
                    ctx.refs.push((st, dt));
                }
                continue;
            }
            let skind = sdoc.kind(*sc);
            let dkind = doc.kind(dc);
            if skind == CONTAINER {
                if dkind == CONTAINER {
                    self.fields(sdoc, *sc, dpart, dc, &path, ctx);
                }
                continue;
            }
            if !ctx.copy {
                continue;
            }
            let sv = value_text(sdoc, *sc, name);
            let dv = value_text(doc, dc, name);
            let same_kind = dkind == skind;
            let equal = same_kind
                && if skind == TEXT {
                    sdoc.text(*sc) == doc.text(dc)
                } else {
                    sdoc.raw(*sc) == doc.raw(dc)
                };
            let fits = same_kind
                && if skind == TEXT {
                    ENUM_FIELDS.contains(&name.as_str())
                } else {
                    sdoc.raw(*sc).len() == doc.raw(dc).len()
                };
            if equal {
                self.note_write(ctx, &path, sdoc.raw(*sc), &sv, &dv, FieldClass::Equal);
                continue;
            }
            if platform(&path) {
                self.note(ctx, &path, &sv, &dv, FieldClass::Platform);
                continue;
            }
            if presentation(&path) {
                self.note(ctx, &path, &sv, &dv, FieldClass::Presentation);
                continue;
            }
            if !fits {
                self.note(ctx, &path, &sv, &dv, FieldClass::Unmatched);
                continue;
            }
            let raw = if skind == TEXT {
                sdoc.text(*sc).unwrap_or_default().to_vec()
            } else {
                sdoc.raw(*sc).to_vec()
            };
            let class = self.note_write(ctx, &path, &raw, &sv, &dv, FieldClass::Copied);
            if class != FieldClass::Copied || ctx.compare_only {
                continue;
            }
            let Some(doc) = self.dst.doc(dpart) else {
                return;
            };
            let ok = if skind == TEXT {
                doc.set_text(dc, &raw).is_ok()
            } else {
                doc.set_raw(dc, raw).is_ok()
            };
            ctx.changed |= ok;
        }
    }

    /// The aiming instance's `HaloAimer`: the PC instance [`pc_halo_aimer_ref`] gives BF1943's own reference
    /// (written like a value: noted, conflicts kept first-come).
    fn halo_aimer(&mut self, ctx: &mut FieldCtx<'_>, path: &str, sref: &[u8], dpart: &str, dc: NodeId) {
        let sv = String::from_utf8_lossy(sref).into_owned();
        let Some(doc) = self.dst.doc(dpart) else {
            return;
        };
        let dv = String::from_utf8_lossy(doc.attr(dc, b"ref").unwrap_or_default()).into_owned();
        let Some(want) = pc_halo_aimer_ref(&sv) else {
            self.note(ctx, path, &sv, &dv, FieldClass::Unmatched);
            return;
        };
        let class = if dv.eq_ignore_ascii_case(&want) {
            FieldClass::Equal
        } else {
            FieldClass::Copied
        };
        let class = self.note_write(ctx, path, want.as_bytes(), &sv, &dv, class);
        if class != FieldClass::Copied || ctx.compare_only {
            return;
        }
        let Some(doc) = self.dst.doc(dpart) else {
            return;
        };
        ctx.changed |= doc.set_ref(dc, want.as_bytes()).is_ok();
    }

    /// Whether both targets are instances of compatible value types.
    fn is_value_target(&mut self, s: &(String, Vec<u8>), d: &(String, Vec<u8>)) -> bool {
        let st = self
            .src
            .doc(&s.0)
            .and_then(|doc| doc.instance(&s.1, upper).map(|i| short_type(doc, i)));
        let dt = self
            .dst
            .doc(&d.0)
            .and_then(|doc| doc.instance(&d.1, upper).map(|i| short_type(doc, i)));
        matches!((st, dt), (Some(a), Some(b)) if is_value_type(&a) && compatible(&a, &b))
    }

    fn note(&mut self, ctx: &FieldCtx<'_>, path: &str, sv: &str, dv: &str, class: FieldClass) {
        if ctx.compare_only {
            return;
        }
        self.report.notes.push(FieldNote {
            weapon: ctx.weapon.to_string(),
            at: ctx.at.to_string(),
            path: path.to_string(),
            bf1943: sv.to_string(),
            installed: dv.to_string(),
            class,
        });
    }

    /// Records BF1943's value for a field (a conflict when another weapon wrote another value there first).
    fn note_write(
        &mut self,
        ctx: &FieldCtx<'_>,
        path: &str,
        raw: &[u8],
        sv: &str,
        dv: &str,
        class: FieldClass,
    ) -> FieldClass {
        let k = ((ctx.dst_part.to_string(), ctx.dst_guid.to_vec()), path.to_string());
        match self.written.get(&k) {
            Some((first, by)) if first.as_slice() != raw => {
                let by = by.clone();
                self.report.notes.push(FieldNote {
                    weapon: ctx.weapon.to_string(),
                    at: ctx.at.to_string(),
                    path: path.to_string(),
                    bf1943: sv.to_string(),
                    installed: format!("{dv} (shared with {by}, whose BF1943 value is kept)"),
                    class: FieldClass::Conflict,
                });
                FieldClass::Conflict
            }
            Some(_) => class,
            None => {
                self.written.insert(k, (raw.to_vec(), ctx.weapon.to_string()));
                if !ctx.compare_only {
                    self.note(ctx, path, sv, dv, class);
                }
                class
            }
        }
    }
}

struct FieldCtx<'a> {
    weapon: &'a str,
    at: &'a str,
    src_part: &'a str,
    dst_part: &'a str,
    dst_guid: &'a [u8],
    copy: bool,
    compare_only: bool,
    refs: Vec<(InstanceKey, InstanceKey)>,
    changed: bool,
}

/// The installed partitions Vanilla's values may change: each Vanilla weapon's partition and the weapon partitions
/// its references reach through instances of [`VALUE_TYPES`] (firing, shared projectiles and sway).
#[must_use]
pub fn vanilla_partitions(entries: &[FbrbEntry]) -> BTreeSet<String> {
    let mut parts = Partitions::new(entries.iter().map(|e| (e.name.as_str(), e.data.as_slice())));
    let mut out = BTreeSet::new();
    let mut queue: Vec<String> = VANILLA_SOURCES.iter().map(|(i, _)| key(i)).collect();
    while let Some(p) = queue.pop() {
        if out.contains(&p) {
            continue;
        }
        let Some(doc) = parts.doc(&p) else {
            continue;
        };
        out.insert(p.clone());
        let mut next = Vec::new();
        for inst in doc.instances() {
            if !is_value_type(&short_type(doc, inst)) {
                continue;
            }
            for n in doc.walk(inst) {
                if let Some((tp, _)) = doc.attr(n, b"ref").and_then(|r| ref_target(r, &p))
                    && tp != p
                    && tp.starts_with("objects/weapons/")
                {
                    next.push(tp);
                }
            }
        }
        for tp in next {
            let is_value = parts.doc(&tp).is_some_and(|d| {
                d.instances()
                    .into_iter()
                    .any(|i| is_value_type(&short_type(d, i)) && short_type(d, i) != "SoldierWeaponData")
            });
            if is_value {
                queue.push(tp);
            }
        }
    }
    out
}

/// Writes BF1943's own values (`src`) into the Vanilla kit weapons of one level bundle's `entries` (with `check`,
/// only reports what would change).
///
/// # Errors
/// A changed partition does not write.
pub fn apply_vanilla_values(entries: &mut [FbrbEntry], src: &Source, check: bool) -> Result<ValueReport, String> {
    let index: HashMap<String, usize> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| key(&e.name).strip_suffix(".dbx").map(|p| (p.to_string(), i)))
        .collect();
    let (changed, docs, mut report) = {
        let mut walk = Walk {
            src: Partitions::new(src.parts.iter().map(|(n, d)| (n.as_str(), d.as_slice()))),
            dst: Partitions::new(entries.iter().map(|e| (e.name.as_str(), e.data.as_slice()))),
            written: HashMap::new(),
            visited: BTreeSet::new(),
            changed: BTreeSet::new(),
            report: ValueReport::default(),
        };
        for (installed, bf1943) in VANILLA_SOURCES {
            walk.weapon(installed, bf1943);
        }
        let mut docs = BTreeMap::new();
        for p in &walk.changed {
            if let Some(d) = walk.dst.docs.remove(p) {
                let bytes = d.write().map_err(|e| format!("{p}: write: {e}"))?;
                docs.insert(p.clone(), bytes);
            }
        }
        (walk.changed, docs, walk.report)
    };
    let touched = vanilla_partitions(entries);
    for p in &touched {
        let Some(&i) = index.get(p) else {
            continue;
        };
        match docs.get(p) {
            Some(bytes) if *bytes != entries[i].data => {
                report.updated += 1;
                if !check {
                    entries[i].data.clone_from(bytes);
                }
            }
            _ => report.already_ok += 1,
        }
    }
    for p in changed.difference(&touched) {
        report
            .warnings
            .push(format!("{p}: changed outside the Vanilla partitions (not written)"));
    }
    Ok(report)
}

/// Puts back each partition Vanilla may change ([`vanilla_partitions`]) as the level's `.ww2base` (`base`) has it:
/// BF1943+'s BFBC2-convention values.
#[must_use]
pub fn restore_base_values(entries: &mut [FbrbEntry], base: &[FbrbEntry], check: bool) -> ValueReport {
    let mut report = ValueReport::default();
    let base_index: HashMap<String, &FbrbEntry> = base.iter().map(|e| (key(&e.name), e)).collect();
    let touched = vanilla_partitions(base);
    for e in entries.iter_mut() {
        let k = key(&e.name);
        let Some(p) = k.strip_suffix(".dbx") else {
            continue;
        };
        if !touched.contains(p) {
            continue;
        }
        match base_index.get(&k) {
            Some(b) if b.data != e.data => {
                report.updated += 1;
                if !check {
                    e.data.clone_from(&b.data);
                }
            }
            Some(_) => report.already_ok += 1,
            None => report.warnings.push(format!("{p}: not in the .ww2base, left as it is")),
        }
    }
    report
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The audit as JSON: the level, the source, the warnings and one object per field.
fn audit_json(level: &str, source: &Path, rep: &ValueReport) -> String {
    let warnings: Vec<String> = rep.warnings.iter().map(|w| json_str(w)).collect();
    let fields: Vec<String> = rep
        .notes
        .iter()
        .map(|n| {
            format!(
                "  {{\"weapon\": {}, \"at\": {}, \"path\": {}, \"bf1943\": {}, \"installed\": {}, \"class\": \"{:?}\"}}",
                json_str(&n.weapon),
                json_str(&n.at),
                json_str(&n.path),
                json_str(&n.bf1943),
                json_str(&n.installed),
                n.class
            )
        })
        .collect();
    format!(
        "{{\"level\": {}, \"source\": {}, \"partitions_to_change\": {}, \"warnings\": [{}],\n\"fields\": [\n{}\n]}}\n",
        json_str(level),
        json_str(&source.display().to_string()),
        rep.updated,
        warnings.join(", "),
        fields.join(",\n")
    )
}

/// `opfor-cli bf1943-weapon-audit <level-00.fbrb> [--source <levels-common-00.fbrb>] [--json <out>]`: BF1943's own
/// values against one installed level's Vanilla weapons, field by field (what [`apply_vanilla_values`] would copy,
/// and what it keeps and why). Exit status 1 when a copyable field still differs.
///
/// # Errors
/// Missing arguments, unreadable bundles, or fields still to copy.
pub fn cmd_bf1943_weapon_audit(root: &Path, args: &[String]) -> Result<(), String> {
    let mut level = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a.starts_with("--") {
            it.next();
        } else if level.is_none() {
            level = Some(a.as_str());
        }
    }
    let level = level.ok_or(
        "usage: opfor-cli bf1943-weapon-audit <level-00.fbrb> [--source <levels-common-00.fbrb>] [--json <out>]",
    )?;
    let source = crate::bfbc1::flag_val(args, "--source")
        .or_else(|| Source::find(root))
        .ok_or("BF1943's levels-common not found (give --source)")?;
    let src = Source::load(&source)?;
    let (_, mut entries) = read_fbrb(Path::new(level))?;
    let rep = apply_vanilla_values(&mut entries, &src, true)?;
    let mut per: BTreeMap<&str, BTreeMap<String, usize>> = BTreeMap::new();
    for n in &rep.notes {
        *per.entry(&n.weapon)
            .or_default()
            .entry(format!("{:?}", n.class))
            .or_default() += 1;
    }
    for (w, counts) in &per {
        println!("{w}: {counts:?}");
    }
    for w in &rep.warnings {
        println!("  warning: {w}");
    }
    for (p, why) in STAND_INS {
        println!("  stand-in: {p}: {why}");
    }
    let to_copy = rep.count(FieldClass::Copied);
    println!(
        "bf1943-weapon-audit: {} fields: {to_copy} to copy, {} equal, {} platform, {} presentation, {} no BFBC2 field, \
         {} unmatched, {} conflicts; {} partitions would change",
        rep.notes.len(),
        rep.count(FieldClass::Equal),
        rep.count(FieldClass::Platform),
        rep.count(FieldClass::Presentation),
        rep.count(FieldClass::NoField),
        rep.count(FieldClass::Unmatched),
        rep.count(FieldClass::Conflict),
        rep.updated
    );
    if let Some(out) = crate::bfbc1::flag_val(args, "--json") {
        std::fs::write(&out, audit_json(level, &src.path, &rep))
            .map_err(|e| format!("write {}: {e}", out.display()))?;
    }
    if to_copy > 0 {
        return Err(format!("{to_copy} fields differ from BF1943's own values"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use opfor_vfs::kitsets::bf1943_vanilla;
    use x360_frostbite::dbx::{self, DbxFile, Element};
    use x360_frostbite::fbrb::BundleEntry;

    const WEAPON: &str = "Objects/Weapons/Handheld/Beach/M1Garand/M1Garand_WW2";
    const FIRING: &str = "Objects/Weapons/Handheld/Beach/M1Garand/M1Garand_Firing";
    const SRC_WEAPON: &str = "Objects/Weapons/Handheld/Beach/M1Garand/m1garand";
    const SRC_FIRING: &str = "Objects/Weapons/Handheld/Beach/M1Garand/m1garand_firing";

    fn num(f: &mut DbxFile, name: &str, v: [u8; 4]) -> Element {
        Element::numbers(f, "field", &[("name", name)], 4, &v)
    }

    fn boolean(f: &mut DbxFile, name: &str, v: bool) -> Element {
        Element::scalar(f, "field", 6, &[("name", name)], [1, u8::from(v)])
    }

    fn inst(f: &mut DbxFile, guid: &str, ty: &str, kids: Vec<Element>) -> Element {
        Element::container(
            f,
            "instance",
            &[("guid", guid), ("type", &format!("GameSharedResources.{ty}"))],
            kids,
        )
    }

    fn part(mut f: DbxFile, instances: Vec<Element>) -> Vec<u8> {
        let p = Element::container(&mut f, "partition", &[], instances);
        f.roots.push(p);
        dbx::write(&f).expect("write test dbx")
    }

    /// A weapon partition: its `SoldierWeaponData` names its firing partition, and a `Name` (presentation).
    fn weapon(firing: &str, name: &str) -> Vec<u8> {
        let mut f = DbxFile::default();
        let n = Element::text(&mut f, "field", &[("name", "Name")], name);
        let r = Element::text(
            &mut f,
            "field",
            &[
                ("name", "WeaponFiring"),
                ("ref", &format!("{}/AA01", firing.to_ascii_lowercase())),
            ],
            "",
        );
        let w = inst(&mut f, "BB01", "SoldierWeaponData", vec![n, r]);
        part(f, vec![w])
    }

    /// A firing partition, BF1943's schema (`bf1943`: flat recoil, `ShotLimit`, console trigger weight) or BFBC2's.
    fn firing(bf1943: bool, mags: i32, refill: bool, rof: f32, recoil: f32) -> Vec<u8> {
        let mut f = DbxFile::default();
        let pf = Element::text(&mut f, "field", &[("name", "PrimaryFire"), ("ref", "AA02")], "");
        let mut wf_kids = vec![pf];
        if bf1943 {
            wf_kids.push(num(&mut f, "ShotLimit", 0i32.to_be_bytes()));
        }
        let wf = inst(&mut f, "AA01", "WeaponFiringData", wf_kids);
        let rate = num(&mut f, "RateOfFire", rof.to_be_bytes());
        let trigger = num(
            &mut f,
            "TriggerPullWeight",
            if bf1943 { 0.1f32 } else { 0.5 }.to_be_bytes(),
        );
        let rec = num(&mut f, "MaxRecoilAngleX", recoil.to_be_bytes());
        let logic_kids = if bf1943 {
            vec![trigger, rate, rec]
        } else {
            let r = Element::container(&mut f, "complex", &[("name", "Recoil")], vec![rec]);
            vec![r, trigger, rate]
        };
        let logic = Element::container(&mut f, "complex", &[("name", "FireLogic")], logic_kids);
        let cap = num(&mut f, "MagazineCapacity", 8i32.to_be_bytes());
        let n = num(&mut f, "NumberOfMagazines", mags.to_be_bytes());
        let ar = boolean(&mut f, "AutoReplenishMagazine", refill);
        let ammo = Element::container(&mut f, "complex", &[("name", "Ammo")], vec![cap, n, ar]);
        let ff = inst(&mut f, "AA02", "FiringFunctionData", vec![logic, ammo]);
        part(f, vec![wf, ff])
    }

    fn entry(name: &str, data: Vec<u8>) -> BundleEntry {
        BundleEntry::new(format!("{name}.dbx"), "<non-resource>", data)
    }

    fn installed() -> Vec<FbrbEntry> {
        vec![
            entry(WEAPON, weapon(FIRING, "WW2 Garand")),
            entry(FIRING, firing(false, 6, false, 260.0, 0.0)),
            entry("Objects/Other/Thing", vec![1, 2, 3]),
        ]
    }

    fn source() -> Source {
        Source::from_entries(
            vec![
                entry(SRC_WEAPON, weapon(SRC_FIRING, "Garand")),
                entry(SRC_FIRING, firing(true, -1, true, 200.0, 1.5)),
            ],
            Path::new("levels-common-00.fbrb"),
        )
    }

    fn ammo(entries: &[FbrbEntry]) -> (String, String, String, String) {
        let e = entries.iter().find(|e| e.name.starts_with(FIRING)).expect("firing");
        let d = EditDbx::parse(&e.data).expect("parse");
        let ff = d.of_type(b".FiringFunctionData")[0];
        let get = |path: &[&[u8]], name: &str| {
            let mut n = ff;
            for p in path {
                n = d.child(n, p).expect("field");
            }
            value_text(&d, n, name)
        };
        (
            get(&[b"Ammo", b"NumberOfMagazines"], "NumberOfMagazines"),
            get(&[b"Ammo", b"AutoReplenishMagazine"], "AutoReplenishMagazine"),
            get(&[b"FireLogic", b"RateOfFire"], "RateOfFire"),
            get(&[b"FireLogic", b"Recoil", b"MaxRecoilAngleX"], "MaxRecoilAngleX"),
        )
    }

    #[test]
    fn vanilla_gets_bf1943s_values_and_the_pacific_set_gets_the_base_back() {
        let base = installed();
        let mut entries = installed();
        let src = source();

        let check = apply_vanilla_values(&mut entries.clone(), &src, true).expect("check");
        assert_eq!(check.updated, 1);
        let rep = apply_vanilla_values(&mut entries, &src, false).expect("apply");
        assert_eq!(rep.updated, 1, "{rep:?}");
        // endless reserves, the gadget refill, BF1943's rate of fire, its flat recoil field in BFBC2's Recoil complex
        assert_eq!(ammo(&entries), ("-1".into(), "true".into(), "200".into(), "1.5".into()));
        let class = |path: &str| rep.notes.iter().find(|n| n.path == path).map(|n| n.class);
        assert_eq!(class("Ammo/NumberOfMagazines"), Some(FieldClass::Copied));
        assert_eq!(class("FireLogic/MaxRecoilAngleX"), Some(FieldClass::Copied));
        assert_eq!(class("FireLogic/TriggerPullWeight"), Some(FieldClass::Platform));
        assert_eq!(class("ShotLimit"), Some(FieldClass::NoField));
        // the weapon partition's own SoldierWeaponData is followed, never written (its Name stays the installed one)
        assert_eq!(entries[0].data, base[0].data);
        assert_eq!(entries[2].data, base[2].data);

        // idempotent
        let again = apply_vanilla_values(&mut entries, &src, false).expect("again");
        assert_eq!((again.updated, again.count(FieldClass::Copied)), (0, 0));

        // BF1943+ restores the rebuild's bytes
        let back = restore_base_values(&mut entries, &base, false);
        assert_eq!(back.updated, 1);
        assert!(entries.iter().zip(&base).all(|(a, b)| a.data == b.data));
        assert_eq!(restore_base_values(&mut entries, &base, false).updated, 0);
    }

    /// A weapon partition whose `SoldierWeaponData` names its own aiming instance, which names `aimer`.
    fn aiming_weapon(firing: &str, aimer: &str) -> Vec<u8> {
        let mut f = DbxFile::default();
        let r = Element::text(
            &mut f,
            "field",
            &[
                ("name", "WeaponFiring"),
                ("ref", &format!("{}/AA01", firing.to_ascii_lowercase())),
            ],
            "",
        );
        let a = Element::text(&mut f, "field", &[("name", "AimingController"), ("ref", "BB02")], "");
        let w = inst(&mut f, "BB01", "SoldierWeaponData", vec![r, a]);
        let h = Element::text(&mut f, "field", &[("name", "HaloAimer"), ("ref", aimer)], "");
        let range = num(&mut f, "AimingRange", 1.6f32.to_be_bytes());
        let aiming = inst(&mut f, "BB02", "SoldierAimingSimulationData", vec![h, range]);
        part(f, vec![w, aiming])
    }

    fn halo_aimer_of(entries: &[FbrbEntry]) -> String {
        let e = entries.iter().find(|e| e.name.starts_with(WEAPON)).expect("weapon");
        let d = EditDbx::parse(&e.data).expect("parse");
        let a = d.of_type(b".SoldierAimingSimulationData")[0];
        let h = d.child(a, b"HaloAimer").expect("HaloAimer");
        String::from_utf8_lossy(d.attr(h, b"ref").expect("ref")).into_owned()
    }

    #[test]
    fn bf1943s_own_halo_aimer_maps_onto_bfbc2_pcs_instances() {
        let pc = |g: &str| format!("objects/soldiers/common/defaulthaloaimer/{g}");
        assert_eq!(
            pc_halo_aimer_ref("objects/soldiers/common/beach/defaulthaloaimer/E7B4F721-F199-4C5E-B625-C5F2E12AC6B8"),
            Some(pc("e7b4f721-f199-4c5e-b625-c5f2e12ac6b8"))
        );
        assert_eq!(
            pc_halo_aimer_ref("objects/soldiers/common/defaulthaloaimer/bf54914a-f08d-4ee2-bdeb-a06b4c569498"),
            Some(pc("bf54914a-f08d-4ee2-bdeb-a06b4c569498"))
        );
        // the knife aimer (either instance) -> the knife slot
        for g in [
            "2743e3b2-702f-43ef-abf0-8e542dd64ceb",
            "843d4fc5-f2db-4620-8287-6690761968b3",
        ] {
            assert_eq!(
                pc_halo_aimer_ref(&format!("objects/soldiers/common/defaultknifehaloaimer/{g}")),
                Some(pc("ce2e9e89-e5bc-4279-bc7e-a7d10b1de8f1"))
            );
        }
        assert_eq!(
            pc_halo_aimer_ref("objects/soldiers/common/beach/defaulthaloaimer/00000000"),
            None
        );
        assert_eq!(pc_halo_aimer_ref("objects/weapons/x/y"), None);
        assert_eq!(pc_halo_aimer_ref("null"), None);
    }

    /// The Garand bayonet: BF1943 aims it with the knife aimer, the rebuild with the rifle's; Vanilla points it at the
    /// knife slot, BF1943+ gets the rebuild's reference back.
    #[test]
    fn vanilla_bayonet_takes_the_knife_aimer_slot() {
        let rifle = "objects/soldiers/common/defaulthaloaimer/467d18bb-3bc0-457e-8190-cd5a025a7f6b";
        let knife = "objects/soldiers/common/defaultknifehaloaimer/2743e3b2-702f-43ef-abf0-8e542dd64ceb";
        let base = vec![
            entry(WEAPON, aiming_weapon(FIRING, rifle)),
            entry(FIRING, firing(false, 6, false, 260.0, 0.0)),
        ];
        let src = Source::from_entries(
            vec![
                entry(SRC_WEAPON, aiming_weapon(SRC_FIRING, knife)),
                entry(SRC_FIRING, firing(true, -1, true, 200.0, 1.5)),
            ],
            Path::new("levels-common-00.fbrb"),
        );
        let mut entries = base.clone();
        let rep = apply_vanilla_values(&mut entries, &src, false).expect("apply");
        assert_eq!(rep.updated, 2, "{rep:?}");
        assert_eq!(
            halo_aimer_of(&entries),
            "objects/soldiers/common/defaulthaloaimer/ce2e9e89-e5bc-4279-bc7e-a7d10b1de8f1"
        );
        let note = rep.notes.iter().find(|n| n.path == "HaloAimer").expect("noted");
        assert_eq!(note.class, FieldClass::Copied);
        // idempotent
        let again = apply_vanilla_values(&mut entries, &src, false).expect("again");
        assert_eq!(again.updated, 0);
        // BF1943+ restores the rebuild's reference
        assert_eq!(restore_base_values(&mut entries, &base, false).updated, 2);
        assert_eq!(halo_aimer_of(&entries), rifle);
    }

    #[test]
    fn vanilla_partitions_are_the_weapons_and_their_firing() {
        let parts = vanilla_partitions(&installed());
        assert_eq!(parts.into_iter().collect::<Vec<_>>(), vec![key(FIRING), key(WEAPON)]);
    }

    #[test]
    fn every_vanilla_kit_weapon_is_bf1943s_own_or_a_listed_stand_in() {
        let set = bf1943_vanilla();
        let sources: BTreeSet<String> = VANILLA_SOURCES.iter().map(|(i, _)| key(i)).collect();
        let stand_ins: BTreeSet<String> = STAND_INS.iter().map(|(i, _)| key(i)).collect();
        let mut kit_weapons = BTreeSet::new();
        for team in &set.teams {
            for kit in &team.kits {
                for w in &kit.weapons {
                    let k = key(&w.partition);
                    assert!(
                        sources.contains(&k) || stand_ins.contains(&k),
                        "{} names {} which is neither BF1943's own weapon nor a listed stand-in",
                        kit.name,
                        w.partition
                    );
                    // no Vietnam / BFBC2 donor beyond the listed stand-ins
                    if k.contains("/vietnam/") || k.contains("nam_") {
                        assert!(stand_ins.contains(&k), "{} is a donor partition", w.partition);
                    }
                    kit_weapons.insert(k);
                }
            }
        }
        // and every BF1943 source names a weapon the kits carry
        assert!(
            sources.is_subset(&kit_weapons),
            "{:?}",
            sources.difference(&kit_weapons).collect::<Vec<_>>()
        );
    }
}
