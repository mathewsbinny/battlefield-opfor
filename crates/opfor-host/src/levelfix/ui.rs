//! `ui` subsystem compatibility guards for `opfor-host`.
#![allow(dead_code, non_snake_case, unused_imports)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use opfor_vfs::ModeId;

use super::*;

const CONQUEST_LITERAL: usize = 0x0142_ABD8;

// The movie loader's part lookup (`0x00F90CE0`, stdcall(name String*, part*), ret 8; called by the APT movie load
// 0x00FA2AE0): it finds the movie part resource `name` and stores its data at part+8, null when no loaded bundle has
// it; the caller then compares that data with the part's header at 0x00F90DD4 - VR3's C1 crash after the BF1943
// HUD's icon guard. Diagnostic only (round FIX7a): a part not found is logged by name, the engine's code runs as is.
const MOVIE_PART: usize = 0x00F9_0CE0;

const MOVIE_PART_PROLOGUE: [u8; 7] = [0x8B, 0x44, 0x24, 0x04, 0x83, 0xEC, 0x18];

#[cfg(target_arch = "x86")]
type MoviePartFn = unsafe extern "stdcall" fn(*const EaString, *mut u8);

#[cfg(target_arch = "x86")]
static ORIG_MOVIE_PART: OnceLock<MoviePartFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
static ORIG_STR_EQ: OnceLock<StrEqFn> = OnceLock::new();

const STR_EQ: usize = 0x0043_04D0;

const STR_EQ_PROLOGUE: [u8; 6] = [0x8B, 0x4C, 0x24, 0x08, 0x8B, 0xC1];

#[cfg(target_arch = "x86")]
type StrEqFn = unsafe extern "cdecl" fn(*const EaString, *const u8) -> bool;

#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn detour_movie_part(name: *const EaString, part: *mut u8) {
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    let Some(&orig) = ORIG_MOVIE_PART.get() else {
        return;
    };
    let text = super::seh::read_u32(name as usize)
        .zip(super::seh::read_u32(name as usize + 4))
        .filter(|&(b, e)| b != 0 && e > b && e - b < 512)
        .and_then(|(b, e)| super::seh::read_cstr(b as usize, (e - b) as usize))
        .unwrap_or_default();
    // the engine compares the part's data inside this call, so a missing part crashes before it returns: the name is
    // logged first (the last line before a crash at 0x00F90DD4 names it)
    if SEEN.fetch_add(1, Ordering::Relaxed) < 400 {
        crate::log_line_sync(&format!("levelfix: movie part '{text}' (0x00F90CE0)"));
    }
    unsafe { orig(name, part) };
    if super::seh::read_u32(part as usize + 8) == Some(0) {
        crate::log_line(&format!(
            "levelfix: movie part '{text}' not found in the loaded bundles (0x00F90CE0)"
        ));
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "cdecl" fn detour_str_eq(s: *const EaString, text: *const u8) -> bool {
    if (s as usize) < 0x10000 || (text as usize) < 0x10000 {
        return false;
    }
    let eq = if let Some(&orig) = ORIG_STR_EQ.get() {
        unsafe { orig(s, text) }
    } else {
        false
    };
    if eq || text as usize != CONQUEST_LITERAL || s.is_null() {
        return eq;
    }
    let (b, e) = unsafe { ((*s).begin, (*s).end) };
    if b.is_null() || e <= b {
        return false;
    }
    let n = e as usize - b as usize;
    if n == 9 {
        unsafe { std::slice::from_raw_parts(b, 9) == b"onslaught" }
    } else if n == 14 {
        unsafe { std::slice::from_raw_parts(b, 14) == b"airsuperiority" }
    } else {
        false
    }
}

pub(super) unsafe fn install(mode: ModeId) -> usize {
    let mut installed = 0usize;
    let is_console_port = matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1);
    let is_bfbc1 = mode == ModeId::Bfbc1;
    #[cfg(target_arch = "x86")]
    {
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(STR_EQ, &STR_EQ_PROLOGUE, detour_str_eq as *const c_void)
        } {
            let _ =
                ORIG_STR_EQ.set(unsafe { std::mem::transmute::<*const c_void, StrEqFn>(tramp) });
            installed += 1;
        }
        if !is_console_port {
            return installed;
        }
        // the movie part probe (diagnostic, not a guard: not counted)
        if let Some(t) = unsafe {
            crate::hooks::install_detour(
                MOVIE_PART,
                &MOVIE_PART_PROLOGUE,
                detour_movie_part as *const c_void,
            )
        } {
            let _ = ORIG_MOVIE_PART
                .set(unsafe { std::mem::transmute::<*const c_void, MoviePartFn>(t) });
        }
        if !is_bfbc1 {
            return installed;
        }
    }
    let _ = (is_console_port, is_bfbc1);
    installed
}
