//! The bots' team balance (round BOT-JOIN-1, design BOT-JOIN-0): one rule for how many bots each team holds, when
//! a bot joins, which bot leaves, and when a bot may deploy. Pure: it reads a plain snapshot and returns actions;
//! the live driver in `opfor_nemesis` reads the game and carries the actions out through the engine's own join
//! (0x56D980) and leave (0x572CB0 -> 0x865F60 -> 0x55BC60) paths.
//!
//! What it follows of BFBC2 (BOT-JOIN-RE, `_rounds/bot-join-1/re.json`):
//! - **Team caps** are the level's cap table (0x01505054, one 8-byte entry per team, `[0]` neutral; DICE's data: 16
//!   for Conquest / Rush, 4 for the squad modes). Bots count against it exactly like humans.
//! - **The switch check** (0x56DA60 with `Server.AutoBalance`, on by default and set by nothing) refuses a switch
//!   when the old team would not be bigger than the new one (reason 0, the "too many players" text), when the new
//!   team is full (reason 3), within 20 s of the last switch (reason 1), and while a team is at 10 % tickets or less
//!   (reason 2). The rule keeps `|team1 - team2| <= 1`, so DICE's auto-balance pass never fires.
//! - **No warm-up phase:** a BFBC2 round runs from the level load; the only pre-round element is the start hold
//!   (`LevelDescription.StartDelayTime`, 15 s in every MP level): nobody deploys in the first 15 s. The bots fill the
//!   server inside that hold, like players joining a fresh server, and deploy when it ends.
//! - **Respawn delay** `HumanPlayerEntityData.PlayerKilledDelay` = 15 s in every MP level (the human's "YOU CAN SPAWN
//!   IN" countdown); bots wait the same.
//!
//! Switch room: until the switch hook (BOT-JOIN-2) exists, [`SwitchRoom::Headroom`] keeps one free slot on the team
//! a human's switch goes to (the next team, when no human is on it), so DICE's own check lets the human's switch through (16 vs 15 passes reason 0 and 3); after
//! the switch the team the human left becomes the one with the free slot, with no kick. [`SwitchRoom::MakeRoom`]
//! (the user's ruling D1, for the hook) fills every team and makes room on demand: [`TeamBalance::make_room`] picks
//! the bot that leaves, a dead one first, and the team the human left is refilled after
//! [`BalanceConfig::refill_delay_s`].

use std::collections::BTreeMap;

/// The cap a team gets when the level's cap table is not readable (DICE's 32-player levels).
pub const DEFAULT_CAP: u32 = 16;
/// Teams the balance handles at most (Squad Deathmatch has four).
pub const MAX_TEAMS: usize = 4;
/// Failed joins in a row after which the balance pauses its joins (review S6: a pause, never a stop for the level).
pub const MAX_JOIN_FAILURES: u32 = 3;
/// The first pause after [`MAX_JOIN_FAILURES`] refusals; each further pause doubles, up to [`JOIN_BACKOFF_MAX_S`].
pub const JOIN_BACKOFF_S: f32 = 30.0;
pub const JOIN_BACKOFF_MAX_S: f32 = 240.0;
/// The shortest fill window: a human placed late (near or after the start hold's end) still sees the bots arrive
/// over a few seconds, not all in one frame.
pub const MIN_FILL_WINDOW_S: f32 = 3.0;

/// When the bots join (`[dev] bot_join`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinMode {
    /// Spread over [`BalanceConfig::fill_window_s`] after the human is placed, like a filling server (D2).
    Dynamic,
    /// All at once when the human is placed (for comparison).
    AtStart,
}

/// How a human's team switch gets a free slot (`[dev] bot_switch_room`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchRoom {
    /// One free slot on the team a human's switch goes to; works with DICE's check alone (no hook).
    Headroom,
    /// Every team full; the switch hook asks [`TeamBalance::make_room`] (D1).
    MakeRoom,
}

/// The balance's settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceConfig {
    /// Bots wanted (`[dev] nemesis_bots`, at most 31).
    pub bots: u32,
    /// Teams used (1..=4; 0 = every team of the cap table).
    pub team_count: u16,
    pub join: JoinMode,
    /// Seconds from the human's placement by which every bot has joined (inside the start hold).
    pub fill_window_s: f32,
    /// Seconds after a bot left (or a human switched away) before a replacement joins.
    pub refill_delay_s: f32,
    /// A living bot may leave when no dead one can (D1).
    pub remove_alive: bool,
    pub switch_room: SwitchRoom,
    /// The level's start hold (`LevelDescription.StartDelayTime`).
    pub start_delay_s: f32,
    /// The respawn delay (`HumanPlayerEntityData.PlayerKilledDelay`).
    pub respawn_delay_s: f32,
    /// A joining bot's time at the deploy screen (picking a kit).
    pub deploy_s: f32,
    /// Seeds the join pacing's jitter (the roster's match counter: the same match fills the same way).
    pub seed: u64,
    /// A live test aid (`[dev] bot_leave_test_s`, 0 = off): seconds after the fill's start at which the driver makes
    /// one bot leave (and again every 60 s, three times), to prove the leave path and the refill unattended.
    pub leave_test_s: f32,
}

impl Default for BalanceConfig {
    fn default() -> Self {
        Self {
            bots: 0,
            team_count: 0,
            join: JoinMode::Dynamic,
            fill_window_s: 12.0,
            refill_delay_s: 3.0,
            remove_alive: true,
            switch_room: SwitchRoom::Headroom,
            start_delay_s: 15.0,
            respawn_delay_s: 15.0,
            deploy_s: 2.0,
            seed: 0,
            leave_test_s: 0.0,
        }
    }
}

/// One player in the server's list, in the list's order (the newest join last).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    /// The player's key (its `ServerPlayer` address live).
    pub key: usize,
    /// Its engine team (`+0xA8`; 0 = none yet).
    pub team: u16,
    /// One of our bots.
    pub bot: bool,
    pub alive: bool,
    pub in_vehicle: bool,
    /// Arming, defusing or capturing (an objective it should finish).
    pub on_objective: bool,
    /// In a human's squad.
    pub human_squadmate: bool,
    /// Metres to the nearest living enemy (`None`: none known).
    pub enemy_dist: Option<f32>,
    /// A bot whose leave faulted in the engine (review S1): it still holds its slot, but never leaves or deploys.
    pub stuck: bool,
}

/// What the balance sees at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Snapshot<'a> {
    pub now_s: f32,
    /// The level's key (a new key starts the level over).
    pub level: usize,
    /// When the level was first seen (the server's first player update on it): the start hold
    /// (`LevelDescription.StartDelayTime`) runs from here, not from the human's placement (review S2).
    pub level_since_s: f32,
    pub members: &'a [Member],
    /// The cap table, indexed by team (`[0]` neutral); empty when unreadable.
    pub caps: &'a [u32],
    /// Start without a placed human (the spawn gate's timeout: no human ServerPlayer joined).
    pub force_start: bool,
    /// The player whose update is running: it never leaves in this step (the engine still uses it).
    pub exclude: usize,
}

/// Why a bot leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaveWhy {
    /// Its team holds more bots than its target (a human joined it, the caps changed).
    OverTarget,
    /// A human switches to its team (D1; the switch hook of round BOT-JOIN-2).
    #[allow(dead_code)]
    MakeRoom,
}

impl LeaveWhy {
    pub fn key(self) -> &'static str {
        match self {
            Self::OverTarget => "over_target",
            Self::MakeRoom => "make_room",
        }
    }
}

/// What the driver does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// A new bot joins `team`.
    Join { team: u16 },
    /// The bot `key` leaves the server.
    Leave {
        key: usize,
        team: u16,
        alive: bool,
        why: LeaveWhy,
    },
}

/// The players each team should hold: humans first, then the bots, as evenly as the caps allow (`targets[t]`,
/// `[0]` unused). `caps` is the cap table (`[0]` neutral); an empty table gives two teams of [`DEFAULT_CAP`].
#[must_use]
pub fn targets(cfg: &BalanceConfig, members: &[Member], caps: &[u32]) -> Vec<u32> {
    let teams = team_count(cfg, caps);
    let mut humans = vec![0u32; teams + 1];
    for m in members.iter().filter(|m| !m.bot) {
        if let Some(h) = humans.get_mut(usize::from(m.team)).filter(|_| m.team != 0) {
            *h += 1;
        }
    }
    // the teams a human's switch would go to (0x56DA60's next team): they keep one slot free under Headroom
    let tc = u16::try_from(teams).unwrap_or(2);
    let switch_targets: Vec<usize> = (1..=teams)
        .filter(|&h| humans[h] > 0)
        .map(|h| usize::from(switch_target(u16::try_from(h).unwrap_or(1), tc)))
        .collect();
    let room: Vec<u32> = (0..=teams)
        .map(|t| {
            if t == 0 {
                return 0;
            }
            let cap = cap_of(caps, t);
            let headroom = cfg.switch_room == SwitchRoom::Headroom && humans[t] == 0 && switch_targets.contains(&t);
            cap.saturating_sub(u32::from(headroom)).max(humans[t])
        })
        .collect();
    let mut counts = humans;
    for _ in 0..cfg.bots {
        let pick = (1..=teams)
            .filter(|&t| counts[t] < room[t])
            .min_by_key(|&t| (counts[t], t));
        let Some(t) = pick else {
            break;
        };
        counts[t] += 1;
    }
    counts
}

fn team_count(cfg: &BalanceConfig, caps: &[u32]) -> usize {
    let table = if caps.len() > 1 { caps.len() - 1 } else { 2 };
    let n = if cfg.team_count > 0 {
        usize::from(cfg.team_count).min(table)
    } else {
        table
    };
    n.clamp(1, MAX_TEAMS)
}

fn cap_of(caps: &[u32], team: usize) -> u32 {
    // a readable 0 is 0 (the engine refuses every join there); DEFAULT_CAP only for a missing table
    if caps.len() > 1 {
        caps.get(team).copied().unwrap_or(0)
    } else {
        DEFAULT_CAP
    }
}

/// Bots per team now (`[t]`, `[0]` = bots with no team yet).
fn bot_counts(members: &[Member], teams: usize) -> Vec<u32> {
    let mut n = vec![0u32; teams + 1];
    for m in members.iter().filter(|m| m.bot) {
        let t = usize::from(m.team);
        if t <= teams {
            n[t] += 1;
        }
    }
    n
}

fn humans_on(members: &[Member], team: u16) -> u32 {
    let n = members.iter().filter(|m| !m.bot && m.team == team).count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The bot of `team` that leaves: a dead one first (the newest dead); else, when `allow_alive`, the living one
/// that misses least: out of a vehicle, not on an objective, not in a human's squad, farthest from an enemy, the
/// newest on ties. Never `exclude`.
#[must_use]
pub fn pick_leaver(members: &[Member], team: u16, allow_alive: bool, exclude: usize) -> Option<Member> {
    let cands = members
        .iter()
        .enumerate()
        .filter(|(_, m)| m.bot && !m.stuck && m.team == team && m.key != exclude);
    if let Some((_, m)) = cands.clone().filter(|(_, m)| !m.alive).max_by_key(|(i, _)| *i) {
        return Some(*m);
    }
    if !allow_alive {
        return None;
    }
    cands
        .max_by(|(ia, a), (ib, b)| {
            let ka = (!a.in_vehicle, !a.on_objective, !a.human_squadmate);
            let kb = (!b.in_vehicle, !b.on_objective, !b.human_squadmate);
            let da = a.enemy_dist.unwrap_or(f32::INFINITY);
            let db = b.enemy_dist.unwrap_or(f32::INFINITY);
            ka.cmp(&kb).then(da.total_cmp(&db)).then(ia.cmp(ib))
        })
        .map(|(_, m)| *m)
}

/// The team the human's switch moves to (0x56DA60's own pick: the next team, wrapping to 1 after the last).
#[must_use]
pub fn switch_target(team: u16, team_count: u16) -> u16 {
    if team == 0 || team >= team_count { 1 } else { team + 1 }
}

/// Whether DICE's check (0x56DA60, `Server.AutoBalance` on) lets a player of `from` switch to `to` on the counts
/// alone (reasons 0 and 3; the cooldown and the ticket floor are not counts).
#[must_use]
pub fn switch_passes(members: &[Member], caps: &[u32], from: u16, to: u16) -> bool {
    let count = |t: u16| u32::try_from(members.iter().filter(|m| m.team == t).count()).unwrap_or(u32::MAX);
    let (old, new) = (count(from), count(to));
    old > new && new < cap_of(caps, usize::from(to))
}

/// One bot's deploy clock.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Clock {
    ready_at: f32,
    alive: bool,
}

/// The team balance of one level at a time.
#[derive(Clone, Debug)]
pub struct TeamBalance {
    cfg: BalanceConfig,
    level: usize,
    /// When the fill began (the human's placement), on this level.
    started_at: Option<f32>,
    /// Join times (seconds after `started_at`) of the fill still to come, earliest last.
    schedule: Vec<f32>,
    /// When the pending refill joins (`None`: no refill pending).
    refill_at: Option<f32>,
    /// When the level was first seen (the start hold's anchor).
    level_since: f32,
    join_failures: u32,
    /// Joins paused until then (after [`MAX_JOIN_FAILURES`] refusals in a row), and the next pause's length.
    joins_paused_until: Option<f32>,
    backoff_s: f32,
    clocks: BTreeMap<usize, Clock>,
    rng: u64,
}

impl TeamBalance {
    #[must_use]
    pub fn new(cfg: BalanceConfig) -> Self {
        Self {
            cfg,
            level: 0,
            started_at: None,
            schedule: Vec::new(),
            refill_at: None,
            level_since: 0.0,
            join_failures: 0,
            joins_paused_until: None,
            backoff_s: JOIN_BACKOFF_S,
            clocks: BTreeMap::new(),
            rng: cfg.seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    #[must_use]
    pub fn config(&self) -> &BalanceConfig {
        &self.cfg
    }

    /// When the fill began on this level.
    #[must_use]
    pub fn started_at(&self) -> Option<f32> {
        self.started_at
    }

    /// Joins paused until then (refusals in a row), for the driver's log.
    #[must_use]
    pub fn joins_paused_until(&self) -> Option<f32> {
        self.joins_paused_until
    }

    /// Whether joins are paused at `now_s`: the driver skips the rest of a step's joins once a pause starts.
    pub fn joins_paused(&self, now_s: f32) -> bool {
        self.joins_paused_until.is_some_and(|until| now_s < until)
    }

    /// When the level's start hold ends.
    #[must_use]
    pub fn hold_end(&self) -> f32 {
        self.level_since + self.cfg.start_delay_s
    }

    /// Joins of the fill still to come.
    #[must_use]
    pub fn fill_left(&self) -> usize {
        self.schedule.len()
    }

    fn next_rand(&mut self) -> f32 {
        // xorshift64*: deterministic jitter, no dependency
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        let v = self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40;
        // 24 bits are exact in an f32
        #[allow(clippy::cast_precision_loss)]
        let r = v as f32 / (1u64 << 24) as f32;
        r
    }

    fn enter_level(&mut self, level: usize, level_since_s: f32) {
        if self.level == level {
            return;
        }
        self.level = level;
        self.level_since = level_since_s;
        self.started_at = None;
        self.schedule.clear();
        self.refill_at = None;
        self.join_failures = 0;
        self.joins_paused_until = None;
        self.backoff_s = JOIN_BACKOFF_S;
        // bots that stay across a level change deploy after the new level's hold
        let hold = self.hold_end();
        for c in self.clocks.values_mut() {
            c.ready_at = hold;
            c.alive = false;
        }
    }

    /// The pacing of `n` joins over the fill window: each gap jittered between half and one and a half of the mean,
    /// scaled so the last join lands at the window's end at the latest (earliest last, popped from the back).
    fn make_schedule(&mut self, n: usize, window_s: f32) -> Vec<f32> {
        if n == 0 {
            return Vec::new();
        }
        if self.cfg.join == JoinMode::AtStart || window_s <= 0.0 {
            return vec![0.0; n];
        }
        let gaps: Vec<f32> = (0..n).map(|_| 0.5 + self.next_rand()).collect();
        let total: f32 = gaps.iter().sum();
        let mut at = 0.0f32;
        let mut out: Vec<f32> = gaps
            .iter()
            .map(|g| {
                at += g;
                at / total * window_s
            })
            .collect();
        out.reverse();
        out
    }

    /// One decision step. The driver carries the actions out in order and reports failed joins with
    /// [`TeamBalance::join_failed`].
    pub fn step(&mut self, snap: &Snapshot<'_>) -> Vec<Action> {
        let now = snap.now_s;
        self.enter_level(snap.level, snap.level_since_s);
        let teams = team_count(&self.cfg, snap.caps);
        // players the engine freed without us (a level teardown) leave no clock behind for a reused address (N3)
        self.clocks.retain(|k, _| snap.members.iter().any(|m| m.key == *k));
        let placed = snap
            .members
            .iter()
            .any(|m| !m.bot && m.team != 0 && usize::from(m.team) <= teams);
        if self.started_at.is_none() {
            if !(placed || snap.force_start) || self.cfg.bots == 0 {
                return Vec::new();
            }
            self.started_at = Some(now);
            let target = targets(&self.cfg, snap.members, snap.caps);
            let have = bot_counts(snap.members, teams);
            let missing: u32 = (1..=teams).map(|t| target[t].saturating_sub(have[t])).sum();
            // all in before the start hold ends (1 s spare) when the human is placed early; a late human still
            // sees them arrive over MIN_FILL_WINDOW_S
            let window =
                (self.hold_end() - 1.0 - now).clamp(MIN_FILL_WINDOW_S, self.cfg.fill_window_s.max(MIN_FILL_WINDOW_S));
            let window = if self.cfg.fill_window_s <= 0.0 { 0.0 } else { window };
            self.schedule = self.make_schedule(missing as usize, window);
            let hold = self.hold_end();
            for c in self.clocks.values_mut() {
                c.ready_at = c.ready_at.max(hold);
            }
        }
        let started = self.started_at.unwrap_or(now);
        let target = targets(&self.cfg, snap.members, snap.caps);
        let have = bot_counts(snap.members, teams);
        let mut out = Vec::new();

        // A team over its target loses one bot per step, at once (D1: a living bot leaves immediately when no dead
        // one can). A bot on a team outside the teams used (`bot_teams`, a smaller table) is over target too (N5).
        let outside = snap
            .members
            .iter()
            .rev()
            .find(|m| m.bot && !m.stuck && usize::from(m.team) > teams && m.key != snap.exclude);
        if let Some(m) = outside {
            out.push(Action::Leave {
                key: m.key,
                team: m.team,
                alive: m.alive,
                why: LeaveWhy::OverTarget,
            });
        } else {
            for t in 1..=teams {
                let team = u16::try_from(t).unwrap_or(0);
                let bot_target = target[t].saturating_sub(humans_on(snap.members, team));
                if have[t] > bot_target
                    && let Some(m) = pick_leaver(snap.members, team, self.cfg.remove_alive, snap.exclude)
                {
                    out.push(Action::Leave {
                        key: m.key,
                        team,
                        alive: m.alive,
                        why: LeaveWhy::OverTarget,
                    });
                    break;
                }
            }
        }

        // Teams short of bots, the most short first (ties: the smaller team, then the lower id).
        let mut short: Vec<(u16, u32, u32)> = (1..=teams)
            .filter_map(|t| {
                let team = u16::try_from(t).ok()?;
                let bot_target = target[t].saturating_sub(humans_on(snap.members, team));
                let gap = bot_target.saturating_sub(have[t]);
                (gap > 0).then(|| (team, gap, target[t] - gap))
            })
            .collect();
        short.sort_by_key(|&(t, gap, now_count)| (std::cmp::Reverse(gap), now_count, t));
        if short.is_empty() {
            self.schedule.clear();
            self.refill_at = None;
            return out;
        }
        if let Some(until) = self.joins_paused_until {
            if now < until {
                return out;
            }
            self.joins_paused_until = None;
        }
        if !self.schedule.is_empty() {
            // the fill: every join that is due, one per team short in this step
            let mut gaps: Vec<(u16, u32)> = short.iter().map(|&(t, g, _)| (t, g)).collect();
            while let Some(&due) = self.schedule.last() {
                if now - started < due {
                    break;
                }
                let Some(slot) = gaps.iter_mut().find(|(_, g)| *g > 0) else {
                    break;
                };
                slot.1 -= 1;
                self.schedule.pop();
                out.push(Action::Join { team: slot.0 });
                // spread the next joins over the teams: most short first again
                gaps.sort_by_key(|&(t, g)| (std::cmp::Reverse(g), t));
            }
            return out;
        }
        // after the fill: one replacement per refill delay
        match self.refill_at {
            None => self.refill_at = Some(now + self.cfg.refill_delay_s),
            Some(at) if now >= at => {
                self.refill_at = None;
                out.push(Action::Join { team: short[0].0 });
            }
            Some(_) => {}
        }
        out
    }

    /// A join the driver could not carry out (the engine refused it or it faulted); after
    /// [`MAX_JOIN_FAILURES`] in a row the balance pauses its joins ([`JOIN_BACKOFF_S`], doubling up to
    /// [`JOIN_BACKOFF_MAX_S`]). `true` when this failure started a pause (log it).
    pub fn join_failed(&mut self, now_s: f32) -> bool {
        self.join_failures += 1;
        if self.join_failures < MAX_JOIN_FAILURES {
            return false;
        }
        self.join_failures = 0;
        self.joins_paused_until = Some(now_s + self.backoff_s);
        self.backoff_s = (self.backoff_s * 2.0).min(JOIN_BACKOFF_MAX_S);
        // the fill ends here: after the pause the rest come one per refill delay, never as one burst of overdue joins
        self.schedule.clear();
        self.refill_at = None;
        true
    }

    /// A join that worked (resets the failures and the back-off) and starts the bot's deploy clock.
    pub fn joined(&mut self, key: usize, now_s: f32) {
        self.join_failures = 0;
        self.backoff_s = JOIN_BACKOFF_S;
        let hold = self.hold_end();
        self.clocks.insert(
            key,
            Clock {
                ready_at: hold.max(now_s + self.cfg.deploy_s),
                alive: false,
            },
        );
    }

    /// A bot left (or was removed): forget its clock.
    pub fn left(&mut self, key: usize) {
        self.clocks.remove(&key);
    }

    /// The bot's life as seen now: a death starts its respawn delay.
    pub fn observe_bot(&mut self, key: usize, alive: bool, now_s: f32) {
        let delay = self.cfg.respawn_delay_s;
        let hold = self.hold_end();
        let c = self.clocks.entry(key).or_insert(Clock { ready_at: hold, alive });
        if c.alive && !alive {
            c.ready_at = now_s + delay;
        }
        c.alive = alive;
    }

    /// May the bot deploy now (the start hold, its deploy screen time, its respawn delay)?
    #[must_use]
    pub fn may_deploy(&self, key: usize, now_s: f32) -> bool {
        if self.started_at.is_none() {
            return false;
        }
        self.clocks.get(&key).is_none_or(|c| now_s >= c.ready_at)
    }

    /// For the switch hook (D1): when DICE's check would refuse a switch of a player of `from` to `to` on the
    /// counts, the bot of `to` that leaves so it passes (and the team `from` is refilled after the refill delay by
    /// [`TeamBalance::step`]). `None` when the switch passes already or no bot can leave.
    #[allow(dead_code)] // the switch hook (round BOT-JOIN-2) calls it
    pub fn make_room(&mut self, snap: &Snapshot<'_>, from: u16, to: u16) -> Option<Action> {
        if switch_passes(snap.members, snap.caps, from, to) {
            return None;
        }
        let m = pick_leaver(snap.members, to, self.cfg.remove_alive, snap.exclude)?;
        // the team the human leaves is refilled after the delay, not at once
        self.refill_at = Some(snap.now_s + self.cfg.refill_delay_s);
        Some(Action::Leave {
            key: m.key,
            team: to,
            alive: m.alive,
            why: LeaveWhy::MakeRoom,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAPS: [u32; 3] = [16, 16, 16];
    const HUMAN: usize = 0x1000;

    fn bot(key: usize, team: u16, alive: bool) -> Member {
        Member {
            key,
            team,
            bot: true,
            alive,
            in_vehicle: false,
            on_objective: false,
            human_squadmate: false,
            enemy_dist: None,
            stuck: false,
        }
    }

    fn human(team: u16) -> Member {
        Member {
            key: HUMAN,
            team,
            bot: false,
            alive: true,
            in_vehicle: false,
            on_objective: false,
            human_squadmate: false,
            enemy_dist: None,
            stuck: false,
        }
    }

    fn cfg(bots: u32, room: SwitchRoom) -> BalanceConfig {
        BalanceConfig {
            bots,
            switch_room: room,
            seed: 7,
            ..BalanceConfig::default()
        }
    }

    /// A tiny server: carries the balance's actions out at once, like the live driver.
    struct Server {
        members: Vec<Member>,
        caps: Vec<u32>,
        next_key: usize,
        tb: TeamBalance,
        log: Vec<(f32, Action)>,
        /// Joined bots are alive (deployed) at once (the D1 tests) or dead.
        bots_alive: bool,
        level_since: f32,
    }

    impl Server {
        fn new(c: BalanceConfig, human_team: u16) -> Self {
            Self {
                members: vec![human(human_team)],
                caps: CAPS.to_vec(),
                next_key: 0x2000,
                tb: TeamBalance::new(c),
                log: Vec::new(),
                bots_alive: false,
                level_since: 0.0,
            }
        }

        fn apply(&mut self, now: f32, acts: Vec<Action>) {
            for a in acts {
                self.log.push((now, a));
                match a {
                    Action::Join { team } => {
                        // the engine join refuses a full team (0x56D980's cap check)
                        let n = self.members.iter().filter(|m| m.team == team).count() as u32;
                        if n >= self.caps[usize::from(team)] {
                            self.tb.join_failed(now);
                            continue;
                        }
                        self.next_key += 0x10;
                        self.members.push(bot(self.next_key, team, self.bots_alive));
                        self.tb.joined(self.next_key, now);
                    }
                    Action::Leave { key, .. } => {
                        self.members.retain(|m| m.key != key);
                        self.tb.left(key);
                    }
                }
            }
        }

        fn run(&mut self, from: f32, to: f32) {
            let mut t = from;
            while t <= to {
                let snap = Snapshot {
                    now_s: t,
                    level: 1,
                    level_since_s: self.level_since,
                    members: &self.members,
                    caps: &self.caps,
                    force_start: false,
                    exclude: HUMAN,
                };
                let acts = self.tb.step(&snap);
                self.apply(t, acts);
                t += 0.1;
            }
        }

        fn count(&self, team: u16) -> usize {
            self.members.iter().filter(|m| m.team == team).count()
        }

        fn joins(&self) -> Vec<f32> {
            self.log
                .iter()
                .filter(|(_, a)| matches!(a, Action::Join { .. }))
                .map(|(t, _)| *t)
                .collect()
        }

        fn switch_human(&mut self, to: u16) {
            self.members.iter_mut().find(|m| m.key == HUMAN).unwrap().team = to;
        }
    }

    #[test]
    fn make_room_fills_both_teams_to_the_cap() {
        let t = targets(&cfg(31, SwitchRoom::MakeRoom), &[human(1)], &CAPS);
        assert_eq!(t, vec![0, 16, 16]);
    }

    #[test]
    fn headroom_keeps_a_slot_free_on_the_team_without_the_human() {
        let t = targets(&cfg(31, SwitchRoom::Headroom), &[human(1)], &CAPS);
        assert_eq!(t, vec![0, 16, 15]);
        // no human placed: nothing to keep room for (small teams: 8 bots fill 4 v 4; placed, 4 v 3)
        let small = [4, 4, 4];
        assert_eq!(
            targets(&cfg(8, SwitchRoom::Headroom), &[human(0)], &small),
            vec![0, 4, 4]
        );
        assert_eq!(
            targets(&cfg(8, SwitchRoom::Headroom), &[human(1)], &small),
            vec![0, 4, 3]
        );
    }

    #[test]
    fn few_bots_even_out_with_the_human_counted_first() {
        let t = targets(&cfg(5, SwitchRoom::MakeRoom), &[human(2)], &CAPS);
        assert_eq!(t, vec![0, 3, 3]);
        let t = targets(&cfg(4, SwitchRoom::MakeRoom), &[human(2)], &CAPS);
        assert_eq!(t, vec![0, 3, 2]);
    }

    #[test]
    fn caps_come_from_the_table_and_four_teams_work() {
        let caps = [4, 4, 4, 4, 4];
        let t = targets(&cfg(15, SwitchRoom::MakeRoom), &[human(3)], &caps);
        assert_eq!(t, vec![0, 4, 4, 4, 4]);
        // headroom only on the team the human's switch goes to (team 4 -> 1)
        let t = targets(&cfg(15, SwitchRoom::Headroom), &[human(4)], &caps);
        assert_eq!(t, vec![0, 3, 4, 4, 4]);
        let mut c = cfg(31, SwitchRoom::MakeRoom);
        c.team_count = 2;
        assert_eq!(targets(&c, &[human(1)], &caps), vec![0, 4, 4]);
        // an unreadable table: two teams of 16
        assert_eq!(targets(&c, &[human(1)], &[]), vec![0, 16, 16]);
    }

    #[test]
    fn nothing_joins_before_the_human_is_placed() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 0);
        s.run(0.0, 30.0);
        assert!(s.log.is_empty());
        s.switch_human(1);
        s.run(30.0, 31.0);
        assert!(!s.log.is_empty());
        assert!(s.joins()[0] >= 30.0);
    }

    /// BOT-MODES-2 (squad-rush overdeal): live-train-2's Squad Rush dealt 8 bots for 4 v 4, the human on no team yet
    /// not counted. The fill waits for the human's side: 7 bots, 4 v 4 with the human, no bot dealt and sent away.
    #[test]
    fn squad_rush_deals_seven_bots_once_the_human_takes_a_side() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 0);
        s.caps = vec![0, 4, 4];
        s.run(0.0, 30.0);
        s.switch_human(1);
        s.run(30.0, 50.0);
        assert_eq!(s.joins().len(), 7, "{:?}", s.log);
        assert!(
            !s.log.iter().any(|(_, a)| matches!(a, Action::Leave { .. })),
            "{:?}",
            s.log
        );
        assert_eq!((s.count(1), s.count(2)), (4, 4));
    }

    #[test]
    fn the_fill_spreads_over_the_window_and_ends_inside_the_start_hold() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        s.run(0.0, 20.0);
        let joins = s.joins();
        assert_eq!(joins.len(), 31);
        assert!(joins[0] > 0.0, "the first join waits its gap");
        let last = *joins.last().unwrap();
        assert!(last <= 12.0 + 0.11, "all in by the window: {last}");
        assert!(last < s.tb.config().start_delay_s, "all in before the start hold ends");
        // spread: no more than a few in any 1 s
        for w in 0..12 {
            let n = joins.iter().filter(|&&t| t >= w as f32 && t < w as f32 + 1.0).count();
            assert!(n <= 6, "{n} joins in second {w}");
        }
        assert_eq!((s.count(1), s.count(2)), (16, 16));
    }

    #[test]
    fn teams_stay_even_during_the_fill() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        let mut t = 0.0;
        while t < 15.0 {
            let snap = Snapshot {
                now_s: t,
                level: 1,
                level_since_s: 0.0,
                members: &s.members,
                caps: &s.caps,
                force_start: false,
                exclude: HUMAN,
            };
            let acts = s.tb.step(&snap);
            s.apply(t, acts);
            let (a, b) = (s.count(1) as i32, s.count(2) as i32);
            assert!((a - b).abs() <= 1, "t={t}: {a} vs {b}");
            t += 0.1;
        }
    }

    #[test]
    fn at_start_joins_everyone_in_one_step() {
        let mut c = cfg(31, SwitchRoom::Headroom);
        c.join = JoinMode::AtStart;
        let mut s = Server::new(c, 2);
        s.run(5.0, 5.0);
        assert_eq!(s.joins().len(), 30);
        assert_eq!((s.count(1), s.count(2)), (15, 16));
    }

    #[test]
    fn the_same_seed_fills_the_same_way() {
        let mut a = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        let mut b = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        a.run(0.0, 15.0);
        b.run(0.0, 15.0);
        assert_eq!(a.joins(), b.joins());
    }

    #[test]
    fn headroom_lets_dices_check_pass_and_needs_no_kick() {
        let mut s = Server::new(cfg(31, SwitchRoom::Headroom), 1);
        s.run(0.0, 20.0);
        assert_eq!((s.count(1), s.count(2)), (16, 15));
        assert!(switch_passes(&s.members, &s.caps, 1, 2));
        s.switch_human(2);
        let before = s.log.len();
        s.run(20.0, 40.0);
        assert_eq!(s.log.len(), before, "no join, no leave: {:?}", &s.log[before..]);
        assert_eq!((s.count(1), s.count(2)), (15, 16));
        // and back again
        assert!(switch_passes(&s.members, &s.caps, 2, 1));
    }

    #[test]
    fn full_teams_refuse_the_switch_like_the_user_saw() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        s.run(0.0, 20.0);
        // 16 vs 16: reason 0 ("too many players") before the cap check
        assert!(!switch_passes(&s.members, &s.caps, 1, 2));
    }

    #[test]
    fn make_room_kicks_one_bot_and_refills_the_old_team_after_the_delay() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        s.run(0.0, 20.0);
        let snap_members = s.members.clone();
        let snap = Snapshot {
            now_s: 25.0,
            level: 1,
            level_since_s: 0.0,
            members: &snap_members,
            caps: &CAPS,
            force_start: false,
            exclude: HUMAN,
        };
        let act = s.tb.make_room(&snap, 1, 2).expect("a bot leaves");
        let Action::Leave { team, why, .. } = act else {
            panic!("{act:?}")
        };
        assert_eq!((team, why), (2, LeaveWhy::MakeRoom));
        s.apply(25.0, vec![act]);
        assert!(switch_passes(&s.members, &s.caps, 1, 2));
        s.switch_human(2);
        let before = s.joins().len();
        s.run(25.1, 27.9);
        assert_eq!(s.joins().len(), before, "no refill before the delay");
        s.run(28.0, 30.0);
        assert_eq!(s.joins().len(), before + 1);
        assert_eq!((s.count(1), s.count(2)), (16, 16));
    }

    #[test]
    fn a_dead_bot_leaves_first_then_the_least_missed_living_one() {
        let mut busy = bot(1, 2, true);
        busy.in_vehicle = true;
        let mut near = bot(2, 2, true);
        near.enemy_dist = Some(20.0);
        let mut far = bot(3, 2, true);
        far.enemy_dist = Some(200.0);
        let mut obj = bot(4, 2, true);
        obj.on_objective = true;
        let mut mate = bot(5, 2, true);
        mate.human_squadmate = true;
        let dead = bot(6, 2, false);
        let all = [busy, near, far, obj, mate, dead];
        assert_eq!(pick_leaver(&all, 2, true, 0).unwrap().key, 6);
        assert_eq!(pick_leaver(&all[..5], 2, true, 0).unwrap().key, 3);
        assert_eq!(pick_leaver(&all[..5], 2, false, 0), None);
        // only busy ones: the vehicle one goes before the objective and squadmate ones? no: out-of-vehicle first
        assert_eq!(pick_leaver(&[busy, obj], 2, true, 0).unwrap().key, 4);
        assert_eq!(pick_leaver(&[busy, mate], 2, true, 0).unwrap().key, 5);
        // never the excluded player
        assert_eq!(pick_leaver(&all, 2, true, 6).unwrap().key, 3);
    }

    #[test]
    fn a_bot_that_left_is_replaced_after_the_refill_delay() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        s.run(0.0, 20.0);
        let gone = s.members.iter().find(|m| m.bot && m.team == 2).unwrap().key;
        s.members.retain(|m| m.key != gone);
        s.tb.left(gone);
        s.run(20.1, 22.9);
        assert_eq!(s.count(2), 15);
        s.run(23.0, 24.0);
        assert_eq!(s.count(2), 16);
    }

    #[test]
    fn a_team_over_its_target_loses_a_bot_at_once() {
        let mut s = Server::new(cfg(31, SwitchRoom::Headroom), 1);
        s.run(0.0, 20.0);
        assert_eq!((s.count(1), s.count(2)), (16, 15));
        // one bot too many on team 2 (the human's switch target keeps a free slot): the next step removes one
        s.members.push(bot(0x9999, 2, false));
        s.tb.joined(0x9999, 20.0);
        s.run(20.1, 20.15);
        assert_eq!(s.count(2), 15);
    }

    /// D1 through `step`: with every bot alive, a team over its target loses a living bot at once; with
    /// `bot_remove_alive = false` it stays over until a bot dies, and then the dead one leaves.
    #[test]
    fn d1_a_living_bot_leaves_at_once_unless_living_leaves_are_off() {
        for remove_alive in [true, false] {
            let mut c = cfg(31, SwitchRoom::MakeRoom);
            c.remove_alive = remove_alive;
            let mut s = Server::new(c, 1);
            s.bots_alive = true;
            s.run(0.0, 20.0);
            assert_eq!((s.count(1), s.count(2)), (16, 16));
            assert!(s.members.iter().filter(|m| m.bot).all(|m| m.alive));
            // a second human joins team 2: it is over its target by one
            s.members.push(Member {
                key: 0x1100,
                ..human(2)
            });
            s.run(20.1, 20.15);
            let leaves: Vec<_> = s
                .log
                .iter()
                .filter(|(_, a)| matches!(a, Action::Leave { .. }))
                .collect();
            if remove_alive {
                assert_eq!(leaves.len(), 1, "{leaves:?}");
                assert!(matches!(
                    leaves[0].1,
                    Action::Leave {
                        team: 2,
                        alive: true,
                        ..
                    }
                ));
                assert_eq!(s.count(2), 16);
            } else {
                assert!(leaves.is_empty());
                s.run(20.2, 25.0);
                assert_eq!(s.count(2), 17, "stays over while every bot lives");
                let victim = s.members.iter().rposition(|m| m.bot && m.team == 2).unwrap();
                s.members[victim].alive = false;
                let key = s.members[victim].key;
                s.run(25.1, 25.15);
                assert!(!s.members.iter().any(|m| m.key == key), "the dead one left");
                assert_eq!(s.count(2), 16);
            }
        }
    }

    #[test]
    fn a_stuck_bot_holds_its_slot_but_never_leaves() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        s.run(0.0, 20.0);
        for m in s.members.iter_mut().filter(|m| m.bot && m.team == 2) {
            m.stuck = true;
        }
        s.members.push(bot(0x9999, 2, false));
        s.members.last_mut().unwrap().stuck = true;
        let before = s.log.len();
        s.run(20.1, 25.0);
        assert!(!s.log[before..].iter().any(|(_, a)| matches!(a, Action::Leave { .. })));
    }

    #[test]
    fn a_bot_outside_the_teams_used_leaves() {
        let mut c = cfg(4, SwitchRoom::MakeRoom);
        c.team_count = 2;
        let mut s = Server::new(c, 1);
        s.run(0.0, 20.0);
        s.members.push(bot(0x9999, 3, true));
        s.run(20.1, 20.15);
        assert!(!s.members.iter().any(|m| m.key == 0x9999));
    }

    #[test]
    fn a_cap_of_zero_is_zero_and_only_a_missing_table_gives_the_default() {
        assert_eq!(
            targets(&cfg(31, SwitchRoom::MakeRoom), &[human(1)], &[16, 16, 0]),
            vec![0, 16, 0]
        );
        assert_eq!(
            targets(&cfg(31, SwitchRoom::MakeRoom), &[human(1)], &[]),
            vec![0, 16, 16]
        );
    }

    #[test]
    fn refused_joins_pause_with_a_growing_back_off_and_resume() {
        // the engine refuses every join (whatever the table says): pauses of 30 s, 60 s, ... never a stop
        let mut tb = TeamBalance::new(cfg(31, SwitchRoom::MakeRoom));
        let members = [human(1)];
        let mut join_times = Vec::new();
        let mut pauses = Vec::new();
        for i in 0..2000 {
            let now = i as f32 * 0.1;
            let acts = tb.step(&Snapshot {
                now_s: now,
                level: 1,
                level_since_s: 0.0,
                members: &members,
                caps: &CAPS,
                force_start: false,
                exclude: HUMAN,
            });
            for a in acts {
                if matches!(a, Action::Join { .. }) && !tb.joins_paused(now) {
                    join_times.push(now);
                    if tb.join_failed(now) {
                        pauses.push((now, tb.joins_paused_until().unwrap() - now));
                    }
                }
            }
        }
        let lens: Vec<f32> = pauses.iter().map(|p| p.1.round()).collect();
        assert_eq!(lens[..3], [30.0, 60.0, 120.0]);
        assert!(
            join_times.iter().any(|&t| t > pauses[0].0 + 30.0),
            "joins resume after the pause"
        );
        assert!(join_times.iter().all(|&t| !(t > pauses[0].0 && t < pauses[0].0 + 29.9)));
        assert!(
            pauses.windows(2).all(|w| w[1].0 > w[0].0),
            "one pause per step at most: no burst of overdue joins after a pause"
        );
        // one success resets the back-off
        tb.joined(0x5555, 500.0);
        for _ in 0..3 {
            tb.join_failed(500.0);
        }
        assert_eq!(tb.joins_paused_until(), Some(530.0));
    }

    #[test]
    fn deploys_wait_for_the_start_hold_the_deploy_screen_and_the_respawn_delay() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        s.run(10.0, 25.0);
        let key = s.members[1].key;
        assert!(
            !s.tb.may_deploy(key, 14.9),
            "the hold runs 15 s from the level's start, not the placement"
        );
        assert!(s.tb.may_deploy(key, 15.0));
        s.tb.observe_bot(key, true, 30.0);
        s.tb.observe_bot(key, false, 40.0);
        assert!(!s.tb.may_deploy(key, 54.9));
        assert!(s.tb.may_deploy(key, 55.0));
        // a bot joining mid-round waits only its deploy screen
        s.tb.joined(0x7777, 100.0);
        assert!(!s.tb.may_deploy(0x7777, 101.9));
        assert!(s.tb.may_deploy(0x7777, 102.0));
    }

    #[test]
    fn a_new_level_starts_over_and_holds_the_staying_bots() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 1);
        s.run(0.0, 20.0);
        let key = s.members[1].key;
        let acts = s.tb.step(&Snapshot {
            now_s: 100.0,
            level: 2,
            level_since_s: 100.0,
            members: &s.members,
            caps: &CAPS,
            force_start: false,
            exclude: HUMAN,
        });
        assert!(acts.is_empty(), "everyone is still here: {acts:?}");
        assert_eq!(s.tb.started_at(), Some(100.0));
        assert!(!s.tb.may_deploy(key, 114.9));
        assert!(s.tb.may_deploy(key, 115.0));
    }

    /// Review S2: the human placed 40 s after the level start (the hold is long over): the bots arrive over the
    /// short window and deploy after their deploy screen, not 15 s after the placement.
    #[test]
    fn a_late_human_gets_a_short_fill_and_no_second_hold() {
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 0);
        s.run(0.0, 39.95);
        assert!(s.log.is_empty());
        s.members[0].team = 1;
        s.run(40.0, 50.0);
        let joins = s.joins();
        assert_eq!(joins.len(), 31);
        let last = *joins.last().unwrap();
        assert!(last <= 40.0 + MIN_FILL_WINDOW_S + 0.11, "{last}");
        assert!(last > 41.0, "still spread, not all in one frame: {last}");
        let first_key = s.members[1].key;
        let first_t = joins[0];
        assert!(s.tb.may_deploy(first_key, first_t + 2.0));
        assert!(!s.tb.may_deploy(first_key, first_t + 1.9));
        // placed at 5 s: all in before the hold ends (15 s), with a second to spare
        let mut s = Server::new(cfg(31, SwitchRoom::MakeRoom), 0);
        s.run(0.0, 4.95);
        s.members[0].team = 1;
        s.run(5.0, 20.0);
        assert!(*s.joins().last().unwrap() <= 14.0 + 0.11);
    }

    #[test]
    fn force_start_fills_without_a_human() {
        let mut s = Server::new(cfg(4, SwitchRoom::Headroom), 0);
        let acts = s.tb.step(&Snapshot {
            now_s: 60.0,
            level: 1,
            level_since_s: 0.0,
            members: &s.members,
            caps: &CAPS,
            force_start: true,
            exclude: HUMAN,
        });
        s.apply(60.0, acts);
        s.run(60.1, 80.0);
        assert_eq!((s.count(1), s.count(2)), (2, 2));
    }

    #[test]
    fn the_switch_target_wraps_like_dices() {
        assert_eq!(switch_target(1, 2), 2);
        assert_eq!(switch_target(2, 2), 1);
        assert_eq!(switch_target(4, 4), 1);
        assert_eq!(switch_target(0, 2), 1);
    }
}
