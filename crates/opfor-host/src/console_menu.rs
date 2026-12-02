//! Unified console-menu command registry, value registry, event sender, and `LV1` presence
//! state machine (`XBM2` / `LV1`).
//!
//! Single source of truth: embeds `crates/opfor-cli/menus/console/bf1943.routes` and
//! `bfbc1.routes` directly so `opfor-host` routing can never drift from the `XBM1` rewrite pass.

#![allow(dead_code, non_snake_case)]

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use opfor_vfs::ModeId;

const BF1943_ROUTES_SRC: &str = include_str!("../../opfor-cli/menus/console/bf1943.routes");
const BFBC1_ROUTES_SRC: &str = include_str!("../../opfor-cli/menus/console/bfbc1.routes");

/// `XBM6-BRIEF`: Map a BFBC1 SP level name (with or without `Levels/` prefix, case-insensitive)
/// to its native `MenuConfigAsset.LevelMovies` asset path (`Movies/UIMAspNN`).
#[must_use]
pub fn bfbc1_briefing_movie_for_level(level: &str) -> Option<&'static str> {
    let norm = level
        .trim()
        .replace('\\', "/")
        .to_ascii_lowercase();
    let base = norm.rsplit('/').next().unwrap_or(&norm);
    match base {
        "sp_01_greenacres" => Some("Movies/UIMAsp01"),
        "sp_02_traitor_of_zabograd" => Some("Movies/UIMAsp02"),
        "sp_03_crossroads" => Some("Movies/UIMAsp03"),
        "sp_05_par_for_the_course" => Some("Movies/UIMAsp05"),
        "sp_06_hot_zone" => Some("Movies/UIMAsp06"),
        "sp_07_pow" => Some("Movies/UIMAsp07"),
        "sp_08_ghost_town" => Some("Movies/UIMAsp08"),
        _ => None,
    }
}

/// `XBM6-BRIEF`: Map a BFBC1 UI movie asset path (`Movies/UIMAspNN` or `Movies/credits`)
/// to its staged `modules/bfbc1/movies/*.res` filename.
#[must_use]
pub fn bfbc1_briefing_res_for_movie(movie: &str) -> Option<&'static str> {
    let lower = movie.trim().replace('\\', "/").to_ascii_lowercase();
    let stem = lower.rsplit('/').next().unwrap_or(&lower);
    match stem {
        "uimasp01" | "greenacres" => Some("greenacres.res"),
        "uimasp02" | "zabograd" => Some("zabograd.res"),
        "uimasp03" | "crossroads" => Some("crossroads.res"),
        "uimasp05" | "parcourse" => Some("parcourse.res"),
        "uimasp06" | "hotzone" => Some("hotzone.res"),
        "uimasp07" | "pow" => Some("pow.res"),
        "uimasp08" | "ghosttown" => Some("ghosttown.res"),
        "credits" => Some("credits.res"),
        "uimaintro" | "intro" => Some("intro.res"),
        _ => None,
    }
}

/// `XBM6-BRIEF`: Tracks a BFBC1 mission briefing movie currently playing before a level start.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PendingBriefing {
    pub level: String,
    pub difficulty: String,
    pub movie: String,
}

static PENDING_BRIEFING: Mutex<Option<PendingBriefing>> = Mutex::new(None);

/// Record a pending BFBC1 level start while its briefing movie plays; returns the `Movies/UIMAspNN`
/// asset path to pass to `playUIMovie`, or `None` if the level has no briefing movie.
#[must_use]
pub fn begin_bfbc1_briefing(level: &str, difficulty: &str) -> Option<&'static str> {
    let movie = bfbc1_briefing_movie_for_level(level)?;
    if let Ok(mut slot) = PENDING_BRIEFING.lock() {
        *slot = Some(PendingBriefing {
            level: level.trim().to_string(),
            difficulty: difficulty.trim().to_string(),
            movie: movie.to_string(),
        });
    }
    Some(movie)
}

/// Pop the pending BFBC1 level start once `movieEnd` / `movieStop` / `skipMovie` completes.
#[must_use]
pub fn take_pending_bfbc1_briefing() -> Option<PendingBriefing> {
    PENDING_BRIEFING.lock().ok().and_then(|mut g| g.take())
}

// ---------------------------------------------------------------------------
// Unified event sender (XBM2 / UI4)
// ---------------------------------------------------------------------------

pub mod events {
    #[cfg(target_arch = "x86")]
    use std::ffi::{CString, c_void};

    pub const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
    pub const SEND_MENU_EVENT: usize = 0x0092_9A70;
    pub const ACQUIRE_MENU_EVENT: usize = 0x0092_0360;
    pub const EVENT_ADD_STRING: usize = 0x0058_8910;
    pub const EVENT_ADD_VALUE: usize = 0x0058_8940;
    pub const QUEUE_MENU_EVENT: usize = 0x0092_99B0;
    pub const MAKE_INT: usize = 0x00F7_C5D0;
    pub const MAKE_FLOAT: usize = 0x00F7_C5E0;
    pub const MAKE_BOOL: usize = 0x00F7_C600;
    pub const MAKE_ARRAY: usize = 0x00F7_C610;
    pub const MAKE_STRING: usize = 0x012F_BB40;

    /// Read the live `UIManager*` global (`0x019A4CA8`).
    #[cfg(target_arch = "x86")]
    #[must_use]
    pub unsafe fn ui_manager() -> *mut c_void {
        unsafe { *(UI_MANAGER_GLOBAL as *const *mut c_void) }
    }

    /// Send a zero-argument APT menu event via `0x00929A70`.
    #[cfg(target_arch = "x86")]
    pub unsafe fn send_simple(ui: *mut c_void, event_name: &str) -> bool {
        if ui.is_null() {
            return false;
        }
        let Ok(cstr) = CString::new(event_name) else {
            return false;
        };
        type SendEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
        let send_evt: SendEvtFn = unsafe { std::mem::transmute(SEND_MENU_EVENT) };
        unsafe { send_evt(ui, std::ptr::null_mut(), cstr.as_ptr().cast()) };
        true
    }

    /// Send a menu event with string arguments via `acquire -> add_string -> add_value* -> queue`.
    #[cfg(target_arch = "x86")]
    pub unsafe fn send_with_strings(ui: *mut c_void, event_name: &str, args: &[&str]) -> bool {
        if ui.is_null() {
            return false;
        }
        let Ok(cname) = CString::new(event_name) else {
            return false;
        };
        type AcquireFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void;
        type AddStrFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
        type AddValFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32);
        type QueueEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void);
        type MakeStrFn = unsafe extern "cdecl" fn(*const u8) -> u32;

        let acquire: AcquireFn = unsafe { std::mem::transmute(ACQUIRE_MENU_EVENT) };
        let add_str: AddStrFn = unsafe { std::mem::transmute(EVENT_ADD_STRING) };
        let add_val: AddValFn = unsafe { std::mem::transmute(EVENT_ADD_VALUE) };
        let queue: QueueEvtFn = unsafe { std::mem::transmute(QUEUE_MENU_EVENT) };
        let make_str: MakeStrFn = unsafe { std::mem::transmute(MAKE_STRING) };

        let evt = unsafe { acquire(ui, std::ptr::null_mut()) };
        if evt.is_null() {
            return false;
        }
        unsafe { add_str(evt, std::ptr::null_mut(), cname.as_ptr().cast()) };
        for arg in args {
            let carg = CString::new(*arg).unwrap_or_default();
            let val = unsafe { make_str(carg.as_ptr().cast()) };
            unsafe { add_val(evt, std::ptr::null_mut(), val) };
        }
        unsafe { queue(ui, std::ptr::null_mut(), evt) };
        true
    }

    /// Construct an APT integer value via `0x00F7C5D0`.
    #[cfg(target_arch = "x86")]
    #[must_use]
    pub unsafe fn make_int(v: i32) -> u32 {
        type MakeIntFn = unsafe extern "cdecl" fn(i32) -> u32;
        let f: MakeIntFn = unsafe { std::mem::transmute(MAKE_INT) };
        unsafe { f(v) }
    }

    /// Construct an APT string value via `0x012FBB40`.
    #[cfg(target_arch = "x86")]
    #[must_use]
    pub unsafe fn make_string(s: &str) -> u32 {
        type MakeStrFn = unsafe extern "cdecl" fn(*const u8) -> u32;
        let f: MakeStrFn = unsafe { std::mem::transmute(MAKE_STRING) };
        let cs = CString::new(s).unwrap_or_default();
        unsafe { f(cs.as_ptr().cast()) }
    }

    /// Construct an APT array value via `MakeArray` (`0x00F7C610`, `cdecl(count, values) -> u32`).
    #[cfg(target_arch = "x86")]
    #[must_use]
    pub unsafe fn make_array(values: &[u32]) -> u32 {
        type MakeArrayFn = unsafe extern "cdecl" fn(i32, *const u32) -> u32;
        let f: MakeArrayFn = unsafe { std::mem::transmute(MAKE_ARRAY) };
        let ptr = if values.is_empty() {
            std::ptr::null()
        } else {
            values.as_ptr()
        };
        unsafe { f(values.len() as i32, ptr) }
    }
}

// ---------------------------------------------------------------------------
// Command Registry backed by `bf1943.routes` and `bfbc1.routes` (XBM2)
// ---------------------------------------------------------------------------

/// Parsed action from `bf1943.routes` / `bfbc1.routes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteAction {
    /// Forward unchanged to Frostbite's native dispatcher.
    Pass,
    /// Rewrite the command name before forwarding to Frostbite.
    Rename(String),
    /// Emulated/handled by `opfor-host` (detail names the owning task/subsystem).
    Host(String),
    /// Keep native engine call + allow host hook/overlay (e.g. `startQuickMatch`, `showAchivementBlade`).
    Keep,
    /// Drop cleanly with log/toast (dead Xbox Live / marketplace / tutorial).
    Drop,
    /// Pool-overflow deferred command (dropped/acknowledged offline).
    Defer,
}

/// One row from a `.routes` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteRow {
    pub command: String,
    pub action: RouteAction,
}

/// Parse a `.routes` file (`#` comments, blank lines ignored; `<cmd> <action> [detail]`).
#[must_use]
pub fn parse_routes(src: &str) -> Vec<RouteRow> {
    let mut rows = Vec::new();
    for raw in src.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(cmd) = parts.next() else {
            continue;
        };
        let Some(kind) = parts.next() else {
            continue;
        };
        let detail = parts.next().unwrap_or("");
        let action = match kind {
            "pass" => RouteAction::Pass,
            "rename" => RouteAction::Rename(detail.to_string()),
            "host" => RouteAction::Host(detail.to_string()),
            "keep" => RouteAction::Keep,
            "drop" => RouteAction::Drop,
            "defer" => RouteAction::Defer,
            _ => continue,
        };
        rows.push(RouteRow {
            command: cmd.to_string(),
            action,
        });
    }
    rows
}

fn route_map(mode: ModeId) -> Option<&'static HashMap<String, RouteAction>> {
    static BF1943_MAP: OnceLock<HashMap<String, RouteAction>> = OnceLock::new();
    static BFBC1_MAP: OnceLock<HashMap<String, RouteAction>> = OnceLock::new();
    match mode {
        ModeId::Bf1943 => Some(BF1943_MAP.get_or_init(|| {
            parse_routes(BF1943_ROUTES_SRC)
                .into_iter()
                .map(|r| (r.command, r.action))
                .collect()
        })),
        ModeId::Bfbc1 => Some(BFBC1_MAP.get_or_init(|| {
            parse_routes(BFBC1_ROUTES_SRC)
                .into_iter()
                .map(|r| (r.command, r.action))
                .collect()
        })),
        _ => None,
    }
}

/// Look up a command in the era's `.routes` table.
#[must_use]
pub fn lookup_route(mode: ModeId, cmd: &str) -> Option<&'static RouteAction> {
    route_map(mode).and_then(|m| m.get(cmd))
}

/// What the host's main-menu dispatcher should do with a console-era `FSCommand`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandDisposition {
    /// Forward to Frostbite's native `MainMenuDispatcher` unchanged.
    Pass,
    /// Forward to Frostbite under a renamed command (and optionally rewritten args).
    Remap { name: String, args: Option<String> },
    /// Launch a local in-memory match via `server_browser::queue_host_local` (`LV1`).
    HostLocalMatch(String),
    /// Handled by `opfor-host` (emits zero or more menu events, optionally shows a toast).
    Handled {
        events: Vec<&'static str>,
        toast: Option<&'static str>,
    },
    /// Open the host achievements/trophies overlay (`XBM3`).
    OpenAchievementsOverlay,
    /// Drop cleanly (logged once; engine never sees it).
    Drop,
}

// ---------------------------------------------------------------------------
// LV1 Presence & Sign-In State Machine (per era)
// ---------------------------------------------------------------------------

/// Per-era offline presence & login state machine (`LV1`).
#[derive(Debug, Clone, Default)]
pub struct PresenceState {
    pub bf1943_logged_in: bool,
    pub bfbc1_logged_in: bool,
    pub bf1943_presence_connected: bool,
    pub bfbc1_presence_connected: bool,
    pub bf1943_menu_ready: bool,
    pub tos_accepted: bool,
}

impl PresenceState {
    #[must_use]
    pub fn is_connected(&self, mode: ModeId) -> bool {
        match mode {
            ModeId::Bf1943 => self.bf1943_presence_connected,
            ModeId::Bfbc1 => self.bfbc1_presence_connected,
            _ => false,
        }
    }

    /// Answer `readyToLogin` / `startPressed`: emit `userLogin` then `settingsLoaded`.
    /// Must NOT be one-shot: BFBC1 returns to the splash screen after `Movies/UIMAIntro` / `skipMovie`
    /// and sends `readyToLogin` + `startPressed` a second time.
    pub fn on_login_ready(&mut self, mode: ModeId) -> Vec<&'static str> {
        let flag = match mode {
            ModeId::Bf1943 => &mut self.bf1943_logged_in,
            ModeId::Bfbc1 => &mut self.bfbc1_logged_in,
            _ => return Vec::new(),
        };
        *flag = true;
        vec!["userLogin", "settingsLoaded"]
    }

    /// Answer `presenceRequestOnline`:
    /// - BF1943: `presenceConnected` immediately
    /// - BFBC1: `presenceConnecting` then `presenceConnected`
    pub fn on_presence_request_online(&mut self, mode: ModeId) -> Vec<&'static str> {
        match mode {
            ModeId::Bf1943 => {
                self.bf1943_presence_connected = true;
                vec!["presenceConnected"]
            }
            ModeId::Bfbc1 => {
                self.bfbc1_presence_connected = true;
                vec!["presenceConnecting", "presenceConnected"]
            }
            _ => Vec::new(),
        }
    }

    /// Answer `presenceRestartLogin`, `presenceAcceptTos`, `presenceCreateAccount`.
    pub fn on_presence_ack(&mut self, mode: ModeId, cmd: &str) -> Vec<&'static str> {
        if cmd == "presenceAcceptTos" {
            self.tos_accepted = true;
        }
        match mode {
            ModeId::Bf1943 => {
                self.bf1943_presence_connected = true;
                vec!["presenceConnected"]
            }
            ModeId::Bfbc1 => {
                let first = !self.bfbc1_presence_connected;
                self.bfbc1_presence_connected = true;
                if first {
                    vec!["presenceConnecting", "presenceConnected"]
                } else {
                    vec!["presenceConnected"]
                }
            }
            _ => Vec::new(),
        }
    }
}

static PRESENCE: Mutex<PresenceState> = Mutex::new(PresenceState {
    bf1943_logged_in: false,
    bfbc1_logged_in: false,
    bf1943_presence_connected: false,
    bfbc1_presence_connected: false,
    bf1943_menu_ready: false,
    tos_accepted: false,
});

/// True if `LV1` has marked offline presence connected for `mode`.
#[must_use]
pub fn is_presence_connected(mode: ModeId) -> bool {
    PRESENCE.lock().ok().is_some_and(|p| p.is_connected(mode))
}

/// True once BF1943 has passed its "Press Start" title screen (`startPressed`).
#[must_use]
pub fn is_bf1943_menu_ready() -> bool {
    PRESENCE
        .try_lock()
        .ok()
        .is_some_and(|p| p.bf1943_menu_ready)
}

/// Default quick-match / fallback map for a console era when args don't name a `Levels/...` path.
#[must_use]
pub fn default_era_level(mode: ModeId) -> Option<&'static str> {
    match mode {
        ModeId::Bf1943 => Some("Levels/WAKE_ISLAND_S"),
        ModeId::Bfbc1 => Some("Levels/MP_Beachhead_Day1"),
        _ => None,
    }
}

/// Resolve a console-era main-menu `FSCommand` through the unified `XBM2` + `LV1` + `XBM3` registry.
pub fn resolve_command(
    mode: ModeId,
    cmd: &str,
    args: &str,
    presence: &mut PresenceState,
) -> CommandDisposition {
    if !matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1) {
        return CommandDisposition::Pass;
    }

    // Always drop diagnostic/trace commands cleanly (XBM2)
    if matches!(cmd, "onEnterPage" | "consoleTrace" | "assert") {
        return CommandDisposition::Drop;
    }

    // LV1: sign-in & presence state machine
    match cmd {
        "readyToLogin" => {
            let evts = presence.on_login_ready(mode);
            return CommandDisposition::Handled {
                events: evts,
                toast: None,
            };
        }
        "presenceRequestOnline" => {
            let evts = presence.on_presence_request_online(mode);
            return CommandDisposition::Handled {
                events: evts,
                toast: None,
            };
        }
        "presenceRestartLogin" | "presenceAcceptTos" | "presenceCreateAccount" => {
            let evts = presence.on_presence_ack(mode, cmd);
            return CommandDisposition::Handled {
                events: evts,
                toast: None,
            };
        }
        // LV1 / XBM2: Coral Sea -> local in-memory hostMultiplayer Levels/CORAL_SEA
        "startCoralSea" if mode == ModeId::Bf1943 => {
            return CommandDisposition::HostLocalMatch("Levels/CORAL_SEA".to_string());
        }
        // LV1 / XBM4B / LS2: offline matchmaking, server browser & list-page start routes -> local in-memory match
        "startQuickMatch"
        | "startFindServer"
        | "startFindPrivateServer"
        | "joinSession"
        | "joinMultiplayer"
        | "startServerListMatch" => {
            let lvl = crate::console_lists::resolve_start_route(mode, cmd, args)
                .or_else(|| {
                    crate::server_browser::rules::panel_host_level(args).map(str::to_string)
                })
                .or_else(|| default_era_level(mode).map(str::to_string));
            if let Some(target) = lvl {
                return CommandDisposition::HostLocalMatch(target);
            }
            return CommandDisposition::Drop;
        }
        // XBM4 / LS2 / LS3 / LS5 / LS6: synchronous console list, career & award commands
        "setArray" | "setArrayCount" | "setArrayIndex" | "setArraySelection" | "refreshArray"
        | "popupRequest" | "setFLListPageNr" | "setLBListPageNr" | "setDogTagListPage"
        | "setServerFilter" | "awardGridCursor" | "weaponUnlock" | "mapCompletionName" => {
            let ready = crate::console_lists::handle_list_command(mode, cmd, args);
            return CommandDisposition::Handled {
                events: if ready {
                    vec!["activeArrayReady"]
                } else {
                    Vec::new()
                },
                toast: None,
            };
        }
        // HK4: BFBC1 UI 3D scene / Gunrack commands
        "load3D" | "bind3D" | "pop3D" | "unload3D" | "enableSceneManager" | "setGunrackWeapon"
        | "zoomGunrackCamera"
            if mode == ModeId::Bfbc1 =>
        {
            let _ = crate::ui_3d_scene::handle_command(mode, cmd, args);
            return CommandDisposition::Handled {
                events: Vec::new(),
                toast: None,
            };
        }
        // XBM3: achievements blade -> host trophies overlay
        "showAchivementBlade" => {
            return CommandDisposition::OpenAchievementsOverlay;
        }
        // XBM3: storage / memory card / saved games / saves
        "memCardResponse" => {
            return CommandDisposition::Handled {
                events: vec!["memcardPopupHide"],
                toast: None,
            };
        }
        "querySavedGames" if mode != ModeId::Bfbc1 => {
            return CommandDisposition::Handled {
                events: vec!["querySavedGamesBegin", "querySavedGamesEnd"],
                toast: None,
            };
        }
        "changeStorageDevice" => {
            return CommandDisposition::Handled {
                events: Vec::new(),
                toast: Some("Storage device is managed automatically on PC."),
            };
        }
        // Options menu: let `saveSettings` and `undoAll` pass through to Frostbite's native
        // engine cases so `GameSettings.bin` is actually written / reverted; `hooks.rs` and
        // `era_ui.rs` emit `savingStart`/`savingStop` after `saveSettings` completes.
        "saveSettings" | "undoAll" => {
            return CommandDisposition::Pass;
        }
        // BFBC1: skip the 162 MB fullscreen UIMAIntro cinematic that loops back to the splash
        // screen when cancelled with Esc/B; immediately signal `movieStop` so `main_root`
        // advances cleanly into the main menu ("done showing credits, goint to main menu").
        "playUIMovie" if mode == ModeId::Bfbc1 && args.eq_ignore_ascii_case("Movies/UIMAIntro") => {
            return CommandDisposition::Handled {
                events: vec!["movieStop"],
                toast: None,
            };
        }
        // BF1943: mark the front-end menu live only after `startPressed` / `bf1943NavStart`
        // completes login; drop premature `quit` commands fired while still in intro/splash
        // so pressing Enter/Space/Click never exits to desktop.
        "startPressed" if mode == ModeId::Bf1943 => {
            presence.bf1943_menu_ready = true;
            return CommandDisposition::Pass;
        }
        // CV12d: BF1943 front-end UI sound cues -> authentic BF1943 waves in modules/bf1943/sfx/
        "playSound" | "playUISound" if mode == ModeId::Bf1943 => {
            #[cfg(target_arch = "x86")]
            {
                let low = args.to_ascii_lowercase();
                let wav = if low.contains("back") || low.contains("cancel") {
                    "ui_backwards.wav"
                } else if low.contains("scroll") || low.contains("move") || low.contains("nav") {
                    "ui_scroll.wav"
                } else if low.contains("select")
                    || low.contains("accept")
                    || low.contains("confirm")
                    || low.contains("forward")
                    || low.contains("click")
                {
                    "ui_forward.wav"
                } else {
                    "ui_tick.wav"
                };
                crate::dx_overlay::play_ui_sfx(wav);
            }
            return CommandDisposition::Pass;
        }
        "quit" if mode == ModeId::Bf1943 && !presence.bf1943_menu_ready => {
            return CommandDisposition::Handled {
                events: Vec::new(),
                toast: None,
            };
        }
        // BF1943 legacy polled/hybrid commands
        "isInParty" | "bf1943NavInit" | "bf1943NavStart" => {
            return CommandDisposition::Handled {
                events: Vec::new(),
                toast: None,
            };
        }
        _ => {}
    }

    // Consult the `.routes` table as the single source of truth
    match lookup_route(mode, cmd) {
        Some(RouteAction::Pass) => {
            if let Some(padded) = crate::hooks::pad_list_request(cmd, args) {
                CommandDisposition::Remap {
                    name: cmd.to_string(),
                    args: Some(padded),
                }
            } else {
                CommandDisposition::Pass
            }
        }
        Some(RouteAction::Rename(target)) => CommandDisposition::Remap {
            name: target.clone(),
            args: None,
        },
        Some(RouteAction::Host(_)) => CommandDisposition::Handled {
            events: Vec::new(),
            toast: None,
        },
        Some(RouteAction::Keep) => CommandDisposition::Pass,
        Some(RouteAction::Drop) => CommandDisposition::Handled {
            events: Vec::new(),
            toast: match cmd {
                "showMarketPlace" => Some("Xbox Marketplace is unavailable offline."),
                "inviteParty" | "joinParty" | "showGamerCard" | "inviteToCouch" => {
                    Some("Xbox Live party features are unavailable offline.")
                }
                _ => None,
            },
        },
        Some(RouteAction::Defer) => CommandDisposition::Drop,
        None => CommandDisposition::Pass,
    }
}

// ---------------------------------------------------------------------------
// Unified Value Registry (XBM2 / MENU-ED-3)
// ---------------------------------------------------------------------------

/// Typed APT extern value shape (`MENU-ED-3`: never return undefined arrays).
#[derive(Debug, Clone, PartialEq)]
pub enum ExternValue {
    Int(i32),
    Str(&'static str),
    OwnedStr(String),
    /// Empty APT array/list sentinel (never undefined).
    EmptyArray,
    /// Structured APT array built via `MakeArray` (`0x00F7C610`).
    Array(Vec<ExternValue>),
}

/// Answer a console-era `extern.*` read for `mode`.
/// Returns `None` to defer to Frostbite's native getter.
#[must_use]
pub fn lookup_extern(
    mode: ModeId,
    key: &str,
    presence_connected: bool,
    auto_save_warning: bool,
    is_saving: bool,
    is_settings_dirty: bool,
) -> Option<ExternValue> {
    if !matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1) {
        return None;
    }
    match key {
        // Constant console platform / trial / entitlement externs (XBM2 + XBM-POLISH)
        "isTrial" => Some(ExternValue::Int(0)),
        "fetchedIsTrial" => Some(ExternValue::Int(1)),
        "trialTimeLeft" | "getTrialTimeLeft" | "cachedTrialTimeLeft" => {
            Some(ExternValue::Int(9999))
        }
        "hasCoralSea" if mode == ModeId::Bf1943 => Some(ExternValue::Int(1)),
        "canChangeStorageDevice" => Some(ExternValue::Int(0)),
        "hasPendingInvite" => Some(ExternValue::Int(0)),
        "chatRestricted" => Some(ExternValue::Int(0)),
        "isPlaygroupOwner" => Some(ExternValue::Int(1)),
        "insufficientSpace" => Some(ExternValue::Int(0)),

        // Stateful profile / save / presence externs (LV1 + XBM3)
        "hasProfile" => Some(ExternValue::Int(1)),
        "canSave" => Some(ExternValue::Int(1)),
        "isSaving" => Some(ExternValue::Int(i32::from(is_saving))),
        "isSettingsDirty" => Some(ExternValue::Int(i32::from(is_settings_dirty))),
        "displayAutoSaveWarning" => Some(ExternValue::Int(i32::from(auto_save_warning))),
        "isPresenceConnected" => Some(ExternValue::Int(i32::from(presence_connected))),

        // Array-shaped externs that movies dereference with `.length` (MENU-ED-3)
        "onlineFriends"
        | "onlineCouch"
        | "privateMatchPlayers"
        | "privateMatchFriends"
        | "lbList"
        | "awardProgressList"
        | "friendsLeaderboardList" => Some(ExternValue::EmptyArray),

        // Popup string externs
        "popupElorank" | "popupMarketWeapon" | "popupRankup" | "popupRetailWeapon" => {
            Some(ExternValue::Str("none"))
        }

        // Scalar list cursors (backed by EraUiState / list service)
        "arrayCount" | "selectedArrayIndex" | "weaponUnlockNumUnlocksLeft" => {
            Some(ExternValue::Int(0))
        }
        "currentGunrackWeapon" if mode == ModeId::Bfbc1 => Some(ExternValue::Str("")),

        _ => None,
    }
}

/// Convenience wrapper reading live global `LV1` + `XBM3` + `XBM4` state for `extern.*` lookups.
#[must_use]
pub fn lookup_extern_live(mode: ModeId, key: &str) -> Option<ExternValue> {
    if !matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1) {
        return None;
    }
    if mode == ModeId::Bfbc1 && key == "currentGunrackWeapon" {
        return Some(crate::ui_3d_scene::current_weapon_extern());
    }
    if let Some(list_val) = crate::console_lists::lookup_list_extern(mode, key) {
        return Some(list_val);
    }
    let connected = is_presence_connected(mode) || crate::profile::presence_answered();
    let auto_warn = if key == "displayAutoSaveWarning" {
        crate::console_services::consume_autosave_warning(mode)
    } else {
        false
    };
    let (saving, dirty) = crate::console_services::save_flags(mode);
    lookup_extern(mode, key, connected, auto_warn, saving, dirty)
}

/// Convert an [`ExternValue`] into an APT value handle on x86.
#[cfg(target_arch = "x86")]
#[must_use]
pub unsafe fn extern_to_apt(val: &ExternValue) -> u32 {
    match val {
        ExternValue::Int(n) => unsafe { events::make_int(*n) },
        ExternValue::Str(s) => unsafe { events::make_string(s) },
        ExternValue::OwnedStr(s) => unsafe { events::make_string(s) },
        ExternValue::EmptyArray => unsafe { events::make_array(&[]) },
        ExternValue::Array(items) => {
            let handles: Vec<u32> = items.iter().map(|v| unsafe { extern_to_apt(v) }).collect();
            unsafe { events::make_array(&handles) }
        }
    }
}

/// Runtime entry point called by `detour_main_menu_disp` for console eras.
/// Returns `Some(remap)` if the engine should be called with renamed/padded args,
/// or `None` if the command was completely handled/dropped by the host.
/// Returns `Err(())` to mean "pass through unchanged to the engine".
#[cfg(target_arch = "x86")]
pub unsafe fn handle_mainmenu_command(
    mode: ModeId,
    cmd: &str,
    args: &str,
) -> Result<Option<(String, Option<String>)>, ()> {
    if !matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1) {
        return Err(());
    }

    let disp = {
        let mut p = PRESENCE.lock().unwrap_or_else(|e| e.into_inner());
        resolve_command(mode, cmd, args, &mut p)
    };

    let ui = unsafe { events::ui_manager() };

    match disp {
        CommandDisposition::Pass => Err(()),
        CommandDisposition::Remap {
            name,
            args: new_args,
        } => {
            crate::log_line(&format!(
                "console_menu({mode:?}): remap '{cmd}'('{args}') -> '{name}'({new_args:?})"
            ));
            Ok(Some((name, new_args)))
        }
        CommandDisposition::HostLocalMatch(level) => {
            crate::log_line(&format!(
                "console_menu({mode:?}): '{cmd}'('{args}') -> local match '{level}'"
            ));
            if !ui.is_null() {
                unsafe { crate::server_browser::queue_host_local(ui, &level) };
            }
            Ok(None)
        }
        CommandDisposition::OpenAchievementsOverlay => {
            let open = crate::console_services::toggle_achievements_overlay(mode);
            crate::log_line(&format!(
                "console_menu({mode:?}): 'showAchivementBlade' -> trophies overlay open={open}"
            ));
            Ok(None)
        }
        CommandDisposition::Handled {
            events: evts,
            toast,
        } => {
            if cmd == "saveSettings" || cmd == "undoAll" {
                crate::console_services::on_save_command(mode, cmd);
            }
            if !ui.is_null() {
                for evt in &evts {
                    unsafe { events::send_simple(ui, evt) };
                }
            }
            if let Some(msg) = toast {
                crate::log_line(&format!("console_menu({mode:?}): '{cmd}' toast='{msg}'"));
            } else if !evts.is_empty() {
                crate::log_line(&format!(
                    "console_menu({mode:?}): '{cmd}'('{args}') -> events={evts:?}"
                ));
            }
            Ok(None)
        }
        CommandDisposition::Drop => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bf1943_route_row_is_parsed_and_served() {
        let rows = parse_routes(BF1943_ROUTES_SRC);
        assert!(
            rows.len() >= 80,
            "expected >= 80 BF1943 routes, got {}",
            rows.len()
        );
        let mut p = PresenceState::default();
        for row in &rows {
            assert_eq!(
                lookup_route(ModeId::Bf1943, &row.command),
                Some(&row.action),
                "missing BF1943 route for {}",
                row.command
            );
            let disp = resolve_command(ModeId::Bf1943, &row.command, "", &mut p);
            match &row.action {
                RouteAction::Rename(target) => {
                    assert_eq!(
                        disp,
                        CommandDisposition::Remap {
                            name: target.clone(),
                            args: None
                        },
                        "BF1943 rename mismatch for {}",
                        row.command
                    );
                }
                RouteAction::Host(_) => {
                    assert_ne!(
                        disp,
                        CommandDisposition::Pass,
                        "BF1943 host row '{}' must not fall through to Pass",
                        row.command
                    );
                }
                _ => {}
            }
        }
    }

    #[test]
    fn every_bfbc1_route_row_is_parsed_and_served() {
        let rows = parse_routes(BFBC1_ROUTES_SRC);
        assert!(
            rows.len() >= 80,
            "expected >= 80 BFBC1 routes, got {}",
            rows.len()
        );
        let mut p = PresenceState::default();
        for row in &rows {
            assert_eq!(
                lookup_route(ModeId::Bfbc1, &row.command),
                Some(&row.action),
                "missing BFBC1 route for {}",
                row.command
            );
            let disp = resolve_command(ModeId::Bfbc1, &row.command, "", &mut p);
            if matches!(row.action, RouteAction::Host(_)) {
                assert_ne!(
                    disp,
                    CommandDisposition::Pass,
                    "BFBC1 host row '{}' must not fall through to Pass",
                    row.command
                );
            }
        }
    }

    #[test]
    fn xbm2_constant_externs_and_menu_ed_3_shapes() {
        assert_eq!(
            lookup_extern(ModeId::Bf1943, "isTrial", false, false, false, false),
            Some(ExternValue::Int(0))
        );
        assert_eq!(
            lookup_extern(ModeId::Bf1943, "hasCoralSea", false, false, false, false),
            Some(ExternValue::Int(1))
        );
        assert_eq!(
            lookup_extern(ModeId::Bfbc1, "hasCoralSea", false, false, false, false),
            None
        );
        assert_eq!(
            lookup_extern(ModeId::Bf1943, "trialTimeLeft", false, false, false, false),
            Some(ExternValue::Int(9999))
        );
        assert_eq!(
            lookup_extern(
                ModeId::Bfbc1,
                "canChangeStorageDevice",
                false,
                false,
                false,
                false
            ),
            Some(ExternValue::Int(0))
        );
        assert_eq!(
            lookup_extern(
                ModeId::Bf1943,
                "hasPendingInvite",
                false,
                false,
                false,
                false
            ),
            Some(ExternValue::Int(0))
        );
        assert_eq!(
            lookup_extern(ModeId::Bf1943, "chatRestricted", false, false, false, false),
            Some(ExternValue::Int(0))
        );
        assert_eq!(
            lookup_extern(
                ModeId::Bf1943,
                "isPlaygroupOwner",
                false,
                false,
                false,
                false
            ),
            Some(ExternValue::Int(1))
        );
        assert_eq!(
            lookup_extern(ModeId::Bf1943, "popupElorank", false, false, false, false),
            Some(ExternValue::Str("none"))
        );
        for arr in [
            "onlineFriends",
            "onlineCouch",
            "privateMatchPlayers",
            "privateMatchFriends",
            "lbList",
            "awardProgressList",
            "friendsLeaderboardList",
        ] {
            assert_eq!(
                lookup_extern(ModeId::Bf1943, arr, false, false, false, false),
                Some(ExternValue::EmptyArray),
                "{arr} must be an empty array, never undefined"
            );
        }
        // PC BFBC2 and Vietnam are untouched
        assert_eq!(
            lookup_extern(ModeId::Bfbc2, "isTrial", false, false, false, false),
            None
        );
        assert_eq!(
            lookup_extern(ModeId::Vietnam, "hasCoralSea", false, false, false, false),
            None
        );
    }

    #[test]
    fn lv1_presence_state_machine_per_era() {
        let mut p = PresenceState::default();
        assert!(!p.is_connected(ModeId::Bf1943));
        assert!(!p.is_connected(ModeId::Bfbc1));

        // readyToLogin -> userLogin then settingsLoaded (must work on re-entry after UIMAIntro / skipMovie)
        assert_eq!(
            resolve_command(ModeId::Bf1943, "readyToLogin", "", &mut p),
            CommandDisposition::Handled {
                events: vec!["userLogin", "settingsLoaded"],
                toast: None,
            }
        );
        assert_eq!(
            resolve_command(ModeId::Bf1943, "readyToLogin", "", &mut p),
            CommandDisposition::Handled {
                events: vec!["userLogin", "settingsLoaded"],
                toast: None,
            }
        );

        // BF1943 presenceRequestOnline -> presenceConnected
        assert_eq!(
            resolve_command(ModeId::Bf1943, "presenceRequestOnline", "1", &mut p),
            CommandDisposition::Handled {
                events: vec!["presenceConnected"],
                toast: None,
            }
        );
        assert!(p.is_connected(ModeId::Bf1943));

        // BFBC1 presenceRequestOnline -> presenceConnecting then presenceConnected
        assert_eq!(
            resolve_command(ModeId::Bfbc1, "presenceRequestOnline", "", &mut p),
            CommandDisposition::Handled {
                events: vec!["presenceConnecting", "presenceConnected"],
                toast: None,
            }
        );
        assert!(p.is_connected(ModeId::Bfbc1));

        // RestartLogin / AcceptTos / CreateAccount acknowledged locally
        assert_eq!(
            resolve_command(ModeId::Bfbc1, "presenceAcceptTos", "", &mut p),
            CommandDisposition::Handled {
                events: vec!["presenceConnected"],
                toast: None,
            }
        );
        assert!(p.tos_accepted);

        // startCoralSea -> local match Levels/CORAL_SEA
        assert_eq!(
            resolve_command(ModeId::Bf1943, "startCoralSea", "", &mut p),
            CommandDisposition::HostLocalMatch("Levels/CORAL_SEA".to_string())
        );

        // startFindServer / startFindPrivateServer -> local match
        assert_eq!(
            resolve_command(
                ModeId::Bf1943,
                "startFindServer",
                "Levels/GUADAL_CANAL,0,CONQUEST",
                &mut p
            ),
            CommandDisposition::HostLocalMatch("Levels/GUADAL_CANAL".to_string())
        );
        assert_eq!(
            resolve_command(ModeId::Bfbc1, "startFindPrivateServer", "", &mut p),
            CommandDisposition::HostLocalMatch("Levels/MP_Beachhead_Day1".to_string())
        );

        // BFBC1 UIMAIntro -> immediate movieStop so main_root enters main menu cleanly
        assert_eq!(
            resolve_command(ModeId::Bfbc1, "playUIMovie", "Movies/UIMAIntro", &mut p),
            CommandDisposition::Handled {
                events: vec!["movieStop"],
                toast: None,
            }
        );
        // Other UI movies still pass through untouched
        assert_eq!(
            resolve_command(ModeId::Bfbc1, "playUIMovie", "Movies/credits", &mut p),
            CommandDisposition::Pass
        );

        // Diagnostic commands dropped
        for c in ["onEnterPage", "consoleTrace", "assert"] {
            assert_eq!(
                resolve_command(ModeId::Bf1943, c, "x", &mut p),
                CommandDisposition::Drop
            );
        }

        // Empty-argument list request shim (0x77C16F / 0x77C20E):
        // in console eras `requestLBList` is `host`-routed (so the engine never over-reads),
        // and the fallback padder guards any pass-through path.
        assert_eq!(
            resolve_command(ModeId::Bf1943, "requestLBList", "", &mut p),
            CommandDisposition::Handled {
                events: Vec::new(),
                toast: None,
            }
        );
        assert_eq!(
            crate::hooks::pad_list_request("requestLBList", "").as_deref(),
            Some("0,0")
        );
        assert_eq!(
            crate::hooks::pad_list_request("requestFLList", "").as_deref(),
            Some("0,0")
        );
    }

    #[test]
    fn lv1_does_not_touch_deferred_licence_sites() {
        for src in [
            include_str!("console_menu.rs"),
            include_str!("console_services.rs"),
        ] {
            let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
            // Verify neither deferred licensing site in hooks.rs (MOD_SWITCH_GATE / NAM_REDEEM_EVENT)
            // is referenced in production console-menu code.
            let gate_a = format!("0x00{:02X}_{:04X}", 0x75u8, 0xFCC9u16);
            let gate_b = format!("0x{:06X}", 0x75FCC9u32);
            let nam_a = format!("0x00{:02X}_{:04X}", 0x75u8, 0xFE35u16);
            let nam_b = format!("0x{:06X}", 0x75FE35u32);
            assert!(!prod.contains(&gate_a) && !prod.contains(&gate_b));
            assert!(!prod.contains(&nam_a) && !prod.contains(&nam_b));
        }
    }

    #[test]
    fn xbm6_brief_maps_all_seven_bfbc1_missions_and_credits() {
        let cases = [
            ("Levels/SP_01_GreenAcres", "Movies/UIMAsp01", "greenacres.res"),
            ("SP_02_Traitor_of_Zabograd", "Movies/UIMAsp02", "zabograd.res"),
            ("sp_03_crossroads", "Movies/UIMAsp03", "crossroads.res"),
            ("Levels/SP_05_Par_for_the_course", "Movies/UIMAsp05", "parcourse.res"),
            ("SP_06_Hot_zone", "Movies/UIMAsp06", "hotzone.res"),
            ("SP_07_POW", "Movies/UIMAsp07", "pow.res"),
            ("Levels/SP_08_Ghost_Town", "Movies/UIMAsp08", "ghosttown.res"),
        ];
        for (lvl, movie, res) in cases {
            assert_eq!(bfbc1_briefing_movie_for_level(lvl), Some(movie));
            assert_eq!(bfbc1_briefing_res_for_movie(movie), Some(res));
        }
        assert_eq!(
            bfbc1_briefing_res_for_movie("Movies/credits"),
            Some("credits.res")
        );
        assert!(bfbc1_briefing_movie_for_level("Levels/MP_Oasis").is_none());

        assert_eq!(
            begin_bfbc1_briefing("Levels/SP_01_GreenAcres", "1"),
            Some("Movies/UIMAsp01")
        );
        let popped = take_pending_bfbc1_briefing().expect("pending briefing");
        assert_eq!(popped.level, "Levels/SP_01_GreenAcres");
        assert_eq!(popped.difficulty, "1");
        assert_eq!(popped.movie, "Movies/UIMAsp01");
        assert!(take_pending_bfbc1_briefing().is_none());
    }

    #[test]
    fn bfbc1_sp_options_and_saves_pass_through() {
        let mut p = PresenceState::default();
        for cmd in [
            "querySavedGames",
            "continueSP",
            "saveSettings",
            "undoAll",
            "applySettings",
            "resetSettings",
            "setSetting",
        ] {
            assert_eq!(
                resolve_command(ModeId::Bfbc1, cmd, "", &mut p),
                CommandDisposition::Pass,
                "BFBC1 '{cmd}' must pass through to Frostbite's native engine handler"
            );
        }
    }
}
