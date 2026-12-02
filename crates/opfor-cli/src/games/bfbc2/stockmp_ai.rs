//! Pure-Rust Stock-MP Bots Layer & Onslaught AI Fix Pipeline for `opfor-cli`.
//!
//! Eliminates all Python / external tool dependencies by operating directly in memory on
//! Frostbite `FbRB` bundles, binary `DBX` partitions, and Kynogon `HPD` v2 navmeshes via
//! `x360-frostbite`:
//! - `apply-ai-template`: Packs DICE's campaign grunt template chain from `sp_common` (when needed)
//!   and replaces broken `DefaultSoldier` templates on `SSAiPlayer` spawners.
//! - `apply-sector-offsets`: Computes minimum `(sector_x, sector_z)` from a Kynogon HPD v2
//!   navmesh and injects `Levels/<LEVEL>/Precomputed/<Layer>/SectorOffsets.dbx`.
//! - `author-stockmp-ai`: Non-destructively authors a Stock-MP Bots Layer overlay into
//!   `modules/stockmp/levels/<lv>/level-00.fbrb` (Option B VFS; stock `engine/` untouched):
//!   sets `HasAI = true`, packs the grunt template chain, places `SSAiPlayer` spawners for
//!   Team 1 & Team 2 near existing spawns, and creates `AreaOrderEntityData` at objectives/flags.
#![deny(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};

use x360_frostbite::bfbc1::build_sector_offsets_dbx;

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};
use crate::era_parity::deterministic_guid;

const GRUNT_TEMPLATE_REF: &str =
    "objects/soldiers/templates/spawntemplate_enemy_grunt/2eedbef1-52de-4b20-819c-e71097c15cbe";
const DEFAULT_SOLDIER_PREFIX: &str = "objects/soldiers/templates/defaultsoldier/";

const GRUNT_CHAIN_PATHS: &[&str] = &[
    "Objects/Soldiers/Templates/SpawnTemplate_Enemy_Grunt.dbx",
    "Objects/Soldiers/Templates/AI/Enemy_Grunt_Sense.dbx",
    "Objects/Soldiers/Templates/AI/Enemy_Grunt_Bhv.dbx",
];

fn flag_str(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

/// Compute minimum `(XOffset, ZOffset)` on Frostbite's 100 m sector grid from a Frostbite 1.5
/// Kynogon HPD v2 navmesh's sector AABBs (`+0x04..+0x1C`), ignoring sentinel/non-finite bounds.
pub fn compute_hpd_v2_sector_offsets(hpd_bytes: &[u8]) -> Result<(i32, i32), String> {
    const HPD_V2_HDR_LEN: usize = 0x9C;
    const SECTOR_ENTRY_LEN: usize = 48;

    if hpd_bytes.len() < HPD_V2_HDR_LEN || !hpd_bytes.starts_with(b"Kynogon HPD\0") {
        return Err("not a Frostbite 1.5 Kynogon HPD v2 navmesh".into());
    }
    let sector_count = u32::from_le_bytes(hpd_bytes[0x14..0x18].try_into().unwrap()) as usize;
    if sector_count == 0 {
        return Ok((0, 0));
    }
    let tbl_end = HPD_V2_HDR_LEN + sector_count * SECTOR_ENTRY_LEN;
    if tbl_end > hpd_bytes.len() {
        return Err(format!(
            "truncated HPD v2 sector table ({sector_count} sectors)"
        ));
    }
    let mut min_x = i32::MAX;
    let mut min_z = i32::MAX;
    for i in 0..sector_count {
        let ep = HPD_V2_HDR_LEN + i * SECTOR_ENTRY_LEN;
        let mut b = [0.0f32; 6];
        for (k, slot) in b.iter_mut().enumerate() {
            let o = ep + 4 + k * 4;
            *slot = f32::from_le_bytes(hpd_bytes[o..o + 4].try_into().unwrap());
        }
        if b.iter().any(|v| !v.is_finite() || v.abs() > 1e5) {
            continue;
        }
        let gx = ((b[0] + b[1]) / 200.0).floor() as i32;
        let gz = ((b[4] + b[5]) / 200.0).floor() as i32;
        min_x = min_x.min(gx);
        min_z = min_z.min(gz);
    }
    if min_x == i32::MAX || min_z == i32::MAX {
        Ok((0, 0))
    } else {
        Ok((min_x, min_z))
    }
}

fn load_grunt_chain(opfor: &Path) -> Result<Vec<FbrbEntry>, String> {
    let sp_common = opfor
        .join("engine")
        .join("Dist")
        .join("win32")
        .join("levels")
        .join("sp_common")
        .join("level-00.fbrb");
    if !sp_common.is_file() {
        return Err(format!("sp_common not found at {}", sp_common.display()));
    }
    let (_, entries) = read_fbrb(&sp_common)?;
    let mut out = Vec::with_capacity(GRUNT_CHAIN_PATHS.len());
    for &want in GRUNT_CHAIN_PATHS {
        let e = entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(want))
            .ok_or_else(|| format!("missing {want} in {}", sp_common.display()))?;
        out.push(e.clone());
    }
    Ok(out)
}

fn upsert_entry(entries: &mut Vec<FbrbEntry>, item: FbrbEntry) {
    if let Some(existing) = entries
        .iter_mut()
        .find(|e| e.name.eq_ignore_ascii_case(&item.name))
    {
        *existing = item;
    } else {
        entries.push(item);
    }
}

/// Swap `objects/soldiers/templates/defaultsoldier/...` -> DICE campaign grunt template on all
/// `SSAiPlayer` `SoldierSpawnEntityData` instances in `xml`. Returns `(new_xml, swapped_count)`.
pub fn swap_default_soldier_templates_xml(xml: &str) -> (String, usize) {
    if !xml.to_ascii_lowercase().contains(DEFAULT_SOLDIER_PREFIX) {
        return (xml.to_owned(), 0);
    }
    let mut out = String::with_capacity(xml.len() + 256);
    let mut swapped = 0usize;
    let mut in_spawner = false;
    let mut spawner_buf = String::new();

    for line in xml.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("<instance ") && trimmed.contains("SoldierSpawnEntityData") {
            in_spawner = true;
            spawner_buf.clear();
            spawner_buf.push_str(line);
            spawner_buf.push('\n');
            if trimmed.trim_end().ends_with("</instance>") {
                in_spawner = false;
                let (patched, n) = patch_spawner_instance(&spawner_buf);
                swapped += n;
                out.push_str(&patched);
            }
            continue;
        }
        if in_spawner {
            spawner_buf.push_str(line);
            spawner_buf.push('\n');
            if trimmed.trim_end().ends_with("</instance>") {
                in_spawner = false;
                let (patched, n) = patch_spawner_instance(&spawner_buf);
                swapped += n;
                out.push_str(&patched);
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    (out, swapped)
}

fn patch_spawner_instance(inst: &str) -> (String, usize) {
    if !inst.contains("SSAiPlayer") {
        return (inst.to_owned(), 0);
    }
    let mut out = String::with_capacity(inst.len() + 64);
    let mut swapped = 0usize;
    for line in inst.lines() {
        let low = line.to_ascii_lowercase();
        if low.contains("name=\"template\"")
            && let Some(pos) = low.find(DEFAULT_SOLDIER_PREFIX)
            && let Some(end_rel) = line[pos..].find('"')
        {
            out.push_str(&line[..pos]);
            out.push_str(GRUNT_TEMPLATE_REF);
            out.push_str(&line[pos + end_rel..]);
            out.push('\n');
            swapped += 1;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    (out, swapped)
}

/// Set `<field name="HasAI">true</field>` on `LevelData` inside a level partition XML.
pub fn enable_level_has_ai_xml(xml: &str) -> (String, bool) {
    if xml.contains("<field name=\"HasAI\">false</field>") {
        return (
            xml.replacen(
                "<field name=\"HasAI\">false</field>",
                "<field name=\"HasAI\">true</field>",
                1,
            ),
            true,
        );
    }
    if xml.contains("<field name=\"HasAI\">0</field>") {
        return (
            xml.replacen(
                "<field name=\"HasAI\">0</field>",
                "<field name=\"HasAI\">true</field>",
                1,
            ),
            true,
        );
    }
    (xml.to_owned(), false)
}

/// Extract `(team_id, transform_xml_block)` from existing `SoldierSpawnEntityData` instances,
/// and `transform_xml_block` from `CapturePointEntityData` / `MissionObjectiveEntityData`.
fn extract_transforms(xml: &str, type_substr: &str) -> Vec<(String, String)> {
    let mut results = Vec::new();
    let mut cur: Option<String> = None;
    for line in xml.lines() {
        let t = line.trim_start();
        if t.starts_with("<instance ") && t.contains(type_substr) {
            cur = Some(format!("{line}\n"));
            if t.trim_end().ends_with("</instance>")
                && let Some(inst) = cur.take()
                && let Some(pair) = parse_team_and_transform(&inst)
            {
                results.push(pair);
            }
            continue;
        }
        if let Some(ref mut buf) = cur {
            buf.push_str(line);
            buf.push('\n');
            if t.trim_end().ends_with("</instance>") {
                let inst = cur.take().unwrap_or_default();
                if let Some(pair) = parse_team_and_transform(&inst) {
                    results.push(pair);
                }
            }
        }
    }
    results
}

fn parse_team_and_transform(inst: &str) -> Option<(String, String)> {
    let team = inst
        .lines()
        .find(|l| l.contains("name=\"Team\""))
        .and_then(|l| l.split('>').nth(1))
        .and_then(|s| s.split('<').next())
        .unwrap_or("Team1")
        .trim()
        .to_owned();
    let start = inst.find("<complex name=\"Transform\">")?;
    let rest = &inst[start..];
    let end = rest.find("</complex>")? + "</complex>".len();
    Some((team, rest[..end].to_owned()))
}

fn build_ai_spawner_instance(guid: &str, team: &str, transform_xml: &str) -> String {
    format!(
        "\t<instance guid=\"{guid}\" type=\"GameSharedResources.SoldierSpawnEntityData\">\n\
         \t\t<field name=\"Enabled\">true</field>\n\
         \t\t<field name=\"Team\">{team}</field>\n\
         \t\t<field name=\"PlayerType\">SSAiPlayer</field>\n\
         \t\t<field name=\"SpawnDelay\">10</field>\n\
         \t\t<field name=\"MaxCount\">1</field>\n\
         \t\t<field name=\"MaxCountSimultaneously\">1</field>\n\
         \t\t<field ref=\"{GRUNT_TEMPLATE_REF}\" name=\"Template\" />\n\
         \t\t{transform_xml}\n\
         \t</instance>\n"
    )
}

fn build_area_order_instance(guid: &str, team: &str, transform_xml: &str) -> String {
    format!(
        "\t<instance guid=\"{guid}\" type=\"GameSharedResources.AreaOrderEntityData\">\n\
         \t\t<field name=\"Enabled\">true</field>\n\
         \t\t<field name=\"Team\">{team}</field>\n\
         \t\t<field name=\"Radius\">25</field>\n\
         \t\t{transform_xml}\n\
         \t</instance>\n"
    )
}

/// Inject `new_instances` before `</partition>` and append their `<item ref="..." />` entries
/// to `LevelData`'s `<array name="Objects">` container.
pub fn inject_level_ai_entities_xml(
    xml: &str,
    level_name: &str,
    bots_per_team: usize,
) -> (String, usize, usize) {
    let (mut out, _) = enable_level_has_ai_xml(xml);
    let (swapped_xml, _) = swap_default_soldier_templates_xml(&out);
    out = swapped_xml;

    let spawns = extract_transforms(&out, "SoldierSpawnEntityData");
    let objectives = extract_transforms(&out, "CapturePointEntityData");
    let mcoms = extract_transforms(&out, "MissionObjectiveEntityData");
    let all_objs: Vec<(String, String)> = objectives.into_iter().chain(mcoms).collect();

    let mut extra_instances = String::new();
    let mut new_refs: Vec<String> = Vec::new();
    let mut spawner_count = 0usize;
    let mut order_count = 0usize;

    for team in ["Team1", "Team2"] {
        let team_spawns: Vec<&str> = spawns
            .iter()
            .filter(|(t, _)| t.eq_ignore_ascii_case(team))
            .map(|(_, tr)| tr.as_str())
            .collect();
        if team_spawns.is_empty() {
            continue;
        }
        for i in 0..bots_per_team {
            let tr = team_spawns[i % team_spawns.len()];
            let g = deterministic_guid(&format!("stockmp:{level_name}:spawner:{team}:{i}"));
            if !out.contains(&g) {
                extra_instances.push_str(&build_ai_spawner_instance(&g, team, tr));
                new_refs.push(g);
                spawner_count += 1;
            }
        }
        for (oi, (_, tr)) in all_objs.iter().enumerate() {
            let g = deterministic_guid(&format!("stockmp:{level_name}:order:{team}:{oi}"));
            if !out.contains(&g) {
                extra_instances.push_str(&build_area_order_instance(&g, team, tr));
                new_refs.push(g);
                order_count += 1;
            }
        }
    }

    if new_refs.is_empty() {
        return (out, 0, 0);
    }

    if let Some(arr_pos) = out.find("<array name=\"Objects\">")
        && let Some(end_rel) = out[arr_pos..].find("</array>")
    {
        let insert_at = arr_pos + end_rel;
        let mut ref_block = String::with_capacity(new_refs.len() * 56);
        for g in &new_refs {
            ref_block.push_str(&format!("\t\t\t<item ref=\"{g}\" />\n"));
        }
        out.insert_str(insert_at, &ref_block);
    }
    if let Some(part_end) = out.rfind("</partition>") {
        out.insert_str(part_end, &extra_instances);
    }
    (out, spawner_count, order_count)
}

/// `opfor-cli apply-ai-template --opfor <dir> --bundle <level-00.fbrb> [--pack-grunt]`
pub fn cmd_apply_ai_template(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let bundle = flag_val(args, "--bundle")
        .ok_or("usage: opfor-cli apply-ai-template --bundle <level-00.fbrb> [--opfor <dir>] [--pack-grunt]")?;
    let pack_grunt = args.iter().any(|a| a == "--pack-grunt");

    let (ver, mut entries) = read_fbrb(&bundle)?;
    if pack_grunt {
        let chain = load_grunt_chain(&opfor)?;
        for item in chain {
            upsert_entry(&mut entries, item);
        }
    }

    let mut total_swapped = 0usize;
    for e in &mut entries {
        if !e.name.to_ascii_lowercase().ends_with(".dbx") || e.data.is_empty() {
            continue;
        }
        if let Ok(xml) = crate::dbxio::to_xml(&e.data) {
            let (patched, n) = swap_default_soldier_templates_xml(&xml);
            if n > 0 {
                e.data = crate::dbxio::reimport(&patched, &e.data)?;
                total_swapped += n;
            }
        }
    }
    write_fbrb(&bundle, ver, &entries, true)?;
    println!(
        "[stockmp-ai] {}: swapped {total_swapped} DefaultSoldier spawner(s) -> campaign grunt (pack_grunt={pack_grunt})",
        bundle.display()
    );
    Ok(())
}

/// `opfor-cli apply-sector-offsets --bundle <level-00.fbrb> --level <LEVEL> --hpd <PathData.hpd> [--layer Infantry|Vehicle]`
pub fn cmd_apply_sector_offsets(args: &[String]) -> Result<(), String> {
    let bundle = flag_val(args, "--bundle").ok_or(
        "usage: opfor-cli apply-sector-offsets --bundle <level-00.fbrb> --level <LEVEL> --hpd <PathData.hpd> [--layer Infantry|Vehicle]",
    )?;
    let level = flag_str(args, "--level").ok_or("missing --level <LEVEL>")?;
    let hpd_path = flag_val(args, "--hpd").ok_or("missing --hpd <PathData.hpd>")?;
    let layer = flag_str(args, "--layer").unwrap_or_else(|| "Infantry".into());

    let hpd_bytes = fs::read(&hpd_path).map_err(|e| format!("read {}: {e}", hpd_path.display()))?;
    let (sx, sz) = compute_hpd_v2_sector_offsets(&hpd_bytes)?;
    let dbx_bytes = build_sector_offsets_dbx(&level, &layer, sx, sz);

    let (ver, mut entries) = read_fbrb(&bundle)?;
    let entry_name = format!("Levels/{level}/Precomputed/{layer}/SectorOffsets.dbx");
    upsert_entry(
        &mut entries,
        FbrbEntry::new(entry_name.clone(), "<non-resource>", dbx_bytes),
    );
    write_fbrb(&bundle, ver, &entries, true)?;
    println!(
        "[stockmp-ai] Injected {entry_name} (offset=({sx},{sz})) into {}",
        bundle.display()
    );
    Ok(())
}

/// BF1943 Pacific levels configured by `bf1943-navmeshes` (`WW2-NAV1` / `WW2-GND1`).
pub const BF1943_LEVELS: &[&str] = &[
    "wake_island_s",
    "iwo_jima_s",
    "guadal_canal",
    "coral_sea",
];

/// `mp_common` / `sp_common` `PathfindingSettings` references for `LevelData.PathfindingTypes`.
pub const PATHFINDING_INFANTRY: &str =
    "ai/pathfinding/infantry/3096da77-3146-479c-ae35-c822273a54a7";
pub const PATHFINDING_VEHICLE: &str =
    "ai/pathfinding/vehicles/de958285-789b-4273-8a8d-a35e95c2612e";

/// Computes exact `(XOffset, ZOffset)` for a Frostbite 1.5 Kynogon HPD v2 navmesh using each
/// sector's encoded `(idx_x, idx_z)` (`sector_id = (idx_x << 8) | idx_z`) and world AABB:
/// `xoff = floor((min_x + max_x) / 200) - idx_x`, `zoff = floor((min_z + max_z) / 200) - idx_z`.
/// Accurate even on ocean/island maps (e.g. Wake Island) where sector `(0, 0)` is empty water.
pub fn compute_hpd_v2_sector_origin(hpd_bytes: &[u8]) -> Result<(i32, i32), String> {
    const HPD_V2_HDR_LEN: usize = 0x9C;
    const SECTOR_ENTRY_LEN: usize = 48;

    if hpd_bytes.len() < HPD_V2_HDR_LEN || !hpd_bytes.starts_with(b"Kynogon HPD\0") {
        return Err("not a Frostbite 1.5 Kynogon HPD v2 navmesh".into());
    }
    let sector_count = u32::from_le_bytes(hpd_bytes[0x14..0x18].try_into().unwrap()) as usize;
    if sector_count == 0 {
        return Ok((0, 0));
    }
    let tbl_end = HPD_V2_HDR_LEN + sector_count * SECTOR_ENTRY_LEN;
    if tbl_end > hpd_bytes.len() {
        return Err(format!(
            "truncated HPD v2 sector table ({sector_count} sectors)"
        ));
    }
    let mut votes: std::collections::BTreeMap<(i32, i32), usize> =
        std::collections::BTreeMap::new();
    for i in 0..sector_count {
        let ep = HPD_V2_HDR_LEN + i * SECTOR_ENTRY_LEN;
        let sector_id = u32::from_le_bytes(hpd_bytes[ep..ep + 4].try_into().unwrap());
        let mut b = [0.0f32; 6];
        for (k, slot) in b.iter_mut().enumerate() {
            let o = ep + 4 + k * 4;
            *slot = f32::from_le_bytes(hpd_bytes[o..o + 4].try_into().unwrap());
        }
        if b.iter().any(|v| !v.is_finite() || v.abs() > 1e5) {
            continue;
        }
        let idx_x = ((sector_id >> 8) & 0xFF) as i32;
        let idx_z = (sector_id & 0xFF) as i32;
        let gx = ((b[0] + b[1]) / 200.0).floor() as i32;
        let gz = ((b[4] + b[5]) / 200.0).floor() as i32;
        *votes.entry((gx - idx_x, gz - idx_z)).or_insert(0) += 1;
    }
    Ok(votes
        .into_iter()
        .max_by_key(|&(_, count)| count)
        .map(|(off, _)| off)
        .unwrap_or((0, 0)))
}

/// Set `HasAI = true` and populate `<array name="PathfindingTypes">` on `LevelData` with
/// `Infantry` (always) and `Vehicles` (when `include_vehicle` is true).
pub fn set_level_pathfinding_types_xml(xml: &str, include_vehicle: bool) -> (String, bool) {
    let (mut out, mut changed) = enable_level_has_ai_xml(xml);
    let items = if include_vehicle {
        format!(
            "<array name=\"PathfindingTypes\">\n\
             \t\t\t<item ref=\"{PATHFINDING_INFANTRY}\" />\n\
             \t\t\t<item ref=\"{PATHFINDING_VEHICLE}\" />\n\
             \t\t</array>"
        )
    } else {
        format!(
            "<array name=\"PathfindingTypes\">\n\
             \t\t\t<item ref=\"{PATHFINDING_INFANTRY}\" />\n\
             \t\t</array>"
        )
    };

    if out.contains("<array name=\"PathfindingTypes\" />") {
        out = out.replacen("<array name=\"PathfindingTypes\" />", &items, 1);
        changed = true;
    } else if let Some(start) = out.find("<array name=\"PathfindingTypes\">")
        && let Some(end_rel) = out[start..].find("</array>")
    {
        let end = start + end_rel + "</array>".len();
        let existing = &out[start..end];
        let has_inf = existing
            .to_ascii_lowercase()
            .contains(&PATHFINDING_INFANTRY.to_ascii_lowercase());
        let has_veh = !include_vehicle
            || existing
                .to_ascii_lowercase()
                .contains(&PATHFINDING_VEHICLE.to_ascii_lowercase());
        if !(has_inf && has_veh) {
            out.replace_range(start..end, &items);
            changed = true;
        }
    }
    (out, changed)
}

/// Create a lightweight `work/navkit_bf1943` root with `game/Dist/win32/levels` junctions
/// pointing at `modules/bf1943/levels/*` plus stock `mp_common` / `sp_common` so `bfbc2.exe navkit`
/// can prepare, sample, and build BF1943 levels offline on a fresh install.
fn ensure_bf1943_navkit_root(opfor: &Path) -> Result<PathBuf, String> {
    let root = opfor.join("work").join("navkit_bf1943");
    let g2 = root.join("game");
    let dist_levels = g2.join("Dist").join("win32").join("levels");
    for d in [
        dist_levels.clone(),
        g2.join("Output").join("win32").join("ai").join("levels"),
        g2.join("Package").join("levels"),
        root.join("work").join("navkit").join("common"),
        root.join("work").join("levels"),
        root.join("work").join("navsample"),
    ] {
        fs::create_dir_all(&d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
    }
    let exe_dst = g2.join("BFBC2Game.exe");
    if !exe_dst.is_file() {
        let exe_src = [
            opfor.join("engine").join("frostbite.bin"),
            opfor.join("engine").join("BFBC2Game.exe"),
        ]
        .into_iter()
        .find(|p| p.is_file());
        if let Some(src) = exe_src {
            let _ = fs::copy(&src, &exe_dst);
        }
    }
    let link_dir = |dst: &Path, src: &Path| {
        if !dst.exists() && src.is_dir() {
            #[cfg(windows)]
            {
                let _ = std::process::Command::new("cmd")
                    .args([
                        "/C",
                        "mklink",
                        "/J",
                        &dst.to_string_lossy(),
                        &src.to_string_lossy(),
                    ])
                    .output();
            }
            #[cfg(not(windows))]
            {
                let _ = std::os::unix::fs::symlink(src, dst);
            }
            // Fallback when junctions are unavailable (e.g. restricted sandbox): mirror the
            // level directory with zero-copy hard links (or file copy if cross-volume).
            if !dst.exists()
                && fs::create_dir_all(dst).is_ok()
                && let Ok(rd) = fs::read_dir(src)
            {
                for ent in rd.flatten() {
                    let sp = ent.path();
                    let dp = dst.join(ent.file_name());
                    if sp.is_file() && !dp.exists() && fs::hard_link(&sp, &dp).is_err() {
                        let _ = fs::copy(&sp, &dp);
                    }
                }
            }
        }
    };
    let bf1943_levels = opfor.join("modules").join("bf1943").join("levels");
    for &lv in BF1943_LEVELS {
        link_dir(&dist_levels.join(lv), &bf1943_levels.join(lv));
    }
    link_dir(&dist_levels.join("ww2_common"), &bf1943_levels.join("ww2_common"));
    let engine_levels = opfor.join("engine").join("Dist").join("win32").join("levels");
    link_dir(&dist_levels.join("mp_common"), &engine_levels.join("mp_common"));
    link_dir(&dist_levels.join("sp_common"), &engine_levels.join("sp_common"));
    Ok(root)
}

/// `opfor-cli bf1943-navmeshes [--opfor <dir>]`
///
/// Wires all installed BF1943 Pacific levels (`wake_island_s`, `iwo_jima_s`, `guadal_canal`,
/// `coral_sea`) for bots (`WW2-NAV1` / `WW2-GND1`):
/// 1. Discovers `modules/bf1943/ai/levels/<lv>/{infantry,vehicle}/pathdata.hpd` (on a fresh
///    install where `infantry/pathdata.hpd` is missing, invokes `bfbc2.exe navkit` if available).
/// 2. Computes exact `(XOffset, ZOffset)` from each HPD v2 file and injects
///    `Levels/<LV>/Precomputed/{Infantry,Vehicle}/SectorOffsets.dbx` into `level-00.fbrb`.
/// 3. Patches `Levels/<LV>.dbx` to set `HasAI = true` and populate `PathfindingTypes`.
pub fn cmd_bf1943_navmeshes(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let force = args.iter().any(|a| a == "--force");
    let bf1943_dir = opfor.join("modules").join("bf1943");
    let mut patched = 0usize;

    for &lv in BF1943_LEVELS {
        let level_fbrb = bf1943_dir.join("levels").join(lv).join("level-00.fbrb");
        if !level_fbrb.is_file() {
            continue;
        }
        let inf_hpd = bf1943_dir
            .join("ai")
            .join("levels")
            .join(lv)
            .join("infantry")
            .join("pathdata.hpd");
        let veh_hpd = bf1943_dir
            .join("ai")
            .join("levels")
            .join(lv)
            .join("vehicle")
            .join("pathdata.hpd");

        // On a fresh install (or `--force` repair), build infantry/vehicle HPD offline via bfbc2.exe if present.
        let wants_vehicle = lv != "coral_sea";
        let need_inf = force || !inf_hpd.is_file();
        let need_veh = wants_vehicle && (force || !veh_hpd.is_file());
        if need_inf || need_veh {
            let mut candidates = vec![
                opfor.join("utility").join("bfbc2.exe"),
                PathBuf::from(std::env::var("BFBC2_TOOL_SUITE").unwrap_or_default())
                    .join("bin")
                    .join("bfbc2.exe"),
            ];
            if let Some(parent) = opfor.parent() {
                candidates.push(parent.join("bfbc2-tool-suite").join("bin").join("bfbc2.exe"));
            }
            if let Some(exe) = candidates.into_iter().find(|p| p.is_file())
                && let Ok(nav_root) = ensure_bf1943_navkit_root(&opfor)
            {
                let nav_root_s = nav_root.to_string_lossy().into_owned();
                let off_dir = nav_root.join("work").join("navsample_offline");
                let samp_dir = nav_root.join("work").join("navsample");
                let sample_bin = samp_dir.join(format!("{lv}_navkit.bin"));
                let mut samp_ok = sample_bin.is_file();
                if !samp_ok {
                    println!(
                        "[bf1943-nav] Preparing and sampling {lv} offline via {}...",
                        exe.display()
                    );
                    let prep_ok = std::process::Command::new(&exe)
                        .args(["navkit", "prepare", lv, "--opfor", &nav_root_s])
                        .status()
                        .is_ok_and(|s| s.success());
                    samp_ok = prep_ok
                        && std::process::Command::new(&exe)
                            .args(["navkit", "sample", lv, "--offline", "--opfor", &nav_root_s])
                            .status()
                            .is_ok_and(|s| s.success());
                    if samp_ok && let Ok(rd) = fs::read_dir(&off_dir) {
                        for entry in rd.flatten() {
                            let name = entry.file_name();
                            let s = name.to_string_lossy();
                            if s.starts_with(lv) && s.ends_with(".bin") {
                                let _ = fs::copy(entry.path(), samp_dir.join(&name));
                            }
                        }
                    }
                }
                if samp_ok && need_inf {
                    println!("[bf1943-nav] Building infantry navmesh for {lv}...");
                    let build_ok = std::process::Command::new(&exe)
                        .args(["navkit", "build", lv, "--opfor", &nav_root_s])
                        .status()
                        .is_ok_and(|s| s.success());
                    let built = nav_root
                        .join("work")
                        .join("navkit")
                        .join(lv)
                        .join("pathdata.hpd");
                    if build_ok && built.is_file() {
                        if let Some(parent) = inf_hpd.parent() {
                            let _ = fs::create_dir_all(parent);
                        }
                        let _ = fs::copy(&built, &inf_hpd);
                    }
                }
                if samp_ok && need_veh {
                    println!("[bf1943-nav] Building vehicle navmesh for {lv}...");
                    let veh_ok = std::process::Command::new(exe)
                        .args([
                            "navvehicle",
                            "build",
                            lv,
                            "--sectors",
                            "all",
                            "--opfor",
                            &nav_root_s,
                        ])
                        .status()
                        .is_ok_and(|s| s.success());
                    let built_veh = nav_root
                        .join("work")
                        .join("navvehicle")
                        .join(lv)
                        .join("pathdata.hpd");
                    if veh_ok && built_veh.is_file() {
                        if let Some(parent) = veh_hpd.parent() {
                            let _ = fs::create_dir_all(parent);
                        }
                        let _ = fs::copy(&built_veh, &veh_hpd);
                    }
                }
            }
        }

        let mut layers: Vec<(&str, PathBuf)> = Vec::new();
        if inf_hpd.is_file() {
            layers.push(("Infantry", inf_hpd));
        }
        if veh_hpd.is_file() {
            layers.push(("Vehicle", veh_hpd));
        }
        if layers.is_empty() {
            println!("[bf1943-nav] {lv}: no pathdata.hpd found yet (skipping bundle patch)");
            continue;
        }

        let include_vehicle = layers.iter().any(|(l, _)| *l == "Vehicle");
        let (ver, mut entries) = read_fbrb(&level_fbrb)?;
        let lv_dbx_want = format!("levels/{lv}.dbx");

        // 1. Patch Levels/<lv>.dbx: HasAI = true + PathfindingTypes
        let mut dbx_patched = false;
        for e in &mut entries {
            if !e.name.eq_ignore_ascii_case(&lv_dbx_want) {
                continue;
            }
            let xml = crate::dbxio::to_xml(&e.data)?;
            let (updated, changed) = set_level_pathfinding_types_xml(&xml, include_vehicle);
            if changed {
                e.data = crate::dbxio::reimport(&updated, &e.data)?;
                dbx_patched = true;
            }
        }

        // 2. Inject Precomputed/{Infantry,Vehicle}/SectorOffsets.dbx
        for (layer, hpd_path) in &layers {
            let hpd_bytes = fs::read(hpd_path)
                .map_err(|e| format!("read {}: {e}", hpd_path.display()))?;
            let (sx, sz) = compute_hpd_v2_sector_origin(&hpd_bytes)?;
            let dbx_bytes = build_sector_offsets_dbx(lv, layer, sx, sz);
            let entry_name = format!("Levels/{lv}/Precomputed/{layer}/SectorOffsets.dbx");
            upsert_entry(
                &mut entries,
                FbrbEntry::new(entry_name.clone(), "<non-resource>", dbx_bytes),
            );
            println!("  [bf1943-nav] {lv}/{layer}: SectorOffsets=({sx}, {sz})");
        }

        write_fbrb(&level_fbrb, ver, &entries, true)?;
        patched += 1;
        println!(
            "[bf1943-nav] Patched {lv}/level-00.fbrb (HasAI+PathfindingTypes={}, layers={})",
            dbx_patched,
            layers.len()
        );
    }

    println!("[bf1943-nav] Done: patched {patched} BF1943 level-00.fbrb bundle(s).");
    Ok(())
}

/// Locate the pinned `bfbc2.exe` / `bc2tools.exe` binary (utility/, env, or sibling suite checkout).
fn discover_suite_exe(opfor: &Path) -> Option<PathBuf> {
    if let Some(tool) = crate::suite_cli::SuiteTool::discover(opfor, None) {
        return Some(tool.exe);
    }
    let mut candidates = Vec::new();
    if let Ok(suite_dir) = std::env::var("BFBC2_TOOL_SUITE")
        && !suite_dir.is_empty()
    {
        candidates.push(PathBuf::from(&suite_dir).join("bin").join("bc2tools.exe"));
        candidates.push(PathBuf::from(&suite_dir).join("bin").join("bfbc2.exe"));
    }
    if let Some(parent) = opfor.parent() {
        candidates.push(
            parent
                .join("bfbc2-tool-suite")
                .join("bin")
                .join("bc2tools.exe"),
        );
        candidates.push(parent.join("bfbc2-tool-suite").join("bin").join("bfbc2.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Create a lightweight `work/navkit_mp` junction root exposing stock `engine/Dist/win32/levels/*`,
/// `engine/Package/levels/*`, `modules/vietnam/levels/*`, and `modules/bfbc1/levels/*` so
/// `bfbc2.exe navkit` / `navvehicle` can build MP navmeshes for BFBC2, Vietnam, and BFBC1 offline.
fn ensure_mp_navkit_root(opfor: &Path) -> Result<PathBuf, String> {
    let root = opfor.join("work").join("navkit_mp");
    let g2 = root.join("game");
    let dist_levels = g2.join("Dist").join("win32").join("levels");
    let pkg_levels = g2.join("Package").join("levels");
    for d in [
        dist_levels.clone(),
        pkg_levels.clone(),
        g2.join("Output").join("win32").join("ai").join("levels"),
        root.join("work").join("navkit").join("common"),
        root.join("work").join("levels"),
        root.join("work").join("navsample"),
    ] {
        fs::create_dir_all(&d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
    }
    let exe_dst = g2.join("BFBC2Game.exe");
    if !exe_dst.is_file() {
        let exe_src = [
            opfor.join("engine").join("frostbite.bin"),
            opfor.join("engine").join("BFBC2Game.exe"),
        ]
        .into_iter()
        .find(|p| p.is_file());
        if let Some(src) = exe_src {
            let _ = fs::copy(&src, &exe_dst);
        }
    }
    let link_dir = |dst: &Path, src: &Path| {
        if !dst.exists() && src.is_dir() {
            #[cfg(windows)]
            {
                let _ = std::process::Command::new("cmd")
                    .args([
                        "/C",
                        "mklink",
                        "/J",
                        &dst.to_string_lossy(),
                        &src.to_string_lossy(),
                    ])
                    .output();
            }
            #[cfg(not(windows))]
            {
                let _ = std::os::unix::fs::symlink(src, dst);
            }
            // Fallback when junctions are unavailable (e.g. restricted sandbox): mirror the
            // level directory with zero-copy hard links (or file copy if cross-volume).
            if !dst.exists()
                && fs::create_dir_all(dst).is_ok()
                && let Ok(rd) = fs::read_dir(src)
            {
                for ent in rd.flatten() {
                    let sp = ent.path();
                    let dp = dst.join(ent.file_name());
                    if sp.is_file() && !dp.exists() && fs::hard_link(&sp, &dp).is_err() {
                        let _ = fs::copy(&sp, &dp);
                    }
                }
            }
        }
    };
    let link_children = |src_parent: &Path, dst_parent: &Path| {
        if let Ok(rd) = fs::read_dir(src_parent) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    link_dir(&dst_parent.join(ent.file_name()), &p);
                }
            }
        }
    };
    link_children(
        &opfor.join("engine").join("Dist").join("win32").join("levels"),
        &dist_levels,
    );
    link_children(
        &opfor.join("engine").join("Package").join("levels"),
        &pkg_levels,
    );
    // Package-only levels (e.g. mp_001sdm, mp_sp_002gr, nam_mp_*) also need a Dist/win32/levels/<lv>
    // entry when absent so `bfbc2.exe navkit prepare` discovers them.
    link_children(
        &opfor.join("engine").join("Package").join("levels"),
        &dist_levels,
    );
    link_children(
        &opfor.join("modules").join("vietnam").join("levels"),
        &pkg_levels,
    );
    link_children(
        &opfor.join("modules").join("vietnam").join("levels"),
        &dist_levels,
    );
    link_children(
        &opfor.join("modules").join("bfbc1").join("levels"),
        &dist_levels,
    );
    Ok(root)
}

/// Discover MP level directories for an era (`bfbc2`, `vietnam`, or `bfbc1`).
pub fn discover_mp_levels_for_era(opfor: &Path, era: &str) -> Vec<String> {
    let mut out = std::collections::BTreeSet::new();
    let collect = |dir: &Path, prefix: &str, out: &mut std::collections::BTreeSet<String>| {
        if let Ok(rd) = fs::read_dir(dir) {
            for ent in rd.flatten() {
                let p = ent.path();
                if !p.is_dir() || !p.join("level-00.fbrb").is_file() {
                    continue;
                }
                let name = ent.file_name().to_string_lossy().to_ascii_lowercase();
                if name.starts_with(prefix) && !name.contains("common") {
                    out.insert(name);
                }
            }
        }
    };
    match era {
        "bfbc2" => {
            collect(
                &opfor.join("engine").join("Dist").join("win32").join("levels"),
                "mp_",
                &mut out,
            );
            collect(
                &opfor.join("engine").join("Package").join("levels"),
                "mp_",
                &mut out,
            );
        }
        "vietnam" => {
            collect(
                &opfor.join("modules").join("vietnam").join("levels"),
                "nam_mp_",
                &mut out,
            );
            collect(
                &opfor.join("engine").join("Package").join("levels"),
                "nam_mp_",
                &mut out,
            );
        }
        "bfbc1" => {
            collect(
                &opfor.join("modules").join("bfbc1").join("levels"),
                "mp_",
                &mut out,
            );
        }
        _ => {}
    }
    out.into_iter().collect()
}

/// `opfor-cli mp-navmeshes [--opfor <dir>] [--era bfbc2,vietnam,bfbc1|all] [--levels a,b] [--force]`
///
/// Builds infantry + native vehicle Kynapse HPD v2 navmeshes via `bfbc2.exe` (`k-navbuild`) for
/// every installed MP level of the selected eras (`NAV-SETUP1`):
/// - `bfbc2`   -> `modules/bfbc2/ai/levels/<lv>/{infantry,vehicle}/pathdata.hpd`
/// - `vietnam` -> `modules/vietnam/ai/levels/<lv>/{infantry,vehicle}/pathdata.hpd`
/// - `bfbc1`   -> `modules/bfbc1/ai/levels/<lv>/{infantry,vehicle}/pathdata.hpd` (+ SectorOffsets/HasAI)
pub fn cmd_mp_navmeshes(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let force = args.iter().any(|a| a == "--force");
    let era_arg = flag_str(args, "--era").unwrap_or_else(|| "all".to_string());
    let level_filter: Option<std::collections::BTreeSet<String>> = flag_str(args, "--levels")
        .map(|s| {
            s.split(',')
                .map(|x| x.trim().to_ascii_lowercase())
                .filter(|x| !x.is_empty())
                .collect()
        });

    let eras: Vec<&str> = if era_arg.eq_ignore_ascii_case("all") {
        vec!["bfbc2", "vietnam", "bfbc1"]
    } else {
        era_arg
            .split(',')
            .filter_map(|e| match e.trim().to_ascii_lowercase().as_str() {
                "bfbc2" => Some("bfbc2"),
                "vietnam" => Some("vietnam"),
                "bfbc1" => Some("bfbc1"),
                _ => None,
            })
            .collect()
    };

    let Some(exe) = discover_suite_exe(&opfor) else {
        println!(
            "[mp-nav] suite binary (bfbc2.exe / bc2tools.exe) not found; skipping offline MP navmesh build"
        );
        return Ok(());
    };
    let nav_root = ensure_mp_navkit_root(&opfor)?;
    let nav_root_s = nav_root.to_string_lossy().into_owned();
    let off_dir = nav_root.join("work").join("navsample_offline");
    let samp_dir = nav_root.join("work").join("navsample");

    let mut built_inf = 0usize;
    let mut built_veh = 0usize;
    let mut skipped = 0usize;
    let mut failed: Vec<String> = Vec::new();

    for era in eras {
        let levels = discover_mp_levels_for_era(&opfor, era);
        for lv in levels {
            if let Some(ref filt) = level_filter
                && !filt.contains(&lv)
            {
                continue;
            }
            let era_dir = opfor.join("modules").join(era);
            let inf_hpd = era_dir
                .join("ai")
                .join("levels")
                .join(&lv)
                .join("infantry")
                .join("pathdata.hpd");
            let veh_hpd = era_dir
                .join("ai")
                .join("levels")
                .join(&lv)
                .join("vehicle")
                .join("pathdata.hpd");

            let need_inf = force || !inf_hpd.is_file();
            let need_veh = force || !veh_hpd.is_file();
            if !need_inf && !need_veh {
                skipped += 1;
                continue;
            }

            let sample_bin = samp_dir.join(format!("{lv}_navkit.bin"));
            let mut samp_ok = !force && sample_bin.is_file();
            if !samp_ok {
                println!("[mp-nav] ({era}) Preparing & sampling {lv}...");
                let prep_ok = std::process::Command::new(&exe)
                    .args(["navkit", "prepare", &lv, "--opfor", &nav_root_s])
                    .status()
                    .is_ok_and(|s| s.success());
                samp_ok = prep_ok
                    && std::process::Command::new(&exe)
                        .args(["navkit", "sample", &lv, "--offline", "--opfor", &nav_root_s])
                        .status()
                        .is_ok_and(|s| s.success());
                if samp_ok && let Ok(rd) = fs::read_dir(&off_dir) {
                    for entry in rd.flatten() {
                        let name = entry.file_name();
                        let s = name.to_string_lossy();
                        if s.starts_with(&lv) && s.ends_with(".bin") {
                            let _ = fs::copy(entry.path(), samp_dir.join(&name));
                        }
                    }
                }
            }
            if !samp_ok {
                eprintln!("[mp-nav] ({era}) WARN: prepare/sample failed for {lv}");
                failed.push(format!("{era}/{lv}:sample"));
                continue;
            }

            if need_inf {
                println!("[mp-nav] ({era}) Building infantry navmesh for {lv}...");
                let ok = std::process::Command::new(&exe)
                    .args(["navkit", "build", &lv, "--opfor", &nav_root_s])
                    .status()
                    .is_ok_and(|s| s.success());
                let built = nav_root
                    .join("work")
                    .join("navkit")
                    .join(&lv)
                    .join("pathdata.hpd");
                if ok && built.is_file() {
                    if let Some(parent) = inf_hpd.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    fs::copy(&built, &inf_hpd)
                        .map_err(|e| format!("copy {}: {e}", inf_hpd.display()))?;
                    built_inf += 1;
                } else {
                    eprintln!("[mp-nav] ({era}) WARN: infantry build failed for {lv}");
                    failed.push(format!("{era}/{lv}:infantry"));
                }
            }

            if need_veh {
                println!("[mp-nav] ({era}) Building vehicle navmesh for {lv}...");
                let ok = std::process::Command::new(&exe)
                    .args([
                        "navvehicle",
                        "build",
                        &lv,
                        "--sectors",
                        "all",
                        "--opfor",
                        &nav_root_s,
                    ])
                    .status()
                    .is_ok_and(|s| s.success());
                let built = nav_root
                    .join("work")
                    .join("navvehicle")
                    .join(&lv)
                    .join("pathdata.hpd");
                if ok && built.is_file() {
                    if let Some(parent) = veh_hpd.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    fs::copy(&built, &veh_hpd)
                        .map_err(|e| format!("copy {}: {e}", veh_hpd.display()))?;
                    built_veh += 1;
                } else {
                    eprintln!("[mp-nav] ({era}) WARN: vehicle build failed for {lv}");
                    failed.push(format!("{era}/{lv}:vehicle"));
                }
            }

            // For BFBC1 MP levels, also wire HasAI + PathfindingTypes + SectorOffsets into level-00.fbrb.
            if era == "bfbc1" {
                let level_fbrb = era_dir.join("levels").join(&lv).join("level-00.fbrb");
                let mut layers: Vec<(&str, PathBuf)> = Vec::new();
                if inf_hpd.is_file() {
                    layers.push(("Infantry", inf_hpd.clone()));
                }
                if veh_hpd.is_file() {
                    layers.push(("Vehicle", veh_hpd.clone()));
                }
                if level_fbrb.is_file() && !layers.is_empty() {
                    let include_vehicle = layers.iter().any(|(l, _)| *l == "Vehicle");
                    let (ver, mut entries) = read_fbrb(&level_fbrb)?;
                    let lv_dbx_want = format!("levels/{lv}.dbx");
                    for e in &mut entries {
                        if e.name.eq_ignore_ascii_case(&lv_dbx_want) {
                            let xml = crate::dbxio::to_xml(&e.data)?;
                            let (updated, changed) =
                                set_level_pathfinding_types_xml(&xml, include_vehicle);
                            if changed {
                                e.data = crate::dbxio::reimport(&updated, &e.data)?;
                            }
                        }
                    }
                    for (layer, hpd_path) in &layers {
                        let hpd_bytes = fs::read(hpd_path)
                            .map_err(|e| format!("read {}: {e}", hpd_path.display()))?;
                        let (sx, sz) = compute_hpd_v2_sector_origin(&hpd_bytes)?;
                        let dbx_bytes = build_sector_offsets_dbx(&lv, layer, sx, sz);
                        let entry_name =
                            format!("Levels/{lv}/Precomputed/{layer}/SectorOffsets.dbx");
                        upsert_entry(
                            &mut entries,
                            FbrbEntry::new(entry_name, "<non-resource>", dbx_bytes),
                        );
                    }
                    write_fbrb(&level_fbrb, ver, &entries, true)?;
                }
            }

            // Reclaim per-level temporary unpacked XMLs and sample bins so multi-era MP builds
            // stay bounded in disk usage on end-user machines (avoids 80+ GB scratch growth).
            let _ = fs::remove_dir_all(nav_root.join("work").join("levels").join(&lv));
            let _ = fs::remove_dir_all(nav_root.join("work").join("navkit").join(&lv));
            let _ = fs::remove_dir_all(nav_root.join("work").join("navvehicle").join(&lv));
            for sdir in [&off_dir, &samp_dir] {
                if let Ok(rd) = fs::read_dir(sdir) {
                    for ent in rd.flatten() {
                        if ent.file_name().to_string_lossy().starts_with(&lv) {
                            let _ = fs::remove_file(ent.path());
                        }
                    }
                }
            }
        }
    }

    println!(
        "[mp-nav] Done: built {built_inf} infantry + {built_veh} vehicle HPD(s), skipped {skipped}, failed {}.",
        failed.len()
    );
    if !failed.is_empty() {
        println!("[mp-nav] Failed: {}", failed.join(", "));
    }
    Ok(())
}

/// `opfor-cli mp-bots [--opfor <dir>] [--era bfbc2,vietnam,bfbc1|all] [--bots-per-team 8] [--force]`
///
/// Authors non-destructive Stock-MP bots overlays (`BOT-SETUP1`) into `modules/stockmp/levels/<lv>/level-00.fbrb`
/// for every installed MP level that has an infantry `pathdata.hpd` navmesh.
pub fn cmd_mp_bots(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let force = args.iter().any(|a| a == "--force");
    let era_arg = flag_str(args, "--era").unwrap_or_else(|| "all".to_string());
    let bots_str = flag_str(args, "--bots-per-team").unwrap_or_else(|| "8".to_string());

    let eras: Vec<&str> = if era_arg.eq_ignore_ascii_case("all") {
        vec!["bfbc2", "vietnam"]
    } else {
        era_arg
            .split(',')
            .filter_map(|e| match e.trim().to_ascii_lowercase().as_str() {
                "bfbc2" => Some("bfbc2"),
                "vietnam" => Some("vietnam"),
                _ => None,
            })
            .collect()
    };

    let mut authored = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;

    for era in eras {
        let levels = discover_mp_levels_for_era(&opfor, era);
        for lv in levels {
            let inf_hpd = opfor
                .join("modules")
                .join(era)
                .join("ai")
                .join("levels")
                .join(&lv)
                .join("infantry")
                .join("pathdata.hpd");
            if !inf_hpd.is_file() {
                continue;
            }
            let out_bundle = opfor
                .join("modules")
                .join("stockmp")
                .join("levels")
                .join(&lv)
                .join("level-00.fbrb");
            if !force && out_bundle.is_file() {
                skipped += 1;
                continue;
            }
            let a = vec![
                "--level".into(),
                lv.clone(),
                "--opfor".into(),
                opfor.display().to_string(),
                "--bots-per-team".into(),
                bots_str.clone(),
            ];
            match cmd_author_stockmp_ai(&opfor, &a) {
                Ok(()) => authored += 1,
                Err(e) => {
                    eprintln!("[mp-bots] ({era}) WARN {lv}: {e}");
                    failed += 1;
                }
            }
        }
    }

    println!(
        "[mp-bots] Done: authored {authored}, skipped {skipped}, failed {failed} Stock-MP bot overlay(s)."
    );
    Ok(())
}

/// `opfor-cli author-stockmp-ai --level <mp_002> [--opfor <dir>] [--bots-per-team 8]`
pub fn cmd_author_stockmp_ai(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let level = flag_str(args, "--level").ok_or(
        "usage: opfor-cli author-stockmp-ai --level <mp_002> [--opfor <dir>] [--bots-per-team 8]",
    )?;
    let bots_per_team = flag_str(args, "--bots-per-team")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(8)
        .clamp(1, 32);

    let lv_lower = level.to_ascii_lowercase();
    let src_bundle = [
        opfor
            .join("modules")
            .join("vietnam")
            .join("levels")
            .join(&lv_lower)
            .join("level-00.fbrb"),
        opfor
            .join("engine")
            .join("Package")
            .join("levels")
            .join(&lv_lower)
            .join("level-00.fbrb"),
        opfor
            .join("engine")
            .join("Dist")
            .join("win32")
            .join("levels")
            .join(&lv_lower)
            .join("level-00.fbrb"),
    ]
    .into_iter()
    .find(|p| p.is_file())
    .ok_or_else(|| format!("stock level-00.fbrb not found for `{level}` under engine/"))?;

    let (ver, mut entries) = read_fbrb(&src_bundle)?;
    for item in load_grunt_chain(&opfor)? {
        upsert_entry(&mut entries, item);
    }

    let lv_dbx_want = format!("levels/{lv_lower}.dbx");
    let mut spawners_added = 0usize;
    let mut orders_added = 0usize;
    for e in &mut entries {
        if !e.name.eq_ignore_ascii_case(&lv_dbx_want) {
            continue;
        }
        let xml = crate::dbxio::to_xml(&e.data)?;
        let (patched, sp, ord) = inject_level_ai_entities_xml(&xml, &lv_lower, bots_per_team);
        e.data = crate::dbxio::reimport(&patched, &e.data)?;
        spawners_added = sp;
        orders_added = ord;
    }

    let mod_dir = opfor.join("modules").join("stockmp");
    let mod_toml = mod_dir.join("module.toml");
    if !mod_toml.is_file() {
        fs::create_dir_all(&mod_dir).map_err(|e| e.to_string())?;
        fs::write(
            &mod_toml,
            "id = \"stockmp\"\nname = \"Stock MP Bots Layer\"\nenabled = true\nera_order = 90\nmatchmaking_mod_id = \"\"\n",
        )
        .map_err(|e| e.to_string())?;
    }
    let dst_bundle: PathBuf = mod_dir.join("levels").join(&lv_lower).join("level-00.fbrb");
    write_fbrb(&dst_bundle, ver, &entries, true)?;
    println!(
        "[stockmp-ai] Authored {} (HasAI=true, +{spawners_added} AI spawners, +{orders_added} AreaOrders)",
        dst_bundle.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_default_soldier_template_on_ai_spawners() {
        let xml = "\
<partition guid=\"1\">\n\
\t<instance guid=\"2\" type=\"GameSharedResources.SoldierSpawnEntityData\">\n\
\t\t<field name=\"PlayerType\">SSAiPlayer</field>\n\
\t\t<field ref=\"objects/soldiers/templates/defaultsoldier/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee\" name=\"Template\" />\n\
\t</instance>\n\
</partition>\n";
        let (out, n) = swap_default_soldier_templates_xml(xml);
        assert_eq!(n, 1);
        assert!(out.contains(GRUNT_TEMPLATE_REF));
    }

    #[test]
    fn authors_stockmp_ai_entities_and_sets_has_ai() {
        let xml = "\
<partition guid=\"1\">\n\
\t<instance guid=\"10\" type=\"GameSharedResources.LevelData\">\n\
\t\t<field name=\"HasAI\">false</field>\n\
\t\t<array name=\"Objects\">\n\
\t\t\t<item ref=\"20\" />\n\
\t\t</array>\n\
\t</instance>\n\
\t<instance guid=\"20\" type=\"GameSharedResources.SoldierSpawnEntityData\">\n\
\t\t<field name=\"Team\">Team1</field>\n\
\t\t<complex name=\"Transform\"><field name=\"trans\">1/2/3</field></complex>\n\
\t</instance>\n\
\t<instance guid=\"21\" type=\"GameSharedResources.SoldierSpawnEntityData\">\n\
\t\t<field name=\"Team\">Team2</field>\n\
\t\t<complex name=\"Transform\"><field name=\"trans\">4/5/6</field></complex>\n\
\t</instance>\n\
\t<instance guid=\"30\" type=\"GameSharedResources.CapturePointEntityData\">\n\
\t\t<field name=\"Team\">TeamNeutral</field>\n\
\t\t<complex name=\"Transform\"><field name=\"trans\">7/8/9</field></complex>\n\
\t</instance>\n\
</partition>\n";
        let (out, sp, ord) = inject_level_ai_entities_xml(xml, "mp_002", 2);
        assert!(out.contains("<field name=\"HasAI\">true</field>"));
        assert_eq!(sp, 4);
        assert_eq!(ord, 2);
        assert!(out.contains("GameSharedResources.AreaOrderEntityData"));
        assert!(out.contains(GRUNT_TEMPLATE_REF));
    }

    #[test]
    fn computes_hpd_v2_min_sector_offsets() {
        let mut hpd = vec![0u8; 0x9C + 2 * 48];
        hpd[..12].copy_from_slice(b"Kynogon HPD\0");
        hpd[0x14..0x18].copy_from_slice(&2u32.to_le_bytes());
        // Sector 0: id=0x1, AABB x=[-300,-200] (gx=-3), y=[0,10], z=[-700,-600] (gz=-7)
        let write_sector = |buf: &mut [u8], idx: usize, id: u32, b: [f32; 6]| {
            let ep = 0x9C + idx * 48;
            buf[ep..ep + 4].copy_from_slice(&id.to_le_bytes());
            for (k, v) in b.iter().enumerate() {
                buf[ep + 4 + k * 4..ep + 8 + k * 4].copy_from_slice(&v.to_le_bytes());
            }
        };
        write_sector(&mut hpd, 0, 1, [-300.0, -200.0, 0.0, 10.0, -700.0, -600.0]);
        write_sector(&mut hpd, 1, 2, [-100.0, 0.0, 0.0, 10.0, -200.0, -100.0]);
        assert_eq!(compute_hpd_v2_sector_offsets(&hpd).unwrap(), (-3, -7));

        // Sector id=(4 << 8) | 12 at world x=[-800,-700] (gx=-8), z=[0,100] (gz=0) -> origin (-12, -12)
        let mut wake = vec![0u8; 0x9C + 48];
        wake[..12].copy_from_slice(b"Kynogon HPD\0");
        wake[0x14..0x18].copy_from_slice(&1u32.to_le_bytes());
        write_sector(&mut wake, 0, (4 << 8) | 12, [-800.0, -700.0, 0.0, 10.0, 0.0, 100.0]);
        assert_eq!(compute_hpd_v2_sector_origin(&wake).unwrap(), (-12, -12));
    }

    #[test]
    fn sets_bf1943_pathfinding_types_and_has_ai() {
        let xml = "<instance type=\"GameSharedResources.LevelData\">\n\
                   \t<field name=\"HasAI\">false</field>\n\
                   \t<array name=\"PathfindingTypes\" />\n\
                   </instance>";
        let (inf_only, changed) = set_level_pathfinding_types_xml(xml, false);
        assert!(changed);
        assert!(inf_only.contains("<field name=\"HasAI\">true</field>"));
        assert!(inf_only.contains(PATHFINDING_INFANTRY));
        assert!(!inf_only.contains(PATHFINDING_VEHICLE));

        let (both, changed2) = set_level_pathfinding_types_xml(&inf_only, true);
        assert!(changed2);
        assert!(both.contains(PATHFINDING_INFANTRY));
        assert!(both.contains(PATHFINDING_VEHICLE));
    }
}
