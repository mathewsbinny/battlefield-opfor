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

/// A playable era as the player picks it (BF43-ERA-02): what Setup installs, the launcher lists and the career is
/// kept under. Every era runs on one native engine mode ([`EraId::mode`]); BF1943+ (`bf1943plus`) is its own era on
/// BF1943's engine mode, an overlay module on BF1943 Vanilla's ([`EraId::base`]): its module holds only the bundles
/// it changes, and every other bundle is read from Vanilla's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EraId {
    Bfbc2,
    Vietnam,
    /// BF1943 Vanilla: BF1943's own three kits and weapon values (BF43-ERA-01).
    Bf1943,
    /// BF1943+: the Pacific War's four kits a side, the rebuild's BFBC2-convention weapon values, BFBC2's deploy
    /// screen; an overlay on [`EraId::Bf1943`] (BF43-ERA-02).
    Bf1943Plus,
    Bfbc1,
}

impl EraId {
    /// Every era, in the launcher's blade order (BF1943+ next to BF1943).
    pub const ALL: [EraId; 5] = [
        EraId::Bf1943,
        EraId::Bf1943Plus,
        EraId::Vietnam,
        EraId::Bfbc1,
        EraId::Bfbc2,
    ];

    /// The era a native engine mode runs by default (BF1943's is Vanilla).
    #[must_use]
    pub const fn of_mode(mode: ModeId) -> Self {
        match mode {
            ModeId::Bfbc2 => Self::Bfbc2,
            ModeId::Vietnam => Self::Vietnam,
            ModeId::Bf1943 => Self::Bf1943,
            ModeId::Bfbc1 => Self::Bfbc1,
        }
    }

    /// The native engine mode the era runs on.
    #[must_use]
    pub const fn mode(self) -> ModeId {
        match self {
            Self::Bfbc2 => ModeId::Bfbc2,
            Self::Vietnam => ModeId::Vietnam,
            Self::Bf1943 | Self::Bf1943Plus => ModeId::Bf1943,
            Self::Bfbc1 => ModeId::Bfbc1,
        }
    }

    /// The era's id: its module folder (`modules/<slug>`), `launch.ini`'s `mode=` and the manifest's `id`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Bfbc2 => "bfbc2",
            Self::Vietnam => "vietnam",
            Self::Bf1943 => "bf1943",
            Self::Bf1943Plus => "bf1943plus",
            Self::Bfbc1 => "bfbc1",
        }
    }

    /// The name the launcher and the server browser show.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Bfbc2 => "Battlefield: Bad Company 2",
            Self::Vietnam => "BFBC2: Vietnam",
            Self::Bf1943 => "Battlefield 1943",
            Self::Bf1943Plus => "Battlefield 1943+",
            Self::Bfbc1 => "Battlefield: Bad Company",
        }
    }

    /// The era an overlay era sits on (its module holds only what it changes), or `None`.
    #[must_use]
    pub const fn base(self) -> Option<Self> {
        match self {
            Self::Bf1943Plus => Some(Self::Bf1943),
            _ => None,
        }
    }

    /// The era's module layers, the top first: an overlay era's own, then its base's.
    #[must_use]
    pub fn layers(self) -> Vec<Self> {
        let mut out = vec![self];
        let mut e = self;
        while let Some(b) = e.base() {
            out.push(b);
            e = b;
        }
        out
    }

    /// The era's kit set (`opfor_vfs::kitsets`): BF1943 Vanilla's or the Pacific War's; `None` for the eras whose
    /// kits are their content's own.
    #[must_use]
    pub const fn kit_set(self) -> Option<&'static str> {
        match self {
            Self::Bf1943 => Some(crate::kitsets::BF1943_VANILLA),
            Self::Bf1943Plus => Some(crate::kitsets::BF1943_PACIFIC),
            _ => None,
        }
    }

    /// The era's career folder under `user/` (stats, awards); `None` for BFBC2 and Vietnam, which keep `user/`
    /// itself. BF1943+ has its own career, apart from Vanilla's (the Pacific awards decisions, 2026-11-15).
    #[must_use]
    pub const fn career_dir(self) -> Option<&'static str> {
        match self {
            Self::Bfbc2 | Self::Vietnam => None,
            Self::Bf1943 => Some("bf1943"),
            Self::Bf1943Plus => Some("bf1943plus"),
            Self::Bfbc1 => Some("bfbc1"),
        }
    }

    /// Parse an era id: BF1943+'s (`bf1943plus`, `bf1943+`, `1943plus`) or any [`ModeId::from_id`] name (its default
    /// era).
    #[must_use]
    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bf1943plus" | "bf1943+" | "1943plus" | "1943+" => Some(Self::Bf1943Plus),
            other => ModeId::from_id(other).map(Self::of_mode),
        }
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
                // BF1943 Vanilla's kit set: BF1943's own three kits a side (Infantry, Rifleman, Scout; the user's
                // baseline of 2026-12-04), read from its data (BF43-FIX-03). BF1943+ runs on this engine mode with
                // the Pacific War's four ([`ModeTable::apply_era`], BF43-ERA-02)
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

    /// The engine mode's kit count set from the era that runs on it (BF43-ERA-02): BF1943 Vanilla's three or
    /// BF1943+'s four; the other eras keep theirs.
    pub fn apply_era(&mut self, era: EraId) {
        if let Some(set) = era.kit_set().and_then(crate::kitsets::by_id) {
            self.set_kit_count(era.mode(), set.kit_count());
        }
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
        // BF1943+ runs on BF1943's engine mode with the Pacific War's four kits (BF43-ERA-02)
        let mut plus = ModeTable::new(0x0F);
        plus.apply_era(EraId::Bf1943Plus);
        assert_eq!(plus.spec(ModeId::Bf1943).kit_count, 4);
        plus.apply_era(EraId::Bf1943);
        assert_eq!(plus.spec(ModeId::Bf1943).kit_count, 3);
        plus.apply_era(EraId::Vietnam);
        assert_eq!(plus.spec(ModeId::Vietnam).kit_count, 4);
    }

    /// BF43-ERA-02: BF1943+ is its own era on BF1943's engine mode, layered on Vanilla, with its own career.
    #[test]
    fn bf1943_plus_is_an_overlay_era_on_bf1943() {
        assert_eq!(EraId::from_id("bf1943plus"), Some(EraId::Bf1943Plus));
        assert_eq!(EraId::from_id("BF1943+"), Some(EraId::Bf1943Plus));
        assert_eq!(EraId::from_id("bf1943"), Some(EraId::Bf1943));
        assert_eq!(EraId::from_id("pacific"), Some(EraId::Bf1943));
        assert_eq!(EraId::from_id("nam"), Some(EraId::Vietnam));
        assert_eq!(EraId::from_id("bf1943-plus"), None);
        // the engine mode id keeps knowing four modes only
        assert_eq!(ModeId::from_id("bf1943plus"), None);
        assert_eq!(EraId::Bf1943Plus.mode(), ModeId::Bf1943);
        assert_eq!(EraId::Bf1943Plus.base(), Some(EraId::Bf1943));
        assert_eq!(
            EraId::Bf1943Plus.layers(),
            [EraId::Bf1943Plus, EraId::Bf1943]
        );
        assert_eq!(EraId::Bf1943.layers(), [EraId::Bf1943]);
        assert_eq!(EraId::Bf1943.kit_set(), Some("bf1943-vanilla"));
        assert_eq!(EraId::Bf1943Plus.kit_set(), Some("bf1943-pacific"));
        assert_ne!(EraId::Bf1943.career_dir(), EraId::Bf1943Plus.career_dir());
        for e in EraId::ALL {
            assert_eq!(EraId::from_id(e.slug()), Some(e));
            assert_eq!(EraId::of_mode(e.mode()).mode(), e.mode());
        }
        for m in ModeId::HUB_ORDER {
            assert_eq!(EraId::of_mode(m).mode(), m);
            assert_eq!(EraId::of_mode(m).base(), None);
        }
    }
}
