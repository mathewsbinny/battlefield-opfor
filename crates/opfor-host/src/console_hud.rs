//! Console HUD data model (`XBM8`): console-pull rows fed by PC Frostbite's pushed events,
//! plus the HUD setter single-value `minimapSize` guard (`0x0142B7C8` / `0x00758590`, case `0x61`).
//!
//! Serves both BF1943 (`hud_root_cq`) and BFBC1 (`hud_root` / `igm_mp` / `igm_sp`) through
//! `HUD_GETTER_ADDR` (`0x00777B30`) and `EVENT_DRAIN_ADDR` (`0x00918E50`).

#![allow(dead_code)]

use std::collections::VecDeque;
use std::sync::Mutex;

use opfor_vfs::ModeId;

use crate::console_menu::ExternValue;

/// Verified HUD extern setter vtable slot (`frostbite.bin` 795745) holding `HUD_SETTER_FN`.
pub const HUD_SETTER_VTABLE_SLOT: usize = 0x0142_B7C8;
/// Verified HUD extern setter function (`sub esp, 0x28; mov eax, [esp+0x2C]`).
pub const HUD_SETTER_FN: usize = 0x0075_8590;
pub const HUD_SETTER_PROLOGUE: [u8; 7] = [0x83, 0xEC, 0x28, 0x8B, 0x44, 0x24, 0x2C];

/// Maximum kill-feed / score-event rows retained for console HUD pulls.
pub const MAX_DEATH_MESSAGES: usize = 6;
pub const MAX_SCORE_EVENTS: usize = 6;

/// One kill-feed row matching `hud_root` / `hud_root_cq` `deathMessage` schema:
/// `[killer, weapon, victim, is_headshot, is_local]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeathMessageRow {
    pub killer: String,
    pub weapon: String,
    pub victim: String,
    pub headshot: bool,
    pub local: bool,
}

/// One score-event row matching `getHudScoreEvents` schema: `[label, points]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreEventRow {
    pub label: String,
    pub points: i32,
}

/// One scoreboard row matching `top5Scores` / `topSquadScores` / `localScores` / `mySquadScores`:
/// `[name, clan_tag, score, kills, deaths, team]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudScoreRow {
    pub name: String,
    pub clan_tag: String,
    pub score: i32,
    pub kills: i32,
    pub deaths: i32,
    pub team: i32,
}

/// Guard for HUD setter case `0x61` (`minimapSize`): console movies may pass a single scalar
/// (`"0"`, `"1"`, `"2"`, `"128"`) instead of a pair `"w,h"`. Normalizes into safe `(size, size)`.
#[must_use]
pub fn guard_minimap_size(raw: &str) -> (i32, i32) {
    let mut parts = raw.split(',').filter_map(|s| s.trim().parse::<i32>().ok());
    let first = parts.next().unwrap_or(128).clamp(32, 512);
    let second = parts.next().unwrap_or(first).clamp(32, 512);
    (first, second)
}

/// Per-era console HUD pull state (`XBM8`).
#[derive(Debug, Clone)]
pub struct HudDataModel {
    pub mode: ModeId,
    pub death_messages: VecDeque<DeathMessageRow>,
    pub score_events: VecDeque<ScoreEventRow>,
    pub top_scores: Vec<HudScoreRow>,
    pub squad_scores: Vec<HudScoreRow>,
    pub damage_levels: [i32; 4],
    pub veh_wpns: Vec<String>,
    pub rpl_wpns: Vec<String>,
    pub action_state: i32,
    pub autoinject_ready: bool,
    pub ammo_crate_active: bool,
    pub gold_crates_remaining: i32,
    pub lms_show: bool,
    pub t90_active: bool,
    pub mission_text: String,
    pub mission_found: bool,
    pub last_award: String,
    pub rankup_popup: String,
    pub hit_alpha: i32,
    pub inf_ammo: bool,
    pub vdd_state: i32,
    pub minimap_size: (i32, i32),
}

impl HudDataModel {
    #[must_use]
    pub fn new(mode: ModeId) -> Self {
        Self {
            mode,
            death_messages: VecDeque::new(),
            score_events: VecDeque::new(),
            top_scores: Vec::new(),
            squad_scores: Vec::new(),
            damage_levels: [0; 4],
            veh_wpns: Vec::new(),
            rpl_wpns: Vec::new(),
            action_state: 0,
            autoinject_ready: mode == ModeId::Bfbc1,
            ammo_crate_active: false,
            gold_crates_remaining: if mode == ModeId::Bfbc1 { 2 } else { 0 },
            lms_show: false,
            t90_active: false,
            mission_text: String::new(),
            mission_found: false,
            last_award: String::new(),
            rankup_popup: "none".to_string(),
            hit_alpha: 0,
            inf_ammo: false,
            vdd_state: 0,
            minimap_size: (128, 128),
        }
    }

    pub fn push_death(&mut self, row: DeathMessageRow) {
        if self.death_messages.len() >= MAX_DEATH_MESSAGES {
            self.death_messages.pop_front();
        }
        self.death_messages.push_back(row);
    }

    pub fn clear_death_messages(&mut self, local_only: bool) {
        if local_only {
            self.death_messages.retain(|r| !r.local);
        } else {
            self.death_messages.clear();
        }
    }

    pub fn push_score_event(&mut self, label: String, points: i32) {
        if self.score_events.len() >= MAX_SCORE_EVENTS {
            self.score_events.pop_front();
        }
        self.score_events.push_back(ScoreEventRow { label, points });
    }

    /// Translate a PC Frostbite pushed HUD event into console-pull state updates.
    /// Returns any console-expected event name to emit downstream.
    pub fn translate_pushed_event(
        &mut self,
        event_name: &str,
        args: &[&str],
    ) -> Option<&'static str> {
        match event_name {
            "deathServer" | "deathLocal" => {
                let killer = args.first().copied().unwrap_or("").to_string();
                let weapon = args.get(1).copied().unwrap_or("").to_string();
                let victim = args.get(2).copied().unwrap_or("").to_string();
                let headshot = args.get(3).is_some_and(|s| *s == "1" || *s == "true");
                self.push_death(DeathMessageRow {
                    killer,
                    weapon,
                    victim,
                    headshot,
                    local: event_name == "deathLocal",
                });
                Some("deathMessage")
            }
            "scoreEvent" => {
                let label = args.first().copied().unwrap_or("Score").to_string();
                let pts = args.get(1).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                self.push_score_event(label, pts);
                Some("hudScoreEvent")
            }
            "uAward" => {
                self.last_award = args.first().copied().unwrap_or("").to_string();
                Some("uAward")
            }
            "rankUp" => {
                self.rankup_popup = args.first().copied().unwrap_or("none").to_string();
                Some("popupRankup")
            }
            "uMisUpdate" => {
                self.mission_text = args.first().copied().unwrap_or("").to_string();
                Some("uMisUpdate")
            }
            "uMisFind" => {
                self.mission_found = true;
                Some("uMisFind")
            }
            "hitMarker" => {
                self.hit_alpha = 100;
                None
            }
            _ => None,
        }
    }

    /// Answer a console HUD `extern.*` pull (`HUD_GETTER_ADDR` `0x00777B30`).
    #[must_use]
    pub fn lookup_hud_extern(
        &self,
        key: &str,
        player_name: &str,
        player_tag: &str,
    ) -> Option<ExternValue> {
        if !matches!(self.mode, ModeId::Bf1943 | ModeId::Bfbc1) {
            return None;
        }
        match key {
            "deathMessage" => {
                let rows = self
                    .death_messages
                    .iter()
                    .map(|r| {
                        ExternValue::Array(vec![
                            ExternValue::OwnedStr(r.killer.clone()),
                            ExternValue::OwnedStr(r.weapon.clone()),
                            ExternValue::OwnedStr(r.victim.clone()),
                            ExternValue::Int(i32::from(r.headshot)),
                            ExternValue::Int(i32::from(r.local)),
                        ])
                    })
                    .collect();
                Some(ExternValue::Array(rows))
            }
            "getHudScoreEvents" => {
                let rows = self
                    .score_events
                    .iter()
                    .map(|e| {
                        ExternValue::Array(vec![
                            ExternValue::OwnedStr(e.label.clone()),
                            ExternValue::Int(e.points),
                        ])
                    })
                    .collect();
                Some(ExternValue::Array(rows))
            }
            "top5Scores" | "localScores" => {
                let rows = if self.top_scores.is_empty() {
                    vec![ExternValue::Array(vec![
                        ExternValue::OwnedStr(player_name.to_string()),
                        ExternValue::OwnedStr(player_tag.to_string()),
                        ExternValue::Int(0),
                        ExternValue::Int(0),
                        ExternValue::Int(0),
                        ExternValue::Int(1),
                    ])]
                } else {
                    self.top_scores
                        .iter()
                        .take(5)
                        .map(|r| {
                            ExternValue::Array(vec![
                                ExternValue::OwnedStr(r.name.clone()),
                                ExternValue::OwnedStr(r.clan_tag.clone()),
                                ExternValue::Int(r.score),
                                ExternValue::Int(r.kills),
                                ExternValue::Int(r.deaths),
                                ExternValue::Int(r.team),
                            ])
                        })
                        .collect()
                };
                Some(ExternValue::Array(rows))
            }
            "topSquadScores" | "mySquadScores" => {
                let rows = self
                    .squad_scores
                    .iter()
                    .take(4)
                    .map(|r| {
                        ExternValue::Array(vec![
                            ExternValue::OwnedStr(r.name.clone()),
                            ExternValue::OwnedStr(r.clan_tag.clone()),
                            ExternValue::Int(r.score),
                            ExternValue::Int(r.kills),
                            ExternValue::Int(r.deaths),
                            ExternValue::Int(r.team),
                        ])
                    })
                    .collect();
                Some(ExternValue::Array(rows))
            }
            "damageLevels" => Some(ExternValue::Array(
                self.damage_levels
                    .iter()
                    .map(|&v| ExternValue::Int(v))
                    .collect(),
            )),
            "vehWpns" => Some(ExternValue::Array(
                self.veh_wpns
                    .iter()
                    .map(|w| ExternValue::OwnedStr(w.clone()))
                    .collect(),
            )),
            "rplWpns" => Some(ExternValue::Array(
                self.rpl_wpns
                    .iter()
                    .map(|w| ExternValue::OwnedStr(w.clone()))
                    .collect(),
            )),
            "actionState" => Some(ExternValue::Int(self.action_state)),
            "autoinject" => Some(ExternValue::Int(i32::from(self.autoinject_ready))),
            "ammoCrate" => Some(ExternValue::Int(i32::from(self.ammo_crate_active))),
            "getGold" => Some(ExternValue::Int(self.gold_crates_remaining)),
            "lmsShow" => Some(ExternValue::Int(i32::from(self.lms_show))),
            "t90" => Some(ExternValue::Int(i32::from(self.t90_active))),
            "uMisUpdate" => Some(ExternValue::OwnedStr(self.mission_text.clone())),
            "uMisFind" => Some(ExternValue::Int(i32::from(self.mission_found))),
            "uAward" => Some(ExternValue::OwnedStr(self.last_award.clone())),
            "popupRankup" => Some(ExternValue::OwnedStr(self.rankup_popup.clone())),
            "hitA" => Some(ExternValue::Int(self.hit_alpha)),
            "infAmmo" => Some(ExternValue::Int(i32::from(self.inf_ammo))),
            "vdd" => Some(ExternValue::Int(self.vdd_state)),
            "multiplayerMaps" => crate::console_lists::lookup_list_extern(self.mode, "mapList"),
            _ => None,
        }
    }
}

struct GlobalHud {
    bf1943: Option<HudDataModel>,
    bfbc1: Option<HudDataModel>,
}

static HUD_MODEL: Mutex<GlobalHud> = Mutex::new(GlobalHud {
    bf1943: None,
    bfbc1: None,
});

fn with_hud_mut<R>(mode: ModeId, f: impl FnOnce(&mut HudDataModel) -> R) -> Option<R> {
    if !matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1) {
        return None;
    }
    let mut g = HUD_MODEL.lock().ok()?;
    let slot = match mode {
        ModeId::Bf1943 => &mut g.bf1943,
        ModeId::Bfbc1 => &mut g.bfbc1,
        _ => return None,
    };
    let m = slot.get_or_insert_with(|| HudDataModel::new(mode));
    Some(f(m))
}

/// Clear HUD kill-feed messages (`clearDeathMessages` / `clearLocalDeathMessages`).
pub fn clear_death_messages(mode: ModeId, local_only: bool) {
    let _ = with_hud_mut(mode, |m| m.clear_death_messages(local_only));
}

/// Record a pushed PC HUD event into the console pull model.
pub fn on_pushed_event(mode: ModeId, event_name: &str, args: &[&str]) -> Option<&'static str> {
    with_hud_mut(mode, |m| m.translate_pushed_event(event_name, args)).flatten()
}

/// Look up a console HUD `extern.*` value for `HUD_GETTER_ADDR` (`0x00777B30`).
#[must_use]
pub fn lookup_hud_extern(mode: ModeId, key: &str) -> Option<ExternValue> {
    let name = crate::profile::current_name();
    let tag = crate::profile::current_tag();
    with_hud_mut(mode, |m| m.lookup_hud_extern(key, &name, &tag)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xbm8_kill_feed_and_score_events_match_console_row_schemas() {
        let mut hud = HudDataModel::new(ModeId::Bf1943);
        assert_eq!(
            hud.translate_pushed_event("deathServer", &["Alice", "M1Garand", "Bob", "1"]),
            Some("deathMessage")
        );
        assert_eq!(
            hud.translate_pushed_event("deathLocal", &["Player", "Thompson", "Charlie", "0"]),
            Some("deathMessage")
        );
        assert_eq!(
            hud.lookup_hud_extern("deathMessage", "Player", "OPFO"),
            Some(ExternValue::Array(vec![
                ExternValue::Array(vec![
                    ExternValue::OwnedStr("Alice".into()),
                    ExternValue::OwnedStr("M1Garand".into()),
                    ExternValue::OwnedStr("Bob".into()),
                    ExternValue::Int(1),
                    ExternValue::Int(0),
                ]),
                ExternValue::Array(vec![
                    ExternValue::OwnedStr("Player".into()),
                    ExternValue::OwnedStr("Thompson".into()),
                    ExternValue::OwnedStr("Charlie".into()),
                    ExternValue::Int(0),
                    ExternValue::Int(1),
                ]),
            ]))
        );

        // clearLocalDeathMessages removes only local rows
        hud.clear_death_messages(true);
        assert_eq!(hud.death_messages.len(), 1);
        assert_eq!(hud.death_messages[0].killer, "Alice");

        // clearDeathMessages clears all
        hud.clear_death_messages(false);
        assert!(hud.death_messages.is_empty());

        // Score events & rank-up popup
        assert_eq!(
            hud.translate_pushed_event("scoreEvent", &["Flag Capture", "100"]),
            Some("hudScoreEvent")
        );
        assert_eq!(
            hud.lookup_hud_extern("getHudScoreEvents", "Player", "OPFO"),
            Some(ExternValue::Array(vec![ExternValue::Array(vec![
                ExternValue::OwnedStr("Flag Capture".into()),
                ExternValue::Int(100),
            ])]))
        );
        assert_eq!(
            hud.translate_pushed_event("rankUp", &["Sergeant"]),
            Some("popupRankup")
        );
        assert_eq!(
            hud.lookup_hud_extern("popupRankup", "Player", "OPFO"),
            Some(ExternValue::OwnedStr("Sergeant".into()))
        );
    }

    #[test]
    fn xbm8_all_hud_externs_return_expected_shapes() {
        let hud = HudDataModel::new(ModeId::Bfbc1);
        for key in [
            "top5Scores",
            "topSquadScores",
            "localScores",
            "mySquadScores",
            "damageLevels",
            "vehWpns",
            "rplWpns",
            "multiplayerMaps",
        ] {
            assert!(
                matches!(
                    hud.lookup_hud_extern(key, "Player", "OPFO"),
                    Some(ExternValue::Array(_))
                ),
                "expected Array for HUD extern '{key}'"
            );
        }
        assert_eq!(
            hud.lookup_hud_extern("autoinject", "Player", "OPFO"),
            Some(ExternValue::Int(1))
        );
        assert_eq!(
            hud.lookup_hud_extern("getGold", "Player", "OPFO"),
            Some(ExternValue::Int(2))
        );
        for scalar in [
            "actionState",
            "ammoCrate",
            "lmsShow",
            "hitA",
            "infAmmo",
            "vdd",
        ] {
            assert!(
                matches!(
                    hud.lookup_hud_extern(scalar, "Player", "OPFO"),
                    Some(ExternValue::Int(_))
                ),
                "expected Int for HUD extern '{scalar}'"
            );
        }
    }

    #[test]
    fn xbm8_minimap_size_guard_handles_single_value_and_pair() {
        assert_eq!(guard_minimap_size("160"), (160, 160));
        assert_eq!(guard_minimap_size("200,150"), (200, 150));
        assert_eq!(guard_minimap_size("0"), (32, 32));
        assert_eq!(guard_minimap_size(""), (128, 128));
    }
}
