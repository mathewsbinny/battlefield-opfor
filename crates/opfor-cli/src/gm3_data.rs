//! `GM3`: Per-era complete data sets registered (`ERA-SITE-2`, `ERA-SITE-3`, `ERA-LIC-3`).
//!
//! Clones and registers each native era's dedicated Frostbite assets with fresh deterministic
//! GUIDs (zero collision with stock BFBC2/Vietnam partitions) and scrubs `Licenses` /
//! `KickIfLicenseMissing` (`ERA-LIC-3`) from all 19 console level descriptions:
//! - Era 2 (`PACIFIC` / BF1943):
//!   - `Menu/pacific_menuConfig` (main menu)
//!   - `Menu/pacific_hudConfig` (ww2_common, mp_common, hud_multiplayer)
//!   - `Menu/GameTips/pacific_GameTips` (ww2_common, bf1943 startup)
//!   - `Menu/minimap/icons_pacific0` + `.res` + `icons_pacific_data` (ww2_common, mp_common, hud_multiplayer)
//!   - `Menu/pacific_shared_config` (bf1943 startup, cache startup)
//! - Era 3 (`BC1` / BFBC1):
//!   - `Menu/bc1_menuConfig` (main menu)
//!   - `Menu/bc1_hudConfig` (mp_common, sp_common, hud_multiplayer)
//!   - `Menu/GameTips/bc1_GameTips` (mp_common, sp_common, bfbc1 startup)
//!   - `Menu/minimap/icons_bc10` + `.res` + `icons_bc1_data` (mp_common, sp_common, hud_multiplayer)
//!   - `Menu/bc1_shared_config` (bfbc1 startup, cache startup)

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use x360_frostbite::dbx::TEXT;
use x360_frostbite::dbx::edit::{EditDbx, NodeId};

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};
use crate::era_tags::era_tag_for_level_entry;

/// Deterministic UUID-v4-shaped GUID derived via FNV-1a-128 (zero external crate deps).
fn deterministic_guid(seed: &str) -> String {
    let mut h: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    for b in seed.as_bytes() {
        h ^= u128::from(*b);
        h = h.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
    }
    let bytes = h.to_be_bytes();
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        (bytes[6] & 0x0f) | 0x40,
        bytes[7],
        (bytes[8] & 0x3f) | 0x80,
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15],
    )
}

fn collect_all_nodes(d: &EditDbx, n: NodeId, out: &mut Vec<NodeId>) {
    out.push(n);
    if let Some(kids) = d.children(n) {
        for &c in kids {
            collect_all_nodes(d, c, out);
        }
    }
}

/// Clone a binary DBX partition under a new asset path (`new_path`), remapping every instance
/// GUID deterministically, updating `<field name="Name">` matching `old_path`, rewriting
/// intra-partition references (`old_path/<guid>` -> `new_path/<new_guid>`), and applying
/// optional cross-partition `ref_rewrites` (prefix pairs, matched case-insensitively).
pub fn clone_dbx_partition(
    src_dbx: &[u8],
    old_path: &str,
    new_path: &str,
    ref_rewrites: &[(&str, &str)],
) -> Result<Vec<u8>, String> {
    let mut d = EditDbx::parse(src_dbx).map_err(|e| format!("dbx parse ({old_path}): {e}"))?;
    let old_lower = old_path.to_ascii_lowercase();
    let new_lower = new_path.to_ascii_lowercase();

    // 1. Build old_guid -> new_guid map for all instances in this partition.
    let mut guid_map: HashMap<String, String> = HashMap::new();
    let instances = d.instances();
    for &inst in &instances {
        if let Some(g) = d.attr(inst, b"guid") {
            let old_g = String::from_utf8_lossy(g).to_ascii_lowercase();
            let new_g = deterministic_guid(&format!("opfor-gm3:{new_lower}:{old_g}"));
            guid_map.insert(old_g, new_g);
        }
    }

    // 1b. The partition's own GUID and primary instance (BF43-TR2): a clone that kept its source's partition GUID
    // loaded beside the source as two partitions of one GUID (FIX7a's failure: the groups of one of them null),
    // and its `primaryInstance` named an instance the clone no longer holds.
    if let Some(p) = d.partition() {
        if let Some(g) = d.attr(p, b"guid") {
            let old_g = String::from_utf8_lossy(g).to_ascii_lowercase();
            let new_g = deterministic_guid(&format!("opfor-gm3:{new_lower}:partition:{old_g}"));
            d.set_attr(p, b"guid", new_g.as_bytes())
                .map_err(|e| format!("set partition guid: {e}"))?;
        }
        if let Some(g) = d.attr(p, b"primaryInstance") {
            let old_g = String::from_utf8_lossy(g).to_ascii_lowercase();
            if let Some(new_g) = guid_map.get(&old_g).cloned() {
                d.set_attr(p, b"primaryInstance", new_g.as_bytes())
                    .map_err(|e| format!("set primaryInstance: {e}"))?;
            }
        }
    }

    // 2. Update `<instance guid="...">` and root `<field name="Name">`.
    for &inst in &instances {
        if let Some(g) = d.attr(inst, b"guid") {
            let old_g = String::from_utf8_lossy(g).to_ascii_lowercase();
            if let Some(new_g) = guid_map.get(&old_g) {
                d.set_attr(inst, b"guid", new_g.as_bytes())
                    .map_err(|e| format!("set guid: {e}"))?;
            }
        }
        if let Some(name_node) = d.child(inst, b"Name")
            && let Some(txt) = d.text(name_node)
        {
            let cur = String::from_utf8_lossy(txt);
            if cur.eq_ignore_ascii_case(old_path) {
                d.set_text(name_node, new_path.as_bytes())
                    .map_err(|e| format!("set Name: {e}"))?;
            }
        }
    }

    // 3. Walk every node and rewrite `ref` attributes (intra-partition & cross-partition).
    let mut all_nodes = Vec::new();
    for &r in d.roots() {
        collect_all_nodes(&d, r, &mut all_nodes);
    }
    let old_prefix = format!("{old_lower}/");
    for n in all_nodes {
        let Some(raw_ref) = d.attr(n, b"ref") else {
            continue;
        };
        let ref_s = String::from_utf8_lossy(raw_ref).into_owned();
        let ref_l = ref_s.to_ascii_lowercase();
        let mut updated: Option<String> = None;

        if let Some(rest) = ref_l.strip_prefix(&old_prefix) {
            let mapped = guid_map.get(rest).map_or(rest, String::as_str);
            updated = Some(format!("{new_lower}/{mapped}"));
        } else if let Some(mapped) = guid_map.get(&ref_l) {
            // a bare GUID: a reference inside the partition (BF43-TR2: icons_data's `Groups` items; left as they were,
            // every group of icons_pacific_data pointed at an instance the clone no longer holds)
            updated = Some(mapped.clone());
        } else {
            for &(from_p, to_p) in ref_rewrites {
                let from_l = format!("{}/", from_p.to_ascii_lowercase());
                if let Some(rest) = ref_l.strip_prefix(&from_l) {
                    let to_l = to_p.to_ascii_lowercase();
                    let mapped = deterministic_guid(&format!("opfor-gm3:{to_l}:{rest}"));
                    updated = Some(format!("{to_l}/{mapped}"));
                    break;
                }
            }
        }
        if let Some(new_ref) = updated {
            d.set_ref(n, new_ref.as_bytes())
                .map_err(|e| format!("set ref: {e}"))?;
        }
    }

    d.write()
        .map_err(|e| format!("dbx write ({new_path}): {e}"))
}

/// `ERA-LIC-3`: Strip `Licenses` entries (e.g. `nam`) and set `KickIfLicenseMissing = false` on a
/// console level description DBX. Returns `Ok(None)` if already clean.
pub fn strip_console_licenses(dbx: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let mut d = EditDbx::parse(dbx).map_err(|e| format!("dbx parse: {e}"))?;
    let mut changed = false;

    for inst in d.instances() {
        let ty = d.attr(inst, b"type").unwrap_or_default();
        let desc = if ty.ends_with(b".LevelDescriptionAsset") {
            d.child(inst, b"Description")
        } else if ty.ends_with(b".LevelData") {
            d.child(inst, b"LevelDescription")
        } else {
            None
        };
        let Some(desc) = desc else { continue };

        if let Some(lic) = d.child(desc, b"Licenses")
            && let Some(kids) = d.children(lic)
            && !kids.is_empty()
        {
            d.children_mut(lic)
                .map_err(|e| format!("clear Licenses: {e}"))?
                .clear();
            changed = true;
        }
        if let Some(kick) = d.child(desc, b"KickIfLicenseMissing") {
            if d.kind(kick) == TEXT {
                if d.text(kick)
                    .is_some_and(|t| t.eq_ignore_ascii_case(b"true"))
                {
                    d.set_text(kick, b"false")
                        .map_err(|e| format!("set KickIfLicenseMissing text: {e}"))?;
                    changed = true;
                }
            } else if d.raw(kick).last().copied() == Some(1) {
                d.set_bool(kick, 0)
                    .map_err(|e| format!("set KickIfLicenseMissing bool: {e}"))?;
                changed = true;
            }
        }
    }

    if !changed {
        return Ok(None);
    }
    d.write().map(Some).map_err(|e| format!("dbx write: {e}"))
}

fn find_entry<'a>(entries: &'a [FbrbEntry], name: &str) -> Option<&'a FbrbEntry> {
    entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case(name) && !e.data.is_empty())
}

#[derive(Debug, Default)]
pub struct Gm3Report {
    pub bundles_touched: usize,
    pub assets_ok: usize,
    pub assets_added: usize,
    pub licenses_cleaned: usize,
    pub missing: Vec<String>,
}

struct CloneSource<'a> {
    data: &'a [u8],
    type_name: &'a str,
    flags: u32,
}

impl<'a> CloneSource<'a> {
    fn from_entry(entry: &'a FbrbEntry) -> Self {
        Self {
            data: &entry.data,
            type_name: &entry.type_name,
            flags: entry.flags,
        }
    }
}

struct BundleCloneCtx<'a> {
    entries: &'a mut Vec<FbrbEntry>,
    bundle_label: &'a str,
    check: bool,
    rep: &'a mut Gm3Report,
    dirty: &'a mut bool,
}

impl BundleCloneCtx<'_> {
    fn ensure_cloned_dbx(
        &mut self,
        src: CloneSource<'_>,
        old_path: &str,
        new_path: &str,
        new_entry_name: &str,
        ref_rewrites: &[(&str, &str)],
    ) -> Result<(), String> {
        let at = self
            .entries
            .iter()
            .position(|e| e.name.eq_ignore_ascii_case(new_entry_name) && !e.data.is_empty());
        // Only the minimap icon data is refreshed: other clones (pacific_menuConfig) are rewritten by later steps
        // (xbm5, era-ui-input-parity) and stay as those leave them.
        let refresh = old_path.eq_ignore_ascii_case("menu/minimap/icons_data");
        if at.is_some() && !refresh {
            self.rep.assets_ok += 1;
            return Ok(());
        }
        let cloned = clone_dbx_partition(src.data, old_path, new_path, ref_rewrites)?;
        // the icon data clone is a function of its source: one written by an older clone (BF43-TR2:
        // icons_pacific_data with its source's partition GUID and dangling group references) is written again
        if at.is_some_and(|i| self.entries[i].data == cloned) {
            self.rep.assets_ok += 1;
            return Ok(());
        }
        if self.check {
            let why = if at.is_some() { " (stale)" } else { "" };
            self.rep
                .missing
                .push(format!("{}:{new_entry_name}{why}", self.bundle_label));
            return Ok(());
        }
        match at {
            Some(i) => self.entries[i].data = cloned,
            None => self
                .entries
                .push(FbrbEntry::new(new_entry_name, src.type_name, cloned).with_flags(src.flags)),
        }
        self.rep.assets_added += 1;
        *self.dirty = true;
        Ok(())
    }

    fn ensure_cloned_raw(&mut self, src: CloneSource<'_>, new_entry_name: &str) {
        if find_entry(self.entries, new_entry_name).is_some() {
            self.rep.assets_ok += 1;
            return;
        }
        if self.check {
            self.rep
                .missing
                .push(format!("{}:{new_entry_name}", self.bundle_label));
            return;
        }
        self.entries.push(
            FbrbEntry::new(new_entry_name, src.type_name, src.data.to_vec()).with_flags(src.flags),
        );
        self.rep.assets_added += 1;
        *self.dirty = true;
    }
}

/// Apply or verify all GM3 per-era registered data sets + `ERA-LIC-3` license scrubbing under `opfor`.
pub fn apply_gm3_root(opfor: &Path, check: bool) -> Result<Gm3Report, String> {
    let mut rep = Gm3Report::default();

    // Load stock GameTips.dbx (for cloning `Menu/GameTips/bc1_GameTips.dbx`).
    let stock_tips_src: Option<(Vec<u8>, String, u32)> = [
        opfor.join("engine/Package/levels/mp2_common/ingame-00.fbrb"),
        opfor.join("engine/Package/levels/mp2_common/loader-00.fbrb"),
        opfor.join("modules/bf1943/levels/ww2_common/ingame-00.fbrb"),
    ]
    .into_iter()
    .find_map(|p| {
        if !p.is_file() {
            return None;
        }
        let (_, ents) = read_fbrb(&p).ok()?;
        let e = find_entry(&ents, "Menu/GameTips/GameTips.dbx")
            .or_else(|| find_entry(&ents, "Menu/GameTips/pacific_GameTips.dbx"))?;
        Some((e.data.clone(), e.type_name.clone(), e.flags))
    });

    // Load BF1943's own `pacific_GameTips.dbx` + `icons0` / `icons_data` / `hudConfig` sources.
    let ww2_common_path = opfor.join("modules/bf1943/levels/ww2_common/ingame-00.fbrb");
    let bf1943_mp_common_path = opfor.join("modules/bf1943/levels/mp_common/ingame-00.fbrb");
    let pacific_tips_src: Option<(Vec<u8>, String, u32)> = if ww2_common_path.is_file() {
        let (_, ents) = read_fbrb(&ww2_common_path)?;
        find_entry(&ents, "Menu/GameTips/pacific_GameTips.dbx")
            .map(|e| (e.data.clone(), e.type_name.clone(), e.flags))
    } else {
        None
    };

    // BF1943's own minimap icon set (`icons0.dbx`, `icons0.res`, `icons_data.dbx`) lives in
    // `modules/bf1943/levels/mp_common/ingame-00.fbrb` (NOT ww2_common, whose icons_nam* are Vietnam's).
    let bf1943_icons_src = if bf1943_mp_common_path.is_file() {
        let (_, ents) = read_fbrb(&bf1943_mp_common_path)?;
        match (
            find_entry(&ents, "Menu/minimap/icons0.dbx"),
            find_entry(&ents, "menu/minimap/icons0.res"),
            find_entry(&ents, "Menu/minimap/icons_data.dbx"),
        ) {
            (Some(a), Some(r), Some(d)) => Some((
                (a.data.clone(), a.type_name.clone(), a.flags),
                (r.data.clone(), r.type_name.clone(), r.flags),
                (d.data.clone(), d.type_name.clone(), d.flags),
            )),
            _ => None,
        }
    } else {
        None
    };

    // 1. BF1943 mainmenu: ensure `Menu/pacific_menuConfig.dbx`
    let bf1943_menu = opfor.join("modules/bf1943/menu/main/mainmenu-00.fbrb");
    if bf1943_menu.is_file() {
        let (ver, mut ents) = read_fbrb(&bf1943_menu)?;
        let mut dirty = false;
        let label = "modules/bf1943/menu/main/mainmenu-00.fbrb";
        if let Some(src) = find_entry(&ents, "Menu/menuConfig.dbx").cloned() {
            let mut ctx = BundleCloneCtx {
                entries: &mut ents,
                bundle_label: label,
                check,
                rep: &mut rep,
                dirty: &mut dirty,
            };
            ctx.ensure_cloned_dbx(
                CloneSource::from_entry(&src),
                "Menu/menuConfig",
                "Menu/pacific_menuConfig",
                "Menu/pacific_menuConfig.dbx",
                &[],
            )?;
        }
        if dirty && !check {
            write_fbrb(&bf1943_menu, ver, &ents, true)?;
            rep.bundles_touched += 1;
        }
    }

    // 2. BF1943 HUD + ingame common bundles: `pacific_hudConfig`, `icons_pacific0` + `.res` + `icons_pacific_data`
    for rel in [
        "modules/bf1943/levels/ww2_common/ingame-00.fbrb",
        "modules/bf1943/levels/mp_common/ingame-00.fbrb",
        "modules/bf1943/menu/hud/hud_multiplayer-00.fbrb",
    ] {
        let p = opfor.join(rel);
        if !p.is_file() {
            continue;
        }
        let (ver, mut ents) = read_fbrb(&p)?;
        let mut dirty = false;
        let mut ctx = BundleCloneCtx {
            entries: &mut ents,
            bundle_label: rel,
            check,
            rep: &mut rep,
            dirty: &mut dirty,
        };
        if let Some(src) = find_entry(ctx.entries, "Menu/hudConfig.dbx").cloned() {
            ctx.ensure_cloned_dbx(
                CloneSource::from_entry(&src),
                "Menu/hudConfig",
                "Menu/pacific_hudConfig",
                "Menu/pacific_hudConfig.dbx",
                &[],
            )?;
        }
        if let Some(((a_d, a_t, a_f), (r_d, r_t, r_f), (d_d, d_t, d_f))) = &bf1943_icons_src {
            let local_a = find_entry(ctx.entries, "Menu/minimap/icons0.dbx").cloned();
            let local_r = find_entry(ctx.entries, "menu/minimap/icons0.res").cloned();
            let local_d = find_entry(ctx.entries, "Menu/minimap/icons_data.dbx").cloned();
            let src_a = local_a.as_ref().map_or(
                CloneSource {
                    data: a_d.as_slice(),
                    type_name: a_t.as_str(),
                    flags: *a_f,
                },
                CloneSource::from_entry,
            );
            let src_r = local_r.as_ref().map_or(
                CloneSource {
                    data: r_d.as_slice(),
                    type_name: r_t.as_str(),
                    flags: *r_f,
                },
                CloneSource::from_entry,
            );
            let src_d = local_d.as_ref().map_or(
                CloneSource {
                    data: d_d.as_slice(),
                    type_name: d_t.as_str(),
                    flags: *d_f,
                },
                CloneSource::from_entry,
            );
            ctx.ensure_cloned_dbx(
                src_a,
                "menu/minimap/icons0",
                "menu/minimap/icons_pacific0",
                "Menu/minimap/icons_pacific0.dbx",
                &[],
            )?;
            ctx.ensure_cloned_raw(src_r, "menu/minimap/icons_pacific0.res");
            ctx.ensure_cloned_dbx(
                src_d,
                "menu/minimap/icons_data",
                "menu/minimap/icons_pacific_data",
                "Menu/minimap/icons_pacific_data.dbx",
                &[("menu/minimap/icons0", "menu/minimap/icons_pacific0")],
            )?;
        }
        if dirty && !check {
            write_fbrb(&p, ver, &ents, true)?;
            rep.bundles_touched += 1;
        }
    }

    // 3. BFBC1 mainmenu: ensure `Menu/bc1_menuConfig.dbx`
    let bfbc1_menu = opfor.join("modules/bfbc1/menu/main/mainmenu-00.fbrb");
    if bfbc1_menu.is_file() {
        let (ver, mut ents) = read_fbrb(&bfbc1_menu)?;
        let mut dirty = false;
        let label = "modules/bfbc1/menu/main/mainmenu-00.fbrb";
        if let Some(src) = find_entry(&ents, "Menu/menuConfig.dbx").cloned() {
            let mut ctx = BundleCloneCtx {
                entries: &mut ents,
                bundle_label: label,
                check,
                rep: &mut rep,
                dirty: &mut dirty,
            };
            ctx.ensure_cloned_dbx(
                CloneSource::from_entry(&src),
                "Menu/menuConfig",
                "Menu/bc1_menuConfig",
                "Menu/bc1_menuConfig.dbx",
                &[],
            )?;
        }
        if dirty && !check {
            write_fbrb(&bfbc1_menu, ver, &ents, true)?;
            rep.bundles_touched += 1;
        }
    }

    // 4. BFBC1 HUD + ingame common bundles: `bc1_hudConfig`, `icons_bc10` + `.res` + `icons_bc1_data`, `bc1_GameTips`
    for rel in [
        "modules/bfbc1/levels/mp_common/ingame-00.fbrb",
        "modules/bfbc1/levels/sp_common/ingame-00.fbrb",
        "modules/bfbc1/menu/hud/hud_multiplayer-00.fbrb",
    ] {
        let p = opfor.join(rel);
        if !p.is_file() {
            continue;
        }
        let (ver, mut ents) = read_fbrb(&p)?;
        let mut dirty = false;
        let mut ctx = BundleCloneCtx {
            entries: &mut ents,
            bundle_label: rel,
            check,
            rep: &mut rep,
            dirty: &mut dirty,
        };
        if let Some(src) = find_entry(ctx.entries, "Menu/hudConfig.dbx").cloned() {
            ctx.ensure_cloned_dbx(
                CloneSource::from_entry(&src),
                "Menu/hudConfig",
                "Menu/bc1_hudConfig",
                "Menu/bc1_hudConfig.dbx",
                &[],
            )?;
        }
        if let Some(src) = find_entry(ctx.entries, "Menu/minimap/icons0.dbx").cloned() {
            ctx.ensure_cloned_dbx(
                CloneSource::from_entry(&src),
                "menu/minimap/icons0",
                "menu/minimap/icons_bc10",
                "Menu/minimap/icons_bc10.dbx",
                &[],
            )?;
        }
        if let Some(src) = find_entry(ctx.entries, "menu/minimap/icons0.res").cloned() {
            ctx.ensure_cloned_raw(
                CloneSource::from_entry(&src),
                "menu/minimap/icons_bc10.res",
            );
        }
        if let Some(src) = find_entry(ctx.entries, "Menu/minimap/icons_data.dbx").cloned() {
            ctx.ensure_cloned_dbx(
                CloneSource::from_entry(&src),
                "menu/minimap/icons_data",
                "menu/minimap/icons_bc1_data",
                "Menu/minimap/icons_bc1_data.dbx",
                &[("menu/minimap/icons0", "menu/minimap/icons_bc10")],
            )?;
        }
        if !rel.contains("hud_multiplayer")
            && let Some((td, tt, tf)) = &stock_tips_src
        {
            ctx.ensure_cloned_dbx(
                CloneSource {
                    data: td,
                    type_name: tt,
                    flags: *tf,
                },
                "Menu/GameTips/GameTips",
                "Menu/GameTips/bc1_GameTips",
                "Menu/GameTips/bc1_GameTips.dbx",
                &[],
            )?;
        }
        if dirty && !check {
            write_fbrb(&p, ver, &ents, true)?;
            rep.bundles_touched += 1;
        }
    }

    // 5. Startup bundles (`cache`, `bf1943`, `bfbc1`):
    //    - `Menu/pacific_shared_config.dbx` & `Menu/bc1_shared_config.dbx` (`ERA-SITE-3`)
    //    - `Menu/GameTips/pacific_GameTips.dbx` & `Menu/GameTips/bc1_GameTips.dbx` (loading screen tips)
    //    - `ERA-LIC-3`: strip `Licenses` (`nam`) and set `KickIfLicenseMissing = false` on all 19 console levels
    for (rel, want_pacific, want_bc1) in [
        ("cache/startup-00.fbrb", true, true),
        ("modules/bf1943/async/startup-00.fbrb", true, false),
        ("modules/bfbc1/async/startup-00.fbrb", false, true),
    ] {
        let p = opfor.join(rel);
        if !p.is_file() {
            continue;
        }
        let (ver, mut ents) = read_fbrb(&p)?;
        let mut dirty = false;
        let mut ctx = BundleCloneCtx {
            entries: &mut ents,
            bundle_label: rel,
            check,
            rep: &mut rep,
            dirty: &mut dirty,
        };

        if let Some(sc) = find_entry(ctx.entries, "Menu/shared_config.dbx").cloned() {
            if want_pacific {
                ctx.ensure_cloned_dbx(
                    CloneSource::from_entry(&sc),
                    "Menu/shared_config",
                    "Menu/pacific_shared_config",
                    "Menu/pacific_shared_config.dbx",
                    &[],
                )?;
            }
            if want_bc1 {
                ctx.ensure_cloned_dbx(
                    CloneSource::from_entry(&sc),
                    "Menu/shared_config",
                    "Menu/bc1_shared_config",
                    "Menu/bc1_shared_config.dbx",
                    &[],
                )?;
            }
        }
        if want_pacific
            && let Some((td, tt, tf)) = &pacific_tips_src
        {
            ctx.ensure_cloned_raw(
                CloneSource {
                    data: td,
                    type_name: tt,
                    flags: *tf,
                },
                "Menu/GameTips/pacific_GameTips.dbx",
            );
        }
        if want_bc1
            && let Some((td, tt, tf)) = &stock_tips_src
        {
            ctx.ensure_cloned_dbx(
                CloneSource {
                    data: td,
                    type_name: tt,
                    flags: *tf,
                },
                "Menu/GameTips/GameTips",
                "Menu/GameTips/bc1_GameTips",
                "Menu/GameTips/bc1_GameTips.dbx",
                &[],
            )?;
        }

        // ERA-LIC-3 license scrub on console level descriptions
        for e in &mut ents {
            if era_tag_for_level_entry(&e.name).is_none() {
                continue;
            }
            if let Some(cleaned) = strip_console_licenses(&e.data)? {
                if check {
                    rep.missing
                        .push(format!("{rel}:{} (ERA-LIC-3 license/kick set)", e.name));
                } else {
                    e.data = cleaned;
                    rep.licenses_cleaned += 1;
                    dirty = true;
                }
            }
        }

        if dirty && !check {
            write_fbrb(&p, ver, &ents, true)?;
            rep.bundles_touched += 1;
        }
    }

    Ok(rep)
}

/// `opfor-cli gm3-data [--check] [--opfor <dir>]`
pub fn cmd_gm3_data(default_root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let opfor = flag_val(args, "--opfor").map_or_else(|| default_root.to_path_buf(), PathBuf::from);
    let rep = apply_gm3_root(&opfor, check)?;
    if check {
        println!(
            "gm3-data --check: {} assets ok, {} missing/uncleaned",
            rep.assets_ok,
            rep.missing.len()
        );
        if !rep.missing.is_empty() {
            for m in &rep.missing {
                eprintln!("  missing: {m}");
            }
            return Err(format!("{} GM3 asset/license item(s) missing", rep.missing.len()));
        }
    } else {
        println!(
            "gm3-data: {} bundles updated, {} assets ok, {} added, {} level licenses cleaned",
            rep.bundles_touched, rep.assets_ok, rep.assets_added, rep.licenses_cleaned
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use x360_frostbite::dbx::{self, DbxFile, Element};

    #[test]
    fn clone_dbx_partition_remaps_guids_name_and_refs() {
        let mut f = DbxFile::default();
        let name = Element::text(&mut f, "field", &[("name", "Name")], "menu/minimap/icons_data");
        let tex = Element::text(
            &mut f,
            "field",
            &[
                ("name", "Texture"),
                ("ref", "menu/minimap/icons0/11111111-1111-1111-1111-111111111111"),
            ],
            "",
        );
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"),
                ("type", "GameSharedResources.IconData"),
            ],
            vec![name, tex],
        );
        let part = Element::container(&mut f, "partition", &[], vec![inst]);
        f.roots.push(part);
        let raw = dbx::write(&f).unwrap();

        let cloned = clone_dbx_partition(
            &raw,
            "menu/minimap/icons_data",
            "menu/minimap/icons_pacific_data",
            &[("menu/minimap/icons0", "menu/minimap/icons_pacific0")],
        )
        .unwrap();
        let d = EditDbx::parse(&cloned).unwrap();
        let inst = d.instances()[0];
        assert_ne!(
            d.attr(inst, b"guid"),
            Some(&b"aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"[..])
        );
        assert_eq!(
            d.text(d.child(inst, b"Name").unwrap()),
            Some(&b"menu/minimap/icons_pacific_data"[..])
        );
        let tex_ref = String::from_utf8_lossy(
            d.attr(d.child(inst, b"Texture").unwrap(), b"ref").unwrap(),
        );
        assert!(tex_ref.starts_with("menu/minimap/icons_pacific0/"));
    }

    /// BF43-TR2: the icon data's `Groups` hold bare-GUID references inside the partition; the clone must point them
    /// at its own groups, and the partition must not keep its source's GUID.
    #[test]
    fn clone_dbx_partition_remaps_the_partition_and_bare_refs() {
        let mut f = DbxFile::default();
        let item = Element::text(
            &mut f,
            "item",
            &[("ref", "b5629d3d-5588-11de-ad94-c76f993a7e1f")],
            "",
        );
        let groups = Element::container(&mut f, "array", &[("name", "Groups")], vec![item]);
        let top = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "B5629D3C-5588-11DE-AD94-C76F993A7E1F"),
                ("type", "UI.UIAnimatedTextureData"),
            ],
            vec![groups],
        );
        let icon = Element::text(
            &mut f,
            "field",
            &[("name", "Icon")],
            "UIHudIcon_RpgTargetLocking",
        );
        let group = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "B5629D3D-5588-11DE-AD94-C76F993A7E1F"),
                ("type", "UI.UIAnimatedTextureGroup"),
            ],
            vec![icon],
        );
        let part = Element::container(
            &mut f,
            "partition",
            &[
                ("guid", "B5629D3B-5588-11DE-AD94-C76F993A7E1F"),
                ("primaryInstance", "B5629D3C-5588-11DE-AD94-C76F993A7E1F"),
            ],
            vec![top, group],
        );
        f.roots.push(part);
        let raw = dbx::write(&f).unwrap();
        let cloned = clone_dbx_partition(
            &raw,
            "menu/minimap/icons_data",
            "menu/minimap/icons_pacific_data",
            &[],
        )
        .unwrap();
        let d = EditDbx::parse(&cloned).unwrap();
        let p = d.partition().unwrap();
        let lower = |b: &[u8]| String::from_utf8_lossy(b).to_ascii_lowercase();
        assert_ne!(
            lower(d.attr(p, b"guid").unwrap()),
            "b5629d3b-5588-11de-ad94-c76f993a7e1f"
        );
        let insts = d.instances();
        let guid = |i: NodeId| lower(d.attr(i, b"guid").unwrap());
        assert_eq!(
            lower(d.attr(p, b"primaryInstance").unwrap()),
            guid(insts[0])
        );
        let arr = d.child(insts[0], b"Groups").unwrap();
        let r = lower(d.attr(d.children(arr).unwrap()[0], b"ref").unwrap());
        assert_eq!(r, guid(insts[1]), "the group reference follows the group");
        // the same source gives the same bytes (the refresh compares them)
        assert_eq!(
            cloned,
            clone_dbx_partition(
                &raw,
                "menu/minimap/icons_data",
                "menu/minimap/icons_pacific_data",
                &[]
            )
            .unwrap()
        );
    }

    #[test]
    fn strip_console_licenses_clears_nam_and_kick_flag() {
        let mut f = DbxFile::default();
        let nam = Element::text(&mut f, "item", &[], "nam");
        let lics = Element::container(&mut f, "array", &[("name", "Licenses")], vec![nam]);
        let kick = Element::text(&mut f, "field", &[("name", "KickIfLicenseMissing")], "true");
        let desc = Element::container(&mut f, "complex", &[("name", "Description")], vec![lics, kick]);
        let inst = Element::container(
            &mut f,
            "instance",
            &[
                ("guid", "00000000-0000-0000-0000-000000000002"),
                ("type", "GameSharedResources.LevelDescriptionAsset"),
            ],
            vec![desc],
        );
        let part = Element::container(&mut f, "partition", &[], vec![inst]);
        f.roots.push(part);
        let raw = dbx::write(&f).unwrap();

        let cleaned = strip_console_licenses(&raw).unwrap().expect("should clean");
        let d = EditDbx::parse(&cleaned).unwrap();
        let desc = d.child(d.instances()[0], b"Description").unwrap();
        assert!(d.children(d.child(desc, b"Licenses").unwrap()).unwrap().is_empty());
        assert_eq!(
            d.text(d.child(desc, b"KickIfLicenseMissing").unwrap()),
            Some(&b"false"[..])
        );
        assert_eq!(strip_console_licenses(&cleaned).unwrap(), None);
    }
}
