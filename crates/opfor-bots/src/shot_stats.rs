//! Bots' hit rate per range band (round BOT-40, `[dev] bot_combat_log`): the baseline BOT-20's human-like aim is
//! measured against. Diagnosis only: nothing here feeds a bot's decisions.
//!
//! - **Shots.** A bot's rounds fired are the drops of the game's magazine in the slot it holds
//!   (`crate::weapon_state`), credited to the enemy Nemesis has it aim at and the distance to that enemy then.
//! - **Hits.** A player's health drop (soldier `+ 0x2C` component, its vtable `+ 0x08`; what the capture-area count
//!   0x724060 compares with 0) within [`HIT_WINDOW_S`] after a bot fired at that player is one hit, credited to the
//!   newest such shot (several bullets landing in one frame count once, so the rate is a lower bound).

use std::collections::{BTreeMap, VecDeque};

/// Range bands in metres: `[lo, hi)`.
pub const BANDS: [(f32, f32); 5] = [
    (0.0, 10.0),
    (10.0, 25.0),
    (25.0, 50.0),
    (50.0, 80.0),
    (80.0, f32::INFINITY),
];
/// A health drop this long after a shot is that shot's hit.
pub const HIT_WINDOW_S: f32 = 0.5;
/// The smallest health drop that is a hit.
pub const MIN_DROP: f32 = 0.5;

#[must_use]
pub fn band_of(dist_m: f32) -> usize {
    BANDS
        .iter()
        .position(|&(lo, hi)| dist_m >= lo && dist_m < hi)
        .unwrap_or(BANDS.len() - 1)
}

#[derive(Copy, Clone, Debug)]
struct Shot {
    t: f32,
    shooter: u32,
    target: u32,
    band: usize,
}

/// The tally.
#[derive(Debug, Default)]
pub struct ShotStats {
    pub shots: [u32; 5],
    pub hits: [u32; 5],
    recent: VecDeque<Shot>,
    health: BTreeMap<u32, f32>,
    /// Each bot's last magazine reading: (slot, rounds).
    mags: BTreeMap<u32, (u32, u32)>,
}

impl ShotStats {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A bot's magazine now (`slot`, `in_mag`) and the enemy it aims at with the distance: the rounds gone since the
    /// last reading of the same slot are shots at that enemy. A reload (more rounds) or another slot only re-bases.
    pub fn observe_magazine(
        &mut self,
        t: f32,
        shooter: u32,
        slot: u32,
        in_mag: u32,
        target: Option<(u32, f32)>,
    ) {
        let prev = self.mags.insert(shooter, (slot, in_mag));
        let Some((pslot, pmag)) = prev else { return };
        if pslot != slot || in_mag >= pmag {
            return;
        }
        let fired = pmag - in_mag;
        // more than a burst between two frames is not fire (a weapon change the slot index missed)
        if fired > 8 {
            return;
        }
        if let Some((target, dist)) = target {
            let band = band_of(dist);
            self.shots[band] += fired;
            for _ in 0..fired {
                self.recent.push_back(Shot {
                    t,
                    shooter,
                    target,
                    band,
                });
            }
        }
        while self.recent.front().is_some_and(|s| t - s.t > HIT_WINDOW_S) {
            self.recent.pop_front();
        }
    }

    /// A bot died or left: forget its magazine.
    pub fn forget(&mut self, shooter: u32) {
        self.mags.remove(&shooter);
    }

    /// A player's health now (`None`: no soldier, which after a living one is a drop to 0: the killing hit). A drop
    /// within [`HIT_WINDOW_S`] of a shot at it is a hit; returns (shooter, target) of the hit (round BOT-20: the
    /// aim audit's time to first hit).
    pub fn observe_health(&mut self, t: f32, pid: u32, health: Option<f32>) -> Option<(u32, u32)> {
        let prev = match health.filter(|h| h.is_finite()) {
            Some(h) => self.health.insert(pid, h).map(|p| (p, h)),
            None => self.health.remove(&pid).map(|p| (p, 0.0)),
        };
        let (p, h) = prev?;
        if p - h < MIN_DROP {
            return None;
        }
        if let Some(i) = self
            .recent
            .iter()
            .rposition(|s| s.target == pid && t - s.t <= HIT_WINDOW_S && t >= s.t)
            && let Some(s) = self.recent.remove(i)
        {
            self.hits[s.band] += 1;
            return Some((s.shooter, s.target));
        }
        None
    }

    /// The tally as one JSON line.
    #[must_use]
    pub fn line(&self, t: f32) -> String {
        let bands: Vec<String> = BANDS
            .iter()
            .enumerate()
            .map(|(i, &(lo, hi))| {
                let rate = if self.shots[i] > 0 {
                    self.hits[i] as f32 / self.shots[i] as f32
                } else {
                    0.0
                };
                let hi = if hi.is_finite() {
                    format!("{hi:.0}")
                } else {
                    "inf".to_string()
                };
                format!(
                    r#"{{"m":"{lo:.0}-{hi}","shots":{},"hits":{},"rate":{rate:.3}}}"#,
                    self.shots[i], self.hits[i]
                )
            })
            .collect();
        format!(
            r#"{{"ev":"bot_aim","t":{t:.1},"bands":[{}]}}"#,
            bands.join(",")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_cover_every_distance() {
        assert_eq!(band_of(0.0), 0);
        assert_eq!(band_of(14.0), 1);
        assert_eq!(band_of(49.9), 2);
        assert_eq!(band_of(60.0), 3);
        assert_eq!(band_of(400.0), 4);
    }

    #[test]
    fn magazine_drops_are_shots_and_health_drops_after_them_are_hits() {
        let mut s = ShotStats::new();
        assert_eq!(s.observe_health(0.0, 7, Some(100.0)), None);
        s.observe_magazine(0.0, 1, 0, 30, Some((7, 30.0)));
        s.observe_magazine(0.1, 1, 0, 28, Some((7, 30.0)));
        assert_eq!(s.shots[2], 2);
        // round BOT-20: the hit names its shooter and target (the aim audit's time to first hit)
        assert_eq!(s.observe_health(0.2, 7, Some(80.0)), Some((1, 7)));
        assert_eq!(s.hits[2], 1);
        // a drop long after any shot is not this bot's hit
        assert_eq!(s.observe_health(2.0, 7, Some(60.0)), None);
        assert_eq!(s.hits[2], 1);
        // a reload and a slot change re-base, they are not shots
        s.observe_magazine(3.0, 1, 0, 30, Some((7, 30.0)));
        s.observe_magazine(3.1, 1, 1, 12, Some((7, 30.0)));
        assert_eq!(s.shots[2], 2);
        assert!(
            s.line(4.0)
                .contains(r#""m":"25-50","shots":2,"hits":1,"rate":0.500"#)
        );
    }

    #[test]
    fn shots_without_a_target_are_not_counted() {
        let mut s = ShotStats::new();
        s.observe_magazine(0.0, 1, 0, 30, None);
        s.observe_magazine(0.1, 1, 0, 29, None);
        assert_eq!(s.shots.iter().sum::<u32>(), 0);
    }
}
