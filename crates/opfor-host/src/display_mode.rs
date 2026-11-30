//! `changeResolution` safety net: the boot never changes the display mode.
//!
//! The menu's `settings` movie (the fallback menu's PC one) builds its resolution drop-down while
//! the front end boots. Its handler sends `setNewResolution` -> `engineInterface.changeResolution`
//! with the index `findResIndex` found over `extern.adapterResolutions`, so a fresh profile asks for
//! a mode change right after `legalDone` (`changeResolution('15')` in the 2026-11-27 runs).
//!
//! The engine's case (`0x00960F0D` in the shared dispatcher `0x0095E680`):
//! - `atoi(arg)`;
//! - walks the adapter's modes (the display object `[0x01572A60]`, vtable `+0xA4` returns
//!   `{begin, end}` of 32-byte entries: width u32 at 0, height u32 at 4, refresh f32 at 8);
//! - counts only the modes of at least 1024 x 720, and takes the `arg`-th;
//! - writes it to the display settings `[0x01570EA0]` (`0x007BC0A0`: width at `+0xA0`, height at
//!   `+0xA4`; `0x007BC080`: refresh at `+0xA8`; dirty byte `+0xC0`), then applies it
//!   (`0x007DD1F0`).
//!
//! The settings hold all three as **f32**, unlike the adapter's entries: the case converts the
//! entry's u32 width / height with `fild` / `fstp dword` (`0x00960FAA` - `0x00960FD6`) and copies
//! the refresh f32 with `fld` / `fstp` (`0x00960FE5` - `0x00960FEF`); the window code reads them
//! back as floats too (`(int)*(float *)(settings + 0xA0)` in `0x0056B6E0`). Reading them as
//! integers gave 1920.0f = `0x44F00000` = 1156579328 (the 2026-11-27 BF1943 run), so "the mode
//! already set" never matched ([`settings_mode_from_raw`]).
//!
//! The host's rule ([`decide`]):
//! - a call that asks for the mode already set is acknowledged and dropped;
//! - any other call during the boot is held, and the last one held is applied once the front end
//!   is idle (no menu command for [`IDLE_SECS`], at least [`SETTLE_SECS`] after `legalDone`) and
//!   the game window is visible;
//! - after that, calls pass straight through (a player's own choice).

/// The adapter mode a call asks for, or the one in force.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub refresh: f32,
}

impl Mode {
    /// The same mode: same size, refresh within half a hertz (the engine stores it as a float).
    #[must_use]
    pub fn same_as(&self, other: &Mode) -> bool {
        self.width == other.width
            && self.height == other.height
            && (self.refresh - other.refresh).abs() < 0.5
    }
}

/// What the dispatcher does with a `changeResolution`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// It asks for the current mode: acknowledge, do nothing.
    IgnoreCurrent,
    /// Boot: hold it until the front end is idle and the window visible.
    Defer,
    /// Pass it to the engine now.
    Pass,
}

/// No menu command for this long counts as idle.
pub const IDLE_SECS: f32 = 2.0;
/// The boot is over this long after `legalDone`.
pub const SETTLE_SECS: f32 = 5.0;

/// Decide a call. `requested` / `current` are `None` when they cannot be read (then the mode is not
/// known to be the same). `booting` is true until the boot settles ([`boot_settled`]).
#[must_use]
pub fn decide(requested: Option<Mode>, current: Option<Mode>, booting: bool) -> Action {
    if let (Some(r), Some(c)) = (requested, current)
        && r.same_as(&c)
    {
        return Action::IgnoreCurrent;
    }
    if booting { Action::Defer } else { Action::Pass }
}

/// Whether the boot is over: the window is visible, `legalDone` is at least [`SETTLE_SECS`] old
/// (`None`: not reached yet) and no menu command came for [`IDLE_SECS`].
#[must_use]
pub fn boot_settled(
    window_visible: bool,
    secs_since_legal_done: Option<f32>,
    secs_since_last_command: f32,
) -> bool {
    window_visible
        && secs_since_legal_done.is_some_and(|s| s >= SETTLE_SECS)
        && secs_since_last_command >= IDLE_SECS
}

/// The `index`-th mode of at least 1024 x 720 in `modes`, as `0x00960F0D` counts them.
#[must_use]
pub fn nth_eligible(modes: &[Mode], index: usize) -> Option<Mode> {
    modes
        .iter()
        .filter(|m| m.width >= 1024 && m.height >= 720)
        .nth(index)
        .copied()
}

/// `atoi` as the engine reads the argument: leading spaces, an optional sign, digits; no digits
/// is 0. `None` for a negative index, which matches no mode (the engine then changes nothing).
#[must_use]
pub fn parse_index(arg: &str) -> Option<usize> {
    let t = arg.trim_start();
    let (neg, t) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let digits: String = t.chars().take_while(char::is_ascii_digit).collect();
    let v: usize = digits.parse().unwrap_or(0);
    if neg && v != 0 { None } else { Some(v) }
}

/// The mode in the display settings from its three raw dwords (`+0xA0`, `+0xA4`, `+0xA8`), all
/// f32 bit patterns. `None` when a size is not a positive whole number of pixels below 65536 (not
/// set yet, or not a mode), or the refresh is not finite.
#[must_use]
pub fn settings_mode_from_raw(
    width_bits: u32,
    height_bits: u32,
    refresh_bits: u32,
) -> Option<Mode> {
    let px = |bits: u32| {
        let v = f32::from_bits(bits);
        ((1.0..65536.0).contains(&v) && v.fract() == 0.0).then_some(v as u32)
    };
    let refresh = f32::from_bits(refresh_bits);
    Some(Mode {
        width: px(width_bits)?,
        height: px(height_bits)?,
        refresh: if refresh.is_finite() {
            refresh
        } else {
            return None;
        },
    })
}

#[cfg(target_arch = "x86")]
mod engine {
    use super::Mode;
    use std::ffi::c_void;

    const DISPLAY_OBJECT: usize = 0x0157_2A60;
    const DISPLAY_SETTINGS: usize = 0x0157_0EA0;

    unsafe fn read_mode(p: *const u8) -> Mode {
        unsafe {
            Mode {
                width: *(p as *const u32),
                height: *(p.add(4) as *const u32),
                refresh: *(p.add(8) as *const f32),
            }
        }
    }

    /// The adapter's modes (`[0x01572A60]`, vtable `+0xA4`).
    pub unsafe fn adapter_modes() -> Vec<Mode> {
        let obj = unsafe { *(DISPLAY_OBJECT as *const *mut c_void) };
        if obj.is_null() {
            return Vec::new();
        }
        type ModesFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *const [usize; 2];
        let vt = unsafe { *(obj as *const *const usize) };
        let f: ModesFn = unsafe { std::mem::transmute(*vt.add(0xA4 / 4)) };
        let v = unsafe { f(obj, std::ptr::null_mut()) };
        if v.is_null() {
            return Vec::new();
        }
        let [begin, end] = unsafe { *v };
        if begin == 0 || end < begin || (end - begin) % 32 != 0 || end - begin > 32 * 4096 {
            return Vec::new();
        }
        (begin..end)
            .step_by(32)
            .map(|p| unsafe { read_mode(p as *const u8) })
            .collect()
    }

    /// The mode in the display settings (`[0x01570EA0]` `+0xA0` / `+0xA4` / `+0xA8`, all f32).
    pub unsafe fn current_mode() -> Option<Mode> {
        let s = unsafe { *(DISPLAY_SETTINGS as *const *const u8) };
        if s.is_null() {
            return None;
        }
        let raw = |o: usize| unsafe { *(s.add(o) as *const u32) };
        super::settings_mode_from_raw(raw(0xA0), raw(0xA4), raw(0xA8))
    }
}

#[cfg(target_arch = "x86")]
pub use engine::{adapter_modes, current_mode};

#[cfg(test)]
mod tests {
    use super::*;

    fn m(width: u32, height: u32, refresh: f32) -> Mode {
        Mode {
            width,
            height,
            refresh,
        }
    }

    #[test]
    fn the_current_mode_is_ignored_any_time() {
        let cur = Some(m(1920, 1080, 60.0));
        assert_eq!(
            decide(Some(m(1920, 1080, 59.94)), cur, true),
            Action::IgnoreCurrent
        );
        assert_eq!(
            decide(Some(m(1920, 1080, 60.0)), cur, false),
            Action::IgnoreCurrent
        );
    }

    #[test]
    fn another_mode_waits_for_the_boot_then_passes() {
        let cur = Some(m(1920, 1080, 60.0));
        assert_eq!(decide(Some(m(1280, 720, 60.0)), cur, true), Action::Defer);
        assert_eq!(decide(Some(m(1280, 720, 60.0)), cur, false), Action::Pass);
        // unreadable modes are never taken for "the same"
        assert_eq!(decide(None, cur, true), Action::Defer);
        assert_eq!(decide(Some(m(1280, 720, 60.0)), None, false), Action::Pass);
    }

    #[test]
    fn the_boot_settles_only_when_idle_visible_and_past_legal_done() {
        assert!(boot_settled(true, Some(6.0), 3.0));
        assert!(!boot_settled(false, Some(6.0), 3.0));
        assert!(!boot_settled(true, None, 30.0));
        assert!(!boot_settled(true, Some(4.0), 3.0));
        assert!(!boot_settled(true, Some(60.0), 0.5));
    }

    #[test]
    fn the_settings_hold_floats() {
        // the BF1943 run's log: width 1156579328 = 0x44F00000 = 1920.0f
        assert_eq!(0x44F0_0000u32, 1_156_579_328);
        let cur = settings_mode_from_raw(0x44F0_0000, 0x4487_0000, 0x4270_0000);
        assert_eq!(cur, Some(m(1920, 1080, 60.0)));
        // 59.94 Hz as the engine copies it
        let ntsc =
            settings_mode_from_raw(1920.0f32.to_bits(), 1080.0f32.to_bits(), 59.94f32.to_bits());
        assert_eq!(
            decide(Some(m(1920, 1080, 60.0)), ntsc, true),
            Action::IgnoreCurrent
        );
        // now the same-mode check fires for the boot's request of the mode in force
        assert_eq!(
            decide(Some(m(1920, 1080, 60.0)), cur, true),
            Action::IgnoreCurrent
        );
        assert_eq!(decide(Some(m(1280, 720, 60.0)), cur, true), Action::Defer);
        // not set yet / not a mode: unknown, never "the same"
        assert_eq!(settings_mode_from_raw(0, 0, 0), None);
        assert_eq!(settings_mode_from_raw(1920, 1080, 0x4270_0000), None); // integers are denormals
        assert_eq!(
            settings_mode_from_raw(1920.5f32.to_bits(), 1080.0f32.to_bits(), 0),
            None
        );
        assert_eq!(
            settings_mode_from_raw(f32::NAN.to_bits(), 1080.0f32.to_bits(), 0),
            None
        );
        assert_eq!(
            settings_mode_from_raw(
                1920.0f32.to_bits(),
                1080.0f32.to_bits(),
                f32::INFINITY.to_bits()
            ),
            None
        );
    }

    #[test]
    fn modes_are_counted_like_the_engine() {
        let modes = [
            m(800, 600, 60.0),
            m(1024, 768, 60.0),
            m(1280, 600, 60.0),
            m(1280, 720, 60.0),
            m(1920, 1080, 60.0),
        ];
        assert_eq!(nth_eligible(&modes, 0), Some(m(1024, 768, 60.0)));
        assert_eq!(nth_eligible(&modes, 1), Some(m(1280, 720, 60.0)));
        assert_eq!(nth_eligible(&modes, 2), Some(m(1920, 1080, 60.0)));
        assert_eq!(nth_eligible(&modes, 3), None);
        assert_eq!(parse_index("15"), Some(15));
        assert_eq!(parse_index(" 3x"), Some(3));
        assert_eq!(parse_index("undefined"), Some(0));
        assert_eq!(parse_index("-2"), None);
    }
}
