//! Persistent Bot Roster, Rank-Correlated Skill, and Cross-Match Career Stats (`bot_roster.toml`).
//!
//! Stores a per-era pool of named virtual `ServerPlayer` bots alongside `user/stats.txt`,
//! mapping each bot's career rank (`1..=50`) smoothly to Nemesis's engine-agnostic
//! `AgentPerformanceProfile` (`base_skill`, `combat_readiness`, deterministic per-match
//! `match_form`) while strictly preserving Nemesis's hard human-fairness guardrails.

#![allow(dead_code)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use nemesis_ai::{AgentPerformanceProfile, AgentRole};
use nemesis_proto::WorldSeed;

/// Maximum career rank in the persistent bot roster (matches BFBC2's 1–50 progression).
pub const MAX_BOT_RANK: u8 = 50;

/// Maximum magnitude of a bot's permanent personal `skill_offset`.
pub const MAX_SKILL_OFFSET: f32 = 0.05;

/// Smoothly maps a bot's career `rank` (`1..=50`) to its baseline mechanical skill before
/// `skill_offset` and per-match `match_form`:
/// - Rank 1  → `~0.20`
/// - Rank 25 → `~0.58`
/// - Rank 50 → `~0.85`
#[must_use]
pub fn rank_to_base_skill(rank: u8) -> f32 {
    let clamped = rank.clamp(1, MAX_BOT_RANK);
    let t = f32::from(clamped - 1) / f32::from(MAX_BOT_RANK - 1);
    0.20 + 0.65 * t.powf(0.76)
}

/// Cumulative XP threshold required to hold `rank` (`1..=50`).
#[must_use]
pub fn xp_threshold_for_rank(rank: u8) -> u64 {
    let r = u64::from(rank.clamp(1, MAX_BOT_RANK) - 1);
    // Smooth quadratic progression: Rank 1 = 0, Rank 2 = 1_000, Rank 25 ≈ 252_000, Rank 50 ≈ 1_004_500.
    r * 800 + r * r * 400
}

/// Derives the career rank (`1..=50`) corresponding to cumulative `xp`.
#[must_use]
pub fn rank_for_xp(xp: u64) -> u8 {
    let mut rank = 1u8;
    while rank < MAX_BOT_RANK && xp >= xp_threshold_for_rank(rank + 1) {
        rank += 1;
    }
    rank
}

/// BFBC1's kit count a side (Assault, Demolition, Recon, Specialist, Support).
pub const BFBC1_KIT_COUNT: u8 = 5;

/// A role's kit in BFBC1's five-kit list (round BC1-BOT-02). BFBC1's team kit list is Assault (0), Demolition (1),
/// Recon (2), Specialist (3), Support (4) (ERA-BOTS-RE: the fifth kit is Support; the console kit screen's order). The
/// five roles take the five kits one each, so a team of five or more bots in the roster's role cycle fields every kit:
/// - Rifleman: Assault (assault rifle, grenade launcher);
/// - AntiArmor: Demolition (rocket launcher, anti-tank mines);
/// - Support: Recon (BFBC1 has no ammo-box kit; Recon carries the fire support, the mortar strike);
/// - Engineer: Specialist (C4 and the silenced SMG: the sabotage kit);
/// - Medic: Support (BFBC1's medkit carrier).
#[must_use]
pub const fn bfbc1_kit_index(role: AgentRole) -> u32 {
    match role {
        AgentRole::Rifleman => 0,
        AgentRole::AntiArmor => 1,
        AgentRole::Support => 2,
        AgentRole::Engineer => 3,
        AgentRole::Medic => 4,
    }
}

/// BFBC2's role-to-kit map (`0=Assault, 1=Engineer, 2=Medic, 3=Recon`), also used by Vietnam and BF1943 (where the
/// spawn path wraps it into the era's kit list, as before round BC1-BOT-02).
#[must_use]
pub const fn bfbc2_kit_index(role: AgentRole) -> u32 {
    match role {
        AgentRole::Rifleman => 0,
        AgentRole::Engineer | AgentRole::AntiArmor => 1,
        AgentRole::Medic => 2,
        AgentRole::Support => 3,
    }
}

/// A role's kit index in an era with `era_kit_count` kits a side: BFBC1's table for five kits, else BFBC2's.
#[must_use]
pub const fn kit_index_for_role(role: AgentRole, era_kit_count: u8) -> u32 {
    if era_kit_count == BFBC1_KIT_COUNT {
        bfbc1_kit_index(role)
    } else {
        bfbc2_kit_index(role)
    }
}

/// Single persistent bot entry stored in `bot_roster.toml`.
#[derive(Clone, Debug, PartialEq)]
pub struct BotRosterEntry {
    pub id: u32,
    pub name: String,
    pub rank: u8,
    pub xp: u64,
    pub preferred_role: AgentRole,
    pub combat_readiness: f32,
    pub skill_offset: f32,
    pub kills: u32,
    pub deaths: u32,
    pub score: u64,
    pub matches_played: u32,
    pub wins: u32,
}

impl BotRosterEntry {
    /// Baseline mechanical skill derived from career `rank` plus personal `skill_offset`.
    #[must_use]
    pub fn base_skill(&self) -> f32 {
        let base = rank_to_base_skill(self.rank);
        let offset = self.skill_offset.clamp(-MAX_SKILL_OFFSET, MAX_SKILL_OFFSET);
        (base + offset).clamp(0.10, 0.90)
    }

    /// Builds this bot's engine-agnostic Nemesis `AgentPerformanceProfile` for a match,
    /// deterministically rolling `match_form` from `(world_seed, match_id, self.id)`.
    #[must_use]
    pub fn build_performance_profile(&self, world_seed: WorldSeed, match_id: u64) -> AgentPerformanceProfile {
        let form = AgentPerformanceProfile::roll_match_form(world_seed, match_id, u64::from(self.id));
        AgentPerformanceProfile::new(self.base_skill(), self.combat_readiness.clamp(0.0, 1.0), form)
    }

    /// Maps `preferred_role` to a Frostbite MP kit slot index (`0=Assault, 1=Engineer, 2=Medic, 3=Recon`).
    #[must_use]
    pub const fn preferred_kit_index(&self) -> u32 {
        bfbc2_kit_index(self.preferred_role)
    }

    /// The kit index this bot asks for in an era with `era_kit_count` kits a side (round BC1-BOT-02): BFBC1's five
    /// kits through [`bfbc1_kit_index`], every other era through [`Self::preferred_kit_index`] (BFBC2, Vietnam and
    /// BF1943 choices unchanged; the spawn path still clamps to the team's live kit list).
    #[must_use]
    pub const fn kit_index_for(&self, era_kit_count: u8) -> u32 {
        kit_index_for_role(self.preferred_role, era_kit_count)
    }

    /// Applies finalized multiplayer match performance to career totals and advances rank if earned.
    pub fn record_match_result(&mut self, kills: u32, deaths: u32, score: u64, won: bool) {
        self.kills = self.kills.saturating_add(kills);
        self.deaths = self.deaths.saturating_add(deaths);
        self.score = self.score.saturating_add(score);
        self.matches_played = self.matches_played.saturating_add(1);
        if won {
            self.wins = self.wins.saturating_add(1);
        }
        let match_xp = score
            .saturating_add(u64::from(kills).saturating_mul(50))
            .saturating_add(if won { 300 } else { 100 });
        self.xp = self.xp.saturating_add(match_xp);
        let new_rank = rank_for_xp(self.xp);
        if new_rank > self.rank {
            self.rank = new_rank;
        }
    }
}

/// Persistent pool of named bots for an OPFOR era.
#[derive(Clone, Debug, PartialEq)]
pub struct BotRoster {
    pub era: String,
    pub match_counter: u64,
    pub bots: Vec<BotRosterEntry>,
}

impl BotRoster {
    /// Generates a deterministic default 32-bot roster spanning ranks 1–50, all 5 roles,
    /// and varied tactical readiness / personal skill offsets.
    #[must_use]
    pub fn default_for_era(era: &str) -> Self {
        const NAMES: [&str; 32] = [
            "Vance",
            "Kowalski",
            "Mercer",
            "Sokolov",
            "Ramirez",
            "Novak",
            "Hargrove",
            "Petrov",
            "Delgado",
            "Keller",
            "Volkov",
            "Castillo",
            "Bauer",
            "Morozov",
            "Reyes",
            "Lindqvist",
            "Orlov",
            "Fletcher",
            "Sato",
            "Vargas",
            "Kozlov",
            "Brennan",
            "Takeda",
            "Mendoza",
            "Gromov",
            "Callahan",
            "Hussain",
            "Zaitsev",
            "OConnor",
            "Kuznetsov",
            "Navarro",
            "Dalton",
        ];
        const RANKS: [u8; 32] = [
            2, 5, 8, 11, 14, 17, 20, 23, 25, 28, 31, 34, 38, 42, 46, 50, 1, 4, 7, 10, 13, 16, 19, 22, 26, 29, 32, 36,
            40, 44, 48, 49,
        ];
        const ROLES: [AgentRole; 5] = [
            AgentRole::Rifleman,
            AgentRole::Medic,
            AgentRole::Engineer,
            AgentRole::Support,
            AgentRole::AntiArmor,
        ];

        let mut bots = Vec::with_capacity(NAMES.len());
        for (idx, (&name, &rank)) in NAMES.iter().zip(RANKS.iter()).enumerate() {
            let role = ROLES[idx % ROLES.len()];
            // Deterministic varied readiness in [0.25, 0.90] and skill_offset in [-0.04, +0.04].
            let hash = (idx as u32).wrapping_mul(2_654_435_761);
            let readiness = 0.25 + 0.65 * ((hash & 0xFF) as f32 / 255.0);
            let offset_u = ((hash >> 8) & 0xFF) as f32 / 255.0;
            let skill_offset = (offset_u * 2.0 - 1.0) * 0.04;
            bots.push(BotRosterEntry {
                id: (idx as u32) + 1,
                name: name.to_string(),
                rank,
                xp: xp_threshold_for_rank(rank),
                preferred_role: role,
                combat_readiness: (readiness * 100.0).round() / 100.0,
                skill_offset: (skill_offset * 1000.0).round() / 1000.0,
                kills: 0,
                deaths: 0,
                score: 0,
                matches_played: 0,
                wins: 0,
            });
        }
        Self {
            era: era.to_string(),
            match_counter: 0,
            bots,
        }
    }

    /// Selects up to `count` bots for a match, cycling deterministically by `match_counter`
    /// so every bot in the pool rotates into lobbies while staying persistent across respawns.
    #[must_use]
    pub fn select_for_match(&self, count: usize) -> Vec<BotRosterEntry> {
        if self.bots.is_empty() || count == 0 {
            return Vec::new();
        }
        let n = self.bots.len();
        let start = (self.match_counter as usize * 3) % n;
        (0..count.min(n)).map(|i| self.bots[(start + i) % n].clone()).collect()
    }

    /// Looks up a mutable roster entry by persistent `bot_id`.
    pub fn get_mut(&mut self, bot_id: u32) -> Option<&mut BotRosterEntry> {
        self.bots.iter_mut().find(|b| b.id == bot_id)
    }

    /// Loads `bot_roster.toml` from `path`, falling back to `default_for_era` if absent or empty.
    pub fn load_or_default(path: &Path, era: &str) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => {
                let parsed = Self::from_toml(&text, era);
                if parsed.bots.is_empty() {
                    Self::default_for_era(era)
                } else {
                    parsed
                }
            }
            Err(_) => Self::default_for_era(era),
        }
    }

    /// Atomically saves the roster to `path` (creates parent dirs, writes `.tmp`, renames).
    pub fn save_atomic(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, self.to_toml())?;
        // On Windows, `fs::rename` fails if destination exists; remove destination if needed.
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        fs::rename(&tmp, path)
    }

    /// Serializes the roster into clean, human-readable TOML.
    #[must_use]
    pub fn to_toml(&self) -> String {
        let mut out = String::with_capacity(self.bots.len() * 192 + 128);
        out.push_str("# Battlefield OPFOR Persistent Bot Roster (auto-managed on MP round finalize)\n");
        out.push_str(&format!("era = \"{}\"\n", escape_toml(&self.era)));
        out.push_str(&format!("match_counter = {}\n", self.match_counter));
        for b in &self.bots {
            out.push_str("\n[[bot]]\n");
            out.push_str(&format!("id = {}\n", b.id));
            out.push_str(&format!("name = \"{}\"\n", escape_toml(&b.name)));
            out.push_str(&format!("rank = {}\n", b.rank.clamp(1, MAX_BOT_RANK)));
            out.push_str(&format!("xp = {}\n", b.xp));
            out.push_str(&format!("preferred_role = \"{}\"\n", role_to_str(b.preferred_role)));
            out.push_str(&format!(
                "combat_readiness = {:.3}\n",
                b.combat_readiness.clamp(0.0, 1.0)
            ));
            out.push_str(&format!(
                "skill_offset = {:.4}\n",
                b.skill_offset.clamp(-MAX_SKILL_OFFSET, MAX_SKILL_OFFSET)
            ));
            out.push_str(&format!("kills = {}\n", b.kills));
            out.push_str(&format!("deaths = {}\n", b.deaths));
            out.push_str(&format!("score = {}\n", b.score));
            out.push_str(&format!("matches_played = {}\n", b.matches_played));
            out.push_str(&format!("wins = {}\n", b.wins));
        }
        out
    }

    /// Parses a `bot_roster.toml` string back into a `BotRoster`.
    #[must_use]
    pub fn from_toml(text: &str, default_era: &str) -> Self {
        let mut roster = Self {
            era: default_era.to_string(),
            match_counter: 0,
            bots: Vec::new(),
        };
        let mut current: Option<BotRosterEntry> = None;

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line == "[[bot]]" {
                if let Some(entry) = current.take() {
                    roster.bots.push(entry);
                }
                let next_id = (roster.bots.len() as u32) + 1;
                current = Some(BotRosterEntry {
                    id: next_id,
                    name: format!("Nemesis_{next_id:02}"),
                    rank: 1,
                    xp: 0,
                    preferred_role: AgentRole::Rifleman,
                    combat_readiness: 0.5,
                    skill_offset: 0.0,
                    kills: 0,
                    deaths: 0,
                    score: 0,
                    matches_played: 0,
                    wins: 0,
                });
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            if let Some(ref mut bot) = current {
                match key {
                    "id" => {
                        if let Ok(n) = val.parse::<u32>() {
                            bot.id = n;
                        }
                    }
                    "name" => bot.name = unquote_toml(val),
                    "rank" => {
                        if let Ok(n) = val.parse::<u8>() {
                            bot.rank = n.clamp(1, MAX_BOT_RANK);
                        }
                    }
                    "xp" => {
                        if let Ok(n) = val.parse::<u64>() {
                            bot.xp = n;
                        }
                    }
                    "preferred_role" => bot.preferred_role = str_to_role(&unquote_toml(val)),
                    "combat_readiness" => {
                        if let Ok(f) = val.parse::<f32>()
                            && f.is_finite()
                        {
                            bot.combat_readiness = f.clamp(0.0, 1.0);
                        }
                    }
                    "skill_offset" => {
                        if let Ok(f) = val.parse::<f32>()
                            && f.is_finite()
                        {
                            bot.skill_offset = f.clamp(-MAX_SKILL_OFFSET, MAX_SKILL_OFFSET);
                        }
                    }
                    "kills" => {
                        if let Ok(n) = val.parse::<u32>() {
                            bot.kills = n;
                        }
                    }
                    "deaths" => {
                        if let Ok(n) = val.parse::<u32>() {
                            bot.deaths = n;
                        }
                    }
                    "score" => {
                        if let Ok(n) = val.parse::<u64>() {
                            bot.score = n;
                        }
                    }
                    "matches_played" => {
                        if let Ok(n) = val.parse::<u32>() {
                            bot.matches_played = n;
                        }
                    }
                    "wins" => {
                        if let Ok(n) = val.parse::<u32>() {
                            bot.wins = n;
                        }
                    }
                    _ => {}
                }
            } else {
                match key {
                    "era" => roster.era = unquote_toml(val),
                    "match_counter" => {
                        if let Ok(n) = val.parse::<u64>() {
                            roster.match_counter = n;
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(entry) = current {
            roster.bots.push(entry);
        }
        roster
    }
}

/// Resolves the per-era `bot_roster.toml` path (isolated per era under `user/<era>/` for
/// Vietnam/BFBC1/BF1943 and `user/bot_roster.toml` for stock BFBC2).
#[must_use]
pub fn roster_path_for_era(opfor_root: &Path, era_ns: &str) -> PathBuf {
    let user = opfor_root.join("user");
    match era_ns {
        "vietnam" => user.join("vietnam").join("bot_roster.toml"),
        "bc1" | "bfbc1" => user.join("bfbc1").join("bot_roster.toml"),
        "pacific" | "bf1943" => user.join("bf1943").join("bot_roster.toml"),
        _ => user.join("bot_roster.toml"),
    }
}

/// Resolves the per-era, per-map Nemesis `TacticalMemory` persistence file (`*.bin`).
#[must_use]
pub fn tactical_memory_path(opfor_root: &Path, era_ns: &str, map_name: &str, team_id: u16) -> PathBuf {
    let base_dir = roster_path_for_era(opfor_root, era_ns)
        .parent()
        .map_or_else(|| opfor_root.join("user"), Path::to_path_buf);
    let slug: String = map_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let slug = if slug.is_empty() {
        "default_map".to_string()
    } else {
        slug
    };
    base_dir.join("nemesis_mem").join(format!("{slug}_t{team_id}.bin"))
}

fn escape_toml(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn unquote_toml(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else {
        trimmed.to_string()
    }
}

const fn role_to_str(role: AgentRole) -> &'static str {
    match role {
        AgentRole::Rifleman => "Rifleman",
        AgentRole::Medic => "Medic",
        AgentRole::Engineer => "Engineer",
        AgentRole::Support => "Support",
        AgentRole::AntiArmor => "AntiArmor",
    }
}

fn str_to_role(s: &str) -> AgentRole {
    match s.to_ascii_lowercase().as_str() {
        "medic" => AgentRole::Medic,
        "engineer" => AgentRole::Engineer,
        "support" => AgentRole::Support,
        "antiarmor" | "anti_armor" => AgentRole::AntiArmor,
        _ => AgentRole::Rifleman,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nemesis_ai::{
        HUMAN_MAX_TURN_RATE_RAD_PER_SEC, HUMAN_MIN_AIM_SPREAD_RAD, HUMAN_MIN_REACTION_TICKS, MAX_EFFECTIVE_SKILL,
    };

    #[test]
    fn rank_to_base_skill_matches_target_curve() {
        let r1 = rank_to_base_skill(1);
        let r25 = rank_to_base_skill(25);
        let r50 = rank_to_base_skill(50);
        assert!((r1 - 0.20).abs() < 0.01, "Rank 1 expected ~0.20, got {r1}");
        assert!((r25 - 0.58).abs() < 0.02, "Rank 25 expected ~0.58, got {r25}");
        assert!((r50 - 0.85).abs() < 0.01, "Rank 50 expected ~0.85, got {r50}");
        // Strictly monotonic across all 50 ranks.
        for r in 1..MAX_BOT_RANK {
            assert!(rank_to_base_skill(r + 1) > rank_to_base_skill(r));
        }
    }

    #[test]
    fn roster_toml_roundtrip_and_rank_up_progression() {
        let mut roster = BotRoster::default_for_era("bfbc2");
        assert_eq!(roster.bots.len(), 32);
        roster.match_counter = 7;

        // Rank 1 bot gains XP and ranks up.
        let new_rank = {
            let r1_bot = roster.bots.iter_mut().find(|b| b.rank == 1).unwrap();
            let start_rank = r1_bot.rank;
            r1_bot.record_match_result(12, 4, 2400, true);
            assert!(r1_bot.rank > start_rank, "expected rank-up after strong match");
            assert_eq!(r1_bot.kills, 12);
            assert_eq!(r1_bot.deaths, 4);
            assert_eq!(r1_bot.matches_played, 1);
            assert_eq!(r1_bot.wins, 1);
            r1_bot.rank
        };

        let toml = roster.to_toml();
        let parsed = BotRoster::from_toml(&toml, "bfbc2");
        assert_eq!(parsed.era, "bfbc2");
        assert_eq!(parsed.match_counter, 7);
        assert_eq!(parsed.bots.len(), roster.bots.len());
        assert_eq!(parsed.bots[0].name, roster.bots[0].name);
        assert_eq!(parsed.bots[16].kills, 12);
        assert_eq!(parsed.bots[16].rank, new_rank);
    }

    #[test]
    fn rank50_bot_still_respects_nemesis_human_fairness_caps() {
        let roster = BotRoster::default_for_era("bfbc2");
        let r50 = roster.bots.iter().find(|b| b.rank == 50).unwrap();
        for match_id in 0..32u64 {
            let prof = r50.build_performance_profile(WorldSeed(99), match_id);
            assert!(prof.effective_skill() <= MAX_EFFECTIVE_SKILL + 1e-6);
            let sp = prof.to_skill_profile();
            assert!(sp.reaction_delay_ticks >= HUMAN_MIN_REACTION_TICKS);
            assert!(sp.aim_spread_rad >= HUMAN_MIN_AIM_SPREAD_RAD - 1e-6);
            assert!(sp.max_turn_rate_rad_per_sec <= HUMAN_MAX_TURN_RATE_RAD_PER_SEC + 1e-6);
        }
    }

    #[test]
    fn per_era_paths_are_isolated() {
        let root = Path::new("C:/opfor");
        let bc2 = roster_path_for_era(root, "bc2");
        let nam = roster_path_for_era(root, "vietnam");
        let bc1 = roster_path_for_era(root, "bc1");
        let p43 = roster_path_for_era(root, "pacific");
        assert_ne!(bc2, nam);
        assert_ne!(nam, bc1);
        assert_ne!(bc1, p43);
        assert!(nam.ends_with(Path::new("user/vietnam/bot_roster.toml")));
        assert!(bc1.ends_with(Path::new("user/bfbc1/bot_roster.toml")));
        assert!(p43.ends_with(Path::new("user/bf1943/bot_roster.toml")));
    }

    /// BC1-BOT-02: BFBC1's five kits are each some role's, and a team of the roster's role cycle fields all five.
    #[test]
    fn bfbc1_roles_reach_every_kit_and_each_team_fields_all_five() {
        const ALL: [AgentRole; 5] = [
            AgentRole::Rifleman,
            AgentRole::Medic,
            AgentRole::Engineer,
            AgentRole::Support,
            AgentRole::AntiArmor,
        ];
        let mut kits: Vec<u32> = ALL.iter().map(|&r| kit_index_for_role(r, BFBC1_KIT_COUNT)).collect();
        kits.sort_unstable();
        assert_eq!(kits, [0, 1, 2, 3, 4]);
        // the default roster's first 12 bots, alternating teams as the spawner assigns them (odd pid team 1)
        let roster = BotRoster::default_for_era("bc1");
        for team in [1usize, 0] {
            let mut t: Vec<u32> = roster.bots[..12]
                .iter()
                .enumerate()
                .filter(|(i, _)| (i + 1) % 2 == team)
                .map(|(_, b)| b.kit_index_for(BFBC1_KIT_COUNT))
                .collect();
            t.sort_unstable();
            t.dedup();
            assert_eq!(t, [0, 1, 2, 3, 4], "team {team}");
        }
    }

    /// BC1-BOT-02: BFBC2 (4 kits), BF1943 Vanilla (3), BF1943+ (4) and an unknown count keep BFBC2's map.
    #[test]
    fn other_eras_keep_the_bfbc2_role_map() {
        for count in [0u8, 3, 4] {
            for (role, kit) in [
                (AgentRole::Rifleman, 0),
                (AgentRole::Engineer, 1),
                (AgentRole::AntiArmor, 1),
                (AgentRole::Medic, 2),
                (AgentRole::Support, 3),
            ] {
                assert_eq!(kit_index_for_role(role, count), kit, "{role:?} with {count} kits");
            }
        }
        let roster = BotRoster::default_for_era("bfbc2");
        for b in &roster.bots {
            assert_eq!(b.kit_index_for(4), b.preferred_kit_index());
        }
    }
}
