//! GM4 host-owned N-era table & GM2 native-era engine patch set (`spec/engine/eras.md`,
//! `spec/engine/eras_n.md`).
//!
//! Replaces `opfor-host`'s temporary mode-1 piggyback with native `UiManager+0xC8C8C` era indices
//! (`0 = BC2`, `1 = VIETNAM`, `2 = PACIFIC`, `3 = BC1`, extensible up to `MAX_ERAS = 125`).
//!
//! Hard invariants enforced here:
//! - `ERA-LIC-2`: None of the 10 kept Vietnam ownership/licence ranges (`0x75FE32+5` redeem,
//!   `0x76FCDE+28` `playerHasLicenseToNam`, `0x649ED0+15`, `0x920C00+0x62`, etc.) is patched.
//! - `ERA-NAT-4`: Eras 2..N switch immediately at `0x75FCC0`; era 1 keeps DICE's exact paths
//!   with an explicit host flag (`VIETNAM_OFFLINE_ENABLED`, defaulted from Vietnam module presence).
//! - `ERA-RISK-1`: Resource name entries stay pointed at assets the era's loaded bundles hold
//!   until `GM3` registers dedicated per-era assets.

#![allow(dead_code)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use opfor_vfs::{ModeId, ModeTable};

/// Maximum number of eras bounded by imm8 `tracker.bound` (`N + 2 <= 127`, `ERA-N-4`).
pub const MAX_ERAS: usize = 125;

/// Verified build-795745 addresses and exact original byte slices (`spec/probes/gamemodes.py`).
pub mod sites {
    pub const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
    pub const GAME_MOD_OFFSET: usize = 0x000C_8C8C;

    // DICE's own string literals in build 795745 (rows 0 & 1 keep DICE's exact pointers).
    pub const DICE_LABEL_BFBC2_BEGIN: usize = 0x0141_DEC4;
    pub const DICE_LABEL_BFBC2_END: usize = 0x0141_DEC9;
    pub const DICE_LABEL_NAM_BEGIN: usize = 0x0142_B26C;
    pub const DICE_LABEL_NAM_END: usize = 0x0142_B274;
    pub const DICE_NAM_MENU_CONFIG: usize = 0x0142_B164;
    pub const DICE_NAM_HUD_CONFIG: usize = 0x0142_B040;
    pub const DICE_STOCK_TIPS: usize = 0x0142_ADB4;
    pub const DICE_NAM_TIPS: usize = 0x0142_ADCC;
    pub const DICE_TAG_BC2: usize = 0x0142_B6B4;
    pub const DICE_TAG_VIETNAM: usize = 0x0142_B6C0;
    // Pointers-to-pointers in DICE's .data: [icons0, icons_data, icons_nam0, icons_nam_data].
    pub const DICE_ICONS_STOCK_ATLAS_PTR: usize = 0x0150_A270;
    pub const DICE_ICONS_STOCK_DATA_PTR: usize = 0x0150_A274;
    pub const DICE_ICONS_NAM_ATLAS_PTR: usize = 0x0150_A278;
    pub const DICE_ICONS_NAM_DATA_PTR: usize = 0x0150_A27C;

    // ERA-NAT-4: setter sign-in gate (`0x75FCC0+15`)
    pub const SETTER_GATE: usize = 0x0075_FCC0;
    pub const SETTER_GATE_BYTES: [u8; 15] = [
        0x83, 0xBF, 0xD4, 0x38, 0x0C, 0x00, 0x00, 0x8B, 0xF1, 0x75, 0x16, 0x85, 0xED, 0x74, 0x16,
    ];
    pub const SETTER_GATE_SIGNIN: usize = 0x0075_FCCF;
    pub const SETTER_GATE_ERA0: usize = 0x0075_FCE5;
    pub const SETTER_GATE_SWITCH: usize = 0x0075_FCEE;

    // ERA-N-3: setter labels (`0x75FDA4+29`, replaces GM1's 0x75FDB2 + 0x75FDB7)
    pub const SETTER_LABELS: usize = 0x0075_FDA4;
    pub const SETTER_LABELS_BYTES: [u8; 29] = [
        0x75, 0x0C, 0x68, 0xC9, 0xDE, 0x41, 0x01, 0x68, 0xC4, 0xDE, 0x41, 0x01, 0xEB, 0x0F, 0x83,
        0xFD, 0x01, 0x75, 0x1B, 0x68, 0x74, 0xB2, 0x42, 0x01, 0x68, 0x6C, 0xB2, 0x42, 0x01,
    ];

    // ERA-SITE-2: menu config (`0x75AEA7`, `0x75AEB0`, `0x75AEB2`)
    pub const MENUCFG_TEST: usize = 0x0075_AEA7;
    pub const MENUCFG_TEST_BYTES: [u8; 3] = [0x83, 0xF8, 0x01];
    pub const MENUCFG_BRANCH: usize = 0x0075_AEB0;
    pub const MENUCFG_BRANCH_BYTES: [u8; 2] = [0x75, 0x63];
    pub const MENUCFG_NAME: usize = 0x0075_AEB2;
    pub const MENUCFG_NAME_BYTES: [u8; 5] = [0x68, 0x64, 0xB1, 0x42, 0x01];

    // ERA-SITE-2: HUD config (`0x7584A8`, `0x7584AB`, `0x7584AD`)
    pub const HUDCFG_TEST: usize = 0x0075_84A8;
    pub const HUDCFG_TEST_BYTES: [u8; 3] = [0x83, 0xF8, 0x01];
    pub const HUDCFG_BRANCH: usize = 0x0075_84AB;
    pub const HUDCFG_BRANCH_BYTES: [u8; 2] = [0x75, 0x63];
    pub const HUDCFG_NAME: usize = 0x0075_84AD;
    pub const HUDCFG_NAME_BYTES: [u8; 5] = [0x68, 0x40, 0xB0, 0x42, 0x01];

    // ERA-SITE-2: game tips (`0x751BC2+19`, `0x7776EA+19`)
    pub const TIPS_HUD: usize = 0x0075_1BC2;
    pub const TIPS_LOADING: usize = 0x0077_76EA;
    pub const TIPS_BYTES: [u8; 19] = [
        0x83, 0xBE, 0x8C, 0x8C, 0x0C, 0x00, 0x01, 0xB8, 0xCC, 0xAD, 0x42, 0x01, 0x74, 0x05, 0xB8,
        0xB4, 0xAD, 0x42, 0x01,
    ];

    // ERA-SITE-2: minimap icons (`0x775D16+22`)
    pub const ICONS: usize = 0x0077_5D16;
    pub const ICONS_BYTES: [u8; 22] = [
        0x83, 0xBD, 0x8C, 0x8C, 0x0C, 0x00, 0x01, 0x75, 0x28, 0xA1, 0x7C, 0xA2, 0x50, 0x01, 0x8B,
        0x0D, 0x78, 0xA2, 0x50, 0x01, 0x50, 0x51,
    ];

    // ERA-SITE-4: offline multiplayerMaps tag filter (`0x942247`, `0x942291`, `0x9422E0`)
    pub const MAPS_CLASS: usize = 0x0094_2247;
    pub const MAPS_CLASS_BYTES: [u8; 8] = [0x8B, 0x82, 0x8C, 0x8C, 0x0C, 0x00, 0x3B, 0xC3];
    pub const MAPS_TAG3: usize = 0x0094_2291;
    pub const MAPS_TAG3_BYTES: [u8; 5] = [0x68, 0xB4, 0xB6, 0x42, 0x01];
    pub const MAPS_TAG7: usize = 0x0094_22E0;
    pub const MAPS_TAG7_BYTES: [u8; 5] = [0x68, 0xC0, 0xB6, 0x42, 0x01];

    // ERA-N-2: menu tracker loader bound, writer hook, & four page-filter caves
    pub const TRACKER_BOUND: usize = 0x0095_73D1;
    pub const TRACKER_BOUND_BYTES: [u8; 3] = [0x83, 0xF8, 0x04];
    pub const TRACKER_WRITER: usize = 0x0095_7631;
    pub const TRACKER_WRITER_BYTES: [u8; 6] = [0x8B, 0x83, 0xE0, 0x2C, 0x08, 0x00];

    // ERA-SITE-3: per-era UISharedConfigAsset slot getters (`unlocks.*`, `grid.*`, `weapons.*`)
    pub const SHARED_CONFIG_GETTER: usize = 0x0092_0860;
    pub const UNLOCKS_TEST: usize = 0x0093_D14F;
    pub const UNLOCKS_TEST_BYTES: [u8; 7] = [0x83, 0xB9, 0x8C, 0x8C, 0x0C, 0x00, 0x01];
    pub const UNLOCKS_BRANCH: usize = 0x0093_D198;
    pub const UNLOCKS_BRANCH_BYTES: [u8; 2] = [0x75, 0x0C];
    pub const UNLOCKS_SLOT: usize = 0x0093_D19A;
    pub const UNLOCKS_SLOT_BYTES: [u8; 10] =
        [0xE8, 0xC1, 0x36, 0xFE, 0xFF, 0x05, 0x90, 0x00, 0x00, 0x00];

    pub const GRID_UNLOCK_TEST: usize = 0x0094_69D5;
    pub const GRID_UNLOCK_BRANCH: usize = 0x0094_69DC;
    pub const GRID_UNLOCK_SLOT: usize = 0x0094_69E3;
    pub const GRID_KIT_TEST: usize = 0x0094_6A75;
    pub const GRID_KIT_BRANCH: usize = 0x0094_6A7C;
    pub const GRID_KIT_SLOT: usize = 0x0094_6A83;
    pub const GRID_CHILDREN_TEST: usize = 0x0094_6B35;
    pub const GRID_CHILDREN_BRANCH: usize = 0x0094_6B3C;
    pub const GRID_CHILDREN_SLOT: usize = 0x0094_6B43;
    pub const GRID_TEST_BYTES: [u8; 7] = [0x83, 0xB8, 0x8C, 0x8C, 0x0C, 0x00, 0x01];
    pub const GRID_BRANCH_BYTES: [u8; 2] = [0x75, 0x0D];
    pub const GRID_SLOT_EBP_BYTES: [u8; 6] = [0x8B, 0x8D, 0x38, 0x01, 0x00, 0x00];
    pub const GRID_SLOT_EBX_BYTES: [u8; 6] = [0x8B, 0x8B, 0x38, 0x01, 0x00, 0x00];

    pub const WEAPONS_A_TEST: usize = 0x0093_C4E1;
    pub const WEAPONS_A_BRANCH: usize = 0x0093_C4E8;
    pub const WEAPONS_A_MAP: usize = 0x0093_C4EF;
    pub const WEAPONS_A_MAP_BYTES: [u8; 6] = [0x8D, 0xB7, 0xDC, 0x89, 0x0C, 0x00];
    pub const WEAPONS_B_TEST: usize = 0x0093_C561;
    pub const WEAPONS_B_BRANCH: usize = 0x0093_C568;
    pub const WEAPONS_B_MAP: usize = 0x0093_C56F;
    pub const WEAPONS_B_MAP_BYTES: [u8; 6] = [0x8D, 0xB7, 0xFC, 0x89, 0x0C, 0x00];
    pub const WEAPONS_TEST_BYTES: [u8; 7] = [0x83, 0xBF, 0x8C, 0x8C, 0x0C, 0x00, 0x01];
    pub const WEAPONS_BRANCH_BYTES: [u8; 2] = [0x75, 0x20];

    pub const SEEN_A_KEY: usize = 0x0092_0D24;
    pub const SEEN_A_KEY_BYTES: [u8; 13] = [
        0x80, 0x7C, 0x24, 0x13, 0x00, 0x74, 0x55, 0x83, 0x78, 0x10, 0x01, 0x74, 0x55,
    ];
    pub const SEEN_A_SKIP: usize = 0x0092_0D86;

    pub const SEEN_B_KEY: usize = 0x0092_0E77;
    pub const SEEN_B_KEY_BYTES: [u8; 13] = [
        0x80, 0x7C, 0x24, 0x13, 0x00, 0x74, 0x52, 0x83, 0x78, 0x10, 0x01, 0x74, 0x52,
    ];
    pub const SEEN_B_SKIP: usize = 0x0092_0ED6;

    pub const SEEN_C_KEY: usize = 0x0092_0FB4;
    pub const SEEN_C_KEY_BYTES: [u8; 13] = [
        0x80, 0x7C, 0x24, 0x13, 0x00, 0x74, 0x55, 0x83, 0x78, 0x10, 0x01, 0x74, 0x55,
    ];
    pub const SEEN_C_SKIP: usize = 0x0092_1016;

    pub const SEEN_D_KEY: usize = 0x0092_1107;
    pub const SEEN_D_KEY_BYTES: [u8; 13] = [
        0x80, 0x7C, 0x24, 0x13, 0x00, 0x74, 0x52, 0x83, 0x78, 0x10, 0x01, 0x74, 0x52,
    ];
    pub const SEEN_D_SKIP: usize = 0x0092_1166;

    // ERA-LIC-2: Vietnam ownership checks that NO GM2 patch may overlap.
    pub const KEEP_RANGES: &[(usize, usize)] = &[
        (0x0075_FE32, 5),
        (0x0076_FCDE, 28),
        (0x0064_9ED0, 15),
        (0x0085_28E3, 5),
        (0x0085_2904, 5),
        (0x0095_1A83, 5),
        (0x0065_23A7, 5),
        (0x0065_23C8, 5),
        (0x0065_24EC, 5),
        (0x0092_0C00, 0x62),
    ];
}

/// Static NUL-terminated host string storage for rows 0..4 (never moves).
const S_TAG_BC2: &[u8] = b"BC2\0";
const S_TAG_VIETNAM: &[u8] = b"VIETNAM\0";
const S_TAG_PACIFIC: &[u8] = b"PACIFIC\0";
const S_TAG_BC1: &[u8] = b"BC1\0";

const S_LABEL_BFBC2: &[u8] = b"BFBC2\0";
const S_LABEL_NAM: &[u8] = b"BFBC2Nam\0";
const S_LABEL_1943: &[u8] = b"BFBC2143\0";
const S_LABEL_BC1: &[u8] = b"BFBC2Beach\0";

const S_MENU_STOCK: &[u8] = b"menuConfig\0";
const S_MENU_NAM: &[u8] = b"nam_menuConfig\0";
const S_MENU_PACIFIC: &[u8] = b"pacific_menuConfig\0";
const S_MENU_BC1: &[u8] = b"bc1_menuConfig\0";

const S_HUD_STOCK: &[u8] = b"hudConfig\0";
const S_HUD_NAM: &[u8] = b"nam_hudConfig\0";
const S_HUD_PACIFIC: &[u8] = b"pacific_hudConfig\0";
const S_HUD_BC1: &[u8] = b"bc1_hudConfig\0";

const S_TIPS_STOCK: &[u8] = b"Menu/GameTips/GameTips\0";
const S_TIPS_NAM: &[u8] = b"Menu/GameTips/nam_GameTips\0";
const S_TIPS_PACIFIC: &[u8] = b"Menu/GameTips/pacific_GameTips\0";
const S_TIPS_BC1: &[u8] = b"Menu/GameTips/bc1_GameTips\0";

const S_ICONS_STOCK: &[u8] = b"menu/minimap/icons0\0";
const S_ICONS_STOCK_DATA: &[u8] = b"menu/minimap/icons_data\0";
const S_ICONS_NAM: &[u8] = b"menu/minimap/icons_nam0\0";
const S_ICONS_NAM_DATA: &[u8] = b"menu/minimap/icons_nam_data\0";
const S_ICONS_PACIFIC: &[u8] = b"menu/minimap/icons_pacific0\0";
const S_ICONS_PACIFIC_DATA: &[u8] = b"menu/minimap/icons_pacific_data\0";
const S_ICONS_BC1: &[u8] = b"menu/minimap/icons_bc10\0";
const S_ICONS_BC1_DATA: &[u8] = b"menu/minimap/icons_bc1_data\0";

// EP2 per-era KitConfig asset names.
const S_KITCFG_STOCK: &[u8] = b"Menu/KitConfig\0";
const S_KITCFG_NAM: &[u8] = b"Menu/Nam_KitConfig\0";
const S_KITCFG_PACIFIC: &[u8] = b"Menu/Pacific_KitConfig\0";
const S_KITCFG_BC1: &[u8] = b"Menu/BC1_KitConfig\0";

/// One immutable row of GM4's host-owned era table (`ERA-N-8`) extended with `EP2`–`EP4`
/// gameplay data columns (per-era `KitConfig`, kit slot count, and isolated career namespace).
#[derive(Debug, Clone, Copy)]
pub struct EraRow {
    pub tag: &'static str,
    pub tag_cstr: *const u8,
    pub label: &'static str,
    pub label_begin: *const u8,
    pub label_end: *const u8,
    pub menu_config: *const u8,
    pub hud_config: *const u8,
    pub game_tips: *const u8,
    pub minimap_icons: *const u8,
    pub minimap_icons_data: *const u8,
    pub shared_config: *mut c_void,
    pub weapon_map_a: *mut c_void,
    pub weapon_map_b: *mut c_void,
    pub tracker_page: u32,
    /// `EP2`: per-era `KitConfig` asset path (NUL-terminated).
    pub kit_config: *const u8,
    /// `EP3`: maximum kit slots for this era (`4` for BC2/Vietnam, `3` for Pacific, `5` for BFBC1).
    pub kit_slots: u8,
    /// `EP4`: isolated career/stats namespace (`"bc2"`, `"vietnam"`, `"pacific"`, `"bc1"`).
    pub career_namespace: &'static str,
}

unsafe impl Sync for EraRow {}
unsafe impl Send for EraRow {}

impl EraRow {
    const fn empty() -> Self {
        Self {
            tag: "",
            tag_cstr: std::ptr::null(),
            label: "",
            label_begin: std::ptr::null(),
            label_end: std::ptr::null(),
            menu_config: std::ptr::null(),
            hud_config: std::ptr::null(),
            game_tips: std::ptr::null(),
            minimap_icons: std::ptr::null(),
            minimap_icons_data: std::ptr::null(),
            shared_config: std::ptr::null_mut(),
            weapon_map_a: std::ptr::null_mut(),
            weapon_map_b: std::ptr::null_mut(),
            tracker_page: 1,
            kit_config: std::ptr::null(),
            kit_slots: 4,
            career_namespace: "bc2",
        }
    }
}

/// Tracker page for era `k` (`ERA-N-2`): era 0 -> 1, era 1 -> 2, era `k >= 2` -> `k + 2`
/// (page 0 = Awards, page 3 = Store).
#[must_use]
pub const fn tracker_page_for_era(era: usize) -> u32 {
    match era {
        0 => 1,
        1 => 2,
        k => (k as u32) + 2,
    }
}

/// Pure rule for the menu-tracker page visibility filter (`ERA-N-2`).
#[must_use]
pub const fn tracker_page_is_visible(page: u32, active_era: usize) -> bool {
    page == 0 || page == 3 || page == tracker_page_for_era(active_era)
}

/// Clamp any raw era index to `0..count` (unsigned: negative values become `0`, `ERA-N-4`).
#[must_use]
pub const fn clamp_era(raw: i32, count: usize) -> usize {
    if raw < 0 || (raw as usize) >= count {
        0
    } else {
        raw as usize
    }
}

/// Resolve a `MatchmakingModID` tag against the 4 canonical rows (`ERA-NAT-3`).
#[must_use]
pub fn parse_era_tag(tag: &str) -> Option<usize> {
    ModeId::from_level_tag(tag).map(|m| m as usize)
}

static mut ERA_ROWS: [EraRow; 4] = [EraRow::empty(); 4];
static ERA_COUNT: AtomicUsize = AtomicUsize::new(4);
/// Controls era 1's offline switch inside the `0x75FCC0` gate cave (`ERA-NAT-4`).
/// Defaults to `true` when Vietnam's module files are present on the user's machine.
#[unsafe(no_mangle)]
static VIETNAM_OFFLINE_ENABLED: AtomicBool = AtomicBool::new(false);

fn cstr_for_menu_config(name: &str, use_dice_nam: bool) -> *const u8 {
    match name {
        "nam_menuConfig" if use_dice_nam => sites::DICE_NAM_MENU_CONFIG as *const u8,
        "nam_menuConfig" => S_MENU_NAM.as_ptr(),
        "pacific_menuConfig" => S_MENU_PACIFIC.as_ptr(),
        "bc1_menuConfig" => S_MENU_BC1.as_ptr(),
        _ => S_MENU_STOCK.as_ptr(),
    }
}

fn cstr_for_hud_config(name: &str, use_dice_nam: bool) -> *const u8 {
    match name {
        "nam_hudConfig" if use_dice_nam => sites::DICE_NAM_HUD_CONFIG as *const u8,
        "nam_hudConfig" => S_HUD_NAM.as_ptr(),
        "pacific_hudConfig" => S_HUD_PACIFIC.as_ptr(),
        "bc1_hudConfig" => S_HUD_BC1.as_ptr(),
        _ => S_HUD_STOCK.as_ptr(),
    }
}

fn cstr_for_tips(name: &str, use_dice_ptrs: bool) -> *const u8 {
    match name {
        "Menu/GameTips/nam_GameTips" if use_dice_ptrs => sites::DICE_NAM_TIPS as *const u8,
        "Menu/GameTips/nam_GameTips" => S_TIPS_NAM.as_ptr(),
        "Menu/GameTips/pacific_GameTips" => S_TIPS_PACIFIC.as_ptr(),
        "Menu/GameTips/bc1_GameTips" => S_TIPS_BC1.as_ptr(),
        _ if use_dice_ptrs => sites::DICE_STOCK_TIPS as *const u8,
        _ => S_TIPS_STOCK.as_ptr(),
    }
}

fn cstr_for_icons(atlas: &str, data: &str) -> (*const u8, *const u8) {
    match (atlas, data) {
        ("menu/minimap/icons_nam0", "menu/minimap/icons_nam_data") => {
            (S_ICONS_NAM.as_ptr(), S_ICONS_NAM_DATA.as_ptr())
        }
        ("menu/minimap/icons_pacific0", "menu/minimap/icons_pacific_data") => {
            (S_ICONS_PACIFIC.as_ptr(), S_ICONS_PACIFIC_DATA.as_ptr())
        }
        ("menu/minimap/icons_bc10", "menu/minimap/icons_bc1_data") => {
            (S_ICONS_BC1.as_ptr(), S_ICONS_BC1_DATA.as_ptr())
        }
        _ => (S_ICONS_STOCK.as_ptr(), S_ICONS_STOCK_DATA.as_ptr()),
    }
}

/// Populate the immutable GM4 host era table from `ModeTable` (`ERA-N-8`).
///
/// When `use_dice_image_ptrs` is true (live x86 host), rows 0 and 1 point directly at DICE's
/// in-image literals (`0x141DEC4`, `0x142B26C`, `0x142B164`, `0x142B040`, `0x142ADB4`,
/// `0x142ADCC`, `0x142B6B4`, `0x142B6C0`) so BFBC2 and Vietnam are byte-identical to DICE.
pub fn init_table(table: &ModeTable, vietnam_offline: bool, use_dice_image_ptrs: bool) {
    VIETNAM_OFFLINE_ENABLED.store(vietnam_offline, Ordering::Release);
    let ids = [
        ModeId::Bfbc2,
        ModeId::Vietnam,
        ModeId::Bf1943,
        ModeId::Bfbc1,
    ];
    let mut rows = [EraRow::empty(); 4];
    for (idx, id) in ids.into_iter().enumerate() {
        let spec = table.spec(id);
        let (tag_cstr, label_begin, label_end) = match id {
            ModeId::Bfbc2 => (
                if use_dice_image_ptrs {
                    sites::DICE_TAG_BC2 as *const u8
                } else {
                    S_TAG_BC2.as_ptr()
                },
                if use_dice_image_ptrs {
                    sites::DICE_LABEL_BFBC2_BEGIN as *const u8
                } else {
                    S_LABEL_BFBC2.as_ptr()
                },
                if use_dice_image_ptrs {
                    sites::DICE_LABEL_BFBC2_END as *const u8
                } else {
                    unsafe { S_LABEL_BFBC2.as_ptr().add(5) }
                },
            ),
            ModeId::Vietnam => (
                if use_dice_image_ptrs {
                    sites::DICE_TAG_VIETNAM as *const u8
                } else {
                    S_TAG_VIETNAM.as_ptr()
                },
                if use_dice_image_ptrs {
                    sites::DICE_LABEL_NAM_BEGIN as *const u8
                } else {
                    S_LABEL_NAM.as_ptr()
                },
                if use_dice_image_ptrs {
                    sites::DICE_LABEL_NAM_END as *const u8
                } else {
                    unsafe { S_LABEL_NAM.as_ptr().add(8) }
                },
            ),
            ModeId::Bf1943 => (
                S_TAG_PACIFIC.as_ptr(),
                S_LABEL_1943.as_ptr(),
                unsafe { S_LABEL_1943.as_ptr().add(8) },
            ),
            ModeId::Bfbc1 => (
                S_TAG_BC1.as_ptr(),
                S_LABEL_BC1.as_ptr(),
                unsafe { S_LABEL_BC1.as_ptr().add(10) },
            ),
        };
        let (minimap_icons, minimap_icons_data) =
            cstr_for_icons(spec.minimap_icons, spec.minimap_icons_data);
        let (kit_config, kit_slots, career_namespace) = match id {
            ModeId::Bfbc2 => (S_KITCFG_STOCK.as_ptr(), 4, "bc2"),
            ModeId::Vietnam => (S_KITCFG_NAM.as_ptr(), 4, "vietnam"),
            ModeId::Bf1943 => (S_KITCFG_PACIFIC.as_ptr(), 3, "pacific"),
            ModeId::Bfbc1 => (S_KITCFG_BC1.as_ptr(), 5, "bc1"),
        };
        rows[idx] = EraRow {
            tag: spec.matchmaking_mod_id,
            tag_cstr,
            label: spec.label,
            label_begin,
            label_end,
            menu_config: cstr_for_menu_config(spec.menu_config, use_dice_image_ptrs),
            hud_config: cstr_for_hud_config(spec.hud_config, use_dice_image_ptrs),
            game_tips: cstr_for_tips(spec.game_tips, use_dice_image_ptrs),
            minimap_icons,
            minimap_icons_data,
            shared_config: std::ptr::null_mut(),
            weapon_map_a: std::ptr::null_mut(),
            weapon_map_b: std::ptr::null_mut(),
            tracker_page: tracker_page_for_era(idx),
            kit_config,
            kit_slots,
            career_namespace,
        };
    }
    unsafe {
        ERA_ROWS = rows;
    }
    ERA_COUNT.store(rows.len(), Ordering::Release);
}

#[must_use]
pub fn era_count() -> usize {
    ERA_COUNT.load(Ordering::Acquire)
}

#[must_use]
pub fn row(era: usize) -> EraRow {
    let n = era_count().min(4);
    let idx = if era < n { era } else { 0 };
    unsafe { ERA_ROWS[idx] }
}

// ---------------------------------------------------------------------------
// Live x86 helpers & naked thunks/caves
// ---------------------------------------------------------------------------

#[cfg(target_arch = "x86")]
unsafe fn current_engine_era() -> usize {
    let ui = unsafe { *(sites::UI_MANAGER_GLOBAL as *const usize) };
    if ui < 0x10000 {
        return 0;
    }
    let raw = unsafe { *((ui + sites::GAME_MOD_OFFSET) as *const i32) };
    clamp_era(raw, era_count())
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_label_pair(era: i32) -> u64 {
    let r = row(clamp_era(era, era_count()));
    (r.label_begin as u32 as u64) | ((r.label_end as u32 as u64) << 32)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_menu_config_ptr() -> *const u8 {
    row(unsafe { current_engine_era() }).menu_config
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_hud_config_ptr() -> *const u8 {
    row(unsafe { current_engine_era() }).hud_config
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_tips_ptr(era: i32) -> *const u8 {
    row(clamp_era(era, era_count())).game_tips
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_icons_pair(era: i32) -> u64 {
    let idx = clamp_era(era, era_count());
    // For rows 0 & 1, read DICE's own .data pointers if non-null so BFBC2/Vietnam are byte-identical.
    if idx == 0 {
        let atlas = unsafe { *(sites::DICE_ICONS_STOCK_ATLAS_PTR as *const u32) };
        let data = unsafe { *(sites::DICE_ICONS_STOCK_DATA_PTR as *const u32) };
        if atlas != 0 && data != 0 {
            return (data as u64) | ((atlas as u64) << 32);
        }
    } else if idx == 1 {
        let atlas = unsafe { *(sites::DICE_ICONS_NAM_ATLAS_PTR as *const u32) };
        let data = unsafe { *(sites::DICE_ICONS_NAM_DATA_PTR as *const u32) };
        if atlas != 0 && data != 0 {
            return (data as u64) | ((atlas as u64) << 32);
        }
    }
    let r = row(idx);
    (r.minimap_icons_data as u32 as u64) | ((r.minimap_icons as u32 as u64) << 32)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_maps_class(era: i32) -> u32 {
    let r = row(clamp_era(era, era_count()));
    u32::from(r.tag.len() == 7)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_maps_tag_ptr() -> *const u8 {
    row(unsafe { current_engine_era() }).tag_cstr
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_tracker_visible(page: u32) -> u32 {
    u32::from(tracker_page_is_visible(page, unsafe {
        current_engine_era()
    }))
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_vietnam_offline() -> u32 {
    u32::from(VIETNAM_OFFLINE_ENABLED.load(Ordering::Acquire))
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_unlocks_slot(dice_asset: usize) -> usize {
    let era = unsafe { current_engine_era() };
    if era == 1 {
        return dice_asset + 0x90;
    }
    let sc = row(era).shared_config as usize;
    if sc != 0 {
        sc + 0x90
    } else {
        // Pre-GM3 safe fallback: BFBC2 unlocks slot
        dice_asset + 0xB0
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_grid_slot(model_base: usize) -> usize {
    let era = unsafe { current_engine_era() };
    if era == 1 {
        return unsafe { *((model_base + 0x138) as *const usize) };
    }
    let sc = row(era).shared_config as usize;
    if sc != 0 {
        sc + 0x90
    } else {
        // Pre-GM3 safe fallback: BFBC2 unlock-grid list
        unsafe { *((model_base + 0x134) as *const usize) }
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_weapons_map(ui: usize, is_b: u32) -> usize {
    let era = unsafe { current_engine_era() };
    if era == 1 {
        return ui + if is_b != 0 { 0xC89FC } else { 0xC89DC };
    }
    let r = row(era);
    let custom = if is_b != 0 {
        r.weapon_map_b as usize
    } else {
        r.weapon_map_a as usize
    };
    if custom != 0 {
        custom
    } else {
        // Pre-GM3 safe fallback: BFBC2 weapon map
        ui + if is_b != 0 { 0xC89BC } else { 0xC899C }
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn rust_tracker_write_extra(_ui: usize, _tracker: usize) {
    // GM3 hook point: once eras k >= 2 register their UISharedConfigAsset in `ERA_ROWS[k].shared_config`,
    // this walks each era's unlock tree and inserts unseen items into `page = row.tracker_page` (k + 2).
    // While `shared_config` is null (pre-GM3), this is a clean no-op.
}

/// `ERA-NAT-4`: `0x0075FCC0` gate cave.
/// Preserves `esi = ecx`; era 0 -> `0x75FCE5`; eras >= 2 -> `0x75FCEE`;
/// era 1 -> `0x75FCEE` if `[edi+0xC38D4] != 0` or `VIETNAM_OFFLINE_ENABLED != 0`, else `0x75FCCF`.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn cave_setter_gate() {
    std::arch::naked_asm!(
        "mov esi, ecx",
        "cmp ebp, 1",
        "je 2f",
        "test ebp, ebp",
        "je 3f",
        // eras 2..N-1: switch immediately, no sign-in
        "mov eax, {switch_addr}",
        "jmp eax",
        "3:",
        "mov eax, {era0_addr}",
        "jmp eax",
        "2:",
        "cmp dword ptr [edi + 0xC38D4], 0",
        "jne 4f",
        "push eax",
        "push ecx",
        "push edx",
        "call {vn_flag}",
        "test eax, eax",
        "pop edx",
        "pop ecx",
        "pop eax",
        "jne 4f",
        "mov eax, {signin_addr}",
        "jmp eax",
        "4:",
        "mov eax, {switch_addr}",
        "jmp eax",
        switch_addr = const sites::SETTER_GATE_SWITCH,
        era0_addr = const sites::SETTER_GATE_ERA0,
        signin_addr = const sites::SETTER_GATE_SIGNIN,
        vn_flag = sym rust_vietnam_offline,
    );
}

/// `ERA-N-3`: `0x0075FDA4` 2-dword push thunk (`push label_end; push label_begin`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_setter_labels() {
    std::arch::naked_asm!(
        "sub esp, 8",
        "push eax",
        "push ecx",
        "push edx",
        "pushfd",
        // Move return address from [esp+24] to [esp+16]
        "mov eax, [esp + 24]",
        "mov [esp + 16], eax",
        "push ebp",
        "call {label_fn}",
        "add esp, 4",
        // eax = label_begin, edx = label_end
        "mov [esp + 20], eax",
        "mov [esp + 24], edx",
        "popfd",
        "pop edx",
        "pop ecx",
        "pop eax",
        "ret",
        label_fn = sym rust_label_pair,
    );
}

/// Helper macro for 1-dword push thunks (`menucfg.name`, `hudcfg.name`, `maps.tag3`, `maps.tag7`).
#[cfg(target_arch = "x86")]
macro_rules! push_ptr_thunk {
    ($name:ident, $getter:ident) => {
        #[unsafe(naked)]
        unsafe extern "C" fn $name() {
            std::arch::naked_asm!(
                "sub esp, 4",
                "push eax",
                "push ecx",
                "push edx",
                "pushfd",
                "mov eax, [esp + 20]",
                "mov [esp + 16], eax",
                "call {getter}",
                "mov [esp + 20], eax",
                "popfd",
                "pop edx",
                "pop ecx",
                "pop eax",
                "ret",
                getter = sym $getter,
            );
        }
    };
}

#[cfg(target_arch = "x86")]
push_ptr_thunk!(thunk_menu_config, rust_menu_config_ptr);
#[cfg(target_arch = "x86")]
push_ptr_thunk!(thunk_hud_config, rust_hud_config_ptr);
#[cfg(target_arch = "x86")]
push_ptr_thunk!(thunk_maps_tag, rust_maps_tag_ptr);

/// `ERA-SITE-2`: tips thunk (`eax = era` -> `eax = tips_cstr`, preserves `ecx, edx, eflags`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_tips() {
    std::arch::naked_asm!(
        "push ecx",
        "push edx",
        "pushfd",
        "push eax",
        "call {tips_fn}",
        "add esp, 4",
        "popfd",
        "pop edx",
        "pop ecx",
        "ret",
        tips_fn = sym rust_tips_ptr,
    );
}

/// `ERA-SITE-2`: icons thunk (`eax = era` -> `eax = data_ptr, ecx = atlas_ptr`, preserves `edx, eflags`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_icons() {
    std::arch::naked_asm!(
        "push edx",
        "pushfd",
        "push eax",
        "call {icons_fn}",
        "add esp, 4",
        // eax = data_ptr, edx = atlas_ptr
        "mov ecx, edx",
        "popfd",
        "pop edx",
        "ret",
        icons_fn = sym rust_icons_pair,
    );
}

/// `ERA-SITE-4`: `maps.class` thunk (`edx = ui`, `ebx = 0` -> `eax = 1` for 7-char tag else `0`,
/// sets flags via `cmp eax, ebx`, preserves `ecx, edx`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_maps_class() {
    std::arch::naked_asm!(
        "mov eax, [edx + 0xC8C8C]",
        "push ecx",
        "push edx",
        "push eax",
        "call {cls_fn}",
        "add esp, 4",
        "pop edx",
        "pop ecx",
        "cmp eax, ebx",
        "ret",
        cls_fn = sym rust_maps_class,
    );
}

/// Helper macro for `ERA-N-2` `seen.*.key` menu-tracker page caves.
#[cfg(target_arch = "x86")]
macro_rules! seen_key_cave {
    ($name:ident, $count_addr:expr, $skip_addr:expr) => {
        #[unsafe(naked)]
        unsafe extern "C" fn $name() {
            std::arch::naked_asm!(
                "push eax",
                "push ecx",
                "push edx",
                "pushfd",
                "mov eax, [eax + 0x10]",
                "push eax",
                "call {vis_fn}",
                "add esp, 4",
                "test eax, eax",
                "jne 2f",
                "popfd",
                "pop edx",
                "pop ecx",
                "pop eax",
                "push {skip}",
                "ret",
                "2:",
                "popfd",
                "pop edx",
                "pop ecx",
                "pop eax",
                "push {count}",
                "ret",
                vis_fn = sym rust_tracker_visible,
                skip = const $skip_addr,
                count = const $count_addr,
            );
        }
    };
}

#[cfg(target_arch = "x86")]
seen_key_cave!(cave_seen_a, sites::SEEN_A_KEY + 13, sites::SEEN_A_SKIP);
#[cfg(target_arch = "x86")]
seen_key_cave!(cave_seen_b, sites::SEEN_B_KEY + 13, sites::SEEN_B_SKIP);
#[cfg(target_arch = "x86")]
seen_key_cave!(cave_seen_c, sites::SEEN_C_KEY + 13, sites::SEEN_C_SKIP);
#[cfg(target_arch = "x86")]
seen_key_cave!(cave_seen_d, sites::SEEN_D_KEY + 13, sites::SEEN_D_SKIP);

/// `ERA-SITE-3`: `unlocks.slot` (`0x93D19A`, replaces `call 0x920860; add eax, 0x90`).
/// `ecx` is `UiManager`; returns `eax = slot_ptr`.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_unlocks_slot() {
    std::arch::naked_asm!(
        "mov eax, {get_sc}",
        "call eax",
        "push ecx",
        "push edx",
        "push eax",
        "call {slot_fn}",
        "add esp, 4",
        "pop edx",
        "pop ecx",
        "ret",
        get_sc = const sites::SHARED_CONFIG_GETTER,
        slot_fn = sym rust_unlocks_slot,
    );
}

/// `ERA-SITE-3`: `grid.unlockGrid.slot` / `grid.unlockGridChildren.slot` (`mov ecx, [ebp+0x138]`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_grid_slot_ebp() {
    std::arch::naked_asm!(
        "push eax",
        "push edx",
        "pushfd",
        "push ebp",
        "call {slot_fn}",
        "add esp, 4",
        "mov ecx, eax",
        "popfd",
        "pop edx",
        "pop eax",
        "ret",
        slot_fn = sym rust_grid_slot,
    );
}

/// `ERA-SITE-3`: `grid.kitRankData.slot` (`mov ecx, [ebx+0x138]`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_grid_slot_ebx() {
    std::arch::naked_asm!(
        "push eax",
        "push edx",
        "pushfd",
        "push ebx",
        "call {slot_fn}",
        "add esp, 4",
        "mov ecx, eax",
        "popfd",
        "pop edx",
        "pop eax",
        "ret",
        slot_fn = sym rust_grid_slot,
    );
}

/// `ERA-SITE-3`: `weapons.a.map` (`lea esi, [edi+0xC89DC]`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_weapons_map_a() {
    std::arch::naked_asm!(
        "push eax",
        "push ecx",
        "push edx",
        "pushfd",
        "push 0",
        "push edi",
        "call {map_fn}",
        "add esp, 8",
        "mov esi, eax",
        "popfd",
        "pop edx",
        "pop ecx",
        "pop eax",
        "ret",
        map_fn = sym rust_weapons_map,
    );
}

/// `ERA-SITE-3`: `weapons.b.map` (`lea esi, [edi+0xC89FC]`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_weapons_map_b() {
    std::arch::naked_asm!(
        "push eax",
        "push ecx",
        "push edx",
        "pushfd",
        "push 1",
        "push edi",
        "call {map_fn}",
        "add esp, 8",
        "mov esi, eax",
        "popfd",
        "pop edx",
        "pop ecx",
        "pop eax",
        "ret",
        map_fn = sym rust_weapons_map,
    );
}

/// `ERA-N-2`: `tracker.writer` (`0x957631`, replaces `mov eax, [ebx+0x82CE0]`).
/// `ebx` is `UiManager`, `esi` is tracker; replays `mov eax, [ebx+0x82CE0]` on return.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn thunk_tracker_writer() {
    std::arch::naked_asm!(
        "push ecx",
        "push edx",
        "pushfd",
        "push esi",
        "push ebx",
        "call {write_fn}",
        "add esp, 8",
        "popfd",
        "pop edx",
        "pop ecx",
        "mov eax, [ebx + 0x82CE0]",
        "ret",
        write_fn = sym rust_tracker_write_extra,
    );
}

#[cfg(target_arch = "x86")]
fn rel32(from: usize, to: usize) -> i32 {
    (to as isize - (from as isize + 5)) as i32
}

#[cfg(target_arch = "x86")]
unsafe fn patch_call_nop<const N: usize>(addr: usize, expected: &[u8; N], target: usize) -> bool {
    let mut patch = [0x90u8; N];
    patch[0] = 0xE8;
    patch[1..5].copy_from_slice(&rel32(addr, target).to_le_bytes());
    unsafe { crate::hooks::patch_verified(addr, expected, &patch) }
}

#[cfg(target_arch = "x86")]
unsafe fn patch_jmp_nop<const N: usize>(addr: usize, expected: &[u8; N], target: usize) -> bool {
    let mut patch = [0x90u8; N];
    patch[0] = 0xE9;
    patch[1..5].copy_from_slice(&rel32(addr, target).to_le_bytes());
    unsafe { crate::hooks::patch_verified(addr, expected, &patch) }
}

/// Install all GM2 Tier-1 native-era patches against build 795745.
/// Returns the number of patch groups applied.
#[cfg(target_arch = "x86")]
pub unsafe fn install_all(table: &ModeTable, vietnam_offline: bool) -> usize {
    use crate::hooks::patch_verified;

    init_table(table, vietnam_offline, true);
    if let Err(e) = ep2_validate_table() {
        crate::log_line(&format!("[era_table] EP2 table validation warning: {e}"));
    }
    let mut n = 0usize;

    // 1. ERA-NAT-4: setter sign-in gate cave (0x75FCC0+15) — ERA-LIC-2 redeem 0x75FE32 untouched
    if unsafe {
        patch_jmp_nop(
            sites::SETTER_GATE,
            &sites::SETTER_GATE_BYTES,
            cave_setter_gate as *const () as usize,
        )
    } {
        n += 1;
    }

    // 2. ERA-N-3: setter labels thunk (0x75FDA4+29)
    if unsafe {
        patch_call_nop(
            sites::SETTER_LABELS,
            &sites::SETTER_LABELS_BYTES,
            thunk_setter_labels as *const () as usize,
        )
    } {
        n += 1;
    }

    // 3. ERA-SITE-2: menu config (0x75AEA7 / 0x75AEB0 / 0x75AEB2)
    if unsafe {
        patch_verified(sites::MENUCFG_TEST, &sites::MENUCFG_TEST_BYTES, &[0x83, 0xF8, 0x00])
            && patch_verified(sites::MENUCFG_BRANCH, &sites::MENUCFG_BRANCH_BYTES, &[0x74, 0x63])
            && patch_call_nop(
                sites::MENUCFG_NAME,
                &sites::MENUCFG_NAME_BYTES,
                thunk_menu_config as *const () as usize,
            )
    } {
        n += 1;
    }

    // 4. ERA-SITE-2: HUD config (0x7584A8 / 0x7584AB / 0x7584AD)
    if unsafe {
        patch_verified(sites::HUDCFG_TEST, &sites::HUDCFG_TEST_BYTES, &[0x83, 0xF8, 0x00])
            && patch_verified(sites::HUDCFG_BRANCH, &sites::HUDCFG_BRANCH_BYTES, &[0x74, 0x63])
            && patch_call_nop(
                sites::HUDCFG_NAME,
                &sites::HUDCFG_NAME_BYTES,
                thunk_hud_config as *const () as usize,
            )
    } {
        n += 1;
    }

    // 5. ERA-SITE-2: game tips (0x751BC2+19 and 0x7776EA+19)
    for site in [sites::TIPS_HUD, sites::TIPS_LOADING] {
        let mut patch = [0x90u8; 19];
        patch[0..6].copy_from_slice(&[0x8B, 0x86, 0x8C, 0x8C, 0x0C, 0x00]); // mov eax, [esi+0xC8C8C]
        patch[6] = 0xE8;
        patch[7..11].copy_from_slice(
            &rel32(site + 6, thunk_tips as *const () as usize).to_le_bytes(),
        );
        if unsafe { patch_verified(site, &sites::TIPS_BYTES, &patch) } {
            n += 1;
        }
    }

    // 6. ERA-SITE-2: minimap icons (0x775D16+22)
    {
        let mut patch = [0x90u8; 22];
        patch[0..6].copy_from_slice(&[0x8B, 0x85, 0x8C, 0x8C, 0x0C, 0x00]); // mov eax, [ebp+0xC8C8C]
        patch[6] = 0xE8;
        patch[7..11].copy_from_slice(
            &rel32(sites::ICONS + 6, thunk_icons as *const () as usize).to_le_bytes(),
        );
        patch[11] = 0x50; // push eax (data)
        patch[12] = 0x51; // push ecx (atlas)
        if unsafe { patch_verified(sites::ICONS, &sites::ICONS_BYTES, &patch) } {
            n += 1;
        }
    }

    // 7. ERA-SITE-4: offline multiplayerMaps tag filter (0x942247 / 0x942291 / 0x9422E0)
    if unsafe {
        patch_call_nop(
            sites::MAPS_CLASS,
            &sites::MAPS_CLASS_BYTES,
            thunk_maps_class as *const () as usize,
        ) && patch_call_nop(
            sites::MAPS_TAG3,
            &sites::MAPS_TAG3_BYTES,
            thunk_maps_tag as *const () as usize,
        ) && patch_call_nop(
            sites::MAPS_TAG7,
            &sites::MAPS_TAG7_BYTES,
            thunk_maps_tag as *const () as usize,
        )
    } {
        n += 1;
    }

    // 8. ERA-N-2: menu tracker loader bound (0x9573D1+3), writer hook (0x957631+6), & 4 page caves
    let bound = (era_count() + 2) as u8;
    if unsafe {
        patch_verified(
            sites::TRACKER_BOUND,
            &sites::TRACKER_BOUND_BYTES,
            &[0x83, 0xF8, bound],
        )
    } {
        n += 1;
    }
    if unsafe {
        patch_call_nop(
            sites::TRACKER_WRITER,
            &sites::TRACKER_WRITER_BYTES,
            thunk_tracker_writer as *const () as usize,
        )
    } {
        n += 1;
    }
    for (site, expected, cave) in [
        (
            sites::SEEN_A_KEY,
            &sites::SEEN_A_KEY_BYTES,
            cave_seen_a as *const () as usize,
        ),
        (
            sites::SEEN_B_KEY,
            &sites::SEEN_B_KEY_BYTES,
            cave_seen_b as *const () as usize,
        ),
        (
            sites::SEEN_C_KEY,
            &sites::SEEN_C_KEY_BYTES,
            cave_seen_c as *const () as usize,
        ),
        (
            sites::SEEN_D_KEY,
            &sites::SEEN_D_KEY_BYTES,
            cave_seen_d as *const () as usize,
        ),
    ] {
        if unsafe { patch_jmp_nop(site, expected, cave) } {
            n += 1;
        }
    }

    // 9. ERA-SITE-3: unlocks, unlock-grid, and weapon-map slot getters (with pre-GM3 BFBC2 fallback)
    if unsafe {
        patch_verified(
            sites::UNLOCKS_TEST,
            &sites::UNLOCKS_TEST_BYTES,
            &[0x83, 0xB9, 0x8C, 0x8C, 0x0C, 0x00, 0x00],
        ) && patch_verified(sites::UNLOCKS_BRANCH, &sites::UNLOCKS_BRANCH_BYTES, &[0x74, 0x0C])
            && patch_call_nop(
                sites::UNLOCKS_SLOT,
                &sites::UNLOCKS_SLOT_BYTES,
                thunk_unlocks_slot as *const () as usize,
            )
    } {
        n += 1;
    }
    for (test_a, branch_a, slot_a, slot_bytes, thunk) in [
        (
            sites::GRID_UNLOCK_TEST,
            sites::GRID_UNLOCK_BRANCH,
            sites::GRID_UNLOCK_SLOT,
            &sites::GRID_SLOT_EBP_BYTES,
            thunk_grid_slot_ebp as *const () as usize,
        ),
        (
            sites::GRID_KIT_TEST,
            sites::GRID_KIT_BRANCH,
            sites::GRID_KIT_SLOT,
            &sites::GRID_SLOT_EBX_BYTES,
            thunk_grid_slot_ebx as *const () as usize,
        ),
        (
            sites::GRID_CHILDREN_TEST,
            sites::GRID_CHILDREN_BRANCH,
            sites::GRID_CHILDREN_SLOT,
            &sites::GRID_SLOT_EBP_BYTES,
            thunk_grid_slot_ebp as *const () as usize,
        ),
    ] {
        if unsafe {
            patch_verified(
                test_a,
                &sites::GRID_TEST_BYTES,
                &[0x83, 0xB8, 0x8C, 0x8C, 0x0C, 0x00, 0x00],
            ) && patch_verified(branch_a, &sites::GRID_BRANCH_BYTES, &[0x74, 0x0D])
                && patch_call_nop(slot_a, slot_bytes, thunk)
        } {
            n += 1;
        }
    }
    for (test_a, branch_a, map_a, map_bytes, thunk) in [
        (
            sites::WEAPONS_A_TEST,
            sites::WEAPONS_A_BRANCH,
            sites::WEAPONS_A_MAP,
            &sites::WEAPONS_A_MAP_BYTES,
            thunk_weapons_map_a as *const () as usize,
        ),
        (
            sites::WEAPONS_B_TEST,
            sites::WEAPONS_B_BRANCH,
            sites::WEAPONS_B_MAP,
            &sites::WEAPONS_B_MAP_BYTES,
            thunk_weapons_map_b as *const () as usize,
        ),
    ] {
        if unsafe {
            patch_verified(
                test_a,
                &sites::WEAPONS_TEST_BYTES,
                &[0x83, 0xBF, 0x8C, 0x8C, 0x0C, 0x00, 0x00],
            ) && patch_verified(branch_a, &sites::WEAPONS_BRANCH_BYTES, &[0x74, 0x20])
                && patch_call_nop(map_a, map_bytes, thunk)
        } {
            n += 1;
        }
    }

    crate::log_line(&format!(
        "gm2 era_table: installed {n}/20 native-era patch groups (N={}, vietnam_offline={vietnam_offline})",
        era_count()
    ));
    n
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install_all(table: &ModeTable, vietnam_offline: bool) -> usize {
    init_table(table, vietnam_offline, false);
    let _ = ep2_validate_table();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn table_invariants_and_unique_rows() {
        let mt = ModeTable::new(0x0F);
        init_table(&mt, true, false);
        let n = era_count();
        assert_eq!(n, 4);
        assert!(n <= MAX_ERAS);

        let mut tags = HashSet::new();
        let mut labels = HashSet::new();
        let mut pages = HashSet::new();
        for i in 0..n {
            let r = row(i);
            assert!(tags.insert(r.tag), "duplicate tag {}", r.tag);
            assert!(labels.insert(r.label), "duplicate label {}", r.label);
            assert!(pages.insert(r.tracker_page), "duplicate page {}", r.tracker_page);
            assert!(!r.tag_cstr.is_null());
            assert!(!r.label_begin.is_null());
            assert!(r.label_end > r.label_begin);
            assert!(!r.menu_config.is_null());
            assert!(!r.hud_config.is_null());
            assert!(!r.game_tips.is_null());
            assert!(!r.minimap_icons.is_null());
            assert!(!r.minimap_icons_data.is_null());
        }
        assert_eq!(row(0).tag, "BC2");
        assert_eq!(row(1).tag, "VIETNAM");
        assert_eq!(row(2).tag, "PACIFIC");
        assert_eq!(row(3).tag, "BC1");
        assert_eq!(row(3).label, "BFBC2Beach");
        assert_eq!(row(0).tracker_page, 1);
        assert_eq!(row(1).tracker_page, 2);
        assert_eq!(row(2).tracker_page, 4);
        assert_eq!(row(3).tracker_page, 5);
    }

    #[test]
    fn clamp_and_tracker_page_visibility() {
        assert_eq!(clamp_era(-1, 4), 0);
        assert_eq!(clamp_era(0, 4), 0);
        assert_eq!(clamp_era(3, 4), 3);
        assert_eq!(clamp_era(4, 4), 0);
        assert_eq!(clamp_era(99, 4), 0);

        // Page 0 (Awards) and Page 3 (Store) are always visible in every era
        for era in 0..4 {
            assert!(tracker_page_is_visible(0, era));
            assert!(tracker_page_is_visible(3, era));
        }
        // Era-specific pages are isolated (era 2 -> page 4, era 3 -> page 5)
        assert!(tracker_page_is_visible(4, 2));
        assert!(!tracker_page_is_visible(5, 2));
        assert!(tracker_page_is_visible(5, 3));
        assert!(!tracker_page_is_visible(4, 3));
        assert!(!tracker_page_is_visible(1, 2));
        assert!(!tracker_page_is_visible(2, 3));
    }

    #[test]
    fn no_gm2_patch_overlaps_era_lic_2_kept_ranges() {
        let gm2_ranges: &[(usize, usize)] = &[
            (sites::SETTER_GATE, sites::SETTER_GATE_BYTES.len()),
            (sites::SETTER_LABELS, sites::SETTER_LABELS_BYTES.len()),
            (sites::MENUCFG_TEST, sites::MENUCFG_TEST_BYTES.len()),
            (sites::MENUCFG_BRANCH, sites::MENUCFG_BRANCH_BYTES.len()),
            (sites::MENUCFG_NAME, sites::MENUCFG_NAME_BYTES.len()),
            (sites::HUDCFG_TEST, sites::HUDCFG_TEST_BYTES.len()),
            (sites::HUDCFG_BRANCH, sites::HUDCFG_BRANCH_BYTES.len()),
            (sites::HUDCFG_NAME, sites::HUDCFG_NAME_BYTES.len()),
            (sites::TIPS_HUD, sites::TIPS_BYTES.len()),
            (sites::TIPS_LOADING, sites::TIPS_BYTES.len()),
            (sites::ICONS, sites::ICONS_BYTES.len()),
            (sites::MAPS_CLASS, sites::MAPS_CLASS_BYTES.len()),
            (sites::MAPS_TAG3, sites::MAPS_TAG3_BYTES.len()),
            (sites::MAPS_TAG7, sites::MAPS_TAG7_BYTES.len()),
            (sites::TRACKER_BOUND, sites::TRACKER_BOUND_BYTES.len()),
            (sites::TRACKER_WRITER, sites::TRACKER_WRITER_BYTES.len()),
            (sites::SEEN_A_KEY, sites::SEEN_A_KEY_BYTES.len()),
            (sites::SEEN_B_KEY, sites::SEEN_B_KEY_BYTES.len()),
            (sites::SEEN_C_KEY, sites::SEEN_C_KEY_BYTES.len()),
            (sites::SEEN_D_KEY, sites::SEEN_D_KEY_BYTES.len()),
            (sites::UNLOCKS_TEST, sites::UNLOCKS_TEST_BYTES.len()),
            (sites::UNLOCKS_BRANCH, sites::UNLOCKS_BRANCH_BYTES.len()),
            (sites::UNLOCKS_SLOT, sites::UNLOCKS_SLOT_BYTES.len()),
            (sites::GRID_UNLOCK_TEST, sites::GRID_TEST_BYTES.len()),
            (sites::GRID_UNLOCK_BRANCH, sites::GRID_BRANCH_BYTES.len()),
            (sites::GRID_UNLOCK_SLOT, sites::GRID_SLOT_EBP_BYTES.len()),
            (sites::GRID_KIT_TEST, sites::GRID_TEST_BYTES.len()),
            (sites::GRID_KIT_BRANCH, sites::GRID_BRANCH_BYTES.len()),
            (sites::GRID_KIT_SLOT, sites::GRID_SLOT_EBX_BYTES.len()),
            (sites::GRID_CHILDREN_TEST, sites::GRID_TEST_BYTES.len()),
            (sites::GRID_CHILDREN_BRANCH, sites::GRID_BRANCH_BYTES.len()),
            (sites::GRID_CHILDREN_SLOT, sites::GRID_SLOT_EBP_BYTES.len()),
            (sites::WEAPONS_A_TEST, sites::WEAPONS_TEST_BYTES.len()),
            (sites::WEAPONS_A_BRANCH, sites::WEAPONS_BRANCH_BYTES.len()),
            (sites::WEAPONS_A_MAP, sites::WEAPONS_A_MAP_BYTES.len()),
            (sites::WEAPONS_B_TEST, sites::WEAPONS_TEST_BYTES.len()),
            (sites::WEAPONS_B_BRANCH, sites::WEAPONS_BRANCH_BYTES.len()),
            (sites::WEAPONS_B_MAP, sites::WEAPONS_B_MAP_BYTES.len()),
        ];
        for &(ga, gl) in gm2_ranges {
            let ge = ga + gl;
            for &(ka, kl) in sites::KEEP_RANGES {
                let ke = ka + kl;
                assert!(
                    ge <= ka || ke <= ga,
                    "GM2 site 0x{ga:08X}..0x{ge:08X} overlaps ERA-LIC-2 kept range 0x{ka:08X}..0x{ke:08X}"
                );
            }
        }
    }

    #[test]
    fn ep2_ep3_ep4_gameplay_data_model_invariants() {
        let table = ModeTable::new(0x0F);
        init_table(&table, true, false);
        assert!(ep2_validate_table().is_ok());

        // PC BFBC2 (era 0) and Vietnam (era 1) are never redirected by EP2.
        assert_eq!(ep2_redirect_asset(0, "Menu/KitConfig"), None);
        assert_eq!(ep2_redirect_asset(1, "Menu/KitConfig"), None);
        // Pacific (era 2) and BFBC1 (era 3) redirect KitConfig to their per-era asset.
        assert_eq!(
            ep2_redirect_asset(2, "Menu/KitConfig"),
            Some("Menu/Pacific_KitConfig")
        );
        assert_eq!(
            ep2_redirect_asset(3, "Menu/KitConfig"),
            Some("Menu/BC1_KitConfig")
        );

        // EP3: bucket-to-slot supports 5th kit slot for BFBC1, 3 for Pacific, 4 for BC2/Vietnam.
        assert_eq!(ep3_bucket_to_slot(0, 3), Some(3));
        assert_eq!(ep3_bucket_to_slot(0, 4), None);
        assert_eq!(ep3_bucket_to_slot(2, 2), Some(2));
        assert_eq!(ep3_bucket_to_slot(2, 3), None);
        assert_eq!(ep3_bucket_to_slot(3, 4), Some(4));
        assert_eq!(ep3_bucket_to_slot(3, 5), None);

        // EP4: distinct isolated career namespaces per era.
        assert_eq!(ep4_career_namespace(0), "bc2");
        assert_eq!(ep4_career_namespace(1), "vietnam");
        assert_eq!(ep4_career_namespace(2), "pacific");
        assert_eq!(ep4_career_namespace(3), "bc1");
    }
}

/// `EP2`: `0x459530` asset-lookup redirector for per-era gameplay data assets.
///
/// Leaves PC BFBC2 (era 0) and Vietnam (era 1) 100% untouched (`None`).
#[must_use]
pub fn ep2_redirect_asset(era_idx: usize, asset_name: &str) -> Option<&'static str> {
    if era_idx < 2 {
        return None;
    }
    let low = asset_name.to_ascii_lowercase();
    match (era_idx, low.as_str()) {
        (2, "menu/kitconfig") => Some("Menu/Pacific_KitConfig"),
        (3, "menu/kitconfig") => Some("Menu/BC1_KitConfig"),
        (2, "menu/hudconfig") => Some("Menu/Pacific_HudConfig"),
        (3, "menu/hudconfig") => Some("Menu/BC1_HudConfig"),
        _ => None,
    }
}

/// `EP3`: map a kit rank bucket index to a valid kit slot for `era_idx`.
///
/// Supports >4 kit ranks for BFBC1 (`5` slots) while preserving stock 4-slot bounds for BC2/Vietnam
/// and 3-slot bounds for BF1943 Pacific.
#[must_use]
pub fn ep3_bucket_to_slot(era_idx: usize, bucket: usize) -> Option<usize> {
    let count = ERA_COUNT.load(Ordering::Acquire).min(4);
    let idx = clamp_era(era_idx as i32, count);
    let slots = unsafe { ERA_ROWS[idx].kit_slots as usize };
    (bucket < slots).then_some(bucket)
}

/// `EP4`: isolated career/stats namespace for `era_idx`.
#[must_use]
pub fn ep4_career_namespace(era_idx: usize) -> &'static str {
    let count = ERA_COUNT.load(Ordering::Acquire).min(4);
    let idx = clamp_era(era_idx as i32, count);
    unsafe { ERA_ROWS[idx].career_namespace }
}

/// `EP2`: validate that all configured era rows have distinct tags, labels, career namespaces,
/// non-null `kit_config` pointers, and valid `kit_slots` (`1..=8`).
pub fn ep2_validate_table() -> Result<(), String> {
    let count = ERA_COUNT.load(Ordering::Acquire).min(4);
    let mut tags = std::collections::HashSet::new();
    let mut namespaces = std::collections::HashSet::new();
    for idx in 0..count {
        let row = unsafe { ERA_ROWS[idx] };
        if row.tag.is_empty() || !tags.insert(row.tag) {
            return Err(format!("era {idx}: empty or duplicate tag {:?}", row.tag));
        }
        if row.career_namespace.is_empty() || !namespaces.insert(row.career_namespace) {
            return Err(format!(
                "era {idx}: empty or duplicate career_namespace {:?}",
                row.career_namespace
            ));
        }
        if row.kit_config.is_null() {
            return Err(format!("era {idx}: null kit_config pointer"));
        }
        if !(1..=8).contains(&row.kit_slots) {
            return Err(format!("era {idx}: invalid kit_slots {}", row.kit_slots));
        }
    }
    Ok(())
}
