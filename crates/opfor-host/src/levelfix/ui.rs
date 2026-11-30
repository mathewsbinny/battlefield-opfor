//! `ui` subsystem compatibility guards for `opfor-host`.
#![allow(dead_code, non_snake_case, unused_imports)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use opfor_vfs::ModeId;

use super::*;

const STR_EQ: usize = 0x0043_04D0;

const STR_EQ_PROLOGUE: [u8; 6] = [0x8B, 0x4C, 0x24, 0x08, 0x8B, 0xC1];

const CONQUEST_LITERAL: usize = 0x0142_ABD8;

// Invalid allocator `this` fallback (`0x0040A410`: `mov eax, [ecx]; mov eax, [eax]; jmp eax`)
const SP_ALLOC_GUARD: usize = 0x0040_A410;

const SP_ALLOC_PROLOGUE: [u8; 6] = [0x8B, 0x01, 0x8B, 0x00, 0xFF, 0xE0];

// The HUD icon-set load's null group (`0x00F9CAA0`: `mov ecx, [edi+esi*4]; mov edx, [ecx+0x60]`, in 0x00F9C9E0, the
// loop over icons_data's Groups): a group the engine could not create (BF1943's Xbox icon classes, which
// BFBC2Game.exe does not have: VR2's V3, fixed in opfor-cli's era-ui-input-parity / bf1943-icons-fix) is skipped
// instead of read through null at 0x00F9CAA3. A stopgap until every install's icons_data is translated.
const SP_F9CAA0_GUARD: usize = 0x00F9_CAA0;

const SP_F9CAA0_PROLOGUE: [u8; 6] = [0x8B, 0x0C, 0xB7, 0x8B, 0x51, 0x60];

/// After the patched bytes (`lea eax, [esp+0x20]` ...).
const SP_F9CAA0_CONT: usize = 0x00F9_CAA6;

/// The loop's exit (`pop edi` ... `mov al, 1`, as after the last group).
const SP_F9CAA0_EXIT: usize = 0x00F9_CAC2;

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_f9caa0_guard_entry() {
    std::arch::naked_asm!(
        "2:",
        "mov ecx, dword ptr [edi + esi*4]",
        "test ecx, ecx",
        "jz 3f",
        "mov edx, dword ptr [ecx + 0x60]",
        "push {cont}",
        "ret",
        "3:",
        "call {hit}",
        "push ebx",
        "push esi",
        "call {note}",
        "add esp, 8",
        // the next group (add esi, 1; cmp esi, ebx; jb), else the loop's exit
        "add esi, 1",
        "cmp esi, ebx",
        "jb 2b",
        "push {exit}",
        "ret",
        cont = const SP_F9CAA0_CONT,
        exit = const SP_F9CAA0_EXIT,
        hit = sym super::hits::opfor_guard_hit,
        note = sym sp_f9caa0_note,
    );
}

/// Which groups were null (round FIX7a, VR3's C1: 108 of 109 with the translated icons_data): the first few
/// indices of the process, with the Groups count, so a load tells a whole-partition failure from single groups.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn sp_f9caa0_note(index: u32, count: u32) {
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    let n = SEEN.fetch_add(1, Ordering::Relaxed);
    if n < 12 || index + 1 == count {
        crate::log_line(&format!(
            "levelfix: icons_data group {index} of {count} is null (0x00F9CAA0; null #{})",
            n + 1
        ));
    }
}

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
type StrEqFn = unsafe extern "cdecl" fn(*const EaString, *const u8) -> bool;

#[cfg(target_arch = "x86")]
static ORIG_STR_EQ: OnceLock<StrEqFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_alloc_guard_entry() {
    std::arch::naked_asm!(
        "cmp ecx, {ptr_min}",
        "jb 2f",
        "cmp ecx, {ptr_end}",
        "jae 2f",
        "push ecx",
        "call {chk}",
        "cmp dword ptr [esp], 0",
        "lea esp, [esp + 4]",
        "jne 2f",
        "mov eax, dword ptr [ecx]",
        "mov eax, dword ptr [eax]",
        "jmp eax",
        "2:",
        "call {hit}",
        "mov eax, dword ptr [esp + 4]",
        "push eax",
        "mov eax, 0x00420db0",
        "call eax",
        "add esp, 4",
        "ret 8",
        hit = sym super::hits::opfor_guard_hit,
        ptr_end = const super::ptr::PTR_END,
        ptr_min = const super::ptr::PTR_MIN,
        chk = sym super::ptr::opfor_ptr_bad_slot,
    );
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
        if unsafe {
            crate::hooks::install_detour(
                SP_F9CAA0_GUARD,
                &SP_F9CAA0_PROLOGUE,
                sp_f9caa0_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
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
        if unsafe {
            crate::hooks::install_detour(
                SP_ALLOC_GUARD,
                &SP_ALLOC_PROLOGUE,
                sp_alloc_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
    }
    let _ = (is_console_port, is_bfbc1);
    installed
}
