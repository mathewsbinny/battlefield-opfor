//! GFX-01: the ported eras run on Dx11 (Dx10 where the GPU lacks 11) by default; a Dx9 the player chose is kept
//! and noticed. The rules are `opfor_vfs::gfx`; this applies them to an era's `settings.ini` when the host
//! prepares the era's folder, before the game reads it.

use std::ffi::c_void;
use std::path::Path;
use std::sync::OnceLock;

use opfor_vfs::ModeId;
use opfor_vfs::gfx::{self, DxSetting, GpuDx};

/// `D3D_FEATURE_LEVEL_11_0`, `_10_1`, `_10_0`.
const FEATURE_LEVELS: [u32; 3] = [0xB000, 0xA100, 0xA000];
const D3D_DRIVER_TYPE_HARDWARE: u32 = 1;
const D3D11_SDK_VERSION: u32 = 7;
/// `DXGI_ERROR_UNSUPPORTED`: no hardware device at any of the levels asked.
const DXGI_ERROR_UNSUPPORTED: i32 = 0x887A_0004_u32 as i32;

type D3D11CreateDeviceFn = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> i32;

/// The GPU's level from a feature-level answer.
#[must_use]
pub const fn gpu_from_level(level: u32) -> Option<GpuDx> {
    match level {
        0xB000.. => Some(GpuDx::Dx11),
        0xA000..=0xAFFF => Some(GpuDx::Dx10),
        _ => None,
    }
}

/// The newest Direct3D the GPU supports: `D3D11CreateDevice` with no device out only reports the feature level
/// (no device is made). `None` when Direct3D 11's runtime is missing or the call fails another way.
fn probe() -> Option<GpuDx> {
    let h = unsafe { crate::win32::LoadLibraryA(c"d3d11.dll".as_ptr().cast()) };
    if h.is_null() {
        return None;
    }
    let p = unsafe { crate::win32::GetProcAddress(h, c"D3D11CreateDevice".as_ptr().cast()) };
    if p.is_null() {
        return None;
    }
    let create = unsafe { std::mem::transmute::<*const c_void, D3D11CreateDeviceFn>(p) };
    let mut level = 0u32;
    let hr = unsafe {
        create(
            std::ptr::null_mut(),
            D3D_DRIVER_TYPE_HARDWARE,
            std::ptr::null_mut(),
            0,
            FEATURE_LEVELS.as_ptr(),
            FEATURE_LEVELS.len() as u32,
            D3D11_SDK_VERSION,
            std::ptr::null_mut(),
            &mut level,
            std::ptr::null_mut(),
        )
    };
    match hr {
        0.. => gpu_from_level(level),
        DXGI_ERROR_UNSUPPORTED => Some(GpuDx::Dx9),
        _ => None,
    }
}

/// [`probe`], once per run.
fn gpu() -> Option<GpuDx> {
    static GPU: OnceLock<Option<GpuDx>> = OnceLock::new();
    *GPU.get_or_init(|| {
        let g = probe();
        crate::log_line(&format!("gfx: GPU's newest Direct3D {g:?}"));
        g
    })
}

/// Apply GFX-01 to an era's `settings.ini` (`fresh`: the era's folder was made this run, its settings copied from
/// the base game's): a ported era's default is written; a Dx9 run of a ported era (or of BFBC2's folder with the
/// Onslaught levels installed) is logged with the notice.
pub fn apply(settings_ini: &Path, mode: ModeId, fresh: bool, onslaught: bool) {
    let Ok(text) = std::fs::read_to_string(settings_ini) else {
        return;
    };
    let mut setting = gfx::read_dx_setting(&text);
    let gpu = if gfx::is_ported_era(mode) || setting == DxSetting::Dx9 {
        gpu()
    } else {
        None
    };
    if gfx::is_ported_era(mode)
        && let Some(v) = gfx::ported_dx_policy(&setting, gpu, fresh)
    {
        let tmp = settings_ini.with_extension("ini.tmp");
        let written = std::fs::write(&tmp, gfx::write_dx_setting(&text, v))
            .and_then(|()| std::fs::rename(&tmp, settings_ini));
        match written {
            Ok(()) => {
                crate::log_line(&format!(
                    "gfx: {mode:?} DxVersion {setting:?} -> {v} (GFX-01: the ported eras run on Dx10 / Dx11)"
                ));
                setting = gfx::read_dx_setting(&format!("[Graphics]\nDxVersion={v}\n"));
            }
            Err(e) => crate::log_line(&format!("gfx: write {}: {e}", settings_ini.display())),
        }
    }
    if gfx::runs_on_dx9(&setting, gpu)
        && let Some(notice) = gfx::dx9_notice(mode, onslaught)
    {
        crate::log_line(&format!("gfx: NOTICE {notice}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gfx01_feature_levels_map_to_the_api() {
        assert_eq!(gpu_from_level(0xB000), Some(GpuDx::Dx11));
        assert_eq!(gpu_from_level(0xB100), Some(GpuDx::Dx11));
        assert_eq!(gpu_from_level(0xA100), Some(GpuDx::Dx10));
        assert_eq!(gpu_from_level(0xA000), Some(GpuDx::Dx10));
        assert_eq!(gpu_from_level(0x9300), None);
        assert_eq!(DXGI_ERROR_UNSUPPORTED as u32, 0x887A_0004);
    }

    #[test]
    fn gfx01_apply_rewrites_a_ported_era_and_keeps_bfbc2() {
        let dir = std::env::temp_dir().join(format!("opfor-gfx01-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let ini = dir.join("settings.ini");
        // BFBC2: never changed, whatever it says
        std::fs::write(&ini, "[Graphics]\r\nDxVersion=9\r\n").unwrap();
        apply(&ini, ModeId::Bfbc2, true, false);
        assert_eq!(
            std::fs::read_to_string(&ini).unwrap(),
            "[Graphics]\r\nDxVersion=9\r\n"
        );
        // an invalid value in a ported era is never left as "no renderer"
        std::fs::write(&ini, "[Graphics]\r\nDxVersion=dx11\r\n").unwrap();
        apply(&ini, ModeId::Bf1943, false, false);
        let after = gfx::read_dx_setting(&std::fs::read_to_string(&ini).unwrap());
        assert!(matches!(
            after,
            DxSetting::Auto | DxSetting::Dx10 | DxSetting::Dx11
        ));
        // the player's later Dx9 in a ported era is kept
        std::fs::write(&ini, "[Graphics]\r\nDxVersion=9\r\n").unwrap();
        apply(&ini, ModeId::Bfbc1, false, false);
        assert_eq!(
            std::fs::read_to_string(&ini).unwrap(),
            "[Graphics]\r\nDxVersion=9\r\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
