//! A vehicle's guns and the seat each belongs to (round BOT-45b): what a seated bot fires, on which input, how much
//! it has loaded, and a count of the shots the game fired.
//!
//! BOT-45 pass 1 (MP_005, 30 min): no kill from a vehicle seat. The seated bots were rarely told to fire (fixed in
//! nemesis: the rifle's stale magazine), and the host had no way to see whether the game fired at all. A vehicle's
//! guns are `ServerWeaponComponent`s in its component block, beside the rotors of `crate::turret`; each reads its
//! own `FireInputAction`, keeps its own magazine and heat, and toggles a bit on every shot it fires.
//!
//! Layout (BFBC2Game.exe 795745, private decomp; addresses and plain facts only):
//!
//! | Where | What |
//! |---|---|
//! | component vt+0x08 | getType: `ServerWeaponComponent` 0x68C610 (vtable 0x01422F20; its input update 0x6AFD00 at vt+0xF0) |
//! | weapon `+0x6C` | the weapon's firing state (the soldier slot's firing layout, `crate::weapon_state`) |
//! | firing `+0x08` → `+0x40` | the primary `FiringFunctionData`: `+0x4C` `FireInputAction`, `+0x80` its order input, `+0x8C` its reload input, `+0x90` `TriggerPullWeight` (0x6CDD50 / 60 / 70 / 80) |
//! | firing `+0x7C` / `+0x80` / `+0x0C` | the magazine, reserve and ammunition data (as a soldier's slot, 0x6CD510 / 0x6CD540) |
//! | firing `+0x8C` / `+0x8A` | heat / overheated |
//! | firing `+0xA0` bit 0x10000 | flips on every shot fired (0x6E62D0 at 0x6E65F4 and 0x6E66C5) |
//!
//! The weapon reads the level of its fire input (0x6128F0) and compares it with `TriggerPullWeight`. The setter
//! 0x612A00 writes 1.0 into the analog level for inputs 0 to 10 and sets a digital bit above 10, which 0x6128F0
//! reads as 1.0. So a digital press pulls the trigger of a gun on `EiaFire` (8) or on `EiaAltFire` (12).
//!
//! A gun belongs to the nearest seat above it: walking up its parents, the first component that is one of a seat's
//! aim rotors (`crate::turret::rig_for_seat`) or a seat's own component. A gun under no seat is nobody's.

use crate::bot_squads::GameMemory;
use crate::turret::{Block, MAX_COMPONENTS, Rig};
use crate::weapon_state::SlotAmmo;

pub const WEAPON_COMPONENT_GET_TYPE_FN: usize = 0x0068_C610;
pub const WEAPON_FIRING: usize = 0x6C;
pub const FIRING_FIRING_DATA: usize = 0x08;
pub const FIRING_DATA_PRIMARY: usize = 0x40;
pub const PRIMARY_FIRE_INPUT: usize = 0x4C;
pub const FIRING_OVERHEATED: usize = 0x8A;
pub const FIRING_HEAT: usize = 0x8C;
pub const FIRING_SHOT_WORD: usize = 0xA0;
pub const SHOT_TOGGLE_BIT: u32 = 0x1_0000;
/// `EntryInputAction`s a gun may read (the enum ends below 64).
pub const MAX_FIRE_EIA: u32 = 63;

/// One gun of a vehicle.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct VehicleGun {
    /// Its index in the component block.
    pub index: u8,
    /// Its firing state's address.
    pub firing: usize,
    /// The `EntryInputAction` its trigger reads.
    pub fire_eia: u32,
    /// Its DICE AI profile (round BOT-TARGET-DOMAIN-2): the gun component's data (`+0x0C`, `WeaponComponentData`;
    /// the constructor 0x694F30 passes it to 0x6E2920 -> 0x7A7AE0 -> 0x1003CC0, which stores it there, and reads
    /// its `WeaponFiring` `+0xD8`), whose `AIData` `+0xC4` is DICE's `WeaponData`. `None`: unread.
    pub ai: Option<nemesis_ai::ArmProfile>,
}

/// A gun component's data (`WeaponComponentData`).
pub const COMPONENT_DATA: usize = 0x0C;
/// `WeaponComponentData.AIData`.
pub const WEAPON_COMPONENT_AIDATA: usize = 0xC4;

/// A seat's guns as DICE's AI rates them (round BOT-TARGET-DOMAIN-2): per trigger (`EiaFire` 8, `EiaAltFire` 12)
/// the strongest of its guns there (each strength the best of them, the widest range). Guns of no use against
/// anything (DICE's all-zero AIData: smoke, a laser designator) are left out. `None` when one of the seat's guns on
/// either trigger has no AIData read (the host then fires as before), or none is of use.
#[must_use]
pub fn seat_arms(guns: &[VehicleGun]) -> Option<nemesis_ai::SeatArms> {
    let mut out = nemesis_ai::SeatArms::default();
    for g in guns.iter().filter(|g| g.fire_eia == 8 || g.fire_eia == 12) {
        let a = g.ai?;
        if a.inert() {
            continue;
        }
        let slot = if g.fire_eia == 8 {
            &mut out.primary
        } else {
            &mut out.secondary
        };
        *slot = Some(match *slot {
            None => a,
            Some(b) => {
                let s = |x: f32, y: f32| x.max(y);
                nemesis_ai::ArmProfile {
                    strengths: nemesis_ai::Strengths {
                        infantry: s(a.strengths.infantry, b.strengths.infantry),
                        light_armour: s(a.strengths.light_armour, b.strengths.light_armour),
                        heavy_armour: s(a.strengths.heavy_armour, b.strengths.heavy_armour),
                        air: s(a.strengths.air, b.strengths.air),
                    },
                    min_range_m: a.min_range_m.min(b.min_range_m),
                    max_range_m: a.max_range_m.max(b.max_range_m),
                }
            }
        });
    }
    out.armed().then_some(out)
}

/// What a gun's firing state reads now.
#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct GunState {
    pub ammo: Option<SlotAmmo>,
    pub heat: f32,
    pub overheated: bool,
    /// The shot bit (flips on every shot).
    pub shot_bit: bool,
}

fn ptr(mem: &dyn GameMemory, addr: usize) -> Option<usize> {
    mem.read_u32(addr)
        .map(|v| v as usize)
        .filter(|&p| crate::ptr::is_user_ptr(p))
}

/// The block's guns.
#[must_use]
pub fn guns(mem: &dyn GameMemory, b: &Block) -> Vec<VehicleGun> {
    let mut out = Vec::new();
    for (i, &c) in b.components.iter().enumerate() {
        if c == 0 {
            continue;
        }
        let is_weapon = ptr(mem, c)
            .and_then(|vt| mem.read_u32(vt + 0x08))
            .is_some_and(|f| f as usize == WEAPON_COMPONENT_GET_TYPE_FN);
        if !is_weapon {
            continue;
        }
        let Some(firing) = ptr(mem, c + WEAPON_FIRING) else {
            continue;
        };
        let Some(eia) = ptr(mem, firing + FIRING_FIRING_DATA)
            .and_then(|d| ptr(mem, d + FIRING_DATA_PRIMARY))
            .and_then(|f| mem.read_u32(f + PRIMARY_FIRE_INPUT))
            .filter(|&e| e <= MAX_FIRE_EIA)
        else {
            continue;
        };
        let ai = ptr(mem, c + COMPONENT_DATA)
            .and_then(|d| ptr(mem, d + WEAPON_COMPONENT_AIDATA))
            .and_then(|p| crate::weapon_state::read_dice_ai(mem, p));
        out.push(VehicleGun {
            index: i as u8,
            firing,
            fire_eia: eia,
            ai,
        });
    }
    out
}

/// A gun's firing state now.
#[must_use]
pub fn gun_state(mem: &dyn GameMemory, g: &VehicleGun) -> Option<GunState> {
    let word = mem.read_u32(g.firing + FIRING_SHOT_WORD)?;
    Some(GunState {
        ammo: crate::weapon_state::read_firing(mem, g.firing),
        heat: mem
            .read_u32(g.firing + FIRING_HEAT)
            .map(f32::from_bits)
            .filter(|h| h.is_finite())
            .unwrap_or(0.0),
        overheated: mem.read_u8(g.firing + FIRING_OVERHEATED).unwrap_or(0) != 0,
        shot_bit: word & SHOT_TOGGLE_BIT != 0,
    })
}

/// The seat a gun belongs to: walking up from the gun, the first component that is one of a seat's aim rotors or
/// a seat's own component. `rigs`: each seat's rig by seat number; `seat_comps`: each seat's component index.
#[must_use]
pub fn seat_of_gun(parents: &[Option<u8>], rigs: &[Rig], seat_comps: &[u8], gun: u8) -> Option<u8> {
    let mut i = gun;
    for _ in 0..MAX_COMPONENTS {
        let a = parents.get(usize::from(i)).copied().flatten()?;
        // The root holds every seat: a gun found only there is nobody's.
        parents.get(usize::from(a)).copied().flatten()?;
        for (s, rig) in rigs.iter().enumerate() {
            let in_rig = [rig.traverse, rig.elevation]
                .into_iter()
                .flatten()
                .any(|r| r.index == a);
            if in_rig || seat_comps.get(s) == Some(&a) {
                return u8::try_from(s).ok();
            }
        }
        i = a;
    }
    None
}

/// Each gun with the seat it belongs to ([`seat_of_gun`]); guns that are nobody's are left out.
pub type OwnedGuns = Vec<(u8, VehicleGun)>;

/// Each gun with the seat it belongs to.
#[must_use]
pub fn owned_guns(parents: &[Option<u8>], rigs: &[Rig], seat_comps: &[u8], guns: &[VehicleGun]) -> OwnedGuns {
    guns.iter()
        .filter_map(|g| seat_of_gun(parents, rigs, seat_comps, g.index).map(|s| (s, *g)))
        .collect()
}

/// The guns of one seat, the one on `EiaFire` (8) first.
#[must_use]
pub fn seat_guns(owned: &[(u8, VehicleGun)], seat_no: u8) -> Vec<VehicleGun> {
    let mut out: Vec<VehicleGun> = owned.iter().filter(|(s, _)| *s == seat_no).map(|(_, g)| *g).collect();
    out.sort_by_key(|g| (g.fire_eia != 8, g.index));
    out
}

/// Counts the shots a gun fires from its shot bit (a lower bound: two shots between reads count one).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShotCounter {
    last: Option<bool>,
    pub shots: u32,
}

impl ShotCounter {
    /// Forgets the last reading (nobody read the gun for a while: a flip since is not this reader's shot).
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// One reading of the bit; true when it flipped (a shot).
    pub fn observe(&mut self, bit: bool) -> bool {
        let shot = self.last.is_some_and(|b| b != bit);
        self.last = Some(bit);
        if shot {
            self.shots += 1;
        }
        shot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::turret::{Rotor, rig_for_seat};
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Mem(BTreeMap<usize, u8>);

    impl Mem {
        fn u32(&mut self, a: usize, v: u32) {
            for (i, b) in v.to_le_bytes().into_iter().enumerate() {
                self.0.insert(a + i, b);
            }
        }
    }

    impl GameMemory for Mem {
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

    const WEAPON_VT: usize = 0x0200_0000;
    const OTHER_VT: usize = 0x0200_1000;

    /// A block of four components: 0 chassis, 1 a rotor, 2 the main gun (on 8), 3 a coaxial gun (on 12); and a
    /// component that is not a weapon.
    fn block() -> (Mem, Block) {
        let mut m = Mem::default();
        m.u32(WEAPON_VT + 8, WEAPON_COMPONENT_GET_TYPE_FN as u32);
        m.u32(OTHER_VT + 8, 0x0040_1000);
        let mut comps = Vec::new();
        for i in 0..4usize {
            let c = 0x0300_0000 + i * 0x1000;
            comps.push(c);
            let weapon = i >= 2;
            m.u32(c, if weapon { WEAPON_VT } else { OTHER_VT } as u32);
            if weapon {
                let firing = 0x0400_0000 + i * 0x1000;
                let data = 0x0500_0000 + i * 0x1000;
                let primary = 0x0600_0000 + i * 0x1000;
                let ammo = 0x0700_0000 + i * 0x1000;
                m.u32(c + WEAPON_FIRING, firing as u32);
                m.u32(firing + FIRING_FIRING_DATA, data as u32);
                m.u32(data + FIRING_DATA_PRIMARY, primary as u32);
                m.u32(primary + PRIMARY_FIRE_INPUT, if i == 2 { 8 } else { 12 });
                // the main gun: one round of one, unlimited; the coax 100 of 3
                use crate::weapon_state as ws;
                m.u32(firing + ws::FIRING_IN_MAG, 1);
                m.u32(firing + ws::FIRING_RESERVE, 0);
                m.u32(firing + ws::FIRING_DATA, ammo as u32);
                m.u32(firing + ws::FIRING_CAPACITY_OVERRIDE, u32::MAX);
                m.u32(firing + ws::FIRING_CAPACITY_SCALE, 1.0f32.to_bits());
                m.u32(firing + ws::FIRING_MAGAZINE_SCALE, 1.0f32.to_bits());
                m.0.insert(
                    firing + ws::FIRING_FLAGS,
                    if i == 2 { ws::FIRING_FLAG_UNLIMITED } else { 0 },
                );
                m.u32(ammo + ws::DATA_CAPACITY, if i == 2 { 1 } else { 100 });
                m.u32(ammo + ws::DATA_MAGAZINES, if i == 2 { u32::MAX } else { 3 });
                m.u32(firing + FIRING_HEAT, 0.25f32.to_bits());
                m.0.insert(firing + FIRING_OVERHEATED, 0);
                m.u32(firing + FIRING_SHOT_WORD, 0x0000_0004);
            }
        }
        let b = Block {
            block: 0x0100_0000,
            count: 4,
            components: comps,
            parents: vec![None, Some(0), Some(1), Some(1)],
        };
        (m, b)
    }

    #[test]
    fn reads_a_vehicles_guns_their_inputs_and_ammunition() {
        let (mut m, b) = block();
        let g = guns(&m, &b);
        assert_eq!(
            g.iter().map(|g| (g.index, g.fire_eia)).collect::<Vec<_>>(),
            vec![(2, 8), (3, 12)]
        );
        let s = gun_state(&m, &g[0]).expect("state");
        let r = s.ammo.and_then(|a| a.reading()).expect("reading");
        assert_eq!((r.in_mag, r.capacity, r.infinite), (1, 1, true));
        assert!(!s.shot_bit && !s.overheated && (s.heat - 0.25).abs() < 1e-6);
        let coax = gun_state(&m, &g[1])
            .and_then(|s| s.ammo)
            .and_then(|a| a.reading())
            .expect("coax");
        assert_eq!((coax.capacity, coax.magazines, coax.infinite), (100, 3, false));
        // A fire input out of the enum is not a gun.
        m.u32(0x0600_0000 + 3 * 0x1000 + PRIMARY_FIRE_INPUT, 0xFFFF_FFFF);
        assert_eq!(guns(&m, &b).len(), 1);
    }

    /// Writes a `WeaponData` at `p` (DICE's order: HeavyArmour, Helicopter, Infantry, LightArmour).
    fn dice_ai(m: &mut Mem, p: usize, s: [f32; 4], max: f32) {
        use crate::weapon_state::{AI_MAX_RANGE, AI_MIN_RANGE, AI_STRENGTHS};
        m.u32(p + AI_STRENGTHS, s[2].to_bits());
        m.u32(p + AI_STRENGTHS + 4, s[3].to_bits());
        m.u32(p + AI_STRENGTHS + 8, s[0].to_bits());
        m.u32(p + AI_STRENGTHS + 12, s[1].to_bits());
        m.u32(p + AI_MIN_RANGE, 0);
        m.u32(p + AI_MAX_RANGE, max.to_bits());
    }

    #[test]
    fn each_gun_carries_dices_ai_data_and_the_seat_fires_the_one_of_use() {
        let (mut m, b) = block();
        // Unread AIData: no seat arms (the host fires as before).
        let g = guns(&m, &b);
        assert!(g.iter().all(|g| g.ai.is_none()));
        assert_eq!(seat_arms(&g), None);
        // M1A2: main gun B4404685 (3 / 10 / 10 / 5, 1000 m) on EiaFire, coaxial 443AD95E (10 / 5 / 1 / 1, 250 m).
        for (i, s, max) in [
            (2usize, [3.0, 10.0, 10.0, 5.0], 1000.0),
            (3, [10.0, 5.0, 1.0, 1.0], 250.0),
        ] {
            let c = 0x0300_0000 + i * 0x1000;
            let data = 0x0800_0000 + i * 0x1000;
            let wd = 0x0900_0000 + i * 0x1000;
            m.u32(c + COMPONENT_DATA, data as u32);
            m.u32(data + WEAPON_COMPONENT_AIDATA, wd as u32);
            dice_ai(&mut m, wd, s, max);
        }
        let g = guns(&m, &b);
        let arms = seat_arms(&g).expect("arms");
        use nemesis_ai::{Arm, TargetClass};
        assert_eq!(
            arms.arm_for(TargetClass::HeavyArmour, 100.0),
            Some((Arm::Primary, 10.0))
        );
        assert_eq!(arms.arm_for(TargetClass::Infantry, 100.0), Some((Arm::Secondary, 10.0)));
        // A smoke launcher's all-zero AIData is no gun of use; with it only, the seat is unarmed to the AI.
        let only_smoke = [VehicleGun {
            ai: nemesis_ai::ArmProfile::from_dice(
                nemesis_ai::Strengths {
                    infantry: 0.0,
                    light_armour: 0.0,
                    heavy_armour: 0.0,
                    air: 0.0,
                },
                0.0,
                0.0,
            ),
            ..g[0]
        }];
        assert_eq!(seat_arms(&only_smoke), None);
    }

    #[test]
    fn the_shot_bit_counts_shots() {
        let (mut m, b) = block();
        let g = guns(&m, &b)[0];
        let mut c = ShotCounter::default();
        assert!(
            !c.observe(gun_state(&m, &g).expect("s").shot_bit),
            "the first reading is no shot"
        );
        m.u32(g.firing + FIRING_SHOT_WORD, 0x0001_0003);
        assert!(c.observe(gun_state(&m, &g).expect("s").shot_bit));
        assert!(
            !c.observe(gun_state(&m, &g).expect("s").shot_bit),
            "the low word's countdown is not a shot"
        );
        m.u32(g.firing + FIRING_SHOT_WORD, 0x0000_0002);
        assert!(c.observe(gun_state(&m, &g).expect("s").shot_bit));
        assert_eq!(c.shots, 2);
    }

    /// MP_005's tank (BOT-16's reading, `crate::turret`'s test): the main gun's guns hang under its elevation 43
    /// (main gun 44, coax 45), the gunner's under his ring's elevation 28 (30); a gun under the chassis is nobody's.
    #[test]
    fn each_gun_belongs_to_the_seat_that_aims_it() {
        let mut parents = vec![None; 103];
        for (c, p) in [
            (21, 0),
            (23, 0),
            (25, 23),
            (26, 25),
            (27, 25),
            (28, 27),
            (29, 27),
            (30, 28),
            (34, 25),
            (43, 23),
            (44, 43),
            (45, 43),
            (46, 23),
            (47, 46),
            (60, 0),
            (90, 0),
            (91, 90),
            (93, 0),
            (94, 93),
        ] {
            parents[c] = Some(p as u8);
        }
        let rotor = |index: u8, eia: u32| Rotor {
            index,
            parent: parents[usize::from(index)],
            eia,
            axis: i32::from(eia == 6),
            transform: 0,
        };
        let r = [
            rotor(23, 6),
            rotor(27, 6),
            rotor(28, 5),
            rotor(29, 5),
            rotor(34, 6),
            rotor(43, 5),
            rotor(46, 5),
        ];
        let seats = [21u8, 26, 91, 94];
        let rigs: Vec<Rig> = (0..4).map(|s| rig_for_seat(&parents, &r, &seats, s)).collect();
        let gun = |index: u8, fire_eia: u32| VehicleGun {
            index,
            firing: 0,
            fire_eia,
            ai: None,
        };
        let all = [gun(45, 12), gun(44, 8), gun(30, 8), gun(60, 8)];
        let idx = |v: Vec<VehicleGun>| v.iter().map(|g| g.index).collect::<Vec<_>>();
        let owned = owned_guns(&parents, &rigs, &seats, &all);
        assert_eq!(owned.len(), 3, "the gun under the chassis is nobody's");
        assert_eq!(idx(seat_guns(&owned, 0)), vec![44, 45], "the main gun first");
        assert_eq!(idx(seat_guns(&owned, 1)), vec![30]);
        assert!(seat_guns(&owned, 2).is_empty());
        assert_eq!(seat_of_gun(&parents, &rigs, &seats, 60), None);
    }
}
