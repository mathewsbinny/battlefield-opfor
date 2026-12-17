//! Bots' awareness, audited live (rounds BOT-17 / BOT-18, nemesis ROADMAP 11.3 / 11.4).
//!
//! Two things a live run must show, counted from the host log:
//! - **no blind fire**: every tick a bot's command fires its primary weapon, the contact it fights (its target
//!   choice, else its primary threat; round BOT-BLINDFIRE) is in live sight at full awareness
//!   (`ContactRecord::engageable`). Counted per bot (`fire_ticks`, `blind_fire`) on its `bot_combat`
//!   line; `blind_fire` must stay 0;
//! - **gradual sight**: each time a bot gains sight of an enemy (a contact turns visible), one `bot_aware` line with
//!   the distance, the target's concealment, stance, whether it is a human, and how long the meter took from its
//!   first fill (`fill_s`; `null` when it was re-acquired within the loss time, or filled within one step). Only with
//!   `[dev] bot_combat_log`, at most [`MAX_AWARE_LINES`] lines per session.

use std::collections::{BTreeMap, BTreeSet};

use nemesis_ai::{BeliefState, ContactRecord, ContactSource};
use nemesis_proto::{EntityId, EntityStateFlags};

/// At most this many `bot_aware` lines per session.
pub const MAX_AWARE_LINES: u32 = 6000;

/// One bot's fire counters since the session began.
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub struct FireGate {
    /// Steps whose command fired the primary weapon.
    pub fire_ticks: u32,
    /// Of those, steps whose primary threat was not engageable (must stay 0).
    pub blind_fire: u32,
}

/// One new sighting.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Sighting {
    pub observer: u32,
    pub target: u32,
    pub dist_m: f32,
    pub conc: f32,
    pub stance: &'static str,
    pub target_seated: bool,
    pub target_human: bool,
    pub fill_s: Option<f32>,
}

impl Sighting {
    /// The `bot_aware` line.
    pub fn line(&self, now_s: f32) -> String {
        format!(
            "{{\"ev\":\"bot_aware\",\"t\":{now_s:.1},\"pid\":{},\"target\":{},\"human\":{},\"dist_m\":{:.1},\"conc\":{:.2},\"stance\":\"{}\",\"seated\":{},\"fill_s\":{}}}",
            self.observer,
            self.target,
            self.target_human,
            self.dist_m,
            self.conc,
            self.stance,
            self.target_seated,
            self.fill_s.map_or_else(|| "null".to_string(), |f| format!("{f:.2}"))
        )
    }
}

/// The stance name of a target's flags.
pub fn stance_name(flags: EntityStateFlags) -> &'static str {
    if flags.contains(EntityStateFlags::PRONE) {
        "prone"
    } else if flags.contains(EntityStateFlags::CROUCHED) {
        "crouch"
    } else {
        "stand"
    }
}

/// The audit's state across steps.
#[derive(Clone, Default, Debug)]
pub struct AwarenessAudit {
    clock_s: f32,
    fire: BTreeMap<u32, FireGate>,
    /// (observer, target) -> clock when its meter first rose above zero.
    meter_since: BTreeMap<(u32, u32), f32>,
    /// Pairs whose contact was visible at the last step.
    visible: BTreeSet<(u32, u32)>,
    /// Pairs seen since their meter last rose from zero: a sighting of one of these is a re-acquisition of a contact
    /// still detected (the meter drains over `lose_s` after sight is lost), not a fill (FIX-T6-BOTS).
    seen_in_episode: BTreeSet<(u32, u32)>,
    lines: u32,
}

/// One target as the audit sees it.
#[derive(Copy, Clone, Debug)]
pub struct AuditTarget {
    pub id: EntityId,
    pub flags: EntityStateFlags,
    pub human: bool,
}

impl AwarenessAudit {
    /// Advances the clock by one step.
    pub fn tick(&mut self, dt_s: f32) {
        if dt_s.is_finite() && dt_s > 0.0 {
            self.clock_s += dt_s;
        }
    }

    /// Counts one bot's command this step: `fired` its primary; the gate holds when `target`, the contact it fights
    /// (its target choice, else its primary threat; round BOT-BLINDFIRE), is engageable.
    pub fn count_fire(&mut self, observer: u32, target: Option<&ContactRecord>, fired: bool) {
        if !fired {
            return;
        }
        let g = self.fire.entry(observer).or_default();
        g.fire_ticks = g.fire_ticks.saturating_add(1);
        if !target.is_some_and(|c| c.engageable()) {
            g.blind_fire = g.blind_fire.saturating_add(1);
        }
    }

    /// One bot's fire counters.
    pub fn fire_gate(&self, observer: u32) -> FireGate {
        self.fire.get(&observer).copied().unwrap_or_default()
    }

    /// Every bot's fire counters summed.
    pub fn totals(&self) -> FireGate {
        self.fire.values().fold(FireGate::default(), |a, g| FireGate {
            fire_ticks: a.fire_ticks.saturating_add(g.fire_ticks),
            blind_fire: a.blind_fire.saturating_add(g.blind_fire),
        })
    }

    /// One bot's sightings this step, against `targets` (its enemies); `dist` gives the distance to a target.
    pub fn sightings(
        &mut self,
        observer: u32,
        belief: &BeliefState,
        targets: &[AuditTarget],
        dist: impl Fn(EntityId) -> f32,
    ) -> Vec<Sighting> {
        let mut out = Vec::new();
        for t in targets {
            let key = (observer, t.id.index());
            let meter = belief.detection(t.id).map_or(0.0, |d| d.meter);
            let visible = belief
                .contacts()
                .any(|c| c.entity_id == t.id && c.currently_visible && c.source == ContactSource::Visual);
            if let Some(fill_s) = self.step_pair(key, meter, visible) {
                out.push(Sighting {
                    observer,
                    target: t.id.index(),
                    dist_m: dist(t.id),
                    conc: belief.concealment_of(t.id),
                    stance: stance_name(t.flags),
                    target_seated: t.flags.contains(EntityStateFlags::IN_VEHICLE),
                    target_human: t.human,
                    fill_s,
                });
            }
        }
        out
    }

    /// One (observer, target) pair this step: its detection meter and whether its contact is visible. `Some(fill_s)`
    /// when the contact turned visible this step; `fill_s` is the time since the meter first rose for a fresh fill,
    /// `None` for a fill that began this step and for a re-acquisition of a contact still detected. Before
    /// (FIX-T6-BOTS) a re-acquisition logged the age of the contact episode as its fill time: 93% of the near
    /// sightings on LIVE-TRAIN-6 MP_012GR, which made open targets look spotted later than concealed ones (open
    /// targets stay in longer fights).
    pub fn step_pair(&mut self, key: (u32, u32), meter: f32, visible: bool) -> Option<Option<f32>> {
        if meter > 0.0 {
            self.meter_since.entry(key).or_insert(self.clock_s);
        }
        let was = self.visible.contains(&key);
        let mut sighting = None;
        if visible && !was {
            let fresh = !self.seen_in_episode.contains(&key);
            let fill_s = self
                .meter_since
                .get(&key)
                .copied()
                .filter(|s| fresh && *s < self.clock_s)
                .map(|s| self.clock_s - s);
            sighting = Some(fill_s);
            self.visible.insert(key);
        } else if !visible && was {
            self.visible.remove(&key);
        }
        if visible {
            self.seen_in_episode.insert(key);
        }
        if meter <= 0.0 && !visible {
            self.meter_since.remove(&key);
            self.seen_in_episode.remove(&key);
        }
        sighting
    }

    /// Whether another `bot_aware` line may be written (counts it).
    pub fn take_line(&mut self) -> bool {
        if self.lines >= MAX_AWARE_LINES {
            return false;
        }
        self.lines += 1;
        true
    }

    /// The clock, seconds since the first step.
    pub fn clock_s(&self) -> f32 {
        self.clock_s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sighting_line_has_every_field() {
        let s = Sighting {
            observer: 3,
            target: 7,
            dist_m: 31.04,
            conc: 0.456,
            stance: "prone",
            target_seated: false,
            target_human: true,
            fill_s: Some(0.734),
        };
        assert_eq!(
            s.line(12.34),
            "{\"ev\":\"bot_aware\",\"t\":12.3,\"pid\":3,\"target\":7,\"human\":true,\"dist_m\":31.0,\"conc\":0.46,\"stance\":\"prone\",\"seated\":false,\"fill_s\":0.73}"
        );
        let r = Sighting { fill_s: None, ..s };
        assert!(r.line(1.0).ends_with("\"fill_s\":null}"));
    }

    #[test]
    fn no_fire_counts_nothing_and_fire_without_a_threat_is_blind() {
        let mut a = AwarenessAudit::default();
        a.count_fire(1, None, false);
        assert_eq!(a.fire_gate(1), FireGate::default());
        a.count_fire(1, None, true);
        assert_eq!(
            a.fire_gate(1),
            FireGate {
                fire_ticks: 1,
                blind_fire: 1
            }
        );
        assert_eq!(a.totals().blind_fire, 1);
    }

    /// Round BOT-BLINDFIRE: fire is judged on the contact the bot fights; only one in live sight at full awareness
    /// passes (a called-out, remembered or only noticed contact is blind fire).
    #[test]
    fn fire_is_judged_on_the_contact_fought() {
        let rec = |source: ContactSource, visible: bool, confidence: f32| ContactRecord {
            entity_id: EntityId::new(3, 0),
            faction: None,
            last_known_pos: nemesis_proto::Vec3::new(10.0, 0.0, 0.0),
            last_known_vel: nemesis_proto::Vec3::ZERO,
            last_sensed_tick: nemesis_proto::Tick(5),
            confidence,
            currently_visible: visible,
            source,
            threat_score: 0.5,
        };
        let mut a = AwarenessAudit::default();
        a.count_fire(1, Some(&rec(ContactSource::Visual, true, 1.0)), true);
        assert_eq!(
            a.fire_gate(1),
            FireGate {
                fire_ticks: 1,
                blind_fire: 0
            }
        );
        a.count_fire(1, Some(&rec(ContactSource::Report, false, 0.6)), true);
        a.count_fire(1, Some(&rec(ContactSource::Visual, false, 1.0)), true);
        a.count_fire(1, Some(&rec(ContactSource::Visual, true, 0.5)), true);
        assert_eq!(
            a.fire_gate(1),
            FireGate {
                fire_ticks: 4,
                blind_fire: 3
            }
        );
    }

    #[test]
    fn stance_names() {
        assert_eq!(stance_name(EntityStateFlags::ALIVE), "stand");
        assert_eq!(
            stance_name(EntityStateFlags(
                EntityStateFlags::ALIVE.0 | EntityStateFlags::CROUCHED.0
            )),
            "crouch"
        );
        assert_eq!(
            stance_name(EntityStateFlags(EntityStateFlags::ALIVE.0 | EntityStateFlags::PRONE.0)),
            "prone"
        );
    }

    /// FIX-T6-BOTS: a contact re-acquired while its meter is still up has no fill time; after the meter drained to
    /// zero the next sighting is a fresh fill again.
    #[test]
    fn a_reacquisition_has_no_fill_time_and_a_new_fill_has_its_own() {
        let mut a = AwarenessAudit::default();
        let k = (3, 7);
        let step = |a: &mut AwarenessAudit, meter: f32, visible: bool| {
            a.tick(0.1);
            a.step_pair(k, meter, visible)
        };
        assert_eq!(step(&mut a, 0.3, false), None);
        assert_eq!(step(&mut a, 0.7, false), None);
        let first = step(&mut a, 1.0, true).expect("seen");
        assert!(first.is_some_and(|f| (f - 0.2).abs() < 1e-4), "{first:?}");
        // Sight lost for 3 s with the meter still up, then back: a re-acquisition.
        for _ in 0..30 {
            assert_eq!(step(&mut a, 0.5, false), None);
        }
        assert_eq!(
            step(&mut a, 1.0, true),
            Some(None),
            "a re-acquisition logged a fill time"
        );
        // Lost until the meter drains, then a new fill of 0.3 s.
        assert_eq!(step(&mut a, 0.2, false), None);
        assert_eq!(step(&mut a, 0.0, false), None);
        assert_eq!(step(&mut a, 0.4, false), None);
        assert_eq!(step(&mut a, 0.8, false), None);
        assert_eq!(step(&mut a, 0.9, false), None);
        let again = step(&mut a, 1.0, true).expect("seen");
        assert!(again.is_some_and(|f| (f - 0.3).abs() < 1e-4), "{again:?}");
    }

    #[test]
    fn the_line_cap_holds() {
        let mut a = AwarenessAudit::default();
        for _ in 0..MAX_AWARE_LINES {
            assert!(a.take_line());
        }
        assert!(!a.take_line());
    }
}
