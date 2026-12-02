//! `trie` subsystem compatibility guards for `opfor-host`.
#![allow(dead_code, non_snake_case, unused_imports)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use opfor_vfs::ModeId;

use super::*;

// Trie::insert thread-safety lock (`0x004C36D0`)
const TRIE_INSERT_LOCK: usize = 0x004C_36D0;

const TRIE_INSERT_LOCK_PROLOGUE: [u8; 8] = [0x83, 0xEC, 0x10, 0x53, 0x8B, 0x5C, 0x24, 0x20];

const POOL_POP2_GUARD: usize = 0x0041_A306;

const POOL_POP2_PROLOGUE: [u8; 5] = [0x8B, 0x46, 0x20, 0x8B, 0x08];

const POOL_POP2_CONT: usize = 0x0041_A30B;

const POOL_POP2_REFILL: usize = 0x0041_A2ED;

// Trie::find (`0x004C3A80`) & Trie::remove (`0x004C3B10`) thread-safety locks (shared with TRIE_INSERT_LOCK)
const TRIE_FIND_LOCK: usize = 0x004C_3A80;

const TRIE_FIND_LOCK_PROLOGUE: [u8; 5] = [0x83, 0xEC, 0x08, 0x53, 0x55];

const TRIE_REMOVE_LOCK: usize = 0x004C_3B10;

const TRIE_REMOVE_LOCK_PROLOGUE: [u8; 7] = [0x8B, 0x54, 0x24, 0x08, 0x83, 0xEC, 0x08];

// There was a second guard at `0x004CF9A6` (`mov ecx, [eax-8]; mov [eax], ecx`, 5 bytes). It lies inside
// the 7 bytes the `0x004CF9A2` guard above rewrites (`jmp` + 2 `nop`, through `0x004CF9A8`), so its
// prologue never matched once that one was in: every console-port run installed one guard less than it
// counted (BF1943 39/40; BFBC1's 278 was the count without it). The `0x004CF9A2` guard already does its
// work: it checks the same pointer, replays both stores and continues at `0x004CF9B1` (round bfo-fix4).

#[cfg(target_arch = "x86")]
type TrieInsertFn = unsafe extern "fastcall" fn(
    usize,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *const u8,
) -> *mut c_void;

#[cfg(target_arch = "x86")]
static ORIG_TRIE_INSERT_LOCK: OnceLock<TrieInsertFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
type TrieFindFn =
    unsafe extern "fastcall" fn(usize, *mut c_void, *mut c_void, *const u8) -> *mut c_void;

#[cfg(target_arch = "x86")]
static ORIG_TRIE_FIND_LOCK: OnceLock<TrieFindFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
type TrieRemoveFn =
    unsafe extern "fastcall" fn(usize, *mut c_void, *mut c_void, *const u8) -> usize;

#[cfg(target_arch = "x86")]
static ORIG_TRIE_REMOVE_LOCK: OnceLock<TrieRemoveFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
type TrieClearFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32, u32);

#[cfg(target_arch = "x86")]
static ORIG_TRIE_CLEAR_LOCK: OnceLock<TrieClearFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
type TrieCompactFn = unsafe extern "fastcall" fn(usize, *mut c_void);

#[cfg(target_arch = "x86")]
static ORIG_TRIE_COMPACT_LOCK: OnceLock<TrieCompactFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
static TRIE_LOCK_OWNER: AtomicUsize = AtomicUsize::new(0);

#[cfg(target_arch = "x86")]
static TRIE_LOCK_DEPTH: AtomicUsize = AtomicUsize::new(0);

#[cfg(target_arch = "x86")]
#[inline]
fn trie_lock_acquire() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    let tid = unsafe { GetCurrentThreadId() } as usize;
    if TRIE_LOCK_OWNER.load(Ordering::Acquire) != tid {
        while TRIE_LOCK_OWNER
            .compare_exchange_weak(0, tid, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
    }
    TRIE_LOCK_DEPTH.fetch_add(1, Ordering::Relaxed);
}

#[cfg(target_arch = "x86")]
#[inline]
fn trie_lock_release() {
    if TRIE_LOCK_DEPTH.fetch_sub(1, Ordering::Relaxed) == 1 {
        TRIE_LOCK_OWNER.store(0, Ordering::Release);
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_trie_insert_lock(
    this: usize,
    edx: *mut c_void,
    out: *mut c_void,
    root: *mut c_void,
    name: *const u8,
) -> *mut c_void {
    trie_lock_acquire();
    let ret = if let Some(&orig) = ORIG_TRIE_INSERT_LOCK.get() {
        unsafe { orig(this, edx, out, root, name) }
    } else {
        out
    };
    trie_lock_release();
    ret
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_trie_find_lock(
    this: usize,
    edx: *mut c_void,
    root: *mut c_void,
    name: *const u8,
) -> *mut c_void {
    trie_lock_acquire();
    let ret = if let Some(&orig) = ORIG_TRIE_FIND_LOCK.get() {
        unsafe { orig(this, edx, root, name) }
    } else {
        std::ptr::null_mut()
    };
    trie_lock_release();
    ret
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_trie_remove_lock(
    this: usize,
    edx: *mut c_void,
    root: *mut c_void,
    name: *const u8,
) -> usize {
    trie_lock_acquire();
    let ret = if let Some(&orig) = ORIG_TRIE_REMOVE_LOCK.get() {
        unsafe { orig(this, edx, root, name) }
    } else {
        0
    };
    trie_lock_release();
    ret
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_trie_clear_lock(this: usize, edx: *mut c_void, a: u32, b: u32) {
    if this < 0x10000 {
        return;
    }
    trie_lock_acquire();
    if let Some(&orig) = ORIG_TRIE_CLEAR_LOCK.get() {
        unsafe { orig(this, edx, a, b) };
    }
    trie_lock_release();
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_trie_compact_lock(this: usize, edx: *mut c_void) {
    if this < 0x10000 {
        return;
    }
    trie_lock_acquire();
    if let Some(&orig) = ORIG_TRIE_COMPACT_LOCK.get() {
        unsafe { orig(this, edx) };
    }
    trie_lock_release();
}

#[cfg(target_arch = "x86")]
#[inline]
unsafe fn trie_node_valid(p: usize) -> bool {
    if !super::ptr::plausible(p, 16, 4) {
        return false;
    }
    if unsafe { opfor_is_bad_write_ptr(p) } != 0 {
        return false;
    }
    true
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn pool_pop2_guard_entry() {
    std::arch::naked_asm!(
        "pushfd",
        "mov eax, dword ptr [esi + 0x20]",
        "cmp eax, {ptr_min}",
        "jb 4f",
        "cmp eax, {ptr_end}",
        "ja 4f",
        "test eax, 3",
        "jnz 4f",
        "cmp eax, {ptr_min}",
        "jb 6f",
        "push eax",
        "push ecx",
        "push edx",
        "push eax",
        "call {bad}",
        "add esp, 4",
        "test eax, eax",
        "pop edx",
        "pop ecx",
        "pop eax",
        "jnz 4f",
        "6:",
        "mov ecx, dword ptr [eax]",
        "test ecx, ecx",
        "jz 2f",
        "cmp ecx, {ptr_min}",
        "jb 3f",
        "cmp ecx, {ptr_end}",
        "ja 3f",
        "test ecx, 3",
        "jnz 3f",
        "cmp ecx, {ptr_min}",
        "jb 7f",
        "push eax",
        "push ecx",
        "push edx",
        "push ecx",
        "call {bad}",
        "add esp, 4",
        "test eax, eax",
        "pop edx",
        "pop ecx",
        "pop eax",
        "jnz 3f",
        "7:",
        "push edx",
        "mov edx, ecx",
        "xor edx, eax",
        "cmp edx, 0x00100000",
        "jbe 5f",
        "mov edx, ecx",
        "shr edx, 8",
        "and edx, 0xffff",
        "cmp edx, 0x0101",
        "pop edx",
        "je 3f",
        "jmp 2f",
        "5:",
        "pop edx",
        "2:",
        "popfd",
        "push {cont}",
        "ret",
        "3:",
        "call {hit}",
        "xor ecx, ecx",
        "popfd",
        "push {cont}",
        "ret",
        "4:",
        "call {hit}",
        "mov dword ptr [esi + 0x20], 0",
        "popfd",
        "push {refill}",
        "ret",
        bad = sym opfor_is_bad_pool_ptr,
        cont = const POOL_POP2_CONT,
        refill = const POOL_POP2_REFILL,
        hit = sym super::hits::opfor_guard_hit,
        ptr_end = const super::ptr::PTR_END,
        ptr_min = const super::ptr::PTR_MIN,
    );
}

pub(super) unsafe fn install(mode: ModeId) -> usize {
    let mut installed = 0usize;
    let is_console_port = matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1);
    let is_bfbc1 = mode == ModeId::Bfbc1;
    #[cfg(target_arch = "x86")]
    {
        if !is_console_port {
            return installed;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                TRIE_INSERT_LOCK,
                &TRIE_INSERT_LOCK_PROLOGUE,
                detour_trie_insert_lock as *const c_void,
            )
        } {
            let _ = ORIG_TRIE_INSERT_LOCK
                .set(unsafe { std::mem::transmute::<*const c_void, TrieInsertFn>(tramp) });
            installed += 1;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                TRIE_FIND_LOCK,
                &TRIE_FIND_LOCK_PROLOGUE,
                detour_trie_find_lock as *const c_void,
            )
        } {
            let _ = ORIG_TRIE_FIND_LOCK
                .set(unsafe { std::mem::transmute::<*const c_void, TrieFindFn>(tramp) });
            installed += 1;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                TRIE_REMOVE_LOCK,
                &TRIE_REMOVE_LOCK_PROLOGUE,
                detour_trie_remove_lock as *const c_void,
            )
        } {
            let _ = ORIG_TRIE_REMOVE_LOCK
                .set(unsafe { std::mem::transmute::<*const c_void, TrieRemoveFn>(tramp) });
            installed += 1;
        }
        if !is_bfbc1 {
            return installed;
        }
        if unsafe {
            crate::hooks::install_detour(
                POOL_POP2_GUARD,
                &POOL_POP2_PROLOGUE,
                pool_pop2_guard_entry as *const c_void,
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
