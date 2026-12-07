//! The game mode's state for Nemesis's theatre commander (round BOT-36; nemesis `ModeState`, its INTEGRATION.md 2.5).
//!
//! Only what every player sees on the HUD or the scoreboard goes in: the mode, each team's tickets and starting
//! tickets, the flags each team holds, Rush's M-COMs (charge state) and the objectives left. Nothing hidden: no enemy
//! positions, no counts the HUD does not show (the Rush defenders' 1,500 lives are not on it).
//!
//! Every era plays in the same BFBC2 executable (build 795745), so the mode entities are the same classes for BFBC2,
//! Vietnam, BFBC1 (its Gold Rush crates are BFBC2 M-COM objects, GAME-RUSH-1) and BF1943 (Conquest and Air
//! Superiority use the ticket counter, GAME-TKT-1 / GAME-AS-1). The live reader (`opfor_nemesis`, x86 only) finds
//! them through the level's entity iterator by their run-time type objects (each class's getType, vtable slot 2):
//!
//! | Class | Type object | State read |
//! |---|---|---|
//! | `ServerTicketCounterEntity` (Conquest) | 0x01BF19F8 | tickets +0x80 (f32), initial tickets +0x94 (f32); `TeamId` data +0xA0 |
//! | `ServerLifeCounterEntity` (Rush, Squad Rush) | 0x01BF1678 | lives +0x84, bases left +0x9C; `BaseCount` data +0x94, `TeamId` data +0xD4, `StartingLifeCount` data +0xD8, `Attacker` data +0xDC (byte) |
//! | `ServerKillCounterEntity` (Squad Deathmatch) | 0x01BF1640 | kills +0x80, target +0x84; `TeamId` data +0x84 |
//! | `ServerCapturePointEntity` (flags) | 0x01BF3478 | owner +0x94, captured flag +0xAC (byte) |
//!
//! (An entity's data is at entity +0xC; offsets from spec BOT-GS-3, BOT-GS-4, BOT-GS-6, BOT-GS-8.)
//!
//! Not exposed, left `None`: the round clock (DICE's Conquest and Rush have none: GAME-TKT-3, GAME-RULES-1). An M-COM's
//! armed state comes from its arm / defuse interactions (round BOT-37, `crate::mcom_watch`). Squad Deathmatch's kills
//! and target are each squad's `score` / `score_target` (round BOT-12: the scoreboard shows them). Rush's attackers are
//! named (`attackers`, the life counter's `Attacker`). Hardcore is not read yet: the game's `Server.IsHardcore` has no
//! reader found (BOT-34 follow-up), so `hardcore` stays false and the bots keep the normal spot rules.

use std::collections::BTreeMap;

use nemesis_ai::{ChargeState, ModeState, ObjectiveState, Posture, TeamScore};
use nemesis_proto::{FactionId, ZoneId};

/// `ServerTicketCounterEntity`'s run-time type object (getType 0x66A1B0).
pub const TICKET_COUNTER_TYPEINFO: usize = 0x01BF_19F8;
/// `ServerLifeCounterEntity`'s run-time type object (getType 0x669550).
pub const LIFE_COUNTER_TYPEINFO: usize = 0x01BF_1678;
/// `ServerKillCounterEntity`'s run-time type object (getType 0x6693B0).
pub const KILL_COUNTER_TYPEINFO: usize = 0x01BF_1640;

/// Which mode counter a [`CounterRead`] came from.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum CounterKind {
    /// Conquest's ticket counter: `value` tickets, `start` the initial tickets.
    Tickets,
    /// Rush's life counter: `value` lives, `start` `StartingLifeCount`, the bases on the defenders' counter.
    Lives,
    /// Squad Deathmatch's kill counter: `value` kills, `start` the target.
    Kills,
}

/// One mode counter as the game holds it.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct CounterRead {
    pub kind: CounterKind,
    pub team: u16,
    pub value: f32,
    pub start: Option<f32>,
    /// The life counter's `Attacker` (Rush's attackers; false on every other counter).
    pub attacker: bool,
    /// The life counter's bases (stages) left (the defenders': `BaseCount` minus the stages taken).
    pub bases_left: Option<u32>,
    /// The life counter's `BaseCount`.
    pub base_count: Option<u32>,
}

/// One flag (a capture point that is not a team's base) as the game holds it.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct FlagRead {
    /// The bridge's zone id for it (the capture point's index in the iterator + 1, as `discover_live_capture_points`).
    pub zone_id: u32,
    pub owner: Option<u16>,
    pub captured: bool,
}

/// One M-COM (BFBC1: a Gold Rush crate) as the bridge knows it.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct McomRead {
    pub zone_id: u32,
    pub armed: bool,
    pub destroyed: bool,
}

/// The mode's entities read in one go (live, or a test's fake).
#[derive(Clone, PartialEq, Default, Debug)]
pub struct GameModeSnapshot {
    /// The era namespace (`bc2`, `vietnam`, `bc1`, `pacific`).
    pub era: String,
    pub counters: Vec<CounterRead>,
    pub flags: Vec<FlagRead>,
    /// Every capture point of the level, bases included.
    pub capture_points: u32,
    /// M-COMs in stage order (stage 1's first).
    pub mcoms: Vec<McomRead>,
}

/// The mode, told by its counters.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ModeKind {
    Conquest,
    /// BF1943's Coral Sea: ticket counters and one capture point (GAME-AS-1).
    AirSuperiority,
    Rush,
    SquadRush,
    SquadDeathmatch,
}

impl ModeKind {
    /// The mode's key (GAME-MODE-3's keys, but Rush and Squad Deathmatch by name).
    pub fn key(self) -> &'static str {
        match self {
            Self::Conquest => "conquest",
            Self::AirSuperiority => "airsuperiority",
            Self::Rush => "rush",
            Self::SquadRush => "squadrush",
            Self::SquadDeathmatch => "squaddeathmatch",
        }
    }
}

fn count_u32(v: f32) -> u32 {
    if v.is_finite() && v > 0.0 {
        v.round() as u32
    } else {
        0
    }
}

impl GameModeSnapshot {
    fn has(&self, kind: CounterKind) -> bool {
        self.counters.iter().any(|c| c.kind == kind)
    }

    /// The Rush defenders' life counter (the one without `Attacker`).
    pub fn defenders(&self) -> Option<&CounterRead> {
        self.counters
            .iter()
            .find(|c| c.kind == CounterKind::Lives && !c.attacker)
    }

    /// M-COMs per Rush stage ([`mcoms_per_stage`] with the defenders' counter).
    pub fn mcoms_per_stage(&self) -> u32 {
        let def = self.defenders();
        mcoms_per_stage(
            self.mcoms.len(),
            def.and_then(|d| d.base_count),
            def.and_then(|d| d.start),
        )
    }

    /// The mode its counters make (`None` before any counter is found).
    pub fn kind(&self) -> Option<ModeKind> {
        if self.has(CounterKind::Tickets) {
            Some(if self.era == "pacific" && self.capture_points == 1 {
                ModeKind::AirSuperiority
            } else {
                ModeKind::Conquest
            })
        } else if self.has(CounterKind::Lives) {
            Some(if self.mcoms_per_stage() == 1 {
                ModeKind::SquadRush
            } else {
                ModeKind::Rush
            })
        } else if self.has(CounterKind::Kills) {
            Some(ModeKind::SquadDeathmatch)
        } else {
            None
        }
    }

    /// The M-COMs left in this and the later stages: the defenders' bases left times the M-COMs a stage (at a
    /// stage's start exact; inside a stage it counts the stage's first M-COM down only when the stage ends).
    pub fn mcoms_left(&self) -> Option<u32> {
        self.defenders()
            .and_then(|d| d.bases_left)
            .map(|b| b.saturating_mul(self.mcoms_per_stage()))
    }
}

/// M-COMs per Rush stage: `mcoms` known M-COMs over the defenders' `BaseCount` when they divide evenly, else from the
/// defenders' starting lives (DICE's Squad Rush 1,000 with one M-COM a stage, Rush 1,500 with two: GAME-RUSH-3,
/// GAME-RUSH-8).
pub fn mcoms_per_stage(mcoms: usize, base_count: Option<u32>, defenders_start: Option<f32>) -> u32 {
    let bases = base_count.unwrap_or(0);
    let n = u32::try_from(mcoms).unwrap_or(0);
    if bases > 0 && n > 0 && n % bases == 0 {
        return n / bases;
    }
    match defenders_start {
        Some(lives) if lives <= 1000.0 => 1,
        _ => 2,
    }
}

/// How many of `total` M-COMs (in stage order) the bases left say are destroyed: every M-COM of the stages taken.
pub fn mcoms_destroyed(total: usize, mcoms_left: u32) -> usize {
    total.saturating_sub(mcoms_left as usize)
}

/// The commander's `ModeState` from a snapshot; `None` before the mode's counters are found.
pub fn mode_state(s: &GameModeSnapshot) -> Option<ModeState> {
    let kind = s.kind()?;
    let era = if s.era.is_empty() {
        "bc2"
    } else {
        s.era.as_str()
    };
    let mut st = ModeState {
        mode: format!("{era}/{}", kind.key()),
        ..ModeState::default()
    };
    match kind {
        ModeKind::Conquest | ModeKind::AirSuperiority => {
            for c in s.counters.iter().filter(|c| c.kind == CounterKind::Tickets) {
                let held = s
                    .flags
                    .iter()
                    .filter(|f| f.captured && f.owner == Some(c.team))
                    .count();
                st.set_team(TeamScore {
                    team: FactionId(c.team),
                    tickets: Some(count_u32(c.value)),
                    tickets_max: c.start.map(count_u32),
                    flags_held: Some(u32::try_from(held).unwrap_or(u32::MAX)),
                    ..TeamScore::default()
                });
            }
        }
        ModeKind::Rush | ModeKind::SquadRush => {
            // The HUD shows the attackers' tickets; the defenders' counter is not on it.
            for c in s.counters.iter().filter(|c| c.kind == CounterKind::Lives) {
                if c.attacker {
                    st.attackers = Some(FactionId(c.team));
                }
                st.set_team(if c.attacker {
                    TeamScore {
                        team: FactionId(c.team),
                        tickets: Some(count_u32(c.value)),
                        tickets_max: c.start.map(count_u32),
                        ..TeamScore::default()
                    }
                } else {
                    TeamScore {
                        team: FactionId(c.team),
                        ..TeamScore::default()
                    }
                });
            }
            let destroyed = s
                .mcoms_left()
                .map_or(0, |left| mcoms_destroyed(s.mcoms.len(), left));
            for (i, m) in s.mcoms.iter().enumerate() {
                let charge = if m.destroyed || i < destroyed {
                    ChargeState::Destroyed
                } else if m.armed {
                    ChargeState::Armed
                } else {
                    ChargeState::None
                };
                st.set_objective(ObjectiveState {
                    zone: ZoneId(m.zone_id),
                    charge,
                });
            }
            st.objectives_remaining = s.mcoms_left().or_else(|| {
                (!s.mcoms.is_empty()).then(|| {
                    u32::try_from(s.mcoms.iter().filter(|m| !m.destroyed).count())
                        .unwrap_or(u32::MAX)
                })
            });
        }
        ModeKind::SquadDeathmatch => {
            // Each squad's kills and the target, as the scoreboard shows them (round BOT-12).
            for c in s.counters.iter().filter(|c| c.kind == CounterKind::Kills) {
                st.set_team(TeamScore {
                    team: FactionId(c.team),
                    score: Some(count_u32(c.value)),
                    score_target: c.start.map(count_u32).filter(|t| *t > 0),
                    ..TeamScore::default()
                });
            }
        }
    }
    Some(st)
}

/// The teams' last logged postures, to log a change once.
#[derive(Default, Debug)]
pub struct PostureWatch {
    last: BTreeMap<u16, Posture>,
}

impl PostureWatch {
    /// `team`'s last logged posture (Normal before the first).
    #[must_use]
    pub fn last(&self, team: u16) -> Posture {
        self.last.get(&team).copied().unwrap_or(Posture::Normal)
    }

    /// Records `team`'s posture; the log line when it changed (the first report of a team counts as a change from
    /// Normal only when it is not Normal).
    pub fn observe(
        &mut self,
        team: u16,
        posture: Posture,
        mode: Option<&ModeState>,
    ) -> Option<String> {
        let before = self.last.insert(team, posture).unwrap_or(Posture::Normal);
        if before == posture {
            return None;
        }
        let score = mode.and_then(|m| m.team(FactionId(team)));
        Some(format!(
            "opfor_nemesis: team {team} commander posture {before:?} -> {posture:?} (mode {}, tickets {:?}/{:?}, flags {:?}, objectives left {:?})",
            mode.map_or("-", |m| m.mode.as_str()),
            score.and_then(|t| t.tickets),
            score.and_then(|t| t.tickets_max),
            score.and_then(|t| t.flags_held),
            mode.and_then(|m| m.objectives_remaining),
        ))
    }
}

/// One log line with the mode state as read: objectives left, the M-COMs' charge states (destroyed / armed of all)
/// and each team's tickets and flags (round HOST-11-LIVE).
#[must_use]
pub fn describe(st: &ModeState) -> String {
    let count = |c: ChargeState| st.objectives.iter().filter(|o| o.charge == c).count();
    let teams: Vec<String> = st
        .teams
        .iter()
        .map(|t| {
            format!(
                "team {} tickets {:?}/{:?} flags {:?} score {:?}/{:?}",
                t.team.0, t.tickets, t.tickets_max, t.flags_held, t.score, t.score_target
            )
        })
        .collect();
    format!(
        "opfor_nemesis: mode state read: {} objectives left {:?}, M-COMs destroyed {} armed {} of {}; {}",
        st.mode,
        st.objectives_remaining,
        count(ChargeState::Destroyed),
        count(ChargeState::Armed),
        st.objectives.len(),
        teams.join("; ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tickets(team: u16, value: f32, start: f32) -> CounterRead {
        CounterRead {
            kind: CounterKind::Tickets,
            team,
            value,
            start: Some(start),
            attacker: false,
            bases_left: None,
            base_count: None,
        }
    }

    fn lives(
        team: u16,
        value: f32,
        start: f32,
        attacker: bool,
        bases: Option<(u32, u32)>,
    ) -> CounterRead {
        CounterRead {
            kind: CounterKind::Lives,
            team,
            value,
            start: Some(start),
            attacker,
            bases_left: bases.map(|b| b.0),
            base_count: bases.map(|b| b.1),
        }
    }

    fn flag(zone_id: u32, owner: Option<u16>, captured: bool) -> FlagRead {
        FlagRead {
            zone_id,
            owner,
            captured,
        }
    }

    fn mcoms(n: u32) -> Vec<McomRead> {
        (0..n)
            .map(|i| McomRead {
                zone_id: 100 + i,
                armed: false,
                destroyed: false,
            })
            .collect()
    }

    #[test]
    fn no_counters_no_mode_state() {
        let s = GameModeSnapshot {
            era: "bc2".into(),
            ..GameModeSnapshot::default()
        };
        assert_eq!(s.kind(), None);
        assert_eq!(mode_state(&s), None);
    }

    #[test]
    fn bc2_conquest_tickets_start_and_flags_held() {
        let s = GameModeSnapshot {
            era: "bc2".into(),
            counters: vec![tickets(2, 143.4, 200.0), tickets(1, 61.0, 200.0)],
            flags: vec![
                flag(2, Some(1), true),
                flag(3, Some(2), true),
                flag(4, Some(2), true),
                flag(5, Some(1), false), // being taken: not held
            ],
            capture_points: 6,
            mcoms: Vec::new(),
        };
        let st = mode_state(&s).expect("conquest");
        assert_eq!(st.mode, "bc2/conquest");
        assert_eq!(
            st.teams,
            vec![
                TeamScore {
                    team: FactionId(1),
                    tickets: Some(61),
                    tickets_max: Some(200),
                    flags_held: Some(1),
                    ..TeamScore::default()
                },
                TeamScore {
                    team: FactionId(2),
                    tickets: Some(143),
                    tickets_max: Some(200),
                    flags_held: Some(2),
                    ..TeamScore::default()
                },
            ]
        );
        assert_eq!(st.time_left_s, None);
        assert!(st.objectives.is_empty());
        assert_eq!(st.objectives_remaining, None);
    }

    #[test]
    fn bf1943_conquest_and_air_superiority() {
        let mut s = GameModeSnapshot {
            era: "pacific".into(),
            counters: vec![tickets(1, 130.0, 130.0), tickets(2, -0.2, 130.0)],
            flags: vec![flag(1, Some(1), true)],
            capture_points: 7,
            mcoms: Vec::new(),
        };
        let st = mode_state(&s).unwrap();
        assert_eq!(st.mode, "pacific/conquest");
        assert_eq!(
            st.team(FactionId(2)).unwrap().tickets,
            Some(0),
            "below zero reads as none left"
        );
        s.capture_points = 1;
        let st = mode_state(&s).unwrap();
        assert_eq!(st.mode, "pacific/airsuperiority");
        assert_eq!(st.team(FactionId(1)).unwrap().flags_held, Some(1));
    }

    #[test]
    fn bc2_rush_attacker_tickets_charges_and_objectives_left() {
        // 4 stages of 2 M-COMs; stage 1 taken (3 bases left); one M-COM of stage 2 armed per the side-file
        let mut m = mcoms(8);
        m[3].armed = true;
        let s = GameModeSnapshot {
            era: "bc2".into(),
            counters: vec![
                lives(1, 64.0, 100.0, true, Some((0, 0))),
                lives(2, 1488.0, 1500.0, false, Some((3, 4))),
            ],
            flags: Vec::new(),
            capture_points: 9,
            mcoms: m,
        };
        assert_eq!(s.mcoms_per_stage(), 2);
        let st = mode_state(&s).unwrap();
        assert_eq!(st.mode, "bc2/rush");
        assert_eq!(
            st.attackers,
            Some(FactionId(1)),
            "the life counter names the attackers"
        );
        assert_eq!(
            st.team(FactionId(1)),
            Some(&TeamScore {
                team: FactionId(1),
                tickets: Some(64),
                tickets_max: Some(100),
                flags_held: None,
                ..TeamScore::default()
            })
        );
        assert_eq!(
            st.team(FactionId(2)),
            Some(&TeamScore {
                team: FactionId(2),
                ..TeamScore::default()
            }),
            "the defenders' lives are not on the HUD"
        );
        assert_eq!(st.charge(ZoneId(100)), ChargeState::Destroyed);
        assert_eq!(st.charge(ZoneId(101)), ChargeState::Destroyed);
        assert_eq!(st.charge(ZoneId(102)), ChargeState::None);
        assert_eq!(st.charge(ZoneId(103)), ChargeState::Armed);
        assert_eq!(st.objectives.len(), 8);
        assert_eq!(st.objectives_remaining, Some(6));
        assert_eq!(st.time_left_s, None);
    }

    #[test]
    fn bc1_gold_rush_crates_without_a_side_file() {
        // BFBC1's Gold Rush runs on the same life counters; without the side-file no crate is listed, the count of
        // crates left still comes from the bases (75 attacker lives: GAME-RUSH-8)
        let s = GameModeSnapshot {
            era: "bc1".into(),
            counters: vec![
                lives(1, 75.0, 75.0, true, None),
                lives(2, 1500.0, 1500.0, false, Some((5, 5))),
            ],
            ..GameModeSnapshot::default()
        };
        let st = mode_state(&s).unwrap();
        assert_eq!(st.mode, "bc1/rush");
        assert!(st.objectives.is_empty());
        assert_eq!(st.objectives_remaining, Some(10));
    }

    #[test]
    fn squad_rush_last_mcom_is_the_last_objective() {
        let s = GameModeSnapshot {
            era: "vietnam".into(),
            counters: vec![
                lives(1, 9.0, 20.0, true, None),
                lives(2, 990.0, 1000.0, false, Some((1, 2))),
            ],
            mcoms: mcoms(2),
            ..GameModeSnapshot::default()
        };
        assert_eq!(s.mcoms_per_stage(), 1);
        let st = mode_state(&s).unwrap();
        assert_eq!(st.mode, "vietnam/squadrush");
        assert_eq!(st.objectives_remaining, Some(1));
        assert_eq!(st.charge(ZoneId(100)), ChargeState::Destroyed);
        assert_eq!(st.charge(ZoneId(101)), ChargeState::None);
        // the last objective puts both sides all in
        let p = nemesis_ai::posture(
            FactionId(2),
            Some(&st),
            &nemesis_ai::CommanderConfig::default(),
        );
        assert_eq!(p, Posture::AllIn);
    }

    #[test]
    fn squad_deathmatch_reports_each_squads_kills_and_the_target() {
        let s = GameModeSnapshot {
            era: "bc2".into(),
            counters: (1..=4)
                .map(|t| CounterRead {
                    kind: CounterKind::Kills,
                    team: t,
                    value: 12.0,
                    start: Some(50.0),
                    attacker: false,
                    bases_left: None,
                    base_count: None,
                })
                .collect(),
            ..GameModeSnapshot::default()
        };
        let st = mode_state(&s).unwrap();
        assert_eq!(st.mode, "bc2/squaddeathmatch");
        assert_eq!(st.teams.len(), 4);
        assert!(
            st.teams
                .iter()
                .all(|t| t.score == Some(12) && t.score_target == Some(50) && t.tickets.is_none())
        );
        assert_eq!(st.attackers, None);
        let p = nemesis_ai::mode_profile(
            Some(&st),
            FactionId(3),
            &nemesis_ai::CommanderConfig::default(),
        );
        assert!(p.hunt);
        assert!(st.objectives.is_empty());
        assert_eq!(st.objectives_remaining, None);
    }

    #[test]
    fn posture_changes_are_logged_once() {
        let mut w = PostureWatch::default();
        assert_eq!(w.observe(1, Posture::Normal, None), None);
        let st = ModeState {
            mode: "bc2/conquest".into(),
            ..ModeState::default()
        };
        let line = w
            .observe(1, Posture::Cautious, Some(&st))
            .expect("a change");
        assert!(
            line.contains("team 1 commander posture Normal -> Cautious"),
            "{line}"
        );
        assert!(line.contains("bc2/conquest"), "{line}");
        assert_eq!(w.observe(1, Posture::Cautious, Some(&st)), None);
        assert!(w.observe(2, Posture::AllIn, None).is_some());
    }

    #[test]
    fn describe_names_objectives_charges_and_team_scores() {
        let st = ModeState {
            mode: "bc2/rush".into(),
            attackers: None,
            hardcore: false,
            teams: vec![TeamScore {
                team: FactionId(1),
                tickets: Some(75),
                tickets_max: Some(75),
                flags_held: None,
                ..TeamScore::default()
            }],
            time_left_s: None,
            objectives: vec![
                ObjectiveState {
                    zone: ZoneId(1),
                    charge: ChargeState::None,
                },
                ObjectiveState {
                    zone: ZoneId(2),
                    charge: ChargeState::Destroyed,
                },
            ],
            objectives_remaining: Some(7),
        };
        let line = describe(&st);
        assert!(line.contains("bc2/rush objectives left Some(7)"), "{line}");
        assert!(line.contains("M-COMs destroyed 1 armed 0 of 2"), "{line}");
        assert!(
            line.contains("team 1 tickets Some(75)/Some(75) flags None"),
            "{line}"
        );
    }
}
