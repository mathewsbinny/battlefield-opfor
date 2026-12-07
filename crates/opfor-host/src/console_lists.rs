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

/// BFBC1 dog-tag page size (`LS7`: 19 rows per page in `dogTagList`).
pub const DOGTAG_PAGE_SIZE: usize = 19;

/// One collected BFBC1 dog tag from the knife-kill log (`LS7`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DogTagRow {
    pub victim_name: String,
    pub victim_rank: i32,
    pub count: i32,
    pub last_collected_epoch: u64,
}

/// Parse a TSV knife-kill dog-tag log (`victim_name\tvictim_rank\tcount\tepoch`).
#[must_use]
pub fn parse_dogtag_tsv(tsv: &str) -> Vec<DogTagRow> {
    let mut out = Vec::new();
    for line in tsv.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = l.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }
        out.push(DogTagRow {
            victim_name: cols[0].to_string(),
            victim_rank: cols[1].parse().unwrap_or(1),
            count: cols[2].parse().unwrap_or(1).max(1),
            last_collected_epoch: cols.get(3).and_then(|s| s.parse().ok()).unwrap_or(0),
        });
    }
    out
}

/// Serialize BFBC1 dog tags to TSV for persistence.
#[must_use]
pub fn serialize_dogtag_tsv(tags: &[DogTagRow]) -> String {
    let mut out = String::new();
    for t in tags {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            t.victim_name, t.victim_rank, t.count, t.last_collected_epoch
        ));
    }
    out
}

/// Default console map rows for each era (matching DICE's Xbox debug row fixtures).
#[must_use]
pub fn default_map_rows(mode: ModeId) -> Vec<MapListRow> {
    match mode {
        ModeId::Bf1943 => vec![
            MapListRow {
                level_path: "Levels/WAKE_ISLAND_S".into(),
                display_name: "Wake Island".into(),
                mode_key: "CONQUEST".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/GUADAL_CANAL".into(),
                display_name: "Guadalcanal".into(),
                mode_key: "CONQUEST".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/IWO_JIMA_S".into(),
                display_name: "Iwo Jima".into(),
                mode_key: "CONQUEST".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/CORAL_SEA".into(),
                display_name: "Coral Sea".into(),
                mode_key: "AIRSUPERIORITY".into(),
                max_players: 24,
            },
        ],
        ModeId::Bfbc1 => vec![
            MapListRow {
                level_path: "Levels/MP_Beachhead_Day1".into(),
                display_name: "Oasis".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/MP_Harbour_Day2".into(),
                display_name: "Harvest Day".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/MP_Monastery_Day2".into(),
                display_name: "Over and Out".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
            MapListRow {
                level_path: "Levels/MP_Beachhead_Day2".into(),
                display_name: "End of the Line".into(),
                mode_key: "GOLDRUSH".into(),
                max_players: 24,
            },
        ],
        _ => Vec::new(),
    }
}

/// The console map rows of an era's `maps.ini` entries (`server_browser::era_matches`): every multiplayer entry in
/// file order, campaign entries left out. The mode key is the console fixtures' (`GOLDRUSH`, `AIRSUPERIORITY`),
/// else the server browser's; the map name loses its `BFBC1: ` launcher prefix; 24 players, as the fixtures.
#[must_use]
pub fn map_rows_from_matches(matches: &[crate::server_browser::OfflineMatch]) -> Vec<MapListRow> {
    matches
        .iter()
        .filter(|m| !crate::server_browser::is_campaign(m))
        .map(|m| MapListRow {
            level_path: m.level_path.clone(),
            display_name: m
                .map_name
                .split_once(": ")
                .map_or(m.map_name.as_str(), |(_, n)| n)
                .to_string(),
            mode_key: match m.mode_name.to_ascii_lowercase().as_str() {
                "gold rush" => "GOLDRUSH".to_string(),
                "air superiority" => "AIRSUPERIORITY".to_string(),
                _ => m.mode_key.clone(),
            },
            max_players: 24,
        })
        .collect()
}

/// Default BFBC1 campaign saved-game rows for `savedGames` / `continueSP` / `newSP` (`LS3`).
#[must_use]
pub fn default_saved_games(mode: ModeId) -> Vec<SavedGameRow> {
    if mode != ModeId::Bfbc1 {
        return Vec::new();
    }
    vec![
        SavedGameRow {
            slot_index: 0,
            level_path: "Levels/SP_01_GreenAcres".into(),
            mission_name: "Welcome to Bad Company".into(),
            difficulty: "Normal".into(),
        },
        SavedGameRow {
            slot_index: 1,
            level_path: "Levels/SP_02_Traitor_Of_Zabograd".into(),
            mission_name: "Acta Non Verba".into(),
            difficulty: "Normal".into(),
        },
    ]
}

// ---------------------------------------------------------------------------
// LS2: BFBC1 / console server list parsed from `config/maps.ini`
// ---------------------------------------------------------------------------

/// Parse `config/maps.ini` sections into console `ServerListRow`s for `mode` (`LS2`).
#[must_use]
pub fn servers_from_maps_ini(ini_text: &str, mode: ModeId) -> Vec<ServerListRow> {
    let era_tag = match mode {
        ModeId::Bfbc1 => "bfbc1",
        ModeId::Bf1943 => "bf1943",
        _ => return Vec::new(),
    };
    let mut rows = Vec::new();
    let mut cur_name = String::new();
    let mut cur_level = String::new();
    let mut cur_mode = String::new();
    let mut cur_era = String::new();
    let mut cur_max = 24i32;

    let flush = |rows: &mut Vec<ServerListRow>,
                 name: &mut String,
                 level: &mut String,
                 mode_k: &mut String,
                 era: &mut String,
                 max_p: &mut i32| {
        if !level.is_empty() && era.eq_ignore_ascii_case(era_tag) {
            rows.push(ServerListRow {
                server_name: if name.is_empty() {
                    format!("Local - {level}")
                } else {
                    format!("Local - {name}")
                },
                level_path: level.clone(),
                mode_key: if mode_k.is_empty() {
                    "CONQUEST".into()
                } else {
                    mode_k.to_ascii_uppercase()
                },
                players: 1,
                max_players: *max_p,
                ping_ms: 0,
            });
        }
        name.clear();
        level.clear();
        mode_k.clear();
        era.clear();
        *max_p = 24;
    };

    for raw in ini_text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            flush(
                &mut rows,
                &mut cur_name,
                &mut cur_level,
                &mut cur_mode,
                &mut cur_era,
                &mut cur_max,
            );
            cur_name = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim().to_ascii_lowercase();
            let v = v.trim();
            match k.as_str() {
                "name" | "display_name" => cur_name = v.to_string(),
                "level" | "path" => cur_level = v.to_string(),
                "mode" | "gamemode" => cur_mode = v.to_string(),
                "era" | "game" => cur_era = v.to_string(),
                "max_players" | "players" => cur_max = v.parse().unwrap_or(24),
                _ => {}
            }
        }
    }
    flush(
        &mut rows,
        &mut cur_name,
        &mut cur_level,
        &mut cur_mode,
        &mut cur_era,
        &mut cur_max,
    );
    rows
}

// ---------------------------------------------------------------------------
// LS5: BF1943 8x6 Award Grid & 50-Rank / 25-Insignia Career
// ---------------------------------------------------------------------------

pub const BF1943_GRID_COLS: usize = 8;
pub const BF1943_GRID_ROWS: usize = 6;
pub const BF1943_RANK_COUNT: usize = 50;
pub const BF1943_INSIGNIA_COUNT: usize = 25;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwardCell {
    pub id: String,
    pub title: String,
    pub earned: bool,
    pub progress: i32,
    pub target: i32,
}

/// Build BF1943's 8x6 (48-slot) award grid (`LS5`).
#[must_use]
pub fn default_bf1943_award_grid() -> Vec<AwardCell> {
    (0..BF1943_GRID_COLS * BF1943_GRID_ROWS)
        .map(|i| AwardCell {
            id: format!("bf1943_award_{i:02}"),
            title: format!("Pacific Postcard {}", i + 1),
            earned: false,
            progress: 0,
            target: 1,
        })
        .collect()
}

/// Build BF1943's 50-rank table (25 insignia paired across 50 ranks per `EP0` / `LS5`).
#[must_use]
pub fn bf1943_rank_rows() -> Vec<ExternValue> {
    (0..BF1943_RANK_COUNT)
        .map(|r| {
            let insignia = (r / 2).min(BF1943_INSIGNIA_COUNT - 1) as i32;
            let xp_required = (r as i32) * 1000;
            ExternValue::Array(vec![
                ExternValue::Int(r as i32 + 1),
                ExternValue::Int(insignia),
                ExternValue::Int(xp_required),
            ])
        })
        .collect()
}

// ---------------------------------------------------------------------------
// LS6: BFBC1 15x16 Award Grid & Rule Engine
// ---------------------------------------------------------------------------

pub const BFBC1_GRID_COLS: usize = 15;
pub const BFBC1_GRID_ROWS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bfbc1AwardRule {
    pub id: String,
    pub name: String,
    pub stat_key: String,
    pub threshold: i32,
    pub earned: bool,
    pub current: i32,
}

/// Offline BFBC1 award engine (`LS6`): tracks the 15x16 grid and evaluates rule thresholds.
#[derive(Debug, Clone)]
pub struct Bfbc1AwardEngine {
    pub rules: Vec<Bfbc1AwardRule>,
}

impl Bfbc1AwardEngine {
    #[must_use]
    pub fn default_grid() -> Self {
        let mut rules = Vec::with_capacity(BFBC1_GRID_COLS * BFBC1_GRID_ROWS);
        // Seed canonical starter rules (kills, headshots, gold captures) + remaining grid slots
        rules.push(Bfbc1AwardRule {
            id: "bc1_combat_efficiency".into(),
            name: "Combat Efficiency".into(),
            stat_key: "kills".into(),
            threshold: 5,
            earned: false,
            current: 0,
        });
        rules.push(Bfbc1AwardRule {
            id: "bc1_marksman".into(),
            name: "Marksman Trophy".into(),
            stat_key: "headshots".into(),
            threshold: 3,
            earned: false,
            current: 0,
        });
        rules.push(Bfbc1AwardRule {
            id: "bc1_gold_crate".into(),
            name: "Gold Rush Specialist".into(),
            stat_key: "gold_destroyed".into(),
            threshold: 2,
            earned: false,
            current: 0,
        });
        for i in rules.len()..(BFBC1_GRID_COLS * BFBC1_GRID_ROWS) {
            rules.push(Bfbc1AwardRule {
                id: format!("bc1_award_{i:03}"),
                name: format!("Bad Company Award {}", i + 1),
                stat_key: "score".into(),
                threshold: ((i as i32) + 1) * 500,
                earned: false,
                current: 0,
            });
        }
        Self { rules }
    }

    /// Increment `stat_key` by `delta` and return IDs of any newly earned awards.
    pub fn record_stat(&mut self, stat_key: &str, delta: i32) -> Vec<String> {
        let mut newly_earned = Vec::new();
        for r in &mut self.rules {
            if r.stat_key == stat_key {
                r.current = r.current.saturating_add(delta);
                if !r.earned && r.current >= r.threshold {
                    r.earned = true;
                    newly_earned.push(r.id.clone());
                }
            }
        }
        newly_earned
    }

    /// Serialize `awardProgressList` in DICE's APT array format.
    #[must_use]
    pub fn progress_rows(&self) -> Vec<ExternValue> {
        self.rules
            .iter()
            .map(|r| {
                ExternValue::Array(vec![
                    ExternValue::OwnedStr(r.id.clone()),
                    ExternValue::OwnedStr(r.name.clone()),
                    ExternValue::Int(i32::from(r.earned)),
                    ExternValue::Int(r.current),
                    ExternValue::Int(r.threshold),
                ])
            })
            .collect()
    }
}

/// Per-era synchronous list service state (`XBM4` + `LS2`/`LS3`/`LS5`/`LS6`).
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
    pub award_cursor: (usize, usize),
    pub map_completion_name: String,
    pub weapon_unlocks_left: i32,
    pub maps: Vec<MapListRow>,
    pub servers: Vec<ServerListRow>,
    pub saved_games: Vec<SavedGameRow>,
    pub bf1943_awards: Vec<AwardCell>,
    pub bfbc1_awards: Bfbc1AwardEngine,
    pub dogtags: Vec<DogTagRow>,
}

impl ListServiceState {
    #[must_use]
    pub fn new(mode: ModeId) -> Self {
        // the era's installed maps.ini catalogue (the server browser's), else DICE's fixture rows (MENU-09: BFBC1's
        // fixtures hold 4 of its 8 Gold Rush maps)
        let from_ini = map_rows_from_matches(&crate::server_browser::era_matches(mode));
        let maps = if from_ini.is_empty() {
            default_map_rows(mode)
        } else {
            from_ini
        };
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
        let bf1943_awards = if mode == ModeId::Bf1943 {
            default_bf1943_award_grid()
        } else {
            Vec::new()
        };
        let bfbc1_awards = Bfbc1AwardEngine::default_grid();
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
            award_cursor: (0, 0),
            map_completion_name: String::new(),
            weapon_unlocks_left: 5,
            maps,
            servers,
            saved_games,
            bf1943_awards,
            bfbc1_awards,
            dogtags: Vec::new(),
        }
    }

    /// Record a BFBC1 knife kill into the dog-tag log (`LS7`).
    pub fn record_knife_kill(&mut self, victim_name: &str, victim_rank: i32, epoch: u64) {
        if let Some(existing) = self
            .dogtags
            .iter_mut()
            .find(|t| t.victim_name.eq_ignore_ascii_case(victim_name))
        {
            existing.count += 1;
            existing.victim_rank = victim_rank.max(existing.victim_rank);
            existing.last_collected_epoch = epoch;
        } else {
            self.dogtags.push(DogTagRow {
                victim_name: victim_name.to_string(),
                victim_rank,
                count: 1,
                last_collected_epoch: epoch,
            });
        }
    }

    /// Replace `servers` from `config/maps.ini` when non-empty (`LS2`).
    pub fn load_maps_ini(&mut self, ini_text: &str) {
        let parsed = servers_from_maps_ini(ini_text, self.mode);
        if !parsed.is_empty() {
            self.servers = parsed;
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
            "awardGridCursor" => {
                let mut parts = args
                    .split(',')
                    .filter_map(|s| s.trim().parse::<usize>().ok());
                let col = parts.next().unwrap_or(0).min(BF1943_GRID_COLS - 1);
                let row = parts.next().unwrap_or(0).min(BF1943_GRID_ROWS - 1);
                self.award_cursor = (col, row);
                true
            }
            "weaponUnlock" => {
                self.weapon_unlocks_left = (self.weapon_unlocks_left - 1).max(0);
                true
            }
            "mapCompletionName" => {
                self.map_completion_name = args.trim().to_string();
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
            "dogTagList" => {
                let start = (self.dogtag_page.max(0) as usize).saturating_mul(DOGTAG_PAGE_SIZE);
                self.dogtags
                    .iter()
                    .skip(start)
                    .take(DOGTAG_PAGE_SIZE)
                    .map(|t| {
                        ExternValue::Array(vec![
                            ExternValue::OwnedStr(t.victim_name.clone()),
                            ExternValue::Int(t.victim_rank),
                            ExternValue::Int(t.count),
                        ])
                    })
                    .collect()
            }
            "lbList" | "friendsLeaderboardList" => vec![ExternValue::Array(vec![
                ExternValue::Int(1),
                ExternValue::OwnedStr(player_name.to_string()),
                ExternValue::OwnedStr(player_tag.to_string()),
                ExternValue::Int(0),
                ExternValue::Int(0),
                ExternValue::Int(0),
            ])],
            "awardProgressList" => {
                if self.mode == ModeId::Bfbc1 {
                    self.bfbc1_awards.progress_rows()
                } else {
                    Vec::new()
                }
            }
            "awardGrid" => {
                if self.mode == ModeId::Bf1943 {
                    self.bf1943_awards
                        .iter()
                        .map(|c| {
                            ExternValue::Array(vec![
                                ExternValue::OwnedStr(c.id.clone()),
                                ExternValue::OwnedStr(c.title.clone()),
                                ExternValue::Int(i32::from(c.earned)),
                                ExternValue::Int(c.progress),
                                ExternValue::Int(c.target),
                            ])
                        })
                        .collect()
                } else {
                    self.bfbc1_awards.progress_rows()
                }
            }
            "awardGridQuery" => {
                let idx = self.award_cursor.1 * BF1943_GRID_COLS + self.award_cursor.0;
                if let Some(c) = self.bf1943_awards.get(idx) {
                    vec![
                        ExternValue::OwnedStr(c.id.clone()),
                        ExternValue::OwnedStr(c.title.clone()),
                        ExternValue::Int(i32::from(c.earned)),
                        ExternValue::Int(c.progress),
                        ExternValue::Int(c.target),
                    ]
                } else {
                    Vec::new()
                }
            }
            "rankData" if self.mode == ModeId::Bf1943 => bf1943_rank_rows(),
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
            // MENU-07: BFBC1's `savedGames` is the engine's own (menu getter 0x76EC30, id 70: the rows native
            // `querySavedGames` 0x76AE90 reads from the profile's saved-game header). The SP page (main_nav) offers
            // RESUME GAME only when the list is non-empty and otherwise opens NEW CAMPAIGN, as on the Xbox; fixture
            // rows enabled RESUME without a save, its failed load left `eatAllNonPopupEvents(true)` on, and the
            // menu took no input until a restart (VR4).
            "savedGames" if self.mode == ModeId::Bfbc1 => None,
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
            | "dogTagList"
            | "awardProgressList"
            | "awardGrid"
            | "awardGridQuery"
            | "rankData" => Some(ExternValue::Array(self.rows_for(
                key,
                player_name,
                player_tag,
            ))),
            "mapCompletion" => Some(ExternValue::Int(if self.map_completion_name.is_empty() {
                0
            } else {
                100
            })),
            "weaponUnlockNumUnlocksLeft" => Some(ExternValue::Int(self.weapon_unlocks_left)),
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
            "startCoralSea" if self.mode == ModeId::Bf1943 => Some("Levels/CORAL_SEA".to_string()),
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
            "startQuickMatch"
            | "startFindServer"
            | "startFindPrivateServer"
            | "hostMultiplayer"
            | "joinMultiplayer" => {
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

/// `PAC-AWARDS`: BF1943 weapon/kit service star tiers (Bronze/Silver/Gold/Platinum).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WeaponStarTier {
    None,
    Bronze,
    Silver,
    Gold,
    Platinum,
}

impl WeaponStarTier {
    #[must_use]
    pub const fn for_kills(kills: i32) -> Self {
        if kills >= 250 {
            Self::Platinum
        } else if kills >= 100 {
            Self::Gold
        } else if kills >= 50 {
            Self::Silver
        } else if kills >= 25 {
            Self::Bronze
        } else {
            Self::None
        }
    }
}

/// `PAC-AWARDS`: One of BF1943's 12 Xbox 360 achievements represented as a local trophy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bf1943Trophy {
    pub id: &'static str,
    pub title: &'static str,
    pub stat_key: &'static str,
    pub target: i32,
    pub progress: i32,
    pub earned: bool,
}

/// `PAC-AWARDS`: Computed standalone BF1943 career snapshot (50 ranks, 12 trophies, weapon stars).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bf1943CareerSummary {
    pub score: i32,
    pub rank: i32,
    pub next_rank_score: i32,
    pub trophies: Vec<Bf1943Trophy>,
    pub weapon_stars: Vec<(String, WeaponStarTier, i32)>,
}

/// `PAC-AWARDS`: Evaluate BF1943 career progression (50 ranks, 12 Xbox achievements as trophies,
/// and weapon service stars) from the isolated `user/bf1943/stats.txt` career map.
#[must_use]
pub fn evaluate_bf1943_career(
    stats: &std::collections::BTreeMap<String, f32>,
) -> Bf1943CareerSummary {
    let get = |k: &str| stats.get(k).copied().unwrap_or(0.0).max(0.0) as i32;
    let score = get("score");
    // 50 ranks: rank 1 starts at 0 XP, each rank steps by 1000 * rank_index (matches bf1943_rank_rows)
    let mut rank = 1i32;
    let mut next_rank_score = 1000i32;
    for r in 1..=BF1943_RANK_COUNT as i32 {
        let req = (r - 1) * 1000;
        if score >= req {
            rank = r;
            next_rank_score = if r < BF1943_RANK_COUNT as i32 {
                r * 1000
            } else {
                req
            };
        }
    }

    // 12 authentic BF1943 Xbox 360 achievements as local trophies
    const TROPHY_SPECS: &[(&str, &str, &str, i32)] = &[
        ("ach_tour_1", "Tour of Duty I", "rounds_played", 30),
        ("ach_tour_2", "Tour of Duty II", "rounds_played", 100),
        ("ach_best_squad", "Best Squad", "best_squad", 1),
        ("ach_veteran", "Veteran", "flags_captured", 25),
        ("ach_master", "Master of Your Domain", "kills", 100),
        ("ach_milkrun", "Milkrun", "air_kills", 1),
        ("ach_parachutist", "Parachutist", "parachute_uses", 1),
        ("ach_melee", "Melee Man", "melee_kills", 1),
        ("ach_motorman", "Motorman", "vehicle_kills", 3),
        ("ach_pacific", "The Pacific Campaign", "wins", 3),
        ("ach_attacker", "Attacker", "flags_captured", 5),
        ("ach_defender", "Defender", "flags_defended", 5),
    ];
    let trophies: Vec<Bf1943Trophy> = TROPHY_SPECS
        .iter()
        .map(|&(id, title, key, target)| {
            let progress = get(key).min(target);
            Bf1943Trophy {
                id,
                title,
                stat_key: key,
                target,
                progress,
                earned: progress >= target,
            }
        })
        .collect();

    let mut weapon_stars = Vec::new();
    for (k, &v) in stats {
        let kl = k.to_ascii_lowercase();
        if let Some(wpn) = kl.strip_prefix("kills_")
            && !wpn.contains("assist")
            && !wpn.contains("streak")
        {
            let kills = v.max(0.0) as i32;
            let tier = WeaponStarTier::for_kills(kills);
            if tier != WeaponStarTier::None {
                weapon_stars.push((wpn.to_string(), tier, kills));
            }
        }
    }

    Bf1943CareerSummary {
        score,
        rank,
        next_rank_score,
        trophies,
        weapon_stars,
    }
}

/// Look up a list-service `extern.*` value for `mode`.
#[must_use]
pub fn lookup_list_extern(mode: ModeId, key: &str) -> Option<ExternValue> {
    let name = crate::profile::current_name();
    let tag = crate::profile::current_tag();
    if mode == ModeId::Bf1943 && matches!(key, "awardGrid" | "awardGridQuery" | "rankData") {
        let career = evaluate_bf1943_career(&crate::persistence::snapshot_stats());
        let _ = with_era_mut(mode, |st| {
            // Sync the first 12 cells of the 8x6 BF1943 award grid with the 12 trophy achievements
            for (cell, tr) in st.bf1943_awards.iter_mut().zip(career.trophies.iter()) {
                cell.id = tr.id.to_string();
                cell.title = tr.title.to_string();
                cell.progress = tr.progress;
                cell.target = tr.target;
                cell.earned = tr.earned;
            }
        });
    }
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
                ExternValue::OwnedStr("Levels/MP_Harbour_Day2".into()),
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

    /// MENU-09: the console map rows come from every maps.ini entry of the era, campaign left out.
    #[test]
    fn menu09_console_rows_follow_the_eras_maps_ini_entries() {
        use crate::server_browser::OfflineMatch;
        let m = |map: &str, mode: &str, level: &str, key: &str| OfflineMatch {
            map_name: map.into(),
            mode_name: mode.into(),
            level_path: level.into(),
            mode_key: key.into(),
            max_players: 24,
            era: ModeId::Bfbc1,
            section: String::new(),
        };
        let rows = map_rows_from_matches(&[
            m(
                "BFBC1: Oasis",
                "Gold Rush",
                "Levels/MP_Beachhead_Day1",
                "RUSH",
            ),
            m(
                "BFBC1: Valley Run",
                "Gold Rush",
                "Levels/MP_Ignition_Day1",
                "RUSH",
            ),
            m(
                "BFBC1: Welcome to Bad Company",
                "Campaign",
                "Levels/SP_01_GreenAcres",
                "SP",
            ),
            m(
                "Coral Sea",
                "Air Superiority",
                "Levels/CORAL_SEA",
                "CONQUEST",
            ),
        ]);
        let got: Vec<(&str, &str, &str)> = rows
            .iter()
            .map(|r| {
                (
                    r.level_path.as_str(),
                    r.display_name.as_str(),
                    r.mode_key.as_str(),
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                ("Levels/MP_Beachhead_Day1", "Oasis", "GOLDRUSH"),
                ("Levels/MP_Ignition_Day1", "Valley Run", "GOLDRUSH"),
                ("Levels/CORAL_SEA", "Coral Sea", "AIRSUPERIORITY"),
            ]
        );
        // a selected row of the list page starts that row's level (hostMultiplayer / joinMultiplayer)
        let mut st = ListServiceState::new(ModeId::Bfbc1);
        st.maps = rows;
        st.handle_command("setArray", "mapList");
        st.handle_command("setArraySelection", "1");
        assert_eq!(
            st.resolve_start_route("hostMultiplayer", "").as_deref(),
            Some("Levels/MP_Ignition_Day1")
        );
    }

    #[test]
    fn xbm4b_start_routes_resolve_selected_rows_for_both_eras() {
        // BF1943 mapList selection -> local match route
        let mut s43 = ListServiceState::new(ModeId::Bf1943);
        s43.handle_command("setArray", "mapList");
        s43.handle_command("setArraySelection", "2");
        assert_eq!(
            s43.resolve_start_route("startQuickMatch", "").as_deref(),
            Some("Levels/IWO_JIMA_S")
        );
        assert_eq!(
            s43.resolve_start_route("startCoralSea", "").as_deref(),
            Some("Levels/CORAL_SEA")
        );
        assert_eq!(
            s43.resolve_start_route("startFindServer", "Levels/GUADAL_CANAL,0,CONQUEST")
                .as_deref(),
            Some("Levels/GUADAL_CANAL")
        );

        // BFBC1 serverList & campaign start routes
        let mut sbc1 = ListServiceState::new(ModeId::Bfbc1);
        sbc1.handle_command("setArray", "serverList");
        sbc1.handle_command("setArraySelection", "1");
        assert_eq!(
            sbc1.resolve_start_route("joinSession", "").as_deref(),
            Some("Levels/MP_Harbour_Day2")
        );
        assert_eq!(
            sbc1.resolve_start_route("continueSP", "1").as_deref(),
            Some("Levels/SP_02_Traitor_Of_Zabograd")
        );
        assert_eq!(
            sbc1.resolve_start_route("newSP", "").as_deref(),
            Some("Levels/SP_01_GreenAcres")
        );
    }

    #[test]
    fn ls2_bfbc1_server_list_loads_from_maps_ini_and_filters() {
        let ini = r#"
[Oasis]
era=bfbc1
level=Levels/mp_ignition_day1
mode=GOLDRUSH
max_players=24

[Harvest Day]
era=bfbc1
level=Levels/mp_harvest_day
mode=CONQUEST
max_players=24

[Wake Island]
era=bf1943
level=Levels/wake_island
mode=CONQUEST
max_players=24
"#;
        let mut st = ListServiceState::new(ModeId::Bfbc1);
        st.load_maps_ini(ini);
        assert_eq!(st.servers.len(), 2);
        assert!(st.handle_command("setServerFilter", "CONQUEST"));
        let rows = st.rows_for("serverList", "Player", "OPFO");
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn ls3_bfbc1_saves_and_map_completion() {
        let mut st = ListServiceState::new(ModeId::Bfbc1);
        assert_eq!(
            st.lookup_extern("mapCompletion", "Player", "OPFO"),
            Some(ExternValue::Int(0))
        );
        assert!(!st.handle_command("mapCompletionName", "Levels/sp_01"));
        assert_eq!(
            st.lookup_extern("mapCompletion", "Player", "OPFO"),
            Some(ExternValue::Int(100))
        );
        assert_eq!(
            st.lookup_extern("savedGames", "Player", "OPFO"),
            None,
            "MENU-07: the engine answers BFBC1's savedGames"
        );
        assert_eq!(st.saved_games.len(), 2, "continueSP's route rows stay");
    }

    #[test]
    fn ls5_bf1943_award_grid_8x6_and_50_ranks() {
        let mut st = ListServiceState::new(ModeId::Bf1943);
        assert_eq!(st.bf1943_awards.len(), BF1943_GRID_COLS * BF1943_GRID_ROWS);
        assert!(st.handle_command("awardGridCursor", "3,2"));
        assert_eq!(st.award_cursor, (3, 2));
        assert!(matches!(
            st.lookup_extern("awardGridQuery", "Player", "OPFO"),
            Some(ExternValue::Array(ref v)) if v.len() == 5
        ));
        assert!(matches!(
            st.lookup_extern("rankData", "Player", "OPFO"),
            Some(ExternValue::Array(ref v)) if v.len() == BF1943_RANK_COUNT
        ));
        assert!(st.handle_command("weaponUnlock", ""));
        assert_eq!(
            st.lookup_extern("weaponUnlockNumUnlocksLeft", "Player", "OPFO"),
            Some(ExternValue::Int(4))
        );
    }

    #[test]
    fn ls6_bfbc1_award_grid_15x16_and_rule_engine() {
        let mut eng = Bfbc1AwardEngine::default_grid();
        assert_eq!(eng.rules.len(), BFBC1_GRID_COLS * BFBC1_GRID_ROWS);
        assert!(eng.record_stat("kills", 3).is_empty());
        let earned = eng.record_stat("kills", 2);
        assert_eq!(earned, vec!["bc1_combat_efficiency".to_string()]);
        // Already earned: does not fire twice
        assert!(eng.record_stat("kills", 1).is_empty());
        let rows = eng.progress_rows();
        assert_eq!(rows.len(), 240);
    }

    #[test]
    fn ls7_bfbc1_dogtags_page_19_and_knife_kill_log() {
        let mut st = ListServiceState::new(ModeId::Bfbc1);
        for i in 0..25 {
            st.record_knife_kill(
                &format!("Enemy_{i:02}"),
                (i % 25) + 1,
                1_700_000_000 + i as u64,
            );
        }
        // Second knife kill on same enemy increments count rather than adding a duplicate row
        st.record_knife_kill("Enemy_00", 12, 1_700_000_999);
        assert_eq!(st.dogtags.len(), 25);
        assert_eq!(st.dogtags[0].count, 2);
        assert_eq!(st.dogtags[0].victim_rank, 12);

        // Page 0 returns 19 rows
        assert!(matches!(
            st.lookup_extern("dogTagList", "Player", "OPFO"),
            Some(ExternValue::Array(ref v)) if v.len() == DOGTAG_PAGE_SIZE
        ));
        // Page 1 returns remaining 6 rows
        assert!(st.handle_command("setDogTagListPage", "1"));
        assert!(matches!(
            st.lookup_extern("dogTagList", "Player", "OPFO"),
            Some(ExternValue::Array(ref v)) if v.len() == 6
        ));
        // TSV round-trip preserves all rows
        let tsv = serialize_dogtag_tsv(&st.dogtags);
        assert_eq!(parse_dogtag_tsv(&tsv), st.dogtags);
    }

    #[test]
    fn pac_awards_evaluates_50_ranks_12_trophies_and_weapon_stars() {
        let mut stats = std::collections::BTreeMap::new();
        stats.insert("score".to_string(), 49_500.0);
        stats.insert("rounds_played".to_string(), 35.0);
        stats.insert("melee_kills".to_string(), 2.0);
        stats.insert("kills_m1_garand".to_string(), 110.0);
        stats.insert("kills_thompson".to_string(), 30.0);
        let career = evaluate_bf1943_career(&stats);
        assert_eq!(career.rank, 50);
        assert_eq!(career.trophies.len(), 12);
        assert!(
            career
                .trophies
                .iter()
                .any(|t| t.id == "ach_tour_1" && t.earned)
        );
        assert!(
            career
                .trophies
                .iter()
                .any(|t| t.id == "ach_tour_2" && !t.earned && t.progress == 35)
        );
        assert!(
            career
                .trophies
                .iter()
                .any(|t| t.id == "ach_melee" && t.earned)
        );
        assert!(career.weapon_stars.contains(&(
            "m1_garand".to_string(),
            WeaponStarTier::Gold,
            110
        )));
        assert!(career.weapon_stars.contains(&(
            "thompson".to_string(),
            WeaponStarTier::Bronze,
            30
        )));
    }
}
