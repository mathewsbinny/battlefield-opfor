//! LIVE-BG-1: `[dev] background_window = true` (or `OPFOR_BACKGROUND_WINDOW=1`), a game window that never takes the
//! desktop from the person using the PC, for unattended test runs. Off by default; nothing changes without it.
//!
//! The game's own settings.ini decides windowed or fullscreen (`[WindowSettings] Fullscreen=false`, Width / Height):
//! the test driver writes that in its private userdata. This module only keeps the window out of the way:
//!
//! - the game's top-level window is created with `WS_EX_NOACTIVATE`, at the bottom-right of the primary monitor's
//!   work area (or `[dev] background_window_x` / `background_window_y`), and kept at the bottom of the z-order, so
//!   every other window stays in front of it (never topmost);
//! - `ShowWindow` shows without activating; `SetWindowPos` / `MoveWindow` keep that place and the bottom of the
//!   z-order and never activate;
//! - `SetForegroundWindow`, `SetActiveWindow` and `SetFocus` do nothing. The window procedure `0x0056AB20` calls
//!   `SetForegroundWindow` + `SetFocus` on `WM_ACTIVATE` and on every left / right button release;
//! - `ClipCursor` does nothing (0x535D30 clips the cursor to the window every frame while the active flag
//!   0x155D024 is set), and `SystemParametersInfoA` does not apply the accessibility sets the window procedure
//!   makes through 0x535BD0 on activation (sticky / toggle / filter keys 0x3B / 0x35 / 0x33, 0x5D).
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

const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;
const WS_EX_TOPMOST: DWORD = 0x0000_0008;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const HWND_BOTTOM: HWND = 1 as HWND;
const SPI_GETWORKAREA: u32 = 0x0030;
/// The sets 0x535BD0 makes on activation and deactivation: SPI_SETSTICKYKEYS, SPI_SETTOGGLEKEYS,
/// SPI_SETFILTERKEYS, SPI_SETSCREENSAVERRUNNING.
const SPI_ACCESS_SETS: [u32; 4] = [0x3B, 0x35, 0x33, 0x5D];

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
}

/// Read the option once, before the game's import table is resolved.
pub fn init(ini: &str) {
    let env = std::env::var("OPFOR_BACKGROUND_WINDOW")
        .ok()
        .map(|v| matches!(v.trim(), "1" | "true" | "yes"));
    let on = env.unwrap_or_else(|| crate::ini::get_bool(ini, "dev", "background_window", false));
    if !on {
        return;
    }
    let num = |k: &str| crate::ini::get(ini, "dev", k).and_then(|v| v.trim().trim_matches('"').parse::<i32>().ok());
    let _ = POS.set((num("background_window_x"), num("background_window_y")));
    ON.store(true, Ordering::Relaxed);
    crate::log_line("bgwindow: [dev] background_window on: no activation, no foreground, no cursor clip (LIVE-BG-1)");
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

/// `CreateWindowEx*` arguments for the game's top-level window: no activation, never topmost, out of the way.
/// Returns (ex_style, x, y).
pub fn adjust_create(ex: DWORD, x: i32, y: i32, w: i32, h: i32) -> (DWORD, i32, i32) {
    if !enabled() {
        return (ex, x, y);
    }
    let (nx, ny) = if w > 0 && h > 0 { place(w, h) } else { (x, y) };
    ((ex | WS_EX_NOACTIVATE) & !WS_EX_TOPMOST, nx, ny)
}

/// Remember the game's top-level window (the first one created).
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
    let _ = repaint;
    let (after, x, y, flags) = pos_args(hwnd, std::ptr::null_mut(), x, y, cx, cy, 0);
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
    if SPI_ACCESS_SETS.contains(&action) {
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
    }
}
