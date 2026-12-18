//! The host contract (round SIM-6): what the host reads from the game, and whether the game did what the host told
//! it, sampled for the per-era contract check (`_rounds/sim-0/design.md` section 5). Diagnosis only: nothing here
//! feeds a bot.
//!
//! Bot behaviour is proven offline (nemesis-sim, the opfor-bots twin); a live session only has to prove that the
//! host's reads and writes are right. So every player update hands this module the raw reads (team, life, seat,
//! position, stance, aim yaw, health, magazine) and, for a virtual bot, what the host commanded it this frame. The
//! round trips are timed here at frame resolution, where they happen, and only counters leave:
//! - **stance**: a commanded stance change (stand / crouch / prone) against the read stance, within
//!   [`STANCE_WINDOW_S`];
//! - **aim**: the soldier's read aim yaw at the start of a frame against the yaws commanded in the two frames before
//!   ([`AIM_TOL_RAD`]); a read that turns more than [`SNAP_RAD`] in one frame while the command did not is a snap;
//! - **seats**: an entry the host made against the read seat within [`SEAT_WINDOW_S`] (and an exit against on
//!   foot);
//! - **parachute and landing**: each life's spawn height, whether the parachute was asked for, and where and when the
//!   bot landed (the area guard's landing test);
//! - **damage**: each death against the last health drop read in the [`DAMAGE_WINDOW_S`] before it;
//! - **weapons**: magazine reads inside `[0, capacity]` and reloads (the magazine rising on the same weapon);
//! - **feed**: Nemesis steps per second and the longest gap between two steps.
//!
//! One `host_contract` line every `[dev] host_contract` seconds (0 = off, the default): the rows of every player
//! seen since the last line (the last read of each), the spawns, deaths and landings since the last line, the
//! objectives as the host holds them, each bot's distance to the foot mesh (filled in by the caller, which owns the
//! navigation), and the cumulative counters. `_rounds/sim-6/host_contract_extract.py` turns a session's lines into
//! the contract's pass bars.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Seconds a commanded stance has to show in the read stance.
pub const STANCE_WINDOW_S: f32 = 1.0;
/// Seconds an entry has to show in the read seat (an exit: on foot).
pub const SEAT_WINDOW_S: f32 = 2.0;
/// Read aim yaw within this of a recent command (3 degrees).
pub const AIM_TOL_RAD: f32 = 3.0 * std::f32::consts::PI / 180.0;
/// A read yaw turning more than this in one frame (45 degrees) while the command did not is a snap.
pub const SNAP_RAD: f32 = std::f32::consts::FRAC_PI_4;
/// A death counts as damaged when a health drop was read this many seconds before it.
pub const DAMAGE_WINDOW_S: f32 = 5.0;
/// A health read above this is out of range (a sanity bound, not a soldier's full health: BFBC2's soldiers have 100,
/// and an era or mode that scales health stays inside it; the line's `hp_max` gives the largest read seen).
pub const HEALTH_SANITY_MAX: f32 = 1000.0;
/// The foot mesh is searched this far from a bot (metres).
pub const MESH_SEARCH_M: f32 = 5.0;
/// The row fields, in order (the header line names them).
pub const ROW_FIELDS: [&str; 18] = [
    "pid", "team", "bot", "alive", "veh", "seat", "sc", "x", "y", "z", "pose", "yaw", "hp", "mag", "cap", "landed",
    "mesh_xz", "mesh_y",
];

/// One player's reads this update.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Reads {
    pub pid: u32,
    pub team: u16,
    /// A virtual bot (the host commands it).
    pub bot: bool,
    pub alive: bool,
    pub in_vehicle: bool,
    /// The seat (vehicle, seat index), when seated.
    pub seat: Option<(usize, u8)>,
    /// Whether the seat's target class read (`bot_seats::seat_target_class`); `None` on foot.
    pub seat_class: Option<bool>,
    /// Frostbite Y-up.
    pub pos: Option<[f32; 3]>,
    /// 0 stand, 1 crouch, 2 prone (`CharacterEntityPoseEnum`).
    pub pose: Option<u32>,
    /// The soldier's aim yaw (radians) as read at the start of this update, before this frame's command.
    pub yaw: Option<f32>,
    pub health: Option<f32>,
    /// The weapon in hand.
    pub mag: Option<Mag>,
}

/// The weapon in hand: its slot, the rounds in its magazine and the magazine's capacity.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Mag {
    pub slot: u32,
    pub in_mag: u32,
    pub capacity: u32,
}

/// What the host commanded a bot this update.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Commanded {
    /// 0 stand, 1 crouch, 2 prone: the stance asked for (before the pose button's own logic).
    pub stance: u8,
    /// The aim yaw written (radians).
    pub yaw: f32,
    /// An entry made this update (vehicle, seat).
    pub enter: Option<(usize, u8)>,
    /// A seat switch made this update (the seat index, same vehicle).
    pub switch: Option<u8>,
    /// An exit made this update.
    pub exit: bool,
    /// The parachute key held.
    pub chute: bool,
}

/// The cumulative counters (the line's `c`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub stance_cmds: u32,
    pub stance_ok: u32,
    pub stance_late: u32,
    pub stance_superseded: u32,
    pub crouch_frames: u32,
    pub prone_frames: u32,
    pub aim_n: u32,
    pub aim_ok: u32,
    pub aim_snaps: u32,
    /// Updates of a bot alive on foot whose aim yaw could not be read (`aim_n` stays 0 when every read fails).
    pub yaw_missing: u32,
    pub seat_cmds: u32,
    pub seat_ok: u32,
    pub seat_late: u32,
    pub seat_wrong: u32,
    pub seat_miss: u32,
    pub seat_class_null: u32,
    pub switch_cmds: u32,
    pub switch_ok: u32,
    pub switch_miss: u32,
    pub exit_cmds: u32,
    pub exit_ok: u32,
    pub exit_miss: u32,
    pub spawns: u32,
    pub deaths: u32,
    /// Deaths of players on foot at their last update alive: the damage bar's denominator (health is read on foot
    /// only, so a death in a vehicle can never show a drop).
    pub deaths_on_foot: u32,
    /// On-foot deaths with a health drop read in the [`DAMAGE_WINDOW_S`] before.
    pub deaths_damaged: u32,
    pub hp_bad: u32,
    pub mag_bad: u32,
    pub reloads: u32,
    pub chute_lives: u32,
    pub landings: u32,
    pub nonfinite_pos: u32,
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct Pending<T> {
    since: f32,
    what: T,
}

/// One player's tracking.
#[derive(Copy, Clone, Debug, Default)]
struct Track {
    alive: bool,
    on_foot: bool,
    /// The commanded yaws of the last two updates (newest first).
    cmd_yaw: [Option<f32>; 2],
    last_read_yaw: Option<f32>,
    stance_want: Option<u8>,
    stance: Option<Pending<u8>>,
    enter: Option<Pending<(usize, u8)>>,
    switch: Option<Pending<u8>>,
    exit: Option<Pending<()>>,
    landing: crate::area_guard::Landing,
    landed: bool,
    spawn_y: Option<f32>,
    chute: bool,
    last_drop: Option<f32>,
    last_health: Option<f32>,
    last_mag: Option<Mag>,
}

/// The sampler.
#[derive(Clone, Debug, Default)]
pub struct HostContract {
    every_s: f32,
    next_line_s: Option<f32>,
    tracks: BTreeMap<u32, Track>,
    rows: BTreeMap<u32, Reads>,
    landed_now: BTreeMap<u32, bool>,
    spawns: Vec<String>,
    deaths: Vec<String>,
    landings: Vec<String>,
    pub c: Counters,
    last_frame: Option<(u64, f32)>,
    frame_at_line: Option<(u64, f32)>,
    gap_max_s: f32,
    lines: u32,
    hp_max: f32,
}

/// `a - b` wrapped to `[-pi, pi]`.
#[must_use]
pub fn angle_diff(a: f32, b: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let d = (a - b).rem_euclid(tau);
    if d > std::f32::consts::PI { d - tau } else { d }
}

fn opt_f(v: Option<f32>, prec: usize) -> String {
    match v {
        Some(x) if x.is_finite() => format!("{x:.prec$}"),
        _ => "null".into(),
    }
}

fn opt_u<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "null".into(), |x| x.to_string())
}

impl HostContract {
    /// A sampler writing a line every `every_s` seconds.
    #[must_use]
    pub fn new(every_s: f32) -> Self {
        Self {
            every_s: every_s.max(0.1),
            ..Self::default()
        }
    }

    /// The header line (once a session): the row fields and the windows.
    #[must_use]
    pub fn header_line(&self, bots: u32, bounds: ([f32; 3], [f32; 3])) -> String {
        let fields: Vec<String> = ROW_FIELDS.iter().map(|f| format!("\"{f}\"")).collect();
        format!(
            r#"{{"ev":"host_contract","kind":"header","v":1,"every_s":{:.1},"bots":{bots},"bounds":[[{:.0},{:.0},{:.0}],[{:.0},{:.0},{:.0}]],"windows":{{"stance_s":{STANCE_WINDOW_S},"seat_s":{SEAT_WINDOW_S},"aim_deg":3,"snap_deg":45,"damage_s":{DAMAGE_WINDOW_S},"mesh_search_m":{MESH_SEARCH_M}}},"row":[{}]}}"#,
            self.every_s,
            bounds.0[0],
            bounds.0[1],
            bounds.0[2],
            bounds.1[0],
            bounds.1[1],
            bounds.1[2],
            fields.join(",")
        )
    }

    /// A Nemesis step count read at `now` (the feed rate and its longest gap).
    pub fn note_frame(&mut self, frame: u64, now: f32) {
        match self.last_frame {
            Some((f, t)) if frame != f => {
                self.gap_max_s = self.gap_max_s.max(now - t);
                self.last_frame = Some((frame, now));
            }
            None => self.last_frame = Some((frame, now)),
            _ => {}
        }
        if self.frame_at_line.is_none() {
            self.frame_at_line = Some((frame, now));
        }
    }

    /// One player update: its reads and, for a bot, this update's commands.
    pub fn observe(&mut self, now: f32, r: &Reads, cmd: Option<&Commanded>) {
        let tr = self.tracks.entry(r.pid).or_default();
        let on_foot = r.alive && !r.in_vehicle;
        // A new life.
        if r.alive && !tr.alive {
            *tr = Track {
                alive: true,
                ..Track::default()
            };
            if let Some(p) = r.pos {
                self.c.spawns += 1;
                tr.spawn_y = Some(p[1]);
                self.spawns.push(format!(
                    "[{},{},{:.1},{:.1},{:.1},{now:.1}]",
                    r.pid, r.team, p[0], p[1], p[2]
                ));
            }
        }
        // A death: was a health drop read shortly before it?
        if !r.alive && tr.alive {
            self.c.deaths += 1;
            let age = tr.last_drop.map(|t| now - t);
            if tr.on_foot {
                self.c.deaths_on_foot += 1;
                if age.is_some_and(|a| a <= DAMAGE_WINDOW_S) {
                    self.c.deaths_damaged += 1;
                }
            }
            self.deaths.push(format!(
                "[{},{now:.1},{},{}]",
                r.pid,
                opt_f(age, 1),
                u8::from(!tr.on_foot)
            ));
            if tr.chute {
                self.c.chute_lives += 1;
            }
            *tr = Track::default();
        }
        tr.alive = r.alive;
        if let Some(p) = r.pos
            && !p.iter().all(|v| v.is_finite())
        {
            self.c.nonfinite_pos += 1;
        }

        // Landing (the area guard's test) and the parachute.
        if r.alive
            && let Some(p) = r.pos.filter(|p| p.iter().all(|v| v.is_finite()))
        {
            let landed = tr.landing.step(now, p[1]);
            if landed && !tr.landed {
                self.c.landings += 1;
                let drop = tr.spawn_y.map(|y| y - p[1]);
                self.landings.push(format!(
                    "[{},{now:.1},{:.1},{},{}]",
                    r.pid,
                    p[1],
                    u8::from(tr.chute),
                    opt_f(drop, 1)
                ));
            }
            tr.landed = landed;
        }
        if cmd.is_some_and(|c| c.chute) {
            tr.chute = true;
        }

        // Health: drops, and reads out of range.
        if r.alive && !r.in_vehicle {
            if let Some(h) = r.health {
                if !h.is_finite() || !(0.0..=HEALTH_SANITY_MAX).contains(&h) {
                    self.c.hp_bad += 1;
                } else {
                    self.hp_max = self.hp_max.max(h);
                    if tr.last_health.is_some_and(|prev| prev - h >= 1.0) {
                        tr.last_drop = Some(now);
                    }
                    tr.last_health = Some(h);
                }
            }
        } else {
            tr.last_health = None;
        }

        // The magazine: in range, and reloads (the magazine of the same slot rising; a scavenged kit's weapon of the
        // same slot and capacity would count too).
        if let Some(m) = r.mag {
            if m.capacity == 0 || m.in_mag > m.capacity {
                self.c.mag_bad += 1;
            }
            if let Some(pm) = tr.last_mag
                && pm.slot == m.slot
                && pm.capacity == m.capacity
                && m.in_mag > pm.in_mag
                && r.alive
            {
                self.c.reloads += 1;
            }
            tr.last_mag = Some(m);
        }

        if r.bot && on_foot {
            match r.pose {
                Some(1) => self.c.crouch_frames += 1,
                Some(2) => self.c.prone_frames += 1,
                _ => {}
            }
        }

        // Aim: the read at the start of this update against the last two commands.
        if r.bot && on_foot && tr.on_foot {
            if let Some(y) = r.yaw.filter(|y| y.is_finite()) {
                let (mut n, mut hit) = (0, false);
                for c in tr.cmd_yaw.iter().flatten() {
                    n += 1;
                    hit |= angle_diff(y, *c).abs() <= AIM_TOL_RAD;
                }
                if n > 0 {
                    self.c.aim_n += 1;
                    self.c.aim_ok += u32::from(hit);
                }
                if let Some(prev) = tr.last_read_yaw
                    && angle_diff(y, prev).abs() > SNAP_RAD
                {
                    let cmd_turn = match tr.cmd_yaw {
                        [Some(a), Some(b)] => angle_diff(a, b).abs(),
                        _ => 0.0,
                    };
                    if cmd_turn <= SNAP_RAD {
                        self.c.aim_snaps += 1;
                    }
                }
                tr.last_read_yaw = Some(y);
            } else {
                self.c.yaw_missing += 1;
            }
        } else {
            tr.last_read_yaw = None;
        }

        // Stance: a pending command resolves on the read stance, or runs out.
        if let Some(p) = tr.stance {
            if r.pose == Some(u32::from(p.what)) {
                if now - p.since <= STANCE_WINDOW_S {
                    self.c.stance_ok += 1;
                } else {
                    self.c.stance_late += 1;
                }
                tr.stance = None;
            } else if now - p.since > STANCE_WINDOW_S || !on_foot {
                self.c.stance_late += u32::from(on_foot);
                tr.stance = None;
            }
        }

        // Seats.
        if let Some(p) = tr.enter {
            if r.seat == Some(p.what) {
                if now - p.since <= SEAT_WINDOW_S {
                    self.c.seat_ok += 1;
                } else {
                    self.c.seat_late += 1;
                }
                tr.enter = None;
            } else if now - p.since > SEAT_WINDOW_S {
                if r.in_vehicle {
                    self.c.seat_wrong += 1;
                } else {
                    self.c.seat_miss += 1;
                }
                tr.enter = None;
            }
        }
        if let Some(p) = tr.switch {
            if r.seat.is_some_and(|s| s.1 == p.what) {
                self.c.switch_ok += 1;
                tr.switch = None;
            } else if now - p.since > SEAT_WINDOW_S || !r.in_vehicle {
                self.c.switch_miss += 1;
                tr.switch = None;
            }
        }
        if let Some(p) = tr.exit {
            if !r.in_vehicle {
                self.c.exit_ok += 1;
                tr.exit = None;
            } else if now - p.since > SEAT_WINDOW_S {
                self.c.exit_miss += 1;
                tr.exit = None;
            }
        }
        if r.alive && r.in_vehicle && r.seat_class == Some(false) {
            self.c.seat_class_null += 1;
        }

        // This update's commands open the next round trips.
        if let Some(c) = cmd {
            if on_foot {
                if tr.stance_want != Some(c.stance) {
                    let first = tr.stance_want.is_none();
                    tr.stance_want = Some(c.stance);
                    if tr.stance.is_some() {
                        self.c.stance_superseded += 1;
                        tr.stance = None;
                    }
                    // The first command of a life and a stance already held are no round trip.
                    if !first && r.pose.is_some() && r.pose != Some(u32::from(c.stance)) {
                        self.c.stance_cmds += 1;
                        tr.stance = Some(Pending {
                            since: now,
                            what: c.stance,
                        });
                    }
                }
                tr.cmd_yaw = [Some(c.yaw).filter(|y| y.is_finite()), tr.cmd_yaw[0]];
            } else {
                tr.stance_want = None;
                tr.stance = None;
                tr.cmd_yaw = [None, None];
            }
            if let Some(e) = c.enter
                && tr.enter.is_none_or(|p| p.what != e)
            {
                self.c.seat_cmds += 1;
                tr.enter = Some(Pending { since: now, what: e });
            }
            if let Some(seat) = c.switch
                && r.in_vehicle
                && tr.switch.is_none_or(|p| p.what != seat)
            {
                self.c.switch_cmds += 1;
                tr.switch = Some(Pending { since: now, what: seat });
            }
            if c.exit && tr.exit.is_none() && r.in_vehicle {
                self.c.exit_cmds += 1;
                tr.exit = Some(Pending { since: now, what: () });
            }
        }
        tr.on_foot = on_foot;
        self.landed_now.insert(r.pid, tr.landed);
        self.rows.insert(r.pid, *r);
    }

    /// Whether a line is due at `now`.
    #[must_use]
    pub fn line_due(&mut self, now: f32) -> bool {
        match self.next_line_s {
            None => {
                self.next_line_s = Some(now + self.every_s);
                false
            }
            Some(t) => now >= t,
        }
    }

    /// The rows' bots that a foot-mesh check applies to: alive, on foot, landed, with a finite position.
    #[must_use]
    pub fn mesh_candidates(&self) -> Vec<(u32, [f32; 3])> {
        self.rows
            .values()
            .filter(|r| r.bot && r.alive && !r.in_vehicle && self.landed_now.get(&r.pid) == Some(&true))
            .filter_map(|r| r.pos.filter(|p| p.iter().all(|v| v.is_finite())).map(|p| (r.pid, p)))
            .collect()
    }

    /// The line, and the sampler starts the next period. `mesh`: each checked bot's (flat, vertical) distance to the
    /// nearest foot-mesh point, `None` when there is none within [`MESH_SEARCH_M`]. `objectives`: the JSON of the
    /// objectives as the host holds them.
    pub fn take_line(&mut self, now: f32, mesh: &BTreeMap<u32, Option<(f32, f32)>>, objectives: &str) -> String {
        self.next_line_s = Some(now + self.every_s);
        self.lines += 1;
        let (hz, frame) = match (self.frame_at_line, self.last_frame) {
            (Some((f0, t0)), Some((f1, t1))) if t1 > t0 => (f1.saturating_sub(f0) as f32 / (t1 - t0), f1),
            (_, Some((f1, _))) => (0.0, f1),
            _ => (0.0, 0),
        };
        self.frame_at_line = self.last_frame;
        let mut rows = String::new();
        for (i, r) in self.rows.values().enumerate() {
            if i > 0 {
                rows.push(',');
            }
            let p = r.pos.unwrap_or([f32::NAN; 3]);
            let (mx, my) = match mesh.get(&r.pid) {
                Some(Some((a, b))) => (opt_f(Some(*a), 1), opt_f(Some(*b), 1)),
                Some(None) => ("-1".into(), "-1".into()),
                None => ("null".into(), "null".into()),
            };
            let _ = write!(
                rows,
                "[{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{mx},{my}]",
                r.pid,
                r.team,
                u8::from(r.bot),
                u8::from(r.alive),
                u8::from(r.in_vehicle),
                opt_u(r.seat.map(|s| s.1)),
                opt_u(r.seat_class.map(u8::from)),
                opt_f(r.pos.map(|_| p[0]), 1),
                opt_f(r.pos.map(|_| p[1]), 1),
                opt_f(r.pos.map(|_| p[2]), 1),
                opt_u(r.pose),
                opt_f(r.yaw, 3),
                opt_f(r.health, 0),
                opt_u(r.mag.map(|m| m.in_mag)),
                opt_u(r.mag.map(|m| m.capacity)),
                u8::from(self.landed_now.get(&r.pid) == Some(&true)),
            );
        }
        let c = &self.c;
        let line = format!(
            r#"{{"ev":"host_contract","t":{now:.1},"n":{},"frame":{frame},"hz":{hz:.1},"gap_max_s":{:.2},"hp_max":{:.0},"rows":[{rows}],"spawns":[{}],"deaths":[{}],"landings":[{}],"obj":{objectives},"c":{{"stance_cmds":{},"stance_ok":{},"stance_late":{},"stance_superseded":{},"crouch_frames":{},"prone_frames":{},"aim_n":{},"aim_ok":{},"aim_snaps":{},"yaw_missing":{},"seat_cmds":{},"seat_ok":{},"seat_late":{},"seat_wrong":{},"seat_miss":{},"seat_class_null":{},"switch_cmds":{},"switch_ok":{},"switch_miss":{},"exit_cmds":{},"exit_ok":{},"exit_miss":{},"spawns":{},"deaths":{},"deaths_on_foot":{},"deaths_damaged":{},"hp_bad":{},"mag_bad":{},"reloads":{},"chute_lives":{},"landings":{},"nonfinite_pos":{}}}}}"#,
            self.lines,
            self.gap_max_s,
            self.hp_max,
            self.spawns.join(","),
            self.deaths.join(","),
            self.landings.join(","),
            c.stance_cmds,
            c.stance_ok,
            c.stance_late,
            c.stance_superseded,
            c.crouch_frames,
            c.prone_frames,
            c.aim_n,
            c.aim_ok,
            c.aim_snaps,
            c.yaw_missing,
            c.seat_cmds,
            c.seat_ok,
            c.seat_late,
            c.seat_wrong,
            c.seat_miss,
            c.seat_class_null,
            c.switch_cmds,
            c.switch_ok,
            c.switch_miss,
            c.exit_cmds,
            c.exit_ok,
            c.exit_miss,
            c.spawns,
            c.deaths,
            c.deaths_on_foot,
            c.deaths_damaged,
            c.hp_bad,
            c.mag_bad,
            c.reloads,
            c.chute_lives,
            c.landings,
            c.nonfinite_pos,
        );
        self.rows.clear();
        self.spawns.clear();
        self.deaths.clear();
        self.landings.clear();
        self.gap_max_s = 0.0;
        line
    }
}

/// The objectives as the host holds them: `{"flags":[[zone, owner]],"mcoms":[[zone, in_play, armed, destroyed]]}`.
#[must_use]
pub fn objectives_json(flags: &[(u32, Option<u16>)], mcoms: &[(u32, bool, bool, bool)]) -> String {
    let f: Vec<String> = flags.iter().map(|(z, o)| format!("[{z},{}]", opt_u(*o))).collect();
    let m: Vec<String> = mcoms
        .iter()
        .map(|(z, p, a, d)| format!("[{z},{},{},{}]", u8::from(*p), u8::from(*a), u8::from(*d)))
        .collect();
    format!(r#"{{"flags":[{}],"mcoms":[{}]}}"#, f.join(","), m.join(","))
}

/// A bot's (flat, vertical) distance from `pos` to the foot-mesh point `nearest` (both Frostbite Y-up).
#[must_use]
pub fn mesh_offset(pos: [f32; 3], nearest: [f32; 3]) -> (f32, f32) {
    let flat = ((pos[0] - nearest[0]).powi(2) + (pos[2] - nearest[2]).powi(2)).sqrt();
    (flat, (pos[1] - nearest[1]).abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bot(pid: u32, alive: bool, pos: [f32; 3]) -> Reads {
        Reads {
            pid,
            team: 1,
            bot: true,
            alive,
            pos: Some(pos),
            pose: Some(0),
            ..Reads::default()
        }
    }

    fn cmd(stance: u8, yaw: f32) -> Commanded {
        Commanded {
            stance,
            yaw,
            ..Commanded::default()
        }
    }

    #[test]
    fn angles_wrap() {
        assert!((angle_diff(0.01, std::f32::consts::TAU - 0.01) - 0.02).abs() < 1e-4);
        assert!((angle_diff(1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((angle_diff(0.5, 1.0) + 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_stance_read_back_in_time_counts_ok_and_a_refused_one_late() {
        let mut hc = HostContract::new(1.0);
        let mut r = bot(3, true, [0.0, 10.0, 0.0]);
        let dt = 1.0 / 30.0;
        hc.observe(0.0, &r, Some(&cmd(0, 0.0)));
        // crouch asked at t = dt; the read shows it 10 frames later
        hc.observe(dt, &r, Some(&cmd(1, 0.0)));
        for i in 2..12 {
            hc.observe(i as f32 * dt, &r, Some(&cmd(1, 0.0)));
        }
        r.pose = Some(1);
        hc.observe(12.0 * dt, &r, Some(&cmd(1, 0.0)));
        assert_eq!((hc.c.stance_cmds, hc.c.stance_ok, hc.c.stance_late), (1, 1, 0));
        // prone asked; never read
        for i in 13..60 {
            hc.observe(i as f32 * dt, &r, Some(&cmd(2, 0.0)));
        }
        assert_eq!((hc.c.stance_cmds, hc.c.stance_ok, hc.c.stance_late), (2, 1, 1));
        assert!(hc.c.crouch_frames > 40);
    }

    #[test]
    fn aim_reads_match_a_recent_command_and_an_unasked_turn_is_a_snap() {
        let mut hc = HostContract::new(1.0);
        let mut r = bot(4, true, [0.0, 10.0, 0.0]);
        let dt = 1.0 / 30.0;
        // the game shows each command one frame later
        let mut shown = None;
        for i in 0..30 {
            let want = 1.0 + 0.01 * i as f32;
            r.yaw = shown;
            hc.observe(i as f32 * dt, &r, Some(&cmd(0, want)));
            shown = Some(want);
        }
        assert_eq!(hc.c.aim_n, 29);
        assert_eq!(hc.c.aim_ok, 29);
        assert_eq!(hc.c.aim_snaps, 0);
        // the game turns the soldier by 90 degrees on its own
        r.yaw = Some(1.29 + std::f32::consts::FRAC_PI_2);
        hc.observe(1.0, &r, Some(&cmd(0, 1.30)));
        assert_eq!(hc.c.aim_n, 30);
        assert_eq!(hc.c.aim_ok, 29);
        assert_eq!(hc.c.aim_snaps, 1);
        // an unreadable aim is counted, not compared
        r.yaw = None;
        hc.observe(1.1, &r, Some(&cmd(0, 1.30)));
        assert_eq!((hc.c.aim_n, hc.c.yaw_missing), (30, 1));
    }

    #[test]
    fn seats_resolve_on_the_read_seat_and_exits_on_foot() {
        let mut hc = HostContract::new(1.0);
        let mut r = bot(5, true, [0.0, 10.0, 0.0]);
        hc.observe(0.0, &r, Some(&cmd(0, 0.0)));
        let enter = Commanded {
            enter: Some((0x1000, 1)),
            ..cmd(0, 0.0)
        };
        hc.observe(0.1, &r, Some(&enter));
        r.in_vehicle = true;
        r.seat = Some((0x1000, 1));
        r.seat_class = Some(true);
        hc.observe(0.2, &r, None);
        assert_eq!((hc.c.seat_cmds, hc.c.seat_ok), (1, 1));
        // a switch to seat 2 that shows, and one to seat 3 that never does
        let switch = |seat| Commanded {
            switch: Some(seat),
            ..cmd(0, 0.0)
        };
        hc.observe(1.0, &r, Some(&switch(2)));
        r.seat = Some((0x1000, 2));
        hc.observe(1.1, &r, None);
        hc.observe(2.0, &r, Some(&switch(3)));
        hc.observe(4.5, &r, None);
        assert_eq!((hc.c.switch_cmds, hc.c.switch_ok, hc.c.switch_miss), (2, 1, 1));
        let exit = Commanded {
            exit: true,
            ..cmd(0, 0.0)
        };
        hc.observe(5.0, &r, Some(&exit));
        r.in_vehicle = false;
        r.seat = None;
        hc.observe(5.1, &r, None);
        assert_eq!((hc.c.exit_cmds, hc.c.exit_ok), (1, 1));
        // an entry that never seats
        hc.observe(6.0, &r, Some(&enter));
        hc.observe(8.5, &r, None);
        assert_eq!(hc.c.seat_miss, 1);
    }

    #[test]
    fn a_drop_spawn_lands_and_deaths_check_their_damage() {
        let mut hc = HostContract::new(1.0);
        let dt = 1.0 / 30.0;
        let mut y = 150.0f32;
        let mut r = bot(6, true, [0.0, y, 0.0]);
        r.health = Some(100.0);
        let mut chute = Commanded {
            chute: true,
            ..cmd(0, 0.0)
        };
        let mut t = 0.0;
        while y > 41.0 {
            r.pos = Some([0.0, y, 0.0]);
            hc.observe(t, &r, Some(&chute));
            y -= 5.0 * dt;
            t += dt;
        }
        chute.chute = false;
        for _ in 0..60 {
            r.pos = Some([0.0, 41.0, 0.0]);
            hc.observe(t, &r, Some(&chute));
            t += dt;
        }
        assert_eq!(hc.c.spawns, 1);
        assert_eq!(hc.c.landings, 1);
        assert!(hc.landings[0].starts_with("[6,"), "{:?}", hc.landings);
        assert!(hc.landings[0].ends_with(",1,109.0]"), "{:?}", hc.landings);
        // shot, then killed
        r.health = Some(60.0);
        hc.observe(t, &r, None);
        r.alive = false;
        r.health = None;
        hc.observe(t + 1.0, &r, None);
        assert_eq!((hc.c.deaths, hc.c.deaths_damaged, hc.c.chute_lives), (1, 1, 1));
        // a new life killed without a read drop
        r.alive = true;
        r.health = Some(100.0);
        hc.observe(t + 5.0, &r, None);
        r.alive = false;
        hc.observe(t + 6.0, &r, None);
        assert_eq!((hc.c.spawns, hc.c.deaths, hc.c.deaths_damaged), (2, 2, 1));
        // a life killed in a vehicle: a death, but not one the on-foot health read could see
        r.alive = true;
        r.in_vehicle = true;
        r.health = None;
        hc.observe(t + 10.0, &r, None);
        r.alive = false;
        hc.observe(t + 11.0, &r, None);
        assert_eq!((hc.c.deaths, hc.c.deaths_on_foot, hc.c.deaths_damaged), (3, 2, 1));
        assert!(
            hc.deaths.last().is_some_and(|d| d.ends_with(",null,1]")),
            "{:?}",
            hc.deaths
        );
    }

    #[test]
    fn magazines_count_reloads_and_bad_reads() {
        let mut hc = HostContract::new(1.0);
        let mut r = bot(7, true, [0.0, 10.0, 0.0]);
        for (slot, in_mag, capacity) in [
            (0, 30, 30),
            (0, 10, 30),
            (0, 0, 30),
            (0, 30, 30),
            (0, 31, 30),
            (0, 5, 30),
            (1, 30, 30),
        ] {
            r.mag = Some(Mag { slot, in_mag, capacity });
            hc.observe(0.0, &r, None);
        }
        // a switch to another slot of the same capacity is no reload
        assert_eq!((hc.c.reloads, hc.c.mag_bad), (2, 1));
    }

    #[test]
    fn the_line_carries_rows_events_feed_and_mesh() {
        let mut hc = HostContract::new(1.0);
        assert!(!hc.line_due(0.0));
        hc.note_frame(0, 0.0);
        let r = bot(8, true, [1.0, 2.0, 3.0]);
        hc.observe(0.0, &r, Some(&cmd(0, 0.0)));
        for i in 1..=30 {
            hc.note_frame(i, i as f32 / 30.0);
        }
        assert!(hc.line_due(1.0));
        let mut mesh = BTreeMap::new();
        mesh.insert(8, Some((0.4, 0.2)));
        let line = hc.take_line(
            1.0,
            &mesh,
            &objectives_json(&[(1, Some(2)), (2, None)], &[(5, true, false, false)]),
        );
        assert!(
            line.starts_with(r#"{"ev":"host_contract","t":1.0,"n":1,"frame":30,"hz":30.0,"#),
            "{line}"
        );
        assert!(
            line.contains(r#""rows":[[8,1,1,1,0,null,null,1.0,2.0,3.0,0,null,null,null,null,0,0.4,0.2]]"#),
            "{line}"
        );
        assert!(line.contains(r#""spawns":[[8,1,1.0,2.0,3.0,0.0]]"#), "{line}");
        assert!(
            line.contains(r#""obj":{"flags":[[1,2],[2,null]],"mcoms":[[5,1,0,0]]}"#),
            "{line}"
        );
        assert!(line.ends_with(r#""landings":0,"nonfinite_pos":0}}"#), "{line}");
        assert_eq!(line.matches('{').count(), line.matches('}').count());
        assert!(!hc.line_due(1.5));
        let h = hc.header_line(31, ([-2048.0; 3], [2048.0; 3]));
        assert!(
            h.contains(r#""row":["pid","team","bot","#) && h.ends_with(r#""mesh_xz","mesh_y"]}"#),
            "{h}"
        );
        // the next line has no rows until players are seen again
        let line = hc.take_line(2.0, &BTreeMap::new(), "null");
        assert!(line.contains(r#""rows":[],"spawns":[]"#), "{line}");
        assert!(line.contains(r#""spawns":1,"#), "{line}");
    }

    #[test]
    fn mesh_offsets_split_flat_and_vertical() {
        let (f, v) = mesh_offset([3.0, 10.0, 4.0], [0.0, 8.5, 0.0]);
        assert!((f - 5.0).abs() < 1e-5 && (v - 1.5).abs() < 1e-5);
    }
}
