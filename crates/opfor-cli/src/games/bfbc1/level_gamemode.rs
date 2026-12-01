//! The ported BFBC1 levels' `LevelData.LevelDescription.GameMode` (fix5 D2).
//!
//! BFBC2 reads the current level's game mode through 0x920750: once a level runs, its LevelData's
//! `LevelDescription`, before that the `<level>_description` asset's (spec MENU-LOAD-2, GMD-READ-1). The loading
//! screen's root slot 0x74EA90 then reads `GameMode` (+0x20) and its `LoaderName` (+0x30), and the HUD's root slot
//! 0x74D860 its `HudRootName`. BFBC1's LevelDescription has no `GameMode` field at all, so the upgraded LevelData of
//! every ported BFBC1 level carried a null one and the load crashed at 0x74EAB3.
//!
//! The converter now gives the LevelData's description the `GameMode` of the level's registered description (the
//! `<level>_description` partition `register-level` writes, which the menus' catalogue already reads), so both
//! routes of 0x920750 name the same mode. Nothing else in the description is changed.

use std::path::Path;

use x360_frostbite::dbx::edit::{EditDbx, NodeId};

use crate::bfbc1::{read_fbrb, write_fbrb};

/// A partition read as frostbite-core's editable tree (every byte kept that no edit touches).
fn parse(data: &[u8], what: &str) -> Result<EditDbx, String> {
    EditDbx::parse(data).map_err(|e| format!("{what} dbx: {e}"))
}

/// A `GameMode` reference that names a mode (not absent, not `null`).
fn has_game_mode(d: &EditDbx, desc: NodeId) -> bool {
    d.child(desc, b"GameMode")
        .and_then(|g| d.attr(g, b"ref"))
        .is_some_and(|r| !r.is_empty() && !r.eq_ignore_ascii_case(b"null"))
}

/// The `GameMode` field of a registered `<level>_description` partition, with the partition that holds it (the
/// field is copied from there as it is).
pub struct GameModeField {
    file: EditDbx,
    node: NodeId,
}

impl GameModeField {
    /// The mode's reference (`gamemodes/<mode>/<guid>`).
    pub fn reference(&self) -> String {
        String::from_utf8_lossy(self.file.attr(self.node, b"ref").unwrap_or_default()).into_owned()
    }
}

/// The `GameMode` element of a registered `<level>_description` partition
/// (`LevelDescriptionAsset` -> `Description` -> `GameMode`).
pub fn registered_game_mode(desc_dbx: &[u8]) -> Result<GameModeField, String> {
    let d = parse(desc_dbx, "description")?;
    for inst in d.instances() {
        if let Some(desc) = d.child(inst, b"Description")
            && has_game_mode(&d, desc)
            && let Some(node) = d.child(desc, b"GameMode")
        {
            return Ok(GameModeField { file: d, node });
        }
    }
    Err("the registered description names no GameMode".into())
}

/// Every `LevelDescription` complex in the partition's instances (the LevelData's one).
fn level_descriptions(d: &EditDbx) -> Vec<NodeId> {
    d.instances()
        .into_iter()
        .flat_map(|inst| d.children(inst).unwrap_or_default().to_vec())
        .filter(|&c| d.attr(c, b"name") == Some(&b"LevelDescription"[..]))
        .collect()
}

/// The LevelData partition with `GameMode` set in its `LevelDescription`: `Ok(None)` when it names one already.
/// The registered field is copied in as it is (its kind and attributes, strings appended to the table); every
/// other byte of the partition is kept.
pub fn set_level_game_mode(
    level_dbx: &[u8],
    game_mode: &GameModeField,
) -> Result<Option<Vec<u8>>, String> {
    let mut d = parse(level_dbx, "level")?;
    let descs = level_descriptions(&d);
    if descs.is_empty() {
        return Err("no LevelData.LevelDescription in the level partition".into());
    }
    let mut changed = false;
    for desc in descs {
        if has_game_mode(&d, desc) {
            continue;
        }
        let kept: Vec<NodeId> = d
            .children(desc)
            .unwrap_or_default()
            .iter()
            .copied()
            .filter(|&c| d.attr(c, b"name") != Some(&b"GameMode"[..]))
            .collect();
        let g = d.copy_from(&game_mode.file, game_mode.node);
        let kids = d
            .children_mut(desc)
            .map_err(|e| format!("level dbx: {e}"))?;
        *kids = kept;
        kids.push(g);
        changed = true;
    }
    if !changed {
        return Ok(None);
    }
    d.write().map(Some).map_err(|e| format!("level dbx: {e}"))
}

/// Does the LevelData partition's `LevelDescription` name a game mode?
pub fn level_has_game_mode(level_dbx: &[u8]) -> Result<bool, String> {
    let d = parse(level_dbx, "level")?;
    let descs = level_descriptions(&d);
    Ok(!descs.is_empty() && descs.iter().all(|&e| has_game_mode(&d, e)))
}

/// Set `GameMode` in the LevelData entry (`levels/<lv>.dbx`) of a level bundle's entries from its registered
/// description bytes; returns whether the entry changed.
pub(crate) fn fix_entries(
    lv: &str,
    entries: &mut [crate::bfbc1::FbrbEntry],
    registered_desc: &[u8],
) -> Result<bool, String> {
    let level_key = format!("levels/{lv}.dbx");
    let gm = registered_game_mode(registered_desc)?;
    let Some(e) = entries
        .iter_mut()
        .find(|e| e.name.eq_ignore_ascii_case(&level_key))
    else {
        return Err(format!("{level_key} not in the level bundle"));
    };
    match set_level_game_mode(&e.data, &gm)? {
        Some(bytes) => {
            e.data = bytes;
            Ok(true)
        }
        None => Ok(false),
    }
}

/// `opfor-cli bfbc1-level-gamemode [--check] [--opfor <dir>]`: every installed BFBC1 level's LevelData gets its
/// registered description's GameMode (an install ported before fix5 is repaired in place). `--check` writes
/// nothing: it reports, per level, whether GameMode is set now and whether the fix sets it.
pub fn cmd_bfbc1_level_gamemode(default_root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let opfor = crate::bfbc1::flag_val(args, "--opfor")
        .map_or_else(|| default_root.to_path_buf(), std::path::PathBuf::from);
    let levels_dir = opfor.join("modules").join("bfbc1").join("levels");
    let startup = opfor.join("cache").join("startup-00.fbrb");
    let startup_entries = if startup.is_file() {
        Some(read_fbrb(&startup)?.1)
    } else {
        None
    };
    let mut names: Vec<String> = std::fs::read_dir(&levels_dir)
        .map_err(|e| format!("{}: {e}", levels_dir.display()))?
        .flatten()
        .filter(|e| e.path().join("level-00.fbrb").is_file())
        .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
        .collect();
    names.sort();
    let (mut ok, mut fixed, mut failed) = (0usize, 0usize, 0usize);
    for lv in &names {
        let path = levels_dir.join(lv).join("level-00.fbrb");
        let (ver, mut entries) = read_fbrb(&path)?;
        let desc_key = format!("levels/{lv}_description.dbx");
        // the registered description is startup's (the one the menus' catalogue reads); the level bundle's copy is
        // the fallback
        let desc = startup_entries
            .as_ref()
            .and_then(|s| {
                s.iter()
                    .find(|e| e.name.eq_ignore_ascii_case(&desc_key))
                    .map(|e| e.data.clone())
            })
            .or_else(|| {
                entries
                    .iter()
                    .find(|e| e.name.eq_ignore_ascii_case(&desc_key))
                    .map(|e| e.data.clone())
            });
        let level_key = format!("levels/{lv}.dbx");
        let before = entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(&level_key))
            .map(|e| level_has_game_mode(&e.data))
            .transpose()?
            .unwrap_or(false);
        let Some(desc) = desc else {
            println!("{lv}: no registered description ({desc_key}) - FAIL");
            failed += 1;
            continue;
        };
        let gm = registered_game_mode(&desc)?;
        let gm_ref = gm.reference();
        let changed = fix_entries(lv, &mut entries, &desc)?;
        let after = entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(&level_key))
            .map(|e| level_has_game_mode(&e.data))
            .transpose()?
            .unwrap_or(false);
        println!(
            "{lv}: GameMode before={before} after={after} ({gm_ref}){}",
            if changed && !check { " - written" } else { "" }
        );
        if !after {
            failed += 1;
            continue;
        }
        if changed {
            fixed += 1;
            if !check {
                write_fbrb(&path, ver, &entries, true)?;
            }
        } else {
            ok += 1;
        }
    }
    println!(
        "bfbc1-level-gamemode: {} levels, {ok} already set, {fixed} {}, {failed} failed",
        names.len(),
        if check { "would be set" } else { "set" }
    );
    if failed > 0 {
        Err(format!("{failed} level(s) without a GameMode"))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_xml(xml: &str) -> Vec<u8> {
        crate::dbxio::import_new(xml, &[]).expect("xml")
    }

    fn to_xml(data: &[u8]) -> String {
        crate::dbxio::to_xml(data).expect("dbx")
    }

    const REGISTERED: &str = r#"<?xml version="1.0"?>
<partition guid="1095F80E-6655-5534-A6D6-C810EEDE6D49" primaryInstance="1095F80E-6655-5534-A6D6-C810EEDE6D49" exportMode="All">
	<instance guid="1095F80E-6655-5534-A6D6-C810EEDE6D49" type="GameSharedResources.LevelDescriptionAsset" id="MP_X_description">
		<field name="Name">Levels/MP_X_description</field>
		<complex name="Description">
			<field name="Name">MP_012_NAME</field>
			<field ref="gamemodes/goldrush/3eb0392d-dc32-4667-bd0e-9e6051144a1f" name="GameMode"></field>
			<field name="StartDelayTime">15</field>
		</complex>
	</instance>
</partition>
"#;

    // BFBC1's LevelDescription, as the upgraded LevelData carries it: no GameMode field
    const LEVEL_BFBC1: &str = r#"<?xml version="1.0"?>
<partition guid="3B49B4F2-1E32-11DD-87C2-8154037602EB" primaryInstance="3B49B4F2-1E32-11DD-87C2-8154037602EC" exportMode="All">
	<instance guid="3B49B4F2-1E32-11DD-87C2-8154037602EC" type="Entity.LevelData" id="MP_X">
		<field name="HasAI">false</field>
		<complex name="LevelDescription">
			<field name="Name">LOADING_MP_HARVEST_NAME</field>
			<field name="AttackerTeam">Team1</field>
		</complex>
	</instance>
</partition>
"#;

    #[test]
    fn a_bfbc1_level_description_gets_the_registered_game_mode() {
        let gm = registered_game_mode(&from_xml(REGISTERED)).expect("game mode");
        assert_eq!(
            gm.reference(),
            "gamemodes/goldrush/3eb0392d-dc32-4667-bd0e-9e6051144a1f"
        );
        let level = from_xml(LEVEL_BFBC1);
        assert!(!level_has_game_mode(&level).unwrap());
        let fixed = set_level_game_mode(&level, &gm).unwrap().expect("changed");
        assert!(level_has_game_mode(&fixed).unwrap());
        // the rest of the description and the LevelData are kept
        let xml = to_xml(&fixed);
        assert!(
            xml.contains("LOADING_MP_HARVEST_NAME")
                && xml.contains("Team1")
                && xml.contains("HasAI")
        );
        assert!(xml.contains(
            r#"ref="gamemodes/goldrush/3eb0392d-dc32-4667-bd0e-9e6051144a1f" name="GameMode""#
        ));
        // idempotent
        assert_eq!(set_level_game_mode(&fixed, &gm).unwrap(), None);
    }

    #[test]
    fn a_null_game_mode_is_replaced_and_errors_are_reported() {
        let gm = registered_game_mode(&from_xml(&REGISTERED.replace("goldrush", "conquest")))
            .expect("game mode");
        let with_null = LEVEL_BFBC1.replace(
            r#"<field name="AttackerTeam">Team1</field>"#,
            r#"<field name="AttackerTeam">Team1</field><field ref="null" name="GameMode"></field>"#,
        );
        let level = from_xml(&with_null);
        assert!(!level_has_game_mode(&level).unwrap());
        let fixed = set_level_game_mode(&level, &gm).unwrap().expect("changed");
        let xml = to_xml(&fixed);
        assert_eq!(
            xml.matches(r#"name="GameMode""#).count(),
            1,
            "the null one replaced, not duplicated"
        );
        assert!(registered_game_mode(&from_xml(LEVEL_BFBC1)).is_err());
        assert!(
            set_level_game_mode(&from_xml(REGISTERED), &gm).is_err(),
            "no LevelDescription"
        );
    }
}
