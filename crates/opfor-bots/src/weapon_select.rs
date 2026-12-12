//! A bot's weapon in hand (round BOT-38): gadgets are taken out for a use and put away again.
//!
//! Nemesis asks for a kit gadget by slot (`desired_slot`) and for its use (`use_gadget`, `heal_or_revive`, `repair`,
//! `resupply`): a Support bot asks for its ammo box whenever a squadmate stands within 6 m, which in a squad is most
//! of the time. The host used to hold the gadget's key on every such tick and never pressed `EiaSwitchPrimaryWeapon`
//! (7), so a bot that once took a gadget out kept it in hand, and its "fire" placed boxes instead of shooting. The
//! selector turns a request into one use: take the gadget out (one press), use it once (a short fire press), put it
//! away (one `EiaSwitchPrimaryWeapon` press), then wait before the next use. A bot that has an enemy to shoot puts the
//! gadget away at once and ignores gadget requests.

/// Seconds after taking a gadget out before it is used.
pub const USE_AFTER_S: f32 = 0.6;
/// Seconds the use (fire) is held.
pub const USE_HOLD_S: f32 = 0.2;
/// Seconds after taking a gadget out when it is put away.
pub const PUT_AWAY_AFTER_S: f32 = 1.6;
/// Seconds between two uses of a gadget.
pub const COOLDOWN_S: f32 = 20.0;

/// What a bot asks of its hands this tick.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct HandsRequest {
    /// The kit slot of a gadget to use (2 .. 4), if any.
    pub gadget_slot: Option<u8>,
    /// The bot is shooting at an enemy this tick (its primary weapon must be out).
    pub engaging: bool,
}

/// The presses that carry out the request this tick.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct HandsPresses {
    /// Press this gadget slot's key (take it out).
    pub gadget_slot: Option<u8>,
    /// Hold fire to use the gadget in hand.
    pub use_gadget: bool,
    /// Press `EiaSwitchPrimaryWeapon` (put the gadget away).
    pub switch_primary: bool,
}

/// One bot's hands.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct WeaponSelect {
    /// The gadget is out since this time.
    out_since: Option<f32>,
    /// No new use before this time.
    cooldown_until: f32,
}

impl WeaponSelect {
    /// Whether a gadget is in hand.
    #[cfg(test)]
    #[must_use]
    pub fn gadget_out(&self) -> bool {
        self.out_since.is_some()
    }

    /// One tick at time `t`.
    pub fn step(&mut self, t: f32, req: HandsRequest) -> HandsPresses {
        let mut p = HandsPresses::default();
        if let Some(since) = self.out_since {
            let age = t - since;
            if req.engaging || age >= PUT_AWAY_AFTER_S {
                p.switch_primary = true;
                self.out_since = None;
                self.cooldown_until = t + COOLDOWN_S;
            } else if (USE_AFTER_S..USE_AFTER_S + USE_HOLD_S).contains(&age) {
                p.use_gadget = true;
            }
            return p;
        }
        if req.engaging || t < self.cooldown_until {
            return p;
        }
        if let Some(slot) = req.gadget_slot {
            p.gadget_slot = Some(slot);
            self.out_since = Some(t);
        }
        p
    }
}

/// The gadget slot a command asks for: its `desired_slot`, else slot 2 (the kit's first gadget, as Nemesis's kit
/// support picks) when it asks to use a gadget.
#[must_use]
pub fn requested_slot(desired_slot: Option<u8>, uses_gadget: bool) -> Option<u8> {
    desired_slot
        .filter(|s| (2..=4).contains(s))
        .or(uses_gadget.then_some(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(slot: Option<u8>, engaging: bool) -> HandsRequest {
        HandsRequest {
            gadget_slot: slot,
            engaging,
        }
    }

    #[test]
    fn a_request_is_one_use_then_the_gun_again() {
        let mut w = WeaponSelect::default();
        // a Support bot beside a squadmate asks for its ammo box every tick
        let mut presses = Vec::new();
        for i in 0..90 {
            presses.push((
                i as f32 / 30.0,
                w.step(i as f32 / 30.0, ask(Some(2), false)),
            ));
        }
        let taken: Vec<f32> = presses
            .iter()
            .filter(|(_, p)| p.gadget_slot.is_some())
            .map(|(t, _)| *t)
            .collect();
        assert_eq!(taken, vec![0.0], "taken out once, not held");
        let used = presses.iter().filter(|(_, p)| p.use_gadget).count();
        assert!(
            (5..=7).contains(&used),
            "used for about {USE_HOLD_S} s: {used} ticks"
        );
        let away: Vec<f32> = presses
            .iter()
            .filter(|(_, p)| p.switch_primary)
            .map(|(t, _)| *t)
            .collect();
        assert_eq!(away.len(), 1, "put away once");
        assert!((away[0] - PUT_AWAY_AFTER_S).abs() < 0.05);
        assert!(!w.gadget_out());
        // still asking: nothing until the cooldown has passed
        assert_eq!(w.step(10.0, ask(Some(2), false)), HandsPresses::default());
        assert_eq!(
            w.step(away[0] + COOLDOWN_S + 0.1, ask(Some(2), false))
                .gadget_slot,
            Some(2)
        );
    }

    #[test]
    fn an_enemy_puts_the_gadget_away_and_blocks_new_ones() {
        let mut w = WeaponSelect::default();
        assert_eq!(
            w.step(0.0, ask(Some(3), true)),
            HandsPresses::default(),
            "no gadget while engaging"
        );
        assert_eq!(w.step(1.0, ask(Some(3), false)).gadget_slot, Some(3));
        let p = w.step(1.1, ask(Some(3), true));
        assert!(p.switch_primary && !p.use_gadget);
        assert!(!w.gadget_out());
    }

    #[test]
    fn slots_from_the_command() {
        assert_eq!(requested_slot(Some(2), false), Some(2));
        assert_eq!(requested_slot(None, true), Some(2));
        assert_eq!(requested_slot(Some(9), false), None);
        assert_eq!(requested_slot(None, false), None);
    }
}
