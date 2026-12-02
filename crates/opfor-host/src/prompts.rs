//! Dynamic In-Game Button Prompt Switching (`Win32` KBM <-> `Xenon` Xbox 360 <-> `Ps3` PlayStation).
//!
//! Patches `extern.platform` push immediate at `0x0095B7D3` (`push 0x0140B670`) to switch
//! dynamically between `"Win32"`, `"Xenon"`, and `"Ps3"` on every UI frame based on
//! `ui_state::current_input_device()`. The console movies compare the string case-sensitively with exactly
//! `Ps3` / `Xenon`. In the console eras (BF1943, BFBC1) keyboard/mouse also gets `Xenon` (interim, until the
//! key-cap work); BFBC2 keeps `Win32`.
//!
//! Refresh of art already on screen: not possible yet. The movies read `extern.platform` only when a
//! `ControllerButton` instance is placed, and the only controller events the HUD movie handles
//! (`controllerConnected` / `controllerDisconnected`) open the reconnect dialog / pause, so they are not
//! safe to send. New art picks the new string up on the next page or HUD placement (CUI0 inventory).

#![allow(dead_code, non_snake_case)]

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::ui_state::InputDevice;
use opfor_vfs::ModeId;

const PLATFORM_PUSH: usize = 0x0095_B7D3;
const PLATFORM_PUSH_BYTES: [u8; 5] = [0x68, 0x70, 0xB6, 0x40, 0x01];

static WIN32_STR: &[u8] = b"Win32\0";
static XENON_STR: &[u8] = b"Xenon\0";
static PS3_STR: &[u8] = b"Ps3\0";

static PATCHED: AtomicBool = AtomicBool::new(false);
static LAST_DEVICE: AtomicU8 = AtomicU8::new(0); // 0=KBM, 1=Xbox, 2=PS3

/// The `extern.platform` string (NUL-terminated) for a device in an era.
fn platform_str(dev: InputDevice, era: ModeId) -> &'static [u8] {
    match dev {
        InputDevice::GamepadXbox => XENON_STR,
        InputDevice::GamepadPlayStation => PS3_STR,
        InputDevice::KeyboardMouse if matches!(era, ModeId::Bf1943 | ModeId::Bfbc1) => XENON_STR,
        InputDevice::KeyboardMouse => WIN32_STR,
    }
}

fn device_code(dev: InputDevice) -> u8 {
    match dev {
        InputDevice::KeyboardMouse => 0,
        InputDevice::GamepadXbox => 1,
        InputDevice::GamepadPlayStation => 2,
    }
}

pub unsafe fn install() -> usize {
    #[cfg(target_arch = "x86")]
    {
        if unsafe { crate::hooks::bytes_match(PLATFORM_PUSH, &PLATFORM_PUSH_BYTES) } {
            let ptr = (WIN32_STR.as_ptr() as u32).to_le_bytes();
            if unsafe { crate::hooks::write_code(PLATFORM_PUSH + 1, &ptr) } {
                PATCHED.store(true, Ordering::Release);
                LAST_DEVICE.store(0xFF, Ordering::Release);
                crate::log_line(
                    "prompts: dynamic extern.platform ('Win32' <-> 'Xenon' <-> 'Ps3') installed",
                );
                return 1;
            }
        }
    }
    0
}

/// Sync Frostbite's `extern.platform` string with the active input device on every UI frame.
pub unsafe fn sync_frame() {
    #[cfg(target_arch = "x86")]
    if PATCHED.load(Ordering::Acquire) {
        let dev = crate::ui_state::current_input_device();
        let era = crate::ui_state::current_era();
        let code = device_code(dev);
        let bytes = platform_str(dev, era);
        let key = code | (u8::from(bytes.as_ptr() == XENON_STR.as_ptr()) << 4);
        if LAST_DEVICE.swap(key, Ordering::AcqRel) != key {
            let ptr = bytes.as_ptr() as u32;
            let label = String::from_utf8_lossy(&bytes[..bytes.len() - 1]).into_owned();
            let _ = unsafe { crate::hooks::write_code(PLATFORM_PUSH + 1, &ptr.to_le_bytes()) };
            crate::console_menu_hooks::notify_opfor_device_changed(dev);
            crate::padaimer::set_pad_active(code != 0, 1.0, 1.0);
            crate::log_line(&format!(
                "prompts: switched in-game platform prompts -> {label} ({dev:?})"
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(b: &[u8]) -> &str {
        std::str::from_utf8(&b[..b.len() - 1]).unwrap()
    }

    #[test]
    fn playstation_writes_exact_case_ps3() {
        for era in [ModeId::Bfbc2, ModeId::Bf1943, ModeId::Bfbc1] {
            assert_eq!(
                text(platform_str(InputDevice::GamepadPlayStation, era)),
                "Ps3"
            );
        }
    }

    #[test]
    fn xbox_pad_writes_xenon_everywhere() {
        for era in [ModeId::Bfbc2, ModeId::Bf1943, ModeId::Bfbc1] {
            assert_eq!(text(platform_str(InputDevice::GamepadXbox, era)), "Xenon");
        }
    }

    #[test]
    fn keyboard_is_win32_in_bfbc2_and_xenon_in_console_eras() {
        assert_eq!(
            text(platform_str(InputDevice::KeyboardMouse, ModeId::Bfbc2)),
            "Win32"
        );
        assert_eq!(
            text(platform_str(InputDevice::KeyboardMouse, ModeId::Bf1943)),
            "Xenon"
        );
        assert_eq!(
            text(platform_str(InputDevice::KeyboardMouse, ModeId::Bfbc1)),
            "Xenon"
        );
    }
}
