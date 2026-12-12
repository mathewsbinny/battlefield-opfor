//! The console aimer sets (PAD-AIM-ERA, the user's ruling of 2026-12-12): a controller plays each game with that
//! game's own Xbox 360 aimer, the mouse plays every game with BFBC2 PC's.
//!
//! `opfor-cli extract-console-aimer(s)` writes one ini per set from the player's own discs (never shipped);
//! the host's pad aimer (`opfor-host/src/padaimer.rs`) loads every set it finds and swaps in the one of the game the
//! session is playing, by era and level ([`AimerSet::for_session`]).

use crate::EraId;

/// A console game's aimer set: the `HaloAimerData` values the original Xbox 360 game ships.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AimerSet {
    /// BFBC2 on Xbox 360: the disc's `levels/mp_common` `DefaultHaloAimer` (also the Vietnam era's).
    Bfbc2,
    /// Battlefield 1943 (XBLA): `levels-common` `objects/soldiers/common/beach/defaulthaloaimer` plus
    /// `defaultknifehaloaimer` for the bayonets and the Japanese wrench (on the PC slot [`BF1943_KNIFE_SLOT`]).
    Bf1943,
    /// BFBC2 Onslaught (Xbox 360 DLC): title update u3's `levels/mp2_common` `DefaultHaloAimer`, which the Onslaught
    /// levels stack over.
    Onslaught,
    /// BFBC1 on Xbox 360: the levels' own `objects/soldiers/common/defaulthaloaimer` (2 instances).
    Bfbc1,
}

/// The PC `DefaultHaloAimer` instance that carries BF1943's knife aimer (`defaultknifehaloaimer` `2743E3B2`) on a pad:
/// DICE's 7th PC instance, which no BF1943 weapon and no BF1943 Xbox aimer uses. BF1943 Vanilla's bayonets and the
/// Japanese wrench point at it (`era-tags`, as BF1943's own point at the knife aimer).
pub const BF1943_KNIFE_SLOT: &str = "CE2E9E89-E5BC-4279-BC7E-A7D10B1DE8F1";

/// BF1943's knife aimer instance (`objects/soldiers/common/defaultknifehaloaimer`, its primary instance).
pub const BF1943_KNIFE_AIMER: &str = "2743E3B2-702F-43EF-ABF0-8E542DD64CEB";

impl AimerSet {
    /// Every set.
    pub const ALL: [AimerSet; 4] = [AimerSet::Bfbc2, AimerSet::Bf1943, AimerSet::Onslaught, AimerSet::Bfbc1];

    /// The set's id (`--set`, log lines).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Bfbc2 => "bfbc2",
            Self::Bf1943 => "bf1943",
            Self::Onslaught => "onslaught",
            Self::Bfbc1 => "bfbc1",
        }
    }

    /// [`AimerSet::slug`] back to the set.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.slug().eq_ignore_ascii_case(s.trim()))
    }

    /// The set's ini file name under `config\` (BFBC2's keeps the name it had before the sets).
    #[must_use]
    pub const fn ini_name(self) -> &'static str {
        match self {
            Self::Bfbc2 => "opfor_console_aimer.ini",
            Self::Bf1943 => "opfor_console_aimer_bf1943.ini",
            Self::Onslaught => "opfor_console_aimer_onslaught.ini",
            Self::Bfbc1 => "opfor_console_aimer_bfbc1.ini",
        }
    }

    /// The set a session plays: by its era, and for BFBC2's era by the level (an `ONS_` level is Onslaught's).
    /// Vietnam is BFBC2's DLC (BFBC2's set); BF1943+ is an overlay on BF1943 (BF1943's set).
    #[must_use]
    pub fn for_session(era: EraId, level: &str) -> Self {
        match era {
            EraId::Bf1943 | EraId::Bf1943Plus => Self::Bf1943,
            EraId::Bfbc1 => Self::Bfbc1,
            EraId::Bfbc2 | EraId::Vietnam => {
                let l = level.replace('\\', "/").to_ascii_lowercase();
                let folder = l.rsplit('/').next().unwrap_or(&l);
                if folder.starts_with("ons_") {
                    Self::Onslaught
                } else {
                    Self::Bfbc2
                }
            }
        }
    }
}

/// The ini files under `config\` the sets write (the player's own data, kept by `--keep-settings`).
pub const AIMER_SET_INIS: [&str; 4] = [
    "config/opfor_console_aimer.ini",
    "config/opfor_console_aimer_bf1943.ini",
    "config/opfor_console_aimer_onslaught.ini",
    "config/opfor_console_aimer_bfbc1.ini",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_era_plays_its_own_console_set() {
        assert_eq!(AimerSet::for_session(EraId::Bfbc2, "Levels/MP_005"), AimerSet::Bfbc2);
        assert_eq!(
            AimerSet::for_session(EraId::Bfbc2, "Levels/ONS_MP_002"),
            AimerSet::Onslaught
        );
        assert_eq!(
            AimerSet::for_session(EraId::Bfbc2, "levels\\ons_mp_005gr"),
            AimerSet::Onslaught
        );
        assert_eq!(AimerSet::for_session(EraId::Bfbc2, ""), AimerSet::Bfbc2);
        assert_eq!(
            AimerSet::for_session(EraId::Vietnam, "Levels/NAM_MP_002"),
            AimerSet::Bfbc2
        );
        assert_eq!(
            AimerSet::for_session(EraId::Bf1943, "Levels/WAKE_ISLAND_S"),
            AimerSet::Bf1943
        );
        assert_eq!(
            AimerSet::for_session(EraId::Bf1943Plus, "Levels/IWO_JIMA_S"),
            AimerSet::Bf1943
        );
        assert_eq!(
            AimerSet::for_session(EraId::Bfbc1, "Levels/MP_Harbour_Day1"),
            AimerSet::Bfbc1
        );
        // a level name that only contains "ons_" further in is not Onslaught's
        assert_eq!(AimerSet::for_session(EraId::Bfbc2, "Levels/MP_ONS_X"), AimerSet::Bfbc2);
    }

    #[test]
    fn slugs_and_ini_names_round_trip() {
        for s in AimerSet::ALL {
            assert_eq!(AimerSet::parse(s.slug()), Some(s));
            assert!(AIMER_SET_INIS.contains(&format!("config/{}", s.ini_name()).as_str()));
        }
        assert_eq!(AimerSet::parse("BF1943"), Some(AimerSet::Bf1943));
        assert_eq!(AimerSet::parse("vietnam"), None);
    }
}
