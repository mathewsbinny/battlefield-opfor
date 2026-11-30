//! Per-era stateful console services (`XBM3`).
//!
//! Provides:
//! - One-shot `displayAutoSaveWarning` per console era (BF1943, BFBC1).
//! - Save lifecycle state (`isSaving`, `isSettingsDirty`) with atomic writes to each era's
//!   Documents folder (`<userdata_root>/<era>/BFBC2/console_state.ini`, first-use copy via
//!   `userdata::rules::prepare_era_dir`).
//! - Achievements blade (`showAchivementBlade`) trophies overlay toggle.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use opfor_vfs::ModeId;

use crate::userdata::rules as userdata_rules;

/// Per-era runtime service state tracked in memory.
#[derive(Debug, Clone)]
pub struct EraServiceState {
    pub has_profile: bool,
    pub autosave_warning_shown: bool,
    pub is_saving: bool,
    pub is_settings_dirty: bool,
    pub achievements_overlay_open: bool,
    pub save_count: u32,
}

impl Default for EraServiceState {
    fn default() -> Self {
        Self {
            has_profile: true,
            autosave_warning_shown: false,
            is_saving: false,
            is_settings_dirty: false,
            achievements_overlay_open: false,
            save_count: 0,
        }
    }
}

impl EraServiceState {
    /// Returns `true` on the first read (show the auto-save notice once), then `false` thereafter.
    pub fn consume_autosave_warning(&mut self) -> bool {
        if self.autosave_warning_shown {
            false
        } else {
            self.autosave_warning_shown = true;
            true
        }
    }

    /// Toggle the host achievements/trophies overlay (`showAchivementBlade`).
    pub fn toggle_achievements_overlay(&mut self) -> bool {
        self.achievements_overlay_open = !self.achievements_overlay_open;
        self.achievements_overlay_open
    }

    /// Record a completed settings/profile save and clear the dirty flag.
    pub fn record_save(&mut self) {
        self.is_saving = false;
        self.is_settings_dirty = false;
        self.save_count = self.save_count.saturating_add(1);
    }
}

/// Per-era storage layout under the active Documents / userdata root (`XBM3`).
#[derive(Debug, Clone)]
pub struct EraStorage {
    pub userdata_root: PathBuf,
    pub base_bfbc2_dir: PathBuf,
    pub documents_dir: Option<PathBuf>,
}

impl EraStorage {
    #[must_use]
    pub fn new(
        userdata_root: PathBuf,
        base_bfbc2_dir: PathBuf,
        documents_dir: Option<PathBuf>,
    ) -> Self {
        Self {
            userdata_root,
            base_bfbc2_dir,
            documents_dir,
        }
    }

    /// `<userdata_root>/<era>` (e.g. `.../BF1943`, `.../BFBC1`, `.../BFBC2`).
    #[must_use]
    pub fn era_dir(&self, mode: ModeId) -> PathBuf {
        self.userdata_root.join(userdata_rules::era_folder(mode))
    }

    /// `<userdata_root>/<era>/BFBC2` (Frostbite's active per-era settings/saves/stats folder).
    #[must_use]
    pub fn era_game_dir(&self, mode: ModeId) -> PathBuf {
        self.era_dir(mode).join("BFBC2")
    }

    /// `<userdata_root>/<era>/BFBC2/console_state.ini`.
    #[must_use]
    pub fn state_file(&self, mode: ModeId) -> PathBuf {
        self.era_game_dir(mode).join("console_state.ini")
    }

    /// `<userdata_root>/<era>/BFBC2/saves`.
    #[must_use]
    pub fn saves_dir(&self, mode: ModeId) -> PathBuf {
        self.era_game_dir(mode).join("saves")
    }

    /// Ensure the era's Documents folder exists, performing first-use copy from legacy or base BFBC2.
    pub fn ensure_prepared(&self, mode: ModeId, default_settings: &str) -> (bool, usize) {
        let era_dir = self.era_dir(mode);
        let legacy = self
            .documents_dir
            .as_deref()
            .and_then(|docs| userdata_rules::legacy_era_dir(docs, mode));
        let (fresh, copied, _) = userdata_rules::prepare_era_dir(
            &era_dir,
            &self.base_bfbc2_dir,
            legacy.as_deref(),
            default_settings,
        );
        let _ = fs::create_dir_all(self.saves_dir(mode));
        (fresh, copied)
    }

    /// Atomically write `content` to `dest` via a sibling `.tmp` file + rename.
    pub fn write_atomic(dest: &Path, content: &[u8]) -> std::io::Result<()> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = dest.with_extension("tmp");
        fs::write(&tmp, content)?;
        if dest.exists() {
            let _ = fs::remove_file(dest);
        }
        fs::rename(&tmp, dest)
    }

    /// Persist `EraServiceState` atomically to `<era>/BFBC2/console_state.ini`.
    pub fn save_state(&self, mode: ModeId, st: &EraServiceState) -> std::io::Result<()> {
        let body = format!(
            "[console_service]\r\nautosave_warning_shown={}\r\nsave_count={}\r\n",
            u8::from(st.autosave_warning_shown),
            st.save_count
        );
        Self::write_atomic(&self.state_file(mode), body.as_bytes())
    }

    /// Reload persisted `EraServiceState` if present.
    #[must_use]
    pub fn load_state(&self, mode: ModeId) -> EraServiceState {
        let mut st = EraServiceState::default();
        let txt = crate::ini::read(&self.state_file(mode));
        if let Some(v) = crate::ini::get(&txt, "console_service", "autosave_warning_shown") {
            st.autosave_warning_shown = matches!(v.trim(), "1" | "true");
        }
        if let Some(v) = crate::ini::get(&txt, "console_service", "save_count") {
            st.save_count = v.trim().parse().unwrap_or(0);
        }
        st
    }
}

struct GlobalServices {
    bf1943: EraServiceState,
    bfbc1: EraServiceState,
    storage: Option<EraStorage>,
}

impl GlobalServices {
    const fn new() -> Self {
        Self {
            bf1943: EraServiceState {
                has_profile: true,
                autosave_warning_shown: false,
                is_saving: false,
                is_settings_dirty: false,
                achievements_overlay_open: false,
                save_count: 0,
            },
            bfbc1: EraServiceState {
                has_profile: true,
                autosave_warning_shown: false,
                is_saving: false,
                is_settings_dirty: false,
                achievements_overlay_open: false,
                save_count: 0,
            },
            storage: None,
        }
    }

    fn era_mut(&mut self, mode: ModeId) -> Option<&mut EraServiceState> {
        match mode {
            ModeId::Bf1943 => Some(&mut self.bf1943),
            ModeId::Bfbc1 => Some(&mut self.bfbc1),
            _ => None,
        }
    }

    fn era(&self, mode: ModeId) -> Option<&EraServiceState> {
        match mode {
            ModeId::Bf1943 => Some(&self.bf1943),
            ModeId::Bfbc1 => Some(&self.bfbc1),
            _ => None,
        }
    }
}

static SERVICES: Mutex<GlobalServices> = Mutex::new(GlobalServices::new());

/// Initialize per-era console services storage (optional; falls back to `<opfor_root>/user/eras`).
pub fn init(opfor_root: &Path) {
    let storage = EraStorage::new(
        opfor_root.join("user").join("eras"),
        opfor_root.join("user").join("base_bfbc2"),
        None,
    );
    if let Ok(mut g) = SERVICES.lock() {
        g.bf1943 = storage.load_state(ModeId::Bf1943);
        g.bfbc1 = storage.load_state(ModeId::Bfbc1);
        g.storage = Some(storage);
    }
}

/// Consume the one-shot `displayAutoSaveWarning` flag for `mode`.
#[must_use]
pub fn consume_autosave_warning(mode: ModeId) -> bool {
    let Ok(mut g) = SERVICES.lock() else {
        return false;
    };
    let shown_now = g
        .era_mut(mode)
        .is_some_and(EraServiceState::consume_autosave_warning);
    if shown_now {
        if let (Some(storage), Some(st)) = (&g.storage, g.era(mode).cloned()) {
            let _ = storage.save_state(mode, &st);
        }
    }
    shown_now
}

/// Return `(is_saving, is_settings_dirty)` for `mode`.
#[must_use]
pub fn save_flags(mode: ModeId) -> (bool, bool) {
    SERVICES
        .lock()
        .ok()
        .and_then(|g| g.era(mode).map(|s| (s.is_saving, s.is_settings_dirty)))
        .unwrap_or((false, false))
}

/// Handle `saveSettings` / `undoAll` and persist era state atomically.
pub fn on_save_command(mode: ModeId, cmd: &str) {
    let Ok(mut g) = SERVICES.lock() else {
        return;
    };
    if let Some(st) = g.era_mut(mode) {
        if cmd == "saveSettings" {
            st.record_save();
        } else {
            st.is_settings_dirty = false;
        }
    }
    if let (Some(storage), Some(st)) = (&g.storage, g.era(mode).cloned()) {
        let _ = storage.save_state(mode, &st);
    }
}

/// Toggle the host achievements/trophies overlay (`showAchivementBlade`).
#[must_use]
pub fn toggle_achievements_overlay(mode: ModeId) -> bool {
    SERVICES
        .lock()
        .ok()
        .and_then(|mut g| {
            g.era_mut(mode)
                .map(EraServiceState::toggle_achievements_overlay)
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autosave_warning_fires_once_per_era() {
        let mut st = EraServiceState::default();
        assert!(st.has_profile);
        assert!(st.consume_autosave_warning());
        assert!(!st.consume_autosave_warning());
        assert!(!st.consume_autosave_warning());
    }

    #[test]
    fn achievements_overlay_toggles() {
        let mut st = EraServiceState::default();
        assert!(!st.achievements_overlay_open);
        assert!(st.toggle_achievements_overlay());
        assert!(!st.toggle_achievements_overlay());
    }

    #[test]
    fn era_storage_per_era_paths_first_use_copy_and_atomic_write() {
        let tmp = std::env::temp_dir().join(format!("bfo-xbm3-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = tmp.join("userdata");
        let base = tmp.join("base_bfbc2");
        fs::create_dir_all(&base).unwrap();
        fs::write(
            base.join("settings.ini"),
            "[WindowSettings]\r\nWidth=1920\r\n",
        )
        .unwrap();

        let storage = EraStorage::new(root.clone(), base, None);
        assert_eq!(storage.era_dir(ModeId::Bf1943), root.join("BF1943"));
        assert_eq!(storage.era_dir(ModeId::Bfbc1), root.join("BFBC1"));
        assert_eq!(storage.era_dir(ModeId::Bfbc2), root.join("BFBC2"));

        // First-use copy populates BF1943/BFBC2/settings.ini from base
        let (fresh, copied) =
            storage.ensure_prepared(ModeId::Bf1943, "[WindowSettings]\r\nWidth=1280\r\n");
        assert!(fresh);
        assert_eq!(copied, 1);
        assert!(storage.saves_dir(ModeId::Bf1943).is_dir());
        assert!(
            fs::read_to_string(storage.era_game_dir(ModeId::Bf1943).join("settings.ini"))
                .unwrap()
                .contains("1920")
        );

        // Second call is not fresh and does not overwrite
        let (fresh2, copied2) =
            storage.ensure_prepared(ModeId::Bf1943, "[WindowSettings]\r\nWidth=800\r\n");
        assert!(!fresh2);
        assert_eq!(copied2, 0);

        // Atomic state write + reload round-trip
        let mut st = EraServiceState::default();
        assert!(st.consume_autosave_warning());
        st.record_save();
        storage.save_state(ModeId::Bf1943, &st).unwrap();
        assert!(
            !storage
                .state_file(ModeId::Bf1943)
                .with_extension("tmp")
                .exists()
        );

        let loaded = storage.load_state(ModeId::Bf1943);
        assert!(loaded.autosave_warning_shown);
        assert_eq!(loaded.save_count, 1);

        // BFBC1 stays isolated from BF1943
        let bc1 = storage.load_state(ModeId::Bfbc1);
        assert!(!bc1.autosave_warning_shown);
        assert_eq!(bc1.save_count, 0);

        let _ = fs::remove_dir_all(&tmp);
    }
}
