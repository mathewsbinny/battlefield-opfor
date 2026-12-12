//! Ammunition from the fallen (round BOT-42): what a soldier with nothing left to fire can do on BF1943.
//!
//! BF1943's own weapon data (the Xbox `levels-common` bundle, `*_firing` partitions) gives every primary and pistol an
//! endless reserve (`NumberOfMagazines` -1: reload forever) and its gadgets (grenades, rifle grenades, explosives)
//! a few rounds that come back on their own (`AutoReplenishMagazine`, after 5-10 s). On that data a bot never runs
//! dry, and [`crate::weapon_state`] reads such a weapon as unlimited.
//!
//! The BF1943 installed today carries the BFBC2-convention data (BF1943+: M1 Garand 8 x 6, Thompson 30 x 4,
//! Springfield 5 x 5, pistols 7 x 4, ammo pickup 8-16 / 30-60 / 3-8 rounds), and its kits drop a bag at death
//! (`DeathPickup`: `HasAutomaticAmmoPickup` true, `InteractionRadius` 2.5 m, `TimeToLive` 45 s): walking over it
//! refills a soldier's weapons. Riflemen and the Japanese kits have no sidearm, so a soldier whose rifle is empty has
//! that bag, its knife and its grenades. Bots stayed dry until they died (BOT-40, 47 dry-in-hand samples on Wake).
//!
//! A bot with every firearm dry now walks to the nearest fresh bag it knows of, as a human would. It knows of a death
//! only if it was within [`NOTICE_M`] when it happened (it saw or heard it; never the whole map), it gives up on a bag
//! after [`GIVE_UP_S`] or once it has stood on it, and a bag is gone after [`BAG_TTL_S`]. DICE's BFBC2 / BFBC1 /
//! Vietnam kit bags hand nothing over by walking (`HasAutomaticAmmoPickup` false, spec ANIM-KIT-3; ammunition comes
//! from the Support kit's ammo box), so the host runs this on BF1943 only.

use std::collections::{BTreeMap, BTreeSet};

/// A kit bag's life (the installed WW2 kits' `DeathPickup.TimeToLive`).
pub const BAG_TTL_S: f32 = 45.0;
/// Close enough to a bag to have walked over it (inside `InteractionRadius` 2.5 m).
pub const ON_BAG_M: f32 = 1.5;
/// A death within this distance is one the bot saw or heard.
pub const NOTICE_M: f32 = 40.0;
/// Bags farther than this from the bot are not worth the walk.
pub const SEEK_M: f32 = 60.0;
/// A bag not reached in this time is given up.
pub const GIVE_UP_S: f32 = 20.0;
/// Standing on a bag this long without the reserve coming back: it gave nothing (taken already), try another.
pub const ON_BAG_WAIT_S: f32 = 1.5;

/// One kit bag (a soldier's death).
#[derive(Clone, Debug, PartialEq)]
struct Bag {
    id: u32,
    pos: [f32; 3],
    t: f32,
    /// The players who were within [`NOTICE_M`] when it fell (they know it is there).
    witnesses: BTreeSet<u32>,
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Seek {
    bag: u32,
    since: f32,
    on_bag_since: Option<f32>,
}

/// Every player's last state, the bags on the ground and each bot's errand.
#[derive(Clone, Debug, Default)]
pub struct Scavenge {
    last: BTreeMap<u32, (bool, [f32; 3])>,
    bags: Vec<Bag>,
    next_id: u32,
    seeking: BTreeMap<u32, Seek>,
    /// Bags each bot tried (reached, or gave up on).
    tried: BTreeMap<u32, BTreeSet<u32>>,
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (dx, dz) = (a[0] - b[0], a[2] - b[2]);
    (dx * dx + dz * dz).sqrt()
}

impl Scavenge {
    /// One player's update (any player, human or bot): a death drops a bag where the player was, known to everyone
    /// then within [`NOTICE_M`].
    pub fn observe(&mut self, t: f32, pid: u32, alive: bool, pos: Option<[f32; 3]>) {
        let prev = self.last.get(&pid).copied();
        if let Some((true, at)) = prev
            && !alive
        {
            let witnesses = self
                .last
                .iter()
                .filter(|&(&p, &(a, q))| p != pid && a && flat(q, at) <= NOTICE_M)
                .map(|(&p, _)| p)
                .collect();
            self.next_id = self.next_id.wrapping_add(1);
            self.bags.push(Bag {
                id: self.next_id,
                pos: at,
                t,
                witnesses,
            });
        }
        if !alive {
            self.seeking.remove(&pid);
            self.tried.remove(&pid);
        }
        let at = pos.or(prev.map(|p| p.1)).unwrap_or([0.0; 3]);
        self.last.insert(pid, (alive, at));
        self.bags.retain(|b| t - b.t < BAG_TTL_S && t >= b.t);
    }

    /// A bot's errand at `t`: the bag to walk to (or stand on, once within [`ON_BAG_M`], while the game hands the
    /// ammunition over), or `None` (not dry, or no bag it knows of). `dry`: every firearm it carries is empty,
    /// magazine and reserve.
    pub fn step(&mut self, t: f32, pid: u32, pos: [f32; 3], dry: bool) -> Option<[f32; 3]> {
        if !dry {
            self.seeking.remove(&pid);
            self.tried.remove(&pid);
            return None;
        }
        if let Some(s) = self.seeking.get(&pid).copied() {
            let bag = self.bags.iter().find(|b| b.id == s.bag).map(|b| b.pos);
            let done = match bag {
                None => true,
                Some(_) if t - s.since > GIVE_UP_S => true,
                Some(b) if flat(pos, b) <= ON_BAG_M => {
                    let since = s.on_bag_since.unwrap_or(t);
                    self.seeking.insert(
                        pid,
                        Seek {
                            on_bag_since: Some(since),
                            ..s
                        },
                    );
                    if t - since < ON_BAG_WAIT_S {
                        return Some(b);
                    }
                    true
                }
                Some(b) => return Some(b),
            };
            if done {
                self.seeking.remove(&pid);
                self.tried.entry(pid).or_default().insert(s.bag);
            }
        }
        let tried = self.tried.get(&pid);
        let pick = self
            .bags
            .iter()
            .filter(|b| b.witnesses.contains(&pid))
            .filter(|b| tried.is_none_or(|tr| !tr.contains(&b.id)))
            .map(|b| (flat(pos, b.pos), b))
            .filter(|(d, _)| *d <= SEEK_M)
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.id.cmp(&b.1.id)))
            .map(|(_, b)| (b.id, b.pos));
        let (id, goal) = pick?;
        self.seeking.insert(
            pid,
            Seek {
                bag: id,
                since: t,
                on_bag_since: None,
            },
        );
        Some(goal)
    }
}

/// Every firearm the soldier carries (the primary, slot 0, and the sidearm, slot 1, when it has one) is empty.
#[must_use]
pub fn firearms_dry(w: &crate::weapon_state::SoldierWeapons) -> bool {
    let primary = w.slot(crate::weapon_state::PRIMARY);
    let sidearm = w.slot(crate::weapon_state::SIDEARM);
    primary.is_some_and(|p| p.dry()) && sidearm.is_none_or(|s| s.dry())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapon_state::{SlotAmmo, SoldierWeapons};

    const A: [f32; 3] = [0.0, 0.0, 0.0];

    #[test]
    fn a_dry_bot_walks_to_a_bag_it_saw_fall_and_stops_once_resupplied() {
        let mut s = Scavenge::default();
        s.observe(0.0, 1, true, Some(A)); // the bot
        s.observe(0.0, 2, true, Some([20.0, 0.0, 0.0])); // dies 20 m away: seen
        s.observe(0.0, 3, true, Some([300.0, 0.0, 0.0])); // dies far away: unknown to the bot
        s.observe(1.0, 2, false, None);
        s.observe(1.0, 3, false, None);
        assert_eq!(s.step(2.0, 1, A, false), None, "not dry: nothing to do");
        assert_eq!(s.step(3.0, 1, A, true), Some([20.0, 0.0, 0.0]));
        assert_eq!(
            s.step(4.0, 1, [10.0, 0.0, 0.0], true),
            Some([20.0, 0.0, 0.0])
        );
        // on the bag: stands there while the game hands the ammunition over
        assert_eq!(
            s.step(5.0, 1, [19.5, 0.0, 0.0], true),
            Some([20.0, 0.0, 0.0])
        );
        // resupplied
        assert_eq!(s.step(5.5, 1, [19.5, 0.0, 0.0], false), None);
        assert!(s.seeking.is_empty());
    }

    #[test]
    fn bags_expire_unknown_bags_are_ignored_and_an_empty_bag_is_given_up() {
        let mut s = Scavenge::default();
        s.observe(0.0, 1, true, Some(A));
        s.observe(0.0, 2, true, Some([10.0, 0.0, 0.0]));
        s.observe(0.5, 2, false, None);
        // a bag that gave nothing: after standing on it, the bot does not go back to it
        assert_eq!(s.step(1.0, 1, A, true), Some([10.0, 0.0, 0.0]));
        assert_eq!(
            s.step(2.0, 1, [10.0, 0.0, 0.0], true),
            Some([10.0, 0.0, 0.0])
        );
        assert_eq!(s.step(4.0, 1, [10.0, 0.0, 0.0], true), None, "tried");
        // a new death after the bot moved: seen; expires after 45 s
        s.observe(5.0, 4, true, Some([30.0, 0.0, 0.0]));
        s.observe(6.0, 4, false, None);
        s.observe(6.0, 1, true, Some([10.0, 0.0, 0.0]));
        assert_eq!(
            s.step(7.0, 1, [10.0, 0.0, 0.0], true),
            Some([30.0, 0.0, 0.0])
        );
        s.observe(52.0, 1, true, Some([10.0, 0.0, 0.0]));
        assert_eq!(s.step(52.0, 1, [10.0, 0.0, 0.0], true), None, "expired");
    }

    #[test]
    fn a_bot_gives_up_a_bag_it_cannot_reach() {
        let mut s = Scavenge::default();
        s.observe(0.0, 1, true, Some(A));
        s.observe(0.0, 2, true, Some([30.0, 0.0, 0.0]));
        s.observe(0.0, 3, true, Some([0.0, 0.0, 35.0]));
        s.observe(1.0, 2, false, None);
        s.observe(1.0, 3, false, None);
        assert_eq!(s.step(2.0, 1, A, true), Some([30.0, 0.0, 0.0]));
        assert_eq!(
            s.step(23.0, 1, A, true),
            Some([0.0, 0.0, 35.0]),
            "gave up the first"
        );
    }

    fn ammo(in_mag: u32, reserve: u32, mags: Option<u32>) -> Option<SlotAmmo> {
        Some(SlotAmmo {
            in_mag,
            reserve,
            capacity: Some(8),
            magazines: mags,
        })
    }

    #[test]
    fn dry_means_every_firearm_empty_and_unlimited_never_is() {
        let w = |p, s| SoldierWeapons {
            current: 0,
            slots: vec![p, s],
        };
        assert!(
            firearms_dry(&w(ammo(0, 0, Some(6)), None)),
            "rifleman, no sidearm"
        );
        assert!(
            !firearms_dry(&w(ammo(0, 0, Some(6)), ammo(7, 0, Some(4)))),
            "pistol loaded"
        );
        assert!(firearms_dry(&w(ammo(0, 0, Some(6)), ammo(0, 0, Some(4)))));
        assert!(
            !firearms_dry(&w(ammo(0, 0, None), None)),
            "BF1943's own data: unlimited"
        );
    }
}
