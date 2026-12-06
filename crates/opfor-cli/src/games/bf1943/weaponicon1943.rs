//! One weapon icon movie per BF1943 session (round BF43-UI-02b).
//!
//! `Menu/weaponicon` is the HUD's library of weapon, gadget and vehicle icons: the kill messages use it, and BFBC2's
//! 4-card deploy screen (`Menu/igm_mp`, BF1943+) imports its `WeaponIcon` symbol for the kit weapon pictures (a frame
//! per weapon name: `Garand`, `WW2 Garand`, `WW2 TNT` ...). Its pictures are textured shapes whose atlas places come
//! from the movie's atlas partition `Menu/weaponicon_textures_Win32/atlas_meta` (one `UITextureAtlasInfo` per image
//! character, keyed by the character id) and its page `atlas0`; the movie's `UIAsset` (`Menu/weaponicon.dbx`, the
//! same partition GUID in BFBC2's and BF1943's) gives the atlas count.
//!
//! A BF1943 session registered three different sets under those names: stock BFBC2's (390 characters, 165 atlas
//! places) from the frontend's stock Dist menu (`Dist/win32/menu/main/mainmenu-00.fbrb`; the BF1943 module's menu,
//! the package layer over it, carried none) and from the BF1943 module's mp_common ingame bundle (stock BFBC2's), and
//! BF1943's (485 characters, 211 places, BFBC2's frames plus the WW2 and Vietnam ones) from ww2_common's loader and
//! ingame bundles. The engine keeps one atlas object per name (`menu/weaponicon_textures_Win32`; 0xF8A7C0 returns the
//! first of the UI's list) and fills its image id map once (0xF9E8F0, from `<name>/atlas_meta`). `[debug]
//! texture_probe` logged that map built with BFBC2's 165 ids while BF1943's movie drew, so every image id of BF1943's
//! own (380, 384, 461 ...) missed and its shapes drew untextured: the white boxes of the BF1943+ deploy screen (M1,
//! M1911, TNT), while the frames both movies share by id drew. With BF1943's set in the module's menus the map holds
//! 211 ids and nothing misses. The texture loads (`FSCommand:loadTexture`, BF43-UI-02's suspicion) are not involved:
//! the probe saw none for them.
//!
//! Stock BFBC2 does the same: its package menu lays the 211-place set over the Dist menu's. Here the BF1943 module's
//! menus (native and fallback) take BF1943's set, the module's mp_common ingame holds the same (as with the minimap
//! icon set, `icons1943::ERA_COMMON_DUPLICATES`, FIX7a), and the era common ingame bundle drops its copy. BF1943's
//! movie is a superset of BFBC2's frame labels, so BFBC2's weapons keep their icons. The WW2 build carries no atlas
//! page partition (`atlas0.dbx`); mp_common's (DICE's `TextureAsset` of that name, ARGB8888 like BF1943's page) goes
//! with the set.

use std::path::Path;

use crate::bfbc1::{FbrbEntry, read_fbrb, write_fbrb};

/// The movie's own entries (lower case): the movie, its `UIAsset`, and every entry of its atlas folder.
#[must_use]
pub fn is_weaponicon_entry(name: &str) -> bool {
    let n = name.replace('\\', "/").to_ascii_lowercase();
    n == "menu/weaponicon.res"
        || n == "menu/weaponicon.dbx"
        || n.starts_with("menu/weaponicon_textures_win32/")
}

const MOVIE: &str = "menu/weaponicon.res";

fn movie_of(entries: &[FbrbEntry]) -> Option<&FbrbEntry> {
    entries.iter().find(|e| e.name.eq_ignore_ascii_case(MOVIE))
}

/// What [`one_weaponicon_set`] did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct WeaponiconSet {
    /// mp_common's entries replaced or added with BF1943's.
    pub placed: Vec<String>,
    /// The era common bundle's copies removed.
    pub dropped: Vec<String>,
    /// The BF1943 module's main menu bundles (native and fallback, relative to the module) that took (or would take)
    /// mp_common's set.
    pub menus: Vec<String>,
    /// No BF1943 movie to place: neither the era common bundle nor its WW2 base holds one (mp_common is left as it
    /// is; after a completed run this is the steady state).
    pub no_source: bool,
}

impl WeaponiconSet {
    #[must_use]
    pub fn changed(&self) -> bool {
        !self.placed.is_empty() || !self.dropped.is_empty() || !self.menus.is_empty()
    }
}

/// Puts `set`'s entries into `bundle`: an entry of the same name takes the set's data, type and flags (in place), a
/// missing one goes after the bundle's last weapon icon entry (or at the end). Returns the names that changed.
fn place_set(bundle: &mut Vec<FbrbEntry>, set: &[FbrbEntry]) -> Vec<String> {
    let mut placed = Vec::new();
    for want in set {
        match bundle
            .iter_mut()
            .find(|e| e.name.eq_ignore_ascii_case(&want.name))
        {
            Some(e)
                if e.data == want.data
                    && e.type_name == want.type_name
                    && e.flags == want.flags => {}
            Some(e) => {
                e.data.clone_from(&want.data);
                e.type_name.clone_from(&want.type_name);
                e.flags = want.flags;
                placed.push(want.name.clone());
            }
            None => {
                let at = bundle
                    .iter()
                    .rposition(|e| is_weaponicon_entry(&e.name))
                    .map_or(bundle.len(), |k| k + 1);
                bundle.insert(at, want.clone());
                placed.push(want.name.clone());
            }
        }
    }
    placed
}

/// Leaves one weapon icon movie, BF1943's, in `mp_common` (the BF1943 module's mp_common ingame entries): BF1943's
/// entries come from `era_common` (ww2_common's ingame entries) or, once that has dropped them, from `ww2_base`
/// (the WW2 build's own ww2_common, `ingame-00.fbrb.ww2base`); `era_common` then drops its copy. A bundle pair
/// already in that state is left as it is; mp_common's atlas page partition is kept when BF1943's set has none.
#[must_use]
pub fn one_weaponicon_set(
    mp_common: &mut Vec<FbrbEntry>,
    era_common: &mut Vec<FbrbEntry>,
    ww2_base: Option<&[FbrbEntry]>,
) -> WeaponiconSet {
    let mut out = WeaponiconSet::default();
    let source: Vec<FbrbEntry> = [Some(era_common.as_slice()), ww2_base]
        .into_iter()
        .flatten()
        .find(|b| movie_of(b).is_some())
        .map(|b| {
            b.iter()
                .filter(|e| is_weaponicon_entry(&e.name))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    if source.is_empty() {
        out.no_source = true;
    } else {
        out.placed = place_set(mp_common, &source);
    }
    // the era common bundle keeps no second copy (only once mp_common holds BF1943's movie)
    let mp_has_bf1943 = match (movie_of(mp_common), movie_of(&source)) {
        (Some(m), Some(s)) => m.data == s.data,
        _ => false,
    };
    if mp_has_bf1943 {
        era_common.retain(|e| {
            let dup = is_weaponicon_entry(&e.name);
            if dup {
                out.dropped.push(e.name.clone());
            }
            !dup
        });
    }
    out
}

/// BF1943's movie: it carries the WW2 frames (`WW2 Garand`, `WW2 TNT` ...), which stock BFBC2's has none of.
#[must_use]
pub fn is_bf1943_movie(movie: &[u8]) -> bool {
    movie.windows(4).any(|w| w == b"WW2 ")
}

/// Lays `mp_common`'s weapon icon set into a BF1943 main menu bundle once that set is BF1943's. The menu is the
/// package layer over stock BFBC2's Dist menu (`Dist/win32/menu/main/mainmenu-00.fbrb`), which carries BFBC2's own
/// set (165 places); the frontend registers it before any level bundle, and the engine fills the atlas object's id map
/// from the first places registered under the name. Stock BFBC2's package menu lays its 211-place set over it the same
/// way. Returns the entries that changed (none when mp_common still holds BFBC2's set).
#[must_use]
pub fn menu_takes_the_set(menu: &mut Vec<FbrbEntry>, mp_common: &[FbrbEntry]) -> Vec<String> {
    if !movie_of(mp_common).is_some_and(|m| is_bf1943_movie(&m.data)) {
        return Vec::new();
    }
    let set: Vec<FbrbEntry> = mp_common
        .iter()
        .filter(|e| is_weaponicon_entry(&e.name))
        .cloned()
        .collect();
    place_set(menu, &set)
}

/// The BF1943 module's main menu bundles (the native one and the fallback), relative to the module.
pub const MENUS: [&str; 2] = [
    opfor_vfs::router::BF1943_NATIVE_MENU_REL,
    "menu/main/mainmenu-00.fbrb",
];

/// [`one_weaponicon_set`] on an install's BF1943 ingame bundles (`modules/bf1943/levels/{mp_common,ww2_common}/
/// ingame-00.fbrb`, the WW2 base `ww2_common/ingame-00.fbrb.ww2base` when present), then [`menu_takes_the_set`] on
/// the module's main menus ([`MENUS`]); with `check`, nothing is written. Returns what was (or would be) done; `None` when the install lacks either ingame bundle.
///
/// # Errors
/// A bundle that does not read or write.
pub fn apply_one_weaponicon_set(
    opfor: &Path,
    check: bool,
) -> Result<Option<WeaponiconSet>, String> {
    let levels = opfor.join("modules").join("bf1943").join("levels");
    let mp_path = levels.join("mp_common").join("ingame-00.fbrb");
    let ww2_path = levels.join("ww2_common").join("ingame-00.fbrb");
    if !mp_path.is_file() || !ww2_path.is_file() {
        return Ok(None);
    }
    let base_path = ww2_path.with_extension("fbrb.ww2base");
    let base = if base_path.is_file() {
        Some(read_fbrb(&base_path)?.1)
    } else {
        None
    };
    let (mp_ver, mut mp) = read_fbrb(&mp_path)?;
    let (ww2_ver, mut ww2) = read_fbrb(&ww2_path)?;
    let mut r = one_weaponicon_set(&mut mp, &mut ww2, base.as_deref());
    let mut menus = Vec::new();
    for rel in MENUS {
        let path = opfor
            .join("modules")
            .join("bf1943")
            .join(rel.replace('/', "\\"));
        if !path.is_file() {
            continue;
        }
        let (ver, mut entries) = read_fbrb(&path)?;
        if !menu_takes_the_set(&mut entries, &mp).is_empty() {
            r.menus.push(rel.to_string());
            menus.push((path, ver, entries));
        }
    }
    if !check {
        for (path, ver, entries) in menus {
            write_fbrb(&path, ver, &entries, true)?;
        }
        if !r.placed.is_empty() {
            write_fbrb(&mp_path, mp_ver, &mp, true)?;
        }
        if !r.dropped.is_empty() {
            write_fbrb(&ww2_path, ww2_ver, &ww2, true)?;
        }
    }
    Ok(Some(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(name: &str, data: &[u8]) -> FbrbEntry {
        FbrbEntry::new(name, "<non-resource>", data.to_vec())
    }

    /// The BF1943 module's mp_common as `era-ui-input-parity` builds it: stock BFBC2's weapon icon movie.
    fn mp() -> Vec<FbrbEntry> {
        vec![
            e("Menu/hud_root.res", b"hud"),
            e("Menu/weaponicon.dbx", b"bfbc2 asset 165"),
            e("Menu/weaponicon.res", b"bfbc2 movie"),
            e(
                "Menu/weaponicon_textures_Win32/atlas_meta.dbx",
                b"bfbc2 places",
            ),
            e("Menu/weaponicon_textures_Win32/atlas0.dbx", b"page asset"),
            e("Menu/weaponicon_textures_Win32/atlas0.res", b"bfbc2 page"),
            e("Menu/igm_mp.res", b"deploy"),
        ]
    }

    /// ww2_common as the WW2 build makes it: BF1943's movie, no atlas page partition.
    fn ww2() -> Vec<FbrbEntry> {
        vec![
            e("Menu/weaponicon.dbx", b"bf1943 asset 211"),
            e("Menu/nam_hudConfig.dbx", b"cfg"),
            e("Menu/weaponicon.res", b"bf1943 movie WW2 Garand"),
            e(
                "Menu/weaponicon_textures_Win32/atlas_meta.dbx",
                b"bf1943 places",
            ),
            e("Menu/weaponicon_textures_Win32/atlas0.res", b"bf1943 page"),
        ]
    }

    fn data<'a>(b: &'a [FbrbEntry], name: &str) -> Option<&'a [u8]> {
        b.iter()
            .find(|e| e.name.eq_ignore_ascii_case(name))
            .map(|e| e.data.as_slice())
    }

    #[test]
    fn the_session_keeps_bf1943s_movie_in_mp_common_only() {
        let (mut m, mut w) = (mp(), ww2());
        let r = one_weaponicon_set(&mut m, &mut w, None);
        assert!(r.changed() && !r.no_source);
        // BF1943's movie, asset, places and page, in mp_common's own places; DICE's page partition kept
        assert_eq!(
            data(&m, "Menu/weaponicon.res"),
            Some(&b"bf1943 movie WW2 Garand"[..])
        );
        assert_eq!(
            data(&m, "Menu/weaponicon.dbx"),
            Some(&b"bf1943 asset 211"[..])
        );
        assert_eq!(
            data(&m, "menu/weaponicon_textures_win32/atlas_meta.dbx"),
            Some(&b"bf1943 places"[..])
        );
        assert_eq!(
            data(&m, "Menu/weaponicon_textures_Win32/atlas0.res"),
            Some(&b"bf1943 page"[..])
        );
        assert_eq!(
            data(&m, "Menu/weaponicon_textures_Win32/atlas0.dbx"),
            Some(&b"page asset"[..])
        );
        assert_eq!(m.len(), 7);
        assert_eq!(m[2].name, "Menu/weaponicon.res");
        // the era common bundle keeps everything else and no copy
        assert_eq!(
            w.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            ["Menu/nam_hudConfig.dbx"]
        );
        assert_eq!(r.dropped.len(), 4);
        // idempotent: a second run (no source left in ww2_common) changes nothing
        let r2 = one_weaponicon_set(&mut m, &mut w, None);
        assert!(!r2.changed());
    }

    #[test]
    fn a_rebuilt_mp_common_takes_bf1943s_movie_from_the_ww2_base() {
        // mp_common rebuilt from stock while ww2_common already dropped its copy: the WW2 base supplies it
        let (mut m, mut w) = (mp(), ww2());
        let base = ww2();
        let _ = one_weaponicon_set(&mut mp(), &mut w, None);
        let r = one_weaponicon_set(&mut m, &mut w, Some(&base));
        assert!(r.changed() && r.dropped.is_empty());
        assert_eq!(
            data(&m, "Menu/weaponicon.res"),
            Some(&b"bf1943 movie WW2 Garand"[..])
        );
        // without any source mp_common is left alone, and the era common bundle keeps what it has
        let (mut m, mut w) = (mp(), vec![e("Menu/nam_hudConfig.dbx", b"cfg")]);
        let r = one_weaponicon_set(&mut m, &mut w, None);
        assert!(r.no_source && !r.changed());
        assert_eq!(data(&m, "Menu/weaponicon.res"), Some(&b"bfbc2 movie"[..]));
    }

    #[test]
    fn a_missing_entry_goes_after_the_movies_own() {
        let mut m: Vec<FbrbEntry> = mp()
            .into_iter()
            .filter(|e| !e.name.ends_with("atlas0.res"))
            .collect();
        let mut w = ww2();
        let _ = one_weaponicon_set(&mut m, &mut w, None);
        let n: Vec<&str> = m.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(n[5], "Menu/weaponicon_textures_Win32/atlas0.res");
        assert_eq!(n[6], "Menu/igm_mp.res");
    }

    /// A BF1943 main menu: the menu's own entries, no weapon icon set (the native one).
    fn menu() -> Vec<FbrbEntry> {
        vec![
            e("Menu/main_root.res", b"root"),
            e("Menu/main_nav.res", b"nav"),
        ]
    }

    #[test]
    fn the_menus_take_mp_commons_set_once_it_is_bf1943s() {
        // the frontend's set is the first registered: the BF1943 menus lay BF1943's over the Dist menu's
        let (mut m, mut w) = (mp(), ww2());
        let _ = one_weaponicon_set(&mut m, &mut w, None);
        let mut native = menu();
        assert_eq!(menu_takes_the_set(&mut native, &m).len(), 5);
        for name in [
            "Menu/weaponicon.dbx",
            "Menu/weaponicon.res",
            "Menu/weaponicon_textures_Win32/atlas_meta.dbx",
            "Menu/weaponicon_textures_Win32/atlas0.dbx",
            "Menu/weaponicon_textures_Win32/atlas0.res",
        ] {
            assert_eq!(data(&native, name), data(&m, name), "{name}");
        }
        assert_eq!(native[0].name, "Menu/main_root.res");
        // the fallback menu holds an older set: swapped in place
        let mut fallback = menu();
        fallback.insert(1, e("Menu/weaponicon.res", b"bf1943 xbox movie WW2 "));
        assert_eq!(menu_takes_the_set(&mut fallback, &m).len(), 5);
        assert_eq!(fallback[1].name, "Menu/weaponicon.res");
        assert_eq!(
            data(&fallback, "Menu/weaponicon.res"),
            Some(&b"bf1943 movie WW2 Garand"[..])
        );
        // idempotent
        assert!(menu_takes_the_set(&mut native, &m).is_empty());
    }

    #[test]
    fn the_menus_keep_their_own_while_mp_common_is_bfbc2s() {
        let mut native = menu();
        assert!(menu_takes_the_set(&mut native, &mp()).is_empty());
        assert_eq!(native.len(), 2);
        assert!(is_bf1943_movie(b"..WW2 TNT.."));
        assert!(!is_bf1943_movie(b"Garand M1911 PKM"));
    }

    #[test]
    fn only_the_movies_own_entries_count() {
        assert!(is_weaponicon_entry("Menu\\WeaponIcon.res"));
        assert!(is_weaponicon_entry(
            "menu/weaponicon_textures_Win32/atlas0.dbx"
        ));
        assert!(!is_weaponicon_entry("Menu/weaponicons.res"));
        assert!(!is_weaponicon_entry("Menu/hud_weaponicon.res"));
    }
}
