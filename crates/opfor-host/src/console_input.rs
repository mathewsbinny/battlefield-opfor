//! Host keyboard & mouse -> Xbox pad translation for console APT menus (`XBM7`).
//!
//! Replaces the legacy injected AS2 mouse hit-test (`no movie bytes`) by forwarding
//! Windows keyboard and mouse input directly into Frostbite's verified APT input entry
//! point `UIManager::SendAptInput` (`0x00F82020`, `thiscall(UIManager*, const AptPadEvent*)`,
//! `ret 4`) when a console era (`ModeId::Bfbc1` | `ModeId::Bf1943`) is in `GameScene::InMenu`.
//!
//! Verified against `frostbite.bin` (BFBC2 PC build 795745):
//! - `0x00F82020`: `mov ecx, [ecx+0x14]; test ecx, ecx; je ret; ... call 0x012EBC60; ret 4`
//! - `0x008FE2D0` (jump table `0x008FE38C`): UIInputAction -> APT key code:
//!   - `A` = `0x12E`, `B` = `0x12F`, `X` = `0x130`, `Y` = `0x131`
//!   - `D-pad Up` = `0x0E`, `Down` = `0x0F`, `Left` = `0x01`, `Right` = `0x02`
//!   - `Start` = `0x12D`, `Back` = `0x12C`
//!   - `LT` = `0x132`, `RT` = `0x133`, `LB` = `0x134`, `RB` = `0x135`, `RS` (click) = `0x137`
//!     (BFBC1's movies name them `lt2` / `rt2` / `lt1` / `rt1`: 306 / 307 / 308 / 309)
//!
//! MENU-07 keyboard map (console menus only): Enter / Space A, Esc / Backspace B, R X, F Y, arrows / WASD the
//! D-pad, Q / E LB / RB, Page Up / Page Down and Z / C LT / RT, Tab Back, F1 Start, V RS. A translated key is
//! swallowed in the front-end menus (the game's own window procedure never sees it, so nothing acts twice); in
//! the in-game console menu it is still passed on, because the game's own Esc / Tab handling closes that menu.
//!
//! The left mouse button is not translated here (MENU-06): `menu_mouse` owns it, hovering
//! and clicking against the live APT display tree, so a click lands on the item under the
//! cursor instead of whatever the movie has focused.

#![allow(dead_code)]

#[cfg(target_arch = "x86")]
use std::ffi::c_void;

use opfor_vfs::ModeId;

/// Verified `UIManager::SendAptInput(this, const AptPadEvent*)` (`ret 4`).
pub const APT_PAD_SEND_ADDR: usize = 0x00F8_2020;

/// Verified APT Xbox pad key codes from `0x008FE38C`.
pub const APT_PAD_LEFT: u32 = 0x01;
pub const APT_PAD_RIGHT: u32 = 0x02;
pub const APT_PAD_UP: u32 = 0x0E;
pub const APT_PAD_DOWN: u32 = 0x0F;
pub const APT_PAD_BACK: u32 = 0x12C;
pub const APT_PAD_START: u32 = 0x12D;
pub const APT_PAD_A: u32 = 0x12E;
pub const APT_PAD_B: u32 = 0x12F;
pub const APT_PAD_X: u32 = 0x130;
pub const APT_PAD_Y: u32 = 0x131;
/// The triggers (`lt2` / `rt2` in BFBC1's movies).
pub const APT_PAD_LT: u32 = 0x132;
pub const APT_PAD_RT: u32 = 0x133;
/// The bumpers (`lt1` / `rt1`).
pub const APT_PAD_LB: u32 = 0x134;
pub const APT_PAD_RB: u32 = 0x135;
/// The right stick's click.
pub const APT_PAD_RS: u32 = 0x137;

/// Device tag used by Frostbite's `0x007370A0` / `0x00737340` callers when posting APT pad input.
pub const APT_DEVICE_PAD: u32 = 2;

/// 12-byte event struct passed by pointer to `0x00F82020`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AptPadEvent {
    pub code: u32,
    /// `1` = pressed (down), `0` = released (up).
    pub state: u32,
    pub device: u32,
}

impl AptPadEvent {
    #[must_use]
    pub const fn new(code: u32, pressed: bool) -> Self {
        Self {
            code,
            state: if pressed { 1 } else { 0 },
            device: APT_DEVICE_PAD,
        }
    }
}

// Win32 message & virtual-key constants
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MBUTTONDOWN: u32 = 0x0207;
const WM_MBUTTONUP: u32 = 0x0208;
const WM_MOUSEWHEEL: u32 = 0x020A;

const VK_BACK: usize = 0x08;
const VK_TAB: usize = 0x09;
const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const VK_SPACE: usize = 0x20;
const VK_PRIOR: usize = 0x21;
const VK_NEXT: usize = 0x22;
const VK_LEFT: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_RIGHT: usize = 0x27;
const VK_DOWN: usize = 0x28;
const VK_F1: usize = 0x70;

/// Translate a Win32 virtual key code into an Xbox APT pad code (`XBM7`).
#[must_use]
pub const fn vk_to_apt_pad(vk: usize) -> Option<u32> {
    match vk {
        VK_RETURN | VK_SPACE => Some(APT_PAD_A),
        VK_ESCAPE | VK_BACK => Some(APT_PAD_B),
        VK_UP | 0x57 /* 'W' */ => Some(APT_PAD_UP),
        VK_DOWN | 0x53 /* 'S' */ => Some(APT_PAD_DOWN),
        VK_LEFT | 0x41 /* 'A' */ => Some(APT_PAD_LEFT),
        VK_RIGHT | 0x44 /* 'D' */ => Some(APT_PAD_RIGHT),
        0x51 /* 'Q' */ => Some(APT_PAD_LB),
        0x45 /* 'E' */ => Some(APT_PAD_RB),
        0x5A /* 'Z' */ | VK_PRIOR => Some(APT_PAD_LT),
        0x43 /* 'C' */ | VK_NEXT => Some(APT_PAD_RT),
        0x52 /* 'R' */ => Some(APT_PAD_X),
        0x46 /* 'F' */ => Some(APT_PAD_Y),
        0x56 /* 'V' */ => Some(APT_PAD_RS),
        VK_TAB => Some(APT_PAD_BACK),
        VK_F1 => Some(APT_PAD_START),
        _ => None,
    }
}

/// True if `code` is a directional D-pad code that should allow keyboard auto-repeat.
#[must_use]
pub const fn is_dpad_code(code: u32) -> bool {
    matches!(
        code,
        APT_PAD_UP | APT_PAD_DOWN | APT_PAD_LEFT | APT_PAD_RIGHT
    )
}

/// Translated action(s) to emit to `0x00F82020` for one Win32 window message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadAction {
    /// Emit a single down or up event.
    Edge(AptPadEvent),
    /// Emit a down+up tap (e.g. mouse wheel scroll).
    Tap(u32),
}

/// Pure translation of a Win32 input message for a console-era front-end menu (`XBM7`).
/// Returns `None` for non-console eras, non-menu scenes, or unmapped messages.
#[must_use]
pub fn translate_wnd_msg(
    mode: ModeId,
    in_menu: bool,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> Option<PadAction> {
    if !in_menu || !matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return None;
    }
    match msg {
        WM_KEYDOWN => {
            let code = vk_to_apt_pad(wparam)?;
            let is_repeat = (lparam & (1 << 30)) != 0;
            if is_repeat && !is_dpad_code(code) {
                return None;
            }
            Some(PadAction::Edge(AptPadEvent::new(code, true)))
        }
        WM_KEYUP => {
            let code = vk_to_apt_pad(wparam)?;
            Some(PadAction::Edge(AptPadEvent::new(code, false)))
        }
        // MENU-06: the left button is the pointer's (menu_mouse: hover focuses, a click activates what it is on)
        WM_LBUTTONDOWN | WM_LBUTTONUP => None,
        WM_RBUTTONDOWN => Some(PadAction::Edge(AptPadEvent::new(APT_PAD_B, true))),
        WM_RBUTTONUP => Some(PadAction::Edge(AptPadEvent::new(APT_PAD_B, false))),
        WM_MBUTTONDOWN => Some(PadAction::Edge(AptPadEvent::new(APT_PAD_RS, true))),
        WM_MBUTTONUP => Some(PadAction::Edge(AptPadEvent::new(APT_PAD_RS, false))),
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as u16) as i16;
            if delta > 0 {
                Some(PadAction::Tap(APT_PAD_UP))
            } else if delta < 0 {
                Some(PadAction::Tap(APT_PAD_DOWN))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// MENU-07: whether the window message must stop at the host (not reach the game's own window procedure): a key
/// the console menus translate, in a console era's front-end menu. The in-game console menu (`front_end` false)
/// passes its keys on, because the game's own Esc / Tab handling opens and closes it.
#[must_use]
pub fn swallows(mode: ModeId, front_end: bool, msg: u32, wparam: usize) -> bool {
    front_end
        && matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943)
        && matches!(msg, WM_KEYDOWN | WM_KEYUP)
        && vk_to_apt_pad(wparam).is_some()
}

/// Send one `AptPadEvent` through Frostbite's `UIManager::SendAptInput` (`0x00F82020`).
#[cfg(target_arch = "x86")]
pub unsafe fn send_pad_event(evt: AptPadEvent) -> bool {
    let ui = unsafe { crate::console_menu::events::ui_manager() };
    if ui.is_null() {
        return false;
    }
    if evt.state == 1 {
        crate::log_line(&format!(
            "xbm7(console_input): SendAptInput(code={:#X}, state={}, device={})",
            evt.code, evt.state, evt.device
        ));
    }
    type SendPadFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const AptPadEvent);
    let f: SendPadFn = unsafe { std::mem::transmute(APT_PAD_SEND_ADDR) };
    unsafe { f(ui, std::ptr::null_mut(), &evt) };
    true
}

/// Map a BF1943 native front-end pad press to its authentic BF1943 UI wave (`CV12d`).
#[must_use]
pub const fn bf1943_ui_sfx_for_pad(code: u32) -> Option<&'static str> {
    match code {
        APT_PAD_UP | APT_PAD_DOWN => Some("ui_scroll.wav"),
        APT_PAD_LEFT | APT_PAD_RIGHT | APT_PAD_LB | APT_PAD_RB | APT_PAD_LT | APT_PAD_RT => {
            Some("ui_tick.wav")
        }
        APT_PAD_A | APT_PAD_START => Some("ui_forward.wav"),
        APT_PAD_B | APT_PAD_BACK => Some("ui_backwards.wav"),
        _ => None,
    }
}

/// One press or release into a console menu, with BF1943's UI sounds and its "Press Start" mirror.
#[cfg(target_arch = "x86")]
pub fn send_edge(mode: ModeId, evt: AptPadEvent) -> bool {
    unsafe {
        if mode == ModeId::Bf1943
            && evt.state == 1
            && let Some(wav) = bf1943_ui_sfx_for_pad(evt.code)
        {
            crate::dx_overlay::play_ui_sfx(wav);
        }
        // BF1943's pristine Xbox "Press Start" screen listens for START (0x12D) in addition
        // to / instead of A (0x12E); mirror A -> START until `startPressed` fires.
        if mode == ModeId::Bf1943
            && evt.code == APT_PAD_A
            && !crate::console_menu::is_bf1943_menu_ready()
        {
            let _ = send_pad_event(AptPadEvent::new(APT_PAD_START, evt.state == 1));
        }
        send_pad_event(evt)
    }
}

/// MENU-07: the bits the host folds the analog triggers into (unused by XInput's button word).
pub const PAD_BIT_LT: u16 = 0x0400;
pub const PAD_BIT_RT: u16 = 0x0800;
/// XInput's trigger threshold (`XINPUT_GAMEPAD_TRIGGER_THRESHOLD`).
pub const TRIGGER_THRESHOLD: u8 = 30;

/// MENU-07: a pad's button word for the console menus: the left stick as the D-pad (`stick_x` / `stick_y` -1, 0, 1;
/// y -1 is up) and the triggers past [`TRIGGER_THRESHOLD`] as [`PAD_BIT_LT`] / [`PAD_BIT_RT`].
#[must_use]
pub fn menu_button_word(buttons: u16, stick_x: i8, stick_y: i8, lt: u8, rt: u8) -> u16 {
    let mut w = buttons & !(PAD_BIT_LT | PAD_BIT_RT);
    for (on, bit) in [
        (stick_y == -1, 0x0001),
        (stick_y == 1, 0x0002),
        (stick_x == -1, 0x0004),
        (stick_x == 1, 0x0008),
        (lt > TRIGGER_THRESHOLD, PAD_BIT_LT),
        (rt > TRIGGER_THRESHOLD, PAD_BIT_RT),
    ] {
        if on {
            w |= bit;
        }
    }
    w
}

/// HOST-02 / MENU-07: XInput buttons to the console menus' pad codes (the left stick counts as the D-pad, the
/// triggers come in as [`PAD_BIT_LT`] / [`PAD_BIT_RT`]).
pub const PAD_TO_APT: [(u16, u32); 15] = [
    (0x0001, APT_PAD_UP),
    (0x0002, APT_PAD_DOWN),
    (0x0004, APT_PAD_LEFT),
    (0x0008, APT_PAD_RIGHT),
    (0x1000, APT_PAD_A),
    (0x2000, APT_PAD_B),
    (0x4000, APT_PAD_X),
    (0x8000, APT_PAD_Y),
    (0x0010, APT_PAD_START),
    (0x0020, APT_PAD_BACK),
    (0x0100, APT_PAD_LB),
    (0x0200, APT_PAD_RB),
    (PAD_BIT_LT, APT_PAD_LT),
    (PAD_BIT_RT, APT_PAD_RT),
    (0x0080, APT_PAD_RS),
];

/// The presses and releases between two pad button states, in [`PAD_TO_APT`] order.
#[must_use]
pub fn pad_edges(prev: u16, cur: u16) -> Vec<AptPadEvent> {
    PAD_TO_APT
        .iter()
        .filter(|(bit, _)| (prev ^ cur) & bit != 0)
        .map(|&(bit, code)| AptPadEvent::new(code, cur & bit != 0))
        .collect()
}

static MENU_PAD_PREV: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

/// HOST-02: a pad in a console era's native menus (BFBC1 / BF1943): its button edges as the console's pad events.
/// `buttons` carries the left stick as D-pad bits. Outside a menu the state is only remembered.
pub fn feed_menu_pad(mode: ModeId, in_menu: bool, buttons: u16) {
    let prev = MENU_PAD_PREV.swap(buttons, std::sync::atomic::Ordering::AcqRel);
    if !in_menu || !matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return;
    }
    for evt in pad_edges(prev, buttons) {
        #[cfg(target_arch = "x86")]
        let _ = send_edge(mode, evt);
        #[cfg(not(target_arch = "x86"))]
        let _ = evt;
    }
}

/// Handle a Win32 message from `dx_overlay.rs` WndProc when the native console APT menu is active.
#[cfg(target_arch = "x86")]
pub fn handle_wnd_msg(mode: ModeId, in_menu: bool, msg: u32, wparam: usize, lparam: isize) -> bool {
    let Some(action) = translate_wnd_msg(mode, in_menu, msg, wparam, lparam) else {
        return false;
    };
    match action {
        PadAction::Edge(evt) => send_edge(mode, evt),
        PadAction::Tap(code) => unsafe {
            if mode == ModeId::Bf1943
                && let Some(wav) = bf1943_ui_sfx_for_pad(code)
            {
                crate::dx_overlay::play_ui_sfx(wav);
            }
            let a = send_pad_event(AptPadEvent::new(code, true));
            let b = send_pad_event(AptPadEvent::new(code, false));
            a || b
        },
    }
}

#[cfg(not(target_arch = "x86"))]
pub fn handle_wnd_msg(mode: ModeId, in_menu: bool, msg: u32, wparam: usize, lparam: isize) -> bool {
    translate_wnd_msg(mode, in_menu, msg, wparam, lparam).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_edges_press_and_release_in_order() {
        let e = pad_edges(0, 0x1000 | 0x0002);
        assert_eq!(
            e,
            vec![
                AptPadEvent::new(APT_PAD_DOWN, true),
                AptPadEvent::new(APT_PAD_A, true)
            ]
        );
        let e = pad_edges(0x1000 | 0x0002, 0x0002);
        assert_eq!(e, vec![AptPadEvent::new(APT_PAD_A, false)]);
        assert!(
            pad_edges(0x0080, 0x0080 | 0x0040).is_empty(),
            "the left stick's click is not a menu button"
        );
    }

    #[test]
    fn menu_07_pad_bumpers_triggers_and_right_stick_reach_their_engine_codes() {
        // 0x8FE2D0: LT 0x132, RT 0x133, LB 0x134, RB 0x135, RS 0x137
        assert_eq!(
            pad_edges(0, 0x0100 | 0x0200),
            vec![
                AptPadEvent::new(APT_PAD_LB, true),
                AptPadEvent::new(APT_PAD_RB, true)
            ]
        );
        assert_eq!(
            (APT_PAD_LT, APT_PAD_RT, APT_PAD_LB, APT_PAD_RB, APT_PAD_RS),
            (0x132, 0x133, 0x134, 0x135, 0x137)
        );
        let w = menu_button_word(0, 0, 0, 255, 0);
        assert_eq!(w, PAD_BIT_LT);
        assert_eq!(pad_edges(0, w), vec![AptPadEvent::new(APT_PAD_LT, true)]);
        assert_eq!(
            pad_edges(w, menu_button_word(0, 0, 0, 0, 200)),
            vec![
                AptPadEvent::new(APT_PAD_LT, false),
                AptPadEvent::new(APT_PAD_RT, true)
            ]
        );
        assert_eq!(
            menu_button_word(0, 0, 0, TRIGGER_THRESHOLD, TRIGGER_THRESHOLD),
            0,
            "at the threshold a trigger is still released"
        );
        assert_eq!(
            menu_button_word(0x0C00 | 0x1000, -1, -1, 0, 0),
            0x1000 | 0x0001 | 0x0004,
            "the trigger bits come only from the triggers; stick up-left is D-pad up + left"
        );
        assert_eq!(
            pad_edges(0, 0x0080),
            vec![AptPadEvent::new(APT_PAD_RS, true)]
        );
        assert_eq!(
            pad_edges(0, 0x0010 | 0x0020),
            vec![
                AptPadEvent::new(APT_PAD_START, true),
                AptPadEvent::new(APT_PAD_BACK, true)
            ]
        );
        assert_eq!((APT_PAD_START, APT_PAD_BACK), (0x12D, 0x12C));
    }

    #[test]
    fn menu_07_full_key_map() {
        let map = [
            (VK_RETURN, APT_PAD_A),
            (VK_SPACE, APT_PAD_A),
            (VK_ESCAPE, APT_PAD_B),
            (VK_BACK, APT_PAD_B),
            (0x52, APT_PAD_X),
            (0x46, APT_PAD_Y),
            (VK_UP, APT_PAD_UP),
            (0x57, APT_PAD_UP),
            (VK_DOWN, APT_PAD_DOWN),
            (0x53, APT_PAD_DOWN),
            (VK_LEFT, APT_PAD_LEFT),
            (0x41, APT_PAD_LEFT),
            (VK_RIGHT, APT_PAD_RIGHT),
            (0x44, APT_PAD_RIGHT),
            (0x51, APT_PAD_LB),
            (0x45, APT_PAD_RB),
            (VK_PRIOR, APT_PAD_LT),
            (0x5A, APT_PAD_LT),
            (VK_NEXT, APT_PAD_RT),
            (0x43, APT_PAD_RT),
            (VK_TAB, APT_PAD_BACK),
            (VK_F1, APT_PAD_START),
            (0x56, APT_PAD_RS),
        ];
        for (vk, code) in map {
            assert_eq!(vk_to_apt_pad(vk), Some(code), "vk {vk:#X}");
        }
        // every engine button code (0x8FE2D0's buttons) has a key
        for code in [
            APT_PAD_A,
            APT_PAD_B,
            APT_PAD_X,
            APT_PAD_Y,
            APT_PAD_UP,
            APT_PAD_DOWN,
            APT_PAD_LEFT,
            APT_PAD_RIGHT,
            APT_PAD_START,
            APT_PAD_BACK,
            APT_PAD_LT,
            APT_PAD_RT,
            APT_PAD_LB,
            APT_PAD_RB,
            APT_PAD_RS,
        ] {
            assert!(map.iter().any(|&(_, c)| c == code), "code {code:#X}");
        }
        for vk in [
            0x30usize, 0x31, 0x47, 0x48, 0x58, 0x71, 0x7B, /* F12: RenderDoc */
        ] {
            assert_eq!(vk_to_apt_pad(vk), None, "vk {vk:#X} stays the game's");
        }
        // middle click = RS; the left button is the pointer's (MENU-06)
        assert_eq!(
            translate_wnd_msg(ModeId::Bf1943, true, WM_MBUTTONDOWN, 0, 0),
            Some(PadAction::Edge(AptPadEvent::new(APT_PAD_RS, true)))
        );
        // shoulder keys do not auto-repeat
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, true, WM_KEYDOWN, 0x51, 1 << 30),
            None
        );
    }

    #[test]
    fn menu_07_translated_keys_stop_at_the_host_in_front_end_menus_only() {
        assert!(swallows(ModeId::Bfbc1, true, WM_KEYDOWN, VK_RETURN));
        assert!(swallows(ModeId::Bf1943, true, WM_KEYUP, 0x51));
        assert!(
            !swallows(ModeId::Bfbc1, false, WM_KEYDOWN, VK_ESCAPE),
            "the in-game menu: the game's own Esc closes it"
        );
        assert!(
            !swallows(ModeId::Bfbc1, true, WM_KEYDOWN, 0x7B),
            "untranslated keys pass"
        );
        assert!(
            !swallows(ModeId::Bfbc2, true, WM_KEYDOWN, VK_RETURN),
            "PC menus are the game's"
        );
        assert!(
            !swallows(ModeId::Bf1943, true, WM_RBUTTONDOWN, 0),
            "mouse messages pass"
        );
    }

    #[test]
    fn xbm7_keyboard_and_mouse_map_to_verified_apt_pad_codes() {
        assert_eq!(vk_to_apt_pad(VK_RETURN), Some(APT_PAD_A));
        assert_eq!(vk_to_apt_pad(VK_SPACE), Some(APT_PAD_A));
        assert_eq!(vk_to_apt_pad(VK_ESCAPE), Some(APT_PAD_B));
        assert_eq!(vk_to_apt_pad(VK_BACK), Some(APT_PAD_B));
        assert_eq!(vk_to_apt_pad(VK_UP), Some(APT_PAD_UP));
        assert_eq!(vk_to_apt_pad(VK_DOWN), Some(APT_PAD_DOWN));
        assert_eq!(vk_to_apt_pad(VK_LEFT), Some(APT_PAD_LEFT));
        assert_eq!(vk_to_apt_pad(VK_RIGHT), Some(APT_PAD_RIGHT));
        assert_eq!(vk_to_apt_pad(0x57), Some(APT_PAD_UP));
        assert_eq!(vk_to_apt_pad(0x53), Some(APT_PAD_DOWN));
        assert_eq!(vk_to_apt_pad(0x41), Some(APT_PAD_LEFT));
        assert_eq!(vk_to_apt_pad(0x44), Some(APT_PAD_RIGHT));
    }

    #[test]
    fn cv12d_bf1943_ui_sfx_maps_pad_actions_to_native_waves() {
        assert_eq!(bf1943_ui_sfx_for_pad(APT_PAD_UP), Some("ui_scroll.wav"));
        assert_eq!(bf1943_ui_sfx_for_pad(APT_PAD_DOWN), Some("ui_scroll.wav"));
        assert_eq!(bf1943_ui_sfx_for_pad(APT_PAD_LEFT), Some("ui_tick.wav"));
        assert_eq!(bf1943_ui_sfx_for_pad(APT_PAD_A), Some("ui_forward.wav"));
        assert_eq!(bf1943_ui_sfx_for_pad(APT_PAD_B), Some("ui_backwards.wav"));
    }

    #[test]
    fn xbm7_translation_gated_to_console_eras_in_menu() {
        // Active in BFBC1 and BF1943 menus
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, true, WM_KEYDOWN, VK_RETURN, 0),
            Some(PadAction::Edge(AptPadEvent::new(APT_PAD_A, true)))
        );
        // MENU-06: the left button is the pointer's, not a pad A
        assert_eq!(
            translate_wnd_msg(ModeId::Bf1943, true, WM_LBUTTONDOWN, 0, 0),
            None
        );
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, true, WM_RBUTTONDOWN, 0, 0),
            Some(PadAction::Edge(AptPadEvent::new(APT_PAD_B, true)))
        );
        // Wheel scroll up / down -> D-pad tap
        let wheel_up = (120i16 as u16 as usize) << 16;
        let wheel_dn = ((-120i16) as u16 as usize) << 16;
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, true, WM_MOUSEWHEEL, wheel_up, 0),
            Some(PadAction::Tap(APT_PAD_UP))
        );
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, true, WM_MOUSEWHEEL, wheel_dn, 0),
            Some(PadAction::Tap(APT_PAD_DOWN))
        );
        // Auto-repeat suppressed for A/B, allowed for D-pad
        let repeat_lparam = 1isize << 30;
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, true, WM_KEYDOWN, VK_RETURN, repeat_lparam),
            None
        );
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, true, WM_KEYDOWN, VK_DOWN, repeat_lparam),
            Some(PadAction::Edge(AptPadEvent::new(APT_PAD_DOWN, true)))
        );
        // Never fires in-round or in PC BFBC2/Vietnam
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc1, false, WM_KEYDOWN, VK_RETURN, 0),
            None
        );
        assert_eq!(
            translate_wnd_msg(ModeId::Bfbc2, true, WM_KEYDOWN, VK_RETURN, 0),
            None
        );
        assert_eq!(
            translate_wnd_msg(ModeId::Vietnam, true, WM_LBUTTONDOWN, 0, 0),
            None
        );
    }

    #[test]
    fn apt_pad_event_layout_is_12_bytes() {
        assert_eq!(std::mem::size_of::<AptPadEvent>(), 12);
    }
}
