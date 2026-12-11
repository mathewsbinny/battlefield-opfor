//! GFX-01 / GFX-01b: the ported eras' renderer setting stays `auto`, which the game resolves to Dx11, then Dx10,
//! then Dx9; a Dx9 the player chose is kept and noticed. The rules are `opfor_vfs::gfx`; this applies them to an
//! era's `settings.ini` when the host prepares the era's folder, before the game reads it. The GPU probe only
//! predicts the renderer for the log and the notice; nothing is written from it.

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
/// the base game's): a ported era's missing, invalid or first-use Dx9 value becomes `auto`; the renderer `auto`
/// resolves to is logged; a Dx9 run of a ported era (or of BFBC2's folder with the Onslaught levels installed) is
/// logged with the notice.
pub fn apply(settings_ini: &Path, mode: ModeId, fresh: bool, onslaught: bool) {
    let Ok(text) = std::fs::read_to_string(settings_ini) else {
        return;
    };
    let mut setting = gfx::read_dx_setting(&text);
    let ported = gfx::is_ported_era(mode);
    if ported && let Some(v) = gfx::ported_dx_policy(&setting, fresh) {
        let tmp = settings_ini.with_extension("ini.tmp");
        let written = std::fs::write(&tmp, gfx::write_dx_setting(&text, v))
            .and_then(|()| std::fs::rename(&tmp, settings_ini));
        match written {
            Ok(()) => {
                crate::log_line(&format!(
                    "gfx: {mode:?} DxVersion {setting:?} -> {v} (GFX-01: auto, Dx11 first, then Dx10, then Dx9)"
                ));
                setting = DxSetting::Auto;
            }
            Err(e) => crate::log_line(&format!("gfx: write {}: {e}", settings_ini.display())),
        }
    }
    let gpu = if ported || setting == DxSetting::Dx9 {
        gpu()
    } else {
        None
    };
    if ported {
        crate::log_line(&format!(
            "gfx: {mode:?} DxVersion {setting:?}: the game tries {:?}; expected renderer {:?}",
            gfx::renderer_order(&setting),
            gfx::resolve_renderer(&setting, gpu)
        ));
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
    fn gfx01b_apply_keeps_ported_eras_on_auto_and_bfbc2_unchanged() {
        let dir = std::env::temp_dir().join(format!("opfor-gfx01b-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let ini = dir.join("settings.ini");
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        // BFBC2: never changed, whatever it says
        std::fs::write(
            &ini,
            "[Graphics]
DxVersion=9
",
        )
        .unwrap();
        apply(&ini, ModeId::Bfbc2, true, false);
        assert_eq!(
            read(&ini),
            "[Graphics]
DxVersion=9
"
        );
        // a ported era's auto is left exactly as it is (no explicit 11 / 10)
        std::fs::write(
            &ini,
            "[Graphics]
DxVersion=auto
Fov=55
",
        )
        .unwrap();
        apply(&ini, ModeId::Bf1943, true, false);
        assert_eq!(
            read(&ini),
            "[Graphics]
DxVersion=auto
Fov=55
"
        );
        // a Dx9 copied in on first use becomes auto
        std::fs::write(
            &ini,
            "[Graphics]
DxVersion=9
Fov=55
",
        )
        .unwrap();
        apply(&ini, ModeId::Bf1943, true, false);
        assert_eq!(
            read(&ini),
            "[Graphics]
DxVersion=auto
Fov=55
"
        );
        // an invalid value and a missing key become auto
        std::fs::write(
            &ini,
            "[Graphics]
DxVersion=dx11
",
        )
        .unwrap();
        apply(&ini, ModeId::Bfbc1, false, false);
        assert_eq!(gfx::read_dx_setting(&read(&ini)), DxSetting::Auto);
        std::fs::write(
            &ini,
            "[Graphics]
Fov=55
",
        )
        .unwrap();
        apply(&ini, ModeId::Bfbc1, false, false);
        assert_eq!(
            read(&ini),
            "[Graphics]
Fov=55
DxVersion=auto
"
        );
        // the player's later Dx9, 10 and 11 are kept
        for v in ["9", "10", "11"] {
            let text = format!(
                "[Graphics]
DxVersion={v}
"
            );
            std::fs::write(&ini, &text).unwrap();
            apply(&ini, ModeId::Bfbc1, false, false);
            assert_eq!(read(&ini), text);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
