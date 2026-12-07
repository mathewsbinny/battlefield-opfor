//! HOST-14: the fire gate across a seat change (BFBC2, all eras).
//!
//! Live (FIX05-HOST02-LIVE, MP_005, also on a build without HOST-02): after leaving a tank the soldier kept firing
//! until the next mouse click. The device side holds nothing: the mouse is the game's own DirectInput device
//! (0x7D6A70, read fresh every frame at 0x7BAE20) and the host never touches it; the client input frame (0x81AC70)
//! rebuilds every action of the controlled seat's input object every frame (0x62EEE0), so `EiaFire` (analog level
//! at state +0x28) is 1 only while the button reads down. What survives the change is the edge the soldier's weapon
//! sees: the server keeps the player's current and previous input states (+0x1A0 / +0x1A4, swapped at 0x6234B0;
//! just pressed / just released / held at 0x61C400 / 0x61C440 / 0x61C3F0), and the soldier comes back into play
//! with the vehicle seat's fire still in the state while its weapon is not yet updating, so the release is never
//! seen as a release by the weapon that started firing.
//!
//! The gate gives the new seat a clean trigger: from the frame the player's controlled entity changes (or the frame
//! `EiaChangeVehicle` is pressed) fire and alt fire are held off in the client's input state, after the game built
//! it (the input-frame filter 0x7ED7A0, hooked at 0x81ADA8 by `eras::bf1943`), until at least
//! [`GATE_MIN_FRAMES`] frames have passed and the button has been seen released. Fire held through the exit needs a
//! fresh press, as on a fresh spawn. `[debug] fire_gate_probe = true` logs the client fire level for the frames after
//! each change; `[input] fire_gate = false` turns the gate off (both read at start).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// The frames the gate holds at the least after a seat change (about a quarter second at 60 fps: the exit and the
/// soldier's first frames).
pub const GATE_MIN_FRAMES: u32 = 15;

/// `EntryInputAction` ids (the client state's layout: analog levels at +8 + 4 x id for ids below 11, digital bits at
/// +0x98 / +0x9C above).
pub const EIA_FIRE: i32 = 8;
pub const EIA_ALT_FIRE: i32 = 12;
pub const EIA_CHANGE_VEHICLE: i32 = 16;

/// The gate's state, one per local player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FireGate {
    last_ent: usize,
    /// Frames since the gate armed; `None` when open.
    armed: Option<u32>,
}

impl FireGate {
    /// One input frame: the controlled entity (0 for none), whether `EiaChangeVehicle` is pressed and whether the
    /// client's fire reads down this frame (before the gate). Returns true when fire must be held off this frame.
    pub fn step(&mut self, ent: usize, change_vehicle: bool, fire_down: bool) -> bool {
        let changed = self.last_ent != 0 && ent != self.last_ent;
        self.last_ent = ent;
        if changed || change_vehicle {
            self.armed = Some(0);
        }
        let Some(n) = self.armed else {
            return false;
        };
        if n >= GATE_MIN_FRAMES && !fire_down {
            self.armed = None;
            return false;
        }
        self.armed = Some(n.saturating_add(1));
        true
    }

    #[must_use]
    pub fn is_armed(&self) -> bool {
        self.armed.is_some()
    }
}

static ENABLED: AtomicBool = AtomicBool::new(true);
static PROBE: AtomicBool = AtomicBool::new(false);
static GATE: Mutex<FireGate> = Mutex::new(FireGate {
    last_ent: 0,
    armed: None,
});
/// Probe lines left in the current window (frames after a change).
static PROBE_LEFT: Mutex<u32> = Mutex::new(0);

/// Read at start: `[input] fire_gate` (default on) and `[debug] fire_gate_probe` (default off).
pub fn configure(enabled: bool, probe: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
    PROBE.store(probe, Ordering::Relaxed);
}

/// The client input-frame step (called from the 0x81ADA8 detour after the game's own filter, every era).
#[cfg(target_arch = "x86")]
pub fn on_input_frame(player: usize) {
    use crate::levelfix::seh;
    if !ENABLED.load(Ordering::Relaxed) || player < 0x1_0000 {
        return;
    }
    let Some(state) = seh::read_u32(player + 0xC74)
        .map(|v| v as usize)
        .filter(|&p| p >= 0x1_0000)
    else {
        return;
    };
    let ent = seh::read_u32(player + 0xC68).map_or(0, |v| v as usize);
    let fire = seh::read_u32(state + 8 + 4 * EIA_FIRE as usize).map_or(0.0, f32::from_bits);
    let bits = seh::read_u32(state + 0x98).unwrap_or(0);
    let change = bits & (1u32 << EIA_CHANGE_VEHICLE) != 0;
    let (hold, armed_now) = {
        let Ok(mut g) = GATE.lock() else { return };
        let was = g.is_armed();
        let hold = g.step(ent, change, fire > 0.5);
        (hold, hold && !was)
    };
    if PROBE.load(Ordering::Relaxed)
        && let Ok(mut left) = PROBE_LEFT.lock()
    {
        if armed_now {
            *left = 60;
        }
        if *left > 0 {
            *left -= 1;
            crate::log_line(&format!(
                "fire_gate: ent 0x{ent:08X} client fire {fire:.2} change_vehicle {change} -> {}",
                if hold { "held off" } else { "open" }
            ));
        }
    }
    if hold {
        crate::eras::bf1943::set_entry_input_pub(state, EIA_FIRE, 0);
        crate::eras::bf1943::set_entry_input_pub(state, EIA_ALT_FIRE, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TANK: usize = 0x2000_0000;
    const SOLDIER: usize = 0x3000_0000;

    #[test]
    fn a_seat_change_holds_fire_for_the_minimum_then_until_released() {
        let mut g = FireGate::default();
        assert!(!g.step(TANK, false, true), "first sight arms nothing");
        assert!(!g.step(TANK, false, true));
        // exit with fire held
        assert!(g.step(SOLDIER, false, true));
        for _ in 1..GATE_MIN_FRAMES {
            assert!(
                g.step(SOLDIER, false, false),
                "held for the minimum even when released"
            );
        }
        assert!(
            g.step(SOLDIER, false, true),
            "still down past the minimum: held"
        );
        assert!(g.step(SOLDIER, false, true));
        assert!(!g.step(SOLDIER, false, false), "released: open");
        assert!(!g.step(SOLDIER, false, true), "a fresh press fires");
    }

    #[test]
    fn exit_without_fire_opens_after_the_minimum() {
        let mut g = FireGate::default();
        g.step(TANK, false, false);
        let held = (0..GATE_MIN_FRAMES + 5)
            .filter(|_| g.step(SOLDIER, false, false))
            .count();
        assert_eq!(held as u32, GATE_MIN_FRAMES);
        assert!(!g.is_armed());
    }

    #[test]
    fn no_change_no_gate_and_change_vehicle_arms_early() {
        let mut g = FireGate::default();
        for _ in 0..100 {
            assert!(!g.step(SOLDIER, false, true));
        }
        let mut g = FireGate::default();
        g.step(TANK, false, true);
        assert!(
            g.step(TANK, true, true),
            "the exit press arms before the entity changes"
        );
        assert!(g.step(SOLDIER, false, true));
        assert!(g.is_armed());
    }

    #[test]
    fn death_and_respawn_count_as_a_change() {
        let mut g = FireGate::default();
        g.step(SOLDIER, false, false);
        assert!(g.step(0, false, false), "no controlled entity: a change");
        let mut g2 = FireGate::default();
        assert!(!g2.step(0, false, false));
        assert!(
            !g2.step(SOLDIER, false, true),
            "from nothing to a soldier (first spawn) is not a change"
        );
    }
}
