//! First-class Win32 import override table for the re-hosted Frostbite engine.
//!
//! Because `opfor-host` resolves `BFBC2Game.exe`'s Import Table directly at load time,
//! every intercepted OS call (VFS routing, offline network guard, window branding) is
//! wired cleanly before Frostbite executes a single instruction.

#![allow(non_snake_case)]

use std::ffi::{CString, c_void};
use std::path::Path;
use std::sync::OnceLock;

use opfor_vfs::{VfsResolution, VfsRouter};

use crate::win32::{self, BOOL, DWORD, HANDLE, HINSTANCE, HMENU, HWND, LPARAM, LPCSTR, LPCWSTR, LPVOID, WPARAM};

static ROUTER: OnceLock<VfsRouter> = OnceLock::new();
static ICON_PATH: OnceLock<String> = OnceLock::new();
static ICON_BIG_H: OnceLock<usize> = OnceLock::new();
static ICON_SMALL_H: OnceLock<usize> = OnceLock::new();

const WS_CHILD: DWORD = 0x4000_0000;
const WM_SETICON: u32 = 0x0080;
const ICON_SMALL: WPARAM = 0;
const ICON_BIG: WPARAM = 1;
const GCL_HICON: i32 = -14;
const GCL_HICONSM: i32 = -34;
const IMAGE_ICON: u32 = 1;
const LR_LOADFROMFILE: u32 = 0x0010;
const LR_DEFAULTSIZE: u32 = 0x0040;

type BinkOpenFn = unsafe extern "system" fn(LPCSTR, u32) -> *mut c_void;
type XInputGetStateFn = unsafe extern "system" fn(u32, *mut crate::controller::XInputState) -> u32;

static ORIG_BINK_OPEN: OnceLock<BinkOpenFn> = OnceLock::new();
static ORIG_XINPUT_GET_STATE: OnceLock<XInputGetStateFn> = OnceLock::new();

pub fn init(opfor_root: &Path, router: VfsRouter) {
    let _ = ROUTER.set(router);
    let ico = opfor_root.join("config").join("opfor.ico");
    if ico.is_file() {
        let _ = ICON_PATH.set(ico.to_string_lossy().into_owned());
    }
    let (mut w, mut h, mut fs_flag) = (1920u32, 1080u32, true);
    {
        let txt = crate::ini::read(&opfor_root.join("config").join("display.ini"));
        for raw in txt.lines() {
            if let Some((k, v)) = raw.trim().split_once('=') {
                match k.trim() {
                    "width" => w = v.trim().parse().unwrap_or(1920),
                    "height" => h = v.trim().parse().unwrap_or(1080),
                    "fullscreen" => fs_flag = matches!(v.trim(), "1" | "true" | "yes"),
                    _ => {}
                }
            }
        }
    }
    let default_settings = format!(
        "[WindowSettings]\r\nWidth={w}\r\nHeight={h}\r\nFullscreen={fs_flag}\r\nVSync=false\r\n[Graphics]\r\nDxVersion=auto\r\n"
    );
    // each era's Documents folder gets this settings.ini when it has none (userdata.rs), so Frostbite never
    // falls back to 800x600
    let opfor_ini = crate::ini::read(&opfor_root.join("config").join("opfor.ini"));
    crate::userdata::init(opfor_root, &opfor_ini, default_settings);
}

/// An import by ordinal, overridden when it is one of the exports `resolve_override` hooks by name (matched by
/// address: BFBC2Game.exe imports XInputGetState as XINPUT1_3 #2).
pub fn resolve_ordinal_override(dll_name: &str, hmod: win32::HMODULE, real_proc: *const c_void) -> *const c_void {
    const BY_NAME: [(&str, &str); 3] = [
        ("xinput1_3.dll", "XInputGetState"),
        ("xinput1_4.dll", "XInputGetState"),
        ("xinput9_1_0.dll", "XInputGetState"),
    ];
    for (dll, name) in BY_NAME {
        if !dll_name.eq_ignore_ascii_case(dll) {
            continue;
        }
        let Ok(cname) = CString::new(name) else {
            continue;
        };
        let named = unsafe { win32::GetProcAddress(hmod, cname.as_ptr().cast()) };
        if !named.is_null() && named == real_proc {
            return resolve_override(dll_name, name, real_proc);
        }
    }
    real_proc
}

/// Resolve an imported Win32 function for the mapped Frostbite image, substituting
/// OPFOR's native VFS, offline network guard, userdata isolation, Bink intro skip,
/// and window branding hooks directly.
pub fn resolve_override(dll_name: &str, func_name: &str, real_proc: *const c_void) -> *const c_void {
    if let Some(p) = crate::userdata::resolve_override(dll_name, func_name) {
        return p;
    }
    #[cfg(target_arch = "x86")]
    if let Some(p) = crate::levelfix::diag::resolve_override(dll_name, func_name, real_proc) {
        return p;
    }
    if dll_name.eq_ignore_ascii_case("kernel32.dll") {
        match func_name {
            "CreateFileA" => return hook_create_file_a as *const c_void,
            "CreateFileW" => return hook_create_file_w as *const c_void,
            "GetFileAttributesA" => return hook_get_attr_a as *const c_void,
            "GetFileAttributesW" => return hook_get_attr_w as *const c_void,
            "GetFileAttributesExW" => return hook_get_attr_ex_w as *const c_void,
            "OutputDebugStringA" => return hook_output_debug_string_a as *const c_void,
            // the window's thread services DXGI's sent messages while it spins on the render job
            "SwitchToThread" => return crate::wndthread::hook_switch_to_thread as *const c_void,
            // the host's crash filter stays installed and calls the engine's after it (main.rs, HK1b)
            #[cfg(target_arch = "x86")]
            "SetUnhandledExceptionFilter" => {
                return crate::hook_set_unhandled_filter as *const c_void;
            }
            _ => {}
        }
    } else if dll_name.eq_ignore_ascii_case("d3d9.dll") && func_name == "Direct3DCreate9" {
        // LIVE-CAP-01: the Dx9 Present hooks for back-buffer captures
        return crate::capture::direct3d_create9_override(real_proc);
    } else if dll_name.eq_ignore_ascii_case("binkw32.dll") && func_name == "_BinkOpen@8" {
        unsafe {
            let _ = ORIG_BINK_OPEN.set(std::mem::transmute::<*const c_void, BinkOpenFn>(real_proc));
        }
        return hook_bink_open as *const c_void;
    } else if (dll_name.eq_ignore_ascii_case("xinput1_3.dll")
        || dll_name.eq_ignore_ascii_case("xinput1_4.dll")
        || dll_name.eq_ignore_ascii_case("xinput9_1_0.dll"))
        && func_name == "XInputGetState"
    {
        unsafe {
            let _ = ORIG_XINPUT_GET_STATE.set(std::mem::transmute::<*const c_void, XInputGetStateFn>(real_proc));
        }
        return hook_xinput_get_state as *const c_void;
    } else if dll_name.eq_ignore_ascii_case("user32.dll") {
        if let Some(p) = crate::bgwindow::resolve_override(func_name) {
            return p;
        }
        match func_name {
            "CreateWindowExA" => return hook_create_window_a as *const c_void,
            "CreateWindowExW" => return hook_create_window_w as *const c_void,
            // CUR-01: the window class's cursor 103 from the mapped game image (BFBC2's own)
            #[cfg(target_arch = "x86")]
            "LoadCursorA" => return crate::cursor::override_load_cursor_a(real_proc),
            _ => {}
        }
    }
    real_proc
}

// --- Debug / VFS Hooks ---

unsafe extern "system" fn hook_output_debug_string_a(lpOutputString: LPCSTR) {
    if let Some(s) = unsafe { win32::from_ansi_ptr(lpOutputString) } {
        let t = s.trim();
        if !t.is_empty() {
            crate::log_line(&format!("fb-dbg: {t}"));
        }
    }
}

unsafe extern "system" fn hook_create_file_a(
    lpFileName: LPCSTR,
    dwDesiredAccess: DWORD,
    dwShareMode: DWORD,
    lpSecurityAttributes: LPVOID,
    dwCreationDisposition: DWORD,
    dwFlagsAndAttributes: DWORD,
    hTemplateFile: HANDLE,
) -> HANDLE {
    if let (Some(router), Some(raw)) = (ROUTER.get(), unsafe { win32::from_ansi_ptr(lpFileName) }) {
        match router.resolve(&raw) {
            VfsResolution::Redirect(target) => {
                let low = raw.to_ascii_lowercase();
                if low.ends_with(".fbrb") || low.contains("mp_beachhead") || low.contains("wake_island") {
                    crate::log_line(&format!("vfs[A]: {raw} -> {}", target.display()));
                }
                if let Ok(cs) = CString::new(target.to_string_lossy().as_bytes()) {
                    return unsafe {
                        win32::CreateFileA(
                            cs.as_ptr().cast(),
                            dwDesiredAccess,
                            dwShareMode,
                            lpSecurityAttributes,
                            dwCreationDisposition,
                            dwFlagsAndAttributes,
                            hTemplateFile,
                        )
                    };
                }
            }
            VfsResolution::Hide => return (-1isize) as HANDLE,
            VfsResolution::PassThrough => {}
        }
    }
    unsafe {
        win32::CreateFileA(
            lpFileName,
            dwDesiredAccess,
            dwShareMode,
            lpSecurityAttributes,
            dwCreationDisposition,
            dwFlagsAndAttributes,
            hTemplateFile,
        )
    }
}

unsafe extern "system" fn hook_create_file_w(
    lpFileName: LPCWSTR,
    dwDesiredAccess: DWORD,
    dwShareMode: DWORD,
    lpSecurityAttributes: LPVOID,
    dwCreationDisposition: DWORD,
    dwFlagsAndAttributes: DWORD,
    hTemplateFile: HANDLE,
) -> HANDLE {
    if let (Some(router), Some(raw)) = (ROUTER.get(), unsafe { win32::from_wide_ptr(lpFileName) }) {
        match router.resolve(&raw) {
            VfsResolution::Redirect(target) => {
                let low = raw.to_ascii_lowercase();
                if low.ends_with(".fbrb") || low.contains("mp_beachhead") || low.contains("wake_island") {
                    crate::log_line(&format!("vfs[W]: {raw} -> {}", target.display()));
                }
                let wide = win32::to_wide_nul(&target.to_string_lossy());
                return unsafe {
                    win32::CreateFileW(
                        wide.as_ptr(),
                        dwDesiredAccess,
                        dwShareMode,
                        lpSecurityAttributes,
                        dwCreationDisposition,
                        dwFlagsAndAttributes,
                        hTemplateFile,
                    )
                };
            }
            VfsResolution::Hide => return (-1isize) as HANDLE,
            VfsResolution::PassThrough => {}
        }
    }
    unsafe {
        win32::CreateFileW(
            lpFileName,
            dwDesiredAccess,
            dwShareMode,
            lpSecurityAttributes,
            dwCreationDisposition,
            dwFlagsAndAttributes,
            hTemplateFile,
        )
    }
}

unsafe extern "system" fn hook_get_attr_a(lpFileName: LPCSTR) -> DWORD {
    if let (Some(router), Some(raw)) = (ROUTER.get(), unsafe { win32::from_ansi_ptr(lpFileName) }) {
        match router.resolve(&raw) {
            VfsResolution::Redirect(target) => {
                let low = raw.to_ascii_lowercase();
                if low.ends_with(".fbrb") || low.contains("mp_beachhead") || low.contains("wake_island") {
                    crate::log_line(&format!("vfs[A]: {raw} -> {}", target.display()));
                }
                if let Ok(cs) = CString::new(target.to_string_lossy().as_bytes()) {
                    return unsafe { win32::GetFileAttributesA(cs.as_ptr().cast()) };
                }
            }
            VfsResolution::Hide => return win32::INVALID_FILE_ATTRIBUTES,
            VfsResolution::PassThrough => {}
        }
    }
    unsafe { win32::GetFileAttributesA(lpFileName) }
}

unsafe extern "system" fn hook_get_attr_w(lpFileName: LPCWSTR) -> DWORD {
    if let (Some(router), Some(raw)) = (ROUTER.get(), unsafe { win32::from_wide_ptr(lpFileName) }) {
        match router.resolve(&raw) {
            VfsResolution::Redirect(target) => {
                let low = raw.to_ascii_lowercase();
                if low.ends_with(".fbrb") || low.contains("mp_beachhead") || low.contains("wake_island") {
                    crate::log_line(&format!("vfs[W]: {raw} -> {}", target.display()));
                }
                let wide = win32::to_wide_nul(&target.to_string_lossy());
                return unsafe { win32::GetFileAttributesW(wide.as_ptr()) };
            }
            VfsResolution::Hide => return win32::INVALID_FILE_ATTRIBUTES,
            VfsResolution::PassThrough => {}
        }
    }
    unsafe { win32::GetFileAttributesW(lpFileName) }
}

unsafe extern "system" fn hook_get_attr_ex_w(
    lpFileName: LPCWSTR,
    fInfoLevelId: DWORD,
    lpFileInformation: LPVOID,
) -> BOOL {
    if let (Some(router), Some(raw)) = (ROUTER.get(), unsafe { win32::from_wide_ptr(lpFileName) }) {
        match router.resolve(&raw) {
            VfsResolution::Redirect(target) => {
                let low = raw.to_ascii_lowercase();
                if low.ends_with(".fbrb") || low.contains("mp_beachhead") || low.contains("wake_island") {
                    crate::log_line(&format!("vfs[W]: {raw} -> {}", target.display()));
                }
                let wide = win32::to_wide_nul(&target.to_string_lossy());
                return unsafe { win32::GetFileAttributesExW(wide.as_ptr(), fInfoLevelId, lpFileInformation) };
            }
            VfsResolution::Hide => return 0,
            VfsResolution::PassThrough => {}
        }
    }
    unsafe { win32::GetFileAttributesExW(lpFileName, fInfoLevelId, lpFileInformation) }
}

// --- Window Branding ---

fn current_window_title() -> String {
    if let Ok(guard) = crate::hooks::STATE.lock()
        && let Some(st) = guard.as_ref()
    {
        return format!("Project OPFOR — {}", st.table.spec(st.active).display_name);
    }
    "Project OPFOR".to_string()
}

unsafe fn brand_window(hwnd: HWND, style: DWORD) {
    if hwnd.is_null() || (style & WS_CHILD) != 0 {
        return;
    }
    let title = win32::to_wide_nul(&current_window_title());
    unsafe { win32::SetWindowTextW(hwnd, title.as_ptr()) };
    unsafe { crate::dx_overlay::on_game_window_created(hwnd) };

    if let Some(path) = ICON_PATH.get() {
        let wpath = win32::to_wide_nul(path);
        let big = *ICON_BIG_H.get_or_init(|| unsafe {
            win32::LoadImageW(
                std::ptr::null_mut(),
                wpath.as_ptr(),
                IMAGE_ICON,
                0,
                0,
                LR_LOADFROMFILE | LR_DEFAULTSIZE,
            ) as usize
        });
        let small = *ICON_SMALL_H.get_or_init(|| unsafe {
            win32::LoadImageW(
                std::ptr::null_mut(),
                wpath.as_ptr(),
                IMAGE_ICON,
                16,
                16,
                LR_LOADFROMFILE,
            ) as usize
        });
        if big != 0 {
            unsafe {
                win32::SendMessageW(hwnd, WM_SETICON, ICON_BIG, big as LPARAM);
                win32::SetClassLongW(hwnd, GCL_HICON, big as isize);
            }
        }
        if small != 0 {
            unsafe {
                win32::SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small as LPARAM);
                win32::SetClassLongW(hwnd, GCL_HICONSM, small as isize);
            }
        }
    }
}

unsafe extern "system" fn hook_create_window_a(
    ex: DWORD,
    cls: LPCSTR,
    name: LPCSTR,
    style: DWORD,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    menu: HMENU,
    inst: HINSTANCE,
    param: LPVOID,
) -> HWND {
    let top = parent.is_null() && (style & WS_CHILD) == 0;
    let game = top && crate::bgwindow::is_game_class(inst, cls.cast(), false);
    let (ex, x, y) = if game {
        crate::bgwindow::adjust_create(ex, x, y, w, h)
    } else if top {
        (crate::bgwindow::other_top_level_ex(ex), x, y)
    } else {
        (ex, x, y)
    };
    let hwnd = unsafe { win32::CreateWindowExA(ex, cls, name, style, x, y, w, h, parent, menu, inst, param) };
    if game {
        crate::bgwindow::note_game_window(hwnd);
    }
    if top {
        unsafe { brand_window(hwnd, style) };
    }
    hwnd
}

unsafe extern "system" fn hook_create_window_w(
    ex: DWORD,
    cls: LPCWSTR,
    name: LPCWSTR,
    style: DWORD,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    menu: HMENU,
    inst: HINSTANCE,
    param: LPVOID,
) -> HWND {
    let top = parent.is_null() && (style & WS_CHILD) == 0;
    let game = top && crate::bgwindow::is_game_class(inst, cls.cast(), true);
    let (ex, x, y) = if game {
        crate::bgwindow::adjust_create(ex, x, y, w, h)
    } else if top {
        (crate::bgwindow::other_top_level_ex(ex), x, y)
    } else {
        (ex, x, y)
    };
    let hwnd = unsafe { win32::CreateWindowExW(ex, cls, name, style, x, y, w, h, parent, menu, inst, param) };
    if game {
        crate::bgwindow::note_game_window(hwnd);
    }
    if top {
        unsafe { brand_window(hwnd, style) };
    }
    hwnd
}

// --- Bink Intro Movie Skip (`binkw32.dll` `_BinkOpen@8`) ---

/// `BinkOpen` flag: `name` is a pointer to the movie in memory.
const BINKFROMMEMORY: u32 = 0x0400_0000;
/// `BinkOpen` flag: `name` is an open file HANDLE (BinkTexture 0x980C90 -> 0x96E7F0 opens this way; fix5 D3).
const BINKFILEHANDLE: u32 = 0x0080_0000;

/// `BinkOpen`'s first argument is a path only when neither the memory nor the file-handle flag is set.
const fn bink_name_is_path(flags: u32) -> bool {
    flags & (BINKFROMMEMORY | BINKFILEHANDLE) == 0
}

/// The stock intro movies the WW2 / BFBC1 eras skip.
fn is_stock_intro(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    ["ea_logo", "dolbydigital", "esrb_rating", "attraction"]
        .iter()
        .any(|k| lower.contains(k))
}

/// The movie path, read under a fault guard (never an unguarded strlen over game memory).
fn bink_path(name: LPCSTR, flags: u32) -> Option<String> {
    if !bink_name_is_path(flags) {
        return None;
    }
    #[cfg(target_arch = "x86")]
    {
        crate::levelfix::seh::read_cstr(name as usize, 1024)
    }
    #[cfg(not(target_arch = "x86"))]
    {
        let _ = name;
        None
    }
}

unsafe extern "system" fn hook_bink_open(name: LPCSTR, flags: u32) -> *mut c_void {
    // Only skip stock BFBC2 intro movies for WW2 (1943) and BFBC1.
    let skip_intro = crate::hooks::STATE
        .lock()
        .ok()
        .and_then(|g| {
            g.as_ref()
                .map(|s| matches!(s.active, opfor_vfs::ModeId::Bf1943 | opfor_vfs::ModeId::Bfbc1))
        })
        .unwrap_or(false);
    // with BINKFROMMEMORY / BINKFILEHANDLE set, `name` is a memory pointer or a HANDLE, NOT a path
    if skip_intro
        && let Some(raw) = bink_path(name, flags)
        && is_stock_intro(&raw)
    {
        crate::log_line(&format!("BinkOpen: skipped stock intro '{raw}'"));
        return std::ptr::null_mut();
    }
    if let Some(&orig) = ORIG_BINK_OPEN.get() {
        unsafe { orig(name, flags) }
    } else {
        std::ptr::null_mut()
    }
}

// --- The host's pad behind `XInputGetState` slot 0 (virtual / PlayStation pads) ---

unsafe extern "system" fn hook_xinput_get_state(user_index: u32, state: *mut crate::controller::XInputState) -> u32 {
    if let Some(&orig) = ORIG_XINPUT_GET_STATE.get() {
        let rc = unsafe { orig(user_index, state) };
        if rc == 0 {
            return 0;
        }
    }
    // No XInput pad on slot 0: the host's pad (the virtual pad or a PlayStation pad, HOST-02) answers for it.
    if user_index == 0
        && !state.is_null()
        && let Some((gp, src)) = crate::pad::read_pad()
        && src != crate::pad::Source::XInput
    {
        let packet = unsafe { (*state).packet_number }.wrapping_add(1);
        unsafe {
            *state = crate::controller::XInputState {
                packet_number: packet,
                gamepad: gp,
            };
        }
        return 0; // ERROR_SUCCESS
    }
    1167 // ERROR_DEVICE_NOT_CONNECTED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bink_name_is_a_path_only_without_the_memory_or_handle_flags() {
        assert!(bink_name_is_path(0));
        assert!(bink_name_is_path(0x0010_0000));
        assert!(!bink_name_is_path(BINKFROMMEMORY));
        // fix5 D3: BinkTexture's open (flags 0x00800000) passes a file HANDLE such as 0x1D3C
        assert!(!bink_name_is_path(0x0080_0000));
        assert!(!bink_name_is_path(0x0080_0000 | 0x0000_0400));
        assert_eq!(bink_path(0x1D3C as LPCSTR, 0x0080_0000), None);
        assert_eq!(bink_path(0x1C08 as LPCSTR, BINKFROMMEMORY), None);
    }

    #[cfg(target_arch = "x86")]
    #[test]
    fn bink_path_reads_a_path_and_survives_a_bad_pointer() {
        let p = b"Movies\\EA_Logo.bik\0";
        assert_eq!(bink_path(p.as_ptr().cast(), 0).as_deref(), Some("Movies\\EA_Logo.bik"));
        assert!(is_stock_intro("Movies\\EA_Logo.bik"));
        assert!(!is_stock_intro("Movies\\loading_wake.bik"));
        // a handle-sized value without the flag is read under the guard: no crash, no name
        assert_eq!(bink_path(0x1D3C as LPCSTR, 0), None);
    }
}
