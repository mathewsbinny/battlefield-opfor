//! `XBM5` — Stage BF1943's pristine Xbox 360 main menu bundle (`mainmenu-00.fbrb`) cleanly:
//! 1. Port all `XenonTexture` -> PC `ITexture` and `Wave` (XMA) -> PC `EA-XAS` via `xenolith.exe port-fbrb`.
//! 2. Rename `_textures_xenon` -> `_textures_Win32` (entry names and DBX/APT references) and strip Xbox shaders.
//! 3. Run the `XBM1` console-call rewrite + `DefineFunction2` repair pass on all 10 `SwfMovie` entries
//!    (zero injected mouse code, 0 gate findings).
//! 4. Run the `XBM9` `MenuConfigAsset` conversion (empty `IntroMovies`, PC-safe schema) and mirror
//!    `Menu/pacific_menuConfig.dbx` from the converted `Menu/menuConfig.dbx`.
//! 5. Write the clean output bundle (default `modules/bf1943/menu/main/mainmenu-bf1943-x360.fbrb`
//!    or `modules/bf1943/menu/main/mainmenu_bf1943-00.fbrb`), eliminating the legacy BFBC2/Vietnam hybrid.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};
use crate::console_menus;
use crate::era_parity;
use crate::xbm9;

/// Summary of an `XBM5` staging run.
#[derive(Debug, Default, Clone)]
pub struct Xbm5Report {
    pub total_entries: usize,
    pub movies_rewritten: usize,
    pub total_edits: usize,
    pub textures_converted: usize,
    pub waves_converted: usize,
    pub intro_movies_cleared: usize,
}

fn find_xenolith(opfor: &Path) -> Result<PathBuf, String> {
    // only the install's own xenolith (built from the pinned revision), never a developer checkout's build: a fresh
    // install reads nothing outside its folder and the user's sources (round PORT-FRESH1)
    let candidates = [
        opfor.join("utility").join("xenolith.exe"),
        opfor.join("xenolith.exe"),
    ];
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| "xenolith.exe not found in utility/".into())
}

/// Stage BF1943's pristine Xbox 360 `mainmenu-00.fbrb` into `out_bundle`.
pub fn stage_bf1943_mainmenu(
    pristine_xbox: &Path,
    opfor: &Path,
    out_bundle: &Path,
) -> Result<Xbm5Report, String> {
    if !pristine_xbox.is_file() {
        return Err(format!(
            "pristine BF1943 Xbox mainmenu not found: {}",
            pristine_xbox.display()
        ));
    }
    let xenolith = find_xenolith(opfor)?;
    let tmp_ported = std::env::temp_dir().join(format!(
        "opfor_xbm5_bf1943_mainmenu_{}.fbrb",
        std::process::id()
    ));

    let out = Command::new(&xenolith)
        .args([
            "port-fbrb",
            "--game",
            "bf1943",
            "--platform",
            "x360",
            &pristine_xbox.display().to_string(),
            &tmp_ported.display().to_string(),
        ])
        .output()
        .map_err(|e| format!("run xenolith port-fbrb: {e}"))?;
    if !out.status.success() {
        let _ = fs::remove_file(&tmp_ported);
        return Err(format!(
            "xenolith port-fbrb failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    let (ver, mut entries) = read_fbrb(&tmp_ported)?;
    let _ = fs::remove_file(&tmp_ported);

    // Strip Xbox shaders, Xbox Live matchmaking DBX (`FunctionPoint`), and duplicate Xbox
    // level description DBX (`RichPresenceContextPair`) absent from BFBC2 PC (`0x0049EA77`).
    entries.retain(|e| {
        let nl = e.name.to_ascii_lowercase().replace('\\', "/");
        !matches!(
            e.type_name.as_str(),
            "XenonVertexShader" | "XenonPixelShader" | "ShaderDatabase"
        ) && !matches!(
            nl.as_str(),
            "awards/matchmakerparams.dbx" | "awards/matchmakertrialparams.dbx"
        ) && !(nl.starts_with("levels/") && nl.ends_with("_description.dbx"))
    });

    // Rename `_textures_xenon` -> `_textures_Win32` in entry names & DBX/APT references
    let _ = era_parity::rename_xenon_atlases(&mut entries);

    // Run XBM1 console-call rewrite + DefineFunction2 repair + gate on every SwfMovie
    let table = console_menus::table("bf1943")?;
    let mut report = Xbm5Report::default();
    for e in &mut entries {
        match e.type_name.as_str() {
            "ITexture" => report.textures_converted += 1,
            "Wave" => report.waves_converted += 1,
            "SwfMovie" => {
                let r = console_menus::run_movie(&e.name, &e.data, &table)?;
                if !r.findings.is_empty() {
                    return Err(format!(
                        "XBM5 gate refused {}: {:?}",
                        e.name, r.findings
                    ));
                }
                era_parity::aptcheck_gate(&r.res, &format!("xbm5:{}", e.name))?;
                e.data = r.res;
                report.movies_rewritten += 1;
                report.total_edits += r.edits.len();
            }
            _ => {}
        }
    }

    // Run XBM9 MenuConfigAsset conversion (empty IntroMovies, PC-safe schema)
    let x9 = xbm9::convert_bundle("bf1943", &mut entries, false)?;
    report.intro_movies_cleared = x9.intro_movies_cleared;

    // Ensure `Menu/pacific_menuConfig.dbx` mirrors the converted `Menu/menuConfig.dbx`
    if let Some(mc) = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("menu/menuconfig.dbx"))
        .cloned()
        && !entries
            .iter()
            .any(|e| e.name.eq_ignore_ascii_case("menu/pacific_menuconfig.dbx"))
    {
        let mut pac = FbrbEntry::new("Menu/pacific_menuConfig.dbx", mc.type_name, mc.data);
        pac = pac.with_flags(mc.flags);
        entries.push(pac);
    }

    report.total_entries = entries.len();
    if let Some(parent) = out_bundle.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    write_fbrb(out_bundle, ver, &entries, true)?;
    Ok(report)
}

/// `opfor-cli xbm5-stage --in <xbox mainmenu-00.fbrb> --opfor <dir> [--out <bundle.fbrb>]`
pub fn cmd_xbm5_stage(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli xbm5-stage --in <xbox mainmenu-00.fbrb> --opfor <dir> [--out <bundle.fbrb>]";
    let src = flag_val(args, "--in").ok_or(usage)?;
    let opfor = flag_val(args, "--opfor").ok_or(usage)?;
    let dst = flag_val(args, "--out").unwrap_or_else(|| {
        opfor
            .join("modules")
            .join("bf1943")
            .join("menu")
            .join("main")
            .join("mainmenu-bf1943-x360.fbrb")
    });
    let r = stage_bf1943_mainmenu(&src, &opfor, &dst)?;
    println!(
        "[xbm5] Staged {} ({} entries: {} movies rewritten with {} edits, {} textures, {} waves, {} introMovies cleared)",
        dst.display(),
        r.total_entries,
        r.movies_rewritten,
        r.total_edits,
        r.textures_converted,
        r.waves_converted,
        r.intro_movies_cleared,
    );
    Ok(())
}
