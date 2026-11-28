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

use x360_frostbite::dbx::{self, Element};

use crate::bfbc1::{read_fbrb, write_fbrb};

/// A `GameMode` reference that names a mode (not absent, not `null`).
fn has_game_mode(desc: &Element) -> bool {
    desc.child("GameMode")
        .and_then(|g| g.attr("ref"))
        .is_some_and(|r| !r.is_empty() && !r.eq_ignore_ascii_case("null"))
}

/// The `GameMode` element of a registered `<level>_description` partition
/// (`LevelDescriptionAsset` -> `Description` -> `GameMode`).
pub fn registered_game_mode(desc_dbx: &[u8]) -> Result<Element, String> {
    let d = dbx::parse(desc_dbx).map_err(|e| format!("description dbx: {e}"))?;
    for inst in d.instances() {
        if let Some(desc) = inst.child("Description")
            && has_game_mode(desc)
            && let Some(g) = desc.child("GameMode")
        {
            return Ok(g.clone());
        }
    }
    Err("the registered description names no GameMode".into())
}

/// Every `LevelDescription` complex in the partition's instances (the LevelData's one).
fn level_descriptions_mut(d: &mut dbx::DbxFile) -> Vec<&mut Element> {
    let mut out = Vec::new();
    for root in &mut d.roots {
        for inst in root.children.iter_mut().filter(|e| e.tag == "instance") {
            for c in &mut inst.children {
                if c.attr("name") == Some("LevelDescription") {
                    out.push(c);
                }
            }
        }
    }
    out
}

/// The LevelData partition with `GameMode` set in its `LevelDescription`: `Ok(None)` when it names one already.
pub fn set_level_game_mode(
    level_dbx: &[u8],
    game_mode: &Element,
) -> Result<Option<Vec<u8>>, String> {
    let mut d = dbx::parse(level_dbx).map_err(|e| format!("level dbx: {e}"))?;
    let descs = level_descriptions_mut(&mut d);
    if descs.is_empty() {
        return Err("no LevelData.LevelDescription in the level partition".into());
    }
    let mut changed = false;
    for desc in descs {
        if has_game_mode(desc) {
            continue;
        }
        desc.children.retain(|c| c.attr("name") != Some("GameMode"));
        desc.children.push(game_mode.clone());
        changed = true;
    }
    Ok(changed.then(|| d.to_bytes()))
}

/// Does the LevelData partition's `LevelDescription` name a game mode?
pub fn level_has_game_mode(level_dbx: &[u8]) -> Result<bool, String> {
    let mut d = dbx::parse(level_dbx).map_err(|e| format!("level dbx: {e}"))?;
    let descs = level_descriptions_mut(&mut d);
    Ok(!descs.is_empty() && descs.iter().all(|e| has_game_mode(e)))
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
            .and_then(|s| s.iter().find(|e| e.name.eq_ignore_ascii_case(&desc_key)).map(|e| e.data.clone()))
            .or_else(|| entries.iter().find(|e| e.name.eq_ignore_ascii_case(&desc_key)).map(|e| e.data.clone()));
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
        let gm_ref = gm.attr("ref").unwrap_or("").to_owned();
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
        dbx::from_xml(xml).expect("xml").to_bytes()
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
            gm.attr("ref"),
            Some("gamemodes/goldrush/3eb0392d-dc32-4667-bd0e-9e6051144a1f")
        );
        let level = from_xml(LEVEL_BFBC1);
        assert!(!level_has_game_mode(&level).unwrap());
        let fixed = set_level_game_mode(&level, &gm).unwrap().expect("changed");
        assert!(level_has_game_mode(&fixed).unwrap());
        // the rest of the description and the LevelData are kept
        let xml = dbx::parse(&fixed).unwrap().to_xml();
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
        let xml = dbx::parse(&fixed).unwrap().to_xml();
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
