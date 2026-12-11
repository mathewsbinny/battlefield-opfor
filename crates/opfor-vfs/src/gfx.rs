//! The Direct3D version each era runs on (GFX-01).
//!
//! The ported games (BFBC1, BF1943 and the Onslaught levels) have faithful shaders on Dx10 and Dx11 only; their Dx9
//! path still draws donor shaders until GFX-02 (the user's ruling, 2026-12-04). So (GFX-01b, the user's ruling
//! 2026-12-07: the setting stays `auto`, never an explicit 11 or 10):
//! - a ported era's `settings.ini` says `DxVersion=auto`: the host writes `auto` when the era's folder is prepared
//!   over a missing or invalid value, and over a Dx9 copied in from the base game's settings on the era's first use
//!   ([`ported_dx_policy`]); `auto` already prefers Dx11, then Dx10, then Dx9 ([`renderer_order`]);
//! - a `DxVersion` the player set later (9, 10 or 11) is kept; a Dx9 run shows [`dx9_notice`] in the Hub and the
//!   host log;
//! - BFBC2 and Vietnam are unchanged (DICE's own Dx9 path); Onslaught shares BFBC2's settings, so it is only
//!   noticed.
//!
//! The game reads `[Graphics] DxVersion` once at start-up (0x7DBD60): `auto`, else an integer 9, 10 or 11 to
//! `Render.Renderer` (spec SET-INI-2, SET-PARSE-1). `auto` leaves the renderer at `SelectedRenderer_None` (0), as
//! does any other value; the renderer start-up 0x5EF3B0 treats 0 like `Dx11` (4): it tries the Dx11 renderer
//! (0x5EED40), then Dx10 (0x5EEF60), then Dx9 (0x5EF190); `Dx10` (2, 3) starts at Dx10; `Dx9` (1) is Dx9 only.

use crate::ModeId;

/// What `[Graphics] DxVersion` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DxSetting {
    /// No `DxVersion` key, or an empty value (the game keeps its default, `auto`).
    Missing,
    Auto,
    Dx9,
    Dx10,
    Dx11,
    /// Anything else: the game selects no renderer.
    Invalid(String),
}

/// The newest Direct3D the GPU supports (from a feature-level probe).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GpuDx {
    Dx9,
    Dx10,
    Dx11,
}

/// Whether a key line `line` is `key = value` (case-insensitive key, as `GetPrivateProfileString`); its value.
fn key_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let (k, v) = line.split_once('=')?;
    k.trim().eq_ignore_ascii_case(key).then_some(v.trim())
}

/// A `[section]` header's name.
fn section_name(line: &str) -> Option<&str> {
    let t = line.trim();
    t.strip_prefix('[')?.strip_suffix(']').map(str::trim)
}

/// Read `[Graphics] DxVersion` from a `settings.ini`'s text (the game's own parse: quotes stripped, an integer).
#[must_use]
pub fn read_dx_setting(ini: &str) -> DxSetting {
    let mut in_graphics = false;
    for line in ini.lines() {
        if let Some(name) = section_name(line) {
            in_graphics = name.eq_ignore_ascii_case("Graphics");
            continue;
        }
        if !in_graphics {
            continue;
        }
        if let Some(v) = key_value(line, "DxVersion") {
            let v = v.trim_matches('"').trim();
            return match v {
                "" => DxSetting::Missing,
                _ if v.eq_ignore_ascii_case("auto") => DxSetting::Auto,
                "9" => DxSetting::Dx9,
                "10" => DxSetting::Dx10,
                "11" => DxSetting::Dx11,
                other => DxSetting::Invalid(other.to_string()),
            };
        }
    }
    DxSetting::Missing
}

/// Set `[Graphics] DxVersion` in a `settings.ini`'s text, keeping every other line and the file's line ends; the
/// key (or the section) is added when missing.
#[must_use]
pub fn write_dx_setting(ini: &str, value: &str) -> String {
    let nl = if ini.contains("\r\n") || ini.is_empty() {
        "\r\n"
    } else {
        "\n"
    };
    let mut out: Vec<String> = Vec::new();
    let mut in_graphics = false;
    let mut graphics_end: Option<usize> = None;
    let mut done = false;
    for line in ini.lines() {
        if let Some(name) = section_name(line) {
            if in_graphics && graphics_end.is_none() {
                graphics_end = Some(out.len());
            }
            in_graphics = name.eq_ignore_ascii_case("Graphics");
        } else if in_graphics && !done && key_value(line, "DxVersion").is_some() {
            out.push(format!("DxVersion={value}"));
            done = true;
            continue;
        }
        out.push(line.to_string());
    }
    if !done {
        let line = format!("DxVersion={value}");
        if let Some(at) = graphics_end {
            out.insert(at, line);
        } else if in_graphics {
            out.push(line);
        } else {
            out.push("[Graphics]".to_string());
            out.push(line);
        }
    }
    let mut s = out.join(nl);
    s.push_str(nl);
    s
}

/// The eras whose own shaders are faithful on Dx10 / Dx11 only (BFBC2 and Vietnam keep DICE's Dx9 path).
#[must_use]
pub const fn is_ported_era(mode: ModeId) -> bool {
    matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1)
}

/// The value the host writes for a ported era (GFX-01b): always `auto`, never an explicit version.
pub const PORTED_DX_VALUE: &str = "auto";

/// The renderers the game tries, in order, for a setting (0x5EF3B0): `auto`, a missing key, an invalid value
/// (all `SelectedRenderer_None`) and `11` try Dx11, then Dx10, then Dx9; `10` tries Dx10, then Dx9; `9` is Dx9 only.
#[must_use]
pub const fn renderer_order(setting: &DxSetting) -> &'static [GpuDx] {
    match setting {
        DxSetting::Dx9 => &[GpuDx::Dx9],
        DxSetting::Dx10 => &[GpuDx::Dx10, GpuDx::Dx9],
        DxSetting::Missing | DxSetting::Auto | DxSetting::Dx11 | DxSetting::Invalid(_) => {
            &[GpuDx::Dx11, GpuDx::Dx10, GpuDx::Dx9]
        }
    }
}

/// The renderer a setting ends on for a GPU whose newest Direct3D is `gpu`: the first in [`renderer_order`] the
/// GPU supports; `None` when the probe failed.
#[must_use]
pub fn resolve_renderer(setting: &DxSetting, gpu: Option<GpuDx>) -> Option<GpuDx> {
    let gpu = gpu?;
    renderer_order(setting).iter().copied().find(|r| *r <= gpu)
}

/// What the host does to a ported era's `DxVersion`: `Some(value)` to write, `None` to keep it. The value is
/// always [`PORTED_DX_VALUE`] (`auto`, which prefers Dx11, then Dx10, then Dx9):
/// - missing or an invalid value: `auto`, so the file says what the game does;
/// - `9` on the era folder's first use (copied from the base game's settings, not the player's choice for this
///   era): `auto`; a later `9` is the player's and is kept (with the notice);
/// - `auto`, `10`, `11`: kept (an explicit 10 or 11 is the player's; the game steps down by itself).
#[must_use]
pub fn ported_dx_policy(setting: &DxSetting, first_use: bool) -> Option<&'static str> {
    match setting {
        DxSetting::Missing | DxSetting::Invalid(_) => Some(PORTED_DX_VALUE),
        DxSetting::Dx9 if first_use => Some(PORTED_DX_VALUE),
        DxSetting::Dx9 | DxSetting::Dx10 | DxSetting::Dx11 | DxSetting::Auto => None,
    }
}

/// The one-line notice for an era run on Dx9 (`onslaught`: the Onslaught levels are installed, for BFBC2's
/// settings, which Onslaught shares); `None` when Dx9 is faithful there.
#[must_use]
pub fn dx9_notice(mode: ModeId, onslaught: bool) -> Option<String> {
    let what = match mode {
        ModeId::Bf1943 => "Battlefield 1943",
        ModeId::Bfbc1 => "Bad Company",
        ModeId::Bfbc2 | ModeId::Vietnam if onslaught => "the Onslaught levels",
        ModeId::Bfbc2 | ModeId::Vietnam => return None,
    };
    Some(format!(
        "Dx9 is not faithful for {what} yet (stand-in shaders); set DxVersion=auto in its settings.ini for Dx11 (Dx10 on older GPUs)."
    ))
}

/// Whether a `settings.ini`'s setting runs the game on Dx9 (for the notice): an explicit `9`, or any setting on a
/// GPU with no Direct3D 10.
#[must_use]
pub fn runs_on_dx9(setting: &DxSetting, gpu: Option<GpuDx>) -> bool {
    *setting == DxSetting::Dx9 || resolve_renderer(setting, gpu) == Some(GpuDx::Dx9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dx_version_as_the_game_does() {
        let ini =
            "[WindowSettings]\r\nWidth=1920\r\n[Graphics]\r\nEffects=high\r\nDxVersion=auto\r\n";
        assert_eq!(read_dx_setting(ini), DxSetting::Auto);
        assert_eq!(
            read_dx_setting("[graphics]\ndxversion = \"9\"\n"),
            DxSetting::Dx9
        );
        assert_eq!(
            read_dx_setting("[Graphics]\nDxVersion=10\n"),
            DxSetting::Dx10
        );
        assert_eq!(
            read_dx_setting("[Graphics]\nDxVersion=11\n"),
            DxSetting::Dx11
        );
        assert_eq!(
            read_dx_setting("[Graphics]\nDxVersion=dx11\n"),
            DxSetting::Invalid("dx11".into())
        );
        assert_eq!(
            read_dx_setting("[Graphics]\nDxVersion=\n"),
            DxSetting::Missing
        );
        // another section's key is not it
        assert_eq!(
            read_dx_setting("[Other]\nDxVersion=9\n"),
            DxSetting::Missing
        );
        assert_eq!(read_dx_setting(""), DxSetting::Missing);
    }

    #[test]
    fn writes_dx_version_keeping_the_rest() {
        let ini = "[WindowSettings]\r\nWidth=1920\r\n[Graphics]\r\nEffects=high\r\nDxVersion=9\r\nFov=55\r\n";
        assert_eq!(
            write_dx_setting(ini, "11"),
            "[WindowSettings]\r\nWidth=1920\r\n[Graphics]\r\nEffects=high\r\nDxVersion=11\r\nFov=55\r\n"
        );
        // missing key: added at the end of [Graphics], before the next section
        assert_eq!(
            write_dx_setting("[Graphics]\nEffects=high\n[Sound]\nQuality=high\n", "10"),
            "[Graphics]\nEffects=high\nDxVersion=10\n[Sound]\nQuality=high\n"
        );
        // [Graphics] last, or missing
        assert_eq!(
            write_dx_setting("[Graphics]\nEffects=high", "11"),
            "[Graphics]\nEffects=high\nDxVersion=11\n"
        );
        assert_eq!(
            write_dx_setting("[WindowSettings]\r\nWidth=1\r\n", "11"),
            "[WindowSettings]\r\nWidth=1\r\n[Graphics]\r\nDxVersion=11\r\n"
        );
        for v in ["9", "10", "11", "auto"] {
            let back = read_dx_setting(&write_dx_setting("[Graphics]\nDxVersion=x\n", v));
            assert_ne!(back, DxSetting::Invalid("x".into()));
        }
    }

    #[test]
    fn gfx01b_ported_eras_stay_auto_never_an_explicit_version() {
        use DxSetting as S;
        // missing / invalid: auto (never 11 or 10)
        assert_eq!(ported_dx_policy(&S::Missing, true), Some("auto"));
        assert_eq!(ported_dx_policy(&S::Missing, false), Some("auto"));
        assert_eq!(
            ported_dx_policy(&S::Invalid("dx11".into()), false),
            Some("auto")
        );
        // auto is kept as it is
        assert_eq!(ported_dx_policy(&S::Auto, true), None);
        assert_eq!(ported_dx_policy(&S::Auto, false), None);
        // Dx9 copied from the base game on first use: auto; the player's later Dx9: kept
        assert_eq!(ported_dx_policy(&S::Dx9, true), Some("auto"));
        assert_eq!(ported_dx_policy(&S::Dx9, false), None);
        // the player's explicit 10 / 11: kept, also on first use (copied, but already Dx10+)
        for first in [true, false] {
            assert_eq!(ported_dx_policy(&S::Dx10, first), None);
            assert_eq!(ported_dx_policy(&S::Dx11, first), None);
        }
        // every value the policy writes reads back as auto
        for s in [S::Missing, S::Invalid("x".into()), S::Dx9] {
            let v = ported_dx_policy(&s, true).unwrap();
            assert_eq!(
                read_dx_setting(&write_dx_setting(
                    "[Graphics]
DxVersion=9
",
                    v
                )),
                S::Auto
            );
            assert_ne!(v, "11");
            assert_ne!(v, "10");
        }
    }

    #[test]
    fn gfx01b_auto_prefers_dx11_then_dx10_then_dx9() {
        use DxSetting as S;
        let (g11, g10, g9) = (Some(GpuDx::Dx11), Some(GpuDx::Dx10), Some(GpuDx::Dx9));
        assert_eq!(
            renderer_order(&S::Auto),
            &[GpuDx::Dx11, GpuDx::Dx10, GpuDx::Dx9]
        );
        // SelectedRenderer_None (missing, invalid) is started like auto by 0x5EF3B0
        assert_eq!(renderer_order(&S::Missing), renderer_order(&S::Auto));
        assert_eq!(
            renderer_order(&S::Invalid("dx11".into())),
            renderer_order(&S::Auto)
        );
        assert_eq!(renderer_order(&S::Dx11), renderer_order(&S::Auto));
        assert_eq!(renderer_order(&S::Dx10), &[GpuDx::Dx10, GpuDx::Dx9]);
        assert_eq!(renderer_order(&S::Dx9), &[GpuDx::Dx9]);
        // auto on each GPU
        assert_eq!(resolve_renderer(&S::Auto, g11), Some(GpuDx::Dx11));
        assert_eq!(resolve_renderer(&S::Auto, g10), Some(GpuDx::Dx10));
        assert_eq!(resolve_renderer(&S::Auto, g9), Some(GpuDx::Dx9));
        assert_eq!(resolve_renderer(&S::Auto, None), None);
        // explicit values
        assert_eq!(resolve_renderer(&S::Dx10, g11), Some(GpuDx::Dx10));
        assert_eq!(resolve_renderer(&S::Dx11, g10), Some(GpuDx::Dx10));
        assert_eq!(resolve_renderer(&S::Dx9, g11), Some(GpuDx::Dx9));
    }

    #[test]
    fn gfx01_dx9_notice_for_ported_eras_only() {
        assert!(
            dx9_notice(ModeId::Bf1943, false)
                .unwrap()
                .contains("Battlefield 1943")
        );
        assert!(
            dx9_notice(ModeId::Bfbc1, false)
                .unwrap()
                .contains("Bad Company")
        );
        assert_eq!(dx9_notice(ModeId::Bfbc2, false), None);
        assert_eq!(dx9_notice(ModeId::Vietnam, false), None);
        assert!(
            dx9_notice(ModeId::Bfbc2, true)
                .unwrap()
                .contains("Onslaught")
        );
        assert!(is_ported_era(ModeId::Bf1943) && is_ported_era(ModeId::Bfbc1));
        assert!(!is_ported_era(ModeId::Bfbc2) && !is_ported_era(ModeId::Vietnam));
        assert!(runs_on_dx9(&DxSetting::Dx9, Some(GpuDx::Dx11)));
        assert!(runs_on_dx9(&DxSetting::Auto, Some(GpuDx::Dx9)));
        assert!(!runs_on_dx9(&DxSetting::Auto, None));
        // one line
        assert!(!dx9_notice(ModeId::Bf1943, false).unwrap().contains('\n'));
    }
}
