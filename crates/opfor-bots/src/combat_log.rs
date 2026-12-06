//! The bots' combat record (round BOT-38): why each player died, kills per minute, and each bot's fight state, for
//! live runs (`[dev] bot_combat_log = <seconds>`, off by default).
//!
//! - **Deaths.** Every player's alive -> dead step (both teams, humans too) becomes one `bot_death` line with its
//!   cause. The game says who killed whom (the player-killed handler `0x0086_DC90`: victim, killer). A player whose
//!   combat area's countdown (`0x0072_9AB0`) was about to run out is killed by the area (`0x0071_27A0`, scored as a
//!   self-kill, `KILL_MSG_DEATH`); the host notes it from the area's list of players outside it. A self-kill the game
//!   does not explain is classed by the player's last seconds: in or just out of a vehicle, a fall, or the bot's own
//!   grenade or gadget.
//! - **Kills per minute.** One `combat_minute` line per minute of match: deaths by cause and the teams' tickets.
//! - **Fight state.** Every `N` seconds one `bot_combat` line per bot (`opfor_nemesis`): what it knows (contacts,
//!   visible ones), what it does (intent, fire commands) and, for the diagnosis only, the nearest live enemy. Nothing
//!   in this module feeds a bot's decisions.

use std::collections::{BTreeMap, VecDeque};

/// Why a player died.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeathCause {
    /// Killed by the combat area's countdown (outside the area for its `TimeToReturn`).
    CombatArea,
    /// Killed by a player of another team.
    Enemy,
    /// Killed by another player of the same team.
    TeamKill,
    /// A self-kill in, or within [`VEHICLE_WINDOW_S`] of leaving, a vehicle.
    Vehicle,
    /// A self-kill after a drop of at least [`FALL_DROP_M`] within [`TRACE_S`].
    Fall,
    /// A self-kill within [`EXPLOSIVE_WINDOW_S`] of the bot's own grenade or gadget.
    OwnExplosive,
    /// A self-kill nothing above explains.
    SelfOther,
    /// No report from the game at all.
    Unknown,
}

impl DeathCause {
    /// The name used in the log lines.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::CombatArea => "combat_area",
            Self::Enemy => "enemy",
            Self::TeamKill => "team_kill",
            Self::Vehicle => "vehicle",
            Self::Fall => "fall",
            Self::OwnExplosive => "own_explosive",
            Self::SelfOther => "self_other",
            Self::Unknown => "unknown",
        }
    }

    /// Whether the player died by their own hand (anything but another player's kill).
    #[must_use]
    pub fn is_own_death(self) -> bool {
        !matches!(self, Self::Enemy | Self::TeamKill)
    }
}

/// Seconds of height and vehicle history kept per player.
pub const TRACE_S: f32 = 4.0;
/// A drop this large within [`TRACE_S`] makes a self-kill a fall, metres.
pub const FALL_DROP_M: f32 = 8.0;
/// A self-kill this soon after leaving a vehicle is the vehicle's, seconds.
pub const VEHICLE_WINDOW_S: f32 = 3.0;
/// A self-kill this soon after the bot's own grenade or gadget is the explosive's, seconds.
pub const EXPLOSIVE_WINDOW_S: f32 = 6.0;
/// The game's reports wait this long for the alive -> dead step, seconds.
const REPORT_TTL_S: f32 = 3.0;

/// The game's kill report: the killer as the handler named it (`None`: no killer or the victim itself).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct KillReport {
    pub killer_pid: Option<u32>,
    pub killer_team: Option<u16>,
}

/// One player's last seconds.
#[derive(Clone, Debug, Default)]
struct LifeTrace {
    /// (time, height, in a vehicle).
    samples: VecDeque<(f32, f32, bool)>,
    last_vehicle_t: Option<f32>,
    last_explosive_t: Option<f32>,
}

impl LifeTrace {
    fn push(&mut self, t: f32, height: Option<f32>, in_vehicle: bool) {
        if in_vehicle {
            self.last_vehicle_t = Some(t);
        }
        if let Some(h) = height.filter(|h| h.is_finite()) {
            self.samples.push_back((t, h, in_vehicle));
        }
        while self.samples.front().is_some_and(|s| t - s.0 > TRACE_S) {
            self.samples.pop_front();
        }
    }

    /// The largest drop from an earlier sample to the last one, metres.
    fn drop_m(&self) -> f32 {
        let Some(&(_, last, _)) = self.samples.back() else {
            return 0.0;
        };
        self.samples.iter().map(|s| s.1 - last).fold(0.0, f32::max)
    }
}

/// One death.
#[derive(Clone, Debug, PartialEq)]
pub struct DeathRecord {
    pub t: f32,
    pub pid: u32,
    pub team: u16,
    pub bot: bool,
    pub cause: DeathCause,
    pub killer_pid: Option<u32>,
    pub pos: Option<[f32; 3]>,
    pub drop_m: f32,
}

impl DeathRecord {
    /// The `bot_death` log line (JSON).
    #[must_use]
    pub fn line(&self) -> String {
        let pos = self.pos.map_or("null".to_string(), |p| {
            format!("[{:.1},{:.1},{:.1}]", p[0], p[1], p[2])
        });
        let killer = self
            .killer_pid
            .map_or("null".to_string(), |k| k.to_string());
        format!(
            "{{\"ev\":\"bot_death\",\"t\":{:.1},\"pid\":{},\"team\":{},\"bot\":{},\"cause\":\"{}\",\"killer\":{killer},\"pos\":{pos},\"drop_m\":{:.1}}}",
            self.t,
            self.pid,
            self.team,
            self.bot,
            self.cause.name(),
            self.drop_m
        )
    }
}

/// Classifies one death from the game's reports and the player's last seconds.
#[must_use]
pub fn classify(
    victim_pid: u32,
    victim_team: u16,
    report: Option<KillReport>,
    combat_area: bool,
    in_vehicle_recently: bool,
    drop_m: f32,
    explosive_recently: bool,
) -> DeathCause {
    let killed_by_other = report.is_some_and(|r| r.killer_pid.is_some_and(|k| k != victim_pid));
    if combat_area && !killed_by_other {
        return DeathCause::CombatArea;
    }
    let Some(r) = report else {
        return DeathCause::Unknown;
    };
    if r.killer_pid.is_some_and(|k| k != victim_pid) {
        return if r.killer_team == Some(victim_team) {
            DeathCause::TeamKill
        } else {
            DeathCause::Enemy
        };
    }
    if in_vehicle_recently {
        DeathCause::Vehicle
    } else if drop_m >= FALL_DROP_M {
        DeathCause::Fall
    } else if explosive_recently {
        DeathCause::OwnExplosive
    } else {
        DeathCause::SelfOther
    }
}

/// The match's death record and per-minute counts.
#[derive(Debug, Default)]
pub struct CombatLog {
    traces: BTreeMap<u32, LifeTrace>,
    alive: BTreeMap<u32, bool>,
    last_pos: BTreeMap<u32, [f32; 3]>,
    reports: BTreeMap<u32, (KillReport, f32)>,
    area_kills: BTreeMap<u32, f32>,
    /// Deaths of the current minute by cause.
    minute: BTreeMap<DeathCause, u32>,
    minute_index: u32,
    /// The whole match's deaths by cause.
    total: BTreeMap<DeathCause, u32>,
    started_t: Option<f32>,
}

impl CombatLog {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The game's kill report for `victim_pid` (the player-killed handler).
    pub fn note_kill(&mut self, t: f32, victim_pid: u32, report: KillReport) {
        self.reports.insert(victim_pid, (report, t));
    }

    /// The combat area killed `pid`.
    pub fn note_combat_area(&mut self, t: f32, pid: u32) {
        self.area_kills.insert(pid, t);
    }

    /// The bot threw a grenade or used a gadget.
    pub fn note_explosive(&mut self, t: f32, pid: u32) {
        self.traces.entry(pid).or_default().last_explosive_t = Some(t);
    }

    /// One observation of a player; returns the death when it died since the last one.
    #[allow(clippy::too_many_arguments)]
    pub fn observe(
        &mut self,
        t: f32,
        pid: u32,
        team: u16,
        bot: bool,
        alive: bool,
        pos: Option<[f32; 3]>,
        in_vehicle: bool,
    ) -> Option<DeathRecord> {
        self.started_t.get_or_insert(t);
        self.reports.retain(|_, r| t - r.1 <= REPORT_TTL_S);
        self.area_kills.retain(|_, at| t - *at <= REPORT_TTL_S);
        let was_alive = self.alive.insert(pid, alive).unwrap_or(false);
        if alive {
            self.traces
                .entry(pid)
                .or_default()
                .push(t, pos.map(|p| p[1]), in_vehicle);
            if let Some(p) = pos {
                self.last_pos.insert(pid, p);
            }
            return None;
        }
        if !was_alive {
            return None;
        }
        let trace = self.traces.remove(&pid).unwrap_or_default();
        let report = self.reports.remove(&pid).map(|r| r.0);
        let area = self.area_kills.remove(&pid).is_some();
        let recent = |at: Option<f32>, window: f32| at.is_some_and(|a| t - a <= window);
        let drop_m = trace.drop_m();
        let cause = classify(
            pid,
            team,
            report,
            area,
            recent(trace.last_vehicle_t, VEHICLE_WINDOW_S),
            drop_m,
            recent(trace.last_explosive_t, EXPLOSIVE_WINDOW_S),
        );
        *self.minute.entry(cause).or_insert(0) += 1;
        *self.total.entry(cause).or_insert(0) += 1;
        Some(DeathRecord {
            t,
            pid,
            team,
            bot,
            cause,
            killer_pid: report.and_then(|r| r.killer_pid).filter(|k| *k != pid),
            pos: self.last_pos.get(&pid).copied(),
            drop_m,
        })
    }

    /// Whether a minute of match has passed since the last `combat_minute` line.
    #[must_use]
    pub fn minute_due(&self, t: f32) -> bool {
        self.started_t
            .is_some_and(|start| ((t - start) / 60.0).floor().max(0.0) as u32 > self.minute_index)
    }

    /// The `combat_minute` line once a minute of match has passed since the last one (`tickets`: teams 1 and 2).
    pub fn minute_line(&mut self, t: f32, tickets: [i32; 2]) -> Option<String> {
        let start = self.started_t?;
        let index = ((t - start) / 60.0).floor().max(0.0) as u32;
        if index <= self.minute_index {
            return None;
        }
        let line = format!(
            "{{\"ev\":\"combat_minute\",\"min\":{},\"t\":{:.0},\"deaths\":{},\"enemy_kills\":{},\"own_deaths\":{},\"by_cause\":{},\"total\":{},\"tickets\":[{},{}]}}",
            self.minute_index + 1,
            t,
            self.minute.values().sum::<u32>(),
            self.minute.get(&DeathCause::Enemy).copied().unwrap_or(0),
            self.minute
                .iter()
                .filter(|(c, _)| c.is_own_death())
                .map(|(_, n)| n)
                .sum::<u32>(),
            cause_map(&self.minute),
            cause_map(&self.total),
            tickets[0],
            tickets[1]
        );
        self.minute.clear();
        self.minute_index = index;
        Some(line)
    }
}

fn cause_map(m: &BTreeMap<DeathCause, u32>) -> String {
    let body: Vec<String> = m
        .iter()
        .map(|(c, n)| format!("\"{}\":{n}", c.name()))
        .collect();
    format!("{{{}}}", body.join(","))
}

/// One bot's fight counters between two `bot_combat` lines.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct FireCounters {
    /// Frames the bot was told to fire.
    pub commanded: u32,
    /// Frames the game's input state read back a fire level.
    pub seen: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(killer: Option<u32>, team: Option<u16>) -> Option<KillReport> {
        Some(KillReport {
            killer_pid: killer,
            killer_team: team,
        })
    }

    #[test]
    fn classifies_kills_by_the_game_reports_first() {
        assert_eq!(
            classify(3, 1, report(Some(4), Some(2)), false, true, 20.0, true),
            DeathCause::Enemy
        );
        assert_eq!(
            classify(3, 1, report(Some(5), Some(1)), false, false, 0.0, false),
            DeathCause::TeamKill
        );
        // the combat area's kill is a self-kill to the game; the area hook names it
        assert_eq!(
            classify(3, 1, report(Some(3), Some(1)), true, false, 0.0, false),
            DeathCause::CombatArea
        );
        assert_eq!(
            classify(3, 1, None, false, false, 0.0, false),
            DeathCause::Unknown
        );
    }

    #[test]
    fn classifies_self_kills_by_the_last_seconds() {
        let own = report(Some(3), Some(1));
        assert_eq!(
            classify(3, 1, own, false, true, 30.0, true),
            DeathCause::Vehicle
        );
        assert_eq!(
            classify(3, 1, own, false, false, 12.0, true),
            DeathCause::Fall
        );
        assert_eq!(
            classify(3, 1, own, false, false, 2.0, true),
            DeathCause::OwnExplosive
        );
        assert_eq!(
            classify(3, 1, report(None, None), false, false, 2.0, false),
            DeathCause::SelfOther
        );
    }

    #[test]
    fn a_death_is_one_record_with_the_reports_of_its_moment() {
        let mut log = CombatLog::new();
        assert!(
            log.observe(0.0, 7, 1, true, true, Some([0.0, 50.0, 0.0]), false)
                .is_none()
        );
        assert!(
            log.observe(1.0, 7, 1, true, true, Some([0.0, 30.0, 0.0]), false)
                .is_none()
        );
        log.note_kill(
            1.5,
            7,
            KillReport {
                killer_pid: Some(7),
                killer_team: Some(1),
            },
        );
        let d = log
            .observe(2.0, 7, 1, true, false, None, false)
            .expect("death");
        assert_eq!(
            (d.cause, d.killer_pid, d.drop_m),
            (DeathCause::Fall, None, 20.0)
        );
        assert_eq!(d.pos, Some([0.0, 30.0, 0.0]));
        assert!(d.line().contains("\"cause\":\"fall\""));
        // dead stays dead: no second record
        assert!(log.observe(3.0, 7, 1, true, false, None, false).is_none());
        // a stale report (older than the TTL) is not used for the next life's death
        log.note_combat_area(4.0, 7);
        assert!(
            log.observe(5.0, 7, 1, true, true, Some([0.0, 30.0, 0.0]), false)
                .is_none()
        );
        let d = log
            .observe(9.0, 7, 1, true, false, None, false)
            .expect("death");
        assert_eq!(d.cause, DeathCause::Unknown);
    }

    #[test]
    fn explosives_and_vehicles_mark_the_trace() {
        let mut log = CombatLog::new();
        log.observe(0.0, 2, 2, true, true, Some([0.0, 10.0, 0.0]), true);
        log.observe(1.0, 2, 2, true, true, Some([0.0, 10.0, 0.0]), false);
        log.note_kill(
            2.0,
            2,
            KillReport {
                killer_pid: None,
                killer_team: None,
            },
        );
        assert_eq!(
            log.observe(2.5, 2, 2, true, false, None, false)
                .map(|d| d.cause),
            Some(DeathCause::Vehicle)
        );
        log.observe(10.0, 2, 2, true, true, Some([0.0, 10.0, 0.0]), false);
        log.note_explosive(11.0, 2);
        log.note_kill(
            12.0,
            2,
            KillReport {
                killer_pid: Some(2),
                killer_team: Some(2),
            },
        );
        assert_eq!(
            log.observe(12.5, 2, 2, true, false, None, false)
                .map(|d| d.cause),
            Some(DeathCause::OwnExplosive)
        );
    }

    #[test]
    fn minute_lines_count_each_minute_once() {
        let mut log = CombatLog::new();
        log.observe(0.0, 1, 1, true, true, Some([0.0; 3]), false);
        log.note_kill(
            10.0,
            1,
            KillReport {
                killer_pid: Some(9),
                killer_team: Some(2),
            },
        );
        log.observe(10.0, 1, 1, true, false, None, false);
        assert!(!log.minute_due(30.0) && log.minute_line(30.0, [250, 250]).is_none());
        assert!(log.minute_due(61.0));
        let line = log.minute_line(61.0, [249, 250]).expect("minute 1");
        assert!(
            line.contains("\"min\":1")
                && line.contains("\"enemy_kills\":1")
                && line.contains("\"own_deaths\":0")
        );
        assert!(line.contains("\"tickets\":[249,250]"));
        assert!(log.minute_line(70.0, [249, 250]).is_none());
        let line = log.minute_line(121.0, [249, 250]).expect("minute 2");
        assert!(line.contains("\"deaths\":0") && line.contains("\"total\":{\"enemy\":1}"));
    }

    #[test]
    fn an_enemy_kill_in_the_last_seconds_of_the_countdown_is_the_enemys() {
        let by = |k: u32, team: u16| {
            Some(KillReport {
                killer_pid: Some(k),
                killer_team: Some(team),
            })
        };
        assert_eq!(
            classify(1, 1, by(5, 2), true, false, 0.0, false),
            DeathCause::Enemy
        );
        assert_eq!(
            classify(1, 1, by(1, 1), true, false, 0.0, false),
            DeathCause::CombatArea
        );
        assert_eq!(
            classify(1, 1, None, true, false, 0.0, false),
            DeathCause::CombatArea
        );
    }
}
