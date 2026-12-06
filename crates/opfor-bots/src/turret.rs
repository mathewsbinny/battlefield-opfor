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
        if !is_child
            || ptr(mem, c + CHILD_BODY).is_none()
            || mem.read_u32(c + CHILD_BODY_IS_ROTATION).unwrap_or(0) == 0
        {
            continue;
        }
        let Some(body) =
            ptr(mem, c + COMPONENT_DATA).and_then(|d| ptr(mem, d + CHILD_DATA_MOVING_BODY))
        else {
            continue;
        };
        let (Some(eia), Some(axis)) = (
            mem.read_u32(body + ROTATION_INPUT),
            mem.read_u32(body + ROTATION_AXIS),
        ) else {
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

/// The seat's rig: the nearest traverse rotor among the seat component's ancestors; for the driver's seat (`seat_no`
/// 0) without one, the outermost traverse rotor; the elevation rotor nearest under the traverse (or, without one,
/// among the seat's ancestors).
#[must_use]
pub fn rig_for_seat(parents: &[Option<u8>], rotors: &[Rotor], seat_index: u8, seat_no: u8) -> Rig {
    let ancestor_rotor = |want: &dyn Fn(&Rotor) -> bool| {
        let mut i = seat_index;
        for _ in 0..MAX_COMPONENTS {
            let p = parents.get(usize::from(i)).copied().flatten()?;
            if let Some(r) = rotors.iter().find(|r| r.index == p && want(r)) {
                return Some(*r);
            }
            i = p;
        }
        None
    };
    let traverse = ancestor_rotor(&|r| r.traverses()).or_else(|| {
        (seat_no == 0)
            .then(|| {
                rotors
                    .iter()
                    .filter(|r| r.traverses())
                    .min_by_key(|r| (depth(parents, r.index), r.index))
                    .copied()
            })
            .flatten()
    });
    let elevation = match traverse {
        Some(t) => rotors
            .iter()
            .filter(|r| r.elevates() && is_ancestor(parents, t.index, r.index))
            .min_by_key(|r| (depth(parents, r.index), r.index))
            .copied(),
        None => ancestor_rotor(&|r| r.elevates()),
    };
    Rig {
        traverse,
        elevation,
    }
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
/// An error under this does not teach the polarity (radians).
pub const LEARN_MIN_ERR: f32 = 0.15;
/// The gun may fire when it points within this of the bot's aim (radians, traverse and elevation).
pub const FIRE_CONE_RAD: f32 = 0.08;

/// One axis's closed loop: the polarity of the rotor's input, learnt from whether the error shrinks.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct AxisLoop {
    pub sign: f32,
    last_err: f32,
    ticks: u32,
    pub flips: u32,
}

impl Default for AxisLoop {
    fn default() -> Self {
        Self {
            sign: 1.0,
            last_err: 0.0,
            ticks: 0,
            flips: 0,
        }
    }
}

impl AxisLoop {
    /// This tick's input level for an error (radians).
    pub fn step(&mut self, err: f32) -> f32 {
        self.ticks += 1;
        if self.ticks.is_multiple_of(LEARN_EVERY) {
            // Driven hard toward the aim and the error grew: the input turns the other way.
            if self.last_err.abs() > LEARN_MIN_ERR && err.abs() > self.last_err.abs() + 0.01 {
                self.sign = -self.sign;
                self.flips += 1;
            }
            self.last_err = err;
        } else if self.ticks == 1 {
            self.last_err = err;
        }
        (self.sign * err * GAIN).clamp(-1.0, 1.0)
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
pub fn aim_step(
    rig: &Rig,
    aim: &mut TurretAim,
    measured_fw: [f32; 3],
    aim_yaw: f32,
    aim_pitch: f32,
) -> AimStep {
    let (gun_yaw, gun_pitch) = yaw_pitch(measured_fw);
    let yaw_err = wrap_pi(aim_yaw - gun_yaw);
    let pitch_err = aim_pitch - gun_pitch;
    let traverse = rig.traverse.map(|r| (r.eia, aim.yaw.step(yaw_err)));
    let elevation = rig.elevation.map(|r| (r.eia, aim.pitch.step(pitch_err)));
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
        for i in 0..n {
            let comp = 0x0300_0000 + i * 0x1000;
            let rec = BLOCK + (i + 1) * 0x10;
            m.u32(rec, comp as u32);
            m.0.insert(rec + RECORD_PARENT, parents[i]);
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
        let gunner = rig_for_seat(&b.parents, &r, 5, 1);
        assert_eq!(gunner.traverse.map(|r| r.index), Some(4));
        assert_eq!(gunner.elevation, None, "the ring has no elevation child");
        let driver = rig_for_seat(&b.parents, &r, 1, 0);
        assert_eq!(driver.traverse.map(|r| r.index), Some(2));
        assert_eq!(driver.elevation.map(|r| r.index), Some(3));
        // A passenger in another seat under the chassis aims nothing.
        assert!(rig_for_seat(&b.parents, &r, 1, 2).is_empty());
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
            let fw = [
                -yaw.sin() * pitch.cos(),
                pitch.sin(),
                yaw.cos() * pitch.cos(),
            ];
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
        assert!(
            wrap_pi(aim_yaw - yaw).abs() < 0.03,
            "traverse settled: {yaw}"
        );
        assert!(
            (aim_pitch - pitch).abs() < 0.03,
            "elevation settled: {pitch}"
        );
        assert_eq!(aim.yaw.sign, -1.0);
        assert_eq!(aim.pitch.sign, 1.0);
        assert!(!fired_off_target);
    }
}
