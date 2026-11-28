//! Where shared data is: the BFBC2 Tool Suite's data root (its round DA0, `docs/DATA_ARCHITECTURE.md`), with today's
//! paths as the fallback so nothing breaks before the data moves.
//!
//! The data root: `BFBC2_DATA`, else `<projects>\_data`, the projects folder being the one holding this checkout (the
//! suite also reads its settings' `data_root`; this crate has no JSON reader, so set `BFBC2_DATA` for a root
//! elsewhere). A set's place mirrors the suite's registry entry: its home in the data root when it is there, else its
//! old path.

use std::path::{Path, PathBuf};

/// The BFBC1 disc image's file name.
pub const BFBC1_ISO: &str = "Battlefield - Bad Company (USA) (En,Fr) (Gold Edition).iso";

/// The data root (see the module's rules); `checkout` is this repository's folder.
pub fn data_root(checkout: &Path) -> Option<PathBuf> {
    if let Some(v) = std::env::var_os("BFBC2_DATA").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(v));
    }
    projects(checkout).map(|p| p.join("_data"))
}

/// The projects folder: the one holding the checkout (a round's worktree, `_rounds\<round>\battlefield-opfor`,
/// resolves to the folder holding `_rounds`).
pub fn projects(checkout: &Path) -> Option<PathBuf> {
    let abs = std::path::absolute(checkout).ok()?;
    let parent = abs.parent()?;
    let up = parent.parent();
    if up
        .and_then(Path::file_name)
        .is_some_and(|n| n.eq_ignore_ascii_case("_rounds"))
    {
        return up.and_then(Path::parent).map(Path::to_path_buf);
    }
    Some(parent.to_path_buf())
}

/// The BFBC1 disc image (the suite registry's `sources/bfbc1-iso`): its home when there, else the old place in
/// `project-opfor-bfbc`; None when neither exists (then `--iso` is needed).
pub fn bfbc1_iso(checkout: &Path) -> Option<PathBuf> {
    let home = data_root(checkout).map(|r| r.join("sources").join("bfbc1").join(BFBC1_ISO));
    let old = projects(checkout).map(|p| p.join("project-opfor-bfbc").join(BFBC1_ISO));
    [home, old].into_iter().flatten().find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_worktree_resolves_to_the_projects_folder() {
        let p = projects(Path::new(r"C:\P\_rounds\r1\battlefield-opfor"));
        assert_eq!(p, Some(PathBuf::from(r"C:\P")));
        assert_eq!(
            projects(Path::new(r"C:\P\battlefield-opfor")),
            Some(PathBuf::from(r"C:\P"))
        );
    }
}
