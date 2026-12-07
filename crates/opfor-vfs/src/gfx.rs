//! The Direct3D version each era runs on (GFX-01).
//!
//! The ported games (BFBC1, BF1943 and the Onslaught levels) have faithful shaders on Dx10 and Dx11 only; their Dx9
//! path still draws donor shaders until GFX-02 (the user's ruling, 2026-12-04). So:
//! - a ported era's `settings.ini` gets `DxVersion=11`, or `10` where the GPU lacks Direct3D 11 (the host, when the
//!   era's folder is prepared, [`ported_dx_policy`]); a Dx9 copied in from the base game's settings on the era's
//!   first use is replaced the same way;
//! - a `DxVersion=9` the player set later is kept, and the Hub and the host log show [`dx9_notice`];
//! - BFBC2 and Vietnam are unchanged (DICE's own Dx9 path); Onslaught shares BFBC2's settings, so it is only
//!   noticed.
//!
//! The game reads `[Graphics] DxVersion` once at start-up: `auto` (the device is detected), else an integer 9, 10
//! or 11; any other value selects no renderer (spec SET-INI-2, SET-PARSE-1), so the policy rewrites it too.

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

/// The value a ported era runs on by default: 11, or 10 where the GPU lacks Direct3D 11; `None` when the GPU has
/// neither (Dx9 only) or the probe failed.
#[must_use]
pub const fn ported_default(gpu: Option<GpuDx>) -> Option<&'static str> {
    match gpu {
        Some(GpuDx::Dx11) => Some("11"),
        Some(GpuDx::Dx10) => Some("10"),
        _ => None,
    }
}

/// What the host does to a ported era's `DxVersion`: `Some(value)` to write, `None` to keep it.
/// - missing, `auto` or an invalid value: the default ([`ported_default`]; an invalid value with no probe becomes
///   `auto`, the game's own detection, rather than no renderer);
/// - `9`: replaced only on the era folder's first use (copied from the base game's settings, not the player's
///   choice for this era); later it is the player's and is kept (with the notice);
/// - `11` on a GPU with only Direct3D 10: `10`;
/// - `10`, or `11` where supported: kept.
#[must_use]
pub fn ported_dx_policy(
    setting: &DxSetting,
    gpu: Option<GpuDx>,
    first_use: bool,
) -> Option<&'static str> {
    let best = ported_default(gpu);
    match setting {
        DxSetting::Missing | DxSetting::Auto => best,
        DxSetting::Invalid(_) => best.or(Some("auto")),
        DxSetting::Dx9 if first_use => best,
        DxSetting::Dx9 | DxSetting::Dx10 => None,
        DxSetting::Dx11 if gpu == Some(GpuDx::Dx10) => Some("10"),
        DxSetting::Dx11 => None,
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
        "Dx9 is not faithful for {what} yet (stand-in shaders); set DxVersion=auto in its settings.ini for Dx10 / Dx11."
    ))
}

/// Whether a `settings.ini`'s setting runs the game on Dx9 (for the notice): an explicit `9`, or any setting on a
/// GPU with no Direct3D 10.
#[must_use]
pub fn runs_on_dx9(setting: &DxSetting, gpu: Option<GpuDx>) -> bool {
    *setting == DxSetting::Dx9 || gpu == Some(GpuDx::Dx9)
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
    fn gfx01_ported_eras_default_to_dx11_or_dx10() {
        use DxSetting as S;
        let (g11, g10, g9) = (Some(GpuDx::Dx11), Some(GpuDx::Dx10), Some(GpuDx::Dx9));
        assert_eq!(ported_dx_policy(&S::Missing, g11, true), Some("11"));
        assert_eq!(ported_dx_policy(&S::Auto, g11, false), Some("11"));
        assert_eq!(ported_dx_policy(&S::Auto, g10, false), Some("10"));
        // Dx9 copied from the base game on first use: replaced; the player's later Dx9: kept
        assert_eq!(ported_dx_policy(&S::Dx9, g11, true), Some("11"));
        assert_eq!(ported_dx_policy(&S::Dx9, g11, false), None);
        // 11 on a Dx10 GPU steps down; the player's 10 is kept
        assert_eq!(ported_dx_policy(&S::Dx11, g10, false), Some("10"));
        assert_eq!(ported_dx_policy(&S::Dx11, g11, false), None);
        assert_eq!(ported_dx_policy(&S::Dx10, g11, false), None);
        // no probe / Dx9-only GPU: auto stays, an invalid value becomes auto instead of no renderer
        assert_eq!(ported_dx_policy(&S::Auto, None, true), None);
        assert_eq!(ported_dx_policy(&S::Auto, g9, true), None);
        assert_eq!(
            ported_dx_policy(&S::Invalid("dx11".into()), None, false),
            Some("auto")
        );
        assert_eq!(
            ported_dx_policy(&S::Invalid("dx11".into()), g11, false),
            Some("11")
        );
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
