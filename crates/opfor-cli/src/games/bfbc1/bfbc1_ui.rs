//! BC1-UI-01 (round BC1-RENDER-1): BFBC1's era UI data, each built from one source.
//!
//! - **The era startup overlay** (`modules/bfbc1/async/startup-00.fbrb`, which the router serves in place of
//!   `cache/startup-00.fbrb` in the BFBC1 era) is rebuilt from the current cache startup, so later fixes to the
//!   cache copy reach it, plus BFBC1's own changes:
//!   - the era font map and descriptors (carried from the era overlay `bfbc1-fonts` built);
//!   - each BFBC1 level description with one rule set: its own `minimapTexture` (the rule `level-00` and the cache
//!     copy follow, D1), BFBC1's own name and description keys from its ported Xbox description instead of BFBC2's
//!     donor `MP_012_NAME` / `SP_02_NAME` (D2), no BFBC2 game tips, lower-case `Levels/` references;
//!   - `Menu/hud_root.dbx` and `Menu/igm_mp.dbx`: DICE's partitions (same GUIDs as BFBC1's, so the startup copy is
//!     the one the engine uses) with BFBC1's atlas counts and BFBC1's minimap zoom states, the default state
//!     circular as BFBC1 draws it (D3).
//! - **The loading movies** `menu/loading_mp.res` / `menu/loading_sp.res` go into BFBC1's main menu from the
//!   level UI bundles (never mounted), so the loading screen and spinner are BFBC1's (D2, BC1-FIX-07).
//! - **The era localization overlay** (`modules/bfbc1/overlay-00.fbrb`, which the router serves in place of
//!   `cache/overlay-00.fbrb` in the BFBC1 era): the cache table with BFBC1's strings winning, their punctuation
//!   bytes re-coded from BFBC1's character table to BFBC2's (D4), and the front-end keys no table has (D6).
//!
//! `bfbc1-era-ui --check` builds all three in memory and reports what differs from the installed files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::bfbc1::{
    BFBC1_MP_LEVELS, BFBC1_SP_LEVELS, FbrbEntry, build_loc_bin, flag_val, read_fbrb, write_fbrb,
};

/// The era font map (`bfbc1_fonts`).
const US_FONTS: &str = "Fonts/us_fonts.dbx";
/// The English table and its character table.
const LOC_NORMAL: &str = "localization/bin/language_english_normal.bin";
const LOC_HISTOGRAM: &str = "localization/bin/language_english_histogram.bin";
/// A character table's code-point array: one `u16` per byte code, from offset 12.
const HISTOGRAM_CHARS_AT: usize = 12;
/// DICE's minimap overlay for a circular minimap (the square one is BFBC2's default).
const CIRCLE_OVERLAY: &str =
    "textures/ui/minimap/minimapoverlay/62512178-e7c0-4530-a548-9688173eda6c";

/// Front-end keys BFBC1's movies print that no table has, not even BFBC1's Xbox one (7,359 keys): the Xbox Live
/// gamercard / friends items and two labels whose Xbox string source was not ported (BC1-UI-01 D6). Empty in the
/// era table, so no raw key shows; the items themselves are the MENU-X360 tasks' to remove or rewire.
const BFBC1_MISSING_KEYS: &[&str] = &[
    "HINT_JOIN_GAME_DESCRIPTION",
    "BUTTON_SEE_GAMERCARD",
    "MP_NO_FRIENDS_MSG",
    "SCOREBOARD_LISTHEADER",
];

// ---------------------------------------------------------------------------
// Localization (D4, D6)
// ---------------------------------------------------------------------------

/// A character table's high byte codes: `code -> UTF-16 unit` for codes 0x80..=0xFF that name a printable
/// character (the code-point array: `u16` little-endian at `12 + 2 * code`; BFBC2's 0x81 is U+2019, BFBC1's U+2026).
#[must_use]
pub(crate) fn histogram_chars(h: &[u8]) -> BTreeMap<u8, u16> {
    let mut out = BTreeMap::new();
    for code in 0x80u8..=0xFF {
        let at = HISTOGRAM_CHARS_AT + 2 * usize::from(code);
        if let Some(b) = h.get(at..at + 2) {
            let u = u16::from_le_bytes([b[0], b[1]]);
            if u >= 0x20 {
                out.insert(code, u);
            }
        }
    }
    out
}

/// How `from`'s byte codes are written with `to`'s character table.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct CharPlan {
    /// `code -> code` where the two tables put a character at different codes.
    pub map: BTreeMap<u8, u8>,
    /// Characters `to` lacks, given a code `to` leaves free (their own when free): `code -> UTF-16 unit`.
    pub add: BTreeMap<u8, u16>,
}

/// The plan for writing `from`'s strings with `to`'s character table (BFBC1's ê at 0xEA, which BFBC2's English
/// table leaves free, keeps its code and joins the table). Errors when no free high code is left.
pub(crate) fn char_plan(from: &[u8], to: &[u8]) -> Result<CharPlan, String> {
    let (f, t) = (histogram_chars(from), histogram_chars(to));
    let mut by_char: BTreeMap<u16, u8> = BTreeMap::new();
    for (&c, &u) in &t {
        by_char.entry(u).or_insert(c);
    }
    let mut plan = CharPlan::default();
    // a code is free only where the table holds 0 (0x80's 2 is a marker, not a free code)
    let raw = |c: u8| {
        let at = HISTOGRAM_CHARS_AT + 2 * usize::from(c);
        to.get(at..at + 2)
            .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
    };
    let taken = |c: u8, plan: &CharPlan| raw(c) != 0 || plan.add.contains_key(&c);
    for (&c, &u) in &f {
        if t.get(&c) == Some(&u) {
            continue;
        }
        if let Some(&c2) = by_char.get(&u) {
            plan.map.insert(c, c2);
            continue;
        }
        let code = if taken(c, &plan) {
            (0x80u8..=0xFF).find(|&k| !taken(k, &plan)).ok_or_else(|| {
                format!("character U+{u:04X} (code {c:#04x}): no free code in the target table")
            })?
        } else {
            c
        };
        plan.add.insert(code, u);
        by_char.insert(u, code);
        if code != c {
            plan.map.insert(c, code);
        }
    }
    Ok(plan)
}

/// `h` (a character table) with `add`'s characters set.
#[must_use]
pub(crate) fn with_chars(h: &[u8], add: &BTreeMap<u8, u16>) -> Vec<u8> {
    let mut out = h.to_vec();
    for (&c, &u) in add {
        let at = HISTOGRAM_CHARS_AT + 2 * usize::from(c);
        if let Some(b) = out.get_mut(at..at + 2) {
            b.copy_from_slice(&u.to_le_bytes());
        }
    }
    out
}

/// `s` with its bytes re-coded by `map`.
#[must_use]
pub(crate) fn remap_bytes(s: &[u8], map: &BTreeMap<u8, u8>) -> Vec<u8> {
    s.iter().map(|b| *map.get(b).unwrap_or(b)).collect()
}

/// What [`era_loc_table`] did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct LocReport {
    /// BFBC1's strings.
    pub bfbc1: usize,
    /// Keys both had with other text, BFBC1's now.
    pub took_bfbc1: usize,
    /// BFBC1 keys the base did not have.
    pub added: usize,
    /// BFBC1 strings re-coded.
    pub recoded: usize,
    /// Missing keys given an empty string.
    pub missing_keys: usize,
    /// Characters added to the era's character table.
    pub chars_added: usize,
}

/// The era's table: `base` with every `era` string winning (re-coded by `map`), and the keys no table has empty.
pub(crate) fn era_loc_table(
    base: &BTreeMap<u32, Vec<u8>>,
    era: &BTreeMap<u32, Vec<u8>>,
    map: &BTreeMap<u8, u8>,
) -> (BTreeMap<u32, Vec<u8>>, LocReport) {
    let mut out = base.clone();
    let mut r = LocReport {
        bfbc1: era.len(),
        ..LocReport::default()
    };
    for (&h, s) in era {
        let t = remap_bytes(s, map);
        if t != *s {
            r.recoded += 1;
        }
        match out.get(&h) {
            None => r.added += 1,
            Some(b) if *b != t => r.took_bfbc1 += 1,
            Some(_) => {}
        }
        out.insert(h, t);
    }
    for k in BFBC1_MISSING_KEYS {
        let h = crate::loc1::loc_key_hash(k);
        if let std::collections::btree_map::Entry::Vacant(v) = out.entry(h) {
            v.insert(Vec::new());
            r.missing_keys += 1;
        }
    }
    (out, r)
}

fn entry<'e>(entries: &'e [FbrbEntry], suffix: &str) -> Option<&'e FbrbEntry> {
    entries.iter().find(|e| {
        e.name
            .to_ascii_lowercase()
            .replace('\\', "/")
            .ends_with(suffix)
    })
}

/// The era localization overlay: `cache`'s entries (the cache overlay) with the English table replaced by
/// [`era_loc_table`] over BFBC1's own table and character table (`bfbc1`: BFBC1's ported `build_overlay-00`).
pub(crate) fn build_era_overlay(
    cache: &[FbrbEntry],
    bfbc1: &[FbrbEntry],
) -> Result<(Vec<FbrbEntry>, LocReport), String> {
    let base = entry(cache, LOC_NORMAL).ok_or("the cache overlay has no English table")?;
    let base_h =
        entry(cache, LOC_HISTOGRAM).ok_or("the cache overlay has no English character table")?;
    let era = entry(bfbc1, LOC_NORMAL).ok_or("BFBC1's overlay has no English table")?;
    let era_h =
        entry(bfbc1, LOC_HISTOGRAM).ok_or("BFBC1's overlay has no English character table")?;
    let (tag, base_t) = crate::loc1::parse_loc_bin_any_endian(&base.data)?;
    let (_, era_t) = crate::loc1::parse_loc_bin_any_endian(&era.data)?;
    let plan = char_plan(&era_h.data, &base_h.data)?;
    let (table, mut report) = era_loc_table(&base_t, &era_t, &plan.map);
    report.chars_added = plan.add.len();
    let bin = build_loc_bin(&tag, &table);
    let hist = with_chars(&base_h.data, &plan.add);
    let mut out = cache.to_vec();
    for e in &mut out {
        if e.name.eq_ignore_ascii_case(&base.name) {
            e.data = bin.clone();
        } else if e.name.eq_ignore_ascii_case(&base_h.name) {
            e.data = hist.clone();
        }
    }
    Ok((out, report))
}

// ---------------------------------------------------------------------------
// Level descriptions (D1, D2)
// ---------------------------------------------------------------------------

/// The value of the first `<field name="<name>">value</field>` after `from`.
fn field_after<'x>(xml: &'x str, from: usize, name: &str) -> Option<(usize, usize, &'x str)> {
    let open = format!("<field name=\"{name}\">");
    let s = from + xml.get(from..)?.find(&open)? + open.len();
    let e = s + xml[s..].find("</field>")?;
    Some((s, e, &xml[s..e]))
}

/// A description's `Description` complex: its own `Name` and `Description` keys (`None` when empty).
#[must_use]
pub(crate) fn description_keys(xml: &str) -> Option<(String, Option<String>)> {
    let at = xml.find("<complex name=\"Description\">")?;
    let (_, _, name) = field_after(xml, at, "Name")?;
    let desc = field_after(xml, at, "Description").map(|(_, _, d)| d.to_owned());
    // `<field name="Description" />` (empty) is not matched by `field_after`; take only one inside the complex
    let desc = desc.filter(|_| {
        let close = xml[at..]
            .find("<array name=\"LoadingScreens\"")
            .map_or(usize::MAX, |p| at + p);
        xml[at..]
            .find("<field name=\"Description\">")
            .is_some_and(|p| at + p < close)
    });
    Some((name.to_owned(), desc))
}

/// One BFBC1 level description as the BFBC1 era shows it: `MinimapTexture` -> `minimap_ref` (the level's own
/// `minimapTexture`, the rule `level-00` and the cache copy follow), the `Description` complex's `Name` /
/// `Description` -> BFBC1's own keys (`keys`, from its ported Xbox description), no game tips (BFBC1 has none;
/// the copies hold BFBC2's `SP02_HINT_*`), and every `Levels/` reference lower case (the engine matches exactly).
#[must_use]
pub(crate) fn bfbc1_description_xml(
    xml: &str,
    minimap_ref: &str,
    keys: Option<&(String, Option<String>)>,
) -> String {
    let mut out = crate::era_parity::point_description_minimap(xml, minimap_ref)
        .unwrap_or_else(|| xml.to_owned());
    if let Some((name, desc)) = keys
        && let Some(at) = out.find("<complex name=\"Description\">")
    {
        if let Some((s, e, _)) = field_after(&out, at, "Name") {
            out.replace_range(s..e, name);
        }
        let empty = "<field name=\"Description\" />";
        let full = field_after(&out, at, "Description").map(|(s, e, _)| (s, e));
        let close = out[at..]
            .find("<array name=\"LoadingScreens\"")
            .map_or(out.len(), |p| at + p);
        match (desc, full.filter(|(s, _)| *s < close)) {
            (Some(d), Some((s, e))) => out.replace_range(s..e, d),
            (None, Some((s, e))) => {
                let open = "<field name=\"Description\">";
                out.replace_range(s - open.len()..e + "</field>".len(), empty);
            }
            (Some(d), None) => {
                if let Some(p) = out[at..close].find(empty) {
                    out.replace_range(
                        at + p..at + p + empty.len(),
                        &format!("<field name=\"Description\">{d}</field>"),
                    );
                }
            }
            (None, None) => {}
        }
    }
    if let Some(s) = out.find("<array name=\"GameTips\">") {
        let end_tag = "</array>";
        if let Some(e) = out[s..].find(end_tag) {
            out.replace_range(s..s + e + end_tag.len(), "<array name=\"GameTips\" />");
        }
    }
    lower_level_refs(&out)
}

/// Every `ref="Levels/..."` value lower case.
#[must_use]
pub(crate) fn lower_level_refs(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(p) = rest.find("ref=\"") {
        let (head, tail) = rest.split_at(p + 5);
        out.push_str(head);
        let end = tail.find('"').unwrap_or(tail.len());
        let v = &tail[..end];
        if v.len() > 7 && v[..7].eq_ignore_ascii_case("levels/") {
            out.push_str(&v.to_ascii_lowercase());
        } else {
            out.push_str(v);
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// The level's own `minimapTexture` reference (`era_parity`'s rule).
#[must_use]
pub(crate) fn minimap_ref(lv: &str) -> String {
    let l = lv.to_ascii_lowercase();
    let inst = crate::era_parity::deterministic_guid(&format!("{l}:minimapTexture:inst"));
    format!("levels/{l}/ui/minimaptexture/{}", inst.to_ascii_lowercase())
}

// ---------------------------------------------------------------------------
// HUD partitions (D3)
// ---------------------------------------------------------------------------

/// The byte range of the `<complex name="Data">` body of zoom state `state` (`UIMinimapZoomState_*`).
fn zoom_data(xml: &str, state: &str) -> Option<(usize, usize)> {
    let at = xml.find(&format!("<field name=\"State\">{state}</field>"))?;
    let open = "<complex name=\"Data\">";
    let s = at + xml[at..].find(open)?;
    let line_start = xml[..s].rfind('\n').map_or(0, |p| p + 1);
    let indent = &xml[line_start..s];
    let close = format!("\n{indent}</complex>");
    let body = s + open.len();
    let e = body + xml[body..].find(&close)?;
    Some((body, e))
}

/// The `name="..."` of an XML line.
fn line_name(line: &str) -> Option<&str> {
    let p = line.find("name=\"")? + 6;
    Some(&line[p..p + line[p..].find('"')?])
}

/// The states of a `Minimap` complex's `ZoomStates`, in order.
fn zoom_states(xml: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut rest = xml;
    let open = "<field name=\"State\">";
    while let Some(p) = rest.find(open) {
        let s = p + open.len();
        if let Some(e) = rest[s..].find("</field>") {
            v.push(rest[s..s + e].to_owned());
        }
        rest = &rest[s..];
    }
    v
}

/// A `UI.UIAsset` partition's `AtlasCount` value.
fn atlas_count(xml: &str) -> Option<&str> {
    field_after(xml, 0, "AtlasCount").map(|(_, _, v)| v)
}

/// `stock`'s `AtlasCount` set to `bfbc1`'s (BFBC1's movie carries its own atlas: `hud_root` 181, `igm_mp` 161).
pub(crate) fn with_atlas_count(stock: &str, bfbc1: &str) -> Result<String, String> {
    let n = atlas_count(bfbc1).ok_or("BFBC1's partition has no AtlasCount")?;
    let (s, e, _) =
        field_after(stock, 0, "AtlasCount").ok_or("DICE's partition has no AtlasCount")?;
    let mut out = stock.to_owned();
    out.replace_range(s..e, n);
    Ok(out)
}

/// DICE's `hud_root` (`stock`) as the BFBC1 era draws it: BFBC1's `AtlasCount`; for each minimap zoom state BFBC1
/// has, BFBC1's values of the `Data` fields it has (position, size, camera, overlay); the default state circular
/// with DICE's circle overlay (BFBC1's minimap is round). Everything BFBC1's partition lacks (nametags, compass,
/// the spawn state, the PC fields) stays DICE's.
pub(crate) fn bfbc1_hud_root_xml(stock: &str, bfbc1: &str) -> Result<String, String> {
    let mut out = with_atlas_count(stock, bfbc1)?;
    for state in zoom_states(bfbc1) {
        let (Some((bs, be)), Some((ss, se))) = (zoom_data(bfbc1, &state), zoom_data(&out, &state))
        else {
            continue;
        };
        let theirs: BTreeMap<&str, &str> = bfbc1[bs..be]
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| line_name(l).map(|n| (n, l.trim())))
            .collect();
        let body: Vec<String> = out[ss..se]
            .split('\n')
            .map(|l| match line_name(l).and_then(|n| theirs.get(n)) {
                // only the Data block's own one-line fields (not the Shape complex's lines)
                Some(t)
                    if !l.trim_start().starts_with("<complex name=\"Shape\"")
                        && !l.contains("ShapeType") =>
                {
                    let indent = &l[..l.len() - l.trim_start().len()];
                    format!("{indent}{t}")
                }
                _ => l.to_owned(),
            })
            .collect();
        out.replace_range(ss..se, &body.join("\n"));
        if state == "UIMinimapZoomState_Default"
            && let Some((_, se)) = zoom_data(&out, &state)
        {
            // the Shape complex follows the Data complex inside the state
            let tail_end = out[se..]
                .find("<field name=\"State\">")
                .map_or(out.len(), |p| se + p);
            let seg = out[se..tail_end]
                .replacen("UIMinimapShapeType_Square", "UIMinimapShapeType_Circle", 1)
                .replacen(
                    "textures/ui/minimap/minimapoverlaysquare/d052db87-ead1-480a-8e70-4de2bcc138fb",
                    CIRCLE_OVERLAY,
                    1,
                );
            out.replace_range(se..tail_end, &seg);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// The era startup (D1-D3)
// ---------------------------------------------------------------------------

/// What [`build_era_startup`] did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct StartupReport {
    /// Font entries carried from the era overlay.
    pub fonts: usize,
    /// Descriptions rewritten, and of those with BFBC1's own keys.
    pub descriptions: usize,
    pub with_bfbc1_keys: usize,
    /// HUD partitions given BFBC1's values.
    pub hud: usize,
}

/// Whether an entry is one of the era's font entries (`bfbc1_fonts`: the merged map and BFBC1's descriptors).
fn is_font_entry(name: &str) -> bool {
    let l = name.to_ascii_lowercase().replace('\\', "/");
    l == US_FONTS.to_ascii_lowercase()
        || l.strip_prefix("fonts/us/")
            .and_then(|s| s.strip_suffix(".dbx"))
            .is_some_and(|s| !s.contains('/') && !s.contains("_meta") && !s.ends_with("_texture"))
}

/// The inputs of [`build_era_startup`].
pub(crate) struct StartupSources<'a> {
    /// `cache/startup-00.fbrb`'s entries (the repaired copies).
    pub cache: &'a [FbrbEntry],
    /// The era startup as installed (its font entries are BFBC1's); empty on the first build.
    pub era: &'a [FbrbEntry],
    /// BFBC1's converted `Menu/hud_root.dbx` / `Menu/igm_mp.dbx` (`mp_common/ingame-00`).
    pub hud: &'a [FbrbEntry],
    /// Each BFBC1 level (lower) and its own description keys, from its ported Xbox description.
    pub keys: &'a BTreeMap<String, (String, Option<String>)>,
    /// The BFBC1 levels.
    pub levels: &'a [String],
}

/// The era startup: see the module.
pub(crate) fn build_era_startup(
    src: &StartupSources<'_>,
) -> Result<(Vec<FbrbEntry>, StartupReport), String> {
    let mut r = StartupReport::default();
    let mut out: Vec<FbrbEntry> = src
        .cache
        .iter()
        .filter(|e| !is_font_entry(&e.name))
        .cloned()
        .collect();
    let fonts: Vec<FbrbEntry> = src
        .era
        .iter()
        .filter(|e| is_font_entry(&e.name))
        .cloned()
        .collect();
    if !fonts.iter().any(|e| e.name.eq_ignore_ascii_case(US_FONTS)) {
        return Err(format!(
            "the era startup has no {US_FONTS}: run bfbc1-fonts first"
        ));
    }
    r.fonts = fonts.len();
    out.extend(fonts);
    let levels: BTreeSet<String> = src.levels.iter().map(|l| l.to_ascii_lowercase()).collect();
    for e in &mut out {
        let l = e.name.to_ascii_lowercase();
        if let Some(lv) = l
            .strip_prefix("levels/")
            .and_then(|s| s.strip_suffix("_description.dbx"))
            && levels.contains(lv)
        {
            let xml = crate::dbxio::to_xml(&e.data)?;
            let keys = src.keys.get(lv);
            let new = bfbc1_description_xml(&xml, &minimap_ref(lv), keys);
            if new != xml {
                e.data = crate::dbxio::reimport(&new, &e.data)?;
                r.descriptions += 1;
            }
            r.with_bfbc1_keys += usize::from(keys.is_some());
        } else if l == "menu/hud_root.dbx" || l == "menu/igm_mp.dbx" {
            let Some(b) = src
                .hud
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(&e.name))
            else {
                continue;
            };
            let (sx, bx) = (
                crate::dbxio::to_xml(&e.data)?,
                crate::dbxio::to_xml(&b.data)?,
            );
            let new = if l == "menu/hud_root.dbx" {
                bfbc1_hud_root_xml(&sx, &bx)?
            } else {
                with_atlas_count(&sx, &bx)?
            };
            if new != sx {
                e.data = crate::dbxio::reimport(&new, &e.data)?;
            }
            r.hud += 1;
        }
    }
    Ok((out, r))
}

// ---------------------------------------------------------------------------
// Loading movies (D2)
// ---------------------------------------------------------------------------

/// BFBC1's loading movies into its main menu (`entries`): `menu/loading_mp.res` from an MP level's UI bundle,
/// `menu/loading_sp.res` from an SP one (`ui`: (movie, bundles' entries), each copy identical). Returns how many
/// were added.
pub(crate) fn add_loading_movies(
    entries: &mut Vec<FbrbEntry>,
    ui: &[(&str, Vec<FbrbEntry>)],
) -> Result<usize, String> {
    let mut n = 0;
    for (movie, bundle) in ui {
        let key = format!("menu/{movie}.res");
        let Some(src) = bundle.iter().find(|e| e.name.eq_ignore_ascii_case(&key)) else {
            return Err(format!("no {key} in the level UI bundle"));
        };
        if src.type_name != "SwfMovie" {
            return Err(format!("{key} is a {}, not a SwfMovie", src.type_name));
        }
        // an installed copy is kept: the main menu's own pass (era parity's XBM1 rewrite and loop guard) owns it
        if !entries.iter().any(|e| e.name.eq_ignore_ascii_case(&key)) {
            entries.push(FbrbEntry::new(key, "SwfMovie", src.data.clone()).with_flags(src.flags));
            n += 1;
        }
    }
    Ok(n)
}

// ---------------------------------------------------------------------------
// The command
// ---------------------------------------------------------------------------

/// Entry names whose data differ between two bundles (or that one lacks).
fn differing(a: &[FbrbEntry], b: &[FbrbEntry]) -> Vec<String> {
    let bm: BTreeMap<String, &[u8]> = b
        .iter()
        .map(|e| (e.name.to_ascii_lowercase(), e.data.as_slice()))
        .collect();
    let am: BTreeMap<String, &[u8]> = a
        .iter()
        .map(|e| (e.name.to_ascii_lowercase(), e.data.as_slice()))
        .collect();
    let mut v: Vec<String> = am
        .iter()
        .filter(|(k, d)| bm.get(*k) != Some(*d))
        .map(|(k, _)| k.clone())
        .collect();
    v.extend(bm.keys().filter(|k| !am.contains_key(*k)).cloned());
    v
}

/// The level's ported Xbox description keys, from its UI bundle (`levels/<lv>/ui/{multi,single}player-00`).
fn xbox_keys(
    mod_dir: &Path,
    lv: &str,
    sp: bool,
) -> Result<Option<(String, Option<String>)>, String> {
    let ui = mod_dir.join("levels").join(lv).join("ui").join(if sp {
        "singleplayer-00.fbrb"
    } else {
        "multiplayer-00.fbrb"
    });
    if !ui.is_file() {
        return Ok(None);
    }
    let (_, entries) = read_fbrb(&ui)?;
    let key = format!("levels/{lv}_description.dbx");
    let Some(d) = entries.iter().find(|e| e.name.eq_ignore_ascii_case(&key)) else {
        return Ok(None);
    };
    Ok(description_keys(&crate::dbxio::to_xml(&d.data)?))
}

/// Writes `entries` to `path` unless `check`, where a difference is reported and counted.
fn settle(
    path: &Path,
    ver: u32,
    entries: &[FbrbEntry],
    zipped: bool,
    check: bool,
    stale: &mut Vec<String>,
) -> Result<(), String> {
    let old = if path.is_file() {
        read_fbrb(path)?.1
    } else {
        Vec::new()
    };
    let diff = differing(entries, &old);
    if diff.is_empty() {
        println!("[bfbc1-era-ui] {}: up to date", path.display());
        return Ok(());
    }
    if check {
        println!(
            "[bfbc1-era-ui] {}: STALE ({} entries differ: {})",
            path.display(),
            diff.len(),
            diff.iter().take(6).cloned().collect::<Vec<_>>().join(", ")
        );
        stale.push(path.display().to_string());
        return Ok(());
    }
    write_fbrb(path, ver, entries, zipped)?;
    // read back: what was written is what was built
    let back = read_fbrb(path)?.1;
    if !differing(entries, &back).is_empty() {
        return Err(format!("{}: read-back differs", path.display()));
    }
    println!(
        "[bfbc1-era-ui] {}: wrote ({} entries changed)",
        path.display(),
        diff.len()
    );
    Ok(())
}

/// `opfor-cli bfbc1-era-ui [--opfor <dir>] [--check]`: the BFBC1 era's startup overlay, loading movies and
/// localization overlay (see the module); `--check` writes nothing and fails when any is stale.
pub fn cmd_bfbc1_era_ui(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let check = args.iter().any(|a| a == "--check");
    run(&opfor, check)
}

/// [`cmd_bfbc1_era_ui`] over `opfor`.
pub(crate) fn run(opfor: &Path, check: bool) -> Result<(), String> {
    let mod_dir = opfor.join("modules").join("bfbc1");
    let mut stale = Vec::new();

    // 1. loading movies into the main menu
    let menu = mod_dir.join("menu").join("main").join("mainmenu-00.fbrb");
    let ui_of = |lv: &str, sp: bool| -> PathBuf {
        mod_dir.join("levels").join(lv).join("ui").join(if sp {
            "singleplayer-00.fbrb"
        } else {
            "multiplayer-00.fbrb"
        })
    };
    let mp_ui = BFBC1_MP_LEVELS
        .iter()
        .map(|l| ui_of(l, false))
        .find(|p| p.is_file());
    let sp_ui = BFBC1_SP_LEVELS
        .iter()
        .map(|l| ui_of(l, true))
        .find(|p| p.is_file());
    if let (true, Some(mp), Some(sp)) = (menu.is_file(), mp_ui, sp_ui) {
        let (ver, mut entries) = read_fbrb(&menu)?;
        let ui = [
            ("loading_mp", read_fbrb(&mp)?.1),
            ("loading_sp", read_fbrb(&sp)?.1),
        ];
        let n = add_loading_movies(&mut entries, &ui)?;
        println!("[bfbc1-era-ui] loading movies: {n} to add or update");
        settle(&menu, ver, &entries, true, check, &mut stale)?;
    } else {
        println!("[bfbc1-era-ui] loading movies: no main menu or level UI bundles, skipped");
    }

    // 2. the era startup
    let cache_st = opfor.join("cache").join("startup-00.fbrb");
    let era_st = mod_dir.join("async").join("startup-00.fbrb");
    let ingame = mod_dir
        .join("levels")
        .join("mp_common")
        .join("ingame-00.fbrb");
    if cache_st.is_file() && era_st.is_file() && ingame.is_file() {
        let (ver, cache) = read_fbrb(&cache_st)?;
        let (_, era) = read_fbrb(&era_st)?;
        let hud: Vec<FbrbEntry> = read_fbrb(&ingame)?
            .1
            .into_iter()
            .filter(|e| {
                matches!(
                    e.name.to_ascii_lowercase().as_str(),
                    "menu/hud_root.dbx" | "menu/igm_mp.dbx"
                )
            })
            .collect();
        let mut keys = BTreeMap::new();
        let mut levels = Vec::new();
        for (lv, sp) in BFBC1_MP_LEVELS
            .iter()
            .map(|l| (l, false))
            .chain(BFBC1_SP_LEVELS.iter().map(|l| (l, true)))
        {
            levels.push((*lv).to_owned());
            if let Some(k) = xbox_keys(&mod_dir, lv, sp)? {
                keys.insert((*lv).to_owned(), k);
            }
        }
        let (entries, r) = build_era_startup(&StartupSources {
            cache: &cache,
            era: &era,
            hud: &hud,
            keys: &keys,
            levels: &levels,
        })?;
        println!(
            "[bfbc1-era-ui] era startup: {} font entries, {} descriptions rewritten ({} with BFBC1's own keys), {} HUD partitions",
            r.fonts, r.descriptions, r.with_bfbc1_keys, r.hud
        );
        settle(&era_st, ver, &entries, true, check, &mut stale)?;
    } else {
        println!("[bfbc1-era-ui] era startup: inputs missing, skipped");
    }

    // 3. the era localization overlay
    let cache_ov = opfor.join("cache").join("overlay-00.fbrb");
    let bc1_ov = mod_dir.join("build_overlay-00.fbrb");
    if cache_ov.is_file() && bc1_ov.is_file() {
        let (ver, cache) = read_fbrb(&cache_ov)?;
        let (_, bc1) = read_fbrb(&bc1_ov)?;
        let (entries, r) = build_era_overlay(&cache, &bc1)?;
        println!(
            "[bfbc1-era-ui] era localization: {} BFBC1 strings ({} now BFBC1's text, {} added, {} re-coded punctuation, {} missing keys empty), {} characters added to the table",
            r.bfbc1, r.took_bfbc1, r.added, r.recoded, r.missing_keys, r.chars_added
        );
        settle(
            &mod_dir.join("overlay-00.fbrb"),
            ver,
            &entries,
            false,
            check,
            &mut stale,
        )?;
    } else {
        println!("[bfbc1-era-ui] era localization: inputs missing, skipped");
    }

    if stale.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} BFBC1 era UI file(s) stale: {}",
            stale.len(),
            stale.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hist(chars: &[(u8, u16)]) -> Vec<u8> {
        let mut h = vec![0u8; 6156];
        h[..4].copy_from_slice(&[0x01, 0x90, 0x03, 0x00]);
        for &(c, u) in chars {
            let at = HISTOGRAM_CHARS_AT + 2 * usize::from(c);
            h[at..at + 2].copy_from_slice(&u.to_le_bytes());
        }
        h
    }

    /// BFBC2's and BFBC1's English character tables as installed (codes 0x80..0x87).
    fn bc2() -> Vec<u8> {
        hist(&[
            (0x80, 2),
            (0x81, 0x2019),
            (0x82, 0x2122),
            (0x83, 0x2026),
            (0x84, 0x2013),
            (0x85, 0x201C),
            (0x86, 0x201D),
            (0x87, 0x2018),
        ])
    }
    fn bc1() -> Vec<u8> {
        hist(&[
            (0x80, 2),
            (0x81, 0x2026),
            (0x82, 0x2018),
            (0x83, 0x2013),
            (0x84, 0x201D),
            (0x85, 0x201C),
            (0x86, 0x2122),
        ])
    }

    #[test]
    fn bfbc1_punctuation_takes_bfbc2_codes() {
        let p = char_plan(&bc1(), &bc2()).unwrap();
        // … ‘ – ” “ ™: 0x85 (“) is the same code in both
        assert_eq!(
            p.map.into_iter().collect::<Vec<_>>(),
            vec![
                (0x81, 0x83),
                (0x82, 0x87),
                (0x83, 0x84),
                (0x84, 0x86),
                (0x86, 0x82)
            ]
        );
        assert!(p.add.is_empty());
        assert_eq!(
            remap_bytes(b"WAIT\x81", &char_plan(&bc1(), &bc2()).unwrap().map),
            b"WAIT\x83"
        );
    }

    #[test]
    fn a_character_the_target_lacks_joins_its_table() {
        // BFBC1's ê (0xEA) is free in BFBC2's table: same code, added
        let mut from = bc1();
        from[HISTOGRAM_CHARS_AT + 2 * 0xEA..HISTOGRAM_CHARS_AT + 2 * 0xEA + 2]
            .copy_from_slice(&0xEAu16.to_le_bytes());
        let p = char_plan(&from, &bc2()).unwrap();
        assert_eq!(p.add.into_iter().collect::<Vec<_>>(), vec![(0xEA, 0xEA)]);
        assert!(!p.map.contains_key(&0xEA));
        let h = with_chars(&bc2(), &char_plan(&from, &bc2()).unwrap().add);
        assert_eq!(histogram_chars(&h).get(&0xEA), Some(&0xEA));
        // a taken code: the first free high code (0x88 in this table)
        let p = char_plan(&hist(&[(0x81, 0x20AC)]), &bc2()).unwrap();
        assert_eq!(p.map.get(&0x81), Some(&0x88));
        assert_eq!(p.add.get(&0x88), Some(&0x20AC));
        // no free code left
        let full: Vec<(u8, u16)> = (0x80u8..=0xFF).map(|c| (c, 0x100 + u16::from(c))).collect();
        assert!(char_plan(&hist(&[(0x81, 0x20AC)]), &hist(&full)).is_err());
    }

    #[test]
    fn bfbc1_text_wins_in_its_era_table() {
        let k = crate::loc1::loc_key_hash;
        let base: BTreeMap<u32, Vec<u8>> = [
            (
                k("SPAWN_HINT_ATTACKER_SUB"),
                b"DESTROY THE M-COM STATIONS".to_vec(),
            ),
            (k("MP_012_NAME"), b"PORT VALDEZ".to_vec()),
        ]
        .into_iter()
        .collect();
        let era: BTreeMap<u32, Vec<u8>> = [
            (
                k("SPAWN_HINT_ATTACKER_SUB"),
                b"DESTROY THE GOLD CRATES".to_vec(),
            ),
            (k("MP_TIME_TO_SPAWN_COLON"), b"WAIT\x81".to_vec()),
        ]
        .into_iter()
        .collect();
        let map = char_plan(&bc1(), &bc2()).unwrap().map;
        let (t, r) = era_loc_table(&base, &era, &map);
        assert_eq!(t[&k("SPAWN_HINT_ATTACKER_SUB")], b"DESTROY THE GOLD CRATES");
        assert_eq!(t[&k("MP_012_NAME")], b"PORT VALDEZ");
        assert_eq!(t[&k("MP_TIME_TO_SPAWN_COLON")], b"WAIT\x83");
        assert_eq!(t[&k("BUTTON_SEE_GAMERCARD")], b"");
        assert_eq!(
            r,
            LocReport {
                bfbc1: 2,
                took_bfbc1: 1,
                added: 1,
                recoded: 1,
                missing_keys: 4,
                chars_added: 0
            }
        );
    }

    const DESC: &str = "<instance guid=\"D\" type=\"GameSharedResources.LevelDescriptionAsset\">\n\t\t<complex name=\"Description\">\n\t\t\t<field name=\"Name\">MP_012_NAME</field>\n\t\t\t<field name=\"Description\">MP_012_DESC</field>\n\t\t\t<array name=\"LoadingScreens\">\n\t\t\t\t<complex>\n\t\t\t\t\t<field ref=\"Levels/MP_Harbour_Day1/UI/MPHar1_b/22BF308C-8836\" name=\"Texture\" />\n\t\t\t\t</complex>\n\t\t\t</array>\n\t\t\t<field ref=\"levels/mp_harbour_day1/ui/minimap/minimap_raw/ca05e0a2\" name=\"MinimapTexture\" />\n\t\t\t<field ref=\"gamemodes/goldrush/3eb0392d\" name=\"GameMode\" />\n\t\t\t<array name=\"GameTips\">\n\t\t\t\t<complex>\n\t\t\t\t\t<field name=\"Text\">SP02_HINT_1</field>\n\t\t\t\t</complex>\n\t\t\t</array>\n\t\t</complex>\n\t</instance>\n";

    #[test]
    fn a_bfbc1_description_takes_its_own_keys_minimap_and_lower_refs() {
        let x = bfbc1_description_xml(
            DESC,
            &minimap_ref("mp_harbour_day1"),
            Some(&(
                "LOADING_MP_VALLEYRUN_NAME".to_owned(),
                Some("LOADING_MP_VALLEYRUN_MAP".to_owned()),
            )),
        );
        assert!(x.contains("<field name=\"Name\">LOADING_MP_VALLEYRUN_NAME</field>"));
        assert!(x.contains("<field name=\"Description\">LOADING_MP_VALLEYRUN_MAP</field>"));
        assert!(x.contains(&format!(
            "ref=\"{}\" name=\"MinimapTexture\"",
            minimap_ref("mp_harbour_day1")
        )));
        assert!(x.contains("ref=\"levels/mp_harbour_day1/ui/mphar1_b/22bf308c-8836\""));
        assert!(x.contains("ref=\"gamemodes/goldrush/3eb0392d\""));
        assert!(x.contains("<array name=\"GameTips\" />") && !x.contains("SP02_HINT"));
        assert!(!x.contains("Levels/"));
        // idempotent
        let again = bfbc1_description_xml(
            &x,
            &minimap_ref("mp_harbour_day1"),
            Some(&(
                "LOADING_MP_VALLEYRUN_NAME".to_owned(),
                Some("LOADING_MP_VALLEYRUN_MAP".to_owned()),
            )),
        );
        assert_eq!(again, x);
        // an SP mission has no description key: the field is emptied
        let sp = bfbc1_description_xml(
            DESC,
            &minimap_ref("sp_06_hot_zone"),
            Some(&("SP_Mission_05".to_owned(), None)),
        );
        assert!(
            sp.contains("<field name=\"Name\">SP_Mission_05</field>")
                && sp.contains("<field name=\"Description\" />")
        );
    }

    #[test]
    fn description_keys_read_the_description_complex() {
        assert_eq!(
            description_keys(DESC),
            Some(("MP_012_NAME".to_owned(), Some("MP_012_DESC".to_owned())))
        );
        let sp = "<complex name=\"Description\">\n<field name=\"Name\">SP_Mission_05</field>\n<field name=\"Description\" />\n<array name=\"LoadingScreens\">\n</array>\n<field name=\"Description\">x</field>";
        assert_eq!(
            description_keys(sp),
            Some(("SP_Mission_05".to_owned(), None))
        );
    }

    const STOCK_HUD: &str = "<instance guid=\"A\" type=\"UI.UIAsset\" id=\"hud_root\">\n\t\t<field name=\"AtlasCount\">6</field>\n\t</instance>\n\t\t<complex name=\"Minimap\">\n\t\t\t<array name=\"ZoomStates\">\n\t\t\t\t<complex>\n\t\t\t\t\t<field name=\"State\">UIMinimapZoomState_Default</field>\n\t\t\t\t\t<complex name=\"Data\">\n\t\t\t\t\t\t<complex name=\"Position\">111/609</complex>\n\t\t\t\t\t\t<complex name=\"Size\">162/162</complex>\n\t\t\t\t\t\t<field name=\"CameraFov\">2.7</field>\n\t\t\t\t\t</complex>\n\t\t\t\t\t<complex name=\"Shape\">\n\t\t\t\t\t\t<field name=\"ShapeType\">UIMinimapShapeType_Square</field>\n\t\t\t\t\t\t<field ref=\"textures/ui/minimap/minimapoverlaysquare/d052db87-ead1-480a-8e70-4de2bcc138fb\" name=\"AlphaMaskTexture\" />\n\t\t\t\t\t</complex>\n\t\t\t\t</complex>\n\t\t\t\t<complex>\n\t\t\t\t\t<field name=\"State\">UIMinimapZoomState_Overview</field>\n\t\t\t\t\t<complex name=\"Data\">\n\t\t\t\t\t\t<complex name=\"Position\">901/400</complex>\n\t\t\t\t\t\t<complex name=\"Size\">564/564</complex>\n\t\t\t\t\t</complex>\n\t\t\t\t\t<complex name=\"Shape\">\n\t\t\t\t\t\t<field name=\"ShapeType\">UIMinimapShapeType_Square</field>\n\t\t\t\t\t\t<field ref=\"textures/ui/minimap/minimapoverlaysquare/d052db87-ead1-480a-8e70-4de2bcc138fb\" name=\"AlphaMaskTexture\" />\n\t\t\t\t\t</complex>\n\t\t\t\t</complex>\n\t\t\t\t<complex>\n\t\t\t\t\t<field name=\"State\">UIMinimapZoomState_Spawn</field>\n\t\t\t\t\t<complex name=\"Data\">\n\t\t\t\t\t\t<complex name=\"Position\">172/273</complex>\n\t\t\t\t\t</complex>\n\t\t\t\t</complex>\n\t\t\t</array>\n\t\t</complex>\n";
    const BC1_HUD: &str = "<instance guid=\"A\" type=\"UI.UIAsset\" id=\"hud_root\">\n\t\t<field name=\"AtlasCount\">181</field>\n\t</instance>\n\t\t<complex name=\"Minimap\">\n\t\t\t<array name=\"ZoomStates\">\n\t\t\t\t<complex>\n\t\t\t\t\t<field name=\"State\">UIMinimapZoomState_Default</field>\n\t\t\t\t\t<complex name=\"Data\">\n\t\t\t\t\t\t<complex name=\"Position\">178/583</complex>\n\t\t\t\t\t\t<complex name=\"Size\">174/174</complex>\n\t\t\t\t\t\t<field name=\"CameraFov\">2.7</field>\n\t\t\t\t\t</complex>\n\t\t\t\t</complex>\n\t\t\t\t<complex>\n\t\t\t\t\t<field name=\"State\">UIMinimapZoomState_Overview</field>\n\t\t\t\t\t<complex name=\"Data\">\n\t\t\t\t\t\t<complex name=\"Position\">908/296</complex>\n\t\t\t\t\t\t<complex name=\"Size\">442/441</complex>\n\t\t\t\t\t</complex>\n\t\t\t\t</complex>\n\t\t\t</array>\n\t\t</complex>\n";

    #[test]
    fn dice_hud_root_takes_bfbc1_minimap_states_and_atlas() {
        let x = bfbc1_hud_root_xml(STOCK_HUD, BC1_HUD).unwrap();
        assert!(x.contains("<field name=\"AtlasCount\">181</field>"));
        let (s, e) = zoom_data(&x, "UIMinimapZoomState_Default").unwrap();
        assert!(x[s..e].contains("178/583") && x[s..e].contains("174/174"));
        let (s, e) = zoom_data(&x, "UIMinimapZoomState_Overview").unwrap();
        assert!(x[s..e].contains("908/296") && x[s..e].contains("442/441"));
        // the default state is round with DICE's circle overlay; the overview stays square
        assert_eq!(x.matches("UIMinimapShapeType_Circle").count(), 1);
        assert_eq!(x.matches("UIMinimapShapeType_Square").count(), 1);
        assert!(x.contains(CIRCLE_OVERLAY));
        // DICE's spawn state (BFBC1 has none) is kept
        assert!(x.contains("172/273"));
        // idempotent
        assert_eq!(bfbc1_hud_root_xml(&x, BC1_HUD).unwrap(), x);
    }

    #[test]
    fn loading_movies_join_the_main_menu_once() {
        let ui_mp = vec![FbrbEntry::new(
            "menu/loading_mp.res",
            "SwfMovie",
            vec![1, 2, 3],
        )];
        let ui_sp = vec![FbrbEntry::new("menu/loading_sp.res", "SwfMovie", vec![4])];
        let mut menu = vec![FbrbEntry::new(
            "menu/loading_mp.dbx",
            "<non-resource>",
            vec![9],
        )];
        let ui = [("loading_mp", ui_mp), ("loading_sp", ui_sp)];
        assert_eq!(add_loading_movies(&mut menu, &ui).unwrap(), 2);
        assert_eq!(add_loading_movies(&mut menu, &ui).unwrap(), 0);
        assert_eq!(menu.len(), 3);
        assert!(add_loading_movies(&mut menu, &[("loading_sp", Vec::new())]).is_err());
    }

    #[test]
    fn font_entries_are_the_map_and_descriptors() {
        assert!(is_font_entry("Fonts/us_fonts.dbx"));
        assert!(is_font_entry("Fonts/us/header.dbx"));
        assert!(!is_font_entry("Fonts/us/header_meta.dbx"));
        assert!(!is_font_entry("Menu/hud_root.dbx"));
    }
}
