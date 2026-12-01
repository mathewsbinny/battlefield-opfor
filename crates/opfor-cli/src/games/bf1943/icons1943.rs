//! BF1943's minimap icon data in BFBC2's PC classes (round FIX6, VR2's V3).
//!
//! BF1943's `menu/minimap/icons_data` (the Xbox 360 HUD bundle `hud_multiplayer_cq`, laid over the `mp_common` and
//! `ww2_common` ingame bundles by `era-ui-input-parity`) is a `UI.UIAnimatedTextureData` whose `Groups` are
//! `UI.UIAnimatedTextureDataGroup`s of `UI.UIAnimatedTextureDataInfo`s. BFBC2Game.exe has neither class (its
//! names are not in the exe; DICE's PC data uses `UI.UIAnimatedTextureGroup` of `UI.UIAnimatedTextureFrame`), so
//! the partition loads with every group null and the HUD's icon-set load (0xF9C9E0) reads a group's +0x60 through a
//! null pointer at 0xF9CAA3: the Wake crash of VR2's sessions d1 / d2.
//!
//! Each BF1943 group becomes DICE's group, field for field in DICE's order: `Color`, `Frames` (the `Infos`),
//! `BlinkFrames` (the `BlinkInfos`), `Icon`, `Width`, `Height`, `FrameRate`, `Rotation`, `StickOnBorder`,
//! `VerticalTextAnchor`, `HorizontalTextAnchor`, then the four fields BF1943 does not have:
//! - `IconColor` and `RotationSpeed`: DICE's own values for the same `Icon` in BFBC2's stock icons_data, else DICE's
//!   most common ones (1/1/1/1 and 0, 101 and 124 of DICE's 125 groups);
//! - `MaxTime` / `MaxTimeBlink`: the frame list's length in time, as DICE's data has it (all 250 lists of the stock
//!   icons_data): a float32 clock from 0 that each frame advances by `1 / FrameRate` (float32), and for a frame
//!   rate of 0 the default NaN `0xFFC00000` (12 lists); an empty list is 0.
//!
//! BF1943's `ScaleIconSizeDist` has no PC field and is dropped. Each info becomes DICE's frame: `Texture` (empty, as
//! all of DICE's 219), `Delay`, `UVRect` = MinU / MinV / MaxU / MaxV (DICE's order: its UV rectangles' second value
//! is the V one) and `Time`, the clock at that frame in its group's list (DICE's 219 frames, all matched).

use std::collections::HashMap;

use x360_frostbite::dbx::{self, Body, DbxFile, Element, NUMBERS};

pub const BF43_GROUP: &str = "UI.UIAnimatedTextureDataGroup";
pub const BF43_INFO: &str = "UI.UIAnimatedTextureDataInfo";
pub const PC_GROUP: &str = "UI.UIAnimatedTextureGroup";
pub const PC_FRAME: &str = "UI.UIAnimatedTextureFrame";

/// DICE's `MaxTime` for a frame rate of 0 (the stock data's bits).
pub const NAN_BITS: u32 = 0xFFC0_0000;

/// What a translation did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Translated {
    pub groups: usize,
    pub frames: usize,
    /// groups whose IconColor / RotationSpeed came from DICE's group of the same Icon
    pub from_dice: usize,
    /// fields dropped (BF1943's ScaleIconSizeDist, any other field the PC class does not have)
    pub dropped: usize,
    /// groups that had BF1943's `ScaleIconSizeDist` field (audited explicitly since PC `UIAnimatedTextureGroup` lacks it)
    pub scale_icon_size_dist_groups: usize,
}

/// The clock at each frame of a list and the list's length in time, as float32 bits (DICE's rule, module doc).
#[must_use]
pub fn frame_times(n: usize, frame_rate: i32) -> (Vec<u32>, u32) {
    if n == 0 {
        return (Vec::new(), 0);
    }
    let mut times = vec![0u32; n];
    if frame_rate == 0 {
        // DICE's lists of frame rate 0: the first (only) frame at 0, the length NaN
        return (times, NAN_BITS);
    }
    let dt = 1.0f32 / frame_rate as f32;
    let mut t = 0.0f32;
    for slot in &mut times {
        *slot = t.to_bits();
        t += dt;
    }
    (times, t.to_bits())
}

/// A 4-byte numbers field of these words.
fn num_field(d: &mut DbxFile, tag: &str, name: &str, words: &[u32]) -> Element {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_be_bytes()).collect();
    Element::numbers(d, tag, &[("name", name)], 4, &bytes)
}

/// The words of a 4-byte numbers element.
fn words(e: &Element) -> Option<Vec<u32>> {
    if e.kind != NUMBERS {
        return None;
    }
    let (size, vals) = dbx::numbers(e.raw()).ok()?;
    (size == 4)
        .then(|| {
            vals.iter()
                .map(|b| <[u8; 4]>::try_from(*b).map(u32::from_be_bytes))
                .collect::<Result<Vec<_>, _>>()
                .ok()
        })
        .flatten()
}

fn word(e: &Element) -> Option<u32> {
    words(e).filter(|w| w.len() == 1).map(|w| w[0])
}

fn refs(d: &DbxFile, i: &Element, name: &str) -> Vec<String> {
    d.child(i, name)
        .map(|a| {
            a.children()
                .iter()
                .filter_map(|c| d.attr(c, "ref").map(str::to_ascii_lowercase))
                .collect()
        })
        .unwrap_or_default()
}

/// Set the value of the attribute `key` of `e` to `value` (an id of `d`'s table).
fn set_attr(d: &DbxFile, e: &mut Element, key: &str, value: u32) {
    if let Some(a) = e.attributes.iter_mut().find(|(k, _)| d.str(*k) == key) {
        a.1 = value;
    }
}

fn children_mut(e: &mut Element) -> Option<&mut Vec<Element>> {
    match &mut e.body {
        Body::Container(c) => Some(c),
        _ => None,
    }
}

/// DICE's IconColor (4 words) and RotationSpeed (1 word) per Icon, from BFBC2's stock icons_data.
#[must_use]
pub fn dice_icon_extras(stock: &DbxFile) -> HashMap<String, (Vec<u32>, u32)> {
    let mut out = HashMap::new();
    for g in stock
        .instances()
        .filter(|i| stock.attr(i, "type") == Some(PC_GROUP))
    {
        let Some(icon) = stock.child(g, "Icon").map(|e| stock.text(e).to_owned()) else {
            continue;
        };
        let color = stock
            .child(g, "IconColor")
            .and_then(words)
            .filter(|w| w.len() == 4);
        let speed = stock.child(g, "RotationSpeed").and_then(word);
        if let (Some(c), Some(s)) = (color, speed) {
            out.entry(icon).or_insert((c, s));
        }
    }
    out
}

const ONE: u32 = 0x3F80_0000;

/// Translate BF1943's icon classes in `d` to DICE's PC ones (module doc). `dice`: [`dice_icon_extras`] of the
/// stock icons_data. A partition without BF1943's classes is left as it is.
pub fn translate(
    d: &mut DbxFile,
    dice: &HashMap<String, (Vec<u32>, u32)>,
) -> Result<Translated, String> {
    // the tree is taken out so its strings can grow while it is edited
    let mut roots = std::mem::take(&mut d.roots);
    let r = translate_roots(d, &mut roots, dice);
    d.roots = roots;
    r
}

fn translate_roots(
    d: &mut DbxFile,
    roots: &mut [Element],
    dice: &HashMap<String, (Vec<u32>, u32)>,
) -> Result<Translated, String> {
    let mut done = Translated::default();
    let Some(part) = roots.first_mut() else {
        return Ok(done);
    };
    let Some(kids) = children_mut(part) else {
        return Ok(done);
    };
    // each info's clock, from the group lists that hold it
    let mut times: HashMap<String, u32> = HashMap::new();
    for g in kids
        .iter()
        .filter(|i| d.tag(i) == "instance" && d.attr(i, "type") == Some(BF43_GROUP))
    {
        let rate = d.child(g, "FrameRate").and_then(word).unwrap_or(0) as i32;
        for list in ["Infos", "BlinkInfos"] {
            let r = refs(d, g, list);
            let (t, _) = frame_times(r.len(), rate);
            for (guid, bits) in r.into_iter().zip(t) {
                if let Some(old) = times.insert(guid.clone(), bits)
                    && old != bits
                {
                    return Err(format!(
                        "icons_data: info {guid} sits in two lists at different times"
                    ));
                }
            }
        }
    }
    let instances: Vec<usize> = kids
        .iter()
        .enumerate()
        .filter(|(_, i)| d.tag(i) == "instance")
        .map(|(k, _)| k)
        .collect();
    for k in instances {
        let inst = &mut kids[k];
        let ty = d.attr(inst, "type").map(str::to_owned);
        match ty.as_deref() {
            Some(BF43_GROUP) => {
                let rate = d.child(inst, "FrameRate").and_then(word).unwrap_or(0) as i32;
                let (_, max_time) = frame_times(refs(d, inst, "Infos").len(), rate);
                let (_, max_blink) = frame_times(refs(d, inst, "BlinkInfos").len(), rate);
                let icon = d
                    .child(inst, "Icon")
                    .map(|e| d.text(e).to_owned())
                    .unwrap_or_default();
                let (icon_color, speed) = match dice.get(&icon) {
                    Some((c, s)) => {
                        done.from_dice += 1;
                        (c.clone(), *s)
                    }
                    None => (vec![ONE; 4], 0),
                };
                let mut old: Vec<Element> =
                    children_mut(inst).map(std::mem::take).unwrap_or_default();
                let mut new_kids = Vec::new();
                for (from, to) in [
                    ("Color", "Color"),
                    ("Infos", "Frames"),
                    ("BlinkInfos", "BlinkFrames"),
                    ("Icon", "Icon"),
                    ("Width", "Width"),
                    ("Height", "Height"),
                    ("FrameRate", "FrameRate"),
                    ("Rotation", "Rotation"),
                    ("StickOnBorder", "StickOnBorder"),
                    ("VerticalTextAnchor", "VerticalTextAnchor"),
                    ("HorizontalTextAnchor", "HorizontalTextAnchor"),
                ] {
                    let k = old
                        .iter()
                        .position(|c| d.attr(c, "name") == Some(from))
                        .ok_or_else(|| format!("icons_data: a {BF43_GROUP} has no {from}"))?;
                    let mut e = old.remove(k);
                    let to_id = d.intern(to);
                    set_attr(d, &mut e, "name", to_id);
                    new_kids.push(e);
                }
                new_kids.push(num_field(d, "complex", "IconColor", &icon_color));
                new_kids.push(num_field(d, "field", "MaxTime", &[max_time]));
                new_kids.push(num_field(d, "field", "MaxTimeBlink", &[max_blink]));
                new_kids.push(num_field(d, "field", "RotationSpeed", &[speed]));
                if old.iter().any(|c| d.attr(c, "name") == Some("ScaleIconSizeDist")) {
                    done.scale_icon_size_dist_groups += 1;
                }
                done.dropped += old.len();
                inst.body = Body::Container(new_kids);
                let t = d.intern(PC_GROUP);
                set_attr(d, inst, "type", t);
                done.groups += 1;
            }
            Some(BF43_INFO) => {
                let guid = d.attr(inst, "guid").unwrap_or("").to_ascii_lowercase();
                let w = |name: &str| {
                    d.child(inst, name)
                        .and_then(word)
                        .ok_or_else(|| format!("icons_data: info {guid} has no {name}"))
                };
                let uv = [w("MinU")?, w("MinV")?, w("MaxU")?, w("MaxV")?];
                let delay = d
                    .child(inst, "Delay")
                    .cloned()
                    .ok_or_else(|| format!("icons_data: info {guid} has no Delay"))?;
                let time = times.get(&guid).copied().unwrap_or(0);
                done.dropped += inst.children().len().saturating_sub(6);
                let texture = Element::text(d, "field", &[("name", "Texture")], "");
                let uv_rect = num_field(d, "complex", "UVRect", &uv);
                let time_field = num_field(d, "field", "Time", &[time]);
                inst.body = Body::Container(vec![texture, delay, uv_rect, time_field]);
                let t = d.intern(PC_FRAME);
                set_attr(d, inst, "type", t);
                done.frames += 1;
            }
            _ => {}
        }
    }
    Ok(done)
}

/// The classes of `d` BFBC2's PC data never uses here (BF1943's icon classes left over): for the build's check.
#[must_use]
pub fn leftover_bf43_classes(d: &DbxFile) -> usize {
    d.instances()
        .filter(|i| matches!(d.attr(i, "type"), Some(BF43_GROUP | BF43_INFO)))
        .count()
}

/// `(field name, kind)` of each child of an instance, the shape DICE's class has in the data.
#[cfg(test)]
#[must_use]
pub fn shape(d: &DbxFile, i: &Element) -> Vec<(String, u8)> {
    use dbx::{CONTAINER, TEXT};
    i.children()
        .iter()
        .map(|c| {
            let kind = if c.kind == CONTAINER && c.children().is_empty() {
                TEXT
            } else {
                c.kind
            };
            (d.attr(c, "name").unwrap_or("").to_owned(), kind)
        })
        .collect()
}

/// The BF1943 icon set (`menu/minimap/icons0` + `icons_data`) as entries of the era common bundle (round FIX7a, VR3's
/// C1). A Wake session loads ww2_common's and mp_common's ingame bundles, and both held that set: two `icons_data`
/// partitions with the same partition GUID and the same instance GUIDs. With both loaded only the first group of the
/// HUD's icons_data resolved (live: groups 1-108 of 109 null at 0x00F9CAA0). DICE never loads two: Vietnam's
/// nam_common carries only its own `icons_nam*` set, the `icons0` / `icons_data` set is mp_common's alone. So the era
/// common bundle drops these entries; mp_common (the BF1943 module's) keeps the one set.
pub const ERA_COMMON_DUPLICATES: &[&str] = &[
    "menu/minimap/icons_data.dbx",
    "menu/minimap/icons0.dbx",
    "menu/minimap/icons0.res",
];

/// Remove [`ERA_COMMON_DUPLICATES`] from an era common bundle's entries; returns the names removed.
pub fn drop_era_common_icon_set(entries: &mut Vec<crate::bfbc1::FbrbEntry>) -> Vec<String> {
    let mut gone = Vec::new();
    entries.retain(|e| {
        let dup = ERA_COMMON_DUPLICATES
            .iter()
            .any(|d| e.name.eq_ignore_ascii_case(d));
        if dup {
            gone.push(e.name.clone());
        }
        !dup
    });
    gone
}

/// `opfor-cli bf1943-icons-fix [--check] [--opfor <dir>]`: the translation on an install's built BF1943 ingame
/// bundles (`modules/bf1943/levels/{mp_common,ww2_common}/ingame-00.fbrb`), for installs built before it was part of
/// `era-ui-input-parity`. Idempotent: a bundle whose icons_data holds no BF1943 class is left as it is.
pub fn cmd_bf1943_icons_fix(default_root: &std::path::Path, args: &[String]) -> Result<(), String> {
    use crate::bfbc1::{flag_val, read_fbrb, write_fbrb};
    let check = args.iter().any(|a| a == "--check");
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let name = "menu/minimap/icons_data.dbx";
    let stock_path = opfor
        .join("engine")
        .join("Dist")
        .join("win32")
        .join("levels")
        .join("mp_common")
        .join("ingame-00.fbrb");
    let (_, stock) = read_fbrb(&stock_path)?;
    let dice = stock
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("{}: no {name}", stock_path.display()))
        .and_then(|e| dbx::parse(&e.data).map_err(|e| format!("stock icons_data: {e}")))?;
    let extras = dice_icon_extras(&dice);
    for common in ["mp_common", "ww2_common"] {
        let path = opfor
            .join("modules")
            .join("bf1943")
            .join("levels")
            .join(common)
            .join("ingame-00.fbrb");
        if !path.is_file() {
            println!("[bf1943-icons-fix] {}: not installed", path.display());
            continue;
        }
        let (ver, mut entries) = read_fbrb(&path)?;
        let mut changed = false;
        if common == "ww2_common" {
            // the era common bundle: no second icon set beside mp_common's (FIX7a, VR3's C1)
            let gone = drop_era_common_icon_set(&mut entries);
            if gone.is_empty() {
                println!("[bf1943-icons-fix] {}: no second icon set", path.display());
            } else {
                println!(
                    "[bf1943-icons-fix] {}: {gone:?} removed (mp_common holds the BF1943 icon set; two loaded icons_data partitions of one GUID left every group but the first null)",
                    path.display()
                );
                changed = true;
            }
        } else if let Some(e) = entries
            .iter_mut()
            .find(|e| e.name.eq_ignore_ascii_case(name))
        {
            let mut d = dbx::parse(&e.data).map_err(|err| format!("{}: {err}", path.display()))?;
            let r = translate(&mut d, &extras)?;
            if r.groups + r.frames == 0 {
                println!(
                    "[bf1943-icons-fix] {}: icons_data already in DICE's PC classes",
                    path.display()
                );
            } else {
                println!(
                    "[bf1943-icons-fix] {}: {} groups / {} infos as UIAnimatedTextureGroup / Frame ({} with DICE's IconColor / RotationSpeed, {} fields dropped)",
                    path.display(),
                    r.groups,
                    r.frames,
                    r.from_dice,
                    r.dropped
                );
                e.data = dbx::write(&d).map_err(|err| format!("{}: {err}", path.display()))?;
                changed = true;
            }
        } else {
            println!("[bf1943-icons-fix] {}: no {name}", path.display());
        }
        if changed && check {
            println!(
                "[bf1943-icons-fix] {}: --check: not written",
                path.display()
            );
        } else if changed {
            write_fbrb(&path, ver, &entries, true)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DICE's clock (the stock data's bits): 1/30 is 0x3D088889; ten frames at 20 run to 0.50000006 (0x3F000001)
    /// and the eighth starts at 0.350000024; ten at 24 run to 0.416666627 and the tenth starts at 0.37499997.
    #[test]
    fn frame_times_follow_dice_s_clock() {
        let (t, max) = frame_times(1, 30);
        assert_eq!((t, max), (vec![0], 0x3D08_8889));
        let (t, max) = frame_times(10, 20);
        assert_eq!((max, t[7]), (0x3F00_0001, 0x3EB3_3334));
        let (t, max) = frame_times(10, 24);
        assert_eq!((max, t[9]), (0x3ED5_5554, 0x3EBF_FFFF));
        assert_eq!(frame_times(1, 0), (vec![0], NAN_BITS));
        assert_eq!(frame_times(0, 30), (vec![], 0));
    }

    fn text(d: &mut DbxFile, name: &str, v: &str) -> Element {
        Element::text(d, "field", &[("name", name)], v)
    }

    fn boolean(d: &mut DbxFile, name: &str) -> Element {
        Element::scalar(d, "field", 6, &[("name", name)], [1, 0])
    }

    fn array(d: &mut DbxFile, name: &str, r: &[&str]) -> Element {
        if r.is_empty() {
            return text(d, name, "");
        }
        let items = r
            .iter()
            .map(|g| Element::text(d, "item", &[("ref", g)], ""))
            .collect();
        Element::container(d, "array", &[("name", name)], items)
    }

    fn group(
        d: &mut DbxFile,
        guid: &str,
        icon: &str,
        rate: u32,
        infos: &[&str],
        blink: &[&str],
    ) -> Element {
        let kids = vec![
            array(d, "Infos", infos),
            array(d, "BlinkInfos", blink),
            num_field(d, "complex", "Color", &[ONE, ONE, ONE, 0xCDCD_CDCD]),
            text(d, "Icon", icon),
            num_field(d, "field", "Width", &[32]),
            num_field(d, "field", "Height", &[32]),
            num_field(d, "field", "FrameRate", &[rate]),
            boolean(d, "Rotation"),
            boolean(d, "StickOnBorder"),
            text(d, "VerticalTextAnchor", "UITextAnchor_None"),
            text(d, "HorizontalTextAnchor", "UITextAnchor_None"),
            boolean(d, "ScaleIconSizeDist"),
        ];
        Element::container(d, "instance", &[("guid", guid), ("type", BF43_GROUP)], kids)
    }

    fn info(d: &mut DbxFile, guid: &str, uv: [f32; 4]) -> Element {
        let kids = vec![
            text(d, "Name", "playerSmall"),
            num_field(d, "field", "MinU", &[uv[0].to_bits()]),
            num_field(d, "field", "MaxU", &[uv[1].to_bits()]),
            num_field(d, "field", "MinV", &[uv[2].to_bits()]),
            num_field(d, "field", "MaxV", &[uv[3].to_bits()]),
            num_field(d, "field", "Delay", &[0]),
        ];
        Element::container(d, "instance", &[("guid", guid), ("type", BF43_INFO)], kids)
    }

    #[test]
    fn groups_and_infos_become_dice_s_classes() {
        let mut d = DbxFile::default();
        let kids = vec![
            group(
                &mut d,
                "G1",
                "UIHudIcon_LocalPlayer",
                4,
                &["i1"],
                &["i2", "i3"],
            ),
            info(&mut d, "I1", [0.5, 0.75, 0.0, 0.125]),
            info(&mut d, "I2", [0.0, 0.25, 0.5, 1.0]),
            info(&mut d, "I3", [0.0, 0.25, 0.5, 1.0]),
            group(&mut d, "G2", "UIHudIcon_Unknown", 0, &[], &[]),
        ];
        let part = Element::container(&mut d, "partition", &[("guid", "P")], kids);
        d.roots.push(part);
        let mut dice = HashMap::new();
        dice.insert(
            "UIHudIcon_LocalPlayer".to_string(),
            (vec![ONE, 0, ONE, ONE], 0x4040_0000),
        );
        let r = translate(&mut d, &dice).unwrap();
        assert_eq!(
            r,
            Translated {
                groups: 2,
                frames: 3,
                from_dice: 1,
                dropped: 2,
                scale_icon_size_dist_groups: 2,
            }
        );
        assert_eq!(leftover_bf43_classes(&d), 0);
        let inst: Vec<&Element> = d.instances().collect();
        let names: Vec<String> = shape(&d, inst[0]).into_iter().map(|(n, _)| n).collect();
        assert_eq!(
            names,
            [
                "Color",
                "Frames",
                "BlinkFrames",
                "Icon",
                "Width",
                "Height",
                "FrameRate",
                "Rotation",
                "StickOnBorder",
                "VerticalTextAnchor",
                "HorizontalTextAnchor",
                "IconColor",
                "MaxTime",
                "MaxTimeBlink",
                "RotationSpeed"
            ]
        );
        let field = |i: &Element, n: &str| d.child(i, n).and_then(word);
        assert_eq!(d.attr(inst[0], "type"), Some(PC_GROUP));
        assert_eq!(field(inst[0], "MaxTime"), Some(0.25f32.to_bits()));
        assert_eq!(field(inst[0], "MaxTimeBlink"), Some(0.5f32.to_bits()));
        assert_eq!(
            field(inst[0], "RotationSpeed"),
            Some(0x4040_0000),
            "DICE's value for the icon"
        );
        // the frame: Texture, Delay, UVRect (MinU, MinV, MaxU, MaxV), Time
        assert_eq!(d.attr(inst[1], "type"), Some(PC_FRAME));
        let uv = d.child(inst[1], "UVRect").and_then(dbx::floats).unwrap();
        assert_eq!(uv, [0.5, 0.0, 0.75, 0.125]);
        assert_eq!(
            field(inst[3], "Time"),
            Some(0.25f32.to_bits()),
            "the second blink frame"
        );
        assert_eq!(
            field(inst[2], "Time"),
            Some(0),
            "blink frames start their own clock"
        );
        // a group of frame rate 0 and no frames; no DICE group for its icon: DICE's common values
        assert_eq!(field(inst[4], "MaxTime"), Some(0));
        assert_eq!(
            d.child(inst[4], "IconColor").and_then(dbx::floats).unwrap(),
            [1.0; 4]
        );
        // the bytes round-trip through the writer and the reader
        let bytes = dbx::write(&d).unwrap();
        let back = dbx::parse(&bytes).unwrap();
        assert_eq!(dbx::write(&back).unwrap(), bytes);
        assert_eq!(
            dbx::to_xml(&bytes).unwrap(),
            dbx::to_xml(&dbx::write(&back).unwrap()).unwrap()
        );
    }

    /// `OPFOR_ICONS_DUMP=<dir>` with `OPFOR_ICONS_DUMP_IN=<bundle>[;<bundle>...]` and `OPFOR_ICONS_DUMP_MATCH=<part
    /// of an entry name>` (default icons_data): each bundle's matching entries as `<n>_<name>` (and `.xml` for a
    /// `.dbx`), for the field-for-field comparison of round FIX7a.
    #[test]
    fn dump_icons_data() {
        let (Some(dir), Some(inputs)) = (
            std::env::var_os("OPFOR_ICONS_DUMP"),
            std::env::var("OPFOR_ICONS_DUMP_IN").ok(),
        ) else {
            return;
        };
        let want = std::env::var("OPFOR_ICONS_DUMP_MATCH")
            .unwrap_or_else(|_| "menu/minimap/icons_data".into())
            .to_ascii_lowercase();
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        for (n, p) in inputs.split(';').filter(|p| !p.is_empty()).enumerate() {
            let (_, entries) = crate::bfbc1::read_fbrb(std::path::Path::new(p)).unwrap();
            for e in entries
                .into_iter()
                .filter(|e| e.name.to_ascii_lowercase().contains(&want))
            {
                let file = format!("{n}_{}", e.name.replace(['/', '\\'], "_"));
                std::fs::write(dir.join(&file), &e.data).unwrap();
                if e.name.to_ascii_lowercase().ends_with(".dbx")
                    && let Ok(x) = dbx::to_xml(&e.data)
                {
                    std::fs::write(dir.join(format!("{file}.xml")), x).unwrap();
                }
            }
        }
    }

    /// `OPFOR_ICONS_STOCK=<stock mp_common ingame-00.fbrb>`: DICE's own lists follow [`frame_times`] (every
    /// MaxTime / MaxTimeBlink and frame Time); with `OPFOR_ICONS_BF1943=<a BF1943 ingame-00.fbrb>` too, its
    /// icons_data translates to classes whose shape is DICE's, every group ref resolving to a group; with
    /// `OPFOR_ICONS_BASELINE=<that bundle translated by FIX6's original tree writer>` the XML of the translation
    /// is identical to the baseline's, field for field.
    #[test]
    fn real_data_matches_dice() {
        let Some(stock) = std::env::var_os("OPFOR_ICONS_STOCK") else {
            return;
        };
        let load_bytes = |p: &std::ffi::OsStr| -> Vec<u8> {
            let (_, entries) = crate::bfbc1::read_fbrb(std::path::Path::new(p))
                .unwrap_or_else(|e| panic!("{p:?}: {e}"));
            entries
                .into_iter()
                .find(|e| e.name.eq_ignore_ascii_case("menu/minimap/icons_data.dbx"))
                .unwrap()
                .data
        };
        let load = |p: &std::ffi::OsStr| -> DbxFile { dbx::parse(&load_bytes(p)).unwrap() };
        let dice = load(&stock);
        let by: HashMap<String, &Element> = dice
            .instances()
            .map(|i| (dice.attr(i, "guid").unwrap().to_ascii_lowercase(), i))
            .collect();
        let (mut lists, mut frames) = (0, 0);
        for g in dice
            .instances()
            .filter(|i| dice.attr(i, "type") == Some(PC_GROUP))
        {
            let rate = dice.child(g, "FrameRate").and_then(word).unwrap() as i32;
            for (list, max) in [("Frames", "MaxTime"), ("BlinkFrames", "MaxTimeBlink")] {
                let r = refs(&dice, g, list);
                let (t, m) = frame_times(r.len(), rate);
                assert_eq!(
                    dice.child(g, max).and_then(word),
                    Some(m),
                    "{:?} {list}",
                    dice.child(g, "Icon").map(|e| dice.text(e))
                );
                for (guid, bits) in r.iter().zip(t) {
                    assert_eq!(dice.child(by[guid], "Time").and_then(word), Some(bits));
                    frames += 1;
                }
                lists += 1;
            }
        }
        eprintln!("DICE's icons_data: {lists} lists and {frames} frames follow the clock");
        let group_shape = shape(
            &dice,
            dice.instances()
                .find(|i| dice.attr(i, "type") == Some(PC_GROUP))
                .unwrap(),
        );
        let frame_shape = shape(
            &dice,
            dice.instances()
                .find(|i| dice.attr(i, "type") == Some(PC_FRAME))
                .unwrap(),
        );
        let Some(ww2) = std::env::var_os("OPFOR_ICONS_BF1943") else {
            return;
        };
        let mut d = load(&ww2);
        let r = translate(&mut d, &dice_icon_extras(&dice)).unwrap();
        eprintln!("BF1943's icons_data: {r:?}");
        assert!(r.groups > 0 && r.frames > 0);
        assert_eq!(leftover_bf43_classes(&d), 0);
        let types: HashMap<String, String> = d
            .instances()
            .map(|i| {
                (
                    d.attr(i, "guid").unwrap().to_ascii_lowercase(),
                    d.attr(i, "type").unwrap().to_owned(),
                )
            })
            .collect();
        for i in d.instances() {
            match d.attr(i, "type") {
                Some(PC_GROUP) => {
                    let names =
                        |s: Vec<(String, u8)>| s.into_iter().map(|(n, _)| n).collect::<Vec<_>>();
                    assert_eq!(names(shape(&d, i)), names(group_shape.clone()));
                    for list in ["Frames", "BlinkFrames"] {
                        for g in refs(&d, i, list) {
                            assert_eq!(types.get(&g).map(String::as_str), Some(PC_FRAME));
                        }
                    }
                }
                Some(PC_FRAME) => assert_eq!(shape(&d, i), frame_shape),
                Some("UI.UIAnimatedTextureData") => {
                    for g in refs(&d, i, "Groups") {
                        assert_eq!(
                            types.get(&g).map(String::as_str),
                            Some(PC_GROUP),
                            "group {g}"
                        );
                    }
                }
                other => panic!("unexpected class {other:?}"),
            }
        }
        if let Some(base) = std::env::var_os("OPFOR_ICONS_BASELINE") {
            let new_bytes = dbx::write(&d).unwrap();
            let base_bytes = load_bytes(&base);
            let new_xml = dbx::to_xml(&new_bytes).unwrap();
            let base_xml = dbx::to_xml(&base_bytes).unwrap();
            assert!(new_xml == base_xml, "XML differs from the baseline");
            let same_bytes = new_bytes == base_bytes;
            eprintln!(
                "baseline: XML identical ({} bytes of text, {} instances); bytes identical: {same_bytes} ({} vs {})",
                new_xml.len(),
                d.instances().count(),
                new_bytes.len(),
                base_bytes.len()
            );
        }
    }
}
