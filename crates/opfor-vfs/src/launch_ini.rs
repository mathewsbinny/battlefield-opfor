//! The `config/launch.ini` handoff: one type both sides use (round TEST-GAPS1).
//!
//! `OPFOR.exe` (opfor-launcher) writes it with [`LaunchIni::to_ini`] before each launch; `OPFOREngine.exe` /
//! `dinput8.dll` (opfor-host) read it with [`LaunchIni::parse`] at startup. Before this type the launcher wrote an
//! inline `format!` and the host parsed with its own loop, so a renamed key or era slug failed only in the game.

use crate::EraId;

/// The handoff's keys, in the order [`LaunchIni::to_ini`] writes them.
pub const KEYS: [&str; 7] = [
    "mode",
    "level",
    "profile_name",
    "clan_tag",
    "width",
    "height",
    "fullscreen",
];

/// What `OPFOR.exe` hands the engine for one launch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LaunchIni {
    /// `mode=`: the era to run (its [`EraId::slug`]); `None` when the line is missing or names no era.
    pub era: Option<EraId>,
    /// `level=`: a level to autostart (`Levels/...`); empty for the era's main menu.
    pub level: String,
    /// `profile_name=`, `clan_tag=`: the player's name and tag.
    pub profile_name: String,
    pub clan_tag: String,
    /// `width=`, `height=`, `fullscreen=`: the display the launcher chose (0 / false when missing).
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
}

/// A value on one `key=value` line: line breaks would start a new key, so they become spaces.
fn one_line(v: &str) -> String {
    v.replace(['\r', '\n'], " ").trim().to_string()
}

impl LaunchIni {
    /// The file's text: every key of [`KEYS`] on its own line, values kept to one line.
    #[must_use]
    pub fn to_ini(&self) -> String {
        format!(
            "mode={}\nlevel={}\nprofile_name={}\nclan_tag={}\nwidth={}\nheight={}\nfullscreen={}\n",
            self.era.map_or("", EraId::slug),
            one_line(&self.level),
            one_line(&self.profile_name),
            one_line(&self.clan_tag),
            self.width,
            self.height,
            i32::from(self.fullscreen),
        )
    }

    /// Reads the handoff. Comment lines (`;`, `#`), blank lines and unknown keys are skipped; a later line for the
    /// same key wins; values are trimmed. An unknown era slug leaves [`LaunchIni::era`] at `None`.
    #[must_use]
    pub fn parse(txt: &str) -> Self {
        let mut out = Self::default();
        for raw in txt.lines() {
            let line = raw.trim().trim_start_matches('\u{feff}');
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let val = val.trim();
            match key.trim() {
                "mode" => out.era = EraId::from_id(val),
                "level" => out.level = val.to_string(),
                "profile_name" => out.profile_name = val.to_string(),
                "clan_tag" => out.clan_tag = val.to_string(),
                "width" => out.width = val.parse().unwrap_or(0),
                "height" => out.height = val.parse().unwrap_or(0),
                "fullscreen" => out.fullscreen = matches!(val, "1" | "true"),
                _ => {}
            }
        }
        out
    }

    /// The level to autostart, when one is named.
    #[must_use]
    pub fn autostart_level(&self) -> Option<&str> {
        Some(self.level.as_str()).filter(|l| !l.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ModeId;

    fn sample(era: EraId) -> LaunchIni {
        LaunchIni {
            era: Some(era),
            level: "Levels/MP_005".into(),
            profile_name: "Player One".into(),
            clan_tag: "OPF".into(),
            width: 1920,
            height: 1080,
            fullscreen: true,
        }
    }

    #[test]
    fn every_era_round_trips() {
        for era in EraId::ALL {
            let ini = sample(era);
            assert_eq!(LaunchIni::parse(&ini.to_ini()), ini, "{}", era.slug());
        }
    }

    #[test]
    fn every_era_slug_parses_to_its_era() {
        // the host resolves the engine mode from the era; BF1943+ must not collapse to BF1943 Vanilla
        for era in EraId::ALL {
            let got = LaunchIni::parse(&format!("mode={}\n", era.slug())).era;
            assert_eq!(got, Some(era));
            assert_eq!(got.map(EraId::mode), Some(era.mode()));
        }
        assert_eq!(EraId::Bf1943Plus.mode(), ModeId::Bf1943);
    }

    #[test]
    fn the_written_keys_are_the_contracts_keys_in_order() {
        let text = sample(EraId::Bfbc2).to_ini();
        let keys: Vec<&str> = text.lines().filter_map(|l| l.split_once('=').map(|(k, _)| k)).collect();
        assert_eq!(keys, KEYS);
    }

    #[test]
    fn line_breaks_in_a_value_cannot_inject_a_key() {
        let mut ini = sample(EraId::Vietnam);
        ini.profile_name = "Evil\nlevel=Levels/sp_07_pow".into();
        ini.clan_tag = "A\r\nmode=bfbc1".into();
        let back = LaunchIni::parse(&ini.to_ini());
        assert_eq!(back.era, Some(EraId::Vietnam));
        assert_eq!(back.level, "Levels/MP_005");
        assert_eq!(back.profile_name, "Evil level=Levels/sp_07_pow");
        assert_eq!(back.to_ini().lines().count(), KEYS.len());
    }

    #[test]
    fn the_shipped_template_parses_to_no_preselection() {
        let t = LaunchIni::parse(crate::config::LAUNCH_INI_TEMPLATE);
        assert_eq!(t.era, Some(EraId::Bfbc2));
        assert_eq!(t.autostart_level(), None);
    }

    #[test]
    fn the_template_documents_every_key_and_era() {
        let t = crate::config::LAUNCH_INI_TEMPLATE;
        for key in KEYS {
            assert!(
                t.contains(&format!("{key}=")),
                "launch.ini.example does not mention {key}="
            );
        }
        for era in EraId::ALL {
            assert!(
                t.contains(era.slug()),
                "launch.ini.example does not list era {}",
                era.slug()
            );
        }
    }

    #[test]
    fn comments_bom_unknown_keys_and_bad_numbers_are_tolerated() {
        let t = LaunchIni::parse(
            "\u{feff}; a comment\n# another\nfuture_key=1\n  mode = bf1943+ \nwidth=wide\nheight=720\nfullscreen=0\n",
        );
        assert_eq!(t.era, Some(EraId::Bf1943Plus));
        assert_eq!((t.width, t.height, t.fullscreen), (0, 720, false));
    }

    #[test]
    fn an_unknown_era_and_an_empty_level_preselect_nothing() {
        let t = LaunchIni::parse("mode=bf2042\nlevel=\n");
        assert_eq!(t.era, None);
        assert_eq!(t.autostart_level(), None);
        assert_eq!(LaunchIni::default().to_ini().lines().next(), Some("mode="));
    }

    #[test]
    fn a_later_line_wins() {
        let t = LaunchIni::parse("mode=bfbc1\nlevel=Levels/A\nmode=vietnam\nlevel=Levels/B\n");
        assert_eq!((t.era, t.autostart_level()), (Some(EraId::Vietnam), Some("Levels/B")));
    }
}
