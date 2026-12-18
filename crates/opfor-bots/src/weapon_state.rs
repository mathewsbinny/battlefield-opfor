//! A soldier's weapons and their ammunition as the game keeps them (round BOT-40), and the sidearm switch.
//!
//! Bots fired without killing after a few minutes of a fight (Harbour): Nemesis modelled a ten-round magazine of its
//! own and the host could not read the game's, so a bot whose rifle had run dry (BFBC2 / BFBC1 weapons carry a few
//! magazines; nobody resupplied it) kept pressing fire. The host now reads the weapon in hand and hands Nemesis the
//! game's magazine and load (reloads, the ammunition request), and a bot whose primary is dry draws its sidearm.
//!
//! Layout (BFBC2Game.exe, private decomp; addresses and plain facts only):
//! - `ServerSoldierEntity + 0x2B8 / + 0x2BC`: the begin / end of its weapon slots (pointers; 0x696BC0 counts them,
//!   0x696BD0 indexes them). Slot 0 is the primary weapon, slot 1 the sidearm, the rest the kit's gadgets.
//! - `*(soldier + 0x2B4) + 0x14C`: the slot in hand (0x6CE960, read by 0x696BA0 and the kill scoring 0x86C070).
//! - `slot + 0x10`: the slot's firing state (0x696A20 / 0x696A40 read its magazine / reserve through it):
//!   `+ 0x7C` rounds in the magazine (0x6CD510), `+ 0x80` rounds in reserve (0x6CD530; the ammo crate 0x6FB670 adds
//!   to it through 0x6CD850), `+ 0x98` a capacity override (-1: none), `+ 0x74` / `+ 0x78` the capacity / magazine
//!   multipliers (f32), `+ 0xA8` bit 3 unlimited, `+ 0x0C` the firing data with `+ 0x14` the magazine capacity and
//!   `+ 0x10` the magazine count (-1: unlimited). Capacity = trunc(`+ 0x74` x capacity) (0x6CD540), magazines =
//!   trunc(`+ 0x78` x count) (0x6CD570); the low-ammo test 0x696A60 compares (magazine + reserve) / (capacity x
//!   magazines) with a threshold, as [`nemesis_ai::WeaponReading::ammo_ratio`] does.

use crate::bot_squads::GameMemory;
use nemesis_ai::{ArmProfile, WeaponReading};

pub const SOLDIER_WEAPONS: usize = 0x2B4;
pub const SOLDIER_SLOTS_BEGIN: usize = 0x2B8;
pub const SOLDIER_SLOTS_END: usize = 0x2BC;
pub const WEAPONS_CURRENT_SLOT: usize = 0x14C;
pub const SLOT_FIRING: usize = 0x10;
pub const FIRING_DATA: usize = 0x0C;
pub const FIRING_CAPACITY_SCALE: usize = 0x74;
pub const FIRING_MAGAZINE_SCALE: usize = 0x78;
pub const FIRING_IN_MAG: usize = 0x7C;
pub const FIRING_RESERVE: usize = 0x80;
pub const FIRING_CAPACITY_OVERRIDE: usize = 0x98;
pub const FIRING_FLAGS: usize = 0xA8;
pub const FIRING_FLAG_UNLIMITED: u8 = 0x08;
pub const DATA_MAGAZINES: usize = 0x10;
pub const DATA_CAPACITY: usize = 0x14;

/// Slots read at most (a kit has a primary, a sidearm and up to four gadgets).
pub const MAX_SLOTS: usize = 8;
/// Slot 0: the primary weapon; slot 1: the sidearm.
pub const PRIMARY: u32 = 0;
pub const SIDEARM: u32 = 1;

/// One slot's ammunition.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct SlotAmmo {
    pub in_mag: u32,
    pub reserve: u32,
    /// Rounds a full magazine holds; `None`: no magazine (a gadget without one).
    pub capacity: Option<u32>,
    /// Magazines when full; `None`: unlimited.
    pub magazines: Option<u32>,
}

impl SlotAmmo {
    /// Nothing loaded and nothing to load.
    #[must_use]
    pub fn dry(&self) -> bool {
        self.magazines.is_some() && self.in_mag == 0 && self.reserve == 0
    }

    /// The slot as Nemesis's weapon reading (only a slot with a magazine).
    #[must_use]
    pub fn reading(&self) -> Option<WeaponReading> {
        let capacity = self.capacity.filter(|&c| c > 0)?;
        Some(WeaponReading {
            in_mag: self.in_mag,
            capacity,
            reserve: self.reserve,
            magazines: self.magazines.unwrap_or(0),
            infinite: self.magazines.is_none(),
        })
    }
}

/// A soldier's weapons: the slot in hand and each slot's ammunition (`None`: no firing state).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SoldierWeapons {
    pub current: u32,
    pub slots: Vec<Option<SlotAmmo>>,
    /// Each slot's `SoldierWeaponData.WeaponClass` (round BOT-TARGET-DOMAIN-2; `None`: unread). Empty when no
    /// slot's data was read (synthetic tests).
    pub classes: Vec<Option<u32>>,
    /// Each slot's DICE AI profile (`SoldierWeaponData.AIData`, `WeaponData`; `None`: unread or out of DICE's range).
    pub ai: Vec<Option<ArmProfile>>,
}

impl SoldierWeapons {
    #[must_use]
    pub fn slot(&self, i: u32) -> Option<SlotAmmo> {
        self.slots.get(i as usize).copied().flatten()
    }

    /// The first slot whose weapon is of one of `classes` (`WeaponClassEnum`).
    #[must_use]
    pub fn slot_of_class(&self, classes: &[u32]) -> Option<u32> {
        self.classes
            .iter()
            .position(|c| c.is_some_and(|c| classes.contains(&c)))
            .map(|i| i as u32)
    }

    /// Whether any slot's class was read.
    #[must_use]
    pub fn classes_read(&self) -> bool {
        self.classes.iter().any(Option::is_some)
    }

    /// The weapon in hand as Nemesis's reading: only the primary or the sidearm (a gadget in hand is the hands'
    /// business, `crate::weapon_select`).
    #[must_use]
    pub fn reading_in_hand(&self) -> Option<WeaponReading> {
        if self.current > SIDEARM {
            return None;
        }
        self.slot(self.current).and_then(|s| s.reading())
    }
}

fn read_i32(mem: &dyn GameMemory, addr: usize) -> Option<i32> {
    mem.read_u32(addr).map(|v| v as i32)
}

fn read_f32(mem: &dyn GameMemory, addr: usize) -> Option<f32> {
    mem.read_u32(addr).map(f32::from_bits).filter(|v| v.is_finite())
}

fn scaled(scale: f32, n: i32) -> u32 {
    // the game truncates (`__ftol2`)
    (scale * n as f32).trunc().clamp(0.0, 1.0e6) as u32
}

/// A slot's firing state's ammunition.
pub(crate) fn read_firing(mem: &dyn GameMemory, firing: usize) -> Option<SlotAmmo> {
    let in_mag = read_i32(mem, firing + FIRING_IN_MAG)?;
    let reserve = read_i32(mem, firing + FIRING_RESERVE)?;
    let data = mem.read_u32(firing + FIRING_DATA)? as usize;
    if data < 0x1_0000 {
        return None;
    }
    let over = read_i32(mem, firing + FIRING_CAPACITY_OVERRIDE)?;
    let cap_data = read_i32(mem, data + DATA_CAPACITY)?;
    let capacity = if over != -1 {
        Some(over.max(0) as u32)
    } else if cap_data == -1 {
        None
    } else {
        Some(scaled(read_f32(mem, firing + FIRING_CAPACITY_SCALE)?, cap_data))
    };
    let unlimited = mem.read_u8(firing + FIRING_FLAGS)? & FIRING_FLAG_UNLIMITED != 0;
    let mags_data = read_i32(mem, data + DATA_MAGAZINES)?;
    let magazines = if unlimited || mags_data == -1 {
        None
    } else {
        Some(scaled(read_f32(mem, firing + FIRING_MAGAZINE_SCALE)?, mags_data))
    };
    Some(SlotAmmo {
        in_mag: in_mag.max(0) as u32,
        reserve: reserve.max(0) as u32,
        capacity,
        magazines,
    })
}

/// The soldier's weapons, or `None` when its weapon list cannot be read.
pub fn read_soldier_weapons(mem: &dyn GameMemory, soldier: usize) -> Option<SoldierWeapons> {
    if soldier < 0x1_0000 {
        return None;
    }
    let comp = mem.read_u32(soldier + SOLDIER_WEAPONS)? as usize;
    if comp < 0x1_0000 {
        return None;
    }
    let current = mem.read_u32(comp + WEAPONS_CURRENT_SLOT)?;
    let begin = mem.read_u32(soldier + SOLDIER_SLOTS_BEGIN)? as usize;
    let end = mem.read_u32(soldier + SOLDIER_SLOTS_END)? as usize;
    if begin < 0x1_0000 || end < begin || !(end - begin).is_multiple_of(4) {
        return None;
    }
    let n = ((end - begin) / 4).min(MAX_SLOTS);
    let mut slots = Vec::with_capacity(n);
    let mut classes = Vec::with_capacity(n);
    let mut ai = Vec::with_capacity(n);
    for i in 0..n {
        let slot = mem.read_u32(begin + 4 * i).unwrap_or(0) as usize;
        let firing = if slot >= 0x1_0000 {
            mem.read_u32(slot + SLOT_FIRING).unwrap_or(0) as usize
        } else {
            0
        };
        slots.push(if firing >= 0x1_0000 {
            read_firing(mem, firing)
        } else {
            None
        });
        let data = if slot >= 0x1_0000 {
            mem.read_u32(slot + SLOT_WEAPON_DATA).map_or(0, |v| v as usize)
        } else {
            0
        };
        classes.push(
            (data >= 0x1_0000)
                .then(|| mem.read_u32(data + WEAPON_DATA_CLASS))
                .flatten()
                .filter(|&c| c < WEAPON_CLASS_COUNT),
        );
        ai.push(
            (data >= 0x1_0000)
                .then(|| mem.read_u32(data + WEAPON_DATA_AIDATA))
                .flatten()
                .and_then(|p| read_dice_ai(mem, p as usize)),
        );
    }
    Some(SoldierWeapons {
        current,
        slots,
        classes,
        ai,
    })
}

/// `slot + 0x04`: the slot's `SoldierWeaponData` (0x534080 returns it; 0x696C00 finds a slot by it; the ammo crate
/// 0x6FB670 reads its `WeaponClass` there to skip the ammo box (18) and the med kit (13)). Round
/// BOT-TARGET-DOMAIN-2.
pub const SLOT_WEAPON_DATA: usize = 0x04;
/// `SoldierWeaponData.WeaponClass` (`WeaponClassEnum`).
pub const WEAPON_DATA_CLASS: usize = 0x84;
/// `SoldierWeaponData.AIData` (`WeaponData`, DICE's `AI/Weapons`).
pub const WEAPON_DATA_AIDATA: usize = 0xF0;
/// `WeaponData.Strengths` (`HeavyArmour`, `Helicopter`, `Infantry`, `LightArmour`, f32 each), `MinRange`, `MaxRange`.
pub const AI_STRENGTHS: usize = 0x60;
pub const AI_MIN_RANGE: usize = 0x70;
pub const AI_MAX_RANGE: usize = 0x74;
/// `WeaponClassEnum`: `wcUgl` 5, `wcAt` 7, `wcATMine` 8; `wcCount` 19.
pub const WC_UGL: u32 = 5;
pub const WC_AT: u32 = 7;
pub const WC_AT_MINE: u32 = 8;
pub const WEAPON_CLASS_COUNT: u32 = 19;

/// A `WeaponData` (DICE's `AI/Weapons`) at `p` as a profile; `None` unless it reads within DICE's ranges.
pub fn read_dice_ai(mem: &dyn GameMemory, p: usize) -> Option<ArmProfile> {
    if p < 0x1_0000 {
        return None;
    }
    let f = |o: usize| read_f32(mem, p + o);
    let strengths = nemesis_ai::Strengths {
        heavy_armour: f(AI_STRENGTHS)?,
        air: f(AI_STRENGTHS + 4)?,
        infantry: f(AI_STRENGTHS + 8)?,
        light_armour: f(AI_STRENGTHS + 12)?,
    };
    ArmProfile::from_dice(strengths, f(AI_MIN_RANGE)?, f(AI_MAX_RANGE)?)
}

/// The kit slot of the launcher: the slot whose weapon is an anti-tank launcher (`wcAt`) or a 40 mm grenade
/// launcher (`wcUgl`); BFBC2's selectable-gadget slot [`LAUNCHER_SLOT`] when no class reads. `None`: the kit has
/// none.
#[must_use]
pub fn launcher_slot(w: &SoldierWeapons) -> Option<u32> {
    if w.classes_read() {
        w.slot_of_class(&[WC_AT, WC_UGL])
    } else {
        Some(LAUNCHER_SLOT)
    }
}

/// The kit slot of the AT mines (`wcATMine`), if the kit has them.
#[must_use]
pub fn mine_slot(w: &SoldierWeapons) -> Option<u32> {
    w.slot_of_class(&[WC_AT_MINE])
}

/// AT mines the kit has left (magazine and reserve).
#[must_use]
pub fn mine_rounds(w: &SoldierWeapons) -> Option<u32> {
    mine_slot(w).and_then(|s| w.slot(s)).map(|s| s.in_mag + s.reserve)
}

/// The kit's weapons by their own DICE data (round BOT-TARGET-DOMAIN-2): the primary's (slot 0) and the
/// launcher's; `None` when the primary's does not read (the role's kit stands in).
#[must_use]
pub fn kit_arms(w: &SoldierWeapons) -> Option<nemesis_ai::KitArms> {
    let primary = w.ai.get(PRIMARY as usize).copied().flatten()?;
    let launcher = launcher_slot(w)
        .and_then(|s| w.ai.get(s as usize).copied().flatten())
        .filter(|a| !a.inert());
    Some(nemesis_ai::KitArms { primary, launcher })
}

/// Seconds between two weapon-switch presses.
pub const SWITCH_EVERY_S: f32 = 1.5;

/// The soldier's own slot select (`ServerSoldierEntity`, thiscall, one argument: the slot): unless the soldier is
/// busy (`+ 0x270` set) it asks its weapons component (`+ 0x2B4`) for the slot through 0x6D7C80, which writes the
/// slot in hand (`+ 0x14C`, the previous one to `+ 0x150`) and tells the component's listener. Live (BOT-40, a1):
/// `EiaSwitchPrimaryWeapon` does not draw the sidearm; from a dry primary it went to a gadget slot (2 or 5).
pub const SOLDIER_SELECT_SLOT_FN: usize = 0x0068_E1C0;

/// One bot's sidearm switch: a dry primary in hand -> draw the sidearm (if it has rounds); the sidearm in hand with
/// the primary loaded again (resupplied) and no enemy to shoot -> back to the primary; a dry sidearm with a loaded
/// primary -> back too. The host selects the slot with [`SOLDIER_SELECT_SLOT_FN`].
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct SidearmSwitch {
    last_press: Option<f32>,
}

impl SidearmSwitch {
    /// The slot to select at time `t`, if any.
    pub fn step(&mut self, t: f32, w: &SoldierWeapons, engaging: bool) -> Option<u32> {
        if self.last_press.is_some_and(|l| t - l < SWITCH_EVERY_S && t >= l) {
            return None;
        }
        let (Some(primary), Some(sidearm)) = (w.slot(PRIMARY), w.slot(SIDEARM)) else {
            return None;
        };
        let to = match w.current {
            PRIMARY if primary.dry() && !sidearm.dry() => Some(SIDEARM),
            SIDEARM if !primary.dry() && (!engaging || sidearm.dry()) => Some(PRIMARY),
            _ => None,
        };
        if to.is_some() {
            self.last_press = Some(t);
        }
        to
    }
}

/// The kit slot of BFBC2's selectable gadget, which is the Engineer's anti-tank launcher (RPG-7, M136, Carl Gustaf):
/// the gadget DICE's soldier switches to with `EiaGrenadeLauncher` (`WeaponSwitchingEnum` `wsGrenadeLauncher1`).
pub const LAUNCHER_SLOT: u32 = 2;
/// Seconds between two launcher switches.
pub const LAUNCHER_SWITCH_EVERY_S: f32 = 0.5;

/// One bot's launcher switch (round BOT-TARGET-DOMAIN): while Nemesis asks for the launcher
/// (`nemesis_ai::SLOT_LAUNCHER`) the launcher slot is selected; when it stops asking, the primary again. The
/// trigger is held off until the launcher is in hand, and on the way back to the primary.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LauncherSwitch {
    last_press: Option<f32>,
}

impl LauncherSwitch {
    /// At time `t`: the slot to select, if any, and whether the trigger may be pulled this tick. `slot` is the
    /// gadget's kit slot (the launcher's, or the AT mines' for the same switch; round BOT-TARGET-DOMAIN-2).
    pub fn step(&mut self, t: f32, want: bool, current: u32, slot: u32) -> (Option<u32>, bool) {
        let target = if want {
            slot
        } else if current == slot {
            PRIMARY
        } else {
            return (None, true);
        };
        if current == target {
            return (None, true);
        }
        if self
            .last_press
            .is_some_and(|l| t - l < LAUNCHER_SWITCH_EVERY_S && t >= l)
        {
            return (None, false);
        }
        self.last_press = Some(t);
        (Some(target), false)
    }
}

/// Rockets a soldier's launcher slot has left (magazine and reserve), if it has a firing state.
#[must_use]
pub fn launcher_rounds(w: &SoldierWeapons) -> Option<u32> {
    launcher_slot(w).and_then(|s| w.slot(s)).map(|s| s.in_mag + s.reserve)
}

/// One shot the human fired, as [`ShotTally::step`] counts it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CountedShot {
    /// The slot in hand (0: primary, 1: sidearm, 2+: gadgets).
    pub slot: u32,
    /// Rounds the magazine dropped by since the last reading (one per shot at the host's update rate).
    pub rounds: u32,
    /// The magazine after the shot.
    pub in_mag: u32,
    /// The slot's capacity (`None`: no magazine).
    pub capacity: Option<u32>,
    /// This slot's shots so far.
    pub total: u32,
}

/// Counts a soldier's shots from the magazine in hand (`[dev] human_trace`, BF43-TR2): a drop of the magazine with
/// the same slot in hand is a shot; a slot change, a reload (the magazine grows) or a death only re-reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShotTally {
    last: Option<(u32, u32)>,
    shots: [u32; MAX_SLOTS],
}

impl ShotTally {
    /// Reads the weapons now (`None`: dead, in a vehicle or unreadable); returns the shot fired since the last
    /// reading, if any.
    pub fn step(&mut self, w: Option<&SoldierWeapons>) -> Option<CountedShot> {
        let Some((slot, ammo)) = w.and_then(|w| w.slot(w.current).map(|a| (w.current, a))) else {
            self.last = None;
            return None;
        };
        let (s0, m0) = self.last.replace((slot, ammo.in_mag))?;
        if s0 != slot || ammo.in_mag >= m0 {
            return None;
        }
        let total = self.shots.get_mut(slot as usize).map_or(0, |n| {
            *n += 1;
            *n
        });
        Some(CountedShot {
            slot,
            rounds: m0 - ammo.in_mag,
            in_mag: ammo.in_mag,
            capacity: ammo.capacity,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn hand(current: u32, mags: &[u32]) -> SoldierWeapons {
        SoldierWeapons {
            current,
            slots: mags
                .iter()
                .map(|&m| {
                    Some(SlotAmmo {
                        in_mag: m,
                        reserve: 20,
                        capacity: Some(5),
                        magazines: Some(5),
                    })
                })
                .collect(),
            classes: Vec::new(),
            ai: Vec::new(),
        }
    }

    #[test]
    fn shot_tally_counts_magazine_drops_in_hand_only() {
        let mut t = ShotTally::default();
        assert_eq!(t.step(Some(&hand(0, &[5, 7]))), None, "the first reading is no shot");
        let s = t.step(Some(&hand(0, &[4, 7]))).expect("a shot");
        assert_eq!((s.slot, s.rounds, s.in_mag, s.capacity, s.total), (0, 1, 4, Some(5), 1));
        assert_eq!(t.step(Some(&hand(0, &[4, 7]))), None, "no change");
        assert_eq!(t.step(Some(&hand(0, &[5, 7]))), None, "a reload");
        assert_eq!(t.step(Some(&hand(1, &[5, 7]))), None, "a slot change only re-reads");
        assert_eq!(t.step(Some(&hand(1, &[5, 6]))).map(|s| (s.slot, s.total)), Some((1, 1)));
        assert_eq!(t.step(Some(&hand(0, &[3, 6]))), None, "back to the primary: re-read");
        assert_eq!(t.step(Some(&hand(0, &[2, 6]))).map(|s| (s.slot, s.total)), Some((0, 2)));
        assert_eq!(t.step(None), None, "dead");
        assert_eq!(t.step(Some(&hand(0, &[1, 6]))), None, "after a gap: re-read");
        assert_eq!(t.step(Some(&hand(0, &[0, 6]))).map(|s| s.total), Some(3));
    }

    #[derive(Default)]
    struct Blob(BTreeMap<usize, u8>);

    impl Blob {
        fn u32(&mut self, a: usize, v: u32) {
            for (i, b) in v.to_le_bytes().into_iter().enumerate() {
                self.0.insert(a + i, b);
            }
        }
        fn f32(&mut self, a: usize, v: f32) {
            self.u32(a, v.to_bits());
        }
        /// A firing state at `f` with its data at `d`.
        #[allow(clippy::too_many_arguments)]
        fn firing(&mut self, f: usize, d: usize, in_mag: i32, reserve: i32, cap: i32, mags: i32, unlimited: bool) {
            self.u32(f + FIRING_IN_MAG, in_mag as u32);
            self.u32(f + FIRING_RESERVE, reserve as u32);
            self.u32(f + FIRING_DATA, d as u32);
            self.u32(f + FIRING_CAPACITY_OVERRIDE, u32::MAX);
            self.f32(f + FIRING_CAPACITY_SCALE, 1.0);
            self.f32(f + FIRING_MAGAZINE_SCALE, 1.0);
            self.0
                .insert(f + FIRING_FLAGS, if unlimited { FIRING_FLAG_UNLIMITED } else { 0 });
            self.u32(d + DATA_CAPACITY, cap as u32);
            self.u32(d + DATA_MAGAZINES, mags as u32);
        }
    }

    impl GameMemory for Blob {
        fn read_u32(&self, a: usize) -> Option<u32> {
            let mut b = [0u8; 4];
            for (i, x) in b.iter_mut().enumerate() {
                *x = *self.0.get(&(a + i))?;
            }
            Some(u32::from_le_bytes(b))
        }
        fn read_u8(&self, a: usize) -> Option<u8> {
            self.0.get(&a).copied()
        }
    }

    /// A soldier with a rifle (30 x 4) and a pistol (12 x 3), the pistol in hand.
    fn soldier(rifle: (i32, i32), current: u32, unlimited: bool) -> (Blob, usize) {
        let mut m = Blob::default();
        let s = 0x10_0000;
        let comp = 0x20_0000;
        let list = 0x30_0000;
        m.u32(s + SOLDIER_WEAPONS, comp as u32);
        m.u32(comp + WEAPONS_CURRENT_SLOT, current);
        m.u32(s + SOLDIER_SLOTS_BEGIN, list as u32);
        m.u32(s + SOLDIER_SLOTS_END, (list + 12) as u32);
        for (i, slot) in [0x40_0000usize, 0x41_0000, 0x42_0000].into_iter().enumerate() {
            m.u32(list + 4 * i, slot as u32);
            if i < 2 {
                m.u32(slot + SLOT_FIRING, (slot + 0x1000) as u32);
            }
        }
        m.firing(0x40_1000, 0x50_0000, rifle.0, rifle.1, 30, 4, unlimited);
        m.firing(0x41_1000, 0x51_0000, 12, 24, 12, 3, false);
        (m, s)
    }

    #[test]
    fn reads_the_slot_in_hand_and_each_slots_ammunition() {
        let (m, s) = soldier((7, 53), 0, false);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(w.current, 0);
        assert_eq!(w.slots.len(), 3);
        let r = w.slot(0).expect("rifle");
        assert_eq!(
            (r.in_mag, r.reserve, r.capacity, r.magazines),
            (7, 53, Some(30), Some(4))
        );
        assert_eq!(w.slot(2), None, "a gadget without a firing state");
        let reading = w.reading_in_hand().expect("reading");
        assert_eq!((reading.in_mag, reading.capacity, reading.reserve), (7, 30, 53));
        assert!((reading.ammo_ratio() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn unlimited_weapons_never_run_dry() {
        let (m, s) = soldier((0, 0), 0, true);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        let r = w.slot(0).expect("rifle");
        assert_eq!(r.magazines, None);
        assert!(!r.dry());
        assert!(w.reading_in_hand().is_some_and(|r| r.infinite));
    }

    #[test]
    fn a_dry_primary_draws_the_sidearm_and_a_resupplied_one_is_taken_back() {
        let mut sw = SidearmSwitch::default();
        let (m, s) = soldier((0, 0), 0, false);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(
            sw.step(10.0, &w, true),
            Some(SIDEARM),
            "dry primary in hand: draw the sidearm"
        );
        assert_eq!(sw.step(10.5, &w, true), None, "one select per 1.5 s");
        // the sidearm in hand, primary still dry: keep it
        let (m, s) = soldier((0, 0), 1, false);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(sw.step(20.0, &w, false), None);
        // resupplied: back to the primary once nobody is to be shot
        let (m, s) = soldier((0, 60), 1, false);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(sw.step(30.0, &w, true), None, "not in the middle of a fight");
        assert_eq!(sw.step(31.0, &w, false), Some(PRIMARY));
        // a loaded primary in hand: nothing to do
        let (m, s) = soldier((30, 60), 0, false);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(sw.step(40.0, &w, true), None);
    }

    #[test]
    fn a_gadget_in_hand_is_not_a_weapon_reading() {
        let (m, s) = soldier((30, 60), 2, false);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(w.reading_in_hand(), None);
    }

    #[test]
    fn the_launcher_is_taken_out_on_request_and_put_away_after() {
        let mut l = LauncherSwitch::default();
        // Asked for with the primary in hand: select the launcher, hold the trigger.
        let s = LAUNCHER_SLOT;
        assert_eq!(l.step(0.0, true, PRIMARY, s), (Some(LAUNCHER_SLOT), false));
        // Not yet in hand: no second press inside the interval, still no trigger.
        assert_eq!(l.step(0.1, true, PRIMARY, s), (None, false));
        // In hand: fire at will.
        assert_eq!(l.step(0.2, true, LAUNCHER_SLOT, s), (None, true));
        // No longer asked for: back to the primary, trigger held.
        assert_eq!(l.step(0.8, false, LAUNCHER_SLOT, s), (Some(PRIMARY), false));
        assert_eq!(l.step(1.0, false, PRIMARY, s), (None, true));
        // Never asked for: nothing, whatever is in hand but the launcher (the sidearm stays).
        assert_eq!(l.step(2.0, false, SIDEARM, s), (None, true));
        // The same switch takes the AT mines out of their own slot (round BOT-TARGET-DOMAIN-2).
        let mut m = LauncherSwitch::default();
        assert_eq!(m.step(0.0, true, PRIMARY, 4), (Some(4), false));
        assert_eq!(m.step(0.6, true, 4, 4), (None, true));
    }

    /// A kit's slots with their `SoldierWeaponData` (class, DICE AIData): an Engineer's SMG (B438D882), pistol,
    /// RPG-7 (C601D0B3), repair tool (all-zero 951DAC94), AT mines (951DAC94, 1 + 2 in reserve).
    fn engineer_kit() -> (Blob, usize) {
        let (mut m, s) = soldier((30, 60), 0, false);
        let list = 0x30_0000;
        m.u32(s + SOLDIER_SLOTS_END, (list + 20) as u32);
        let ai = |m: &mut Blob, p: usize, st: [f32; 4], min: f32, max: f32| {
            // DICE's field order: HeavyArmour, Helicopter, Infantry, LightArmour.
            m.f32(p + AI_STRENGTHS, st[2]);
            m.f32(p + AI_STRENGTHS + 4, st[3]);
            m.f32(p + AI_STRENGTHS + 8, st[0]);
            m.f32(p + AI_STRENGTHS + 12, st[1]);
            m.f32(p + AI_MIN_RANGE, min);
            m.f32(p + AI_MAX_RANGE, max);
        };
        let kit: [(u32, [f32; 4], f32, f32); 5] = [
            (2, [5.0, 2.0, 0.1, 0.1], 1.5, 150.0),
            (2, [2.0, 0.01, 0.01, 0.1], 1.5, 100.0),
            (WC_AT, [2.0, 8.0, 5.0, 4.0], 8.0, 5000.0),
            (16, [0.0; 4], 0.0, 0.0),
            (WC_AT_MINE, [0.0; 4], 0.0, 0.0),
        ];
        for (i, (class, st, min, max)) in kit.into_iter().enumerate() {
            let slot = 0x40_0000 + i * 0x1_0000;
            let data = 0x60_0000 + i * 0x1_0000;
            let wd = 0x70_0000 + i * 0x1_0000;
            m.u32(list + 4 * i, slot as u32);
            m.u32(slot + SLOT_WEAPON_DATA, data as u32);
            m.u32(data + WEAPON_DATA_CLASS, class);
            m.u32(data + WEAPON_DATA_AIDATA, wd as u32);
            ai(&mut m, wd, st, min, max);
        }
        m.u32(0x44_0000 + SLOT_FIRING, 0x44_1000);
        m.firing(0x44_1000, 0x54_0000, 1, 2, 1, 3, false);
        m.u32(0x42_0000 + SLOT_FIRING, 0x42_1000);
        m.firing(0x42_1000, 0x52_0000, 1, 3, 1, 4, false);
        (m, s)
    }

    #[test]
    fn the_kits_slots_say_which_is_the_launcher_and_which_the_mines_with_dices_ai_data() {
        let (m, s) = engineer_kit();
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(launcher_slot(&w), Some(2));
        assert_eq!(launcher_rounds(&w), Some(4));
        assert_eq!(mine_slot(&w), Some(4));
        assert_eq!(mine_rounds(&w), Some(3));
        let k = kit_arms(&w).expect("kit");
        assert_eq!(k.primary.strengths.infantry, 5.0);
        assert_eq!(k.primary.strengths.heavy_armour, 0.1);
        let l = k.launcher.expect("launcher");
        assert_eq!(
            (l.strengths.light_armour, l.strengths.heavy_armour, l.min_range_m),
            (8.0, 5.0, 8.0)
        );
        // An Assault kit: the 40 mm (wcUgl, DE33A1A1) is its launcher.
        let (mut m, s) = engineer_kit();
        m.u32(0x62_0000 + WEAPON_DATA_CLASS, WC_UGL);
        m.f32(0x72_0000 + AI_STRENGTHS, 1.0);
        m.f32(0x72_0000 + AI_STRENGTHS + 12, 4.0);
        m.f32(0x72_0000 + AI_MIN_RANGE, 12.0);
        m.f32(0x72_0000 + AI_MAX_RANGE, 75.0);
        m.u32(0x64_0000 + WEAPON_DATA_CLASS, 18);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        let l = kit_arms(&w).and_then(|k| k.launcher).expect("40 mm");
        assert_eq!(
            (l.strengths.light_armour, l.strengths.heavy_armour, l.max_range_m),
            (4.0, 1.0, 75.0)
        );
        assert_eq!(mine_slot(&w), None, "an ammo box is no mine");
        // No class read at all (an older reading): BFBC2's gadget slot 2 stands in, no kit data.
        let (m, s) = soldier((30, 60), 0, false);
        let w = read_soldier_weapons(&m, s).expect("weapons");
        assert_eq!(launcher_slot(&w), Some(LAUNCHER_SLOT));
        assert_eq!(kit_arms(&w), None);
    }
}
