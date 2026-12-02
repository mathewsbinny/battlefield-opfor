//! `render` subsystem compatibility guards for `opfor-host`.
#![allow(dead_code, non_snake_case, unused_imports)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use opfor_vfs::ModeId;

use super::*;

#[cfg(target_arch = "x86")]
#[unsafe(no_mangle)]
static mut G_PS_BIND_BACK: usize = 0;

#[cfg(target_arch = "x86")]
#[unsafe(no_mangle)]
static mut G_VS_BIND_BACK: usize = 0;

// D3D11 SRV texture-binding guards (prevents d3d11.dll crash when a ported map binds a stale SRV)
const PS_BIND: usize = 0x009B_C68E;

const PS_BIND_PROLOGUE: [u8; 5] = [0x8B, 0x17, 0x8B, 0x52, 0x20];

// Direct Dx11Renderer::setPixelShaderTexture SRV bind guard (`0x009F494B`:
// `mov edx, [ecx + eax*4 + 0x40]; mov eax, [esi + 0x778]` before direct `PSSetShaderResources`
// at `0x009F496B`, used by shadow cascade / lighting binds that bypass `PS_BIND`).
const PS_TEX_BIND: usize = 0x009F_494B;

const PS_TEX_BIND_CONT: usize = 0x009F_4955;

const PS_TEX_BIND_PROLOGUE: [u8; 10] = [0x8B, 0x54, 0x81, 0x40, 0x8B, 0x86, 0x78, 0x07, 0x00, 0x00];

const RENDER_9A12C0_CONT: usize = 0x009A_12C8;

// Renderer state-stack popState empty/null guard (`0x009A12C0`, paired with `0x00A13FCE` skip)
const RENDER_9A12C0_GUARD: usize = 0x009A_12C0;

const RENDER_9A12C0_PROLOGUE: [u8; 8] = [0x8B, 0x41, 0x30, 0x8B, 0x08, 0x8B, 0x14, 0x88];

const RENDER_A073E7_CONT: usize = 0x00A0_73F1;

// Renderer `[ebp+4]` null guard (`0x00A073E7`: `mov eax, [ebp+4]; cmp byte ptr [eax+0xdf], 0`)
const RENDER_A073E7_GUARD: usize = 0x00A0_73E7;

const RENDER_A073E7_PROLOGUE: [u8; 10] = [0x8B, 0x45, 0x04, 0x80, 0xB8, 0xDF, 0x00, 0x00, 0x00, 0x00];

const RENDER_A13FCE_CONT: usize = 0x00A1_3FD6;

// Renderer null `[ebp+8]` state-cache guard at `0x00A13FCE` (skips lock/get/unlock/bind block -> `0x00A14000`)
const RENDER_A13FCE_GUARD: usize = 0x00A1_3FCE;

const RENDER_A13FCE_LOCK_FN: usize = 0x00B8_5900;

const RENDER_A13FCE_PROLOGUE: [u8; 8] = [0x8B, 0x4D, 0x08, 0xE8, 0x2A, 0x19, 0x17, 0x00];

const RENDER_A13FCE_SKIP: usize = 0x00A1_4000;

const RENDER_CMD_SUBMIT_CONT: usize = 0x009C_BEE5;

// Render command-buffer submit null-arg0 guard (`0x009CBEE0`, `ret 8`)
const RENDER_CMD_SUBMIT_GUARD: usize = 0x009C_BEE0;

const RENDER_CMD_SUBMIT_PROLOGUE: [u8; 5] = [0x83, 0x79, 0x14, 0x40, 0x56];

const RENDER_PARAM_CONT: usize = 0x0098_BD72;

// Renderer shader/env param null-ptr guard (`0x0098BD66`: `mov eax, [esp+0x18]; movups xmm1, [eax+0x10]; movups xmm0, [edx+8]`)
const RENDER_PARAM_GUARD: usize = 0x0098_BD66;

const RENDER_PARAM_PROLOGUE: [u8; 12] = [
    0x8B, 0x44, 0x24, 0x18, 0x0F, 0x10, 0x48, 0x10, 0x0F, 0x10, 0x42, 0x08,
];

const RENDER_TARGET_RESIZE_CONT: usize = 0x009C_10A7;

// RenderTarget::resize(w, h) null-this guard (`0x009C10A0`, `ret 8`)
const RENDER_TARGET_RESIZE_GUARD: usize = 0x009C_10A0;

const RENDER_TARGET_RESIZE_PROLOGUE: [u8; 7] = [0x8B, 0x44, 0x24, 0x04, 0x56, 0x8B, 0xF1];

const RENDER_TEX_SLOT_CONT: usize = 0x009A_00EB;

// Renderer unbound engine-texture slot null guard (`0x009A00E4`: `test byte ptr [ecx+0x3c5], 0x10` -> `[eax+0x38]`)
const RENDER_TEX_SLOT_GUARD: usize = 0x009A_00E4;

const RENDER_TEX_SLOT_PROLOGUE: [u8; 7] = [0xF6, 0x81, 0xC5, 0x03, 0x00, 0x00, 0x10];

const RENDER_TEX_SLOT_SKIP: usize = 0x009A_0141;

const SHADER_DB_LOOKUP_CONT: usize = 0x009C_28AE;

// ShaderDatabase lookup null-table guard (`0x009C28A9`: `mov ecx, [esi+0xc]; or edx, eax`)
const SHADER_DB_LOOKUP_GUARD: usize = 0x009C_28A9;

const SHADER_DB_LOOKUP_PROLOGUE: [u8; 5] = [0x8B, 0x4E, 0x0C, 0x0B, 0xD0];

const SHADER_DB_LOOKUP_SKIP: usize = 0x009C_28CE;

const VS_BIND: usize = 0x009B_C661;

const VS_BIND_PROLOGUE: [u8; 5] = [0x8B, 0x17, 0x8B, 0x52, 0x64];

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn ps_bind_entry() {
    std::arch::naked_asm!(
        "pushad",
        "pushfd",
        "push edi",
        "push 0x21C",
        "push 0x214",
        "push 0x144",
        "push ebx",
        "call {check}",
        "add esp, 20",
        "popfd",
        "popad",
        "jmp dword ptr [{back}]",
        check = sym opfor_check_views_ps,
        back = sym G_PS_BIND_BACK,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn ps_tex_bind_entry() {
    std::arch::naked_asm!(
        "mov edx, dword ptr [ecx + eax*4 + 0x40]",
        "mov eax, dword ptr [esi + 0x778]",
        "test edx, edx",
        "jz 2f",
        "push eax",
        "push ecx",
        "push edx",
        "push eax",
        "push edx",
        "call {check}",
        "add esp, 8",
        "test eax, eax",
        "pop edx",
        "pop ecx",
        "pop eax",
        "jnz 2f",
        "xor edx, edx",
        "call {hit}",
        "2:",
        "push {cont}",
        "ret",
        check = sym opfor_check_single_view,
        hit = sym super::hits::opfor_guard_hit,
        cont = const PS_TEX_BIND_CONT,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn render_9a12c0_guard_entry() {
    std::arch::naked_asm!(
        "mov eax, dword ptr [ecx + 0x30]",
        "mov ecx, dword ptr [eax]",
        "test ecx, ecx",
        "jz 2f",
        "mov edx, dword ptr [eax + ecx * 4]",
        "test edx, edx",
        "jz 3f",
        "push {cont}",
        "ret",
        "3:",
        "dec ecx",
        "mov dword ptr [eax], ecx",
        "2:",
        "call {hit}",
        "ret",
        cont = const RENDER_9A12C0_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}


#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn render_a073e7_guard_entry() {
    std::arch::naked_asm!(
        "mov eax, dword ptr [ebp + 4]",
        "test eax, eax",
        "jz 2f",
        "cmp byte ptr [eax + 0xdf], 0",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "xor eax, eax",
        "push {cont}",
        "ret",
        cont = const RENDER_A073E7_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn render_a13fce_guard_entry() {
    std::arch::naked_asm!(
        "mov ecx, dword ptr [ebp + 8]",
        "test ecx, ecx",
        "jz 2f",
        "mov eax, {lock_fn}",
        "call eax",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        lock_fn = const RENDER_A13FCE_LOCK_FN,
        cont = const RENDER_A13FCE_CONT,
        skip = const RENDER_A13FCE_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn render_cmd_submit_guard_entry() {
    std::arch::naked_asm!(
        "test ecx, ecx",
        "jz 2f",
        "cmp dword ptr [esp + 4], 0",
        "jz 2f",
        "cmp dword ptr [ecx + 0x14], 0x40",
        "push esi",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "ret 8",
        cont = const RENDER_CMD_SUBMIT_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn render_param_guard_entry() {
    std::arch::naked_asm!(
        "mov eax, dword ptr [esp + 0x18]",
        "xorps xmm1, xmm1",
        "test eax, eax",
        "jz 82f",
        "movups xmm1, xmmword ptr [eax + 0x10]",
        "2:",
        "xorps xmm0, xmm0",
        "test edx, edx",
        "jz 83f",
        "movups xmm0, xmmword ptr [edx + 8]",
        "3:",
        "push {cont}",
        "ret",
        "82:",
        "call {hit}",
        "jmp 2b",
        "83:",
        "call {hit}",
        "jmp 3b",
        cont = const RENDER_PARAM_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn render_target_resize_guard_entry() {
    std::arch::naked_asm!(
        "test ecx, ecx",
        "jz 2f",
        "mov eax, dword ptr [esp + 4]",
        "push esi",
        "mov esi, ecx",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "ret 8",
        cont = const RENDER_TARGET_RESIZE_CONT,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn render_tex_slot_guard_entry() {
    std::arch::naked_asm!(
        "test eax, eax",
        "jz 2f",
        "test byte ptr [ecx + 0x3c5], 0x10",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const RENDER_TEX_SLOT_CONT,
        skip = const RENDER_TEX_SLOT_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn shader_db_lookup_guard_entry() {
    std::arch::naked_asm!(
        "test esi, esi",
        "jz 2f",
        "mov ecx, dword ptr [esi + 0xc]",
        "or edx, eax",
        "push {cont}",
        "ret",
        "2:",
        "call {hit}",
        "push {skip}",
        "ret",
        cont = const SHADER_DB_LOOKUP_CONT,
        skip = const SHADER_DB_LOOKUP_SKIP,
        hit = sym super::hits::opfor_guard_hit,
    );
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn vs_bind_entry() {
    std::arch::naked_asm!(
        "pushad",
        "pushfd",
        "push 0x218",
        "push 0x210",
        "push 0xC4",
        "push ebx",
        "call {check}",
        "add esp, 16",
        "popfd",
        "popad",
        "jmp dword ptr [{back}]",
        check = sym opfor_check_views,
        back = sym G_VS_BIND_BACK,
    );
}

pub(super) unsafe fn install(mode: ModeId) -> usize {
    let mut installed = 0usize;
    let is_console_port = matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1);
    let is_bfbc1 = mode == ModeId::Bfbc1;
    #[cfg(target_arch = "x86")]
    {
        // every era (OPFOR installs both unconditionally): the BFBC2-era Onslaught console ports need them
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(PS_BIND, &PS_BIND_PROLOGUE, ps_bind_entry as *const c_void)
        } {
            unsafe { G_PS_BIND_BACK = tramp as usize };
            installed += 1;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(VS_BIND, &VS_BIND_PROLOGUE, vs_bind_entry as *const c_void)
        } {
            unsafe { G_VS_BIND_BACK = tramp as usize };
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                PS_TEX_BIND,
                &PS_TEX_BIND_PROLOGUE,
                ps_tex_bind_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if !is_console_port || !is_bfbc1 {
            return installed;
        }
        if unsafe {
            crate::hooks::install_detour(
                RENDER_PARAM_GUARD,
                &RENDER_PARAM_PROLOGUE,
                render_param_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                SHADER_DB_LOOKUP_GUARD,
                &SHADER_DB_LOOKUP_PROLOGUE,
                shader_db_lookup_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                RENDER_TEX_SLOT_GUARD,
                &RENDER_TEX_SLOT_PROLOGUE,
                render_tex_slot_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                RENDER_TARGET_RESIZE_GUARD,
                &RENDER_TARGET_RESIZE_PROLOGUE,
                render_target_resize_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                RENDER_CMD_SUBMIT_GUARD,
                &RENDER_CMD_SUBMIT_PROLOGUE,
                render_cmd_submit_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                RENDER_A073E7_GUARD,
                &RENDER_A073E7_PROLOGUE,
                render_a073e7_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                RENDER_A13FCE_GUARD,
                &RENDER_A13FCE_PROLOGUE,
                render_a13fce_guard_entry as *const c_void,
            )
        }
        .is_some()
        {
            installed += 1;
        }
        if unsafe {
            crate::hooks::install_detour(
                RENDER_9A12C0_GUARD,
                &RENDER_9A12C0_PROLOGUE,
                render_9a12c0_guard_entry as *const c_void,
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
