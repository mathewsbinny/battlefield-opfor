//! Offline Persistence, Local Stats (`user/stats.txt`, `user/stats_campaign.txt`), & Weapon/License Unlocks for
//! `opfor-host`.
//!
//! Ported from `project-opfor-bfbc2/src/dll/persistence.cpp`:
//! - Loads `user/stats.txt` (the multiplayer career, key=value float map) and `user/stats_campaign.txt` (the
//!   campaign's stats, same format) at start; the stats listener's hand-overs write them (see [`rules`]).
//! - Hooks `Unlocks::compute` (`0x008639D0`) to feed local stats into Frostbite's unlock engine.
//! - Hooks `Unlocks::applyLicenses` (`0x008527D0`) to grant `"nam"` on Vietnam and all licensed
//!   weapons (M1 Garand / M1911 / Thompson) on WW2 (1943) levels.
//!
//! **The stats hand-overs (PERS-SAVE-2, round DQ7; fixed in SP-2).** The server's stats manager hands every changed
//! stats object to the listener's slot +0x20 with a second argument: 0 = the checkpoint (0x84CAE0, every 300 s of a
//! round, `Server.DisableCheckpoints`), 1 = the finalize (0x84CB90, `Server.DisableFinalize`: the round's end 0x86FAD0
//! and every campaign save 0x687EC0, CAMP-SAVE-4). The user's rulings (2026-11-28): the campaign's stats go to their
//! own file, `stats_campaign.txt` beside `stats.txt`; the career in `stats.txt` is written only by the finalize of a
//! multiplayer round, never at a checkpoint and never from the campaign; the Onslaught round clock ends only then.
//! Before SP-2 the detour ignored the argument: every campaign save rewrote `stats.txt` from the campaign player's
//! stats, and the 300 s checkpoints ended the Onslaught clock.

#![allow(dead_code, non_snake_case)]

/// The hand-over rules, with no game memory (unit-tested).
pub mod rules {
    /// The listener's second argument (PERS-SAVE-2): the checkpoint, 0x84CAE0 ...
    pub const CHECKPOINT: i32 = 0;
    /// ... and the finalize, 0x84CB90.
    pub const FINALIZE: i32 = 1;
    /// The campaign's stats file, beside `stats.txt` in the same `user` folder.
    pub const CAMPAIGN_FILE: &str = "stats_campaign.txt";

    /// `XBM6-STATS` / `EP4`: Per-era `(career_stats_path, campaign_stats_path)`.
    /// BFBC2 and Vietnam keep `user/stats.txt` and `user/stats_campaign.txt` unchanged;
    /// console eras (`Bfbc1`, `Bf1943`) isolate their stats under `user/<era>/`.
    #[must_use]
    pub fn stats_paths_for_era(
        opfor_root: &std::path::Path,
        mode: opfor_vfs::ModeId,
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = match mode {
            opfor_vfs::ModeId::Bfbc1 => opfor_root.join("user").join("bfbc1"),
            opfor_vfs::ModeId::Bf1943 => opfor_root.join("user").join("bf1943"),
            opfor_vfs::ModeId::Bfbc2 | opfor_vfs::ModeId::Vietnam => opfor_root.join("user"),
        };
        (dir.join("stats.txt"), dir.join(CAMPAIGN_FILE))
    }

    /// BF43-ERA-02: an era's `(career_stats_path, campaign_stats_path)`: its engine mode's, except BF1943+, which has
    /// its own career under `user/bf1943plus/` (the Pacific awards decisions: a separate career).
    #[must_use]
    pub fn stats_paths_for_era_id(
        opfor_root: &std::path::Path,
        era: opfor_vfs::EraId,
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        match era.career_dir() {
            Some(dir) if era.base().is_some() => {
                let dir = opfor_root.join("user").join(dir);
                (dir.join("stats.txt"), dir.join(CAMPAIGN_FILE))
            }
            _ => stats_paths_for_era(opfor_root, era.mode()),
        }
    }

    /// `EP4`: Resolve `(career_stats_path, campaign_stats_path)` from an `era_table` index via
    /// `era_table::ep4_career_namespace`, keeping BC2/Vietnam untouched under `user/`.
    #[must_use]
    pub fn stats_paths_for_era_idx(
        opfor_root: &std::path::Path,
        era_idx: usize,
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        let mode = match crate::era_table::ep4_career_namespace(era_idx) {
            "pacific" => opfor_vfs::ModeId::Bf1943,
            "bc1" => opfor_vfs::ModeId::Bfbc1,
            "vietnam" => opfor_vfs::ModeId::Vietnam,
            _ => opfor_vfs::ModeId::Bfbc2,
        };
        stats_paths_for_era(opfor_root, mode)
    }

    /// The session the hand-over belongs to.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Session {
        Campaign,
        Multiplayer,
    }

    /// What one hand-over does.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Commit {
        /// write `stats_campaign.txt`
        pub campaign_file: bool,
        /// write `stats.txt` (the multiplayer career)
        pub career_file: bool,
        /// a real round end: `onslaught_hud::on_round_ended()`
        pub round_ended: bool,
    }

    /// The hand-over `handover` (the listener's argument) of a `session` stats object. Only a finalize writes: in a
    /// multiplayer session it is the round's end (the career file, the Onslaught clock), in a campaign session a
    /// campaign save or the level's end (the campaign file). A checkpoint, and any other value, writes nothing.
    #[must_use]
    pub const fn commit(session: Session, handover: i32) -> Commit {
        match (session, handover) {
            (Session::Multiplayer, FINALIZE) => Commit {
                campaign_file: false,
                career_file: true,
                round_ended: true,
            },
            (Session::Campaign, FINALIZE) => Commit {
                campaign_file: true,
                career_file: false,
                round_ended: false,
            },
            _ => Commit {
                campaign_file: false,
                career_file: false,
                round_ended: false,
            },
        }
    }

    /// A start request's type that starts a campaign session (the consumer 0x951E00: cases 3 = `newSP` /
    /// `startSingleplayer` and 4 = `continueSP` set the UI manager's single-player byte +0x82CC0 to 1) or a
    /// multiplayer one (cases 0 / 1 = `hostMultiplayer` / `hostMultiplayerLocal` and 9 set it to 0); `None` for the
    /// types that leave the byte as it is (2 = join, 5 - 8: the in-session level loads).
    #[must_use]
    pub const fn session_of_start(start_type: i32) -> Option<Session> {
        match start_type {
            3 | 4 => Some(Session::Campaign),
            0 | 1 | 9 => Some(Session::Multiplayer),
            _ => None,
        }
    }

    /// `MV0-11` / `PERS-SCORE-2` (`C10`): Merge a finalized multiplayer stats handover into the
    /// persisted career map. Frostbite's offline stats tree can drop or under-report aggregate
    /// `kills` on round finalize while still recording per-weapon `kills_*` counters (or hand over
    /// a zeroed subset). This preserves monotonic career totals and reconciles `kills` against the
    /// sum of per-weapon kill counters so round kills are never lost.
    #[must_use]
    pub fn merge_career_snapshot(
        existing: &std::collections::BTreeMap<String, f32>,
        incoming: &std::collections::BTreeMap<String, f32>,
    ) -> std::collections::BTreeMap<String, f32> {
        let mut merged = existing.clone();
        for (k, &v) in incoming {
            if !v.is_finite() || v <= 0.0 {
                continue;
            }
            let prev = merged.get(k).copied().unwrap_or(0.0);
            merged.insert(k.clone(), prev.max(v));
        }
        // Reconcile aggregate `kills` with the sum of per-weapon `kills_*` keys (PERS-SCORE-2 / C10).
        let weapon_kills: f32 = merged
            .iter()
            .filter(|(k, _)| {
                let kl = k.to_ascii_lowercase();
                (kl.starts_with("kills_") || kl.ends_with("_kills"))
                    && kl != "kills"
                    && !kl.contains("assist")
                    && !kl.contains("streak")
            })
            .map(|(_, &v)| v.max(0.0))
            .sum();
        if weapon_kills > 0.0 {
            let agg = merged.get("kills").copied().unwrap_or(0.0);
            if weapon_kills > agg {
                merged.insert("kills".to_string(), weapon_kills);
            }
        }
        merged
    }

    /// `Unlocks::compute` runs on the unlocks manager inside the server object (`lea ecx, [server+0xDC]` at all three
    /// callers: the join handler 0x865F12, 0x8660EC and the stats-arrived handler 0x86C04E).
    pub const SERVER_UNLOCKS_OFF: usize = 0xDC;
    /// The server's scoring object (`mov ecx, [server+0x24]` before the attach at 0x86BF2A; the join adds the
    /// player's scoring record to it at 0x865DD2 - 0x865DD7, before `Unlocks::compute`).
    pub const SERVER_SCORING_OFF: usize = 0x24;
    /// The attach's third argument, stored at record +0x42F: with it set the round's kills and deaths also refresh the
    /// player's `form` and the attach copies `rank` / `form` / `level` from the stats to the player, as a full answer
    /// from EA's stats service does (0x860F40, 0x86C0AC, 0x86D46E).
    pub const ATTACH_REFLECT: u8 = 1;

    /// The server object whose unlocks manager is `mgr` (the `this` of `Unlocks::compute`), and the address that holds
    /// its scoring object's pointer.
    #[must_use]
    pub const fn scoring_slot_of_unlocks_mgr(mgr: usize) -> Option<usize> {
        match mgr.checked_sub(SERVER_UNLOCKS_OFF) {
            Some(server) if server != 0 => Some(server + SERVER_SCORING_OFF),
            _ => None,
        }
    }

    /// MERGE-T8 review R3-2: the stats object already attached to this scoring record (the same `(scoring, stats)`
    /// pair as the last attach) is neither re-seeded from the file (that would overwrite the round's counted kills)
    /// nor attached a second time (0x866240 registers a stats listener through 0x863950 on each call).
    #[must_use]
    pub fn is_repeat_attach(last: Option<(usize, usize)>, now: (usize, usize)) -> bool {
        last == Some(now)
    }

    /// `MV0-11`: Read `[unlocks] all_progression` from `opfor.ini` (defaults to `true`).
    #[must_use]
    pub fn read_all_progression(ini_text: &str) -> bool {
        crate::ini::get_bool(ini_text, "unlocks", "all_progression", true)
    }

    /// The session, as the engine tells it: the UI manager's single-player byte (+0x82CC0, read by 0x8FED40), else
    /// the last noted start's type ([`session_of_start`]); `None` when neither is known.
    #[must_use]
    pub fn session(sp_byte: Option<u8>, last_start_type: Option<i32>) -> Option<Session> {
        match sp_byte {
            Some(0) => Some(Session::Multiplayer),
            Some(_) => Some(Session::Campaign),
            None => last_start_type.and_then(session_of_start),
        }
    }

    /// How long a multiplayer level may run with no stats-commit hook before the once-per-session warning (review
    /// EXIT-CRASH-FIX-2b N2): the hook goes in once a stats listener exists (the unlock computation or a UI frame),
    /// normally within seconds of the join; without it no round end bumps the bot spawn gate's level generation.
    #[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
    pub const COMMIT_HOOK_WARN_MS: u32 = 120_000;

    /// Whether the missing-commit-hook warning is due: a multiplayer start (by its type) noted at least
    /// [`COMMIT_HOOK_WARN_MS`] ago and still no hook.
    #[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
    #[must_use]
    pub fn commit_hook_warning_due(hooked: bool, last_start_type: Option<i32>, ms_since_start: Option<u32>) -> bool {
        !hooked
            && matches!(last_start_type.and_then(session_of_start), Some(Session::Multiplayer))
            && ms_since_start.is_some_and(|ms| ms >= COMMIT_HOOK_WARN_MS)
    }
}

use rules::Session;

use std::collections::BTreeMap;
use std::ffi::{CString, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

const UNLOCKS_COMPUTE: usize = 0x0086_39D0;
const UNLOCKS_COMPUTE_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0x68, 0x01, 0x00, 0x00];
const APPLY_LICENSES: usize = 0x0085_27D0;
const APPLY_LICENSES_PROLOGUE: [u8; 8] = [0x83, 0xEC, 0x08, 0x83, 0x7C, 0x24, 0x0C, 0x00];

const STATS_SERVICE_GLOBAL: usize = 0x0156_6B64;
const STATS_LISTENER_GLOBAL: usize = 0x0156_6B68;
const LISTENER_COMMIT_SLOT: usize = 0x20 / 4;

const FIND_PLAYER_STATS: usize = 0x0084_8AC0;
/// PERS-SCORE-2 (round CODE-BUGS1): the scoring object's attach (`__thiscall`, `ret 0xC`: player, stats, flag), which
/// stores the stats object in the player's scoring record (+0x24) so the round's kills, deaths, team kills and
/// `sc_*` score reach it. Its only caller is the stats-arrived handler (0x86BF30), which EA's stats service drives.
const SCORING_ATTACH_STATS: usize = 0x0086_6240;
const STATS_SET: usize = 0x007D_26C0;
const TREE_INCREMENT: usize = 0x0042_C300;

const PLAYER_ID_OFF: usize = 0x18;
const STATS_OWNER_ID_OFF: usize = 0x08;
const STATS_MAP_ANCHOR: usize = 0x9C;
const STATS_MAP_FIRST: usize = 0xA0;

const STATE_BITS_OFF: usize = 0x94;
const STATE_BIT_COUNT_OFF: usize = 0x9C;
const STATE_CHANGED_OFF: usize = 0xA4;

const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
/// The UI manager's single-player byte: 0x951E00 sets it to 1 for a campaign start (cases 3, 4) and to 0 for a
/// multiplayer one (cases 0, 1, 9); the getter 0x8FED40 returns it, 0x8FED50 sets it (round SP-2, from
/// `private:pseudo/0095.c:1571-1652` and `private:pseudo/008F.c` at 0x8FED40).
const UI_SINGLEPLAYER_OFF: usize = 0x0008_2CC0;
const SEND_MENU_EVENT: usize = 0x0092_9A70;
const ACQUIRE_MENU_EVENT: usize = 0x0092_0360;
const EVENT_ADD_STRING: usize = 0x0058_8910;
const EVENT_ADD_VALUE: usize = 0x0058_8940;
const QUEUE_MENU_EVENT: usize = 0x0092_99B0;
const MAKE_BOOL: usize = 0x00F7_C600;

struct Promo {
    code: &'static str,
    weapon: &'static str,
    display: &'static str,
    bit: i32,
}

const PROMOS: &[Promo] = &[
    Promo {
        code: "v3teran",
        weapon: "f2000",
        display: "FN F2000",
        bit: 3,
    },
    Promo {
        code: "your3mynextt4rget",
        weapon: "qbu88",
        display: "QBU-88",
        bit: 11,
    },
    Promo {
        code: "try4ndrunf0rcov3r",
        weapon: "m60",
        display: "M60",
        bit: 19,
    },
    Promo {
        code: "cov3r1ngthecorn3r",
        weapon: "uzi",
        display: "Silenced Uzi",
        bit: 15,
    },
    Promo {
        code: "aw3somef1rep0wer",
        weapon: "u12",
        display: "USAS-12",
        bit: 7,
    },
];

pub fn snapshot_stats() -> BTreeMap<String, f32> {
    STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.stats.clone()))
        .unwrap_or_default()
}

pub fn snapshot_campaign_stats() -> BTreeMap<String, f32> {
    STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.campaign.clone()))
        .unwrap_or_default()
}

/// Write the session's stats (the last finalized round's or campaign save's, or what was loaded) to `user/stats.txt`
/// and `user/stats_campaign.txt` now: the host's quit path calls it before it ends the game, so a finalize whose write
/// failed is not lost. Neither map ever holds a checkpoint's snapshot ([`rules::commit`]).
pub fn flush_stats(why: &str) {
    let Ok(g) = STATE.lock() else { return };
    let Some(st) = g.as_ref() else { return };
    for (path, stats, kind) in [
        (&st.stats_path, &st.stats, Session::Multiplayer),
        (&st.campaign_path, &st.campaign, Session::Campaign),
    ] {
        // a campaign file nothing wrote and nothing loaded is not created on quit
        if kind == Session::Campaign && stats.is_empty() && !path.exists() {
            continue;
        }
        // a file that already holds these values is left byte for byte as it is (VR2's V8: a campaign-only session's
        // quit rewrote stats.txt's header comment)
        if unchanged_on_disk(path, stats) {
            crate::log_line(&format!(
                "persist: {} already holds the {} stats on {why}: not rewritten",
                path.display(),
                stats.len()
            ));
            continue;
        }
        match write_stats(path, stats, kind) {
            Ok(()) => crate::log_line(&format!(
                "persist: saved {} stats to {} on {why}",
                stats.len(),
                path.display()
            )),
            Err(e) => crate::log_line(&format!("persist: saving {} on {why} failed ({e})", path.display())),
        }
    }
}

/// Whether `path` exists and its values (comments and blank lines aside) are exactly `stats`.
fn unchanged_on_disk(path: &Path, stats: &BTreeMap<String, f32>) -> bool {
    fs::read(path).is_ok_and(|b| parse_stats_txt(&String::from_utf8_lossy(&b)) == *stats)
}

fn stats_text(stats: &BTreeMap<String, f32>, kind: Session) -> String {
    let mut out = String::from(match kind {
        Session::Multiplayer => {
            "; OPFOR local stats (the multiplayer career, written at a round's end). name=value, non-zero values only.\n"
        }
        Session::Campaign => {
            "; OPFOR campaign stats (written at each campaign save and level end). name=value, non-zero values only.\n"
        }
    });
    for (k, v) in stats {
        out.push_str(&format!("{k}={v}\n"));
    }
    out
}

fn write_stats(path: &Path, stats: &BTreeMap<String, f32>, kind: Session) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    write_atomic(path, stats_text(stats, kind).as_bytes())
}

struct PersistState {
    /// `user/stats.txt`: the multiplayer career
    stats_path: PathBuf,
    stats: BTreeMap<String, f32>,
    /// `user/stats_campaign.txt`: the campaign's stats
    campaign_path: PathBuf,
    campaign: BTreeMap<String, f32>,
}

/// The session of a hand-over happening now: the engine's single-player byte, else the start queue's last start.
#[cfg(target_arch = "x86")]
fn current_session() -> Option<Session> {
    let ui = crate::levelfix::seh::read_u32(UI_MANAGER_GLOBAL).filter(|&p| p != 0);
    let sp_byte = ui
        .and_then(|p| crate::levelfix::seh::read_u32(p as usize + UI_SINGLEPLAYER_OFF))
        .map(|w| w as u8);
    rules::session(sp_byte, crate::start_queue::last_start_type())
}

static STATE: Mutex<Option<PersistState>> = Mutex::new(None);
static LOCAL_PLAYER_ID: AtomicU32 = AtomicU32::new(u32::MAX);
/// The last `(scoring record, local stats)` pair attached ([`rules::is_repeat_attach`], review R3-2).
static ATTACHED: Mutex<Option<(usize, usize)>> = Mutex::new(None);
static ALL_PROGRESSION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

#[cfg(target_arch = "x86")]
type UnlocksComputeFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void);
#[cfg(target_arch = "x86")]
type ApplyLicensesFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, *mut c_void);
#[cfg(target_arch = "x86")]
type StatsCommitFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, i32);

#[cfg(target_arch = "x86")]
static ORIG_COMPUTE: OnceLock<UnlocksComputeFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_APPLY_LICENSES: OnceLock<ApplyLicensesFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_COMMIT: OnceLock<StatsCommitFn> = OnceLock::new();

/// Write through `<file>.tmp` and replace the file, so a crash or a locked file never leaves a cut stats.txt
/// (OPFOR's SaveStats: MoveFileEx with replace and write-through). On a failed replace the round's stats stay in
/// the .tmp file.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension("txt.tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

fn parse_stats_txt(txt: &str) -> BTreeMap<String, f32> {
    let mut map = BTreeMap::new();
    for raw in txt.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && let Ok(val) = v.trim().parse::<f32>()
        {
            map.insert(k.trim().to_string(), val);
        }
    }
    map
}

fn is_local_name(name: &str) -> bool {
    let profile = crate::profile::current_name();
    name.eq_ignore_ascii_case("Human player") || (!profile.is_empty() && name.eq_ignore_ascii_case(&profile))
}

pub unsafe fn install(opfor_root: &Path, initial_era: opfor_vfs::EraId) -> usize {
    let initial_mode = initial_era.mode();
    crate::bots::set_active_era_mode(initial_mode);
    let opfor_ini = crate::ini::read(&opfor_root.join("config").join("opfor.ini"));
    let all_prog = rules::read_all_progression(&opfor_ini);
    ALL_PROGRESSION.store(all_prog, Ordering::Release);
    // each era's own career: BF1943+'s apart from Vanilla's (BF43-ERA-02)
    let (stats_path, campaign_path) = rules::stats_paths_for_era_id(opfor_root, initial_era);
    let stats = parse_stats_txt(&crate::ini::read(&stats_path));
    let campaign = parse_stats_txt(&crate::ini::read(&campaign_path));
    crate::log_line(&format!(
        "persist: loaded {} career stats from {} and {} campaign stats from {} (all_progression={all_prog})",
        stats.len(),
        stats_path.display(),
        campaign.len(),
        campaign_path.display()
    ));
    if let Ok(mut g) = STATE.lock() {
        *g = Some(PersistState {
            stats_path,
            stats,
            campaign_path,
            campaign,
        });
    }

    let mut installed = 0usize;
    #[cfg(target_arch = "x86")]
    {
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                UNLOCKS_COMPUTE,
                &UNLOCKS_COMPUTE_PROLOGUE,
                detour_unlocks_compute as *const c_void,
            )
        } {
            let _ = ORIG_COMPUTE.set(unsafe { std::mem::transmute::<*const c_void, UnlocksComputeFn>(tramp) });
            installed += 1;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                APPLY_LICENSES,
                &APPLY_LICENSES_PROLOGUE,
                detour_apply_licenses as *const c_void,
            )
        } {
            let _ = ORIG_APPLY_LICENSES.set(unsafe { std::mem::transmute::<*const c_void, ApplyLicensesFn>(tramp) });
            installed += 1;
        }
    }
    installed
}

/// Hook the stats listener's slot +0x20 once a listener exists. The unlock computation (a multiplayer join) tries
/// first; the UI frame tries too (round SP-2), so a campaign-only session's saves reach `stats_campaign.txt` even when
/// no unlock computation ran.
#[cfg(target_arch = "x86")]
pub unsafe fn ensure_commit_hook() {
    if ORIG_COMMIT.get().is_none() {
        unsafe { hook_stats_commit() };
        if !COMMIT_HOOK_WARNED.load(Ordering::Relaxed)
            && rules::commit_hook_warning_due(
                ORIG_COMMIT.get().is_some(),
                crate::start_queue::last_start_type(),
                crate::start_queue::ms_since_last_start(),
            )
            && !COMMIT_HOOK_WARNED.swap(true, Ordering::Relaxed)
        {
            crate::log_line(&format!(
                "persist: WARNING: no stats commit hook {} s into a multiplayer level: round ends do not save stats \
                 or bump the bot spawn gate's level generation (EXIT-CRASH-FIX-2 SF2) until it is in",
                rules::COMMIT_HOOK_WARN_MS / 1000
            ));
        }
    }
}

/// The missing-commit-hook warning was logged (once per session).
#[cfg(target_arch = "x86")]
static COMMIT_HOOK_WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(target_arch = "x86")]
unsafe fn hook_stats_commit() {
    if ORIG_COMMIT.get().is_some() {
        return;
    }
    let Some(listener) = crate::levelfix::seh::read_u32(STATS_LISTENER_GLOBAL).filter(|&p| p != 0) else {
        return;
    };
    let listener = listener as usize as *mut c_void;
    if crate::levelfix::seh::read_u32(listener as usize).is_none_or(|v| v == 0) {
        return;
    }
    let vtable = unsafe { *(listener as *const *mut usize) };
    if vtable.is_null() {
        return;
    }
    let slot_addr = unsafe { vtable.add(LISTENER_COMMIT_SLOT) } as usize;
    let orig_addr = unsafe { *(slot_addr as *const usize) };
    if ORIG_COMMIT
        .set(unsafe { std::mem::transmute::<usize, StatsCommitFn>(orig_addr) })
        .is_ok()
    {
        let detour_bytes = (detour_stats_commit as *const () as usize).to_le_bytes();
        if unsafe { crate::hooks::write_code(slot_addr, &detour_bytes) } {
            crate::log_line(&format!(
                "persist: hooked stats commit vtable slot @ 0x{slot_addr:08X} (round ends save stats and bump the bot spawn gate's level generation)"
            ));
        } else {
            crate::log_line(&format!(
                "persist: WARNING: the stats commit vtable slot @ 0x{slot_addr:08X} could not be written: round ends do not save stats or bump the bot spawn gate's level generation this session"
            ));
        }
    }
}

/// The stats object's non-zero values, by name.
#[cfg(target_arch = "x86")]
unsafe fn read_stats(stats: *mut c_void) -> BTreeMap<String, f32> {
    type TreeNextFn = unsafe extern "cdecl" fn(*mut c_void) -> *mut c_void;
    let next: TreeNextFn = unsafe { std::mem::transmute(TREE_INCREMENT) };
    let end = stats as usize + STATS_MAP_ANCHOR;
    let mut node = unsafe { *((stats as usize + STATS_MAP_FIRST) as *const usize) };
    let mut snapshot = BTreeMap::new();
    let mut steps = 0usize;
    while node != 0 && node != end && steps < 20_000 {
        let name_ptr = unsafe { *((node + 0x10) as *const *const u8) };
        let value = unsafe { *((node + 0x14) as *const f32) };
        if value != 0.0
            && let Some(name) = unsafe { crate::win32::from_ansi_ptr(name_ptr) }
            && !name.is_empty()
        {
            snapshot.insert(name, value);
        }
        node = unsafe { next(node as *mut c_void) as usize };
        steps += 1;
    }
    snapshot
}

/// Keep `snapshot` as the session's `kind` stats and write its file.
fn store_stats(kind: Session, snapshot: BTreeMap<String, f32>) {
    let Ok(mut g) = STATE.lock() else { return };
    let Some(st) = g.as_mut() else { return };
    let (path, map) = match kind {
        Session::Multiplayer => (&st.stats_path, &mut st.stats),
        Session::Campaign => (&st.campaign_path, &mut st.campaign),
    };
    let final_snap = if kind == Session::Multiplayer {
        rules::merge_career_snapshot(map, &snapshot)
    } else {
        snapshot
    };
    match write_stats(path, &final_snap, kind) {
        Ok(()) => crate::log_line(&format!(
            "persist: saved {} stats to {}",
            final_snap.len(),
            path.display()
        )),
        // the session keeps them either way (the next finalize or the quit path writes them)
        Err(e) => crate::log_line(&format!(
            "persist: writing {} failed ({e}) - stats NOT saved to disk (kept for this session)",
            path.display()
        )),
    }
    *map = final_snap;
}

/// The listener's slot +0x20 (PERS-SAVE-2): `handover` is 0 for the 300 s checkpoint, 1 for the finalize (a round's
/// end, every campaign save). Only the local player's finalize writes, to the file of its session ([`rules::commit`]).
#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_stats_commit(
    listener: *mut c_void,
    edx: *mut c_void,
    stats: *mut c_void,
    handover: i32,
) {
    if !stats.is_null() {
        let owner = unsafe { *((stats as usize + STATS_OWNER_ID_OFF) as *const u32) };
        let name = unsafe { crate::win32::from_ansi_ptr((stats as usize + STATS_OWNER_ID_OFF + 8) as *const u8) }
            .unwrap_or_default();
        if owner == LOCAL_PLAYER_ID.load(Ordering::Relaxed) || is_local_name(&name) {
            let session = current_session();
            let c = session.map(|s| rules::commit(s, handover)).unwrap_or_default();
            crate::log_line(&format!(
                "persist: stats hand-over {handover} ({}) in a {} session: {}",
                match handover {
                    rules::CHECKPOINT => "checkpoint",
                    rules::FINALIZE => "finalize",
                    _ => "unknown",
                },
                match session {
                    Some(Session::Campaign) => "campaign",
                    Some(Session::Multiplayer) => "multiplayer",
                    None => "unknown",
                },
                if c.career_file {
                    "career stats.txt written"
                } else if c.campaign_file {
                    "stats_campaign.txt written"
                } else {
                    "nothing written"
                }
            ));
            if c.career_file || c.campaign_file {
                let snapshot = unsafe { read_stats(stats) };
                store_stats(
                    if c.career_file {
                        Session::Multiplayer
                    } else {
                        Session::Campaign
                    },
                    snapshot,
                );
            }
            if c.round_ended {
                crate::onslaught_hud::on_round_ended();
                crate::bots::on_mp_round_finalize();
            }
        }
    }
    if let Some(&orig) = ORIG_COMMIT.get() {
        unsafe { orig(listener, edx, stats, handover) };
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_unlocks_compute(
    mgr: *mut c_void,
    edx: *mut c_void,
    player: *mut c_void,
    stats: *mut c_void,
) {
    let Some(&orig) = ORIG_COMPUTE.get() else {
        return;
    };
    let service = unsafe { *(STATS_SERVICE_GLOBAL as *const *mut c_void) };
    if !stats.is_null() || service.is_null() || player.is_null() {
        unsafe { orig(mgr, edx, player, stats) };
        return;
    }

    type FindStatsFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const c_void) -> *mut c_void;
    type StatsSetFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8, f32) -> *mut f32;
    let find_stats: FindStatsFn = unsafe { std::mem::transmute(FIND_PLAYER_STATS) };
    let stats_set: StatsSetFn = unsafe { std::mem::transmute(STATS_SET) };

    let id_ptr = (player as usize + PLAYER_ID_OFF) as *const c_void;
    let player_stats = unsafe { find_stats(service, std::ptr::null_mut(), id_ptr) };
    if player_stats.is_null() {
        unsafe { orig(mgr, edx, player, stats) };
        return;
    }

    let id = unsafe { *(id_ptr as *const u32) };
    let name =
        unsafe { crate::win32::from_ansi_ptr((player as usize + PLAYER_ID_OFF + 8) as *const u8) }.unwrap_or_default();
    let local = is_local_name(&name);
    if local {
        LOCAL_PLAYER_ID.store(id, Ordering::Relaxed);
    }
    unsafe { hook_stats_commit() };
    if !local {
        unsafe { orig(mgr, edx, player, stats) };
        return;
    }

    // review R3-2: a join of the local player whose stats this scoring record already holds keeps them as they are
    let scoring = unsafe { scoring_of(mgr) };
    let last = ATTACHED.lock().map(|g| *g).unwrap_or(None);
    if let Some(sc) = scoring
        && rules::is_repeat_attach(last, (sc, player_stats as usize))
    {
        crate::log_line(&format!(
            "persist: the local stats 0x{:08X} are already attached to scoring 0x{sc:08X}: no re-seed, no second \
             attach (review R3-2)",
            player_stats as usize
        ));
        unsafe { orig(mgr, edx, player, player_stats) };
        return;
    }

    // the local player starts from its session's file: the career in multiplayer, the campaign's stats in a campaign
    // session (so a campaign save's finalize never carries the career into stats_campaign.txt)
    let campaign = current_session() == Some(Session::Campaign);
    let mut veteran = None;
    if let Ok(g) = STATE.lock()
        && let Some(st) = g.as_ref()
    {
        let seed = if campaign { &st.campaign } else { &st.stats };
        veteran = seed.get("veteran").copied();
        for (k, &v) in seed {
            if let Ok(ck) = CString::new(k.as_str()) {
                unsafe { stats_set(player_stats, std::ptr::null_mut(), ck.as_ptr().cast(), v) };
            }
        }
    }
    if let Some(sc) = scoring
        && unsafe { attach_stats_to_scoring(sc, player, player_stats) }
    {
        if let Ok(mut g) = ATTACHED.lock() {
            *g = Some((sc, player_stats as usize));
        }
        // review R3-1: the attach (0x866240, 0x8662BE - 0x86632E) writes the player's own veteran value
        // (player + 0xDC8, 0x532230: EA's answer fills it online, offline it stays 0) into the stats' "veteran" when
        // they differ; the career's value is put back
        if let Some(v) = veteran
            && let Ok(ck) = CString::new("veteran")
        {
            unsafe { stats_set(player_stats, std::ptr::null_mut(), ck.as_ptr().cast(), v) };
        }
    }
    unsafe { orig(mgr, edx, player, player_stats) };
}

/// PERS-SCORE-2 / C10 (round CODE-BUGS1): hand the filled stats object to the player's scoring record, as the
/// stats-arrived handler does (0x86BF2A - 0x86BF30: the attach on `[server+0x24]`, then `Unlocks::compute`). Offline
/// EA's service never answers, so without this the record's stats pointer stays 0 and the round's scoring (`kills`,
/// `deaths`, `teamkills`, the `sc_*` score) is added to nothing: the career save never saw a kill. With it, DICE's own
/// rules decide what counts: a human's kill of a bot scores, a bot's kill and the bot's death are skipped by the
/// AI-player tests (0x86C12D, 0x865D7F), the human's death to a bot counts (PERS-SCORE-1, BOT-SCO-1 - 3).
///
/// The same call also reads the stats' "score" and sends it to the player's client in a new network message
/// (0x842AD0 finds the player's connection, 0x64ECD0 builds a type-3 message with the value at +0x12C and queues it
/// through 0xC0A390): the career score the client shows, not the round's score base. Returns whether it attached.
#[cfg(target_arch = "x86")]
unsafe fn attach_stats_to_scoring(scoring: usize, player: *mut c_void, player_stats: *mut c_void) -> bool {
    // `__thiscall` called as `__fastcall` with a null edx, as the module's other game calls are (the flag byte goes in
    // a full stack slot)
    type AttachFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, u32);
    let scoring = scoring as *mut c_void;
    let attach: AttachFn = unsafe { std::mem::transmute(SCORING_ATTACH_STATS) };
    unsafe {
        attach(
            scoring,
            std::ptr::null_mut(),
            player,
            player_stats,
            u32::from(rules::ATTACH_REFLECT),
        )
    };
    crate::log_line(&format!(
        "persist: attached the local stats 0x{:08X} to the scoring record (scoring 0x{:08X}, PERS-SCORE-2)",
        player_stats as usize, scoring as usize
    ));
    true
}

/// The scoring object of the server whose unlocks manager is `mgr` (`[server + 0x24]`), when there is one.
#[cfg(target_arch = "x86")]
unsafe fn scoring_of(mgr: *mut c_void) -> Option<usize> {
    let slot = rules::scoring_slot_of_unlocks_mgr(mgr as usize)?;
    match crate::levelfix::seh::read_u32(slot) {
        Some(p) if p != 0 => Some(p as usize),
        _ => {
            crate::log_line("persist: no scoring object at the join: the round's kills will not reach the career");
            None
        }
    }
}

#[cfg(target_arch = "x86")]
#[repr(C)]
struct GameArray {
    vtbl: *const usize,
    pad: [u32; 3],
    data: *const *const u8,
}

#[cfg(target_arch = "x86")]
unsafe fn read_bc2_str(ptr: *const u8) -> String {
    let b = unsafe { *(ptr as *const *const u8) };
    let e = unsafe { *(ptr.add(4) as *const *const u8) };
    if b.is_null() || e <= b || (e as usize - b as usize) > 512 {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts(b, e as usize - b as usize) };
    String::from_utf8_lossy(slice).into_owned()
}

#[cfg(target_arch = "x86")]
fn has_token(list: &str, token: Option<&str>) -> bool {
    match token {
        None => !list.trim().is_empty(),
        Some(t) => list.split_whitespace().any(|w| w.eq_ignore_ascii_case(t)),
    }
}

#[cfg(target_arch = "x86")]
unsafe fn grant_licensed(table: *mut c_void, state: *mut u8, token: Option<&str>, unlock_all: bool) {
    if table.is_null() || state.is_null() {
        return;
    }
    let words = unsafe { *(state.add(STATE_BITS_OFF) as *const *mut u32) };
    let bit_count = unsafe { *(state.add(STATE_BIT_COUNT_OFF) as *const i32) };
    let cats = unsafe { *(table as *const *const u8) };
    if words.is_null() || cats.is_null() || bit_count <= 0 {
        return;
    }
    type CountFn = unsafe extern "fastcall" fn(*const GameArray, *mut c_void) -> u32;
    let ca = unsafe { &*(cats.add(0x18) as *const GameArray) };
    let count_fn: CountFn = unsafe { std::mem::transmute(*ca.vtbl) };
    let nc = unsafe { count_fn(ca, std::ptr::null_mut()) }.min(256);
    let mut granted = 0usize;
    for i in 0..nc {
        let cat = unsafe { *ca.data.add(i as usize) };
        if cat.is_null() {
            continue;
        }
        let ia = unsafe { &*(cat.add(0x18) as *const GameArray) };
        let ic_fn: CountFn = unsafe { std::mem::transmute(*ia.vtbl) };
        let ni = unsafe { ic_fn(ia, std::ptr::null_mut()) }.min(1024);
        for j in 0..ni {
            let item = unsafe { *ia.data.add(j as usize) };
            if item.is_null() {
                continue;
            }
            if !unlock_all {
                let lic1 = unsafe { read_bc2_str(item.add(0x18)) };
                let lic2 = unsafe { read_bc2_str(item.add(0x2C)) };
                if !has_token(&lic1, token) && !has_token(&lic2, token) {
                    continue;
                }
            }
            let bit = unsafe { *(item.add(0x4C) as *const i32) };
            if bit >= 0 && bit < bit_count {
                let w = (bit as usize) >> 5;
                let mask = 1u32 << ((bit as usize) & 31);
                unsafe {
                    if (*words.add(w) & mask) == 0 {
                        *words.add(w) |= mask;
                        granted += 1;
                    }
                }
            }
        }
    }
    if granted > 0 {
        unsafe { *state.add(STATE_CHANGED_OFF) = 1 };
        crate::log_line(&format!(
            "persist: granted {granted} unlock bits (all_unlocked={unlock_all}, filter={:?})",
            token
        ));
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_apply_licenses(
    table: *mut c_void,
    edx: *mut c_void,
    player: *mut c_void,
    stats: *mut c_void,
    state: *mut c_void,
) {
    if let Some(&orig) = ORIG_APPLY_LICENSES.get() {
        unsafe { orig(table, edx, player, stats, state) };
    }
    // MV0-11: respect `[unlocks] all_progression` (default true). When disabled, grant only
    // era-required licensed tokens (Vietnam `"nam"`, WW2 licensed weapons) so progression items
    // unlock naturally from `user/<era>/stats.txt`.
    let unlock_all = ALL_PROGRESSION.load(Ordering::Acquire);
    unsafe { grant_licensed(table, state.cast(), None, unlock_all) };
    if !state.is_null() {
        let s = state as *mut u8;
        let words = unsafe { *(s.add(STATE_BITS_OFF) as *const *mut u32) };
        let bit_count = unsafe { *(s.add(STATE_BIT_COUNT_OFF) as *const i32) };
        if !words.is_null() && bit_count > 0 {
            let mut changed = false;
            for p in PROMOS {
                if p.bit >= 0 && p.bit < bit_count {
                    let w = (p.bit as usize) >> 5;
                    let mask = 1u32 << ((p.bit as usize) & 31);
                    unsafe {
                        if (*words.add(w) & mask) == 0 {
                            *words.add(w) |= mask;
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                unsafe { *s.add(STATE_CHANGED_OFF) = 1 };
            }
        }
    }
}

fn normalize_promo(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

#[cfg(target_arch = "x86")]
unsafe fn send_redeem_result(ui: *mut c_void, success: bool, message: &str) {
    type SendEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
    type AcquireFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void;
    type AddStrFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
    type AddValFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32);
    type QueueEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void);
    type MakeBoolFn = unsafe extern "cdecl" fn(i32) -> u32;

    let send: SendEvtFn = unsafe { std::mem::transmute(SEND_MENU_EVENT) };
    let acquire: AcquireFn = unsafe { std::mem::transmute(ACQUIRE_MENU_EVENT) };
    let add_str: AddStrFn = unsafe { std::mem::transmute(EVENT_ADD_STRING) };
    let add_val: AddValFn = unsafe { std::mem::transmute(EVENT_ADD_VALUE) };
    let queue: QueueEvtFn = unsafe { std::mem::transmute(QUEUE_MENU_EVENT) };
    let make_bool: MakeBoolFn = unsafe { std::mem::transmute(MAKE_BOOL) };

    unsafe { send(ui, std::ptr::null_mut(), c"redeemStart".as_ptr().cast()) };
    let evt = unsafe { acquire(ui, std::ptr::null_mut()) };
    if evt.is_null() {
        return;
    }
    let Ok(cmsg) = CString::new(message) else {
        return;
    };
    unsafe {
        add_str(evt, std::ptr::null_mut(), c"redeemStop".as_ptr().cast());
        add_val(evt, std::ptr::null_mut(), make_bool(i32::from(success)));
        add_str(evt, std::ptr::null_mut(), cmsg.as_ptr().cast());
        queue(ui, std::ptr::null_mut(), evt);
    }
}

/// Handle offline `redeemCode` FSCommand from the main menu's Redeem Code dialog.
#[cfg(target_arch = "x86")]
pub unsafe fn handle_menu_command(name: &str, args: &str) -> bool {
    if name != "redeemCode" {
        return false;
    }
    let ui = unsafe { *(UI_MANAGER_GLOBAL as *const *mut c_void) };
    if ui.is_null() {
        return true;
    }
    let code = normalize_promo(args);
    if let Some(p) = PROMOS.iter().find(|p| p.code == code) {
        crate::log_line(&format!(
            "persist: redeemed promo code for {} ({})",
            p.weapon, p.display
        ));
        let msg = format!(
            "{} is unlocked (all promo & SPECACT items unlocked by default).",
            p.display
        );
        unsafe { send_redeem_result(ui, true, &msg) };
    } else {
        crate::log_line(&format!("persist: rejected redeem code ({} chars)", code.len()));
        unsafe { send_redeem_result(ui, false, "DIALOG_REDEEM_FAILED") };
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review EXIT-CRASH-FIX-2b N2: the missing-commit-hook warning, only on a multiplayer level after the wait.
    #[test]
    fn the_commit_hook_warning_is_due_only_on_a_multiplayer_level_without_the_hook() {
        let late = Some(rules::COMMIT_HOOK_WARN_MS);
        assert!(rules::commit_hook_warning_due(false, Some(1), late));
        assert!(!rules::commit_hook_warning_due(true, Some(1), late), "hooked");
        assert!(
            !rules::commit_hook_warning_due(false, Some(3), late),
            "a campaign level"
        );
        assert!(
            !rules::commit_hook_warning_due(false, Some(1), Some(rules::COMMIT_HOOK_WARN_MS - 1)),
            "too early"
        );
        assert!(!rules::commit_hook_warning_due(false, None, late), "no start noted");
        assert!(!rules::commit_hook_warning_due(false, Some(1), None));
    }

    #[test]
    fn stats_are_written_atomically() {
        let dir = std::env::temp_dir().join(format!("bfo-stats-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("stats.txt");
        fs::write(&p, "score=1\n").unwrap();
        write_atomic(&p, b"; x\nscore=250\nsc_assault=3.5\n").unwrap();
        let m = parse_stats_txt(&crate::ini::read(&p));
        assert_eq!(m.get("score"), Some(&250.0));
        assert_eq!(m.get("sc_assault"), Some(&3.5));
        assert!(
            !p.with_extension("txt.tmp").exists(),
            "the temporary file is renamed over stats.txt"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// The quit path's save (flush_stats) writes what the round commit writes, and it reads back the same.
    #[test]
    fn the_stats_text_round_trips() {
        let mut m = BTreeMap::new();
        m.insert("score".to_string(), 1250.0);
        m.insert("sc_recon".to_string(), 0.5);
        for kind in [Session::Multiplayer, Session::Campaign] {
            assert_eq!(parse_stats_txt(&stats_text(&m, kind)), m);
        }
        assert!(stats_text(&BTreeMap::new(), Session::Multiplayer).starts_with("; OPFOR local stats"));
        assert!(stats_text(&BTreeMap::new(), Session::Campaign).starts_with("; OPFOR campaign stats"));
    }

    /// PERS-SAVE-2's two hand-overs in each session (the user's rulings of 2026-11-28).
    #[test]
    fn only_a_finalize_writes_and_each_session_its_own_file() {
        use rules::*;
        let none = Commit::default();
        // multiplayer: the checkpoint writes nothing and ends no round; the finalize is the round's end
        assert_eq!(commit(Session::Multiplayer, CHECKPOINT), none);
        assert_eq!(
            commit(Session::Multiplayer, FINALIZE),
            Commit {
                campaign_file: false,
                career_file: true,
                round_ended: true
            }
        );
        // campaign: a save's finalize writes the campaign file only, never stats.txt, never a round end
        assert_eq!(commit(Session::Campaign, CHECKPOINT), none);
        assert_eq!(
            commit(Session::Campaign, FINALIZE),
            Commit {
                campaign_file: true,
                career_file: false,
                round_ended: false
            }
        );
        // a value the engine never passes: nothing
        for odd in [-1, 2, 0x100] {
            assert_eq!(commit(Session::Multiplayer, odd), none);
            assert_eq!(commit(Session::Campaign, odd), none);
        }
    }

    /// The session as the engine tells it: the single-player byte first, the last start's type when it is unread.
    #[test]
    fn the_session_comes_from_the_engine_s_single_player_byte() {
        use rules::*;
        assert_eq!(
            session(Some(0), Some(3)),
            Some(Session::Multiplayer),
            "the byte wins over the start type"
        );
        assert_eq!(session(Some(1), Some(1)), Some(Session::Campaign));
        assert_eq!(
            session(None, Some(3)),
            Some(Session::Campaign),
            "newSP / startSingleplayer"
        );
        assert_eq!(session(None, Some(4)), Some(Session::Campaign), "continueSP");
        assert_eq!(
            session(None, Some(1)),
            Some(Session::Multiplayer),
            "hostMultiplayerLocal"
        );
        assert_eq!(session(None, Some(0)), Some(Session::Multiplayer), "hostMultiplayer");
        assert_eq!(session(None, Some(9)), Some(Session::Multiplayer));
        for keeps in [2, 5, 6, 7, 8] {
            assert_eq!(session_of_start(keeps), None, "type {keeps} leaves the byte as it is");
        }
        assert_eq!(session(None, None), None);
    }

    /// The campaign file sits beside stats.txt, and both are written atomically from their own maps.
    #[test]
    fn the_campaign_file_is_beside_stats_txt() {
        let dir = std::env::temp_dir().join(format!("bfo-stats-sp-{}", std::process::id()));
        let career = dir.join("user").join("stats.txt");
        let campaign = career.with_file_name(rules::CAMPAIGN_FILE);
        assert_eq!(campaign, dir.join("user").join("stats_campaign.txt"));
        let mut mp = BTreeMap::new();
        mp.insert("score".to_string(), 900.0);
        let mut sp = BTreeMap::new();
        sp.insert("c_sp_kills".to_string(), 12.0);
        write_stats(&career, &mp, Session::Multiplayer).unwrap();
        write_stats(&campaign, &sp, Session::Campaign).unwrap();
        assert_eq!(parse_stats_txt(&crate::ini::read(&career)), mp);
        assert_eq!(parse_stats_txt(&crate::ini::read(&campaign)), sp);
        assert!(!campaign.with_extension("txt.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// The quit flush leaves a file that already holds the values byte for byte as it is (VR2's V8), whatever its
    /// header comment; a changed or missing value, or no file, is written.
    #[test]
    fn an_unchanged_stats_file_is_not_rewritten() {
        let dir = std::env::temp_dir().join(format!("bfo-stats-same-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("stats.txt");
        let mut mp = BTreeMap::new();
        mp.insert("score".to_string(), 900.0);
        mp.insert("time".to_string(), 6.67);
        assert!(!unchanged_on_disk(&path, &mp), "no file yet");
        let old = "; an older header\r\nscore=900\r\n\r\ntime=6.67\r\n";
        fs::write(&path, old).unwrap();
        assert!(unchanged_on_disk(&path, &mp), "the same values under another header");
        let mut more = mp.clone();
        more.insert("time".to_string(), 40.0);
        assert!(!unchanged_on_disk(&path, &more), "a changed value");
        more.remove("time");
        assert!(!unchanged_on_disk(&path, &more), "a value gone");
        write_stats(&path, &mp, Session::Multiplayer).unwrap();
        assert!(unchanged_on_disk(&path, &mp), "our own text round-trips");
        let _ = fs::remove_dir_all(&dir);
    }

    /// BF43-ERA-02: BF1943+ keeps its own career, apart from Vanilla's; every other era keeps its path.
    #[test]
    fn bf1943_plus_has_its_own_career() {
        let root = Path::new("C:\\opfor");
        assert_eq!(
            rules::stats_paths_for_era_id(root, opfor_vfs::EraId::Bf1943Plus),
            (
                root.join("user").join("bf1943plus").join("stats.txt"),
                root.join("user").join("bf1943plus").join("stats_campaign.txt")
            )
        );
        for m in opfor_vfs::ModeId::HUB_ORDER {
            assert_eq!(
                rules::stats_paths_for_era_id(root, opfor_vfs::EraId::of_mode(m)),
                rules::stats_paths_for_era(root, m)
            );
        }
    }

    #[test]
    fn xbm6_stats_per_era_paths_isolate_console_eras() {
        let root = Path::new("C:\\opfor");
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc2),
            (
                root.join("user").join("stats.txt"),
                root.join("user").join("stats_campaign.txt")
            )
        );
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Vietnam),
            (
                root.join("user").join("stats.txt"),
                root.join("user").join("stats_campaign.txt")
            )
        );
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc1),
            (
                root.join("user").join("bfbc1").join("stats.txt"),
                root.join("user").join("bfbc1").join("stats_campaign.txt")
            )
        );
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bf1943),
            (
                root.join("user").join("bf1943").join("stats.txt"),
                root.join("user").join("bf1943").join("stats_campaign.txt")
            )
        );
    }

    #[test]
    fn ep4_era_table_namespace_maps_to_isolated_stats_paths() {
        let table = opfor_vfs::ModeTable::new(0x0F);
        crate::era_table::init_table(&table, true, false);
        let root = Path::new("C:\\opfor");
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 0),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc2)
        );
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 1),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Vietnam)
        );
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 2),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bf1943)
        );
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 3),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc1)
        );
    }

    #[test]
    fn the_scoring_slot_is_the_server_s_plus_0x24() {
        // Unlocks::compute's `this` is server+0xDC; the scoring object pointer is at server+0x24 (CODE-BUGS1)
        assert_eq!(rules::scoring_slot_of_unlocks_mgr(0x1000_00DC), Some(0x1000_0024));
        assert_eq!(rules::scoring_slot_of_unlocks_mgr(0xDC), None);
        assert_eq!(rules::scoring_slot_of_unlocks_mgr(0x10), None);
        assert_eq!(rules::ATTACH_REFLECT, 1);
    }

    #[test]
    fn a_second_join_with_the_same_record_and_stats_is_no_new_attach() {
        assert!(!rules::is_repeat_attach(None, (0x1000, 0x2000)));
        assert!(rules::is_repeat_attach(Some((0x1000, 0x2000)), (0x1000, 0x2000)));
        // a new level's scoring record, or other stats: attach again
        assert!(!rules::is_repeat_attach(Some((0x1000, 0x2000)), (0x3000, 0x2000)));
        assert!(!rules::is_repeat_attach(Some((0x1000, 0x2000)), (0x1000, 0x4000)));
    }

    #[test]
    fn mv0_11_career_merge_reconciles_weapon_kills_and_preserves_monotonic_totals() {
        let mut existing = BTreeMap::new();
        existing.insert("score".to_string(), 1200.0);
        existing.insert("kills".to_string(), 10.0);
        let mut incoming = BTreeMap::new();
        incoming.insert("score".to_string(), 800.0); // lower partial handover must not clobber
        incoming.insert("kills_m1_garand".to_string(), 14.0);
        incoming.insert("kills_thompson".to_string(), 9.0);
        incoming.insert("kills_assist".to_string(), 5.0); // assists excluded
        let merged = rules::merge_career_snapshot(&existing, &incoming);
        assert_eq!(merged.get("score"), Some(&1200.0));
        assert_eq!(merged.get("kills"), Some(&23.0));
        assert!(rules::read_all_progression(""));
        assert!(!rules::read_all_progression("[unlocks]\nall_progression = 0\n"));
        assert!(rules::read_all_progression("[unlocks]\nall_progression = true\n"));
    }
}
