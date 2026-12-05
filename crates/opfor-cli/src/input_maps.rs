//! `opfor-cli input-maps` (HOST-02): the four per-user input maps (`shared`, `infantry`, `land`, `air`) built from the
//! player's own BFBC2 install, in the game's save form (INP-FILE-1), as the base the host writes each era's pad
//! layout into (`opfor_vfs::inputmap`).
//!
//! Source: the staged `engine\Package\async\startup-00.fbrb` (DICE's patch) over `engine\Dist\win32\async\
//! startup-00.fbrb`; output `cache\input\base\<map>.dbx` (no pad rows: those are per era and added by the host when
//! an era's user folder is prepared). Nothing here is shipped: it is derived on the player's machine.

use std::fs;
use std::path::{Path, PathBuf};

use opfor_vfs::inputmap::{self, Doc, USER_MAPS};

use crate::bfbc1::read_fbrb;

/// The base maps' folder under the install root.
#[must_use]
pub fn base_dir(opfor: &Path) -> PathBuf {
    opfor.join("cache").join("input").join("base")
}

/// The partition `name` (`BFBC2SoldierInputConcepts`) from the first bundle that holds it.
fn partition_xml(
    bundles: &[(PathBuf, Vec<crate::bfbc1::FbrbEntry>)],
    name: &str,
) -> Result<Doc, String> {
    let want = format!("input/{}.dbx", name.to_ascii_lowercase());
    for (path, entries) in bundles {
        if let Some(e) = entries
            .iter()
            .find(|e| e.name.to_ascii_lowercase() == want && !e.data.is_empty())
        {
            let xml = crate::dbxio::to_xml(&e.data)
                .map_err(|err| format!("{}: {name}: {err}", path.display()))?;
            return Doc::parse(&xml).map_err(|err| format!("{}: {name}: {err}", path.display()));
        }
    }
    Err(format!("{name}: in none of the startup bundles"))
}

/// Build the four base maps into `out`. Returns the files written.
///
/// # Errors
/// A missing startup bundle or partition, or a write failure.
pub fn build(opfor: &Path, out: &Path) -> Result<Vec<PathBuf>, String> {
    let engine = opfor.join("engine");
    let candidates = [
        engine.join("Package").join("async").join("startup-00.fbrb"),
        engine
            .join("Dist")
            .join("win32")
            .join("async")
            .join("startup-00.fbrb"),
    ];
    let mut bundles = Vec::new();
    for p in candidates {
        if p.is_file() {
            let (_, entries) = read_fbrb(&p)?;
            bundles.push((p, entries));
        }
    }
    if bundles.is_empty() {
        return Err(format!(
            "no startup-00.fbrb under {} (run setup-engine first)",
            engine.display()
        ));
    }
    let shared = partition_xml(&bundles, "BFBC2SharedInputConcepts")?;
    fs::create_dir_all(out).map_err(|e| format!("mkdir {}: {e}", out.display()))?;
    let mut written = Vec::new();
    for map in USER_MAPS {
        let part = inputmap::partition_for_map(map).ok_or("map name")?;
        let doc = if map == "shared" {
            inputmap::user_map_from_partitions(&shared, None)?
        } else {
            let main = partition_xml(&bundles, part)?;
            inputmap::user_map_from_partitions(&main, Some(&shared))?
        };
        let path = out.join(format!("{map}.dbx"));
        fs::write(&path, doc.to_game_xml())
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        written.push(path);
    }
    Ok(written)
}

/// `opfor-cli input-maps [--opfor <dir>] [--out <dir>]`.
pub fn cmd_input_maps(root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = crate::bfbc1::flag_val(args, "--opfor").unwrap_or_else(|| root.to_path_buf());
    let out = crate::bfbc1::flag_val(args, "--out").unwrap_or_else(|| base_dir(&opfor));
    for p in build(&opfor, &out)? {
        println!("input-maps: wrote {}", p.display());
    }
    Ok(())
}
