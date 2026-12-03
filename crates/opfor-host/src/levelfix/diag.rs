//! OPFOR's level-load guards and diagnostic probes (`project-opfor-bfbc2/src/dll/levelfix.cpp`), with its semantics:
//!
//! | Address | What | On the bad case |
//! |---|---|---|
//! | 0x577390 | AI sphere query | logs the first 200 queries; a fault skips that query (returns 0), logged (50) |
//! | 0x4EB4B0 | reference reader | a reference without a `ref` attribute is answered as null (logged, 200) |
//! | 0x5DEB30 | kit lookup | a null key from 0x7785D7 / 0x752456 gets an entry of zeros; a miss is logged (20) |
//! | 0x5A5A00 | mesh-asset user | log-and-continue: a fault logs the object's strings, then the crash goes on |
//! | 0x4AAB60 | partition load | log-and-continue: a fault logs the partition's name, then the crash goes on |
//! | 0x6DC280 | team kit soldier | logs each team / kit pair with no registered soldier, once |
//! | imports | exit / ExitProcess / MessageBoxA | log (exit: the unit counters too), then the original runs |
//!
//! All eras: the BFBC2-era Onslaught console ports need them as much as BF1943 and BFBC1 do.

#![allow(clippy::too_many_arguments)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use super::seh;

/// Pure helpers (no game memory).
pub mod rules {
    /// The callers of the kit lookup that read its result without a null check.
    pub const KIT_UNCHECKED_CALLERS: [usize; 2] = [0x0077_85D7, 0x0075_2456];

    /// A null key from an unchecked caller gets the empty entry.
    #[must_use]
    pub fn kit_needs_empty_entry(key: usize, from: usize) -> bool {
        key == 0 && KIT_UNCHECKED_CALLERS.contains(&from)
    }

    /// An element flagged as a reference (`flags & 8`) whose attributes carry no `ref` value.
    #[must_use]
    pub fn reference_without_ref(flags: u8, attrs: &[(String, Option<String>)]) -> bool {
        flags & 8 != 0 && !attrs.iter().any(|(k, v)| k == "ref" && v.is_some())
    }

    /// The game code addresses a stack scan reports (the exe's code range).
    #[must_use]
    pub const fn is_code_address(v: u32) -> bool {
        v > 0x0040_1000 && v < 0x0140_5000
    }

    /// A printable C string of 4..=48 characters (the bytes up to and with its terminator).
    #[must_use]
    pub fn printable(bytes: &[u8]) -> Option<&str> {
        let k = bytes
            .iter()
            .take(48)
            .take_while(|&&c| (0x20..0x7F).contains(&c))
            .count();
        (k >= 4 && bytes.get(k) == Some(&0))
            .then(|| std::str::from_utf8(&bytes[..k]).ok())
            .flatten()
    }
}

const SPHERE_QUERY: usize = 0x0057_7390;
const SPHERE_QUERY_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];
const REF_READ: usize = 0x004E_B4B0;
const REF_READ_PROLOGUE: [u8; 8] = [0x83, 0xEC, 0x08, 0x55, 0x8B, 0x6C, 0x24, 0x18];
const ASSET_USER: usize = 0x005A_5A00;
const ASSET_USER_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x50, 0x53, 0x55, 0x56];
const PARTITION_LOAD: usize = 0x004A_AB60;
const PARTITION_LOAD_PROLOGUE: [u8; 5] = [0x83, 0xEC, 0x0C, 0x56, 0x57];
const KIT_LOOKUP: usize = 0x005D_EB30;
const KIT_LOOKUP_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x10, 0x56, 0x8B, 0xF1];
const TEAM_KIT: usize = 0x006D_C280;
const TEAM_KIT_PROLOGUE: [u8; 7] = [0x8B, 0x44, 0x24, 0x04, 0x8B, 0x0C, 0x81];

type SphereQueryFn = unsafe extern "fastcall" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *const f32,
    *mut c_void,
    f32,
) -> i32;
type RefReadFn = unsafe extern "fastcall" fn(
    *mut c_void,
    *mut c_void,
    *mut *mut c_void,
    *const u8,
    *const u8,
    *mut c_void,
) -> u8;
type OneArgFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void;
type TeamKitFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32, i32) -> *mut c_void;
type ExitFn = unsafe extern "C" fn(i32);
type ExitProcessFn = unsafe extern "system" fn(u32);
type MessageBoxAFn = unsafe extern "system" fn(*mut c_void, *const u8, *const u8, u32) -> i32;

static ORIG_SPHERE: OnceLock<SphereQueryFn> = OnceLock::new();
static ORIG_REF_READ: OnceLock<RefReadFn> = OnceLock::new();
static ORIG_ASSET_USER: OnceLock<OneArgFn> = OnceLock::new();
static ORIG_PARTITION: OnceLock<OneArgFn> = OnceLock::new();
static ORIG_KIT: OnceLock<OneArgFn> = OnceLock::new();
static ORIG_TEAM_KIT: OnceLock<TeamKitFn> = OnceLock::new();
static ORIG_EXIT: AtomicUsize = AtomicUsize::new(0);
static ORIG_EXIT_PROCESS: AtomicUsize = AtomicUsize::new(0);
static ORIG_MESSAGE_BOX: AtomicUsize = AtomicUsize::new(0);
static ORIG_POST_QUIT: AtomicUsize = AtomicUsize::new(0);
static ORIG_POST_MESSAGE: AtomicUsize = AtomicUsize::new(0);
static ORIG_DESTROY_WINDOW: AtomicUsize = AtomicUsize::new(0);

type PostQuitFn = unsafe extern "system" fn(i32);
type PostMessageAFn = unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> i32;
type DestroyWindowFn = unsafe extern "system" fn(*mut c_void) -> i32;

static SPHERE_QUERIES: AtomicU32 = AtomicU32::new(0);
static SPHERE_FAULTS: AtomicU32 = AtomicU32::new(0);
static REF_LOGGED: AtomicU32 = AtomicU32::new(0);
static KIT_LOGGED: AtomicU32 = AtomicU32::new(0);
static TEAM_KIT_SEEN: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];

/// The kit lookup's empty entry (no lists, no counts).
#[repr(C, align(16))]
struct EmptyEntry([u8; 0x400]);
static mut EMPTY_KIT_ENTRY: EmptyEntry = EmptyEntry([0; 0x400]); // writable, as OPFOR's

fn log(msg: &str) {
    crate::log_line(&format!("levelfix: {msg}"));
}

/// Readable C strings that the words of `p` (and, `depth` levels down, what they point to) point to:
/// `prefix+OFF="text" ` - whatever says where an object comes from (OPFOR's `Strings`).
fn strings(p: usize, depth: u32, out: &mut String, cap: usize, prefix: &str, span: usize) {
    let mut off = 0;
    while off < span && out.len() + 80 < cap {
        if let Some(s) = seh::read_u32(p.wrapping_add(off)).map(|v| v as usize) {
            let mut bytes = [0u8; 49];
            let read = seh::call(
                || {
                    for (k, b) in bytes.iter_mut().enumerate() {
                        *b = unsafe { std::ptr::read_volatile((s + k) as *const u8) };
                        if *b == 0 {
                            break;
                        }
                    }
                    0
                },
                None,
            );
            match read
                .ok()
                .and_then(|_| rules::printable(&bytes).map(str::to_string))
            {
                Some(text) if s >= 0x1_0000 => {
                    out.push_str(&format!("{prefix}+{off:X}=\"{text}\" "))
                }
                _ if depth > 0 && s >= 0x1_0000 => {
                    strings(s, depth - 1, out, cap, &format!("{prefix}+{off:X}>"), 0x40)
                }
                _ => {}
            }
        }
        off += 4;
    }
}

fn floats3(p: *const f32) -> [f32; 3] {
    let mut v = [0f32; 3];
    let _ = seh::call(
        || {
            if !p.is_null() {
                for (i, x) in v.iter_mut().enumerate() {
                    *x = unsafe { std::ptr::read_volatile(p.add(i)) };
                }
            }
            0
        },
        None,
    );
    v
}

unsafe extern "fastcall" fn detour_sphere_query(
    this: *mut c_void,
    _edx: *mut c_void,
    out: *mut c_void,
    pos: *const f32,
    a3: *mut c_void,
    radius: f32,
) -> i32 {
    let p = floats3(pos);
    let n = SPHERE_QUERIES.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 200 {
        log(&format!(
            "AI sphere query #{n} at ({:.2}, {:.2}, {:.2}) r {radius:.2}",
            p[0], p[1], p[2]
        ));
    }
    let Some(&orig) = ORIG_SPHERE.get() else {
        return 0;
    };
    match seh::call(
        || unsafe { orig(this, std::ptr::null_mut(), out, pos, a3, radius) } as u32 as usize,
        None,
    ) {
        Ok(r) => r as i32,
        Err(()) => {
            if SPHERE_FAULTS.fetch_add(1, Ordering::Relaxed) < 50 {
                log(&format!(
                    "AI sphere query #{n} at ({:.2}, {:.2}, {:.2}) r {radius:.2} FAULTED - skipped",
                    p[0], p[1], p[2]
                ));
            }
            0
        }
    }
}

/// The element's attributes (a null-name-terminated array of name / value pointer pairs at +0x10).
fn element_attrs(element: usize) -> Option<Vec<(String, Option<String>)>> {
    let mut attrs = Vec::new();
    let mut a = seh::read_u32(element + 0x10)? as usize;
    if a == 0 {
        return Some(attrs);
    }
    for _ in 0..64 {
        let name = seh::read_u32(a)? as usize;
        if name == 0 {
            break;
        }
        let value = seh::read_u32(a + 4)? as usize;
        let n = seh::read_cstr(name, 128)?;
        let v = if value == 0 {
            None
        } else {
            Some(seh::read_cstr(value, 256)?)
        };
        attrs.push((n, v));
        a += 8;
    }
    Some(attrs)
}

unsafe extern "fastcall" fn detour_ref_read(
    this: *mut c_void,
    edx: *mut c_void,
    out: *mut *mut c_void,
    element: *const u8,
    flags: *const u8,
    a4: *mut c_void,
) -> u8 {
    if !flags.is_null() && !element.is_null() {
        let f = seh::read_u32(flags as usize).map_or(0, |v| v as u8);
        if f & 8 != 0
            && let Some(attrs) = element_attrs(element as usize)
            && rules::reference_without_ref(f, &attrs)
        {
            let k = REF_LOGGED.fetch_add(1, Ordering::Relaxed) + 1;
            if k <= 200 {
                let mut buf = String::new();
                for (n, v) in &attrs {
                    if buf.len() >= 440 {
                        break;
                    }
                    buf.push_str(&format!("{n}=\"{}\" ", v.as_deref().unwrap_or("(null)")));
                }
                log(&format!(
                    "reference without ref attribute (flags {f:02X}): {buf}- read as null"
                ));
                if k <= 3 {
                    let mut w = String::new();
                    strings(element as usize, 1, &mut w, 1600, "el", 0x40);
                    strings(a4 as usize, 1, &mut w, 1600, " a4", 0x40);
                    strings(this as usize, 1, &mut w, 1600, " self", 0x40);
                    log(&format!(
                        "  element {element:p} a4 {a4:p} self {this:p}: {w}"
                    ));
                }
            }
            if !out.is_null() {
                unsafe { *out = std::ptr::null_mut() };
            }
            return 0;
        }
    }
    match ORIG_REF_READ.get() {
        Some(&orig) => unsafe { orig(this, edx, out, element, flags, a4) },
        None => 0,
    }
}

/// The mesh-asset probe's filter: log the object's strings, then let the exception go on.
unsafe extern "C" fn asset_fault(object: *mut c_void, _code: u32, _addr: usize) -> u32 {
    let mut w = String::new();
    strings(object as usize, 2, &mut w, 2000, "obj", 0x40);
    log(&format!("fault reading an asset of object {object:p}: {w}"));
    0
}

unsafe extern "fastcall" fn detour_asset_user(
    this: *mut c_void,
    edx: *mut c_void,
    object: *mut c_void,
) -> *mut c_void {
    let Some(&orig) = ORIG_ASSET_USER.get() else {
        return std::ptr::null_mut();
    };
    seh::call(
        || unsafe { orig(this, edx, object) } as usize,
        Some((asset_fault, object)),
    )
    .unwrap_or(0) as *mut c_void
}

#[repr(C)]
struct PartitionCtx {
    desc: usize,
    frame: usize,
}

/// The caller (0x4B56A0, call at 0x4B5F7F) composes the partition's name in a stack buffer at its esp+0x228 and keeps
/// the name string's start at esp+0x80; its esp after the call is `frame`.
unsafe extern "C" fn partition_fault(ctx: *mut c_void, _code: u32, _addr: usize) -> u32 {
    let c = unsafe { &*ctx.cast::<PartitionCtx>() };
    let name = seh::read_cstr(c.frame + 0x228, 299).unwrap_or_else(|| "<unreadable>".into());
    let s = seh::read_u32(c.frame + 0x80)
        .and_then(|p| seh::read_cstr(p as usize, 299))
        .unwrap_or_else(|| "<unreadable>".into());
    let mut w = String::new();
    strings(c.frame + 0x2C, 2, &mut w, 2000, "part", 0x40);
    log(&format!(
        "fault loading partition '{name}' (name string '{s}', desc 0x{:08X}): {w}",
        c.desc
    ));
    0
}

/// edx = the caller's esp after the call (`lea edx, [esp + 8]` in the entry stub).
unsafe extern "fastcall" fn detour_partition_load(
    this: *mut c_void,
    frame: usize,
    desc: *mut c_void,
) -> *mut c_void {
    let Some(&orig) = ORIG_PARTITION.get() else {
        return std::ptr::null_mut();
    };
    let mut ctx = PartitionCtx {
        desc: desc as usize,
        frame,
    };
    seh::call(
        || unsafe { orig(this, std::ptr::null_mut(), desc) } as usize,
        Some((partition_fault, (&raw mut ctx).cast())),
    )
    .unwrap_or(0) as *mut c_void
}

/// edx = the return address (`mov edx, [esp]` in the entry stub).
unsafe extern "fastcall" fn detour_kit_lookup(
    this: *mut c_void,
    from: usize,
    key: *mut c_void,
) -> *mut c_void {
    if rules::kit_needs_empty_entry(key as usize, from) {
        if KIT_LOGGED.fetch_add(1, Ordering::Relaxed) < 20 {
            log(&format!(
                "kit lookup with no key - an empty entry given (from 0x{from:08X})"
            ));
        }
        return (&raw mut EMPTY_KIT_ENTRY).cast();
    }
    let Some(&orig) = ORIG_KIT.get() else {
        return std::ptr::null_mut();
    };
    let r = unsafe { orig(this, std::ptr::null_mut(), key) };
    if r.is_null() && KIT_LOGGED.fetch_add(1, Ordering::Relaxed) < 20 {
        let mut w = String::new();
        // the key's type (vtable slot 2), then the key's own strings
        let ty = seh::call(
            || {
                type TypeFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> usize;
                let vt = unsafe { *(key as *const *const TypeFn) };
                let f = unsafe { *vt.add(2) };
                unsafe { f(key, std::ptr::null_mut()) }
            },
            None,
        );
        if let Ok(t) = ty {
            strings(t, 2, &mut w, 1600, "type", 0x40);
        }
        strings(key as usize, 2, &mut w, 1600, "key", 0x40);
        log(&format!(
            "kit lookup found nothing for {key:p} (manager {this:p}, from 0x{from:08X}): {w}"
        ));
    }
    r
}

unsafe extern "fastcall" fn detour_team_kit(
    this: *mut c_void,
    edx: *mut c_void,
    team: i32,
    kit: i32,
) -> *mut c_void {
    let Some(&orig) = ORIG_TEAM_KIT.get() else {
        return std::ptr::null_mut();
    };
    let r = unsafe { orig(this, edx, team, kit) };
    if !r.is_null() {
        crate::opfor_nemesis::record_team_kit(team, kit, r as usize);
    }
    if r.is_null() && (0..8).contains(&team) && (0..8).contains(&kit) {
        let bit = 1u32 << kit;
        if TEAM_KIT_SEEN[team as usize].fetch_or(bit, Ordering::Relaxed) & bit == 0 {
            let mut w = String::new();
            if let Some(t) = seh::read_u32(this as usize + 4 * team as usize)
                && let Some(d) = seh::read_u32(t as usize + 0x88)
            {
                strings(d as usize, 2, &mut w, 1600, "teamdata", 0x40);
            }
            log(&format!(
                "team {team} kit {kit} has no registered soldier: {w}"
            ));
        }
    }
    r
}

#[unsafe(naked)]
unsafe extern "C" fn partition_load_entry() {
    std::arch::naked_asm!("lea edx, [esp + 8]", "jmp {d}", d = sym detour_partition_load);
}

#[unsafe(naked)]
unsafe extern "C" fn kit_lookup_entry() {
    std::arch::naked_asm!("mov edx, dword ptr [esp]", "jmp {d}", d = sym detour_kit_lookup);
}

// --- Who ends the process --------------------------------------------------------------------------------------

/// The game-code return addresses on the stack (2048 words up from here).
fn log_callers(what: &str, code: u32) {
    let marker = 0u32;
    let sp = (&raw const marker) as usize;
    let mut line = String::new();
    let _ = seh::call(
        || {
            for i in 0..2048 {
                if line.len() >= 600 {
                    break;
                }
                let v = unsafe { std::ptr::read_volatile((sp + 4 * i) as *const u32) };
                if rules::is_code_address(v) {
                    line.push_str(&format!(" {v:08X}"));
                }
            }
            0
        },
        None,
    );
    log(&format!(
        "{what}({code}) called; stack code addresses:{line}"
    ));
}

unsafe extern "C" fn hook_exit(code: i32) {
    crate::ai_runtime::dump_unit_counters("exit");
    log_callers("exit", code as u32);
    // a crash the main loop's __except handled ends here with exit(0): the process gets the crash code (VR3's A2)
    let code = crate::process_exit_code(code);
    crate::exit_report("the engine's exit", code);
    let f = ORIG_EXIT.load(Ordering::Acquire);
    if f != 0 {
        unsafe { std::mem::transmute::<usize, ExitFn>(f)(code) };
    }
    std::process::exit(code);
}

unsafe extern "system" fn hook_exit_process(code: u32) {
    log_callers("ExitProcess", code);
    let code = crate::process_exit_code(code as i32) as u32;
    crate::exit_report("ExitProcess", code as i32);
    let f = ORIG_EXIT_PROCESS.load(Ordering::Acquire);
    if f != 0 {
        unsafe { std::mem::transmute::<usize, ExitProcessFn>(f)(code) };
    }
    std::process::exit(code as i32);
}

// --- Who ends the main loop (round bfo-fix4: BF1943's native menu returned from WinMain after ~2 minutes) ----------
//
// The main loop ends when `0x00541590` sees WM_QUIT on the window's thread. WM_QUIT comes from the window
// procedure `0x0056AB20`: PostQuitMessage on WM_CLOSE, WM_DESTROY and WM_SYSCOMMAND SC_CLOSE; WM_COMMAND with
// LOWORD(wParam) == 2 (IDCANCEL) calls DestroyWindow first. Who posts WM_CLOSE:
// - the frame `0x0056F580` (`PostMessageA(hwnd, WM_CLOSE)` near `0x0056FBA0`): the quit flag `0x0155CFEC` is set
//   (the main menu's `quitgame`, id 0x79 at `0x0077C11E`; the shared dispatcher's `quit`, id 0xDB; or the
//   game object's own update `0x00570330` / `0x005418B0` returning false), or a frame update returned false
//   (`0x0055CBD0`, `0x00551980`, `0x0056F510` / `0x00540D00`, `0x0056E3C0`);
// - `0x00580000`: an online state 0x13 when the game was started with a `loginToken` (OPFOR passes none).
// Each hook logs the game's return addresses and the quit flag, which tells these apart.

/// The game's quit flag (`0x0155CFEC`, set by `quit` / `quitgame` and failed game-object updates).
const QUIT_FLAG: usize = 0x0155_CFEC;

fn quit_flag() -> u32 {
    seh::read_u32(QUIT_FLAG).unwrap_or(u32::MAX)
}

unsafe extern "system" fn hook_post_quit_message(code: i32) {
    log_callers(
        &format!("PostQuitMessage [quit flag {}]", quit_flag()),
        code as u32,
    );
    // every way out of the main loop passes here (WM_CLOSE, WM_DESTROY, SC_CLOSE: the window procedure 0x0056AB20)
    crate::hooks::flush_stats_on_quit("quit (PostQuitMessage)");
    let f = ORIG_POST_QUIT.load(Ordering::Acquire);
    if f != 0 {
        unsafe { std::mem::transmute::<usize, PostQuitFn>(f)(code) };
    }
}

unsafe extern "system" fn hook_post_message_a(
    wnd: *mut c_void,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> i32 {
    // WM_DESTROY, WM_CLOSE, WM_QUIT
    if matches!(msg, 0x0002 | 0x0010 | 0x0012) {
        log_callers(
            &format!(
                "PostMessageA(hwnd={wnd:p}, msg=0x{msg:04X}) [quit flag {}]",
                quit_flag()
            ),
            msg,
        );
        // the native quitgame / quit raised the quit flag and the frame 0x0056F580 posts WM_CLOSE: save the stats
        // before the window goes (fix5 D7; the custom menu's Exit Game already saved them: flushed once)
        if msg == 0x0010 && matches!(quit_flag(), 1..=0xFF) {
            crate::hooks::flush_stats_on_quit("quit (the engine's quit flag)");
        }
    }
    let f = ORIG_POST_MESSAGE.load(Ordering::Acquire);
    if f == 0 {
        return 0;
    }
    unsafe { std::mem::transmute::<usize, PostMessageAFn>(f)(wnd, msg, wparam, lparam) }
}

unsafe extern "system" fn hook_destroy_window(wnd: *mut c_void) -> i32 {
    if crate::dx_overlay::is_game_window(wnd) {
        log_callers(
            &format!(
                "DestroyWindow(game window {wnd:p}) [quit flag {}]",
                quit_flag()
            ),
            0,
        );
    }
    let f = ORIG_DESTROY_WINDOW.load(Ordering::Acquire);
    if f == 0 {
        return 0;
    }
    unsafe { std::mem::transmute::<usize, DestroyWindowFn>(f)(wnd) }
}

unsafe extern "system" fn hook_message_box_a(
    wnd: *mut c_void,
    text: *const u8,
    caption: *const u8,
    kind: u32,
) -> i32 {
    let t = unsafe { crate::win32::from_ansi_ptr(text) }.unwrap_or_default();
    let c = unsafe { crate::win32::from_ansi_ptr(caption) }.unwrap_or_default();
    crate::log_line(&format!("message box: [{c}] {t}"));
    let f = ORIG_MESSAGE_BOX.load(Ordering::Acquire);
    if f == 0 {
        return 0;
    }
    unsafe { std::mem::transmute::<usize, MessageBoxAFn>(f)(wnd, text, caption, kind) }
}

/// Import overrides by name (the exe imports these by name): exit (MSVCR80), ExitProcess, MessageBoxA, and
/// the window-closing calls PostQuitMessage, PostMessageA (WM_CLOSE / WM_DESTROY / WM_QUIT logged) and DestroyWindow.
pub fn resolve_override(dll: &str, name: &str, real: *const c_void) -> Option<*const c_void> {
    let (slot, hook): (&AtomicUsize, *const ()) = match (dll.to_ascii_lowercase().as_str(), name) {
        ("msvcr80.dll", "exit") => (&ORIG_EXIT, hook_exit as *const ()),
        ("kernel32.dll", "ExitProcess") => (&ORIG_EXIT_PROCESS, hook_exit_process as *const ()),
        ("user32.dll", "MessageBoxA") => (&ORIG_MESSAGE_BOX, hook_message_box_a as *const ()),
        ("user32.dll", "PostQuitMessage") => (&ORIG_POST_QUIT, hook_post_quit_message as *const ()),
        ("user32.dll", "PostMessageA") => (&ORIG_POST_MESSAGE, hook_post_message_a as *const ()),
        ("user32.dll", "DestroyWindow") => (&ORIG_DESTROY_WINDOW, hook_destroy_window as *const ()),
        _ => return None,
    };
    slot.store(real as usize, Ordering::Release);
    Some(hook.cast())
}

/// Install the six code hooks (all eras).
pub unsafe fn install() -> usize {
    use crate::hooks::install_detour;
    let mut n = 0;
    macro_rules! hook {
        ($addr:expr, $pro:expr, $det:expr, $slot:expr, $ty:ty, $name:expr) => {
            match unsafe { install_detour($addr, &$pro, $det as *const c_void) } {
                Some(t) => {
                    let _ = $slot.set(unsafe { std::mem::transmute::<*const c_void, $ty>(t) });
                    n += 1;
                }
                None => log(&format!(
                    "{} at 0x{:08X}: bytes differ - not installed",
                    $name, $addr
                )),
            }
        };
    }
    hook!(
        SPHERE_QUERY,
        SPHERE_QUERY_PROLOGUE,
        detour_sphere_query,
        ORIG_SPHERE,
        SphereQueryFn,
        "AI sphere query guard"
    );
    hook!(
        REF_READ,
        REF_READ_PROLOGUE,
        detour_ref_read,
        ORIG_REF_READ,
        RefReadFn,
        "reference resolution guard"
    );
    hook!(
        ASSET_USER,
        ASSET_USER_PROLOGUE,
        detour_asset_user,
        ORIG_ASSET_USER,
        OneArgFn,
        "mesh-asset crash probe"
    );
    hook!(
        PARTITION_LOAD,
        PARTITION_LOAD_PROLOGUE,
        partition_load_entry,
        ORIG_PARTITION,
        OneArgFn,
        "partition load probe"
    );
    hook!(
        KIT_LOOKUP,
        KIT_LOOKUP_PROLOGUE,
        kit_lookup_entry,
        ORIG_KIT,
        OneArgFn,
        "kit lookup guard"
    );
    hook!(
        TEAM_KIT,
        TEAM_KIT_PROLOGUE,
        detour_team_kit,
        ORIG_TEAM_KIT,
        TeamKitFn,
        "team kit probe"
    );
    n
}

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn kit_lookup_empty_entry_only_for_the_unchecked_callers() {
        assert!(kit_needs_empty_entry(0, 0x0077_85D7));
        assert!(kit_needs_empty_entry(0, 0x0075_2456));
        assert!(
            !kit_needs_empty_entry(0, 0x0092_8DB3),
            "that caller tests for null and must see null"
        );
        assert!(!kit_needs_empty_entry(0x1234, 0x0077_85D7));
    }

    #[test]
    fn references_without_ref_read_as_null() {
        let a = |k: &str, v: Option<&str>| (k.to_string(), v.map(str::to_string));
        assert!(
            reference_without_ref(8, &[a("hint", Some("x"))]),
            "hint does not give the value"
        );
        assert!(reference_without_ref(8, &[a("ref", None)]));
        assert!(!reference_without_ref(
            8,
            &[a("name", Some("n")), a("ref", Some("null"))]
        ));
        assert!(!reference_without_ref(0, &[]), "not flagged as a reference");
    }

    #[test]
    fn stack_scan_and_strings() {
        assert!(is_code_address(0x0075_FCB0));
        assert!(
            !is_code_address(0x0040_1000)
                && !is_code_address(0x0140_5000)
                && !is_code_address(0x1000_0000)
        );
        assert_eq!(printable(b"conquest\0"), Some("conquest"));
        assert_eq!(printable(b"abc\0"), None, "under 4 characters");
        assert_eq!(printable(b"abcd\x01"), None, "not terminated");
        assert_eq!(printable(&[b'a'; 60]), None, "over 48");
    }
}
