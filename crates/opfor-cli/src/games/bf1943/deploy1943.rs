//! BF1943's deploy screen follows the installed kit set (BF43-SETUP-03).
//!
//! The deploy screen is the movie the engine loads as `Menu/igm_mp` from the BF1943 ingame bundles
//! (`modules/bf1943/levels/{mp_common,ww2_common}/ingame-00.fbrb`):
//! - **BF1943 Vanilla**: BF1943's own (`Menu/igm_mp_cq`, the ported Xbox 360 HUD), which `era-ui-input-parity` lays
//!   over `Menu/igm_mp` with its members renamed for the entry ([`crate::era_parity::renamed_movie_members`]). It
//!   lists the three kits named `Infantry`, `Rifleman` and `Scout`.
//! - **the Pacific War**: BFBC2's own 4-card deploy screen, stock `Menu/igm_mp` from BFBC2's `mp_common` ingame
//!   bundle (`engine/Dist/win32/levels/mp_common/ingame-00.fbrb`). It lists any four kits, with the kit portraits
//!   `era-ui-input-parity` writes for `KIT_*_NAM` (CV10b).
//!
//! [`set_deploy_screen`] writes the screen of a kit set into one ingame bundle; both directions are copies of entries
//! the install holds, so the switch goes both ways and gives the same bytes back.

use std::path::{Path, PathBuf};

use opfor_vfs::kitsets::BF1943_PACIFIC;

use crate::bfbc1::{FbrbEntry, read_fbrb, write_fbrb};

/// The deploy screen's entries (`Menu/igm_mp` + extension), lower case.
const IGM_MP: &str = "menu/igm_mp";
/// BF1943's own deploy screen, as the HUD overlay names it.
const IGM_MP_CQ: &str = "menu/igm_mp_cq";

/// The BF1943 ingame bundles holding a deploy screen, under `opfor`.
#[must_use]
pub fn ingame_bundles(opfor: &Path) -> Vec<PathBuf> {
    ["mp_common", "ww2_common"]
        .iter()
        .map(|c| {
            opfor
                .join("modules")
                .join("bf1943")
                .join("levels")
                .join(c)
                .join("ingame-00.fbrb")
        })
        .filter(|p| p.is_file())
        .collect()
}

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

fn find<'a>(entries: &'a [FbrbEntry], lower: &str) -> Option<&'a FbrbEntry> {
    entries.iter().find(|e| e.name.eq_ignore_ascii_case(lower))
}

/// One deploy-screen entry: `(extension, type, flags, data)`.
type ScreenEntry = (&'static str, String, u32, Vec<u8>);

/// The entries the deploy screen of `kit_set` takes, from the bundle's own BF1943 screen (Vanilla) or BFBC2's stock
/// one (`stock`, Pacific). `Ok(None)` for Vanilla in a bundle without BF1943's HUD.
fn wanted(
    entries: &[FbrbEntry],
    kit_set: &str,
    stock: Option<&[FbrbEntry]>,
) -> Result<Option<Vec<ScreenEntry>>, String> {
    let mut out = Vec::new();
    if kit_set == BF1943_PACIFIC {
        let stock = stock
            .ok_or("the Pacific War's deploy screen needs BFBC2's stock mp_common ingame bundle")?;
        for ext in [".res", ".dbx"] {
            let e = find(stock, &format!("{IGM_MP}{ext}"))
                .ok_or_else(|| format!("BFBC2's mp_common ingame has no Menu/igm_mp{ext}"))?;
            out.push((ext, e.type_name.clone(), e.flags, e.data.clone()));
        }
    } else {
        for ext in [".res", ".dbx"] {
            let Some(e) = find(entries, &format!("{IGM_MP_CQ}{ext}")) else {
                return Ok(None);
            };
            let data = if ext == ".res" {
                crate::era_parity::renamed_movie_members(&e.data, "Menu/igm_mp")?
                    .unwrap_or_else(|| e.data.clone())
            } else {
                e.data.clone()
            };
            out.push((ext, e.type_name.clone(), e.flags, data));
        }
    }
    Ok(Some(out))
}

/// Writes the deploy screen of `kit_set` into an ingame bundle's entries; returns whether anything changed.
///
/// # Errors
/// The Pacific set without BFBC2's stock screen (`stock`), or a movie that does not parse.
pub fn set_deploy_screen(
    entries: &mut Vec<FbrbEntry>,
    kit_set: &str,
    stock: Option<&[FbrbEntry]>,
) -> Result<bool, String> {
    let Some(want) = wanted(entries, kit_set, stock)? else {
        return Ok(false);
    };
    let mut changed = false;
    for (ext, type_name, flags, data) in want {
        let lower = format!("{IGM_MP}{ext}");
        match entries
            .iter_mut()
            .find(|e| e.name.eq_ignore_ascii_case(&lower))
        {
            Some(e) if e.data == data && e.type_name == type_name && e.flags == flags => {}
            Some(e) => {
                e.data = data;
                e.type_name = type_name;
                e.flags = flags;
                changed = true;
            }
            None => {
                entries.push(
                    FbrbEntry::new(format!("Menu/igm_mp{ext}"), type_name, data).with_flags(flags),
                );
                changed = true;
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
    let bundles = ingame_bundles(opfor);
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
        let (ver, mut entries) = read_fbrb(&path)?;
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
                write_fbrb(&path, ver, &entries, true)?;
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

    #[test]
    fn the_deploy_screen_switches_both_ways() {
        // not a BIGF archive, so the Vanilla alias is a plain copy
        let mut b = vec![
            e("Menu/igm_mp.res", b"bf1943 screen"),
            e("menu/igm_mp.dbx", b"bf1943 dbx"),
            e("Menu/igm_mp_cq.res", b"bf1943 screen"),
            e("menu/igm_mp_cq.dbx", b"bf1943 dbx"),
        ];
        let stock = vec![
            e("Menu/igm_mp.res", b"bfbc2 screen"),
            e("Menu/igm_mp.dbx", b"bfbc2 dbx"),
        ];
        let before = b.clone();
        assert!(!set_deploy_screen(&mut b, BF1943_VANILLA, None).unwrap());
        assert!(set_deploy_screen(&mut b, BF1943_PACIFIC, Some(&stock)).unwrap());
        assert_eq!(b[0].data, b"bfbc2 screen");
        assert_eq!(b[1].data, b"bfbc2 dbx");
        assert_eq!(b[1].name, "menu/igm_mp.dbx", "the entry keeps its name");
        assert!(!set_deploy_screen(&mut b, BF1943_PACIFIC, Some(&stock)).unwrap());
        assert!(set_deploy_screen(&mut b, BF1943_VANILLA, None).unwrap());
        assert_eq!(b, before);
        // the Pacific set needs BFBC2's screen
        assert!(set_deploy_screen(&mut b, BF1943_PACIFIC, None).is_err());
        // a bundle without BF1943's HUD is left alone for Vanilla
        let mut plain = vec![e("Menu/igm_mp.res", b"x")];
        assert!(!set_deploy_screen(&mut plain, BF1943_VANILLA, None).unwrap());
    }
}
