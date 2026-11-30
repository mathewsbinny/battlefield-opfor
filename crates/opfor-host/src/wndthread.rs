//! The game window's thread: a dedicated message-pump thread, and a pump in the job waits.
//!
//! ## The window's thread (round bfo-fix4, the BFBC1 `InMenu` hang)
//!
//! `0x0056ECC0` (the game object's window interface at `+0x90`, vtable `0x01418140` slot 11 at
//! `0x0141816C`; `(mode, affinity)`, `thiscall`, `ret 8`) creates the window in one of three ways,
//! the mode kept at interface `+0x398` (= game object `+0x428`, read each frame by `0x00541590`):
//! - **1**: a thread "MessagePumpThread" (`0x00517BD0` -> `0x0056EC80`) creates the window
//!   (`0x0056B6E0`), sets the event at `+0x3A8` the caller waits on, then runs a blocking
//!   `GetMessageA` / `TranslateMessage` / `DispatchMessageA` loop (`0x00536040`) until WM_QUIT, which
//!   sets `+0x3A0` (game object `+0x430`); `0x00541590` then ends the main loop;
//! - **2**: the caller's own thread creates it; `0x00541590` pumps with `0x00535FD0` each frame;
//! - **3**: a job "createWindow" with the given affinity creates it on a job worker, and each frame
//!   `0x00541590` queues a job "messagePump" (`0x00541580` -> `0x00535FD0`) with the same affinity
//!   (game object `+0x43C`) and waits for the previous one (`0x00508CC0(&0x015667C0)`).
//!
//! The game runs mode 3 (the BFBC1 dump of 2026-11-27: game object `0x0A7B0470`, `+0x428` = 3,
//! `+0x43C` = 8; the "messagePump" job at `0x015667C0`; the host's recorded window thread was
//! 15172, the render worker). So the window belongs to the worker that also runs the render job, and
//! its queue is pumped only by a job that cannot start while that worker is inside
//! `IDXGISwapChain::Present`. When DXGI's Present needs the window's thread (a fullscreen or
//! display-mode transition, delivered through CoreMessaging on dxgi 10.0.26100), the worker waits
//! on itself: Present never returns, the main thread spins in the render wait. The pump below could
//! not help: it runs only on the window's thread, and that thread was the blocked one.
//!
//! The fix ([`window_mode_for`]): the host maps mode 3 to mode 1, the engine's own dedicated
//! message-pump thread. The window then has a thread that does nothing but wait in `GetMessageA`,
//! so DXGI's window work is serviced whatever the main thread and the render worker are doing.
//! `[patches] window_thread = engine` in `opfor.ini` keeps the engine's mode.
//!
//! **Since round fix5 (D4) `engine` is the default** and `dedicated` is opt-in: VR-fix4 found the dedicated
//! thread's window white, windowed and never presented to in BFBC2 and BFBC1 (see [`WindowThreadPolicy::parse`]).
//! With `engine` the BFBC1 Present / InMenu deadlock above can come back; the pump below is its fallback.
//!
//! ## The pump in the job waits (fix 5, kept as the fallback for `window_thread = engine`)
//!
//! The text below assumed the window on the main thread (mode 2); in mode 3 it is a job worker.
//! Each frame the main thread waits for the
//! `renderDispatch` job in `0x00508CC0` (and the sibling waits `0x00508C80`, `0x00508D00`,
//! `0x00508D40`): a spin that runs ready jobs (`0x00A30730`), yields with `SwitchToThread` and polls
//! the job (`0x00A32070`). The game pumps its queue only between frames, in `0x00535FD0`
//! (`PeekMessageA(PM_REMOVE)`, `TranslateMessage`, `DispatchMessageA`, WM_QUIT ends the game).
//!
//! When the display mode changes, the worker's `IDXGISwapChain::Present` waits until the window's
//! thread has processed the window work DXGI queued for it. That thread is the main thread,
//! spinning for the very job that is blocked: a deadlock (the BF1943 boot hang after
//! `changeResolution`, 2026-11-27).
//!
//! The first fix serviced sent messages only (`PM_QS_SENDMESSAGE`). The verification run had it
//! installed and active, and the deadlock remained, with CoreMessaging.dll frames under DXGI on the
//! blocked worker. On this Windows build (dxgi 10.0.26100) the window thread's part of the
//! transition is not a cross-thread `SendMessage` but work delivered through the thread's queue,
//! which only a real retrieve-and-dispatch pump runs. So the wait now pumps like the game does:
//! [`hook_switch_to_thread`] (the payload's `SwitchToThread` import) on the window's thread, when
//! `GetQueueStatus(QS_ALLINPUT)` shows anything queued, runs `PeekMessageA(PM_REMOVE)` /
//! `TranslateMessage` / `DispatchMessageA`. This is the loop of `0x00535FD0`, run earlier.
//!
//! Why this takes no input from the game: the game reads input from what its window procedure
//! receives (WM_INPUT, WM_KEY*, WM_MOUSE*, WM_CHAR), and `0x00535FD0` does nothing with a message but
//! translate and dispatch it, except WM_QUIT. Dispatching here delivers the same messages, in the
//! same order, to the same window procedure, a part of a frame earlier. A WM_QUIT is put back with
//! `PostQuitMessage` and pumping stops, so the game's own pump still sees it and ends the game. On
//! every other thread, while nested, or with an empty queue, the hook is a plain `SwitchToThread`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// `GetQueueStatus`: any message (input, posted, sent, timer, paint, hotkey).
pub const QS_ALLINPUT: u32 = 0x04FF;
/// `PeekMessage`: remove the message from the queue.
pub const PM_REMOVE: u32 = 0x0001;
/// `WM_QUIT`.
pub const WM_QUIT: u32 = 0x0012;
/// At most this many messages per yield, so a flood cannot starve the job poll.
pub const MAX_PER_YIELD: u32 = 64;

static WINDOW_THREAD: AtomicU32 = AtomicU32::new(0);
static IN_PUMP: AtomicBool = AtomicBool::new(false);
static PUMPS: AtomicU64 = AtomicU64::new(0);
static DISPATCHED: AtomicU64 = AtomicU64::new(0);

/// `0x0056ECC0`'s window modes.
pub const WINDOW_MODE_DEDICATED_THREAD: i32 = 1;
/// The caller's thread owns the window (the host never asks for it; named for the tests and docs).
#[allow(dead_code)]
pub const WINDOW_MODE_CALLER_THREAD: i32 = 2;
/// A job worker owns the window, pumped by a per-frame job.
pub const WINDOW_MODE_JOB_WORKER: i32 = 3;

/// Who owns the game window (`[patches] window_thread` in `opfor.ini`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowThreadPolicy {
    /// The engine's dedicated message-pump thread (mode 1) instead of a job worker (mode 3).
    Dedicated,
    /// Whatever the engine asks for.
    Engine,
}

impl WindowThreadPolicy {
    /// `engine` (the default, also for a missing or unknown value) or `dedicated`.
    ///
    /// Round fix5 (D4, the coordinator's decision until D4 is fixed): VR-fix4 saw `dedicated` leave the BFBC2 and
    /// BFBC1 windows white, windowed and unpainted while the engine's frames ran (menu commands, the dev trigger,
    /// a hooked Present), and `engine` render both fullscreen. The cause is not proven offline: the window is created
    /// on MessagePumpThread (mode 1), the swap chain and Present on the render worker; what keeps the client from
    /// being presented to (the swap chain's OutputWindow or its fullscreen transition with the window on another
    /// thread) needs a live dump of a white session and the [debug] probes. `dedicated` stays selectable.
    #[must_use]
    pub fn parse(value: Option<&str>) -> Self {
        match value.map(|v| v.trim().to_ascii_lowercase()) {
            Some(v) if v == "dedicated" => Self::Dedicated,
            _ => Self::Engine,
        }
    }
}

/// The mode `0x0056ECC0` is given for the mode the engine asked for.
#[must_use]
pub fn window_mode_for(requested: i32, policy: WindowThreadPolicy) -> i32 {
    if policy == WindowThreadPolicy::Dedicated && requested == WINDOW_MODE_JOB_WORKER {
        WINDOW_MODE_DEDICATED_THREAD
    } else {
        requested
    }
}

/// Record the thread that created (and therefore owns) the game window; the first one wins.
pub fn note_window_thread(tid: u32) {
    let _ = WINDOW_THREAD.compare_exchange(0, tid, Ordering::AcqRel, Ordering::Acquire);
}

/// The game window's thread id, or 0 before the window exists.
pub fn window_thread() -> u32 {
    WINDOW_THREAD.load(Ordering::Acquire)
}

/// (pump passes that dispatched something, messages dispatched) since start.
pub fn stats() -> (u64, u64) {
    (
        PUMPS.load(Ordering::Relaxed),
        DISPATCHED.load(Ordering::Relaxed),
    )
}

/// Whether a yield on thread `current` must first pump: only on the window's own thread, only
/// when `GetQueueStatus(QS_ALLINPUT)` reports messages currently in the queue (its high word),
/// and never re-entrantly (a handler that itself spins must not pump inside itself).
#[must_use]
pub fn should_pump(current: u32, window: u32, queue_status: u32, nested: bool) -> bool {
    window != 0 && current == window && !nested && (queue_status >> 16) & QS_ALLINPUT != 0
}

/// The messages the game's window procedure (`0x0056AB20`) ends the game on, by name: WM_CLOSE,
/// WM_DESTROY (both PostQuitMessage), WM_SYSCOMMAND SC_CLOSE (Alt+F4, the close box), WM_COMMAND
/// IDCANCEL (DestroyWindow), and the session-end pair.
#[must_use]
pub fn closing_message(msg: u32, wparam: usize) -> Option<&'static str> {
    match msg {
        0x0002 => Some("WM_DESTROY"),
        0x0010 => Some("WM_CLOSE"),
        0x0011 => Some("WM_QUERYENDSESSION"),
        0x0016 => Some("WM_ENDSESSION"),
        0x0111 if wparam & 0xFFFF == 2 => Some("WM_COMMAND IDCANCEL"),
        0x0112 if wparam & 0xFFF0 == 0xF060 => Some("WM_SYSCOMMAND SC_CLOSE"),
        _ => None,
    }
}

/// What the pump does with one retrieved message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Translate and dispatch it, then look for the next one.
    Dispatch,
    /// WM_QUIT: put it back for the game's own pump and stop.
    RepostQuitAndStop,
}

/// The pump's decision for a message, the same as the game's `0x00535FD0` except that WM_QUIT is
/// handed back rather than consumed.
#[must_use]
pub fn step_for(message: u32) -> Step {
    if message == WM_QUIT {
        Step::RepostQuitAndStop
    } else {
        Step::Dispatch
    }
}

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetQueueStatus(flags: u32) -> u32;
        pub fn PeekMessageA(
            msg: *mut Msg,
            hwnd: *mut c_void,
            min: u32,
            max: u32,
            remove: u32,
        ) -> i32;
        pub fn TranslateMessage(msg: *const Msg) -> i32;
        pub fn DispatchMessageA(msg: *const Msg) -> isize;
        pub fn PostQuitMessage(code: i32);
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetCurrentThreadId() -> u32;
        pub fn SwitchToThread() -> i32;
    }

    /// `MSG`, with room to spare for the private field newer SDKs append.
    #[repr(C)]
    pub struct Msg {
        pub hwnd: *mut c_void,
        pub message: u32,
        pub wparam: usize,
        pub lparam: isize,
        pub time: u32,
        pub pt: [i32; 2],
        pub private: [u32; 4],
    }
}

/// The calling thread's id.
#[cfg(windows)]
pub fn current_thread() -> u32 {
    unsafe { sys::GetCurrentThreadId() }
}

/// Pump the window thread's queue if this is that thread and anything is queued. Returns the
/// number of messages dispatched.
#[cfg(windows)]
pub fn pump_window_messages() -> u32 {
    let window = window_thread();
    if window == 0 {
        return 0;
    }
    let current = current_thread();
    if current != window {
        return 0;
    }
    let status = unsafe { sys::GetQueueStatus(QS_ALLINPUT) };
    WINDOW_YIELDS.fetch_add(1, Ordering::Relaxed);
    if (status >> 16) & QS_ALLINPUT != 0 {
        WINDOW_YIELDS_QUEUED.fetch_add(1, Ordering::Relaxed);
    }
    log_window_yields();
    if !should_pump(current, window, status, IN_PUMP.load(Ordering::Acquire)) {
        return 0;
    }
    IN_PUMP.store(true, Ordering::Release);
    let mut msg = sys::Msg {
        hwnd: std::ptr::null_mut(),
        message: 0,
        wparam: 0,
        lparam: 0,
        time: 0,
        pt: [0; 2],
        private: [0; 4],
    };
    let mut n = 0u32;
    while n < MAX_PER_YIELD
        && unsafe { sys::PeekMessageA(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0
    {
        match step_for(msg.message) {
            Step::RepostQuitAndStop => {
                crate::log_line(&format!(
                    "wndthread: WM_QUIT ({}) seen in a job wait; put back for the game's pump",
                    msg.wparam as i32
                ));
                unsafe { sys::PostQuitMessage(msg.wparam as i32) };
                break;
            }
            Step::Dispatch => unsafe {
                sys::TranslateMessage(&msg);
                sys::DispatchMessageA(&msg);
            },
        }
        n += 1;
    }
    IN_PUMP.store(false, Ordering::Release);
    if n > 0 {
        PUMPS.fetch_add(1, Ordering::Relaxed);
        DISPATCHED.fetch_add(u64::from(n), Ordering::Relaxed);
    }
    n
}

/// The payload's `KERNEL32!SwitchToThread`: pump the window thread's queue, then yield.
///
/// # Safety
/// Called by the mapped Frostbite image through its import table, like `SwitchToThread`.
#[cfg(windows)]
pub unsafe extern "system" fn hook_switch_to_thread() -> i32 {
    let n = pump_window_messages();
    if n > 0 {
        log_pump(n);
    }
    unsafe { sys::SwitchToThread() }
}

/// The window interface's vtable slot of `0x0056ECC0` (vtable `0x01418140`, slot 11).
pub const WINDOW_CREATE_SLOT: usize = 0x0141_816C;
/// The engine's window-creation method.
pub const WINDOW_CREATE_FN: usize = 0x0056_ECC0;

#[cfg(target_arch = "x86")]
type WindowCreateFn = unsafe extern "fastcall" fn(*mut std::ffi::c_void, usize, i32, u32);

#[cfg(target_arch = "x86")]
static WINDOW_POLICY: std::sync::OnceLock<WindowThreadPolicy> = std::sync::OnceLock::new();

/// `0x0056ECC0` (`thiscall`, two stack arguments; `fastcall` with the unused `edx` has the same
/// frame and the same `ret 8`).
#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_window_create(
    this: *mut std::ffi::c_void,
    edx: usize,
    mode: i32,
    affinity: u32,
) {
    let policy = WINDOW_POLICY
        .get()
        .copied()
        .unwrap_or(WindowThreadPolicy::parse(None));
    let used = window_mode_for(mode, policy);
    crate::log_line(&format!(
        "wndthread: window creation mode {mode} (affinity {affinity}) on thread {} -> mode {used}{}",
        current_thread(),
        if used == mode {
            ""
        } else {
            " (the engine's dedicated MessagePumpThread)"
        }
    ));
    let orig: WindowCreateFn = unsafe { std::mem::transmute(WINDOW_CREATE_FN) };
    unsafe { orig(this, edx, used, affinity) };
    crate::log_line(&format!(
        "wndthread: window created; its thread is {} (mode {used})",
        window_thread()
    ));
}

/// Route the window interface's slot through [`detour_window_create`]. 1 when installed.
///
/// # Safety
/// The mapped Frostbite image must be in place and not yet running.
#[cfg(target_arch = "x86")]
pub unsafe fn install(policy: WindowThreadPolicy) -> usize {
    let _ = WINDOW_POLICY.set(policy);
    if policy == WindowThreadPolicy::Engine {
        crate::log_line("wndthread: window_thread = engine (the engine's own window thread)");
        return 0;
    }
    let slot = WINDOW_CREATE_SLOT as *const u32;
    if unsafe { *slot } != WINDOW_CREATE_FN as u32 {
        crate::log_line(&format!(
            "wndthread: window-creation slot 0x{WINDOW_CREATE_SLOT:08X} holds 0x{:08X}, not 0x{WINDOW_CREATE_FN:08X}; not installed",
            unsafe { *slot }
        ));
        return 0;
    }
    let detour = (detour_window_create as *const () as u32).to_le_bytes();
    if unsafe { crate::hooks::write_code(WINDOW_CREATE_SLOT, &detour) } {
        crate::log_line(
            "wndthread: window creation hooked (slot 0x0141816C): job-worker window (mode 3) -> dedicated MessagePumpThread (mode 1)",
        );
        1
    } else {
        0
    }
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install(_policy: WindowThreadPolicy) -> usize {
    0
}

static WINDOW_YIELDS: AtomicU64 = AtomicU64::new(0);
static WINDOW_YIELDS_QUEUED: AtomicU64 = AtomicU64::new(0);

/// Every [`PUMP_LOG_EVERY_SECS`] while the window's thread yields: how often, and how often
/// `GetQueueStatus` showed something queued (the 2026-11-27 runs never showed a pass, and the log
/// could not tell "never yields here" from "never has anything queued").
#[cfg(windows)]
fn log_window_yields() {
    use std::sync::Mutex;
    use std::time::Instant;
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if let Ok(mut last) = LAST.try_lock() {
        let now = Instant::now();
        if last.is_none_or(|t| now.duration_since(t).as_secs() >= PUMP_LOG_EVERY_SECS) {
            *last = Some(now);
            crate::log_line(&format!(
                "wndthread: the window's thread {} yielded {} time(s) in job waits, {} with messages queued; {} pump pass(es)",
                window_thread(),
                WINDOW_YIELDS.load(Ordering::Relaxed),
                WINDOW_YIELDS_QUEUED.load(Ordering::Relaxed),
                PUMPS.load(Ordering::Relaxed)
            ));
        }
    }
}

/// The pump passes logged one by one.
pub const PUMP_LOG_FIRST: u64 = 20;
/// The interval of the running total after them.
pub const PUMP_LOG_EVERY_SECS: u64 = 10;

/// Log the pump: its first [`PUMP_LOG_FIRST`] passes one by one, then a total every
/// [`PUMP_LOG_EVERY_SECS`] while it keeps dispatching.
#[cfg(windows)]
fn log_pump(n: u32) {
    use std::sync::Mutex;
    use std::time::Instant;
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let (passes, total) = stats();
    if passes <= PUMP_LOG_FIRST {
        crate::log_line(&format!(
            "wndthread: dispatched {n} message(s) on the window thread during a job wait (pass {passes})"
        ));
        return;
    }
    if let Ok(mut last) = LAST.try_lock() {
        let now = Instant::now();
        if last.is_none_or(|t| now.duration_since(t).as_secs() >= PUMP_LOG_EVERY_SECS) {
            *last = Some(now);
            crate::log_line(&format!(
                "wndthread: {total} message(s) dispatched in {passes} pump passes during job waits so far"
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUEUED: u32 = 0x0001 << 16; // QS_KEY currently in the queue

    #[test]
    fn pumps_only_on_the_window_thread_with_something_queued() {
        assert!(should_pump(7, 7, QUEUED, false));
        assert!(should_pump(7, 7, 0x0040 << 16, false)); // a sent message
        assert!(should_pump(7, 7, 0x0008 << 16, false)); // a posted message
        // another thread (the render worker, the job workers) never pumps
        assert!(!should_pump(8, 7, QUEUED, false));
        // no window yet
        assert!(!should_pump(7, 0, QUEUED, false));
        // an empty queue; bits only in the low word ("added since the last call") are not queued
        assert!(!should_pump(7, 7, 0, false));
        assert!(!should_pump(7, 7, 0x0001, false));
        // never inside a dispatched message's own handler
        assert!(!should_pump(7, 7, QUEUED, true));
    }

    #[test]
    fn wm_quit_goes_back_to_the_game() {
        assert_eq!(step_for(WM_QUIT), Step::RepostQuitAndStop);
        for m in [0x0100u32, 0x0102, 0x0200, 0x00FF, 0x0005, 0x0113] {
            assert_eq!(step_for(m), Step::Dispatch, "{m:#x}");
        }
    }

    #[test]
    fn the_closing_messages_are_named() {
        assert_eq!(closing_message(0x0010, 0), Some("WM_CLOSE"));
        assert_eq!(closing_message(0x0002, 0), Some("WM_DESTROY"));
        assert_eq!(
            closing_message(0x0112, 0xF060),
            Some("WM_SYSCOMMAND SC_CLOSE")
        );
        assert_eq!(
            closing_message(0x0112, 0xF063),
            Some("WM_SYSCOMMAND SC_CLOSE")
        );
        assert_eq!(closing_message(0x0112, 0xF020), None); // SC_MINIMIZE
        assert_eq!(closing_message(0x0111, 0x0002), Some("WM_COMMAND IDCANCEL"));
        assert_eq!(closing_message(0x0111, 0x0001), None);
        assert_eq!(closing_message(0x0100, 0x1B), None); // a key press is not a close
    }

    #[test]
    fn the_flags_are_the_win32_values() {
        assert_eq!(QS_ALLINPUT, 0x04FF);
        assert_eq!(PM_REMOVE, 1);
        assert_eq!(WM_QUIT, 0x12);
    }

    #[test]
    fn a_job_worker_window_becomes_the_dedicated_pump_thread() {
        let d = WindowThreadPolicy::Dedicated;
        assert_eq!(
            window_mode_for(WINDOW_MODE_JOB_WORKER, d),
            WINDOW_MODE_DEDICATED_THREAD
        );
        // the other modes already have a thread that pumps
        assert_eq!(window_mode_for(WINDOW_MODE_DEDICATED_THREAD, d), 1);
        assert_eq!(window_mode_for(WINDOW_MODE_CALLER_THREAD, d), 2);
        assert_eq!(window_mode_for(0, d), 0);
        // `engine` passes everything through
        let e = WindowThreadPolicy::Engine;
        for m in 0..5 {
            assert_eq!(window_mode_for(m, e), m);
        }
    }

    #[test]
    fn the_policy_defaults_to_the_engines_thread() {
        // fix5 D4: `engine` until the dedicated thread's white window is fixed
        assert_eq!(WindowThreadPolicy::parse(None), WindowThreadPolicy::Engine);
        assert_eq!(
            WindowThreadPolicy::parse(Some("")),
            WindowThreadPolicy::Engine
        );
        assert_eq!(
            WindowThreadPolicy::parse(Some(" Dedicated ")),
            WindowThreadPolicy::Dedicated
        );
        assert_eq!(
            WindowThreadPolicy::parse(Some("engine")),
            WindowThreadPolicy::Engine
        );
        assert_eq!(
            WindowThreadPolicy::parse(Some("bogus")),
            WindowThreadPolicy::Engine
        );
    }

    #[test]
    fn the_slot_is_slot_11_of_the_window_vtable() {
        assert_eq!(WINDOW_CREATE_SLOT, 0x0141_8140 + 11 * 4);
    }

    #[test]
    fn the_first_window_thread_wins() {
        note_window_thread(41);
        note_window_thread(42);
        assert_eq!(window_thread(), 41);
    }
}
