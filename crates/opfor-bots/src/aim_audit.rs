//! Bots' aim and movement, audited live (rounds BOT-20 / BOT-22). Diagnosis only: nothing here feeds a bot.
//!
//! Measured from each step's commands and the positions the host reads (the truth a bot never sees):
//! - **reaction** (`react_ms`): from the step a bot's primary threat first became engageable (live sight at full
//!   awareness, BOT-17) to its first fire command in that engagement;
//! - **time to first hit** (`ttfh_s`): from that step to the first hit on that target that `shot_stats` credits to
//!   the bot (a health drop within 0.5 s of one of its shots);
//! - **aim error** (`err_deg_hist`, `first_err_deg`): the angle between the commanded aim and the line from the bot's
//!   eye to the target's body (by posture), on every step it fires, and at each engagement's first shot;
//! - **snaps**: steps on foot whose commanded aim turned faster than Nemesis's human cap allows (must stay 0);
//! - **movement**: strafing steps in fights, sprint and crouch steps, stance changes, and move-direction snaps (the
//!   move direction turned more than 90 degrees in one step while moving both steps).
//!
//! One cumulative `bot_aimstat` line every six combat-log periods (with `[dev] bot_combat_log`).

use std::collections::BTreeMap;
use std::sync::Mutex;

use nemesis_proto::Vec3;

/// Hits `shot_stats` credited since the adapter's last step: (shooter pid, target pid).
pub static PENDING_HITS: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());

/// Upper edges of the aim-error bins, degrees (the last is open).
pub const ERR_BINS_DEG: [f32; 6] = [1.0, 2.0, 4.0, 8.0, 16.0, f32::INFINITY];
/// An engagement whose target has not been engageable for this long ends (seconds).
pub const ENGAGEMENT_GAP_S: f32 = 5.0;
/// At most this many samples per distribution are kept.
pub const MAX_SAMPLES: usize = 8192;

/// One engagement of one bot.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Engagement {
    target: u32,
    start: f32,
    last_engageable: f32,
    fired: bool,
    hit: bool,
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct BotTrack {
    eng: Option<Engagement>,
    last_aim: Option<Vec3>,
    last_move: Option<Vec3>,
    last_crouch: Option<bool>,
}

/// What one bot did this step.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct StepView {
    pub bot: u32,
    /// Alive and on foot (seated bots aim with their seat; only on-foot steps are audited).
    pub on_foot: bool,
    pub aim: Vec3,
    pub move_dir: Vec3,
    pub moving: bool,
    pub fire: bool,
    pub crouch: bool,
    pub sprint: bool,
    /// The primary threat's pid and whether it is engageable now.
    pub threat: Option<(u32, bool)>,
    /// The bot's eye and the threat's true body, when both are known.
    pub eye: Option<Vec3>,
    pub body: Option<Vec3>,
}

/// The audit's state.
#[derive(Clone, Debug, Default)]
pub struct AimAudit {
    clock_s: f32,
    bots: BTreeMap<u32, BotTrack>,
    pub engagements: u32,
    pub engagements_hit: u32,
    react_ms: Vec<f32>,
    ttfh_s: Vec<f32>,
    first_err_deg: Vec<f32>,
    fire_err_deg: Vec<f32>,
    pub err_hist: [u32; 6],
    pub fire_steps: u32,
    pub aim_steps: u32,
    pub snaps: u32,
    pub max_turn_dps: f32,
    pub foot_steps: u32,
    pub moving_steps: u32,
    pub fight_steps: u32,
    pub strafe_steps: u32,
    pub sprint_steps: u32,
    pub crouch_steps: u32,
    pub stance_changes: u32,
    pub move_snaps: u32,
    last_line_s: f32,
}

fn push(v: &mut Vec<f32>, x: f32) {
    if v.len() < MAX_SAMPLES && x.is_finite() {
        v.push(x);
    }
}

/// The `q` quantile of `v` (nearest rank), `None` when empty.
#[must_use]
pub fn quantile(v: &[f32], q: f32) -> Option<f32> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(f32::total_cmp);
    let i = ((q.clamp(0.0, 1.0) * (s.len() - 1) as f32).round() as usize).min(s.len() - 1);
    Some(s[i])
}

fn angle_deg(a: Vec3, b: Vec3) -> Option<f32> {
    let (a, b) = (a.normalize_or_zero(), b.normalize_or_zero());
    if a.length_sq() < 1e-9 || b.length_sq() < 1e-9 {
        return None;
    }
    Some(a.dot(b).clamp(-1.0, 1.0).acos().to_degrees())
}

fn q_json(v: &[f32], qs: &[f32], digits: usize) -> String {
    let parts: Vec<String> = qs
        .iter()
        .map(|&q| quantile(v, q).map_or_else(|| "null".to_string(), |x| format!("{x:.digits$}")))
        .collect();
    format!("[{}]", parts.join(","))
}

impl AimAudit {
    /// Advances the clock by one step.
    pub fn tick(&mut self, dt_s: f32) {
        if dt_s.is_finite() && dt_s > 0.0 {
            self.clock_s += dt_s;
        }
    }

    /// One bot's step. `dt_s` is the step's length; `turn_cap_rad_s` Nemesis's human turn-rate cap.
    pub fn observe(&mut self, v: &StepView, dt_s: f32, turn_cap_rad_s: f32) {
        if !v.on_foot {
            self.bots.remove(&v.bot);
            return;
        }
        let now = self.clock_s;
        let tr = self.bots.entry(v.bot).or_default();
        self.foot_steps += 1;
        // Engagements: a new engageable target starts one; a target unseen for too long ends it.
        match v.threat {
            Some((target, true)) => {
                let fresh = tr.eng.is_none_or(|e| {
                    e.target != target || now - e.last_engageable > ENGAGEMENT_GAP_S
                });
                if fresh {
                    tr.eng = Some(Engagement {
                        target,
                        start: now,
                        last_engageable: now,
                        fired: false,
                        hit: false,
                    });
                    self.engagements += 1;
                } else if let Some(e) = tr.eng.as_mut() {
                    e.last_engageable = now;
                }
                self.fight_steps += 1;
                // strafing: moving across the aim
                let fwd = Vec3::new(v.aim.x, v.aim.y, 0.0).normalize_or_zero();
                let right = Vec3::new(fwd.y, -fwd.x, 0.0);
                let m = Vec3::new(v.move_dir.x, v.move_dir.y, 0.0).normalize_or_zero();
                if v.moving && m.dot(right).abs() >= 0.5 {
                    self.strafe_steps += 1;
                }
            }
            _ => {
                if tr
                    .eng
                    .is_some_and(|e| now - e.last_engageable > ENGAGEMENT_GAP_S)
                {
                    tr.eng = None;
                }
            }
        }
        // Aim error while firing, and the engagement's first shot.
        let err = match (v.eye, v.body) {
            (Some(eye), Some(body)) => angle_deg(v.aim, body - eye),
            _ => None,
        };
        if v.fire {
            self.fire_steps += 1;
            if let Some(e) = err {
                let bin = ERR_BINS_DEG
                    .iter()
                    .position(|&hi| e < hi)
                    .unwrap_or(ERR_BINS_DEG.len() - 1);
                self.err_hist[bin] += 1;
                push(&mut self.fire_err_deg, e);
            }
            if let Some(eng) = tr.eng.as_mut()
                && !eng.fired
                && v.threat.is_some_and(|t| t.0 == eng.target)
            {
                eng.fired = true;
                push(&mut self.react_ms, (now - eng.start) * 1000.0);
                if let Some(e) = err {
                    push(&mut self.first_err_deg, e);
                }
            }
        }
        // Turn rate of the aim.
        if let Some(prev) = tr.last_aim
            && let Some(d) = angle_deg(prev, v.aim)
            && dt_s > 0.0
        {
            self.aim_steps += 1;
            let rate = d / dt_s;
            self.max_turn_dps = self.max_turn_dps.max(rate);
            // yaw and pitch are capped separately: the combined step may reach sqrt(2) x the cap
            if rate.to_radians() > turn_cap_rad_s * 2.0f32.sqrt() * 1.05 {
                self.snaps += 1;
            }
        }
        tr.last_aim = (v.aim.length_sq() > 1e-9).then_some(v.aim);
        // Movement.
        if v.moving {
            self.moving_steps += 1;
            if let Some(prev) = tr.last_move
                && let Some(d) = angle_deg(prev, v.move_dir)
                && d > 90.0
            {
                self.move_snaps += 1;
            }
            tr.last_move = Some(v.move_dir);
        } else {
            tr.last_move = None;
        }
        if v.sprint {
            self.sprint_steps += 1;
        }
        if v.crouch {
            self.crouch_steps += 1;
        }
        if tr.last_crouch.is_some_and(|c| c != v.crouch) {
            self.stance_changes += 1;
        }
        tr.last_crouch = Some(v.crouch);
    }

    /// `shot_stats` credited a hit by `shooter` on `target` (since the last step).
    pub fn note_hit(&mut self, shooter: u32, target: u32) {
        let now = self.clock_s;
        if let Some(eng) = self.bots.get_mut(&shooter).and_then(|t| t.eng.as_mut())
            && eng.target == target
            && !eng.hit
        {
            eng.hit = true;
            self.engagements_hit += 1;
            push(&mut self.ttfh_s, now - eng.start);
        }
    }

    /// Whether a line is due (every `period_s`); marks it written.
    pub fn line_due(&mut self, period_s: f32) -> bool {
        if period_s > 0.0 && self.clock_s - self.last_line_s >= period_s {
            self.last_line_s = self.clock_s;
            return true;
        }
        false
    }

    /// The cumulative `bot_aimstat` line.
    #[must_use]
    pub fn line(&self) -> String {
        let hist: Vec<String> = self.err_hist.iter().map(u32::to_string).collect();
        format!(
            "{{\"ev\":\"bot_aimstat\",\"t\":{:.1},\"eng\":{},\"eng_hit\":{},\"react_ms\":{},\"ttfh_s\":{},\"first_err_deg\":{},\"err_deg_q\":{},\"err_deg_hist\":[{}],\"fire_steps\":{},\"aim_steps\":{},\"snaps\":{},\"max_turn_dps\":{:.0},\"foot_steps\":{},\"moving_steps\":{},\"fight_steps\":{},\"strafe_steps\":{},\"sprint_steps\":{},\"crouch_steps\":{},\"stance_changes\":{},\"move_snaps\":{}}}",
            self.clock_s,
            self.engagements,
            self.engagements_hit,
            q_json(&self.react_ms, &[0.1, 0.5, 0.9], 0),
            q_json(&self.ttfh_s, &[0.1, 0.5, 0.9], 2),
            q_json(&self.first_err_deg, &[0.5, 0.9], 2),
            q_json(&self.fire_err_deg, &[0.1, 0.5, 0.9], 2),
            hist.join(","),
            self.fire_steps,
            self.aim_steps,
            self.snaps,
            self.max_turn_dps,
            self.foot_steps,
            self.moving_steps,
            self.fight_steps,
            self.strafe_steps,
            self.sprint_steps,
            self.crouch_steps,
            self.stance_changes,
            self.move_snaps
        )
    }

    /// The reaction samples (milliseconds).
    #[cfg(test)]
    #[must_use]
    pub fn reactions_ms(&self) -> &[f32] {
        &self.react_ms
    }

    /// The time-to-first-hit samples (seconds).
    #[cfg(test)]
    #[must_use]
    pub fn ttfh_s(&self) -> &[f32] {
        &self.ttfh_s
    }
}

/// Takes the hits `shot_stats` queued.
#[must_use]
pub fn take_pending_hits() -> Vec<(u32, u32)> {
    PENDING_HITS
        .try_lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default()
}

/// Queues a hit for the adapter's next step (at most 4096 waiting).
pub fn queue_hit(shooter: u32, target: u32) {
    if let Ok(mut v) = PENDING_HITS.try_lock()
        && v.len() < 4096
    {
        v.push((shooter, target));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    fn step(bot: u32, aim: Vec3, fire: bool, threat: Option<(u32, bool)>) -> StepView {
        StepView {
            bot,
            on_foot: true,
            aim,
            move_dir: Vec3::ZERO,
            moving: false,
            fire,
            crouch: false,
            sprint: false,
            threat,
            eye: Some(Vec3::new(0.0, 0.0, 1.6)),
            body: Some(Vec3::new(20.0, 0.0, 1.2)),
        }
    }

    #[test]
    fn reaction_first_error_and_time_to_first_hit() {
        let mut a = AimAudit::default();
        let aim = Vec3::new(20.0, 0.8, -0.4);
        for i in 0..30 {
            a.tick(DT);
            a.observe(&step(1, aim, i == 9, Some((7, true))), DT, 6.5);
            if i == 20 {
                a.note_hit(1, 7);
                a.note_hit(1, 7); // only the first counts
                a.note_hit(1, 8); // not its target
            }
        }
        assert_eq!(a.engagements, 1);
        assert_eq!(a.engagements_hit, 1);
        let r = a.reactions_ms()[0];
        assert!((r - 300.0).abs() < 1.0, "{r}");
        let h = a.ttfh_s()[0];
        assert!((h - 20.0 * DT).abs() < 1e-3, "{h}");
        // 0.8 m off at 20 m = 2.3 degrees
        assert_eq!(a.err_hist.iter().sum::<u32>(), 1);
        assert_eq!(a.err_hist[2], 1, "{:?}", a.err_hist);
        let line = a.line();
        assert!(line.starts_with("{\"ev\":\"bot_aimstat\""), "{line}");
        assert!(line.contains("\"eng\":1,\"eng_hit\":1"), "{line}");
        assert!(line.contains("\"snaps\":0"), "{line}");
    }

    #[test]
    fn a_new_target_or_a_long_gap_starts_a_new_engagement() {
        let mut a = AimAudit::default();
        let aim = Vec3::new(1.0, 0.0, 0.0);
        a.tick(DT);
        a.observe(&step(1, aim, false, Some((7, true))), DT, 6.5);
        a.tick(DT);
        a.observe(&step(1, aim, false, Some((8, true))), DT, 6.5);
        for _ in 0..200 {
            a.tick(DT);
            a.observe(&step(1, aim, false, None), DT, 6.5);
        }
        a.tick(DT);
        a.observe(&step(1, aim, false, Some((8, true))), DT, 6.5);
        assert_eq!(a.engagements, 3);
    }

    #[test]
    fn snaps_strafes_stances_and_move_snaps_are_counted() {
        let mut a = AimAudit::default();
        a.tick(DT);
        a.observe(
            &step(1, Vec3::new(1.0, 0.0, 0.0), false, Some((7, true))),
            DT,
            6.5,
        );
        // 90 degrees in one step: far past 6.5 rad/s
        a.tick(DT);
        a.observe(
            &step(1, Vec3::new(0.0, 1.0, 0.0), false, Some((7, true))),
            DT,
            6.5,
        );
        assert_eq!(a.snaps, 1);
        let mut s = step(1, Vec3::new(0.0, 1.0, 0.0), false, Some((7, true)));
        s.moving = true;
        s.move_dir = Vec3::new(1.0, 0.0, 0.0);
        s.crouch = true;
        a.tick(DT);
        a.observe(&s, DT, 6.5);
        assert_eq!(a.strafe_steps, 1);
        assert_eq!(a.stance_changes, 1);
        s.move_dir = Vec3::new(-1.0, 0.0, 0.0);
        a.tick(DT);
        a.observe(&s, DT, 6.5);
        assert_eq!(a.move_snaps, 1);
        // seated: forgotten, not counted
        s.on_foot = false;
        let before = a.foot_steps;
        a.observe(&s, DT, 6.5);
        assert_eq!(a.foot_steps, before);
    }

    #[test]
    fn quantiles_and_the_line_cadence() {
        assert_eq!(quantile(&[], 0.5), None);
        assert_eq!(quantile(&[3.0, 1.0, 2.0], 0.5), Some(2.0));
        assert_eq!(quantile(&[3.0, 1.0, 2.0], 1.0), Some(3.0));
        let mut a = AimAudit::default();
        assert!(!a.line_due(60.0));
        for _ in 0..1801 {
            a.tick(DT);
        }
        assert!(a.line_due(60.0));
        assert!(!a.line_due(60.0));
        assert!(a.line().contains("\"react_ms\":[null,null,null]"));
    }
}
