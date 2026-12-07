//! Aircraft and boats for the bots' pilots (round BOT-15): the craft state nemesis's pilot reads
//! (`nemesis_ai::CraftState`), from the vehicle's world matrix, its motion and its seats; the bot's bomb and gear
//! buttons; the LCVP cradle release from a bot driver's throttle; and the `bot_air` log lines.
//!
//! Nothing here writes to a vehicle. The pilot's axes go through the seat's own input (the occupant input path,
//! `opfor_nemesis::push_virtual_player_input`), as a player's pad does.
//!
//! Conventions: Frostbite world matrices are row-major `LinearTransform`s (right, up, forward, translation; the
//! same rows the turret code and BF1943's gear watch read), Y up; nemesis is Z up with `fb_to_nemesis` =
//! `(x, -z, y)`, yaw counter-clockwise from +X, pitch nose up, roll right wing down.

use nemesis_ai::{CraftKind, CraftState, PilotOutput};
use nemesis_proto::{LocomotionDomain, Vec3};

use crate::hpd_nav::fb_to_nemesis;

/// The pilot's craft kind for a seated vehicle's domain (`None`: a ground vehicle or a gun; driven as before).
pub fn craft_kind(domain: LocomotionDomain) -> Option<CraftKind> {
    match domain {
        LocomotionDomain::RotaryAir => Some(CraftKind::Heli),
        LocomotionDomain::FixedWingAir => Some(CraftKind::Plane),
        LocomotionDomain::Naval => Some(CraftKind::Boat),
        _ => None,
    }
}

/// BF1943's carrier landing craft (`NameSid` "Landing Craft"; LCVP in other data).
pub fn is_landing_craft(name_sid: &str) -> bool {
    let s = name_sid.to_ascii_lowercase();
    s.contains("landing craft") || s.contains("lcvp")
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

/// Yaw, pitch and roll in nemesis's frame from a Frostbite world matrix: the forward row's heading and climb, and
/// the bank of the geometric right (forward x up).
pub fn attitude_nem(m: &[f32; 16]) -> (f32, f32, f32) {
    let fwd = fb_to_nemesis([m[8], m[9], m[10]]).normalize_or_zero();
    let up = fb_to_nemesis([m[4], m[5], m[6]]).normalize_or_zero();
    let yaw = fwd.y.atan2(fwd.x);
    let pitch = fwd.z.clamp(-1.0, 1.0).asin();
    let right = cross(fwd, up).normalize_or_zero();
    let roll = (-right.z).clamp(-1.0, 1.0).asin();
    (yaw, pitch, roll)
}

/// A craft's state from its matrix, its velocity (nemesis frame) and its seats.
pub fn craft_state(
    kind: CraftKind,
    m: &[f32; 16],
    vel_nem: Vec3,
    crew: u8,
    seats: u8,
    landing_craft: bool,
) -> CraftState {
    let (yaw, pitch, roll) = attitude_nem(m);
    CraftState {
        kind,
        pos: fb_to_nemesis([m[12], m[13], m[14]]),
        vel: vel_nem,
        yaw,
        pitch,
        roll,
        health: None,
        crew: crew.max(1),
        seats: seats.max(1),
        landing_craft,
    }
}

/// Per-vehicle motion from successive positions (a vehicle's own velocity is not read): the last position and
/// time, and a smoothed velocity in nemesis's frame.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Motion {
    last: Option<([f32; 3], f32)>,
    pub vel: Vec3,
}

impl Motion {
    /// A new sample at clock `t` seconds; returns the smoothed velocity. A jump over 150 m/s (a respawn, a teleport)
    /// resets it.
    pub fn sample(&mut self, pos_fb: [f32; 3], t: f32) -> Vec3 {
        if let Some((p, t0)) = self.last {
            let dt = t - t0;
            if dt > 1e-3 {
                let v = fb_to_nemesis([
                    (pos_fb[0] - p[0]) / dt,
                    (pos_fb[1] - p[1]) / dt,
                    (pos_fb[2] - p[2]) / dt,
                ]);
                if v.length() > 150.0 {
                    self.vel = Vec3::ZERO;
                } else {
                    // Light smoothing: a third of the new sample (the server's frames are uneven).
                    self.vel = self.vel.scale(0.67) + v.scale(0.33);
                }
                self.last = Some((pos_fb, t));
            }
        } else {
            self.last = Some((pos_fb, t));
        }
        self.vel
    }
}

/// The LCVP cradle release for bot drivers (BF43-RE-01): the host releases a cradle when the boat's driver opens
/// the throttle (`opfor-host` `eras::bf1943`, spawner slot 45). A bot's throttle never reaches the local client's
/// input-frame hook, so the bot side asks once per boarding.
#[derive(Clone, Debug, Default)]
pub struct LcvpWatch {
    /// (bot, boat) pairs already asked.
    asked: Vec<(u32, usize)>,
}

impl LcvpWatch {
    /// Whether to ask the host to release `boat` now: a bot driving a landing craft with its throttle open, once
    /// per (bot, boat).
    pub fn should_request(&mut self, pid: u32, boat: usize, driver: bool, throttle: f32) -> bool {
        if !driver || throttle.abs() <= 0.01 || boat == 0 {
            return false;
        }
        if self.asked.contains(&(pid, boat)) {
            return false;
        }
        self.asked.push((pid, boat));
        if self.asked.len() > 256 {
            self.asked.remove(0);
        }
        true
    }

    /// The bot left the boat: a later boarding asks again.
    pub fn left(&mut self, pid: u32) {
        self.asked.retain(|(p, _)| *p != pid);
    }
}

/// Per piloted craft: what the log reported last.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct AirLog {
    pub last_t: f32,
    pub airborne_since: Option<f32>,
    pub airborne: bool,
    pub releases: u32,
    /// A line was logged for this craft (the first call always logs).
    pub started: bool,
}

/// The `bot_air` line for a piloted craft: every `every_s` seconds, and on take-off, landing and bomb releases.
/// Returns the lines to log.
#[allow(clippy::too_many_arguments)]
pub fn air_lines(
    log: &mut AirLog,
    t: f32,
    pid: u32,
    vehicle: usize,
    st: &CraftState,
    po: &PilotOutput,
    flips: u32,
    every_s: f32,
) -> Vec<String> {
    let mut out = Vec::new();
    let kind = match st.kind {
        CraftKind::Heli => "heli",
        CraftKind::Plane => "plane",
        CraftKind::Boat => "boat",
    };
    let airborne = st.kind != CraftKind::Boat && !po.on_ground && po.height.is_none_or(|h| h > 6.0);
    let mut ev = None;
    if airborne && !log.airborne {
        log.airborne_since = Some(t);
        ev = Some("takeoff");
    } else if !airborne && log.airborne {
        ev = Some("landed");
    }
    if st.kind == CraftKind::Boat && po.on_ground && po.phase == nemesis_ai::PilotPhase::Beached {
        ev = ev.or(Some("beached"));
    }
    if po.release {
        log.releases += 1;
        ev = Some("release");
    }
    let flown = if airborne {
        log.airborne_since.map_or(0.0, |s| t - s)
    } else {
        0.0
    };
    let due = !log.started || t - log.last_t >= every_s || ev.is_some();
    if due && !(ev == Some("beached") && t - log.last_t < every_s) {
        log.last_t = t;
        log.started = true;
        out.push(format!(
            r#"{{"ev":"bot_air","t":{t:.1},"pid":{pid},"vehicle":"{vehicle:#x}","kind":"{kind}","event":"{}","phase":"{}","h":{},"speed":{:.1},"att_deg":[{:.0},{:.0},{:.0}],"axes":[{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}],"crew":{},"airborne_s":{flown:.1},"aligned":{},"gear_up":{},"releases":{},"flips":{flips},"waiting":{}}}"#,
            ev.unwrap_or("tick"),
            po.phase.name(),
            po.height.map_or("null".into(), |h| format!("{h:.1}")),
            st.vel.length(),
            st.yaw.to_degrees(),
            st.pitch.to_degrees(),
            st.roll.to_degrees(),
            po.axes.throttle,
            po.axes.collective,
            po.axes.steer,
            po.axes.pitch,
            po.axes.roll,
            po.axes.yaw_rate,
            st.crew,
            po.aligned,
            po.gear_up,
            log.releases,
            po.waiting,
        ));
    }
    log.airborne = airborne;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Frostbite matrix with forward `f` and up `u` (right = up x forward in Frostbite's rows).
    fn mat(f: [f32; 3], u: [f32; 3], t: [f32; 3]) -> [f32; 16] {
        let r = [
            u[1] * f[2] - u[2] * f[1],
            u[2] * f[0] - u[0] * f[2],
            u[0] * f[1] - u[1] * f[0],
        ];
        [
            r[0], r[1], r[2], 0.0, u[0], u[1], u[2], 0.0, f[0], f[1], f[2], 0.0, t[0], t[1], t[2],
            1.0,
        ]
    }

    #[test]
    fn attitude_reads_heading_climb_and_bank() {
        // Facing Frostbite +Z (nemesis -Y), level.
        let (y, p, r) = attitude_nem(&mat([0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0; 3]));
        assert!((y + core::f32::consts::FRAC_PI_2).abs() < 1e-5, "yaw {y}");
        assert!(p.abs() < 1e-5 && r.abs() < 1e-5);
        // Nose up 0.3 rad.
        let (s, c) = 0.3f32.sin_cos();
        let (_, p, _) = attitude_nem(&mat([0.0, s, c], [0.0, c, -s], [0.0; 3]));
        assert!((p - 0.3).abs() < 1e-4, "pitch {p}");
        // Facing Frostbite +X (nemesis +X), right wing down 0.4 rad: up tips towards the right (nemesis -Y,
        // Frostbite +Z).
        let (s, c) = 0.4f32.sin_cos();
        let (y, _, r) = attitude_nem(&mat([1.0, 0.0, 0.0], [0.0, c, s], [0.0; 3]));
        assert!(y.abs() < 1e-5, "yaw {y}");
        assert!((r - 0.4).abs() < 1e-4, "roll {r}");
    }

    #[test]
    fn the_state_carries_position_seats_and_kind() {
        let m = mat([0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [10.0, 50.0, -20.0]);
        let st = craft_state(CraftKind::Heli, &m, Vec3::new(1.0, 2.0, 3.0), 0, 4, false);
        assert_eq!(st.pos, Vec3::new(10.0, 20.0, 50.0));
        assert_eq!((st.crew, st.seats), (1, 4));
        assert_eq!(
            craft_kind(LocomotionDomain::RotaryAir),
            Some(CraftKind::Heli)
        );
        assert_eq!(craft_kind(LocomotionDomain::Naval), Some(CraftKind::Boat));
        assert_eq!(craft_kind(LocomotionDomain::Tracked), None);
        assert!(is_landing_craft("Landing Craft") && !is_landing_craft("PBR"));
    }

    #[test]
    fn motion_smooths_and_resets_on_a_jump() {
        let mut m = Motion::default();
        m.sample([0.0, 0.0, 0.0], 0.0);
        let mut v = Vec3::ZERO;
        for k in 1..30 {
            v = m.sample([10.0 * k as f32 / 30.0, 0.0, 0.0], k as f32 / 30.0);
        }
        assert!((v.x - 10.0).abs() < 0.5, "{v:?}");
        let v = m.sample([500.0, 0.0, 0.0], 1.0);
        assert_eq!(v, Vec3::ZERO);
    }

    #[test]
    fn a_bot_asks_for_a_cradle_release_once_per_boarding() {
        let mut w = LcvpWatch::default();
        assert!(!w.should_request(7, 0x1000, true, 0.0));
        assert!(!w.should_request(7, 0x1000, false, 1.0));
        assert!(w.should_request(7, 0x1000, true, 0.5));
        assert!(!w.should_request(7, 0x1000, true, 0.5));
        w.left(7);
        assert!(w.should_request(7, 0x1000, true, 0.5));
    }

    #[test]
    fn air_lines_mark_takeoff_landing_and_releases() {
        let mut log = AirLog::default();
        let st = CraftState::at_rest(CraftKind::Heli, Vec3::ZERO, 0.0);
        let mut po = PilotOutput {
            height: Some(0.5),
            on_ground: true,
            ..PilotOutput::default()
        };
        assert_eq!(air_lines(&mut log, 0.0, 3, 0x10, &st, &po, 0, 2.0).len(), 1);
        assert!(air_lines(&mut log, 0.5, 3, 0x10, &st, &po, 0, 2.0).is_empty());
        po.on_ground = false;
        po.height = Some(30.0);
        let l = air_lines(&mut log, 1.0, 3, 0x10, &st, &po, 0, 2.0);
        assert!(l[0].contains(r#""event":"takeoff""#), "{l:?}");
        let l = air_lines(&mut log, 70.0, 3, 0x10, &st, &po, 0, 2.0);
        assert!(l[0].contains(r#""airborne_s":69.0"#), "{l:?}");
        po.release = true;
        let l = air_lines(&mut log, 70.1, 3, 0x10, &st, &po, 0, 2.0);
        assert!(l[0].contains(r#""event":"release""#) && l[0].contains(r#""releases":1"#));
        po.release = false;
        po.on_ground = true;
        po.height = Some(1.0);
        let l = air_lines(&mut log, 71.0, 3, 0x10, &st, &po, 0, 2.0);
        assert!(l[0].contains(r#""event":"landed""#));
    }
}
