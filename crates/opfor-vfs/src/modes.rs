//! 4-Mode engine table generalizing OPFOR's game-mode architecture across:
//! - Mode 0: Battlefield: Bad Company 2 (`BC2`, label `BFBC2`)
//! - Mode 1: BFBC2: Vietnam (`VIETNAM`, label `BFBC2Nam`)
//! - Mode 2: Battlefield 1943 (`PACIFIC`, label `BFBC2143`)
//! - Mode 3: Battlefield: Bad Company 1 (`BC1`, label `BFBC2Beach`)
//!
//! Native engine eras (`GM2`, spec `engine/eras.md` `ERA-NAT-1` / `ERA-N-8`): `UiManager+0xC8C8C`
//! holds the native era index `0..3`, and `era_table.rs` supplies per-era labels, resource names,
//! tags, and menu-tracker pages from the host era table.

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

    /// Parse from `changeGameMod` / `opforEnterMode` numeric argument (`ERA-NAT-1` / `ERA-RISK-4`).
    #[must_use]
    pub fn from_menu_code(code: i32) -> Self {
        match code {
            0 => Self::Bfbc2,
            1 => Self::Vietnam,
            2 => Self::Bf1943,
            3 | 4 => Self::Bfbc1, // native 3; keeps legacy 4 compatibility
            _ => Self::Bfbc2,
        }
    }

    /// Bitmask bit used in `extern.opforInstalledModes`.
    #[must_use]
    pub const fn bit(self) -> u32 {
        1u32 << (self as u32)
    }

    /// Native `BFBC2Game.exe` `UiManager+0xC8C8C` engine mode (`0..3`, `ERA-NAT-1` / `GM2`).
    #[must_use]
    pub const fn engine_mode(self) -> i32 {
        self as i32
    }
}

/// Static per-mode specification for `opfor-host` (`era_table.rs`) and the 4-Blade Hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeSpec {
    pub id: ModeId,
    pub slug: &'static str,
    pub display_name: &'static str,
    pub matchmaking_mod_id: &'static str,
    /// Native `gameModChange` frame label (`"BFBC2"`, `"BFBC2Nam"`, `"BFBC2143"`, `"BFBC2Beach"`).
    pub label: &'static str,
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
                label: "BFBC2",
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
                label: "BFBC2Nam",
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
                label: "BFBC2143",
                menu_config: "pacific_menuConfig",
                hud_config: "pacific_hudConfig",
                game_tips: "Menu/GameTips/pacific_GameTips",
                minimap_icons: "menu/minimap/icons_pacific0",
                minimap_icons_data: "menu/minimap/icons_pacific_data",
                // BF1943 Vanilla's kit set (the default): BF1943's own three kits a side (Infantry, Rifleman, Scout;
                // the user's baseline of 2026-12-04), read from its data (BF43-FIX-03); an install with the Pacific
                // War's set has four ([`ModeTable::apply_installed_kit_set`], BF43-SETUP-03)
                kit_count: crate::kitsets::bf1943_vanilla().kit_count(),
                accent_hex: "#3ba6a8",
            },
            ModeSpec {
                id: ModeId::Bfbc1,
                slug: "bfbc1",
                display_name: "Battlefield: Bad Company",
                matchmaking_mod_id: "BC1",
                label: "BFBC2Beach",
                menu_config: "bc1_menuConfig",
                hud_config: "bc1_hudConfig",
                game_tips: "Menu/GameTips/bc1_GameTips",
                minimap_icons: "menu/minimap/icons_bc10",
                minimap_icons_data: "menu/minimap/icons_bc1_data",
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

    /// The kits a team of mode `id` offers set to `n` (BF1943's follow its installed kit set, BF43-SETUP-03).
    pub fn set_kit_count(&mut self, id: ModeId, n: u8) {
        self.specs[id as usize].kit_count = n;
    }

    /// BF1943's kit count set from the kit set installed under `root` (`modules/bf1943/manifest.toml`).
    pub fn apply_installed_kit_set(&mut self, root: &std::path::Path) {
        let n = crate::kitsets::by_id(crate::kitsets::installed_bf1943(root))
            .map_or(3, |s| s.kit_count());
        self.set_kit_count(ModeId::Bf1943, n);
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
    fn native_era_labels_and_engine_modes() {
        let table = ModeTable::new(0x0F);
        assert_eq!(table.spec(ModeId::Bfbc2).label, "BFBC2");
        assert_eq!(table.spec(ModeId::Vietnam).label, "BFBC2Nam");
        assert_eq!(table.spec(ModeId::Bf1943).label, "BFBC2143");
        assert_eq!(table.spec(ModeId::Bfbc1).label, "BFBC2Beach");
        assert_eq!(ModeId::Bfbc2.engine_mode(), 0);
        assert_eq!(ModeId::Vietnam.engine_mode(), 1);
        assert_eq!(ModeId::Bf1943.engine_mode(), 2);
        assert_eq!(ModeId::Bfbc1.engine_mode(), 3);
        assert_eq!(ModeId::from_menu_code(0), ModeId::Bfbc2);
        assert_eq!(ModeId::from_menu_code(1), ModeId::Vietnam);
        assert_eq!(ModeId::from_menu_code(2), ModeId::Bf1943);
        assert_eq!(ModeId::from_menu_code(3), ModeId::Bfbc1);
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
        assert_eq!(t.spec(ModeId::Bfbc1).menu_config, "bc1_menuConfig");
        for id in ModeId::HUB_ORDER {
            assert!(
                t.spec(id).menu_config.len() < 31,
                "fits the host's 32-byte name buffer"
            );
        }
    }

    /// Each era names its own registered GM3 HUD config, tips, and minimap icon set (`ERA-SITE-2`).
    #[test]
    fn hud_tips_and_icons_are_names_the_content_holds() {
        let t = ModeTable::new(0x0F);
        let bc1 = t.spec(ModeId::Bfbc1);
        assert_eq!(
            (bc1.hud_config, bc1.game_tips),
            ("bc1_hudConfig", "Menu/GameTips/bc1_GameTips")
        );
        assert_eq!(
            (bc1.minimap_icons, bc1.minimap_icons_data),
            ("menu/minimap/icons_bc10", "menu/minimap/icons_bc1_data")
        );
        let ww2 = t.spec(ModeId::Bf1943);
        assert_eq!(
            (ww2.hud_config, ww2.game_tips),
            ("pacific_hudConfig", "Menu/GameTips/pacific_GameTips")
        );
        assert_eq!(
            (ww2.minimap_icons, ww2.minimap_icons_data),
            (
                "menu/minimap/icons_pacific0",
                "menu/minimap/icons_pacific_data"
            )
        );
        let nam = t.spec(ModeId::Vietnam);
        assert_ne!(ww2.hud_config, nam.hud_config);
        assert_ne!(ww2.minimap_icons, nam.minimap_icons);
        assert_ne!(ww2.minimap_icons_data, nam.minimap_icons_data);
        assert_ne!(bc1.hud_config, nam.hud_config);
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

    /// BF1943 Vanilla has BF1943's own three kits a side (the user's baseline of 2026-12-04; it supersedes the
    /// Pacific War's four, contradiction K29), from its kit set (BF43-FIX-03).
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
        assert_eq!(counts, [4, 4, 3, 5]);
    }
}
