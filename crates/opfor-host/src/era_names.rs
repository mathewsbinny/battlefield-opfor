//! The engine-mode-1 asset names an era's content must hold: the HUD config (0x7584AD) and the minimap icon set
//! (0x775D16), from the mode table (`opfor_vfs::ModeSpec`). The game tips (0x751BC2 / 0x7776EA) are
//! `pacific::update_for_mode`'s, from the same table.
//!
//! BF1943 and BFBC1 ride engine mode 1 (Vietnam's), whose sites ask for Vietnam's names: `nam_hudConfig`,
//! `menu/minimap/icons_nam0` / `icons_nam_data`, `Menu/GameTips/nam_GameTips`. BFBC1's content holds BFBC2's stock
//! names (its `mp_common/ingame-00` and HUD bundles carry `Menu/hudConfig` and `menu/minimap/icons0` /
//! `icons_data`; the tips are stock `Menu/GameTips/GameTips` from the common loader bundles), and the tips path
//! (0x751C10) and the HUD loader do not check for a missing asset: CA0 #1 / #3. Each site is pointed at a host
//! buffer holding the active era's name; Vietnam keeps DICE's names. BF1943's own HUD config and icon set carry
//! the stock names too (its HUD bundles, mp_common and ww2_common ingame: `Menu/hudConfig`, `icons0` /
//! `icons_data`); the `nam_*` entries ww2_common also holds are Vietnam's (round bfo-fix4).

#![allow(dead_code)]

use std::sync::Mutex;

use opfor_vfs::{ModeId, ModeTable};

/// `push offset "nam_hudConfig"` (the mode-1 HUD config name, then `push "/"`).
const HUD_PUSH: usize = 0x0075_84AD;
const HUD_PUSH_BYTES: [u8; 5] = [0x68, 0x40, 0xB0, 0x42, 0x01];
/// `mov eax, [0x150A27C]` (icons_nam_data) / `mov ecx, [0x150A278]` (icons_nam0), after `cmp [ebp+0xC8C8C], 1; jne`.
const ICONS_DATA_LOAD: usize = 0x0077_5D1F;
const ICONS_DATA_LOAD_BYTES: [u8; 5] = [0xA1, 0x7C, 0xA2, 0x50, 0x01];
const ICONS_LOAD: usize = 0x0077_5D24;
const ICONS_LOAD_BYTES: [u8; 6] = [0x8B, 0x0D, 0x78, 0xA2, 0x50, 0x01];
const ICONS_TEST: usize = 0x0077_5D16;
const ICONS_TEST_BYTES: [u8; 7] = [0x83, 0xBD, 0x8C, 0x8C, 0x0C, 0x00, 0x01];

/// A NUL-terminated name buffer the patched sites read (never moved: a static).
#[repr(C)]
struct Name([u8; 64]);

static mut HUD_NAME: Name = Name([0; 64]);
static mut ICON_SET: Name = Name([0; 64]);
static mut ICON_DATA: Name = Name([0; 64]);
/// The pointers the icon loads read: [icon set, icon data].
static mut ICON_PTRS: [usize; 2] = [0; 2];
static INSTALLED: Mutex<bool> = Mutex::new(false);

/// The names an era's mode-1 sites get (HUD config, icon set, icon data).
#[must_use]
pub fn names(mode: ModeId) -> (&'static str, &'static str, &'static str) {
    let t = ModeTable::default();
    let s = t.spec(mode);
    (s.hud_config, s.minimap_icons, s.minimap_icons_data)
}

fn fill(buf: &mut Name, s: &str) {
    let b = s.as_bytes();
    let n = b.len().min(63);
    buf.0 = [0; 64];
    buf.0[..n].copy_from_slice(&b[..n]);
}

/// Point the buffers at the era's names (each mode switch; the sites read them at load time).
#[allow(
    clippy::deref_addrof,
    reason = "the buffers are static muts: a reference through the raw pointer, not `&mut HUD_NAME` (static_mut_refs)"
)]
pub fn update_for_mode(mode: ModeId) {
    let (hud, icons, data) = names(mode);
    unsafe {
        fill(&mut *(&raw mut HUD_NAME), hud);
        fill(&mut *(&raw mut ICON_SET), icons);
        fill(&mut *(&raw mut ICON_DATA), data);
        ICON_PTRS = [(&raw const ICON_SET) as usize, (&raw const ICON_DATA) as usize];
    }
    if INSTALLED.lock().is_ok_and(|g| *g) {
        crate::log_line(&format!(
            "era names: {mode:?} -> HUD '{hud}', minimap icons '{icons}' / '{data}'"
        ));
    }
}

/// Legacy entry point: HUD config (`0x7584A8..0x7584B2`) and minimap icons (`0x775D16`) are now
/// owned by `era_table.rs` (`GM2` `ERA-SITE-2`).
#[cfg(target_arch = "x86")]
pub unsafe fn install(mode: ModeId) -> usize {
    update_for_mode(mode);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(
        clippy::deref_addrof,
        reason = "reads static muts through raw pointers (static_mut_refs)"
    )]
    fn eras_get_names_their_content_holds() {
        assert_eq!(
            names(ModeId::Vietnam),
            (
                "nam_hudConfig",
                "menu/minimap/icons_nam0",
                "menu/minimap/icons_nam_data"
            )
        );
        assert_eq!(
            names(ModeId::Bf1943),
            (
                "pacific_hudConfig",
                "menu/minimap/icons_pacific0",
                "menu/minimap/icons_pacific_data"
            )
        );
        assert_eq!(
            names(ModeId::Bfbc1),
            (
                "bc1_hudConfig",
                "menu/minimap/icons_bc10",
                "menu/minimap/icons_bc1_data"
            )
        );
        update_for_mode(ModeId::Bfbc1);
        let hud = unsafe { &(*(&raw const HUD_NAME)).0 };
        assert_eq!(&hud[..14], b"bc1_hudConfig\0");
        let p = unsafe { ICON_PTRS };
        assert_eq!(p[0], (&raw const ICON_SET) as usize);
        let set = unsafe { &(*(&raw const ICON_SET)).0 };
        assert_eq!(&set[..24], b"menu/minimap/icons_bc10\0");
    }

    #[test]
    fn cv10a_bfbc1_era1_lookups_never_use_vietnam_or_pacific_assets() {
        let t = ModeTable::default();
        let bc1 = t.spec(ModeId::Bfbc1);
        assert_eq!(bc1.hud_config, "bc1_hudConfig");
        assert_eq!(bc1.minimap_icons, "menu/minimap/icons_bc10");
        assert_eq!(bc1.minimap_icons_data, "menu/minimap/icons_bc1_data");
        assert_eq!(bc1.game_tips, "Menu/GameTips/bc1_GameTips");
        for s in [bc1.hud_config, bc1.minimap_icons, bc1.minimap_icons_data, bc1.game_tips] {
            assert!(!s.contains("nam_") && !s.contains("pacific_"), "{s}");
        }
    }
}
