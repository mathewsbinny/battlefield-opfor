//! Era-specific ingame APT `FSCommand` compatibility shim for `opfor-host` (BFBC1 & BF1943).
//!
//! `frostbite.bin` (BFBC2 build 795745) still implements most BFBC1 & BF1943 `FSCommand`s
//! natively, but removed a small set of legacy commands used by their original APT HUD/menu
//! movies:
//!
//! - **Shared (BFBC1 + BF1943):**
//!   - `setArray`, `setArrayCount`, `setArrayIndex`, `refreshArray` -> tracked in `EraUiState`
//!     and cleanly acknowledged.
//!   - `clearDeathMessages`, `clearLocalDeathMessages` -> bridged to BFBC2's `clearServerMessages`.
//! - **BFBC1-only:**
//!   - `setActiveAwardInRound` -> tracked and cleanly acknowledged for MP `igm_mp.res`.
//! - **BF1943-only:**
//!   - `popupRequest`, `requestFLEntry`, `setFLListPageNr`, `setLBListPageNr`, `startMusic`,
//!     `startTutorial` -> cleanly handled/acknowledged so BF1943 `igm_mp_cq.res` / `common_screens.res`
//!     never stall on unhandled `FSCommand`s.
//!
//! Hooks the HUD `FSCommand` dispatcher (`0x007764F0`, `thiscall(hud_self, name, args)`).
//! Moved off `0x00753540` (the loading screen's handler, `XBM0` K6 / `XBM2`).
//! Active when `initial_mode` is `Bfbc1` or `Bf1943`.

#![allow(dead_code, non_snake_case)]

use std::collections::HashSet;
#[cfg(target_arch = "x86")]
use std::ffi::c_void;
use std::sync::Mutex;
#[cfg(target_arch = "x86")]
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use opfor_vfs::ModeId;

static INGAME_MENU_OPEN: AtomicBool = AtomicBool::new(false);

/// True while an ingame pause/spawn menu is open (used by `dx_overlay` `WM_SETCURSOR`).
#[must_use]
pub fn is_ingame_menu_open() -> bool {
    INGAME_MENU_OPEN.load(Ordering::Relaxed)
}

/// True if a BFBC1/BF1943 main-menu `FSCommand` was removed from `frostbite.bin` and should be
/// cleanly shimmed in `MainMenuDispatcher` (`0x0077BC10`).
#[must_use]
pub fn should_shim_mainmenu_fscommand(mode: ModeId, name: &str) -> bool {
    match mode {
        ModeId::Bfbc1 => matches!(
            name,
            "setArray"
                | "setArrayCount"
                | "setArrayIndex"
                | "setArraySelection"
                | "refreshArray"
                | "popupRequest"
                | "requestFLEntry"
                | "requestFLList"
                | "requestLBList"
                | "setFLListPageNr"
                | "setLBListPageNr"
                | "setGunrackWeapon"
                | "zoomGunrackCamera"
                | "awardGridCursor"
                | "setActiveAward"
                | "setDogTagListPage"
                | "setServerFilter"
                | "weaponUnlock"
                | "mapCompletionName"
                // Xbox 360 Guide / Live blades & storage overlays (dead on PC frostbite.bin)
                | "showAchivementBlade"
                | "showGamerCard"
                | "inviteToCouch"
                | "leaveCouch"
                | "doJoinSquadReady"
                | "redeemCode"
                | "claimVeteran"
                | "addFriend"
                | "messages"
                | "changeStorageDevice"
        ),
        ModeId::Bf1943 => matches!(
            name,
            "setArray"
                | "setArrayCount"
                | "setArrayIndex"
                | "refreshArray"
                | "popupRequest"
                | "requestFLEntry"
                | "setFLListPageNr"
                | "setLBListPageNr"
                | "startMusic"
                | "startTutorial"
                | "bf1943NavInit"
                | "bf1943NavStart"
        ),
        _ => false,
    }
}

/// Verified `frostbite.bin` (BFBC2 build 795745) ingame HUD `FSCommand` dispatcher (`XBM2`, moved
/// off the loading-screen handler `0x00753540` per `XBM0` K6).
pub const INGAME_FSCOMMAND_DISPATCHER: usize = 0x0077_64F0;
/// First 6 bytes: `sub esp, 0xB4` (position-independent, verified against `engine/frostbite.bin`).
pub const INGAME_FSCOMMAND_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0xB4, 0x00, 0x00, 0x00];

/// Classification of an era-specific ingame `FSCommand`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShimAction {
    /// Pass straight through to Frostbite's native `IngameFSCommandDispatcher`.
    PassThrough,
    /// Intercept and update `ArrayBindingState` (`setArray*` / `refreshArray`).
    HandleArray,
    /// Forward to BFBC2's native `clearServerMessages` handler.
    BridgeClearMessages,
    /// Track active MP in-round award ID (BFBC1) and acknowledge cleanly.
    HandleAward,
    /// Intercept BF1943-only menu/list/music/tutorial commands and acknowledge cleanly.
    HandleBf1943Legacy,
    /// A HUD command whose native case reads two comma-separated parts, sent with fewer (BFBC1's one-argument
    /// `selectWeapon`): tracked and acknowledged, never passed on (the native case would read past its one part).
    HandleShortArgs,
    /// BF1943's auto-spawn: its deploy screen sends `selectSpawnPoint('-1')` when no spawn point is picked, which
    /// the Xbox engine read as "pick one for me". BFBC2's `selectSpawnPoint` case (0x76DDA0) stores the index at
    /// HUD +0x271F4 and `doSpawn` (0x764020) asks 0x749660 for that spawn point, which gives none for an index below
    /// 0, so the spawn is dropped. Passed on as [`BF1943_AUTO_SPAWN_POINT`] (BF43-FIX-03).
    Bf1943AutoSpawnPoint,
}

/// The spawn point index BF1943's auto-spawn falls back to when the spawn list or the local player can't be read.
/// The Xbox engine's own auto-spawn choice is not known yet (MENU-X360).
pub const BF1943_AUTO_SPAWN_POINT: &str = "0";

/// The client's conquest spawn list (0x740B10: returns the `{begin, end}` pair 0x749660 indexes by HUD +0x271F4).
const CLIENT_SPAWN_LIST_FN: usize = 0x0074_0B10;
/// The client game context (returns the context; +0x2C holds the player manager, whose +0xB4 is the local player).
const CLIENT_GAME_CONTEXT_FN: usize = 0x007F_F060;
const CONTEXT_PLAYER_MANAGER_OFFSET: usize = 0x2C;
const PLAYER_MANAGER_LOCAL_PLAYER_OFFSET: usize = 0xB4;
/// A player's team (1 or 2), client and server alike.
const PLAYER_TEAM_OFFSET: usize = 0xA8;
/// A spawn entity's data, and the data's `Team` field (0 = neutral; the HUD filter 0x8D8B50 reads the same).
const ENTITY_DATA_OFFSET: usize = 0xC;
const SPAWN_DATA_TEAM_OFFSET: usize = 0x88;
/// The list bound the game's own loops use (0x7773B0 and the HUD's spawn list loop).
const SPAWN_LIST_MAX: usize = 0x7FF;

/// The auto-spawn's spawn point: the first spawner whose data team is the player's own.
///
/// BF1943's conquest spawners in capture points are neutral in the data (team 0): the HUD lists them for both
/// teams, but the server gives each one the team of its capture point (0x711C50 -> 0x70BAE0 -> vtable +0xD0), which
/// is 0 until captured, and 0x72D910 refuses a spawn whose spawner team differs from the player's (+0xA8). Index 0
/// on Wake is such a neutral flag, so the old fixed "0" was always refused. The team's own spawner (each HQ's,
/// owned from the start) is chosen instead; a neutral one only if no own one is listed (BF43-FIX-04).
#[must_use]
pub fn pick_auto_spawn_index(spawner_teams: &[u32], player_team: u32) -> Option<usize> {
    if player_team == 0 {
        return None;
    }
    spawner_teams
        .iter()
        .position(|&t| t == player_team)
        .or_else(|| spawner_teams.iter().position(|&t| t == 0))
}

/// Read the client conquest spawn list's data teams and the local player's team (`None` if anything is unreadable).
#[cfg(target_arch = "x86")]
fn read_spawn_teams() -> Option<(Vec<u32>, u32)> {
    use crate::levelfix::seh;
    let rd = |a: usize| seh::read_u32(a).map(|v| v as usize);
    let ctx = seh::call(
        || unsafe {
            let f: extern "C" fn() -> usize = std::mem::transmute(CLIENT_GAME_CONTEXT_FN);
            f()
        },
        None,
    )
    .ok()
    .filter(|&c| c != 0)?;
    let player = rd(rd(ctx + CONTEXT_PLAYER_MANAGER_OFFSET)? + PLAYER_MANAGER_LOCAL_PLAYER_OFFSET)?;
    let team = seh::read_u32(player + PLAYER_TEAM_OFFSET)?;
    let list = seh::call(
        || unsafe {
            let f: extern "C" fn() -> usize = std::mem::transmute(CLIENT_SPAWN_LIST_FN);
            f()
        },
        None,
    )
    .ok()
    .filter(|&l| l != 0)?;
    let (begin, end) = (rd(list)?, rd(list + 4)?);
    if end < begin {
        return None;
    }
    let n = ((end - begin) / 4).min(SPAWN_LIST_MAX);
    let mut teams = Vec::with_capacity(n);
    for i in 0..n {
        let entity = rd(begin + 4 * i)?;
        let data = rd(entity + ENTITY_DATA_OFFSET)?;
        teams.push(seh::read_u32(data + SPAWN_DATA_TEAM_OFFSET)?);
    }
    Some((teams, team))
}

/// The HUD dispatcher's cases (0x7764F0) that split the argument at commas (0x5175F0) and read the second part
/// unconditionally (`[parts + 0xC]`): `zoomMinimap` 0x776592, `addEvent` 0x7767CB, `selectWeapon` 0x776A2F,
/// `selectGadget` 0x776AB4, `setVignette` 0x776C0B, `selectFlynnCrateWeapon` 0x776D14 (round BC1FIX1).
pub const TWO_PART_HUD_COMMANDS: [&str; 6] = [
    "zoomMinimap",
    "addEvent",
    "selectWeapon",
    "selectGadget",
    "setVignette",
    "selectFlynnCrateWeapon",
];

/// True when a two-part HUD command's argument has fewer than two non-empty comma-separated parts.
#[must_use]
pub fn is_short_two_part(name: &str, args: &str) -> bool {
    TWO_PART_HUD_COMMANDS.contains(&name) && args.split(',').filter(|p| !p.trim().is_empty()).count() < 2
}

/// Classify an ingame `FSCommand` for the given active era.
#[must_use]
pub fn classify_fscommand(mode: ModeId, name: &str) -> ShimAction {
    classify_fscommand_args(mode, name, "1,0")
}

/// Classify an ingame `FSCommand` with its argument (the two-part cases need it).
#[must_use]
pub fn classify_fscommand_args(mode: ModeId, name: &str, args: &str) -> ShimAction {
    match mode {
        ModeId::Bfbc1 | ModeId::Bf1943 if is_short_two_part(name, args) => ShimAction::HandleShortArgs,
        ModeId::Bfbc1 | ModeId::Bf1943 => match name {
            "setArray" | "setArrayCount" | "setArrayIndex" | "refreshArray" => ShimAction::HandleArray,
            "clearDeathMessages" | "clearLocalDeathMessages" => ShimAction::BridgeClearMessages,
            "selectSpawnPoint" if mode == ModeId::Bf1943 && args.trim() == "-1" => ShimAction::Bf1943AutoSpawnPoint,
            "setActiveAwardInRound" if mode == ModeId::Bfbc1 => ShimAction::HandleAward,
            "popupRequest" | "requestFLEntry" | "setFLListPageNr" | "setLBListPageNr" | "startMusic"
            | "startTutorial"
                if mode == ModeId::Bf1943 =>
            {
                ShimAction::HandleBf1943Legacy
            }
            _ => ShimAction::PassThrough,
        },
        _ => ShimAction::PassThrough,
    }
}

/// Runtime state tracked for removed BFBC1 & BF1943 `UIArray` / menu `FSCommand`s.
#[derive(Debug)]
pub struct EraUiState {
    pub mode: ModeId,
    pub active_array: String,
    pub array_count: i32,
    pub array_index: i32,
    pub active_award_id: String,
    pub fl_page: i32,
    pub lb_page: i32,
    /// BFBC1's one-argument `selectWeapon` (its kit's weapon choice), kept for when BFBC1's kits land.
    pub era_weapon_choice: String,
    /// The last `selectKit` index the HUD sent (logged with each `doSpawn`).
    pub kit_choice: String,
    pub logged_cmds: HashSet<String>,
}

impl EraUiState {
    #[must_use]
    pub fn new(mode: ModeId) -> Self {
        Self {
            mode,
            active_array: String::new(),
            array_count: 0,
            array_index: 0,
            active_award_id: String::new(),
            fl_page: 0,
            lb_page: 0,
            era_weapon_choice: String::new(),
            kit_choice: String::new(),
            logged_cmds: HashSet::new(),
        }
    }

    pub fn apply_array_cmd(&mut self, name: &str, args: &str) -> bool {
        match name {
            "setArray" => self.active_array = args.to_string(),
            "setArrayCount" => self.array_count = args.trim().parse::<i32>().unwrap_or(0),
            "setArrayIndex" => self.array_index = args.trim().parse::<i32>().unwrap_or(0),
            "refreshArray" => {}
            _ => return false,
        }
        let key = format!("{name}:{}", self.active_array);
        self.logged_cmds.insert(key)
    }

    pub fn apply_award_cmd(&mut self, args: &str) -> bool {
        self.active_award_id = args.to_string();
        self.logged_cmds.insert("setActiveAwardInRound".to_string())
    }

    pub fn apply_short_args(&mut self, name: &str, args: &str) -> bool {
        if name == "selectWeapon" {
            self.era_weapon_choice = args.trim().to_string();
        }
        self.logged_cmds.insert(format!("short:{name}"))
    }

    pub fn apply_bf1943_legacy(&mut self, name: &str, args: &str) -> bool {
        match name {
            "setFLListPageNr" => self.fl_page = args.trim().parse::<i32>().unwrap_or(0),
            "setLBListPageNr" => self.lb_page = args.trim().parse::<i32>().unwrap_or(0),
            _ => {}
        }
        self.logged_cmds.insert(name.to_string())
    }
}

static UI_STATE: Mutex<Option<EraUiState>> = Mutex::new(None);

/// `[debug] hud_command_probe`: log every HUD `FSCommand` the dispatcher detour sees (the first 400).
static HUD_COMMAND_PROBE: AtomicBool = AtomicBool::new(false);

/// Turn the `[debug] hud_command_probe` log on or off.
pub fn set_hud_command_probe(on: bool) {
    HUD_COMMAND_PROBE.store(on, Ordering::Relaxed);
}

/// `[dev] deploy_kit`: the kit index the host deploys with by itself (-1 = off), for unattended runs that cannot
/// hold the window's focus. `[dev] deploy_delay_ms`: how long the deploy screen is shown first.
static DEV_DEPLOY_KIT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
static DEV_DEPLOY_DELAY_MS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(8000);
/// Deploys made so far (at most [`DEV_DEPLOY_TRIES`]: a refused spawn leaves the deploy screen up).
#[cfg(target_arch = "x86")]
static DEV_DEPLOY_DONE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cfg(target_arch = "x86")]
const DEV_DEPLOY_TRIES: u32 = 3;

/// `[dev] deploy_cycle` (0 = off): after each deploy the next death deploys again (up to [`DEV_DEPLOY_TRIES`]
/// tries each time), the kit moving on by one modulo this count (1 keeps the kit). A test aid for repeated spawns
/// (BF43-FIX-15).
static DEV_DEPLOY_CYCLE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Set `[dev] deploy_kit` / `deploy_delay_ms` (from `opfor.ini`).
pub fn set_dev_deploy(kit: i32, delay_ms: u32) {
    DEV_DEPLOY_KIT.store(kit, Ordering::Relaxed);
    DEV_DEPLOY_DELAY_MS.store(delay_ms, Ordering::Relaxed);
}

/// Set `[dev] deploy_cycle` (from `opfor.ini`).
pub fn set_dev_deploy_cycle(kits: u32) {
    DEV_DEPLOY_CYCLE.store(kits, Ordering::Relaxed);
}

/// The kit after `kit` for `[dev] deploy_cycle = kits` (the same kit when the cycle is off or 1).
#[must_use]
pub fn next_cycle_kit(kit: i32, kits: u32) -> i32 {
    match i32::try_from(kits) {
        Ok(n) if n > 1 && kit >= 0 => (kit + 1) % n,
        _ => kit,
    }
}

/// BF43-FIX-11: BF1943+ (the Pacific kit set, BF43-SETUP-03) shows BFBC2's own PC deploy screen (`Menu/igm_mp`),
/// not BF1943's: set from the installed kit set at start.
static BF1943_BFBC2_DEPLOY_SCREEN: AtomicBool = AtomicBool::new(false);

/// Set whether BF1943's installed deploy screen is BFBC2's (the Pacific kit set's).
pub fn set_bf1943_bfbc2_deploy_screen(on: bool) {
    BF1943_BFBC2_DEPLOY_SCREEN.store(on, Ordering::Relaxed);
}

/// Whether the deploy screen a session shows resends its commands every frame: BFBC1's and BF1943's own do;
/// BFBC2's PC screen (BFBC2, Vietnam, and BF1943+ with the Pacific kit set) sends them once, when it opens or the
/// player changes something (BF43-FIX-11: keying this on the mode alone left `[dev] deploy_kit` waiting forever on
/// BF1943+).
#[must_use]
pub const fn deploy_screen_resends(mode: ModeId, bf1943_bfbc2_screen: bool) -> bool {
    match mode {
        ModeId::Bfbc1 => true,
        ModeId::Bf1943 => !bf1943_bfbc2_screen,
        ModeId::Bfbc2 | ModeId::Vietnam => false,
    }
}

/// Whether `[dev] deploy_kit` is set (0 or more).
pub fn dev_deploy_enabled() -> bool {
    DEV_DEPLOY_KIT.load(Ordering::Relaxed) >= 0
}

/// Whether a HUD command shows BFBC2's PC deploy screen is up, for `[dev] deploy_kit`: its own commands
/// ([`is_deploy_screen_command`]), or, on a screen that sends its commands once (`resends` false), the
/// `enableGameInput('0')` it sends when it opens. FIX-SMALL (REL-SMOKE s02 / s03): the Rush and Squad Rush attacker
/// screens (one fixed deployment) logged no kit / spawn command for 300 s, so the fallback never armed.
#[must_use]
pub fn marks_deploy_screen(name: &str, args: &str, resends: bool) -> bool {
    is_deploy_screen_command(name) || (!resends && name == "enableGameInput" && args.trim() == "0")
}

/// The deploy screens' own commands, sent while the screen is up (BF1943's resends `selectSpawnPoint` each frame).
#[must_use]
pub fn is_deploy_screen_command(name: &str) -> bool {
    matches!(
        name,
        "selectKit" | "selectSpawnPoint" | "selectSquadSpawn" | "selectWeapon"
    )
}

/// `[dev] enter_battle_kit` / `enter_battle_delay_ms` (BFBC1 multiplayer, round BC1-LIVE-04): BFBC1's `igm_mp`
/// opens its deploy screen ("ENTER BATTLE") only on a button press, which the game takes only while its window has
/// the focus, so `[dev] deploy_kit` (which waits for the screen's own commands) never acts in an unattended run
/// without the focus. With this set, once the HUD's first command is `delay` old and the deploy screen has not
/// opened by itself, the host makes the screen's commands itself - `selectKit(kit)`, `selectSpawnPoint('0')`,
/// `doSpawn('')` - through the HUD dispatcher detour, from the UI event drain (run from the HUD update every frame).
/// At most [`ENTER_BATTLE_TRIES`] tries, `delay` apart; it stops once the HUD reports an event after a try (the
/// spawned soldier's `addEvent`s) or the deploy screen opens by itself. Set it for MP sessions only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnterBattle {
    kit: i32,
    delay: std::time::Duration,
    hud_first: Option<std::time::Instant>,
    last_try: Option<std::time::Instant>,
    tries: u32,
    injecting: bool,
    spawned: bool,
    screen_opened: bool,
}

/// Tries the host's own enter-battle makes per HUD (a refused spawn leaves the screen as it was).
pub const ENTER_BATTLE_TRIES: u32 = 3;

impl EnterBattle {
    /// Off when `kit` is negative.
    #[must_use]
    pub fn new(kit: i32, delay_ms: u32) -> Self {
        Self {
            kit,
            delay: std::time::Duration::from_millis(u64::from(delay_ms)),
            hud_first: None,
            last_try: None,
            tries: 0,
            injecting: false,
            spawned: false,
            screen_opened: false,
        }
    }

    /// The kit index, or `None` when off.
    #[must_use]
    pub fn kit(&self) -> Option<i32> {
        (self.kit >= 0).then_some(self.kit)
    }

    /// A new HUD (a new level): start over, keeping the settings.
    pub fn reset(&mut self) {
        *self = Self {
            kit: self.kit,
            delay: self.delay,
            ..Self::new(-1, 0)
        };
    }

    /// A HUD command (the movie's own; the host's own tries are not noted, see `injecting`).
    pub fn on_hud_command(&mut self, name: &str, now: std::time::Instant) {
        if self.kit < 0 || self.injecting {
            return;
        }
        self.hud_first.get_or_insert(now);
        if self.tries > 0 && name == "addEvent" {
            self.spawned = true;
        }
        // the screen opened by itself (a button press, or the respawn screen after a death): it is the player's or
        // `deploy_kit`'s from here on
        if self.tries == 0 && (is_deploy_screen_command(name) || name == "doSpawn") {
            self.screen_opened = true;
        }
    }

    /// Called every frame: `Some(try number)` when the host should make the screen's commands now.
    pub fn tick(&mut self, now: std::time::Instant) -> Option<u32> {
        if self.kit < 0 || self.spawned || self.screen_opened || self.tries >= ENTER_BATTLE_TRIES {
            return None;
        }
        let since = self.last_try.or(self.hud_first)?;
        if now.duration_since(since) < self.delay {
            return None;
        }
        self.tries += 1;
        self.last_try = Some(now);
        Some(self.tries)
    }

    /// The commands of one try, in the deploy screen's order.
    #[must_use]
    pub fn commands(&self) -> [(&'static str, String); 3] {
        [
            ("selectKit", self.kit.max(0).to_string()),
            ("selectSpawnPoint", "0".to_owned()),
            ("doSpawn", String::new()),
        ]
    }

    /// Whether the HUD has reported an event after a try.
    #[must_use]
    pub fn spawned(&self) -> bool {
        self.spawned
    }
}

static ENTER_BATTLE: Mutex<Option<EnterBattle>> = Mutex::new(None);
/// The HUD the dispatcher detour last saw (its `this`), for the host's own enter-battle commands.
#[cfg(target_arch = "x86")]
static ENTER_BATTLE_HUD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Set `[dev] enter_battle_kit` / `enter_battle_delay_ms` (from `opfor.ini`).
pub fn set_dev_enter_battle(kit: i32, delay_ms: u32) {
    if let Ok(mut g) = ENTER_BATTLE.lock() {
        *g = (kit >= 0).then(|| EnterBattle::new(kit, delay_ms));
    }
}

/// `[dev] idle_kick_off`: the server kicks a player whose input stays under `Game.NoInteractivityThresholdLimit` for
/// `Game.NoInteractivityTimeoutTime` seconds (300 by default) back to the menus ("Idle timeout"); the virtual pad
/// does not count, so unattended runs left the level after five minutes. With this set the host zeroes the timeout
/// (0 = never).
///
/// DEV-IDLE-01: the check is the player's idle update `0x00554DE0`; it reads the timeout through the settings
/// registry on every call and skips the kick when it is 0, so zeroing the field is enough. The host does it from the
/// UI manager's per-frame update ([`dev_idle_kick_frame`], every era; it used to run only from the console eras' UI
/// event drain, so BFBC2 never got it), whatever the scene, and re-zeroes the field if the game writes it back.
static DEV_IDLE_KICK_OFF: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "x86")]
static DEV_IDLE_KICK: Mutex<IdleKickGuard> = Mutex::new(IdleKickGuard::new());

/// Set `[dev] idle_kick_off` (from `opfor.ini`).
pub fn set_dev_idle_kick_off(on: bool) {
    DEV_IDLE_KICK_OFF.store(on, Ordering::Relaxed);
}

/// How often (in UI frames) the guard re-checks the timeout after it has zeroed it once.
const IDLE_KICK_RECHECK_FRAMES: u32 = 30;

/// `[dev] idle_kick_off`'s per-frame state: the timeout field once found, and how often it was zeroed.
#[derive(Debug, Default)]
pub struct IdleKickGuard {
    field: usize,
    frame: u32,
    zeroed: u32,
}

impl IdleKickGuard {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            field: 0,
            frame: 0,
            zeroed: 0,
        }
    }

    /// Whether this frame should look at the timeout: every frame until the field is found, then every
    /// [`IDLE_KICK_RECHECK_FRAMES`].
    pub fn due(&mut self) -> bool {
        if self.field == 0 {
            return true;
        }
        self.frame = self.frame.wrapping_add(1);
        self.frame.is_multiple_of(IDLE_KICK_RECHECK_FRAMES)
    }

    /// One check of the timeout's value: zero it when it is not; returns the old value when it was changed.
    pub fn apply(&mut self, timeout: &mut u32) -> Option<u32> {
        if *timeout == 0 {
            return None;
        }
        let was = *timeout;
        *timeout = 0;
        self.zeroed += 1;
        Some(was)
    }

    /// How often the timeout was zeroed.
    #[must_use]
    pub fn zeroed(&self) -> u32 {
        self.zeroed
    }
}

/// `[dev] idle_kick_off`: the per-frame half, from the UI manager's update (`hooks::detour_ui_flags`), every era.
#[cfg(target_arch = "x86")]
pub fn dev_idle_kick_frame() {
    if !DEV_IDLE_KICK_OFF.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mut g) = DEV_IDLE_KICK.try_lock() else {
        return;
    };
    if !g.due() {
        return;
    }
    if g.field == 0 {
        g.field = idle_timeout_field();
        if g.field == 0 {
            return;
        }
    }
    // SAFETY: the registry's fields live as long as the registry (the game caches such pointers in statics too)
    let field = unsafe { &mut *(g.field as *mut u32) };
    if let Some(was) = g.apply(field) {
        crate::log_line(&format!(
            "era_ui: [dev] idle_kick_off: Game.NoInteractivityTimeoutTime {was} -> 0 (time {})",
            g.zeroed()
        ));
    }
}

/// The engine settings registry (SET-ENG-1), its by-name field lookup and the Uint32 type object.
#[cfg(target_arch = "x86")]
const SETTINGS_REGISTRY_PTR: usize = 0x0155_CFDC;
#[cfg(target_arch = "x86")]
const SETTINGS_LOOKUP_FN: usize = 0x004F_4C40;
#[cfg(target_arch = "x86")]
const SETTINGS_TYPE_UINT32: usize = 0x01BF_03A4;

/// The address of `Game.NoInteractivityTimeoutTime` in the settings registry, or 0 (no registry yet, not found).
#[cfg(target_arch = "x86")]
fn idle_timeout_field() -> usize {
    type LookupFn = unsafe extern "fastcall" fn(usize, usize, *const u8, usize) -> *mut u32;
    static NOT_FOUND_LOGGED: AtomicBool = AtomicBool::new(false);
    let name = b"Game.NoInteractivityTimeoutTime\0";
    unsafe {
        let registry = *(SETTINGS_REGISTRY_PTR as *const usize);
        if registry == 0 {
            return 0;
        }
        let lookup: LookupFn = std::mem::transmute(SETTINGS_LOOKUP_FN);
        let field = lookup(registry, 0, name.as_ptr(), SETTINGS_TYPE_UINT32);
        if field.is_null() && !NOT_FOUND_LOGGED.swap(true, Ordering::Relaxed) {
            crate::log_line("era_ui: [dev] idle_kick_off: Game.NoInteractivityTimeoutTime not found");
        }
        field as usize
    }
}

/// The dispatcher detour's half: note the command (and a new HUD).
#[cfg(target_arch = "x86")]
fn enter_battle_note(hud_self: *mut c_void, name: &str) {
    let Ok(mut g) = ENTER_BATTLE.lock() else {
        return;
    };
    let Some(eb) = g.as_mut() else {
        return;
    };
    if eb.injecting {
        return;
    }
    let hud = hud_self as usize;
    if ENTER_BATTLE_HUD.swap(hud, Ordering::AcqRel) != hud {
        eb.reset();
    }
    eb.on_hud_command(name, std::time::Instant::now());
}

/// `[dev] enter_battle_kit`: the per-frame half, from the UI event drain (the HUD update's context). Only in a
/// BFBC1 match. Also the per-frame half of `[dev] deploy_kit` (any match).
#[cfg(target_arch = "x86")]
pub fn enter_battle_tick() {
    // `[dev] deploy_kit` on a screen that sends its commands once (BFBC2's PC screen): the HUD may send nothing
    // more while it waits, so the delay is also checked every frame (BF43-FIX-11; `""` is no command). Not gated
    // on the scene: a main-menu command that lands during the level load turns the scene back to InMenu for the
    // whole match (live, Guadalcanal / Iwo Jima), and the tick acts only once the deploy screen has been seen.
    let mode = UI_STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.mode))
        .unwrap_or(ModeId::Bfbc2);
    dev_deploy_tick(std::ptr::null_mut(), std::ptr::null_mut(), mode, "", "");
    if crate::ui_state::current_scene() != crate::ui_state::GameScene::InMatch {
        return;
    }
    if crate::ui_state::current_era() != ModeId::Bfbc1 {
        return;
    }
    let hud = ENTER_BATTLE_HUD.load(Ordering::Acquire);
    if hud == 0 {
        return;
    }
    let (try_no, cmds) = {
        let Ok(mut g) = ENTER_BATTLE.lock() else {
            return;
        };
        let Some(eb) = g.as_mut() else {
            return;
        };
        let Some(t) = eb.tick(std::time::Instant::now()) else {
            return;
        };
        eb.injecting = true;
        (t, eb.commands())
    };
    crate::log_line(&format!(
        "era_ui: [dev] enter_battle: {}('{}') + {}('{}') + {} (try {try_no} of {ENTER_BATTLE_TRIES})",
        cmds[0].0, cmds[0].1, cmds[1].0, cmds[1].1, cmds[2].0
    ));
    for (name, args) in &cmds {
        let name_c = std::ffi::CString::new(*name).unwrap_or_default();
        let args_c = std::ffi::CString::new(args.as_str()).unwrap_or_default();
        unsafe {
            detour_ingame_fscommand(
                hud as *mut c_void,
                std::ptr::null_mut(),
                name_c.as_ptr().cast(),
                args_c.as_ptr().cast(),
            );
        }
    }
    if let Some(eb) = ENTER_BATTLE.lock().ok().as_mut().and_then(|g| g.as_mut()) {
        eb.injecting = false;
    }
}

/// `[dev] deploy_kit`'s deploy screen state (module level since round STALE-PTR-1, so a level start can reset it):
/// whether the deploy screen is up (BFBC2 sends its commands once, so every later HUD command follows the screen).
#[cfg(target_arch = "x86")]
static SCREEN_SEEN: AtomicBool = AtomicBool::new(false);
/// Whether the screen chose a spawn point itself (then that choice stands).
#[cfg(target_arch = "x86")]
static SCREEN_POINT: AtomicBool = AtomicBool::new(false);
/// The deploy screen's own HUD object: other HUD movies send commands through the same dispatcher with their own
/// `this`, and a doSpawn sent to one of those does nothing. An engine object of ONE deploy screen (STALE-PTR-1): it
/// is dropped once the game input comes back and at each level start, so a later screen (another level's) never
/// gets the commands of a freed HUD.
#[cfg(target_arch = "x86")]
static SCREEN_HUD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A level start (the start queue, round STALE-PTR-1): the dev deploy and enter-battle aids forget the previous
/// level's HUD objects.
pub fn on_level_started() {
    #[cfg(target_arch = "x86")]
    {
        SCREEN_SEEN.store(false, Ordering::Relaxed);
        SCREEN_POINT.store(false, Ordering::Relaxed);
        SCREEN_HUD.store(0, Ordering::Relaxed);
        ENTER_BATTLE_HUD.store(0, Ordering::Release);
    }
}

/// `[dev] deploy_kit`: once the deploy screen has been up for the delay, select the kit and deploy, as the screen's
/// own `selectKit` + `doSpawn` would (through this detour, so the usual shims and logs apply).
#[cfg(target_arch = "x86")]
fn dev_deploy_tick(hud_self: *mut c_void, edx: *mut c_void, mode: ModeId, name: &str, args: &str) {
    use std::time::{Duration, Instant};
    static FIRST_SEEN: Mutex<Option<Instant>> = Mutex::new(None);
    static IN_DEPLOY: AtomicBool = AtomicBool::new(false);
    let kit = DEV_DEPLOY_KIT.load(Ordering::Relaxed);
    if kit < 0 || IN_DEPLOY.load(Ordering::Relaxed) {
        return;
    }
    // BOT-LIVE1: BFBC2's deploy screen sends its commands once, not every frame: once it has been seen, any later
    // HUD command past the delay deploys until the game input comes back. BFBC1 / BF1943 resend theirs every
    // frame: there only those deploy, as before. BF43-FIX-11: BF1943+ shows BFBC2's screen
    // ([`deploy_screen_resends`]), and the per-frame call (`name` empty, from `enter_battle_tick`) deploys when no
    // HUD command follows the screen.
    if is_deploy_screen_command(name) {
        SCREEN_SEEN.store(true, Ordering::Relaxed);
        SCREEN_HUD.store(hud_self as usize, Ordering::Relaxed);
        if name == "selectSpawnPoint" {
            SCREEN_POINT.store(true, Ordering::Relaxed);
        }
    } else if marks_deploy_screen(
        name,
        args,
        deploy_screen_resends(mode, BF1943_BFBC2_DEPLOY_SCREEN.load(Ordering::Relaxed)),
    ) {
        // the screen opened without a kit / spawn command (Rush attackers): its HUD object only when none is known
        if !SCREEN_SEEN.swap(true, Ordering::Relaxed) {
            crate::log_line(&format!(
                "era_ui: [dev] deploy_kit: deploy screen taken as up on enableGameInput('0') (hud {:#x})",
                hud_self as usize
            ));
        }
        let _ = SCREEN_HUD.compare_exchange(0, hud_self as usize, Ordering::Relaxed, Ordering::Relaxed);
    } else if name == "enableGameInput" && args.trim() == "1" {
        // in the game: deployed (a refused deploy keeps the screen up, and the next command tries again); the screen's
        // HUD object is not kept past it (STALE-PTR-1: the next screen may be another level's)
        SCREEN_SEEN.store(false, Ordering::Relaxed);
        SCREEN_HUD.store(0, Ordering::Relaxed);
        let cycle = DEV_DEPLOY_CYCLE.load(Ordering::Relaxed);
        if cycle > 0 && DEV_DEPLOY_DONE.swap(0, Ordering::Relaxed) > 0 {
            let next = next_cycle_kit(DEV_DEPLOY_KIT.load(Ordering::Relaxed), cycle);
            DEV_DEPLOY_KIT.store(next, Ordering::Relaxed);
            crate::log_line(&format!(
                "era_ui: [dev] deploy_cycle: deployed; the next deploy takes kit {next}"
            ));
        }
    }
    let resends = deploy_screen_resends(mode, BF1943_BFBC2_DEPLOY_SCREEN.load(Ordering::Relaxed));
    if (resends && !is_deploy_screen_command(name)) || !SCREEN_SEEN.load(Ordering::Relaxed) {
        return;
    }
    let done = DEV_DEPLOY_DONE.load(Ordering::Relaxed);
    if done >= DEV_DEPLOY_TRIES {
        return;
    }
    let delay = Duration::from_millis(u64::from(DEV_DEPLOY_DELAY_MS.load(Ordering::Relaxed)));
    let Ok(mut first) = FIRST_SEEN.lock() else {
        return;
    };
    let now = Instant::now();
    let since = *first.get_or_insert(now);
    if now.duration_since(since) < delay {
        return;
    }
    *first = Some(now);
    drop(first);
    DEV_DEPLOY_DONE.store(done + 1, Ordering::Relaxed);
    crate::log_line(&format!(
        "era_ui: [dev] deploy_kit: selectKit('{kit}') + doSpawn (try {} of {DEV_DEPLOY_TRIES}; on {name}, hud {:#x}, screen hud {:#x})",
        done + 1,
        hud_self as usize,
        SCREEN_HUD.load(Ordering::Relaxed)
    ));
    // FIX-SMALL-2 (RUSH-DEPLOY): the team the client takes its local player to be on. Train 3 deployed no human with
    // bots: a virtual bot held local-player slot 1 (fixed by BF43-FIX-15, bf43-wake a860af3), so the client spawned
    // on that bot's team and the server refused it whenever the human was on the other. With the fix this is the
    // human's own team (compare the bots' human_team / human_trace lines).
    crate::log_line(&format!(
        "era_ui: [dev] deploy_kit: client local player team {:?}",
        read_spawn_teams().map(|(_, team)| team)
    ));
    IN_DEPLOY.store(true, Ordering::Relaxed);
    let screen = SCREEN_HUD.load(Ordering::Relaxed);
    let hud_self = if screen != 0 { screen as *mut c_void } else { hud_self };
    let kit_c = std::ffi::CString::new(kit.to_string()).unwrap_or_default();
    if !resends && !SCREEN_POINT.load(Ordering::Relaxed) {
        // BFBC2's doSpawn takes the screen's chosen spawn point (HUD +0x271F4): pick the team's own first.
        let read = read_spawn_teams();
        let picked = read
            .as_ref()
            .and_then(|(teams, team)| pick_auto_spawn_index(teams, *team));
        crate::log_line(&format!(
            "era_ui: [dev] deploy_kit: spawn point {picked:?} (spawner teams {:?})",
            read.as_ref().map(|(t, team)| (t.clone(), *team))
        ));
        if let Some(i) = picked {
            let p = std::ffi::CString::new(i.to_string()).unwrap_or_default();
            unsafe {
                detour_ingame_fscommand(hud_self, edx, c"selectSpawnPoint".as_ptr().cast(), p.as_ptr().cast());
            }
        }
    }
    unsafe {
        // BF43-TR2: BFBC2's deploy screen keeps a weapon choice per slot (HUD +0x27200, `selectWeapon`) for the kit
        // card it shows first, and doSpawn (0x764020) sends that choice whatever kit is selected: with the aid's
        // `selectKit` alone every BF1943+ kit spawned with kit 0's M1 Garand (train 2). The screen's own
        // `clearKitConfiguration` (0x776B36 -> 0x749710) empties the choice first, so the server keeps the selected
        // kit's own weapons (`SoldierEntityData.Weapons`), as for a player who picks that card and changes nothing.
        if !resends {
            detour_ingame_fscommand(
                hud_self,
                edx,
                c"clearKitConfiguration".as_ptr().cast(),
                c"".as_ptr().cast(),
            );
            crate::log_line("era_ui: [dev] deploy_kit: clearKitConfiguration (the kit's own weapons)");
        }
        detour_ingame_fscommand(hud_self, edx, c"selectKit".as_ptr().cast(), kit_c.as_ptr().cast());
        detour_ingame_fscommand(hud_self, edx, c"doSpawn".as_ptr().cast(), c"".as_ptr().cast());
    }
    IN_DEPLOY.store(false, Ordering::Relaxed);
}

#[cfg(target_arch = "x86")]
type IngameFsCmdFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8, *const u8);

#[cfg(target_arch = "x86")]
static ORIG_INGAME_FSCMD: OnceLock<IngameFsCmdFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_ingame_fscommand(
    hud_self: *mut c_void,
    edx: *mut c_void,
    name_ptr: *const u8,
    args_ptr: *const u8,
) {
    let name = unsafe { crate::win32::from_ansi_ptr(name_ptr) }.unwrap_or_default();
    let args = unsafe { crate::win32::from_ansi_ptr(args_ptr) }.unwrap_or_default();
    let mode = UI_STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.mode))
        .unwrap_or(ModeId::Bfbc2);
    if HUD_COMMAND_PROBE.load(Ordering::Relaxed) {
        static PROBE_LINES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if PROBE_LINES.fetch_add(1, Ordering::Relaxed) < 400 {
            crate::log_line(&format!("hudprobe({mode:?}): FSCommand:{name}('{args}')"));
        }
    }
    dev_deploy_tick(hud_self, edx, mode, &name, &args);
    if mode == ModeId::Bfbc1 {
        enter_battle_note(hud_self, &name);
    }

    // Track ingame pause/spawn menu state for WM_SETCURSOR cursor visibility
    match name.as_str() {
        "pauseGame" | "enterMenu" => INGAME_MENU_OPEN.store(true, Ordering::Release),
        "unpauseGame" | "enableGameInput" | "doContinueMission" | "doRestartLevel" | "doLastSavePoint"
        | "doExitLevel" | "selectSpawnPoint" | "doSpawn" => {
            INGAME_MENU_OPEN.store(false, Ordering::Release);
        }
        // the shared dispatcher's `quit` (id 0xDB) and `quitgame` set the quit flag 0x0155CFEC: the frame then
        // posts WM_CLOSE and the game ends (round bfo-fix4, the BF1943 native menu's unexplained exit)
        "quit" | "quitgame" | "quitGame" => crate::log_line(&format!(
            "era_ui({mode:?}): FSCommand:{name}('{args}') through the generic dispatcher - this ends the game"
        )),
        _ => {}
    }
    // the kit each deploy is made with (the probe above stops after 400 lines; the deploy screen resends its
    // choice every frame)
    match name.as_str() {
        "selectKit" => {
            if let Some(s) = UI_STATE.lock().ok().as_mut().and_then(|g| g.as_mut()) {
                s.kit_choice = args.clone();
            }
        }
        "doSpawn" => {
            let kit = UI_STATE
                .lock()
                .ok()
                .and_then(|g| g.as_ref().map(|s| s.kit_choice.clone()))
                .unwrap_or_default();
            crate::log_line(&format!("era_ui({mode:?}): doSpawn with kit index '{kit}'"));
        }
        _ => {}
    }

    match classify_fscommand_args(mode, &name, &args) {
        ShimAction::PassThrough => {
            if let Some(&orig) = ORIG_INGAME_FSCMD.get() {
                unsafe { orig(hud_self, edx, name_ptr, args_ptr) };
            }
            if matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) && name == "saveSettings" {
                let ui = unsafe { crate::console_menu::events::ui_manager() };
                unsafe {
                    let _ = crate::console_menu::events::send_simple(ui, "savingStart");
                    let _ = crate::console_menu::events::send_simple(ui, "savingStop");
                }
            }
        }
        ShimAction::HandleArray => {
            let ready = crate::console_lists::handle_list_command(mode, &name, &args);
            if ready {
                let ui = unsafe { crate::console_menu::events::ui_manager() };
                unsafe { crate::console_menu::events::send_simple(ui, "activeArrayReady") };
            }
            let should_log = UI_STATE
                .lock()
                .ok()
                .and_then(|mut g| g.as_mut().map(|s| s.apply_array_cmd(&name, &args)))
                .unwrap_or(false);
            if should_log {
                crate::log_line(&format!(
                    "era_ui({mode:?}): shimmed FSCommand:{name}('{args}') ready={ready}"
                ));
            }
        }
        ShimAction::BridgeClearMessages => {
            crate::console_hud::clear_death_messages(mode, name == "clearLocalDeathMessages");
            let should_log = UI_STATE
                .lock()
                .ok()
                .and_then(|mut g| g.as_mut().map(|s| s.logged_cmds.insert(name.clone())))
                .unwrap_or(false);
            if should_log {
                crate::log_line(&format!(
                    "era_ui({mode:?}): bridging FSCommand:{name} -> clearServerMessages"
                ));
            }
            if let Some(&orig) = ORIG_INGAME_FSCMD.get() {
                unsafe {
                    orig(hud_self, edx, c"clearServerMessages".as_ptr().cast(), args_ptr);
                }
            }
        }
        ShimAction::HandleAward => {
            let should_log = UI_STATE
                .lock()
                .ok()
                .and_then(|mut g| g.as_mut().map(|s| s.apply_award_cmd(&args)))
                .unwrap_or(false);
            if should_log {
                crate::log_line(&format!(
                    "era_ui({mode:?}): shimmed FSCommand:setActiveAwardInRound('{args}')"
                ));
            }
        }
        ShimAction::HandleShortArgs => {
            let should_log = UI_STATE
                .lock()
                .ok()
                .and_then(|mut g| g.as_mut().map(|s| s.apply_short_args(&name, &args)))
                .unwrap_or(false);
            if should_log {
                crate::log_line(&format!(
                    "era_ui({mode:?}): FSCommand:{name}('{args}') has fewer than the two parts the HUD case reads; acknowledged, not passed on"
                ));
            }
        }
        ShimAction::Bf1943AutoSpawnPoint => {
            // the deploy screen resends this every frame: the list is read each time (a few entries), logged once
            // per chosen point
            let read = read_spawn_teams();
            let picked = read
                .as_ref()
                .and_then(|(teams, team)| pick_auto_spawn_index(teams, *team));
            let point = picked.map_or_else(|| BF1943_AUTO_SPAWN_POINT.to_owned(), |i| i.to_string());
            let should_log = UI_STATE
                .lock()
                .ok()
                .and_then(|mut g| g.as_mut().map(|s| s.logged_cmds.insert(format!("{name}->{point}"))))
                .unwrap_or(false);
            if should_log {
                let seen = read.as_ref().map_or_else(
                    || "spawn list or local player unreadable".to_owned(),
                    |(teams, team)| format!("player team {team}, spawner data teams {teams:?}"),
                );
                crate::log_line(&format!(
                    "era_ui({mode:?}): FSCommand:{name}('{args}') is BF1943's auto-spawn; passed on as spawn point {point} ({seen})"
                ));
            }
            let arg = std::ffi::CString::new(point).unwrap_or_default();
            if let Some(&orig) = ORIG_INGAME_FSCMD.get() {
                unsafe {
                    orig(hud_self, edx, name_ptr, arg.as_ptr().cast());
                }
            }
        }
        ShimAction::HandleBf1943Legacy => {
            let should_log = UI_STATE
                .lock()
                .ok()
                .and_then(|mut g| g.as_mut().map(|s| s.apply_bf1943_legacy(&name, &args)))
                .unwrap_or(false);
            if should_log {
                crate::log_line(&format!("era_ui({mode:?}): shimmed FSCommand:{name}('{args}')"));
            }
        }
    }
}

/// Install the era ingame `FSCommand` shim when `initial_mode` is `Bfbc1` or `Bf1943`.
/// Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    // BOT-LIVE1: `[dev] deploy_kit` in the other eras too (BFBC2: unattended runs need the human deployed); their
    // commands pass through unchanged.
    let dev_deploy = DEV_DEPLOY_KIT.load(Ordering::Relaxed) >= 0;
    if !matches!(initial_mode, ModeId::Bfbc1 | ModeId::Bf1943) && !dev_deploy {
        return (0, 0);
    }
    if let Ok(mut g) = UI_STATE.lock() {
        *g = Some(EraUiState::new(initial_mode));
    }
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            INGAME_FSCOMMAND_DISPATCHER,
            &INGAME_FSCOMMAND_PROLOGUE,
            detour_ingame_fscommand as *const c_void,
        )
    } {
        let _ = ORIG_INGAME_FSCMD.set(unsafe { std::mem::transmute::<*const c_void, IngameFsCmdFn>(tramp) });
        crate::log_line(&format!(
            "era_ui({initial_mode:?}): detour HudFSCommandDispatcher @ 0x007764F0 installed"
        ));
        return (1, 1);
    }
    crate::log_line(&format!(
        "era_ui({initial_mode:?}): WARNING failed to detour HudFSCommandDispatcher @ 0x007764F0"
    ));
    (0, 1)
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    if matches!(initial_mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        (0, 1)
    } else {
        (0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DEV-IDLE-01: the guard zeroes the idle timeout (0 = never kick, `0x00554DE0`), does nothing while it is 0,
    /// and zeroes it again when the game writes it back (a level load re-reading the settings).
    #[test]
    fn idle_kick_guard_zeroes_the_timeout_and_keeps_it_zero() {
        let mut g = IdleKickGuard::new();
        let mut timeout = 300_u32;
        assert!(g.due(), "every frame until the field is found");
        assert_eq!(g.apply(&mut timeout), Some(300));
        assert_eq!(timeout, 0);
        assert_eq!(g.apply(&mut timeout), None, "already off: nothing to log");
        timeout = 300;
        assert_eq!(g.apply(&mut timeout), Some(300));
        assert_eq!((timeout, g.zeroed), (0, 2));
    }

    /// Once the field is known the guard re-checks every few frames, not every frame.
    #[test]
    fn rush_attacker_screen_arms_the_deploy_fallback_on_game_input_off() {
        assert!(marks_deploy_screen("selectKit", "0", false));
        assert!(marks_deploy_screen("selectSpawnPoint", "1", true));
        assert!(
            marks_deploy_screen("enableGameInput", "0", false),
            "BFBC2's screen opening"
        );
        assert!(marks_deploy_screen("enableGameInput", " 0 ", false));
        assert!(!marks_deploy_screen("enableGameInput", "1", false), "back in the game");
        assert!(
            !marks_deploy_screen("enableGameInput", "0", true),
            "resending screens keep their own commands"
        );
        assert!(!marks_deploy_screen("enterMenu", "1", false), "pause menus send it too");
    }

    #[test]
    fn idle_kick_guard_rechecks_on_a_period() {
        let mut g = IdleKickGuard::new();
        g.field = 0x1000;
        let due = (0..IDLE_KICK_RECHECK_FRAMES * 3).filter(|_| g.due()).count();
        assert_eq!(due, 3);
    }

    /// The per-frame call sits in the UI manager's update, which runs in every era, not only in the console eras'
    /// event drain (BFBC2 never reached the old call).
    #[test]
    fn idle_kick_runs_from_the_every_era_ui_frame() {
        let hooks = include_str!("hooks.rs");
        let start = hooks.find("fn detour_ui_flags").expect("detour_ui_flags");
        let body = &hooks[start..start + 1200];
        assert!(body.contains("era_ui::dev_idle_kick_frame()"));
        assert!(!include_str!("console_menu_hooks.rs").contains("dev_idle_kick"));
    }

    /// BF43-FIX-11: BF1943+ shows BFBC2's deploy screen, which sends its commands once; `[dev] deploy_kit` treated
    /// every BF1943 session as resending and so never deployed there.
    #[test]
    fn bf1943_plus_deploy_screen_does_not_resend() {
        assert!(deploy_screen_resends(ModeId::Bfbc1, false));
        assert!(deploy_screen_resends(ModeId::Bf1943, false));
        assert!(!deploy_screen_resends(ModeId::Bf1943, true));
        assert!(!deploy_screen_resends(ModeId::Bfbc2, false));
        assert!(!deploy_screen_resends(ModeId::Vietnam, false));
        // the BF1943 flag never changes another era's screen
        assert!(deploy_screen_resends(ModeId::Bfbc1, true));
        assert!(!deploy_screen_resends(ModeId::Bfbc2, true));
    }

    #[test]
    fn classifies_bfbc1_fscommands() {
        for c in ["setArray", "setArrayCount", "setArrayIndex", "refreshArray"] {
            assert_eq!(classify_fscommand(ModeId::Bfbc1, c), ShimAction::HandleArray);
        }
        for c in ["clearDeathMessages", "clearLocalDeathMessages"] {
            assert_eq!(classify_fscommand(ModeId::Bfbc1, c), ShimAction::BridgeClearMessages);
        }
        assert_eq!(
            classify_fscommand(ModeId::Bfbc1, "setActiveAwardInRound"),
            ShimAction::HandleAward
        );
        // BF1943-only commands pass through in BFBC1 mode
        assert_eq!(
            classify_fscommand(ModeId::Bfbc1, "startTutorial"),
            ShimAction::PassThrough
        );
        for c in [
            "pauseGame",
            "enableMinimap",
            "zoomMinimap",
            "selectSpawnPoint",
            "enterMenu",
        ] {
            assert_eq!(classify_fscommand(ModeId::Bfbc1, c), ShimAction::PassThrough);
        }
    }

    #[test]
    fn classifies_bf1943_fscommands() {
        for c in ["setArray", "setArrayCount", "setArrayIndex", "refreshArray"] {
            assert_eq!(classify_fscommand(ModeId::Bf1943, c), ShimAction::HandleArray);
        }
        for c in ["clearDeathMessages", "clearLocalDeathMessages"] {
            assert_eq!(classify_fscommand(ModeId::Bf1943, c), ShimAction::BridgeClearMessages);
        }
        for c in [
            "popupRequest",
            "requestFLEntry",
            "setFLListPageNr",
            "setLBListPageNr",
            "startMusic",
            "startTutorial",
        ] {
            assert_eq!(classify_fscommand(ModeId::Bf1943, c), ShimAction::HandleBf1943Legacy);
        }
        // BFBC2 mode passes everything through untouched
        assert_eq!(classify_fscommand(ModeId::Bfbc2, "setArray"), ShimAction::PassThrough);
    }

    #[test]
    fn short_two_part_hud_commands_are_shimmed() {
        // BFBC1's kit screen sends `selectWeapon` with one part (VR4-BC1-1: atoi on the missing second part)
        for (name, args) in [
            ("selectWeapon", "2"),
            ("selectGadget", "1"),
            ("zoomMinimap", ""),
            ("setVignette", "1,"),
        ] {
            assert_eq!(
                classify_fscommand_args(ModeId::Bfbc1, name, args),
                ShimAction::HandleShortArgs,
                "{name}('{args}')"
            );
        }
        assert_eq!(
            classify_fscommand_args(ModeId::Bfbc1, "selectWeapon", "0,3"),
            ShimAction::PassThrough
        );
        assert_eq!(
            classify_fscommand_args(ModeId::Bfbc1, "selectKit", "2"),
            ShimAction::PassThrough
        );
        // BFBC2's own HUD is never touched
        assert_eq!(
            classify_fscommand_args(ModeId::Bfbc2, "selectWeapon", "2"),
            ShimAction::PassThrough
        );
        let mut st = EraUiState::new(ModeId::Bfbc1);
        assert!(st.apply_short_args("selectWeapon", "2"));
        assert!(!st.apply_short_args("selectWeapon", "3"));
        assert_eq!(st.era_weapon_choice, "3");
    }

    #[test]
    fn bf1943_auto_spawn_picks_the_players_own_spawner() {
        // Wake's list order: five neutral flags, the Allies carrier (team 1), the Axis carrier (team 2)
        let wake = [0, 0, 0, 0, 0, 1, 2];
        assert_eq!(pick_auto_spawn_index(&wake, 1), Some(5));
        assert_eq!(pick_auto_spawn_index(&wake, 2), Some(6));
        // no own spawner listed: the first neutral one; nothing usable or no team yet: the fixed fallback
        assert_eq!(pick_auto_spawn_index(&[2, 0, 2], 1), Some(1));
        assert_eq!(pick_auto_spawn_index(&[2, 2], 1), None);
        assert_eq!(pick_auto_spawn_index(&wake, 0), None);
        assert_eq!(pick_auto_spawn_index(&[], 1), None);
        // the client list's order read live on Wake (BF43-LIVE-03): the Axis carrier comes first
        let wake_live = [0, 0, 0, 0, 0, 2, 1];
        assert_eq!(pick_auto_spawn_index(&wake_live, 1), Some(6));
        assert_eq!(pick_auto_spawn_index(&wake_live, 2), Some(5));
    }

    #[test]
    fn deploy_cycle_moves_the_kit_on() {
        // BF1943's three kits in turn; a cycle of 0 or 1 keeps the kit, an off deploy (-1) stays off
        assert_eq!(next_cycle_kit(0, 3), 1);
        assert_eq!(next_cycle_kit(2, 3), 0);
        assert_eq!(next_cycle_kit(1, 1), 1);
        assert_eq!(next_cycle_kit(1, 0), 1);
        assert_eq!(next_cycle_kit(-1, 3), -1);
    }

    #[test]
    fn dev_deploy_waits_for_the_deploy_screens_own_commands() {
        for c in ["selectKit", "selectSpawnPoint", "selectSquadSpawn", "selectWeapon"] {
            assert!(is_deploy_screen_command(c));
        }
        for c in ["doSpawn", "pauseGame", "isInParty", ""] {
            assert!(!is_deploy_screen_command(c));
        }
    }

    #[test]
    fn enter_battle_is_off_with_a_negative_kit() {
        let t0 = std::time::Instant::now();
        let mut eb = EnterBattle::new(-1, 0);
        eb.on_hud_command("enterMenu", t0);
        assert_eq!(eb.kit(), None);
        assert_eq!(eb.tick(t0 + std::time::Duration::from_secs(60)), None);
    }

    #[test]
    fn enter_battle_waits_for_the_hud_then_tries_three_times_a_delay_apart() {
        let s = std::time::Duration::from_secs;
        let t0 = std::time::Instant::now();
        let mut eb = EnterBattle::new(2, 15_000);
        // nothing before the HUD's first command
        assert_eq!(eb.tick(t0 + s(100)), None);
        eb.on_hud_command("enterMenu", t0);
        eb.on_hud_command("enableGameInput", t0 + s(1));
        assert_eq!(eb.tick(t0 + s(14)), None);
        assert_eq!(eb.tick(t0 + s(15)), Some(1));
        assert_eq!(eb.tick(t0 + s(16)), None);
        assert_eq!(eb.tick(t0 + s(30)), Some(2));
        assert_eq!(eb.tick(t0 + s(45)), Some(3));
        assert_eq!(eb.tick(t0 + s(200)), None);
        assert_eq!(
            eb.commands(),
            [
                ("selectKit", "2".to_owned()),
                ("selectSpawnPoint", "0".to_owned()),
                ("doSpawn", String::new()),
            ]
        );
    }

    #[test]
    fn enter_battle_stops_once_the_hud_reports_the_spawn() {
        let s = std::time::Duration::from_secs;
        let t0 = std::time::Instant::now();
        let mut eb = EnterBattle::new(0, 1000);
        eb.on_hud_command("enterMenu", t0);
        // an event before any try is not a spawn
        eb.on_hud_command("addEvent", t0);
        assert!(!eb.spawned());
        assert_eq!(eb.tick(t0 + s(1)), Some(1));
        // the host's own commands are not the screen's
        eb.injecting = true;
        eb.on_hud_command("selectKit", t0 + s(1));
        eb.injecting = false;
        eb.on_hud_command("addEvent", t0 + s(2));
        assert!(eb.spawned());
        assert_eq!(eb.tick(t0 + s(10)), None);
    }

    #[test]
    fn enter_battle_leaves_a_screen_that_opened_by_itself_and_resets_per_hud() {
        let s = std::time::Duration::from_secs;
        let t0 = std::time::Instant::now();
        let mut eb = EnterBattle::new(1, 1000);
        eb.on_hud_command("enterMenu", t0);
        eb.on_hud_command("selectKit", t0);
        assert_eq!(eb.tick(t0 + s(5)), None);
        // a new HUD (the next level) starts over with the same settings
        eb.reset();
        assert_eq!(eb.kit(), Some(1));
        assert_eq!(eb.tick(t0 + s(5)), None);
        eb.on_hud_command("enterMenu", t0 + s(5));
        assert_eq!(eb.tick(t0 + s(6)), Some(1));
    }

    #[test]
    fn bf1943_auto_spawn_is_given_a_spawn_point() {
        assert_eq!(
            classify_fscommand_args(ModeId::Bf1943, "selectSpawnPoint", "-1"),
            ShimAction::Bf1943AutoSpawnPoint
        );
        assert_eq!(BF1943_AUTO_SPAWN_POINT.as_bytes(), b"0");
        // a picked spawn point, the squad spawn, and the other eras pass through
        assert_eq!(
            classify_fscommand_args(ModeId::Bf1943, "selectSpawnPoint", "2"),
            ShimAction::PassThrough
        );
        assert_eq!(
            classify_fscommand_args(ModeId::Bf1943, "selectSquadSpawn", "-1"),
            ShimAction::PassThrough
        );
        for mode in [ModeId::Bfbc1, ModeId::Bfbc2] {
            assert_eq!(
                classify_fscommand_args(mode, "selectSpawnPoint", "-1"),
                ShimAction::PassThrough
            );
        }
    }

    #[test]
    fn era_ui_state_tracks_values_and_dedups_logs() {
        let mut st = EraUiState::new(ModeId::Bf1943);
        assert!(st.apply_array_cmd("setArray", "scoreboard"));
        assert!(!st.apply_array_cmd("setArray", "scoreboard"));
        assert!(st.apply_array_cmd("setArrayCount", "24"));
        assert!(st.apply_array_cmd("setArrayIndex", "5"));
        assert!(st.apply_bf1943_legacy("setFLListPageNr", "2"));
        assert!(st.apply_bf1943_legacy("setLBListPageNr", "4"));
        assert_eq!(st.active_array, "scoreboard");
        assert_eq!(st.array_count, 24);
        assert_eq!(st.array_index, 5);
        assert_eq!(st.fl_page, 2);
        assert_eq!(st.lb_page, 4);
    }

    #[test]
    fn shims_bfbc1_xbox_blades_and_storage_commands() {
        for c in [
            "showAchivementBlade",
            "showGamerCard",
            "inviteToCouch",
            "leaveCouch",
            "doJoinSquadReady",
            "redeemCode",
            "claimVeteran",
            "addFriend",
            "messages",
            "requestFLList",
            "requestLBList",
            "changeStorageDevice",
        ] {
            assert!(
                should_shim_mainmenu_fscommand(ModeId::Bfbc1, c),
                "expected BFBC1 mainmenu shim for {c}"
            );
            assert!(!should_shim_mainmenu_fscommand(ModeId::Bf1943, c));
            assert!(!should_shim_mainmenu_fscommand(ModeId::Bfbc2, c));
        }
    }
}
