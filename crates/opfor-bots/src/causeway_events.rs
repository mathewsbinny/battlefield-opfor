//! The engine's navigation events for causeway (round CW13; causeway docs/07-bfbc2-runtime-events.md, CW-RE1).
//!
//! - **Destruction**: a listener on the server message manager's channel 0x23, registered the way DICE's AI
//!   registers its own (0x59E610): the message manager is `*(ServerGameContext::instance() 0x547BF0 + 0x18)`, its
//!   vtable +8 registers `(channel, listener)`; the listener's vtable +4 is `onMessage(channel, type, message,
//!   extra)` (thiscall, 16 bytes of arguments). No code is patched. Types: 0x10 a static model's part changed
//!   state, 0x11 a part-state list applied, 0x13 a model-group member's part changed, 0x14 an object destroyed.
//!   [`decode_message`] turns a message into [`PartReport`]s (read through [`MemRead`], so tests feed synthetic
//!   bytes); [`PartTable::cw_state`](crate::causeway_nav::PartTable::cw_state) turns them into causeway states.
//! - **Vehicles and seats**: [`VehicleTracker`] diffs what the host sees each tick (vehicles from the
//!   `ServerVehicleEntity` iterator and from players' controlled entities; seats from `ServerPlayer` +0xC5C vehicle
//!   and +0xC58 seat) into `SeatOccupancy` / `VehicleGone` events and stable vehicle entity ids.
//!
//! Status of each fact (doc 07): **observed** in the code unless marked; the inferred ones run behind a `[dev]`
//! switch and are listed for the live run in docs/dev/how-to/run-a-live-bot-test.md (`INF-*`).

use std::collections::{BTreeMap, BTreeSet};

use nemesis_nav::NavEvent;
use nemesis_proto::EntityId;

use crate::causeway_nav::PartTable;

/// The destruction channel.
pub const CHANNEL_DESTRUCTION: u32 = 0x23;
/// A static model's part changed health state (posted at 0x71EED2 by 0x71EC60).
pub const MSG_PART_STATE: u32 = 0x10;
/// A list of part states applied to a static model at once (0x70AD63).
pub const MSG_PART_LIST: u32 = 0x11;
/// A model-group member's part changed state (0x70FFC6).
pub const MSG_GROUP_PART: u32 = 0x13;
/// A static-model object destroyed (0x71F1AF).
pub const MSG_OBJECT_DESTROYED: u32 = 0x14;

/// The bake's tag on a model-group member's object reference (bc2-causeway `REF_GROUP_MEMBER`): the bake keys a
/// member as `tag | member Enumeration`, a placed object by its bare `Enumeration`. Type 0x13 reports carry the bare
/// member id, so the host adds the tag (live check, round BOT-MOVE1: all 25 member ids MP_005 reported during the
/// load match bake references once tagged, none untagged).
pub const REF_GROUP_MEMBER: u32 = 0x4000_0000;
/// `ServerGameContext::instance()`.
pub const SERVER_GAME_CONTEXT_INSTANCE: usize = 0x0054_7BF0;
/// Context offset of the server message manager.
pub const CTX_MESSAGE_MANAGER: usize = 0x18;
/// Message manager vtable slot: `register(channel, listener)`.
pub const MM_REGISTER_SLOT: usize = 0x08;
/// `ServerVehicleEntity`'s TypeInfo (research: the class 0x728260 queries through 0x4FE190).
pub const SERVER_VEHICLE_TYPEINFO: usize = 0x01BF_2400;
/// `ServerPlayer` +0xC5C: the vehicle while seated (observed, doc 07 7.4).
pub const PLAYER_SEATED_VEHICLE: usize = 0xC5C;
/// `ServerPlayer` +0xC58: the seat while seated.
pub const PLAYER_SEATED_SEAT: usize = 0xC58;

/// Reads the game's memory (fault-guarded in the host; a byte buffer in tests).
pub trait MemRead {
    fn u32(&self, addr: usize) -> Option<u32>;
    fn u8(&self, addr: usize) -> Option<u8>;
    fn f32(&self, addr: usize) -> Option<f32> {
        self.u32(addr).map(f32::from_bits)
    }
    fn ptr(&self, addr: usize) -> Option<usize> {
        self.u32(addr)
            .map(|v| v as usize)
            .filter(|&p| crate::ptr::is_user_ptr(p))
    }
}

/// What a channel-0x23 message reported about one part (or a whole object).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PartReport {
    /// A part's state: object reference (entity +8 / member id), part ordinal, destroyed flag, and the game's state
    /// index when read from the component (`[dev] causeway_state_from_component`).
    Part {
        object: u32,
        part: u16,
        destroyed: bool,
        game_index: Option<i8>,
        kind: u32,
    },
    /// Every counted part of the object is gone (type 0x14).
    Object { object: u32 },
}

/// Decoding options (the inferred reads).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct DecodeOptions {
    /// Read the state index from the part component: object entity +0x50 part list (pointer array, INF-3) [index
    /// = part] -> component +0x40 (signed byte, observed write at 0x6F3051).
    pub state_from_component: bool,
}

/// Decodes one channel-0x23 message (payload offsets per doc 07 7.1's table).
pub fn decode_message(mem: &dyn MemRead, ty: u32, msg: usize, opts: DecodeOptions) -> Vec<PartReport> {
    let mut out = Vec::new();
    match ty {
        MSG_PART_STATE => {
            // +0x28 part index, +0x50 the object entity, +0x60 new health (0 = destroyed). Object id: entity +8 (INF-1).
            let Some(part) = mem.u32(msg + 0x28) else {
                return out;
            };
            let Some(entity) = mem.ptr(msg + 0x50) else {
                return out;
            };
            let Some(object) = mem.u32(entity + 8) else {
                return out;
            };
            let health = mem.f32(msg + 0x60).unwrap_or(1.0);
            let game_index = if opts.state_from_component {
                mem.ptr(entity + 0x50)
                    .and_then(|list| mem.ptr(list + 4 * part as usize))
                    .and_then(|comp| mem.u8(comp + 0x40))
                    .map(|b| b as i8)
            } else {
                None
            };
            out.push(PartReport::Part {
                object,
                part: part.min(u32::from(u16::MAX)) as u16,
                destroyed: health <= 0.0,
                game_index,
                kind: ty,
            });
        }
        MSG_PART_LIST => {
            // +0x28 object id, +0x2C part index, +0x50 destroyed (byte).
            if let (Some(object), Some(part), Some(d)) = (mem.u32(msg + 0x28), mem.u32(msg + 0x2C), mem.u8(msg + 0x50))
            {
                out.push(PartReport::Part {
                    object,
                    part: part.min(u32::from(u16::MAX)) as u16,
                    destroyed: d != 0,
                    game_index: None,
                    kind: ty,
                });
            }
        }
        MSG_GROUP_PART => {
            // +0x28 member's object id (INF-2: the member's SpawnDatas Enumeration), +0x2C part, +0x60 destroyed.
            if let (Some(object), Some(part), Some(d)) = (mem.u32(msg + 0x28), mem.u32(msg + 0x2C), mem.u8(msg + 0x60))
            {
                out.push(PartReport::Part {
                    object: if object < REF_GROUP_MEMBER {
                        REF_GROUP_MEMBER | object
                    } else {
                        object
                    },
                    part: part.min(u32::from(u16::MAX)) as u16,
                    destroyed: d != 0,
                    game_index: None,
                    kind: ty,
                });
            }
        }
        MSG_OBJECT_DESTROYED => {
            // Built by 0x6F59D0: +0x2C the object entity; id entity +8 (INF-1).
            if let Some(entity) = mem.ptr(msg + 0x2C)
                && let Some(object) = mem.u32(entity + 8)
            {
                out.push(PartReport::Object { object });
            }
        }
        _ => {}
    }
    out
}

/// Counters of the destruction feed (logged; the live run's evidence).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeedCounters {
    pub messages: u64,
    pub part_events: u64,
    pub object_events: u64,
    /// Reports for objects the level's graph does not know (INF-1 fails if this dominates).
    pub unknown_objects: u64,
    /// Damaged multi-state parts without a state index (`causeway_state_from_component` off).
    pub ambiguous: u64,
}

/// Turns part reports into causeway nav events with the level's part table.
pub fn reports_to_events(reports: &[PartReport], parts: &PartTable, c: &mut FeedCounters) -> Vec<NavEvent> {
    let mut out = Vec::new();
    for r in reports {
        match *r {
            PartReport::Part {
                object,
                part,
                destroyed,
                game_index,
                ..
            } => {
                if !parts.knows_object(object) {
                    c.unknown_objects += 1;
                    continue;
                }
                match parts.cw_state(object, part, game_index, destroyed) {
                    Some(state) => {
                        c.part_events += 1;
                        out.push(NavEvent::PartState { object, part, state });
                    }
                    None if parts.state_count(object, part).is_none() => c.unknown_objects += 1,
                    None => c.ambiguous += 1,
                }
            }
            PartReport::Object { object } => {
                if parts.knows_object(object) {
                    c.object_events += 1;
                    out.push(NavEvent::ObjectCollapsed { object });
                } else {
                    c.unknown_objects += 1;
                }
            }
        }
    }
    out
}

/// One vehicle the host saw this tick.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleSighting {
    /// The engine entity (its address: stable while it lives).
    pub ptr: usize,
    pub name_sid: String,
    pub team: u16,
    /// Frostbite world matrix (row-major).
    pub matrix: [f32; 16],
    pub alive: bool,
}

/// A vehicle the tracker knows.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackedVehicle {
    pub entity: EntityId,
    pub ptr: usize,
    pub name_sid: String,
    pub team: u16,
    pub matrix: [f32; 16],
    pub prev_pos: Option<[f32; 3]>,
    pub alive: bool,
    /// Seat -> occupant player id.
    pub seats: BTreeMap<u8, u32>,
    pub registered: bool,
}

/// What changed this tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackerTick {
    pub events: Vec<NavEvent>,
    /// Vehicles first seen (to register with the bridge).
    pub new: Vec<EntityId>,
    /// Vehicles gone this tick.
    pub gone: Vec<EntityId>,
}

/// Vehicle ids start here (players use their player id, far below).
pub const VEHICLE_ID_BASE: u32 = 0x0001_0000;

/// Tracks vehicles and seat occupancy across ticks.
#[derive(Clone, Debug, Default)]
pub struct VehicleTracker {
    by_ptr: BTreeMap<usize, u32>,
    vehicles: BTreeMap<u32, TrackedVehicle>,
    next: u32,
    seen: BTreeSet<usize>,
    seats_now: BTreeMap<(usize, u8), u32>,
    /// Vehicles dropped by [`VehicleTracker::new_level`], reported gone at the next [`VehicleTracker::end_tick`].
    dropped: Vec<EntityId>,
}

impl VehicleTracker {
    /// A vehicle seen this tick (from the iterator or a player's controlled entity).
    pub fn see(&mut self, s: VehicleSighting) {
        self.seen.insert(s.ptr);
        let id = match self.by_ptr.get(&s.ptr) {
            Some(&id) => id,
            None => {
                let id = VEHICLE_ID_BASE + self.next;
                self.next += 1;
                self.by_ptr.insert(s.ptr, id);
                self.vehicles.insert(
                    id,
                    TrackedVehicle {
                        entity: EntityId::new(id, 0),
                        ptr: s.ptr,
                        name_sid: s.name_sid.clone(),
                        team: s.team,
                        matrix: s.matrix,
                        prev_pos: None,
                        alive: s.alive,
                        seats: BTreeMap::new(),
                        registered: false,
                    },
                );
                id
            }
        };
        if let Some(v) = self.vehicles.get_mut(&id) {
            v.prev_pos = Some([v.matrix[12], v.matrix[13], v.matrix[14]]);
            v.matrix = s.matrix;
            v.alive = s.alive;
            if s.team != 0 {
                v.team = s.team;
            }
        }
    }

    /// A player seated this tick (`ServerPlayer` +0xC5C vehicle, +0xC58 seat).
    pub fn seat(&mut self, vehicle_ptr: usize, seat: u8, player: u32) {
        self.seats_now.insert((vehicle_ptr, seat), player);
    }

    /// The tracker's entity for a vehicle address.
    #[cfg(test)]
    pub fn entity_of(&self, ptr: usize) -> Option<EntityId> {
        self.by_ptr.get(&ptr).map(|&id| EntityId::new(id, 0))
    }

    /// The engine address of a tracked vehicle.
    pub fn ptr_of(&self, entity: EntityId) -> Option<usize> {
        self.vehicles.get(&entity.index()).map(|v| v.ptr)
    }

    /// Marks a vehicle registered with the bridge.
    pub fn mark_registered(&mut self, entity: EntityId) {
        if let Some(v) = self.vehicles.get_mut(&entity.index()) {
            v.registered = true;
        }
    }

    /// Every tracked vehicle.
    pub fn vehicles(&self) -> impl Iterator<Item = &TrackedVehicle> {
        self.vehicles.values()
    }

    /// A new level (round STALE-PTR-1): every tracked vehicle's engine pointer belongs to the old level and is
    /// dropped now ([`VehicleTracker::ptr_of`] no longer names it; a vehicle at a reused address is a new one); the
    /// next [`VehicleTracker::end_tick`] reports them gone. Returns how many were dropped.
    pub fn new_level(&mut self) -> usize {
        let old = std::mem::take(&mut self.vehicles);
        self.dropped.extend(old.values().map(|v| v.entity));
        self.by_ptr.clear();
        self.seen.clear();
        self.seats_now.clear();
        old.len()
    }

    /// Ends the tick: seat changes, vehicles gone (not seen, or destroyed), new vehicles.
    pub fn end_tick(&mut self) -> TrackerTick {
        let mut t = TrackerTick::default();
        for vehicle in std::mem::take(&mut self.dropped) {
            t.events.push(NavEvent::VehicleGone { vehicle });
            t.gone.push(vehicle);
        }
        // Seats: occupants per tracked vehicle from this tick's player reports.
        let mut now: BTreeMap<u32, BTreeMap<u8, u32>> = BTreeMap::new();
        for (&(ptr, seat), &player) in &self.seats_now {
            if let Some(&id) = self.by_ptr.get(&ptr) {
                now.entry(id).or_default().insert(seat, player);
            }
        }
        for (&id, v) in &mut self.vehicles {
            if !v.registered {
                t.new.push(v.entity);
            }
            let cur = now.remove(&id).unwrap_or_default();
            for &seat in v.seats.keys() {
                if !cur.contains_key(&seat) {
                    t.events.push(NavEvent::SeatOccupancy {
                        vehicle: v.entity,
                        seat,
                        occupant: None,
                    });
                }
            }
            for (&seat, &p) in &cur {
                if v.seats.get(&seat) != Some(&p) {
                    t.events.push(NavEvent::SeatOccupancy {
                        vehicle: v.entity,
                        seat,
                        occupant: Some(EntityId::new(p, 0)),
                    });
                }
            }
            v.seats = cur;
        }
        // Gone: not seen this tick, or destroyed.
        let gone: Vec<u32> = self
            .vehicles
            .iter()
            .filter(|(_, v)| !self.seen.contains(&v.ptr) || !v.alive)
            .map(|(&id, _)| id)
            .collect();
        for id in gone {
            if let Some(v) = self.vehicles.remove(&id) {
                self.by_ptr.remove(&v.ptr);
                t.events.push(NavEvent::VehicleGone { vehicle: v.entity });
                t.gone.push(v.entity);
                t.new.retain(|e| *e != v.entity);
            }
        }
        self.seen.clear();
        self.seats_now.clear();
        t
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The live listener (32-bit host only)
// ---------------------------------------------------------------------------------------------------------------

#[cfg(target_arch = "x86")]
pub mod live {
    //! The channel-0x23 listener object and its registration.

    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::{CHANNEL_DESTRUCTION, DecodeOptions, MemRead, PartReport, decode_message};

    /// Fault-guarded reads of the game's memory.
    pub struct GameMem;

    impl MemRead for GameMem {
        fn u32(&self, addr: usize) -> Option<u32> {
            if !crate::ptr::is_user_ptr(addr) {
                return None;
            }
            let mut v = 0u32;
            let ok = crate::host::seh::call(
                || {
                    v = unsafe { std::ptr::read_unaligned(addr as *const u32) };
                    1
                },
                None,
            )
            .unwrap_or(0);
            (ok != 0).then_some(v)
        }
        fn u8(&self, addr: usize) -> Option<u8> {
            if !crate::ptr::is_user_ptr(addr) {
                return None;
            }
            let mut v = 0u8;
            let ok = crate::host::seh::call(
                || {
                    v = unsafe { *(addr as *const u8) };
                    1
                },
                None,
            )
            .unwrap_or(0);
            (ok != 0).then_some(v)
        }
    }

    static QUEUE: Mutex<Vec<PartReport>> = Mutex::new(Vec::new());
    static RAW_LOG: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
    static STATE_FROM_COMPONENT: AtomicBool = AtomicBool::new(false);
    static LOG_RAW: AtomicBool = AtomicBool::new(false);
    static REGISTERED_WITH: AtomicUsize = AtomicUsize::new(0);
    static MESSAGES: AtomicUsize = AtomicUsize::new(0);

    /// The listener: an object whose first word is its vtable; slot +4 is `onMessage`.
    #[repr(C)]
    struct Listener {
        vtable: *const VTable,
    }

    // SAFETY: a constant object (a pointer to a constant table) the game's thread only reads.
    unsafe impl Sync for Listener {}

    /// Slot 0 is taken as MSVC's scalar deleting destructor (one flags argument; INF-4: never seen called), slot 4
    /// `onMessage`, slot 8 the listener's priority: `register` (0x426E70) calls it with no arguments before it takes
    /// the manager's lock and keys the listener by it (DICE's AI listener, vtable 0x1419CD0, has 0x40D140 there,
    /// returning 100). cw13-live: a one-argument thiscall no-op in that slot popped 4 bytes too many, the
    /// registration faulted inside the manager's lock and the level load stalled.
    #[repr(C)]
    struct VTable {
        destroy: unsafe extern "thiscall" fn(*const Listener, u32),
        on_message: unsafe extern "thiscall" fn(*const Listener, u32, u32, usize, usize),
        priority: unsafe extern "thiscall" fn(*const Listener) -> u32,
        spare: unsafe extern "thiscall" fn(*const Listener, u32),
    }

    unsafe extern "thiscall" fn destroy(_this: *const Listener, _flags: u32) {}

    /// DICE's AI listener's priority (0x40D140).
    unsafe extern "thiscall" fn priority(_this: *const Listener) -> u32 {
        100
    }

    /// `onMessage(channel, type, message, extra)`: decode at once (the message may not outlive the call) and queue.
    unsafe extern "thiscall" fn on_message(_this: *const Listener, channel: u32, ty: u32, msg: usize, _extra: usize) {
        if channel != CHANNEL_DESTRUCTION {
            return;
        }
        MESSAGES.fetch_add(1, Ordering::Relaxed);
        let opts = DecodeOptions {
            state_from_component: STATE_FROM_COMPONENT.load(Ordering::Relaxed),
        };
        let reports = decode_message(&GameMem, ty, msg, opts);
        if LOG_RAW.load(Ordering::Relaxed)
            && let Ok(mut l) = RAW_LOG.try_lock()
            && l.len() < 4096
        {
            l.push((ty, msg as u32));
        }
        if !reports.is_empty()
            && let Ok(mut q) = QUEUE.lock()
        {
            q.extend(reports);
        }
    }

    static VTABLE: VTable = VTable {
        destroy,
        on_message,
        priority,
        spare: destroy,
    };
    static LISTENER: Listener = Listener { vtable: &VTABLE };

    /// The current server message manager, if a server context is up.
    fn message_manager() -> usize {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(super::SERVER_GAME_CONTEXT_INSTANCE) };
        let mut mm = 0usize;
        let _ = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if crate::ptr::is_user_ptr(ctx) {
                    mm = GameMem.ptr(ctx + super::CTX_MESSAGE_MANAGER).unwrap_or(0);
                }
                1
            },
            None,
        );
        mm
    }

    /// Registers the listener on channel 0x23 of the current server's message manager (once per manager: a new
    /// level's server gets it again). Returns the manager when it registered now.
    pub fn ensure_registered(state_from_component: bool, log_raw: bool) -> Option<usize> {
        STATE_FROM_COMPONENT.store(state_from_component, Ordering::Relaxed);
        LOG_RAW.store(log_raw, Ordering::Relaxed);
        let mm = message_manager();
        if mm == 0 || REGISTERED_WITH.load(Ordering::Relaxed) == mm {
            return None;
        }
        // cw13-live diagnostics: each manager's first attempt is logged
        static DIAG_MM: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let first = DIAG_MM.swap(mm, Ordering::Relaxed) != mm;
        let Some(vt) = GameMem.ptr(mm) else {
            if first {
                crate::host::log_line(&format!(
                    "causeway: listener: manager {mm:#010X} has no readable vtable"
                ));
            }
            return None;
        };
        let Some(reg) = GameMem.u32(vt + super::MM_REGISTER_SLOT).map(|r| r as usize) else {
            if first {
                crate::host::log_line(&format!(
                    "causeway: listener: manager {mm:#010X} vtable {vt:#010X} slot unreadable"
                ));
            }
            return None;
        };
        if first {
            crate::host::log_line(&format!(
                "causeway: listener: manager {mm:#010X} vtable {vt:#010X} register slot -> {reg:#010X}"
            ));
        }
        if !(0x0040_0000..=0x01D2_0000).contains(&reg) {
            return None;
        }
        type RegisterFn = unsafe extern "thiscall" fn(usize, u32, usize);
        let f: RegisterFn = unsafe { std::mem::transmute(reg) };
        let listener = std::ptr::addr_of!(LISTENER);
        let ok = crate::host::seh::call(
            || {
                unsafe { f(mm, CHANNEL_DESTRUCTION, listener as usize) };
                1
            },
            None,
        )
        .unwrap_or(0);
        if ok == 0 {
            // never call it again on this manager: a fault inside its lock leaves the lock held
            REGISTERED_WITH.store(mm, Ordering::Relaxed);
            crate::host::log_line(&format!(
                "causeway: listener: register call on {mm:#010X} faulted; not retried"
            ));
            return None;
        }
        (ok != 0).then(|| {
            REGISTERED_WITH.store(mm, Ordering::Relaxed);
            mm
        })
    }

    /// The reports queued since the last call.
    pub fn drain() -> Vec<PartReport> {
        QUEUE.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
    }

    /// The raw `(type, message)` pairs seen since the last call (`causeway_event_log`).
    pub fn drain_raw() -> Vec<(u32, u32)> {
        RAW_LOG.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default()
    }

    /// Messages seen on channel 0x23.
    pub fn messages() -> usize {
        MESSAGES.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sparse little-endian memory.
    #[derive(Default)]
    struct Mem(BTreeMap<usize, u8>);

    impl Mem {
        fn put32(&mut self, a: usize, v: u32) {
            for (i, b) in v.to_le_bytes().into_iter().enumerate() {
                self.0.insert(a + i, b);
            }
        }
        fn put8(&mut self, a: usize, v: u8) {
            self.0.insert(a, v);
        }
    }

    impl MemRead for Mem {
        fn u32(&self, a: usize) -> Option<u32> {
            let mut b = [0u8; 4];
            for (i, x) in b.iter_mut().enumerate() {
                *x = *self.0.get(&(a + i))?;
            }
            Some(u32::from_le_bytes(b))
        }
        fn u8(&self, a: usize) -> Option<u8> {
            self.0.get(&a).copied()
        }
    }

    const MSG: usize = 0x0200_0000;
    const ENT: usize = 0x0300_0000;

    fn part_state_msg(m: &mut Mem, object: u32, part: u32, health: f32) {
        m.put32(MSG + 0x28, part);
        m.put32(MSG + 0x50, ENT as u32);
        m.put32(MSG + 0x60, health.to_bits());
        m.put32(ENT + 8, object);
    }

    #[test]
    fn decodes_the_four_message_types() {
        let mut m = Mem::default();
        part_state_msg(&mut m, 200, 1, 0.0);
        let r = decode_message(&m, MSG_PART_STATE, MSG, DecodeOptions::default());
        assert_eq!(
            r,
            vec![PartReport::Part {
                object: 200,
                part: 1,
                destroyed: true,
                game_index: None,
                kind: MSG_PART_STATE
            }]
        );
        // The state index from the component (entity +0x50 list, component +0x40).
        let list = 0x0400_0000usize;
        let comp = 0x0500_0000usize;
        m.put32(ENT + 0x50, list as u32);
        m.put32(list + 4, comp as u32);
        m.put8(comp + 0x40, 0);
        let r = decode_message(
            &m,
            MSG_PART_STATE,
            MSG,
            DecodeOptions {
                state_from_component: true,
            },
        );
        assert!(matches!(
            r[0],
            PartReport::Part {
                game_index: Some(0),
                ..
            }
        ));

        let mut g = Mem::default();
        g.put32(MSG + 0x28, 77);
        g.put32(MSG + 0x2C, 3);
        g.put8(MSG + 0x60, 1);
        let r = decode_message(&g, MSG_GROUP_PART, MSG, DecodeOptions::default());
        assert!(matches!(
            r[0],
            PartReport::Part {
                object: 0x4000_004D,
                part: 3,
                destroyed: true,
                ..
            }
        ));

        let mut l = Mem::default();
        l.put32(MSG + 0x28, 78);
        l.put32(MSG + 0x2C, 0);
        l.put8(MSG + 0x50, 0);
        let r = decode_message(&l, MSG_PART_LIST, MSG, DecodeOptions::default());
        assert!(matches!(
            r[0],
            PartReport::Part {
                object: 78,
                part: 0,
                destroyed: false,
                ..
            }
        ));

        let mut o = Mem::default();
        o.put32(MSG + 0x2C, ENT as u32);
        o.put32(ENT + 8, 200);
        assert_eq!(
            decode_message(&o, MSG_OBJECT_DESTROYED, MSG, DecodeOptions::default()),
            vec![PartReport::Object { object: 200 }]
        );
        // Unreadable or other types: nothing.
        assert!(decode_message(&Mem::default(), MSG_PART_STATE, MSG, DecodeOptions::default()).is_empty());
        assert!(decode_message(&o, 0x12, MSG, DecodeOptions::default()).is_empty());
    }

    #[test]
    fn seats_and_vehicles_become_nav_events() {
        let mut t = VehicleTracker::default();
        let mut m = [0.0f32; 16];
        m[0] = 1.0;
        m[12] = 5.0;
        let jeep = |alive| VehicleSighting {
            ptr: 0x0700_0000,
            name_sid: "HMMWV".into(),
            team: 1,
            matrix: m,
            alive,
        };
        t.see(jeep(true));
        let first = t.end_tick();
        assert_eq!(first.new.len(), 1);
        let v = first.new[0];
        assert!(first.events.is_empty());
        t.mark_registered(v);
        // A player gets in (seat 0), another in seat 2; one leaves; the jeep is destroyed.
        t.see(jeep(true));
        t.seat(0x0700_0000, 0, 3);
        t.seat(0x0700_0000, 2, 4);
        let e = t.end_tick().events;
        assert_eq!(e.len(), 2);
        assert!(e.contains(&NavEvent::SeatOccupancy {
            vehicle: v,
            seat: 0,
            occupant: Some(EntityId::new(3, 0))
        }));
        t.see(jeep(true));
        t.seat(0x0700_0000, 0, 3);
        assert_eq!(
            t.end_tick().events,
            vec![NavEvent::SeatOccupancy {
                vehicle: v,
                seat: 2,
                occupant: None
            }]
        );
        t.see(jeep(false));
        let last = t.end_tick();
        assert!(last.events.contains(&NavEvent::VehicleGone { vehicle: v }));
        assert_eq!(last.gone, vec![v]);
        assert!(t.entity_of(0x0700_0000).is_none());
        // Not seen at all: gone too.
        t.see(VehicleSighting {
            ptr: 0x0800_0000,
            name_sid: "T90".into(),
            team: 2,
            matrix: m,
            alive: true,
        });
        let n = t.end_tick().new[0];
        t.mark_registered(n);
        assert_eq!(t.end_tick().events, vec![NavEvent::VehicleGone { vehicle: n }]);
    }

    /// Round STALE-PTR-1: a new level drops every vehicle pointer at once; a vehicle at a reused address on the new
    /// level is a new vehicle (a new id), never the old one.
    #[test]
    fn a_new_level_drops_every_vehicle_pointer_and_reports_them_gone() {
        let mut t = VehicleTracker::default();
        let m = [0.0f32; 16];
        let at = |ptr, sid: &str| VehicleSighting {
            ptr,
            name_sid: sid.into(),
            team: 1,
            matrix: m,
            alive: true,
        };
        t.see(at(0x0700_0000, "HMMWV"));
        t.seat(0x0700_0000, 0, 3);
        let old = t.end_tick().new[0];
        t.mark_registered(old);
        assert_eq!(t.ptr_of(old), Some(0x0700_0000));
        assert_eq!(t.new_level(), 1);
        assert_eq!(t.ptr_of(old), None, "no level-1 pointer after the level change");
        // level 2: another vehicle lands at the same address
        t.see(at(0x0700_0000, "BMP2"));
        let tick = t.end_tick();
        assert!(tick.events.contains(&NavEvent::VehicleGone { vehicle: old }));
        assert_eq!(tick.gone, vec![old]);
        assert_eq!(tick.new.len(), 1);
        assert_ne!(tick.new[0], old);
        assert_eq!(t.ptr_of(tick.new[0]), Some(0x0700_0000));
        t.mark_registered(tick.new[0]);
        t.see(at(0x0700_0000, "BMP2"));
        assert!(t.end_tick().gone.is_empty(), "reported once");
    }
}
