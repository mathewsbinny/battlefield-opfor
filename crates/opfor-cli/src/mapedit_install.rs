//! `MV0-12`: Era-aware map-editor export installer for `battlefield-opfor` (Option B VFS).
//!
//! Installs a custom level exported by `bc2-editor` (`mapexport build`, holding `stage.json`) or a
//! custom level bundle directory into `modules/<era>/levels/<lv>/` without ever touching stock
//! `engine/` or overwriting stock levels. Every era's level bundle conventions (`BFBC2`, `Vietnam`,
//! `BF1943`, `BFBC1`) are respected and fully customizable:
//! - Core bundles: `level-00.fbrb` (required), plus optional `terrain-00.fbrb`, `ingame-00.fbrb`,
//!   `loader-00.fbrb`, `startup-00.fbrb`
//! - Custom audio/VO: `vo/*.fbrb` (e.g. `vo/en-00.fbrb`), `streaming_sounds-00.fbrb`
//! - Custom UI/minimap/extras: `ui/*.fbrb` and any additional `.fbrb`/`.res` files in the level tree
//! - Custom NavKit/Kynapse AI pathdata: `ai/levels/<lv>/{infantry,vehicle,naval,air}/pathdata.hpd`
//! - Kept stage snapshot (`opfor-mapedit-stage/`) + SHA-256 install record (`opfor-mapedit-installed.json`)
//!   matching `bc2_install::mapedit::{RECORD, KEPT, MAPS_MARK}` for safe, byte-exact uninstall.
//! - Era-native `config/maps.ini` registration and `cache/package.mft` + `cache/package-<era>.mft` sync.

#![deny(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use opfor_vfs::ModeId;

use crate::bfbc1::flag_val;

/// Install record filename inside `modules/<era>/levels/<lv>/` (matches `bc2_install::mapedit::RECORD`).
pub const RECORD_FILE: &str = "opfor-mapedit-installed.json";
/// Kept stage copy directory beside the record (matches `bc2_install::mapedit::KEPT`).
pub const KEPT_DIR: &str = "opfor-mapedit-stage";
/// Marker line in `config/maps.ini` before custom exported level sections (matches `bc2_install::mapedit::MAPS_MARK`).
pub const MAPS_MARK: &str =
    "; --- Map editor: exported levels (mapedit_install.py writes this part; --revert takes it out) ---";

/// Per-era bundle, registration, and gameplay conventions in OPFOR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EraConvention {
    pub mode: ModeId,
    pub slug: &'static str,
    pub matchmaking_mod_id: &'static str,
    pub default_gamemode: &'static str,
    pub default_max_players: u32,
    pub common_bundle: &'static str,
    pub default_game_tips: &'static str,
    pub supports_vo_bundle: bool,
    pub supports_loader_bundle: bool,
}

impl EraConvention {
    #[must_use]
    pub const fn for_mode(mode: ModeId) -> Self {
        match mode {
            ModeId::Bfbc2 => Self {
                mode,
                slug: "bfbc2",
                matchmaking_mod_id: "BC2",
                default_gamemode: "CONQUEST",
                default_max_players: 32,
                common_bundle: "levels/mp_common",
                default_game_tips: "Menu/GameTips/GameTips",
                supports_vo_bundle: true,
                supports_loader_bundle: true,
            },
            ModeId::Vietnam => Self {
                mode,
                slug: "vietnam",
                matchmaking_mod_id: "NAM",
                default_gamemode: "CONQUEST",
                default_max_players: 32,
                common_bundle: "levels/nam_mp_common",
                default_game_tips: "Menu/GameTips/nam_GameTips",
                supports_vo_bundle: true,
                supports_loader_bundle: true,
            },
            ModeId::Bf1943 => Self {
                mode,
                slug: "bf1943",
                matchmaking_mod_id: "PACIFIC",
                default_gamemode: "CONQUEST",
                default_max_players: 24,
                common_bundle: "levels/ww2_common",
                default_game_tips: "Menu/GameTips/pacific_GameTips",
                supports_vo_bundle: true,
                supports_loader_bundle: true,
            },
            ModeId::Bfbc1 => Self {
                mode,
                slug: "bfbc1",
                matchmaking_mod_id: "BC1",
                default_gamemode: "GOLD_RUSH",
                default_max_players: 24,
                common_bundle: "levels/mp_common",
                default_game_tips: "Menu/GameTips/bc1_GameTips",
                supports_vo_bundle: true,
                supports_loader_bundle: true,
            },
        }
    }

    #[must_use]
    pub fn parse_era(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bfbc2" | "bc2" | "stock" => Some(Self::for_mode(ModeId::Bfbc2)),
            "vietnam" | "nam" => Some(Self::for_mode(ModeId::Vietnam)),
            "bf1943" | "1943" | "pacific" | "ww2" => Some(Self::for_mode(ModeId::Bf1943)),
            "bfbc1" | "bc1" => Some(Self::for_mode(ModeId::Bfbc1)),
            _ => None,
        }
    }

    /// Infer an era from level id prefix when `--era` and `stage.json` omit it.
    #[must_use]
    pub fn infer_from_level_id(level_id: &str) -> Self {
        let low = level_id.to_ascii_lowercase();
        if low.starts_with("nam_") {
            Self::for_mode(ModeId::Vietnam)
        } else if low.starts_with("ww2_") || low.starts_with("pac_") || low.starts_with("1943_") {
            Self::for_mode(ModeId::Bf1943)
        } else if low.starts_with("bc1_") {
            Self::for_mode(ModeId::Bfbc1)
        } else {
            Self::for_mode(ModeId::Bfbc2)
        }
    }
}

/// Customizable metadata for installing a map export into an OPFOR era.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapInstallSpec {
    pub level_id: String,
    pub display_name: String,
    pub era: EraConvention,
    pub gamemode: String,
    pub max_players: u32,
    pub description: String,
    pub game_tips: String,
    pub loading_music: String,
    pub bots: Option<u32>,
}

/// Summary of an installed custom map export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledMapReport {
    pub level_id: String,
    pub era_slug: String,
    pub dest_dir: PathBuf,
    pub bundles_installed: Vec<String>,
    pub navmeshes_installed: Vec<String>,
}

/// Lightweight JSON string extractor for `stage.json` fields (zero extra dependencies).
fn json_string_field(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let pos = text.find(&needle)?;
    let rest = &text[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(esc) = chars.next() {
                    out.push(esc);
                }
            }
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

fn json_u32_field(text: &str, key: &str) -> Option<u32> {
    let needle = format!("\"{key}\"");
    let pos = text.find(&needle)?;
    let rest = &text[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn sha256_hex(bytes: &[u8]) -> String {
    crate::engine_stage::sha256_hex(bytes)
}

fn copy_tree_files(
    src_root: &Path,
    cur: &Path,
    dst_root: &Path,
    hashes: &mut BTreeMap<String, String>,
    installed: &mut Vec<String>,
) -> Result<(), String> {
    if !cur.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(cur).map_err(|e| format!("read_dir {}: {e}", cur.display()))? {
        let entry = entry.map_err(|e| format!("dir entry: {e}"))?;
        let p = entry.path();
        if p.is_dir() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            // Skip internal stage metadata and navmesh folders (handled separately)
            if name == KEPT_DIR || name == "ai" {
                continue;
            }
            copy_tree_files(src_root, &p, dst_root, hashes, installed)?;
        } else if p.is_file() {
            let rel = p.strip_prefix(src_root).map_err(|e| format!("strip_prefix: {e}"))?;
            let rel_s = rel.to_string_lossy().replace('\\', "/");
            let low = rel_s.to_ascii_lowercase();
            if !(low.ends_with(".fbrb") || low.ends_with(".res") || low.ends_with(".dbx")) {
                continue;
            }
            let dest = dst_root.join(rel);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
            }
            let bytes = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
            let h = sha256_hex(&bytes);
            fs::write(&dest, &bytes).map_err(|e| format!("write {}: {e}", dest.display()))?;
            hashes.insert(rel_s.clone(), h);
            installed.push(rel_s);
        }
    }
    Ok(())
}

/// Resolve the level bundle root inside a stage directory:
/// accepts either `<stage>/level-00.fbrb` directly, `<stage>/levels/<lv>/level-00.fbrb`,
/// or `<stage>/Package/levels/<lv>/level-00.fbrb`.
fn locate_stage_level_dir(stage_dir: &Path, level_id: &str) -> Result<PathBuf, String> {
    if stage_dir.join("level-00.fbrb").is_file() {
        return Ok(stage_dir.to_path_buf());
    }
    for cand in [
        stage_dir.join("levels").join(level_id),
        stage_dir.join("Package").join("levels").join(level_id),
    ] {
        if cand.join("level-00.fbrb").is_file() {
            return Ok(cand);
        }
    }
    Err(format!(
        "stage {} does not contain level-00.fbrb (checked root, levels/{level_id}, Package/levels/{level_id})",
        stage_dir.display()
    ))
}

/// Install a map export stage into `modules/<era>/levels/<lv>/` with full era-native customization.
pub fn install_map_export(
    opfor_root: &Path,
    stage_dir: &Path,
    spec: &MapInstallSpec,
    force: bool,
) -> Result<InstalledMapReport, String> {
    if spec.level_id.is_empty()
        || !spec
            .level_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(format!("invalid level id `{}`", spec.level_id));
    }

    let src_level_dir = locate_stage_level_dir(stage_dir, &spec.level_id)?;
    let mod_dir = opfor_root.join("modules").join(spec.era.slug);
    let dest_dir = mod_dir.join("levels").join(&spec.level_id);

    // Safety invariant (matches bc2_install::mapedit): NEVER overwrite a stock/non-mapedit level!
    if dest_dir.exists() && !dest_dir.join(RECORD_FILE).is_file() && !force {
        return Err(format!(
            "refusing to overwrite existing non-mapedit level at {} (missing {RECORD_FILE}; pass --force only if intentional)",
            dest_dir.display()
        ));
    }

    fs::create_dir_all(&dest_dir).map_err(|e| format!("mkdir {}: {e}", dest_dir.display()))?;

    // 1. Copy every customizable bundle in the level tree (level/terrain/ingame/loader/startup/vo/ui/etc.)
    let mut hashes = BTreeMap::new();
    let mut bundles_installed = Vec::new();
    copy_tree_files(
        &src_level_dir,
        &src_level_dir,
        &dest_dir,
        &mut hashes,
        &mut bundles_installed,
    )?;
    if !hashes.contains_key("level-00.fbrb") {
        return Err(format!("no level-00.fbrb found in {}", src_level_dir.display()));
    }

    // 2. Keep stage snapshot for idempotent rebuilds / reverts (AU4-DS-12)
    let kept_dir = dest_dir.join(KEPT_DIR);
    fs::create_dir_all(&kept_dir).map_err(|e| format!("mkdir {}: {e}", kept_dir.display()))?;
    for meta_file in ["stage.json", "description.dbx", "minimap.dds", "loadscreen.dds"] {
        let src = stage_dir.join(meta_file);
        if src.is_file() {
            let _ = fs::copy(&src, kept_dir.join(meta_file));
        }
    }

    // 3. Install any NavKit / Kynapse pathdata domains (infantry, vehicle, naval, air) into modules/<era>/ai/levels/<lv>/
    let mut navmeshes_installed = Vec::new();
    let ai_dest_base = mod_dir.join("ai").join("levels").join(&spec.level_id);
    for domain in ["infantry", "vehicle", "naval", "air"] {
        let candidates = [
            stage_dir
                .join("ai")
                .join("levels")
                .join(&spec.level_id)
                .join(domain)
                .join("pathdata.hpd"),
            stage_dir.join("ai").join(domain).join("pathdata.hpd"),
            stage_dir.join(domain).join("pathdata.hpd"),
        ];
        if let Some(src_hpd) = candidates.into_iter().find(|p| p.is_file()) {
            let dst_hpd = ai_dest_base.join(domain).join("pathdata.hpd");
            if let Some(parent) = dst_hpd.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
            }
            let bytes = fs::read(&src_hpd).map_err(|e| format!("read {}: {e}", src_hpd.display()))?;
            hashes.insert(format!("ai/{domain}/pathdata.hpd"), sha256_hex(&bytes));
            fs::write(&dst_hpd, &bytes).map_err(|e| format!("write {}: {e}", dst_hpd.display()))?;
            navmeshes_installed.push(domain.to_string());
        }
    }

    // 4. Write opfor-mapedit-installed.json record with SHA-256 checksums
    let mut rec = String::from("{\n");
    rec.push_str(&format!("  \"level_id\": \"{}\",\n", spec.level_id));
    rec.push_str(&format!(
        "  \"display_name\": \"{}\",\n",
        spec.display_name.replace('"', "\\\"")
    ));
    rec.push_str(&format!("  \"era\": \"{}\",\n", spec.era.slug));
    rec.push_str(&format!(
        "  \"matchmaking_mod_id\": \"{}\",\n",
        spec.era.matchmaking_mod_id
    ));
    rec.push_str(&format!("  \"gamemode\": \"{}\",\n", spec.gamemode));
    rec.push_str(&format!("  \"max_players\": {},\n", spec.max_players));
    rec.push_str("  \"files\": {\n");
    for (idx, (k, v)) in hashes.iter().enumerate() {
        let comma = if idx + 1 < hashes.len() { "," } else { "" };
        rec.push_str(&format!("    \"{k}\": \"{v}\"{comma}\n"));
    }
    rec.push_str("  }\n}\n");
    fs::write(dest_dir.join(RECORD_FILE), rec).map_err(|e| format!("write {RECORD_FILE}: {e}"))?;

    // 5. Ensure era manifest exists so VfsRouter & sync-cache discover the module
    if !mod_dir.join("manifest.toml").is_file() {
        let _ = crate::setup_bootstrap::write_mode_manifest(opfor_root, spec.era.mode, true)?;
    }

    // 6. Update config/maps.ini section under MAPS_MARK
    upsert_maps_ini_entry(&opfor_root.join("config").join("maps.ini"), spec)?;

    // 7. Refresh merged cache/package.mft + per-era cache/package-<era>.mft if stock engine is staged
    if opfor_root
        .join("engine")
        .join("Dist")
        .join("win32")
        .join("package.mft")
        .is_file()
    {
        crate::cmd_sync_cache(opfor_root)?;
    }

    Ok(InstalledMapReport {
        level_id: spec.level_id.clone(),
        era_slug: spec.era.slug.to_string(),
        dest_dir,
        bundles_installed,
        navmeshes_installed,
    })
}

/// Remove a previously installed map export (refuses if not a mapedit install).
pub fn uninstall_map_export(opfor_root: &Path, era: EraConvention, level_id: &str) -> Result<(), String> {
    let mod_dir = opfor_root.join("modules").join(era.slug);
    let dest_dir = mod_dir.join("levels").join(level_id);
    if !dest_dir.join(RECORD_FILE).is_file() {
        return Err(format!(
            "{} is not a mapedit-installed level (missing {RECORD_FILE})",
            dest_dir.display()
        ));
    }
    fs::remove_dir_all(&dest_dir).map_err(|e| format!("remove {}: {e}", dest_dir.display()))?;
    let ai_dir = mod_dir.join("ai").join("levels").join(level_id);
    if ai_dir.is_dir() {
        let _ = fs::remove_dir_all(&ai_dir);
    }
    remove_maps_ini_entry(&opfor_root.join("config").join("maps.ini"), level_id)?;
    if opfor_root
        .join("engine")
        .join("Dist")
        .join("win32")
        .join("package.mft")
        .is_file()
    {
        crate::cmd_sync_cache(opfor_root)?;
    }
    Ok(())
}

/// List all mapedit-installed custom levels across all eras (or one era).
#[must_use]
pub fn list_installed_maps(opfor_root: &Path, filter_era: Option<EraConvention>) -> Vec<(String, String, PathBuf)> {
    let eras: Vec<EraConvention> = match filter_era {
        Some(e) => vec![e],
        None => vec![
            EraConvention::for_mode(ModeId::Bfbc2),
            EraConvention::for_mode(ModeId::Vietnam),
            EraConvention::for_mode(ModeId::Bf1943),
            EraConvention::for_mode(ModeId::Bfbc1),
        ],
    };
    let mut out = Vec::new();
    for era in eras {
        let levels_dir = opfor_root.join("modules").join(era.slug).join("levels");
        let Ok(rd) = fs::read_dir(&levels_dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join(RECORD_FILE).is_file() {
                let lv = entry.file_name().to_string_lossy().into_owned();
                out.push((era.slug.to_string(), lv, p));
            }
        }
    }
    out.sort();
    out
}

fn format_maps_ini_section(spec: &MapInstallSpec) -> String {
    let mut s = String::new();
    s.push_str(&format!("[Levels/{}]\n", spec.level_id));
    s.push_str(&format!("name={}\n", spec.display_name));
    s.push_str(&format!("mode={}\n", spec.gamemode));
    s.push_str(&format!("era={}\n", spec.era.slug));
    s.push_str(&format!("mod={}\n", spec.era.matchmaking_mod_id));
    s.push_str(&format!("max_players={}\n", spec.max_players));
    if !spec.description.is_empty() {
        s.push_str(&format!("description={}\n", spec.description));
    }
    if !spec.game_tips.is_empty() {
        s.push_str(&format!("game_tips={}\n", spec.game_tips));
    }
    if !spec.loading_music.is_empty() {
        s.push_str(&format!("loading_music={}\n", spec.loading_music));
    }
    if let Some(bots) = spec.bots {
        s.push_str(&format!("bots={bots}\n"));
    }
    s
}

/// Insert or replace `[Levels/<level_id>]` under `MAPS_MARK` in `config/maps.ini`.
pub fn upsert_maps_ini_entry(maps_ini: &Path, spec: &MapInstallSpec) -> Result<(), String> {
    if let Some(parent) = maps_ini.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let existing = fs::read_to_string(maps_ini).unwrap_or_default();
    let cleaned = strip_maps_ini_section(&existing, &spec.level_id);
    let mut out = cleaned.trim_end().to_string();
    if !out.contains(MAPS_MARK) {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(MAPS_MARK);
        out.push('\n');
    } else {
        out.push_str("\n\n");
    }
    out.push_str(&format_maps_ini_section(spec));
    fs::write(maps_ini, out).map_err(|e| format!("write {}: {e}", maps_ini.display()))
}

/// Remove `[Levels/<level_id>]` from `config/maps.ini`.
pub fn remove_maps_ini_entry(maps_ini: &Path, level_id: &str) -> Result<(), String> {
    if !maps_ini.is_file() {
        return Ok(());
    }
    let existing = fs::read_to_string(maps_ini).unwrap_or_default();
    let cleaned = strip_maps_ini_section(&existing, level_id);
    fs::write(maps_ini, cleaned).map_err(|e| format!("write {}: {e}", maps_ini.display()))
}

fn strip_maps_ini_section(text: &str, level_id: &str) -> String {
    let target_hdr = format!("[levels/{}]", level_id.to_ascii_lowercase());
    let mut out = Vec::new();
    let mut skipping = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            skipping = trimmed.to_ascii_lowercase() == target_hdr;
        }
        if !skipping {
            out.push(line);
        }
    }
    let mut joined = out.join("\n");
    if !joined.is_empty() && !joined.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

/// Build a [`MapInstallSpec`] from `stage.json` + CLI overrides (`--era`, `--level`, `--name`,
/// `--mode`, `--max-players`, `--description`, `--game-tips`, `--loading-music`, `--bots`).
pub fn build_spec_from_stage(stage_dir: &Path, args: &[String]) -> Result<MapInstallSpec, String> {
    let stage_txt = fs::read_to_string(stage_dir.join("stage.json")).unwrap_or_default();
    let level_id = flag_val(args, "--level")
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| json_string_field(&stage_txt, "level_id"))
        .or_else(|| json_string_field(&stage_txt, "level"))
        .or_else(|| stage_dir.file_name().map(|n| n.to_string_lossy().into_owned()))
        .ok_or("could not determine level id (pass --level <id> or include stage.json)")?;

    let era = flag_val(args, "--era")
        .and_then(|p| EraConvention::parse_era(&p.to_string_lossy()))
        .or_else(|| {
            json_string_field(&stage_txt, "era")
                .or_else(|| json_string_field(&stage_txt, "mod"))
                .and_then(|s| EraConvention::parse_era(&s))
        })
        .unwrap_or_else(|| EraConvention::infer_from_level_id(&level_id));

    let display_name = flag_val(args, "--name")
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| json_string_field(&stage_txt, "display_name"))
        .or_else(|| json_string_field(&stage_txt, "name"))
        .unwrap_or_else(|| level_id.clone());

    let gamemode = flag_val(args, "--mode")
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| json_string_field(&stage_txt, "gamemode"))
        .or_else(|| json_string_field(&stage_txt, "mode"))
        .unwrap_or_else(|| era.default_gamemode.to_string());

    let max_players = flag_val(args, "--max-players")
        .and_then(|p| p.to_string_lossy().parse().ok())
        .or_else(|| json_u32_field(&stage_txt, "max_players"))
        .unwrap_or(era.default_max_players);

    let description = flag_val(args, "--description")
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| json_string_field(&stage_txt, "description"))
        .unwrap_or_default();

    let game_tips = flag_val(args, "--game-tips")
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| json_string_field(&stage_txt, "game_tips"))
        .unwrap_or_else(|| era.default_game_tips.to_string());

    let loading_music = flag_val(args, "--loading-music")
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| json_string_field(&stage_txt, "loading_music"))
        .unwrap_or_default();

    let bots = flag_val(args, "--bots")
        .and_then(|p| p.to_string_lossy().parse().ok())
        .or_else(|| json_u32_field(&stage_txt, "bots"));

    Ok(MapInstallSpec {
        level_id,
        display_name,
        era,
        gamemode,
        max_players,
        description,
        game_tips,
        loading_music,
        bots,
    })
}

/// CLI: `opfor-cli mapedit-install --stage <dir> [--opfor <dir>] [--era bfbc2|vietnam|bf1943|bfbc1] [--level <id>] [--name <title>] [--mode <mode>] [--max-players <n>] [--game-tips <path>] [--loading-music <path>] [--bots <n>] [--force]`
pub fn cmd_mapedit_install(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let stage = flag_val(args, "--stage").ok_or(
        "usage: opfor-cli mapedit-install --stage <dir> [--era bfbc2|vietnam|bf1943|bfbc1] [--level <id>] [--name <title>] [--mode <mode>] [--force]",
    )?;
    let force = args.iter().any(|a| a == "--force");
    let spec = build_spec_from_stage(&stage, args)?;
    let rep = install_map_export(&opfor, &stage, &spec, force)?;
    println!(
        "[mapedit-install] installed '{}' into era '{}' ({}): {} bundle(s), {} navmesh domain(s) [{}]",
        rep.level_id,
        rep.era_slug,
        rep.dest_dir.display(),
        rep.bundles_installed.len(),
        rep.navmeshes_installed.len(),
        rep.navmeshes_installed.join(", ")
    );
    Ok(())
}

/// CLI: `opfor-cli mapedit-uninstall --level <id> --era <bfbc2|vietnam|bf1943|bfbc1> [--opfor <dir>]`
pub fn cmd_mapedit_uninstall(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let level = flag_val(args, "--level")
        .map(|p| p.to_string_lossy().into_owned())
        .ok_or("usage: opfor-cli mapedit-uninstall --level <id> --era <bfbc2|vietnam|bf1943|bfbc1>")?;
    let era = flag_val(args, "--era")
        .and_then(|p| EraConvention::parse_era(&p.to_string_lossy()))
        .unwrap_or_else(|| EraConvention::infer_from_level_id(&level));
    uninstall_map_export(&opfor, era, &level)?;
    println!("[mapedit-uninstall] removed '{}' from era '{}'", level, era.slug);
    Ok(())
}

/// CLI: `opfor-cli mapedit-list [--opfor <dir>] [--era <bfbc2|vietnam|bf1943|bfbc1>]`
pub fn cmd_mapedit_list(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let era = flag_val(args, "--era").and_then(|p| EraConvention::parse_era(&p.to_string_lossy()));
    let list = list_installed_maps(&opfor, era);
    if list.is_empty() {
        println!("[mapedit-list] no custom map exports installed.");
    } else {
        for (e, lv, p) in list {
            println!("  [{e}] {lv}  ({})", p.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("bfo_mapedit_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn mv0_12_era_conventions_cover_all_four_eras() {
        assert_eq!(EraConvention::parse_era("bfbc2").unwrap().matchmaking_mod_id, "BC2");
        assert_eq!(EraConvention::parse_era("vietnam").unwrap().matchmaking_mod_id, "NAM");
        assert_eq!(
            EraConvention::parse_era("bf1943").unwrap().matchmaking_mod_id,
            "PACIFIC"
        );
        assert_eq!(EraConvention::parse_era("bfbc1").unwrap().matchmaking_mod_id, "BC1");
        assert_eq!(EraConvention::infer_from_level_id("nam_custom_01").slug, "vietnam");
        assert_eq!(EraConvention::infer_from_level_id("ww2_midway").slug, "bf1943");
        assert_eq!(EraConvention::infer_from_level_id("bc1_valley").slug, "bfbc1");
        assert_eq!(EraConvention::infer_from_level_id("mp_custom_01").slug, "bfbc2");
    }

    #[test]
    fn mv0_12_install_customizable_bundles_navmeshes_and_clean_uninstall() {
        let opfor = tmp_dir("install");
        let stage = tmp_dir("stage");

        // Build a fully customized BF1943 stage with terrain, ingame, loader, VO, UI, and 4 navmesh domains
        fs::write(
            stage.join("stage.json"),
            r#"{"level_id":"ww2_midway","display_name":"Midway Atoll","era":"bf1943","gamemode":"AIRSUPERIORITY","max_players":24,"bots":16}"#,
        )
        .unwrap();
        fs::write(stage.join("level-00.fbrb"), b"LVL").unwrap();
        fs::write(stage.join("terrain-00.fbrb"), b"TER").unwrap();
        fs::write(stage.join("ingame-00.fbrb"), b"ING").unwrap();
        fs::write(stage.join("loader-00.fbrb"), b"LDR").unwrap();
        fs::create_dir_all(stage.join("vo")).unwrap();
        fs::write(stage.join("vo/en-00.fbrb"), b"VO_EN").unwrap();
        fs::create_dir_all(stage.join("ui")).unwrap();
        fs::write(stage.join("ui/minimap-00.fbrb"), b"UI_MAP").unwrap();
        for dom in ["infantry", "vehicle", "naval", "air"] {
            fs::create_dir_all(stage.join("ai").join(dom)).unwrap();
            fs::write(stage.join("ai").join(dom).join("pathdata.hpd"), b"HPD").unwrap();
        }

        let spec = build_spec_from_stage(&stage, &[]).unwrap();
        assert_eq!(spec.era.slug, "bf1943");
        assert_eq!(spec.gamemode, "AIRSUPERIORITY");
        assert_eq!(spec.bots, Some(16));

        let rep = install_map_export(&opfor, &stage, &spec, false).unwrap();
        assert_eq!(rep.bundles_installed.len(), 6);
        assert_eq!(rep.navmeshes_installed, vec!["infantry", "vehicle", "naval", "air"]);
        assert!(opfor.join("modules/bf1943/levels/ww2_midway/vo/en-00.fbrb").is_file());
        assert!(
            opfor
                .join("modules/bf1943/levels/ww2_midway/ui/minimap-00.fbrb")
                .is_file()
        );
        assert!(
            opfor
                .join("modules/bf1943/ai/levels/ww2_midway/naval/pathdata.hpd")
                .is_file()
        );
        assert!(
            opfor
                .join("modules/bf1943/levels/ww2_midway")
                .join(RECORD_FILE)
                .is_file()
        );

        let maps_txt = fs::read_to_string(opfor.join("config/maps.ini")).unwrap();
        assert!(maps_txt.contains("[Levels/ww2_midway]"));
        assert!(maps_txt.contains("mod=PACIFIC"));
        assert!(maps_txt.contains("bots=16"));

        assert_eq!(list_installed_maps(&opfor, None).len(), 1);

        // Clean uninstall removes bundles, navmeshes, and maps.ini section
        uninstall_map_export(&opfor, spec.era, "ww2_midway").unwrap();
        assert!(!opfor.join("modules/bf1943/levels/ww2_midway").exists());
        assert!(!opfor.join("modules/bf1943/ai/levels/ww2_midway").exists());
        let maps_after = fs::read_to_string(opfor.join("config/maps.ini")).unwrap();
        assert!(!maps_after.contains("[Levels/ww2_midway]"));

        let _ = fs::remove_dir_all(&opfor);
        let _ = fs::remove_dir_all(&stage);
    }

    #[test]
    fn mv0_12_refuses_to_overwrite_stock_non_mapedit_level() {
        let opfor = tmp_dir("protect");
        let stage = tmp_dir("stage_protect");
        fs::write(stage.join("level-00.fbrb"), b"LVL").unwrap();
        let stock_dir = opfor.join("modules/bfbc1/levels/mp_oasis");
        fs::create_dir_all(&stock_dir).unwrap();
        fs::write(stock_dir.join("level-00.fbrb"), b"STOCK").unwrap();

        let spec = MapInstallSpec {
            level_id: "mp_oasis".into(),
            display_name: "Oasis".into(),
            era: EraConvention::for_mode(ModeId::Bfbc1),
            gamemode: "GOLD_RUSH".into(),
            max_players: 24,
            description: String::new(),
            game_tips: "Menu/GameTips/bc1_GameTips".into(),
            loading_music: String::new(),
            bots: None,
        };
        let err = install_map_export(&opfor, &stage, &spec, false).unwrap_err();
        assert!(err.contains("refusing to overwrite"));

        let _ = fs::remove_dir_all(&opfor);
        let _ = fs::remove_dir_all(&stage);
    }
}
