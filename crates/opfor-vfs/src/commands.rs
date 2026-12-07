//! How squad commands are shown in BFBC1 and BF1943 Vanilla (task BOT-14, the user's decision B1 of 2026-12-05).
//!
//! The bots run BFBC2's squad, order, spot and request machinery in every era, but BFBC1's console game had no
//! commo rose, squad orders or spotting, and BF1943 had only its own radio menu. So for those two eras the player
//! chooses:
//! - **Faithful** (the default): the original's own UI only. The bots' orders, spots and requests still happen and
//!   reach nemesis, but nothing of them shows, in BFBC1 and in BF1943 Vanilla alike (the user's ruling of
//!   2026-12-07: the bots coordinate at the same quality in every era, invisibly where the original showed nothing
//!   of them).
//! - **BFBC2-style**: BFBC2's squad orders, request wheel and spot markers are shown.
//!
//! BFBC2 and Vietnam always show BFBC2's own UI (their original). The bots behave identically under either choice;
//! only what the host shows changes.
//!
//! The choice lives in `<root>/user/commands.ini`, written by Setup and by the OPFOR Hub's settings page and read by
//! the host at start:
//!
//! ```ini
//! [commands]
//! bfbc1 = faithful
//! bf1943 = bfbc2
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use crate::ModeId;

/// How an era shows squad commands.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub enum CommandDisplay {
    /// The original's own UI only: the bots coordinate internally and nothing of it shows (BFBC1 and BF1943).
    #[default]
    Faithful,
    /// BFBC2's orders, request wheel and spot markers.
    Bfbc2Style,
}

impl CommandDisplay {
    /// Both choices, in the order the settings pages list them.
    pub const ALL: [CommandDisplay; 2] = [CommandDisplay::Faithful, CommandDisplay::Bfbc2Style];

    /// The ini value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Faithful => "faithful",
            Self::Bfbc2Style => "bfbc2",
        }
    }

    /// Parses an ini value (case and surrounding quotes ignored); unknown values give `None`.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let v = value.trim().trim_matches('"').trim().to_ascii_lowercase();
        match v.as_str() {
            "faithful" | "original" | "internal" => Some(Self::Faithful),
            "bfbc2" | "bfbc2-style" | "bfbc2_style" | "bfbc2style" => Some(Self::Bfbc2Style),
            _ => None,
        }
    }

    /// The settings pages' label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Faithful => "Faithful (the original's own UI; bots coordinate internally, unseen)",
            Self::Bfbc2Style => "BFBC2-style (squad orders, request wheel and spot markers shown)",
        }
    }
}

/// The eras that offer the choice.
pub const CHOICE_ERAS: [ModeId; 2] = [ModeId::Bfbc1, ModeId::Bf1943];

/// The player's choices for the eras that offer one.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct CommandSettings {
    pub bfbc1: CommandDisplay,
    pub bf1943: CommandDisplay,
}

impl CommandSettings {
    /// The display an era uses: BFBC2 and Vietnam always BFBC2's own; BFBC1 and BF1943 the player's choice.
    #[must_use]
    pub const fn display_for(&self, mode: ModeId) -> CommandDisplay {
        match mode {
            ModeId::Bfbc2 | ModeId::Vietnam => CommandDisplay::Bfbc2Style,
            ModeId::Bfbc1 => self.bfbc1,
            ModeId::Bf1943 => self.bf1943,
        }
    }

    /// Sets an era's choice (BFBC2 and Vietnam have none; ignored).
    pub fn set(&mut self, mode: ModeId, display: CommandDisplay) {
        match mode {
            ModeId::Bfbc1 => self.bfbc1 = display,
            ModeId::Bf1943 => self.bf1943 = display,
            ModeId::Bfbc2 | ModeId::Vietnam => {}
        }
    }

    /// Reads the `[commands]` section; missing or unknown values keep the default (Faithful).
    #[must_use]
    pub fn parse_ini(text: &str) -> Self {
        let mut out = Self::default();
        let mut in_section = false;
        for raw in text.lines() {
            let line = raw.split(['#', ';']).next().unwrap_or("").trim();
            if line.starts_with('[') {
                in_section = line.eq_ignore_ascii_case("[commands]");
                continue;
            }
            if !in_section {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let Some(d) = CommandDisplay::parse(v) else {
                continue;
            };
            match k.trim().to_ascii_lowercase().as_str() {
                "bfbc1" => out.bfbc1 = d,
                "bf1943" => out.bf1943 = d,
                _ => {}
            }
        }
        out
    }

    /// The file's text.
    #[must_use]
    pub fn to_ini(&self) -> String {
        format!(
            "# How squad commands are shown (task BOT-14): faithful = the original's own UI (the default),\n\
             # bfbc2 = BFBC2's squad orders, request wheel and spot markers. Written by Setup and the OPFOR Hub.\n\
             [commands]\nbfbc1 = {}\nbf1943 = {}\n",
            self.bfbc1.as_str(),
            self.bf1943.as_str()
        )
    }

    /// Reads `<root>/user/commands.ini` (the defaults when it is missing or unreadable).
    #[must_use]
    pub fn load(root: &Path) -> Self {
        fs::read_to_string(commands_ini_path(root))
            .map(|t| Self::parse_ini(&t))
            .unwrap_or_default()
    }

    /// Writes `<root>/user/commands.ini`.
    pub fn save(&self, root: &Path) -> std::io::Result<()> {
        let path = commands_ini_path(root);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, self.to_ini())
    }
}

/// `<root>/user/commands.ini`.
#[must_use]
pub fn commands_ini_path(root: &Path) -> PathBuf {
    root.join("user").join("commands.ini")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faithful_is_the_default_and_bfbc2_and_vietnam_always_show_bfbc2s_ui() {
        let s = CommandSettings::default();
        assert_eq!(s.display_for(ModeId::Bfbc1), CommandDisplay::Faithful);
        assert_eq!(s.display_for(ModeId::Bf1943), CommandDisplay::Faithful);
        assert_eq!(s.display_for(ModeId::Bfbc2), CommandDisplay::Bfbc2Style);
        assert_eq!(s.display_for(ModeId::Vietnam), CommandDisplay::Bfbc2Style);
        let mut t = s;
        t.set(ModeId::Vietnam, CommandDisplay::Faithful);
        assert_eq!(t, s, "no choice for BFBC2 / Vietnam");
    }

    #[test]
    fn the_ini_round_trips_and_ignores_other_sections_and_bad_values() {
        let mut s = CommandSettings::default();
        s.set(ModeId::Bf1943, CommandDisplay::Bfbc2Style);
        assert_eq!(CommandSettings::parse_ini(&s.to_ini()), s);
        let text = "[other]\nbfbc1 = bfbc2\n[Commands]\nbfbc1 = \"BFBC2-Style\" # comment\nbf1943 = maybe\n";
        let p = CommandSettings::parse_ini(text);
        assert_eq!(p.bfbc1, CommandDisplay::Bfbc2Style);
        assert_eq!(
            p.bf1943,
            CommandDisplay::Faithful,
            "unknown value keeps the default"
        );
        for d in CommandDisplay::ALL {
            assert_eq!(CommandDisplay::parse(d.as_str()), Some(d));
        }
    }

    #[test]
    fn saves_and_loads_under_user() {
        let root = std::env::temp_dir().join(format!("opfor-commands-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            CommandSettings::load(&root),
            CommandSettings::default(),
            "missing file"
        );
        let s = CommandSettings {
            bfbc1: CommandDisplay::Bfbc2Style,
            bf1943: CommandDisplay::Faithful,
        };
        s.save(&root).expect("save");
        assert_eq!(
            commands_ini_path(&root),
            root.join("user").join("commands.ini")
        );
        assert_eq!(CommandSettings::load(&root), s);
        let _ = fs::remove_dir_all(&root);
    }
}
