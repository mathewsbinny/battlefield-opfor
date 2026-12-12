//! Turret aim for seated bots (round BOT-16): stationary guns, a tank's main gun, a gunner's turret.
//!
//! BOT-LIVE1's manned guns never turned: the host drove `EiaYaw` (4), which on a turret seat turns nothing, and
//! measured the gun's yaw from the vehicle entity's matrix, which never turns either (the base stands still).
//! What turns a turret is a `ChildComponentData` whose `MovingBody` is a `ChildRotationBodyData`: its
//! `RotationInput` names the `EntryInputAction` it reads (DICE's AI turret control 0xE78A50 writes `EiaRoll` for
//! traverse and `EiaPitch` for elevation, BOT-VEH-5), its `RotationAxis` the axis it turns about (1: up, a
//! traverse; 0: across, an elevation).
//!
//! Layout (BFBC2Game.exe 795745, private decomp; addresses and plain facts only):
//!
//! | Where | What |
//! |---|---|
//! | component `+0x0C` | its data (`LogicEntity`: the `EntityData` the component was built from) |
//! | component `+0x24` | the entity's component block (shared by every component of the entity) |
//! | component `+0x28` | the component's index in the block (byte) |
//! | component vt+0x08 | getType: `ServerChildComponent` 0x1BF2B80 (0x6CEE20) |
//! | component `+0x64` / `+0x6C` | the moving body / non-zero when it is a rotation body (0x78EA90) |
//! | block `+0x0E` | the number of components (byte) |
//! | block `+ (i + 1) * 0x10` | component `i`'s record: `+0` the component, `+0x0D` its parent's index (0xFF: none) |
//! | block `+ (n + 1) * 0x50 + i * 0x40` | component `i`'s world transform (`LinearTransform`: right, up, forward, translation, 16 bytes each), as the child update 0x6E2160 and the world-space lock 0x79E970 read it |
//! | `ChildComponentData + 0xF4` | `MovingBody` |
//! | `ChildRotationBodyData + 0x1C` / `+ 0x38` | `RotationAxis` / `RotationInput` |
//!
//! A seat's turret is the nearest traverse rotor among the seat component's ancestors (a gunner sits on the
//! turret he turns); a driver's seat (0) without one takes the vehicle's outermost traverse rotor (a tank's main
//! gun). Its elevation rotor is the nearest one under it. The aim is a closed loop on the measured world angles:
//! the rotor's input level is proportional to the error, its polarity learnt from whether the error shrinks
//! (DICE's AI turret control is the same proportional law). The bot's aim comes from nemesis, with its own
//! errors and reaction time: no aim help is added here, and the gun fires only when it points near that aim.

use crate::bot_squads::GameMemory;

pub const COMPONENT_DATA: usize = 0x0C;
pub const COMPONENT_BLOCK: usize = 0x24;
pub const COMPONENT_INDEX: usize = 0x28;
pub const CHILD_BODY: usize = 0x64;
pub const CHILD_BODY_IS_ROTATION: usize = 0x6C;
pub const BLOCK_COUNT: usize = 0x0E;
pub const RECORD_PARENT: usize = 0x0D;
pub const CHILD_DATA_MOVING_BODY: usize = 0xF4;
pub const ROTATION_AXIS: usize = 0x1C;
pub const ROTATION_INPUT: usize = 0x38;
/// `ServerChildComponent`'s getType (vt+0x08).
pub const CHILD_COMPONENT_GET_TYPE_FN: usize = 0x006C_EE20;
pub const NO_PARENT: u8 = 0xFF;
/// The most components read per entity.
pub const MAX_COMPONENTS: usize = 128;
/// `EntryInputActionEnum` values a rotor may read (`EiaThrottle` .. `EiaCameraYaw`); anything else is ignored.
pub const MAX_ROTOR_EIA: u32 = 10;

/// One rotation child of a vehicle.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Rotor {
    pub index: u8,
    pub parent: Option<u8>,
    /// The `EntryInputAction` it reads.
    pub eia: u32,
    /// `RotationAxis`: 0 across (elevation), 1 up (traverse), 2 along.
    pub axis: i32,
    /// Where its world transform is.
    pub transform: usize,
}

impl Rotor {
    #[must_use]
    pub const fn traverses(&self) -> bool {
        self.axis == 1
    }

    #[must_use]
    pub const fn elevates(&self) -> bool {
        self.axis == 0
    }
}

/// An entity's component block: (block, count, parents, components).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Block {
    pub block: usize,
    pub count: usize,
    pub components: Vec<usize>,
    pub parents: Vec<Option<u8>>,
}

fn ptr(mem: &dyn GameMemory, addr: usize) -> Option<usize> {
    mem.read_u32(addr)
        .map(|v| v as usize)
        .filter(|&p| crate::ptr::is_user_ptr(p))
}

/// The component block a component of the entity belongs to.
#[must_use]
pub fn read_block(mem: &dyn GameMemory, any_component: usize) -> Option<Block> {
    let block = ptr(mem, any_component + COMPONENT_BLOCK)?;
    let count = usize::from(mem.read_u8(block + BLOCK_COUNT)?);
    if count == 0 || count > MAX_COMPONENTS {
        return None;
    }
    let mut components = Vec::with_capacity(count);
    let mut parents = Vec::with_capacity(count);
    for i in 0..count {
        let rec = block + (i + 1) * 0x10;
        components.push(ptr(mem, rec).unwrap_or(0));
        parents.push(
            mem.read_u8(rec + RECORD_PARENT)
                .filter(|&p| p != NO_PARENT && usize::from(p) < count),
        );
    }
    Some(Block {
        block,
        count,
        components,
        parents,
    })
}

/// Component `i`'s world transform address.
#[must_use]
pub const fn world_transform_at(block: usize, count: usize, i: usize) -> usize {
    block + (count + 1) * 0x50 + i * 0x40
}

/// The block's rotation children (`ServerChildComponent`s whose moving body is a rotation body).
#[must_use]
pub fn rotors(mem: &dyn GameMemory, b: &Block) -> Vec<Rotor> {
    let mut out = Vec::new();
    for (i, &c) in b.components.iter().enumerate() {
        if c == 0 {
            continue;
        }
        let is_child = ptr(mem, c)
            .and_then(|vt| mem.read_u32(vt + 0x08))
            .is_some_and(|f| f as usize == CHILD_COMPONENT_GET_TYPE_FN);
        if !is_child || ptr(mem, c + CHILD_BODY).is_none() || mem.read_u32(c + CHILD_BODY_IS_ROTATION).unwrap_or(0) == 0
        {
            continue;
        }
        let Some(body) = ptr(mem, c + COMPONENT_DATA).and_then(|d| ptr(mem, d + CHILD_DATA_MOVING_BODY)) else {
            continue;
        };
        let (Some(eia), Some(axis)) = (mem.read_u32(body + ROTATION_INPUT), mem.read_u32(body + ROTATION_AXIS)) else {
            continue;
        };
        if eia > MAX_ROTOR_EIA || axis > 2 {
            continue;
        }
        out.push(Rotor {
            index: i as u8,
            parent: b.parents[i],
            eia,
            axis: axis as i32,
            transform: world_transform_at(b.block, b.count, i),
        });
    }
    out
}

/// The traverse and elevation rotors a seat aims with.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Rig {
    pub traverse: Option<Rotor>,
    pub elevation: Option<Rotor>,
}

impl Rig {
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.traverse.is_none() && self.elevation.is_none()
    }
}

fn depth(parents: &[Option<u8>], mut i: u8) -> usize {
    let mut d = 0;
    while let Some(p) = parents.get(usize::from(i)).copied().flatten() {
        d += 1;
        i = p;
        if d > MAX_COMPONENTS {
            break;
        }
    }
    d
}

fn is_ancestor(parents: &[Option<u8>], anc: u8, mut i: u8) -> bool {
    for _ in 0..MAX_COMPONENTS {
        match parents.get(usize::from(i)).copied().flatten() {
            Some(p) if p == anc => return true,
            Some(p) => i = p,
            None => return false,
        }
    }
    false
}

/// The seat's own rotor subtree: walking up from the seat component, the first ancestor below the vehicle's root
/// whose subtree (itself included) holds a rotor `want` accepts. MP_005's tank: the gunner's seat (26) sits under
/// a plain child (25) of the main turret (23), beside its own ring (27, elevation 28); the ring is in 25's subtree
/// and is found before the main turret, which is only an ancestor.
fn own_subtree(parents: &[Option<u8>], rotors: &[Rotor], seat_index: u8, want: &dyn Fn(&Rotor) -> bool) -> Option<u8> {
    let mut i = seat_index;
    for _ in 0..MAX_COMPONENTS {
        let a = parents.get(usize::from(i)).copied().flatten()?;
        parents.get(usize::from(a)).copied().flatten()?; // the root is every seat's: not a seat's own
        if rotors
            .iter()
            .any(|r| want(r) && (r.index == a || is_ancestor(parents, a, r.index)))
        {
            return Some(a);
        }
        i = a;
    }
    None
}

fn in_subtree(parents: &[Option<u8>], root: u8, i: u8) -> bool {
    i == root || is_ancestor(parents, root, i)
}

/// The seat's rig. A seat aims the shallowest traverse rotor of its own subtree ([`own_subtree`]); the driver's seat
/// (`seat_no` 0) without one aims the shallowest traverse rotor no other seat owns (a tank's driver lays the main
/// gun), and any other seat without one aims nothing (a passenger). The elevation rotor is the shallowest one under
/// the traverse (or, without a traverse, in the seat's own subtree). `seat_comps`: every seat's component index, by
/// seat number.
#[must_use]
pub fn rig_for_seat(parents: &[Option<u8>], rotors: &[Rotor], seat_comps: &[u8], seat_no: u8) -> Rig {
    let shallowest = |ok: &dyn Fn(&Rotor) -> bool| {
        rotors
            .iter()
            .filter(|r| ok(r))
            .min_by_key(|r| (depth(parents, r.index), r.index))
            .copied()
    };
    let Some(&seat_index) = seat_comps.get(usize::from(seat_no)) else {
        return Rig::default();
    };
    let traverse = match own_subtree(parents, rotors, seat_index, &|r| r.traverses()) {
        Some(a) => shallowest(&|r| r.traverses() && in_subtree(parents, a, r.index)),
        None if seat_no == 0 => {
            let owned: Vec<u8> = seat_comps
                .iter()
                .enumerate()
                .filter(|&(n, _)| n != 0)
                .filter_map(|(_, &c)| own_subtree(parents, rotors, c, &|r| r.traverses() || r.elevates()))
                .collect();
            shallowest(&|r| r.traverses() && !owned.iter().any(|&a| in_subtree(parents, a, r.index)))
        }
        None => None,
    };
    let elevation = match traverse {
        Some(t) => shallowest(&|r| r.elevates() && is_ancestor(parents, t.index, r.index)),
        None => own_subtree(parents, rotors, seat_index, &|r| r.elevates())
            .and_then(|a| shallowest(&|r| r.elevates() && in_subtree(parents, a, r.index))),
    };
    Rig { traverse, elevation }
}

/// A transform's forward row (`+0x20`) and translation (`+0x30`).
#[must_use]
pub fn forward_and_origin(mem: &dyn GameMemory, transform: usize) -> Option<([f32; 3], [f32; 3])> {
    let f = |o: usize| {
        mem.read_u32(transform + o)
            .map(f32::from_bits)
            .filter(|v| v.is_finite())
    };
    let fw = [f(0x20)?, f(0x24)?, f(0x28)?];
    let org = [f(0x30)?, f(0x34)?, f(0x38)?];
    let len = (fw[0] * fw[0] + fw[1] * fw[1] + fw[2] * fw[2]).sqrt();
    (0.5..2.0)
        .contains(&len)
        .then(|| ([fw[0] / len, fw[1] / len, fw[2] / len], org))
}

/// Frostbite yaw and pitch of a forward vector (the soldier's convention: yaw `y` faces `(-sin y, 0, cos y)`).
#[must_use]
pub fn yaw_pitch(fw: [f32; 3]) -> (f32, f32) {
    let horiz = (fw[0] * fw[0] + fw[2] * fw[2]).sqrt();
    ((-fw[0]).atan2(fw[2]), fw[1].atan2(horiz.max(1e-6)))
}

/// An angle in `[-pi, pi]`.
#[must_use]
pub fn wrap_pi(a: f32) -> f32 {
    let mut a = a % std::f32::consts::TAU;
    if a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    } else if a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

/// The proportional gain (input level per radian of error), as DICE's AI turret control scales its error.
pub const GAIN: f32 = 2.5;
/// Ticks between polarity checks.
pub const LEARN_EVERY: u32 = 10;
/// A window whose mean asked input is under this does not teach the polarity.
pub const LEARN_MIN_ASK: f32 = 0.3;
/// Windows in a row a hard-driven rotor may stand still before the loop tries the other sign.
pub const STALL_WINDOWS: u32 = 6;
/// A window whose gun moved less than this does not teach the polarity (radians).
pub const LEARN_MIN_MOVE: f32 = 0.02;
/// The gun may fire when it points within this of the bot's aim (radians, traverse and elevation).
pub const FIRE_CONE_RAD: f32 = 0.08;

/// One axis's closed loop: the polarity of the rotor's input, learnt from which way the gun moves under it. The
/// error alone cannot teach it: a moving aim (a target crossing, the bot turning its view) grows the error whatever
/// the gun does (BOT-16 live: up to 7 flips in 8 s). Over each [`LEARN_EVERY`] ticks the loop compares the gun's
/// own measured motion with the direction it asked for; two windows in a row of clear motion the other way flip
/// it (one could be the hull turning under the gun).
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct AxisLoop {
    pub sign: f32,
    window_start: Option<f32>,
    asked: f32,
    ticks: u32,
    contrary: u32,
    stalled: u32,
    pub flips: u32,
}

impl Default for AxisLoop {
    fn default() -> Self {
        Self {
            sign: 1.0,
            window_start: None,
            asked: 0.0,
            ticks: 0,
            contrary: 0,
            stalled: 0,
            flips: 0,
        }
    }
}

impl AxisLoop {
    /// This tick's input level for an error (radians), with the gun's measured angle on this axis.
    pub fn step(&mut self, err: f32, angle: f32) -> f32 {
        let want = (err * GAIN).clamp(-1.0, 1.0);
        let start = *self.window_start.get_or_insert(angle);
        self.asked += want;
        self.ticks += 1;
        if self.ticks >= LEARN_EVERY {
            let asked = self.asked / self.ticks as f32;
            let moved = wrap_pi(angle - start);
            if asked.abs() > LEARN_MIN_ASK && moved.abs() > LEARN_MIN_MOVE && moved * asked < 0.0 {
                self.contrary += 1;
                if self.contrary >= 2 {
                    self.sign = -self.sign;
                    self.flips += 1;
                    self.contrary = 0;
                }
            } else if moved * asked > 0.0 {
                self.contrary = 0;
            }
            // Driven hard and not moving for STALL_WINDOWS windows: the input may push the rotor into its stop
            // (BOT-16 live: an elevation learnt the wrong sign on a moving hull and then sat at its upper stop,
            // where no motion could teach it back). Trying the other sign moves it off the stop if that was it;
            // if the aim is truly past the stop, the motion away flips it back.
            if asked.abs() > LEARN_MIN_ASK && moved.abs() < LEARN_MIN_MOVE / 4.0 {
                self.stalled += 1;
                if self.stalled >= STALL_WINDOWS {
                    self.sign = -self.sign;
                    self.flips += 1;
                    self.stalled = 0;
                    self.contrary = 0;
                }
            } else {
                self.stalled = 0;
            }
            self.window_start = Some(angle);
            self.asked = 0.0;
            self.ticks = 0;
        }
        self.sign * want
    }
}

/// A bot's aim at one rig.
#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct TurretAim {
    pub yaw: AxisLoop,
    pub pitch: AxisLoop,
}

/// What the rig measured and what to send.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct AimStep {
    /// (`EntryInputAction`, level) for the traverse and the elevation rotor.
    pub axes: [Option<(u32, f32)>; 2],
    pub gun_yaw: f32,
    pub gun_pitch: f32,
    pub yaw_err: f32,
    pub pitch_err: f32,
    /// Within [`FIRE_CONE_RAD`] on every axis the rig turns.
    pub on_target: bool,
}

/// One tick: the measured direction (the elevation rotor's forward when there is one, it carries the traverse
/// too) against the aim.
pub fn aim_step(rig: &Rig, aim: &mut TurretAim, measured_fw: [f32; 3], aim_yaw: f32, aim_pitch: f32) -> AimStep {
    let (gun_yaw, gun_pitch) = yaw_pitch(measured_fw);
    let yaw_err = wrap_pi(aim_yaw - gun_yaw);
    let pitch_err = aim_pitch - gun_pitch;
    let traverse = rig.traverse.map(|r| (r.eia, aim.yaw.step(yaw_err, gun_yaw)));
    let elevation = rig.elevation.map(|r| (r.eia, aim.pitch.step(pitch_err, gun_pitch)));
    AimStep {
        axes: [traverse, elevation],
        gun_yaw,
        gun_pitch,
        yaw_err,
        pitch_err,
        on_target: (rig.traverse.is_none() || yaw_err.abs() < FIRE_CONE_RAD)
            && (rig.elevation.is_none() || pitch_err.abs() < FIRE_CONE_RAD * 1.5),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Mem(BTreeMap<usize, u8>);

    impl Mem {
        fn u32(&mut self, a: usize, v: u32) {
            for (i, b) in v.to_le_bytes().into_iter().enumerate() {
                self.0.insert(a + i, b);
            }
        }
        fn f(&mut self, a: usize, v: f32) {
            self.u32(a, v.to_bits());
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

    const BLOCK: usize = 0x0100_0000;
    const CHILD_VT: usize = 0x0200_0000;
    const OTHER_VT: usize = 0x0200_1000;

    /// A tank: 0 chassis, 1 driver seat (under the chassis), 2 turret (traverse, roll), 3 gun (elevation, pitch,
    /// under the turret), 4 roof MG ring (traverse, roll, under the turret), 5 gunner seat (under the ring), 6 a
    /// linear child (a hatch).
    fn tank() -> (Mem, Block) {
        let mut m = Mem::default();
        let n = 7usize;
        m.0.insert(BLOCK + BLOCK_COUNT, n as u8);
        m.u32(CHILD_VT + 8, CHILD_COMPONENT_GET_TYPE_FN as u32);
        m.u32(OTHER_VT + 8, 0x0040_1000);
        let parents: [u8; 7] = [NO_PARENT, 0, 0, 2, 2, 4, 2];
        for (i, &parent) in parents.iter().enumerate().take(n) {
            let comp = 0x0300_0000 + i * 0x1000;
            let rec = BLOCK + (i + 1) * 0x10;
            m.u32(rec, comp as u32);
            m.0.insert(rec + RECORD_PARENT, parent);
            m.u32(comp + COMPONENT_BLOCK, BLOCK as u32);
            m.0.insert(comp + COMPONENT_INDEX, i as u8);
            let child = matches!(i, 2 | 3 | 4 | 6);
            m.u32(comp, if child { CHILD_VT } else { OTHER_VT } as u32);
            if child {
                let data = 0x0400_0000 + i * 0x1000;
                let body = 0x0500_0000 + i * 0x1000;
                m.u32(comp + COMPONENT_DATA, data as u32);
                m.u32(data + CHILD_DATA_MOVING_BODY, body as u32);
                m.u32(comp + CHILD_BODY, 0x0600_0000);
                m.u32(comp + CHILD_BODY_IS_ROTATION, u32::from(i != 6));
                let (eia, axis) = match i {
                    3 => (5, 0),
                    _ => (6, 1),
                };
                m.u32(body + ROTATION_INPUT, eia);
                m.u32(body + ROTATION_AXIS, axis);
            }
        }
        let b = read_block(&m, 0x0300_1000).expect("block");
        (m, b)
    }

    #[test]
    fn reads_the_block_and_its_rotation_children() {
        let (m, b) = tank();
        assert_eq!(b.count, 7);
        assert_eq!(b.parents[3], Some(2));
        assert_eq!(b.parents[0], None);
        let r = rotors(&m, &b);
        let idx: Vec<u8> = r.iter().map(|r| r.index).collect();
        assert_eq!(idx, vec![2, 3, 4], "the hatch's linear body is not a rotor");
        assert!(r[0].traverses() && r[1].elevates());
        assert_eq!(r[1].eia, 5);
        assert_eq!(r[0].transform, BLOCK + 8 * 0x50 + 2 * 0x40);
    }

    #[test]
    fn a_gunner_aims_his_own_ring_and_the_driver_the_main_gun() {
        let (m, b) = tank();
        let r = rotors(&m, &b);
        // seats: 0 driver (1, under the chassis), 1 gunner (5, under the ring), 2 a passenger (1's sibling place)
        let seats = [1u8, 5, 1];
        let gunner = rig_for_seat(&b.parents, &r, &seats, 1);
        assert_eq!(gunner.traverse.map(|r| r.index), Some(4));
        assert_eq!(gunner.elevation, None, "the ring has no elevation child");
        let driver = rig_for_seat(&b.parents, &r, &seats, 0);
        assert_eq!(driver.traverse.map(|r| r.index), Some(2));
        assert_eq!(driver.elevation.map(|r| r.index), Some(3));
        // A passenger in another seat under the chassis aims nothing.
        assert!(rig_for_seat(&b.parents, &r, &seats, 2).is_empty());
    }

    /// MP_005's tank as read live (BOT-16): the gunner's seat 26 under plain child 25 of the main turret 23, its
    /// ring 27 (elevation 28, 29) and cupola 34 beside it; the main gun's elevation 43 and 46 under 23; the driver
    /// (21) and two passengers (91, 94) under the chassis 0. The jeep-like two-seater: both guns under child 2,
    /// which holds the second seat (12): its driver (1) aims nothing.
    #[test]
    fn the_mp005_tank_gives_each_seat_its_own_gun() {
        let mut parents = vec![None; 103];
        for (c, p) in [
            (21, 0),
            (23, 0),
            (25, 23),
            (26, 25),
            (27, 25),
            (28, 27),
            (29, 27),
            (34, 25),
            (43, 23),
            (46, 23),
            (47, 46),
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
        let idx = |rig: Rig| (rig.traverse.map(|r| r.index), rig.elevation.map(|r| r.index));
        assert_eq!(idx(rig_for_seat(&parents, &r, &seats, 0)), (Some(23), Some(43)));
        assert_eq!(idx(rig_for_seat(&parents, &r, &seats, 1)), (Some(27), Some(28)));
        assert!(rig_for_seat(&parents, &r, &seats, 2).is_empty());
        assert!(rig_for_seat(&parents, &r, &seats, 3).is_empty());

        let mut parents = vec![None; 16];
        for (c, p) in [(1, 0), (2, 0), (3, 2), (4, 3), (6, 2), (7, 6), (12, 2)] {
            parents[c] = Some(p as u8);
        }
        let rotor = |index: u8, eia: u32| Rotor {
            index,
            parent: parents[usize::from(index)],
            eia,
            axis: i32::from(eia == 6),
            transform: 0,
        };
        let r = [rotor(3, 6), rotor(4, 5), rotor(6, 6), rotor(7, 5)];
        assert!(rig_for_seat(&parents, &r, &[1, 12], 0).is_empty());
        assert_eq!(idx(rig_for_seat(&parents, &r, &[1, 12], 1)), (Some(3), Some(4)));
    }

    /// A rotor at its stop with the wrong sign stands still: after `STALL_WINDOWS` the loop tries the other sign
    /// and leaves the stop.
    #[test]
    fn a_rotor_stuck_at_its_stop_tries_the_other_sign() {
        let mut l = AxisLoop::default();
        let mut pitch = 0.65f32; // at the upper stop
        let aim = 0.0f32;
        for _ in 0..(LEARN_EVERY * (STALL_WINDOWS + 30)) {
            let u = l.step(aim - pitch, pitch);
            // the true polarity is inverted; the stop holds the gun at 0.65
            pitch = (pitch - u * 0.8 / 30.0).min(0.65);
        }
        assert!(pitch.abs() < 0.05, "left the stop: {pitch}");
        assert_eq!(l.sign, -1.0);
    }

    #[test]
    fn measures_world_angles_from_the_forward_row() {
        let mut m = Mem::default();
        let t = 0x0700_0000;
        // Facing yaw 0.5 rad, pitch 0.1 rad: forward (-sin y cos p, sin p, cos y cos p).
        let (y, p) = (0.5f32, 0.1f32);
        m.f(t + 0x20, -y.sin() * p.cos());
        m.f(t + 0x24, p.sin());
        m.f(t + 0x28, y.cos() * p.cos());
        for (i, v) in [10.0f32, 20.0, 30.0].into_iter().enumerate() {
            m.f(t + 0x30 + 4 * i, v);
        }
        let (fw, org) = forward_and_origin(&m, t).expect("transform");
        assert_eq!(org, [10.0, 20.0, 30.0]);
        let (gy, gp) = yaw_pitch(fw);
        assert!((gy - y).abs() < 1e-5 && (gp - p).abs() < 1e-5);
        assert!(forward_and_origin(&Mem::default(), t).is_none());
    }

    /// A simulated gun whose traverse input turns it the other way: the loop learns the polarity and settles on
    /// the aim, then holds fire until it points there.
    #[test]
    fn the_loop_learns_the_polarity_and_settles_on_the_aim() {
        let rig = Rig {
            traverse: Some(Rotor {
                index: 2,
                parent: None,
                eia: 6,
                axis: 1,
                transform: 0,
            }),
            elevation: Some(Rotor {
                index: 3,
                parent: Some(2),
                eia: 5,
                axis: 0,
                transform: 0,
            }),
        };
        let mut aim = TurretAim::default();
        let (mut yaw, mut pitch) = (0.0f32, 0.0f32);
        let (aim_yaw, aim_pitch) = (2.0f32, 0.15f32);
        let dt = 1.0 / 30.0;
        let mut fired_off_target = false;
        for _ in 0..600 {
            let fw = [-yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()];
            let s = aim_step(&rig, &mut aim, fw, aim_yaw, aim_pitch);
            let (_, u_yaw) = s.axes[0].expect("traverse");
            let (_, u_pitch) = s.axes[1].expect("elevation");
            // The gun's own polarity: traverse inverted, elevation straight; 1.5 rad/s at full input.
            yaw = wrap_pi(yaw - u_yaw * 1.5 * dt);
            pitch += u_pitch * 0.8 * dt;
            if s.on_target && (s.yaw_err.abs() > 0.2) {
                fired_off_target = true;
            }
        }
        assert!(wrap_pi(aim_yaw - yaw).abs() < 0.03, "traverse settled: {yaw}");
        assert!((aim_pitch - pitch).abs() < 0.03, "elevation settled: {pitch}");
        assert_eq!(aim.yaw.sign, -1.0);
        assert_eq!(aim.pitch.sign, 1.0);
        assert!(!fired_off_target);
    }
}
