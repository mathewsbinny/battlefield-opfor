//! Console Onslaught co-op stopwatch HUD & personal-best times (`user/onslaught_times.ini`).
//!
//! Ported from `project-opfor-bfbc2/src/dll/onslaught_hud.cpp`:
//! - Detects Onslaught matches via `UiManager -> 0x0092AB10 (+0x6C == "onslaught")`.
//! - Sends `coopRoundTime(HH:MM:SS:t, isRunning)` and `coopOldBestRoundTime(best)` on the UI tick.
//! - Stops the clock and persists personal best times when local stats commit at round end.

#![allow(dead_code, non_snake_case)]

use std::collections::BTreeMap;
use std::ffi::{CString, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
const MODE_OWNER_FN: usize = 0x0092_AB10;
const ACQUIRE_MENU_EVENT: usize = 0x0092_0360;
const EVENT_ADD_STRING: usize = 0x0058_8910;
const EVENT_ADD_VALUE: usize = 0x0058_8940;
const QUEUE_MENU_EVENT: usize = 0x0092_99B0;
const MAKE_BOOL: usize = 0x00F7_C600;

#[repr(C)]
struct EaString {
    begin: *const u8,
    end: *const u8,
}

#[derive(PartialEq, Eq)]
enum ClockState {
    Idle,
    Running,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnslaughtDifficulty {
    Easy = 0,
    Normal = 1,
    Hard = 2,
    Hardcore = 3,
}

impl OnslaughtDifficulty {
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "0" | "easy" => Some(Self::Easy),
            "1" | "normal" => Some(Self::Normal),
            "2" | "hard" => Some(Self::Hard),
            "3" | "hardcore" => Some(Self::Hardcore),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnslaughtMapEntry {
    pub level: String,
    pub display_name: String,
}

struct OnslaughtState {
    file: PathBuf,
    level: String,
    selected_level: String,
    difficulty: OnslaughtDifficulty,
    maps: Vec<OnslaughtMapEntry>,
    best_times: BTreeMap<String, f64>,
    state: ClockState,
    started_at: Option<Instant>,
    last_send: Option<Instant>,
}

static STATE: Mutex<Option<OnslaughtState>> = Mutex::new(None);

/// Parse `[section]` `name=` and `Onslaught=Levels/ONS_MP_*` entries from `maps.ini` text.
#[must_use]
pub fn parse_onslaught_maps_ini(ini_text: &str) -> Vec<OnslaughtMapEntry> {
    let mut out = Vec::new();
    let mut cur_name = String::new();
    let mut cur_ons: Option<String> = None;
    let flush = |out: &mut Vec<OnslaughtMapEntry>, name: &mut String, ons: &mut Option<String>| {
        if let Some(level) = ons.take() {
            let display_name = if name.is_empty() {
                level.clone()
            } else {
                name.clone()
            };
            out.push(OnslaughtMapEntry {
                level,
                display_name,
            });
        }
        name.clear();
    };
    for raw in ini_text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            flush(&mut out, &mut cur_name, &mut cur_ons);
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            if key == "name" {
                cur_name = val;
            } else if key == "onslaught" && !val.is_empty() {
                cur_ons = Some(val);
            }
        }
    }
    flush(&mut out, &mut cur_name, &mut cur_ons);
    out
}

/// Filter parsed Onslaught maps to those whose `level-00.fbrb` is installed under `modules/onslaught`
/// or `engine/Package`.
fn discover_installed_onslaught_maps(opfor_root: &Path) -> Vec<OnslaughtMapEntry> {
    let maps_ini = opfor_root.join("config").join("maps.ini");
    let Ok(txt) = fs::read_to_string(&maps_ini) else {
        return Vec::new();
    };
    parse_onslaught_maps_ini(&txt)
        .into_iter()
        .filter(|m| {
            let folder = m
                .level
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or(&m.level)
                .to_ascii_lowercase();
            opfor_root
                .join("modules")
                .join("onslaught")
                .join("levels")
                .join(&folder)
                .join("level-00.fbrb")
                .is_file()
                || opfor_root
                    .join("engine")
                    .join("Package")
                    .join("levels")
                    .join(&folder)
                    .join("level-00.fbrb")
                    .is_file()
        })
        .collect()
}

pub fn init(opfor_root: &Path) {
    let file = opfor_root.join("user").join("onslaught_times.ini");
    let mut best_times = BTreeMap::new();
    if let Ok(txt) = fs::read_to_string(&file) {
        for raw in txt.lines() {
            if let Some((k, v)) = raw.trim().split_once('=') {
                if let Ok(secs) = v.trim().parse::<f64>() {
                    best_times.insert(k.trim().to_string(), secs);
                }
            }
        }
    }
    let maps = discover_installed_onslaught_maps(opfor_root);
    let selected_level = maps.first().map(|m| m.level.clone()).unwrap_or_default();
    crate::log_line(&format!(
        "onslaught (ONS-M1): {} installed map(s), {} personal best(s) loaded",
        maps.len(),
        best_times.len()
    ));
    if let Ok(mut g) = STATE.lock() {
        *g = Some(OnslaughtState {
            file,
            level: String::new(),
            selected_level,
            difficulty: OnslaughtDifficulty::Normal,
            maps,
            best_times,
            state: ClockState::Idle,
            started_at: None,
            last_send: None,
        });
    }
}

/// Format the host-fed Onslaught page catalog (`level|display_name|best_time;...`).
#[must_use]
pub fn format_page_maps(maps: &[OnslaughtMapEntry], best_times: &BTreeMap<String, f64>) -> String {
    maps.iter()
        .map(|m| {
            let best = best_times
                .get(&m.level)
                .copied()
                .map_or_else(|| "--:--:--:-".to_string(), format_time);
            format!("{}|{}|{best}", m.level, m.display_name)
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Extract `(level, optional_difficulty)` from `opforOnslaughtStart` or `startPeerHostedGame` args.
#[must_use]
pub fn parse_start_args(args: &str) -> Option<(String, Option<OnslaughtDifficulty>)> {
    let mut parts = args.split(',').map(str::trim).filter(|s| !s.is_empty());
    let first = parts.next()?;
    let level = if first.to_ascii_lowercase().starts_with("levels/") {
        first.to_string()
    } else if first.to_ascii_lowercase().starts_with("ons_mp_") {
        format!("Levels/{first}")
    } else {
        return None;
    };
    let diff = parts.next().and_then(OnslaughtDifficulty::parse);
    Some((level, diff))
}

/// `ONS-M1`: host-fed Onslaught page externs (`opforOnslaughtCount`, `opforOnslaughtMaps`,
/// `opforOnslaughtBestTime`, `opforOnslaughtDifficulty`).
#[cfg(target_arch = "x86")]
pub unsafe fn handle_extern(name: &str) -> Option<u32> {
    use crate::console_menu::{ExternValue, extern_to_apt};
    let g = STATE.lock().ok()?;
    let st = g.as_ref()?;
    let val = match name {
        "opforOnslaughtCount" => ExternValue::Int(st.maps.len() as i32),
        "opforOnslaughtMaps" => {
            ExternValue::OwnedStr(format_page_maps(&st.maps, &st.best_times))
        }
        "opforOnslaughtBestTime" => {
            let best = st
                .best_times
                .get(&st.selected_level)
                .copied()
                .map_or_else(|| "--:--:--:-".to_string(), format_time);
            ExternValue::OwnedStr(best)
        }
        "opforOnslaughtDifficulty" => ExternValue::Int(st.difficulty as i32),
        _ => return None,
    };
    Some(unsafe { extern_to_apt(&val) })
}

/// `ONS-M1`: host-fed Onslaught page FSCommands (`opforOnslaughtSelect`, `opforOnslaughtSetDifficulty`,
/// `opforOnslaughtStart`, and forward-compatible `startPeerHostedGame`).
#[cfg(target_arch = "x86")]
pub unsafe fn handle_command(cname: &str, cargs: &str) -> bool {
    match cname {
        "opforOnslaughtSelect" => {
            if let Ok(mut g) = STATE.lock()
                && let Some(st) = g.as_mut()
                && !cargs.trim().is_empty()
            {
                st.selected_level = cargs.trim().to_string();
            }
            true
        }
        "opforOnslaughtSetDifficulty" => {
            if let Some(d) = OnslaughtDifficulty::parse(cargs)
                && let Ok(mut g) = STATE.lock()
                && let Some(st) = g.as_mut()
            {
                st.difficulty = d;
            }
            true
        }
        "opforOnslaughtStart" | "startPeerHostedGame" => {
            let parsed = parse_start_args(cargs);
            let target = if let Some((lvl, diff)) = parsed {
                if let Some(d) = diff
                    && let Ok(mut g) = STATE.lock()
                    && let Some(st) = g.as_mut()
                {
                    st.difficulty = d;
                }
                Some(lvl)
            } else {
                STATE
                    .lock()
                    .ok()
                    .and_then(|g| g.as_ref().map(|s| s.selected_level.clone()))
                    .filter(|s| !s.is_empty())
            };
            if let Some(lvl) = target {
                let ui = unsafe { *(UI_MANAGER_GLOBAL as *const *mut c_void) };
                crate::log_line(&format!(
                    "onslaught (ONS-M1): {cname}('{cargs}') -> queue_host_local('{lvl}')"
                ));
                unsafe { crate::server_browser::queue_host_local(ui, &lvl) };
            }
            true
        }
        _ => false,
    }
}

pub fn on_level_started(level: &str) {
    if let Ok(mut g) = STATE.lock() {
        if let Some(st) = g.as_mut() {
            st.level = level.to_string();
            st.state = ClockState::Idle;
            st.started_at = None;
            st.last_send = None;
        }
    }
}

fn format_time(secs: f64) -> String {
    let total_tenths = (secs.max(0.0) * 10.0) as u64;
    let tenths = total_tenths % 10;
    let total_secs = total_tenths / 10;
    let s = total_secs % 60;
    let m = (total_secs / 60) % 60;
    let h = total_secs / 3600;
    format!("{h:02}:{m:02}:{s:02}:{tenths}")
}

#[cfg(target_arch = "x86")]
unsafe fn in_onslaught(ui: *mut c_void) -> bool {
    if ui.is_null() {
        return false;
    }
    type ModeOwnerFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *const u8;
    let f: ModeOwnerFn = unsafe { std::mem::transmute(MODE_OWNER_FN) };
    let owner = unsafe { f(ui, std::ptr::null_mut()) };
    if owner.is_null() {
        return false;
    }
    let s = unsafe { &*(owner.add(0x6C) as *const EaString) };
    if s.begin.is_null() || s.end <= s.begin {
        return false;
    }
    let len = s.end as usize - s.begin as usize;
    len == 9 && unsafe { std::slice::from_raw_parts(s.begin, 9) == b"onslaught" }
}

#[cfg(target_arch = "x86")]
unsafe fn send_hud_event(ui: *mut c_void, name: &str, text: &str, running: Option<bool>) {
    if ui.is_null() {
        return;
    }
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

    let Ok(cn) = CString::new(name) else { return };
    let Ok(ct) = CString::new(text) else { return };
    let ev = unsafe { acquire(ui, std::ptr::null_mut()) };
    if ev.is_null() {
        return;
    }
    unsafe {
        add_str(ev, std::ptr::null_mut(), cn.as_ptr().cast());
        add_str(ev, std::ptr::null_mut(), ct.as_ptr().cast());
        if let Some(r) = running {
            add_val(ev, std::ptr::null_mut(), make_bool(i32::from(r)));
        }
        queue(ui, std::ptr::null_mut(), ev);
    }
}

pub fn on_round_ended() {
    let mut finish_msg: Option<String> = None;
    if let Ok(mut g) = STATE.lock() {
        if let Some(st) = g.as_mut() {
            if st.state == ClockState::Running {
                if let Some(start) = st.started_at {
                    let elapsed = start.elapsed().as_secs_f64();
                    st.state = ClockState::Finished;
                    let fmt = format_time(elapsed);
                    finish_msg = Some(fmt.clone());
                    if !st.level.is_empty() {
                        let prev = st.best_times.get(&st.level).copied();
                        if prev.is_none_or(|b| elapsed < b) {
                            st.best_times.insert(st.level.clone(), elapsed);
                            let mut out = String::from("[best]\n");
                            for (k, v) in &st.best_times {
                                out.push_str(&format!("{k}={v:.2}\n"));
                            }
                            if let Some(p) = st.file.parent() {
                                let _ = fs::create_dir_all(p);
                            }
                            let _ = fs::write(&st.file, out);
                        }
                    }
                    crate::log_line(&format!("onslaught: round finished in {fmt}"));
                }
            }
        }
    }
    #[cfg(target_arch = "x86")]
    if let Some(fmt) = finish_msg {
        let ui = unsafe { *(UI_MANAGER_GLOBAL as *const *mut c_void) };
        unsafe { send_hud_event(ui, "coopRoundTime", &fmt, Some(false)) };
    }
}

#[cfg(target_arch = "x86")]
pub unsafe fn on_ui_frame(ui: *mut c_void) {
    if !unsafe { in_onslaught(ui) } {
        return;
    }
    let mut send_best: Option<String> = None;
    let mut send_time: Option<String> = None;
    if let Ok(mut g) = STATE.lock() {
        if let Some(st) = g.as_mut() {
            match st.state {
                ClockState::Idle => {
                    st.state = ClockState::Running;
                    st.started_at = Some(Instant::now());
                    st.last_send = Some(Instant::now());
                    if let Some(&best) = st.best_times.get(&st.level) {
                        send_best = Some(format_time(best));
                    }
                    send_time = Some(format_time(0.0));
                }
                ClockState::Running => {
                    if st
                        .last_send
                        .is_none_or(|ls| ls.elapsed() >= Duration::from_secs(1))
                    {
                        st.last_send = Some(Instant::now());
                        if let Some(start) = st.started_at {
                            send_time = Some(format_time(start.elapsed().as_secs_f64()));
                        }
                    }
                }
                ClockState::Finished => {}
            }
        }
    }
    if let Some(b) = send_best {
        unsafe { send_hud_event(ui, "coopOldBestRoundTime", &b, None) };
    }
    if let Some(t) = send_time {
        unsafe { send_hud_event(ui, "coopRoundTime", &t, Some(true)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ons_m1_parses_maps_ini_and_formats_host_fed_page_rows() {
        let sample = "\
[MP_002]
name=Valparaiso
Rush=Levels/MP_002
Onslaught=Levels/ONS_MP_002

[MP_005]
name=Atacama Desert
Onslaught=Levels/ONS_MP_005
";
        let maps = parse_onslaught_maps_ini(sample);
        assert_eq!(maps.len(), 2);
        assert_eq!(maps[0].level, "Levels/ONS_MP_002");
        assert_eq!(maps[0].display_name, "Valparaiso");
        let mut best = BTreeMap::new();
        best.insert("Levels/ONS_MP_002".to_string(), 494.2);
        let csv = format_page_maps(&maps, &best);
        assert_eq!(
            csv,
            "Levels/ONS_MP_002|Valparaiso|00:08:14:2;Levels/ONS_MP_005|Atacama Desert|--:--:--:-"
        );
    }

    #[test]
    fn ons_m1_parses_start_and_difficulty_arguments() {
        assert_eq!(
            parse_start_args("Levels/ONS_MP_008,hard"),
            Some((
                "Levels/ONS_MP_008".to_string(),
                Some(OnslaughtDifficulty::Hard)
            ))
        );
        assert_eq!(
            parse_start_args("ONS_MP_004,3"),
            Some((
                "Levels/ONS_MP_004".to_string(),
                Some(OnslaughtDifficulty::Hardcore)
            ))
        );
        assert_eq!(parse_start_args("invalid"), None);
    }
}
