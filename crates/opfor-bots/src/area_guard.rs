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

use std::collections::{BTreeMap, VecDeque};

/// Inside positions kept per bot, seconds.
pub const INSIDE_TRACE_S: f32 = 3.0;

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
    [
        p[0].round() as i32,
        p[1].round() as i32,
        p[2].round() as i32,
    ]
}

/// The guard's state for one match.
#[derive(Debug, Default)]
pub struct AreaGuard {
    inside: BTreeMap<u32, VecDeque<(f32, [f32; 3])>>,
    outside: BTreeMap<u32, [f32; 3]>,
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
        if !outside {
            self.outside.remove(&pid);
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
        if let Some(back) = self.outside.get(&pid) {
            return GuardAction::ReturnTo(home.unwrap_or(*back));
        }
        // Newly outside: back to the oldest kept inside position (a few metres inside the edge).
        let back = self
            .inside
            .get(&pid)
            .and_then(|t| t.front())
            .map_or(pos, |f| f.1);
        self.outside.insert(pid, back);
        self.turned_back += 1;
        if let Some(obj) = objective {
            self.fronts.entry((team, key(obj))).or_insert(back);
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
        self.fronts
            .get(&(team, key(objective)))
            .copied()
            .unwrap_or(objective)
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
pub fn listed_players(
    begin: usize,
    end: usize,
    read: impl Fn(usize) -> Option<u32>,
) -> Vec<(usize, f32)> {
    const ENTRY: usize = 12;
    const PLAYER_IN_CELL: usize = 0xC18;
    let mut out = Vec::new();
    if begin == 0
        || end < begin
        || !(end - begin).is_multiple_of(ENTRY)
        || (end - begin) / ENTRY > 64
    {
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
            assert_eq!(
                g.observe(t, 1, 1, pos, false, Some(enemy_base)),
                GuardAction::None
            );
        }
        // at t 5.0 the game lists it outside; it goes back to the oldest inside point of the last 3 s (t 1.5)
        let out = g.observe(5.0, 1, 1, [24.0, 55.0, 350.0], true, Some(enemy_base));
        assert_eq!(out, GuardAction::ReturnTo([24.0, 55.0, 385.0]));
        // the same point while it stays outside
        assert_eq!(
            g.observe(5.5, 1, 1, [24.0, 55.0, 352.0], true, Some(enemy_base)),
            out
        );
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

    #[test]
    fn walks_toward_the_goal_in_the_aim_frame() {
        // goal straight along +Z: yaw 0 (forward (0, 0, 1))
        let (f, s, yaw) = walk_toward([0.0; 3], [0.0, 0.0, 10.0]).expect("walk");
        assert_eq!((f, s), (1.0, 0.0));
        assert!(yaw.abs() < 1e-5 || (yaw - std::f32::consts::TAU).abs() < 1e-5);
        // goal along -X: forward (-sin yaw, cos yaw) = (-1, 0) -> yaw pi/2
        let (_, _, yaw) = walk_toward([0.0; 3], [-10.0, 0.0, 0.0]).expect("walk");
        assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert!(
            walk_toward([0.0; 3], [0.1, 5.0, 0.1]).is_none(),
            "already there"
        );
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
        assert_eq!(
            listed_players(0x1000, 0x1018, mem),
            vec![(0x2000_0000, 2.5)]
        );
        assert!(
            listed_players(0x1000, 0x1001, mem).is_empty(),
            "not whole entries"
        );
        assert!(listed_players(0, 0, mem).is_empty());
    }
}
