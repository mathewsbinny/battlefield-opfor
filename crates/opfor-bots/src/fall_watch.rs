//! A falling bot opens its parachute (round BOT-38).
//!
//! On MP_012GR Rush the attackers' spawn point puts a soldier about 105 m above the ground. A human opens the
//! parachute (`EiaToggleParachute`) on the way down; the bots planned from where they hung in the air (off the
//! navigation mesh, so no plan), never pressed it, and fell to their death: 20 of the first minute's 20 deaths, each
//! scored as a suicide. The watch measures a bot's sink rate from its positions and asks for the parachute once the
//! bot has been falling faster than [`FALL_SPEED_MS`] for [`FALL_FOR_S`]; it lets go when the bot stops sinking.

/// Sink rate, m/s, that counts as falling (a jump peaks at about 5 m/s; a 2 m drop lands at about 6 m/s).
pub const FALL_SPEED_MS: f32 = 9.0;
/// Seconds of falling before the parachute is asked for.
pub const FALL_FOR_S: f32 = 0.3;

/// One bot's fall state.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FallWatch {
    last: Option<(f32, f32)>,
    falling_since: Option<f32>,
}

impl FallWatch {
    /// One sample: time `t` (s) and height `y` (m). Returns whether the bot should hold its parachute key.
    pub fn step(&mut self, t: f32, y: f32) -> bool {
        let sink = match self.last {
            Some((t0, y0)) if t > t0 + 1e-3 => (y0 - y) / (t - t0),
            Some(_) => return self.falling_since.is_some_and(|s| t - s >= FALL_FOR_S),
            None => 0.0,
        };
        self.last = Some((t, y));
        if sink >= FALL_SPEED_MS {
            let since = *self.falling_since.get_or_insert(t);
            t - since >= FALL_FOR_S
        } else {
            self.falling_since = None;
            false
        }
    }

    /// The bot died or left the game: start over.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_fall_asks_for_the_parachute_and_landing_lets_go() {
        let mut w = FallWatch::default();
        // spawned 105 m up: free fall from rest
        let mut asked_at = None;
        let mut y = 150.0f32;
        let mut v = 0.0f32;
        let dt = 1.0 / 30.0;
        for i in 0..120 {
            let t = i as f32 * dt;
            if w.step(t, y) && asked_at.is_none() {
                asked_at = Some(t);
            }
            v += 9.81 * dt;
            y -= v * dt;
        }
        let Some(t) = asked_at else {
            panic!("never asked")
        };
        // 9 m/s after about 0.92 s of free fall, held 0.3 s
        assert!((1.1..1.4).contains(&t), "asked at {t}");
        // chute open: sinking slowly, then standing
        assert!(w.step(5.0, 40.0));
        assert!(!w.step(5.5, 39.0), "a 2 m/s descent is not a fall");
        assert!(!w.step(6.0, 39.0));
    }

    #[test]
    fn jumps_and_short_drops_do_not() {
        let mut w = FallWatch::default();
        let ys = [10.0, 10.5, 11.0, 10.6, 10.0, 9.0, 8.0, 8.0, 8.0];
        for (i, y) in ys.into_iter().enumerate() {
            assert!(!w.step(i as f32 * 0.1, y), "sample {i}");
        }
    }
}
