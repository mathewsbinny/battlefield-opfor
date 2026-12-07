//! The host's side of `opfor_bots.dll` (round HOST-11): loads the DLL from beside `OPFOREngine.exe`, hands it the
//! host's services and keeps its [`BotsApi`].
//!
//! The bot code (Nemesis, causeway, the bot bridge, the `[dev]` AI runtime hooks) left the host's image so the
//! image ends well below `0x00400000`, where `BFBC2Game.exe` is mapped. The DLL loads above the game's image
//! (preferred base `0x10000000`) in this process; its detours run on the game's threads as before.
//!
//! A missing DLL, a DLL loaded at or below the game's image end, a missing export or another ABI version is one
//! `ERROR: bots off: ...` line in the host log; the host carries on without bots (every call here is then a
//! no-op, and `install` installs no hooks). It never crashes on it.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use opfor_bots_abi::{
    BotsApi, DLL_NAME, GAME_IMAGE_END, HostServices, INIT_EXPORT, InitFn, SehBody, SehFilter,
    header_matches, table_size,
};
use opfor_vfs::ModeId;

static API: OnceLock<BotsApi> = OnceLock::new();

static SERVICES: HostServices = HostServices {
    abi_version: opfor_bots_abi::ABI_VERSION,
    size: table_size::<HostServices>(),
    log_line: svc_log_line,
    install_detour: svc_install_detour,
    seh_call: svc_seh_call,
    active_kit_count: svc_active_kit_count,
    active_mode: svc_active_mode,
    last_start_type: svc_last_start_type,
    active_documents: svc_active_documents,
    request_lcvp_release: svc_request_lcvp_release,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *const c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

/// `LOAD_WITH_ALTERED_SEARCH_PATH`: the DLL's own imports resolve from its folder first.
const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x8;

/// Where the host looks for the DLL: beside `OPFOREngine.exe`.
#[must_use]
pub fn dll_path() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    exe.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(DLL_NAME)
}

/// Load the DLL and connect it: a log line either way. Call once, before anything calls into the bots.
pub fn load() {
    match connect(&dll_path()) {
        Ok(line) => crate::log_line(&line),
        Err(e) => crate::log_line_sync(&format!("ERROR: bots off: {e}")),
    }
}

fn connect(path: &Path) -> Result<String, String> {
    if API.get().is_some() {
        return Err("opfor_bots.dll is already connected".into());
    }
    let (api, line) = open(path)?;
    let _ = API.set(api);
    Ok(line)
}

/// Load the DLL, check where it landed, hand it the host's services and check its API: the API and a log line.
fn open(path: &Path) -> Result<(BotsApi, String), String> {
    if !path.is_file() {
        return Err(format!(
            "{} is missing (it ships beside OPFOREngine.exe; redeploy the engine)",
            path.display()
        ));
    }
    let wide = to_wide(path);
    let module = unsafe {
        LoadLibraryExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            LOAD_WITH_ALTERED_SEARCH_PATH,
        )
    };
    if module.is_null() {
        return Err(format!(
            "{} could not be loaded (error {})",
            path.display(),
            std::io::Error::last_os_error()
        ));
    }
    let base = module as usize;
    let size = image_size(base);
    let refuse = |why: String| {
        unsafe { FreeLibrary(module) };
        Err(why)
    };
    if base <= GAME_IMAGE_END {
        return refuse(format!(
            "{DLL_NAME} loaded at 0x{base:08X}, at or below the game's image end 0x{GAME_IMAGE_END:08X}"
        ));
    }
    let init = unsafe { GetProcAddress(module, INIT_EXPORT.as_ptr()) };
    if init.is_null() {
        return refuse(format!(
            "{DLL_NAME} has no opfor_bots_init export (not this build's DLL)"
        ));
    }
    let init: InitFn = unsafe { std::mem::transmute::<*const c_void, InitFn>(init) };
    let api = unsafe { init(&raw const SERVICES) };
    if api.is_null() {
        return refuse(format!(
            "{DLL_NAME} refused the host's services (ABI {} / {} bytes): the DLL and OPFOREngine.exe are from different builds",
            opfor_bots_abi::ABI_VERSION,
            table_size::<HostServices>()
        ));
    }
    let (version, api_size) = unsafe { ((*api).abi_version, (*api).size) };
    if !header_matches::<BotsApi>(version, api_size) {
        return refuse(format!(
            "{DLL_NAME} has bot ABI {version} / {api_size} bytes, the host {} / {}: the DLL and OPFOREngine.exe are from different builds",
            opfor_bots_abi::ABI_VERSION,
            table_size::<BotsApi>()
        ));
    }
    Ok((
        unsafe { *api },
        format!(
            "bots: {DLL_NAME} at 0x{base:08X}..0x{:08X} (0x{size:X} bytes), ABI {version}",
            base + size
        ),
    ))
}

/// SizeOfImage of a loaded module.
fn image_size(base: usize) -> usize {
    let rd = |a: usize| unsafe { std::ptr::read_unaligned(a as *const u32) } as usize;
    rd(base + rd(base + 0x3C) + 0x50)
}

fn to_wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

// --- the bot API (no-ops while the DLL is off) ----------------------------------------------------------------

/// The `[dev]` AI runtime hooks and the Nemesis bridge: the number of hooks installed (0 while the DLL is off).
///
/// # Safety
/// Installs detours into the mapped game; as `ai_runtime::install` did.
pub unsafe fn install(opfor_root: &Path) -> usize {
    let Some(api) = API.get() else { return 0 };
    let wide: Vec<u16> = {
        use std::os::windows::ffi::OsStrExt;
        opfor_root.as_os_str().encode_wide().collect()
    };
    unsafe { (api.install)(wide.as_ptr(), wide.len()) }
}

pub fn dump_unit_counters(reason: &str) {
    if let Some(api) = API.get() {
        unsafe { (api.dump_unit_counters)(reason.as_ptr(), reason.len()) };
    }
}

pub fn observe_local_human_player(player: usize) {
    if let Some(api) = API.get() {
        unsafe { (api.observe_local_human_player)(player) };
    }
}

pub fn record_team_kit(team: i32, kit: i32, ptr: usize) {
    if let Some(api) = API.get() {
        unsafe { (api.record_team_kit)(team, kit, ptr) };
    }
}

pub fn set_active_era_mode(mode: ModeId) {
    if let Some(api) = API.get() {
        unsafe { (api.set_active_era_mode)(mode as u32) };
    }
}

pub fn on_mp_round_finalize() {
    if let Some(api) = API.get() {
        unsafe { (api.on_mp_round_finalize)() };
    }
}

// --- the host's services ------------------------------------------------------------------------------------

unsafe extern "C" fn svc_log_line(msg: *const u8, len: usize) {
    if msg.is_null() {
        return;
    }
    let bytes = unsafe { std::slice::from_raw_parts(msg, len) };
    crate::log_line(&String::from_utf8_lossy(bytes));
}

unsafe extern "C" fn svc_install_detour(
    target: usize,
    prologue: *const u8,
    prologue_len: usize,
    detour: *const c_void,
) -> *const c_void {
    if prologue.is_null() {
        return std::ptr::null();
    }
    let prologue = unsafe { std::slice::from_raw_parts(prologue, prologue_len) };
    unsafe { crate::hooks::install_detour(target, prologue, detour) }.unwrap_or(std::ptr::null())
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn svc_seh_call(
    body: SehBody,
    ctx: *mut c_void,
    filter: Option<SehFilter>,
    filter_ctx: *mut c_void,
) -> u64 {
    match crate::levelfix::seh::call(|| unsafe { body(ctx) }, filter.map(|f| (f, filter_ctx))) {
        Ok(v) => v as u32 as u64,
        Err(()) => 1 << 32,
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn svc_seh_call(
    body: SehBody,
    ctx: *mut c_void,
    _filter: Option<SehFilter>,
    _filter_ctx: *mut c_void,
) -> u64 {
    (unsafe { body(ctx) }) as u32 as u64
}

unsafe extern "C" fn svc_active_kit_count() -> u32 {
    crate::hooks::STATE
        .try_lock()
        .ok()
        .and_then(|g| {
            g.as_ref()
                .map(|st| u32::from(st.table.spec(st.active).kit_count))
        })
        .unwrap_or(0)
}

unsafe extern "C" fn svc_active_mode() -> u32 {
    crate::hooks::STATE
        .try_lock()
        .ok()
        .and_then(|g| g.as_ref().map(|st| st.active as u32))
        .unwrap_or(u32::MAX)
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn svc_last_start_type(_out: *mut i32) -> bool {
    false
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn svc_last_start_type(out: *mut i32) -> bool {
    match crate::start_queue::last_start_type() {
        Some(t) if !out.is_null() => {
            unsafe { *out = t };
            true
        }
        _ => false,
    }
}

unsafe extern "C" fn svc_active_documents(buf: *mut u16, cap: usize) -> usize {
    use std::os::windows::ffi::OsStrExt;
    let Some(p) = crate::userdata::active_documents() else {
        return 0;
    };
    let w: Vec<u16> = p.as_os_str().encode_wide().collect();
    if w.len() <= cap && !buf.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(w.as_ptr(), buf, w.len()) };
    }
    w.len()
}

/// Round BOT-15: a bot driver's throttle in a landing craft (`eras::bf1943::request_boat_release`).
unsafe extern "C" fn svc_request_lcvp_release(pos: *const f32) -> bool {
    if pos.is_null() {
        return false;
    }
    let p = unsafe { [*pos, *pos.add(1), *pos.add(2)] };
    crate::bf1943::request_boat_release(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_dll_is_an_error_not_a_crash() {
        let p = std::env::temp_dir()
            .join("opfor-host-no-such-dir")
            .join(DLL_NAME);
        let e = connect(&p).unwrap_err();
        assert!(e.contains("is missing"), "{e}");
        // the API stays off: every call is a no-op
        assert_eq!(unsafe { install(Path::new(".")) }, 0);
        dump_unit_counters("test");
        observe_local_human_player(0);
        record_team_kit(1, 0, 0);
        set_active_era_mode(ModeId::Bfbc2);
        on_mp_round_finalize();
    }

    #[test]
    fn a_file_that_is_not_a_dll_is_refused() {
        let dir = std::env::temp_dir().join(format!("opfor-host-bots-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(DLL_NAME);
        std::fs::write(&p, b"not a PE image").unwrap();
        let e = connect(&p).unwrap_err();
        assert!(e.contains("could not be loaded"), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The workspace's own build of the DLL (target/<triple>/<profile>/opfor_bots.dll, when `-p opfor-bots` was built
    /// alongside): it loads above the game's image and accepts this host's services. Nothing is installed (the API
    /// stays unset here). Skipped when the DLL wasn't built.
    #[test]
    fn the_built_dll_loads_above_the_game_and_accepts_the_host() {
        let Some(path) = std::env::current_exe()
            .ok()
            .and_then(|t| t.parent()?.parent().map(|d| d.join(DLL_NAME)))
            .filter(|p| p.is_file())
        else {
            return;
        };
        let (api, line) = open(&path).unwrap();
        assert!(
            header_matches::<BotsApi>(api.abi_version, api.size),
            "{line}"
        );
        assert!(line.starts_with("bots: opfor_bots.dll at 0x"), "{line}");
        #[cfg(target_arch = "x86")]
        assert!(
            line.contains(&format!("at 0x{:08X}", opfor_bots_abi::DLL_BASE)),
            "{line}"
        );
    }

    #[test]
    fn the_services_table_matches_this_build() {
        assert!(header_matches::<HostServices>(
            SERVICES.abi_version,
            SERVICES.size
        ));
        // a null out-pointer is never written
        assert!(!unsafe { svc_last_start_type(std::ptr::null_mut()) });
    }
}
