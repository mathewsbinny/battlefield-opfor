//! Option B Virtual Filesystem (VFS) path router.
//!
//! Translates `BFBC2Game.exe` file requests targeting:
//! - `engine\Dist\win32\package.mft` -> `cache\package.mft` (if present)
//! - `engine\Dist\win32\bundleManifest` -> `cache\bundleManifest` (if present)
//! - `engine\Package\<rel>` -> first enabled `modules\<era>\<rel>` that exists
//! - `engine\Output\win32\<rel>` -> first enabled `modules\<era>\<rel>` that exists
//!
//! Falls back transparently to the untouched `engine\` tree if no module overrides the path.

use std::path::{Path, PathBuf};

use crate::manifest::ModuleManifest;
use crate::modes::{EraId, ModeId};

/// Outcome of routing an intercepted Win32 path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VfsResolution {
    /// Leave the original path untouched.
    PassThrough,
    /// Redirect the Win32 call to this resolved physical path.
    Redirect(PathBuf),
    /// Pretend the file does not exist (used to skip startup logo/splash movies).
    Hide,
}

const SKIPPED_INTRO_MOVIES: &[&str] = &[
    "output/win32/movies/ea_logo_hd.res",
    "output/win32/movies/dolbydigital.res",
    "output/win32/movies/esrb_rating_french_english.res",
    "output/win32/movies/attraction.res",
];

/// Pure, thread-safe VFS router loaded once at `dinput8.dll` / `opfor-host` init.
#[derive(Debug, Clone)]
pub struct VfsRouter {
    engine_dir_lower: String,
    cache_dir: PathBuf,
    /// The active era's module folders, the top layer first (BF1943+'s, then Vanilla's; BF43-ERA-02).
    active_dirs: Vec<PathBuf>,
    module_dirs: Vec<PathBuf>,
    skip_intro_movies: bool,
    bf1943_native_menu: Option<PathBuf>,
    /// The active era (`for_era`): its own `cache/package-<era>.mft` is served first.
    active_era: Option<EraId>,
}

impl VfsRouter {
    /// Build a router from the OPFOR root (`battlefield-opfor/`) and discovered modules.
    #[must_use]
    pub fn new(opfor_root: &Path, modules: &[ModuleManifest]) -> Self {
        Self::with_intro_skip(opfor_root, modules, false)
    }

    /// Build a router with explicit control over whether stock BFBC2 intro movies are hidden.
    #[must_use]
    pub fn with_intro_skip(
        opfor_root: &Path,
        modules: &[ModuleManifest],
        skip_intro_movies: bool,
    ) -> Self {
        Self::for_mode(opfor_root, modules, skip_intro_movies, None)
    }

    /// Build an era-aware router that isolates per-game HUD, menu, font, and minimap overlays
    /// (`menu/hud/*`, `menu/main/*`, `menu/shared/*`, `levels/*/ui/*`) strictly to `active_mode`.
    ///
    /// For BF1943, `config/opfor.ini` `[bf1943] native_menu` (default `true`) routes
    /// `Package/menu/main/mainmenu-00.fbrb` to the ported Xbox 360 menu
    /// ([`BF1943_NATIVE_MENU_REL`]); `native_menu = false`, or a missing native bundle, falls back to
    /// the era's `menu/main/mainmenu-00.fbrb`.
    #[must_use]
    pub fn for_era(
        opfor_root: &Path,
        modules: &[ModuleManifest],
        active_mode: ModeId,
        skip_intro_movies: bool,
    ) -> Self {
        Self::for_era_id(
            opfor_root,
            modules,
            EraId::of_mode(active_mode),
            skip_intro_movies,
        )
    }

    /// [`Self::for_era`] for an era (BF1943+ is its own on BF1943's engine mode, BF43-ERA-02): an overlay era's
    /// module comes first, its base era's next, for every era-isolated and module path.
    #[must_use]
    pub fn for_era_id(
        opfor_root: &Path,
        modules: &[ModuleManifest],
        era: EraId,
        skip_intro_movies: bool,
    ) -> Self {
        let ini = std::fs::read_to_string(opfor_root.join("config").join("opfor.ini"))
            .unwrap_or_default();
        // a UTF-8 byte-order mark (Notepad writes one) would hide the first section
        let ini = ini.strip_prefix('\u{FEFF}').unwrap_or(&ini);
        Self::for_era_id_with(
            opfor_root,
            modules,
            era,
            skip_intro_movies,
            bf1943_native_menu_enabled(ini),
        )
    }

    /// [`Self::for_era`] with the BF1943 native-menu switch given rather than read from `opfor.ini`.
    #[must_use]
    pub fn for_era_with(
        opfor_root: &Path,
        modules: &[ModuleManifest],
        active_mode: ModeId,
        skip_intro_movies: bool,
        bf1943_native_menu: bool,
    ) -> Self {
        Self::for_era_id_with(
            opfor_root,
            modules,
            EraId::of_mode(active_mode),
            skip_intro_movies,
            bf1943_native_menu,
        )
    }

    /// [`Self::for_era_id`] with the BF1943 native-menu switch given rather than read from `opfor.ini`.
    #[must_use]
    pub fn for_era_id_with(
        opfor_root: &Path,
        modules: &[ModuleManifest],
        era: EraId,
        skip_intro_movies: bool,
        bf1943_native_menu: bool,
    ) -> Self {
        let active_dirs: Vec<PathBuf> = era
            .layers()
            .into_iter()
            .filter_map(|layer| {
                modules
                    .iter()
                    .find(|m| m.enabled && m.id.eq_ignore_ascii_case(layer.slug()))
                    .map(|m| m.root_dir.clone())
            })
            .collect();
        // the native menu is Vanilla's (an overlay era does not change it): the bottom layer's
        let native_menu = if era.mode() == ModeId::Bf1943 && bf1943_native_menu {
            active_dirs
                .last()
                .map(|d| d.join(BF1943_NATIVE_MENU_REL.replace('/', "\\")))
        } else {
            None
        };
        let mut router = Self::for_mode(opfor_root, modules, skip_intro_movies, native_menu);
        router.active_dirs = active_dirs;
        router.active_era = Some(era);
        // no cross-era fall-through: a `Package\` or `Output\` path that is not era-isolated may come
        // from the active era's module or an era-neutral one (hub, onslaught, stockmp ...), never
        // from another era's (bfbc1's build_overlay, bf1943's ondemand_awards and ww2_common
        // otherwise loaded in every era)
        router.module_dirs = era_id_module_dirs(modules, era);
        router
    }

    /// Build a router with explicit intro-skip and optional mode-specific native `mainmenu-00.fbrb`.
    #[must_use]
    pub fn for_mode(
        opfor_root: &Path,
        modules: &[ModuleManifest],
        skip_intro_movies: bool,
        bf1943_native_menu: Option<PathBuf>,
    ) -> Self {
        let engine_dir = opfor_root.join("engine");
        let cache_dir = opfor_root.join("cache");
        let module_dirs = modules
            .iter()
            .filter(|m| m.enabled)
            .map(|m| m.root_dir.clone())
            .collect();
        Self {
            engine_dir_lower: normalize_win_path(&engine_dir.to_string_lossy()),
            cache_dir,
            active_dirs: Vec::new(),
            module_dirs,
            skip_intro_movies,
            bf1943_native_menu,
            active_era: None,
        }
    }

    /// Resolve a Win32 path (absolute or relative to `engine\`) using a custom existence probe.
    #[must_use]
    pub fn resolve_with<F>(&self, raw_path: &str, mut exists: F) -> VfsResolution
    where
        F: FnMut(&Path) -> bool,
    {
        let norm = normalize_win_path(raw_path);
        let rel = self.strip_engine_prefix(&norm);

        // 0. Skip stock BFBC2 intro movies only for eras that suppress the BFBC2 title screen (WW2 / BFBC1)
        if self.skip_intro_movies && SKIPPED_INTRO_MOVIES.contains(&rel) {
            if let Some(sub) = rel.strip_prefix("output/win32/") {
                let sub_win = sub.replace('/', "\\");
                for mdir in &self.module_dirs {
                    let cand = mdir.join(&sub_win);
                    if exists(&cand) {
                        return VfsResolution::Redirect(cand);
                    }
                }
            }
            return VfsResolution::Hide;
        }

        // 1. Merged cache manifests (keeps engine/Dist/win32 100% pure stock)
        if rel == "dist/win32/package.mft" {
            // the active era's own manifest (CA0 #6), else the one with every module
            if let Some(era) = self.active_era {
                let cand = self.cache_dir.join(crate::manifest::era_id_mft_name(era));
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
            let cand = self.cache_dir.join("package.mft");
            if exists(&cand) {
                return VfsResolution::Redirect(cand);
            }
        } else if rel == "dist/win32/bundlemanifest" {
            let cand = self.cache_dir.join("bundleManifest");
            if exists(&cand) {
                return VfsResolution::Redirect(cand);
            }
        } else if rel == "dist/win32/overlay-00.fbrb" {
            // An era's own localisation table (written by its era-ui step)
            // comes before the shared cache copy.
            for era_dir in &self.active_dirs {
                let era_cand = era_dir.join("overlay-00.fbrb");
                if exists(&era_cand) {
                    return VfsResolution::Redirect(era_cand);
                }
            }
            let cand = self.cache_dir.join("overlay-00.fbrb");
            if exists(&cand) {
                return VfsResolution::Redirect(cand);
            }
        } else if rel == "package/async/startup-00.fbrb" {
            // IMPORTANT: Only override the Package/ overlay startup bundle (~636 KB).
            // Never override Dist/win32/async/startup-00.fbrb (~1.36 MB base bundle)!
            // Check per-era startup overlay first (carries era-merged Fonts/us_fonts.dbx
            // and font descriptors so console fonts load before menu/shared/fonts_us-00.fbrb).
            for era_dir in &self.active_dirs {
                let era_cand = era_dir.join("async").join("startup-00.fbrb");
                if exists(&era_cand) {
                    return VfsResolution::Redirect(era_cand);
                }
            }
            let cand = self.cache_dir.join("startup-00.fbrb");
            if exists(&cand) {
                return VfsResolution::Redirect(cand);
            }
        }

        // 1b. Era-isolated in-game HUD, minimap, frames, icons, and shared UI overlays
        // (strictly active era only — never leaks BF1943 or BFBC1 HUD into BFBC2 or Vietnam!).
        // Only redirect `Dist/win32/` for full-replacement `Dist`-only bundles (`ingame-00`, `loader-00`).
        // Bundles that exist in BOTH `Dist/win32/` (base) and `Package/` (patch overlay) — such as
        // `menu/shared/fonts_us-00.fbrb`, `menu/main/mainmenu-00.fbrb`, and `streaming_sounds-00.fbrb` —
        // must let `Dist/win32/` pass through to stock base so `Package/` cleanly layers the era delta.
        if let Some(sub) = rel.strip_prefix("dist/win32/")
            && (is_era_isolated_dist_rel(sub) || sub.starts_with("async/levels/"))
        {
            for active_dir in &self.active_dirs {
                let cand = active_dir.join(sub.replace('/', "\\"));
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
            return VfsResolution::PassThrough;
        }
        // 1c. A module's base layer: `Dist/win32/<rel>` -> `modules/<id>/dist/<rel>` (active era first, then the
        // era-neutral modules). Stock bundles have none, so they pass through (FIX7b: the Onslaught levels' bases).
        if let Some(sub) = rel.strip_prefix("dist/win32/") {
            let sub_win = format!(
                "{}\\{}",
                crate::manifest::DIST_LAYER_DIR,
                sub.replace('/', "\\")
            );
            for active_dir in &self.active_dirs {
                let cand = active_dir.join(&sub_win);
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
            for mdir in &self.module_dirs {
                let cand = mdir.join(&sub_win);
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
        }
        if let Some(sub) = rel.strip_prefix("package/") {
            // The era's native main menu (BF1943's ported Xbox 360 menu) comes before the era's
            // `menu/main/mainmenu-00.fbrb`; without it the era-isolated lookup below applies.
            if sub == "menu/main/mainmenu-00.fbrb"
                && let Some(ref native_menu) = self.bf1943_native_menu
                && exists(native_menu)
            {
                return VfsResolution::Redirect(native_menu.clone());
            }
            if is_era_isolated_rel(sub) {
                for active_dir in &self.active_dirs {
                    let cand = active_dir.join(sub.replace('/', "\\"));
                    if exists(&cand) {
                        return VfsResolution::Redirect(cand);
                    }
                }
                return VfsResolution::PassThrough;
            }

            // 2. Package/<rel> -> active era first, then other enabled modules
            let sub_win = sub.replace('/', "\\");
            for active_dir in &self.active_dirs {
                let cand = active_dir.join(&sub_win);
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
            for mdir in &self.module_dirs {
                let cand = mdir.join(&sub_win);
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
        }

        // 3. Output/win32/<rel> -> active era first, then other enabled modules (ai/..., movies/...)
        if let Some(sub) = rel.strip_prefix("output/win32/") {
            let sub_win = sub.replace('/', "\\");
            for active_dir in &self.active_dirs {
                let cand = active_dir.join(&sub_win);
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
            for mdir in &self.module_dirs {
                let cand = mdir.join(&sub_win);
                if exists(&cand) {
                    return VfsResolution::Redirect(cand);
                }
            }
        }

        VfsResolution::PassThrough
    }

    /// Resolve using real filesystem `Path::exists`.
    #[must_use]
    pub fn resolve(&self, raw_path: &str) -> VfsResolution {
        self.resolve_with(raw_path, |p| p.exists())
    }

    fn strip_engine_prefix<'a>(&self, norm: &'a str) -> &'a str {
        let stripped = norm.strip_prefix("./").unwrap_or(norm);
        if let Some(rest) = stripped.strip_prefix(&self.engine_dir_lower) {
            rest.trim_start_matches('/')
        } else {
            stripped
        }
    }
}

/// The enabled modules an era may read from: its own and the era-neutral ones (a module whose id
/// names no era), in discovery order.
#[must_use]
pub fn era_module_dirs(modules: &[ModuleManifest], active_mode: ModeId) -> Vec<PathBuf> {
    era_id_module_dirs(modules, EraId::of_mode(active_mode))
}

/// [`era_module_dirs`] for an era: an overlay era (BF1943+) reads its own module first, then its base era's, then
/// the era-neutral ones; a plain era its own and the era-neutral ones in discovery order. No era reads an overlay
/// era's module but that era itself (BF1943 Vanilla never reads BF1943+'s, BF43-ERA-02).
#[must_use]
pub fn era_id_module_dirs(modules: &[ModuleManifest], era: EraId) -> Vec<PathBuf> {
    let layers = era.layers();
    let mut out: Vec<PathBuf> = Vec::new();
    if layers.len() > 1 {
        for layer in &layers {
            out.extend(
                modules
                    .iter()
                    .filter(|m| m.enabled && m.era_id() == Some(*layer))
                    .map(|m| m.root_dir.clone()),
            );
        }
        out.extend(
            modules
                .iter()
                .filter(|m| m.enabled && m.era_id().is_none())
                .map(|m| m.root_dir.clone()),
        );
        return out;
    }
    modules
        .iter()
        .filter(|m| m.enabled && m.era_id().is_none_or(|e| e == era))
        .map(|m| m.root_dir.clone())
        .collect()
}

/// BF1943's ported Xbox 360 main menu, relative to the `bf1943` module (`opfor-cli bf1943-native-menu`).
pub const BF1943_NATIVE_MENU_REL: &str = "menu/main/mainmenu-bf1943-x360.fbrb";

/// `[bf1943] native_menu` of `config/opfor.ini`: `false` / `0` / `no` / `off` select the fallback
/// menu (the era's `menu/main/mainmenu-00.fbrb`); anything else, or no key, the native one.
#[must_use]
pub fn bf1943_native_menu_enabled(opfor_ini: &str) -> bool {
    let mut in_section = false;
    for raw in opfor_ini.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') {
            in_section = line.eq_ignore_ascii_case("[bf1943]");
            continue;
        }
        if in_section
            && let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case("native_menu")
        {
            let v = v.trim().trim_matches('"').to_ascii_lowercase();
            return !matches!(v.as_str(), "false" | "0" | "no" | "off");
        }
    }
    true
}

/// Returns `true` for `Dist/win32`-only full-replacement bundles that do not have a `Package/`
/// overlay counterpart and must be isolated to the active era.
fn is_era_isolated_dist_rel(sub: &str) -> bool {
    sub == "levels/sp_common/ingame-00.fbrb"
        || sub == "levels/mp_common/ingame-00.fbrb"
        || sub == "levels/sp_common/loader-00.fbrb"
        || sub == "levels/mp_common/loader-00.fbrb"
}

/// Returns `true` for shared HUD/UI/font/ingame bundle paths that must be strictly isolated to the
/// currently active game era (`BFBC2`, `Vietnam`, `BF1943`, or `BFBC1`).
fn is_era_isolated_rel(sub: &str) -> bool {
    is_era_isolated_dist_rel(sub)
        || sub.starts_with("menu/hud/")
        || sub.starts_with("menu/shared/")
        || sub == "streaming_sounds-00.fbrb"
        || sub == "menu/main/mainmenu-00.fbrb"
}

/// Normalize a Windows path for case-insensitive matching (`/` separators, lowercase, no `\\?\`).
#[must_use]
pub fn normalize_win_path(p: &str) -> String {
    let s = p.strip_prefix(r"\\?\").unwrap_or(p);
    let mut out = String::with_capacity(s.len());
    let mut prev_slash = false;
    for ch in s.chars() {
        if ch == '\\' || ch == '/' {
            if !prev_slash {
                out.push('/');
                prev_slash = true;
            }
        } else {
            out.push(ch.to_ascii_lowercase());
            prev_slash = false;
        }
    }
    out.trim_end_matches('/').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// A synthetic install root: nothing is read from it (the tests pass their own existence closures), so any
    /// machine's layout works.
    fn test_root() -> PathBuf {
        std::env::temp_dir().join("opfor-vfs-router-test")
    }

    fn dummy_module(id: &str, root: PathBuf) -> ModuleManifest {
        ModuleManifest::parse_str(
            &format!("id = \"{id}\"\nname = \"{id}\"\nenabled = true\n"),
            root,
        )
        .unwrap()
    }

    #[test]
    fn the_active_eras_package_mft_is_served() {
        let root = &test_root();
        let mods = vec![dummy_module("bf1943", root.join(r"modules\bf1943"))];
        let ww2 = VfsRouter::for_era_with(root, &mods, ModeId::Bf1943, false, true);
        let all = root.join(r"cache\package.mft");
        let era = root.join(r"cache\package-bf1943.mft");
        let both: HashSet<PathBuf> = [all.clone(), era.clone()].into_iter().collect();
        assert_eq!(
            ww2.resolve_with(r"Dist\win32\package.mft", |p| both.contains(p)),
            VfsResolution::Redirect(era)
        );
        let only_all: HashSet<PathBuf> = [all.clone()].into_iter().collect();
        assert_eq!(
            ww2.resolve_with(r"Dist\win32\package.mft", |p| only_all.contains(p)),
            VfsResolution::Redirect(all),
            "an install not synced since keeps working"
        );
    }

    #[test]
    fn routes_package_and_output_and_cache() {
        let root = &test_root();
        let mods = vec![
            dummy_module("bf1943", root.join(r"modules\bf1943")),
            dummy_module("vietnam", root.join(r"modules\vietnam")),
            dummy_module("bfbc1", root.join(r"modules\bfbc1")),
        ];
        let router = VfsRouter::new(root, &mods);

        let existing: HashSet<PathBuf> = [
            root.join(r"cache\package.mft"),
            root.join(r"modules\vietnam\levels\nam_mp_002cq\level-00.fbrb"),
            root.join(r"modules\bfbc1\ai\levels\mp_beachhead_day1\infantry\pathdata.hpd"),
        ]
        .into_iter()
        .collect();

        // 1. Merged package.mft
        assert_eq!(
            router.resolve_with(r"Dist\win32\package.mft", |p| existing.contains(p)),
            VfsResolution::Redirect(root.join(r"cache\package.mft"))
        );

        // 2. Vietnam level routed out of Package/levels into modules/vietnam/levels
        assert_eq!(
            router.resolve_with(
                &root
                    .join(r"engine\Package\levels\nam_mp_002cq\level-00.fbrb")
                    .to_string_lossy(),
                |p| existing.contains(p)
            ),
            VfsResolution::Redirect(
                root.join(r"modules\vietnam\levels\nam_mp_002cq\level-00.fbrb")
            )
        );

        // 3. BFBC1 pathdata.hpd routed out of Output/win32 into modules/bfbc1/ai
        assert_eq!(
            router.resolve_with(
                r"Output\win32\ai\levels\mp_beachhead_day1\infantry\pathdata.hpd",
                |p| existing.contains(p)
            ),
            VfsResolution::Redirect(
                root.join(r"modules\bfbc1\ai\levels\mp_beachhead_day1\infantry\pathdata.hpd")
            )
        );

        // 4. Stock BFBC2 level passes through untouched
        assert_eq!(
            router.resolve_with(r"Package\levels\mp_001\level-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::PassThrough
        );
    }

    #[test]
    fn isolates_era_ingame_apt_menus() {
        let root = &test_root();
        let mods = vec![
            dummy_module("bf1943", root.join(r"modules\bf1943")),
            dummy_module("bfbc1", root.join(r"modules\bfbc1")),
        ];
        let existing: HashSet<PathBuf> = [
            root.join(r"modules\bfbc1\levels\sp_common\ingame-00.fbrb"),
            root.join(r"modules\bfbc1\levels\mp_common\ingame-00.fbrb"),
            root.join(r"modules\bf1943\levels\mp_common\ingame-00.fbrb"),
        ]
        .into_iter()
        .collect();

        let r_bc1 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc1, true, true);
        let r_43 = VfsRouter::for_era_with(root, &mods, ModeId::Bf1943, true, true);
        let r_bc2 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc2, false, true);

        assert_eq!(
            r_bc1.resolve_with(r"Dist\win32\levels\sp_common\ingame-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::Redirect(root.join(r"modules\bfbc1\levels\sp_common\ingame-00.fbrb"))
        );
        assert_eq!(
            r_43.resolve_with(r"Dist\win32\levels\mp_common\ingame-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::Redirect(root.join(r"modules\bf1943\levels\mp_common\ingame-00.fbrb"))
        );
        // BFBC2 must NEVER see BFBC1 or BF1943 ingame menus!
        assert_eq!(
            r_bc2.resolve_with(r"Dist\win32\levels\sp_common\ingame-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::PassThrough
        );
        assert_eq!(
            r_bc2.resolve_with(r"Package\levels\mp_common\ingame-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::PassThrough
        );
    }

    #[test]
    fn preserves_base_dist_for_menu_and_font_overlays() {
        let root = &test_root();
        let mods = vec![
            dummy_module("bf1943", root.join(r"modules\bf1943")),
            dummy_module("bfbc1", root.join(r"modules\bfbc1")),
        ];
        let existing: HashSet<PathBuf> = [
            root.join(r"modules\bf1943\menu\main\mainmenu-00.fbrb"),
            root.join(r"modules\bf1943\menu\shared\fonts_us-00.fbrb"),
            root.join(r"modules\bfbc1\menu\main\mainmenu-00.fbrb"),
        ]
        .into_iter()
        .collect();

        let r_43 = VfsRouter::for_era_with(root, &mods, ModeId::Bf1943, true, true);
        let r_bc1 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc1, true, true);

        // Dist/win32 base bundles must pass through so base textures & SWFs remain mounted
        assert_eq!(
            r_43.resolve_with(r"Dist\win32\menu\main\mainmenu-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::PassThrough
        );
        assert_eq!(
            r_43.resolve_with(r"Dist\win32\menu\shared\fonts_us-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::PassThrough
        );
        assert_eq!(
            r_bc1.resolve_with(r"Dist\win32\menu\main\mainmenu-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::PassThrough
        );
        // Package overlays still redirect strictly to the active era
        assert_eq!(
            r_43.resolve_with(r"Package\menu\main\mainmenu-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::Redirect(root.join(r"modules\bf1943\menu\main\mainmenu-00.fbrb"))
        );
        assert_eq!(
            r_43.resolve_with(r"Package\menu\shared\fonts_us-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::Redirect(root.join(r"modules\bf1943\menu\shared\fonts_us-00.fbrb"))
        );
        assert_eq!(
            r_bc1.resolve_with(r"Package\menu\main\mainmenu-00.fbrb", |p| existing
                .contains(p)),
            VfsResolution::Redirect(root.join(r"modules\bfbc1\menu\main\mainmenu-00.fbrb"))
        );
    }

    #[test]
    fn bf1943_native_menu_is_routed_and_switchable() {
        let root = &test_root();
        let mods = vec![
            dummy_module("bf1943", root.join(r"modules\bf1943")),
            dummy_module("bfbc1", root.join(r"modules\bfbc1")),
        ];
        let native = root.join(r"modules\bf1943\menu\main\mainmenu-bf1943-x360.fbrb");
        let fallback = root.join(r"modules\bf1943\menu\main\mainmenu-00.fbrb");
        let bc1_menu = root.join(r"modules\bfbc1\menu\main\mainmenu-00.fbrb");
        let both: HashSet<PathBuf> = [native.clone(), fallback.clone(), bc1_menu.clone()]
            .into_iter()
            .collect();
        let pkg = r"Package\menu\main\mainmenu-00.fbrb";

        // native on (the default): the ported Xbox 360 menu
        let r = VfsRouter::for_era_with(root, &mods, ModeId::Bf1943, true, true);
        assert_eq!(
            r.resolve_with(pkg, |p| both.contains(p)),
            VfsResolution::Redirect(native.clone())
        );
        // Dist stays stock under both settings
        assert_eq!(
            r.resolve_with(r"Dist\win32\menu\main\mainmenu-00.fbrb", |p| both
                .contains(p)),
            VfsResolution::PassThrough
        );
        // native missing: the fallback menu
        let only_fallback: HashSet<PathBuf> = [fallback.clone()].into_iter().collect();
        assert_eq!(
            r.resolve_with(pkg, |p| only_fallback.contains(p)),
            VfsResolution::Redirect(fallback.clone())
        );
        // native off: the fallback menu even when the native one exists
        let r_off = VfsRouter::for_era_with(root, &mods, ModeId::Bf1943, true, false);
        assert_eq!(
            r_off.resolve_with(pkg, |p| both.contains(p)),
            VfsResolution::Redirect(fallback)
        );
        // other eras never see BF1943's native menu
        let r_bc1 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc1, true, true);
        assert_eq!(
            r_bc1.resolve_with(pkg, |p| both.contains(p)),
            VfsResolution::Redirect(bc1_menu)
        );
        let r_bc2 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc2, false, true);
        assert_eq!(
            r_bc2.resolve_with(pkg, |p| both.contains(p)),
            VfsResolution::PassThrough
        );
    }

    #[test]
    fn era_localisation_table_comes_before_the_cache() {
        let root = &test_root();
        let mods = vec![dummy_module("bfbc1", root.join(r"modules\bfbc1"))];
        let era = root.join(r"modules\bfbc1\overlay-00.fbrb");
        let cache = root.join(r"cache\overlay-00.fbrb");
        let ex: HashSet<PathBuf> = [era.clone(), cache.clone()].into_iter().collect();
        let rel = r"Dist\win32\overlay-00.fbrb";
        let r_bc1 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc1, true, true);
        assert_eq!(
            r_bc1.resolve_with(rel, |p| ex.contains(p)),
            VfsResolution::Redirect(era)
        );
        let r_bc2 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc2, false, true);
        assert_eq!(
            r_bc2.resolve_with(rel, |p| ex.contains(p)),
            VfsResolution::Redirect(cache.clone())
        );
        let only_cache: HashSet<PathBuf> = [cache.clone()].into_iter().collect();
        assert_eq!(
            r_bc1.resolve_with(rel, |p| only_cache.contains(p)),
            VfsResolution::Redirect(cache)
        );
    }

    #[test]
    fn no_cross_era_fall_through() {
        let root = &test_root();
        let mods = vec![
            dummy_module("bf1943", root.join(r"modules\bf1943")),
            dummy_module("bfbc1", root.join(r"modules\bfbc1")),
            dummy_module("onslaught", root.join(r"modules\onslaught")),
        ];
        let bc1_overlay = root.join(r"modules\bfbc1\build_overlay-00.fbrb");
        let awards = root.join(r"modules\bf1943\async\ondemand_awards-00.fbrb");
        let ons = root.join(r"modules\onslaught\levels\ons_mp_002\level-00.fbrb");
        let ex: HashSet<PathBuf> = [bc1_overlay.clone(), awards.clone(), ons.clone()]
            .into_iter()
            .collect();
        let r_bc2 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc2, false, true);
        assert_eq!(
            r_bc2.resolve_with(r"Package\build_overlay-00.fbrb", |p| ex.contains(p)),
            VfsResolution::PassThrough
        );
        assert_eq!(
            r_bc2.resolve_with(r"Package\async\ondemand_awards-00.fbrb", |p| ex.contains(p)),
            VfsResolution::PassThrough
        );
        // era-neutral modules stay visible
        assert_eq!(
            r_bc2.resolve_with(r"Package\levels\ons_mp_002\level-00.fbrb", |p| ex
                .contains(p)),
            VfsResolution::Redirect(ons.clone())
        );
        // each era sees its own
        let r_43 = VfsRouter::for_era_with(root, &mods, ModeId::Bf1943, true, true);
        assert_eq!(
            r_43.resolve_with(r"Package\async\ondemand_awards-00.fbrb", |p| ex.contains(p)),
            VfsResolution::Redirect(awards)
        );
        assert_eq!(
            r_43.resolve_with(r"Package\build_overlay-00.fbrb", |p| ex.contains(p)),
            VfsResolution::PassThrough
        );
        let r_bc1 = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc1, true, true);
        assert_eq!(
            r_bc1.resolve_with(r"Package\build_overlay-00.fbrb", |p| ex.contains(p)),
            VfsResolution::Redirect(bc1_overlay)
        );
    }

    #[test]
    fn a_modules_base_layer_serves_dist_and_stock_passes_through() {
        let root = &test_root();
        let mods = vec![
            dummy_module("bfbc1", root.join(r"modules\bfbc1")),
            dummy_module("onslaught", root.join(r"modules\onslaught")),
        ];
        let pkg = root.join(r"modules\onslaught\levels\ons_mp_002\level-00.fbrb");
        let base = root.join(r"modules\onslaught\dist\levels\ons_mp_002\level-00.fbrb");
        let ex: HashSet<PathBuf> = [pkg.clone(), base.clone()].into_iter().collect();
        let r = VfsRouter::for_era_with(root, &mods, ModeId::Bfbc2, false, true);
        let go = |p: &str, ex: &HashSet<PathBuf>| r.resolve_with(p, |c| ex.contains(c));
        let dist = r"Dist\win32\levels\ons_mp_002\level-00.fbrb";
        assert_eq!(go(dist, &ex), VfsResolution::Redirect(base));
        let package = r"Package\levels\ons_mp_002\level-00.fbrb";
        assert_eq!(go(package, &ex), VfsResolution::Redirect(pkg));
        // stock Dist bundles have no module base layer
        let stock = r"Dist\win32\levels\mp_002\level-00.fbrb";
        assert_eq!(go(stock, &ex), VfsResolution::PassThrough);
        // another era's module base layer is not visible
        let bc1_base = root.join(r"modules\bfbc1\dist\levels\mp_harbour_day1\level-00.fbrb");
        let ex2: HashSet<PathBuf> = [bc1_base].into_iter().collect();
        let harbour = r"Dist\win32\levels\mp_harbour_day1\level-00.fbrb";
        assert_eq!(go(harbour, &ex2), VfsResolution::PassThrough);
    }

    #[test]
    fn parses_bf1943_native_menu_flag() {
        assert!(bf1943_native_menu_enabled(""));
        assert!(bf1943_native_menu_enabled("[bf1943]\nnative_menu = true\n"));
        assert!(!bf1943_native_menu_enabled(
            "[bf1943]\nnative_menu = false # fallback\n"
        ));
        assert!(!bf1943_native_menu_enabled("[BF1943]\r\nnative_menu=0\r\n"));
        // the key belongs to [bf1943] only
        assert!(bf1943_native_menu_enabled(
            "[bfbc1]\nnative_menu = false\n[bf1943]\n"
        ));
    }

    /// BF43-ERA-02: BF1943+ reads its own module's bundles first and every other one from Vanilla's; Vanilla never
    /// reads BF1943+'s.
    #[test]
    fn bf1943_plus_overlays_vanilla() {
        let root = &test_root();
        let mods = vec![
            dummy_module("bf1943", root.join(r"modules\bf1943")),
            dummy_module("bf1943plus", root.join(r"modules\bf1943plus")),
            dummy_module("hub", root.join(r"modules\hub")),
        ];
        let v = |rel: &str| root.join(r"modules\bf1943").join(rel);
        let p = |rel: &str| root.join(r"modules\bf1943plus").join(rel);
        let existing: HashSet<PathBuf> = [
            v(r"levels\wake_island_s\level-00.fbrb"),
            v(r"levels\wake_island_s\terrain-00.fbrb"),
            v(r"levels\mp_common\ingame-00.fbrb"),
            v(r"async\startup-00.fbrb"),
            v(r"menu\main\mainmenu-bf1943-x360.fbrb"),
            p(r"levels\wake_island_s\level-00.fbrb"),
            p(r"levels\mp_common\ingame-00.fbrb"),
            p(r"async\startup-00.fbrb"),
            root.join(r"cache\package-bf1943.mft"),
            root.join(r"cache\package-bf1943plus.mft"),
        ]
        .into_iter()
        .collect();
        let plus = VfsRouter::for_era_id_with(root, &mods, EraId::Bf1943Plus, true, true);
        let vanilla = VfsRouter::for_era_with(root, &mods, ModeId::Bf1943, true, true);
        let go = |r: &VfsRouter, path: &str| r.resolve_with(path, |q| existing.contains(q));
        for (path, want_plus, want_vanilla) in [
            (
                r"Package\levels\wake_island_s\level-00.fbrb",
                p(r"levels\wake_island_s\level-00.fbrb"),
                v(r"levels\wake_island_s\level-00.fbrb"),
            ),
            (
                r"Package\levels\wake_island_s\terrain-00.fbrb",
                v(r"levels\wake_island_s\terrain-00.fbrb"),
                v(r"levels\wake_island_s\terrain-00.fbrb"),
            ),
            (
                r"Dist\win32\levels\mp_common\ingame-00.fbrb",
                p(r"levels\mp_common\ingame-00.fbrb"),
                v(r"levels\mp_common\ingame-00.fbrb"),
            ),
            (
                r"Package\async\startup-00.fbrb",
                p(r"async\startup-00.fbrb"),
                v(r"async\startup-00.fbrb"),
            ),
            (
                r"Package\menu\main\mainmenu-00.fbrb",
                v(r"menu\main\mainmenu-bf1943-x360.fbrb"),
                v(r"menu\main\mainmenu-bf1943-x360.fbrb"),
            ),
            (
                r"Dist\win32\package.mft",
                root.join(r"cache\package-bf1943plus.mft"),
                root.join(r"cache\package-bf1943.mft"),
            ),
        ] {
            assert_eq!(
                go(&plus, path),
                VfsResolution::Redirect(want_plus),
                "{path}"
            );
            assert_eq!(
                go(&vanilla, path),
                VfsResolution::Redirect(want_vanilla),
                "{path}"
            );
        }
        assert_eq!(
            era_id_module_dirs(&mods, EraId::Bf1943Plus),
            [
                root.join(r"modules\bf1943plus"),
                root.join(r"modules\bf1943"),
                root.join(r"modules\hub")
            ]
        );
        assert_eq!(
            era_module_dirs(&mods, ModeId::Bf1943),
            [root.join(r"modules\bf1943"), root.join(r"modules\hub")]
        );
        assert_eq!(
            era_module_dirs(&mods, ModeId::Vietnam),
            [root.join(r"modules\hub")]
        );
    }
}
