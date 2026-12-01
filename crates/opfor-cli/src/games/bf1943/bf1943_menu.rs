//! `opfor-cli bf1943-menu-fix [--check] [--opfor <dir>] [<bundle.fbrb>]`: battlefield-opfor's own patches of BF1943's
//! converted Xbox 360 main menu (`modules/bf1943/menu/main/mainmenu-bf1943-x360.fbrb`), round FIX7a (VR3's V6):
//! - `main_nav`: the front-end rows' texts the PC text table lacks (BF1943's own text where its table has one) and
//!   the Xbox Live purchase row removed (`menus/bf1943/main_nav.patch`).
//!
//! Not patched yet: the "Test" sticker over the logo is menu_common's subHeading (char 100 placed by sprite 112 at
//! 452.55 / 166.25), a background brush and a text whose designer placeholder is propText "Test"; it shows until
//! menuCommon.setSubHeading("") reaches the label's setValue, which the main page's call does not on the PC.
//!
//! The patches apply to the movies as the console-menus pass and the DefineFunction2 repair leave them
//! (`opfor_apt::patch`: expected bytes checked first, all or nothing). A movie already patched (the first byte line's
//! new bytes in place) is left as it is, so the command and `bf1943-native-menu`, which runs it too, can run again.

use std::path::{Path, PathBuf};

use opfor_apt::{bigf, patch};

use crate::bfbc1::{FbrbEntry, flag_val, read_fbrb, write_fbrb};

/// The patch files: (movie, file, text).
pub const PATCHES: &[(&str, &str, &str)] = &[(
    "main_nav",
    "main_nav",
    include_str!("../../../menus/bf1943/main_nav.patch"),
)];

/// The installed native menu, relative to the install.
pub const NATIVE_MENU: &str = r"modules\bf1943\menu\main\mainmenu-bf1943-x360.fbrb";

/// What a patch file found in a movie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// the expected bytes: patched now
    Applied(patch::Applied),
    /// the first byte line's new bytes already in place
    AlreadyPatched,
}

/// The first byte line with plain new bytes (no label): (member, offset, new bytes).
fn marker(lines: &[patch::Line]) -> Option<(&str, usize, Vec<u8>)> {
    lines.iter().find_map(|l| match l {
        patch::Line::Bytes {
            member,
            offset,
            new,
            ..
        } => new
            .iter()
            .map(|b| match b {
                patch::NewByte::Byte(v) => Some(*v),
                patch::NewByte::Label(_) => None,
            })
            .collect::<Option<Vec<u8>>>()
            .map(|n| (member.as_str(), *offset, n)),
        patch::Line::Append { .. } => None,
    })
}

/// Apply one patch file to a movie `.res`: the patched archive (None when it is already patched) and the state.
pub fn patch_movie(res: &[u8], text: &str, name: &str) -> Result<(Option<Vec<u8>>, State), String> {
    let lines = patch::parse(text, name)?;
    let mut members = bigf::parse(res)?;
    if let Some((member, at, new)) = marker(&lines)
        && members
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(member))
            .and_then(|m| m.data.get(at..at + new.len()))
            == Some(&new[..])
    {
        return Ok((None, State::AlreadyPatched));
    }
    let done = patch::apply(&mut members, &lines, name)?;
    Ok((Some(bigf::write(&members)), State::Applied(done)))
}

fn movie_index(entries: &[FbrbEntry], movie: &str) -> Option<usize> {
    let want = format!("menu/{movie}");
    entries.iter().position(|e| {
        let n = e.name.to_ascii_lowercase().replace('\\', "/");
        e.type_name == "SwfMovie" && n.strip_suffix(".res").unwrap_or(&n) == want
    })
}

/// Apply every patch file to the bundle's entries in place; returns how many movies changed.
pub fn patch_entries(entries: &mut [FbrbEntry], label: &str) -> Result<usize, String> {
    let mut changed = 0;
    for &(movie, file, text) in PATCHES {
        let i =
            movie_index(entries, movie).ok_or_else(|| format!("{label}: no Menu/{movie} movie"))?;
        let name = format!("menus/bf1943/{file}.patch");
        match patch_movie(&entries[i].data, text, &name)? {
            (Some(res), State::Applied(d)) => {
                crate::era_parity::aptcheck_gate(
                    &res,
                    &format!("{label}:{} ({name})", entries[i].name),
                )?;
                println!(
                    "[bf1943-menu-fix] {label}:{} ({name}): {} byte line(s), {} string(s) appended",
                    entries[i].name, d.lines, d.appended
                );
                entries[i].data = res;
                changed += 1;
            }
            _ => println!(
                "[bf1943-menu-fix] {label}:{} ({name}): already patched",
                entries[i].name
            ),
        }
    }
    Ok(changed)
}

/// Patch the bundle at `path` (written unless `check`); returns how many movies changed.
pub fn fix_bundle(path: &Path, check: bool) -> Result<usize, String> {
    let (ver, mut entries) = read_fbrb(path)?;
    let n = patch_entries(&mut entries, &path.display().to_string())?;
    if n > 0 && !check {
        write_fbrb(path, ver, &entries, true)?;
        println!("[bf1943-menu-fix] {}: {n} movie(s) patched", path.display());
    } else if n > 0 {
        println!(
            "[bf1943-menu-fix] {}: {n} movie(s) to patch - --check: not written",
            path.display()
        );
    }
    Ok(n)
}

pub fn cmd_bf1943_menu_fix(default_root: &Path, args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let mut bundles: Vec<PathBuf> = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
        } else if a == "--opfor" {
            skip = true;
        } else if !a.starts_with("--") {
            bundles.push(PathBuf::from(a));
        }
    }
    if bundles.is_empty() {
        bundles.push(opfor.join(NATIVE_MENU));
    }
    for b in &bundles {
        if !b.is_file() {
            println!("[bf1943-menu-fix] {}: not installed", b.display());
            continue;
        }
        fix_bundle(b, check)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archive(members: &[(&str, &[u8])]) -> Vec<u8> {
        let e: Vec<bigf::BigfEntry> = members
            .iter()
            .map(|(n, d)| bigf::BigfEntry {
                name: (*n).to_string(),
                data: d.to_vec(),
            })
            .collect();
        bigf::write(&e)
    }

    /// The files parse, name their own movie's members, touch no licence or promo logic.
    #[test]
    fn the_patch_files_parse() {
        for &(movie, file, text) in PATCHES {
            let lines = patch::parse(text, file).unwrap();
            assert!(!lines.is_empty(), "{file}");
            for l in &lines {
                let (patch::Line::Bytes { member, .. } | patch::Line::Append { member, .. }) = l;
                assert!(
                    member.starts_with(&format!("{movie}.")),
                    "{file}: line for {member}"
                );
            }
            assert!(
                marker(&lines).is_some(),
                "{file}: a byte line to tell a patched movie by"
            );
            let lower = text.to_ascii_lowercase();
            for banned in ["75fcc9", "75fe35", "promo", "licen"] {
                assert!(!lower.contains(banned), "{file} mentions {banned}");
            }
        }
    }

    /// Applied once; a second run finds the movie patched and leaves it.
    #[test]
    fn patches_once() {
        let res = archive(&[("m.apt", &[1, 2, 3, 4]), ("m.const", &[9, 9, 9, 9])]);
        let text = "append m.const L \"X\"\nm.apt 1 02 03 -> 07 08\nm.const 0 09 09 09 09 -> @L\n";
        let (out, s) = patch_movie(&res, text, "t").unwrap();
        assert_eq!(
            s,
            State::Applied(patch::Applied {
                lines: 2,
                appended: 1
            })
        );
        let out = out.unwrap();
        assert_eq!(bigf::parse(&out).unwrap()[0].data, [1, 7, 8, 4]);
        let (again, s) = patch_movie(&out, text, "t").unwrap();
        assert!(again.is_none());
        assert_eq!(s, State::AlreadyPatched);
        // a movie that is neither: refused
        let other = archive(&[("m.apt", &[1, 5, 5, 4]), ("m.const", &[9, 9, 9, 9])]);
        assert!(patch_movie(&other, text, "t").is_err());
    }

    /// `OPFOR_BF1943_MENU=<mainmenu-bf1943-x360.fbrb>` (the installed native menu, before this round's patch): both
    /// files apply, the rows' constants read their texts, the purchase row's branch is gone and the label hides
    /// itself; nothing is written.
    #[test]
    fn applies_to_the_installed_menu() {
        let Some(p) = std::env::var_os("OPFOR_BF1943_MENU") else {
            return;
        };
        let (_, mut entries) = read_fbrb(Path::new(&p)).unwrap();
        let n = patch_entries(&mut entries, "test").unwrap();
        eprintln!("{n} movie(s) patched");
        let nav = &entries[movie_index(&entries, "main_nav").unwrap()].data;
        let m = bigf::parse(nav).unwrap();
        let cst = &m.iter().find(|x| x.name.ends_with(".const")).unwrap().data;
        let text_at = |entry: usize| {
            let off = u32::from_le_bytes(cst[entry..entry + 4].try_into().unwrap()) as usize;
            let end = cst[off..].iter().position(|&b| b == 0).unwrap() + off;
            String::from_utf8_lossy(&cst[off..end]).into_owned()
        };
        assert_eq!(text_at(0xB274), "CREATE PRIVATE MATCH");
        assert_eq!(text_at(0xB28C), "ACHIEVEMENTS");
        assert_eq!(text_at(0xB2A4), "EXIT GAME");
        assert_eq!(
            text_at(0xB29C),
            "MENU_TITLE_BUY_FULL",
            "the removed row's key is left"
        );
        assert_eq!(
            patch_entries(&mut entries, "test").unwrap(),
            0,
            "idempotent"
        );
    }
}
