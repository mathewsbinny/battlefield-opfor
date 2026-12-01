//! Essential offline/AI/WW2/BFBC1 level-compatibility guards for `opfor-host`.
//!
//! Organized by Frostbite runtime subsystem:
//! - [`trie`]: Trie concurrency locking, bounds, unlink, and pool guards
//! - [`havok`]: Havok physics, destruction, StaticModelGroup, and `PartSetup` guards
//! - [`net`]: Network, ghost bitstream, loopback, and entity/component guards
//! - [`ui`]: `StrEq`, `UIIngame` Flash-ready fallback, and `ResourceManager` guards
//! - [`render`]: D3D11 SRV (`PS_BIND`/`VS_BIND`), shader, postfx, and mesh LOD guards
//! - [`vo`]: Voiceover (`VO_WALK`), audio mix, AI, blueprint, and SP mission guards

#![allow(dead_code, non_snake_case, unused_imports)]

#[cfg(target_arch = "x86")]
pub mod diag;
mod havok;
pub mod hits;
mod net;
pub mod ptr;
mod render;
#[cfg(target_arch = "x86")]
pub mod seh;
mod trie;
mod ui;
mod vo;

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use opfor_vfs::ModeId;

static D3D_LO: AtomicUsize = AtomicUsize::new(0);
static D3D_HI: AtomicUsize = AtomicUsize::new(0);
pub(super) static ORIG_NODE_WALK: OnceLock<
    unsafe extern "fastcall" fn(usize, *mut c_void, usize, usize) -> usize,
> = OnceLock::new();

#[link(name = "kernel32")]
unsafe extern "system" {
    pub(super) fn GetModuleHandleExA(flags: u32, name: *const c_void, out: *mut *mut c_void)
    -> i32;
    pub(super) fn GetModuleFileNameA(module: *mut c_void, buf: *mut u8, size: u32) -> u32;
    pub(super) fn IsBadReadPtr(ptr: *const c_void, len: usize) -> i32;
    pub(super) fn IsBadWritePtr(ptr: *mut c_void, len: usize) -> i32;
}

#[repr(C)]
pub(super) struct EaString {
    begin: *const u8,
    end: *const u8,
}

#[cfg(target_arch = "x86")]
pub(super) type LevelListWalkFn =
    unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, *mut c_void);

#[cfg(target_arch = "x86")]
pub(super) unsafe fn view_looks_live(view: usize) -> bool {
    if view < 0x10000 || (view & 3) != 0 {
        return false;
    }
    if unsafe { IsBadReadPtr(view as *const c_void, 4) } != 0 {
        return false;
    }
    let vt = unsafe { *(view as *const usize) };
    if vt < 0x10000 || (vt & 3) != 0 {
        return false;
    }
    let lo = D3D_LO.load(Ordering::Relaxed);
    let hi = D3D_HI.load(Ordering::Relaxed);
    if lo != 0 && vt >= lo && vt < hi {
        return true;
    }
    let mut m: *mut c_void = std::ptr::null_mut();
    // GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS (4) | UNCHANGED_REFCOUNT (2)
    if unsafe { GetModuleHandleExA(6, vt as *const c_void, &mut m) } == 0 || m.is_null() {
        return false;
    }
    let mut path = [0u8; 260];
    let n = unsafe { GetModuleFileNameA(m, path.as_mut_ptr(), path.len() as u32) } as usize;
    if n == 0 {
        return false;
    }
    let s = String::from_utf8_lossy(&path[..n]);
    let base = s.rsplit('\\').next().unwrap_or(&s).to_ascii_lowercase();
    if !base.starts_with("d3d1") && base != "renderdoc.dll" {
        return false;
    }
    let m_base = m as usize;
    let lfanew = unsafe { *((m_base + 0x3C) as *const u32) } as usize;
    let size_of_image = unsafe { *((m_base + lfanew + 0x50) as *const u32) } as usize;
    if lo == 0 && size_of_image > 0 {
        D3D_LO.store(m_base, Ordering::Relaxed);
        D3D_HI.store(m_base + size_of_image, Ordering::Relaxed);
        crate::log_line(&format!(
            "levelfix: D3D SRV guard locked to {base} (0x{m_base:08X}..0x{:08X})",
            m_base + size_of_image
        ));
    }
    true
}

#[cfg(target_arch = "x86")]
#[unsafe(no_mangle)]
pub(super) unsafe extern "cdecl" fn opfor_check_views(
    cache: usize,
    views_off: u32,
    first_off: u32,
    last_off: u32,
) {
    if cache < 0x10000 {
        return;
    }
    let a = unsafe { *((cache + first_off as usize) as *const u32) };
    let b = unsafe { *((cache + last_off as usize) as *const u32) };
    if a > b || b >= 128 {
        return;
    }
    let slots = (cache + views_off as usize) as *mut usize;
    for i in a..=b {
        let p = unsafe { *slots.add(i as usize) };
        if p != 0 && !unsafe { view_looks_live(p) } {
            unsafe { *slots.add(i as usize) = 0 };
        }
    }
}

#[cfg(target_arch = "x86")]
#[unsafe(no_mangle)]
pub(super) unsafe extern "cdecl" fn opfor_is_bad_ptr(p: usize) -> u32 {
    if !ptr::in_user_range(p, 4) || unsafe { IsBadReadPtr(p as *const c_void, 4) } != 0 {
        1
    } else {
        0
    }
}

#[cfg(target_arch = "x86")]
#[unsafe(no_mangle)]
pub(super) unsafe extern "cdecl" fn opfor_is_bad_pool_ptr(p: usize) -> u32 {
    if !ptr::in_user_range(p, 4) || unsafe { IsBadWritePtr(p as *mut c_void, 4) } != 0 {
        1
    } else {
        0
    }
}

#[cfg(target_arch = "x86")]
#[unsafe(no_mangle)]
pub(super) unsafe extern "cdecl" fn opfor_is_bad_write_ptr(p: usize) -> u32 {
    if p < ptr::PTR_MIN + 8
        || !ptr::in_user_range(p, 8)
        || unsafe { IsBadWritePtr(p as *mut c_void, 8) } != 0
        || unsafe { IsBadReadPtr((p - 8) as *const c_void, 8) } != 0
    {
        1
    } else {
        0
    }
}

/// Expected number of levelfix detours installed for each era (unified across `bfo-fix4` / `HK1` / `fix5` / `fix6`;
/// each installed detour registers its hit counter in [`hits`]).
#[must_use]
pub const fn expected_for(mode: ModeId) -> usize {
    match mode {
        ModeId::Bfbc1 => 277,
        ModeId::Bf1943 => 38,
        ModeId::Bfbc2 | ModeId::Vietnam => 11,
    }
}

pub unsafe fn install(mode: ModeId) -> (usize, usize) {
    // every era: OPFOR's six level-load guards / probes (diag) and the VO walk + texture binding guards (3),
    // which the BFBC2-era Onslaught console ports need as much as BF1943 and BFBC1
    // HK1b-5 removed four dead guards: 0x4BCBE7, 0x4BCB5D and 0x4C8A70 (BF1943 and BFBC1) and 0x78EDA0 (BFBC1);
    // bfo-fix4 dropped BF1943's 0x004CF9A6 guard, which sat inside the 0x004CF9A2 one; fix5 added BFBC1's
    // loading-root guard 0x0074EAB3 (D2); fix6 the HUD icon-set null-group guard 0x00F9CAA0 (both console eras)
    let expected = expected_for(mode);
    let mut installed = 0usize;
    #[cfg(target_arch = "x86")]
    {
        installed += unsafe { diag::install() };
    }
    installed += unsafe { havok::install(mode) };
    installed += unsafe { ui::install(mode) };
    installed += unsafe { vo::install(mode) };
    installed += unsafe { render::install(mode) };
    installed += unsafe { trie::install(mode) };
    installed += unsafe { net::install(mode) };
    (installed, expected)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    const SOURCES: [(&str, &str); 7] = [
        ("diag", include_str!("diag.rs")),
        ("havok", include_str!("havok.rs")),
        ("net", include_str!("net.rs")),
        ("render", include_str!("render.rs")),
        ("trie", include_str!("trie.rs")),
        ("ui", include_str!("ui.rs")),
        ("vo", include_str!("vo.rs")),
    ];

    fn ident_after<'a>(s: &'a str, prefix: &str) -> Option<(&'a str, &'a str)> {
        let rest = s.trim_start().strip_prefix(prefix)?;
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))?;
        Some((&rest[..end], &rest[end..]))
    }

    /// `const NAME: usize = 0x...;` and `const NAME: [u8; N]` of one source.
    fn consts(src: &str) -> (HashMap<&str, usize>, HashMap<&str, usize>) {
        let (mut addrs, mut lens) = (HashMap::new(), HashMap::new());
        for line in src.lines() {
            let Some((name, rest)) = ident_after(line, "const ") else {
                continue;
            };
            if let Some(v) = rest.strip_prefix(": usize = 0x") {
                let hex: String = v
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit() || *c == '_')
                    .collect();
                if let Ok(a) = usize::from_str_radix(&hex.replace('_', ""), 16) {
                    addrs.insert(name, a);
                }
            } else if let Some(v) = rest.strip_prefix(": [u8; ") {
                let n: String = v.chars().take_while(char::is_ascii_digit).collect();
                if let Ok(n) = n.parse() {
                    lens.insert(name, n);
                }
            }
        }
        (addrs, lens)
    }

    /// Every detour's patched range: `install_detour(ADDR, &PROLOGUE, ..)` and diag's `hook!(ADDR, PROLOGUE, ..)`.
    fn patched_ranges() -> Vec<(String, usize, usize)> {
        let mut out = Vec::new();
        for (file, src) in SOURCES {
            let (addrs, lens) = consts(src);
            for (marker, amp) in [("install_detour(", "&"), ("hook!(", "")] {
                for call in src.split(marker).skip(1) {
                    let Some((addr, rest)) = ident_after(call, "") else {
                        continue;
                    };
                    let rest = rest.trim_start().strip_prefix(',').unwrap_or(rest);
                    let Some((pro, _)) = ident_after(rest, amp) else {
                        continue;
                    };
                    if let (Some(&a), Some(&n)) = (addrs.get(addr), lens.get(pro)) {
                        out.push((format!("{file}::{addr}"), a, n));
                    }
                }
            }
        }
        out
    }

    /// Two detours over the same bytes: the second one's prologue can never match (the 0x004CF9A6 guard
    /// sat inside the 0x004CF9A2 one's patch; BF1943 logged levelfix 39/40).
    #[test]
    fn no_two_detours_patch_the_same_bytes() {
        let mut r = patched_ranges();
        assert!(r.len() > 250, "parsed {} detours", r.len());
        r.sort_by_key(|x| x.1);
        for w in r.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            assert!(
                a.1 + a.2 <= b.1,
                "{} (0x{:08X}+{}) overlaps {} (0x{:08X})",
                a.0,
                a.1,
                a.2,
                b.0,
                b.1
            );
        }
    }
}
