//! DICE's per-frame fullscreen retry held until the game window is really in the foreground (round ONS-FOCUS-1).
//!
//! The present 0x9EEA30 decides once a frame whether to enter fullscreen. It reads the active flag 0x155D024 (getter
//! 0x4E2500; the window procedure 0x56AB20 sets and clears it on `WM_ACTIVATE` and `WM_NCACTIVATE`, which share the
//! handler 0x56AC81, and sets it on button releases), the leave request
//! 0x155D026 (0x4E2540), the settings' fullscreen wish (settings +0x35, the settings object at renderer +0x40), the
//! pending mode change (renderer +0x186) and the current fullscreen state (renderer +0x184). It enters when +0x184 is
//! 0, the flag is set and the settings ask for fullscreen; `bl` holds that decision. At 0x9EEB95 (`test bl, bl`) it
//! then sets +0x184, releases the views (0x9E10F0), looks up the containing output (0x9E07F0, call 0x9EEBA9), calls
//! `SetFullscreenState` (0x9E1150 -> 0x9D7FD0, at 0x9D801E), rebuilds the depth buffer (0x9EE890) and, when the call
//! failed, puts +0x184 back to 0.
//!
//! The active flag says the window is the active window of its own thread, not that it holds the desktop. A game
//! started while another program keeps the foreground (Windows' foreground lock) gets `WM_ACTIVATE(WA_ACTIVE)` all
//! the same: the flag is 1, `SetFullscreenState` fails every frame, and the present retries every frame (ONS-LEAK-1:
//! 40-95 retries a second for as long as the game stays behind, 234,204 in one 28-minute run, each one a fullscreen
//! attempt and a depth-buffer rebuild; the DXGI leak those retries caused is fixed by output_ref.rs).
//!
//! The detour at 0x9EEB95 keeps DICE's decision and adds one test to the enter branch only: the retry runs when the
//! game's window (0x155D020, getter 0x4E24F0, the window the present already checks its thread against) is the
//! foreground window. While it is not, the frame goes on as one in which DICE decided not to enter (0x9EEBD1); the
//! next frame decides again, so fullscreen is entered on the first frame after the game gets the foreground back.
//! With the game in the foreground nothing changes (one `GetForegroundWindow` call on the frames that enter).
//! Leaving fullscreen, the mode-change path (0x9EEADC - 0x9EEB65, which calls 0x9E1150 twice per mode change: windowed
//! at 0x9EEAE7 / 0x9EEAF2, then with the state +0x184 already holds at 0x9EEB5F / 0x9EEB65) and every other branch
//! are DICE's.
//!
//! A background run (bgwindow.rs, `OPFOR_BACKGROUND_WINDOW`) holds the active flag at 0 and refuses a fullscreen
//! settings.ini, so DICE's decision is already "do not enter"; the detour also never lets it enter while that mode is
//! on.

#[cfg(target_arch = "x86")]
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// `test bl, bl` / `je 0x9EEBD1` / `mov ecx, esi` in 0x9EEA30: the enter-fullscreen branch.
pub const ENTER_SITE: usize = 0x009E_EB95;
/// The site's original bytes (three instructions, 6 bytes; nothing in 0x9EEA30 jumps into them).
pub const ENTER_SITE_BYTES: [u8; 6] = [0x84, 0xDB, 0x74, 0x38, 0x8B, 0xCE];
/// Where DICE's enter branch goes on (`mov byte ptr [esi + 0x184], 1`).
const ENTER_CONT: usize = 0x009E_EB9B;
/// Where DICE's present goes when it does not enter (the `je` target).
const NO_ENTER: usize = 0x009E_EBD1;
/// The game's window (0x4E24F0 reads it).
const GAME_HWND: usize = 0x0155_D020;

/// Frames whose fullscreen retry ran, frames held (not in the foreground), frames held by the background mode.
static ALLOWED: AtomicU32 = AtomicU32::new(0);
static HELD: AtomicU32 = AtomicU32::new(0);
static HELD_BACKGROUND: AtomicU32 = AtomicU32::new(0);
/// Whether the last decision held the retry (for one log line per change).
static HOLDING: AtomicBool = AtomicBool::new(false);
static CHANGES: AtomicU32 = AtomicU32::new(0);

/// Why a retry is held, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    NotForeground,
    Background,
}

/// The test added to DICE's enter decision: the game window must be the foreground window, and a background run never
/// enters fullscreen.
#[must_use]
pub fn decide(background: bool, game_window: usize, foreground: usize) -> Decision {
    if background {
        Decision::Background
    } else if game_window != 0 && foreground == game_window {
        // game_window is never 0 in the game: the present returns at 0x9EEAAE unless it runs on the thread of the
        // window 0x155D020 holds, so the stub runs only once that window exists; the test only keeps a null pair
        // (null foreground during a switch, null window) from counting as the game in front
        Decision::Allow
    } else {
        Decision::NotForeground
    }
}

/// The counts, for the host log.
#[must_use]
pub fn report_line() -> Option<String> {
    let (a, h, b) = (
        ALLOWED.load(Ordering::Relaxed),
        HELD.load(Ordering::Relaxed),
        HELD_BACKGROUND.load(Ordering::Relaxed),
    );
    (a + h + b > 0).then(|| {
        format!(
            "fullscreen_focus: fullscreen retry at 0x{ENTER_SITE:08X}: {a} run (game in the foreground), {h} held (not in the foreground), {b} held (background mode)"
        )
    })
}

fn note(d: Decision) {
    let counter = match d {
        Decision::Allow => &ALLOWED,
        Decision::NotForeground => &HELD,
        Decision::Background => &HELD_BACKGROUND,
    };
    counter.fetch_add(1, Ordering::Relaxed);
    let holding = d != Decision::Allow;
    if HOLDING.swap(holding, Ordering::Relaxed) != holding || CHANGES.load(Ordering::Relaxed) == 0 {
        let n = CHANGES.fetch_add(1, Ordering::Relaxed);
        if n < 16 || n.is_power_of_two() {
            crate::log_line(&match d {
                Decision::Allow => "fullscreen_focus: game window in the foreground: fullscreen retry runs".to_string(),
                Decision::NotForeground => {
                    "fullscreen_focus: game window active but not in the foreground: fullscreen retry held".to_string()
                }
                Decision::Background => "fullscreen_focus: background mode: fullscreen retry held".to_string(),
            });
        }
    }
}

#[cfg(target_arch = "x86")]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> *mut c_void;
}

/// Called only when DICE decided to enter (`bl` set). Returns 1 to let the retry run.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn retry_allowed() -> u8 {
    let game = unsafe { *(GAME_HWND as *const usize) };
    let d = if crate::bgwindow::enabled() {
        Decision::Background
    } else {
        decide(false, game, unsafe { GetForegroundWindow() } as usize)
    };
    note(d);
    u8::from(d == Decision::Allow)
}

/// At 0x9EEB95, in place of `test bl, bl` / `je 0x9EEBD1` / `mov ecx, esi`. `popad` leaves the flags as `test al, al`
/// set them; every register is the caller's again on both exits.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn enter_entry() {
    std::arch::naked_asm!(
        "test bl, bl",
        "jz 2f",
        "pushad",
        "call {allowed}",
        "test al, al",
        "popad",
        "jz 2f",
        "mov ecx, esi",
        "push {cont}",
        "ret",
        "2:",
        "push {no_enter}",
        "ret",
        allowed = sym retry_allowed,
        cont = const ENTER_CONT,
        no_enter = const NO_ENTER,
    );
}

/// Install the detour (every era: the renderer is shared). Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install() -> (usize, usize) {
    let ok =
        unsafe { crate::hooks::install_detour(ENTER_SITE, &ENTER_SITE_BYTES, enter_entry as *const c_void) }.is_some();
    crate::log_line(&format!(
        "fullscreen_focus: fullscreen retry only with the game window in the foreground @ 0x{ENTER_SITE:08X}: {ok}"
    ));
    (usize::from(ok), 1)
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install() -> (usize, usize) {
    (0, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foreground_game_window_runs_the_retry() {
        assert_eq!(decide(false, 0x1234, 0x1234), Decision::Allow);
    }

    #[test]
    fn active_but_not_foreground_holds_it() {
        // another program's window, no foreground window (a switch in progress), no game window yet
        assert_eq!(decide(false, 0x1234, 0x9999), Decision::NotForeground);
        assert_eq!(decide(false, 0x1234, 0), Decision::NotForeground);
        assert_eq!(decide(false, 0, 0), Decision::NotForeground);
    }

    #[test]
    fn background_mode_never_enters() {
        assert_eq!(decide(true, 0x1234, 0x1234), Decision::Background);
        assert_eq!(decide(true, 0x1234, 0x9999), Decision::Background);
    }

    #[test]
    fn site_is_dices_enter_test() {
        // test bl, bl; je rel8 -> NO_ENTER; mov ecx, esi
        assert_eq!(ENTER_SITE_BYTES[..3], [0x84, 0xDB, 0x74]);
        assert_eq!(ENTER_SITE + 4 + ENTER_SITE_BYTES[3] as usize, NO_ENTER);
        assert_eq!(ENTER_SITE_BYTES[4..], [0x8B, 0xCE]);
        assert_eq!(ENTER_SITE + ENTER_SITE_BYTES.len(), ENTER_CONT);
    }

    #[test]
    fn report_counts_each_decision() {
        // no other test calls `note`
        assert!(report_line().is_none());
        note(Decision::NotForeground);
        note(Decision::NotForeground);
        note(Decision::Allow);
        note(Decision::Background);
        let line = report_line().expect("a report after a decision");
        HOLDING.store(false, Ordering::Relaxed);
        CHANGES.store(0, Ordering::Relaxed);
        for c in [&ALLOWED, &HELD, &HELD_BACKGROUND] {
            c.store(0, Ordering::Relaxed);
        }
        assert!(line.contains("1 run"), "{line}");
        assert!(line.contains("2 held (not in the foreground)"), "{line}");
        assert!(line.contains("1 held (background mode)"), "{line}");
        assert!(line.contains("0x009EEB95"), "{line}");
    }
}
