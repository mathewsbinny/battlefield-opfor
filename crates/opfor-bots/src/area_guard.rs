//! The combat area guard (round BOT-38): bots stay inside their team's combat area.
//!
//! BFBC2 kills a soldier who stays outside its combat area for the area's `TimeToReturn`: the area entity
//! (`ServerCombatAreaTriggerEntity`) keeps the players outside it in a list (entity `+0x7C` .. `+0x80`, 12-byte entries:
//! a reference cell holding the player `+0xC18`, the time left, a warned flag), counts it down every frame
//! (`0x0072_9AB0`) and kills the player when it runs out (`0x0071_27A0`, scored as a self-kill). A human sees the same
//! state as the "return to the combat area" warning, so the guard reads that list and nothing else.
//!
//! - A bot on the list walks back towards its team's own base (deep inside its area in every Rush stage), else to
//!   where it last was inside (a few seconds of inside positions are kept). Live (MP_012GR) a bot sent back to its
//!   last inside point stood on the area's edge, still listed, until the area killed it.
//! - The objective it was heading for is then out of bounds for its team: every bot of the team heading there is sent
//!   to the team's front point instead (the place the first one turned back). Rush's capture points are only the
//!   sides' spawn bases (behind the enemy's lines, outside the attackers' area), so without the M-COMs (BOT-08) the
//!   attackers push to the front of their area, where the stage's M-COMs are, and stop dying there.
//! - A new Rush stage moves the areas: the guard forgets its fronts.
//! - Only a bot that has landed makes a front or leaves inside positions (FIX-T7-BOTS). MP_012GR's attackers spawn
//!   about 105 m up; one drifting outside on its parachute (LIVE-TRAIN-7: at (64, 101, 445), 24 s) set the attackers'
//!   front in mid-air over their own drop zone, so every attacker's objective became its own landing spot and the 31
//!   bots stood there for the whole match: 0 contacts, 0 deaths. Trains 5 and 6 fought only because the idle human
//!   ended up among the defenders (train 6: in a tank) and they came for it. An airborne bot outside is still steered back.

use std::collections::{BTreeMap, VecDeque};

/// Inside positions kept per bot, seconds.
pub const INSIDE_TRACE_S: f32 = 3.0;
/// Sink rate (m/s) under which a bot counts as standing on something; a parachute sinks much faster.
pub const LANDED_SINK_MS: f32 = 1.0;
/// Seconds a bot must sink slower than [`LANDED_SINK_MS`] before it counts as landed (once a life).
pub const LANDED_FOR_S: f32 = 1.0;
/// Height samples for the landing check are taken at least this far apart, seconds.
const SINK_SAMPLE_S: f32 = 0.25;

/// One bot's landing state this life: airborne (a Rush drop, a fall) until its height has held for
/// [`LANDED_FOR_S`], then landed until it dies.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(crate) struct Landing {
    last: Option<(f32, f32)>,
    steady_since: Option<f32>,
    landed: bool,
}

impl Landing {
    /// One sample: time `t` (s) and height `y` (m, Frostbite Y-up). Returns whether the bot has landed.
    pub(crate) fn step(&mut self, t: f32, y: f32) -> bool {
        if self.landed {
            return true;
        }
        match self.last {
            None => {
                self.last = Some((t, y));
                self.steady_since = Some(t);
            }
            Some((t0, y0)) if t - t0 >= SINK_SAMPLE_S => {
                let sink = (y0 - y) / (t - t0);
                self.last = Some((t, y));
                if sink.is_finite() && sink < LANDED_SINK_MS {
                    self.steady_since.get_or_insert(t0);
                } else {
                    self.steady_since = None;
                }
            }
            Some(_) => {}
        }
        self.landed = self.steady_since.is_some_and(|s| t - s >= LANDED_FOR_S);
        self.landed
    }
}

/// What the guard asks of one bot this observation.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum GuardAction {
    /// Inside, nothing to do.
    None,
    /// Outside: walk back to this point (Frostbite Y-up).
    ReturnTo([f32; 3]),
}

/// An objective's key: its position on a 1 m grid.
fn key(p: [f32; 3]) -> [i32; 3] {
    [p[0].round() as i32, p[1].round() as i32, p[2].round() as i32]
}

/// The guard's state for one match.
#[derive(Debug, Default)]
pub struct AreaGuard {
    inside: BTreeMap<u32, VecDeque<(f32, [f32; 3])>>,
    outside: BTreeMap<u32, [f32; 3]>,
    landing: BTreeMap<u32, Landing>,
    fronts: BTreeMap<(u16, [i32; 3]), [f32; 3]>,
    /// Each team's own base (Rush: its spawn base's capture point), where a bot outside walks towards.
    homes: BTreeMap<u16, [f32; 3]>,
    /// Times a bot was turned back (for the log).
    pub turned_back: u32,
}

impl AreaGuard {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// One observation of a live bot: `outside` is whether the game lists it outside its combat area, `objective`
    /// the place it was heading for. Returns where to go when it is outside.
    pub fn observe(
        &mut self,
        t: f32,
        pid: u32,
        team: u16,
        pos: [f32; 3],
        outside: bool,
        objective: Option<[f32; 3]>,
    ) -> GuardAction {
        let landed = self.landing.entry(pid).or_default().step(t, pos[1]);
        if !outside {
            self.outside.remove(&pid);
            if !landed {
                return GuardAction::None;
            }
            let trace = self.inside.entry(pid).or_default();
            if trace.back().is_none_or(|b| t - b.0 >= 0.5) {
                trace.push_back((t, pos));
            }
            while trace.len() > 1 && trace.front().is_some_and(|f| t - f.0 > INSIDE_TRACE_S) {
                trace.pop_front();
            }
            return GuardAction::None;
        }
        let home = self.homes.get(&team).copied();
        let inside_back = self.inside.get(&pid).and_then(|t| t.front()).map(|f| f.1);
        if !landed {
            // Airborne (a Rush drop): steered back, but no front and no turn-back counted.
            return GuardAction::ReturnTo(home.or(inside_back).unwrap_or(pos));
        }
        if let Some(back) = self.outside.get(&pid) {
            return GuardAction::ReturnTo(home.unwrap_or(*back));
        }
        // Newly outside: back to the oldest kept inside position (a few metres inside the edge).
        let back = inside_back.unwrap_or(pos);
        self.outside.insert(pid, back);
        self.turned_back += 1;
        // The front is a landed inside position only: none known (it landed outside), none made.
        if let (Some(obj), Some(front)) = (objective, inside_back) {
            self.fronts.entry((team, key(obj))).or_insert(front);
        }
        GuardAction::ReturnTo(home.unwrap_or(back))
    }

    /// Sets (or clears) a team's own base.
    pub fn set_home(&mut self, team: u16, home: Option<[f32; 3]>) {
        match home {
            Some(h) => self.homes.insert(team, h),
            None => self.homes.remove(&team),
        };
    }

    /// The objective a bot of `team` should head for instead of `objective` (itself unless it is out of bounds).
    #[must_use]
    pub fn front_for(&self, team: u16, objective: [f32; 3]) -> [f32; 3] {
        self.fronts.get(&(team, key(objective))).copied().unwrap_or(objective)
    }

    /// Whether `objective` is out of bounds for `team`.
    #[must_use]
    pub fn is_blocked(&self, team: u16, objective: [f32; 3]) -> bool {
        self.fronts.contains_key(&(team, key(objective)))
    }

    /// A bot died or left: its traces go.
    pub fn forget(&mut self, pid: u32) {
        self.inside.remove(&pid);
        self.outside.remove(&pid);
        self.landing.remove(&pid);
    }

    /// The areas moved (a new Rush stage): the fronts go.
    pub fn reset_fronts(&mut self) {
        self.fronts.clear();
    }
}

/// The move and aim, in the bot's own aim frame, that walk it from `pos` to `goal` (Frostbite Y-up; the aim yaw
/// convention of `nemesis_dir_to_fb_yaw_pitch`: forward `(-sin yaw, 0, cos yaw)`): (forward, strafe, yaw).
#[must_use]
pub fn walk_toward(pos: [f32; 3], goal: [f32; 3]) -> Option<(f32, f32, f32)> {
    let (dx, dz) = (goal[0] - pos[0], goal[2] - pos[2]);
    let len = (dx * dx + dz * dz).sqrt();
    if !len.is_finite() || len < 0.5 {
        return None;
    }
    // facing the goal: forward 1, no strafe
    let yaw = (-dx).atan2(dz).rem_euclid(std::f32::consts::TAU);
    Some((1.0, 0.0, yaw))
}

/// Players listed outside one combat area, each with its seconds left: the list entries' reference cells
/// (`entry +0`) and time left (`entry +4`, f32), read with `read`; a cell holds the player `+0xC18` (0 when the
/// player is gone).
pub fn listed_players(begin: usize, end: usize, read: impl Fn(usize) -> Option<u32>) -> Vec<(usize, f32)> {
    const ENTRY: usize = 12;
    const PLAYER_IN_CELL: usize = 0xC18;
    let mut out = Vec::new();
    if begin == 0 || end < begin || !(end - begin).is_multiple_of(ENTRY) || (end - begin) / ENTRY > 64 {
        return out;
    }
    let mut e = begin;
    while e < end {
        if let Some(cell) = read(e).filter(|c| *c >= 0x1_0000)
            && let Some(v) = read(cell as usize).filter(|v| *v as usize > PLAYER_IN_CELL)
        {
            let left = read(e + 4).map_or(f32::MAX, f32::from_bits);
            out.push((v as usize - PLAYER_IN_CELL, left));
        }
        e += ENTRY;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bot_outside_walks_back_and_its_objective_becomes_the_front() {
        let mut g = AreaGuard::new();
        let enemy_base = [-64.7, 33.3, 156.5];
        for i in 0..10 {
            let t = i as f32 * 0.5;
            let pos = [24.0, 55.0, 400.0 - 5.0 * i as f32];
            assert_eq!(g.observe(t, 1, 1, pos, false, Some(enemy_base)), GuardAction::None);
        }
        // at t 5.0 the game lists it outside; it goes back to the oldest inside point of the last 3 s (t 1.5)
        let out = g.observe(5.0, 1, 1, [24.0, 55.0, 350.0], true, Some(enemy_base));
        assert_eq!(out, GuardAction::ReturnTo([24.0, 55.0, 385.0]));
        // the same point while it stays outside
        assert_eq!(g.observe(5.5, 1, 1, [24.0, 55.0, 352.0], true, Some(enemy_base)), out);
        assert_eq!(g.turned_back, 1);
        // its team's bots now head for the front, the other team's do not
        assert!(g.is_blocked(1, enemy_base));
        assert_eq!(g.front_for(1, enemy_base), [24.0, 55.0, 385.0]);
        assert_eq!(g.front_for(2, enemy_base), enemy_base);
        // back inside: nothing to do; a new stage clears the front
        assert_eq!(
            g.observe(6.0, 1, 1, [24.0, 55.0, 371.0], false, Some(enemy_base)),
            GuardAction::None
        );
        g.reset_fronts();
        assert_eq!(g.front_for(1, enemy_base), enemy_base);
        // with the team's own base known, a bot outside walks towards it (the front still comes from its trace)
        let own_base = [24.8, 55.1, 402.2];
        g.set_home(1, Some(own_base));
        assert_eq!(
            g.observe(7.0, 1, 1, [24.0, 55.0, 350.0], true, Some(enemy_base)),
            GuardAction::ReturnTo(own_base)
        );
        assert_eq!(g.front_for(1, enemy_base), [24.0, 55.0, 370.0]);
    }

    /// FIX-T7-BOTS: MP_012GR Rush, LIVE-TRAIN-7. An attacker spawned about 105 m up drifts outside its area on the
    /// way down (the game lists it at (64, 101, 445), 24 s). Before the fix that made the attackers' front a point in
    /// the air above their drop zone: every attacker's objective (the enemy base) became its own landing spot, and
    /// all 31 bots stood there for 600 s. Now an airborne bot makes no front; the front comes from the first landed
    /// attacker who walks out of the area's forward edge.
    #[test]
    fn a_bot_on_its_parachute_makes_no_front_and_the_first_landed_one_does() {
        let mut g = AreaGuard::new();
        let enemy_base = [-64.7, 33.3, 156.5];
        let own_base = [24.8, 55.1, 402.2];
        g.set_home(1, Some(own_base));
        let dt = 1.0 / 30.0;
        // The drop: free fall from 143 m, the chute opens at 12 m/s and sinks at 5 m/s to the ground at 41 m;
        // outside the area from 3 s to 9 s of the descent (drifting east).
        let (mut y, mut v, mut t) = (143.0f32, 0.0f32, 15.0f32);
        let mut chute = false;
        let mut airborne_returns = 0;
        while y > 41.0 {
            chute |= v >= 12.0;
            v = if chute { 5.0 } else { v + 9.81 * dt };
            y = (y - v * dt).max(41.0);
            t += dt;
            let outside = (18.0..24.0).contains(&t);
            let pos = [if outside { 64.0 } else { 40.0 }, y, 445.0];
            if let GuardAction::ReturnTo(goal) = g.observe(t, 3, 1, pos, outside, Some(enemy_base)) {
                assert_eq!(goal, own_base, "an airborne bot outside is steered home");
                airborne_returns += 1;
            }
        }
        assert!(airborne_returns > 100, "outside for most of 6 s: {airborne_returns}");
        assert!(
            !g.is_blocked(1, enemy_base),
            "an airborne bot made the front {:?} (LIVE-TRAIN-7: every attacker stood at its landing spot)",
            g.front_for(1, enemy_base)
        );
        assert_eq!(g.turned_back, 0, "an airborne bot is not counted as turned back");
        // Landed: standing, then walking south (towards the enemy base) on the ground; the area's edge at z 300.
        let mut z = 445.0f32;
        let mut front_at = None;
        for _ in 0..(60 * 30) {
            t += dt;
            z -= 5.0 * dt;
            let outside = z < 300.0;
            let _ = g.observe(t, 3, 1, [40.0, 41.0, z], outside, Some(enemy_base));
            if outside {
                front_at = Some(g.front_for(1, enemy_base));
                break;
            }
        }
        let front = front_at.expect("walked out of the area");
        assert!(g.is_blocked(1, enemy_base));
        assert_eq!(g.turned_back, 1);
        assert!(
            (front[1] - 41.0).abs() < 1e-3 && (300.0..=317.0).contains(&front[2]),
            "the front is on the ground just inside the forward edge: {front:?}"
        );
        // A new life starts airborne again.
        g.forget(3);
        assert_eq!(
            g.observe(t + 1.0, 3, 1, [40.0, 140.0, 445.0], true, Some([1.0, 2.0, 3.0])),
            GuardAction::ReturnTo(own_base)
        );
        assert!(!g.is_blocked(1, [1.0, 2.0, 3.0]));
    }

    #[test]
    fn a_bot_that_landed_outside_makes_no_front_until_it_was_inside() {
        let mut g = AreaGuard::new();
        let obj = [0.0, 0.0, -500.0];
        // landed outside (no inside position known): walks back to where it stands, no front
        for i in 0..60 {
            let t = i as f32 / 30.0;
            let _ = g.observe(t, 5, 2, [10.0, 20.0, 0.0], true, Some(obj));
        }
        assert!(!g.is_blocked(2, obj));
        // inside for 2 s, then out again: the front is its inside point
        for i in 60..120 {
            let _ = g.observe(i as f32 / 30.0, 5, 2, [10.0, 20.0, -10.0], false, Some(obj));
        }
        let _ = g.observe(4.1, 5, 2, [10.0, 20.0, -40.0], true, Some(obj));
        assert_eq!(g.front_for(2, obj), [10.0, 20.0, -10.0]);
    }

    #[test]
    fn walks_toward_the_goal_in_the_aim_frame() {
        // goal straight along +Z: yaw 0 (forward (0, 0, 1))
        let (f, s, yaw) = walk_toward([0.0; 3], [0.0, 0.0, 10.0]).expect("walk");
        assert_eq!((f, s), (1.0, 0.0));
        assert!(yaw.abs() < 1e-5 || (yaw - std::f32::consts::TAU).abs() < 1e-5);
        // goal along -X: forward (-sin yaw, cos yaw) = (-1, 0) -> yaw pi/2
        let (_, _, yaw) = walk_toward([0.0; 3], [-10.0, 0.0, 0.0]).expect("walk");
        assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert!(walk_toward([0.0; 3], [0.1, 5.0, 0.1]).is_none(), "already there");
    }

    #[test]
    fn reads_the_areas_outside_list() {
        // two entries: one live player (0x2000_0000), one gone (cell holds 0)
        let mem = |a: usize| -> Option<u32> {
            match a {
                0x1000 => Some(0x5_0000),
                0x1004 => Some(2.5f32.to_bits()),
                0x100C => Some(0x6_0000),
                0x5_0000 => Some(0x2000_0000 + 0xC18),
                0x6_0000 => Some(0),
                _ => None,
            }
        };
        assert_eq!(listed_players(0x1000, 0x1018, mem), vec![(0x2000_0000, 2.5)]);
        assert!(listed_players(0x1000, 0x1001, mem).is_empty(), "not whole entries");
        assert!(listed_players(0, 0, mem).is_empty());
    }
}
