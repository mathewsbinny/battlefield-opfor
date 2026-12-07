//! Host keyboard & mouse -> Xbox pad translation for console APT menus (`XBM7`).
//!
//! Replaces the legacy injected AS2 mouse hit-test (`no movie bytes`) by forwarding
//! Windows keyboard and mouse input directly into Frostbite's verified APT input entry
//! point `UIManager::SendAptInput` (`0x00F82020`, `thiscall(UIManager*, const AptPadEvent*)`,
//! `ret 4`) when a console era (`ModeId::Bfbc1` | `ModeId::Bf1943`) is in `GameScene::InMenu`.
//!
//! Verified against `frostbite.bin` (BFBC2 PC build 795745):
//! - `0x00F82020`: `mov ecx, [ecx+0x14]; test ecx, ecx; je ret; ... call 0x012EBC60; ret 4`
//! - `0x008FE38C`: UIInputAction -> APT key code jump table:
//!   - `A` = `0x12E`, `B` = `0x12F`, `X` = `0x130`, `Y` = `0x131`
//!   - `D-pad Up` = `0x0E`, `Down` = `0x0F`, `Left` = `0x01`, `Right` = `0x02`
//!   - `LB` = `0x132`, `RB` = `0x133`, `Start` = `0x12C`, `Back` = `0x12D`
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
pub const APT_PAD_LB: u32 = 0x132;
pub const APT_PAD_RB: u32 = 0x133;

/// Device tag used by Frostbite's `0x007370A0` / `0x00737340` callers when posting APT pad input.
pub const APT_DEVICE_PAD: u32 = 2;

/// `AptPadEvent::state` for a press (FIX-SMALL-2: the engine's own convention).
///
/// The engine's UI listeners send `{code, state, device}` with state 0 from their press slot and 1 from their
/// release slot: the vtable pairs 0x7370A0 (0) / 0x7370E0 and 0x737290 (0, its debug camera steps on the press) /
/// 0x737340 (1); 0x731F30 sends 1 for the inputs the PC acts on at release (UI inputs 9, 0x1B, 0x20) beside the
/// press handler 0x73EF70 (0); the mouse handler 0x909290 sends 0 for a button's down event and 1 for its up. The
/// host had them the other way round, so each press it sent arrived as a release and each release as a press:
/// BF1943's console HUD opened its Back-held scoreboard when Tab was let go and kept it, and menus acted on key-up.
pub const APT_STATE_PRESS: u32 = 0;
/// `AptPadEvent::state` for a release.
pub const APT_STATE_RELEASE: u32 = 1;

/// 12-byte event struct passed by pointer to `0x00F82020`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AptPadEvent {
    pub code: u32,
    /// [`APT_STATE_PRESS`] (0) or [`APT_STATE_RELEASE`] (1).
    pub state: u32,
    pub device: u32,
}

impl AptPadEvent {
    #[must_use]
    pub const fn new(code: u32, pressed: bool) -> Self {
        Self {
            code,
            state: if pressed {
                APT_STATE_PRESS
            } else {
                APT_STATE_RELEASE
            },
            device: APT_DEVICE_PAD,
        }
    }

    /// True for a press.
    #[must_use]
    pub const fn pressed(&self) -> bool {
        self.state == APT_STATE_PRESS
    }
}

// Win32 message & virtual-key constants
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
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
        0x51 /* 'Q' */ | VK_PRIOR => Some(APT_PAD_LB),
        0x45 /* 'E' */ | VK_NEXT => Some(APT_PAD_RB),
        0x52 /* 'R' */ => Some(APT_PAD_X),
        0x46 /* 'F' */ => Some(APT_PAD_Y),
        VK_TAB => Some(APT_PAD_BACK),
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

/// BF43-FIX-16: Tab in a BF1943 match, as the Xbox's Back on the HUD movie. BFBC2's PC HUD (`Menu/hud_root`) reads
/// Tab itself (its key table has Windows key code 9, `tab_hold` -> `quickScoreBoard`); BF1943's converted console
/// HUD (`Menu/hud_root_cq`) has no Tab key: it opens the scoreboard on `start2_hold` (key 300, the pad's Back) and
/// closes it on `start2_release`. The engine's own scoreboard UI input (0x1B) becomes APT key 0x12 at 0x8FE2D0, which
/// neither movie handles, so in BF1943 Tab went nowhere. In a match with no menu open Tab is sent as Back (down on the
/// first press, never on auto-repeat; up on release); the movie times the hold itself (tapped: Back tapped, held:
/// the scoreboard). The message still reaches the game. Menus keep [`translate_wnd_msg`].
#[must_use]
pub fn translate_hud_key(
    mode: ModeId,
    in_match: bool,
    in_menu: bool,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> Option<AptPadEvent> {
    if mode != ModeId::Bf1943 || !in_match || in_menu || wparam != VK_TAB {
        return None;
    }
    match msg {
        WM_KEYDOWN if lparam & (1 << 30) == 0 => Some(AptPadEvent::new(APT_PAD_BACK, true)),
        WM_KEYUP => Some(AptPadEvent::new(APT_PAD_BACK, false)),
        _ => None,
    }
}

/// [`translate_hud_key`] sent to the HUD movie (no UI sound: it is not a menu press).
#[cfg(target_arch = "x86")]
pub fn handle_hud_key(
    mode: ModeId,
    in_match: bool,
    in_menu: bool,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> bool {
    translate_hud_key(mode, in_match, in_menu, msg, wparam, lparam)
        .is_some_and(|evt| unsafe { send_pad_event(evt) })
}

#[cfg(not(target_arch = "x86"))]
pub fn handle_hud_key(
    mode: ModeId,
    in_match: bool,
    in_menu: bool,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> bool {
    translate_hud_key(mode, in_match, in_menu, msg, wparam, lparam).is_some()
}

static HUD_PAD_PREV: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

/// BF43-FIX-16: the pad's Back edges in a BF1943 match with no menu open, as the HUD movie's Back (key 300): the
/// scoreboard on Back held, as on the Xbox. The engine's pad scoreboard input becomes APT key 0x12, which the console
/// HUD ignores (see [`translate_hud_key`]). Only Back is forwarded; the state is remembered in every scene so a menu
/// closing with Back held sends no stray press.
#[must_use]
pub fn hud_pad_edges(
    mode: ModeId,
    in_match: bool,
    in_menu: bool,
    prev: u16,
    cur: u16,
) -> Option<AptPadEvent> {
    const BACK: u16 = 0x0020;
    if mode != ModeId::Bf1943 || !in_match || in_menu || (prev ^ cur) & BACK == 0 {
        return None;
    }
    Some(AptPadEvent::new(APT_PAD_BACK, cur & BACK != 0))
}

/// [`hud_pad_edges`] fed from the pad poll.
pub fn feed_hud_pad(mode: ModeId, in_match: bool, in_menu: bool, buttons: u16) {
    let prev = HUD_PAD_PREV.swap(buttons, std::sync::atomic::Ordering::AcqRel);
    if let Some(evt) = hud_pad_edges(mode, in_match, in_menu, prev, buttons) {
        #[cfg(target_arch = "x86")]
        let _ = unsafe { send_pad_event(evt) };
        #[cfg(not(target_arch = "x86"))]
        let _ = evt;
    }
}

/// Send one `AptPadEvent` through Frostbite's `UIManager::SendAptInput` (`0x00F82020`).
#[cfg(target_arch = "x86")]
pub unsafe fn send_pad_event(evt: AptPadEvent) -> bool {
    let ui = unsafe { crate::console_menu::events::ui_manager() };
    if ui.is_null() {
        return false;
    }
    // presses always; releases of the HUD's Back too, so a plan sees both edges of a scoreboard hold
    if evt.pressed() || evt.code == APT_PAD_BACK {
        crate::log_line(&format!(
            "xbm7(console_input): SendAptInput(code={:#X}, state={} {}, device={})",
            evt.code,
            evt.state,
            if evt.pressed() { "press" } else { "release" },
            evt.device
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
        APT_PAD_LEFT | APT_PAD_RIGHT | APT_PAD_LB | APT_PAD_RB => Some("ui_tick.wav"),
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
            && evt.pressed()
            && let Some(wav) = bf1943_ui_sfx_for_pad(evt.code)
        {
            crate::dx_overlay::play_ui_sfx(wav);
        }
        // BF1943's pristine Xbox "Press Start" screen listens for START (0x12C) in addition
        // to / instead of A (0x12E); mirror A -> START until `startPressed` fires.
        if mode == ModeId::Bf1943
            && evt.code == APT_PAD_A
            && !crate::console_menu::is_bf1943_menu_ready()
        {
            let _ = send_pad_event(AptPadEvent::new(APT_PAD_START, evt.pressed()));
        }
        send_pad_event(evt)
    }
}

/// HOST-02: XInput buttons to the console menus' pad codes (the left stick counts as the D-pad).
pub const PAD_TO_APT: [(u16, u32); 12] = [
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
            "stick clicks are not menu buttons"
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

    /// BF43-FIX-16: Tab and pad Back reach BF1943's console HUD as Back (key 300) in a match, only there.
    #[test]
    fn bf1943_match_tab_and_pad_back_are_the_huds_back() {
        let down = AptPadEvent::new(APT_PAD_BACK, true);
        let up = AptPadEvent::new(APT_PAD_BACK, false);
        assert_eq!(APT_PAD_BACK, 300);
        assert_eq!(
            translate_hud_key(ModeId::Bf1943, true, false, WM_KEYDOWN, VK_TAB, 0),
            Some(down)
        );
        assert_eq!(
            translate_hud_key(ModeId::Bf1943, true, false, WM_KEYUP, VK_TAB, 0),
            Some(up)
        );
        assert_eq!(
            translate_hud_key(ModeId::Bf1943, true, false, WM_KEYDOWN, VK_TAB, 1 << 30),
            None,
            "auto-repeat"
        );
        assert_eq!(
            translate_hud_key(ModeId::Bf1943, true, true, WM_KEYDOWN, VK_TAB, 0),
            None,
            "a menu owns it"
        );
        assert_eq!(
            translate_hud_key(ModeId::Bf1943, false, false, WM_KEYDOWN, VK_TAB, 0),
            None,
            "front end"
        );
        for m in [ModeId::Bfbc2, ModeId::Vietnam, ModeId::Bfbc1] {
            assert_eq!(
                translate_hud_key(m, true, false, WM_KEYDOWN, VK_TAB, 0),
                None,
                "{m:?} reads Tab itself"
            );
        }
        for vk in [0x57, 0x41, 0x53, 0x44, VK_RETURN, VK_ESCAPE, VK_SPACE] {
            assert_eq!(
                translate_hud_key(ModeId::Bf1943, true, false, WM_KEYDOWN, vk, 0),
                None,
                "{vk:#X} untouched"
            );
        }
        assert_eq!(
            hud_pad_edges(ModeId::Bf1943, true, false, 0, 0x0020),
            Some(down)
        );
        assert_eq!(
            hud_pad_edges(ModeId::Bf1943, true, false, 0x0020 | 0x1000, 0x1000),
            Some(up)
        );
        assert_eq!(
            hud_pad_edges(ModeId::Bf1943, true, false, 0, 0x1000 | 0x0010),
            None,
            "only Back"
        );
        assert_eq!(hud_pad_edges(ModeId::Bf1943, true, true, 0, 0x0020), None);
        assert_eq!(hud_pad_edges(ModeId::Bfbc2, true, false, 0, 0x0020), None);
    }

    /// FIX-SMALL-2: a press is state 0 and a release state 1, as the engine's own listeners send them.
    #[test]
    fn apt_press_is_state_0_and_release_state_1_as_the_engine_sends() {
        let press = AptPadEvent::new(APT_PAD_BACK, true);
        let release = AptPadEvent::new(APT_PAD_BACK, false);
        assert_eq!((press.state, release.state), (0, 1));
        assert!(press.pressed() && !release.pressed());
        // Tab: the press goes out on key-down, the release on key-up (train 3 saw the board open on Tab's release)
        assert_eq!(
            translate_hud_key(ModeId::Bf1943, true, false, WM_KEYDOWN, VK_TAB, 0).map(|e| e.state),
            Some(0)
        );
        assert_eq!(
            translate_hud_key(ModeId::Bf1943, true, false, WM_KEYUP, VK_TAB, 0).map(|e| e.state),
            Some(1)
        );
        // a pad press reaches the menus as a press first
        let e = pad_edges(0, 0x1000);
        assert_eq!(e[0].state, APT_STATE_PRESS);
    }

    #[test]
    fn apt_pad_event_layout_is_12_bytes() {
        assert_eq!(std::mem::size_of::<AptPadEvent>(), 12);
    }
}
