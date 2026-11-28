//! Runtime config files that are created from a tracked template on first use.
//!
//! `config/launch.ini` is the handoff `OPFOR.exe` writes before each launch and `OPFOREngine.exe` / `dinput8.dll`
//! read at startup. It holds the player's name and clan tag, so it is gitignored; the repository tracks
//! `config/launch.ini.example` instead, and [`ensure_launch_ini`] seeds the working file from it when it is missing.

use std::fs;
use std::path::{Path, PathBuf};

/// The template's text, built in so an install without `config/launch.ini.example` still gets a valid handoff.
pub const LAUNCH_INI_TEMPLATE: &str = include_str!("../../../config/launch.ini.example");

/// `<root>/config/launch.ini`.
#[must_use]
pub fn launch_ini_path(root: &Path) -> PathBuf {
    root.join("config").join("launch.ini")
}

/// Returns `<root>/config/launch.ini`, first creating it from `<root>/config/launch.ini.example` (or the built-in
/// copy of that template) when it does not exist. An existing file is never touched. Failures to create it are
/// ignored: every reader treats a missing handoff as "no preselection".
pub fn ensure_launch_ini(root: &Path) -> PathBuf {
    let path = launch_ini_path(root);
    if !path.exists() {
        let config = root.join("config");
        let template = fs::read_to_string(config.join("launch.ini.example"))
            .unwrap_or_else(|_| LAUNCH_INI_TEMPLATE.to_string());
        let _ = fs::create_dir_all(&config);
        // create_new: a launcher writing the file at the same moment wins, and its handoff is not overwritten
        if let Ok(mut f) = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            let _ = std::io::Write::write_all(&mut f, template.as_bytes());
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("opfor-vfs-config-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn seeds_from_the_on_disk_template() {
        let root = temp_root("disk");
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config").join("launch.ini.example"),
            "mode=vietnam\n",
        )
        .unwrap();
        let p = ensure_launch_ini(&root);
        assert_eq!(fs::read_to_string(&p).unwrap(), "mode=vietnam\n");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn seeds_from_the_built_in_template_without_one_on_disk() {
        let root = temp_root("builtin");
        let p = ensure_launch_ini(&root);
        assert_eq!(fs::read_to_string(&p).unwrap(), LAUNCH_INI_TEMPLATE);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn keeps_an_existing_handoff() {
        let root = temp_root("keep");
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config").join("launch.ini.example"),
            "mode=bfbc2\n",
        )
        .unwrap();
        fs::write(
            root.join("config").join("launch.ini"),
            "mode=bfbc1\nprofile_name=X\n",
        )
        .unwrap();
        let p = ensure_launch_ini(&root);
        assert_eq!(
            fs::read_to_string(&p).unwrap(),
            "mode=bfbc1\nprofile_name=X\n"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_template_preselects_nothing() {
        // no level= autostart and the stock era: a fresh install's host behaves as if no launcher ran
        let mut mode = None;
        for line in LAUNCH_INI_TEMPLATE.lines().map(str::trim) {
            if let Some(m) = line.strip_prefix("mode=") {
                mode = Some(m);
            }
            if let Some(l) = line.strip_prefix("level=") {
                assert!(l.trim().is_empty(), "the template autostarts {l}");
            }
        }
        assert_eq!(
            mode.and_then(crate::ModeId::from_id),
            Some(crate::ModeId::Bfbc2)
        );
    }
}
