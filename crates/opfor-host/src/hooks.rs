//! Verified x86 inline detour engine & Tier 1 build-795745 patches/hooks for `opfor-host`.
//!
//! Applied directly to the mapped `0x00400000..0x01D13000` Frostbite image BEFORE
//! Frostbite executes its first instruction.

#![allow(dead_code, non_snake_case)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use opfor_vfs::{ModeId, ModeTable};

use crate::win32::{self, DWORD, MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE};

pub mod bc2_795745 {
    pub const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
    pub const TLS_INDEX_VA: usize = 0x0187_AC7C;

    // Local in-memory transport
    pub const TRANSPORT_SELECT: usize = 0x0054_AF2C;
    pub const TRANSPORT_SELECT_END: usize = 0x0054_AF42;
    pub const TRANSPORT_SELECT_BYTES: [u8; 22] = [
        0x84, 0xDB, 0x74, 0x04, 0x33, 0xED, 0xEB, 0x0E, 0x33, 0xD2, 0x38, 0x54, 0x24, 0x1C, 0x0F, 0x95, 0xC2, 0x83,
        0xC2, 0x01, 0x8B, 0xEA,
    ];

    // Mode switch (`0x0075FCB0`); gate cave (`0x75FCC0`), labels (`0x75FDA4`), and menu config
    // (`0x75AEA7..0x75AEB7`) are owned by `era_table.rs` (`GM2`).
    pub const SET_GAME_MOD: usize = 0x0075_FCB0;
    pub const SET_GAME_MOD_PROLOGUE: [u8; 8] = [0x83, 0xEC, 0x0C, 0x55, 0x8B, 0x6C, 0x24, 0x14];

    // Main-menu extern getter & APT value constructors
    pub const MENU_EXTERN_GETTER: usize = 0x0076_EC30;
    pub const MENU_EXTERN_GETTER_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0xDC, 0x00, 0x00, 0x00];
    pub const MAKE_INT: usize = 0x00F7_C5D0;

    // Startup profile gameMod string parser (`0x008FF330`)
    pub const PARSE_GAME_MOD: usize = 0x008F_F330;
    pub const PARSE_GAME_MOD_PROLOGUE: [u8; 6] = [0x56, 0x8B, 0x74, 0x24, 0x08, 0x56];

    // UI manager per-frame flag update (`0x0092A160`)
    pub const UI_FLAGS: usize = 0x0092_A160;
    pub const UI_FLAGS_PROLOGUE: [u8; 10] = [0x56, 0x8B, 0xF1, 0x80, 0xBE, 0x2A, 0x3F, 0x0C, 0x00, 0x00];

    // Main-menu FSCommand dispatcher (`0x0077BC10`)
    pub const MAIN_MENU_DISPATCHER: usize = 0x0077_BC10;
    pub const MAIN_MENU_DISPATCHER_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0x08, 0x0A, 0x00, 0x00];

    // Offline <4-player scoring minimum checks
    pub const MIN_PLAYER_CHECKS: [usize; 5] = [0x0086_5F36, 0x0086_FD12, 0x0084_2E6A, 0x0084_2E9A, 0x0083_B591];
}

pub struct GameModeState {
    pub table: ModeTable,
    pub active: ModeId,
    pub hub_active: bool,
}

impl GameModeState {
    pub fn new(installed_mask: u32) -> Self {
        PACIFIC_ACTIVE.store(false, Ordering::Release);
        Self {
            table: ModeTable::new(installed_mask),
            active: ModeId::Bfbc2,
            hub_active: true,
        }
    }

    pub fn select_mode(&mut self, requested: ModeId) -> ModeId {
        let resolved = self.table.resolve_request(requested);
        self.active = resolved;
        self.hub_active = false;
        PACIFIC_ACTIVE.store(resolved == ModeId::Bf1943, Ordering::Release);
        resolved
    }

    pub const fn menu_code(&self) -> i32 {
        self.active.engine_mode()
    }
}

pub static STATE: Mutex<Option<GameModeState>> = Mutex::new(None);
static PACIFIC_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Lock-free check for whether Battlefield 1943 (Pacific War) is the active era.
#[inline]
pub fn is_pacific_active() -> bool {
    PACIFIC_ACTIVE.load(Ordering::Relaxed)
}

/// BF43-ERA-02: whether the era launched on BF1943's engine mode is BF1943+ (`launch.ini` `mode=bf1943plus`), not
/// Vanilla. Set once at start; the engine mode is BF1943's either way.
static BF1943_PLUS: AtomicBool = AtomicBool::new(false);

/// The era this session runs: the active engine mode's, BF1943+ when it was launched on BF1943's.
#[must_use]
pub fn active_era() -> opfor_vfs::EraId {
    let mode = STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2);
    era_of(mode, BF1943_PLUS.load(Ordering::Relaxed))
}

/// The era of engine mode `mode`: BF1943+ when `plus` and the mode is BF1943's.
#[must_use]
pub const fn era_of(mode: ModeId, plus: bool) -> opfor_vfs::EraId {
    if plus && matches!(mode, ModeId::Bf1943) {
        opfor_vfs::EraId::Bf1943Plus
    } else {
        opfor_vfs::EraId::of_mode(mode)
    }
}

/// Lock-free: whether BF1943's engine mode runs BF1943+ this session (BF43-ERA-02).
#[inline]
pub fn is_bf1943_plus() -> bool {
    BF1943_PLUS.load(Ordering::Relaxed)
}

/// Records the era `launch.ini` named (BF43-ERA-02).
pub fn set_launch_era(era: opfor_vfs::EraId) {
    BF1943_PLUS.store(era == opfor_vfs::EraId::Bf1943Plus, Ordering::Release);
}

static mut LABEL_BUF: [u8; 9] = *b"BFBC2Nam\0";
static mut MENU_CONFIG_BUF: [u8; 32] = {
    let mut b = [0u8; 32];
    let src = b"nam_menuConfig";
    let mut i = 0;
    while i < src.len() {
        b[i] = src[i];
        i += 1;
    }
    b
};

#[cfg(target_arch = "x86")]
type SetGameModFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32);
#[cfg(target_arch = "x86")]
type ExternGetterFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8) -> u32;
#[cfg(target_arch = "x86")]
type ParseGameModFn = unsafe extern "cdecl" fn(*const u8) -> i32;
#[cfg(target_arch = "x86")]
type UiFlagsFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
#[cfg(target_arch = "x86")]
type MainMenuDispFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8, *const u8);
#[cfg(target_arch = "x86")]
type MakeIntFn = unsafe extern "cdecl" fn(i32) -> u32;

#[cfg(target_arch = "x86")]
static ORIG_SET_GAME_MOD: OnceLock<SetGameModFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_EXTERN_GETTER: OnceLock<ExternGetterFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_PARSE_GAME_MOD: OnceLock<ParseGameModFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_UI_FLAGS: OnceLock<UiFlagsFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_MAIN_MENU_DISP: OnceLock<MainMenuDispFn> = OnceLock::new();

/// `changeResolution` safety net (`display_mode`): when the last menu command came, when
/// `legalDone` came, and the argument of a held call.
#[cfg(target_arch = "x86")]
static LAST_MENU_CMD_AT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
#[cfg(target_arch = "x86")]
static LEGAL_DONE_AT: OnceLock<std::time::Instant> = OnceLock::new();
#[cfg(target_arch = "x86")]
static HELD_RESOLUTION: Mutex<Option<String>> = Mutex::new(None);

#[cfg(target_arch = "x86")]
fn boot_settled_now() -> bool {
    let now = std::time::Instant::now();
    let since_cmd = LAST_MENU_CMD_AT
        .lock()
        .ok()
        .and_then(|g| g.map(|t| now.duration_since(t).as_secs_f32()))
        .unwrap_or(f32::MAX);
    let since_legal = LEGAL_DONE_AT.get().map(|t| now.duration_since(*t).as_secs_f32());
    crate::display_mode::boot_settled(crate::dx_overlay::game_window_visible(), since_legal, since_cmd)
}

/// Decide a `changeResolution` (true: the engine must not see it now).
#[cfg(target_arch = "x86")]
unsafe fn guard_change_resolution(args: &str) -> bool {
    use crate::display_mode::{Action, adapter_modes, current_mode, decide, nth_eligible, parse_index};
    let requested = parse_index(args).and_then(|i| nth_eligible(&unsafe { adapter_modes() }, i));
    let current = unsafe { current_mode() };
    let booting = !boot_settled_now();
    let action = decide(requested, current, booting);
    crate::log_line(&format!(
        "display: changeResolution('{args}') asks {requested:?}, current {current:?}, booting={booting} -> {action:?}"
    ));
    match action {
        Action::IgnoreCurrent => true,
        Action::Defer => {
            if let Ok(mut g) = HELD_RESOLUTION.lock() {
                *g = Some(args.to_string());
            }
            true
        }
        Action::Pass => false,
    }
}

/// Apply a held `changeResolution` once the boot has settled (called every UI frame, main thread).
#[cfg(target_arch = "x86")]
unsafe fn apply_held_resolution() {
    let held = match HELD_RESOLUTION.try_lock() {
        Ok(g) if g.is_some() => g.clone(),
        _ => return,
    };
    if !boot_settled_now() {
        return;
    }
    if let Ok(mut g) = HELD_RESOLUTION.lock() {
        *g = None;
    }
    let Some(args) = held else { return };
    let menu_self = live_menu_self();
    let Some(&orig) = ORIG_MAIN_MENU_DISP.get() else {
        return;
    };
    if menu_self == 0 {
        return;
    }
    use crate::display_mode::{adapter_modes, current_mode, nth_eligible, parse_index};
    let requested = parse_index(&args).and_then(|i| nth_eligible(&unsafe { adapter_modes() }, i));
    let current = unsafe { current_mode() };
    if let (Some(r), Some(c)) = (requested, current)
        && r.same_as(&c)
    {
        crate::log_line(&format!(
            "display: held changeResolution('{args}') is the current mode now; dropped"
        ));
        return;
    }
    crate::log_line(&format!(
        "display: applying held changeResolution('{args}') ({requested:?}) after the boot"
    ));
    let name = b"changeResolution\0";
    let cargs = std::ffi::CString::new(args).unwrap_or_default();
    unsafe {
        orig(
            menu_self as *mut c_void,
            std::ptr::null_mut(),
            name.as_ptr(),
            cargs.as_ptr().cast(),
        )
    };
}

#[cfg(target_arch = "x86")]
static INTRO_WATCHDOG: Mutex<Option<crate::intro_watchdog::Watchdog>> = Mutex::new(None);

/// The intro-list watchdog (`intro_watchdog`), every UI frame on the main thread.
/// End the main menu's stock BFBC2 intro movie list immediately and emit `exitIntroState`.
/// Used by `intro_watchdog` on stall and by `ModeId::Bf1943` on `legalDone` so BF1943 skips
/// stock BFBC2 intro cinematics (`UIMAESRB_French_English` / `UIMALogos` / `UIMADolby`) and
/// advances directly into its own main menu (`startBackgroundMovie`).
#[cfg(target_arch = "x86")]
unsafe fn force_exit_intro_state(reason: &str) -> bool {
    use crate::intro_watchdog::engine;
    let Some(ui) = engine::ui() else {
        return false;
    };
    let screen = live_menu_self();
    if screen < 0x10000 {
        return false;
    }
    let n = engine::intro_list(screen).map_or(3, |(cnt, _)| cnt);
    type ThisFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
    type SendEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
    let stop_a: ThisFn = unsafe { std::mem::transmute(0x0074_38B0usize) };
    let stop_b: ThisFn = unsafe { std::mem::transmute(0x0074_3A30usize) };
    let send: SendEvtFn = unsafe { std::mem::transmute(0x0092_9A70usize) };
    unsafe {
        stop_a(screen as *mut c_void, std::ptr::null_mut());
        stop_b(screen as *mut c_void, std::ptr::null_mut());
    }
    let _ = engine::write_u32(ui + engine::INTRO_INDEX, n + 1);
    unsafe { send(ui as *mut c_void, std::ptr::null_mut(), b"exitIntroState\0".as_ptr()) };
    crate::log_line(&format!(
        "intro({reason}): ended intro list (index -> {}), sent 'exitIntroState'",
        n + 1
    ));
    true
}

#[cfg(target_arch = "x86")]
unsafe fn run_intro_watchdog() {
    use crate::intro_watchdog::{Kick, Watchdog, engine};
    // the console menus only: their PC intro movies are hidden (VfsRouter skip_intro) or missing;
    // BFBC2's and Vietnam's play and finish as DICE made them
    let console = STATE
        .try_lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| matches!(s.active, ModeId::Bf1943 | ModeId::Bfbc1)))
        .unwrap_or(false);
    if !console {
        return;
    }
    let Some(ui) = engine::ui() else { return };
    let Some((flag, index)) = engine::intro_state(ui) else {
        return;
    };
    let screen = live_menu_self();
    let list = if screen >= 0x10000 {
        engine::intro_list(screen)
    } else {
        None
    };
    let count = list.as_ref().map_or(u32::MAX - 1, |l| l.0);
    let kick = match INTRO_WATCHDOG.try_lock() {
        Ok(mut g) => g
            .get_or_insert_with(Watchdog::default)
            .poll(flag, index, count, std::time::Instant::now()),
        Err(_) => None,
    };
    let Some(kick) = kick else { return };
    let entries = list.as_ref().map_or_else(
        || "unreadable".to_string(),
        |(n, es)| {
            let shown: Vec<String> = es
                .iter()
                .enumerate()
                .map(|(k, e)| {
                    let names: Vec<String> = e.iter().filter_map(|&w| engine::as_cstr(w)).collect();
                    format!(
                        "#{k} [{:#010X} {:#010X} {:#010X}]{}",
                        e[0],
                        e[1],
                        e[2],
                        if names.is_empty() {
                            String::new()
                        } else {
                            format!(" {names:?}")
                        }
                    )
                })
                .collect();
            format!("{n} entries: {}", shown.join("; "))
        },
    );
    crate::log_line(&format!(
        "intro: stalled at index {index} of {count} ({kick:?}); intro list {entries}"
    ));
    match kick {
        Kick::Skip => {
            if let (Some(&orig), true) = (ORIG_MAIN_MENU_DISP.get(), screen != 0) {
                unsafe {
                    orig(
                        screen as *mut c_void,
                        std::ptr::null_mut(),
                        b"skipMovie\0".as_ptr(),
                        b"\0".as_ptr(),
                    )
                };
                crate::log_line("intro: sent 'skipMovie'");
            }
        }
        Kick::Force => {
            let Some((n, _)) = list else {
                crate::log_line("intro: the intro list is unreadable; not forcing exitIntroState");
                return;
            };
            // as 0x760270 ends the list: stop the movies, step the index past the list, send the event
            type ThisFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
            type SendEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
            let stop_a: ThisFn = unsafe { std::mem::transmute(0x0074_38B0usize) };
            let stop_b: ThisFn = unsafe { std::mem::transmute(0x0074_3A30usize) };
            let send: SendEvtFn = unsafe { std::mem::transmute(0x0092_9A70usize) };
            unsafe {
                stop_a(screen as *mut c_void, std::ptr::null_mut());
                stop_b(screen as *mut c_void, std::ptr::null_mut());
            }
            let _ = engine::write_u32(ui + engine::INTRO_INDEX, n + 1);
            unsafe { send(ui as *mut c_void, std::ptr::null_mut(), b"exitIntroState\0".as_ptr()) };
            crate::log_line(&format!(
                "intro: forced the end of the list (index -> {}), sent 'exitIntroState'",
                n + 1
            ));
        }
    }
}

/// The main menu's last screen pointer seen by the dispatcher. Never call through it directly: the screen is freed at
/// a level load (0x909710 deletes [UI + 0x82B24] and nulls it), so every caller goes through [`live_menu_self`].
#[cfg(target_arch = "x86")]
static MENU_SELF: AtomicUsize = AtomicUsize::new(0);

/// The engine's quit flag: the main menu's `quitgame` (0x77C11E) and the shared `quit` set it; the frame 0x56F580
/// then posts WM_CLOSE to the game window (0x56FB97 - 0x56FBAC).
pub const ENGINE_QUIT_FLAG: usize = 0x0155_CFEC;

static QUIT_FLUSHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Save the stats once on the way out, whichever path ends the game (fix5 D7): the custom menu's Exit Game, the
/// engine's own quit (the quit flag 0x0155CFEC set by the native `quitgame` / `quit`: the frame then posts WM_CLOSE,
/// `levelfix::diag`'s PostMessageA hook calls this), or the window closed (PostQuitMessage). It writes only what a
/// finalize already handed over (persistence's rule: a checkpoint never reaches the files). Returns whether this call
/// was the one that wrote.
pub fn flush_stats_on_quit(why: &str) -> bool {
    if QUIT_FLUSHED.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return false;
    }
    crate::persistence::flush_stats(why);
    true
}

/// The UI manager's main-menu screen slot (0x951D8F stores the screen, 0x909710 deletes it and stores 0).
pub const UI_MAIN_MENU_SCREEN: usize = 0x82B24;
/// The main-menu screen's vtable (0x142B4E8: +0x2C the getter 0x76EC30, +0x30 the dispatcher 0x77BC10).
pub const MAIN_MENU_VTABLE: usize = 0x0142_B4E8;

/// The main-menu screen that exists now: [[0x19A4CA8] + 0x82B24] when it holds the main menu's vtable, else 0. A
/// level load frees the screen; then MENU_SELF is dropped too, so the era switch, the held changeResolution, the
/// intro watchdog and the dev command can never call into a freed screen (HK0 bug 6).
#[cfg(target_arch = "x86")]
pub fn live_menu_self() -> usize {
    use crate::levelfix::seh;
    let screen = seh::read_u32(bc2_795745::UI_MANAGER_GLOBAL)
        .filter(|&ui| ui >= 0x1_0000)
        .and_then(|ui| seh::read_u32(ui as usize + UI_MAIN_MENU_SCREEN))
        .map_or(0, |s| s as usize);
    let live = screen >= 0x1_0000 && seh::read_u32(screen) == Some(MAIN_MENU_VTABLE as u32);
    if !live {
        if MENU_SELF.swap(0, Ordering::AcqRel) != 0 {
            crate::log_line("UiFlags: the main-menu screen is gone (level load): menuSelf dropped");
        }
        return 0;
    }
    if MENU_SELF.swap(screen, Ordering::AcqRel) != screen {
        crate::log_line(&format!("UiFlags: main-menu screen is 0x{screen:08X}"));
    }
    screen
}
#[cfg(target_arch = "x86")]
static MENU_LIVE_AT: OnceLock<std::time::Instant> = OnceLock::new();
#[cfg(target_arch = "x86")]
static SWITCH_DONE_AT: OnceLock<std::time::Instant> = OnceLock::new();
#[cfg(target_arch = "x86")]
static AUTO_SWITCH_PENDING: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "x86")]
static AUTOSTART_LEVEL: Mutex<Option<String>> = Mutex::new(None);
#[cfg(target_arch = "x86")]
static READY_SIGNALED: AtomicBool = AtomicBool::new(false);

/// Run a main-menu command the way the menu sends it (the `[dev] start_command` trigger): through the host's own
/// dispatcher detour, so the host's handling applies (the Offline Matches `startFindServer` / quick-match routes, the
/// console remaps, the list padding) before the game's dispatcher. Calling the game's dispatcher directly skipped
/// them: `startFindServer` reached the engine's online search and crashed at 0x5FD30A (round PLAY1). False before
/// the main menu has been seen.
#[cfg(target_arch = "x86")]
pub fn run_main_menu_command(name: &str, args: &str) -> bool {
    let menu = live_menu_self();
    if ORIG_MAIN_MENU_DISP.get().is_none() {
        return false;
    }
    if menu == 0 {
        return false;
    }
    let (Ok(n), Ok(a)) = (std::ffi::CString::new(name), std::ffi::CString::new(args)) else {
        return false;
    };
    crate::log_line(&format!("dev trigger: main-menu command '{name}' ('{args}')"));
    unsafe {
        detour_main_menu_disp(
            menu as *mut c_void,
            std::ptr::null_mut(),
            n.as_ptr().cast(),
            a.as_ptr().cast(),
        )
    };
    true
}

pub fn set_autostart_level(level: &str) {
    #[cfg(target_arch = "x86")]
    if let Ok(mut g) = AUTOSTART_LEVEL.lock() {
        *g = Some(level.to_string());
    }
    #[cfg(not(target_arch = "x86"))]
    let _ = level;
}

const fn rel32(from: usize, to: usize) -> i32 {
    (to as isize - (from as isize + 5)) as i32
}

pub(crate) unsafe fn bytes_match(addr: usize, expected: &[u8]) -> bool {
    let slice = unsafe { std::slice::from_raw_parts(addr as *const u8, expected.len()) };
    slice == expected
}

pub(crate) unsafe fn write_code(addr: usize, bytes: &[u8]) -> bool {
    let mut old: DWORD = 0;
    let ptr = addr as *mut c_void;
    if unsafe { win32::VirtualProtect(ptr, bytes.len(), PAGE_EXECUTE_READWRITE, &mut old) } == 0 {
        return false;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), addr as *mut u8, bytes.len());
        let mut dummy: DWORD = 0;
        win32::VirtualProtect(ptr, bytes.len(), old, &mut dummy);
        win32::FlushInstructionCache(win32::GetCurrentProcess(), ptr, bytes.len());
    }
    true
}

pub(crate) unsafe fn patch_verified(addr: usize, expected: &[u8], replacement: &[u8]) -> bool {
    expected.len() == replacement.len()
        && unsafe { bytes_match(addr, expected) }
        && unsafe { write_code(addr, replacement) }
}

pub(crate) unsafe fn install_detour(
    target: usize,
    expected_prologue: &[u8],
    detour: *const c_void,
) -> Option<*const c_void> {
    let n = expected_prologue.len();
    if n < 5 || n > 32 || !unsafe { bytes_match(target, expected_prologue) } {
        return None;
    }
    let tramp = unsafe {
        win32::VirtualAlloc(
            std::ptr::null_mut(),
            64,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        ) as *mut u8
    };
    if tramp.is_null() {
        return None;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(expected_prologue.as_ptr(), tramp, n);
        let jmp_back = rel32(tramp as usize + n, target + n).to_le_bytes();
        *tramp.add(n) = 0xE9;
        std::ptr::copy_nonoverlapping(jmp_back.as_ptr(), tramp.add(n + 1), 4);
        win32::FlushInstructionCache(win32::GetCurrentProcess(), tramp.cast(), n + 5);

        let mut patch = vec![0x90u8; n];
        patch[0] = 0xE9;
        patch[1..5].copy_from_slice(&rel32(target, detour as usize).to_le_bytes());
        if !write_code(target, &patch) {
            return None;
        }
    }
    // the guards' hit counter finds a guard by its entry (levelfix::hits)
    crate::levelfix::hits::register(detour as usize, target);
    Some(tramp.cast())
}

#[cfg(target_arch = "x86")]
unsafe fn sync_mode_buffers(mode: ModeId, label_8: &[u8; 8]) {
    BUFFERS_ERA.store(mode as usize, Ordering::Release);
    crate::pacific::update_for_mode(mode);
    unsafe {
        LABEL_BUF[0..8].copy_from_slice(label_8);
        LABEL_BUF[8] = 0;
        // the name the era's main-menu stack holds (opfor_vfs::modes; BFBC1: stock menuConfig, as
        // there is no bc1_menuConfig and nam_menuConfig lives only in the stock Package mainmenu
        // that BFBC1's replaces). Engine mode 0 (BFBC2) never reads this buffer: the picker's
        // `cmp eax,1; jne` skips the push and takes the engine's own BFBC2 branch (menuConfig), so
        // the BFBC2 era leaves the push as DICE's (nam_menuConfig). VR2's V9 read the old log line
        // as the BFBC2 era getting the Vietnam config; the line now says which branch runs.
        let name = match mode {
            ModeId::Bfbc2 => "nam_menuConfig",
            m => ModeTable::default().spec(m).menu_config,
        };
        let bytes = name.as_bytes();
        for i in 0..32 {
            MENU_CONFIG_BUF[i] = if i < 31 && i < bytes.len() { bytes[i] } else { 0 };
        }
        if mode.engine_mode() == 0 {
            crate::log_line(&format!(
                "mode: main-menu config for {mode:?}: engine mode 0 takes the engine's own '{}' branch (the mode-1 push stays DICE's '{name}')",
                ModeTable::default().spec(mode).menu_config
            ));
        } else {
            crate::log_line(&format!(
                "mode: main-menu config name for {mode:?} (engine mode 1) -> '{name}'"
            ));
        }
    }
}

#[cfg(target_arch = "x86")]
pub unsafe fn install_all() -> usize {
    if !unsafe { bytes_match(bc2_795745::SET_GAME_MOD, &bc2_795745::SET_GAME_MOD_PROLOGUE) } {
        crate::log_line("ERROR: mapped image does not match BFBC2Game.exe build 795745");
        return 0;
    }

    let mut installed = 0usize;

    // 1. Local in-memory multiplayer transport (`0x0054AF2C`)
    if unsafe { bytes_match(bc2_795745::TRANSPORT_SELECT, &bc2_795745::TRANSPORT_SELECT_BYTES) } {
        let stub = unsafe {
            win32::VirtualAlloc(
                std::ptr::null_mut(),
                64,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            ) as *mut u8
        };
        if !stub.is_null() {
            let head: [u8; 23] = [
                0x84, 0xDB, 0x75, 0x18, 0x80, 0x7C, 0x24, 0x18, 0x00, 0x75, 0x11, 0x33, 0xD2, 0x38, 0x54, 0x24, 0x1C,
                0x0F, 0x95, 0xC2, 0x42, 0x8B, 0xEA,
            ];
            unsafe {
                std::ptr::copy_nonoverlapping(head.as_ptr(), stub, head.len());
                let p1 = stub.add(head.len());
                *p1 = 0xE9;
                std::ptr::copy_nonoverlapping(
                    rel32(p1 as usize, bc2_795745::TRANSPORT_SELECT_END)
                        .to_le_bytes()
                        .as_ptr(),
                    p1.add(1),
                    4,
                );
                let p2 = p1.add(5);
                *p2 = 0x33;
                *p2.add(1) = 0xED;
                *p2.add(2) = 0xE9;
                std::ptr::copy_nonoverlapping(
                    rel32(p2.add(2) as usize, bc2_795745::TRANSPORT_SELECT_END)
                        .to_le_bytes()
                        .as_ptr(),
                    p2.add(3),
                    4,
                );
                win32::FlushInstructionCache(win32::GetCurrentProcess(), stub.cast(), 64);

                let mut jump = [0x90u8; 22];
                jump[0] = 0xE9;
                jump[1..5].copy_from_slice(&rel32(bc2_795745::TRANSPORT_SELECT, stub as usize).to_le_bytes());
                if write_code(bc2_795745::TRANSPORT_SELECT, &jump) {
                    installed += 1;
                }
            }
        }
    }

    // Legacy patches #2 (MOD_SWITCH_GATE / NAM_REDEEM_EVENT), #3 (NAM_LABEL_PUSHES), and #8
    // (MENU_CONFIG_PICK) are retired into `era_table.rs` (`GM2` `ERA-NAT-4`, `ERA-N-3`, `ERA-SITE-2`).

    // 2. `SetGameMod` (`0x0075FCB0`)
    if let Some(tramp) = unsafe {
        install_detour(
            bc2_795745::SET_GAME_MOD,
            &bc2_795745::SET_GAME_MOD_PROLOGUE,
            set_game_mod_entry as *const c_void,
        )
    } {
        let _ = ORIG_SET_GAME_MOD.set(unsafe { std::mem::transmute::<*const c_void, SetGameModFn>(tramp) });
        installed += 1;
    }

    // 5. `MenuExternGetter` (`0x0076EC30`)
    if let Some(tramp) = unsafe {
        install_detour(
            bc2_795745::MENU_EXTERN_GETTER,
            &bc2_795745::MENU_EXTERN_GETTER_PROLOGUE,
            detour_extern_getter as *const c_void,
        )
    } {
        let _ = ORIG_EXTERN_GETTER.set(unsafe { std::mem::transmute::<*const c_void, ExternGetterFn>(tramp) });
        installed += 1;
    }

    // 6. Offline <4-player scoring checks
    let cmp4 = [0x83u8, 0xF8, 0x04, 0x73];
    let cmp0 = [0x83u8, 0xF8, 0x00, 0x73];
    if bc2_795745::MIN_PLAYER_CHECKS
        .iter()
        .all(|&a| unsafe { bytes_match(a, &cmp4) })
    {
        for &a in &bc2_795745::MIN_PLAYER_CHECKS {
            let _ = unsafe { patch_verified(a, &cmp4, &cmp0) };
        }
        installed += 1;
    }

    // 7. `ParseGameMod` (`0x008FF330`)
    if let Some(tramp) = unsafe {
        install_detour(
            bc2_795745::PARSE_GAME_MOD,
            &bc2_795745::PARSE_GAME_MOD_PROLOGUE,
            detour_parse_game_mod as *const c_void,
        )
    } {
        let _ = ORIG_PARSE_GAME_MOD.set(unsafe { std::mem::transmute::<*const c_void, ParseGameModFn>(tramp) });
        installed += 1;
    }

    // 6. `UiFlags` (`0x0092A160`)
    if let Some(tramp) = unsafe {
        install_detour(
            bc2_795745::UI_FLAGS,
            &bc2_795745::UI_FLAGS_PROLOGUE,
            detour_ui_flags as *const c_void,
        )
    } {
        let _ = ORIG_UI_FLAGS.set(unsafe { std::mem::transmute::<*const c_void, UiFlagsFn>(tramp) });
        installed += 1;
    }

    // 10. `MainMenuDispatcher` (`0x0077BC10`)
    if let Some(tramp) = unsafe {
        install_detour(
            bc2_795745::MAIN_MENU_DISPATCHER,
            &bc2_795745::MAIN_MENU_DISPATCHER_PROLOGUE,
            detour_main_menu_disp as *const c_void,
        )
    } {
        let _ = ORIG_MAIN_MENU_DISP.set(unsafe { std::mem::transmute::<*const c_void, MainMenuDispFn>(tramp) });
        installed += 1;
    }

    // HOST-02: the pad feed (global pad update `0x007CC4A0`, client input branch `0x007D24F9`).
    installed += unsafe { crate::pad::install() };

    if let Ok(guard) = STATE.lock() {
        if let Some(st) = guard.as_ref() {
            let has_autostart = AUTOSTART_LEVEL.lock().ok().is_some_and(|g| g.is_some());
            if !st.hub_active && (st.active != ModeId::Bfbc2 || has_autostart) {
                AUTO_SWITCH_PENDING.store(true, Ordering::Release);
            }
        }
    }

    installed
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install_all() -> usize {
    0
}

/// The exe's one static-TLS user (`0x005185F0`, HK0's TLS finding): it caches `kernel32!GetCurrentProcessorNumber` per
/// thread in its TLS block (+4 the pointer, +8 an "initialised" byte). The host maps the exe by hand, so the exe has no
/// TLS block of its own: its `_tls_index` (0x0187AC7C) stays 0 and points at the host's block, whose first bytes are
/// Rust's thread locals (the built template holds FF FF FF FF at +8: "initialised", with a null pointer; a host write
/// to +4 would make the exe call it). The function is replaced whole, so no exe code reads TLS at all.
pub const EXE_TLS_USER: usize = 0x0051_85F0;
/// `mov eax, [0x0187AC7C]` (the `_tls_index` load).
pub const EXE_TLS_USER_PROLOGUE: [u8; 5] = [0xA1, 0x7C, 0xAC, 0x87, 0x01];

#[cfg(target_arch = "x86")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcessorNumber() -> u32;
}

/// The replacement: what 0x5185F0 returns once its cache is filled (the processor number; 0 had the import failed).
#[cfg(target_arch = "x86")]
unsafe extern "C" fn exe_current_processor() -> u32 {
    unsafe { GetCurrentProcessorNumber() }
}

#[cfg(target_arch = "x86")]
pub unsafe fn install_tls_user_fix() -> bool {
    unsafe {
        install_detour(
            EXE_TLS_USER,
            &EXE_TLS_USER_PROLOGUE,
            exe_current_processor as *const c_void,
        )
    }
    .is_some()
}

/// The main menu's boot-sequence commands (the BF1943 / BFBC1 front end sends them while it comes up).
#[must_use]
pub fn is_menu_boot_command(cname: &str) -> bool {
    matches!(
        cname,
        "loadEulaFonts" | "startBackgroundMovie" | "legalDone" | "readyToLogin" | "enableAttraction" | "startPressed"
    )
}

/// FIX-T6-MISC fix16: whether a boot command (a menu already captured) puts the scene back to `InMenu`. Not once a
/// match has started: a level started early (`[dev] autostart`, or a fast player) can join (`Client::sendJoin`
/// sets `InMatch`) while the front end is still running its boot sequence, and its late `readyToLogin` then flipped
/// the scene back to `InMenu` for the whole match (live train 6, f16 Wake: InMenu -> InMatch at sendJoin, InMatch ->
/// InMenu at readyToLogin, menuSelf dropped by the level load right after). The host then treated the match as the
/// front end: Tab and the pad went through the menu paths (every mapped key and pad button sent as a menu press, the
/// keys swallowed from the game's window procedure, the pointer planner running) and the HUD's Back paths
/// (`console_input::handle_hud_key` / `feed_hud_pad`) never ran. The level load frees the menu screen, and the next
/// menu captured after the match sets `InMenu` again (the `prev == 0` branch).
#[must_use]
pub fn boot_command_sets_menu(cname: &str, scene: crate::ui_state::GameScene) -> bool {
    is_menu_boot_command(cname) && scene != crate::ui_state::GameScene::InMatch
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_main_menu_disp(
    menu_self: *mut c_void,
    edx: *mut c_void,
    name: *const u8,
    args: *const u8,
) {
    let cname = unsafe { win32::from_ansi_ptr(name) }.unwrap_or_default();
    let cargs = unsafe { win32::from_ansi_ptr(args) }.unwrap_or_default();
    // every command is logged; a run of the same line (a command polled every frame) is folded
    static DISP_LOG: Mutex<Option<crate::ratelog::Folder>> = Mutex::new(None);
    if let Ok(mut g) = DISP_LOG.lock() {
        let line = format!("MainMenuDispatcher: cmd='{cname}' args='{cargs}'");
        for l in g
            .get_or_insert_with(Default::default)
            .note(&line, std::time::Instant::now())
        {
            crate::log_line(&l);
        }
    }
    if !menu_self.is_null() {
        let prev = MENU_SELF.swap(menu_self as usize, Ordering::AcqRel);
        if prev == 0 || MENU_LIVE_AT.get().is_none() {
            let _ = MENU_LIVE_AT.set(std::time::Instant::now());
            crate::ui_state::set_scene(crate::ui_state::GameScene::InMenu);
            crate::dx_overlay::mark_dirty();
            crate::log_line(&format!(
                "MainMenuDispatcher: captured live menuSelf={menu_self:p} on cmd='{cname}'"
            ));
        } else if is_menu_boot_command(&cname) {
            let scene = crate::ui_state::current_scene();
            if boot_command_sets_menu(&cname, scene) {
                crate::ui_state::set_scene(crate::ui_state::GameScene::InMenu);
                crate::dx_overlay::mark_dirty();
            } else {
                crate::log_line(&format!(
                    "MainMenuDispatcher: '{cname}' after the match started: scene kept {scene:?} (the level load drops \
                     the menu)"
                ));
            }
        }
    }
    if let Ok(mut g) = LAST_MENU_CMD_AT.lock() {
        *g = Some(std::time::Instant::now());
    }
    if cname == "legalDone" {
        let _ = LEGAL_DONE_AT.set(std::time::Instant::now());
    }
    if cname == "changeResolution" && unsafe { guard_change_resolution(&cargs) } {
        return;
    }
    if unsafe { crate::profile::handle_menu_command(&cname, &cargs) } {
        return;
    }
    if unsafe { crate::persistence::handle_menu_command(&cname, &cargs) } {
        return;
    }
    if unsafe { crate::server_browser::handle_menu_command(&cname, &cargs) } {
        return;
    }
    let active_mode = STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2);
    // ONS-M1: host-fed Onslaught page commands (BFBC2 era)
    if active_mode == ModeId::Bfbc2 && unsafe { crate::onslaught_hud::handle_command(&cname, &cargs) } {
        return;
    }
    // Unified console-menu command registry (XBM2 + LV1 + XBM3) for BF1943 & BFBC1
    let mut remapped_name: Option<std::ffi::CString> = None;
    let mut remapped_args: Option<std::ffi::CString> = None;
    match unsafe { crate::console_menu::handle_mainmenu_command(active_mode, &cname, &cargs) } {
        Ok(None) => {
            unsafe { crate::profile::after_menu_command(&cname) };
            return;
        }
        Ok(Some((new_name, new_args))) => {
            remapped_name = std::ffi::CString::new(new_name).ok();
            remapped_args = new_args.and_then(|a| std::ffi::CString::new(a).ok());
        }
        Err(()) => {
            if crate::era_ui::should_shim_mainmenu_fscommand(active_mode, &cname) {
                return;
            }
        }
    }
    // requestLBList / requestFLList read two strtok fields with no count check (0x77C1D2 / 0x77C271): pad them
    let padded = if remapped_args.is_none() {
        pad_list_request(&cname, &cargs).and_then(|p| {
            crate::log_line(&format!(
                "MainMenuDispatcher: {cname}('{cargs}') has fewer than two fields; sent as '{p}'"
            ));
            std::ffi::CString::new(p).ok()
        })
    } else {
        None
    };
    let name = remapped_name.as_ref().map_or(name, |c| c.as_ptr().cast());
    let args = remapped_args
        .as_ref()
        .or(padded.as_ref())
        .map_or(args, |c| c.as_ptr().cast());
    let bc1_continue_before = if active_mode == ModeId::Bfbc1 && cname == "continueSP" {
        let ui = unsafe { crate::console_menu::events::ui_manager() };
        Some((ui, crate::start_queue::queued_count(ui as usize)))
    } else {
        None
    };
    if let Some(&orig) = ORIG_MAIN_MENU_DISP.get() {
        unsafe { orig(menu_self, edx, name, args) };
    }
    if let Some((ui, before)) = bc1_continue_before {
        let after = crate::start_queue::queued_count(ui as usize);
        if after <= before {
            crate::log_line(
                "BFBC1(B3): 'continueSP' queued no start (missing/unreadable save) -> sending 'continueSPEnd'",
            );
            unsafe {
                let _ = crate::console_menu::events::send_simple(ui, "continueSPEnd");
            }
        }
    }
    if matches!(active_mode, ModeId::Bfbc1 | ModeId::Bf1943) && cname == "saveSettings" {
        let ui = unsafe { crate::console_menu::events::ui_manager() };
        unsafe {
            let _ = crate::console_menu::events::send_simple(ui, "savingStart");
            let _ = crate::console_menu::events::send_simple(ui, "savingStop");
        }
    }
    if active_mode == ModeId::Bf1943 && cname == "legalDone" {
        unsafe {
            let _ = force_exit_intro_state("bf1943-legalDone");
        }
    }
    unsafe { crate::profile::after_menu_command(&cname) };
}

/// MENU-06: the pointer in a console era's menu, once per UI frame (after the pad's poll).
#[cfg(target_arch = "x86")]
fn menu_pointer_frame() {
    let mode = STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2);
    let (in_menu, mouse) = crate::ui_state::UI_STATE
        .lock()
        .ok()
        .and_then(|g| {
            g.as_ref().map(|st| {
                (
                    !st.custom_menu_active()
                        && (st.scene == crate::ui_state::GameScene::InMenu || crate::era_ui::is_ingame_menu_open()),
                    st.input_device == crate::ui_state::InputDevice::KeyboardMouse,
                )
            })
        })
        .unwrap_or((false, false));
    crate::menu_mouse::on_ui_frame(mode, in_menu, mouse);
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_ui_flags(ui: *mut c_void, edx: *mut c_void) {
    if let Some(&orig) = ORIG_UI_FLAGS.get() {
        unsafe { orig(ui, edx) };
    }
    if ui.is_null() {
        return;
    }
    unsafe {
        crate::server_browser::on_ui_frame(ui);
        crate::onslaught_hud::on_ui_frame(ui);
        crate::stats_screens::on_ui_frame(ui);
        crate::persistence::ensure_commit_hook();
        crate::ui_state::poll_gamepad();
        crate::prompts::sync_frame();
        menu_pointer_frame();
        apply_held_resolution();
        run_intro_watchdog();
    }
    // `[dev] idle_kick_off` (DEV-IDLE-01): every era, BFBC2 included
    crate::era_ui::dev_idle_kick_frame();

    // Drain actions triggered from our in-game DX11 custom era menu (BF1943 / BFBC1)
    let (deploy_lvl, switch_era, do_quit) = crate::ui_state::UI_STATE
        .lock()
        .ok()
        .and_then(|mut g| {
            g.as_mut().map(|st| {
                let d = st.pending_deploy_level.take();
                let m = st.pending_mode_switch.take();
                let q = st.pending_quit;
                st.pending_quit = false;
                (d, m, q)
            })
        })
        .unwrap_or((None, None, false));

    if do_quit {
        // never exit mid-frame (HK0 bug 6): save the stats, then raise the engine's own quit flag 0x0155CFEC
        // (what the main menu's quitgame sets); the frame 0x56F580 sees it and posts WM_CLOSE (0x56FB97), the main
        // loop ends, the engine shuts down and the host's exit path runs (the hit report, the log)
        flush_stats_on_quit("quit");
        let ok = crate::levelfix::seh::call(
            || {
                unsafe { std::ptr::write_volatile(ENGINE_QUIT_FLAG as *mut u32, 1) };
                0
            },
            None,
        )
        .is_ok();
        crate::log_line(&format!(
            "ui_state: Exit Game requested from in-game menu: stats saved, engine quit flag raised (ok={ok})"
        ));
        if !ok {
            std::process::exit(0);
        }
    }
    if let Some(lvl) = deploy_lvl {
        crate::log_line(&format!("ui_state: deploying into '{lvl}' from in-game menu"));
        unsafe { crate::server_browser::queue_host_local(ui, &lvl) };
    }
    if let Some(target_era) = switch_era {
        crate::ui_state::set_era(target_era);
        let menu_self = live_menu_self() as *mut c_void;
        if !menu_self.is_null() {
            let arg: &[u8] = match target_era {
                ModeId::Vietnam => b"1\0",
                _ => b"0\0",
            };
            if let Some(&disp) = ORIG_MAIN_MENU_DISP.get() {
                unsafe {
                    disp(
                        menu_self,
                        std::ptr::null_mut(),
                        b"changeGameMod\0".as_ptr(),
                        arg.as_ptr(),
                    );
                }
            }
        }
    }

    static UI_FRAMES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let ui_frame = UI_FRAMES.fetch_add(1, Ordering::Relaxed);
    if ui_frame == 0 {
        crate::log_line("UiFlags: first UI frame tick reached");
    }
    if ui_frame == 60 && !READY_SIGNALED.swap(true, Ordering::AcqRel) {
        crate::signal_engine_ready();
    }

    let menu_self = live_menu_self() as *mut c_void;
    if menu_self.is_null() {
        return;
    }
    if AUTO_SWITCH_PENDING.load(Ordering::Acquire) {
        if let Some(since) = MENU_LIVE_AT.get() {
            if since.elapsed() >= std::time::Duration::from_millis(600)
                && AUTO_SWITCH_PENDING.swap(false, Ordering::AcqRel)
            {
                let direct_lvl = AUTOSTART_LEVEL.lock().ok().and_then(|mut g| g.take());
                if let Some(lvl) = direct_lvl {
                    crate::ui_state::set_scene(crate::ui_state::GameScene::InMatch);
                    crate::log_line(&format!("UiFlags: direct-to-map launch -> queue_host_local('{lvl}')"));
                    unsafe { crate::server_browser::queue_host_local(ui, &lvl) };
                    let _ = SWITCH_DONE_AT.set(std::time::Instant::now());
                } else {
                    let active = STATE
                        .lock()
                        .ok()
                        .and_then(|g| g.as_ref().map(|s| s.active))
                        .unwrap_or(ModeId::Bfbc2);
                    // Only Vietnam uses Frostbite's native APT changeGameMod('1').
                    // BF1943 & BFBC1 render our hand-crafted in-game DX11 menus (no Vietnam graft!).
                    if active == ModeId::Vietnam {
                        crate::log_line(&format!(
                            "UiFlags: dispatching changeGameMod '1' for Vietnam (menuSelf={menu_self:p})"
                        ));
                        if let Some(&disp) = ORIG_MAIN_MENU_DISP.get() {
                            unsafe {
                                disp(
                                    menu_self,
                                    std::ptr::null_mut(),
                                    b"changeGameMod\0".as_ptr(),
                                    b"1\0".as_ptr(),
                                );
                            }
                            let _ = SWITCH_DONE_AT.set(std::time::Instant::now());
                            crate::log_line("UiFlags: changeGameMod dispatched cleanly");
                        }
                    } else {
                        // BF1943 / BFBC1 in-game custom menu is already live on Present!
                        crate::dx_overlay::mark_dirty();
                        let _ = SWITCH_DONE_AT.set(std::time::Instant::now());
                    }
                }
            }
        }
    } else if !READY_SIGNALED.load(Ordering::Acquire) {
        let ready = if let Some(done_at) = SWITCH_DONE_AT.get() {
            done_at.elapsed() >= std::time::Duration::from_millis(450)
        } else if let Some(since) = MENU_LIVE_AT.get() {
            since.elapsed() >= std::time::Duration::from_millis(600)
        } else {
            false
        };
        if ready && !READY_SIGNALED.swap(true, Ordering::AcqRel) {
            crate::signal_engine_ready();
        }
    }
}

/// The era a level loads in, from its own `MatchmakingModID` (ERA-NAT-3, ERA-OPF-2): the level's tag, never the
/// session's era. One measured exception: the console eras' converted levels still carry the donor's `BC2` (all 15
/// BFBC1 and the 4 BF1943 `level-00` descriptions, 2026-11-28), so while BF1943 or BFBC1 is the session era a `BC2`
/// (or unknown) tag is read as that era, until the conversions write `BC1` / `PACIFIC` (a suite converter item). Every
/// other tag is the level's own: a Vietnam level in a BFBC2 session loads on base 1, a BFBC2 level in a Vietnam
/// session on base 0.
#[must_use]
pub fn level_era(tag: Option<&str>, session: ModeId) -> ModeId {
    match tag.and_then(ModeId::from_level_tag) {
        Some(ModeId::Bfbc2) | None if matches!(session, ModeId::Bf1943 | ModeId::Bfbc1) => session,
        Some(era) => era,
        None => ModeId::Bfbc2,
    }
}

/// `[bf1943] engine_mode` (VR4-BF43-1): the engine mode the parser hands a BF1943 level, 2 (its native era, the
/// default) or 1 (the pre-GM2 fallback: BF1943 rides Vietnam's mode).
static BF1943_ENGINE_MODE: AtomicUsize = AtomicUsize::new(2);

/// Set `[bf1943] engine_mode` (`"1"` = the Vietnam-mode fallback; anything else keeps the native mode 2).
pub fn set_bf1943_engine_mode(value: Option<&str>) {
    let mode = bf1943_engine_mode_from(value);
    BF1943_ENGINE_MODE.store(mode as usize, Ordering::Release);
    if mode != 2 {
        crate::log_line(&format!(
            "ParseGameMod: [bf1943] engine_mode = {mode}: BF1943 levels load on engine mode {mode}"
        ));
    }
}

/// The engine mode `[bf1943] engine_mode` names: 1 for `"1"`, else 2.
#[must_use]
pub fn bf1943_engine_mode_from(value: Option<&str>) -> i32 {
    match value.map(str::trim) {
        Some("1") => 1,
        _ => 2,
    }
}

/// The engine mode the level-tag parser returns for an era (`[bf1943] engine_mode` for BF1943).
#[must_use]
pub fn level_engine_mode(era: ModeId) -> i32 {
    if era == ModeId::Bf1943 {
        BF1943_ENGINE_MODE.load(Ordering::Acquire) as i32
    } else {
        era.engine_mode()
    }
}

/// The era the mode-1 name buffers (label, menu config, tips, HUD names) were last filled for.
#[cfg(target_arch = "x86")]
static BUFFERS_ERA: AtomicUsize = AtomicUsize::new(usize::MAX);

/// Read the parser's `eastl::string` (begin, end) under a fault guard; at most 32 bytes (the tags are 3 - 7).
#[cfg(target_arch = "x86")]
fn read_level_tag(s: *const u8) -> Option<String> {
    use crate::levelfix::seh;
    let p = s as usize;
    let begin = seh::read_u32(p)? as usize;
    let end = seh::read_u32(p + 4)? as usize;
    if end < begin || end - begin > 32 {
        return None;
    }
    let mut bytes = Vec::with_capacity(end - begin);
    for a in begin..end {
        bytes.push(seh::read_u32(a & !3).map(|w| (w >> ((a & 3) * 8)) as u8)?);
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(target_arch = "x86")]
unsafe extern "cdecl" fn detour_parse_game_mod(s: *const u8) -> i32 {
    let session = STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|st| st.active))
        .unwrap_or(ModeId::Bfbc2);
    let tag = read_level_tag(s);
    if tag.is_none() && s.is_null() {
        return ORIG_PARSE_GAME_MOD.get().map_or(0, |&orig| unsafe { orig(s) });
    }
    let era = level_era(tag.as_deref(), session);
    let engine = level_engine_mode(era);
    static LAST: AtomicUsize = AtomicUsize::new(usize::MAX);
    let key = ((era as usize) << 8) | usize::from(tag.is_some());
    if LAST.swap(key, Ordering::AcqRel) != key {
        crate::log_line(&format!(
            "ParseGameMod: level tag {tag:?} in a {session:?} session -> {era:?} (engine mod {engine})"
        ));
    }
    engine
}

/// The return address of the main menu's `changeGameMod` call to the setter (the call at `0x0077D87A`): only this
/// caller passes a menu code. The setter's other callers (the presence re-apply at `0x0094EB3F`, the UI message
/// body at `0x00964E4A`) pass an engine mod (0 / 1), as OPFOR's `kMenuSetterReturn` tells them apart.
pub const MENU_SETTER_RETURN: usize = 0x0077_D87F;

/// `requestLBList` / `requestFLList` (cases at 0x77C16F / 0x77C20E of the dispatcher) split their argument on ","
/// with strtok (0x5175F0: empty fields vanish, an empty argument gives no fields) and then read field 0 and field 1
/// (`[v]`, `[v + 0xC]`) with no count check: an argument without two non-empty fields (BF1943 sends "") over-reads the
/// vector. The shim pads it to two fields ("0" for a missing one); `None` when it already has them.
#[must_use]
pub fn pad_list_request(name: &str, args: &str) -> Option<String> {
    if name != "requestLBList" && name != "requestFLList" {
        return None;
    }
    let fields: Vec<&str> = args.split(',').filter(|f| !f.is_empty()).collect();
    if fields.len() >= 2 {
        return None;
    }
    Some(format!("{},0", fields.first().copied().unwrap_or("0")))
}

/// The era a setter call selects (`GM2` native eras `0..3`, `ERA-NAT-2` unsigned clamp).
/// Both menu calls and engine replays carry native era values `0..3` (legacy menu code `4` maps to `Bfbc1`).
#[must_use]
pub fn setter_request(from_menu: bool, arg: i32, _active: ModeId) -> ModeId {
    if from_menu {
        return ModeId::from_menu_code(arg);
    }
    match crate::era_table::clamp_era(arg, crate::era_table::era_count()) {
        1 => ModeId::Vietnam,
        2 => ModeId::Bf1943,
        3 => ModeId::Bfbc1,
        _ => ModeId::Bfbc2,
    }
}

/// The setter's entry: hands the caller's return address to [`set_game_mod_impl`] (thiscall(ecx = UI, mode),
/// `ret 4`).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn set_game_mod_entry() {
    std::arch::naked_asm!(
        "push dword ptr [esp]",     // the caller's return address
        "push dword ptr [esp + 8]", // the argument
        "push ecx",                 // the UI manager
        "call {imp}",
        "add esp, 12",
        "ret 4",
        imp = sym set_game_mod_impl,
    );
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn set_game_mod_impl(ui: *mut c_void, mode: i32, ret: usize) {
    let from_menu = ret == MENU_SETTER_RETURN;
    let mut engine_mode = if from_menu {
        ModeId::from_menu_code(mode).engine_mode()
    } else {
        crate::era_table::clamp_era(mode, crate::era_table::era_count()) as i32
    };
    if let Ok(mut guard) = STATE.lock() {
        if let Some(st) = guard.as_mut() {
            let before = st.active;
            let requested = setter_request(from_menu, mode, before);
            let resolved = st.select_mode(requested);
            engine_mode = resolved.engine_mode();
            let spec = st.table.spec(resolved);
            crate::log_line(&format!(
                "SetGameMod: {} request={mode} (from 0x{ret:08X}) -> mode={} (engine={engine_mode}, label={}){}",
                if from_menu { "menu" } else { "replay" },
                spec.slug,
                spec.label,
                if before == resolved { "" } else { " [era changed]" }
            ));
        }
    }
    if let Some(&orig) = ORIG_SET_GAME_MOD.get() {
        unsafe { orig(ui, std::ptr::null_mut(), engine_mode) };
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_extern_getter(menu: *mut c_void, edx: *mut c_void, name_ptr: *const u8) -> u32 {
    if let Some(name) = unsafe { win32::from_ansi_ptr(name_ptr) } {
        let make_int: MakeIntFn = unsafe { std::mem::transmute(bc2_795745::MAKE_INT) };
        if let Ok(guard) = STATE.lock() {
            if let Some(st) = guard.as_ref() {
                match name.as_str() {
                    "opforInstalledModes" => {
                        return unsafe { make_int(st.table.installed_mask() as i32) };
                    }
                    "opforActiveMode" => return unsafe { make_int(st.active as i32) },
                    "opforGameMod" => return unsafe { make_int(st.menu_code()) },
                    "opforHubActive" => return unsafe { make_int(i32::from(st.hub_active)) },
                    "opforPacific" => {
                        return unsafe { make_int(i32::from(st.active == ModeId::Bf1943)) };
                    }
                    "opforBfbc1" => {
                        return unsafe { make_int(i32::from(st.active == ModeId::Bfbc1)) };
                    }
                    "opforKitCount" => {
                        return unsafe { make_int(i32::from(st.table.spec(st.active).kit_count)) };
                    }
                    "opforNoHealthRegen" => {
                        return unsafe { make_int(i32::from(st.active == ModeId::Bfbc1)) };
                    }
                    "opforHasAutoInjector" => {
                        return unsafe { make_int(i32::from(st.active == ModeId::Bfbc1)) };
                    }
                    // the console menus' presence state, once the host answered their presence request
                    "isPresenceConnected"
                        if matches!(st.active, ModeId::Bf1943 | ModeId::Bfbc1)
                            && (crate::profile::presence_answered()
                                || crate::console_menu::is_presence_connected(st.active)) =>
                    {
                        return unsafe { make_int(1) };
                    }
                    _ => {
                        if let Some(val) = crate::console_menu::lookup_extern_live(st.active, &name) {
                            return unsafe { crate::console_menu::extern_to_apt(&val) };
                        }
                    }
                }
            }
        }
        if let Some(val) = unsafe { crate::onslaught_hud::handle_extern(&name) } {
            return val;
        }
        if let Some(val) = unsafe { crate::stats_screens::handle_extern(menu, &name) } {
            return val;
        }
    }
    if let Some(&orig) = ORIG_EXTERN_GETTER.get() {
        unsafe { orig(menu, edx, name_ptr) }
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FIX-T6-MISC fix16: a boot command after the match started keeps `InMatch` (train 6 f16: a late `readyToLogin`
    /// after `Client::sendJoin` left the whole Wake match in `InMenu`); before that it still shows the menu.
    #[test]
    fn late_boot_command_keeps_the_match_scene() {
        use crate::ui_state::GameScene;
        for cmd in [
            "loadEulaFonts",
            "startBackgroundMovie",
            "legalDone",
            "readyToLogin",
            "enableAttraction",
            "startPressed",
        ] {
            assert!(is_menu_boot_command(cmd));
            assert!(!boot_command_sets_menu(cmd, GameScene::InMatch), "{cmd}");
            assert!(boot_command_sets_menu(cmd, GameScene::Booting), "{cmd}");
            assert!(boot_command_sets_menu(cmd, GameScene::InMenu), "{cmd}");
        }
        for cmd in ["enableAnalog", "startFindServer", "quit", ""] {
            assert!(!is_menu_boot_command(cmd));
            assert!(!boot_command_sets_menu(cmd, GameScene::Booting), "{cmd}");
        }
        // the dispatcher detour asks this function (x86-only code: its source is checked)
        let src = include_str!("hooks.rs");
        let disp = &src[src.find("fn detour_main_menu_disp").expect("detour")..];
        let body = &disp[..disp.find("\n}").expect("end")];
        assert!(body.contains("boot_command_sets_menu(&cname, scene)"), "{body}");
    }

    /// The `[dev] start_command` trigger runs through the host's dispatcher detour, never straight into the game's
    /// dispatcher: that skipped the host's Offline Matches routes and `startFindServer` crashed at 0x5FD30A (PLAY1).
    /// The function is x86-only, so its source is checked.
    #[test]
    fn dev_start_command_goes_through_the_host_dispatcher() {
        let src = include_str!("hooks.rs");
        let start = src
            .find("pub fn run_main_menu_command(")
            .expect("run_main_menu_command");
        // the function's closing brace is the first one at column 0 (LF or CRLF checkouts alike)
        let body = &src[start..start + src[start..].find("\n}").expect("end of fn")];
        assert!(body.contains("detour_main_menu_disp("), "{body}");
        assert!(!body.contains("orig("), "{body}");
    }

    /// Native eras 0..3: both replays and menu calls map directly to their native era, with
    /// out-of-range values clamped to 0 (`ERA-NAT-2`).
    #[test]
    fn setter_replays_and_menu_codes_use_native_eras() {
        for era in [ModeId::Bfbc2, ModeId::Vietnam, ModeId::Bf1943, ModeId::Bfbc1] {
            assert_eq!(setter_request(false, era.engine_mode(), era), era);
            assert_eq!(setter_request(false, 0, era), ModeId::Bfbc2);
        }
        assert_eq!(setter_request(false, -1, ModeId::Bf1943), ModeId::Bfbc2);
        assert_eq!(setter_request(false, 7, ModeId::Bf1943), ModeId::Bfbc2);
        // the menu's codes (ModeId::from_menu_code)
        assert_eq!(setter_request(true, 1, ModeId::Bf1943), ModeId::Vietnam);
        assert_eq!(setter_request(true, 2, ModeId::Bfbc2), ModeId::Bf1943);
        assert_eq!(setter_request(true, 3, ModeId::Bfbc2), ModeId::Bfbc1);
        assert_eq!(setter_request(true, 0, ModeId::Bfbc1), ModeId::Bfbc2);
        assert_eq!(MENU_SETTER_RETURN, 0x0077_D87A + 5);
    }

    #[test]
    fn list_requests_always_carry_two_fields() {
        assert_eq!(pad_list_request("requestLBList", "").as_deref(), Some("0,0"));
        assert_eq!(pad_list_request("requestFLList", "3").as_deref(), Some("3,0"));
        assert_eq!(
            pad_list_request("requestLBList", ",7").as_deref(),
            Some("7,0"),
            "strtok drops the empty field"
        );
        assert_eq!(pad_list_request("requestLBList", "1,20"), None);
        assert_eq!(pad_list_request("requestLBList", "1,20,5"), None);
        assert_eq!(pad_list_request("changeGameMod", ""), None);
    }

    /// The level-era parser follows the level (ERA-NAT-3 / ERA-OPF-2), with the console eras' donor-tag exception.
    #[test]
    fn levels_load_in_their_own_era() {
        // BFBC2 and Vietnam sessions: the tag decides
        assert_eq!(level_era(Some("VIETNAM"), ModeId::Bfbc2), ModeId::Vietnam);
        assert_eq!(level_era(Some("BC2"), ModeId::Vietnam), ModeId::Bfbc2);
        assert_eq!(level_era(Some("PACIFIC"), ModeId::Bfbc2), ModeId::Bf1943);
        assert_eq!(level_era(Some("BC1"), ModeId::Vietnam), ModeId::Bfbc1);
        assert_eq!(
            level_era(Some("bogus"), ModeId::Vietnam),
            ModeId::Bfbc2,
            "unknown is BC2, as the exe"
        );
        assert_eq!(level_era(None, ModeId::Bfbc2), ModeId::Bfbc2);
        // console sessions: the converted levels carry the donor's BC2 (measured), read as the session's era
        assert_eq!(level_era(Some("BC2"), ModeId::Bfbc1), ModeId::Bfbc1);
        assert_eq!(level_era(Some("BC2"), ModeId::Bf1943), ModeId::Bf1943);
        assert_eq!(level_era(None, ModeId::Bf1943), ModeId::Bf1943);
        // but a tagged level of another era is its own
        assert_eq!(level_era(Some("VIETNAM"), ModeId::Bf1943), ModeId::Vietnam);
        assert_eq!(level_era(Some("PACIFIC"), ModeId::Bfbc1), ModeId::Bf1943);
        // native engine values (`GM2` `ERA-NAT-1`)
        assert_eq!(level_era(Some("PACIFIC"), ModeId::Bfbc2).engine_mode(), 2);
        assert_eq!(level_era(Some("BC1"), ModeId::Bfbc2).engine_mode(), 3);
        assert_eq!(level_era(Some("BC2"), ModeId::Vietnam).engine_mode(), 0);
    }
}
