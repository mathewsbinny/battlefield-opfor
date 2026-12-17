//! `opfor-cli apt-fn2-fix [--check] [--opfor <dir>] [<bundle.fbrb>...]`: the `DefineFunction2` header repair
//! (`opfor_apt::fn2`, round FIX6, VR2's V1 / V2 / V6) over the movies of an install's converted console bundles.
//!
//! The ports and the console-menu pass convert Xbox 360 movies with xenolith's `convert_bigf_be_to_le`, which
//! exchanges every `DefineFunction2`'s register count and flags. `console-menus` now repairs each movie after the
//! swap; this command repairs bundles converted before that: by default every `.fbrb` under `modules/bfbc1` and
//! `modules/bf1943` (menus, level UI bundles with the loading movies, HUD bundles). Only movies whose functions all
//! show the exchange are rewritten (a PC donor movie never), so it is safe to run again. `--check` only reports.

use std::fs;
use std::path::{Path, PathBuf};

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};

/// Repair the movies of one bundle's entries in place: (movies repaired, functions repaired, movies read).
pub(crate) fn repair_entries(entries: &mut [FbrbEntry], label: &str) -> (usize, usize, usize) {
    let (mut movies, mut functions, mut read) = (0, 0, 0);
    for e in entries.iter_mut().filter(|e| e.type_name == "SwfMovie") {
        read += 1;
        match opfor_apt::fn2::repair_res(&e.data) {
            Ok((Some(res), r)) => {
                println!(
                    "[apt-fn2-fix] {label}:{}: {} DefineFunction2 header(s) swapped back (register count / flags)",
                    e.name, r.functions
                );
                e.data = res;
                movies += 1;
                functions += r.functions;
            }
            Ok((None, _)) => {}
            Err(err) => println!("[apt-fn2-fix] {label}:{}: not read ({err}) - left as it is", e.name),
        }
    }
    (movies, functions, read)
}

fn bundles_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            bundles_under(&p, out);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("fbrb")) {
            out.push(p);
        }
    }
}

/// Repair every bundle under `dirs` (or `bundles`); returns the movies repaired.
pub fn fix_bundles(bundles: &[PathBuf], check: bool) -> Result<usize, String> {
    let (mut movies, mut functions, mut read, mut written) = (0, 0, 0, 0);
    for b in bundles {
        let (ver, mut entries) = match read_fbrb(b) {
            Ok(x) => x,
            Err(e) => {
                println!("[apt-fn2-fix] {}: not a bundle ({e}) - skipped", b.display());
                continue;
            }
        };
        let (m, f, r) = repair_entries(&mut entries, &b.display().to_string());
        read += r;
        if m > 0 {
            movies += m;
            functions += f;
            if !check {
                write_fbrb(b, ver, &entries, true)?;
                written += 1;
            }
        }
    }
    println!(
        "[apt-fn2-fix] {} bundle(s), {read} movie(s): {movies} movie(s) with exchanged DefineFunction2 headers ({functions} function(s)); {}",
        bundles.len(),
        if check {
            "--check: nothing written".to_string()
        } else {
            format!("{written} bundle(s) rewritten")
        }
    );
    Ok(movies)
}

pub fn cmd_apt_fn2_fix(default_root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let mut bundles: Vec<PathBuf> = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--opfor" {
            skip = true;
        } else if !a.starts_with("--") {
            bundles.push(PathBuf::from(a));
        }
    }
    if bundles.is_empty() {
        for era in ["bfbc1", "bf1943"] {
            bundles_under(&opfor.join("modules").join(era), &mut bundles);
        }
        bundles.sort();
    }
    fix_bundles(&bundles, check).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `OPFOR_FN2_BUNDLE=<converted bundle>[;...]` (default: the install's converted console menus, BFBC1's main
    /// menu and HUDs and BF1943's native menu) and `OPFOR_FN2_PC=<a PC bundle>` (default: the stock game's main
    /// menu): in the converted bundles every movie is either repaired with all of its functions exchanged, or left
    /// (a PC donor movie, or one repaired already: at most a few functions read that way); the repair is
    /// idempotent; a PC bundle's movies are all left. Nothing is written.
    #[test]
    #[ignore = "game: OPFOR_FN2_BUNDLE=<converted bundle>[;...] (default: the install's converted console menus)"]
    fn real_bundles() {
        let Some(list) = opfor_vfs::game_tier::inputs(
            "OPFOR_FN2_BUNDLE",
            &opfor_vfs::game_tier::in_root(&[
                "modules/bfbc1/menu/main/mainmenu-00.fbrb",
                "modules/bfbc1/menu/hud/hud_multiplayer-00.fbrb",
                "modules/bfbc1/menu/hud/hud_singleplayer-00.fbrb",
                "modules/bf1943/menu/main/mainmenu-bf1943-x360.fbrb",
            ]),
        ) else {
            return;
        };
        let (mut repaired, mut left) = (0, 0);
        for path in &list {
            let p = path.display();
            let (_, entries) = read_fbrb(path).unwrap();
            for e in entries.iter().filter(|e| e.type_name == "SwfMovie") {
                let (out, r) = opfor_apt::fn2::repair_res(&e.data).unwrap();
                eprintln!("{p}:{}: {r:?}", e.name);
                if let Some(out) = out {
                    assert_eq!(r.exchanged, r.functions, "{}: every function exchanged", e.name);
                    assert!(
                        opfor_apt::fn2::repair_res(&out).unwrap().0.is_none(),
                        "{}: idempotent",
                        e.name
                    );
                    repaired += 1;
                } else {
                    assert!(r.exchanged <= 3, "{}: {r:?}", e.name);
                    left += 1;
                }
            }
        }
        eprintln!("converted bundles: {repaired} movie(s) repaired, {left} left");
        assert!(repaired + left > 0, "no movie in {list:?}");
        let pc = std::env::var_os("OPFOR_FN2_PC")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                opfor_vfs::game_tier::in_stock(&[
                    "Package/menu/main/mainmenu-00.fbrb",
                    "Dist/win32/menu/main/mainmenu-00.fbrb",
                ])
                .into_iter()
                .find(|p| p.is_file())
            });
        if let Some(pc) = pc {
            let (_, entries) = read_fbrb(Path::new(&pc)).unwrap();
            for e in entries.iter().filter(|e| e.type_name == "SwfMovie") {
                let (out, r) = opfor_apt::fn2::repair_res(&e.data).unwrap();
                assert!(out.is_none(), "{}: DICE's PC movie touched: {r:?}", e.name);
            }
        }
    }
}
