//! `opfor-cli bfbc2-menus`: project-opfor-bfbc2's twelve BFBC2 menu patches applied to the stock main menu bundle and
//! written to the BFBC2 era's overlay (round SP-2, MV0-9).
//!
//! The patch files are OPFOR's `src/menus/*.patch` (project-opfor-bfbc2 main, last changed in d20fc91), kept here
//! unchanged in `menus/bfbc2/` and built into the tool, so a clean install needs nothing else. They are applied by
//! `opfor_apt::patch` (OPFOR's `build_menus.bat` / the suite's `bfbc2 aptpatch`, spec MENU-PATCH-1) to
//! `Menu/<menu>.res` of the stock `Package/menu/main/mainmenu-00.fbrb`, read from `engine\` (never changed), and the
//! bundle is written to `modules/<era>/menu/main/mainmenu-00.fbrb`, which the VFS serves for that era only
//! (`menu/main/mainmenu-00.fbrb` is era-isolated, `opfor_vfs::router`). The bundle path is already a stock bundle
//! source, so `package.mft` needs no entry.
//!
//! What the patches do (the KB's `docs/engine/menus-apt.md`): the EA sign-in gates (`mainRoot.goOnlineAnd`) removed per
//! call site (main_nav's page router and side tabs, the server browser, Redeem Code); Play Now / Server Browser renamed
//! OFFLINE MATCHES / AD-HOC MATCHES; Leaderboards out of the Multiplayer dropdown; the Friends tab and box off screen;
//! the account dialog is the PLAYER PROFILE (caption, labels, clan tag in clear text, the online check boxes off
//! screen); unknown game-mode keys shown as written (ONSLAUGHT); the console pad's button map; the Weapons & Gadgets /
//! stats movies' engine path instead of their mock data. No licence, ownership or promo logic is touched.

use std::fs;
use std::path::{Path, PathBuf};

use opfor_apt::{bigf, patch};

use crate::bfbc1::{flag_val, read_fbrb, write_fbrb};

/// battlefield-opfor's own patch files, applied after OPFOR's: (movie, file, text). `mp_stats_dog_tags` hides My Stats'
/// Dog Tags tab (the user's ruling of 2026-11-27: leaderboards and dog tags hidden for now); `main_nav_offline_join`
/// removes the Offline Matches panel's JOIN GAME sign-in gate (round FIX6, VR2's V5).
pub const OWN_PATCHES: &[(&str, &str, &str)] = &[
    (
        "mp_stats",
        "mp_stats_dog_tags",
        include_str!("../../../menus/bfbc2/mp_stats_dog_tags.patch"),
    ),
    (
        "main_nav",
        "main_nav_offline_join",
        include_str!("../../../menus/bfbc2/main_nav_offline_join.patch"),
    ),
];

/// Every patch file in order: OPFOR's twelve, then [`OWN_PATCHES`]: (movie, file, text).
pub fn all_patches() -> Vec<(&'static str, &'static str, &'static str)> {
    PATCHES
        .iter()
        .map(|&(m, t)| (m, m, t))
        .chain(OWN_PATCHES.iter().copied())
        .collect()
}

/// The twelve patch files: `Menu/<name>.res` each.
pub const PATCHES: &[(&str, &str)] = &[
    (
        "add_friend",
        include_str!("../../../menus/bfbc2/add_friend.patch"),
    ),
    (
        "leaderboards",
        include_str!("../../../menus/bfbc2/leaderboards.patch"),
    ),
    ("main_nav", include_str!("../../../menus/bfbc2/main_nav.patch")),
    (
        "main_popups",
        include_str!("../../../menus/bfbc2/main_popups.patch"),
    ),
    ("main_root", include_str!("../../../menus/bfbc2/main_root.patch")),
    (
        "mp_dog_tags",
        include_str!("../../../menus/bfbc2/mp_dog_tags.patch"),
    ),
    ("mp_stats", include_str!("../../../menus/bfbc2/mp_stats.patch")),
    (
        "mp_vehicle_stats",
        include_str!("../../../menus/bfbc2/mp_vehicle_stats.patch"),
    ),
    (
        "mp_your_stats",
        include_str!("../../../menus/bfbc2/mp_your_stats.patch"),
    ),
    (
        "server_browser",
        include_str!("../../../menus/bfbc2/server_browser.patch"),
    ),
    ("settings", include_str!("../../../menus/bfbc2/settings.patch")),
    ("wag", include_str!("../../../menus/bfbc2/wag.patch")),
];

/// The bundle, relative to `engine/Package/` and to the era's module folder.
pub const MENU_BUNDLE_REL: &str = "menu/main/mainmenu-00.fbrb";

/// main_nav's page router (switchPage, about 0x1AA02) sets register 3 for a page that needs the online service:
/// `PushTrue; SetRegister 3` (`73 87 00 00 03`) opens it through `mainRoot.goOnlineAnd`, `PushFalse` (`74 ...`) directly.
pub const GATE_ON: [u8; 5] = [0x73, 0x87, 0x00, 0x00, 0x03];
pub const GATE_OFF: [u8; 5] = [0x74, 0x87, 0x00, 0x00, 0x03];
/// The five gated pages of DICE's main_nav (mp_findmatch, mp_wag, mp_quickmatch, mp_stats, mp_leaderboards), the
/// sites main_nav.patch flips; every other page (sp_newgame, sp_my_campaign ...) is not gated.
pub const GATED_PAGES: [usize; 5] = [0x1AB6C, 0x1AB80, 0x1AB94, 0x1ABB4, 0x1ABC8];

/// The offsets of `pat` in `data`.
#[must_use]
pub fn find_all(data: &[u8], pat: &[u8]) -> Vec<usize> {
    if pat.is_empty() || data.len() < pat.len() {
        return Vec::new();
    }
    (0..=data.len() - pat.len())
        .filter(|&i| &data[i..i + pat.len()] == pat)
        .collect()
}

/// The bundle entry of `Menu/<menu>.res` (FbRB names, any case, with or without `.res`).
fn entry_index(names: &[String], menu: &str) -> Option<usize> {
    let want = format!("menu/{}", menu.to_ascii_lowercase());
    names.iter().position(|n| {
        let n = n.to_ascii_lowercase().replace('\\', "/");
        let n = n.strip_suffix(".res").unwrap_or(&n).to_string();
        n == want
    })
}

fn apt_of(res: &[u8]) -> Result<Vec<u8>, String> {
    bigf::parse(res)?
        .into_iter()
        .find(|m| m.name.to_ascii_lowercase().ends_with(".apt"))
        .map(|m| m.data)
        .ok_or_else(|| "no .apt member".to_string())
}

/// The campaign pages' gate check on main_nav's `.apt` (stock and patched): the stock movie gates exactly the five
/// multiplayer pages, the patched one none.
pub fn check_page_gates(stock_apt: &[u8], patched_apt: &[u8]) -> Result<String, String> {
    let on = find_all(stock_apt, &GATE_ON);
    if on != GATED_PAGES {
        return Err(format!(
            "main_nav: the stock page router gates {on:X?}, not the five multiplayer pages {GATED_PAGES:X?} - not DICE's movie?"
        ));
    }
    let left = find_all(patched_apt, &GATE_ON);
    if GATED_PAGES
        .iter()
        .any(|&a| patched_apt.get(a..a + GATE_OFF.len()) != Some(&GATE_OFF[..]))
    {
        return Err("main_nav: a multiplayer page's gate is not PushFalse after the patch".into());
    }
    if !left.is_empty() {
        return Err(format!(
            "main_nav: pages still gated after the patch at {left:X?}"
        ));
    }
    Ok(format!(
        "main_nav page router: stock gates only the 5 multiplayer pages ({}); patched gates none (sp_newgame / sp_my_campaign were never gated)",
        GATED_PAGES
            .iter()
            .map(|a| format!("0x{a:X}"))
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

fn module_manifest(era: &str) -> String {
    match era {
        "vietnam" => String::new(), // Setup writes the Vietnam module's manifest; never replaced here
        _ => "id = \"bfbc2\"\nname = \"Battlefield: Bad Company 2\"\nera_order = 0\nenabled = true\nmatchmaking_mod_id = \"BC2\"\nlabel = \"BFBC2\"\nmenu_config = \"menuConfig\"\nhud_config = \"hudConfig\"\ngame_tips = \"Menu/GameTips/GameTips\"\nkit_count = 4\n".to_string(),
    }
}

/// `opfor-cli bfbc2-menus [--opfor <dir>] [--era bfbc2|vietnam] [--in <stock mainmenu-00.fbrb>] [--out <file>]`
pub fn cmd_bfbc2_menus(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let era = args
        .windows(2)
        .find(|w| w[0] == "--era")
        .map_or_else(|| "bfbc2".to_string(), |w| w[1].to_ascii_lowercase());
    if era != "bfbc2" && era != "vietnam" {
        return Err(format!(
            "--era {era}: the BFBC2 menu patches are for the bfbc2 or vietnam era"
        ));
    }
    let rel_win = MENU_BUNDLE_REL.replace('/', "\\");
    let src = flag_val(args, "--in")
        .unwrap_or_else(|| opfor.join("engine").join("Package").join(&rel_win));
    let dst: PathBuf =
        flag_val(args, "--out").unwrap_or_else(|| opfor.join("modules").join(&era).join(&rel_win));
    let canon = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    if canon(&src) == canon(&dst) {
        return Err("bfbc2-menus writes a new bundle: --out must differ from --in".into());
    }
    let engine = canon(&opfor.join("engine"));
    if dst.parent().is_some_and(|p| canon(p).starts_with(&engine)) {
        return Err(format!(
            "{}: the game's files under engine\\ are never changed - write to the era's module",
            dst.display()
        ));
    }

    let (ver, mut entries) = read_fbrb(&src)?;
    let names: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
    let mut lines = 0usize;
    let mut appended = 0usize;
    let all = all_patches();
    for &(menu, file, text) in &all {
        let i = entry_index(&names, menu)
            .ok_or_else(|| format!("{}: no Menu/{menu}.res", src.display()))?;
        let label = format!("{file}.patch");
        let stock = entries[i].data.clone();
        let (res, done) = patch::patch_res(&stock, text, &label)?;
        crate::era_parity::aptcheck_gate(
            &res,
            &format!("{}:{} ({label})", src.display(), entries[i].name),
        )?;
        if file == "main_nav" {
            println!(
                "[bfbc2-menus] {}",
                check_page_gates(&apt_of(&stock)?, &apt_of(&res)?)?
            );
        }
        println!(
            "[bfbc2-menus] {} ({label}): {} byte line(s), {} string(s) appended ({} -> {} bytes)",
            entries[i].name,
            done.lines,
            done.appended,
            stock.len(),
            res.len()
        );
        lines += done.lines;
        appended += done.appended;
        entries[i].data = res;
    }
    write_fbrb(&dst, ver, &entries, true)?;
    let manifest = dst
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(|m| m.join("manifest.toml"));
    if let Some(mf) = manifest
        && flag_val(args, "--out").is_none()
        && !mf.is_file()
        && !module_manifest(&era).is_empty()
    {
        fs::write(&mf, module_manifest(&era))
            .map_err(|e| format!("write {}: {e}", mf.display()))?;
        println!(
            "[bfbc2-menus] wrote {} (the BFBC2 era's module)",
            mf.display()
        );
    }
    println!(
        "[bfbc2-menus] {} -> {} ({} patch files: {lines} byte lines, {appended} strings)",
        src.display(),
        dst.display(),
        all.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The twelve files parse, name a member of their own movie, and touch no licence or promo logic.
    #[test]
    fn the_twelve_patch_files_parse() {
        assert_eq!(PATCHES.len(), 12);
        assert_eq!(all_patches().len(), 14);
        let mut total = 0usize;
        for (menu, _, text) in all_patches() {
            let lines = patch::parse(text, menu).unwrap();
            assert!(!lines.is_empty(), "{menu}");
            for l in &lines {
                let m = match l {
                    patch::Line::Bytes { member, .. } | patch::Line::Append { member, .. } => {
                        member
                    }
                };
                assert!(m.starts_with(&format!("{menu}.")), "{menu}: line for {m}");
            }
            total += lines.len();
            let lower = text.to_ascii_lowercase();
            for banned in ["75fcc9", "75fe35", "promo", "licen"] {
                assert!(!lower.contains(banned), "{menu}.patch mentions {banned}");
            }
        }
        assert!(total > 80, "{total} lines");
    }

    #[test]
    fn finds_the_menu_entries_and_the_gates() {
        let names = vec![
            "Menu/main_nav".to_string(),
            "menu/Wag.res".to_string(),
            "Levels/x".to_string(),
        ];
        assert_eq!(entry_index(&names, "main_nav"), Some(0));
        assert_eq!(entry_index(&names, "wag"), Some(1));
        assert_eq!(entry_index(&names, "settings"), None);
        let mut stock = vec![0x17u8; 0x1AC00];
        for &a in &GATED_PAGES {
            stock[a..a + 5].copy_from_slice(&GATE_ON);
        }
        let mut patched = stock.clone();
        for &a in &GATED_PAGES {
            patched[a..a + 5].copy_from_slice(&GATE_OFF);
        }
        assert!(check_page_gates(&stock, &patched).is_ok());
        assert!(
            check_page_gates(&stock, &stock).is_err(),
            "pages left gated"
        );
        let mut extra = stock.clone();
        extra[0x100..0x105].copy_from_slice(&GATE_ON);
        assert!(
            check_page_gates(&extra, &patched).is_err(),
            "a sixth gated page in the stock movie"
        );
    }

    /// `OPFOR_BFBC2_MENU=<stock mainmenu-00.fbrb>` (and optionally `OPFOR_BFBC2_MENU_REF=<OPFOR's built bundle>`):
    /// every patch applies to DICE's movie; with the reference, each patched movie's `.apt` / `.const` equal OPFOR's.
    #[test]
    fn applies_to_the_stock_bundle() {
        let Some(p) = std::env::var_os("OPFOR_BFBC2_MENU") else {
            return;
        };
        let (_, entries) = read_fbrb(Path::new(&p)).unwrap();
        let names: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
        let reference =
            std::env::var_os("OPFOR_BFBC2_MENU_REF").map(|r| read_fbrb(Path::new(&r)).unwrap().1);
        let mut differ = Vec::new();
        for (menu, text) in PATCHES {
            let i = entry_index(&names, menu).unwrap();
            let (res, _) = patch::patch_res(&entries[i].data, text, menu).unwrap();
            // our own files apply on top (they are not in OPFOR's reference, so only checked to apply)
            for &(m, file, own) in OWN_PATCHES {
                if m == *menu {
                    patch::patch_res(&res, own, file).unwrap();
                }
            }
            // `OPFOR_BFBC2_MENU_DUMP=<dir>`: the stock and patched movies, for a check with the suite's aptpatch
            if let Some(d) = std::env::var_os("OPFOR_BFBC2_MENU_DUMP") {
                let d = Path::new(&d);
                fs::create_dir_all(d).unwrap();
                fs::write(d.join(format!("{menu}.stock.res")), &entries[i].data).unwrap();
                fs::write(d.join(format!("{menu}.ours.res")), &res).unwrap();
            }
            if let Some(r) = &reference {
                let rn: Vec<String> = r.iter().map(|e| e.name.clone()).collect();
                let theirs = bigf::parse(&r[entry_index(&rn, menu).unwrap()].data).unwrap();
                let ours = bigf::parse(&res).unwrap();
                for m in ours.iter().filter(|m| !m.name.ends_with(".geo")) {
                    let t = theirs.iter().find(|t| t.name == m.name).unwrap();
                    if t.data != m.data {
                        let common = t.data.len().min(m.data.len());
                        let first = (0..common).find(|&k| t.data[k] != m.data[k]);
                        let bytes = (0..common).filter(|&k| t.data[k] != m.data[k]).count();
                        eprintln!(
                            "{menu}: {} ours {} theirs {} bytes, {bytes} differ, first at {first:X?}",
                            m.name,
                            m.data.len(),
                            t.data.len()
                        );
                        differ.push(m.name.clone());
                    }
                }
            }
        }
        // OPFOR's installed main_nav also carries its Pacific War menu step (menu_install.py --step), not a patch file
        let allowed = std::env::var("OPFOR_BFBC2_MENU_REF_EXTRA").unwrap_or_default();
        differ.retain(|n| {
            !allowed
                .split(',')
                .any(|a| !a.is_empty() && a.eq_ignore_ascii_case(n))
        });
        assert!(differ.is_empty(), "differ from OPFOR's: {differ:?}");
    }
}
