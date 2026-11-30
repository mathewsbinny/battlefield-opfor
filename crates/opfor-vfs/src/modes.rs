//! 4-Mode engine table generalizing OPFOR's game-mode architecture across:
//! - Mode 0: Battlefield: Bad Company 2 (`BC2`)
//! - Mode 1: BFBC2: Vietnam (`VIETNAM`)
//! - Mode 2: Battlefield 1943 (`PACIFIC`)
//! - Mode 3: Battlefield: Bad Company 1 (`BFBC1`)
//!
//! All sub-modes that ride on `UiManager+0xC8C8C == 1` share an exact 8-byte
//! `gameModChange` frame label so the `0x0075FDB7` push begin/end pair stays valid.

/// Canonical OPFOR era / game mode identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum ModeId {
    Bfbc2 = 0,
    Vietnam = 1,
    Bf1943 = 2,
    Bfbc1 = 3,
}

impl ModeId {
    /// All four playable eras in chronological blade order for the 4-Blade Hub.
    pub const HUB_ORDER: [ModeId; 4] = [
        ModeId::Bf1943,
        ModeId::Vietnam,
        ModeId::Bfbc1,
        ModeId::Bfbc2,
    ];

    /// Parse from a CLI/manifest string id.
    #[must_use]
    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bfbc2" | "bc2" | "base" => Some(Self::Bfbc2),
            "vietnam" | "nam" => Some(Self::Vietnam),
            "bf1943" | "1943" | "pacific" | "ww2" => Some(Self::Bf1943),
            "bfbc1" | "bc1" => Some(Self::Bfbc1),
            _ => None,
        }
    }

    /// A level description's `MatchmakingModID` tag, compared as the exe's parser `0x8FF330` does (whole string,
    /// case-insensitive): `BC2`, `VIETNAM`, and the era tags of the suite's eras.md ERA-NAT-3, `PACIFIC`
    /// and `BC1` (battlefield-opfor's older `BFBC1` too). `None` for anything else (the exe reads it as `BC2`).
    #[must_use]
    pub fn from_level_tag(tag: &str) -> Option<Self> {
        let t = tag.trim_end_matches('\0');
        [
            ("BC2", Self::Bfbc2),
            ("VIETNAM", Self::Vietnam),
            ("PACIFIC", Self::Bf1943),
            ("BC1", Self::Bfbc1),
            ("BFBC1", Self::Bfbc1),
        ]
        .into_iter()
        .find_map(|(k, m)| t.eq_ignore_ascii_case(k).then_some(m))
    }

    /// Parse from `changeGameMod` / `opforEnterMode` numeric argument.
    #[must_use]
    pub fn from_menu_code(code: i32) -> Self {
        match code {
            0 => Self::Bfbc2,
            1 => Self::Vietnam,
            2 | 3 => Self::Bf1943, // keeps DICE's BFBC2143 (3) & Beach (2) compatibility
            4 => Self::Bfbc1,
            _ => Self::Bfbc2,
        }
    }

    /// Bitmask bit used in `extern.opforInstalledModes`.
    #[must_use]
    pub const fn bit(self) -> u32 {
        1u32 << (self as u32)
    }

    /// Underlying `BFBC2Game.exe` `UiManager+0xC8C8C` engine mode (`0` or `1`).
    /// Modes 2 (BF1943) and 3 (BFBC1) ride on engine mode `1` until all 33
    /// mode-reader sites are expanded to native 4-way tables.
    #[must_use]
    pub const fn engine_mode(self) -> i32 {
        match self {
            Self::Bfbc2 => 0,
            Self::Vietnam | Self::Bf1943 | Self::Bfbc1 => 1,
        }
    }
}

/// Static per-mode specification for `dinput8.dll` hooks and the 4-Blade Hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeSpec {
    pub id: ModeId,
    pub slug: &'static str,
    pub display_name: &'static str,
    pub matchmaking_mod_id: &'static str,
    /// Fixed 8-byte `gameModChange` label (`"BFBC2Nam"`, `"BFBC2143"`, `"BFBC2BC1"`).
    pub label_8: [u8; 8],
    pub menu_config: &'static str,
    /// The HUD config the era's content holds (engine mode 1 asks for `nam_hudConfig` at 0x7584AD).
    pub hud_config: &'static str,
    /// The loading-screen tips (engine mode 1: `Menu/GameTips/nam_GameTips` at 0x751BC2 / 0x7776EA).
    pub game_tips: &'static str,
    /// The minimap icon set and its data (engine mode 1: `menu/minimap/icons_nam0` / `icons_nam_data`, 0x775D16).
    pub minimap_icons: &'static str,
    pub minimap_icons_data: &'static str,
    pub kit_count: u8,
    pub accent_hex: &'static str,
}

/// Full 4-mode routing table.
#[derive(Debug, Clone)]
pub struct ModeTable {
    specs: [ModeSpec; 4],
    installed_mask: u32,
}

impl Default for ModeTable {
    fn default() -> Self {
        Self::new(ModeId::Bfbc2.bit())
    }
}

impl ModeTable {
    /// Construct the default 4-mode table with a given installed bitmask.
    #[must_use]
    pub fn new(installed_mask: u32) -> Self {
        let specs = [
            ModeSpec {
                id: ModeId::Bfbc2,
                slug: "bfbc2",
                display_name: "Battlefield: Bad Company 2",
                matchmaking_mod_id: "BC2",
                label_8: *b"BFBC2\0\0\0",
                menu_config: "menuConfig",
                hud_config: "hudConfig",
                game_tips: "Menu/GameTips/GameTips",
                minimap_icons: "menu/minimap/icons0",
                minimap_icons_data: "menu/minimap/icons_data",
                kit_count: 4,
                accent_hex: "#f07b19",
            },
            ModeSpec {
                id: ModeId::Vietnam,
                slug: "vietnam",
                display_name: "BFBC2: Vietnam",
                matchmaking_mod_id: "VIETNAM",
                label_8: *b"BFBC2Nam",
                menu_config: "nam_menuConfig",
                hud_config: "nam_hudConfig",
                game_tips: "Menu/GameTips/nam_GameTips",
                minimap_icons: "menu/minimap/icons_nam0",
                minimap_icons_data: "menu/minimap/icons_nam_data",
                kit_count: 4,
                accent_hex: "#d96b27",
            },
            ModeSpec {
                id: ModeId::Bf1943,
                slug: "bf1943",
                display_name: "Battlefield 1943",
                matchmaking_mod_id: "PACIFIC",
                label_8: *b"BFBC2143",
                menu_config: "pacific_menuConfig",
                // BF1943's own HUD config and icon set carry the stock names: Menu/hudConfig (BF1943's
                // beach_sfx stings) and menu/minimap/icons0 (its 512 KB atlas) / icons_data are in its
                // HUD bundles (menu/hud/hud_multiplayer*), mp_common and ww2_common ingame. The
                // nam_hudConfig / icons_nam0 / icons_nam_data that ww2_common also holds are Vietnam's
                // (nam victory stings, Vietnam's 2 MB atlas), which CA0 #4 had picked by name only.
                // There is no pacific_hudConfig or icons_pacific* asset yet (ERA-SITE-2's defaults)
                hud_config: "hudConfig",
                game_tips: "Menu/GameTips/pacific_GameTips",
                minimap_icons: "menu/minimap/icons0",
                minimap_icons_data: "menu/minimap/icons_data",
                // BFBC2's four classes a side (Assault, Demolition, Support, Recon), not BF1943's own three:
                // the user's ruling (2026-10-30, restated 2026-11-28) and the installed WW2_US / WW2_JP kits
                kit_count: 4,
                accent_hex: "#3ba6a8",
            },
            ModeSpec {
                id: ModeId::Bfbc1,
                slug: "bfbc1",
                display_name: "Battlefield: Bad Company",
                matchmaking_mod_id: "BFBC1",
                label_8: *b"BFBC2BC1",
                // BFBC1 rides engine mode 1, whose picker (0x0075AEA1) resolves the config by name
                // (0x0075AE80). BFBC1's mainmenu-00 replaces stock Package mainmenu, the only
                // bundle with nam_menuConfig, and no bc1_menuConfig exists: the name it resolves is
                // stock BFBC2's menuConfig (in its own bundle, and in stock Dist mainmenu-00)
                menu_config: "menuConfig",
                // BFBC1's content holds stock BFBC2's names: its mp_common ingame and HUD bundles carry
                // Menu/hudConfig and menu/minimap/icons0 / icons_data, and the tips are stock
                // Menu/GameTips/GameTips from the common loader bundles (CA0 #1 / #3: there is no bc1_* asset)
                hud_config: "hudConfig",
                game_tips: "Menu/GameTips/GameTips",
                minimap_icons: "menu/minimap/icons0",
                minimap_icons_data: "menu/minimap/icons_data",
                kit_count: 5,
                accent_hex: "#e0a82e",
            },
        ];
        Self {
            specs,
            installed_mask: installed_mask | ModeId::Bfbc2.bit(),
        }
    }

    #[must_use]
    pub fn spec(&self, id: ModeId) -> &ModeSpec {
        &self.specs[id as usize]
    }

    #[must_use]
    pub const fn installed_mask(&self) -> u32 {
        self.installed_mask
    }

    #[must_use]
    pub const fn is_installed(&self, id: ModeId) -> bool {
        (self.installed_mask & id.bit()) != 0
    }

    /// Resolve a requested mode; if not installed, safely falls back to BFBC2.
    #[must_use]
    pub fn resolve_request(&self, requested: ModeId) -> ModeId {
        if self.is_installed(requested) {
            requested
        } else {
            ModeId::Bfbc2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_byte_labels_match_vietnam_length() {
        let table = ModeTable::new(0x0F);
        assert_eq!(&table.spec(ModeId::Vietnam).label_8, b"BFBC2Nam");
        assert_eq!(&table.spec(ModeId::Bf1943).label_8, b"BFBC2143");
        assert_eq!(&table.spec(ModeId::Bfbc1).label_8, b"BFBC2BC1");
    }

    /// The menu config each era's engine-mode-1 picker is pointed at must be a partition its main
    /// menu stack holds: Vietnam stock Package's nam_menuConfig, BF1943 its pacific_menuConfig,
    /// BFBC1 stock menuConfig (there is no bc1_menuConfig).
    #[test]
    fn menu_configs_are_names_the_stacks_hold() {
        let t = ModeTable::new(0x0F);
        assert_eq!(t.spec(ModeId::Bfbc2).menu_config, "menuConfig");
        assert_eq!(t.spec(ModeId::Vietnam).menu_config, "nam_menuConfig");
        assert_eq!(t.spec(ModeId::Bf1943).menu_config, "pacific_menuConfig");
        assert_eq!(t.spec(ModeId::Bfbc1).menu_config, "menuConfig");
        for id in ModeId::HUB_ORDER {
            assert!(
                t.spec(id).menu_config.len() < 31,
                "fits the host's 32-byte name buffer"
            );
        }
    }

    /// The names an era's engine-mode-1 sites are pointed at exist in its content (CA0 #1 / #3).
    #[test]
    fn hud_tips_and_icons_are_names_the_content_holds() {
        let t = ModeTable::new(0x0F);
        let bc1 = t.spec(ModeId::Bfbc1);
        assert_eq!(
            (bc1.hud_config, bc1.game_tips),
            ("hudConfig", "Menu/GameTips/GameTips")
        );
        assert_eq!(
            (bc1.minimap_icons, bc1.minimap_icons_data),
            ("menu/minimap/icons0", "menu/minimap/icons_data")
        );
        let ww2 = t.spec(ModeId::Bf1943);
        assert_eq!(
            (ww2.hud_config, ww2.game_tips),
            ("hudConfig", "Menu/GameTips/pacific_GameTips")
        );
        assert_eq!(
            (ww2.minimap_icons, ww2.minimap_icons_data),
            ("menu/minimap/icons0", "menu/minimap/icons_data")
        );
        // never Vietnam's assets, which ww2_common also carries under the mode-1 names
        let nam = t.spec(ModeId::Vietnam);
        assert_ne!(ww2.hud_config, nam.hud_config);
        assert_ne!(ww2.minimap_icons, nam.minimap_icons);
        assert_ne!(ww2.minimap_icons_data, nam.minimap_icons_data);
        for id in ModeId::HUB_ORDER {
            let s = t.spec(id);
            assert!(
                s.hud_config.len() < 63
                    && s.minimap_icons.len() < 63
                    && s.minimap_icons_data.len() < 63
            );
        }
    }

    #[test]
    fn level_tags_parse_like_the_exe_with_the_era_tags() {
        assert_eq!(ModeId::from_level_tag("BC2"), Some(ModeId::Bfbc2));
        assert_eq!(ModeId::from_level_tag("vietnam"), Some(ModeId::Vietnam));
        assert_eq!(ModeId::from_level_tag("PACIFIC"), Some(ModeId::Bf1943));
        assert_eq!(ModeId::from_level_tag("Bc1"), Some(ModeId::Bfbc1));
        assert_eq!(ModeId::from_level_tag("BFBC1"), Some(ModeId::Bfbc1));
        for other in ["", "BC", "BC2 ", "VIETNAMX", "WW2"] {
            assert_eq!(ModeId::from_level_tag(other), None, "{other:?}");
        }
    }

    #[test]
    fn uninstalled_mode_falls_back_to_bfbc2() {
        let table = ModeTable::new(ModeId::Bfbc2.bit() | ModeId::Vietnam.bit());
        assert_eq!(table.resolve_request(ModeId::Vietnam), ModeId::Vietnam);
        assert_eq!(table.resolve_request(ModeId::Bfbc1), ModeId::Bfbc2);
        assert_eq!(table.spec(ModeId::Bfbc1).kit_count, 5);
    }

    /// The Pacific War uses BFBC2's four kit classes a side (the user, 2026-11-28; contradiction K29).
    #[test]
    fn kit_counts_per_era() {
        let t = ModeTable::new(0x0F);
        let ids = [
            ModeId::Bfbc2,
            ModeId::Vietnam,
            ModeId::Bf1943,
            ModeId::Bfbc1,
        ];
        let counts: Vec<u8> = ids.into_iter().map(|id| t.spec(id).kit_count).collect();
        assert_eq!(counts, [4, 4, 4, 5]);
    }
}
