//! Where each era's per-user data lives (the host redirects the game's Documents lookup there; the Hub reads the
//! era's `settings.ini` from it). Moved from `opfor-host`'s `userdata::rules` (GFX-01) so the Hub resolves the
//! same folder as the host.

use std::path::{Path, PathBuf};

use crate::ModeId;

/// The environment variable that overrides `[paths] userdata`.
pub const USERDATA_ENV: &str = "OPFOR_USERDATA";
/// The default user-data root's name under Documents (project-opfor-bfbc2 has `Project OPFOR`).
pub const ROOT_NAME: &str = "Battlefield OPFOR";

/// Where the user data goes: `None` for `shared` (the base game's folders).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Root {
    Shared,
    /// `<Documents>\Battlefield OPFOR` (resolved at the first lookup)
    Default,
    Path(PathBuf),
}

impl Root {
    /// The folder the eras' folders are in, given the user's real Documents (`Shared`: the base game's own
    /// Documents, which has no era folders).
    #[must_use]
    pub fn dir(&self, documents: Option<&Path>) -> Option<PathBuf> {
        match self {
            Self::Shared => None,
            Self::Default => documents.map(|d| d.join(ROOT_NAME)),
            Self::Path(p) => Some(p.clone()),
        }
    }
}

/// `[paths] userdata`: empty = the default, `shared`, or a path (environment variables expanded by
/// `expand`; a relative path is taken from the install root).
#[must_use]
pub fn parse_root(cfg: &str, install_root: &Path, expand: impl Fn(&str) -> String) -> Root {
    let v = cfg.trim();
    if v.is_empty() {
        return Root::Default;
    }
    if v.eq_ignore_ascii_case("shared") {
        return Root::Shared;
    }
    let e = expand(v);
    let p = PathBuf::from(&e);
    let absolute =
        e.as_bytes().get(1) == Some(&b':') || e.starts_with("\\\\") || e.starts_with('\\');
    Root::Path(if absolute { p } else { install_root.join(p) })
}

/// `[paths] userdata` from `config/opfor.ini`'s text (sections and keys in any case, `;` / `#` comments, quotes
/// removed: the host's reader's rules).
#[must_use]
pub fn paths_userdata(opfor_ini: &str) -> Option<String> {
    let mut in_paths = false;
    for raw in opfor_ini.trim_start_matches('\u{FEFF}').lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_paths = line[1..line.len() - 1].trim().eq_ignore_ascii_case("paths");
            continue;
        }
        if in_paths
            && let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case("userdata")
        {
            return Some(v.trim().trim_matches('"').trim().to_string());
        }
    }
    None
}

/// The user-data root as the host resolves it: `OPFOR_USERDATA` (`env`) over `[paths] userdata`.
#[must_use]
pub fn resolve_root(
    env: Option<&str>,
    opfor_ini: &str,
    install_root: &Path,
    get_env: impl Fn(&str) -> Option<String>,
) -> Root {
    let env = env.filter(|v| !v.trim().is_empty());
    let cfg = userdata_setting(env, paths_userdata(opfor_ini).as_deref());
    parse_root(&cfg, install_root, |s| expand_env(s, &get_env))
}

/// The `[paths] userdata` value in effect: the environment override when set, else the ini's.
#[must_use]
pub fn userdata_setting(env: Option<&str>, ini: Option<&str>) -> String {
    env.or(ini).unwrap_or_default().to_string()
}

/// `%NAME%` expansion (unknown names stay as written, as `ExpandEnvironmentStrings` leaves them).
#[must_use]
pub fn expand_env(s: &str, get: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('%') {
            Some(j) if j > 0 => {
                let name = &after[..j];
                match get(name) {
                    Some(v) => out.push_str(&v),
                    None => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[j + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The era's folder under the root (the game appends `\BFBC2` to it). Vietnam is BFBC2's game mod and
/// shares BFBC2's folder, as in the base game.
#[must_use]
pub const fn era_folder(mode: ModeId) -> &'static str {
    match mode {
        ModeId::Bfbc2 | ModeId::Vietnam => "BFBC2",
        ModeId::Bfbc1 => "BFBC1",
        ModeId::Bf1943 => "BF1943",
    }
}

/// The era's `settings.ini` under the root folder ([`Root::dir`]).
#[must_use]
pub fn era_settings_ini(root_dir: &Path, mode: ModeId) -> PathBuf {
    root_dir
        .join(era_folder(mode))
        .join("BFBC2")
        .join("settings.ini")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_the_root_as_the_host() {
        let ini = "\u{FEFF}[Paths]\n; comment\nUserData = \"%SAVES%\\opfor\"\n";
        assert_eq!(paths_userdata(ini).as_deref(), Some("%SAVES%\\opfor"));
        assert_eq!(paths_userdata("[dev]\nuserdata=x\n"), None);
        let install = Path::new("C:\\bfo");
        let get = |n: &str| (n == "SAVES").then(|| "E:\\S".to_string());
        assert_eq!(
            resolve_root(None, ini, install, get),
            Root::Path(PathBuf::from("E:\\S\\opfor"))
        );
        assert_eq!(
            resolve_root(Some("shared"), ini, install, get),
            Root::Shared
        );
        assert_eq!(resolve_root(Some("  "), "", install, get), Root::Default);
        assert_eq!(
            resolve_root(None, "[paths]\nuserdata=user\n", install, get),
            Root::Path(install.join("user"))
        );
    }

    #[test]
    fn root_dir_and_era_settings() {
        let docs = Path::new("C:\\Users\\p\\Documents");
        assert_eq!(Root::Shared.dir(Some(docs)), None);
        assert_eq!(
            Root::Default.dir(Some(docs)),
            Some(docs.join("Battlefield OPFOR"))
        );
        assert_eq!(Root::Default.dir(None), None);
        let p = PathBuf::from("D:\\Saves");
        assert_eq!(Root::Path(p.clone()).dir(None), Some(p.clone()));
        assert_eq!(
            era_settings_ini(&p, ModeId::Vietnam),
            p.join("BFBC2").join("BFBC2").join("settings.ini")
        );
        assert_eq!(
            era_settings_ini(&p, ModeId::Bf1943),
            p.join("BF1943").join("BFBC2").join("settings.ini")
        );
    }
}
