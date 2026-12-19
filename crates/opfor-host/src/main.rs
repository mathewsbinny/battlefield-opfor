//! Project OPFOR — Re-Hosted 32-bit x86 Frostbite 1.5 Engine Host (`OPFOREngine.exe`).
//!
//! Linked at `/BASE:0x00100000 /FIXED /LARGEADDRESSAWARE /SAFESEH:NO`: the host's code and statics end below
//! `0x00400000` and its BSS arena reserves `0x00400000..0x01D13000` for mapping `BFBC2Game.exe` (build 795745) at
//! its exact native un-relocated virtual address. The bot code is in `opfor_bots.dll` (`bots.rs`, round HOST-11).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(
    not(target_arch = "x86"),
    allow(
        dead_code,
        unused_assignments,
        unused_imports,
        unused_mut,
        unused_variables,
        unsupported_calling_conventions
    )
)]

mod apt_addproperty;
mod apt_tree;
mod bgwindow;
mod bots;
mod capture;
mod console_hud;
mod console_input;
mod console_lists;
mod console_menu;
mod console_menu_hooks;
mod console_services;
mod controller;
mod crash_record;
mod cursor;
mod display_mode;
mod dx_overlay;
#[cfg(target_arch = "x86")]
mod dxgi_probe;
mod era_names;
mod era_table;
mod era_ui;
mod eras;
mod fire_gate;
mod fullscreen_focus;
mod gfx_api;
pub(crate) use eras::{airraid, bf1943, onslaught_hud, pacific};
mod hooks;
mod image_layout;
mod imports;
mod ini;
mod input_scheme;
mod intro_watchdog;
mod levelfix;
mod menu_canvas;
mod menu_mouse;
mod net_guard;
mod output_ref;
mod pad;
mod padaimer;
/// The suite's patch-site table, vendored (round HK1c): `tools/regen_patch_sites.ps1`.
#[allow(dead_code)]
mod patch_sites;
#[cfg(test)]
mod patch_sites_check;
mod pe_loader;
mod persistence;
mod probes;
mod profile;
mod prompts;
mod ratelog;
mod render_sync;
mod server_browser;
#[cfg(target_arch = "x86")]
mod start_queue;
mod stats_screens;
#[cfg(test)]
mod test_pe;
mod ui_3d_scene;
mod ui_state;
mod userdata;
mod voprobe;
mod win32;
mod wndthread;

use std::ffi::c_void;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};

use opfor_vfs::{ModeId, VfsRouter, discover_modules};

static LOG_TX: OnceLock<Mutex<Sender<String>>> = OnceLock::new();
static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOG_SYNC: Mutex<()> = Mutex::new(());
static READY_FLAG_PATH: OnceLock<PathBuf> = OnceLock::new();

// Zero-disk-cost BSS arena (28 MB) after the host's statics. `OPFOREngine.exe` links at `/BASE:0x00100000 /FIXED`,
// so the host's `.text/.rdata/.data` end below `0x00400000` (the room left is checked in CI by
// `tools/host_headroom.ps1`; the bot code is in `opfor_bots.dll`, HOST-11), while this uninitialized BSS block
// guarantees the Windows kernel reserves 100% of Frostbite's `0x00400000..0x01D13000` range before any heap or stack.
#[cfg(target_arch = "x86")]
#[used]
static mut FROSTBITE_ARENA: std::mem::MaybeUninit<[u8; ARENA_SIZE]> = std::mem::MaybeUninit::uninit();
// image_layout::ARENA_SIZE, 0x01C20000 (HOST-11, was 0x01B00000): from any start past the host's first page
// (0x00101000) it covers the game's whole image (to 0x01D13000), however small the host gets
#[cfg(target_arch = "x86")]
use image_layout::{ARENA_SIZE, GAME_IMAGE_BASE, GAME_IMAGE_END};

// The exe's static TLS (9 zero bytes, `_tls_index` at 0x0187AC7C, no callbacks) gets no block of its own under the
// manual mapping: its index stays 0, the host's block. Its one user (0x005185F0) is replaced by
// `hooks::install_tls_user_fix`, so no exe code reads TLS (round HK1a; HK0 found the earlier "slot 0 block" was
// never placed first in the host's TLS template).

/// A log line written now, on this thread: for the exit path, where the logger thread may not get to run again.
pub(crate) fn log_line_sync(msg: &str) {
    let Some(path) = LOG_PATH.get() else { return };
    let _g = LOG_SYNC.lock();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[OPFOR-HOST] {msg}");
    }
}

/// `user/logs` (the crash record's folder), once the logger is set up.
pub(crate) fn log_dir() -> Option<PathBuf> {
    LOG_PATH.get().and_then(|p| p.parent().map(Path::to_path_buf))
}

/// The first-chance faults the vectored handler counted (outside guarded calls).
#[cfg(target_arch = "x86")]
pub(crate) fn first_chance_count() -> u32 {
    FIRST_CHANCE.load(Ordering::Relaxed)
}

static EXIT_REPORTED: AtomicBool = AtomicBool::new(false);

/// The exit report, once per process: the guards' hit counts and the exit code, written before the process ends.
/// The engine leaves through MSVCR80's `exit` (its own atexit list, then ExitProcess), never through the host's CRT,
/// so `levelfix::diag`'s `exit` / `ExitProcess` hooks call this (VR2's V4); the host's own atexit entry and the
/// return from the engine's entry point are the fallbacks.
pub(crate) fn exit_report(how: &str, code: i32) {
    if EXIT_REPORTED.swap(true, Ordering::AcqRel) {
        return;
    }
    levelfix::hits::report("exit", true);
    log_line_sync(&format!("Frostbite exited with code {code} ({how})"));
}

/// The exception code of a crash the engine's main-loop `__except` handled (its handler ends the game through
/// `exit(0)`), 0 while there was none (round FIX7a, VR3's A2).
static CRASH_EXIT: AtomicU32 = AtomicU32::new(0);

/// `crash_record::engine_frame_filter`: the engine's filter chose its handler for `exception_code`, which ends the
/// game; the process must end with a crash code, not the handler's 0.
pub(crate) fn note_crash_exit(exception_code: u32) {
    let _ = CRASH_EXIT.compare_exchange(0, exception_code.max(1), Ordering::AcqRel, Ordering::Acquire);
}

/// The exit code a process ends with: the engine's, unless it says 0 after a handled crash - then the crash's
/// exception code (0xC0000005 ...), so launchers and the watchdog tell a crash from a quit.
#[must_use]
pub(crate) fn crash_exit_code(engine_code: i32, crash: u32) -> i32 {
    if engine_code == 0 && crash != 0 {
        crash as i32
    } else {
        engine_code
    }
}

/// [`crash_exit_code`] for this process, logged when it changes the code.
pub(crate) fn process_exit_code(engine_code: i32) -> i32 {
    let code = crash_exit_code(engine_code, CRASH_EXIT.load(Ordering::Acquire));
    if code != engine_code {
        log_line_sync(&format!(
            "exit code {engine_code} after a crash the engine's main-loop __except handled -> 0x{:08X}",
            code as u32
        ));
    }
    code
}

/// At the host's own exit: the report, if no engine exit path wrote it.
extern "C" fn at_exit_report() {
    exit_report("the host's exit", 0);
}

unsafe extern "C" {
    fn atexit(cb: extern "C" fn()) -> i32;
}

/// A log line that also goes to `user/logs/opfor_crash.log` (the logger thread writes both).
const CRASH_MARK: char = '\u{1}';

/// Lines handed to the logger thread, and lines it has written: the crash filter waits for its line to be written.
static LOG_SENT: AtomicU64 = AtomicU64::new(0);
static LOG_WRITTEN: AtomicU64 = AtomicU64::new(0);

fn init_async_logger(path: PathBuf) {
    let _ = LOG_PATH.set(path.clone());
    let crash_path = path.with_file_name("opfor_crash.log");
    let (tx, rx) = mpsc::channel::<String>();
    if LOG_TX.set(Mutex::new(tx)).is_ok() {
        let _ = std::thread::Builder::new().name("opfor-logger".into()).spawn(move || {
            while let Ok(line) = rx.recv() {
                let (crash, text) = match line.strip_prefix(CRASH_MARK) {
                    Some(t) => (true, t),
                    None => (false, line.as_str()),
                };
                if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
                    let _ = writeln!(f, "[OPFOR-HOST] {text}");
                }
                if crash && let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&crash_path) {
                    let _ = writeln!(f, "[OPFOR-HOST] {text}");
                    let _ = f.flush();
                }
                LOG_WRITTEN.fetch_add(1, Ordering::AcqRel);
            }
        });
    }
}

/// Queue a line; returns its sequence number (written once `LOG_WRITTEN` reaches it).
fn queue_line(msg: String) -> u64 {
    if let Some(tx) = LOG_TX.get()
        && let Ok(g) = tx.lock()
        && g.send(msg).is_ok()
    {
        return LOG_SENT.fetch_add(1, Ordering::AcqRel) + 1;
    }
    0
}

pub(crate) fn log_line(msg: &str) {
    let _ = queue_line(msg.to_string());
}

/// Whether `log_line` reaches the log yet (the network guard keeps the lines of calls made before it in memory).
pub(crate) fn logger_ready() -> bool {
    LOG_TX.get().is_some()
}

pub(crate) fn signal_engine_ready() {
    if let Some(p) = READY_FLAG_PATH.get() {
        let _ = fs::write(p, "ready\n");
        log_line(&format!("engine ready signaled -> {}", p.display()));
    }
}

#[cfg(target_arch = "x86")]
#[repr(C)]
struct ExceptionRecord {
    code: u32,
    flags: u32,
    next: *mut ExceptionRecord,
    addr: *mut c_void,
    num_params: u32,
    info: [usize; 15],
}

#[cfg(target_arch = "x86")]
#[repr(C)]
struct ExceptionPointers {
    record: *mut ExceptionRecord,
    context: *mut c_void,
}

#[cfg(target_arch = "x86")]
type TopFilter = unsafe extern "system" fn(*mut ExceptionPointers) -> i32;

#[cfg(target_arch = "x86")]
unsafe extern "system" {
    fn AddVectoredExceptionHandler(
        first: u32,
        handler: unsafe extern "system" fn(*mut ExceptionPointers) -> i32,
    ) -> *mut c_void;
    fn SetUnhandledExceptionFilter(filter: Option<TopFilter>) -> Option<TopFilter>;
}

// --- Fault reporting (round HK1b) ----------------------------------------------------------------------------------
//
// HK0: the vectored handler was registered first and formatted and wrote a file for every first-chance fault,
// including the ones the engine's own `__except` frames handle and every IsBad*Ptr probe. Now:
// - the vectored handler is registered **last** (after every hook, just before the engine's entry) and only counts
//   and records the last first-chance fault into preallocated atomics: no formatting, no allocation, no file;
// - the crash itself is reported by the top-level filter, which runs only when no frame handled the exception (the
//   engine's own SetUnhandledExceptionFilter call is routed to `hook_set_unhandled_filter`, so ours stays installed and
//   calls the engine's after it): it formats the record and hands it to the logger thread, which writes
//   `opfor_host.log` and `opfor_crash.log`; the filter waits (at most 1.5 s) for that line to be written.

#[cfg(target_arch = "x86")]
static FIRST_CHANCE: AtomicU32 = AtomicU32::new(0);
#[cfg(target_arch = "x86")]
static LAST_FIRST_CHANCE: [AtomicUsize; 3] = [AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0)];
#[cfg(target_arch = "x86")]
static ENGINE_FILTER: AtomicUsize = AtomicUsize::new(0);

#[cfg(target_arch = "x86")]
fn interesting(code: u32) -> bool {
    matches!(
        code,
        0xC000_0005 | 0xC000_001D | 0xC000_0094 | 0xC000_00FD | 0xC000_0374 | 0x8000_0003
    )
}

#[cfg(target_arch = "x86")]
unsafe extern "system" fn veh_capture(ep: *mut ExceptionPointers) -> i32 {
    if ep.is_null() || unsafe { (*ep).record.is_null() } {
        return 0;
    }
    let rec = unsafe { &*(*ep).record };
    if rec.code == 0x406D_1388 {
        // MSVC SetThreadName debugger notification: nothing to do without a debugger
        return -1; // EXCEPTION_CONTINUE_EXECUTION
    }
    if levelfix::seh::guarded() || !interesting(rec.code) {
        return 0;
    }
    FIRST_CHANCE.fetch_add(1, Ordering::Relaxed);
    LAST_FIRST_CHANCE[0].store(rec.code as usize, Ordering::Relaxed);
    LAST_FIRST_CHANCE[1].store(rec.addr as usize, Ordering::Relaxed);
    LAST_FIRST_CHANCE[2].store(rec.info[1], Ordering::Relaxed);
    0 // EXCEPTION_CONTINUE_SEARCH: a frame handler (the engine's, a guard's) decides
}

/// The crash line for an unhandled exception (formatted outside the vectored handler).
#[cfg(target_arch = "x86")]
unsafe fn crash_line(ep: *mut ExceptionPointers) -> String {
    let rec = unsafe { &*(*ep).record };
    let rw = rec.info[0];
    let target = rec.info[1];
    let mut stack_str = String::new();
    let mut reg_str = String::new();
    let ctx = unsafe { (*ep).context as *const u8 };
    if !ctx.is_null() {
        let edi = unsafe { *(ctx.add(0x9C) as *const usize) };
        let esi = unsafe { *(ctx.add(0xA0) as *const usize) };
        let ebx = unsafe { *(ctx.add(0xA4) as *const usize) };
        let ecx = unsafe { *(ctx.add(0xAC) as *const usize) };
        let eax = unsafe { *(ctx.add(0xB0) as *const usize) };
        let ebp = unsafe { *(ctx.add(0xB4) as *const usize) };
        reg_str =
            format!(" eax=0x{eax:08X} ecx=0x{ecx:08X} ebx=0x{ebx:08X} esi=0x{esi:08X} edi=0x{edi:08X} ebp=0x{ebp:08X}");
        // the ClassInfo name when the crash is DBX createInstance (0x0049EA77), read under the fault guard
        if rec.addr as usize == 0x0049_EA77 {
            let name = levelfix::seh::read_u32(edi + 4)
                .and_then(|info| levelfix::seh::read_u32(info as usize))
                .and_then(|p| levelfix::seh::read_cstr(p as usize, 96));
            if let Some(name) = name.filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_graphic())) {
                reg_str.push_str(&format!(" class='{name}'"));
            }
        }
        // ContextRecord.Esp is at offset 0xC4 in the x86 CONTEXT
        let esp = unsafe { *(ctx.add(0xC4) as *const usize) };
        if esp > 0x10000 && (esp & 3) == 0 {
            for i in 0..64 {
                if let Some(v) = levelfix::seh::read_u32(esp + 4 * i)
                    && (0x0040_0000..0x01D2_0000).contains(&v)
                {
                    stack_str.push_str(&format!(" +{i}=0x{v:08X}"));
                }
            }
        }
    }
    format!(
        "CRASH code=0x{:08X} eip={:p} rw={rw} target=0x{target:08X}{reg_str} fb_ret=[{}] (first-chance faults before: {})",
        rec.code,
        rec.addr,
        stack_str.trim(),
        FIRST_CHANCE.load(Ordering::Relaxed)
    )
}

/// The top-level filter: report, wait for the line to be written, then the engine's own filter.
#[cfg(target_arch = "x86")]
unsafe extern "system" fn crash_filter(ep: *mut ExceptionPointers) -> i32 {
    if !ep.is_null() && unsafe { !(*ep).record.is_null() } {
        // the record first, written on this thread (fix5 D6): crashreport.xml + opfor_crash.log
        let wrote = unsafe { crash_record::report(ep.cast(), "the top-level filter", first_chance_count()) };
        levelfix::hits::report("crash", false);
        let line = unsafe { crash_line(ep) };
        // the detail line (the DBX class name at 0x0049EA77) goes to opfor_crash.log too when no record was written
        let seq = queue_line(if wrote {
            format!("crash detail: {line}")
        } else {
            format!("{CRASH_MARK}{line}")
        });
        let t0 = std::time::Instant::now();
        while seq != 0 && LOG_WRITTEN.load(Ordering::Acquire) < seq && t0.elapsed().as_millis() < 1500 {
            std::thread::yield_now();
        }
    }
    let f = ENGINE_FILTER.load(Ordering::Acquire);
    if f != 0 {
        return unsafe { std::mem::transmute::<usize, TopFilter>(f)(ep) };
    }
    0 // EXCEPTION_CONTINUE_SEARCH: the default (Windows Error Reporting)
}

/// The exe's SetUnhandledExceptionFilter (import override): keep the host's filter installed, remember the engine's,
/// return the one it replaced, as the real call does.
#[cfg(target_arch = "x86")]
pub(crate) unsafe extern "system" fn hook_set_unhandled_filter(filter: Option<TopFilter>) -> Option<TopFilter> {
    let new = filter.map_or(0, |f| f as usize);
    let old = ENGINE_FILTER.swap(new, Ordering::AcqRel);
    log_line(&format!(
        "exception filter: the engine's top-level filter is 0x{new:08X}; the host's reports first"
    ));
    if old == 0 {
        None
    } else {
        Some(unsafe { std::mem::transmute::<usize, TopFilter>(old) })
    }
}

fn detect_roots() -> (PathBuf, PathBuf) {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let exe_dir = exe.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
    // If running from engine/OPFOREngine.exe -> opfor_root is parent; otherwise check ./engine
    if exe_dir.join("Dist").is_dir() || exe_dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("engine")) {
        let root = exe_dir.parent().unwrap_or(&exe_dir).to_path_buf();
        (root, exe_dir)
    } else {
        let engine_dir = exe_dir.join("engine");
        (exe_dir, engine_dir)
    }
}

fn find_payload(engine_dir: &Path) -> Option<PathBuf> {
    for name in ["frostbite.bin", "BFBC2Game.exe"] {
        let cand = engine_dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn main() {
    #[cfg(not(target_arch = "x86"))]
    {
        eprintln!("opfor-host must be compiled for i686-pc-windows-msvc (32-bit x86).");
        std::process::exit(1);
    }

    #[cfg(target_arch = "x86")]
    {
        // Keep the `.0fb` arena live in the linked image.
        let arena_va = (&raw const FROSTBITE_ARENA) as usize;

        let (root, engine_dir) = detect_roots();
        let _ = std::env::set_current_dir(&engine_dir);

        let log_dir = root.join("user").join("logs");
        let _ = fs::create_dir_all(&log_dir);
        init_async_logger(log_dir.join("opfor_host.log"));
        // the guards' hit counts at every exit (std::process::exit runs the CRT's atexit list)
        unsafe { atexit(at_exit_report) };
        let _ = READY_FLAG_PATH.set(root.join("cache").join("engine_ready.flag"));

        let host_base = unsafe { win32::GetModuleHandleW(std::ptr::null()) } as usize;
        log_line(&format!(
            "=== OPFOREngine.exe host starting (host_base=0x{host_base:08X}, arena=0x{arena_va:08X}, root={}) ===",
            root.display()
        ));
        if host_base != image_layout::HOST_IMAGE_BASE {
            log_line(&format!(
                "WARNING: the host is mapped at 0x{host_base:08X}, not its link base 0x{:08X} (image_layout.rs)",
                image_layout::HOST_IMAGE_BASE
            ));
        }
        // LIVE-05: the host's own statics before the arena must end below the game's image (0x00400000); a host that
        // outgrew the space has its statics overwritten by the mapping (first seen as a crash in an atomic counter at
        // 0x004010E0, round LIVE-05)
        if arena_va > GAME_IMAGE_BASE {
            log_line_sync(&format!(
                "FATAL: the host image reaches 0x{arena_va:08X}, past 0x00400000 where BFBC2Game.exe maps: shrink the host"
            ));
            std::process::exit(3);
        }
        // HOST-11: a much smaller host would start the arena so low that it ends before the game's image does
        // (0x01D13000)
        if arena_va + ARENA_SIZE < GAME_IMAGE_END {
            log_line_sync(&format!(
                "FATAL: the arena at 0x{arena_va:08X} ends before 0x01D13000, where BFBC2Game.exe's image ends: grow the arena"
            ));
            std::process::exit(3);
        }

        // the crash report: the top-level filter, which runs only when no frame handled the fault (HK1b)
        unsafe { SetUnhandledExceptionFilter(Some(crash_filter)) };

        // the bot code (opfor_bots.dll, above the game's image; HOST-11), before anything calls into the bots;
        // missing or from another build: one ERROR line and no bots
        bots::load();

        // Discover modules & initialize 4-mode table
        let modules = discover_modules(&root.join("modules")).unwrap_or_default();
        let mut installed_mask = ModeId::Bfbc2.bit();
        for m in &modules {
            if m.enabled
                && m.has_content_bundles()
                && let Some(mid) = m.mode_id()
            {
                installed_mask |= mid.bit();
            }
        }
        if let Ok(mut guard) = hooks::STATE.lock() {
            *guard = Some(hooks::GameModeState::new(installed_mask));
        }

        // Read handoff from OPFOR.exe (`config/launch.ini`)
        let launch_ini = opfor_vfs::ensure_launch_ini(&root);
        if let Ok(txt) = fs::read_to_string(&launch_ini) {
            // the one handoff type OPFOR.exe writes with (opfor_vfs::LaunchIni, TEST-GAPS1)
            let handoff = opfor_vfs::LaunchIni::parse(&txt);
            // an era id: BF1943+ (`bf1943plus`) runs on BF1943's engine mode (BF43-ERA-02)
            if let Some(era) = handoff.era
                && let Ok(mut guard) = hooks::STATE.lock()
                && let Some(st) = guard.as_mut()
            {
                let resolved = st.select_mode(era.mode());
                // an overlay era without its module installed runs its base era
                let plus_installed = modules
                    .iter()
                    .any(|m| m.enabled && m.era_id() == Some(opfor_vfs::EraId::Bf1943Plus));
                let era = hooks::era_of(resolved, era == opfor_vfs::EraId::Bf1943Plus && plus_installed);
                hooks::set_launch_era(era);
                log_line(&format!(
                    "launch.ini mode={} (era {}, menu_code={})",
                    st.table.spec(resolved).slug,
                    era.slug(),
                    st.menu_code()
                ));
            }
            if let Some(lvl) = handoff.autostart_level() {
                hooks::set_autostart_level(lvl);
                log_line(&format!("launch.ini direct autostart level='{lvl}'"));
            }
        }

        // Initialize in-game Global UI State Manager + DX11 overlay canvas
        let initial_mode = hooks::STATE
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|s| s.active))
            .unwrap_or(ModeId::Bfbc2);
        // the era: BF1943 Vanilla or BF1943+ on BF1943's engine mode, each with its own kit set (BF43-ERA-01 / -02)
        let initial_era = hooks::active_era();
        if let Ok(mut guard) = hooks::STATE.lock()
            && let Some(st) = guard.as_mut()
        {
            // BF1943's kit count (`opforKitCount`) is the era's kit set's
            st.table.apply_era(initial_era);
            log_line(&format!(
                "era {}: BF1943 kit set {} ({} kits a side)",
                initial_era.slug(),
                opfor_vfs::EraId::Bf1943Plus
                    .kit_set()
                    .filter(|_| initial_era == opfor_vfs::EraId::Bf1943Plus)
                    .unwrap_or(opfor_vfs::kitsets::BF1943_VANILLA),
                st.table.spec(ModeId::Bf1943).kit_count
            ));
        }
        // BF1943+ (the Pacific set) shows BFBC2's deploy screen, which sends its commands once (BF43-FIX-11)
        era_ui::set_bf1943_bfbc2_deploy_screen(initial_era == opfor_vfs::EraId::Bf1943Plus);
        ui_state::init(initial_mode);
        ui_state::init_custom_menu_pref(&root);
        controller::init(&root);
        dx_overlay::init(&root);

        // Hide stock BFBC2 intro movies for BF1943 (no BFBC2 logos/ESRB; `legalDone` emits
        // `exitIntroState` immediately) and when the custom DX11 MenuCanvas overlay is enabled.
        let skip_intro =
            initial_mode == ModeId::Bf1943 || (initial_mode == ModeId::Bfbc1 && ui_state::custom_menu_enabled());

        // Initialize era-aware VFS (isolates per-game HUD/menu/minimap/font overlays to active era),
        // import overrides, offline server browser, and Onslaught HUD.
        // BF1943+ reads its own module first, then Vanilla's (BF43-ERA-02)
        let router = VfsRouter::for_era_id(&root, &modules, initial_era, skip_intro);
        imports::init(&root, router);
        // before the import table is resolved: the guard's routes are matched against every import
        let opfor_ini = ini::read(&root.join("config").join("opfor.ini"));
        // LIVE-CAP-01: [dev] capture_dir, back-buffer captures on request
        capture::init(&root, &opfor_ini);
        // LIVE-BG-1: OPFOR_BACKGROUND_WINDOW, a window that never takes the desktop (unattended test runs)
        bgwindow::init();
        net_guard::init(ini::get_bool(&opfor_ini, "patches", "offline_network_guard", true));
        server_browser::init(&root);
        console_services::init(&root);
        onslaught_hud::init(&root);

        let Some(payload) = find_payload(&engine_dir) else {
            log_line(&format!(
                "FATAL: no Frostbite payload (frostbite.bin / BFBC2Game.exe) in {}",
                engine_dir.display()
            ));
            std::process::exit(2);
        };

        log_line(&format!("mapping Frostbite payload: {}", payload.display()));
        let mapped = match unsafe { pe_loader::map_frostbite_payload(&payload) } {
            Ok(m) => m,
            Err(e) => {
                log_line(&format!("FATAL: PE loader error: {e}"));
                std::process::exit(3);
            }
        };
        log_line(&format!(
            "mapped 0x{:08X}..0x{:08X} ({} sections, {} DLLs, {} imports, {} OPFOR overrides, entry=0x{:08X})",
            mapped.image_base,
            mapped.image_base + mapped.size_of_image,
            mapped.section_count,
            mapped.dll_count,
            mapped.import_count,
            mapped.override_count,
            mapped.entry_point
        ));
        log_line(&format!(
            "network guard: {} import slots routed by address",
            net_guard::routed_imports()
        ));
        if engine_dir.join("dinput8.dll").is_file() {
            // the retired opfor-dll proxy (setups before round HK1a) or a wrapper: never loaded (pe_loader)
            log_line(
                "note: engine\\dinput8.dll is ignored; DINPUT8 comes from the system directory (Setup removes OPFOR's old proxy)",
            );
        }

        // the game's SEH frames validate only when the host's headers name the game's read-only sections (VR2's V7)
        match &mapped.sections_presented {
            Ok(n) => log_line(&format!(
                "sections: the host's section table names the game's {} sections ({n} entries): its __except frames validate",
                mapped.section_count
            )),
            Err(e) => log_line(&format!(
                "sections: the game's sections not presented ({e}): its __except frames will not run"
            )),
        }

        // The exe's static TLS: its index (0x0187AC7C) is left as mapped (0); its one reader is replaced instead.
        let tls_fix = unsafe { hooks::install_tls_user_fix() };
        log_line(&format!(
            "exe TLS: the TLS user 0x005185F0 replaced (GetCurrentProcessorNumber): {tls_fix}"
        ));

        // Enable 1 ms Windows scheduler timer resolution for smoother Frostbite frame pacing
        unsafe { win32::timeBeginPeriod(1) };

        // Apply all verified Tier 1 build-795745 patches & detours BEFORE Frostbite runs
        hooks::set_bf1943_engine_mode(ini::get(&opfor_ini, "bf1943", "engine_mode").as_deref());
        era_ui::set_hud_command_probe(ini::get_bool(&opfor_ini, "debug", "hud_command_probe", false));
        // HOST-14: the fire gate across a seat change (`[input] fire_gate`, `[debug] fire_gate_probe`)
        fire_gate::configure(
            ini::get_bool(&opfor_ini, "input", "fire_gate", true),
            ini::get_bool(&opfor_ini, "debug", "fire_gate_probe", false),
        );
        // MENU-06: `[dev] menu_tree_probe = true` logs the console menus' display tree (user/logs/menu06_tree.log)
        menu_mouse::set_probe(ini::get_bool(&opfor_ini, "dev", "menu_tree_probe", false));
        era_ui::set_dev_deploy(
            ini::get(&opfor_ini, "dev", "deploy_kit")
                .and_then(|v| v.trim().trim_matches('"').parse().ok())
                .unwrap_or(-1),
            ini::get(&opfor_ini, "dev", "deploy_delay_ms")
                .and_then(|v| v.trim().trim_matches('"').parse().ok())
                .unwrap_or(8000),
        );
        era_ui::set_dev_deploy_cycle(
            ini::get(&opfor_ini, "dev", "deploy_cycle")
                .and_then(|v| v.trim().trim_matches('"').parse().ok())
                .unwrap_or(0),
        );
        era_ui::set_dev_enter_battle(
            ini::get(&opfor_ini, "dev", "enter_battle_kit")
                .and_then(|v| v.trim().trim_matches('"').parse().ok())
                .unwrap_or(-1),
            ini::get(&opfor_ini, "dev", "enter_battle_delay_ms")
                .and_then(|v| v.trim().trim_matches('"').parse().ok())
                .unwrap_or(15000),
        );
        era_ui::set_dev_idle_kick_off(ini::get_bool(&opfor_ini, "dev", "idle_kick_off", false));
        let patched = unsafe { hooks::install_all() };
        let sb_hooks = unsafe { server_browser::install_hooks() };
        let prof_hooks = unsafe { profile::install(&root) };
        let persist_hooks = unsafe { persistence::install(&root, initial_era) };
        let (lvl_hooks, lvl_expected) = unsafe { levelfix::install(initial_mode) };
        let pac_hooks = unsafe { pacific::install() };
        let (mode_table_snap, vietnam_offline) = hooks::STATE
            .lock()
            .ok()
            .and_then(|g| {
                g.as_ref()
                    .map(|s| (s.table.clone(), s.table.is_installed(opfor_vfs::ModeId::Vietnam)))
            })
            .unwrap_or_else(|| (opfor_vfs::ModeTable::default(), false));
        let era_table_hooks = unsafe { era_table::install_all(&mode_table_snap, vietnam_offline) };
        let bf43_hooks = unsafe { bf1943::install() };
        let ar_hooks = unsafe { airraid::install() };
        let prompt_hooks = unsafe { prompts::install() };
        let (era_ui_hooks, era_ui_expected) = unsafe { era_ui::install(initial_mode) };
        let (rsync_hooks, rsync_expected) = unsafe { render_sync::install() };
        let (oref_hooks, oref_expected) = unsafe { output_ref::install() };
        let (ffocus_hooks, ffocus_expected) = unsafe { fullscreen_focus::install() };
        let (hk3_hooks, hk3_expected) = unsafe { console_menu_hooks::install(initial_mode) };
        let _xbm6_name_thunks = unsafe { console_menu_hooks::install_mainmenu_name_thunk(initial_mode, &root) };
        let (hk4_hooks, hk4_expected) = unsafe { ui_3d_scene::install(&root, initial_mode) };
        let (apt_ap_hooks, apt_ap_expected) = unsafe { apt_addproperty::install(initial_mode) };
        let vo_hooks = unsafe { voprobe::install(&root) };
        let ai_hooks = unsafe { bots::install(&root) };
        let probe_hooks = unsafe { probes::install(&root) };
        let start_hooks = unsafe { start_queue::install(&opfor_ini) };
        let pad_aimer_on = padaimer::install(&root);
        let wnd_policy =
            wndthread::WindowThreadPolicy::parse(ini::get(&opfor_ini, "patches", "window_thread").as_deref());
        let wnd_hooks = unsafe { wndthread::install(wnd_policy) };
        // the main loop's own __except reports through the host too (fix5 D6)
        let crash_frame = unsafe { crash_record::install() };
        log_line(&format!(
            "crash record: main-loop __except filter call 0x{:08X} routed through the host: {crash_frame}",
            crash_record::ENGINE_FRAME_FILTER_CALL
        ));
        log_line(&format!(
            "Tier 1 build-795745 hooks installed: core={patched}/7, era_table={era_table_hooks}/20, browser={sb_hooks}/4, profile={prof_hooks}/2, persistence={persist_hooks}/3, levelfix={lvl_hooks}/{lvl_expected}, pacific={pac_hooks}/4, bf1943={bf43_hooks}/4, airraid={ar_hooks}/2, prompts={prompt_hooks}/1, era_ui={era_ui_hooks}/{era_ui_expected}, render_sync={rsync_hooks}/{rsync_expected}, output_ref={oref_hooks}/{oref_expected}, fullscreen_focus={ffocus_hooks}/{ffocus_expected}, hk3={hk3_hooks}/{hk3_expected}, hk4={hk4_hooks}/{hk4_expected}, apt_ap={apt_ap_hooks}/{apt_ap_expected}, vo={vo_hooks}, ai={ai_hooks}, probes={probe_hooks}, start_queue={start_hooks}/1, padaimer={pad_aimer_on}, wndthread={wnd_hooks}/1"
        ));

        // Enter Frostbite CRT startup (`0x00C52199`: WinMainCRTStartup)
        log_line(&format!("entering Frostbite at 0x{:08X}", mapped.entry_point));
        // registered last, after every hook: it only counts first-chance faults (HK1b)
        unsafe { AddVectoredExceptionHandler(0, veh_capture) };
        let entry: unsafe extern "system" fn() -> i32 = unsafe { std::mem::transmute(mapped.entry_point) };
        let exit_code = process_exit_code(unsafe { entry() });
        bots::dump_unit_counters("exit");
        exit_report("the engine's entry point returned", exit_code);
        std::process::exit(exit_code);
    }
}

#[cfg(test)]
mod exit_code_tests {
    /// VR3's A2: a crash the main loop's `__except` handled ends with its exception code, not exit(0); a quit keeps 0
    /// and an engine's own non-zero code is kept.
    #[test]
    fn a_handled_crash_exits_with_its_code() {
        assert_eq!(super::crash_exit_code(0, 0), 0);
        assert_eq!(super::crash_exit_code(0, 0xC000_0005) as u32, 0xC000_0005);
        assert_eq!(super::crash_exit_code(3, 0xC000_0005), 3);
        assert_eq!(super::crash_exit_code(7, 0), 7);
    }
}
