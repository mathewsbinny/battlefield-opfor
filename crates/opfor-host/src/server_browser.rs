//! Offline Matches Server Browser & `hostMultiplayerLocal` launcher for `opfor-host`.
//!
//! Ported cleanly from `project-opfor-bfbc2/src/dll/server_browser.cpp` + `opfor.cpp`:
//! - Loads `config/maps.ini` and filters matches by the active era (`BFBC2`, `Vietnam`, `BF1943`, `BFBC1`).
//! - Handles `postGetServers`, `serverFilterSettings` auto-fill, and `startServerListMatch`.
//! - Launches selected offline matches in-process via `StartRequest` (`type = 1`, `hostMultiplayerLocal`).
//!
//! The level-catalogue hooks (round SP-2, MV0-9; OPFOR's `server_browser.cpp` `PatchCatalogBaseLevel`,
//! `PatchRowModeName`, `BuildMpMapsDetour`, `StartOnslaughtFromPanel`):
//! - **0x95178F** (a call of 0x6E8650, the level's base name, in the catalogue builder 0x951480): a level name with no
//!   digit (every WW2 level) comes back empty, so its catalogue entry has no level; the wrapper keeps the whole name
//!   then. Every stock level keeps the engine's result.
//! - **0x956C2F** (a call of 0x9293C0, a mode key's catalogue name, in the row writer 0x956A80): the walk returns the
//!   first name of a key, and Coral Sea's `airsuperiority` shares CONQUEST, so Conquest rows found no map; an OPFOR
//!   row's Conquest / Air Superiority entry gets its own catalogue name ([`rules::engine_mode_name`]).
//! - **0x9421F0** (the `extern.multiplayerMaps` builder, the Offline Matches panel's mode and map lists, BFBC2 era
//!   only): handed a copy of the catalogue's records with one ONSLAUGHT record per installed Onslaught map of
//!   `maps.ini` appended (the engine's vector is put back after the call); main_nav's patched `getGMNameLoc` shows the
//!   key as written. The panel's `startFindServer "<level>,0,0"` of such a level starts it as an offline match.

#![allow(dead_code, non_snake_case)]

/// The catalogue hooks' rules, with no game memory (unit-tested).
pub mod rules {
    /// The catalogue's own mode name for an OPFOR row whose key the engine shares: Conquest and Coral Sea's Air
    /// Superiority are both CONQUEST (GameModes/AirSuperiority's MatchmakingQueryID); `None` leaves the engine's walk.
    #[must_use]
    pub fn engine_mode_name(maps_ini_mode: &str) -> Option<&'static str> {
        match maps_ini_mode.to_ascii_lowercase().as_str() {
            "conquest" => Some("conquest"),
            "air superiority" => Some("airsuperiority"),
            _ => None,
        }
    }

    /// The catalogue level for a description's LevelName: the engine's base name (0x6E8650), unless that left nothing
    /// (a name with no digit) - then the LevelName itself. `None`: keep the engine's result as it is.
    #[must_use]
    pub fn catalog_level(level_name: &str, engine_result: &str) -> Option<String> {
        (engine_result.is_empty() && !level_name.is_empty()).then(|| level_name.to_string())
    }

    /// The map or level a BFBC1 menu start names (`hostMultiplayer` / `joinMultiplayer` / `joinSession`): the first
    /// comma field when it is a name, `None` when it is empty or a number. BFBC1's Play Now sends
    /// `startQuickMatch "0"` (unranked) or `"1"` (ranked): a flag, not a map; matched as a name, "0" picked the first
    /// level path holding a 0, `Levels/SP_01_GreenAcres` (round VR4, BC1-MENU-01).
    #[must_use]
    pub fn bfbc1_level_token(args: &str) -> Option<&str> {
        let t = args.split(',').next().unwrap_or("").trim();
        (!t.is_empty() && !t.chars().all(|c| c.is_ascii_digit() || c == '-')).then_some(t)
    }

    /// `startFindServer "<level>,0,0"` from the Offline Matches panel: the level part.
    #[must_use]
    pub fn panel_level(args: &str) -> &str {
        args.split(',').next().unwrap_or("").trim()
    }

    /// The level an Offline Matches JOIN GAME starts as an offline match (round FIX6, VR2's V5): the panel's level when
    /// it names one (`Levels/...`). `None` for All maps (`any`) or no level: that stays the engine's own search.
    #[must_use]
    pub fn panel_host_level(args: &str) -> Option<&str> {
        let level = panel_level(args);
        let named = level.len() > 7
            && level
                .get(..7)
                .is_some_and(|p| p.eq_ignore_ascii_case("Levels/"));
        named.then_some(level)
    }

    /// The panel's `startFindServer "<level>,0,<MODE>"` third field: the game-mode key of the mode list (`CONQUEST`,
    /// `RUSH`, `SQRUSH`, `SQDM`, `ONSLAUGHT`; `ANY` for All game modes), upper-cased; empty when missing. main_root's
    /// startFindServer (0x21F92) writes its first, second and fourth argument; join() passes (level, 0, 0, mode).
    #[must_use]
    pub fn panel_mode(args: &str) -> String {
        args.split(',')
            .nth(2)
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase()
    }

    /// The engine's base name of a level (0x6E8650 for a name without the catalogue's marker): trailing non-digits
    /// cut, so `Levels/MP_009CQ` -> `Levels/MP_009`; a name with no digit is kept whole (as `catalog_level` does).
    #[must_use]
    pub fn base_level(level: &str) -> &str {
        let cut = level.trim_end_matches(|c: char| !c.is_ascii_digit());
        if cut.is_empty() { level } else { cut }
    }

    /// One offline level the panel's JOIN GAME can start: its level path, its mode key (`mode_key_and_players`) and
    /// whether it is an Onslaught level.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PanelLevel<'a> {
        pub level: &'a str,
        pub mode_key: &'a str,
        pub onslaught: bool,
    }

    fn mode_fits(l: &PanelLevel<'_>, mode: &str) -> bool {
        match mode {
            "" | "ANY" => !l.onslaught,
            "ONSLAUGHT" => l.onslaught,
            m => !l.onslaught && l.mode_key.eq_ignore_ascii_case(m),
        }
    }

    /// The level an Offline Matches JOIN GAME starts (round FIX7a, VR3's A1), never the engine's online matchmaking:
    /// - a map (the catalogue's base level, `Levels/MP_009`) with a mode: the level of that map and mode
    ///   (`Levels/MP_009CQ` for CONQUEST); with All game modes the map's first level; a level no entry names is
    ///   started as written;
    /// - All maps (`any`): one of the era's levels of that mode, `pick(n)` choosing the index (random in the host).
    ///
    /// `None` only when nothing fits (no level of that mode).
    #[must_use]
    pub fn panel_join_level<'a>(
        levels: &[PanelLevel<'a>],
        args: &'a str,
        pick: impl FnOnce(usize) -> usize,
    ) -> Option<&'a str> {
        let level = panel_level(args);
        let mode = panel_mode(args);
        if level.is_empty() || level.eq_ignore_ascii_case("any") {
            let fit: Vec<&PanelLevel<'a>> = levels.iter().filter(|l| mode_fits(l, &mode)).collect();
            if fit.is_empty() {
                return None;
            }
            let i = pick(fit.len()).min(fit.len() - 1);
            return Some(fit[i].level);
        }
        let of_map = |l: &&PanelLevel<'a>| {
            l.level.eq_ignore_ascii_case(level) || base_level(l.level).eq_ignore_ascii_case(level)
        };
        let fit: Vec<&PanelLevel<'a>> = levels
            .iter()
            .filter(of_map)
            .filter(|l| mode_fits(l, &mode))
            .collect();
        fit.iter()
            .find(|l| l.level.eq_ignore_ascii_case(level))
            .or_else(|| fit.first())
            .map(|l| l.level)
            .or_else(|| panel_host_level(args))
    }

    /// The Onslaught level (of `levels`, case-insensitive) the panel's arguments name.
    #[must_use]
    pub fn onslaught_for_panel<'a>(levels: &'a [String], args: &str) -> Option<&'a str> {
        let want = panel_level(args);
        if want.is_empty() {
            return None;
        }
        levels
            .iter()
            .find(|l| l.eq_ignore_ascii_case(want))
            .map(String::as_str)
    }

    /// An ONSLAUGHT `multiplayerMaps` record's five strings: mode key, the map's name key, the level (what
    /// `startFindServer` receives), the picture id, the game mod. `Levels/ONS_MP_002` of map section `MP_002` gives
    /// `ONSLAUGHT`, `MP_002_NAME`, `Levels/ONS_MP_002`, `mp_002`, `BC2`.
    #[must_use]
    pub fn onslaught_record(map_section: &str, level: &str) -> [String; 5] {
        [
            "ONSLAUGHT".to_string(),
            format!("{}_NAME", map_section.to_ascii_uppercase()),
            level.to_string(),
            map_section.to_ascii_lowercase(),
            "BC2".to_string(),
        ]
    }

    /// The level's folder name (`Levels/ONS_MP_002` -> `ons_mp_002`).
    #[must_use]
    pub fn level_folder(level: &str) -> String {
        level
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(level)
            .to_ascii_lowercase()
    }
}

use std::ffi::{CString, c_void};
use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use opfor_vfs::ModeId;

const OPFOR_SERVER_ID: i32 = 0x4F50_4652; // 'OPFR'

// Verified BFBC2Game.exe build 795745 addresses (from bc2.h)
const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
const UI_SERVER_LIST: usize = 0x000C_8958;
const UI_QUERY_DONE: usize = 0x000C_3FBC;

const SERVER_RECORD_SIZE: usize = 0xF0;
const SERVER_RECORD_CTOR: usize = 0x005E_CF60;
const SERVER_RECORD_DTOR: usize = 0x005E_D370;
const REC_ADDRESS: usize = 0x48;
const REC_NAME: usize = 0x54;
const REC_LEVEL: usize = 0x60;
const REC_GAME_MODE: usize = 0x6C;
const REC_PLAYERS: usize = 0x84;
const REC_MAX_PLAYERS: usize = 0x88;
const REC_PING: usize = 0x90;
const REC_ID_A: usize = 0xE0;
const REC_ID_B: usize = 0xE4;

const ADD_SERVER_ROW: usize = 0x0095_6A80;
const WRITE_SERVER_ROWS: usize = 0x0095_8BF0;
const ROW_MODE_TEXT: usize = 0x0095_6C61;
const ROW_MODE_TEXT_END: usize = 0x0095_6C67;
const ROW_MODE_TEXT_BYTES: [u8; 6] = [0x53, 0xE8, 0x59, 0x59, 0x62, 0x00]; // push ebx; call 0xF7C5C0 (MakeString)
const MAKE_STRING: usize = 0x012F_BB40;
const SEND_MENU_EVENT: usize = 0x0092_9A70;
const ACQUIRE_MENU_EVENT: usize = 0x0092_0360;
const EVENT_ADD_STRING: usize = 0x0058_8910;
const EVENT_ADD_VALUE: usize = 0x0058_8940;
const QUEUE_MENU_EVENT: usize = 0x0092_99B0;
const MAKE_BOOL: usize = 0x00F7_C600;

const START_REQUEST_SIZE: usize = 0x110;
const START_REQUEST_CTOR: usize = 0x0075_DF60;
const START_REQUEST_DTOR: usize = 0x0075_EAB0;
const QUEUE_START_REQUEST: usize = 0x0095_6E10;
const START_TYPE_HOST_LOCAL: i32 = 1;
const START_TYPE_SINGLEPLAYER: i32 = 3;

const STRING_ASSIGN_CSTR: usize = 0x0040_14C0;
const STRING_ASSIGN: usize = 0x0042_5080;
const STRING_DTOR: usize = 0x0040_1470;

#[repr(C)]
struct Bc2String {
    begin: *mut u8,
    end: *mut u8,
    capacity: *mut u8,
}

#[derive(Debug, Clone)]
pub struct OfflineMatch {
    pub map_name: String,
    pub mode_name: String,
    pub level_path: String,
    pub mode_key: String,
    pub max_players: i32,
    pub era: ModeId,
    /// the maps.ini section (the map id, `MP_002`)
    pub section: String,
}

struct BrowserTimers {
    auto_fill_at: Option<(usize, Instant)>,
    repeat_query_end_at: Option<(usize, Instant)>,
    last_fill: Option<Instant>,
    last_quick_match: Option<Instant>,
}

static MATCHES: OnceLock<Vec<OfflineMatch>> = OnceLock::new();
static TIMERS: Mutex<BrowserTimers> = Mutex::new(BrowserTimers {
    auto_fill_at: None,
    repeat_query_end_at: None,
    last_fill: None,
    last_quick_match: None,
});

fn classify_era(section: &str, level_path: &str) -> ModeId {
    let s = section.to_ascii_uppercase();
    let l = level_path.to_ascii_uppercase();
    if s.starts_with("NAM_") || l.contains("/NAM_") {
        ModeId::Vietnam
    } else if s.starts_with("WAKE_")
        || s.starts_with("GUADAL")
        || s.starts_with("IWO_")
        || s.starts_with("CORAL_")
        || l.contains("WAKE_ISLAND")
        || l.contains("GUADAL_CANAL")
        || l.contains("IWO_JIMA")
        || l.contains("CORAL_SEA")
    {
        ModeId::Bf1943
    } else if s.starts_with("BFBC1_")
        || l.contains("MP_BEACHHEAD_")
        || l.contains("MP_HARBOUR_")
        || l.contains("MP_IGNITION_")
        || l.contains("MP_MONASTERY_")
        || l.contains("SP_01_GREENACRES")
        || l.contains("SP_02_TRAITOR")
        || l.contains("SP_03_CROSSROADS")
        || l.contains("SP_05_PAR_FOR_THE_COURSE")
        || l.contains("SP_06_HOT_ZONE")
        || l.contains("SP_07_POW")
        || l.contains("SP_08_GHOST_TOWN")
    {
        ModeId::Bfbc1
    } else {
        ModeId::Bfbc2
    }
}

fn mode_key_and_players(mode_name: &str) -> (&'static str, i32) {
    match mode_name.to_ascii_lowercase().as_str() {
        "conquest" => ("CONQUEST", 32),
        "rush" => ("RUSH", 32),
        "gold rush" => ("RUSH", 24),
        "campaign" => ("SP", 1),
        "squad rush" => ("SQRUSH", 8),
        "squad deathmatch" => ("SQDM", 16),
        "onslaught" => ("RUSH", 4),
        "air superiority" => ("CONQUEST", 24),
        _ => ("CONQUEST", 32),
    }
}

/// Load `config/maps.ini` into the offline match catalogue.
pub fn init(opfor_root: &Path) {
    let path = opfor_root.join("config").join("maps.ini");
    let mut list = Vec::new();
    if let Ok(txt) = fs::read_to_string(&path) {
        let mut section = String::new();
        let mut map_name = String::new();
        for raw in txt.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_string();
                map_name = section.clone();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim();
                let v = v.trim();
                if k.eq_ignore_ascii_case("name") {
                    map_name = v.to_string();
                } else if !section.is_empty() && !v.is_empty() {
                    let (mode_key, max_players) = mode_key_and_players(k);
                    let era = classify_era(&section, v);
                    list.push(OfflineMatch {
                        map_name: map_name.clone(),
                        mode_name: k.to_string(),
                        level_path: v.to_string(),
                        mode_key: mode_key.to_string(),
                        max_players,
                        era,
                        section: section.clone(),
                    });
                }
            }
        }
    }
    crate::log_line(&format!(
        "server browser: loaded {} offline matches from {}",
        list.len(),
        path.display()
    ));
    // the Offline Matches panel's ONSLAUGHT records: the maps.ini Onslaught levels that are installed (a level folder
    // in an enabled module or the engine's Package, as the VFS would find it)
    let installed = |level: &str| {
        let folder = rules::level_folder(level);
        let in_modules = fs::read_dir(opfor_root.join("modules"))
            .map(|rd| {
                rd.flatten()
                    .any(|m| m.path().join("levels").join(&folder).is_dir())
            })
            .unwrap_or(false);
        in_modules
            || opfor_root
                .join("engine")
                .join("Package")
                .join("levels")
                .join(&folder)
                .is_dir()
    };
    let ons: Vec<(String, String)> = list
        .iter()
        .filter(|m| m.era == ModeId::Bfbc2 && m.mode_name.eq_ignore_ascii_case("Onslaught"))
        .filter(|m| installed(&m.level_path))
        .map(|m| (m.section.clone(), m.level_path.clone()))
        .collect();
    crate::log_line(&format!(
        "offline matches: {} installed Onslaught maps for the Offline Matches panel",
        ons.len()
    ));
    let _ = ONSLAUGHT_PANEL.set(ons);
    let _ = MATCHES.set(list);
}

/// A `maps.ini` campaign entry (`Campaign=`): a single-player level, never a server or match row.
#[must_use]
pub fn is_campaign(m: &OfflineMatch) -> bool {
    m.mode_name.eq_ignore_ascii_case("Campaign")
}

/// The `maps.ini` entries of `era`, in file order (empty before [`init`]): the console list pages' rows
/// (`console_lists`, MENU-09).
#[must_use]
pub fn era_matches(era: ModeId) -> Vec<OfflineMatch> {
    MATCHES
        .get()
        .map(|v| v.iter().filter(|m| m.era == era).cloned().collect())
        .unwrap_or_default()
}

/// The installed Onslaught maps of `maps.ini`: (section, level).
static ONSLAUGHT_PANEL: OnceLock<Vec<(String, String)>> = OnceLock::new();

/// The levels the Offline Matches panel can start in `era`: every `maps.ini` level of the era but campaign entries,
/// Onslaught only when installed.
fn panel_levels(era: ModeId) -> Vec<rules::PanelLevel<'static>> {
    let installed_ons = ONSLAUGHT_PANEL.get().map(Vec::as_slice).unwrap_or_default();
    MATCHES
        .get()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|m| m.era == era && !m.mode_name.eq_ignore_ascii_case("Campaign"))
        .filter_map(|m| {
            let onslaught = m.mode_name.eq_ignore_ascii_case("Onslaught");
            let ok = !onslaught
                || installed_ons
                    .iter()
                    .any(|(_, l)| l.eq_ignore_ascii_case(&m.level_path));
            ok.then_some(rules::PanelLevel {
                level: &m.level_path,
                mode_key: &m.mode_key,
                onslaught,
            })
        })
        .collect()
}

/// A random index below `n` (All maps), from the process's hash seed and the clock.
fn random_index(n: usize) -> usize {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos()),
    );
    (h.finish() % n.max(1) as u64) as usize
}

#[cfg(target_arch = "x86")]
unsafe fn ui_manager() -> *mut c_void {
    unsafe { *(UI_MANAGER_GLOBAL as *const *mut c_void) }
}

#[cfg(target_arch = "x86")]
unsafe fn assign_bc2_string(dst: *mut u8, text: &str) {
    if let Ok(cs) = CString::new(text) {
        type AssignCStrFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
        let f: AssignCStrFn = unsafe { std::mem::transmute(STRING_ASSIGN_CSTR) };
        unsafe { f(dst.cast(), std::ptr::null_mut(), cs.as_ptr().cast()) };
    }
}

#[cfg(target_arch = "x86")]
unsafe fn send_query_end(ui: *mut c_void, success: bool) {
    type AcquireFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void;
    type AddStrFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
    type AddValFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32);
    type QueueEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void);
    type MakeBoolFn = unsafe extern "cdecl" fn(i32) -> u32;

    let acquire: AcquireFn = unsafe { std::mem::transmute(ACQUIRE_MENU_EVENT) };
    let add_str: AddStrFn = unsafe { std::mem::transmute(EVENT_ADD_STRING) };
    let add_val: AddValFn = unsafe { std::mem::transmute(EVENT_ADD_VALUE) };
    let queue: QueueEvtFn = unsafe { std::mem::transmute(QUEUE_MENU_EVENT) };
    let make_bool: MakeBoolFn = unsafe { std::mem::transmute(MAKE_BOOL) };

    let evt = unsafe { acquire(ui, std::ptr::null_mut()) };
    if evt.is_null() {
        return;
    }
    unsafe {
        add_str(evt, std::ptr::null_mut(), b"queryEnd\0".as_ptr());
        add_val(evt, std::ptr::null_mut(), make_bool(i32::from(success)));
        queue(ui, std::ptr::null_mut(), evt);
    }
}

#[cfg(target_arch = "x86")]
unsafe fn clear_server_list(ui: *mut c_void) {
    type RecDtorFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
    let dtor: RecDtorFn = unsafe { std::mem::transmute(SERVER_RECORD_DTOR) };
    let list = unsafe { (ui as *mut u8).add(UI_SERVER_LIST) as *mut *mut u8 };
    unsafe {
        let begin = *list;
        let end = *list.add(1);
        if !begin.is_null() && end > begin {
            let mut cur = begin;
            while cur < end {
                dtor(cur.cast(), std::ptr::null_mut());
                cur = cur.add(SERVER_RECORD_SIZE);
            }
        }
        *list.add(1) = begin;
    }
}

#[cfg(target_arch = "x86")]
pub unsafe fn fill_server_list(ui: *mut c_void) {
    if ui.is_null() {
        return;
    }
    let Some(matches) = MATCHES.get() else {
        return;
    };
    let active_mode = crate::hooks::STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2);

    type RecCtorFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
    type RecDtorFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
    type AddRowFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8, i32);
    type WriteRowsFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, i32);
    type SendEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);

    let ctor: RecCtorFn = unsafe { std::mem::transmute(SERVER_RECORD_CTOR) };
    let dtor: RecDtorFn = unsafe { std::mem::transmute(SERVER_RECORD_DTOR) };
    let add_row: AddRowFn = unsafe { std::mem::transmute(ADD_SERVER_ROW) };
    let write_rows: WriteRowsFn = unsafe { std::mem::transmute(WRITE_SERVER_ROWS) };
    let send_evt: SendEvtFn = unsafe { std::mem::transmute(SEND_MENU_EVENT) };

    unsafe {
        send_evt(ui, std::ptr::null_mut(), b"queryBegin\0".as_ptr());
        clear_server_list(ui);
    }

    let mut listed = 0usize;
    for (idx, m) in matches.iter().enumerate() {
        // a campaign level is no server (MENU-09: BFBC1's seven missions were listed as multiplayer rows)
        if m.era != active_mode || is_campaign(m) {
            continue;
        }
        listed += 1;
        let mut rec = [0u8; SERVER_RECORD_SIZE];
        unsafe {
            ctor(rec.as_mut_ptr().cast(), std::ptr::null_mut());
            // BF1943+'s rows are its own (BF43-ERA-02): the same maps, under the era's name
            let title = if active_mode == ModeId::Bf1943 && crate::hooks::is_bf1943_plus() {
                format!("OPFOR 1943+ - {} ({})", m.map_name, m.mode_name)
            } else {
                format!("OPFOR - {} ({})", m.map_name, m.mode_name)
            };
            assign_bc2_string(rec.as_mut_ptr().add(REC_NAME), &title);
            assign_bc2_string(rec.as_mut_ptr().add(REC_ADDRESS), "127.0.0.1");
            assign_bc2_string(rec.as_mut_ptr().add(REC_LEVEL), &m.level_path);
            assign_bc2_string(rec.as_mut_ptr().add(REC_GAME_MODE), &m.mode_key);
            *(rec.as_mut_ptr().add(REC_PLAYERS) as *mut i32) = 0;
            *(rec.as_mut_ptr().add(REC_MAX_PLAYERS) as *mut i32) = m.max_players;
            *(rec.as_mut_ptr().add(REC_PING) as *mut i32) = 0;
            *(rec.as_mut_ptr().add(REC_ID_A) as *mut i32) = OPFOR_SERVER_ID;
            *(rec.as_mut_ptr().add(REC_ID_B) as *mut i32) = idx as i32;
            add_row(ui, std::ptr::null_mut(), rec.as_ptr(), 0);
            dtor(rec.as_mut_ptr().cast(), std::ptr::null_mut());
        }
    }

    unsafe {
        let list_ptr = (ui as *mut u8).add(UI_SERVER_LIST);
        write_rows(ui, std::ptr::null_mut(), list_ptr.cast(), 1);
        *(ui as *mut u8).add(UI_QUERY_DONE) = 1;
        send_query_end(ui, true);
    }

    crate::log_line(&format!(
        "server browser: populated {listed} offline matches for mode={active_mode:?}"
    ));

    if let Ok(mut t) = TIMERS.lock() {
        t.auto_fill_at = None;
        t.last_fill = Some(Instant::now());
        t.repeat_query_end_at = Some((ui as usize, Instant::now() + Duration::from_millis(250)));
    }
}

/// Queue a start of `level_path` the way the menus' `hostMultiplayerLocal` does (type 1; a campaign level: 3).
#[cfg(target_arch = "x86")]
pub unsafe fn queue_host_local(ui: *mut c_void, level_path: &str) {
    unsafe { queue_start(ui, level_path, None) }
}

/// Queue a StartRequest of `start_type` (None: 1 = hostMultiplayerLocal, or 3 for a campaign level). The
/// per-level start (the Onslaught stopwatch ...) is the start queue's, for every queued start (`start_queue`).
/// Parse BFBC1 / BFBC2 SP difficulty argument (`"0"` = Easy, `"1"` = Normal, `"2"` = Hard;
/// also handles `"level,diff"` pairs). Defaults to `1` (Normal).
#[must_use]
pub fn parse_sp_difficulty(args: &str) -> i32 {
    let trimmed = args.trim();
    let token = trimmed.rsplit(',').next().unwrap_or(trimmed).trim();
    token
        .parse::<i32>()
        .ok()
        .filter(|&d| (0..=2).contains(&d))
        .unwrap_or(1)
}

#[cfg(target_arch = "x86")]
pub unsafe fn queue_start(ui: *mut c_void, level_path: &str, start_type: Option<i32>) {
    unsafe { queue_start_with_difficulty(ui, level_path, start_type, None) };
}

#[cfg(target_arch = "x86")]
pub unsafe fn queue_start_with_difficulty(
    ui: *mut c_void,
    level_path: &str,
    start_type: Option<i32>,
    difficulty: Option<i32>,
) {
    if ui.is_null() {
        return;
    }
    type CtorFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
    type DtorFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void);
    type QueueFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
    type StrAssignCStrFn = unsafe extern "fastcall" fn(*mut Bc2String, *mut c_void, *const u8);
    type StrAssignFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const Bc2String);
    type StrDtorFn = unsafe extern "fastcall" fn(*mut Bc2String, *mut c_void);

    let ctor: CtorFn = unsafe { std::mem::transmute(START_REQUEST_CTOR) };
    let dtor: DtorFn = unsafe { std::mem::transmute(START_REQUEST_DTOR) };
    let queue: QueueFn = unsafe { std::mem::transmute(QUEUE_START_REQUEST) };
    let str_assign_c: StrAssignCStrFn = unsafe { std::mem::transmute(STRING_ASSIGN_CSTR) };
    let str_assign: StrAssignFn = unsafe { std::mem::transmute(STRING_ASSIGN) };
    let str_dtor: StrDtorFn = unsafe { std::mem::transmute(STRING_DTOR) };

    let is_sp = level_path.to_ascii_lowercase().contains("/sp_")
        || level_path.to_ascii_lowercase().starts_with("sp_");
    let start_type = start_type.unwrap_or(if is_sp {
        START_TYPE_SINGLEPLAYER
    } else {
        START_TYPE_HOST_LOCAL
    });
    // `case 3` (0x00951FEC) prepends "Levels/" automatically; passing "Levels/SP_01"
    // produces "Levels/Levels/SP_01" and breaks LevelDescriptionAsset lookup.
    let effective_path = if start_type == START_TYPE_SINGLEPLAYER {
        level_path
            .strip_prefix("Levels/")
            .or_else(|| level_path.strip_prefix("levels/"))
            .or_else(|| level_path.strip_prefix("Levels\\"))
            .or_else(|| level_path.strip_prefix("levels\\"))
            .unwrap_or(level_path)
    } else {
        level_path
    };
    let Ok(cs) = CString::new(effective_path) else {
        return;
    };

    let mut req = [0u8; START_REQUEST_SIZE];
    let mut lvl = Bc2String {
        begin: std::ptr::null_mut(),
        end: std::ptr::null_mut(),
        capacity: std::ptr::null_mut(),
    };
    unsafe {
        ctor(req.as_mut_ptr().cast(), std::ptr::null_mut());
        *(req.as_mut_ptr() as *mut i32) = start_type;
        if let Some(diff) = difficulty {
            *(req.as_mut_ptr().add(0x10) as *mut i32) = diff;
        }
        str_assign_c(&mut lvl, std::ptr::null_mut(), cs.as_ptr().cast());
        str_assign(req.as_mut_ptr().add(4).cast(), std::ptr::null_mut(), &lvl);
        str_dtor(&mut lvl, std::ptr::null_mut());
        queue(ui, std::ptr::null_mut(), req.as_ptr());
        dtor(req.as_mut_ptr().cast(), std::ptr::null_mut());
    }
    crate::log_line(&format!(
        "server browser: queued StartRequest(type={start_type}, diff={difficulty:?}) level='{effective_path}'"
    ));
}

#[cfg(target_arch = "x86")]
unsafe fn join_offline_match(ui: *mut c_void, args: &str) -> bool {
    if ui.is_null() {
        return false;
    }
    let row_str = args.split(',').next().unwrap_or("").trim();
    let Ok(row) = row_str.parse::<usize>() else {
        return false;
    };
    let list = unsafe { (ui as *mut u8).add(UI_SERVER_LIST) as *const *const u8 };
    let (begin, end) = unsafe { (*list, *list.add(1)) };
    if begin.is_null() || end <= begin {
        return false;
    }
    let count = (end as usize - begin as usize) / SERVER_RECORD_SIZE;
    if row >= count {
        return false;
    }
    let rec = unsafe { begin.add(row * SERVER_RECORD_SIZE) };
    let id_a = unsafe { *(rec.add(REC_ID_A) as *const i32) };
    if id_a != OPFOR_SERVER_ID {
        return false;
    }
    let id_b = unsafe { *(rec.add(REC_ID_B) as *const i32) } as usize;
    if let Some(matches) = MATCHES.get() {
        if let Some(m) = matches.get(id_b) {
            unsafe { queue_host_local(ui, &m.level_path) };
            return true;
        }
    }
    false
}

/// Pick a BFBC1 offline level to launch for the Host / Join commands: the level or map the argument names (of the
/// wanted kind, campaign or multiplayer), else the first of that kind.
#[cfg(target_arch = "x86")]
fn resolve_bfbc1_level(args: &str, want_sp: bool) -> String {
    let is_sp = |m: &OfflineMatch| m.level_path.to_ascii_lowercase().contains("/sp_");
    if let Some(matches) = MATCHES.get() {
        if let Some(token) = rules::bfbc1_level_token(args) {
            let needle = token.to_ascii_lowercase();
            if let Some(m) = matches.iter().find(|m| {
                m.era == ModeId::Bfbc1
                    && is_sp(m) == want_sp
                    && (m.level_path.to_ascii_lowercase().contains(&needle)
                        || m.map_name.to_ascii_lowercase().contains(&needle))
            }) {
                return m.level_path.clone();
            }
        }
        if let Some(m) = matches
            .iter()
            .find(|m| m.era == ModeId::Bfbc1 && is_sp(m) == want_sp)
        {
            return m.level_path.clone();
        }
    }
    if want_sp {
        "Levels/SP_01_GreenAcres".to_string()
    } else {
        "Levels/MP_Beachhead_Day1".to_string()
    }
}

/// Intercept main-menu FSCommands for the Offline Server Browser.
/// Returns `true` if handled (skip original dispatcher).
#[cfg(target_arch = "x86")]
pub unsafe fn handle_menu_command(name: &str, args: &str) -> bool {
    let ui = unsafe { ui_manager() };
    if ui.is_null() {
        return false;
    }
    let active_mode = crate::hooks::STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2);

    if active_mode == ModeId::Bfbc1 {
        match name {
            "startFindServer" => {
                unsafe { fill_server_list(ui) };
                return true;
            }
            // Play Now's `startQuickMatch` (a ranked flag, no map) takes the quick match below, as in the other eras
            "hostMultiplayer" | "joinMultiplayer" | "joinSession" => {
                // a row index or no argument names no map: the console list page's row (serverList / mapList,
                // console_lists), else the first Gold Rush map; MENU-09 (an index always started Beachhead Day1)
                let lvl = if rules::bfbc1_level_token(args).is_none() {
                    crate::console_lists::resolve_start_route(ModeId::Bfbc1, name, args)
                        .filter(|l| !l.to_ascii_lowercase().contains("/sp_"))
                        .unwrap_or_else(|| resolve_bfbc1_level(args, false))
                } else {
                    resolve_bfbc1_level(args, false)
                };
                crate::log_line(&format!(
                    "server browser(BFBC1): '{name}' -> host local '{lvl}'"
                ));
                unsafe { queue_host_local(ui, &lvl) };
                return true;
            }
            "newSP" => {
                // B1: BFBC1 New Game always starts SP_01_GreenAcres as START_TYPE_SINGLEPLAYER (3)
                // with the chosen difficulty (0=Easy, 1=Normal, 2=Hard) written at request +0x10.
                let diff = parse_sp_difficulty(args);
                let lvl = "Levels/SP_01_GreenAcres";
                crate::log_line(&format!(
                    "server browser(BFBC1): 'newSP'('{args}') -> start SP '{lvl}' (type=3, diff={diff})"
                ));
                unsafe {
                    queue_start_with_difficulty(ui, lvl, Some(START_TYPE_SINGLEPLAYER), Some(diff));
                }
                return true;
            }
            // B1/B3: `continueSP` passes through to the engine's native case 0x83 so
            // `GameSettings.bin` restores the checkpoint (start type 4); `hooks.rs` sends
            // `continueSPEnd` if no start was queued so the menu never hangs.
            _ => {}
        }
    }

    // the Offline Matches panel's ONSLAUGHT record (0x9421F0): its level starts as an offline match
    if active_mode == ModeId::Bfbc2
        && name == "startFindServer"
        && let Some(ons) = ONSLAUGHT_PANEL.get()
    {
        let levels: Vec<String> = ons.iter().map(|(_, l)| l.clone()).collect();
        if let Some(level) = rules::onslaught_for_panel(&levels, args) {
            crate::log_line(&format!(
                "offline matches: Onslaught '{level}' from the panel -> offline match"
            ));
            unsafe { queue_host_local(ui, level) };
            return true;
        }
    }

    // any other JOIN GAME of the panel (VR2's V5, VR3's A1): there is no server to find offline, and the engine's own
    // matchmaking crashes on its empty server list (0x5FD30A), so the request never reaches it: the chosen map and
    // mode are hosted locally, the way the Ad-Hoc Matches rows start (`join_offline_match`); All maps picks one of
    // the era's levels of that mode at random
    // Play Now / quick match (BF1943's PLAY NOW row sends startQuickMatch "1"; FIX7a session e2): the engine's case
    // starts the same online matchmaking and crashes at 0x5FD30A offline; until the authored mode / map picker (QM),
    // one of the era's levels starts, as All maps does (BFBC1: one of its Gold Rush maps; its campaign levels are
    // not in the panel's list)
    if matches!(
        active_mode,
        ModeId::Bfbc2 | ModeId::Vietnam | ModeId::Bf1943 | ModeId::Bfbc1
    ) && name == "startQuickMatch"
    {
        // BF1943's `action_quickmatch` page polls `startQuickMatch` again immediately after
        // entering the page; debounce so only one local match StartRequest is queued.
        let debounced = TIMERS.lock().is_ok_and(|mut t| {
            let now = Instant::now();
            if t.last_quick_match
                .is_some_and(|prev| now.duration_since(prev) < Duration::from_secs(5))
            {
                true
            } else {
                t.last_quick_match = Some(now);
                false
            }
        });
        if debounced {
            crate::log_line(&format!(
                "offline matches: quick match '{args}' debounced (already queued)"
            ));
            return true;
        }
        let levels = panel_levels(active_mode);
        match rules::panel_join_level(&levels, "any,0,ANY", random_index) {
            Some(level) => {
                crate::log_line(&format!(
                    "offline matches: quick match '{args}' -> offline match '{level}'"
                ));
                unsafe { queue_host_local(ui, level) };
            }
            None => crate::log_line(&format!(
                "offline matches: quick match '{args}': no offline level for {active_mode:?} - nothing started"
            )),
        }
        return true;
    }

    if matches!(active_mode, ModeId::Bfbc2 | ModeId::Vietnam) && name == "startFindServer" {
        let levels = panel_levels(active_mode);
        match rules::panel_join_level(&levels, args, random_index) {
            Some(level) => {
                crate::log_line(&format!(
                    "offline matches: JOIN GAME '{args}' -> offline match '{level}'"
                ));
                unsafe { queue_host_local(ui, level) };
            }
            None => crate::log_line(&format!(
                "offline matches: JOIN GAME '{args}': no offline level of that map and mode - nothing started (the engine's online search is never used offline)"
            )),
        }
        return true;
    }

    match name {
        "serverFilterSettings" => {
            if let Ok(mut t) = TIMERS.lock() {
                let recently_filled = t
                    .last_fill
                    .is_some_and(|lf| lf.elapsed() < Duration::from_millis(500));
                if !recently_filled {
                    t.auto_fill_at =
                        Some((ui as usize, Instant::now() + Duration::from_millis(150)));
                }
            }
            false
        }
        "postGetServers" => {
            unsafe { fill_server_list(ui) };
            true
        }
        "startServerListMatch" => unsafe { join_offline_match(ui, args) },
        _ => false,
    }
}

/// Called once per UI frame from `detour_ui_flags` to service delayed auto-fill and second `queryEnd`.
#[cfg(target_arch = "x86")]
pub unsafe fn on_ui_frame(ui: *mut c_void) {
    if ui.is_null() {
        return;
    }
    let now = Instant::now();
    let mut do_fill = false;
    let mut do_repeat = false;
    if let Ok(mut t) = TIMERS.lock() {
        if let Some((target, at)) = t.auto_fill_at {
            if now >= at {
                t.auto_fill_at = None;
                do_fill = target == ui as usize;
            }
        }
        if let Some((target, at)) = t.repeat_query_end_at {
            if now >= at {
                t.repeat_query_end_at = None;
                do_repeat = target == ui as usize;
            }
        }
    }
    if do_fill {
        unsafe { fill_server_list(ui) };
    }
    if do_repeat {
        unsafe { send_query_end(ui, true) };
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "cdecl" fn row_mode_text(rec: *const u8, original: *const u8) -> *const u8 {
    if rec.is_null() {
        return original;
    }
    let id_a = unsafe { *(rec.add(REC_ID_A) as *const i32) };
    if id_a != OPFOR_SERVER_ID {
        return original;
    }
    let idx = unsafe { *(rec.add(REC_ID_B) as *const i32) } as usize;
    if let Some(matches) = MATCHES.get() {
        if let Some(m) = matches.get(idx) {
            if m.mode_name.eq_ignore_ascii_case("Onslaught") {
                return b"ONSLAUGHT\0".as_ptr();
            }
            if m.mode_name.eq_ignore_ascii_case("Air Superiority") {
                return b"AIR SUPERIORITY\0".as_ptr();
            }
            if m.mode_name.eq_ignore_ascii_case("Gold Rush") {
                return b"GOLD RUSH\0".as_ptr();
            }
            if m.mode_name.eq_ignore_ascii_case("Campaign") {
                return b"CAMPAIGN\0".as_ptr();
            }
        }
    }
    original
}

// --- the level-catalogue hooks (round SP-2; see the module notes) -----------------------------------------------------

/// 0x95178F: `call 0x6E8650` (the level's base name, cdecl(String*), in place) in the catalogue builder 0x951480.
const CATALOG_BASE_CALL: usize = 0x0095_178F;
const CATALOG_BASE_CALL_BYTES: [u8; 5] = [0xE8, 0xBC, 0x6E, 0xD9, 0xFF];
const BASE_LEVEL_NAME: usize = 0x006E_8650;
/// 0x956C2F: `call 0x9293C0` (thiscall(UiManager+0xC3F34, key String*, out String*) -> bool; ret 8) in the row
/// writer 0x956A80; the key is the record's mode-key member (+0x6C).
const ROW_MODE_NAME_CALL: usize = 0x0095_6C2F;
const ROW_MODE_NAME_CALL_BYTES: [u8; 5] = [0xE8, 0x8C, 0x27, 0xFD, 0xFF];
const MODE_NAME_OF_KEY: usize = 0x0092_93C0;
/// 0x9421F0: the `extern.multiplayerMaps` builder (thiscall(owner)): `sub esp, 54h; push ebp; mov ebp, ecx`. Its
/// records (five engine Strings, 0x3C bytes) are the vector at owner +0x38 / +0x3C / +0x40.
const BUILD_MP_MAPS: usize = 0x0094_21F0;
const BUILD_MP_MAPS_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x54, 0x55, 0x8B, 0xE9];
const MP_MAP_RECORD_WORDS: usize = 15;
const MP_MAPS_VECTOR: usize = 0x38;

#[cfg(target_arch = "x86")]
type BuildMpMapsFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void;
#[cfg(target_arch = "x86")]
static ORIG_BUILD_MP_MAPS: OnceLock<BuildMpMapsFn> = OnceLock::new();
/// The ONSLAUGHT records as raw words (begin / end / capacity of five strings that live for the process).
static ONS_RECORDS: OnceLock<Vec<[u32; MP_MAP_RECORD_WORDS]>> = OnceLock::new();

#[cfg(target_arch = "x86")]
fn read_engine_string(s: *const u8) -> String {
    use crate::levelfix::seh::{read_cstr, read_u32};
    let (Some(b), Some(e)) = (read_u32(s as usize), read_u32(s as usize + 4)) else {
        return String::new();
    };
    if b == 0 || e <= b || e - b > 512 {
        return String::new();
    }
    read_cstr(b as usize, (e - b) as usize).unwrap_or_default()
}

#[cfg(target_arch = "x86")]
unsafe extern "cdecl" fn catalog_base_level(s: *mut c_void) {
    type BaseFn = unsafe extern "cdecl" fn(*mut c_void);
    let before = read_engine_string(s.cast());
    unsafe { std::mem::transmute::<usize, BaseFn>(BASE_LEVEL_NAME)(s) };
    let after = read_engine_string(s.cast());
    if let Some(keep) = rules::catalog_level(&before, &after) {
        unsafe { assign_bc2_string(s.cast(), &keep) };
        crate::log_line(&format!(
            "server browser: catalog level '{keep}' kept whole (the engine's base name of it is empty)"
        ));
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn row_mode_name(
    table: *mut c_void,
    edx: *mut c_void,
    key: *const u8,
    out: *mut c_void,
) -> bool {
    type ModeNameFn =
        unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8, *mut c_void) -> bool;
    if !key.is_null() && !out.is_null() {
        let rec = key.wrapping_sub(REC_GAME_MODE);
        let id_a = crate::levelfix::seh::read_u32(rec as usize + REC_ID_A).map(|v| v as i32);
        let id_b = crate::levelfix::seh::read_u32(rec as usize + REC_ID_B).map(|v| v as usize);
        if id_a == Some(OPFOR_SERVER_ID)
            && let Some(m) = id_b.and_then(|i| MATCHES.get().and_then(|ms| ms.get(i)))
            && let Some(name) = rules::engine_mode_name(&m.mode_name)
        {
            unsafe { assign_bc2_string(out.cast(), name) };
            return true;
        }
    }
    unsafe { std::mem::transmute::<usize, ModeNameFn>(MODE_NAME_OF_KEY)(table, edx, key, out) }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_build_mp_maps(
    owner: *mut c_void,
    edx: *mut c_void,
) -> *mut c_void {
    let Some(&orig) = ORIG_BUILD_MP_MAPS.get() else {
        return std::ptr::null_mut();
    };
    let era = crate::hooks::STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2);
    let ons = ONS_RECORDS.get().filter(|r| !r.is_empty());
    let Some(ons) = ons.filter(|_| era == ModeId::Bfbc2 && !owner.is_null()) else {
        return unsafe { orig(owner, edx) };
    };
    let vec =
        unsafe { (owner as *mut u8).add(MP_MAPS_VECTOR) as *mut *mut [u32; MP_MAP_RECORD_WORDS] };
    let (b, e, c) = unsafe { (*vec, *vec.add(1), *vec.add(2)) };
    if b.is_null() || e < b {
        return unsafe { orig(owner, edx) };
    }
    let n = (e as usize - b as usize) / (MP_MAP_RECORD_WORDS * 4);
    let mut list: Vec<[u32; MP_MAP_RECORD_WORDS]> = Vec::with_capacity(n + ons.len());
    list.extend_from_slice(unsafe { std::slice::from_raw_parts(b, n) });
    list.extend_from_slice(ons);
    let lb = list.as_mut_ptr();
    unsafe {
        *vec = lb;
        *vec.add(1) = lb.add(list.len());
        *vec.add(2) = lb.add(list.len());
    }
    let result = unsafe { orig(owner, edx) };
    unsafe {
        *vec = b;
        *vec.add(1) = e;
        *vec.add(2) = c;
    }
    result
}

/// The ONSLAUGHT records' strings, kept for the process (the records point into them).
#[cfg(target_arch = "x86")]
fn build_onslaught_records() -> Vec<[u32; MP_MAP_RECORD_WORDS]> {
    let Some(ons) = ONSLAUGHT_PANEL.get() else {
        return Vec::new();
    };
    ons.iter()
        .filter_map(|(section, level)| {
            let mut words = [0u32; MP_MAP_RECORD_WORDS];
            for (k, s) in rules::onslaught_record(section, level).iter().enumerate() {
                let c: &'static CString = Box::leak(Box::new(CString::new(s.as_str()).ok()?));
                let b = c.as_ptr() as u32;
                let len = c.as_bytes().len() as u32;
                words[k * 3] = b;
                words[k * 3 + 1] = b + len;
                words[k * 3 + 2] = b + len + 1;
            }
            Some(words)
        })
        .collect()
}

/// The catalogue hooks: the two call redirects (checked bytes, then a `call rel32` to the wrapper) and the builder's
/// detour. Each returns 1 when installed.
#[cfg(target_arch = "x86")]
unsafe fn install_catalog_hooks() -> usize {
    use crate::hooks;
    let mut n = 0usize;
    for (site, bytes, target, what) in [
        (
            CATALOG_BASE_CALL,
            CATALOG_BASE_CALL_BYTES,
            catalog_base_level as *const () as usize,
            "catalog base level",
        ),
        (
            ROW_MODE_NAME_CALL,
            ROW_MODE_NAME_CALL_BYTES,
            row_mode_name as *const () as usize,
            "row mode name",
        ),
    ] {
        if !unsafe { hooks::bytes_match(site, &bytes) } {
            crate::log_line(&format!(
                "server browser: {what} call at 0x{site:08X} differs - not redirected"
            ));
            continue;
        }
        let mut call = [0xE8u8, 0, 0, 0, 0];
        call[1..].copy_from_slice(&((target as isize - (site as isize + 5)) as i32).to_le_bytes());
        if unsafe { hooks::write_code(site, &call) } {
            crate::log_line(&format!(
                "server browser: {what} call at 0x{site:08X} redirected"
            ));
            n += 1;
        }
    }
    let _ = ONS_RECORDS.set(build_onslaught_records());
    if let Some(t) = unsafe {
        hooks::install_detour(
            BUILD_MP_MAPS,
            &BUILD_MP_MAPS_PROLOGUE,
            detour_build_mp_maps as *const c_void,
        )
    } {
        let _ = ORIG_BUILD_MP_MAPS
            .set(unsafe { std::mem::transmute::<*const c_void, BuildMpMapsFn>(t) });
        crate::log_line(&format!(
            "offline matches: multiplayerMaps builder 0x{BUILD_MP_MAPS:08X} hooked ({} ONSLAUGHT records, BFBC2 era)",
            ONS_RECORDS.get().map_or(0, Vec::len)
        ));
        n += 1;
    }
    n
}

/// Patch `0x00956C61` so Onslaught and Air Superiority rows display their true mode text, and install the
/// catalogue hooks (0x95178F, 0x956C2F, 0x9421F0).
#[cfg(target_arch = "x86")]
pub unsafe fn install_hooks() -> usize {
    use crate::hooks;
    use crate::win32::{self, MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE};

    let catalog = unsafe { install_catalog_hooks() };
    if !unsafe { hooks::bytes_match(ROW_MODE_TEXT, &ROW_MODE_TEXT_BYTES) } {
        return catalog;
    }
    let stub = unsafe {
        win32::VirtualAlloc(
            std::ptr::null_mut(),
            64,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        ) as *mut u8
    };
    if stub.is_null() {
        return catalog;
    }
    let mut code = Vec::with_capacity(40);
    code.push(0x53); // push ebx (original text)
    code.push(0x57); // push edi (record)
    code.push(0xB8); // mov eax, row_mode_text
    code.extend_from_slice(&(row_mode_text as *const () as u32).to_le_bytes());
    code.extend_from_slice(&[0xFF, 0xD0]); // call eax
    code.extend_from_slice(&[0x83, 0xC4, 0x08]); // add esp, 8
    code.push(0x50); // push eax (replaces original push ebx)
    code.push(0xB8); // mov eax, MakeString
    code.extend_from_slice(&(MAKE_STRING as u32).to_le_bytes());
    code.extend_from_slice(&[0xFF, 0xD0]); // call eax
    let jmp_pos = stub as usize + code.len();
    code.push(0xE9);
    let back = (ROW_MODE_TEXT_END as isize - (jmp_pos as isize + 5)) as i32;
    code.extend_from_slice(&back.to_le_bytes());

    unsafe {
        std::ptr::copy_nonoverlapping(code.as_ptr(), stub, code.len());
        win32::FlushInstructionCache(win32::GetCurrentProcess(), stub.cast(), code.len());
    }

    let mut site = [0x90u8; 6];
    site[0] = 0xE9;
    let rel = (stub as isize - (ROW_MODE_TEXT as isize + 5)) as i32;
    site[1..5].copy_from_slice(&rel.to_le_bytes());
    if unsafe { hooks::write_code(ROW_MODE_TEXT, &site) } {
        crate::log_line(
            "server browser: mode-column text patch installed (ONSLAUGHT / AIR SUPERIORITY)",
        );
        1 + catalog
    } else {
        catalog
    }
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install_hooks() -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_four_eras() {
        assert_eq!(classify_era("MP_001", "Levels/MP_001"), ModeId::Bfbc2);
        assert_eq!(
            classify_era("BC1_OASIS", "Levels/BC1_Oasis_CQ"),
            ModeId::Bfbc2
        );
        assert_eq!(
            classify_era("NAM_MP_002", "Levels/NAM_MP_002CQ"),
            ModeId::Vietnam
        );
        assert_eq!(
            classify_era("WAKE_ISLAND_S", "Levels/WAKE_ISLAND_S"),
            ModeId::Bf1943
        );
        assert_eq!(
            classify_era("BFBC1_OASIS", "Levels/MP_Beachhead_Day1"),
            ModeId::Bfbc1
        );
        assert_eq!(
            classify_era("BFBC1_SP_01", "Levels/SP_01_GreenAcres"),
            ModeId::Bfbc1
        );
    }

    /// The catalogue hooks' rules (OPFOR's server_browser_rules.h CatalogLevel / OnslaughtForPanel and its row mode).
    #[test]
    fn catalogue_rules() {
        use super::rules::*;
        assert_eq!(engine_mode_name("Conquest"), Some("conquest"));
        assert_eq!(engine_mode_name("Air Superiority"), Some("airsuperiority"));
        assert_eq!(
            engine_mode_name("Rush"),
            None,
            "keys no other mode shares stay the engine's walk"
        );
        assert_eq!(engine_mode_name("Onslaught"), None);
        // a digitless WW2 level name kept whole; a stock level keeps the engine's base name
        assert_eq!(
            catalog_level("Levels/WAKE_ISLAND_S", ""),
            Some("Levels/WAKE_ISLAND_S".to_string())
        );
        assert_eq!(catalog_level("Levels/MP_005GR", "Levels/MP_005"), None);
        assert_eq!(catalog_level("", ""), None);
        let levels = vec![
            "Levels/ONS_MP_002".to_string(),
            "Levels/ONS_MP_008".to_string(),
        ];
        assert_eq!(
            onslaught_for_panel(&levels, "levels/ons_mp_008,0,0"),
            Some("Levels/ONS_MP_008")
        );
        assert_eq!(
            onslaught_for_panel(&levels, "Levels/MP_002,0,0"),
            None,
            "a stock level stays the engine's"
        );
        assert_eq!(onslaught_for_panel(&levels, "any"), None);
        assert_eq!(onslaught_for_panel(&levels, ""), None);
        // JOIN GAME on a map: hosted locally; All maps stays the engine's (VR2's V5)
        assert_eq!(panel_host_level("Levels/MP_001,0,0"), Some("Levels/MP_001"));
        assert_eq!(
            panel_host_level(" levels/nam_mp_002 ,0,0"),
            Some("levels/nam_mp_002")
        );
        assert_eq!(panel_host_level("any,0,0"), None);
        assert_eq!(panel_host_level("Levels/,0,0"), None);
        assert_eq!(panel_host_level(""), None);
        assert_eq!(
            onslaught_record("MP_002", "Levels/ONS_MP_002"),
            [
                "ONSLAUGHT",
                "MP_002_NAME",
                "Levels/ONS_MP_002",
                "mp_002",
                "BC2"
            ]
            .map(String::from)
        );
        assert_eq!(level_folder("Levels/ONS_MP_005GR"), "ons_mp_005gr");
    }

    /// BC1-MENU-01: BFBC1's Play Now flag ("0" / "1") names no map, so it never matches a level path holding a digit.
    #[test]
    fn bfbc1_start_tokens() {
        use super::rules::bfbc1_level_token;
        assert_eq!(bfbc1_level_token("0"), None);
        assert_eq!(bfbc1_level_token("1"), None);
        assert_eq!(bfbc1_level_token(""), None);
        assert_eq!(bfbc1_level_token(" 0 ,x"), None);
        assert_eq!(
            bfbc1_level_token("MP_Harbour_Day1,0"),
            Some("MP_Harbour_Day1")
        );
        assert_eq!(bfbc1_level_token("Oasis"), Some("Oasis"));
    }

    /// VR3's A1: what the panel's JOIN GAME starts (main_root writes `<level>,0,<MODE>`; the catalogue's level is the
    /// base level); never the engine's matchmaking.
    #[test]
    fn panel_join_rules() {
        use super::rules::*;
        let l = |level, mode_key, onslaught| PanelLevel {
            level,
            mode_key,
            onslaught,
        };
        let levels = [
            l("Levels/MP_001", "CONQUEST", false),
            l("Levels/MP_001SR", "SQRUSH", false),
            l("Levels/MP_005", "CONQUEST", false),
            l("Levels/MP_005GR", "RUSH", false),
            l("Levels/ONS_MP_005", "RUSH", true),
            l("Levels/MP_009CQ", "CONQUEST", false),
            l("Levels/MP_009GR", "RUSH", false),
        ];
        assert_eq!(panel_mode("any,0,CONQUEST"), "CONQUEST");
        assert_eq!(panel_mode("Levels/MP_001,0,0"), "0");
        assert_eq!(panel_mode("Levels/MP_001"), "");
        assert_eq!(base_level("Levels/MP_009CQ"), "Levels/MP_009");
        assert_eq!(base_level("Levels/MP_001"), "Levels/MP_001");
        assert_eq!(base_level("Levels/WAKE_ISLAND_S"), "Levels/WAKE_ISLAND_S");
        let first = |_: usize| 0;
        // a map + mode: that map's level of the mode, the base level resolved
        assert_eq!(
            panel_join_level(&levels, "Levels/MP_001,0,CONQUEST", first),
            Some("Levels/MP_001")
        );
        assert_eq!(
            panel_join_level(&levels, "Levels/MP_005,0,RUSH", first),
            Some("Levels/MP_005GR")
        );
        assert_eq!(
            panel_join_level(&levels, "Levels/MP_009,0,CONQUEST", first),
            Some("Levels/MP_009CQ")
        );
        assert_eq!(
            panel_join_level(&levels, "levels/mp_009,0,rush", first),
            Some("Levels/MP_009GR")
        );
        // All game modes: the map's first level; never its Onslaught level
        assert_eq!(
            panel_join_level(&levels, "Levels/MP_005,0,ANY", first),
            Some("Levels/MP_005")
        );
        // a level nothing names: started as written (FIX6's rule)
        assert_eq!(
            panel_join_level(&levels, "Levels/MP_099,0,CONQUEST", first),
            Some("Levels/MP_099")
        );
        // All maps: one of the era's levels of the mode
        assert_eq!(
            panel_join_level(&levels, "any,0,RUSH", first),
            Some("Levels/MP_005GR")
        );
        assert_eq!(
            panel_join_level(&levels, "any,0,RUSH", |n| n - 1),
            Some("Levels/MP_009GR")
        );
        assert_eq!(
            panel_join_level(&levels, "any,0,RUSH", |_| 99),
            Some("Levels/MP_009GR"),
            "index clamped"
        );
        assert_eq!(
            panel_join_level(&levels, "any,0,ONSLAUGHT", first),
            Some("Levels/ONS_MP_005")
        );
        let any: Vec<_> = (0..6)
            .map(|i| panel_join_level(&levels, "any,0,ANY", |_| i).unwrap())
            .collect();
        assert!(
            !any.contains(&"Levels/ONS_MP_005"),
            "All game modes never picks an Onslaught level"
        );
        assert_eq!(
            panel_join_level(&levels, "any,0,SQDM", first),
            None,
            "no level of that mode"
        );
        assert_eq!(panel_join_level(&[], "any,0,ANY", first), None);
    }

    /// The redirects' original bytes are `call rel32` to the functions they wrap.
    #[test]
    fn the_redirected_calls_are_the_wrapped_functions() {
        for (site, bytes, target) in [
            (CATALOG_BASE_CALL, CATALOG_BASE_CALL_BYTES, BASE_LEVEL_NAME),
            (
                ROW_MODE_NAME_CALL,
                ROW_MODE_NAME_CALL_BYTES,
                MODE_NAME_OF_KEY,
            ),
        ] {
            assert_eq!(bytes[0], 0xE8);
            let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
            assert_eq!(
                (site as i64 + 5 + i64::from(rel)) as usize,
                target,
                "0x{site:08X}"
            );
        }
    }
}
