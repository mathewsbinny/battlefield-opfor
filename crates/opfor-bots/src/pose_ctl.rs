//! A bot's stance through `EiaChangePose` (26), closed on the soldier's read pose (round BOT-44).
//!
//! Nemesis asks for a stance (crouch behind half cover, stand to peek and to run); the game has one pose button,
//! and whether it is held (crouched while down) or toggled (each press flips) is not established for BFBC2: BF1943's
//! console build toggles (operation-rising-sun N0 input run, 2026-10-30: one press crouches, the next stands), the
//! PC bindings map `ConceptChangePose` to Left Ctrl. Holding the level, as before this round, is right only under
//! hold semantics. So the button is driven from the pose the bots' senses already read (`soldier + 0x120` character
//! physics `+0x60`, `CharacterEntityPoseEnum`; round BOT-18):
//! - wanted == read: leave the button as it is (under hold semantics it is down exactly while crouched; under toggle
//!   semantics another press would flip the pose);
//! - wanted != read, button down for `SETTLE_S`: let go (no change under toggle; stands under hold);
//! - wanted != read, button up for `SETTLE_S`: press (an edge under either semantics).
//!
//! Either way the pose reaches the wanted one within about two settle times, and a pose the game refuses (no room to
//! stand) is retried every second settle time, not every frame. Without a pose reading (a seat, an unreadable
//! soldier) the wanted level is held, as before.

/// Seconds between button changes [E]: longer than the pose read-back lag, so a press is not undone before the read
/// pose shows it.
pub const SETTLE_S: f32 = 0.3;

/// One bot's pose button.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PoseCtl {
    /// The button level last written.
    pub pressed: bool,
    /// When it last changed (host seconds).
    pub since: f32,
    /// Presses so far (rising edges).
    pub presses: u32,
    /// Seconds the read pose differed from the wanted one.
    pub mismatch_s: f32,
    last_t: Option<f32>,
}

impl PoseCtl {
    /// The button level for this frame: `want_crouch` from the command, `pose` the read stance (0 stand, 1 crouch,
    /// 2 prone), `now` host seconds.
    pub fn step(&mut self, want_crouch: bool, pose: Option<u8>, now: f32) -> bool {
        let dt = self.last_t.map_or(0.0, |t| (now - t).clamp(0.0, 1.0));
        self.last_t = Some(now);
        let Some(pose) = pose else {
            self.set(want_crouch, now);
            return self.pressed;
        };
        let have_crouch = pose >= 1;
        if have_crouch == want_crouch {
            return self.pressed;
        }
        self.mismatch_s += dt;
        if now - self.since >= SETTLE_S {
            let level = !self.pressed;
            self.set(level, now);
        }
        self.pressed
    }

    fn set(&mut self, level: bool, now: f32) {
        if level != self.pressed {
            if level {
                self.presses += 1;
            }
            self.pressed = level;
            self.since = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A soldier whose pose follows the button: `toggle` flips on each press, else crouched while held. The game
    /// applies a change `lag` frames later.
    struct Soldier {
        toggle: bool,
        crouched: bool,
        prev: bool,
        pending: Vec<(u32, bool)>,
        lag: u32,
    }

    impl Soldier {
        fn frame(&mut self, f: u32, button: bool) -> u8 {
            let target = if self.toggle {
                if button && !self.prev {
                    Some(!self.pending.last().map_or(self.crouched, |p| p.1))
                } else {
                    None
                }
            } else if button != self.prev {
                Some(button)
            } else {
                None
            };
            self.prev = button;
            if let Some(t) = target {
                self.pending.push((f + self.lag, t));
            }
            while let Some(&(at, t)) = self.pending.first() {
                if at > f {
                    break;
                }
                self.crouched = t;
                self.pending.remove(0);
            }
            u8::from(self.crouched)
        }
    }

    fn run(toggle: bool, lag: u32) {
        let mut s = Soldier {
            toggle,
            crouched: false,
            prev: false,
            pending: Vec::new(),
            lag,
        };
        let mut c = PoseCtl::default();
        let mut pose = 0u8;
        // Want crouch for 3 s, stand for 3 s, crouch again, stand again, at 30 frames a second.
        let wants = [true, false, true, false];
        for (k, &want) in wants.iter().enumerate() {
            let mut reached = None;
            for i in 0..90u32 {
                let f = k as u32 * 90 + i;
                let b = c.step(want, Some(pose), f as f32 / 30.0);
                pose = s.frame(f, b);
                if (pose == 1) == want && reached.is_none() {
                    reached = Some(i);
                }
            }
            let at = reached
                .unwrap_or_else(|| panic!("toggle {toggle} lag {lag}: phase {k} never reached"));
            assert!(
                at <= 25,
                "toggle {toggle} lag {lag}: phase {k} took {at} frames"
            );
            assert_eq!((pose == 1), want, "toggle {toggle}: phase {k} did not hold");
        }
    }

    #[test]
    fn reaches_and_holds_the_wanted_pose_under_hold_and_toggle_semantics() {
        for toggle in [false, true] {
            for lag in [0, 3, 6] {
                run(toggle, lag);
            }
        }
    }

    #[test]
    fn without_a_reading_the_level_is_held() {
        let mut c = PoseCtl::default();
        assert!(c.step(true, None, 0.0));
        assert!(c.step(true, None, 0.1));
        assert!(!c.step(false, None, 0.2));
        assert_eq!(c.presses, 1);
    }

    #[test]
    fn a_refused_pose_is_retried_slowly() {
        // The game never stands the soldier up (no room): the button changes at most every settle time.
        let mut c = PoseCtl::default();
        let mut changes = 0;
        let mut prev = false;
        for f in 0..90u32 {
            let b = c.step(false, Some(1), f as f32 / 30.0);
            if b != prev {
                changes += 1;
                prev = b;
            }
        }
        assert!(changes <= 11, "{changes}");
        assert!(c.mismatch_s > 2.5);
    }
}
