//! BF1943's deploy screen follows the installed kit set (BF43-SETUP-03, BF43-FIX-07).
//!
//! The deploy screen is loaded by the HUD root: BF1943's own (`Menu/hud_root_cq`) loads `igm_mp_cq.swf` itself, and
//! BFBC2's (`Menu/hud_root`) loads `igm_mp.swf`. The engine loads the HUD root as `Menu/hud_root` from the BF1943
//! ingame bundles (`modules/bf1943/levels/{mp_common,ww2_common}/ingame-00.fbrb`), so the kit set picks the pair:
//! - **BF1943 Vanilla** (faithful): BF1943's own pair, `Menu/hud_root_cq` and `Menu/igm_mp_cq`, which
//!   `era-ui-input-parity` lays over `Menu/hud_root` / `Menu/igm_mp` with their members renamed for the entry
//!   ([`crate::era_parity::renamed_movie_members`]) and their image atlases copied along
//!   ([`crate::era_parity::alias_atlas`], BF43-FIX-08). It lists the three kits `Infantry`, `Rifleman`, `Scout`.
//! - **BF1943+** (the Pacific set): BFBC2's own pair from BFBC2's `mp_common` ingame bundle
//!   (`engine/Dist/win32/levels/mp_common/ingame-00.fbrb`): stock `Menu/hud_root` (no atlas) and the 4-card
//!   `Menu/igm_mp` with its atlas recoloured to BF1943's palette ([`crate::recolour1943`], the user's ruling of
//!   2026-12-05), with the kit portraits `era-ui-input-parity` writes for `KIT_*_NAM` (CV10b). BF1943's crosshair
//!   and popups movies, which BFBC2's root loads too, take `menus/bf1943/*_bfbc2_root.patch` (BF43-UI-02: under a
//!   root that does not set `_root.loadingMovies` they ran as stand-alone tests, the crosshair showing its debug
//!   crosshair picker); Vanilla takes the patches back off.
//!
//! Before BF43-FIX-07 only `Menu/igm_mp` was swapped, which BF1943's HUD root never loads: the Pacific set showed
//! BF1943's three cards, blank, and sent `selectKit('undefined')`.
//!
//! [`set_deploy_screen`] writes the screen of a kit set into one ingame bundle. Both directions are functions of
//! entries the install holds (the bundle's own BF1943 movies and atlases, BFBC2's stock bundle), with every atlas
//! placed right after the BF1943 movie's own, so the switch goes both ways and gives the same bytes back.

use std::path::{Path, PathBuf};

use opfor_apt::patch;
use opfor_vfs::kitsets::BF1943_PACIFIC;

use crate::bfbc1::{FbrbEntry, read_fbrb, write_fbrb};
use crate::era_parity::{
    BF1943_HUD_ALIASES, alias_atlas, drop_atlas, renamed_movie_members, same_entries,
};
use crate::recolour1943::{palette_from_atlas, recolour_texture};

/// BF1943's deploy screen's atlas texture, the palette's source.
const PALETTE_SOURCE: &str = "Menu/igm_mp_cq_textures_Win32/atlas0.res";

/// The BF1943 ingame bundles holding a deploy screen, under `opfor`.
#[must_use]
pub fn ingame_bundles(opfor: &Path) -> Vec<PathBuf> {
    ingame_bundles_in(&opfor.join("modules").join("bf1943"))
}

/// The BF1943 ingame bundles (`levels/mp_common`, `levels/ww2_common`) under a module folder (Vanilla's, or the
/// BF1943+ overlay's, BF43-ERA-02).
#[must_use]
pub fn ingame_bundles_in(module_dir: &Path) -> Vec<PathBuf> {
    INGAME_RELS
        .iter()
        .map(|rel| module_dir.join(rel.replace('/', "\\")))
        .filter(|p| p.is_file())
        .collect()
}

/// The BF1943 ingame bundles a kit set's deploy screen is written into, module-relative.
pub const INGAME_RELS: [&str; 2] = [
    "levels/mp_common/ingame-00.fbrb",
    "levels/ww2_common/ingame-00.fbrb",
];

/// BFBC2's stock `mp_common` ingame bundle (the Pacific War's deploy screen), under `opfor`.
#[must_use]
pub fn stock_ingame(opfor: &Path) -> PathBuf {
    opfor
        .join("engine")
        .join("Dist")
        .join("win32")
        .join("levels")
        .join("mp_common")
        .join("ingame-00.fbrb")
}

fn find<'a>(entries: &'a [FbrbEntry], name: &str) -> Option<&'a FbrbEntry> {
    entries.iter().find(|e| e.name.eq_ignore_ascii_case(name))
}

/// `name` + `/`, lower case: an atlas folder's prefix.
fn folder(dir: &str) -> String {
    format!("{}/", dir.to_ascii_lowercase())
}

/// One movie entry: `(extension, type, flags, data)`.
type ScreenEntry = (&'static str, String, u32, Vec<u8>);

/// The movie entries `dst` takes: a copy of `src`'s from `from` (members renamed for `dst`).
fn movie(from: &[FbrbEntry], src: &str, dst: &str) -> Result<Option<Vec<ScreenEntry>>, String> {
    let mut out = Vec::new();
    for ext in [".res", ".dbx"] {
        let Some(e) = find(from, &format!("{src}{ext}")) else {
            return Ok(None);
        };
        let data = if ext == ".res" && src != dst {
            renamed_movie_members(&e.data, dst)?.unwrap_or_else(|| e.data.clone())
        } else {
            e.data.clone()
        };
        out.push((ext, e.type_name.clone(), e.flags, data));
    }
    Ok(Some(out))
}

/// Writes a movie's entries in place (or at the end when new); whether anything changed.
fn put_movie(entries: &mut Vec<FbrbEntry>, dst: &str, want: Vec<ScreenEntry>) -> bool {
    let mut changed = false;
    for (ext, type_name, flags, data) in want {
        let name = format!("{dst}{ext}");
        match entries
            .iter_mut()
            .find(|e| e.name.eq_ignore_ascii_case(&name))
        {
            Some(e) if e.data == data && e.type_name == type_name && e.flags == flags => {}
            Some(e) => {
                e.data = data;
                e.type_name = type_name;
                e.flags = flags;
                changed = true;
            }
            None => {
                entries.push(FbrbEntry::new(name, type_name, data).with_flags(flags));
                changed = true;
            }
        }
    }
    changed
}

/// BFBC2's `igm_mp` atlas from `stock`, its textures recoloured to the palette of the bundle's BF1943 deploy screen
/// (unchanged when the bundle has none), in place of `dst`'s atlas, right after `anchor`'s atlas entries.
fn stock_atlas(entries: &mut Vec<FbrbEntry>, stock: &[FbrbEntry], anchor: &str, dst: &str) -> bool {
    let dir = folder(&format!("{dst}_textures_Win32"));
    let palette = find(entries, PALETTE_SOURCE).and_then(|e| palette_from_atlas(&e.data));
    let wanted: Vec<FbrbEntry> = stock
        .iter()
        .filter(|e| e.name.to_ascii_lowercase().starts_with(&dir))
        .map(|e| {
            let data = match (&palette, e.name.to_ascii_lowercase().ends_with(".res")) {
                (Some(p), true) => recolour_texture(&e.data, p).unwrap_or_else(|| e.data.clone()),
                _ => e.data.clone(),
            };
            FbrbEntry::new(e.name.clone(), e.type_name.clone(), data).with_flags(e.flags)
        })
        .collect();
    if wanted.is_empty() {
        return drop_atlas(entries, dst);
    }
    let before = entries.clone();
    entries.retain(|e| !e.name.to_ascii_lowercase().starts_with(&dir));
    let anchor_dir = folder(&format!("{anchor}_textures_Win32"));
    let at = entries
        .iter()
        .rposition(|e| e.name.to_ascii_lowercase().starts_with(&anchor_dir))
        .map_or(entries.len(), |k| k + 1);
    entries.splice(at..at, wanted);
    !same_entries(entries, &before)
}

/// BF1943's HUD movies that BFBC2's PC HUD root also loads on BF1943+, each with the patch it takes under that root
/// (BF43-UI-02): BF1943's console code tells the game from a stand-alone test run by `_root.loadingMovies`, which
/// BF1943's HUD root sets and BFBC2's does not (BFBC2's own children test `_root == this`), so under BFBC2's root the
/// crosshair showed its debug crosshair picker (the green list at the right of the spawned HUD) and the popups ran
/// their test set-up. The patches take the in-game way unconditionally; Vanilla gets the movies' own bytes back.
const BFBC2_ROOT_PATCHES: [(&str, &str, &str); 2] = [
    (
        "Menu/hud_crosshair.res",
        "hud_crosshair_bfbc2_root.patch",
        include_str!("../../../menus/bf1943/hud_crosshair_bfbc2_root.patch"),
    ),
    (
        "Menu/hud_popups.res",
        "hud_popups_bfbc2_root.patch",
        include_str!("../../../menus/bf1943/hud_popups_bfbc2_root.patch"),
    ),
];

/// A patch file's byte lines turned round (expected and new bytes swapped): the patch that takes it back off.
fn reversed_patch(text: &str) -> String {
    text.lines()
        .filter_map(|l| {
            let body = l.split('#').next().unwrap_or_default();
            let (lhs, new) = body.split_once("->")?;
            let mut f = lhs.split_whitespace();
            let member = f.next()?;
            let offset = f.next()?;
            let expected: Vec<&str> = f.collect();
            Some(format!(
                "{member} {offset} {} -> {}",
                new.trim(),
                expected.join(" ")
            ))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Puts the [`BFBC2_ROOT_PATCHES`] on (`on`, BF1943+) or takes them off (Vanilla) the bundle's BF1943 movies that
/// have them; whether a movie changed. A movie already in the wanted state is left as it is.
///
/// # Errors
/// A movie whose bytes are in neither state (not the WW2 build's movie).
fn bfbc2_root_patches(entries: &mut [FbrbEntry], on: bool) -> Result<bool, String> {
    let mut changed = false;
    for (entry, file, text) in BFBC2_ROOT_PATCHES {
        let Some(e) = entries
            .iter_mut()
            .find(|e| e.name.eq_ignore_ascii_case(entry))
        else {
            continue;
        };
        let back = reversed_patch(text);
        let (want, other) = if on {
            (text, back.as_str())
        } else {
            (back.as_str(), text)
        };
        match patch::patch_res(&e.data, want, file) {
            Ok((res, _)) => {
                if res != e.data {
                    e.data = res;
                    changed = true;
                }
            }
            // the other way's patch applies: the movie is already in the wanted state
            Err(_) if patch::patch_res(&e.data, other, file).is_ok() => {}
            Err(err) => return Err(format!("{entry}: {err}")),
        }
    }
    Ok(changed)
}

/// Writes the deploy screen of `kit_set` (the HUD root and the deploy movie, with their atlases) into an ingame
/// bundle's entries; returns whether anything changed. Vanilla leaves a movie alone in a bundle without BF1943's.
///
/// # Errors
/// The Pacific set without BFBC2's stock screen (`stock`), or a movie or atlas that does not parse.
pub fn set_deploy_screen(
    entries: &mut Vec<FbrbEntry>,
    kit_set: &str,
    stock: Option<&[FbrbEntry]>,
) -> Result<bool, String> {
    let mut changed = false;
    if kit_set == BF1943_PACIFIC {
        let stock = stock
            .ok_or("the Pacific War's deploy screen needs BFBC2's stock mp_common ingame bundle")?;
        for (src, dst) in BF1943_HUD_ALIASES {
            let want = movie(stock, dst, dst)?
                .ok_or_else(|| format!("BFBC2's mp_common ingame has no {dst}.res / .dbx"))?;
            changed |= put_movie(entries, dst, want);
            changed |= stock_atlas(entries, stock, src, dst);
        }
        changed |= bfbc2_root_patches(entries, true)?;
    } else {
        changed |= bfbc2_root_patches(entries, false)?;
        for (src, dst) in BF1943_HUD_ALIASES {
            if let Some(want) = movie(entries, src, dst)? {
                changed |= put_movie(entries, dst, want);
                // an alias's atlas is its source's, or none (BFBC2's recoloured one goes)
                let aliased = alias_atlas(entries, src, dst)?;
                let has_src = entries.iter().any(|e| {
                    e.name
                        .to_ascii_lowercase()
                        .starts_with(&folder(&format!("{src}_textures_Win32")))
                });
                changed |= aliased || (!has_src && drop_atlas(entries, dst));
            }
        }
    }
    Ok(changed)
}

/// What [`apply_deploy_screens`] did: bundles changed, bundles already right, mismatches (`check`).
#[derive(Debug, Default)]
pub struct DeployReport {
    pub updated: usize,
    pub already_ok: usize,
    pub mismatches: Vec<String>,
}

/// Writes (or with `check`, compares) the deploy screen of `kit_set` in every BF1943 ingame bundle under `opfor`.
///
/// # Errors
/// A bundle that does not read or write, or the Pacific set without BFBC2's stock `mp_common` ingame bundle.
pub fn apply_deploy_screens(
    opfor: &Path,
    kit_set: &str,
    check: bool,
) -> Result<DeployReport, String> {
    apply_deploy_screens_to(opfor, &ingame_bundles(opfor), kit_set, check)
}

/// [`apply_deploy_screens`] on the ingame bundles `bundles` (the BF1943+ overlay's copies, BF43-ERA-02).
///
/// # Errors
/// As [`apply_deploy_screens`].
pub fn apply_deploy_screens_to(
    opfor: &Path,
    bundles: &[PathBuf],
    kit_set: &str,
    check: bool,
) -> Result<DeployReport, String> {
    let mut rep = DeployReport::default();
    if bundles.is_empty() {
        return Ok(rep);
    }
    let stock = if kit_set == BF1943_PACIFIC {
        let p = stock_ingame(opfor);
        Some(
            read_fbrb(&p)
                .map_err(|e| format!("BFBC2's stock mp_common ingame: {e}"))?
                .1,
        )
    } else {
        None
    };
    for path in bundles {
        let (ver, mut entries) = read_fbrb(path)?;
        if set_deploy_screen(&mut entries, kit_set, stock.as_deref())
            .map_err(|e| format!("{}: {e}", path.display()))?
        {
            rep.updated += 1;
            if check {
                rep.mismatches.push(format!(
                    "{}: deploy screen is not kit set {kit_set}'s",
                    path.display()
                ));
            } else {
                write_fbrb(path, ver, &entries, true)?;
            }
        } else {
            rep.already_ok += 1;
        }
    }
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use opfor_vfs::kitsets::BF1943_VANILLA;

    fn e(name: &str, data: &[u8]) -> FbrbEntry {
        FbrbEntry::new(name, "<non-resource>", data.to_vec())
    }

    /// A 2x1 `B8G8R8A8` PC texture.
    fn tex(px: [[u8; 4]; 2]) -> Vec<u8> {
        let mut t = Vec::new();
        for v in [3u32, 0, 9, 1, 2, 1, 0, 1, 8] {
            t.extend(v.to_le_bytes());
        }
        t.resize(92, 0);
        t.extend(px.iter().flatten());
        t
    }

    fn atlas(movie: &str, px: [[u8; 4]; 2]) -> Vec<FbrbEntry> {
        let dir = format!("{movie}_textures_Win32");
        vec![
            FbrbEntry::new(format!("{dir}/atlas0.res"), "ITexture", tex(px)),
            FbrbEntry::new(
                format!("{dir}/atlas0.dbx"),
                "<non-resource>",
                crate::era_parity::tests::atlas_dbx(&format!("{dir}/atlas0")),
            ),
            e(&format!("{dir}/atlas_meta.dbx"), b"meta"),
        ]
    }

    /// An ingame bundle as `era-ui-input-parity` builds it for Vanilla: BF1943's movies and atlases, aliased.
    fn vanilla_bundle() -> Vec<FbrbEntry> {
        let mut b = vec![
            e("Menu/hud_root_cq.res", b"bf1943 hud"),
            e("Menu/hud_root_cq.dbx", b"bf1943 hud dbx"),
            e("Menu/igm_mp_cq.res", b"bf1943 screen"),
            e("Menu/igm_mp_cq.dbx", b"bf1943 dbx"),
        ];
        b.extend(atlas(
            "Menu/hud_root_cq",
            [[10, 20, 30, 255], [1, 2, 3, 255]],
        ));
        // BF1943's paper and brown, and a red accent
        b.extend(atlas(
            "Menu/igm_mp_cq",
            [[30, 45, 60, 255], [200, 230, 242, 255]],
        ));
        b.push(e("Menu/hud_root.res", b"old"));
        b.push(e("Menu/igm_mp.res", b"old"));
        b.push(e("Menu/hud_root.dbx", b"old"));
        b.push(e("Menu/igm_mp.dbx", b"old"));
        set_deploy_screen(&mut b, BF1943_VANILLA, None).unwrap();
        b
    }

    fn stock() -> Vec<FbrbEntry> {
        let mut s = vec![
            e("Menu/hud_root.res", b"bfbc2 hud"),
            e("Menu/hud_root.dbx", b"bfbc2 hud dbx"),
            e("Menu/igm_mp.res", b"bfbc2 screen"),
            e("Menu/igm_mp.dbx", b"bfbc2 dbx"),
        ];
        // BFBC2's grey and orange
        s.extend(atlas(
            "Menu/igm_mp",
            [[128, 128, 128, 255], [0, 160, 255, 9]],
        ));
        s
    }

    fn reread(b: &[FbrbEntry]) -> Vec<FbrbEntry> {
        use x360_frostbite::fbrb::{Bundle, Layout};
        let bytes = Bundle {
            version: 2,
            layout: Layout::default(),
            entries: b.to_vec(),
        }
        .to_bytes()
        .unwrap();
        Bundle::parse(&bytes).unwrap().entries
    }

    fn names(b: &[FbrbEntry]) -> Vec<&str> {
        b.iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn the_deploy_screen_switches_both_ways() {
        let stock = stock();
        let mut b = vanilla_bundle();
        let before = b.clone();
        // Vanilla: aliases of BF1943's movies, with their atlases after the source's
        assert_eq!(find(&b, "Menu/hud_root.res").unwrap().data, b"bf1943 hud");
        assert_eq!(find(&b, "Menu/igm_mp.dbx").unwrap().data, b"bf1943 dbx");
        assert!(find(&b, "Menu/hud_root_textures_Win32/atlas0.res").is_some());
        assert!(!set_deploy_screen(&mut b, BF1943_VANILLA, None).unwrap());

        // BF1943+: BFBC2's pair; its HUD root has no atlas; its deploy atlas recoloured, after igm_mp_cq's
        assert!(set_deploy_screen(&mut b, BF1943_PACIFIC, Some(&stock)).unwrap());
        assert_eq!(find(&b, "Menu/hud_root.res").unwrap().data, b"bfbc2 hud");
        assert_eq!(
            find(&b, "Menu/hud_root.dbx").unwrap().data,
            b"bfbc2 hud dbx"
        );
        assert_eq!(find(&b, "Menu/igm_mp.res").unwrap().data, b"bfbc2 screen");
        assert!(
            !names(&b)
                .iter()
                .any(|n| n.starts_with("Menu/hud_root_textures"))
        );
        let n = names(&b);
        let cq = n
            .iter()
            .position(|n| *n == "Menu/igm_mp_cq_textures_Win32/atlas_meta.dbx")
            .unwrap();
        assert_eq!(n[cq + 1], "Menu/igm_mp_textures_Win32/atlas0.res");
        let t = &find(&b, "Menu/igm_mp_textures_Win32/atlas0.res")
            .unwrap()
            .data;
        let s = &find(&stock, "Menu/igm_mp_textures_Win32/atlas0.res")
            .unwrap()
            .data;
        assert_eq!(t[..92], s[..92], "header kept");
        assert_ne!(t[92..96], s[92..96], "grey recoloured");
        assert_eq!(t[99], 9, "alpha kept");
        assert_eq!(
            find(&b, "Menu/igm_mp_textures_Win32/atlas0.dbx")
                .unwrap()
                .data,
            find(&stock, "Menu/igm_mp_textures_Win32/atlas0.dbx")
                .unwrap()
                .data
        );
        assert!(!set_deploy_screen(&mut b, BF1943_PACIFIC, Some(&stock)).unwrap());
        // and so for the entries as a written bundle reads them back (with their header sizes)
        let mut back = reread(&b);
        assert!(!set_deploy_screen(&mut back, BF1943_PACIFIC, Some(&stock)).unwrap());

        // and back, byte for byte
        assert!(set_deploy_screen(&mut b, BF1943_VANILLA, None).unwrap());
        assert!(crate::era_parity::same_entries(&b, &before));
        let mut back = reread(&b);
        assert!(!set_deploy_screen(&mut back, BF1943_VANILLA, None).unwrap());
        // the Pacific set needs BFBC2's screen
        assert!(set_deploy_screen(&mut b, BF1943_PACIFIC, None).is_err());
        // a bundle without BF1943's HUD is left alone for Vanilla
        let mut plain = vec![e("Menu/igm_mp.res", b"x")];
        assert!(!set_deploy_screen(&mut plain, BF1943_VANILLA, None).unwrap());
    }

    /// A BF1943 movie (a BIGF archive) whose `.apt` member holds `code` at `at`, as the WW2 build's does.
    fn bf1943_movie(name: &str, at: usize, code: &[u8]) -> Vec<u8> {
        let mut apt = vec![0u8; at + code.len() + 8];
        apt[at..at + code.len()].copy_from_slice(code);
        opfor_apt::bigf::write(&[
            opfor_apt::bigf::BigfEntry {
                name: format!("{name}.apt"),
                data: apt,
            },
            opfor_apt::bigf::BigfEntry {
                name: format!("{name}.const"),
                data: vec![1, 2, 3, 4],
            },
        ])
    }

    fn apt_bytes(res: &[u8], name: &str, at: usize, n: usize) -> Vec<u8> {
        let m = opfor_apt::bigf::parse(res).unwrap();
        let apt = m.iter().find(|m| m.name == format!("{name}.apt")).unwrap();
        apt.data[at..at + n].to_vec()
    }

    /// BF43-UI-02: under BFBC2's HUD root (BF1943+) BF1943's crosshair and popups take the in-game way whatever
    /// `_root.loadingMovies` says (the crosshair's debug picker was the green list on the spawned HUD); Vanilla gets
    /// the movies' own bytes back, and each direction is idempotent.
    #[test]
    fn bf1943_children_of_bfbc2_root_take_the_in_game_way() {
        // the WW2 build's bytes: crosshair init's Not, BranchIfTrue +12; popups' Not, BranchIfTrue +400
        let xh = bf1943_movie("hud_crosshair", 0x1234A, &[0x12, 0x9D, 0x0C, 0, 0, 0]);
        let pp = bf1943_movie("hud_popups", 0x5C22, &[0x12, 0x9D, 0x90, 0x01, 0, 0]);
        let mut b = vanilla_bundle();
        b.push(FbrbEntry::new(
            "Menu/hud_crosshair.res",
            "SwfMovie",
            xh.clone(),
        ));
        b.push(FbrbEntry::new(
            "Menu/hud_popups.res",
            "SwfMovie",
            pp.clone(),
        ));
        let before = b.clone();
        // Vanilla: the movies as built
        assert!(!set_deploy_screen(&mut b, BF1943_VANILLA, None).unwrap());

        let stock = stock();
        assert!(set_deploy_screen(&mut b, BF1943_PACIFIC, Some(&stock)).unwrap());
        let x = &find(&b, "Menu/hud_crosshair.res").unwrap().data;
        assert_eq!(
            apt_bytes(x, "hud_crosshair", 0x1234A, 6),
            [0x12, 0x17, 0x59, 0x17, 0x59, 0x17],
            "Not, then Pop and no-op pairs: never the test stub"
        );
        let p = &find(&b, "Menu/hud_popups.res").unwrap().data;
        assert_eq!(
            apt_bytes(p, "hud_popups", 0x5C22, 6),
            [0x17, 0x99, 0x90, 0x01, 0, 0],
            "Pop, BranchAlways past the test set-up"
        );
        assert_eq!(x.len(), xh.len());
        assert!(!set_deploy_screen(&mut b, BF1943_PACIFIC, Some(&stock)).unwrap());

        assert!(set_deploy_screen(&mut b, BF1943_VANILLA, None).unwrap());
        assert!(crate::era_parity::same_entries(&b, &before));
        assert_eq!(find(&b, "Menu/hud_crosshair.res").unwrap().data, xh);
        assert_eq!(find(&b, "Menu/hud_popups.res").unwrap().data, pp);

        // a movie that is not the WW2 build's is refused, not guessed at
        let mut odd = vanilla_bundle();
        odd.push(FbrbEntry::new(
            "Menu/hud_crosshair.res",
            "SwfMovie",
            bf1943_movie("hud_crosshair", 0x1234A, &[0x12, 0x9D, 0x10, 0, 0, 0]),
        ));
        assert!(set_deploy_screen(&mut odd, BF1943_PACIFIC, Some(&stock)).is_err());
    }

    #[test]
    fn a_reversed_patch_swaps_expected_and_new() {
        assert_eq!(
            reversed_patch("# c\nm.apt 10 12 9D -> 17 59   # why\n\n"),
            "m.apt 10 17 59 -> 12 9D"
        );
    }
}
