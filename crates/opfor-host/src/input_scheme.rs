//! Unified per-era controller & keyboard/mouse input subsystem (`INP0`–`INP6`).
//!
//! Covers:
//! - **`INP0`:** Frostbite pad dead-zone (`0x007D2480`), `MOD-IN-1` pad read (`0x007CC4A0`), and
//!   `HaloAimerData` `Suck*` aim-assist separation (KBM always uses BFBC2 PC's aimer with zero assist).
//! - **`INP1`:** Independent left/right trigger axes + radial stick dead-zone clamping.
//! - **`INP2`–`INP4`:** `scheme = faithful | standard` per-era switch (`EraInputProfile::for_era`),
//!   swapped cleanly on era and input-device transitions (paired with `prompts.rs` & `UI7`).
//! - **`INP5`:** Per-era gameplay input quirks (BFBC1 weapon cycle, BF1943 flight/bombing raid controls,
//!   no-prone decision across Frostbite 1.0/1.5 eras).
//! - **`INP6`:** Stick & button presets (`Default`, `Tactical`, `Southpaw`, `Legacy`, `LegacySouthpaw`)
//!   and XInput rumble (`XInputSetState`, automatically zeroed on KBM).

#![allow(dead_code)]

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use opfor_vfs::ModeId;

use crate::controller::XInputGamepad;
use crate::ui_state::InputDevice;

/// Verified `frostbite.bin` (build 795745) pad read & dead-zone addresses (`INP0` / `INP1`).
pub const PAD_READ_ADDR: usize = 0x007C_C4A0;
pub const PAD_DEADZONE_ADDR: usize = 0x007D_2480;

/// XInput button masks used by preset remapping (`INP6`).
pub const BTN_B: u16 = 0x2000;
pub const BTN_RIGHT_THUMB: u16 = 0x0080;

/// `INP4`: `scheme = faithful | standard` switch in `config/opfor.ini` `[input]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum InputSchemeMode {
    /// Each era uses its own authentic console layout & aimer as default.
    #[default]
    Faithful = 0,
    /// Unified BFBC2 Xbox layout & aimer across every era.
    Standard = 1,
}

/// `INP6`: Controller thumbstick layout preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum StickPreset {
    #[default]
    Default = 0,
    Southpaw = 1,
    Legacy = 2,
    LegacySouthpaw = 3,
}

/// `INP6`: Controller button layout preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum ButtonPreset {
    #[default]
    Default = 0,
    /// Swaps Crouch (`B`) and Melee (`RS` / `Right Thumb`).
    Tactical = 1,
}

/// Resolved per-era input profile (`INP3`–`INP5`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EraInputProfile {
    pub mode: ModeId,
    pub scheme: InputSchemeMode,
    /// Aim-assist multiplier when a gamepad is active (`0.0` on KBM, always).
    pub pad_aim_assist: bool,
    /// BFBC1 Y-button weapon cycle behavior (`INP5`).
    pub bfbc1_weapon_cycle: bool,
    /// BF1943 dedicated plane / bombing-raid control profile (`INP5`).
    pub bf1943_flight_controls: bool,
    /// Prone stance decision (`INP5`: disabled across Frostbite 1.0/1.5 eras).
    pub allow_prone: bool,
}

impl EraInputProfile {
    #[must_use]
    pub const fn for_era(mode: ModeId, scheme: InputSchemeMode, device: InputDevice) -> Self {
        let is_pad = !matches!(device, InputDevice::KeyboardMouse);
        let faithful = matches!(scheme, InputSchemeMode::Faithful);
        Self {
            mode,
            scheme,
            pad_aim_assist: is_pad,
            bfbc1_weapon_cycle: faithful && matches!(mode, ModeId::Bfbc1),
            bf1943_flight_controls: matches!(mode, ModeId::Bf1943),
            allow_prone: false,
        }
    }
}

/// `INP1`: Apply circular radial dead zone with smooth inner/outer rescaling.
/// Returns `(x, y)` in `[-1.0, 1.0]`.
#[must_use]
pub fn apply_radial_deadzone(raw_x: i16, raw_y: i16, inner_deadzone: f32) -> (f32, f32) {
    let x = (f32::from(raw_x) / 32767.0).clamp(-1.0, 1.0);
    let y = (f32::from(raw_y) / 32767.0).clamp(-1.0, 1.0);
    let mag = (x * x + y * y).sqrt();
    let dz = inner_deadzone.clamp(0.0, 0.9);
    if mag <= dz {
        return (0.0, 0.0);
    }
    let norm = ((mag - dz) / (1.0 - dz)).min(1.0);
    let scale = norm / mag;
    (x * scale, y * scale)
}

/// `INP1`: Convert raw 8-bit left & right triggers into independent `[0.0, 1.0]` axes
/// (replacing DirectInput's merged Z-axis).
#[must_use]
pub fn split_triggers(left: u8, right: u8, threshold: u8) -> (f32, f32) {
    let map = |v: u8| -> f32 {
        if v <= threshold {
            0.0
        } else {
            f32::from(v - threshold) / f32::from(255u8.saturating_sub(threshold).max(1))
        }
    };
    (map(left), map(right))
}

/// `INP6`: Apply stick and button presets to a live [`XInputGamepad`] snapshot.
#[must_use]
pub fn remap_gamepad(
    mut gp: XInputGamepad,
    stick: StickPreset,
    button: ButtonPreset,
) -> XInputGamepad {
    match stick {
        StickPreset::Default => {}
        StickPreset::Southpaw => {
            std::mem::swap(&mut gp.thumb_lx, &mut gp.thumb_rx);
            std::mem::swap(&mut gp.thumb_ly, &mut gp.thumb_ry);
        }
        StickPreset::Legacy => {
            std::mem::swap(&mut gp.thumb_lx, &mut gp.thumb_rx);
        }
        StickPreset::LegacySouthpaw => {
            std::mem::swap(&mut gp.thumb_ly, &mut gp.thumb_ry);
        }
    }
    if matches!(button, ButtonPreset::Tactical) {
        let has_b = (gp.buttons & BTN_B) != 0;
        let has_rs = (gp.buttons & BTN_RIGHT_THUMB) != 0;
        gp.buttons &= !(BTN_B | BTN_RIGHT_THUMB);
        if has_b {
            gp.buttons |= BTN_RIGHT_THUMB;
        }
        if has_rs {
            gp.buttons |= BTN_B;
        }
    }
    gp
}

static SCHEME_MODE: AtomicU8 = AtomicU8::new(InputSchemeMode::Faithful as u8);
static STICK_PRESET: AtomicU8 = AtomicU8::new(StickPreset::Default as u8);
static BUTTON_PRESET: AtomicU8 = AtomicU8::new(ButtonPreset::Default as u8);
static RUMBLE_ENABLED: AtomicBool = AtomicBool::new(true);

#[must_use]
pub fn parse_scheme(ini: &str) -> InputSchemeMode {
    match crate::ini::get(ini, "input", "scheme")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "standard" | "bfbc2" => InputSchemeMode::Standard,
        _ => InputSchemeMode::Faithful,
    }
}

#[must_use]
pub fn parse_stick_preset(ini: &str) -> StickPreset {
    match crate::ini::get(ini, "input", "stick_preset")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "southpaw" => StickPreset::Southpaw,
        "legacy" => StickPreset::Legacy,
        "legacysouthpaw" | "legacy_southpaw" => StickPreset::LegacySouthpaw,
        _ => StickPreset::Default,
    }
}

#[must_use]
pub fn parse_button_preset(ini: &str) -> ButtonPreset {
    match crate::ini::get(ini, "input", "button_preset")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "tactical" => ButtonPreset::Tactical,
        _ => ButtonPreset::Default,
    }
}

/// `INP6`: the stick and button presets read at start.
#[must_use]
pub fn presets() -> (StickPreset, ButtonPreset) {
    let stick = match STICK_PRESET.load(Ordering::Acquire) {
        1 => StickPreset::Southpaw,
        2 => StickPreset::Legacy,
        3 => StickPreset::LegacySouthpaw,
        _ => StickPreset::Default,
    };
    let button = if BUTTON_PRESET.load(Ordering::Acquire) == ButtonPreset::Tactical as u8 {
        ButtonPreset::Tactical
    } else {
        ButtonPreset::Default
    };
    (stick, button)
}

/// Initialize `[input]` settings (`scheme`, `stick_preset`, `button_preset`, `rumble`) from `config/opfor.ini`.
pub fn init(opfor_root: &Path) {
    let ini = crate::ini::read(&opfor_root.join("config").join("opfor.ini"));
    let scheme = parse_scheme(&ini);
    let stick = parse_stick_preset(&ini);
    let button = parse_button_preset(&ini);
    let rumble = crate::ini::get_bool(&ini, "input", "rumble", true);
    SCHEME_MODE.store(scheme as u8, Ordering::Release);
    STICK_PRESET.store(stick as u8, Ordering::Release);
    BUTTON_PRESET.store(button as u8, Ordering::Release);
    RUMBLE_ENABLED.store(rumble, Ordering::Release);
    crate::log_line(&format!(
        "input_scheme: initialized (scheme={scheme:?}, stick={stick:?}, button={button:?}, rumble={rumble})"
    ));
}

/// `INP6`: Drive XInput motor vibration (`0..=65535`); automatically silenced if rumble is disabled
/// or keyboard/mouse is the active input device.
pub fn set_rumble(user_index: u32, left_motor: u16, right_motor: u16, device: InputDevice) -> bool {
    let (l, r) = if !RUMBLE_ENABLED.load(Ordering::Acquire)
        || matches!(device, InputDevice::KeyboardMouse)
    {
        (0u16, 0u16)
    } else {
        (left_motor, right_motor)
    };
    #[cfg(target_arch = "x86")]
    {
        #[repr(C)]
        struct XInputVibration {
            left: u16,
            right: u16,
        }
        type SetStateFn = unsafe extern "system" fn(u32, *const XInputVibration) -> u32;
        for dll in [
            b"xinput1_4.dll\0".as_slice(),
            b"xinput1_3.dll\0",
            b"xinput9_1_0.dll\0",
        ] {
            let h = unsafe { crate::win32::LoadLibraryA(dll.as_ptr()) };
            if !h.is_null() {
                let p = unsafe { crate::win32::GetProcAddress(h, b"XInputSetState\0".as_ptr()) };
                if !p.is_null() {
                    let f: SetStateFn = unsafe { std::mem::transmute(p) };
                    let vib = XInputVibration { left: l, right: r };
                    return unsafe { f(user_index, &vib) } == 0;
                }
            }
        }
    }
    let _ = (user_index, l, r);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inp1_radial_deadzone_and_independent_triggers() {
        assert_eq!(apply_radial_deadzone(2000, -1500, 0.15), (0.0, 0.0));
        let (x, y) = apply_radial_deadzone(32767, 0, 0.15);
        assert!((x - 1.0).abs() < 1e-4 && y.abs() < 1e-4);
        let (lt, rt) = split_triggers(20, 255, 30);
        assert_eq!(lt, 0.0);
        assert!((rt - 1.0).abs() < 1e-4);
    }

    #[test]
    fn inp3_inp4_inp5_per_era_profiles_and_kbm_zero_assist() {
        let kbm = EraInputProfile::for_era(
            ModeId::Bfbc1,
            InputSchemeMode::Faithful,
            InputDevice::KeyboardMouse,
        );
        assert!(!kbm.pad_aim_assist);
        assert!(kbm.bfbc1_weapon_cycle);
        assert!(!kbm.allow_prone);

        let std_bc1 = EraInputProfile::for_era(
            ModeId::Bfbc1,
            InputSchemeMode::Standard,
            InputDevice::GamepadXbox,
        );
        assert!(std_bc1.pad_aim_assist);
        assert!(!std_bc1.bfbc1_weapon_cycle);

        let pac = EraInputProfile::for_era(
            ModeId::Bf1943,
            InputSchemeMode::Faithful,
            InputDevice::GamepadPlayStation,
        );
        assert!(pac.pad_aim_assist);
        assert!(pac.bf1943_flight_controls);
    }

    #[test]
    fn inp6_presets_remap_sticks_and_tactical_buttons() {
        let gp = XInputGamepad {
            buttons: BTN_B,
            thumb_lx: 1000,
            thumb_ly: 2000,
            thumb_rx: -3000,
            thumb_ry: -4000,
            ..Default::default()
        };
        let sp = remap_gamepad(gp, StickPreset::Southpaw, ButtonPreset::Tactical);
        assert_eq!(
            (sp.thumb_lx, sp.thumb_ly, sp.thumb_rx, sp.thumb_ry),
            (-3000, -4000, 1000, 2000)
        );
        assert_eq!(sp.buttons, BTN_RIGHT_THUMB);

        let leg = remap_gamepad(gp, StickPreset::Legacy, ButtonPreset::Default);
        assert_eq!(
            (leg.thumb_lx, leg.thumb_ly, leg.thumb_rx, leg.thumb_ry),
            (-3000, 2000, 1000, -4000)
        );
        assert_eq!(leg.buttons, BTN_B);

        assert_eq!(
            parse_scheme("[input]\nscheme = standard\n"),
            InputSchemeMode::Standard
        );
        assert_eq!(
            parse_stick_preset("[input]\nstick_preset = southpaw\n"),
            StickPreset::Southpaw
        );
        assert_eq!(
            parse_button_preset("[input]\nbutton_preset = tactical\n"),
            ButtonPreset::Tactical
        );
    }
}
