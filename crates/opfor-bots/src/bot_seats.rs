//! Bots in vehicle seats (round BOT-LIVE1, task BOT-07: the seat path, land vehicles, stationary guns).
//!
//! The server decides every seat change inside the player input update 0x578920 (BOT-07-RE): on foot it runs the
//! entry query and, while ChangeVehicle is held and the seat cooldown `+0xD58` is spent, seats the player through
//! `enterEntry` 0x5725E0; in a seat a ChangeVehicle edge exits (0x56D480), ChangeEntry / SelectEntry0-7 switch
//! (0x564870 / 0x564960). A human's network frame calls 0x578920; nothing calls it for the host's virtual bots,
//! whose soldier is single-stepped (vt+0x10C true), so the host makes the same call (F1). Rulings:
//!
//! - **F1 first** (U1): bots board by DICE's rules: reach the entry, face it, hold ChangeVehicle. The direct calls
//!   (F2: vt+0x104 then 0x5725E0, 0x564960, 0x56D480) choose a seat other than the first free one, and stand in
//!   when a native press has not seated the bot within [`NATIVE_WAIT_S`]; they keep a reach rule
//!   ([`in_reach`]: within the seat's `EntryRadius` + [`REACH_SLACK_M`] of its entry point), so a direct entry is
//!   never a teleport.
//! - **DICE's per-seat AI flags** (U3): a seat whose `AIData` says `Forbidden`, a remote seat (the BF1943 bombers)
//!   and a seat closed to humans (`+0x111`: the engine's test for our non-AI bots) are never a bot's.
//! - **Seat takeover** (the user, 2026-12-05): a human may take any seat a bot holds (driver, pilot, gunner,
//!   passenger). The bot moves to a free seat of the same vehicle, or gets out by DICE's exit rules (0x56D480 with
//!   force 0); then the human is seated. On by default; `[dev] bot_seat_takeover = false` turns it off.
//!
//! Layouts (BFBC2Game.exe 795745):
//!
//! | Where | What |
//! |---|---|
//! | vehicle `+0x90` / `+0x94` | the seat vector (begin, end); a seat's index in it is the game's seat number |
//! | vehicle `+0x3C` vt+0x04 | the vehicle's team (0: anyone's) |
//! | seat vt+0x08 | getType: 0x1BF2128 soldier seat (keeps the soldier's weapon), 0x1BF2080 remote seat |
//! | seat `+0xE8` | the occupant (a player) |
//! | seat `+0x110` / `+0x111` | refuses AI players / refuses human players |
//! | seat vt+0x54 / vt+0x50 | the entry box (min, max as two vec4) / the seat's world matrix: the entry point is the box centre through the matrix (0x69F7D0) |
//! | seat `+0x30` vt+0x58 | the seat's `EntryComponentData`: `EntryRadius` `+0xA0`, `EntryOrderNumber` `+0xB0`, `AIData` `+0xBC` |
//! | `AIData` (`ObjectData`) `+0x23` | `Forbidden` |
//! | player `+0xC5C` / `+0xC58` | the seated vehicle (0 on foot) / the seat |
//! | player `+0xC6C` / `+0xC68` | the controlled entity / its entry index |
//! | player `+0xD58` | seat cooldown (1 s after a change) |
//! | player `+0xC38` | the `EntryInput`: 0x61C3F0 (held) / 0x61C400 (pressed this frame), thiscall (eia) |
//!
//! Every game-memory read goes through [`crate::bot_squads::GameMemory`], every read-only virtual call through
//! [`SeatProbe`] and every state-changing call through [`SeatCalls`], so the logic runs in unit tests on synthetic
//! memory. The live implementations are `live::LiveSeats` (x86 only).

use crate::bot_squads::GameMemory;

pub const VEHICLE_SEATS_BEGIN: usize = 0x90;
pub const VEHICLE_SEATS_END: usize = 0x94;
pub const VEHICLE_TEAM_IFACE: usize = 0x3C;
pub const SEAT_OCCUPANT: usize = 0xE8;
pub const SEAT_DENY_AI: usize = 0x110;
pub const SEAT_DENY_HUMAN: usize = 0x111;
pub const SEAT_DATA_IFACE: usize = 0x30;
pub const ENTRY_DATA_RADIUS: usize = 0xA0;
pub const ENTRY_DATA_ORDER: usize = 0xB0;
pub const ENTRY_DATA_AIDATA: usize = 0xBC;
pub const OBJECT_DATA_FORBIDDEN: usize = 0x23;
/// `AIData.ForbiddenForHuman`: the seat test 0x697CF0 (through 0x6DE2B0) refuses every non-AI player, our bots
/// included (round BOT-16).
pub const OBJECT_DATA_FORBIDDEN_FOR_HUMAN: usize = 0x24;
/// `EntryComponentData.EntryClass`.
pub const ENTRY_DATA_CLASS: usize = 0xB8;
/// `EntryComponentData.IsShielded` (bool; round BOT-TARGET-DOMAIN-2).
pub const ENTRY_DATA_SHIELDED: usize = 0xE2;
/// `ObjectData.StrengthType` (u32 enum: 0 Infantry, 1 LightArmour, 2 HeavyArmour, 3 Helicopter).
pub const OBJECT_DATA_STRENGTH_TYPE: usize = 0x0C;
/// `ObjectData.HasExposedSoldier` (bool).
pub const OBJECT_DATA_EXPOSED_SOLDIER: usize = 0x22;
/// An entity's data (`LogicEntity + 0x0C`): for a vehicle its `VehicleEntityData`.
pub const ENTITY_DATA: usize = 0x0C;
/// `VehicleEntityData.MaxPlayersInVehicle` (-1: no cap).
pub const VEHICLE_DATA_MAX_PLAYERS: usize = 0x20C;
/// The vehicle's flags byte (`+0x26`): bit 3 set when it may be entered.
pub const VEHICLE_FLAGS: usize = 0x26;
/// The vehicle's lock mode (`+0xA0`): 1 admits only `EntryClass` 0 seats, 2 tests each seat (0x7B7AB0).
pub const VEHICLE_LOCK_MODE: usize = 0xA0;
/// `*(vehicle + 0xE0) + 6` (i16): anything but -1 refuses every entry.
pub const VEHICLE_ENTRY_BLOCK: usize = 0xE0;
pub const PLAYER_SEAT: usize = 0xC58;
pub const PLAYER_SEAT_VEHICLE: usize = 0xC5C;
pub const PLAYER_CONTROLLED_ENTRY: usize = 0xC68;
pub const PLAYER_SEAT_COOLDOWN: usize = 0xD58;
pub const PLAYER_ENTRY_INPUT: usize = 0xC38;

pub const TYPE_SOLDIER_SEAT: u32 = 0x01BF_2128;
pub const TYPE_REMOTE_SEAT: u32 = 0x01BF_2080;
pub const TYPE_SERVER_SOLDIER: u32 = 0x01BF_2390;

/// The player input update (thiscall on the player, float dt, ret 4).
pub const PLAYER_INPUT_UPDATE_FN: usize = 0x0057_8920;
/// `ServerPlayer::enterEntry` (thiscall on the player: vehicle, seat; ret 8).
pub const ENTER_ENTRY_FN: usize = 0x0057_25E0;
/// Switch to seat n (thiscall on the player: seat; ret 4; bool).
pub const SWITCH_SEAT_FN: usize = 0x0056_4960;
/// Exit (thiscall on the player: force; ret 4; bool).
pub const EXIT_ENTRY_FN: usize = 0x0056_D480;
/// `EntryInput` held / pressed this frame (thiscall on the `EntryInput`: eia; bool).
pub const INPUT_HELD_FN: usize = 0x0061_C3F0;
pub const INPUT_PRESSED_FN: usize = 0x0061_C400;
pub const VT_GET_TYPE: usize = 0x08;
pub const VT_SEAT_ENTRY_BOX: usize = 0x54;
pub const VT_SEAT_MATRIX: usize = 0x50;
pub const VT_ENTRY_DATA: usize = 0x58;
pub const VT_IS_ALLOWED_TO_ENTER: usize = 0x104;
pub const VT_SINGLE_STEPPED: usize = 0x10C;

pub const EIA_CHANGE_VEHICLE: i32 = 16;
pub const EIA_SELECT_ENTRY0: i32 = 18;

/// A native press that has not seated the bot after this long (seconds) hands over to the direct call.
pub const NATIVE_WAIT_S: f32 = 2.0;
/// The reach rule's slack over the seat's `EntryRadius`, metres.
pub const REACH_SLACK_M: f32 = 1.0;
/// Seconds between direct calls for one bot.
pub const DIRECT_EVERY_S: f32 = 1.0;
/// Seconds between ChangeVehicle edges in a seat.
pub const PRESS_EVERY_S: f32 = 0.5;
/// The most seats read per vehicle.
pub const MAX_SEATS: usize = 16;
/// The eye height over the soldier's origin the reach is measured from, metres.
pub const EYE_HEIGHT_M: f32 = 1.0;

/// Read-only virtual calls (live: SEH-guarded; tests: tables).
pub trait SeatProbe {
    /// The object's reflected type (vt+0x08).
    fn type_of(&self, obj: usize) -> Option<u32>;
    /// The seat's `EntryComponentData` ((seat + 0x30) vt+0x58).
    fn entry_data(&self, seat: usize) -> Option<usize>;
    /// The seat's entry point in the world (the entry box's centre through the seat's matrix).
    fn entry_point(&self, seat: usize) -> Option<[f32; 3]>;
    /// The vehicle's team ((vehicle + 0x3C) vt+0x04); 0: anyone's.
    fn team_of(&self, vehicle: usize) -> Option<u32>;
    /// The entity's vt+0x10C (soldier: single-stepped by input frames; vehicle: always false).
    fn single_stepped(&self, ent: usize) -> Option<bool>;
    /// Whether `eia` is held in the player's current input state (0x61C3F0).
    fn input_held(&self, player: usize, eia: i32) -> bool;
    /// Whether `eia` went down this frame (0x61C400).
    fn input_pressed(&self, player: usize, eia: i32) -> bool;
}

/// The game's state-changing seat calls (live: SEH-guarded on the server thread; tests: a recorder).
pub trait SeatCalls {
    /// vt+0x104: may `player` enter `seat` now (team, free, health, locks, caps).
    fn allowed(&mut self, vehicle: usize, player: usize, seat: u8) -> bool;
    /// 0x578920(player, dt): the player input update a human's network frame runs.
    fn input_update(&mut self, player: usize, dt: f32);
    /// 0x5725E0(player, vehicle, seat).
    fn enter(&mut self, player: usize, vehicle: usize, seat: u8);
    /// 0x564960(player, seat).
    fn switch_seat(&mut self, player: usize, seat: u8) -> bool;
    /// 0x56D480(player, force).
    fn exit(&mut self, player: usize, force: bool) -> bool;
}

/// What kind of seat (by the component's type).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SeatKind {
    /// Driver, pilot or gunner: the vehicle becomes the controlled entity.
    Player,
    /// A passenger who keeps his own weapon (the soldier stays controlled).
    Soldier,
    /// A remote seat (the BF1943 air-raid bombers).
    Remote,
}

/// One seat of a vehicle.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct SeatInfo {
    pub index: u8,
    pub ptr: usize,
    pub kind: SeatKind,
    /// The occupant player (0: free).
    pub occupant: usize,
    pub deny_ai: bool,
    pub deny_human: bool,
    pub entry_radius: f32,
    pub order: i32,
    /// `AIData.Forbidden`.
    pub ai_forbidden: bool,
    /// `AIData.ForbiddenForHuman` (refuses non-AI players, our bots included).
    pub human_forbidden: bool,
    /// `EntryClass` (-1 when it does not read).
    pub entry_class: i32,
    pub entry_point: Option<[f32; 3]>,
    /// `EntryComponentData.IsShielded` (round BOT-TARGET-DOMAIN-2; `None`: unread): false on an open seat (a
    /// Humvee's or a Cav's gun, a quad bike, a boat, a stationary MG), whose soldier small arms can hit.
    pub shielded: Option<bool>,
    /// The seat `AIData`'s `ObjectData.StrengthType` (DICE's class of the vehicle to the AI's weapons).
    pub strength_type: Option<u32>,
    /// The seat `AIData`'s `ObjectData.HasExposedSoldier`.
    pub exposed_soldier: Option<bool>,
}

/// What a soldier in this seat is to the other side's weapons (round BOT-TARGET-DOMAIN-2), by DICE's seat data: an
/// open seat (`IsShielded` false, or `HasExposedSoldier`) makes him a soldier, a rifleman's target; a shielded seat
/// the vehicle's `StrengthType` (light or heavy armour, helicopter); unread, the vehicle's domain. `None` on foot.
#[must_use]
pub fn seat_target_class(
    seat: Option<&SeatInfo>,
    domain: nemesis_proto::LocomotionDomain,
) -> Option<nemesis_ai::TargetClass> {
    use nemesis_ai::TargetClass;
    if let Some(s) = seat {
        if s.shielded == Some(false) || s.exposed_soldier == Some(true) {
            return Some(TargetClass::Infantry);
        }
        if let Some(c) = s
            .strength_type
            .and_then(TargetClass::from_dice)
            .filter(|c| c.is_vehicle())
        {
            return Some(c);
        }
    }
    (domain != nemesis_proto::LocomotionDomain::Foot).then(|| TargetClass::of_domain(domain))
}

impl SeatInfo {
    /// Never a bot's (U3): DICE's `Forbidden`, a remote seat, or closed to non-AI players.
    pub fn forbidden_for_bots(&self) -> bool {
        self.ai_forbidden || self.kind == SeatKind::Remote || self.deny_human || self.human_forbidden
    }

    /// A seat a human could hold.
    pub fn open_to_humans(&self) -> bool {
        self.kind != SeatKind::Remote && !self.deny_human
    }
}

fn read_f32(mem: &dyn GameMemory, addr: usize) -> Option<f32> {
    mem.read_u32(addr).map(f32::from_bits).filter(|v| v.is_finite())
}

fn ptr_ok(p: usize) -> bool {
    crate::ptr::is_user_ptr(p)
}

/// A vehicle's seat occupants by memory reads only (no engine calls): the cheap, safe test before
/// [`read_seats`], whose entry-point calls run engine code.
pub fn occupants(mem: &dyn GameMemory, vehicle: usize) -> Vec<usize> {
    let (Some(b), Some(e)) = (
        mem.read_u32(vehicle + VEHICLE_SEATS_BEGIN),
        mem.read_u32(vehicle + VEHICLE_SEATS_END),
    ) else {
        return Vec::new();
    };
    let (b, e) = (b as usize, e as usize);
    if !ptr_ok(b) || e < b || (e - b) % 4 != 0 {
        return Vec::new();
    }
    (0..((e - b) / 4).min(MAX_SEATS))
        .map(|i| {
            mem.read_u32(b + 4 * i)
                .map(|v| v as usize)
                .filter(|&p| ptr_ok(p))
                .and_then(|s| mem.read_u32(s + SEAT_OCCUPANT))
                .map_or(0, |v| v as usize)
        })
        .collect()
}

/// A vehicle's seats (at most [`MAX_SEATS`]; none when the vector does not read).
pub fn read_seats(mem: &dyn GameMemory, probe: &dyn SeatProbe, vehicle: usize) -> Vec<SeatInfo> {
    let (Some(b), Some(e)) = (
        mem.read_u32(vehicle + VEHICLE_SEATS_BEGIN),
        mem.read_u32(vehicle + VEHICLE_SEATS_END),
    ) else {
        return Vec::new();
    };
    let (b, e) = (b as usize, e as usize);
    if !ptr_ok(b) || e < b || (e - b) % 4 != 0 {
        return Vec::new();
    }
    let n = ((e - b) / 4).min(MAX_SEATS);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let Some(seat) = mem.read_u32(b + 4 * i).map(|v| v as usize).filter(|&p| ptr_ok(p)) else {
            continue;
        };
        let kind = match probe.type_of(seat) {
            Some(TYPE_SOLDIER_SEAT) => SeatKind::Soldier,
            Some(TYPE_REMOTE_SEAT) => SeatKind::Remote,
            _ => SeatKind::Player,
        };
        let data = probe.entry_data(seat).filter(|&d| ptr_ok(d));
        let ai_data = data
            .and_then(|d| mem.read_u32(d + ENTRY_DATA_AIDATA))
            .map(|v| v as usize)
            .filter(|&p| ptr_ok(p));
        out.push(SeatInfo {
            index: i as u8,
            ptr: seat,
            kind,
            occupant: mem.read_u32(seat + SEAT_OCCUPANT).map_or(0, |v| v as usize),
            deny_ai: mem.read_u8(seat + SEAT_DENY_AI).is_some_and(|v| v != 0),
            deny_human: mem.read_u8(seat + SEAT_DENY_HUMAN).is_some_and(|v| v != 0),
            entry_radius: data.and_then(|d| read_f32(mem, d + ENTRY_DATA_RADIUS)).unwrap_or(2.0),
            order: data
                .and_then(|d| mem.read_u32(d + ENTRY_DATA_ORDER))
                .map_or(-1, |v| v as i32),
            ai_forbidden: ai_data
                .and_then(|a| mem.read_u8(a + OBJECT_DATA_FORBIDDEN))
                .is_some_and(|v| v != 0),
            human_forbidden: ai_data
                .and_then(|a| mem.read_u8(a + OBJECT_DATA_FORBIDDEN_FOR_HUMAN))
                .is_some_and(|v| v != 0),
            entry_class: data
                .and_then(|d| mem.read_u32(d + ENTRY_DATA_CLASS))
                .map_or(-1, |v| v as i32),
            entry_point: probe.entry_point(seat),
            shielded: data.and_then(|d| mem.read_u8(d + ENTRY_DATA_SHIELDED)).map(|v| v != 0),
            strength_type: ai_data.and_then(|a| mem.read_u32(a + OBJECT_DATA_STRENGTH_TYPE)),
            exposed_soldier: ai_data
                .and_then(|a| mem.read_u8(a + OBJECT_DATA_EXPOSED_SOLDIER))
                .map(|v| v != 0),
        });
    }
    out
}

/// The vehicle's `MaxPlayersInVehicle` and how many of its seats are taken (`+0xE8` set), when it has a cap: the
/// last test of vt+0x104 (0x6A75D0) refuses every new entry once the taken seats reach the cap (round BOT-16).
pub fn seat_cap(mem: &dyn GameMemory, vehicle: usize, seats: &[SeatInfo]) -> Option<(i32, usize)> {
    let data = mem
        .read_u32(vehicle + ENTITY_DATA)
        .map(|v| v as usize)
        .filter(|&d| ptr_ok(d))?;
    let cap = mem.read_u32(data + VEHICLE_DATA_MAX_PLAYERS)? as i32;
    if cap < 0 {
        return None;
    }
    Some((cap, seats.iter().filter(|s| s.occupant != 0).count()))
}

/// Why vt+0x104 (0x6A75D0 -> 0x697CF0) refuses a non-AI player `seat` of `vehicle`, from the tests that read memory
/// (round BOT-16), in the game's order; the two tests that call the vehicle (its team, its health) are what is left
/// when none of these holds.
pub fn refusal_reason(mem: &dyn GameMemory, vehicle: usize, seats: &[SeatInfo], seat: u8) -> &'static str {
    let Some(s) = seats.get(usize::from(seat)) else {
        return "no such seat";
    };
    if s.occupant != 0 {
        return "occupied";
    }
    if s.human_forbidden {
        return "AIData.ForbiddenForHuman";
    }
    match mem.read_u32(vehicle + VEHICLE_LOCK_MODE) {
        Some(1) if s.entry_class != 0 => return "lock mode 1 (EntryClass not 0)",
        Some(2) => return "lock mode 2",
        _ => {}
    }
    if mem.read_u8(vehicle + VEHICLE_FLAGS).is_some_and(|f| f & 0x08 == 0) {
        return "vehicle not enterable (flags bit 3)";
    }
    if s.deny_human {
        return "seat closed to humans (+0x111)";
    }
    let blocked = mem
        .read_u32(vehicle + VEHICLE_ENTRY_BLOCK)
        .map(|v| v as usize)
        .filter(|&p| ptr_ok(p))
        .and_then(|p| mem.read_u32(p + 4))
        .is_some_and(|v| (v >> 16) as u16 != 0xFFFF);
    if blocked {
        return "entry blocked (+0xE0)";
    }
    if let Some((cap, taken)) = seat_cap(mem, vehicle, seats)
        && taken >= cap as usize
    {
        return "MaxPlayersInVehicle reached";
    }
    "team or health"
}

/// The player's seat: (vehicle, seat) from `+0xC5C` / `+0xC58`; `None` on foot. Every seat kind counts, the
/// soldier (passenger) seats included: the controlled entity's name misses those.
pub fn player_seat(mem: &dyn GameMemory, player: usize) -> Option<(usize, u8)> {
    let v = mem.read_u32(player + PLAYER_SEAT_VEHICLE)? as usize;
    if !ptr_ok(v) {
        return None;
    }
    let s = mem.read_u32(player + PLAYER_SEAT)?;
    (s < MAX_SEATS as u32).then_some((v, s as u8))
}

/// The player's seat cooldown (seconds; 0 when it does not read).
pub fn seat_cooldown(mem: &dyn GameMemory, player: usize) -> f32 {
    read_f32(mem, player + PLAYER_SEAT_COOLDOWN).unwrap_or(0.0)
}

/// F1: what the host runs for a bot after pushing its input state.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct F1Plan {
    /// Call 0x578920(player, dt): only for a single-stepped soldier (otherwise `ServerPlayer::update` already
    /// makes the call, and a second one would double the timers).
    pub input_update: bool,
    /// Call the controlled entity's vt+0x110 with this entry index: only for a soldier (a vehicle's is empty and
    /// a vehicle reads every occupant's input in its own pre-physics step).
    pub process_entry: Option<i32>,
}

/// The F1 decision from the controlled entity's type and vt+0x10C.
pub fn f1_plan(controlled_type: Option<u32>, single_stepped: Option<bool>, entry_index: i32) -> F1Plan {
    let soldier = controlled_type == Some(TYPE_SERVER_SOLDIER);
    F1Plan {
        input_update: soldier && single_stepped == Some(true),
        process_entry: soldier.then_some(entry_index.clamp(0, 31)),
    }
}

/// The reach rule: the soldier's eye (origin + [`EYE_HEIGHT_M`]) within the seat's `EntryRadius` +
/// [`REACH_SLACK_M`] of its entry point.
pub fn in_reach(soldier_pos: [f32; 3], entry_point: [f32; 3], entry_radius: f32) -> bool {
    let d = [
        entry_point[0] - soldier_pos[0],
        entry_point[1] - (soldier_pos[1] + EYE_HEIGHT_M),
        entry_point[2] - soldier_pos[2],
    ];
    let r = entry_radius.max(0.0) + REACH_SLACK_M;
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= r * r
}

/// The seat a native press would take for a bot: the first free seat it is allowed (0x68E7C0 takes the first that
/// vt+0x104 allows; the host's view of "allowed" here is free and not forbidden).
pub fn first_free_for_bot(seats: &[SeatInfo]) -> Option<u8> {
    seats
        .iter()
        .find(|s| s.occupant == 0 && !s.forbidden_for_bots())
        .map(|s| s.index)
}

/// What a bot wants of its seat.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SeatGoal {
    None,
    Mount { vehicle: usize, seat: u8 },
    Dismount,
}

/// The bot's situation this frame.
#[derive(Copy, Clone, Debug)]
pub struct SeatView<'a> {
    pub now_s: f32,
    pub me: usize,
    pub current: Option<(usize, u8)>,
    pub cooldown: f32,
    pub soldier_pos: Option<[f32; 3]>,
    /// The goal vehicle's seats (empty without one).
    pub seats: &'a [SeatInfo],
}

/// What the host does for the bot this frame.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SeatAct {
    None,
    /// Hold ChangeVehicle (on foot the game reads the level).
    HoldChangeVehicle,
    /// A ChangeVehicle edge (in a seat the game reads the press).
    PressChangeVehicle,
    Enter {
        vehicle: usize,
        seat: u8,
    },
    Switch {
        seat: u8,
    },
    Exit {
        force: bool,
    },
}

/// One logged step (`bot_veh` lines).
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct SeatEvent {
    pub kind: &'static str,
    pub path: &'static str,
    pub vehicle: usize,
    pub seat: u8,
    pub reason: &'static str,
}

/// A bot's seat state machine (see the module documentation).
#[derive(Clone, Debug)]
pub struct SeatDriver {
    goal: SeatGoal,
    native_since: Option<f32>,
    last_direct: f32,
    last_press: f32,
    reported: bool,
}

impl Default for SeatDriver {
    fn default() -> Self {
        Self {
            goal: SeatGoal::None,
            native_since: None,
            last_direct: f32::MIN,
            last_press: f32::MIN,
            reported: false,
        }
    }
}

impl SeatDriver {
    fn direct_due(&self, v: &SeatView<'_>) -> bool {
        v.cooldown <= 0.0 && v.now_s - self.last_direct >= DIRECT_EVERY_S
    }

    fn report(&mut self, e: SeatEvent) -> Option<SeatEvent> {
        if self.reported {
            None
        } else {
            self.reported = true;
            Some(e)
        }
    }

    /// One frame.
    pub fn step(&mut self, goal: SeatGoal, v: &SeatView<'_>) -> (SeatAct, Option<SeatEvent>) {
        if goal != self.goal {
            self.goal = goal;
            self.native_since = None;
            self.reported = false;
        }
        match goal {
            SeatGoal::None => (SeatAct::None, None),
            SeatGoal::Dismount => {
                let Some((vehicle, seat)) = v.current else {
                    let e = self.report(SeatEvent {
                        kind: "left",
                        path: "",
                        vehicle: 0,
                        seat: 0,
                        reason: "",
                    });
                    return (SeatAct::None, e);
                };
                let t0 = *self.native_since.get_or_insert(v.now_s);
                if v.now_s - t0 < NATIVE_WAIT_S {
                    if v.now_s - self.last_press >= PRESS_EVERY_S {
                        self.last_press = v.now_s;
                        return (SeatAct::PressChangeVehicle, None);
                    }
                    return (SeatAct::None, None);
                }
                if self.direct_due(v) {
                    self.last_direct = v.now_s;
                    let e = SeatEvent {
                        kind: "exit",
                        path: "direct",
                        vehicle,
                        seat,
                        reason: "native fallback",
                    };
                    return (SeatAct::Exit { force: false }, Some(e));
                }
                (SeatAct::None, None)
            }
            SeatGoal::Mount { vehicle, seat } => {
                match v.current {
                    Some((cv, cs)) if cv == vehicle && cs == seat => {
                        let e = self.report(SeatEvent {
                            kind: "seated",
                            path: "",
                            vehicle,
                            seat,
                            reason: "",
                        });
                        return (SeatAct::None, e);
                    }
                    Some((cv, _)) if cv == vehicle => {
                        let ok = v
                            .seats
                            .get(seat as usize)
                            .is_some_and(|s| s.occupant == 0 && !s.forbidden_for_bots());
                        if ok && self.direct_due(v) {
                            self.last_direct = v.now_s;
                            let e = SeatEvent {
                                kind: "switch",
                                path: "direct",
                                vehicle,
                                seat,
                                reason: "seat choice",
                            };
                            return (SeatAct::Switch { seat }, Some(e));
                        }
                        return (SeatAct::None, None);
                    }
                    Some(_) => {
                        // In another vehicle: out first.
                        if v.now_s - self.last_press >= PRESS_EVERY_S {
                            self.last_press = v.now_s;
                            return (SeatAct::PressChangeVehicle, None);
                        }
                        return (SeatAct::None, None);
                    }
                    None => {}
                }
                let Some(s) = v.seats.get(seat as usize).copied() else {
                    let e = self.report(SeatEvent {
                        kind: "refused",
                        path: "",
                        vehicle,
                        seat,
                        reason: "no such seat",
                    });
                    return (SeatAct::None, e);
                };
                if s.forbidden_for_bots() {
                    let e = self.report(SeatEvent {
                        kind: "refused",
                        path: "",
                        vehicle,
                        seat,
                        reason: "forbidden",
                    });
                    return (SeatAct::None, e);
                }
                if s.occupant != 0 && s.occupant != v.me {
                    return (SeatAct::None, None);
                }
                let reach = match (v.soldier_pos, s.entry_point) {
                    (Some(p), Some(ep)) => in_reach(p, ep, s.entry_radius),
                    _ => false,
                };
                if !reach {
                    self.native_since = None;
                    return (SeatAct::None, None);
                }
                let native = first_free_for_bot(v.seats) == Some(seat);
                let t0 = *self.native_since.get_or_insert(v.now_s);
                if native && v.now_s - t0 < NATIVE_WAIT_S {
                    return (SeatAct::HoldChangeVehicle, None);
                }
                if self.direct_due(v) {
                    self.last_direct = v.now_s;
                    let reason = if native { "native fallback" } else { "seat choice" };
                    let e = SeatEvent {
                        kind: "enter",
                        path: "direct",
                        vehicle,
                        seat,
                        reason,
                    };
                    return (SeatAct::Enter { vehicle, seat }, Some(e));
                }
                (SeatAct::None, None)
            }
        }
    }
}

/// A takeover: the bot in `seat` gives it up (to `bot_to`, or out when `None`), then the human gets it.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Takeover {
    pub vehicle: usize,
    pub seat: u8,
    pub bot: usize,
    pub bot_to: Option<u8>,
}

/// The free seat a displaced bot moves to: the first free one it is allowed, other than `taken`.
fn bot_refuge(seats: &[SeatInfo], taken: u8) -> Option<u8> {
    seats
        .iter()
        .find(|s| s.index != taken && s.occupant == 0 && !s.forbidden_for_bots())
        .map(|s| s.index)
}

/// A human on foot holding ChangeVehicle within reach of one of `seats`' entry points: the seat the game would
/// give a human (the first seat open to humans) when a bot holds it. A free first seat needs no takeover (the game
/// seats the human there itself).
pub fn takeover_on_foot(
    vehicle: usize,
    seats: &[SeatInfo],
    human_pos: [f32; 3],
    is_bot: &dyn Fn(usize) -> bool,
) -> Option<Takeover> {
    let near = seats
        .iter()
        .any(|s| s.entry_point.is_some_and(|ep| in_reach(human_pos, ep, s.entry_radius)));
    if !near {
        return None;
    }
    let first = seats
        .iter()
        .find(|s| s.open_to_humans() && (s.occupant == 0 || is_bot(s.occupant)))?;
    if first.occupant == 0 {
        return None;
    }
    Some(Takeover {
        vehicle,
        seat: first.index,
        bot: first.occupant,
        bot_to: bot_refuge(seats, first.index),
    })
}

/// A seated human pressing SelectEntry `seat` of their own vehicle, which a bot holds.
pub fn takeover_select(
    vehicle: usize,
    seats: &[SeatInfo],
    seat: u8,
    is_bot: &dyn Fn(usize) -> bool,
) -> Option<Takeover> {
    let s = seats.get(seat as usize)?;
    if !s.open_to_humans() || s.occupant == 0 || !is_bot(s.occupant) {
        return None;
    }
    Some(Takeover {
        vehicle,
        seat,
        bot: s.occupant,
        bot_to: bot_refuge(seats, seat),
    })
}

/// Carries out a takeover: the bot moves or gets out (DICE's exit rules: force 0), then the human enters (on foot)
/// or switches (seated). Returns the outcome for the log.
pub fn run_takeover(calls: &mut dyn SeatCalls, t: &Takeover, human: usize, human_seated: bool) -> &'static str {
    let freed = match t.bot_to {
        Some(to) => calls.switch_seat(t.bot, to),
        None => calls.exit(t.bot, false),
    };
    if !freed {
        return if t.bot_to.is_some() {
            "bot could not move"
        } else {
            "bot may not get out here"
        };
    }
    if human_seated {
        if calls.switch_seat(human, t.seat) {
            "taken"
        } else {
            "human switch refused"
        }
    } else if calls.allowed(t.vehicle, human, t.seat) {
        calls.enter(human, t.vehicle, t.seat);
        "taken"
    } else {
        "human entry refused"
    }
}

/// Whether a vehicle the scan found is a stationary gun (an emplacement): one seat, not a vehicle the planner
/// knows, not the UAV or a mortar.
pub fn is_emplacement(name_sid: &str, seat_count: usize, planner_vehicle: bool) -> bool {
    let s = name_sid.to_ascii_lowercase();
    seat_count == 1 && !planner_vehicle && !s.contains("uav") && !s.contains("mortar")
}

/// One `bot_veh` JSON line.
pub fn bot_veh_json(t_s: f32, pid: u32, e: &SeatEvent, ok: Option<bool>) -> String {
    let ok = ok.map_or(String::new(), |b| format!(r#","ok":{b}"#));
    format!(
        r#"{{"ev":"bot_veh","t":{t_s:.1},"pid":{pid},"kind":"{}","path":"{}","vehicle":"{:#x}","seat":{},"reason":"{}"{ok}}}"#,
        e.kind, e.path, e.vehicle, e.seat, e.reason
    )
}

/// Humans first (round BOT-16): a vehicle a human on foot is walking to is held for the human, so no bot plans its
/// seat and drives off with it. A vehicle counts when the human is within [`INTENT_NEAR_M`] of it, or within
/// [`INTENT_RADIUS_M`] and closing in on it at walking pace; the nearest such vehicle is held for
/// [`INTENT_HOLD_S`] after the last time it counted.
pub const INTENT_RADIUS_M: f32 = 35.0;
pub const INTENT_NEAR_M: f32 = 6.0;
pub const INTENT_HOLD_S: f32 = 6.0;
/// Seconds between distance samples, and the closing (metres per sample) that counts as heading there.
pub const INTENT_SAMPLE_S: f32 = 0.5;
pub const INTENT_CLOSING_M: f32 = 0.5;

/// One human's vehicle intent (see [`INTENT_RADIUS_M`]).
#[derive(Clone, Debug, Default)]
pub struct HumanIntent {
    last_sample: Option<f32>,
    dist: std::collections::BTreeMap<usize, f32>,
    held: Option<(usize, f32)>,
}

impl HumanIntent {
    /// One update: the human's position on foot (`None` seated, dead or unknown) and the vehicles open to the
    /// human's team with a free seat a human may take (address, position). Returns the vehicle held for the human.
    pub fn step(&mut self, now_s: f32, human_pos: Option<[f32; 3]>, vehicles: &[(usize, [f32; 3])]) -> Option<usize> {
        let Some(h) = human_pos else {
            self.dist.clear();
            self.held = None;
            self.last_sample = None;
            return None;
        };
        if self.last_sample.is_none_or(|t| now_s - t >= INTENT_SAMPLE_S) {
            self.last_sample = Some(now_s);
            let mut best: Option<(usize, f32)> = None;
            let mut next = std::collections::BTreeMap::new();
            for &(v, p) in vehicles {
                let d = ((p[0] - h[0]).powi(2) + (p[2] - h[2]).powi(2)).sqrt();
                if d > INTENT_RADIUS_M {
                    continue;
                }
                let closing = self.dist.get(&v).is_some_and(|&prev| prev - d >= INTENT_CLOSING_M);
                if (d <= INTENT_NEAR_M || closing) && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((v, d));
                }
                next.insert(v, d);
            }
            self.dist = next;
            if let Some((v, _)) = best {
                self.held = Some((v, now_s + INTENT_HOLD_S));
            }
        }
        match self.held {
            Some((v, until)) if now_s < until && vehicles.iter().any(|&(x, _)| x == v) => Some(v),
            _ => {
                self.held = None;
                None
            }
        }
    }
}

/// The seat held for a human at a vehicle: the first free seat a human may take (the one the game would give).
pub fn human_hold_seat(seats: &[SeatInfo]) -> Option<u8> {
    seats
        .iter()
        .find(|s| s.open_to_humans() && s.occupant == 0)
        .map(|s| s.index)
}

#[cfg(target_arch = "x86")]
pub mod live {
    //! The live seat calls (SEH-guarded, server thread).
    use std::ffi::c_void;

    use super::*;

    fn guarded<F: FnMut() -> usize>(f: F) -> Option<usize> {
        crate::host::seh::call(f, None).ok()
    }

    fn rd(addr: usize) -> Option<usize> {
        if !ptr_ok(addr) {
            return None;
        }
        let mut v = 0usize;
        guarded(|| {
            v = unsafe { *(addr as *const u32) } as usize;
            1
        })
        .filter(|&r| r != 0)
        .map(|_| v)
    }

    fn vfn(obj: usize, slot: usize) -> Option<usize> {
        let vt = rd(obj)?;
        if !(0x0040_0000..=0x01D2_0000).contains(&vt) {
            return None;
        }
        let f = rd(vt + slot)?;
        (0x0040_0000..=0x0140_0000).contains(&f).then_some(f)
    }

    /// The live probe and calls.
    pub struct LiveSeats;

    type Thiscall0 = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
    type Thiscall0B = unsafe extern "fastcall" fn(usize, *mut c_void) -> u8;
    type Thiscall1P = unsafe extern "fastcall" fn(usize, *mut c_void, usize) -> usize;
    type Thiscall1I = unsafe extern "fastcall" fn(usize, *mut c_void, i32) -> u8;
    type Thiscall2 = unsafe extern "fastcall" fn(usize, *mut c_void, usize, u32) -> u8;
    type ThiscallF = unsafe extern "fastcall" fn(usize, *mut c_void, f32);

    impl SeatProbe for LiveSeats {
        fn type_of(&self, obj: usize) -> Option<u32> {
            let f: Thiscall0 = unsafe { std::mem::transmute(vfn(obj, VT_GET_TYPE)?) };
            let mut out = 0usize;
            guarded(|| {
                out = unsafe { f(obj, std::ptr::null_mut()) };
                1
            })?;
            Some(out as u32)
        }

        fn entry_data(&self, seat: usize) -> Option<usize> {
            let iface = seat + SEAT_DATA_IFACE;
            let f: Thiscall0 = unsafe { std::mem::transmute(vfn(iface, VT_ENTRY_DATA)?) };
            let mut out = 0usize;
            guarded(|| {
                out = unsafe { f(iface, std::ptr::null_mut()) };
                1
            })?;
            ptr_ok(out).then_some(out)
        }

        fn entry_point(&self, seat: usize) -> Option<[f32; 3]> {
            let fbox: Thiscall1P = unsafe { std::mem::transmute(vfn(seat, VT_SEAT_ENTRY_BOX)?) };
            let fmat: Thiscall1P = unsafe { std::mem::transmute(vfn(seat, VT_SEAT_MATRIX)?) };
            #[repr(C, align(16))]
            struct Buf([f32; 32]);
            let mut bx = Buf([0.0; 32]);
            let mut m = Buf([0.0; 32]);
            guarded(|| {
                unsafe {
                    fbox(seat, std::ptr::null_mut(), bx.0.as_mut_ptr() as usize);
                    fmat(seat, std::ptr::null_mut(), m.0.as_mut_ptr() as usize);
                }
                1
            })?;
            let c = [
                0.5 * (bx.0[0] + bx.0[4]),
                0.5 * (bx.0[1] + bx.0[5]),
                0.5 * (bx.0[2] + bx.0[6]),
            ];
            let m = &m.0;
            let p = [
                c[0] * m[0] + c[1] * m[4] + c[2] * m[8] + m[12],
                c[0] * m[1] + c[1] * m[5] + c[2] * m[9] + m[13],
                c[0] * m[2] + c[1] * m[6] + c[2] * m[10] + m[14],
            ];
            p.iter().all(|v| v.is_finite()).then_some(p)
        }

        fn team_of(&self, vehicle: usize) -> Option<u32> {
            let iface = vehicle + VEHICLE_TEAM_IFACE;
            let f: Thiscall0 = unsafe { std::mem::transmute(vfn(iface, 0x04)?) };
            let mut out = 0usize;
            guarded(|| {
                out = unsafe { f(iface, std::ptr::null_mut()) };
                1
            })?;
            Some(out as u32)
        }

        fn single_stepped(&self, ent: usize) -> Option<bool> {
            let f: Thiscall0B = unsafe { std::mem::transmute(vfn(ent, VT_SINGLE_STEPPED)?) };
            let mut out = 0u8;
            guarded(|| {
                out = unsafe { f(ent, std::ptr::null_mut()) };
                1
            })?;
            Some(out != 0)
        }

        fn input_held(&self, player: usize, eia: i32) -> bool {
            self.input_query(player, eia, INPUT_HELD_FN)
        }

        fn input_pressed(&self, player: usize, eia: i32) -> bool {
            self.input_query(player, eia, INPUT_PRESSED_FN)
        }
    }

    impl LiveSeats {
        fn input_query(&self, player: usize, eia: i32, fn_addr: usize) -> bool {
            let Some(inp) = rd(player + PLAYER_ENTRY_INPUT).filter(|&p| ptr_ok(p)) else {
                return false;
            };
            if rd(inp + 0x1A0).is_none_or(|p| !ptr_ok(p)) || rd(inp + 0x1A4).is_none_or(|p| !ptr_ok(p)) {
                return false;
            }
            let f: Thiscall1I = unsafe { std::mem::transmute(fn_addr) };
            let mut out = 0u8;
            guarded(|| {
                out = unsafe { f(inp, std::ptr::null_mut(), eia) };
                1
            });
            out != 0
        }
    }

    impl SeatCalls for LiveSeats {
        fn allowed(&mut self, vehicle: usize, player: usize, seat: u8) -> bool {
            let Some(fa) = vfn(vehicle, VT_IS_ALLOWED_TO_ENTER) else {
                return false;
            };
            let f: Thiscall2 = unsafe { std::mem::transmute(fa) };
            let mut out = 0u8;
            guarded(|| {
                out = unsafe { f(vehicle, std::ptr::null_mut(), player, u32::from(seat)) };
                1
            });
            out != 0
        }

        fn input_update(&mut self, player: usize, dt: f32) {
            let f: ThiscallF = unsafe { std::mem::transmute(PLAYER_INPUT_UPDATE_FN) };
            guarded(|| {
                unsafe { f(player, std::ptr::null_mut(), dt) };
                1
            });
        }

        fn enter(&mut self, player: usize, vehicle: usize, seat: u8) {
            type EnterFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize, u32);
            let f: EnterFn = unsafe { std::mem::transmute(ENTER_ENTRY_FN) };
            guarded(|| {
                unsafe { f(player, std::ptr::null_mut(), vehicle, u32::from(seat)) };
                1
            });
        }

        fn switch_seat(&mut self, player: usize, seat: u8) -> bool {
            type SwitchFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32) -> u8;
            let f: SwitchFn = unsafe { std::mem::transmute(SWITCH_SEAT_FN) };
            let mut out = 0u8;
            guarded(|| {
                out = unsafe { f(player, std::ptr::null_mut(), u32::from(seat)) };
                1
            });
            out != 0
        }

        fn exit(&mut self, player: usize, force: bool) -> bool {
            type ExitFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32) -> u8;
            let f: ExitFn = unsafe { std::mem::transmute(EXIT_ENTRY_FN) };
            let mut out = 0u8;
            guarded(|| {
                out = unsafe { f(player, std::ptr::null_mut(), u32::from(force)) };
                1
            });
            out != 0
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    /// A ServerVehicleEntity's type (vt+0x08).
    const TYPE_SERVER_VEHICLE: u32 = 0x01BF_2400;

    /// Synthetic memory: dwords and bytes by address.
    #[derive(Default)]
    struct Mem {
        d: BTreeMap<usize, u32>,
        b: BTreeMap<usize, u8>,
    }

    impl GameMemory for Mem {
        fn read_u32(&self, a: usize) -> Option<u32> {
            self.d.get(&a).copied()
        }
        fn read_u8(&self, a: usize) -> Option<u8> {
            self.b.get(&a).copied()
        }
    }

    /// Synthetic probe: types, entry data and entry points by object.
    #[derive(Default)]
    struct Probe {
        types: BTreeMap<usize, u32>,
        data: BTreeMap<usize, usize>,
        points: BTreeMap<usize, [f32; 3]>,
    }

    impl SeatProbe for Probe {
        fn type_of(&self, o: usize) -> Option<u32> {
            self.types.get(&o).copied()
        }
        fn entry_data(&self, s: usize) -> Option<usize> {
            self.data.get(&s).copied()
        }
        fn entry_point(&self, s: usize) -> Option<[f32; 3]> {
            self.points.get(&s).copied()
        }
        fn team_of(&self, _v: usize) -> Option<u32> {
            Some(0)
        }
        fn single_stepped(&self, _e: usize) -> Option<bool> {
            Some(true)
        }
        fn input_held(&self, _p: usize, _e: i32) -> bool {
            false
        }
        fn input_pressed(&self, _p: usize, _e: i32) -> bool {
            false
        }
    }

    #[derive(Default)]
    struct Rec {
        log: Vec<String>,
        refuse_exit: bool,
    }

    impl SeatCalls for Rec {
        fn allowed(&mut self, v: usize, p: usize, s: u8) -> bool {
            self.log.push(format!("allowed {v:#x} {p:#x} {s}"));
            true
        }
        fn input_update(&mut self, p: usize, _dt: f32) {
            self.log.push(format!("update {p:#x}"));
        }
        fn enter(&mut self, p: usize, v: usize, s: u8) {
            self.log.push(format!("enter {p:#x} {v:#x} {s}"));
        }
        fn switch_seat(&mut self, p: usize, s: u8) -> bool {
            self.log.push(format!("switch {p:#x} {s}"));
            true
        }
        fn exit(&mut self, p: usize, force: bool) -> bool {
            self.log.push(format!("exit {p:#x} {force}"));
            !self.refuse_exit
        }
    }

    const VEH: usize = 0x2000_0000;
    const VEC: usize = 0x2100_0000;

    /// A jeep: seat 0 driver (player seat), seats 1-2 passengers (soldier seats), seat 3 remote; seat 2's AIData
    /// says Forbidden. Entry points 2 m apart along x, EntryRadius 2.5.
    fn jeep(occupants: [usize; 4]) -> (Mem, Probe) {
        let mut m = Mem::default();
        let mut p = Probe::default();
        m.d.insert(VEH + VEHICLE_SEATS_BEGIN, VEC as u32);
        m.d.insert(VEH + VEHICLE_SEATS_END, (VEC + 16) as u32);
        for (i, &occupant) in occupants.iter().enumerate().take(4) {
            let seat = 0x2200_0000 + i * 0x1000;
            let data = 0x2300_0000 + i * 0x1000;
            m.d.insert(VEC + 4 * i, seat as u32);
            m.d.insert(seat + SEAT_OCCUPANT, occupant as u32);
            m.b.insert(seat + SEAT_DENY_AI, 0);
            m.b.insert(seat + SEAT_DENY_HUMAN, 0);
            m.d.insert(data + ENTRY_DATA_RADIUS, 2.5f32.to_bits());
            m.d.insert(data + ENTRY_DATA_ORDER, i as u32);
            if i == 2 {
                let ai = 0x2400_0000;
                m.d.insert(data + ENTRY_DATA_AIDATA, ai as u32);
                m.b.insert(ai + OBJECT_DATA_FORBIDDEN, 1);
            }
            p.types.insert(
                seat,
                match i {
                    0 => 0x01BF_2200,
                    3 => TYPE_REMOTE_SEAT,
                    _ => TYPE_SOLDIER_SEAT,
                },
            );
            p.data.insert(seat, data);
            p.points.insert(seat, [2.0 * i as f32, 1.0, 0.0]);
        }
        (m, p)
    }

    #[test]
    fn seats_decode_kind_occupant_radius_order_and_dices_ai_flags() {
        let (m, p) = jeep([0x3000_0000, 0, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        assert_eq!(s.len(), 4);
        assert_eq!(s[0].kind, SeatKind::Player);
        assert_eq!(s[1].kind, SeatKind::Soldier);
        assert_eq!(s[3].kind, SeatKind::Remote);
        assert_eq!(s[0].occupant, 0x3000_0000);
        assert_eq!(s[1].entry_radius, 2.5);
        assert_eq!(s[2].order, 2);
        assert!(s[2].ai_forbidden && s[2].forbidden_for_bots());
        assert!(s[3].forbidden_for_bots() && !s[1].forbidden_for_bots());
        assert_eq!(first_free_for_bot(&s), Some(1));
        // A broken vector reads as no seats.
        let mut bad = Mem::default();
        bad.d.insert(VEH + VEHICLE_SEATS_BEGIN, (VEC + 8) as u32);
        bad.d.insert(VEH + VEHICLE_SEATS_END, VEC as u32);
        assert!(read_seats(&bad, &p, VEH).is_empty());
    }

    /// Round BOT-16: the memory-readable tests of vt+0x104 name the refusal; the vehicle's cap counts taken seats.
    #[test]
    fn a_refusal_is_named_by_the_games_own_tests() {
        let (mut m, p) = jeep([0x3000_0000, 0x3100_0000, 0, 0]);
        m.b.insert(VEH + VEHICLE_FLAGS, 0x08);
        let data = 0x2500_0000;
        m.d.insert(VEH + ENTITY_DATA, data as u32);
        m.d.insert(data + VEHICLE_DATA_MAX_PLAYERS, u32::MAX);
        let s = read_seats(&m, &p, VEH);
        assert_eq!(seat_cap(&m, VEH, &s), None, "-1: no cap");
        assert_eq!(refusal_reason(&m, VEH, &s, 1), "occupied");
        assert_eq!(refusal_reason(&m, VEH, &s, 2), "team or health");
        assert_eq!(refusal_reason(&m, VEH, &s, 7), "no such seat");
        // MP_005's case: a cap of 2 with the driver and one passenger in.
        m.d.insert(data + VEHICLE_DATA_MAX_PLAYERS, 2);
        assert_eq!(seat_cap(&m, VEH, &s), Some((2, 2)));
        assert_eq!(refusal_reason(&m, VEH, &s, 2), "MaxPlayersInVehicle reached");
        // Lock mode 1 admits EntryClass 0 only (the seats' class does not read here: -1).
        m.d.insert(VEH + VEHICLE_LOCK_MODE, 1);
        assert_eq!(refusal_reason(&m, VEH, &s, 2), "lock mode 1 (EntryClass not 0)");
        m.d.insert(VEH + VEHICLE_LOCK_MODE, 0);
        m.b.insert(VEH + VEHICLE_FLAGS, 0);
        assert_eq!(refusal_reason(&m, VEH, &s, 2), "vehicle not enterable (flags bit 3)");
        // ForbiddenForHuman closes a seat to our non-AI bots.
        let ai = 0x2400_0000;
        m.b.insert(ai + OBJECT_DATA_FORBIDDEN_FOR_HUMAN, 1);
        let s = read_seats(&m, &p, VEH);
        assert!(s[2].human_forbidden && s[2].forbidden_for_bots());
        assert_eq!(refusal_reason(&m, VEH, &s, 2), "AIData.ForbiddenForHuman");
    }

    /// Round BOT-16, humans first: the vehicle a human walks to is held for them, the nearest when several; a
    /// human standing still far away holds nothing; the hold lapses after they turn away.
    #[test]
    fn a_vehicle_a_human_walks_to_is_held_for_the_human() {
        let jeep_at = [20.0, 0.0, 0.0];
        let tank_at = [0.0, 0.0, 30.0];
        let vs = [(0xA, jeep_at), (0xB, tank_at)];
        let mut it = HumanIntent::default();
        // Standing still 20 m from the jeep: nothing.
        assert_eq!(it.step(0.0, Some([0.0, 0.0, 0.0]), &vs), None);
        assert_eq!(it.step(0.5, Some([0.0, 0.0, 0.0]), &vs), None);
        // Walking toward the jeep (2 m/s): held.
        assert_eq!(it.step(1.0, Some([1.0, 0.0, 0.0]), &vs), Some(0xA));
        assert_eq!(it.step(1.5, Some([2.0, 0.0, 0.0]), &vs), Some(0xA));
        // Turned away toward the tank: the tank now.
        assert_eq!(it.step(2.0, Some([2.0, 0.0, 1.0]), &vs), Some(0xB));
        assert_eq!(it.step(2.5, Some([2.0, 0.0, 2.0]), &vs), Some(0xB));
        // Standing still beside nothing: the hold lapses after 6 s.
        assert_eq!(it.step(8.0, Some([2.0, 0.0, 2.0]), &vs), Some(0xB));
        assert_eq!(it.step(9.0, Some([2.0, 0.0, 2.0]), &vs), None);
        // Right beside the jeep: held without walking.
        assert_eq!(it.step(9.5, Some([18.0, 0.0, 0.0]), &vs), Some(0xA));
        // Seated or dead: nothing.
        assert_eq!(it.step(10.0, None, &vs), None);
        let (m, p) = jeep([0x3000_0000, 0, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        assert_eq!(
            human_hold_seat(&s),
            Some(1),
            "the driver's seat is taken: the first free seat"
        );
    }

    #[test]
    fn the_players_seat_counts_passenger_seats_and_reads_none_on_foot() {
        let mut m = Mem::default();
        let pl = 0x4000_0000;
        m.d.insert(pl + PLAYER_SEAT_VEHICLE, VEH as u32);
        m.d.insert(pl + PLAYER_SEAT, 2);
        assert_eq!(player_seat(&m, pl), Some((VEH, 2)));
        m.d.insert(pl + PLAYER_SEAT_VEHICLE, 0);
        assert_eq!(player_seat(&m, pl), None);
    }

    #[test]
    fn f1_updates_only_single_stepped_soldiers_and_never_processes_a_vehicle() {
        assert_eq!(
            f1_plan(Some(TYPE_SERVER_SOLDIER), Some(true), 0),
            F1Plan {
                input_update: true,
                process_entry: Some(0)
            }
        );
        assert_eq!(
            f1_plan(Some(TYPE_SERVER_SOLDIER), Some(false), 0),
            F1Plan {
                input_update: false,
                process_entry: Some(0)
            }
        );
        assert_eq!(
            f1_plan(Some(TYPE_SERVER_VEHICLE), Some(false), 1),
            F1Plan {
                input_update: false,
                process_entry: None
            }
        );
        assert_eq!(
            f1_plan(None, None, 0),
            F1Plan {
                input_update: false,
                process_entry: None
            }
        );
    }

    #[test]
    fn occupants_read_memory_only_and_match_the_seat_table() {
        let (m, p) = jeep([0x5000_0000, 0, 0x5100_0000, 0]);
        assert_eq!(occupants(&m, VEH), vec![0x5000_0000, 0, 0x5100_0000, 0]);
        let table: Vec<usize> = read_seats(&m, &p, VEH).iter().map(|s| s.occupant).collect();
        assert_eq!(occupants(&m, VEH), table);
        assert!(occupants(&m, 0x3000_0000).is_empty(), "no seat vector: no occupants");
    }

    #[test]
    fn reach_is_entry_radius_plus_one_metre_from_the_eye() {
        assert!(in_reach([0.0, 0.0, 0.0], [3.4, 1.0, 0.0], 2.5));
        assert!(!in_reach([0.0, 0.0, 0.0], [3.6, 1.0, 0.0], 2.5));
        assert!(in_reach([0.0, -2.0, 0.0], [0.0, 1.0, 0.0], 2.5));
        assert!(!in_reach([0.0, -4.0, 0.0], [0.0, 1.0, 0.0], 2.5));
    }

    fn view<'a>(now: f32, cur: Option<(usize, u8)>, pos: [f32; 3], seats: &'a [SeatInfo]) -> SeatView<'a> {
        SeatView {
            now_s: now,
            me: 0x5000_0000,
            current: cur,
            cooldown: 0.0,
            soldier_pos: Some(pos),
            seats,
        }
    }

    #[test]
    fn a_bot_presses_natively_for_the_first_free_seat_then_falls_back_to_the_direct_call() {
        let (m, p) = jeep([0, 0, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        let mut d = SeatDriver::default();
        let goal = SeatGoal::Mount { vehicle: VEH, seat: 0 };
        // Out of reach: nothing.
        assert_eq!(d.step(goal, &view(0.0, None, [-10.0, 0.0, 0.0], &s)).0, SeatAct::None);
        // In reach of the first free seat: hold ChangeVehicle for the native wait.
        assert_eq!(
            d.step(goal, &view(1.0, None, [0.5, 0.0, 0.0], &s)).0,
            SeatAct::HoldChangeVehicle
        );
        assert_eq!(
            d.step(goal, &view(2.9, None, [0.5, 0.0, 0.0], &s)).0,
            SeatAct::HoldChangeVehicle
        );
        let (a, e) = d.step(goal, &view(3.1, None, [0.5, 0.0, 0.0], &s));
        assert_eq!(a, SeatAct::Enter { vehicle: VEH, seat: 0 });
        assert_eq!(e.map(|e| e.reason), Some("native fallback"));
        // Once a second at most.
        assert_eq!(d.step(goal, &view(3.5, None, [0.5, 0.0, 0.0], &s)).0, SeatAct::None);
        let (a, e) = d.step(goal, &view(3.6, Some((VEH, 0)), [0.5, 0.0, 0.0], &s));
        assert_eq!((a, e.map(|e| e.kind)), (SeatAct::None, Some("seated")));
    }

    #[test]
    fn a_gunner_seat_is_a_direct_choice_and_forbidden_or_taken_seats_are_refused() {
        let (m, p) = jeep([0x6000_0000, 0, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        let mut d = SeatDriver::default();
        // Seat 1 is the first free seat: native.
        assert_eq!(
            d.step(
                SeatGoal::Mount { vehicle: VEH, seat: 1 },
                &view(0.0, None, [2.0, 0.0, 0.0], &s)
            )
            .0,
            SeatAct::HoldChangeVehicle
        );
        // Seat 2 is forbidden (AIData), seat 3 remote, seat 0 taken.
        let mut d = SeatDriver::default();
        let (a, e) = d.step(
            SeatGoal::Mount { vehicle: VEH, seat: 2 },
            &view(0.0, None, [4.0, 0.0, 0.0], &s),
        );
        assert_eq!((a, e.map(|e| e.reason)), (SeatAct::None, Some("forbidden")));
        let mut d = SeatDriver::default();
        assert_eq!(
            d.step(
                SeatGoal::Mount { vehicle: VEH, seat: 3 },
                &view(0.0, None, [6.0, 0.0, 0.0], &s)
            )
            .0,
            SeatAct::None
        );
        let mut d = SeatDriver::default();
        assert_eq!(
            d.step(
                SeatGoal::Mount { vehicle: VEH, seat: 0 },
                &view(0.0, None, [0.0, 0.0, 0.0], &s)
            )
            .0,
            SeatAct::None
        );
        // A seat other than the first free one, in reach: the direct call at once.
        let (m, p) = jeep([0, 0, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        let mut d = SeatDriver::default();
        let (a, e) = d.step(
            SeatGoal::Mount { vehicle: VEH, seat: 1 },
            &view(0.0, None, [2.0, 0.0, 0.0], &s),
        );
        assert_eq!(
            (a, e.map(|e| e.reason)),
            (SeatAct::Enter { vehicle: VEH, seat: 1 }, Some("seat choice"))
        );
    }

    #[test]
    fn a_seated_bot_switches_directly_and_gets_out_by_presses_then_the_exit_call() {
        let (m, p) = jeep([0x5000_0000, 0, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        let mut d = SeatDriver::default();
        let (a, _) = d.step(
            SeatGoal::Mount { vehicle: VEH, seat: 1 },
            &view(0.0, Some((VEH, 0)), [0.0; 3], &s),
        );
        assert_eq!(a, SeatAct::Switch { seat: 1 });
        let mut d = SeatDriver::default();
        assert_eq!(
            d.step(SeatGoal::Dismount, &view(0.0, Some((VEH, 0)), [0.0; 3], &s)).0,
            SeatAct::PressChangeVehicle
        );
        assert_eq!(
            d.step(SeatGoal::Dismount, &view(0.2, Some((VEH, 0)), [0.0; 3], &s)).0,
            SeatAct::None
        );
        assert_eq!(
            d.step(SeatGoal::Dismount, &view(0.6, Some((VEH, 0)), [0.0; 3], &s)).0,
            SeatAct::PressChangeVehicle
        );
        let (a, e) = d.step(SeatGoal::Dismount, &view(2.1, Some((VEH, 0)), [0.0; 3], &s));
        assert_eq!((a, e.map(|e| e.kind)), (SeatAct::Exit { force: false }, Some("exit")));
        let (_, e) = d.step(SeatGoal::Dismount, &view(2.5, None, [0.0; 3], &s));
        assert_eq!(e.map(|e| e.kind), Some("left"));
    }

    #[test]
    fn a_human_takes_a_bots_driver_seat_and_the_bot_moves_to_a_free_seat() {
        let bot = 0x5000_0000;
        let human = 0x7000_0000;
        let (m, p) = jeep([bot, 0, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        let is_bot = |p: usize| p == bot;
        let t = takeover_on_foot(VEH, &s, [0.5, 0.0, 0.0], &is_bot).expect("takeover");
        assert_eq!(
            t,
            Takeover {
                vehicle: VEH,
                seat: 0,
                bot,
                bot_to: Some(1)
            }
        );
        let mut c = Rec::default();
        assert_eq!(run_takeover(&mut c, &t, human, false), "taken");
        assert_eq!(
            c.log,
            vec![
                format!("switch {bot:#x} 1"),
                format!("allowed {VEH:#x} {human:#x} 0"),
                format!("enter {human:#x} {VEH:#x} 0"),
            ]
        );
        // Out of reach, or a free first seat: no takeover (the game seats the human itself).
        assert_eq!(takeover_on_foot(VEH, &s, [-20.0, 0.0, 0.0], &is_bot), None);
        let (m, p) = jeep([0, bot, 0, 0]);
        assert_eq!(
            takeover_on_foot(VEH, &read_seats(&m, &p, VEH), [0.5, 0.0, 0.0], &is_bot),
            None
        );
        // A human's seat is never taken over.
        let (m, p) = jeep([0x7100_0000, 0, 0, 0]);
        assert_eq!(
            takeover_on_foot(VEH, &read_seats(&m, &p, VEH), [0.5, 0.0, 0.0], &is_bot),
            None
        );
    }

    #[test]
    fn a_full_vehicle_puts_the_bot_out_by_dices_exit_rules_and_a_refused_exit_keeps_the_seat() {
        let bot = 0x5000_0000;
        let human = 0x7000_0000;
        // Seat 1 held by the human, seat 0 by the bot, seat 2 forbidden to bots, seat 3 remote: no refuge.
        let (m, p) = jeep([bot, human, 0, 0]);
        let s = read_seats(&m, &p, VEH);
        let t = takeover_select(VEH, &s, 0, &|p| p == bot).expect("takeover");
        assert_eq!(t.bot_to, None);
        let mut c = Rec::default();
        assert_eq!(run_takeover(&mut c, &t, human, true), "taken");
        assert_eq!(
            c.log,
            vec![format!("exit {bot:#x} false"), format!("switch {human:#x} 0")]
        );
        let mut c = Rec {
            refuse_exit: true,
            ..Rec::default()
        };
        assert_eq!(run_takeover(&mut c, &t, human, true), "bot may not get out here");
        assert_eq!(c.log.len(), 1);
        // A free seat or a human's: nothing to take.
        assert_eq!(takeover_select(VEH, &s, 1, &|p| p == bot), None);
        assert_eq!(takeover_select(VEH, &s, 2, &|p| p == bot), None);
    }

    #[test]
    fn emplacements_are_one_seat_guns_outside_the_planners_vehicles() {
        assert!(is_emplacement("Vehicles/KORD/KORD_stationary", 1, false));
        assert!(!is_emplacement("Vehicles/UAV/UAV", 1, false));
        assert!(!is_emplacement("Vehicles/HMMWV/HMMWV", 4, true));
    }

    #[test]
    fn bot_veh_lines_are_json() {
        let e = SeatEvent {
            kind: "enter",
            path: "direct",
            vehicle: VEH,
            seat: 1,
            reason: "seat choice",
        };
        let l = bot_veh_json(12.25, 7, &e, Some(true));
        assert_eq!(
            l,
            r#"{"ev":"bot_veh","t":12.2,"pid":7,"kind":"enter","path":"direct","vehicle":"0x20000000","seat":1,"reason":"seat choice","ok":true}"#
        );
    }
}
