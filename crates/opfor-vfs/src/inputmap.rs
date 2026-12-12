//! The game's per-user input maps (`<Documents>\BFBC2\input\{shared,infantry,land,air}.dbx`, INP-FILE-1) and the
//! per-era pad layouts written into them (HOST-02).
//!
//! DICE's PC patch removed every pad binding from the four user-configurable concept partitions, so a pad drives
//! nothing in play. The game loads a user file's map in place of the partition's default when its
//! `MapDataVersion` is 11 or more (0x5B14C0 / 0x5B1567). This module:
//! - reads a partition in DbxEdit's XML form or a user file in the game's XML instance form ([`Doc::parse`]);
//! - builds a user map from the shipped partitions as the game itself saves it: the map's own concepts, then the
//!   `Shared` partition's concepts appended for `infantry`, `land` and `air` ([`user_map_from_partitions`]);
//! - writes an era's pad layout into a map, only into concepts that have no pad binding yet, so the player's and
//!   DICE's rows are never overwritten ([`apply_layout`]);
//! - writes the result in the game's own form ([`Doc::to_game_xml`]).
//!
//! The layouts ([`layout_for`]) follow each era's console default preset (BFBC2's Xbox default for the BFBC2 folder,
//! which BFBC2, Vietnam and Onslaught share); the deviations forced by the PC's concept model are documented in
//! the tables. No EA data is held here: the key / mouse rows come from the player's own install.

use std::collections::HashSet;

/// The four user maps, in the game's save order (0x1570EF0).
pub const USER_MAPS: [&str; 4] = ["shared", "infantry", "land", "air"];

/// The concept partition behind each user map (`Input/InputConfiguration`, INP-CFG-1).
#[must_use]
pub fn partition_for_map(map: &str) -> Option<&'static str> {
    Some(match map {
        "shared" => "BFBC2SharedInputConcepts",
        "infantry" => "BFBC2SoldierInputConcepts",
        "land" => "BFBC2VehicleInputConcepts",
        "air" => "BFBC2AirInputConcepts",
        _ => return None,
    })
}

/// The `MapDataVersion` the game requires to use a user file.
pub const MAP_DATA_VERSION: u32 = 11;

const T_PREFIX: &str = "GameSharedResources.";

/// One instance member: a field (name, text) or an array (name, items; references normalised to `GUID<UPPER>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Member {
    Field(String, String),
    Array(String, Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// Upper case, no `GUID` prefix.
    pub guid: String,
    /// The full type (`GameSharedResources.PadInputActionData`).
    pub ty: String,
    pub members: Vec<Member>,
}

impl Instance {
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&str> {
        self.members.iter().find_map(|m| match m {
            Member::Field(n, v) if n == name => Some(v.as_str()),
            _ => None,
        })
    }

    #[must_use]
    pub fn array(&self, name: &str) -> Option<&Vec<String>> {
        self.members.iter().find_map(|m| match m {
            Member::Array(n, v) if n == name => Some(v),
            _ => None,
        })
    }

    fn array_mut(&mut self, name: &str) -> Option<&mut Vec<String>> {
        self.members.iter_mut().find_map(|m| match m {
            Member::Array(n, v) if n == name => Some(v),
            _ => None,
        })
    }

    /// Set a field's text, appended when missing.
    pub fn set_field(&mut self, name: &str, value: &str) {
        for m in &mut self.members {
            if let Member::Field(n, v) = m
                && n == name
            {
                *v = value.to_string();
                return;
            }
        }
        self.members
            .push(Member::Field(name.to_string(), value.to_string()));
    }

    fn is(&self, short_type: &str) -> bool {
        self.ty.strip_prefix(T_PREFIX).unwrap_or(&self.ty) == short_type
    }
}

/// A partition or user file: its instances in file order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Doc {
    pub instances: Vec<Instance>,
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let i = tag.find(&key)? + key.len();
    let j = tag[i..].find('"')?;
    Some(&tag[i..i + j])
}

/// A reference as stored: `GUID<UPPER>`.
fn norm_ref(r: &str) -> String {
    let g = r.strip_prefix("GUID").unwrap_or(r);
    // DbxEdit writes cross-partition references as `<partition>/<instance>`: the instance is the last part
    let g = g.rsplit('/').next().unwrap_or(g);
    format!("GUID{}", g.to_ascii_uppercase())
}

/// The guid of a `GUID<...>` reference (upper case).
#[must_use]
pub fn ref_guid(r: &str) -> Option<&str> {
    r.strip_prefix("GUID")
}

impl Doc {
    /// Parse DbxEdit's partition XML (`<partition>` / `<instance>` / `<field>` / `<array>` with `<item ref=.../>`)
    /// or the game's XML instance form (`<root><instances>`, `<item>GUID...</item>`).
    ///
    /// # Errors
    /// An instance whose members are not fields or arrays of items, or a malformed tag.
    pub fn parse(text: &str) -> Result<Doc, String> {
        let text = text.trim_start_matches('\u{FEFF}');
        let mut doc = Doc::default();
        let mut rest = text;
        while let Some(i) = rest.find("<instance ") {
            let after = &rest[i..];
            let tag_end = after.find('>').ok_or("unterminated <instance> tag")?;
            let tag = &after[..tag_end];
            let guid = attr(tag, "guid").ok_or("instance without guid")?;
            let ty = attr(tag, "type").ok_or("instance without type")?;
            let close = after
                .find("</instance>")
                .ok_or_else(|| format!("instance {guid}: no </instance>"))?;
            let body = &after[tag_end + 1..close];
            doc.instances.push(Instance {
                guid: guid.to_ascii_uppercase(),
                ty: ty.to_string(),
                members: parse_members(body).map_err(|e| format!("instance {guid}: {e}"))?,
            });
            rest = &after[close + "</instance>".len()..];
        }
        Ok(doc)
    }

    #[must_use]
    pub fn get(&self, guid: &str) -> Option<&Instance> {
        self.instances
            .iter()
            .find(|i| i.guid.eq_ignore_ascii_case(guid))
    }

    fn index_of(&self, guid: &str) -> Option<usize> {
        self.instances
            .iter()
            .position(|i| i.guid.eq_ignore_ascii_case(guid))
    }

    fn first_of(&self, short_type: &str) -> Option<usize> {
        self.instances.iter().position(|i| i.is(short_type))
    }

    /// The map's `MapDataVersion` (a user file), if any.
    #[must_use]
    pub fn map_data_version(&self) -> Option<u32> {
        let i = self.first_of("EntryInputActionMapDataVersion")?;
        self.instances[i]
            .field("MapDataVersion")?
            .trim()
            .parse()
            .ok()
    }

    /// The game's XML instance form: UTF-8 with a BOM, LF line ends, tabs (as the game's writer 0x47B1E0).
    #[must_use]
    pub fn to_game_xml(&self) -> String {
        let mut s = String::from("\u{FEFF}<?xml version=\"1.0\"?>\n<root>\n\t<instances>\n");
        for inst in &self.instances {
            s.push_str(&format!(
                "\t\t<instance guid=\"{}\" type=\"{}\">\n",
                inst.guid, inst.ty
            ));
            for m in &inst.members {
                match m {
                    Member::Field(n, v) => {
                        s.push_str(&format!("\t\t\t<field name=\"{n}\">{v}</field>\n"));
                    }
                    Member::Array(n, items) => {
                        s.push_str(&format!("\t\t\t<array name=\"{n}\">\n"));
                        for it in items {
                            s.push_str(&format!("\t\t\t\t<item>{it}</item>\n"));
                        }
                        s.push_str("\t\t\t</array>\n");
                    }
                }
            }
            s.push_str("\t\t</instance>\n");
        }
        s.push_str("\t</instances>\n</root>");
        s
    }
}

fn parse_members(body: &str) -> Result<Vec<Member>, String> {
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(i) = rest.find('<') {
        rest = &rest[i..];
        if rest.starts_with("<field ") {
            let end = rest.find('>').ok_or("unterminated <field>")?;
            let tag = &rest[..end];
            let name = attr(tag, "name").ok_or("field without name")?.to_string();
            if tag.ends_with('/') {
                // `<field name="X" ref="..." />` (DbxEdit's reference form) or an empty field
                let v = attr(tag, "ref").map(norm_ref).unwrap_or_default();
                out.push(Member::Field(name, v));
                rest = &rest[end + 1..];
            } else {
                let close = rest.find("</field>").ok_or("no </field>")?;
                let v = rest[end + 1..close].to_string();
                out.push(Member::Field(name, v));
                rest = &rest[close + "</field>".len()..];
            }
        } else if rest.starts_with("<array ") {
            let end = rest.find('>').ok_or("unterminated <array>")?;
            let tag = &rest[..end];
            let name = attr(tag, "name").ok_or("array without name")?.to_string();
            if tag.ends_with('/') {
                out.push(Member::Array(name, Vec::new()));
                rest = &rest[end + 1..];
                continue;
            }
            let close = rest.find("</array>").ok_or("no </array>")?;
            let inner = &rest[end + 1..close];
            let mut items = Vec::new();
            let mut r = inner;
            while let Some(k) = r.find("<item") {
                r = &r[k..];
                let e = r.find('>').ok_or("unterminated <item>")?;
                let tag = &r[..e];
                if let Some(rf) = attr(tag, "ref") {
                    items.push(norm_ref(rf));
                    r = &r[e + 1..];
                } else {
                    let c = r.find("</item>").ok_or("no </item>")?;
                    let v = &r[e + 1..c];
                    items.push(if v.starts_with("GUID") {
                        norm_ref(v)
                    } else {
                        v.to_string()
                    });
                    r = &r[c + "</item>".len()..];
                }
            }
            out.push(Member::Array(name, items));
            rest = &rest[close + "</array>".len()..];
        } else if rest.starts_with("</") || rest.starts_with("<!--") {
            let end = rest.find('>').ok_or("unterminated tag")?;
            rest = &rest[end + 1..];
        } else {
            let end = rest.find('>').unwrap_or(rest.len().min(24));
            return Err(format!("unsupported member {}", &rest[..end]));
        }
    }
    Ok(out)
}

/// FNV-1a 64.
fn fnv(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for b in p.bytes().chain(std::iter::once(0)) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// A deterministic, version-4-shaped guid for an instance this module adds.
fn make_guid(taken: &HashSet<String>, parts: &[&str]) -> String {
    let mut salt = 0u32;
    loop {
        let s = salt.to_string();
        let mut p: Vec<&str> = parts.to_vec();
        p.push(&s);
        let a = fnv(&p);
        p.push("b");
        let b = fnv(&p);
        let g = format!(
            "{:08X}-{:04X}-4{:03X}-8{:03X}-{:012X}",
            (a >> 32) as u32,
            (a >> 16) as u16,
            (a & 0xFFF) as u16,
            (b >> 48) as u16 & 0xFFF,
            b & 0xFFFF_FFFF_FFFF
        );
        if !taken.contains(&g) {
            return g;
        }
        salt += 1;
    }
}

/// The map (`EntryInputActionMapData`) of a partition (its `EntryInputActionMapsData`'s default map) or of a
/// user file.
fn map_index(doc: &Doc) -> Result<usize, String> {
    if let Some(i) = doc.first_of("EntryInputActionMapsData") {
        let maps = &doc.instances[i];
        let k: usize = maps
            .field("DefaultInputActionMap")
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        let r = maps
            .array("InputActionMaps")
            .and_then(|a| a.get(k))
            .ok_or("partition: no InputActionMaps entry")?;
        let g = ref_guid(r).ok_or("partition: map reference")?;
        return doc
            .index_of(g)
            .ok_or_else(|| format!("partition: map {g} not in the partition"));
    }
    doc.first_of("EntryInputActionMapData")
        .ok_or_else(|| "no EntryInputActionMapData".to_string())
}

/// The concepts of a map (in `Actions` order) with their device entries, copied out of `doc`.
fn concept_block(doc: &Doc, map: &Instance) -> Result<(Vec<String>, Vec<Instance>), String> {
    let mut refs = Vec::new();
    let mut out = Vec::new();
    for r in map.array("Actions").cloned().unwrap_or_default() {
        let g = ref_guid(&r).ok_or("map: Actions item is not a reference")?;
        let c = doc
            .get(g)
            .ok_or_else(|| format!("map: concept {g} missing"))?;
        refs.push(r.clone());
        out.push(c.clone());
        for a in c.array("InputActions").cloned().unwrap_or_default() {
            let ag = ref_guid(&a).ok_or("concept: InputActions item is not a reference")?;
            let ai = doc
                .get(ag)
                .ok_or_else(|| format!("concept {g}: device entry {ag} missing"))?;
            out.push(ai.clone());
        }
    }
    Ok((refs, out))
}

/// A user map built from the shipped partitions, as the game saves it (INP-FILE-1): the version record, the map,
/// then each concept followed by its device entries; `shared`'s concepts are appended (pass `None` for the
/// `shared` map itself).
///
/// # Errors
/// A partition without its map or with a dangling reference.
pub fn user_map_from_partitions(main: &Doc, shared: Option<&Doc>) -> Result<Doc, String> {
    let mi = map_index(main)?;
    let map = &main.instances[mi];
    let (mut actions, mut body) = concept_block(main, map)?;
    if let Some(sh) = shared {
        let si = map_index(sh)?;
        let (sa, sb) = concept_block(sh, &sh.instances[si])?;
        actions.extend(sa);
        body.extend(sb);
    }
    let mut out_map = Instance {
        guid: map.guid.clone(),
        ty: map.ty.clone(),
        members: Vec::new(),
    };
    out_map
        .members
        .push(Member::Array("Actions".into(), actions));
    for m in &map.members {
        if let Member::Field(n, v) = m {
            out_map.members.push(Member::Field(n.clone(), v.clone()));
        }
    }
    let mut taken: HashSet<String> = body.iter().map(|i| i.guid.clone()).collect();
    taken.insert(map.guid.clone());
    let vguid = make_guid(&taken, &["version", &map.guid]);
    let version = Instance {
        guid: vguid,
        ty: format!("{T_PREFIX}EntryInputActionMapDataVersion"),
        members: vec![
            Member::Field("MapDataVersion".into(), MAP_DATA_VERSION.to_string()),
            Member::Field(
                "EntryInputActionMapData".into(),
                format!("GUID{}", map.guid),
            ),
        ],
    };
    let mut doc = Doc {
        instances: vec![version, out_map],
    };
    doc.instances.extend(body);
    Ok(doc)
}

// ---------------------------------------------------------------------------------------------------------------
// Pad layouts
// ---------------------------------------------------------------------------------------------------------------

/// One pad entry of a concept: an `IDB_` button or an `IDA_` axis, negated for an axis's minus half.
#[derive(Debug, Clone, PartialEq)]
pub struct PadBind {
    pub input: String,
    pub negate: bool,
}

/// A concept's pad entries in a layout.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub concept: String,
    pub binds: Vec<PadBind>,
    /// `UseSquareInput` (the console's `*Squared` stick controls).
    pub square: bool,
    /// `ScaleValue`.
    pub scale: f32,
    /// Add the concept to the map when it is missing (the console's seat cycle, `ConceptNextPosition`).
    pub add: bool,
    /// Keyboard keys (`IDK_*`) given to a concept this layout adds (`key=IDK_Tab`): a concept DICE kept in another
    /// partition keeps its key once the user map holds it. Never written into a concept the map already has.
    pub keys: Vec<String>,
}

/// An era's layout: rules per user map; `shared` rules apply to every map holding the concept.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    pub sections: Vec<(String, Vec<Rule>)>,
}

impl Layout {
    /// Parse the layout text: `[map]` sections of `Concept = input[, -input] [sq] [scale=x] [add] [key=IDK_x]`
    /// lines.
    ///
    /// # Errors
    /// A line outside a section, an unknown input or concept name, or a bad option.
    pub fn parse(text: &str) -> Result<Layout, String> {
        let mut l = Layout::default();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split(';').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if let Some(s) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                l.sections.push((s.trim().to_string(), Vec::new()));
                continue;
            }
            let (concept, spec) = line
                .split_once('=')
                .ok_or_else(|| format!("line {}: no '='", n + 1))?;
            let concept = concept.trim();
            if !CONCEPTS.contains(&concept) {
                return Err(format!("line {}: unknown concept {concept}", n + 1));
            }
            let mut rule = Rule {
                concept: concept.to_string(),
                binds: Vec::new(),
                square: false,
                scale: 1.0,
                add: false,
                keys: Vec::new(),
            };
            for part in spec.split(',') {
                for tok in part.split_whitespace() {
                    if tok == "sq" {
                        rule.square = true;
                    } else if tok == "add" {
                        rule.add = true;
                    } else if let Some(k) = tok.strip_prefix("key=") {
                        if !k.starts_with("IDK_") || k.len() < 5 {
                            return Err(format!("line {}: bad key {k}", n + 1));
                        }
                        rule.keys.push(k.to_string());
                    } else if let Some(v) = tok.strip_prefix("scale=") {
                        rule.scale = v
                            .parse()
                            .map_err(|_| format!("line {}: bad scale {v}", n + 1))?;
                    } else {
                        let (neg, name) = match tok.strip_prefix('-') {
                            Some(t) => (true, t),
                            None => (false, tok.strip_prefix('+').unwrap_or(tok)),
                        };
                        if !PAD_BUTTONS.contains(&name) && !PAD_AXES.contains(&name) {
                            return Err(format!("line {}: unknown pad input {name}", n + 1));
                        }
                        rule.binds.push(PadBind {
                            input: name.to_string(),
                            negate: neg,
                        });
                    }
                }
            }
            l.sections
                .last_mut()
                .ok_or_else(|| format!("line {}: outside a [section]", n + 1))?
                .1
                .push(rule);
        }
        Ok(l)
    }

    /// The rules that apply to a map: its own section's, then `shared`'s for concepts it does not set.
    #[must_use]
    pub fn rules_for(&self, map: &str) -> Vec<&Rule> {
        let own: Vec<&Rule> = self
            .sections
            .iter()
            .filter(|(s, _)| s == map)
            .flat_map(|(_, r)| r)
            .collect();
        let mut out = own.clone();
        if map != "shared" {
            for (s, rules) in &self.sections {
                if s == "shared" {
                    out.extend(
                        rules
                            .iter()
                            .filter(|r| !own.iter().any(|o| o.concept == r.concept)),
                    );
                }
            }
        }
        out
    }
}

/// `InputDevicePadButtons` names the layouts may use (the game's Logitech-profile names; HOST-02's pad read feeds
/// them: D-pad `L*`, A / B / X / Y = `Rdown` / `Rright` / `Rleft` / `Rup`, `Ltrigger` / `Rtrigger` = LT / RT,
/// `Ltrigger2` / `Rtrigger2` = LB / RB, `alt` = Back, `start`, stick clicks; `Rtopleft` / `Rtopright` = the host's
/// one-frame inventory-cycle pulses in BFBC1 / BF1943; in the `BFBC2` folder `Rtopleft` is Back held, the scoreboard).
pub const PAD_BUTTONS: [&str; 18] = [
    "IDB_Lup",
    "IDB_Ldown",
    "IDB_Lleft",
    "IDB_Lright",
    "IDB_Rup",
    "IDB_Rdown",
    "IDB_Rleft",
    "IDB_Rright",
    "IDB_Rtopleft",
    "IDB_Rtopright",
    "IDB_Lthumb",
    "IDB_Rthumb",
    "IDB_start",
    "IDB_alt",
    "IDB_Ltrigger",
    "IDB_Rtrigger",
    "IDB_Ltrigger2",
    "IDB_Rtrigger2",
];
/// The stick axes (`IDA_Axis0*` left, `IDA_Axis1*` right; Y up positive as the pad read fills them).
pub const PAD_AXES: [&str; 4] = ["IDA_Axis0X", "IDA_Axis0Y", "IDA_Axis1X", "IDA_Axis1Y"];

/// The `InputConceptIdentifiers` the layouts may name (from the exe's type info).
pub const CONCEPTS: [&str; 40] = [
    "ConceptMoveFB",
    "ConceptMoveLR",
    "ConceptYaw",
    "ConceptPitch",
    "ConceptRoll",
    "ConceptFire",
    "ConceptAltFire",
    "ConceptFireCountermeasure",
    "ConceptReload",
    "ConceptZoom",
    "ConceptToggleCamera",
    "ConceptSprint",
    "ConceptJump",
    "ConceptChangePose",
    "ConceptLie",
    "ConceptInteract",
    "ConceptCyclePrimaryInventory",
    "ConceptSelectInventoryItem1",
    "ConceptSelectInventoryItem2",
    "ConceptSelectInventoryItem3",
    "ConceptSelectInventoryItem4",
    "ConceptSelectInventoryItem5",
    "ConceptSelectInventoryItem6",
    "ConceptSelectInventoryItem9",
    "ConceptChangeVehicle",
    "ConceptBrake",
    "ConceptNextPosition",
    "ConceptCameraPitch",
    "ConceptCameraYaw",
    "ConceptMapZoom",
    "ConceptScoreboard",
    "ConceptCommMenu1",
    "ConceptSelectMeleeWeapon",
    "ConceptSnapViewCamera",
    "ConceptPushToTalk",
    "ConceptSayAllChat",
    "ConceptTeamChat",
    "ConceptSquadChat",
    "ConceptSelectEntry0",
    "ConceptSelectEntry1",
];

/// The console look response of an era, applied by the host to the right stick (HOST-02 live, 2026-12-06): the
/// game's Default concept partition binds the right stick to `ConceptYaw` / `ConceptPitch` unscaled, and on foot the
/// stick reached the PC soldier aimer (made for mouse counts) at that full range, whatever scale the user map's own
/// row carried: a stick just past its dead zone turned at about 120 degrees a second. So the host shapes the stick
/// itself (as OPFOR's tested pad read did): for a tilt `s` the console rate is `curve(s) x speed` rad/s, sent as
/// `rate x` [`PAD_RATE`]. On foot the rows are unscaled; vehicle rows on the right stick scale it back to 0 - 1
/// ([`LookTuning::vehicle_scale`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookTuning {
    /// The console's input polynomial: coefficients of `s^1 .. s^8`.
    pub curve: [f32; 8],
    /// The console aimer's yaw / pitch speeds.
    pub yaw_speed: f32,
    pub pitch_speed: f32,
    /// The look value per rad/s in this era ([`PAD_RATE`]).
    pub rate: f32,
}

/// The soldier look value per rad/s on foot, measured live (HOST-02, DX11, 2026-12-06), the same on both axes: BFBC2
/// MP_005 and BF1943 Wake turn about 1.75 rad/s for a value of 0.001; BFBC1 Harbour needs 100 times that (its era's
/// soldier aimer data differs). Whether the path counts per frame (frame-rate dependent) is not settled; HOST-04 owns
/// fine tuning.
pub const PAD_RATE: f32 = 1.0 / 1750.0;
/// BFBC1's look value per rad/s (see [`PAD_RATE`]).
pub const PAD_RATE_BFBC1: f32 = 1.0 / 17.5;

impl LookTuning {
    /// The console curve at tilt `s` (0 - 1).
    #[must_use]
    pub fn curve_at(&self, s: f32) -> f32 {
        let s = s.clamp(0.0, 1.0);
        let mut p = s;
        let mut v = 0.0;
        for c in self.curve {
            v += c * p;
            p *= s;
        }
        v
    }

    /// The stick value the host sends for a full tilt: (yaw axis, pitch axis).
    #[must_use]
    pub fn full_stick(&self) -> (f32, f32) {
        let t = self.curve_at(1.0);
        (t * self.yaw_speed * self.rate, t * self.pitch_speed * self.rate)
    }

    /// The `ScaleValue` a vehicle row on the right stick needs to see 0 - 1 again: (X, Y).
    #[must_use]
    pub fn vehicle_scale(&self) -> (f32, f32) {
        let (x, y) = self.full_stick();
        (1.0 / x, 1.0 / y)
    }
}

/// The look response per era folder (`docs/engine/input.md`, the games' aimers): BFBC2's Xbox 0.1x + 0.4x^2 at
/// 3.5 / 2.5 (its acceleration above 90 % left out); BF1943 0.3x + 0.4x^4 + 0.3x^8 at 4 / 1.5; BFBC1 0.3x + 0.7x^4
/// at 4.5 / 1.5.
#[must_use]
pub fn look_tuning(folder: &str) -> LookTuning {
    match folder {
        "BF1943" => LookTuning {
            curve: [0.3, 0.0, 0.0, 0.4, 0.0, 0.0, 0.0, 0.3],
            yaw_speed: 4.0,
            pitch_speed: 1.5,
            rate: PAD_RATE,
        },
        "BFBC1" => LookTuning {
            curve: [0.3, 0.0, 0.0, 0.7, 0.0, 0.0, 0.0, 0.0],
            yaw_speed: 4.5,
            pitch_speed: 1.5,
            rate: PAD_RATE_BFBC1,
        },
        _ => LookTuning {
            curve: [0.1, 0.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            yaw_speed: 3.5,
            pitch_speed: 2.5,
            rate: PAD_RATE,
        },
    }
}

/// BFBC2's Xbox default (map 0 of `DefaultSoldierInput`, `LandVehicleInput`, `SimpleHeliVehicleInput`; Onslaught's
/// Xbox DLC carries the same): the layout of the `BFBC2` folder (BFBC2, Vietnam, Onslaught).
///
/// Look: the host shapes the right stick to the era's console rate ([`look_tuning`]); soldier rows are unscaled and
/// vehicle rows on the right stick carry [`LookTuning::vehicle_scale`] (a test checks the numbers).
pub const LAYOUT_BFBC2: &str = "
[shared]
ConceptChangeVehicle = IDB_Rright         ; B: interact / enter / exit
ConceptToggleCamera = IDB_Lup             ; D-pad up
ConceptCommMenu1 = IDB_alt                ; Back tapped: order / spot
ConceptScoreboard = IDB_Rtopleft add key=IDK_Tab   ; Back held: scoreboard (host: Back held -> Rtopleft)
[infantry]
ConceptFire = IDB_Rtrigger
ConceptZoom = IDB_Ltrigger
ConceptReload = IDB_Rleft                 ; X
ConceptSelectInventoryItem6 = IDB_Ltrigger2   ; LB: throw grenade
ConceptSelectMeleeWeapon = IDB_Rtrigger2  ; RB: melee + alt fire
ConceptAltFire = IDB_Rtrigger2
ConceptCyclePrimaryInventory = IDB_Rtopright  ; Y: switch primary weapon (host pulse)
ConceptSelectInventoryItem3 = IDB_Lleft   ; D-pad left / right / down: PC slots 3 / 4 / 5
ConceptSelectInventoryItem4 = IDB_Lright
ConceptSelectInventoryItem5 = IDB_Ldown
ConceptMoveFB = IDA_Axis0Y sq
ConceptMoveLR = IDA_Axis0X sq
ConceptYaw = IDA_Axis1X                   ; the host shapes the right stick (LookTuning)
ConceptPitch = IDA_Axis1Y
ConceptJump = IDB_Rdown                   ; A: jump / parachute
ConceptSprint = IDB_Lthumb
ConceptChangePose = IDB_Rthumb
[land]
ConceptFire = IDB_Ltrigger2               ; LB
ConceptMoveFB = IDB_Rtrigger              ; RT throttle
ConceptBrake = IDB_Ltrigger               ; LT brake / reverse
ConceptMoveLR = IDA_Axis0X sq             ; steer
ConceptPitch = IDA_Axis1Y scale=1400      ; turret (right stick back to 0 - 1: LookTuning::vehicle_scale)
ConceptRoll = IDA_Axis1X scale=1000
ConceptZoom = IDB_Rtrigger2               ; RB: zoom / alt fire
ConceptSnapViewCamera = IDB_Ldown
ConceptSelectInventoryItem9 = IDB_Lleft   ; radio
ConceptNextPosition = IDB_Rdown add       ; A: change seat
[air]
ConceptFire = IDB_Ltrigger2
ConceptMoveFB = IDB_Rtrigger, -IDB_Ltrigger   ; RT climb, LT descend (no Brake concept in air)
ConceptPitch = IDA_Axis1Y scale=1400
ConceptYaw = IDA_Axis1X scale=1000
ConceptRoll = IDA_Axis0X sq
ConceptZoom = IDB_Rtrigger2
ConceptAltFire = IDB_Rtrigger2            ; RB: alt fire / countermeasure
ConceptSnapViewCamera = IDB_Ldown
ConceptSelectInventoryItem9 = IDB_Lleft
ConceptNextPosition = IDB_Rdown add
ConceptJump = IDB_Rdown                   ; UAV throttle (pilots: unmapped)
ConceptChangePose = IDB_Rleft             ; UAV brake
";

/// BF1943's Xbox default (inventory section 6.2). Look as [`LAYOUT_BFBC2`] with BF1943's [`look_tuning`].
pub const LAYOUT_BF1943: &str = "
[shared]
ConceptChangeVehicle = IDB_Rright
ConceptToggleCamera = IDB_Lup
ConceptCommMenu1 = IDB_alt
ConceptScoreboard = IDB_alt add key=IDK_Tab   ; Back: order + scoreboard (both bumpers cycle the inventory)
[infantry]
ConceptFire = IDB_Rtrigger
ConceptZoom = IDB_Ltrigger
ConceptReload = IDB_Rleft
ConceptSelectMeleeWeapon = IDB_Rup        ; Y: alt fire + melee
ConceptAltFire = IDB_Rup
ConceptCyclePrimaryInventory = IDB_Rtopright, -IDB_Rtopleft   ; RB / LB: cycle inventory (host pulses)
ConceptMoveFB = IDA_Axis0Y sq
ConceptMoveLR = IDA_Axis0X sq
ConceptYaw = IDA_Axis1X
ConceptPitch = IDA_Axis1Y
ConceptJump = IDB_Rdown
ConceptSprint = IDB_Lthumb
ConceptChangePose = IDB_Rthumb
[land]
ConceptFire = IDB_Rtrigger
ConceptMoveFB = IDB_Ltrigger              ; LT throttle
ConceptBrake = IDB_Ltrigger2              ; LB brake
ConceptMoveLR = IDA_Axis0X sq
ConceptPitch = IDA_Axis1Y scale=1166.6667
ConceptRoll = IDA_Axis1X scale=437.5
ConceptZoom = IDB_Rtrigger2               ; RB countermeasure / alt fire
ConceptSnapViewCamera = IDB_Ldown
ConceptSelectInventoryItem9 = IDB_Lleft   ; radio
ConceptNextPosition = IDB_Rdown add
[air]
ConceptFire = IDB_Rtrigger
ConceptMoveFB = IDB_Ltrigger              ; LT throttle
ConceptYaw = IDA_Axis0X sq                ; rudder
ConceptPitch = IDA_Axis1Y scale=1166.6667
ConceptRoll = IDA_Axis1X scale=437.5
ConceptZoom = IDB_Ltrigger2               ; LB zoom
ConceptAltFire = IDB_Rtrigger2            ; RB countermeasure
ConceptFireCountermeasure = IDB_Rtrigger2 ; RB: the planes' bombs (EiaFireCountermeasure, BF43-FIX-09; key X: DICE's Shared row)
ConceptSnapViewCamera = IDB_Ldown
ConceptNextPosition = IDB_Rdown add
";

/// BFBC1's Xbox default (inventory section 5.2). Look as [`LAYOUT_BFBC2`] with BFBC1's [`look_tuning`].
pub const LAYOUT_BFBC1: &str = "
[shared]
ConceptChangeVehicle = IDB_Rright
ConceptScoreboard = IDB_alt add key=IDK_Tab   ; Back: scoreboard
[infantry]
ConceptFire = IDB_Rtrigger
ConceptZoom = IDB_Ltrigger
ConceptReload = IDB_Rleft
ConceptSelectMeleeWeapon = IDB_Rup
ConceptAltFire = IDB_Rup
ConceptCyclePrimaryInventory = IDB_Rtopright, -IDB_Rtopleft   ; RB weapon / launcher, LB kit items
ConceptMoveFB = IDA_Axis0Y sq
ConceptMoveLR = IDA_Axis0X sq
ConceptYaw = IDA_Axis1X
ConceptPitch = IDA_Axis1Y
ConceptJump = IDB_Rdown
ConceptSprint = IDB_Lthumb
ConceptChangePose = IDB_Rthumb
[land]
ConceptFire = IDB_Rtrigger
ConceptMoveFB = IDB_Ltrigger
ConceptBrake = IDB_Ltrigger2
ConceptMoveLR = IDA_Axis0X sq
ConceptPitch = IDA_Axis1Y scale=11.6667
ConceptRoll = IDA_Axis1X scale=3.8889
ConceptZoom = IDB_Rtrigger2               ; tank countermeasure / alt fire
ConceptToggleCamera = IDB_Rthumb
ConceptSelectInventoryItem9 = IDB_Ldown   ; car radio
ConceptNextPosition = IDB_Rup add         ; Y: change seat
[air]
ConceptFire = IDB_Rtrigger
ConceptMoveFB = IDA_Axis0Y sq, IDB_Ltrigger2, -IDB_Ltrigger   ; LS up / LB throttle, LS down / LT brake
ConceptRoll = IDA_Axis0X sq
ConceptYaw = IDA_Axis1X scale=3.8889
ConceptPitch = IDA_Axis1Y scale=11.6667
ConceptAltFire = IDB_Rtrigger2
ConceptZoom = IDB_Rtrigger2
ConceptToggleCamera = IDB_Rthumb
ConceptNextPosition = IDB_Rup add
";

/// Pad rows earlier versions of this module wrote (HOST-02 of 2026-12-05: the stick look scaled in the bindings),
/// per era folder: a concept whose pad rows are exactly one of these is rewritten from the current layout, as if it
/// were unbound. A row the player set differs and is kept.
pub const RETIRED_ROWS: [(&str, &str); 3] = [
    (
        "BFBC2",
        "[infantry]
ConceptYaw = IDA_Axis1X sq scale=0.0556
ConceptPitch = IDA_Axis1Y sq scale=0.0694
         [land]
ConceptPitch = IDA_Axis1Y sq
ConceptRoll = IDA_Axis1X sq
         [air]
ConceptPitch = IDA_Axis1Y sq
ConceptYaw = IDA_Axis1X sq
",
    ),
    (
        "BF1943",
        "[infantry]
ConceptYaw = IDA_Axis1X sq scale=0.0635
ConceptPitch = IDA_Axis1Y sq scale=0.0417
         [land]
ConceptPitch = IDA_Axis1Y sq
ConceptRoll = IDA_Axis1X sq
         [air]
ConceptPitch = IDA_Axis1Y sq
ConceptRoll = IDA_Axis1X sq
",
    ),
    (
        "BFBC1",
        "[infantry]
ConceptYaw = IDA_Axis1X sq scale=0.1429
ConceptPitch = IDA_Axis1Y sq scale=0.0833
         [land]
ConceptPitch = IDA_Axis1Y sq
ConceptRoll = IDA_Axis1X sq
         [air]
ConceptYaw = IDA_Axis1X sq
ConceptPitch = IDA_Axis1Y sq
",
    ),
];

/// The retired rows of an era folder (an empty layout for none).
#[must_use]
pub fn retired_for(folder: &str) -> Layout {
    let f = if folder == "BF1943" || folder == "BFBC1" { folder } else { "BFBC2" };
    RETIRED_ROWS
        .iter()
        .find(|(n, _)| *n == f)
        .and_then(|(_, t)| Layout::parse(t).ok())
        .unwrap_or_default()
}

/// The layout text for an era's user folder (`BFBC2`, `BFBC1`, `BF1943`).
#[must_use]
pub fn layout_text_for(folder: &str) -> &'static str {
    match folder {
        "BFBC1" => LAYOUT_BFBC1,
        "BF1943" => LAYOUT_BF1943,
        _ => LAYOUT_BFBC2,
    }
}

/// The parsed layout for an era's user folder.
///
/// # Panics
/// Never for the built-in tables (a test parses each).
#[must_use]
pub fn layout_for(folder: &str) -> Layout {
    Layout::parse(layout_text_for(folder)).expect("built-in pad layout parses")
}

fn pad_is_bound(i: &Instance) -> bool {
    let b = i.field("Button").unwrap_or("IDB_Undefined");
    let a = i.field("Axis").unwrap_or("IDA_Undefined");
    b != "IDB_Undefined" || a != "IDA_Undefined"
}

fn analog_button(name: &str) -> bool {
    matches!(
        name,
        "IDB_Ltrigger" | "IDB_Rtrigger" | "IDB_Rtopleft" | "IDB_Rtopright"
    )
}

fn fmt_scale(v: f32) -> String {
    if (v - v.round()).abs() < f32::EPSILON {
        format!("{}", v.round() as i64)
    } else {
        format!("{v}")
    }
}

/// Unbind the pad rows of `map` that are exactly one of `retired`'s rules (inputs, halves, squaring, scale), so
/// [`apply_layout`] writes the current rows there. Returns one line per concept unbound.
///
/// # Errors
/// A map without its `EntryInputActionMapData`.
pub fn retire_rows(doc: &mut Doc, map: &str, retired: &Layout) -> Result<Vec<String>, String> {
    let mi = map_index(doc)?;
    let mut out = Vec::new();
    let actions = doc.instances[mi].array("Actions").cloned().unwrap_or_default();
    for rule in retired.rules_for(map) {
        for cg in actions.iter().filter_map(|r| ref_guid(r)) {
            let Some(c) = doc.get(cg) else { continue };
            if c.field("ConceptIdentifier") != Some(rule.concept.as_str()) {
                continue;
            }
            let bound: Vec<String> = c
                .array("InputActions")
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter_map(|r| ref_guid(r))
                .filter(|g| doc.get(g).is_some_and(|i| i.is("PadInputActionData") && pad_is_bound(i)))
                .map(str::to_string)
                .collect();
            if bound.len() != rule.binds.len() {
                continue;
            }
            let same = bound.iter().zip(&rule.binds).all(|(g, b)| {
                let Some(i) = doc.get(g) else { return false };
                let axis = b.input.starts_with("IDA_");
                let input = if axis { i.field("Axis") } else { i.field("Button") };
                input == Some(b.input.as_str())
                    && i.field("NegateValue").unwrap_or("false") == if b.negate { "true" } else { "false" }
                    && i.field("UseSquareInput").unwrap_or("false") == if axis && rule.square { "true" } else { "false" }
                    && i.field("ScaleValue").and_then(|v| v.parse::<f32>().ok()).is_some_and(|v| (v - rule.scale).abs() < 1e-4)
            });
            if !same {
                continue;
            }
            for g in &bound {
                if let Some(ix) = doc.index_of(g) {
                    let p = &mut doc.instances[ix];
                    for (n, v) in [
                        ("IsAnalog", "false"),
                        ("NegateValue", "false"),
                        ("Axis", "IDA_Undefined"),
                        ("ScaleValue", "1"),
                        ("UseSquareInput", "false"),
                        ("Button", "IDB_Undefined"),
                    ] {
                        p.set_field(n, v);
                    }
                }
            }
            out.push(format!("{map}: {} retired row unbound", rule.concept));
        }
    }
    Ok(out)
}

/// Write `layout`'s pad entries into user map `map` (one of [`USER_MAPS`]): only concepts with no bound pad entry
/// are touched (their unbound entries reused, missing ones added); concepts marked `add` are created when the map
/// lacks them. Keyboard and mouse entries are never changed. Returns one line per change (none when the map already
/// carries a pad row for every concept of the layout).
///
/// # Errors
/// A map without its `EntryInputActionMapData` or a dangling reference.
pub fn apply_layout(doc: &mut Doc, map: &str, layout: &Layout) -> Result<Vec<String>, String> {
    let mi = map_index(doc)?;
    let mut changes = Vec::new();
    let mut taken: HashSet<String> = doc.instances.iter().map(|i| i.guid.clone()).collect();
    for rule in layout.rules_for(map) {
        let actions = doc.instances[mi]
            .array("Actions")
            .cloned()
            .unwrap_or_default();
        let mut concepts: Vec<String> = actions
            .iter()
            .filter_map(|r| ref_guid(r))
            .filter(|g| {
                doc.get(g)
                    .and_then(|c| c.field("ConceptIdentifier"))
                    .is_some_and(|c| c == rule.concept)
            })
            .map(str::to_string)
            .collect();
        if concepts.is_empty() {
            if !rule.add {
                continue;
            }
            let g = make_guid(&taken, &[map, &rule.concept, "concept"]);
            taken.insert(g.clone());
            let mut key_refs = Vec::new();
            let mut key_insts = Vec::new();
            for (k, key) in rule.keys.iter().enumerate() {
                let kg = make_guid(&taken, &[map, &rule.concept, "key", &k.to_string()]);
                taken.insert(kg.clone());
                key_refs.push(format!("GUID{kg}"));
                key_insts.push(Instance {
                    guid: kg,
                    ty: format!("{T_PREFIX}KeyboardInputActionData"),
                    members: [("IsAnalog", "false"), ("NegateValue", "false"), ("Key", key.as_str())]
                        .iter()
                        .map(|(n, v)| Member::Field((*n).into(), (*v).into()))
                        .collect(),
                });
            }
            doc.instances.push(Instance {
                guid: g.clone(),
                ty: format!("{T_PREFIX}InputActionsData"),
                members: vec![
                    Member::Field("ConceptIdentifier".into(), rule.concept.clone()),
                    Member::Array("InputActions".into(), key_refs),
                ],
            });
            doc.instances.extend(key_insts);
            if let Some(a) = doc.instances[mi].array_mut("Actions") {
                a.push(format!("GUID{g}"));
            }
            changes.push(format!("{map}: {} added", rule.concept));
            concepts.push(g);
        }
        for cg in concepts {
            let ci = doc.index_of(&cg).ok_or("concept vanished")?;
            let items = doc.instances[ci]
                .array("InputActions")
                .cloned()
                .unwrap_or_default();
            let pads: Vec<String> = items
                .iter()
                .filter_map(|r| ref_guid(r))
                .filter(|g| doc.get(g).is_some_and(|i| i.is("PadInputActionData")))
                .map(str::to_string)
                .collect();
            if pads.iter().any(|g| doc.get(g).is_some_and(pad_is_bound)) {
                continue;
            }
            let mut free: Vec<String> = pads.clone();
            let mut insert_at = ci + 1 + items.len().min(doc.instances.len() - ci - 1);
            for (k, bind) in rule.binds.iter().enumerate() {
                let pos = free.iter().position(|g| {
                    doc.get(g)
                        .and_then(|i| i.field("NegateValue"))
                        .unwrap_or("false")
                        == if bind.negate { "true" } else { "false" }
                });
                let pi = if let Some(p) = pos {
                    let g = free.remove(p);
                    doc.index_of(&g).ok_or("pad entry vanished")?
                } else {
                    let g = make_guid(&taken, &[map, &rule.concept, "pad", &k.to_string()]);
                    taken.insert(g.clone());
                    let inst = Instance {
                        guid: g.clone(),
                        ty: format!("{T_PREFIX}PadInputActionData"),
                        members: [
                            ("IsAnalog", "false"),
                            ("NegateValue", "false"),
                            ("Axis", "IDA_Undefined"),
                            ("NormalizeInput", "false"),
                            ("ScaleValue", "1"),
                            ("UseSquareInput", "false"),
                            ("Button", "IDB_Undefined"),
                            ("Pov", "IDP_POV_Undefined"),
                        ]
                        .iter()
                        .map(|(n, v)| Member::Field((*n).into(), (*v).into()))
                        .collect(),
                    };
                    insert_at = insert_at.min(doc.instances.len());
                    doc.instances.insert(insert_at, inst);
                    insert_at += 1;
                    let ci = doc.index_of(&cg).ok_or("concept vanished")?;
                    if let Some(a) = doc.instances[ci].array_mut("InputActions") {
                        a.push(format!("GUID{g}"));
                    }
                    doc.index_of(&g).ok_or("pad entry vanished")?
                };
                let axis = bind.input.starts_with("IDA_");
                let p = &mut doc.instances[pi];
                p.set_field(
                    "IsAnalog",
                    if axis || analog_button(&bind.input) {
                        "true"
                    } else {
                        "false"
                    },
                );
                p.set_field("NegateValue", if bind.negate { "true" } else { "false" });
                p.set_field("Axis", if axis { &bind.input } else { "IDA_Undefined" });
                p.set_field("ScaleValue", &fmt_scale(rule.scale));
                p.set_field(
                    "UseSquareInput",
                    if axis && rule.square { "true" } else { "false" },
                );
                p.set_field("Button", if axis { "IDB_Undefined" } else { &bind.input });
                changes.push(format!(
                    "{map}: {} {}{}",
                    rule.concept,
                    if bind.negate { "-" } else { "+" },
                    bind.input
                ));
            }
        }
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARTITION: &str = r#"<?xml version="1.0"?>
<partition guid="03C03855-779D-4F40-9339-20006F13131C" primaryInstance="5780A065-4637-4FE3-9466-F8E589382CB9" exportMode="All">
	<instance guid="5780A065-4637-4FE3-9466-F8E589382CB9" type="GameSharedResources.EntryInputActionMapsData" id="BFBC2SoldierInputConcepts">
		<field name="Name">Input/BFBC2SoldierInputConcepts</field>
		<field name="DefaultInputActionMap">0</field>
		<array name="InputActionMaps">
			<item ref="1808a3c4-8c5b-4950-9c4c-21a020acaee6" />
		</array>
	</instance>
	<instance guid="C2A599E3-6D74-44D0-B56D-F1D57CA8B3CA" type="GameSharedResources.KeyboardInputActionData">
		<field name="IsAnalog">false</field>
		<field name="NegateValue">false</field>
		<field name="Key">IDK_R</field>
	</instance>
	<instance guid="1808A3C4-8C5B-4950-9C4C-21A020ACAEE6" type="GameSharedResources.EntryInputActionMapData">
		<array name="Actions">
			<item ref="aaaaaaaa-0000-0000-0000-000000000001" />
			<item ref="aaaaaaaa-0000-0000-0000-000000000002" />
		</array>
		<field name="PlatformSpecific">IampXenon</field>
		<field name="Slot">IAMESlot1</field>
	</instance>
	<instance guid="AAAAAAAA-0000-0000-0000-000000000001" type="GameSharedResources.InputActionsData">
		<field name="ConceptIdentifier">ConceptReload</field>
		<array name="InputActions">
			<item ref="c2a599e3-6d74-44d0-b56d-f1d57ca8b3ca" />
			<item ref="aaaaaaaa-0000-0000-0000-000000000003" />
		</array>
	</instance>
	<instance guid="AAAAAAAA-0000-0000-0000-000000000003" type="GameSharedResources.PadInputActionData">
		<field name="IsAnalog">false</field>
		<field name="NegateValue">false</field>
		<field name="Axis">IDA_Undefined</field>
		<field name="NormalizeInput">false</field>
		<field name="ScaleValue">1</field>
		<field name="UseSquareInput">false</field>
		<field name="Button">IDB_Undefined</field>
		<field name="Pov">IDP_POV_Undefined</field>
	</instance>
	<instance guid="AAAAAAAA-0000-0000-0000-000000000002" type="GameSharedResources.InputActionsData">
		<field name="ConceptIdentifier">ConceptYaw</field>
		<array name="InputActions">
		</array>
	</instance>
</partition>"#;

    const SHARED: &str = r#"<partition guid="1" primaryInstance="2">
	<instance guid="BBBBBBBB-0000-0000-0000-000000000000" type="GameSharedResources.EntryInputActionMapsData">
		<field name="DefaultInputActionMap">0</field>
		<array name="InputActionMaps">
			<item ref="bbbbbbbb-0000-0000-0000-000000000001" />
		</array>
	</instance>
	<instance guid="BBBBBBBB-0000-0000-0000-000000000001" type="GameSharedResources.EntryInputActionMapData">
		<array name="Actions">
			<item ref="bbbbbbbb-0000-0000-0000-000000000002" />
		</array>
		<field name="PlatformSpecific">IampXenon</field>
		<field name="Slot">IAMESlot1</field>
	</instance>
	<instance guid="BBBBBBBB-0000-0000-0000-000000000002" type="GameSharedResources.InputActionsData">
		<field name="ConceptIdentifier">ConceptChangeVehicle</field>
		<array name="InputActions">
			<item ref="bbbbbbbb-0000-0000-0000-000000000003" />
		</array>
	</instance>
	<instance guid="BBBBBBBB-0000-0000-0000-000000000003" type="GameSharedResources.KeyboardInputActionData">
		<field name="IsAnalog">false</field>
		<field name="NegateValue">false</field>
		<field name="Key">IDK_E</field>
	</instance>
</partition>"#;

    fn infantry() -> Doc {
        let main = Doc::parse(PARTITION).unwrap();
        let shared = Doc::parse(SHARED).unwrap();
        user_map_from_partitions(&main, Some(&shared)).unwrap()
    }

    #[test]
    fn builds_a_user_map_as_the_game_saves_it() {
        let d = infantry();
        assert_eq!(d.map_data_version(), Some(11));
        assert!(d.instances[0].is("EntryInputActionMapDataVersion"));
        assert_eq!(
            d.instances[0].field("EntryInputActionMapData"),
            Some("GUID1808A3C4-8C5B-4950-9C4C-21A020ACAEE6")
        );
        let map = &d.instances[1];
        assert_eq!(map.array("Actions").unwrap().len(), 3); // 2 own + 1 shared appended
        assert_eq!(map.field("Slot"), Some("IAMESlot1"));
        // concept then its device entries; the partition-only asset is gone
        let order: Vec<&str> = d.instances.iter().map(|i| i.guid.as_str()).collect();
        assert_eq!(order[2], "AAAAAAAA-0000-0000-0000-000000000001");
        assert_eq!(order[3], "C2A599E3-6D74-44D0-B56D-F1D57CA8B3CA");
        assert!(!d.instances.iter().any(|i| i.is("EntryInputActionMapsData")));
        // the game's form round-trips
        let xml = d.to_game_xml();
        assert!(xml.starts_with("\u{FEFF}<?xml version=\"1.0\"?>\n<root>\n\t<instances>\n"));
        assert!(xml.contains("<item>GUIDC2A599E3-6D74-44D0-B56D-F1D57CA8B3CA</item>"));
        assert_eq!(Doc::parse(&xml).unwrap(), d);
    }

    #[test]
    fn writes_pad_rows_only_into_unbound_concepts_and_keeps_keys() {
        let mut d = infantry();
        let l = Layout::parse(
            "[shared]\nConceptChangeVehicle = IDB_Rright\n[infantry]\nConceptReload = IDB_Rleft\nConceptYaw = IDA_Axis1X sq scale=0.0556\nConceptMoveFB = IDA_Axis0Y\n",
        )
        .unwrap();
        let ch = apply_layout(&mut d, "infantry", &l).unwrap();
        assert_eq!(ch.len(), 3, "{ch:?}"); // MoveFB is not in this map and not `add`
        // Reload reused its unbound pad entry; the key stays
        let pad = d.get("AAAAAAAA-0000-0000-0000-000000000003").unwrap();
        assert_eq!(pad.field("Button"), Some("IDB_Rleft"));
        assert_eq!(pad.field("IsAnalog"), Some("false"));
        assert!(d.to_game_xml().contains("IDK_R"));
        // Yaw had no pad entry: one added, axis, squared, scaled
        let yaw = d
            .instances
            .iter()
            .find(|i| i.field("ConceptIdentifier") == Some("ConceptYaw"))
            .unwrap();
        let g = yaw.array("InputActions").unwrap()[0].clone();
        let p = d.get(ref_guid(&g).unwrap()).unwrap();
        assert_eq!(p.field("Axis"), Some("IDA_Axis1X"));
        assert_eq!(p.field("UseSquareInput"), Some("true"));
        assert_eq!(p.field("ScaleValue"), Some("0.0556"));
        assert_eq!(p.field("Button"), Some("IDB_Undefined"));
        // the shared concept appended in infantry got B
        assert!(
            ch.iter()
                .any(|c| c.contains("ConceptChangeVehicle +IDB_Rright"))
        );
        // a second pass changes nothing: every concept is bound now
        let again = apply_layout(&mut d, "infantry", &l).unwrap();
        assert!(again.is_empty(), "{again:?}");
        // and the file still parses with every reference resolving
        let re = Doc::parse(&d.to_game_xml()).unwrap();
        for i in &re.instances {
            for m in &i.members {
                if let Member::Array(_, items) = m {
                    for it in items {
                        assert!(re.get(ref_guid(it).unwrap()).is_some(), "{it}");
                    }
                }
            }
        }
    }

    #[test]
    fn never_overwrites_a_players_pad_binding_and_adds_seat_cycle() {
        let mut d = infantry();
        // the player bound Reload to Y already
        d.instances
            .iter_mut()
            .find(|i| i.guid == "AAAAAAAA-0000-0000-0000-000000000003")
            .unwrap()
            .set_field("Button", "IDB_Rup");
        let l = Layout::parse(
            "[land]\nConceptReload = IDB_Rleft\nConceptNextPosition = IDB_Rdown add\n",
        )
        .unwrap();
        let ch = apply_layout(&mut d, "land", &l).unwrap();
        assert!(!ch.iter().any(|c| c.contains("ConceptReload")), "{ch:?}");
        assert!(ch.iter().any(|c| c == "land: ConceptNextPosition added"));
        assert_eq!(
            d.get("AAAAAAAA-0000-0000-0000-000000000003")
                .unwrap()
                .field("Button"),
            Some("IDB_Rup")
        );
        let map = &d.instances[map_index(&d).unwrap()];
        assert_eq!(map.array("Actions").unwrap().len(), 4);
    }

    #[test]
    fn negated_halves_take_negated_entries() {
        let mut d = infantry();
        let l = Layout::parse("[infantry]\nConceptReload = IDB_Rtrigger, -IDB_Ltrigger\n").unwrap();
        apply_layout(&mut d, "infantry", &l).unwrap();
        let c = d
            .instances
            .iter()
            .find(|i| i.field("ConceptIdentifier") == Some("ConceptReload"))
            .unwrap();
        let pads: Vec<&Instance> = c
            .array("InputActions")
            .unwrap()
            .iter()
            .filter_map(|r| d.get(ref_guid(r).unwrap()))
            .filter(|i| i.is("PadInputActionData"))
            .collect();
        assert_eq!(pads.len(), 2);
        assert_eq!(pads[0].field("Button"), Some("IDB_Rtrigger"));
        assert_eq!(pads[0].field("IsAnalog"), Some("true"));
        assert_eq!(pads[1].field("Button"), Some("IDB_Ltrigger"));
        assert_eq!(pads[1].field("NegateValue"), Some("true"));
    }

    #[test]
    fn built_in_layouts_parse_and_bind_no_button_twice_within_a_map_without_reason() {
        for folder in ["BFBC2", "BFBC1", "BF1943"] {
            let l = layout_for(folder);
            for map in USER_MAPS {
                let rules = l.rules_for(map);
                let mut seen = HashSet::new();
                for r in &rules {
                    assert!(
                        seen.insert(r.concept.clone()),
                        "{folder} {map}: {} twice",
                        r.concept
                    );
                    assert!(!r.binds.is_empty(), "{folder} {map}: {} unbound", r.concept);
                }
            }
            // every map binds fire somewhere, and soldiers move and look
            let inf = l.rules_for("infantry");
            for c in [
                "ConceptFire",
                "ConceptMoveFB",
                "ConceptYaw",
                "ConceptPitch",
                "ConceptChangeVehicle",
            ] {
                assert!(inf.iter().any(|r| r.concept == c), "{folder}: {c}");
            }
            for map in ["land", "air"] {
                let r = l.rules_for(map);
                for c in [
                    "ConceptFire",
                    "ConceptMoveFB",
                    "ConceptNextPosition",
                    "ConceptChangeVehicle",
                ] {
                    assert!(r.iter().any(|x| x.concept == c), "{folder} {map}: {c}");
                }
            }
        }
    }

    /// BF43-FIX-09: BF1943's planes drop bombs on the countermeasure action (`EiaFireCountermeasure`, through
    /// `BFBC2AirInputMapping`'s `ConceptFireCountermeasure`): RB on the pad, as BF1943's Xbox default; the key (X) is
    /// DICE's own row in the Shared concepts the air map takes.
    #[test]
    fn bf1943_planes_drop_bombs_on_rb() {
        let l = Layout::parse(LAYOUT_BF1943).unwrap();
        let rule = l
            .rules_for("air")
            .into_iter()
            .find(|r| r.concept == "ConceptFireCountermeasure")
            .expect("the bomb concept");
        assert_eq!(rule.binds.len(), 1);
        assert_eq!(rule.binds[0].input, "IDB_Rtrigger2");
        assert!(!rule.binds[0].negate && !rule.add);
    }

    /// HOST-02: the scoreboard is a Default-partition concept (Tab) DICE's shared controls screen lists; a layout
    /// that adds it to a user map gives it its key too, so the keyboard keeps Tab, and a second pass changes nothing.
    #[test]
    fn an_added_concept_keeps_its_key() {
        let mut d = infantry();
        let l = Layout::parse("[shared]
ConceptScoreboard = IDB_Rtopleft add key=IDK_Tab
").unwrap();
        let ch = apply_layout(&mut d, "infantry", &l).unwrap();
        assert!(ch.iter().any(|c| c == "infantry: ConceptScoreboard added"), "{ch:?}");
        let c = d
            .instances
            .iter()
            .find(|i| i.field("ConceptIdentifier") == Some("ConceptScoreboard"))
            .unwrap();
        let entries: Vec<&Instance> = c
            .array("InputActions")
            .unwrap()
            .iter()
            .filter_map(|r| d.get(ref_guid(r).unwrap()))
            .collect();
        assert_eq!(entries.len(), 2);
        assert!(entries[0].is("KeyboardInputActionData"));
        assert_eq!(entries[0].field("Key"), Some("IDK_Tab"));
        assert_eq!(entries[1].field("Button"), Some("IDB_Rtopleft"));
        // the file keeps concept-then-entries order and every reference resolves
        let re = Doc::parse(&d.to_game_xml()).unwrap();
        let ci = re.index_of(&c.guid).unwrap();
        assert!(re.instances[ci + 1].is("KeyboardInputActionData"));
        assert!(re.instances[ci + 2].is("PadInputActionData"));
        assert!(apply_layout(&mut d, "infantry", &l).unwrap().is_empty());
        // every built-in layout gives the pad a scoreboard and keeps Tab
        for folder in ["BFBC2", "BFBC1", "BF1943"] {
            for map in USER_MAPS {
                let r = layout_for(folder);
                let s = r.rules_for(map).into_iter().find(|r| r.concept == "ConceptScoreboard");
                let s = s.unwrap_or_else(|| panic!("{folder} {map}: no scoreboard"));
                assert!(s.add && s.keys == ["IDK_Tab"], "{folder} {map}");
            }
        }
        assert!(Layout::parse("[shared]
ConceptScoreboard = IDB_alt key=Tab
").is_err());
    }

    /// HOST-02 live: the look is shaped by the host; soldier rows unscaled, vehicle right-stick rows scaled back to
    /// 0 - 1 by exactly the era's full-stick value; rows of the earlier version are rewritten, a player's are kept.
    #[test]
    fn look_rows_match_the_tuning_and_retired_rows_are_rewritten() {
        for folder in ["BFBC2", "BFBC1", "BF1943"] {
            let tune = look_tuning(folder);
            let (sx, sy) = tune.vehicle_scale();
            let l = layout_for(folder);
            for r in l.rules_for("infantry") {
                if r.concept == "ConceptYaw" || r.concept == "ConceptPitch" {
                    assert!(!r.square && (r.scale - 1.0).abs() < 1e-6, "{folder} {}", r.concept);
                }
            }
            for map in ["land", "air"] {
                for r in l.rules_for(map) {
                    for b in &r.binds {
                        let want = match b.input.as_str() {
                            "IDA_Axis1X" => sx,
                            "IDA_Axis1Y" => sy,
                            _ => continue,
                        };
                        assert!((r.scale / want - 1.0).abs() < 1e-5, "{folder} {map} {}: {} vs {want}", r.concept, r.scale);
                        assert!(!r.square, "{folder} {map} {}", r.concept);
                    }
                }
            }
            assert!(!retired_for(folder).sections.is_empty());
        }
        // BFBC2: full stick 0.001 / 0.000714 (the console's 1.75 / 1.25 rad/s)
        let (x, y) = look_tuning("BFBC2").full_stick();
        assert!((x - 0.001).abs() < 1e-7 && (y - 1.25 / 1750.0).abs() < 1e-7);
        // migration: the old row goes, the new one comes; a player's row stays
        let mut d = infantry();
        let old = Layout::parse("[infantry]
ConceptYaw = IDA_Axis1X sq scale=0.0556
").unwrap();
        apply_layout(&mut d, "infantry", &old).unwrap();
        let ch = retire_rows(&mut d, "infantry", &retired_for("BFBC2")).unwrap();
        assert_eq!(ch, ["infantry: ConceptYaw retired row unbound"]);
        let new = Layout::parse("[infantry]
ConceptYaw = IDA_Axis1X
").unwrap();
        assert_eq!(apply_layout(&mut d, "infantry", &new).unwrap().len(), 1);
        assert!(retire_rows(&mut d, "infantry", &retired_for("BFBC2")).unwrap().is_empty());
        let mut d = infantry();
        let mine = Layout::parse("[infantry]
ConceptYaw = IDA_Axis1X sq scale=0.03
").unwrap();
        apply_layout(&mut d, "infantry", &mine).unwrap();
        assert!(retire_rows(&mut d, "infantry", &retired_for("BFBC2")).unwrap().is_empty());
    }

    #[test]
    fn bad_layout_lines_are_refused() {
        assert!(Layout::parse("ConceptFire = IDB_Rtrigger\n").is_err());
        assert!(Layout::parse("[infantry]\nConceptNope = IDB_Rtrigger\n").is_err());
        assert!(Layout::parse("[infantry]\nConceptFire = IDB_Nope\n").is_err());
        assert!(Layout::parse("[infantry]\nConceptFire = IDB_Rtrigger scale=x\n").is_err());
    }

    #[test]
    fn partition_names_and_folders() {
        assert_eq!(partition_for_map("land"), Some("BFBC2VehicleInputConcepts"));
        assert_eq!(partition_for_map("x"), None);
        assert_eq!(layout_text_for("Vietnam"), LAYOUT_BFBC2);
        assert_eq!(layout_text_for("BF1943"), LAYOUT_BF1943);
    }
}
