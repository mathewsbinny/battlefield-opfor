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
            state: if pressed { APT_STATE_PRESS } else { APT_STATE_RELEASE },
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
    matches!(code, APT_PAD_UP | APT_PAD_DOWN | APT_PAD_LEFT | APT_PAD_RIGHT)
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
pub fn translate_wnd_msg(mode: ModeId, in_menu: bool, msg: u32, wparam: usize, lparam: isize) -> Option<PadAction> {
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

/// FIX-T6-MISC fix16: the HUD's Back held by Tab ([`HUD_BACK_KEY`]) and / or the pad's Back ([`HUD_BACK_PAD`]).
pub const HUD_BACK_KEY: u8 = 1;
/// See [`HUD_BACK_KEY`].
pub const HUD_BACK_PAD: u8 = 2;

/// Which sources hold the HUD's Back now (their physical state, kept in every scene).
static HUD_BACK_HELD: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// FIX-T6-MISC fix16: one source's Back going down or up, merged with the other source: (the held bits after it, the
/// edge the HUD gets). The console HUD has one Back (key 300): pressed when the first source goes down, released when
/// the last one goes up. Each source used to send its own edges, so Tab and the pad's Back overlapping gave the movie
/// two presses and an early release (live train 6, f16: press, press, release before the 1.5 s capture, release:
/// no scoreboard while the pad's Back was still held), and a stray Tab key-up an unmatched release (press 7 / release
/// 8). A source's repeated down or an up it never pressed changes nothing.
#[must_use]
pub const fn merge_hud_back(held: u8, source: u8, down: bool) -> (u8, Option<bool>) {
    let next = if down { held | source } else { held & !source };
    let edge = if (held == 0) == (next == 0) {
        None
    } else {
        Some(next != 0)
    };
    (next, edge)
}

/// [`merge_hud_back`] on the shared state (the window procedure and the pad poll run on different threads).
/// Returns whether the source's own state changed, and the HUD's edge.
fn hud_back_edge(source: u8, down: bool) -> (bool, Option<bool>) {
    use std::sync::atomic::Ordering;
    let (mut changed, mut edge) = (false, None);
    let _ = HUD_BACK_HELD.try_update(Ordering::AcqRel, Ordering::Acquire, |held| {
        let (next, e) = merge_hud_back(held, source, down);
        changed = next != held;
        edge = e;
        Some(next)
    });
    (changed, edge)
}

/// Whether the HUD's Back goes to the movie now: a BF1943 match with no menu open.
#[must_use]
pub fn hud_back_live(mode: ModeId, in_match: bool, in_menu: bool) -> bool {
    mode == ModeId::Bf1943 && in_match && !in_menu
}

/// One source's Back change: the merged edge sent to the HUD movie when [`hud_back_live`], logged with its source.
fn hud_back_change(mode: ModeId, in_match: bool, in_menu: bool, source: u8, down: bool) -> bool {
    let (changed, edge) = hud_back_edge(source, down);
    let live = hud_back_live(mode, in_match, in_menu);
    if mode == ModeId::Bf1943 && in_match {
        crate::log_line(&format!(
            "console_input: HUD Back {} {} -> {}",
            if source == HUD_BACK_KEY { "Tab" } else { "pad" },
            if down { "down" } else { "up" },
            match (changed, edge, live) {
                (_, Some(true), true) => "press",
                (_, Some(false), true) => "release",
                (_, Some(_), false) => "not sent (a menu is open)",
                (true, None, _) => "merged (the other source holds Back)",
                (false, None, _) => "ignored (no change)",
            }
        ));
    }
    match edge {
        Some(pressed) if live => {
            #[cfg(target_arch = "x86")]
            return unsafe { send_pad_event(AptPadEvent::new(APT_PAD_BACK, pressed)) };
            #[cfg(not(target_arch = "x86"))]
            {
                let _ = pressed;
                true
            }
        }
        _ => false,
    }
}

const WM_KILLFOCUS: u32 = 0x0008;

/// Tab's state for the HUD's Back from one window message, in every BF1943 scene: down on Tab's first key-down,
/// up on its key-up, and up when the window loses the keyboard (`WM_KILLFOCUS`: a key let go in another window never
/// sends its key-up here, which kept the board up).
#[must_use]
pub fn hud_key_change(mode: ModeId, msg: u32, wparam: usize, lparam: isize) -> Option<bool> {
    if mode == ModeId::Bf1943 && msg == WM_KILLFOCUS {
        return Some(false);
    }
    translate_hud_key(mode, true, false, msg, wparam, lparam).map(|evt| evt.pressed())
}

/// [`hud_key_change`]'s Tab, merged with the pad's Back ([`merge_hud_back`]) and sent to the HUD movie (no UI
/// sound: it is not a menu press). The state follows the key everywhere (a menu closing with Tab held sends no stray
/// press later); only a match with no menu open sends.
pub fn handle_hud_key(mode: ModeId, in_match: bool, in_menu: bool, msg: u32, wparam: usize, lparam: isize) -> bool {
    match hud_key_change(mode, msg, wparam, lparam) {
        // a focus loss with Tab up is nothing (no line)
        Some(false)
            if msg == WM_KILLFOCUS && HUD_BACK_HELD.load(std::sync::atomic::Ordering::Acquire) & HUD_BACK_KEY == 0 =>
        {
            false
        }
        Some(down) => hud_back_change(mode, in_match, in_menu, HUD_BACK_KEY, down),
        None => false,
    }
}

static HUD_PAD_PREV: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

/// BF43-FIX-16: the pad's Back edges in a BF1943 match with no menu open, as the HUD movie's Back (key 300): the
/// scoreboard on Back held, as on the Xbox. The engine's pad scoreboard input becomes APT key 0x12, which the console
/// HUD ignores (see [`translate_hud_key`]). Only Back is forwarded; the state is remembered in every scene so a menu
/// closing with Back held sends no stray press.
#[must_use]
pub fn hud_pad_edges(mode: ModeId, in_match: bool, in_menu: bool, prev: u16, cur: u16) -> Option<AptPadEvent> {
    if !hud_back_live(mode, in_match, in_menu) || (prev ^ cur) & PAD_BACK_BIT == 0 {
        return None;
    }
    Some(AptPadEvent::new(APT_PAD_BACK, cur & PAD_BACK_BIT != 0))
}

/// XInput's Back button.
pub const PAD_BACK_BIT: u16 = 0x0020;

/// The pad's Back from the pad poll, merged with Tab ([`merge_hud_back`]).
pub fn feed_hud_pad(mode: ModeId, in_match: bool, in_menu: bool, buttons: u16) {
    let prev = HUD_PAD_PREV.swap(buttons, std::sync::atomic::Ordering::AcqRel);
    if (prev ^ buttons) & PAD_BACK_BIT != 0 {
        let _ = hud_back_change(mode, in_match, in_menu, HUD_BACK_PAD, buttons & PAD_BACK_BIT != 0);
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
        APT_PAD_LEFT | APT_PAD_RIGHT | APT_PAD_LB | APT_PAD_RB | APT_PAD_LT | APT_PAD_RT => Some("ui_tick.wav"),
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
        // BF1943's pristine Xbox "Press Start" screen listens for START (0x12D) in addition
        // to / instead of A (0x12E); mirror A -> START until `startPressed` fires.
        if mode == ModeId::Bf1943 && evt.code == APT_PAD_A && !crate::console_menu::is_bf1943_menu_ready() {
            let _ = send_pad_event(AptPadEvent::new(APT_PAD_START, evt.pressed()));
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
            vec![AptPadEvent::new(APT_PAD_DOWN, true), AptPadEvent::new(APT_PAD_A, true)]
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
            vec![AptPadEvent::new(APT_PAD_LB, true), AptPadEvent::new(APT_PAD_RB, true)]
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
            vec![AptPadEvent::new(APT_PAD_LT, false), AptPadEvent::new(APT_PAD_RT, true)]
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
        assert_eq!(pad_edges(0, 0x0080), vec![AptPadEvent::new(APT_PAD_RS, true)]);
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
        for vk in [0x30usize, 0x31, 0x47, 0x48, 0x58, 0x71, 0x7B /* F12: RenderDoc */] {
            assert_eq!(vk_to_apt_pad(vk), None, "vk {vk:#X} stays the game's");
        }
        // middle click = RS; the left button is the pointer's (MENU-06)
        assert_eq!(
            translate_wnd_msg(ModeId::Bf1943, true, WM_MBUTTONDOWN, 0, 0),
            Some(PadAction::Edge(AptPadEvent::new(APT_PAD_RS, true)))
        );
        // shoulder keys do not auto-repeat
        assert_eq!(translate_wnd_msg(ModeId::Bfbc1, true, WM_KEYDOWN, 0x51, 1 << 30), None);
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
        assert_eq!(translate_wnd_msg(ModeId::Bf1943, true, WM_LBUTTONDOWN, 0, 0), None);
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
        assert_eq!(translate_wnd_msg(ModeId::Bfbc1, false, WM_KEYDOWN, VK_RETURN, 0), None);
        assert_eq!(translate_wnd_msg(ModeId::Bfbc2, true, WM_KEYDOWN, VK_RETURN, 0), None);
        assert_eq!(translate_wnd_msg(ModeId::Vietnam, true, WM_LBUTTONDOWN, 0, 0), None);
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
        assert_eq!(hud_pad_edges(ModeId::Bf1943, true, false, 0, 0x0020), Some(down));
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

    /// Replays (source, down) changes through [`merge_hud_back`]: the HUD's edges, in order.
    fn replay_hud_back(changes: &[(u8, bool)]) -> Vec<bool> {
        let mut held = 0;
        let mut sent = Vec::new();
        for &(source, down) in changes {
            let (next, edge) = merge_hud_back(held, source, down);
            held = next;
            sent.extend(edge);
        }
        sent
    }

    /// FIX-T6-MISC fix16: Tab and the pad's Back are one Back for the HUD: one press when the first goes down, one
    /// release when the last goes up; a repeated down or a stray up sends nothing.
    #[test]
    fn hud_back_merges_tab_and_pad_into_one_hold() {
        let (k, p) = (HUD_BACK_KEY, HUD_BACK_PAD);
        assert_eq!(merge_hud_back(0, p, true), (p, Some(true)));
        assert_eq!(
            merge_hud_back(p, k, true),
            (p | k, None),
            "the other source already holds Back"
        );
        assert_eq!(merge_hud_back(p | k, k, false), (p, None), "the pad still holds Back");
        assert_eq!(merge_hud_back(p, p, false), (0, Some(false)));
        assert_eq!(merge_hud_back(0, k, false), (0, None), "a stray key-up");
        assert_eq!(merge_hud_back(k, k, true), (k, None), "a repeated down");
        // train 6 f16's pad hold with a Tab press and release inside it (press, press, release at < 1.5 s,
        // release): now the board stays up until the pad lets go
        assert_eq!(
            replay_hud_back(&[(p, true), (k, true), (k, false), (p, false)]),
            vec![true, false]
        );
        // f16's Tab tap (key-down, key-up, a second key-up, key-down, key-up): the stray up is dropped, so presses
        // and releases pair up
        assert_eq!(
            replay_hud_back(&[(k, true), (k, false), (k, false), (k, true), (k, false)]),
            vec![true, false, true, false]
        );
        // Tab held across a pad tap: one hold
        assert_eq!(
            replay_hud_back(&[(k, true), (p, true), (p, false), (k, false)]),
            vec![true, false]
        );
        // any sequence: presses == releases once both sources are up, and edges alternate
        let seq = [
            (p, true),
            (k, true),
            (p, false),
            (p, true),
            (k, false),
            (k, false),
            (p, false),
            (k, true),
            (k, false),
        ];
        let sent = replay_hud_back(&seq);
        assert!(sent.windows(2).all(|w| w[0] != w[1]), "{sent:?}");
        assert_eq!(
            sent.iter().filter(|&&d| d).count(),
            sent.iter().filter(|&&d| !d).count()
        );
    }

    /// Tab's state for the HUD follows the key in every BF1943 scene (the send is gated separately) and lets go when
    /// the window loses the keyboard.
    #[test]
    fn hud_key_change_tracks_tab_and_focus_loss() {
        assert_eq!(hud_key_change(ModeId::Bf1943, WM_KEYDOWN, VK_TAB, 0), Some(true));
        assert_eq!(hud_key_change(ModeId::Bf1943, WM_KEYUP, VK_TAB, 0), Some(false));
        assert_eq!(
            hud_key_change(ModeId::Bf1943, WM_KEYDOWN, VK_TAB, 1 << 30),
            None,
            "auto-repeat"
        );
        assert_eq!(hud_key_change(ModeId::Bf1943, WM_KILLFOCUS, 0, 0), Some(false));
        assert_eq!(hud_key_change(ModeId::Bf1943, WM_KEYDOWN, 0x57, 0), None, "W");
        for m in [ModeId::Bfbc2, ModeId::Vietnam, ModeId::Bfbc1] {
            assert_eq!(hud_key_change(m, WM_KEYDOWN, VK_TAB, 0), None, "{m:?}");
            assert_eq!(hud_key_change(m, WM_KILLFOCUS, 0, 0), None, "{m:?}");
        }
        // Tab held, focus lost (its key-up goes elsewhere), the pad's Back pressed later: the board opens again
        let (k, p) = (HUD_BACK_KEY, HUD_BACK_PAD);
        assert_eq!(
            replay_hud_back(&[(k, true), (k, false), (p, true), (p, false)]),
            vec![true, false, true, false]
        );
    }

    /// The HUD's Back is live only in a BF1943 match with no menu open (the pad edge helper follows it).
    #[test]
    fn hud_back_live_only_in_a_bf1943_match_without_a_menu() {
        assert!(hud_back_live(ModeId::Bf1943, true, false));
        assert!(!hud_back_live(ModeId::Bf1943, true, true));
        assert!(!hud_back_live(ModeId::Bf1943, false, false));
        for m in [ModeId::Bfbc2, ModeId::Vietnam, ModeId::Bfbc1] {
            assert!(!hud_back_live(m, true, false), "{m:?}");
        }
        assert_eq!(PAD_BACK_BIT, 0x0020);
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
