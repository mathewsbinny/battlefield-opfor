//! LIVE-BG-1: `OPFOR_BACKGROUND_WINDOW=1` (also `true` / `on` / `yes`, any case) in the host's environment: a game
//! window that never takes the desktop from the person using the PC, for unattended test runs. Off by default and
//! per process only (REVIEW-BG1): there is no opfor.ini key, so a killed test run can never leave the shared install
//! starting the person's own game un-focusable. `OPFOR_BACKGROUND_WINDOW_POS=x,y` places the window.
//!
//! The game's own settings.ini decides windowed or fullscreen (`[WindowSettings] Fullscreen=false`, Width / Height):
//! the test driver writes that in its private userdata. A settings.ini that asks for fullscreen is refused: the host
//! logs it and ends before the game starts ([`check_windowed`]), since a fullscreen swap chain on a window that can
//! never be foreground fails and the fullscreen retry of 0x9EEA30 loops. This module keeps the window out of the way:
//!
//! - the game's main window (the class whose window procedure is `0x0056AB20`; other top-level windows such as the
//!   dialog library's error boxes keep their place and stay visible, but never activate either) is created with
//!   `WS_EX_NOACTIVATE` (`WS_EX_APPWINDOW`, a taskbar button, only with `OPFOR_BACKGROUND_WINDOW_TASKBAR=1`), at the
//!   bottom-right of the primary monitor's work area, and kept at the bottom of the z-order, so
//!   every other window stays in front of it (never topmost);
//! - `ShowWindow` shows without activating; `SetWindowPos` / `MoveWindow` keep that place and the bottom of the
//!   z-order and never activate;
//! - `SetForegroundWindow`, `SetActiveWindow` and `SetFocus` do nothing. The window procedure `0x0056AB20` calls
//!   `SetForegroundWindow` + `SetFocus` on `WM_ACTIVATE` and on every left / right button release;
//! - `ClipCursor` does nothing (0x535D30 clips the cursor to the window every frame while the active flag
//!   0x155D024 is set), and `SystemParametersInfoA` does not apply the accessibility sets the window procedure
//!   makes through 0x535BD0 on activation (sticky / toggle / filter keys 0x3B / 0x35 / 0x33, mouse trails 0x5D),
//!   nor SPI_SETSCREENSAVEACTIVE (0x11), which the game turns off system-wide at window creation (0x56B92E) and
//!   restores only on a clean exit;
//! - the active flag 0x155D024 stays 0: the subclassed window procedure (dx_overlay.rs) hands the game WM_ACTIVATE /
//!   WM_NCACTIVATE as inactive and follows every WM_LBUTTONUP / WM_RBUTTONUP (which set the flag) with a
//!   WM_ACTIVATE(WA_INACTIVE). DirectInput's cooperative level is set through a device-init helper (0x7B9850, the
//!   IDirectInputDevice8 slot 0x34 call at 0x7B989C) whose flags come from its callers; they are not proven
//!   DISCL_FOREGROUND, so the flag is held at 0 and the DirectInput readers never acquire the person's keyboard;
//!
//! The game keeps running and rendering while inactive (the main loop 0x56F580 does not wait on the active flag;
//! the pad read 0x7CC4A0 gates only DirectInput's joystick on it). DirectInput keyboard / mouse read nothing while
//! inactive (0x7E16B0, 0x7E1910 clear their state), so gameplay input in a background run comes from the `[dev]`
//! virtual pad, and menu input from window messages posted to the game's window (the window procedure hands
//! `WM_KEYDOWN` below 0x30 and `WM_CHAR` to the UI key listener at 0x1566788, mouse messages to 0x1566784).

#![allow(non_snake_case)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use crate::win32::{BOOL, DWORD, HWND};

static ON: AtomicBool = AtomicBool::new(false);
static GAME_HWND: AtomicUsize = AtomicUsize::new(0);
static POS: OnceLock<(Option<i32>, Option<i32>)> = OnceLock::new();
static BLOCKED: AtomicU32 = AtomicU32::new(0);
static TASKBAR: AtomicBool = AtomicBool::new(false);

const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;
const WS_EX_APPWINDOW: DWORD = 0x0004_0000;
/// The game's window procedure (its main window's class).
const GAME_WNDPROC: usize = 0x0056_AB20;
const WM_ACTIVATE: u32 = 0x0006;
const WM_NCACTIVATE: u32 = 0x0086;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WS_EX_TOPMOST: DWORD = 0x0000_0008;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const HWND_BOTTOM: HWND = 1 as HWND;
const SPI_GETWORKAREA: u32 = 0x0030;
/// The system-wide sets the game makes: 0x535BD0 on activation, deactivation and exit (SPI_SETSTICKYKEYS,
/// SPI_SETTOGGLEKEYS, SPI_SETFILTERKEYS, SPI_SETMOUSETRAILS) and window creation / exit (SPI_SETSCREENSAVEACTIVE).
const SPI_BLOCKED_SETS: [u32; 5] = [0x3B, 0x35, 0x33, 0x5D, 0x11];

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> BOOL;
    fn GetWindowRect(hwnd: HWND, rect: *mut Rect) -> BOOL;
    fn SystemParametersInfoA(action: u32, param: u32, pv: *mut c_void, win_ini: u32) -> BOOL;
    fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, win_ini: u32) -> BOOL;
    fn GetClassInfoExA(inst: *mut c_void, class: *const u8, wc: *mut WndClassEx) -> BOOL;
    fn GetClassInfoExW(inst: *mut c_void, class: *const u16, wc: *mut WndClassEx) -> BOOL;
}

/// WNDCLASSEXA / W (same layout; only the window procedure is read).
#[repr(C)]
struct WndClassEx {
    size: u32,
    style: u32,
    wndproc: usize,
    rest: [usize; 9],
}

/// Whether `OPFOR_BACKGROUND_WINDOW` turns the mode on.
fn env_on(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes")
}

/// `x,y` from `OPFOR_BACKGROUND_WINDOW_POS`.
fn parse_pos(v: &str) -> (Option<i32>, Option<i32>) {
    let mut it = v.split(',').map(|p| p.trim().parse::<i32>().ok());
    (it.next().flatten(), it.next().flatten())
}

/// Read the option once, before the game's import table is resolved. Environment only (per process).
pub fn init() {
    if !std::env::var("OPFOR_BACKGROUND_WINDOW").is_ok_and(|v| env_on(&v)) {
        return;
    }
    let _ = POS.set(std::env::var("OPFOR_BACKGROUND_WINDOW_POS").map_or((None, None), |v| parse_pos(&v)));
    TASKBAR.store(
        std::env::var("OPFOR_BACKGROUND_WINDOW_TASKBAR").is_ok_and(|v| env_on(&v)),
        Ordering::Relaxed,
    );
    ON.store(true, Ordering::Relaxed);
    crate::log_line(
        "bgwindow: OPFOR_BACKGROUND_WINDOW on: no activation, no foreground, no cursor clip, active flag held at 0, \
         no system-wide settings (LIVE-BG-1)",
    );
}

/// The `[WindowSettings] Fullscreen` value of a settings.ini (`None` when absent).
fn fullscreen_in(settings_ini: &str) -> Option<bool> {
    let mut sec = String::new();
    for raw in settings_ini.lines() {
        let l = raw.trim();
        if l.starts_with('[') && l.ends_with(']') {
            sec = l[1..l.len() - 1].trim().to_ascii_lowercase();
        } else if sec == "windowsettings"
            && let Some((k, v)) = l.split_once('=')
            && k.trim().eq_ignore_ascii_case("fullscreen")
        {
            return Some(matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true"));
        }
    }
    None
}

/// REVIEW-BG1: a background run must be windowed. The era's settings.ini is read before the game reads it; one that
/// asks for fullscreen (or says nothing, the game's default) ends the host with a loud log line instead.
pub fn check_windowed(settings: &std::path::Path) {
    if !enabled() {
        return;
    }
    let txt = std::fs::read_to_string(settings).unwrap_or_default();
    if fullscreen_in(&txt) == Some(false) {
        crate::log_line(&format!("bgwindow: windowed ({})", settings.display()));
        return;
    }
    crate::log_line(&format!(
        "FATAL: bgwindow: OPFOR_BACKGROUND_WINDOW needs a windowed game, but {} does not say Fullscreen=false: \
         refusing to start (set [WindowSettings] Fullscreen=false in that settings.ini)",
        settings.display()
    ));
    std::process::exit(3);
}

/// Whether a window class is the game's main window class (window procedure 0x0056AB20). `class` is the
/// `CreateWindowEx*` class argument: a string or an atom.
pub fn is_game_class(inst: *mut c_void, class: *const c_void, wide: bool) -> bool {
    if !enabled() || class.is_null() {
        return false;
    }
    let mut wc = WndClassEx {
        size: std::mem::size_of::<WndClassEx>() as u32,
        style: 0,
        wndproc: 0,
        rest: [0; 9],
    };
    let ok = unsafe {
        if wide {
            GetClassInfoExW(inst, class.cast(), &raw mut wc)
        } else {
            GetClassInfoExA(inst, class.cast(), &raw mut wc)
        }
    };
    ok != 0 && wc.wndproc == GAME_WNDPROC
}

/// The `wParam` the game's window procedure gets: activation always as inactive while on.
pub fn activation_wparam(msg: u32, wparam: usize) -> usize {
    if !enabled() {
        return wparam;
    }
    match msg {
        WM_ACTIVATE => wparam & !0xFFFF,
        WM_NCACTIVATE => 0,
        _ => wparam,
    }
}

/// Whether the game's window procedure set the active flag on this message (button releases) and must be told
/// WM_ACTIVATE(WA_INACTIVE) right after.
pub fn reactivates(msg: u32) -> bool {
    enabled() && matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP)
}

pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

/// The window's top-left for a window of `w` x `h`: the `[dev]` place, else the bottom-right of the work area.
fn place(w: i32, h: i32) -> (i32, i32) {
    let (px, py) = POS.get().copied().unwrap_or((None, None));
    let mut wa = Rect::default();
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut wa).cast(), 0) } != 0;
    let (r, b) = if ok { (wa.right, wa.bottom) } else { (1920, 1040) };
    let (l, t) = if ok { (wa.left, wa.top) } else { (0, 0) };
    (px.unwrap_or((r - w).max(l)), py.unwrap_or((b - h).max(t)))
}

/// `CreateWindowEx*` arguments for the game's main window: no activation, never topmost, out of the way; on the
/// taskbar only with `OPFOR_BACKGROUND_WINDOW_TASKBAR=1` (a taskbar button / Alt-Tab entry lets a click activate even a
/// WS_EX_NOACTIVATE window: REVIEW-BG1 proofs p3a / p3 had the game in the foreground for 9.5 s and 6.5 s with it, the
/// LIVE-BG-1 runs 0 of 5,700 samples without it). Returns (ex_style, x, y).
pub fn adjust_create(ex: DWORD, x: i32, y: i32, w: i32, h: i32) -> (DWORD, i32, i32) {
    if !enabled() {
        return (ex, x, y);
    }
    let (nx, ny) = if w > 0 && h > 0 { place(w, h) } else { (x, y) };
    let app = if TASKBAR.load(Ordering::Relaxed) {
        WS_EX_APPWINDOW
    } else {
        0
    };
    ((ex | WS_EX_NOACTIVATE | app) & !WS_EX_TOPMOST, nx, ny)
}

/// Any other top-level window of the game's process (the dialog library's boxes, anything made during a level
/// change): never activated either, but left where and as it is, so it stays visible. REVIEW-BG1 proof p3: with
/// only the main window non-activating, the foreground went to the game's process for 9.5 s at a level change.
pub fn other_top_level_ex(ex: DWORD) -> DWORD {
    if enabled() { ex | WS_EX_NOACTIVATE } else { ex }
}

/// Remember the game's main window (created from the game's class, [`is_game_class`]).
pub fn note_game_window(hwnd: HWND) {
    if enabled()
        && !hwnd.is_null()
        && GAME_HWND
            .compare_exchange(0, hwnd as usize, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
    {
        to_bottom(hwnd);
        crate::log_line(&format!(
            "bgwindow: game window 0x{:X}, at the bottom of the z-order",
            hwnd as usize
        ));
    }
}

fn is_game(hwnd: HWND) -> bool {
    let g = GAME_HWND.load(Ordering::Relaxed);
    g != 0 && hwnd as usize == g
}

/// Behind every other window, without activating it.
fn to_bottom(hwnd: HWND) {
    unsafe { SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
}

fn note_blocked(what: &str) {
    let n = BLOCKED.fetch_add(1, Ordering::Relaxed);
    if n < 8 || n.is_power_of_two() {
        crate::log_line(&format!("bgwindow: {what} kept from the desktop (#{})", n + 1));
    }
}

/// The user32 imports this module replaces while it is on.
pub fn resolve_override(func_name: &str) -> Option<*const c_void> {
    if !enabled() {
        return None;
    }
    Some(match func_name {
        "ShowWindow" => hook_show_window as *const c_void,
        "SetWindowPos" => hook_set_window_pos as *const c_void,
        "MoveWindow" => hook_move_window as *const c_void,
        "SetForegroundWindow" => hook_set_foreground_window as *const c_void,
        "SetActiveWindow" => hook_set_active_window as *const c_void,
        "SetFocus" => hook_set_focus as *const c_void,
        "ClipCursor" => hook_clip_cursor as *const c_void,
        "SystemParametersInfoA" => hook_system_parameters_info_a as *const c_void,
        _ => return None,
    })
}

/// `ShowWindow` commands mapped to their no-activation forms.
const fn show_cmd(cmd: i32) -> i32 {
    match cmd {
        // SW_SHOWNORMAL, SW_SHOWMAXIMIZED, SW_RESTORE, SW_SHOWDEFAULT -> SW_SHOWNOACTIVATE
        1 | 3 | 9 | 10 => 4,
        // SW_SHOW -> SW_SHOWNA
        5 => 8,
        // SW_SHOWMINIMIZED, SW_MINIMIZE -> SW_SHOWMINNOACTIVE
        2 | 6 => 7,
        c => c,
    }
}

/// `SetWindowPos` arguments for a background window: never activate; the game window keeps its place and the bottom
/// of the z-order, any other window keeps its z-order (so nothing becomes topmost). Returns (after, x, y, flags).
fn pos_args(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> (HWND, i32, i32, u32) {
    if !is_game(hwnd) {
        return (after, x, y, flags | SWP_NOACTIVATE | SWP_NOZORDER);
    }
    let flags = (flags | SWP_NOACTIVATE) & !SWP_NOZORDER;
    if flags & SWP_NOMOVE != 0 {
        return (HWND_BOTTOM, x, y, flags);
    }
    let (w, h) = if flags & SWP_NOSIZE != 0 || cx <= 0 || cy <= 0 {
        let mut r = Rect::default();
        unsafe { GetWindowRect(hwnd, &raw mut r) };
        (r.right - r.left, r.bottom - r.top)
    } else {
        (cx, cy)
    };
    let (nx, ny) = place(w, h);
    (HWND_BOTTOM, nx, ny, flags)
}

unsafe extern "system" fn hook_show_window(hwnd: HWND, cmd: i32) -> BOOL {
    let r = unsafe { ShowWindow(hwnd, show_cmd(cmd)) };
    if is_game(hwnd) && cmd != 0 {
        to_bottom(hwnd);
    }
    r
}

unsafe extern "system" fn hook_set_window_pos(
    hwnd: HWND,
    after: HWND,
    x: i32,
    y: i32,
    cx: i32,
    cy: i32,
    flags: u32,
) -> BOOL {
    let (after, x, y, flags) = pos_args(hwnd, after, x, y, cx, cy, flags);
    unsafe { SetWindowPos(hwnd, after, x, y, cx, cy, flags) }
}

unsafe extern "system" fn hook_move_window(hwnd: HWND, x: i32, y: i32, cx: i32, cy: i32, repaint: BOOL) -> BOOL {
    const SWP_NOREDRAW: u32 = 0x0008;
    let keep = if repaint == 0 { SWP_NOREDRAW } else { 0 };
    let (after, x, y, flags) = pos_args(hwnd, std::ptr::null_mut(), x, y, cx, cy, keep);
    unsafe { SetWindowPos(hwnd, after, x, y, cx, cy, flags) }
}

unsafe extern "system" fn hook_set_foreground_window(_hwnd: HWND) -> BOOL {
    note_blocked("SetForegroundWindow");
    1
}

unsafe extern "system" fn hook_set_active_window(_hwnd: HWND) -> HWND {
    note_blocked("SetActiveWindow");
    std::ptr::null_mut()
}

unsafe extern "system" fn hook_set_focus(_hwnd: HWND) -> HWND {
    std::ptr::null_mut()
}

unsafe extern "system" fn hook_clip_cursor(_rect: *const c_void) -> BOOL {
    1
}

unsafe extern "system" fn hook_system_parameters_info_a(
    action: u32,
    param: u32,
    pv: *mut c_void,
    win_ini: u32,
) -> BOOL {
    if SPI_BLOCKED_SETS.contains(&action) {
        return 1;
    }
    unsafe { SystemParametersInfoA(action, param, pv, win_ini) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_commands_never_activate() {
        for c in 0..=11 {
            assert!(
                ![1, 3, 5, 9, 10, 2, 6].contains(&show_cmd(c)),
                "cmd {c} still activates"
            );
        }
        assert_eq!(show_cmd(0), 0);
    }

    #[test]
    fn off_by_default_changes_nothing() {
        assert!(!enabled());
        assert_eq!(adjust_create(0x100, 5, 6, 1280, 720), (0x100, 5, 6));
        assert!(resolve_override("SetForegroundWindow").is_none());
        assert_eq!(activation_wparam(WM_ACTIVATE, 1), 1);
        assert!(!reactivates(WM_LBUTTONUP));
        assert!(!is_game_class(std::ptr::null_mut(), b"x\0".as_ptr().cast(), false));
        assert_eq!(other_top_level_ex(0x100), 0x100);
    }

    #[test]
    fn env_values() {
        for v in ["1", "true", "TRUE", " On ", "yes"] {
            assert!(env_on(v), "{v}");
        }
        for v in ["", "0", "false", "off", "2"] {
            assert!(!env_on(v), "{v}");
        }
        assert_eq!(parse_pos("10, -20"), (Some(10), Some(-20)));
        assert_eq!(parse_pos("x"), (None, None));
    }

    #[test]
    fn fullscreen_read() {
        let t = "[WindowSettings]\r\nWidth=1280\r\nFullscreen=false\r\n[Graphics]\r\nFullscreen=true\r\n";
        assert_eq!(fullscreen_in(t), Some(false));
        assert_eq!(fullscreen_in("[WindowSettings]\nFullScreen = TRUE\n"), Some(true));
        assert_eq!(fullscreen_in("[Graphics]\nFullscreen=false\n"), None);
    }

    #[test]
    fn screensaver_and_access_sets_blocked() {
        for a in [0x11, 0x3B, 0x35, 0x33, 0x5D] {
            assert!(SPI_BLOCKED_SETS.contains(&a));
        }
        for get in [0x10, 0x3A, 0x34, 0x32, 0x5E, 0x30] {
            assert!(!SPI_BLOCKED_SETS.contains(&get));
        }
    }
}
