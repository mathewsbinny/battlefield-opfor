//! Diagnostic gameplay probes (`kill_probe`, `capture_probe`) and live APT display-tree
//! reader (`menutree`) for `opfor-host`.
//!
//! Ported from `project-opfor-bfbc2/src/dll/{killprobe,captureprobe,menutree}.cpp`.
//! Strictly gated behind `[debug]` flags in `config/opfor.ini` so normal play incurs zero overhead.

#![allow(dead_code, non_snake_case)]

use std::ffi::c_void;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

// --- kill_probe targets (BFBC2 build 795745) ---
const KP_DISPATCH: usize = 0x0087_0070;
const KP_DISPATCH_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0x0C, 0x01, 0x00, 0x00];
const KP_KILLED: usize = 0x0086_DC90;
const KP_KILLED_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];
const KP_SCORE_KILL: usize = 0x0086_C070;
const KP_SCORE_KILL_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];
const KP_AWARD: usize = 0x0086_BE20;
const KP_AWARD_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x0C, 0x56, 0x6A, 0x00];

const MAX_KILL_LINES: u32 = 4000;
static KILL_LINES: AtomicU32 = AtomicU32::new(0);

// --- Live APT display-tree (`menutree`) ---
const APT_TARGET_SIM: usize = 0x01BE_9C5C;

#[cfg(target_arch = "x86")]
type DispatchFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut u8);
#[cfg(target_arch = "x86")]
type KilledFn = unsafe extern "fastcall" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    u32,
);
#[cfg(target_arch = "x86")]
type ScoreKillFn = unsafe extern "fastcall" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
);
#[cfg(target_arch = "x86")]
type AwardFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *const c_void);

#[cfg(target_arch = "x86")]
static ORIG_DISPATCH: OnceLock<DispatchFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_KILLED: OnceLock<KilledFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_SCORE_KILL: OnceLock<ScoreKillFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_AWARD: OnceLock<AwardFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
fn safe_read_u32(base: usize, off: usize) -> Option<u32> {
    let addr = base.checked_add(off)?;
    if !(0x10000..0x7FFF_0000).contains(&addr) {
        return None;
    }
    Some(unsafe { *(addr as *const u32) })
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_dispatch(self_: *mut c_void, edx: *mut c_void, ev: *mut u8) {
    if !ev.is_null() && KILL_LINES.fetch_add(1, Ordering::Relaxed) < MAX_KILL_LINES {
        let base = ev as usize;
        let kind = safe_read_u32(base, 0x88).unwrap_or(0xBADB_AD);
        let p90 = safe_read_u32(base, 0x90).unwrap_or(0);
        let p94 = safe_read_u32(base, 0x94).unwrap_or(0);
        crate::log_line(&format!(
            "killprobe: event {kind} +90=0x{p90:08X} +94=0x{p94:08X}"
        ));
    }
    if let Some(&orig) = ORIG_DISPATCH.get() {
        unsafe { orig(self_, edx, ev) };
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_killed(
    self_: *mut c_void,
    edx: *mut c_void,
    victim: *mut c_void,
    killer: *mut c_void,
    damage: *mut c_void,
    headshot: u32,
    a5: u32,
    a6: u32,
) {
    if KILL_LINES.fetch_add(1, Ordering::Relaxed) < MAX_KILL_LINES {
        let v_team = safe_read_u32(victim as usize, 0xA8).unwrap_or(0);
        let k_team = safe_read_u32(killer as usize, 0xA8).unwrap_or(0);
        crate::log_line(&format!(
            "killprobe: player_killed victim={victim:p} (team {v_team}) killer={killer:p} (team {k_team}) hs={}",
            headshot & 0xFF
        ));
    }
    if let Some(&orig) = ORIG_KILLED.get() {
        unsafe { orig(self_, edx, victim, killer, damage, headshot, a5, a6) };
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_score_kill(
    self_: *mut c_void,
    edx: *mut c_void,
    killer: *mut c_void,
    victim: *mut c_void,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) {
    if KILL_LINES.fetch_add(1, Ordering::Relaxed) < MAX_KILL_LINES {
        crate::log_line(&format!(
            "killprobe: score_kill killer={killer:p} victim={victim:p} args=({a3:#X},{a4:#X},{a5:#X},{a6:#X},{a7:#X})"
        ));
    }
    if let Some(&orig) = ORIG_SCORE_KILL.get() {
        unsafe { orig(self_, edx, killer, victim, a3, a4, a5, a6, a7) };
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_award(
    self_: *mut c_void,
    edx: *mut c_void,
    player: *mut c_void,
    entry: *const c_void,
) {
    if KILL_LINES.fetch_add(1, Ordering::Relaxed) < MAX_KILL_LINES {
        // HOST-11-LIVE: word 0 is not always a name pointer (Rush, a headshot kill: 0x00000002, then 10.0f and a
        // pointer); reading it as one faulted at host+0x867D0. Only a plausible address is read as a string.
        let w0 = safe_read_u32(entry as usize, 0).unwrap_or(0);
        let key = if (0x10000..0x7FFF_0000).contains(&w0) {
            unsafe { crate::win32::from_ansi_ptr(w0 as *const u8) }
                .unwrap_or_else(|| "(null)".into())
        } else {
            let w1 = safe_read_u32(entry as usize, 4).unwrap_or(0);
            let w2 = safe_read_u32(entry as usize, 8).unwrap_or(0);
            format!("#{w0:#X} {w1:#010X} {w2:#010X}")
        };
        crate::log_line(&format!("killprobe: award '{key}' player={player:p}"));
    }
    if let Some(&orig) = ORIG_AWARD.get() {
        unsafe { orig(self_, edx, player, entry) };
    }
}

/// Read the name of an `AptCIH` display item (`+0x08` name buffer: u16 len at +2, UTF-8/ANSI at +8).
#[cfg(target_arch = "x86")]
pub fn apt_item_name(item: usize) -> String {
    let Some(buf) = safe_read_u32(item, 0x08).map(|v| v as usize) else {
        return String::new();
    };
    if !(0x10000..0x7FFF_0000).contains(&buf) {
        return String::new();
    }
    let len = unsafe { *((buf + 2) as *const u16) } as usize;
    if len == 0 || len > 128 {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts((buf + 8) as *const u8, len) };
    String::from_utf8_lossy(slice).into_owned()
}

/// Locate the live APT `"menuMC"` root display item (`[[[[0x01BE9C5C]+0x94]+0x20]+0x60]`).
#[cfg(target_arch = "x86")]
pub fn find_menu_root() -> Option<usize> {
    let target = safe_read_u32(APT_TARGET_SIM, 0)? as usize;
    let level = safe_read_u32(target, 0x94)? as usize;
    let ch = safe_read_u32(level, 0x20)? as usize;
    let root = safe_read_u32(ch, 0x60)? as usize;
    if root != 0 && apt_item_name(root) == "menuMC" {
        Some(root)
    } else {
        None
    }
}

// --- movie_probe target: the movie-texture resource's open (vtable 0x1441FE4 slot 3), which opens the
// named file and builds the Bink player 0x9803F0 on the stream it got (a null stream faults at 0x980480).
const MP_OPEN: usize = 0x0098_2B00;
const MP_OPEN_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x10, 0x57, 0x8B, 0xF9];
const MAX_MOVIE_LINES: u32 = 200;
static MOVIE_LINES: AtomicU32 = AtomicU32::new(0);

#[cfg(target_arch = "x86")]
type MovieOpenFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8) -> u32;
#[cfg(target_arch = "x86")]
static ORIG_MOVIE_OPEN: OnceLock<MovieOpenFn> = OnceLock::new();

/// The text of an `eastl::string` (begin, end) in game memory, at most 160 bytes; `None` on a fault.
#[cfg(target_arch = "x86")]
fn read_ea_string(s: usize) -> Option<String> {
    use crate::levelfix::seh;
    let begin = seh::read_u32(s)? as usize;
    let end = seh::read_u32(s + 4)? as usize;
    if end < begin || end - begin > 160 {
        return None;
    }
    seh::read_cstr(begin, end - begin)
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_movie_open(
    this: *mut c_void,
    edx: *mut c_void,
    name: *const u8,
) -> u32 {
    if MOVIE_LINES.fetch_add(1, Ordering::Relaxed) < MAX_MOVIE_LINES {
        let text = read_ea_string(name as usize).unwrap_or_else(|| "(unreadable)".into());
        let esp: usize;
        unsafe {
            std::arch::asm!("mov {}, esp", out(reg) esp, options(nomem, nostack, preserves_flags));
        }
        // the first code addresses of the exe's .text on the stack: the callers' return addresses
        let mut rets = Vec::new();
        let mut off = 0;
        while off < 0x400 && rets.len() < 8 {
            if let Some(v) = crate::levelfix::seh::read_u32(esp + off)
                && (0x0040_1000..0x0124_F000).contains(&v)
            {
                rets.push(format!("0x{v:08X}"));
            }
            off += 4;
        }
        crate::log_line(&format!(
            "movieprobe: open '{text}' (resource {this:p}) stack code addresses [{}]",
            rets.join(" ")
        ));
    }
    ORIG_MOVIE_OPEN
        .get()
        .map_or(0, |&orig| unsafe { orig(this, edx, name) })
}

// --- texture_probe (round BF43-UI-02b): the menus' `FSCommand:loadTexture` (MENU-RT-6). The callback hands the
// screen's texture loader 0xFA3FF0 (thiscall, `(const char* id, const char* name)`, `ret 8`) the image clip's id and
// the texture's resource name; on a load that resolved, the loader stores the texture through 0x98F7E0 (a ref-counted
// pointer assignment, otherwise only called from the renderer 0xFA12EE) and sends the movie `asyncF`.
const TP_LOADER: usize = 0x00FA_3FF0;
const TP_LOADER_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x18, 0x53, 0x56, 0x57];
const TP_STORE: usize = 0x0098_F7E0;
const TP_STORE_PROLOGUE: [u8; 6] = [0x56, 0x8B, 0xF1, 0x8B, 0x0E, 0x57];
const MAX_TEXTURE_LINES: u32 = 400;
static TEXTURE_LINES: AtomicU32 = AtomicU32::new(0);
/// Set while the loader runs (the menus' thread); the stores of a non-null texture inside it are counted.
static TEXTURE_IN_LOADER: AtomicU32 = AtomicU32::new(0);
static TEXTURE_STORES: AtomicU32 = AtomicU32::new(0);

#[cfg(target_arch = "x86")]
type TexLoaderFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8, *const u8);
#[cfg(target_arch = "x86")]
static ORIG_TEX_LOADER: OnceLock<TexLoaderFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
type TexStoreFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void);
#[cfg(target_arch = "x86")]
static ORIG_TEX_STORE: OnceLock<TexStoreFn> = OnceLock::new();

/// One `texprobe` log line: the clip id, the texture name and whether the loader stored a texture.
#[must_use]
pub fn texture_probe_line(id: &str, name: &str, stored: bool) -> String {
    format!(
        "texprobe: loadTexture id '{id}' name '{name}' -> {}",
        if stored {
            "stored (asyncF sent)"
        } else {
            "NOT stored (no texture resolved)"
        }
    )
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_tex_store(
    this: *mut c_void,
    edx: *mut c_void,
    tex: *mut c_void,
) {
    if !tex.is_null() && TEXTURE_IN_LOADER.load(Ordering::Relaxed) != 0 {
        TEXTURE_STORES.fetch_add(1, Ordering::Relaxed);
    }
    if let Some(&orig) = ORIG_TEX_STORE.get() {
        unsafe { orig(this, edx, tex) }
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_tex_loader(
    this: *mut c_void,
    edx: *mut c_void,
    id: *const u8,
    name: *const u8,
) {
    let read = |p: *const u8| {
        crate::levelfix::seh::read_cstr(p as usize, 200).unwrap_or_else(|| "(unreadable)".into())
    };
    // read before the call: the callback's strings outlive it, but the loader may reuse them
    let (id_text, name_text) = (read(id), read(name));
    let before = TEXTURE_STORES.load(Ordering::Relaxed);
    TEXTURE_IN_LOADER.store(1, Ordering::Relaxed);
    if let Some(&orig) = ORIG_TEX_LOADER.get() {
        unsafe { orig(this, edx, id, name) }
    }
    TEXTURE_IN_LOADER.store(0, Ordering::Relaxed);
    if TEXTURE_LINES.fetch_add(1, Ordering::Relaxed) < MAX_TEXTURE_LINES {
        let stored = TEXTURE_STORES.load(Ordering::Relaxed) != before;
        crate::log_line(&texture_probe_line(&id_text, &name_text, stored));
    }
}

// The movies' atlas images (also under `texture_probe`): a textured shape's image is looked up by its id in the
// atlas object named `menu/<movie>_textures_Win32`. 0xF8A7C0 (thiscall `(name)`, `ret 4`) returns the first object of
// that name in the UI's atlas list (`ui + 0x208`; node: next at +0, object at +8); the object's id map (at +0x10, built
// once by 0xF9E8F0 from `<name>/atlas_meta`: flag byte at +0, name at +4, size at +0x24, texture at +0x2C) is searched
// by 0xF86420 (thiscall `(out, key*)`, `ret 8`; a miss returns the anchor `map + 4`). A miss draws the shape untextured.
const AP_FIND: usize = 0x00F8_A7C0;
const AP_FIND_PROLOGUE: [u8; 8] = [0x53, 0x55, 0x8D, 0x99, 0x08, 0x02, 0x00, 0x00];
const AP_MAP_FIND: usize = 0x00F8_6420;
const AP_MAP_FIND_PROLOGUE: [u8; 5] = [0x8B, 0x41, 0x0C, 0x85, 0xC0];
const MAX_ATLAS_LINES: u32 = 300;
static ATLAS_LINES: AtomicU32 = AtomicU32::new(0);
/// The atlas objects 0xF8A7C0 returned (at most 32), so the id-map detour only looks at their maps.
static ATLAS_OBJECTS: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
/// The (object, key) misses and the (object, size) finds already logged.
static ATLAS_SEEN: std::sync::Mutex<Vec<(usize, u32, bool)>> = std::sync::Mutex::new(Vec::new());

#[cfg(target_arch = "x86")]
type AtlasFindFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8) -> usize;
#[cfg(target_arch = "x86")]
static ORIG_ATLAS_FIND: OnceLock<AtlasFindFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
type MapFindFn =
    unsafe extern "fastcall" fn(usize, *mut c_void, *mut usize, *const u32) -> *mut usize;
#[cfg(target_arch = "x86")]
static ORIG_MAP_FIND: OnceLock<MapFindFn> = OnceLock::new();

/// One `atlasprobe` line for an atlas object: its name, whether its id map is built, its size and its texture.
#[must_use]
pub fn atlas_probe_line(
    what: &str,
    name: &str,
    obj: usize,
    built: bool,
    size: u32,
    texture: u32,
) -> String {
    format!(
        "atlasprobe: {what} '{name}' object 0x{obj:08X} map {} ids {size} texture 0x{texture:08X}",
        if built { "built" } else { "NOT built" }
    )
}

#[cfg(target_arch = "x86")]
fn atlas_state(obj: usize) -> (String, bool, u32, u32) {
    use crate::levelfix::seh::read_u32;
    let name = read_ea_string(obj + 4).unwrap_or_else(|| "(unreadable)".into());
    let built = read_u32(obj).is_some_and(|v| v & 0xFF != 0);
    (
        name,
        built,
        read_u32(obj + 0x24).unwrap_or(0),
        read_u32(obj + 0x2C).unwrap_or(0),
    )
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_atlas_find(
    ui: *mut c_void,
    edx: *mut c_void,
    name: *const u8,
) -> usize {
    let Some(&orig) = ORIG_ATLAS_FIND.get() else {
        return 0;
    };
    let obj = unsafe { orig(ui, edx, name) };
    if obj == 0 {
        if ATLAS_LINES.load(Ordering::Relaxed) < MAX_ATLAS_LINES {
            let wanted = crate::levelfix::seh::read_cstr(name as usize, 160).unwrap_or_default();
            let mut seen = ATLAS_SEEN
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let key = wanted
                .bytes()
                .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
            if !seen.contains(&(0, key, false)) {
                seen.push((0, key, false));
                ATLAS_LINES.fetch_add(1, Ordering::Relaxed);
                crate::log_line(&format!("atlasprobe: no atlas object named '{wanted}'"));
            }
        }
        return obj;
    }
    {
        let mut objs = ATLAS_OBJECTS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !objs.contains(&obj) && objs.len() < 32 {
            objs.push(obj);
        }
    }
    let (n, built, size, tex) = atlas_state(obj);
    let mut seen = ATLAS_SEEN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !seen.contains(&(obj, size, built)) && ATLAS_LINES.load(Ordering::Relaxed) < MAX_ATLAS_LINES
    {
        seen.push((obj, size, built));
        ATLAS_LINES.fetch_add(1, Ordering::Relaxed);
        // every object of the list with the same name: the first one wins the lookup
        let mut same = Vec::new();
        let head = ui as usize + 0x208;
        let mut node = crate::levelfix::seh::read_u32(head).unwrap_or(0) as usize;
        let mut guard = 0;
        while node != 0 && node != head && guard < 256 {
            if let Some(o) = crate::levelfix::seh::read_u32(node + 8).map(|v| v as usize) {
                let (on, ob, os, ot) = atlas_state(o);
                if on.eq_ignore_ascii_case(&n) {
                    same.push(format!(
                        "0x{o:08X}({} ids {os} tex 0x{ot:08X})",
                        if ob { "built" } else { "unbuilt" }
                    ));
                }
            }
            node = crate::levelfix::seh::read_u32(node).unwrap_or(0) as usize;
            guard += 1;
        }
        crate::log_line(&format!(
            "{}; same-name objects [{}]",
            atlas_probe_line("find", &n, obj, built, size, tex),
            same.join(" ")
        ));
    }
    obj
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_map_find(
    map: usize,
    edx: *mut c_void,
    out: *mut usize,
    key: *const u32,
) -> *mut usize {
    let Some(&orig) = ORIG_MAP_FIND.get() else {
        return out;
    };
    let r = unsafe { orig(map, edx, out, key) };
    if ATLAS_LINES.load(Ordering::Relaxed) >= MAX_ATLAS_LINES || map < 0x10 {
        return r;
    }
    let obj = map - 0x10;
    let known = ATLAS_OBJECTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .contains(&obj);
    if known && crate::levelfix::seh::read_u32(out as usize).map(|v| v as usize) == Some(map + 4) {
        let k = crate::levelfix::seh::read_u32(key as usize).unwrap_or(0xFFFF_FFFF);
        // before 0xF9E8F0 builds the map every lookup misses; only a built map's misses are news
        if crate::levelfix::seh::read_u32(obj).is_none_or(|v| v & 0xFF == 0) {
            return r;
        }
        let mut seen = ATLAS_SEEN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !seen.contains(&(obj, k, true)) {
            seen.push((obj, k, true));
            ATLAS_LINES.fetch_add(1, Ordering::Relaxed);
            let (n, built, size, tex) = atlas_state(obj);
            crate::log_line(&format!(
                "{} MISSES image id {k}",
                atlas_probe_line("lookup", &n, obj, built, size, tex)
            ));
        }
    }
    r
}

#[cfg(target_arch = "x86")]
unsafe fn install_texture_probe() -> usize {
    let mut installed = 0usize;
    if let Some(t) = unsafe {
        crate::hooks::install_detour(
            AP_MAP_FIND,
            &AP_MAP_FIND_PROLOGUE,
            detour_map_find as *const c_void,
        )
    } {
        let _ = ORIG_MAP_FIND.set(unsafe { std::mem::transmute::<*const c_void, MapFindFn>(t) });
        installed += 1;
    }
    if let Some(t) = unsafe {
        crate::hooks::install_detour(
            AP_FIND,
            &AP_FIND_PROLOGUE,
            detour_atlas_find as *const c_void,
        )
    } {
        let _ =
            ORIG_ATLAS_FIND.set(unsafe { std::mem::transmute::<*const c_void, AtlasFindFn>(t) });
        installed += 1;
    }
    if let Some(t) = unsafe {
        crate::hooks::install_detour(
            TP_STORE,
            &TP_STORE_PROLOGUE,
            detour_tex_store as *const c_void,
        )
    } {
        let _ = ORIG_TEX_STORE.set(unsafe { std::mem::transmute::<*const c_void, TexStoreFn>(t) });
        installed += 1;
    }
    if let Some(t) = unsafe {
        crate::hooks::install_detour(
            TP_LOADER,
            &TP_LOADER_PROLOGUE,
            detour_tex_loader as *const c_void,
        )
    } {
        let _ =
            ORIG_TEX_LOADER.set(unsafe { std::mem::transmute::<*const c_void, TexLoaderFn>(t) });
        installed += 1;
    }
    crate::log_line(&format!(
        "probes: texture_probe active ({installed}/4 hooks)"
    ));
    installed
}

// --- cull_probe (round BC1-FIX-08): the static cull job setup (staticCullFrust / staticCullMerge) ---
/// The static cull job setup, `cdecl (worlds, world_count, view_cull, sync)`; queues one frustum job per world and
/// view frustum and `MergePassCount` merge jobs per world.
const CP_SETUP: usize = 0x0103_6910;
const CP_SETUP_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];
/// `StaticCull.MergePassCount`'s value pointer, once the setup looked it up.
const CP_MERGE_PASSES: usize = 0x01B5_81E4;
const MAX_CULL_LINES: u32 = 60;
static CULL_LINES: AtomicU32 = AtomicU32::new(0);
static CULL_CALLS: AtomicU32 = AtomicU32::new(0);
static CULL_LAST: AtomicU32 = AtomicU32::new(0);

#[cfg(target_arch = "x86")]
type CullSetupFn = unsafe extern "C" fn(*const usize, u32, usize, usize) -> u32;
#[cfg(target_arch = "x86")]
static ORIG_CULL_SETUP: OnceLock<CullSetupFn> = OnceLock::new();

/// Logs the setup's inputs: the world count, the view's frustum count, the merge output buffer
/// (`view_cull + 0x30BC`), its vector (`view_cull + 0x3510`, sized by `WorldRenderSettings.
/// GenericEntityMaxStaticEntityCount`, copied at `view_cull + 0x30D0`) and the worlds' first words. Logs the first
/// calls, every change of the shape, and every call with a null output buffer (at most [`MAX_CULL_LINES`]).
#[cfg(target_arch = "x86")]
unsafe extern "C" fn detour_cull_setup(
    worlds: *const usize,
    count: u32,
    vc: usize,
    sync: usize,
) -> u32 {
    use crate::levelfix::seh::read_u32;
    let n = CULL_CALLS.fetch_add(1, Ordering::Relaxed);
    let frusta = read_u32(vc + 4).unwrap_or(0xFFFF_FFFF);
    let out = read_u32(vc + 0x30BC).unwrap_or(0xFFFF_FFFF);
    let passes = read_u32(CP_MERGE_PASSES)
        .filter(|&p| p != 0)
        .and_then(|p| read_u32(p as usize))
        .unwrap_or(0xFFFF_FFFF);
    let shape = (count << 16) ^ (frusta << 8) ^ passes ^ (u32::from(out == 0) << 31);
    let changed = CULL_LAST.swap(shape, Ordering::Relaxed) != shape;
    if (n < 4 || changed || out == 0) && CULL_LINES.fetch_add(1, Ordering::Relaxed) < MAX_CULL_LINES
    {
        let vec_begin = read_u32(vc + 0x3510).unwrap_or(0xFFFF_FFFF);
        let vec_end = read_u32(vc + 0x3514).unwrap_or(0xFFFF_FFFF);
        let max_static = read_u32(vc + 0x30D0).unwrap_or(0xFFFF_FFFF);
        let mut ws = Vec::new();
        for i in 0..count.min(12) as usize {
            let w = read_u32(worlds as usize + 4 * i).unwrap_or(0) as usize;
            let f: Vec<String> = [0usize, 4, 0x14, 0x18]
                .iter()
                .map(|&o| read_u32(w + o).map_or_else(|| "?".into(), |v| format!("{v:X}")))
                .collect();
            ws.push(format!("{w:08X}[{}]", f.join(",")));
        }
        crate::log_line(&format!(
            "cullprobe: call {n} worlds {count} frusta {frusta} merge passes {passes} (frustum jobs {} of 18, merge \
             jobs {} of 24) out 0x{out:08X} vector 0x{vec_begin:08X}..0x{vec_end:08X} ({} entries) max static \
             {max_static} sync 0x{sync:08X} worlds {}",
            count.wrapping_mul(frusta),
            count.wrapping_mul(passes),
            vec_end.wrapping_sub(vec_begin) / 32,
            ws.join(" ")
        ));
    }
    ORIG_CULL_SETUP
        .get()
        .map_or(0, |&orig| unsafe { orig(worlds, count, vc, sync) })
}

#[cfg(target_arch = "x86")]
unsafe fn install_cull_probe() -> usize {
    let Some(t) = (unsafe {
        crate::hooks::install_detour(
            CP_SETUP,
            &CP_SETUP_PROLOGUE,
            detour_cull_setup as *const c_void,
        )
    }) else {
        crate::log_line("probes: cull_probe NOT installed (prologue mismatch)");
        return 0;
    };
    let _ = ORIG_CULL_SETUP.set(unsafe { std::mem::transmute::<*const c_void, CullSetupFn>(t) });
    crate::log_line("probes: cull_probe active (1 hook)");
    1
}

/// Install optional `[debug]` probes (`kill_probe = true`, `movie_probe = true`, `cull_probe = true`,
/// `texture_probe = true`).
pub unsafe fn install(opfor_root: &Path) -> usize {
    let text = crate::ini::read(&opfor_root.join("config").join("opfor.ini"));
    let mut installed = 0usize;
    if crate::ini::get_bool(&text, "debug", "movie_probe", false) {
        #[cfg(target_arch = "x86")]
        if let Some(t) = unsafe {
            crate::hooks::install_detour(
                MP_OPEN,
                &MP_OPEN_PROLOGUE,
                detour_movie_open as *const c_void,
            )
        } {
            let _ = ORIG_MOVIE_OPEN
                .set(unsafe { std::mem::transmute::<*const c_void, MovieOpenFn>(t) });
            installed += 1;
        }
        crate::log_line(&format!("probes: movie_probe active ({installed}/1 hooks)"));
    }
    #[cfg(target_arch = "x86")]
    if crate::ini::get_bool(&text, "debug", "cull_probe", false) {
        installed += unsafe { install_cull_probe() };
    }
    #[cfg(target_arch = "x86")]
    if crate::ini::get_bool(&text, "debug", "texture_probe", false) {
        installed += unsafe { install_texture_probe() };
    }
    installed + unsafe { install_kill_probe(opfor_root) }
}

unsafe fn install_kill_probe(opfor_root: &Path) -> usize {
    let mut kill_probe = false;
    {
        let txt = crate::ini::read(&opfor_root.join("config").join("opfor.ini"));
        let mut sec = String::new();
        for raw in txt.lines() {
            let line = raw.trim();
            if line.starts_with('[') && line.ends_with(']') {
                sec = line[1..line.len() - 1].trim().to_ascii_lowercase();
                continue;
            }
            if sec == "debug"
                && let Some((k, v)) = line.split_once('=')
                && k.trim().eq_ignore_ascii_case("kill_probe")
            {
                kill_probe = matches!(
                    v.trim().trim_matches('"').to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes" | "on"
                );
            }
        }
    }
    if !kill_probe {
        return 0;
    }
    let mut installed = 0usize;
    #[cfg(target_arch = "x86")]
    {
        if let Some(t) = unsafe {
            crate::hooks::install_detour(
                KP_DISPATCH,
                &KP_DISPATCH_PROLOGUE,
                detour_dispatch as *const c_void,
            )
        } {
            let _ =
                ORIG_DISPATCH.set(unsafe { std::mem::transmute::<*const c_void, DispatchFn>(t) });
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::hooks::install_detour(
                KP_KILLED,
                &KP_KILLED_PROLOGUE,
                detour_killed as *const c_void,
            )
        } {
            let _ = ORIG_KILLED.set(unsafe { std::mem::transmute::<*const c_void, KilledFn>(t) });
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::hooks::install_detour(
                KP_SCORE_KILL,
                &KP_SCORE_KILL_PROLOGUE,
                detour_score_kill as *const c_void,
            )
        } {
            let _ = ORIG_SCORE_KILL
                .set(unsafe { std::mem::transmute::<*const c_void, ScoreKillFn>(t) });
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::hooks::install_detour(
                KP_AWARD,
                &KP_AWARD_PROLOGUE,
                detour_award as *const c_void,
            )
        } {
            let _ = ORIG_AWARD.set(unsafe { std::mem::transmute::<*const c_void, AwardFn>(t) });
            installed += 1;
        }
        crate::log_line(&format!("probes: kill_probe active ({installed}/4 hooks)"));
    }
    installed
}
