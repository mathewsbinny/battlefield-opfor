//! `vo` subsystem compatibility guards for `opfor-host`.
#![allow(dead_code, non_snake_case, unused_imports)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use opfor_vfs::ModeId;

use super::*;

#[cfg(target_arch = "x86")]
type GetTypeFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void;

const IS_KIND_OF: usize = 0x004E_6100;

#[cfg(target_arch = "x86")]
type IsKindOfFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void) -> bool;

#[cfg(target_arch = "x86")]
static ORIG_VO_WALK: OnceLock<VoWalkFn> = OnceLock::new();

const REF_OBJECT_DATA_TYPE: usize = 0x01C1_1E64;

const SP_459530_CONT: usize = 0x0045_9536;

// Null/low-ptr deref guard on `0x00459530` (`mov eax, [esp+4]; mov edx, [eax]` -> tail-calls `0x00449810` with `edx = 0`)
const SP_459530_GUARD: usize = 0x0045_9530;

const SP_459530_PROLOGUE: [u8; 6] = [0x8B, 0x44, 0x24, 0x04, 0x8B, 0x10];

const SP_5D20D4_CONT: usize = 0x005D_20DC;

// Entity mesh/lod null `[esi]` deref guard (`0x005D20D4`: `mov eax, [esi]; mov ecx, [eax+0xc]; add esp, 8` -> `0x005D2102`)
const SP_5D20D4_GUARD: usize = 0x005D_20D4;

const SP_5D20D4_PROLOGUE: [u8; 8] = [0x8B, 0x06, 0x8B, 0x48, 0x0C, 0x83, 0xC4, 0x08];

const SP_5D20D4_SKIP: usize = 0x005D_2102;

const SP_89DDF2_CONT: usize = 0x0089_DDF8;

// Entity `[esi+0x7c]` / `eax` null deref guard (`0x0089DDF2`: `mov edx, [esi+0x7c]; mov ecx, [edx+0xc]` -> `0x0089DE59`)
const SP_89DDF2_GUARD: usize = 0x0089_DDF2;

const SP_89DDF2_PROLOGUE: [u8; 6] = [0x8B, 0x56, 0x7C, 0x8B, 0x4A, 0x0C];

#[repr(align(16))]
pub(super) struct DummyShaderParams(pub [u8; 256]);

pub(super) static DUMMY_SHADER_PARAMS: DummyShaderParams = DummyShaderParams([0; 256]);

const SP_89DDF2_SKIP: usize = 0x0089_DE59;

const SP_8A4292_CONT: usize = 0x008A_4299;

// Entity `[edx+8]` null array guard (`0x008A4292`: `mov eax, [edx+8]; mov cl, [eax+ecx*4+0x10]` -> `0x008A42C6`)
const SP_8A4292_GUARD: usize = 0x008A_4292;

const SP_8A4292_PROLOGUE: [u8; 7] = [0x8B, 0x42, 0x08, 0x8A, 0x4C, 0x88, 0x10];

const SP_8A4292_SKIP: usize = 0x008A_42C6;

const SP_4B86B3_DONE: usize = 0x004B_86C7;

// SP ResourceManager sync-wait spin-loop timeout (`0x004B86B3`: `cmp byte [esp+0x15], 0; je 0x4b86c7`)
// Prevents permanent main-thread deadlock when a missing/failed BFBC1 resource never sets `[esi+0x25] & 4`.
const SP_4B86B3_GUARD: usize = 0x004B_86B3;

const SP_4B86B3_PROLOGUE: [u8; 7] = [0x80, 0x7C, 0x24, 0x15, 0x00, 0x74, 0x0D];

const SP_AI_ESI14_CONT: usize = 0x005A_CE5C;

// SP null `esi` deref (`0x005ACE2A: je 0x5ace57` falls into `mov ecx, [esi+0x14]`!)
const SP_AI_ESI14_GUARD: usize = 0x005A_CE57;

const SP_AI_ESI14_PROLOGUE: [u8; 5] = [0x8B, 0x4E, 0x14, 0x85, 0xC9];

const SP_AI_ESI14_SKIP: usize = 0x005A_CE9B;

const SP_ARR10_CONT: usize = 0x006E_C8B7;

const SP_ARR10_EXIT: usize = 0x006E_C987;

// SP null data-array (`ecx == 0x10`) guard (`0x006EC8B1`: `mov ecx, [esp+0x18]; mov edx, [ecx]`)
const SP_ARR10_GUARD: usize = 0x006E_C8B1;

const SP_ARR10_PROLOGUE: [u8; 6] = [0x8B, 0x4C, 0x24, 0x18, 0x8B, 0x11];

const SP_B85900_CONT: usize = 0x00B8_5905;

// Null-this guard on `0x00B85900` (`push esi; mov esi, ecx; push 0` -> `mov byte ptr [esi+4], 1`)
const SP_B85900_GUARD: usize = 0x00B8_5900;

const SP_B85900_PROLOGUE: [u8; 5] = [0x56, 0x8B, 0xF1, 0x6A, 0x00];

const SP_B85920_CONT: usize = 0x00B8_5929;

// Symmetric unlock null-this guard on `0x00B85920` (`mov byte ptr [ecx+4], 0; mov ecx, 0x1879380; jmp 0x508f80`)
const SP_B85920_GUARD: usize = 0x00B8_5920;

const SP_B85920_PROLOGUE: [u8; 9] = [0xC6, 0x41, 0x04, 0x00, 0xB9, 0x80, 0x93, 0x87, 0x01];

const SP_BB15D2_CONT: usize = 0x00BB_15D7;

// Renderer post-pass `[ebp+0x70]` null guard (`0x00BB15D2`: `mov ecx, [ebp+0x70]; mov eax, [ecx]` -> `0x00BB160C`)
const SP_BB15D2_GUARD: usize = 0x00BB_15D2;

const SP_BB15D2_PROLOGUE: [u8; 5] = [0x8B, 0x4D, 0x70, 0x8B, 0x01];

const SP_BB15D2_SKIP: usize = 0x00BB_160C;

const SP_BB19ED_CONT: usize = 0x00BB_19F2;

// Renderer post-pass `[edi+0x70]` null guard #2 (`0x00BB19ED`: `mov ecx, [edi+0x70]; mov edx, [ecx]` -> `0x00BB1A04`)
const SP_BB19ED_GUARD: usize = 0x00BB_19ED;

const SP_BB19ED_PROLOGUE: [u8; 5] = [0x8B, 0x4F, 0x70, 0x8B, 0x11];

const SP_BB19ED_SKIP: usize = 0x00BB_1A04;

const SP_BB48D0_CONT: usize = 0x00BB_48D6;

// Null-this lookup guard on `0x00BB48D0` (called between `0x00B85900` lock and `0x00B85920` unlock)
const SP_BB48D0_GUARD: usize = 0x00BB_48D0;

const SP_BB48D0_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];

const SP_BB5830_CONT: usize = 0x00BB_5836;

// Null-this lookup guard on `0x00BB5830` (2-arg twin of `0x00BB48D0`, `ret 8`)
const SP_BB5830_GUARD: usize = 0x00BB_5830;

const SP_BB5830_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];

#[cfg(target_arch = "x86")]
type VoF495B0Fn = unsafe extern "fastcall" fn(usize, usize, u8);

#[cfg(target_arch = "x86")]
static ORIG_VO_F495B0: OnceLock<VoF495B0Fn> = OnceLock::new();

// Audio/VO `0x00F495B0` invalid-this SEH guard (`cmp byte ptr [esp+4], 0; movss xmm0, [ecx+4]`, `ret 4`)
const SP_F495B0_GUARD: usize = 0x00F4_95B0;

const SP_F495B0_PROLOGUE: [u8; 5] = [0x80, 0x7C, 0x24, 0x04, 0x00];

const SP_LOOP_RECURSION_GUARD: usize = 0x00F5_A440;

const SP_LOOP_RECURSION_PROLOGUE: [u8; 7] = [0x8B, 0x4E, 0x14, 0x80, 0x79, 0x1A, 0x00];

const SP_LOOP_RECURSION_SKIP: usize = 0x00F5_A466;

const SP_REFCOUNT_INC_CONT: usize = 0x00A3_26E3;

// Null refcount increment guard (`0x00A326DC`: `mov eax, esi; mov ecx, 1; lock xadd [eax], ecx`)
const SP_REFCOUNT_INC_GUARD: usize = 0x00A3_26DC;

const SP_REFCOUNT_INC_PROLOGUE: [u8; 7] = [0x8B, 0xC6, 0xB9, 0x01, 0x00, 0x00, 0x00];

const SP_REFCOUNT_INC_SKIP: usize = 0x00A3_26E7;

const SP_STATE_TABLE_CONT: usize = 0x0079_C156;

// ClientSoldierEntity empty anim-state table guard (`0x0079C150`: `edi == 0` -> skip to `0x0079C1E0`)
const SP_STATE_TABLE_GUARD: usize = 0x0079_C150;

const SP_STATE_TABLE_PROLOGUE: [u8; 6] = [0x8B, 0x86, 0xD0, 0x03, 0x00, 0x00];

const SP_STATE_TABLE_SKIP: usize = 0x0079_C1E0;

// Voice-over walk null-object / null-blueprint-object guard (prevents 0x006EA3F0 crash on WW2 kits)
const VO_WALK: usize = 0x006E_A340;

const VO_WALK_PROLOGUE: [u8; 7] = [0x83, 0xEC, 0x24, 0xC6, 0x04, 0x24, 0x00];

// Character physics clear on a null body (`0x00AF82B0`: `mov eax, [ecx+0x44]; mov dword [eax+0x24], 0; ret 4`).
// Every era (round BOT-MODES-2, brought to main by EXIT-CRASH-FIX): BFBC2's server soldier destructor (`0x006C479D`)
// passes `[soldier+0x120]` unchecked, and a soldier whose constructor faulted (a bot spawned before the human's team
// join, EXIT-CRASH-RE) has it 0 at level teardown. A seatbelt: with the spawn gate its exit count must be 0.
const SP_AF82B0_GUARD: usize = 0x00AF_82B0;

const SP_AF82B0_PROLOGUE: [u8; 10] = [0x8B, 0x41, 0x44, 0xC7, 0x40, 0x24, 0x00, 0x00, 0x00, 0x00];

// The server soldier destructor's `+0x90` list walk (`0x006C47FC`: `mov eax, [esi+0x90]; mov edi, [eax]`), every
// era (round EXIT-CRASH-FIX): the same half-built soldier has `+0x90` = 0 and faulted at `0x006C4802` at level
// teardown in every bot session whose first spawn wave faulted (EXIT-CRASH-RE). A null or low list skips to
// `0x006C4824`, the original's own empty-list exit; else `mov edi, [eax]` and on at `0x006C4804`. A seatbelt like
// the one above: its exit count must be 0.
const SP_6C47FC_GUARD: usize = 0x006C_47FC;

const SP_6C47FC_PROLOGUE: [u8; 8] = [0x8B, 0x86, 0x90, 0x00, 0x00, 0x00, 0x8B, 0x38];

const SP_6C47FC_CONT: usize = 0x006C_4804;

const SP_6C47FC_SKIP: usize = 0x006C_4824;

#[cfg(target_arch = "x86")]
type VoWalkFn = unsafe extern "cdecl" fn(*mut c_void, *mut c_void, *mut c_void);

#[cfg(target_arch = "x86")]
unsafe extern "cdecl" fn detour_vo_walk(object: *mut c_void, a: *mut c_void, b: *mut c_void) {
    if object.is_null() {
        super::hits::note_hit(detour_vo_walk as *const () as usize);
        return;
    }
    let vtbl = unsafe { *(object as *const *const usize) };
    if !vtbl.is_null() {
        let get_type: GetTypeFn = unsafe { std::mem::transmute(*vtbl.add(2)) };
        let ty = unsafe { get_type(object, std::ptr::null_mut()) };
        if !ty.is_null() {
            let is_kind: IsKindOfFn = unsafe { std::mem::transmute(IS_KIND_OF) };
            if unsafe { is_kind(ty, std::ptr::null_mut(), REF_OBJECT_DATA_TYPE as *mut c_void) } {
                let bp = unsafe { *((object as usize + 0x78) as *const usize) };
                if bp == 0 || unsafe { *((bp + 0x50) as *const usize) } == 0 {
                    super::hits::note_hit(detour_vo_walk as *const () as usize);
                    return;
                }
            }
        }
    }
    if let Some(&orig) = ORIG_VO_WALK.get() {
        unsafe { orig(object, a, b) };
    }
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_4b86b3_guard_entry() {
    std::arch::naked_asm!(
        "cmp byte ptr [esp + 0x15], 0",
        "je 3f",
        // DICE waits for the load without a bound; the guard bounds it at 1000 yields (HK0: 15 returned slow but
        // legitimate loads unresolved) and counts the time-outs that remain
        "push ebx",
        "mov ebx, 1000",
        "2:",
        "mov eax, 0x00509140",
        "call eax",
        "test byte ptr [esi + 0x25], 4",
        "jnz 4f",
        "dec ebx",
        "jnz 2b",
        "call {hit}",
        "4:",
        "pop ebx",
        "3:",
        "push {done}",
        "ret",
        done = const SP_4B86B3_DONE,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_459530_guard_entry() {
    std::arch::naked_asm!(
        "mov eax, dword ptr [esp + 4]",
        "cmp eax, 0x1000",
        "jbe 2f",
        "mov edx, dword ptr [eax]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "xor edx, edx",
        "push {cont}",
        "ret",
        cont = const SP_459530_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_5d20d4_guard_entry() {
    std::arch::naked_asm!(
        "mov eax, dword ptr [esi]",
        "add esp, 8",
        "test eax, eax",
        "jz 2f",
        "mov ecx, dword ptr [eax + 0xc]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_5D20D4_CONT,
        skip = const SP_5D20D4_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_89ddf2_guard_entry() {
    std::arch::naked_asm!(
        "mov edx, dword ptr [esi + 0x7c]",
        "test edx, edx",
        "jz 2f",
        "test eax, eax",
        "jz 2f",
        "mov ecx, dword ptr [edx + 0xc]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_89DDF2_CONT,
        skip = const SP_89DDF2_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_8a4292_guard_entry() {
    std::arch::naked_asm!(
        "test edx, edx",
        "jz 2f",
        "mov eax, dword ptr [edx + 8]",
        "test eax, eax",
        "jz 2f",
        "mov cl, byte ptr [eax + ecx * 4 + 0x10]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_8A4292_CONT,
        skip = const SP_8A4292_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_ai_esi14_guard_entry() {
    std::arch::naked_asm!(
        "test esi, esi",
        "jz 2f",
        "mov ecx, dword ptr [esi + 0x14]",
        "test ecx, ecx",
        "jz 2f",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_AI_ESI14_CONT,
        skip = const SP_AI_ESI14_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_arr10_guard_entry() {
    std::arch::naked_asm!(
        "mov ecx, dword ptr [esp + 0x18]",
        "cmp ecx, 0x1000",
        "jbe 2f",
        "mov edx, dword ptr [ecx]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {exit}",
        "ret",
        cont = const SP_ARR10_CONT,
        exit = const SP_ARR10_EXIT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_b85900_guard_entry() {
    std::arch::naked_asm!(
        "test ecx, ecx",
        "jz 2f",
        "push esi",
        "mov esi, ecx",
        "push 0",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "ret",
        cont = const SP_B85900_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_bb48d0_guard_entry() {
    std::arch::naked_asm!(
        "test ecx, ecx",
        "jz 2f",
        "push ebp",
        "mov ebp, esp",
        "and esp, -16",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "lea eax, [{dummy}]",
        "ret 4",
        cont = const SP_BB48D0_CONT,
        dummy = sym DUMMY_SHADER_PARAMS,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_bb5830_guard_entry() {
    std::arch::naked_asm!(
        "test ecx, ecx",
        "jz 2f",
        "push ebp",
        "mov ebp, esp",
        "and esp, -16",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "lea eax, [{dummy}]",
        "ret 8",
        cont = const SP_BB5830_CONT,
        dummy = sym DUMMY_SHADER_PARAMS,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_sp_f495b0(this: usize, edx: usize, flag: u8) {
    let Some(&orig) = ORIG_VO_F495B0.get() else {
        return;
    };
    if super::seh::call(
        || {
            unsafe { orig(this, edx, flag) };
            0
        },
        None,
    )
    .is_err()
    {
        super::hits::note_site(SP_F495B0_GUARD);
    }
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_b85920_guard_entry() {
    std::arch::naked_asm!(
        "test ecx, ecx",
        "jz 2f",
        "mov byte ptr [ecx + 4], 0",
        "mov ecx, 0x01879380",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "ret",
        cont = const SP_B85920_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_bb15d2_guard_entry() {
    std::arch::naked_asm!(
        "mov ecx, dword ptr [ebp + 0x70]",
        "test ecx, ecx",
        "jz 2f",
        "mov eax, dword ptr [ecx]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_BB15D2_CONT,
        skip = const SP_BB15D2_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_bb19ed_guard_entry() {
    std::arch::naked_asm!(
        "mov ecx, dword ptr [edi + 0x70]",
        "test ecx, ecx",
        "jz 2f",
        "mov edx, dword ptr [ecx]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_BB19ED_CONT,
        skip = const SP_BB19ED_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_loop_recursion_guard_entry() {
    std::arch::naked_asm!(
        "call {hit}",
        "push {skip}",
        "ret",
        skip = const SP_LOOP_RECURSION_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_refcount_inc_guard_entry() {
    std::arch::naked_asm!(
        "mov eax, esi",
        "mov ecx, 1",
        "test eax, eax",
        "jz 2f",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_REFCOUNT_INC_CONT,
        skip = const SP_REFCOUNT_INC_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_state_table_guard_entry() {
    std::arch::naked_asm!(
        "test edi, edi",
        "jz 2f",
        "mov eax, dword ptr [esi + 0x3d0]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_STATE_TABLE_CONT,
        skip = const SP_STATE_TABLE_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

/// The whole function, with the body and its `+0x44` pointer checked first (a null one is counted and skipped).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_af82b0_guard_entry() {
    std::arch::naked_asm!(
        "cmp ecx, 0x10000",
        "jb 82f",
        "mov eax, dword ptr [ecx + 0x44]",
        "cmp eax, 0x10000",
        "jb 82f",
        "mov dword ptr [eax + 0x24], 0",
        "2:",
        "ret 4",
        "82:",
        "call {hit}",
        "jmp 2b",
        hit = sym super::hits::opfor_guard_hit,
    );
}

/// The soldier destructor's `+0x90` list load, with a null or low list counted and skipped to the empty-list exit.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn sp_6c47fc_guard_entry() {
    std::arch::naked_asm!(
        "mov eax, dword ptr [esi + 0x90]",
        "cmp eax, 0x10000",
        "jb 2f",
        "mov edi, dword ptr [eax]",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SP_6C47FC_CONT,
        skip = const SP_6C47FC_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

pub(super) unsafe fn install(mode: ModeId) -> usize {
    let mut installed = 0usize;
    let is_console_port = matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1);
    let is_bfbc1 = mode == ModeId::Bfbc1;
    #[cfg(target_arch = "x86")]
    {
        // every era (OPFOR installs it unconditionally): the BFBC2-era Onslaught console ports need it
        if let Some(tramp) =
            unsafe { crate::hooks::install_detour(VO_WALK, &VO_WALK_PROLOGUE, detour_vo_walk as *const c_void) }
        {
            let _ = ORIG_VO_WALK.set(unsafe { std::mem::transmute::<*const c_void, VoWalkFn>(tramp) });
            installed += 1;
        }
        // every era (EXIT-CRASH-FIX): the server soldier destructor 0x006C46A0 on a half-built soldier at level
        // teardown; seatbelts behind the bots' spawn gate (crates/opfor-bots, opfor_nemesis.rs)
        if unsafe {
            crate::hooks::install_detour(
                SP_AF82B0_GUARD,
                &SP_AF82B0_PROLOGUE,
                sp_af82b0_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_6C47FC_GUARD,
                &SP_6C47FC_PROLOGUE,
                sp_6c47fc_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if !is_console_port {
            return installed;
        }
        if !is_bfbc1 {
            return installed;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_STATE_TABLE_GUARD,
                &SP_STATE_TABLE_PROLOGUE,
                sp_state_table_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_LOOP_RECURSION_GUARD,
                &SP_LOOP_RECURSION_PROLOGUE,
                sp_loop_recursion_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_REFCOUNT_INC_GUARD,
                &SP_REFCOUNT_INC_PROLOGUE,
                sp_refcount_inc_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_BB15D2_GUARD,
                &SP_BB15D2_PROLOGUE,
                sp_bb15d2_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_BB19ED_GUARD,
                &SP_BB19ED_PROLOGUE,
                sp_bb19ed_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_B85900_GUARD,
                &SP_B85900_PROLOGUE,
                sp_b85900_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_B85920_GUARD,
                &SP_B85920_PROLOGUE,
                sp_b85920_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_BB48D0_GUARD,
                &SP_BB48D0_PROLOGUE,
                sp_bb48d0_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_BB5830_GUARD,
                &SP_BB5830_PROLOGUE,
                sp_bb5830_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(SP_F495B0_GUARD, &SP_F495B0_PROLOGUE, detour_sp_f495b0 as *const c_void)
        } {
            let _ = ORIG_VO_F495B0.set(unsafe { std::mem::transmute::<*const c_void, VoF495B0Fn>(tramp) });
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_ARR10_GUARD,
                &SP_ARR10_PROLOGUE,
                sp_arr10_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_AI_ESI14_GUARD,
                &SP_AI_ESI14_PROLOGUE,
                sp_ai_esi14_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_459530_GUARD,
                &SP_459530_PROLOGUE,
                sp_459530_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_5D20D4_GUARD,
                &SP_5D20D4_PROLOGUE,
                sp_5d20d4_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_89DDF2_GUARD,
                &SP_89DDF2_PROLOGUE,
                sp_89ddf2_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_8A4292_GUARD,
                &SP_8A4292_PROLOGUE,
                sp_8a4292_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SP_4B86B3_GUARD,
                &SP_4B86B3_PROLOGUE,
                sp_4b86b3_guard_entry as *const c_void,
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
