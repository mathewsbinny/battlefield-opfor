//! The main menu's start-request queue (`UiManager::processStartRequests`, 0x951E00) and the `[dev]` trigger.
//!
//! A port of OPFOR's `NoteQueuedStarts` and dev trigger (`project-opfor-bfbc2/src/dll/opfor.cpp:249-292`).
//! - **Every queued start** (Offline Matches / Server Browser joins, Quick Match, Onslaught, the campaign, the dev
//!   trigger, the game's own hostMultiplayer) reaches the game here. Each one that names a level gets the per-level
//!   start: the Onslaught stopwatch is reset for it (`onslaught_hud::on_level_started`) and the persistence level
//!   start is logged. A request still queued the next frame is the same start, not a new one.
//!   TODO(licensing, deferred to the end of the project): OPFOR's per-level licence decision
//!   (`PersistenceLevelStarted`: the WW2 licence grant on WW2 levels only) belongs here too. It is left out on
//!   purpose until the licensing round; `persistence.rs` keeps main's behaviour meanwhile.
//! - **The dev trigger** (`config/opfor.ini` `[dev]`): `level = Levels/MP_005GR`, `autostart = 0|1`,
//!   `autostart_delay_ms = 8000`, F9 (with the game window focused) starts now. `start_type` is the StartRequest
//!   type (1 = hostMultiplayerLocal, the default; 3 = a campaign level start); `start_command` (with `start_args`)
//!   runs that main-menu command instead of queueing a request (e.g. `continueSP`, or `changeGameMod` / `3`).

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

/// The queue (a vector of 0x110-byte StartRequests at UiManager+0x82CD0) and its rules.
pub mod rules {
    pub const QUEUE_OFFSET: usize = 0x0008_2CD0;
    pub const REQUEST_SIZE: usize = 0x110;
    pub const TYPE_OFFSET: usize = 0x0;
    pub const LEVEL_OFFSET: usize = 0x4; // String {begin, end}
    pub const HOST_MULTIPLAYER_LOCAL: i32 = 1;

    /// Requests in a queue whose begin / end pointers are these.
    #[must_use]
    pub const fn queued(begin: usize, end: usize) -> usize {
        if end > begin { (end - begin) / REQUEST_SIZE } else { 0 }
    }

    /// The dev trigger's settings.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DevTrigger {
        pub level: String,
        pub autostart: bool,
        pub delay_ms: u32,
        pub start_type: i32,
        pub start_command: String,
        pub start_args: String,
    }

    impl DevTrigger {
        #[must_use]
        pub fn from_ini(text: &str) -> Self {
            let get = |k: &str| crate::ini::get(text, "dev", k).unwrap_or_default();
            Self {
                level: get("level"),
                autostart: crate::ini::get_bool(text, "dev", "autostart", false),
                delay_ms: get("autostart_delay_ms").parse().unwrap_or(8000),
                start_type: get("start_type").parse().unwrap_or(HOST_MULTIPLAYER_LOCAL),
                start_command: get("start_command"),
                start_args: get("start_args"),
            }
        }

        /// Fire now? (F9 pressed, or the autostart delay since the first menu frame has passed.)
        #[must_use]
        pub fn should_fire(&self, hotkey: bool, since_first_ui_ms: u32) -> bool {
            !self.level.is_empty() && (hotkey || (self.autostart && since_first_ui_ms >= self.delay_ms))
        }
    }

    /// The starts already noted, so a request still queued the next frame is not a new start.
    #[derive(Debug, Default)]
    pub struct Noted {
        last: Vec<(i32, String)>,
    }

    impl Noted {
        /// The queued starts that are new (the queue's (type, level) pairs; an empty queue forgets).
        pub fn new_starts(&mut self, queue: &[(i32, String)]) -> Vec<(i32, String)> {
            let fresh = queue
                .iter()
                .filter(|q| !q.1.is_empty() && !self.last.contains(q))
                .cloned()
                .collect();
            self.last = queue.to_vec();
            fresh
        }
    }
}

const PROCESS_START_REQUESTS: usize = 0x0095_1E00;
/// `sub esp, 1ECh` (6 bytes; the signature goes on with `push ebx; push ebp`)
const PROCESS_START_REQUESTS_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0xEC, 0x01, 0x00, 0x00];
const PROCESS_START_REQUESTS_SIGNATURE: [u8; 8] = [0x81, 0xEC, 0xEC, 0x01, 0x00, 0x00, 0x53, 0x55];

type ProcessFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
static ORIG: OnceLock<ProcessFn> = OnceLock::new();
static DEV: OnceLock<rules::DevTrigger> = OnceLock::new();
static NOTED: Mutex<Option<rules::Noted>> = Mutex::new(None);
static FIRED: AtomicBool = AtomicBool::new(false);
static FIRST_UI_TICK: AtomicU32 = AtomicU32::new(0);
/// The type of the last start noted ([`NO_START`]: none yet): the persistence's fallback when the engine's
/// single-player byte cannot be read (`persistence::rules::session`).
static LAST_START_TYPE: AtomicI32 = AtomicI32::new(NO_START);
const NO_START: i32 = i32::MIN;
/// `GetTickCount` at the last start noted (0: none yet; review EXIT-CRASH-FIX-2b N2).
static LAST_START_TICK: AtomicU32 = AtomicU32::new(0);

/// The type of the last start the queue saw (1 = hostMultiplayerLocal, 3 = a campaign level, 4 = continueSP ...).
pub fn last_start_type() -> Option<i32> {
    Some(LAST_START_TYPE.load(Ordering::Acquire)).filter(|&t| t != NO_START)
}

/// Milliseconds since the last start the queue saw (`None`: none yet).
#[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
pub fn ms_since_last_start() -> Option<u32> {
    let t0 = LAST_START_TICK.load(Ordering::Acquire);
    (t0 != 0).then(|| unsafe { GetTickCount() }.wrapping_sub(t0))
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetTickCount() -> u32;
    fn GetCurrentProcessId() -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetAsyncKeyState(key: i32) -> i16;
    fn GetForegroundWindow() -> *mut c_void;
    fn GetWindowThreadProcessId(wnd: *mut c_void, pid: *mut u32) -> u32;
}

const VK_F9: i32 = 0x78;

fn game_window_focused() -> bool {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid == unsafe { GetCurrentProcessId() }
}

/// The queue's (type, level) pairs (at most 8, as OPFOR reads; `None` when unreadable).
fn read_queue(ui: usize) -> Option<Vec<(i32, String)>> {
    use crate::levelfix::seh::{read_cstr, read_u32};
    let q = ui + rules::QUEUE_OFFSET;
    let begin = read_u32(q)? as usize;
    let end = read_u32(q + 4)? as usize;
    let n = rules::queued(begin, end).min(8);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let r = begin + i * rules::REQUEST_SIZE;
        let kind = read_u32(r + rules::TYPE_OFFSET)? as i32;
        let b = read_u32(r + rules::LEVEL_OFFSET)? as usize;
        let e = read_u32(r + rules::LEVEL_OFFSET + 4)? as usize;
        let level = if b != 0 && e > b {
            read_cstr(b, (e - b).min(127))?
        } else {
            String::new()
        };
        out.push((kind, level));
    }
    Some(out)
}

pub(crate) fn queued_count(ui: usize) -> usize {
    read_queue(ui).map_or(0, |q| q.len())
}

/// Every queued start that names a level: the per-level start (see the module notes).
fn note_queued_starts(ui: usize) {
    let Some(queue) = read_queue(ui) else { return };
    let fresh = match NOTED.lock() {
        Ok(mut g) => g.get_or_insert_with(Default::default).new_starts(&queue),
        Err(_) => return,
    };
    for (kind, level) in fresh {
        LAST_START_TYPE.store(kind, Ordering::Release);
        LAST_START_TICK.store(unsafe { GetTickCount() }.max(1), Ordering::Release);
        crate::onslaught_hud::on_level_started(&level);
        // PAD-AIM-ERA: the pad's console aimer set follows the level (Onslaught's levels play Onslaught's)
        crate::padaimer::on_level_started(&level);
        // STALE-PTR-1: the dev deploy aids drop the previous level's HUD objects
        crate::era_ui::on_level_started();
        // TODO(licensing, deferred): the per-level licence decision (OPFOR's PersistenceLevelStarted) goes here.
        crate::log_line(&format!(
            "start queue: start type {kind} of '{level}' queued - level start noted"
        ));
        // the guards' hits so far (cumulative): the previous level's are the difference (round HK1b, L2 / L3)
        crate::levelfix::hits::report(&format!("before '{level}'"), false);
    }
}

unsafe extern "fastcall" fn detour_process_start_requests(ui: *mut c_void, edx: *mut c_void) {
    let Some(&orig) = ORIG.get() else { return };
    note_queued_starts(ui as usize);
    if let Some(dev) = DEV.get()
        && !dev.level.is_empty()
        && !FIRED.load(Ordering::Acquire)
    {
        let now = unsafe { GetTickCount() }.max(1);
        let first = match FIRST_UI_TICK.compare_exchange(0, now, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => {
                crate::log_line(&format!("start queue: menu UI is running (uiManager={ui:p})"));
                now
            }
            Err(t) => t,
        };
        let hotkey = game_window_focused() && (unsafe { GetAsyncKeyState(VK_F9) } & 1) != 0;
        if dev.should_fire(hotkey, now.wrapping_sub(first)) && !FIRED.swap(true, Ordering::AcqRel) {
            crate::log_line(&format!(
                "dev trigger: {} (queue before: {})",
                if hotkey { "F9" } else { "autostart timer" },
                queued_count(ui as usize)
            ));
            if dev.start_command.is_empty() {
                unsafe { crate::server_browser::queue_start(ui, &dev.level, Some(dev.start_type)) };
                note_queued_starts(ui as usize);
            } else if !crate::hooks::run_main_menu_command(&dev.start_command, &dev.start_args) {
                crate::log_line("dev trigger: main menu not seen yet");
            }
            crate::log_line(&format!(
                "dev trigger: queue after queueing: {} - handing to the game's consumer",
                queued_count(ui as usize)
            ));
            unsafe { orig(ui, edx) };
            crate::log_line(&format!(
                "dev trigger: queue after the game's consumer ran: {}",
                queued_count(ui as usize)
            ));
            return;
        }
    }
    unsafe { orig(ui, edx) }
}

/// Read the `[dev]` trigger and hook the queue (all eras).
pub unsafe fn install(opfor_ini: &str) -> usize {
    let dev = rules::DevTrigger::from_ini(opfor_ini);
    crate::log_line(&format!(
        "dev trigger: level='{}' autostart={} delay={}ms start_type={} start_command='{}' start_args='{}'",
        dev.level, dev.autostart, dev.delay_ms, dev.start_type, dev.start_command, dev.start_args
    ));
    let _ = DEV.set(dev);
    if !unsafe { crate::hooks::bytes_match(PROCESS_START_REQUESTS, &PROCESS_START_REQUESTS_SIGNATURE) } {
        crate::log_line("start queue: processStartRequests bytes differ - not hooked");
        return 0;
    }
    match unsafe {
        crate::hooks::install_detour(
            PROCESS_START_REQUESTS,
            &PROCESS_START_REQUESTS_PROLOGUE,
            detour_process_start_requests as *const c_void,
        )
    } {
        Some(t) => {
            let _ = ORIG.set(unsafe { std::mem::transmute::<*const c_void, ProcessFn>(t) });
            crate::log_line("start queue: hooked processStartRequests @ 0x00951E00");
            1
        }
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn dev_trigger_settings_and_firing() {
        let t = DevTrigger::from_ini(
            "[dev]\nlevel = Levels/MP_005GR\nautostart = 1\nautostart_delay_ms = 3000\nstart_type = 3\nstart_command = changeGameMod\nstart_args = 3\n",
        );
        assert_eq!(t.level, "Levels/MP_005GR");
        assert!(t.autostart);
        assert_eq!((t.delay_ms, t.start_type), (3000, 3));
        assert_eq!(
            (t.start_command.as_str(), t.start_args.as_str()),
            ("changeGameMod", "3")
        );
        assert!(!t.should_fire(false, 2999));
        assert!(t.should_fire(false, 3000));
        assert!(t.should_fire(true, 0));
        let d = DevTrigger::from_ini("[dev]\nforce_ai = false\n");
        assert_eq!(
            (d.delay_ms, d.start_type, d.autostart),
            (8000, HOST_MULTIPLAYER_LOCAL, false)
        );
        assert!(!d.should_fire(true, 99_999), "no level configured: nothing to start");
        let manual = DevTrigger::from_ini("[dev]\nlevel=Levels/MP_001\n");
        assert!(
            !manual.should_fire(false, 99_999) && manual.should_fire(true, 0),
            "F9 only"
        );
    }

    #[test]
    fn a_start_is_noted_once_while_queued() {
        assert_eq!(queued(0x1000, 0x1000 + 2 * REQUEST_SIZE), 2);
        assert_eq!(queued(0x2000, 0x1000), 0);
        let mut n = Noted::default();
        let a = (1, "Levels/MP_005GR".to_string());
        assert_eq!(n.new_starts(std::slice::from_ref(&a)), vec![a.clone()]);
        assert!(
            n.new_starts(std::slice::from_ref(&a)).is_empty(),
            "still queued the next frame"
        );
        assert!(n.new_starts(&[]).is_empty());
        assert_eq!(
            n.new_starts(std::slice::from_ref(&a)),
            vec![a.clone()],
            "the same level started again"
        );
        assert!(
            n.new_starts(&[(1, String::new())]).is_empty(),
            "a request naming no level"
        );
    }
}
