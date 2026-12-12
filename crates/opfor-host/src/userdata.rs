//! Keeps battlefield-opfor's per-user data apart from the base game's (Project Rome) and from
//! project-opfor-bfbc2's, so all three can be installed and run side by side.
//!
//! A port of OPFOR's `src/dll/userdata.cpp`. Found by tracing (OPFOR, 2026-10-14), all BFBC2Game.exe imports:
//! - **Documents:** one `SHGetSpecialFolderPathA(CSIDL_PERSONAL)` lookup (the game appends `\BFBC2`), then
//!   settings.ini, GameSettings.ini / .bin, input\*.dbx, Screenshots\ and reservedClanTagList.txt. Redirected to
//!   the active era's folder under `[paths] userdata` (default `<Documents>\Battlefield OPFOR`):
//!   `BFBC2` (BFBC2 and Vietnam, one game), `BFBC1` and `BF1943`. project-opfor-bfbc2 uses
//!   `<Documents>\Project OPFOR`, which no era here shares. On an era folder's first use the base game's
//!   settings and key bindings are copied in once (BFBC1 / BF1943: this host's earlier
//!   `Project OPFOR\<era>\BFBC2` folder, when there is one, is that era's own data and is copied instead).
//!   `SHGetFolderPathW` gets the same answer.
//! - **Registry:** `HKLM\SOFTWARE\DICE\ROME\Game` (ClientWindowPosX / Y, read and written) ->
//!   `HKCU\Software\Battlefield OPFOR\BFBC2`.
//! - **Named objects:** a mutex / event / semaphore named `BFBC2...` (the single-instance mutex
//!   `BFBC2-6A8D82A8-...`, `BFBC2Server-...`) gets the `-OPFOR` suffix, so the base game running does not block
//!   this one and vice versa.
//! - **FindWindowA:** logged (as OPFOR does), not changed.
//!
//! `[paths] userdata = shared` keeps the base game's folders, key and object names (trace only).

#![allow(non_snake_case)]

use std::collections::HashSet;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use opfor_vfs::ModeId;

use crate::win32::{self, BOOL, DWORD, HANDLE, HWND, LPCSTR, LPVOID};

/// The redirect's rules (no Windows calls).
pub mod rules {
    use std::path::{Path, PathBuf};

    use opfor_vfs::ModeId;

    pub const ROME_KEY: &str = "SOFTWARE\\DICE\\ROME\\Game";
    #[cfg(test)]
    pub const OPFOR_KEY: &str = "Software\\Battlefield OPFOR\\BFBC2";
    pub const OBJECT_SUFFIX: &str = "-OPFOR";
    /// The default user-data root's name under Documents (project-opfor-bfbc2 has `Project OPFOR`).
    pub const ROOT_NAME: &str = "Battlefield OPFOR";

    /// Where the user data goes: `None` for `shared` (the base game's folders).
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Root {
        Shared,
        /// `<Documents>\Battlefield OPFOR` (resolved at the first lookup)
        Default,
        Path(PathBuf),
    }

    /// `[paths] userdata`: empty = the default, `shared`, or a path (environment variables expanded by
    /// `expand`; a relative path is taken from the install root).
    #[must_use]
    pub fn parse_root(cfg: &str, install_root: &Path, expand: impl Fn(&str) -> String) -> Root {
        let v = cfg.trim();
        if v.is_empty() {
            return Root::Default;
        }
        if v.eq_ignore_ascii_case("shared") {
            return Root::Shared;
        }
        let e = expand(v);
        let p = PathBuf::from(&e);
        let absolute =
            e.as_bytes().get(1) == Some(&b':') || e.starts_with("\\\\") || e.starts_with('\\');
        Root::Path(if absolute { p } else { install_root.join(p) })
    }

    /// The `[paths] userdata` value in effect: the environment override when set, else the ini's.
    #[must_use]
    pub fn userdata_setting(env: Option<&str>, ini: Option<&str>) -> String {
        env.or(ini).unwrap_or_default().to_string()
    }

    /// `%NAME%` expansion (unknown names stay as written, as `ExpandEnvironmentStrings` leaves them).
    #[must_use]
    pub fn expand_env(s: &str, get: impl Fn(&str) -> Option<String>) -> String {
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find('%') {
            out.push_str(&rest[..i]);
            let after = &rest[i + 1..];
            match after.find('%') {
                Some(j) if j > 0 => {
                    let name = &after[..j];
                    match get(name) {
                        Some(v) => out.push_str(&v),
                        None => {
                            out.push('%');
                            out.push_str(name);
                            out.push('%');
                        }
                    }
                    rest = &after[j + 1..];
                }
                _ => {
                    out.push('%');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    /// The era's folder under the root (the game appends `\BFBC2` to it). Vietnam is BFBC2's game mod and
    /// shares BFBC2's folder, as in the base game.
    #[must_use]
    pub const fn era_folder(mode: ModeId) -> &'static str {
        match mode {
            ModeId::Bfbc2 | ModeId::Vietnam => "BFBC2",
            ModeId::Bfbc1 => "BFBC1",
            ModeId::Bf1943 => "BF1943",
        }
    }

    /// This host's earlier folder for an era (`<Documents>\Project OPFOR\<era>`), whose data is the era's own:
    /// BFBC1 and BF1943 only. Its BFBC2 era shared project-opfor-bfbc2's folder, which stays that project's.
    #[must_use]
    pub fn legacy_era_dir(documents: &Path, mode: ModeId) -> Option<PathBuf> {
        match mode {
            ModeId::Bfbc1 | ModeId::Bf1943 => {
                Some(documents.join("Project OPFOR").join(era_folder(mode)))
            }
            _ => None,
        }
    }

    /// The name a game object gets: `BFBC2...` names get the suffix; others (and unnamed) are unchanged.
    #[must_use]
    pub fn object_name(name: &str) -> Option<String> {
        name.starts_with("BFBC2")
            .then(|| format!("{name}{OBJECT_SUFFIX}"))
    }

    /// The base game's registry key (HKLM only, any case).
    #[must_use]
    pub fn is_rome_key(hklm: bool, sub: &str) -> bool {
        hklm && sub.eq_ignore_ascii_case(ROME_KEY)
    }

    /// The settings files copied on first use (key bindings: the `input` folder).
    pub const FIRST_USE_FILES: [&str; 3] = ["settings.ini", "GameSettings.ini", "GameSettings.bin"];

    /// Copy the settings and key bindings from `from` (a `...\BFBC2` folder) into `to`, never overwriting.
    /// Returns the number of files copied.
    pub fn copy_settings(from: &Path, to: &Path) -> usize {
        let _ = std::fs::create_dir_all(to);
        let mut n = 0;
        for f in FIRST_USE_FILES {
            let (a, b) = (from.join(f), to.join(f));
            if a.is_file() && !b.exists() && std::fs::copy(&a, &b).is_ok() {
                n += 1;
            }
        }
        n + copy_tree(&from.join("input"), &to.join("input"))
    }

    fn copy_tree(from: &Path, to: &Path) -> usize {
        let Ok(rd) = std::fs::read_dir(from) else {
            return 0;
        };
        let _ = std::fs::create_dir_all(to);
        let mut n = 0;
        for e in rd.flatten() {
            let (a, b) = (e.path(), to.join(e.file_name()));
            if a.is_dir() {
                n += copy_tree(&a, &b);
            } else if !b.exists() && std::fs::copy(&a, &b).is_ok() {
                n += 1;
            }
        }
        n
    }

    /// Prepare an era's folder: on its first use (no `<era>\BFBC2` yet) copy the settings and bindings from the
    /// era's earlier folder when there is one, else from the base game's; then make sure a settings.ini exists so
    /// Frostbite never falls back to 800x600. Returns (first use, files copied, the source copied from).
    pub fn prepare_era_dir(
        era_dir: &Path,
        base_bfbc2: &Path,
        legacy: Option<&Path>,
        default_settings: &str,
    ) -> (bool, usize, Option<PathBuf>) {
        let ours = era_dir.join("BFBC2");
        let fresh = !ours.exists();
        let _ = std::fs::create_dir_all(&ours);
        let mut copied = 0;
        let mut source = None;
        if fresh {
            let legacy_bfbc2 = legacy.map(|l| l.join("BFBC2")).filter(|l| l.is_dir());
            let from = legacy_bfbc2.unwrap_or_else(|| base_bfbc2.to_path_buf());
            if from.is_dir() {
                copied = copy_settings(&from, &ours);
                source = Some(from);
            }
        }
        let ini = ours.join("settings.ini");
        if !ini.is_file() {
            let _ = std::fs::write(&ini, default_settings);
        }
        (fresh, copied, source)
    }
}

const CSIDL_PERSONAL: i32 = 0x0005;
const HKEY_LOCAL_MACHINE: usize = 0x8000_0002;
const HKEY_CURRENT_USER: usize = 0x8000_0001;
const CP_ACP: u32 = 0;
const ERROR_ALREADY_EXISTS: DWORD = 183;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLastError() -> DWORD;
    fn SetLastError(code: DWORD);
    fn WideCharToMultiByte(
        cp: u32,
        flags: DWORD,
        wide: *const u16,
        wlen: i32,
        out: *mut u8,
        olen: i32,
        default_char: LPCSTR,
        used_default: *mut BOOL,
    ) -> i32;
    fn CreateMutexA(sa: LPVOID, own: BOOL, name: LPCSTR) -> HANDLE;
    fn CreateEventA(sa: LPVOID, manual: BOOL, init: BOOL, name: LPCSTR) -> HANDLE;
    fn CreateSemaphoreA(sa: LPVOID, init: i32, max: i32, name: LPCSTR) -> HANDLE;
    fn OpenSemaphoreA(access: DWORD, inherit: BOOL, name: LPCSTR) -> HANDLE;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetFolderPathW(hwnd: HWND, csidl: i32, token: HANDLE, flags: DWORD, out: *mut u16) -> i32;
    fn SHGetSpecialFolderPathA(hwnd: HWND, path: *mut u8, csidl: i32, create: BOOL) -> BOOL;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExA(key: usize, sub: LPCSTR, opts: DWORD, sam: DWORD, out: *mut usize) -> i32;
    fn RegCreateKeyExA(
        key: usize,
        sub: LPCSTR,
        res: DWORD,
        cls: *mut u8,
        opts: DWORD,
        sam: DWORD,
        sa: LPVOID,
        out: *mut usize,
        disp: *mut DWORD,
    ) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowA(cls: LPCSTR, title: LPCSTR) -> HWND;
}

/// The environment variable that overrides `[paths] userdata`.
pub const USERDATA_ENV: &str = "OPFOR_USERDATA";
static ROOT: OnceLock<rules::Root> = OnceLock::new();
static INSTALL_ROOT: OnceLock<std::path::PathBuf> = OnceLock::new();
static DEFAULT_SETTINGS: OnceLock<String> = OnceLock::new();
static PREPARED: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
static REDIRECT: AtomicBool = AtomicBool::new(false);
static SEEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// Log each distinct line once (at most 400), as OPFOR's LogOnce.
fn log_once(msg: String) {
    if let Ok(mut g) = SEEN.lock() {
        let set = g.get_or_insert_with(HashSet::new);
        if set.len() >= 400 || !set.insert(msg.clone()) {
            return;
        }
    }
    crate::log_line(&format!("userdata: {msg}"));
}

/// Read `[paths] userdata` and the default settings; called before the import table is resolved.
pub fn init(install_root: &Path, opfor_ini: &str, default_settings: String) {
    // `OPFOR_USERDATA` (HOST-02, live test rounds): overrides `[paths] userdata` without editing opfor.ini
    let env = std::env::var(USERDATA_ENV)
        .ok()
        .filter(|v| !v.trim().is_empty());
    let cfg = rules::userdata_setting(
        env.as_deref(),
        crate::ini::get(opfor_ini, "paths", "userdata").as_deref(),
    );
    let _ = INSTALL_ROOT.set(install_root.to_path_buf());
    let root = rules::parse_root(&cfg, install_root, |s| {
        rules::expand_env(s, |n| std::env::var(n).ok())
    });
    REDIRECT.store(root != rules::Root::Shared, Ordering::Release);
    crate::log_line(&format!(
        "userdata: {}",
        match &root {
            rules::Root::Shared =>
                "shared with the base game ([paths] userdata = shared) - trace only".to_string(),
            rules::Root::Default => format!("separated: <Documents>\\{}\\<era>", rules::ROOT_NAME),
            rules::Root::Path(p) => format!("separated: {}\\<era>", p.display()),
        }
    ));
    let _ = ROOT.set(root);
    let _ = DEFAULT_SETTINGS.set(default_settings);
}

/// The user's real Documents folder (the shell's wide lookup, never redirected).
fn real_documents() -> Option<PathBuf> {
    let mut buf = [0u16; 260];
    let hr = unsafe {
        SHGetFolderPathW(
            std::ptr::null_mut(),
            CSIDL_PERSONAL,
            std::ptr::null_mut(),
            0,
            buf.as_mut_ptr(),
        )
    };
    let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
    (hr == 0 && len > 0).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

fn active_mode() -> ModeId {
    crate::hooks::STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2)
}

/// The active era's Documents replacement (prepared on its first use); `None` keeps the real folder.
pub fn active_documents() -> Option<PathBuf> {
    if !REDIRECT.load(Ordering::Acquire) {
        return None;
    }
    let mode = active_mode();
    let docs = real_documents();
    let root = match ROOT.get()? {
        rules::Root::Shared => return None,
        rules::Root::Default => docs.clone()?.join(rules::ROOT_NAME),
        rules::Root::Path(p) => p.clone(),
    };
    let folder = rules::era_folder(mode);
    let era_dir = root.join(folder);
    let first = PREPARED
        .lock()
        .map(|mut g| g.get_or_insert_with(HashSet::new).insert(folder))
        .unwrap_or(false);
    if first {
        let base = docs.as_deref().map(|d| d.join("BFBC2")).unwrap_or_default();
        let legacy = docs.as_deref().and_then(|d| rules::legacy_era_dir(d, mode));
        let defaults = DEFAULT_SETTINGS.get().map(String::as_str).unwrap_or("");
        let (fresh, n, src) = rules::prepare_era_dir(&era_dir, &base, legacy.as_deref(), defaults);
        crate::log_line(&format!(
            "userdata: Documents ({mode:?}) -> {}{}",
            era_dir.display(),
            if fresh {
                format!(
                    " (first use: copied {n} settings / key-binding files from {})",
                    src.map_or_else(
                        || "nowhere (none found)".into(),
                        |p| p.display().to_string()
                    )
                )
            } else {
                String::new()
            }
        ));
        // HOST-02: the era's console pad layout, after the player's own files are in place.
        crate::pad::install_bindings(
            &era_dir.join("BFBC2").join("input"),
            folder,
            INSTALL_ROOT.get().map(PathBuf::as_path),
        );
    }
    Some(era_dir)
}

/// A path as the ANSI code page, refused when a character would be lost (the game's A calls get it).
fn to_ansi(p: &Path) -> Option<Vec<u8>> {
    let wide = win32::to_wide_nul(&p.to_string_lossy());
    let mut out = vec![0u8; 520];
    let mut lossy: BOOL = 0;
    let n = unsafe {
        WideCharToMultiByte(
            CP_ACP,
            0,
            wide.as_ptr(),
            -1,
            out.as_mut_ptr(),
            out.len() as i32,
            std::ptr::null(),
            &mut lossy,
        )
    };
    if n <= 0 || lossy != 0 || n as usize > 260 {
        return None;
    }
    out.truncate(n as usize); // with the terminator
    Some(out)
}

/// Import overrides (by name; the exe imports these by name).
pub fn resolve_override(dll: &str, name: &str) -> Option<*const c_void> {
    let p = match (dll.to_ascii_lowercase().as_str(), name) {
        ("shell32.dll", "SHGetSpecialFolderPathA") => {
            hook_sh_get_special_folder_path_a as *const ()
        }
        ("shell32.dll", "SHGetFolderPathW") => hook_sh_get_folder_path_w as *const (),
        ("advapi32.dll", "RegOpenKeyExA") => hook_reg_open_key_ex_a as *const (),
        ("advapi32.dll", "RegCreateKeyExA") => hook_reg_create_key_ex_a as *const (),
        ("kernel32.dll", "CreateMutexA") => hook_create_mutex_a as *const (),
        ("kernel32.dll", "CreateEventA") => hook_create_event_a as *const (),
        ("kernel32.dll", "CreateSemaphoreA") => hook_create_semaphore_a as *const (),
        ("kernel32.dll", "OpenSemaphoreA") => hook_open_semaphore_a as *const (),
        ("user32.dll", "FindWindowA") => hook_find_window_a as *const (),
        _ => return None,
    };
    Some(p.cast())
}

unsafe extern "system" fn hook_sh_get_special_folder_path_a(
    hwnd: HWND,
    path: *mut u8,
    csidl: i32,
    create: BOOL,
) -> BOOL {
    if (csidl & 0xFF) == CSIDL_PERSONAL
        && !path.is_null()
        && let Some(dir) = active_documents()
    {
        if let Some(a) = to_ansi(&dir) {
            unsafe { std::ptr::copy_nonoverlapping(a.as_ptr(), path, a.len()) };
            log_once(format!(
                "SHGetSpecialFolderPathA(csidl 0x{csidl:X}) -> {}",
                dir.display()
            ));
            return 1;
        }
        log_once(format!(
            "'{}' is not representable in the ANSI code page - Documents stays shared",
            dir.display()
        ));
    }
    let ok = unsafe { SHGetSpecialFolderPathA(hwnd, path, csidl, create) };
    log_once(format!(
        "SHGetSpecialFolderPathA(csidl 0x{csidl:X}, create {create}) -> {}",
        if ok != 0 {
            unsafe { win32::from_ansi_ptr(path) }.unwrap_or_default()
        } else {
            "(failed)".into()
        }
    ));
    ok
}

unsafe extern "system" fn hook_sh_get_folder_path_w(
    hwnd: HWND,
    csidl: i32,
    token: HANDLE,
    flags: DWORD,
    path: *mut u16,
) -> i32 {
    if (csidl & 0xFF) == CSIDL_PERSONAL
        && !path.is_null()
        && let Some(dir) = active_documents()
    {
        let w = win32::to_wide_nul(&dir.to_string_lossy());
        if w.len() <= 260 {
            unsafe { std::ptr::copy_nonoverlapping(w.as_ptr(), path, w.len()) };
            log_once(format!(
                "SHGetFolderPathW(csidl 0x{csidl:X}) -> {}",
                dir.display()
            ));
            return 0;
        }
    }
    unsafe { SHGetFolderPathW(hwnd, csidl, token, flags, path) }
}

/// The key to open instead: HKLM's Rome key -> HKCU's.
fn redirect_key(key: usize, sub: LPCSTR) -> Option<(usize, &'static [u8])> {
    if !REDIRECT.load(Ordering::Acquire) {
        return None;
    }
    let s = unsafe { win32::from_ansi_ptr(sub) }?;
    rules::is_rome_key(key == HKEY_LOCAL_MACHINE, &s).then_some((HKEY_CURRENT_USER, OPFOR_KEY_C))
}

/// [`rules::OPFOR_KEY`] NUL-terminated, for the A calls.
const OPFOR_KEY_C: &[u8] = b"Software\\Battlefield OPFOR\\BFBC2\0";

unsafe extern "system" fn hook_reg_open_key_ex_a(
    key: usize,
    sub: LPCSTR,
    opts: DWORD,
    sam: DWORD,
    out: *mut usize,
) -> i32 {
    let (k, s) = redirect_key(key, sub).map_or((key, sub), |(k, s)| (k, s.as_ptr()));
    let r = unsafe { RegOpenKeyExA(k, s, opts, sam, out) };
    log_once(format!(
        "RegOpenKeyExA {}\\{} access 0x{sam:X} -> {r}",
        root_name(k),
        unsafe { win32::from_ansi_ptr(s) }.unwrap_or_default()
    ));
    r
}

unsafe extern "system" fn hook_reg_create_key_ex_a(
    key: usize,
    sub: LPCSTR,
    res: DWORD,
    cls: *mut u8,
    opts: DWORD,
    sam: DWORD,
    sa: LPVOID,
    out: *mut usize,
    disp: *mut DWORD,
) -> i32 {
    let (k, s) = redirect_key(key, sub).map_or((key, sub), |(k, s)| (k, s.as_ptr()));
    let r = unsafe { RegCreateKeyExA(k, s, res, cls, opts, sam, sa, out, disp) };
    log_once(format!(
        "RegCreateKeyExA {}\\{} -> {r}",
        root_name(k),
        unsafe { win32::from_ansi_ptr(s) }.unwrap_or_default()
    ));
    r
}

const fn root_name(k: usize) -> &'static str {
    match k {
        HKEY_LOCAL_MACHINE => "HKLM",
        HKEY_CURRENT_USER => "HKCU",
        0x8000_0000 => "HKCR",
        0x8000_0003 => "HKU",
        _ => "(opened key)",
    }
}

/// The object name to use (NUL-terminated) when it gets the suffix.
fn object_name(name: LPCSTR) -> Option<Vec<u8>> {
    if !REDIRECT.load(Ordering::Acquire) {
        return None;
    }
    let n = unsafe { win32::from_ansi_ptr(name) }?;
    rules::object_name(&n).map(|s| {
        s.into_bytes()
            .into_iter()
            .chain(std::iter::once(0))
            .collect()
    })
}

fn log_object(what: &str, name: LPCSTR, err: DWORD) {
    if let Some(n) = unsafe { win32::from_ansi_ptr(name) } {
        log_once(format!(
            "{what} '{n}' -> {}",
            if err == ERROR_ALREADY_EXISTS {
                "ALREADY EXISTS"
            } else {
                "new"
            }
        ));
    }
}

unsafe extern "system" fn hook_create_mutex_a(sa: LPVOID, own: BOOL, name: LPCSTR) -> HANDLE {
    let renamed = object_name(name);
    let n = renamed.as_ref().map_or(name, |v| v.as_ptr());
    let h = unsafe { CreateMutexA(sa, own, n) };
    let err = unsafe { GetLastError() };
    log_object("CreateMutexA", n, err);
    unsafe { SetLastError(err) };
    h
}

unsafe extern "system" fn hook_create_event_a(
    sa: LPVOID,
    manual: BOOL,
    init: BOOL,
    name: LPCSTR,
) -> HANDLE {
    let renamed = object_name(name);
    let n = renamed.as_ref().map_or(name, |v| v.as_ptr());
    let h = unsafe { CreateEventA(sa, manual, init, n) };
    let err = unsafe { GetLastError() };
    log_object("CreateEventA", n, err);
    unsafe { SetLastError(err) };
    h
}

unsafe extern "system" fn hook_create_semaphore_a(
    sa: LPVOID,
    init: i32,
    max: i32,
    name: LPCSTR,
) -> HANDLE {
    let renamed = object_name(name);
    let n = renamed.as_ref().map_or(name, |v| v.as_ptr());
    let h = unsafe { CreateSemaphoreA(sa, init, max, n) };
    let err = unsafe { GetLastError() };
    log_object("CreateSemaphoreA", n, err);
    unsafe { SetLastError(err) };
    h
}

unsafe extern "system" fn hook_open_semaphore_a(
    access: DWORD,
    inherit: BOOL,
    name: LPCSTR,
) -> HANDLE {
    let renamed = object_name(name);
    let n = renamed.as_ref().map_or(name, |v| v.as_ptr());
    let h = unsafe { OpenSemaphoreA(access, inherit, n) };
    let err = unsafe { GetLastError() };
    log_once(format!(
        "OpenSemaphoreA '{}' -> {}",
        unsafe { win32::from_ansi_ptr(n) }.unwrap_or_default(),
        if h.is_null() { "none" } else { "found" }
    ));
    unsafe { SetLastError(err) };
    h
}

unsafe extern "system" fn hook_find_window_a(cls: LPCSTR, title: LPCSTR) -> HWND {
    let w = unsafe { FindWindowA(cls, title) };
    let c = if (cls as usize) < 0x1_0000 {
        String::new()
    } else {
        unsafe { win32::from_ansi_ptr(cls) }.unwrap_or_default()
    };
    log_once(format!(
        "FindWindowA class '{c}' title '{}' -> {}",
        unsafe { win32::from_ansi_ptr(title) }.unwrap_or_default(),
        if w.is_null() { "none" } else { "FOUND" }
    ));
    w
}

#[cfg(test)]
mod tests {
    use super::rules::*;
    use opfor_vfs::ModeId;
    use std::path::{Path, PathBuf};

    #[test]
    fn root_setting() {
        let inst = Path::new(r"C:\Games\bfo");
        let none = |s: &str| s.to_string();
        assert_eq!(parse_root("", inst, none), Root::Default);
        assert_eq!(parse_root("  Shared ", inst, none), Root::Shared);
        assert_eq!(
            parse_root(r"D:\Saves", inst, none),
            Root::Path(PathBuf::from(r"D:\Saves"))
        );
        assert_eq!(
            parse_root("user\\docs", inst, none),
            Root::Path(inst.join("user\\docs"))
        );
        let env = |n: &str| (n == "USERPROFILE").then(|| r"C:\Users\x".to_string());
        assert_eq!(expand_env(r"%USERPROFILE%\Saves", env), r"C:\Users\x\Saves");
        assert_eq!(expand_env(r"%NOPE%\a%", env), r"%NOPE%\a%");
        assert_eq!(expand_env("100%", env), "100%");
    }

    #[test]
    fn eras_keep_their_own_folders_apart_from_project_opfor() {
        assert_eq!(era_folder(ModeId::Bfbc2), "BFBC2");
        assert_eq!(era_folder(ModeId::Vietnam), "BFBC2");
        assert_eq!(era_folder(ModeId::Bfbc1), "BFBC1");
        assert_eq!(era_folder(ModeId::Bf1943), "BF1943");
        assert_ne!(ROOT_NAME, "Project OPFOR", "project-opfor-bfbc2's root");
        let docs = Path::new(r"C:\Docs");
        assert_eq!(
            legacy_era_dir(docs, ModeId::Bfbc2),
            None,
            "project-opfor-bfbc2's folder is never taken over"
        );
        assert_eq!(
            legacy_era_dir(docs, ModeId::Bfbc1),
            Some(docs.join("Project OPFOR").join("BFBC1"))
        );
    }

    #[test]
    fn objects_and_registry() {
        assert_eq!(
            object_name("BFBC2-6A8D82A8-1234").as_deref(),
            Some("BFBC2-6A8D82A8-1234-OPFOR")
        );
        assert_eq!(
            object_name("BFBC2Server-x").as_deref(),
            Some("BFBC2Server-x-OPFOR")
        );
        assert_eq!(object_name("Local\\SomethingElse"), None);
        assert!(is_rome_key(true, "software\\dice\\rome\\game"));
        assert!(
            !is_rome_key(false, ROME_KEY),
            "HKCU's is not the base game's machine key"
        );
        assert!(
            !is_rome_key(true, "SOFTWARE\\EA Games\\Battlefield Bad Company 2"),
            "Locale stays shared"
        );
        assert_eq!(
            &super::OPFOR_KEY_C[..super::OPFOR_KEY_C.len() - 1],
            OPFOR_KEY.as_bytes()
        );
        assert_ne!(
            OPFOR_KEY, "Software\\Project OPFOR\\BFBC2",
            "project-opfor-bfbc2's key"
        );
    }

    #[test]
    fn first_use_copies_settings_once() {
        let t = std::env::temp_dir().join(format!("bfo-userdata-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let base = t.join("Docs").join("BFBC2");
        std::fs::create_dir_all(base.join("input").join("pad")).unwrap();
        std::fs::write(
            base.join("settings.ini"),
            "[WindowSettings]\r\nWidth=2560\r\n",
        )
        .unwrap();
        std::fs::write(base.join("GameSettings.bin"), [1u8, 2, 3]).unwrap();
        std::fs::write(base.join("input").join("pad").join("bind.dbx"), "x").unwrap();
        std::fs::create_dir_all(base.join("Screenshots")).unwrap();
        std::fs::write(base.join("Screenshots").join("s.png"), "p").unwrap();
        let era = t.join("Battlefield OPFOR").join("BFBC2");
        let (fresh, n, src) = prepare_era_dir(&era, &base, None, "DEFAULT");
        assert!(fresh);
        assert_eq!(n, 3);
        assert_eq!(src.as_deref(), Some(base.as_path()));
        assert!(
            std::fs::read_to_string(era.join("BFBC2").join("settings.ini"))
                .unwrap()
                .contains("2560")
        );
        assert!(
            era.join("BFBC2")
                .join("input")
                .join("pad")
                .join("bind.dbx")
                .is_file()
        );
        assert!(
            !era.join("BFBC2").join("Screenshots").exists(),
            "not screenshots"
        );
        // second use: nothing copied, the player's own changes kept
        std::fs::write(era.join("BFBC2").join("settings.ini"), "MINE").unwrap();
        let (fresh, n, _) = prepare_era_dir(&era, &base, None, "DEFAULT");
        assert!(!fresh && n == 0);
        assert_eq!(
            std::fs::read_to_string(era.join("BFBC2").join("settings.ini")).unwrap(),
            "MINE"
        );
        // no base game data: the default settings.ini
        let era2 = t.join("Battlefield OPFOR").join("BF1943");
        let legacy = t.join("Docs").join("Project OPFOR").join("BF1943");
        std::fs::create_dir_all(legacy.join("BFBC2")).unwrap();
        std::fs::write(legacy.join("BFBC2").join("GameSettings.bin"), [9u8]).unwrap();
        let (fresh, n, src) = prepare_era_dir(&era2, &t.join("nowhere"), Some(&legacy), "DEFAULT");
        assert!(fresh && n == 1, "the era's earlier folder is preferred");
        assert_eq!(src, Some(legacy.join("BFBC2")));
        assert_eq!(
            std::fs::read_to_string(era2.join("BFBC2").join("settings.ini")).unwrap(),
            "DEFAULT"
        );
        let _ = std::fs::remove_dir_all(&t);
    }
}
