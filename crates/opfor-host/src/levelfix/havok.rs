//! `havok` subsystem compatibility guards for `opfor-host`.
#![allow(dead_code, non_snake_case, unused_imports)]

use std::ffi::c_void;
use std::sync::OnceLock;

use opfor_vfs::ModeId;

// Part setup null-component guard (`0x008F4720`)
const PART_SETUP: usize = 0x008F_4720;

const PART_SETUP_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x08, 0x57, 0x8B, 0xF9];

#[cfg(target_arch = "x86")]
type PartSetupFn = unsafe extern "fastcall" fn(usize, *mut c_void);

#[cfg(target_arch = "x86")]
type PartLookupFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32) -> usize;

#[cfg(target_arch = "x86")]
static ORIG_PART_SETUP: OnceLock<PartSetupFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_part_setup(part: usize, edx: *mut c_void) {
    if part != 0 {
        let data = unsafe { *((part + 4) as *const usize) };
        let owner = unsafe { *((part + 8) as *const usize) };
        if data != 0 && owner != 0 && unsafe { *((data + 0x60) as *const usize) } != 0 {
            let vtable = unsafe { *(owner as *const usize) };
            if vtable != 0 {
                let lookup: PartLookupFn = unsafe { *((vtable + 0xD4) as *const PartLookupFn) };
                let idx = unsafe { *((data + 0x18) as *const u32) };
                let part_obj = unsafe { lookup(owner, std::ptr::null_mut(), idx) };
                if part_obj == 0 || unsafe { *((part_obj + 0x50) as *const usize) } == 0 {
                    super::hits::note_hit(detour_part_setup as *const () as usize);
                    return;
                }
            }
        }
    }
    if let Some(&orig) = ORIG_PART_SETUP.get() {
        unsafe { orig(part, edx) };
    }
}

pub(super) unsafe fn install(mode: ModeId) -> usize {
    let mut installed = 0usize;
    let _ = mode;
    #[cfg(target_arch = "x86")]
    {
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                PART_SETUP,
                &PART_SETUP_PROLOGUE,
                detour_part_setup as *const c_void,
            )
        } {
            let _ = ORIG_PART_SETUP
                .set(unsafe { std::mem::transmute::<*const c_void, PartSetupFn>(tramp) });
            installed += 1;
        }
    }
    installed
}
