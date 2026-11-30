//! Console list service core (`XBM4` / `LS1`) and console list-page start routes (`XBM4B`).
//!
//! Implements the synchronous Xbox 360 APT list protocol (`setArray`, `setArrayCount`,
//! `setArrayIndex`, `setArraySelection`, `refreshArray`, `popupRequest`) and answers
//! synchronously with `activeArrayReady`, feeding `ExternValue::Array` rows built via
//! `MakeArray` (`0x00F7C610`).

#![allow(dead_code)]

use std::sync::Mutex;

use opfor_vfs::ModeId;

use crate::console_menu::ExternValue;

/// One row in a console list (`mapList`, `serverList`, `savedGames`, `lbList`, `awardProgressList`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapListRow {
    pub level_path: String,
    pub display_name: String,
    pub mode_key: String,
    pub max_players: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerListRow {
    pub server_name: String,
    pub level_path: String,
    pub mode_key: String,
    pub players: i32,
    pub max_players: i32,
    pub ping_ms: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedGameRow {
    pub slot_index: i32,
    pub level_path: String,
    pub mission_name: String,
    pub difficulty: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaderboardRow {
    pub rank: i32,
    pub name: String,
    pub clan_tag: String,
    pub score: i32,
    pub kills: i32,
    pub deaths: i32,
}

/// Default console map rows for each era (matching DICE's Xbox debug row fixtures).
#[must_use]
pub fn default_map_rows(mode: ModeId) -> Vec<MapListRow> {
    match mode {
        ModeId::Bf1943 => vec![
            MapListRow {
                level_path: "Levels/wake_island".into(),
                display_name: "Wake Island".into(),
                mode_key: "CONQUEST".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/guadalcanal".into(),
                display_name: "Guadalcanal".into(),
                mode_key: "CONQUEST".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/iwo_jima".into(),
                display_name: "Iwo Jima".into(),
                mode_key: "CONQUEST".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/coral_sea".into(),
                display_name: "Coral Sea".into(),
                mode_key: "AIRSUPERIORITY".into(),
                max_players: 24,
            },
        ],
        ModeId::Bfbc1 => vec![
            MapListRow {
                level_path: "Levels/mp_ignition_day1".into(),
                display_name: "Oasis".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/mp_harvest_day".into(),
                display_name: "Harvest Day".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/mp_over_and_out".into(),
                display_name: "Over and Out".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/mp_end_of_the_line".into(),
                display_name: "End of the Line".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
        ],
        _ => Vec::new(),
    }
}

/// Default BFBC1 campaign saved-game rows for `savedGames` / `continueSP` / `newSP`.
#[must_use]
pub fn default_saved_games(mode: ModeId) -> Vec<SavedGameRow> {
    if mode != ModeId::Bfbc1 {
        return Vec::new();
    }
    vec![
        SavedGameRow {
            slot_index: 0,
            level_path: "Levels/sp_01".into(),
            mission_name: "Welcome to Bad Company".into(),
            difficulty: "Normal".into(),
        },
        SavedGameRow {
            slot_index: 1,
            level_path: "Levels/sp_02".into(),
            mission_name: "Acta Non Verba".into(),
            difficulty: "Normal".into(),
        },
    ]
}

/// Per-era synchronous list service state (`XBM4`).
#[derive(Debug, Clone)]
pub struct ListServiceState {
    pub mode: ModeId,
    pub active_array: String,
    pub array_count: i32,
    pub array_index: i32,
    pub selected_index: i32,
    pub fl_page: i32,
    pub lb_page: i32,
    pub dogtag_page: i32,
    pub server_filter: String,
    pub active_award_id: String,
    pub maps: Vec<MapListRow>,
    pub servers: Vec<ServerListRow>,
    pub saved_games: Vec<SavedGameRow>,
}

impl ListServiceState {
    #[must_use]
    pub fn new(mode: ModeId) -> Self {
        let maps = default_map_rows(mode);
        let servers = maps
            .iter()
            .map(|m| ServerListRow {
                server_name: format!("Local - {}", m.display_name),
                level_path: m.level_path.clone(),
                mode_key: m.mode_key.clone(),
                players: 1,
                max_players: m.max_players,
                ping_ms: 0,
            })
            .collect();
        let saved_games = default_saved_games(mode);
        Self {
            mode,
            active_array: String::new(),
            array_count: 10,
            array_index: 0,
            selected_index: 0,
            fl_page: 0,
            lb_page: 0,
            dogtag_page: 0,
            server_filter: String::new(),
            active_award_id: String::new(),
            maps,
            servers,
            saved_games,
        }
    }

    /// Apply a list-protocol `FSCommand`. Returns `true` if `activeArrayReady` should be emitted.
    pub fn handle_command(&mut self, cmd: &str, args: &str) -> bool {
        match cmd {
            "setArray" => {
                self.active_array = args.trim().to_string();
                self.array_index = 0;
                self.selected_index = 0;
                true
            }
            "setArrayCount" => {
                self.array_count = args.trim().parse::<i32>().unwrap_or(10).max(0);
                false
            }
            "setArrayIndex" => {
                self.array_index = args.trim().parse::<i32>().unwrap_or(0).max(0);
                false
            }
            "setArraySelection" => {
                self.selected_index = args.trim().parse::<i32>().unwrap_or(0).max(0);
                true
            }
            "refreshArray" | "popupRequest" => true,
            "setFLListPageNr" => {
                self.fl_page = args.trim().parse::<i32>().unwrap_or(0).max(0);
                true
            }
            "setLBListPageNr" => {
                self.lb_page = args.trim().parse::<i32>().unwrap_or(0).max(0);
                true
            }
            "setDogTagListPage" => {
                self.dogtag_page = args.trim().parse::<i32>().unwrap_or(0).max(0);
                true
            }
            "setServerFilter" => {
                self.server_filter = args.trim().to_string();
                true
            }
            "setActiveAward" | "setActiveAwardInRound" => {
                self.active_award_id = args.trim().to_string();
                false
            }
            _ => false,
        }
    }

    /// Build all rows of `list_name` in DICE's console APT array shape.
    #[must_use]
    pub fn rows_for(
        &self,
        list_name: &str,
        player_name: &str,
        player_tag: &str,
    ) -> Vec<ExternValue> {
        match list_name {
            "mapList" | "multiplayerMaps" => self
                .maps
                .iter()
                .map(|m| {
                    ExternValue::Array(vec![
                        ExternValue::OwnedStr(m.level_path.clone()),
                        ExternValue::OwnedStr(m.display_name.clone()),
                        ExternValue::OwnedStr(m.mode_key.clone()),
                        ExternValue::Int(m.max_players),
                    ])
                })
                .collect(),
            "serverList" => self
                .servers
                .iter()
                .filter(|s| {
                    self.server_filter.is_empty()
                        || s.mode_key.eq_ignore_ascii_case(&self.server_filter)
                        || s.server_name
                            .to_ascii_lowercase()
                            .contains(&self.server_filter.to_ascii_lowercase())
                })
                .map(|s| {
                    ExternValue::Array(vec![
                        ExternValue::OwnedStr(s.server_name.clone()),
                        ExternValue::OwnedStr(s.level_path.clone()),
                        ExternValue::OwnedStr(s.mode_key.clone()),
                        ExternValue::Int(s.players),
                        ExternValue::Int(s.max_players),
                        ExternValue::Int(s.ping_ms),
                    ])
                })
                .collect(),
            "savedGames" => self
                .saved_games
                .iter()
                .map(|g| {
                    ExternValue::Array(vec![
                        ExternValue::Int(g.slot_index),
                        ExternValue::OwnedStr(g.level_path.clone()),
                        ExternValue::OwnedStr(g.mission_name.clone()),
                        ExternValue::OwnedStr(g.difficulty.clone()),
                    ])
                })
                .collect(),
            "lbList" | "friendsLeaderboardList" => vec![ExternValue::Array(vec![
                ExternValue::Int(1),
                ExternValue::OwnedStr(player_name.to_string()),
                ExternValue::OwnedStr(player_tag.to_string()),
                ExternValue::Int(0),
                ExternValue::Int(0),
                ExternValue::Int(0),
            ])],
            "awardProgressList" | "awardGrid" | "awardGridQuery" => Vec::new(),
            _ => Vec::new(),
        }
    }

    /// Return the `[array_index .. array_index + array_count]` slice of `active_array` (`getSlice`).
    #[must_use]
    pub fn slice(&self, player_name: &str, player_tag: &str) -> Vec<ExternValue> {
        let all = self.rows_for(&self.active_array, player_name, player_tag);
        let start = (self.array_index.max(0) as usize).min(all.len());
        let count = self.array_count.max(0) as usize;
        let end = start.saturating_add(count).min(all.len());
        all[start..end].to_vec()
    }

    /// Answer a list-service `extern.*` read.
    #[must_use]
    pub fn lookup_extern(
        &self,
        key: &str,
        player_name: &str,
        player_tag: &str,
    ) -> Option<ExternValue> {
        match key {
            "arrayCount" => {
                let len = self
                    .rows_for(&self.active_array, player_name, player_tag)
                    .len();
                Some(ExternValue::Int(len as i32))
            }
            "selectedArrayIndex" => Some(ExternValue::Int(self.selected_index)),
            "getSlice" => Some(ExternValue::Array(self.slice(player_name, player_tag))),
            "mapList"
            | "serverList"
            | "savedGames"
            | "lbList"
            | "friendsLeaderboardList"
            | "awardProgressList"
            | "awardGridQuery" => Some(ExternValue::Array(self.rows_for(
                key,
                player_name,
                player_tag,
            ))),
            "localUserInfo" | "lbLocalUserInfo" | "friendsLeaderboardEntry" => {
                Some(ExternValue::Array(vec![
                    ExternValue::Int(1),
                    ExternValue::OwnedStr(player_name.to_string()),
                    ExternValue::OwnedStr(player_tag.to_string()),
                    ExternValue::Int(0),
                ]))
            }
            "activeAward" | "activeAwardName" => {
                Some(ExternValue::OwnedStr(self.active_award_id.clone()))
            }
            _ => None,
        }
    }

    /// `XBM4B`: resolve a console list-page start command into a concrete local `Levels/...` path.
    #[must_use]
    pub fn resolve_start_route(&self, cmd: &str, args: &str) -> Option<String> {
        // Explicit `Levels/...` argument always wins
        if let Some(explicit) = crate::server_browser::rules::panel_host_level(args) {
            return Some(explicit.to_string());
        }
        match cmd {
            "startCoralSea" if self.mode == ModeId::Bf1943 => Some("Levels/coral_sea".to_string()),
            "joinSession" | "startServerListMatch" => {
                let idx = args
                    .trim()
                    .parse::<usize>()
                    .unwrap_or(self.selected_index.max(0) as usize);
                self.servers
                    .get(idx)
                    .or_else(|| self.servers.first())
                    .map(|s| s.level_path.clone())
            }
            "startQuickMatch" | "startFindServer" | "startFindPrivateServer" => {
                let idx = self.selected_index.max(0) as usize;
                if self.active_array == "serverList" {
                    self.servers
                        .get(idx)
                        .or_else(|| self.servers.first())
                        .map(|s| s.level_path.clone())
                } else {
                    self.maps
                        .get(idx)
                        .or_else(|| self.maps.first())
                        .map(|m| m.level_path.clone())
                }
            }
            "continueSP" | "newSP" | "startSingleplayer" if self.mode == ModeId::Bfbc1 => {
                let idx = if cmd == "newSP" {
                    0
                } else {
                    args.trim()
                        .parse::<usize>()
                        .unwrap_or(self.selected_index.max(0) as usize)
                };
                self.saved_games
                    .get(idx)
                    .or_else(|| self.saved_games.first())
                    .map(|g| g.level_path.clone())
            }
            _ => None,
        }
    }
}

struct GlobalLists {
    bf1943: Option<ListServiceState>,
    bfbc1: Option<ListServiceState>,
}

static LISTS: Mutex<GlobalLists> = Mutex::new(GlobalLists {
    bf1943: None,
    bfbc1: None,
});

fn with_era_mut<R>(mode: ModeId, f: impl FnOnce(&mut ListServiceState) -> R) -> Option<R> {
    if !matches!(mode, ModeId::Bf1943 | ModeId::Bfbc1) {
        return None;
    }
    let mut g = LISTS.lock().ok()?;
    let slot = match mode {
        ModeId::Bf1943 => &mut g.bf1943,
        ModeId::Bfbc1 => &mut g.bfbc1,
        _ => return None,
    };
    let st = slot.get_or_insert_with(|| ListServiceState::new(mode));
    Some(f(st))
}

/// Apply a list-protocol `FSCommand` for `mode`. Returns `true` if `activeArrayReady` should fire.
pub fn handle_list_command(mode: ModeId, cmd: &str, args: &str) -> bool {
    with_era_mut(mode, |st| st.handle_command(cmd, args)).unwrap_or(false)
}

/// Resolve an `XBM4B` list-page start route for `mode`.
#[must_use]
pub fn resolve_start_route(mode: ModeId, cmd: &str, args: &str) -> Option<String> {
    with_era_mut(mode, |st| st.resolve_start_route(cmd, args)).flatten()
}

/// Look up a list-service `extern.*` value for `mode`.
#[must_use]
pub fn lookup_list_extern(mode: ModeId, key: &str) -> Option<ExternValue> {
    let name = crate::profile::current_name();
    let tag = crate::profile::current_tag();
    with_era_mut(mode, |st| st.lookup_extern(key, &name, &tag)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xbm4_list_protocol_answers_synchronously_and_slices_rows() {
        let mut st = ListServiceState::new(ModeId::Bfbc1);
        assert!(st.handle_command("setArray", "mapList"));
        assert!(!st.handle_command("setArrayCount", "2"));
        assert!(!st.handle_command("setArrayIndex", "1"));
        assert!(st.handle_command("refreshArray", ""));

        assert_eq!(
            st.lookup_extern("arrayCount", "Player", "OPFO"),
            Some(ExternValue::Int(4))
        );
        let slice = st.slice("Player", "OPFO");
        assert_eq!(slice.len(), 2);
        // Row 1 of BFBC1 mapList is Harvest Day
        assert_eq!(
            slice[0],
            ExternValue::Array(vec![
                ExternValue::OwnedStr("Levels/mp_harvest_day".into()),
                ExternValue::OwnedStr("Harvest Day".into()),
                ExternValue::OwnedStr("GOLDRUSH".into()),
                ExternValue::Int(24),
            ])
        );

        // serverList populates local offline servers
        assert!(st.handle_command("setArray", "serverList"));
        assert_eq!(
            st.lookup_extern("arrayCount", "Player", "OPFO"),
            Some(ExternValue::Int(4))
        );

        // lbList / localUserInfo never undefined
        assert!(matches!(
            st.lookup_extern("lbList", "Tester", "TAG"),
            Some(ExternValue::Array(ref v)) if v.len() == 1
        ));
        assert!(matches!(
            st.lookup_extern("localUserInfo", "Tester", "TAG"),
            Some(ExternValue::Array(ref v)) if v.len() == 4
        ));
    }

    #[test]
    fn xbm4b_start_routes_resolve_selected_rows_for_both_eras() {
        // BF1943 mapList selection -> local match route
        let mut s43 = ListServiceState::new(ModeId::Bf1943);
        s43.handle_command("setArray", "mapList");
        s43.handle_command("setArraySelection", "2");
        assert_eq!(
            s43.resolve_start_route("startQuickMatch", "").as_deref(),
            Some("Levels/iwo_jima")
        );
        assert_eq!(
            s43.resolve_start_route("startCoralSea", "").as_deref(),
            Some("Levels/coral_sea")
        );
        assert_eq!(
            s43.resolve_start_route("startFindServer", "Levels/guadalcanal,0,CONQUEST")
                .as_deref(),
            Some("Levels/guadalcanal")
        );

        // BFBC1 serverList & campaign start routes
        let mut sbc1 = ListServiceState::new(ModeId::Bfbc1);
        sbc1.handle_command("setArray", "serverList");
        sbc1.handle_command("setArraySelection", "1");
        assert_eq!(
            sbc1.resolve_start_route("joinSession", "").as_deref(),
            Some("Levels/mp_harvest_day")
        );
        assert_eq!(
            sbc1.resolve_start_route("continueSP", "1").as_deref(),
            Some("Levels/sp_02")
        );
        assert_eq!(
            sbc1.resolve_start_route("newSP", "").as_deref(),
            Some("Levels/sp_01")
        );
    }
}
