//! Frostbite 1.5 ↔ Nemesis live adapter inside `opfor-host`.
//!
//! Links `nemesis-proto`, `nemesis-core`, `nemesis-nav`, and `nemesis-ai` directly as Rust crates
//! and implements the three engine bridges:
//! 1. **Nav Reader**: causeway's `.cwnav` world as Nemesis's `NavWorld` (round CW13, `causeway_nav.rs`;
//!    destruction, vehicles and seats fed by `causeway_events.rs`). The legacy path stays behind
//!    `[dev] nav_backend = legacy` (and for levels without a `.cwnav`) until CW15: the traversal v3 side-file into
//!    `nemesis_nav::NavMesh` (preferred) or, without one, the level's Kynogon `pathdata.hpd` (v1/v2) route graph
//!    (`hpd_nav.rs`: world-space nodes, border copies merged, handed to Nemesis as a route `NavMesh`), Y-up → Z-up.
//! 2. **World Reader**: Ingests Frostbite server entities (health, team, seats, locomotion domain),
//!    Conquest flags, M-COM armed/destroyed state, and team tickets into `OpforNemesisAdapter`.
//! 3. **Output Writer**: Dispatches Path A (`HybridOrder`) for DICE's order runtime and Path B
//!    (`DirectInput` / `FrostbiteEntryInputState`) via verified `SetEntryInput` (`0x0061_2A00`)
//!    under `levelfix::seh` fault guards (with live per-bot input-object hook gated on AIS-rest2
//!    confirmation before `0x0062_34B0`).

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use nemesis_ai::{
    AgentPerformanceProfile, AgentRole, ContactSource, MemberId, MemoryError, OrderVerdict, SensorConfig, SkillTier,
    SquadAction, TacticalAgentManager, TelemetryMask, ZoneObjective,
};
use nemesis_core::{NemesisRuntime, RuntimeConfig, WorkBudget};
use nemesis_nav::{NavEvent, NavMesh, PolyFlags, PolyId, WaypointGraph};

use crate::causeway_events::{FeedCounters, VehicleTracker};
use crate::causeway_nav::{Bc2Vehicle, CausewayConfig, NavBackendChoice, NavHandle};
use nemesis_proto::{
    Aabb, ActionFlags, AgentCommand, EntityId, EntitySpawn, EntityStateFlags, EntityUpdate, FactionId, HighLevelIntent,
    HostCapabilities, LocomotionDomain, SeatCommand, Tick, Transform, Vec3, WorldEvent, WorldSeed, WorldStepInput,
    ZoneId,
};

/// Verified BFBC2 build 795745 `EntryInputState::set` (`bf1943.rs`: `STATE_SET_FN`).
const STATE_SET_FN: usize = 0x0061_2A00;
/// `EntryInputState`: mark an analog action set (`+0x98` bit; thiscall `(eia, on)`), as DICE's AI input slot 3
/// (0x586DC0) does before the level (BOT-MOVE1).
const STATE_MARK_ANALOG_FN: usize = 0x0061_2810;
/// `EntryInputState`: an analog action's level, clamped to [-1, 1] (thiscall `(eia, level)`, BOT-CTL-3).
const STATE_SET_LEVEL_FN: usize = 0x0061_C7E0;
/// `EntryInputState`: the input tick (`+0xB8`; thiscall `(frame)`), stamped by 0x586DC0 from the server's frame.
const STATE_SET_TICK_FN: usize = 0x0061_2EC0;
/// `EntryInputState`: the frame time (`+0xA0`; thiscall `(dt)`), as DICE's AI push (0x586F30) sets it.
const STATE_SET_DT_FN: usize = 0x0061_2B60;
/// Verified BFBC2 build 795745 `SpatialEntity::getTransform` (`bf1943.rs`: `TRANSFORM_FN`).
const TRANSFORM_FN: usize = 0x0061_0A20;
/// Verified BFBC2 build 795745 per-frame AI input push site (`ai-navkit.md` §1; AIS-rest2 target).
pub const AI_INPUT_PUSH_ADDR: usize = 0x0062_34B0;

// Verified BFBC2 build 795745 AIS-rest2 hook sites & exact x86 prologues (checked against BFBC2Game.exe).
const AIS_SLOT7_PUSH: usize = 0x0058_6F30;
const AIS_SLOT7_PUSH_PROLOGUE: [u8; 6] = [0xF3, 0x0F, 0x10, 0x44, 0x24, 0x04];
const AIS_SLOT2_ACTION: usize = 0x0058_6EE0;
const AIS_SLOT2_ACTION_PROLOGUE: [u8; 6] = [0x8B, 0x44, 0x24, 0x04, 0x53, 0x56];
const AIS_SLOT3_ANALOG: usize = 0x0058_6DC0;
const AIS_SLOT3_ANALOG_PROLOGUE: [u8; 7] = [0x83, 0xEC, 0x08, 0x8B, 0x44, 0x24, 0x0C];
const AIS_SLOT4_AIM: usize = 0x0058_6E30;
const AIS_SLOT4_AIM_PROLOGUE: [u8; 6] = [0x51, 0xD9, 0x44, 0x24, 0x08, 0x56];
const AIS_SLOT15_MOVE: usize = 0x0058_DF80;
const AIS_SLOT15_MOVE_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];
const AIS_SOLDIER_POSE: usize = 0x0058_DAB0;
const AIS_SOLDIER_POSE_PROLOGUE: [u8; 5] = [0x8B, 0x49, 0x04, 0x8B, 0x01];
const AIS_CONQUEST_TICKETS: usize = 0x0068_1A70;
const AIS_CONQUEST_TICKETS_PROLOGUE: [u8; 10] = [0x56, 0x8B, 0xF1, 0x83, 0xBE, 0x8C, 0x00, 0x00, 0x00, 0x00];
const AIS_RUSH_LIVES: usize = 0x0068_9200;
const AIS_RUSH_LIVES_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x34, 0x56, 0x8B, 0xF1];
const AIS_RUSH_EVENT: usize = 0x0068_97D0;
const AIS_RUSH_EVENT_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0xF0, 0x00, 0x00, 0x00];
const AIS_BFIRE_SLOT5: usize = 0x00EC_4FE0;
const AIS_BFIRE_SLOT5_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x14, 0x56, 0x8B, 0xF1];
const AIS_BFIRE_SLOT10: usize = 0x00EC_0C10;
const AIS_BFIRE_SLOT10_PROLOGUE: [u8; 5] = [0x8B, 0x49, 0x10, 0x8B, 0x01];
const AIS_BFIRE_SLOT13: usize = 0x00EC_AA90;
const AIS_BFIRE_SLOT13_PROLOGUE: [u8; 6] = [0x56, 0x57, 0x8B, 0xF1, 0x33, 0xFF];

// Verified BFBC2 build 795745 virtual-ServerPlayer (CreateFakeClient) engine addresses:
const SERVER_PLAYER_UPDATE: usize = 0x0057_8960;
const SERVER_PLAYER_UPDATE_PROLOGUE: [u8; 6] = [0xD9, 0x44, 0x24, 0x04, 0x56, 0x51];
/// The server's level load (LOAD-PH-2: 0x0085F8A0 -> here; "Init AI", "Spawn entities", "Load save game"), one call
/// per server level load, before any of the level's entities exist. Round EXIT-CRASH-FIX-2 counts the calls as the
/// spawn gate's level generation. Prologue `sub esp, 0xD8` (position-independent; verified in engine/frostbite.bin
/// and by DC0, the suite's opfor.probes.ai_server_level_load record). Runs on the engine's `ServerLoad` thread
/// (0x0086B8AA -> 0x00517BD0, thread proc 0x0085FAE0) or inline from 0x0086B8E4: the detour's body touches atomics
/// and the host's log queue only.
const SERVER_LEVEL_LOAD: usize = 0x0057_4FB0;
const SERVER_LEVEL_LOAD_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0xD8, 0x00, 0x00, 0x00];
/// The server level destructor (round STALE-PTR-2, review REVIEW-SP3): thiscall on the server level (vtable
/// 0x01418700). Its only caller is that vtable's scalar-deleting destructor 0x00574F90 (one `call rel32`, at
/// 0x00574F93), and 0x00574F90 is referenced only by the vtable's slot 0: every teardown of a server level runs it
/// (verified in engine/frostbite.bin: no other `call`/`jmp rel32` to either, no other absolute reference). The
/// level's members go after its entry, the game context's level owner (+0x04/+0x28) further down. Prologue
/// `push ebx; push esi; mov esi, ecx; mov dword [esi], 0x01418700` (10 bytes, whole instructions; the immediate is
/// absolute and the image has no relocations, so the trampoline's copy runs as is; no branch in the function targets
/// these bytes). Runs on whatever thread frees the level.
const SERVER_LEVEL_DTOR: usize = 0x0057_0CF0;
const SERVER_LEVEL_DTOR_PROLOGUE: [u8; 10] = [0x53, 0x56, 0x8B, 0xF1, 0xC7, 0x06, 0x00, 0x87, 0x41, 0x01];
const SERVER_GAME_CONTEXT_INSTANCE: usize = 0x0054_7BF0;
const SERVER_PLAYER_MGR_CREATE_PLAYER: usize = 0x0057_5570;
const SERVER_PLAYER_SET_ENTRY_INPUT: usize = 0x0053_1C20;
/// The player's own online identity setter (thiscall(player, &identity), `ret 4`): copies the
/// `OnlineIdentity` into `player + 0x18`. The human's join sets it (call at `0x0065_3A99`); the
/// scoreboard-stats builder `0x0086_14E0` copies `player + 0x18` into each row record at
/// `0x0086_1628`, and the client scoreboard rows (`0x0094_1440`, `0x0095_9530`) print that
/// record's name. `player + 0xC2C` (set by create_player via `0x0056_4AE0`) is not what they read,
/// so a virtual player made only through create_player shows a blank row.
const SERVER_PLAYER_SET_ONLINE_ID: usize = 0x0053_1F00;
/// `player + 0x18`: `OnlineIdentity` (u64 id at +0, NUL-terminated name at +8, 0x81 bytes).
const SERVER_PLAYER_ONLINE_ID_OFFSET: usize = 0x18;
/// The server's scoring join (thiscall on `*(ServerGameContext + 0x48)`, argument the player): creates the
/// player's scoring record (0x8634E0 into the scorer's `+8[player id]`) and stats object, as the client-join path
/// (0x653930, at 0x653C31) does for every joining human. A player made with 0x575570 skips it, and every score award
/// to it then reads a null record (0x86A82D: MP_012GR's crash, BOT-MOVE1). It returns at once for an AI player.
const SERVER_SCORING_JOIN: usize = 0x0086_5D70;
const SERVER_CTX_SCORING_OFFSET: usize = 0x48;
const FB_OPERATOR_NEW: usize = 0x0042_0DB0;
const ENTRY_INPUT_CTOR: usize = 0x0062_3390;
const ENTRY_INPUT_STATE_CTOR: usize = 0x0061_C790;
const SOLDIER_SET_AIM_FN: usize = 0x006A_6460;
const SOLDIER_ON_ENTRY_INPUT_FN: usize = 0x006B_0830;
const SPAWN_MGR_GET_TEAM_SPAWNS: usize = 0x006F_FE90;
const SPAWN_ENTITY_GET_ID: usize = 0x0061_0F00;
const SPAWN_MGR_SPAWN_PLAYER: usize = 0x0072_D910;
const CLIENT_GAME_CONTEXT_INSTANCE: usize = 0x007F_F060;
const GET_TEAM_KIT_TABLE: usize = 0x006C_9350;
const GET_TEAM_KIT: usize = 0x006D_C280;
const KIT_REGISTRY_GLOBAL: usize = 0x0156_D500;
const KIT_LOOKUP_FN: usize = 0x005D_EB30;
const ENTITY_MGR_CREATE_ITER: usize = 0x0102_6AD0;
const ENTITY_ITER_NEXT: usize = 0x0101_FDA0;
/// `ServerCapturePointEntity`'s run-time type object, as its getType (0x6F6BA0) returns it and the entity iterator
/// matches it (cw13-live; `0x01BF_2E88` is the class's static record with the name, which the iterator never
/// matches, so no capture point was ever found).
const CAPTURE_POINT_TYPEINFO: usize = 0x01BF_3478;
const SERVER_PLAYER_KIT_OFFSET: usize = 0xD24;
/// `TeamEntityData + 0x88`: its `TeamData` (0x6DC280, 0x6D42F0).
const TEAM_ENTITY_DATA_TEAM_OFFSET: usize = 0x88;
/// `TeamData + 0x2C`: the number of `Kits` (the array is at `+ 0x30`; 0x6DBFE0 walks it).
const TEAM_DATA_KIT_COUNT_OFFSET: usize = 0x2C;
const ENTRY_INPUT_SIZE: usize = 0x1A8;
const SERVER_PLAYER_ENTRY_INPUT_OFFSET: usize = 0xC38;
const SERVER_PLAYER_IDLE_TIMER_OFFSET: usize = 0xD70;
/// The interactable the player's interact step (0x5727A0) picked (the "hold to use" prompt) and its hold time
/// accumulator (round BOT-RUSH-1 diagnostics, read for bots holding interact).
const SERVER_PLAYER_USE_TARGET_OFFSET: usize = 0xC98;
const SERVER_PLAYER_USE_HOLD_OFFSET: usize = 0xD7C;

/// The theatre commander's replan interval in steps: Nemesis's `StrategicCommanderPolicy` default, which the manager
/// runs with (round BOT-36 reads the mode state on these steps).
fn commander_replan_ticks() -> u64 {
    nemesis_ai::StrategicCommanderPolicy::default()
        .replan_interval_ticks
        .max(1)
}

// Verified BFBC2 build 795745 `EntryInputAction` enum indices (extracted from `BFBC2Game.exe` TypeInfo).
const EIA_THROTTLE: usize = 0;
const EIA_STRAFE: usize = 1;
const EIA_BRAKE: usize = 2;
const EIA_YAW: usize = 4;
const EIA_PITCH: usize = 5;
const EIA_ROLL: usize = 6;
/// `EiaSwitchPrimaryWeapon`: back to the primary weapon (round BOT-38, `crate::weapon_select`).
const EIA_SWITCH_PRIMARY: i32 = 7;
const EIA_FIRE: i32 = 8;
/// `EiaFireCountermeasure` (BF43-FIX-6789: BF1943's aircraft bombs fire on it).
const EIA_FIRE_COUNTERMEASURE: i32 = 11;
const EIA_ALT_FIRE: i32 = 12;
/// `EiaZoom`: aim down the sights, held (round BOT-40).
const EIA_ZOOM: i32 = 14;
const EIA_JUMP: i32 = 15;
const EIA_CHANGE_VEHICLE: i32 = 16;
const EIA_CHANGE_ENTRY: i32 = 17;
const EIA_CHANGE_POSE: i32 = 26;
const EIA_INTERACT: i32 = 27;
const EIA_TOGGLE_PARACHUTE: i32 = 28;
const EIA_RELOAD: i32 = 29;
const EIA_SPRINT: i32 = 31;
const EIA_STATIC_GADGET: i32 = 34;
const EIA_DYNAMIC_GADGET1: i32 = 35;
const EIA_DYNAMIC_GADGET2: i32 = 36;
/// `EiaMeleeAttack` (`EntryInputActionEnum` 37 in the game's TypeInfo; round BOT-44).
const EIA_MELEE_ATTACK: i32 = 37;
const EIA_THROW_GRENADE: i32 = 38;
const EIA_ORDER: i32 = 39;
/// Whether bots may press the spot / order input (round BOT-11-14: the era's [`crate::bot_squads::CommandProfile`]
/// shows spots; off in BFBC1 Faithful). Updated by the squad tick.
static BOT_SPOT_INPUT: AtomicBool = AtomicBool::new(true);
/// The player's command display choices (`user/commands.ini`, task BOT-14), read at install.
static COMMAND_SETTINGS: std::sync::OnceLock<opfor_vfs::CommandSettings> = std::sync::OnceLock::new();

/// The active era's command profile (task BOT-14): the era and the player's saved display choice.
fn active_command_profile() -> crate::bot_squads::CommandProfile {
    let settings = COMMAND_SETTINGS.get().copied().unwrap_or_default();
    crate::bot_squads::CommandProfile::for_settings(crate::host::active_mode(), &settings)
}

// Verified `ServerPlayer` & `EntityData` field offsets (`airraid.rs`, `bf1943.rs`, the suite's task `RE-01`).
const PLAYER_TEAM_OFFSET: usize = 0xA8;
const PLAYER_ID_OFFSET: usize = 0x154;
const PLAYER_ENTITY_OFFSET: usize = 0xC68;
const PLAYER_VEHICLE_OFFSET: usize = 0xC6C;
const PLAYER_IS_AI_OFFSET: usize = 0xD84;
const ENTITY_DATA_OFFSET: usize = 0x0C;
const ENTITY_NAME_SID_OFFSET: usize = 0x210;

/// Bounded log line budget for `[dev] nemesis_ais_probe = true` (the dropped AI play test's step 1, task `RE-01`).
const AIS_PROBE_LOG_BUDGET: u32 = 20_000;

// ---------------------------------------------------------------------------
// 1. Coordinate Conversion: Frostbite Y-up <-> Nemesis Z-up (Right-Handed)
// ---------------------------------------------------------------------------

pub use crate::hpd_nav::fb_to_nemesis;

/// Converts Nemesis right-handed Z-up back into Frostbite right-handed Y-up `[x, y_up, z]`.
#[inline]
pub const fn nemesis_to_fb(n: Vec3) -> [f32; 3] {
    [n.x, n.z, -n.y]
}

/// Converts a Nemesis world-space aim direction vector into Frostbite `(yaw_rad, pitch_rad)`.
///
/// A soldier with yaw `y` faces Frostbite `(-sin y, 0, cos y)` and walks there on positive throttle; the aim setter
/// (0x6A6460) clamps yaw to `[0, 2 pi]` (a negative yaw becomes 0). Measured live (BOT-MOVE1, 21 of 22 clean
/// samples on MP_005) and as Project Phoenix's notes state the heading (`atan2(fx, fz) = -yaw`).
#[inline]
pub fn nemesis_dir_to_fb_yaw_pitch(dir_nem: Vec3) -> (f32, f32) {
    let fb = nemesis_to_fb(dir_nem.normalize_or_zero());
    let horiz = (fb[0] * fb[0] + fb[2] * fb[2]).sqrt();
    let yaw = (-fb[0]).atan2(fb[2]).rem_euclid(std::f32::consts::TAU);
    let pitch = fb[1].atan2(horiz.max(1e-6));
    (yaw, pitch)
}

// ---------------------------------------------------------------------------
// 2. Nav Reader: pathdata.hpd (v1/v2) + NavKit / Boat-Air Traversal v3
// ---------------------------------------------------------------------------
// The route-graph reader lives in `hpd_nav.rs` (round NAV-HPD-FIX); these are its entry points here.
pub use crate::hpd_nav::{HpdDecodeSummary, HpdLayer, HpdRouteGraph, NavSource, resolve_level_hpds};

/// Decodes a Kynogon `pathdata.hpd` (v1 or v2) into a `nemesis_nav::WaypointGraph` (Z up, border copies
/// merged). Node positions are world space: the level's `SectorOffsets` place the sector grid, not the nodes.
pub fn decode_hpd_to_waypoint_graph(
    data: &[u8],
    is_vehicle_layer: bool,
) -> Result<(WaypointGraph, HpdDecodeSummary), String> {
    let graph = crate::hpd_nav::decode_hpd_route_graph(data)?;
    let layer = if is_vehicle_layer {
        HpdLayer::Vehicle
    } else {
        HpdLayer::Infantry
    };
    Ok((graph.to_waypoint_graph(layer, 0), graph.summary()))
}

/// Engine-side polygon record extracted from `pathdata.hpd` / NavKit / traversal v3 side-file.
#[derive(Clone, Debug)]
pub struct NavKitPoly {
    pub id: u32,
    pub verts_fb: Vec<[f32; 3]>,
    pub walkable: bool,
    pub vehicle_ok: bool,
    pub water: bool,
}

/// Shared portal edge between two `NavKitPoly` polygons in Frostbite Y-up coordinates.
#[derive(Copy, Clone, Debug)]
pub struct NavKitPortal {
    pub poly_a: u32,
    pub poly_b: u32,
    pub left_fb: [f32; 3],
    pub right_fb: [f32; 3],
    pub cost_multiplier: f32,
}

/// Decodes a lightweight line-oriented traversal v3 side-file (for boat/water & air corridors):
/// - `POLY <id> <flags:W|V|S> <x,y,z> <x,y,z> <x,y,z> ...`
/// - `PORTAL <poly_a> <poly_b> <lx,ly,lz> <rx,ry,rz> <cost>`
pub fn decode_traversal_v3_sidefile(text: &str) -> (Vec<NavKitPoly>, Vec<NavKitPortal>) {
    let parse_vec3 = |s: &str| -> Option<[f32; 3]> {
        let mut it = s.split(',');
        let x = it.next()?.trim().parse::<f32>().ok()?;
        let y = it.next()?.trim().parse::<f32>().ok()?;
        let z = it.next()?.trim().parse::<f32>().ok()?;
        Some([x, y, z])
    };

    let mut polys = Vec::new();
    let mut portals = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.first().copied() {
            Some("POLY") if parts.len() >= 6 => {
                let Ok(id) = parts[1].parse::<u32>() else {
                    continue;
                };
                let flags = parts[2];
                let verts_fb: Vec<[f32; 3]> = parts[3..].iter().filter_map(|p| parse_vec3(p)).collect();
                if verts_fb.len() >= 3 {
                    polys.push(NavKitPoly {
                        id,
                        verts_fb,
                        walkable: flags.contains('W'),
                        vehicle_ok: flags.contains('V'),
                        water: flags.contains('S'),
                    });
                }
            }
            Some("PORTAL") if parts.len() >= 6 => {
                if let (Ok(poly_a), Ok(poly_b), Some(left_fb), Some(right_fb), Ok(cost_multiplier)) = (
                    parts[1].parse::<u32>(),
                    parts[2].parse::<u32>(),
                    parse_vec3(parts[3]),
                    parse_vec3(parts[4]),
                    parts[5].parse::<f32>(),
                ) {
                    portals.push(NavKitPortal {
                        poly_a,
                        poly_b,
                        left_fb,
                        right_fb,
                        cost_multiplier,
                    });
                }
            }
            _ => {}
        }
    }
    (polys, portals)
}

/// Builds a Nemesis 3D `NavMesh` from NavKit/`pathdata.hpd` polygons & portals, applying
/// Frostbite's `SectorOffsetX`/`SectorOffsetZ` and converting Y-up -> Z-up.
pub fn build_nemesis_navmesh(
    sector_offset_x: f32,
    sector_offset_z: f32,
    polys: &[NavKitPoly],
    portals: &[NavKitPortal],
) -> NavMesh {
    let mut mesh = NavMesh::new(2.0);
    let offset_fb = |p: [f32; 3]| [p[0] + sector_offset_x, p[1], p[2] + sector_offset_z];

    for poly in polys {
        let mut flags = 0u32;
        if poly.walkable {
            flags |= PolyFlags::WALKABLE.0;
        }
        if poly.vehicle_ok {
            flags |= PolyFlags::VEHICLE_OK.0;
        }
        if poly.water {
            flags |= PolyFlags::WATER.0;
        }
        let verts: Vec<Vec3> = poly.verts_fb.iter().map(|&v| fb_to_nemesis(offset_fb(v))).collect();
        mesh.add_polygon(PolyId(poly.id), verts, PolyFlags(flags));
    }

    for portal in portals {
        mesh.connect_portal_edge(
            PolyId(portal.poly_a),
            PolyId(portal.poly_b),
            fb_to_nemesis(offset_fb(portal.left_fb)),
            fb_to_nemesis(offset_fb(portal.right_fb)),
            portal.cost_multiplier,
        );
    }

    mesh
}

// ---------------------------------------------------------------------------
// 3. World Reader: Live Server Entities, Conquest Flags, M-COMs & Tickets
// ---------------------------------------------------------------------------

/// Per-entity live server snapshot read from Frostbite (Y-up meters).
#[derive(Copy, Clone, Debug)]
pub struct ServerEntitySnap {
    pub entity_id: EntityId,
    pub team_id: u16,
    pub domain: LocomotionDomain,
    pub role: AgentRole,
    pub pos_fb: [f32; 3],
    pub vel_fb: [f32; 3],
    pub health: f32,
    pub max_health: f32,
    pub alive: bool,
    pub is_ai: bool,
    pub in_vehicle: bool,
    /// Stance, firing and spotted (BOT-18), sent as nemesis protocol 0.3 state flags.
    pub cues: SoldierCues,
}

/// DICE's `SensingConstantData.FireKeepTime` (2 s): how long a shot keeps a soldier "firing" to the senses.
pub const FIRE_KEEP_S: f32 = 2.0;

/// The raw server reads behind [`SoldierCues`] (BFBC2 build 795745, round BOT-18), `None` where unreadable:
/// - `pose`: the soldier's character physics (`soldier + 0x120`) current pose `+0x60`
///   (`CharacterEntityPoseEnum`: 0 stand, 1 crouch, 2 prone; read back by `0x00AF_8140`);
/// - `fire_level`: `EiaFire` (8, analog) of the player's current `EntryInputState`: `ServerPlayer + 0xC38`
///   (`EntryInput`, set by `0x0053_1C20`) `+0x1A0` (current state, swapped by `0x0062_34B0`) `+0x28` (`+8 + 4 * eia`);
/// - `spotted_kind`: the controlled entity's spot kind `+0x44` (0 none, 1 passive, 2 active; set with the timer
///   `+0xB0` by `0x006B_2710` (from `0x006B_6A10`, which picks the data's passive or active time), cleared by
///   `0x006B_27D0`).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RawCues {
    pub pose: Option<u32>,
    pub fire_level: Option<f32>,
    pub spotted_kind: Option<u32>,
}

/// A soldier's stance, firing and spotted state as the bots' senses see it.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct SoldierCues {
    /// 0 stand, 1 crouch, 2 prone; `None` when unknown (in a vehicle, or unreadable).
    pub pose: Option<u8>,
    pub firing: bool,
    pub spotted: bool,
}

/// The `CharacterEntityPoseEnum` value as a stance (anything else is unknown).
pub fn pose_cue(raw: u32) -> Option<u8> {
    u8::try_from(raw).ok().filter(|p| *p <= 2)
}

/// Spotted while the spot kind is passive (1) or active (2).
pub fn spotted_cue(kind: u32) -> bool {
    matches!(kind, 1 | 2)
}

/// The firing hold after this frame: a non-zero `EiaFire` level re-arms [`FIRE_KEEP_S`], otherwise it runs down.
pub fn fire_hold(prev_s: f32, fire_level: Option<f32>, dt: f32) -> f32 {
    match fire_level {
        Some(l) if l.is_finite() && l != 0.0 => FIRE_KEEP_S,
        _ => (prev_s - dt.max(0.0)).max(0.0),
    }
}

/// The nemesis protocol 0.3 state flags of one entity: `ALIVE`, `IN_VEHICLE`, then `CROUCHED` / `PRONE` (on foot),
/// `FIRING` and `SPOTTED` (alive only).
pub fn entity_state_flags(alive: bool, in_vehicle: bool, cues: &SoldierCues) -> EntityStateFlags {
    let mut f = 0;
    if alive {
        f |= EntityStateFlags::ALIVE.0;
    }
    if in_vehicle {
        f |= EntityStateFlags::IN_VEHICLE.0;
    }
    if alive {
        if !in_vehicle {
            match cues.pose {
                Some(1) => f |= EntityStateFlags::CROUCHED.0,
                Some(2) => f |= EntityStateFlags::PRONE.0,
                _ => {}
            }
        }
        if cues.firing {
            f |= EntityStateFlags::FIRING.0;
        }
        if cues.spotted {
            f |= EntityStateFlags::SPOTTED.0;
        }
    }
    EntityStateFlags(f)
}

/// Live Conquest flag state read from Frostbite.
#[derive(Copy, Clone, Debug)]
pub struct ConquestFlagSnap {
    pub zone_id: u32,
    pub pos_fb: [f32; 3],
    pub owner_team: Option<u16>,
    pub contested: bool,
}

/// Live Rush M-COM objective state read from Frostbite.
#[derive(Copy, Clone, Debug)]
pub struct McomSnap {
    pub zone_id: u32,
    pub pos_fb: [f32; 3],
    pub defender_team: u16,
    pub armed: bool,
    pub destroyed: bool,
    /// In play now: its stage has started (round BOT-37: a live M-COM's arm or defuse interaction is enabled; always
    /// true for `nemesis_objectives.txt`'s, which cannot tell).
    pub in_play: bool,
    /// DICE's use values of its arm and defuse interactions (round BOT-RUSH-1; unknown for the side-file's).
    pub arm_use: crate::mcom_watch::UseParams,
    pub defuse_use: crate::mcom_watch::UseParams,
}

/// Complete per-frame Frostbite server world snapshot fed into `OpforNemesisAdapter`.
#[derive(Clone, Default, Debug)]
pub struct FrostbiteWorldSnapshot {
    pub dt_seconds: f32,
    pub spawns: Vec<ServerEntitySnap>,
    pub updates: Vec<ServerEntitySnap>,
    pub despawns: Vec<EntityId>,
    pub events: Vec<WorldEvent>,
    pub flags: Vec<ConquestFlagSnap>,
    pub mcoms: Vec<McomSnap>,
    pub team1_tickets: i32,
    pub team2_tickets: i32,
    /// Vehicles (causeway: Nemesis entities with a vehicle domain, so the bridge sees their poses).
    pub vehicles: Vec<VehicleSnap>,
    /// Navigation events (destruction, seats, vehicles gone), recorded in replays as `WorldEvent::Nav`.
    pub nav_events: Vec<NavEvent>,
    /// The mode's counters, flags and M-COMs as every player sees them (round BOT-36; read on the commander's replan
    /// ticks, `None` between reads). Becomes the commander's `ModeState`.
    pub mode: Option<crate::mode_state::GameModeSnapshot>,
}

/// One vehicle per frame (Frostbite Y-up position; heading in the host's Nemesis frame).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct VehicleSnap {
    pub entity_id: EntityId,
    pub kind: Bc2Vehicle,
    pub team_id: u16,
    pub pos_fb: [f32; 3],
    pub vel_fb: [f32; 3],
    pub yaw_nem: f32,
    pub alive: bool,
}

// ---------------------------------------------------------------------------
// 4. Output Writer: Path A (Hybrid Orders) & Path B (Direct EntryInputState)
// ---------------------------------------------------------------------------

/// Selects how a bot's Nemesis `AgentCommand` is applied to Frostbite.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum ControlPath {
    /// Path A (Hybrid): Feed high-level order/waypoint into DICE's campaign/Kynapse AI.
    HybridOrder,
    /// Path B (Direct): Write per-bot `EntryInputState` directly (boats, planes, boarding, full control).
    DirectInput,
}

/// Path A (Hybrid) order payload in Frostbite Y-up coordinates for DICE's order system.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct FrostbiteOrderDispatch {
    pub entity_id: EntityId,
    pub intent: HighLevelIntent,
    pub target_pos_fb: [f32; 3],
    pub target_entity: Option<EntityId>,
    pub spot_target: bool,
}

/// Path B (Direct) Frostbite per-bot `EntryInputState` staging payload (ready for AIS-rest2's
/// confirmed input object hook prior to `0x6234B0`).
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct FrostbiteEntryInputState {
    pub entity_id: EntityId,
    /// The seat's domain (which controller's axes the analog values are, causeway-steer's table).
    pub domain: LocomotionDomain,
    pub move_forward: f32,
    pub move_strafe: f32,
    pub aim_yaw_rad: f32,
    pub aim_pitch_rad: f32,
    pub fire_primary: bool,
    pub fire_secondary: bool,
    pub reload: bool,
    /// Aim down the sights (`EiaZoom`, round BOT-40).
    pub zoom: bool,
    pub crouch: bool,
    pub prone: bool,
    pub sprint: bool,
    pub jump: bool,
    pub deploy_parachute: bool,
    pub interact: bool,
    pub use_gadget: bool,
    pub throw_ordnance: bool,
    pub heal_or_revive: bool,
    pub repair: bool,
    pub resupply: bool,
    pub spot_target: bool,
    pub desired_slot: Option<u8>,
    /// Press `EiaSwitchPrimaryWeapon` (put a gadget away; set by the host's weapon selector, round BOT-38).
    pub switch_primary: bool,
    pub vehicle_throttle: f32,
    pub vehicle_steer: f32,
    pub vehicle_brake: f32,
    pub vehicle_pitch: f32,
    pub vehicle_roll: f32,
    pub vehicle_yaw: f32,
    pub vehicle_collective: f32,
    pub seat_command: SeatCommand,
    /// Hold an aeroplane's landing gear up (round BOT-15; `EiaDynamicGadget2` in the air partition, BF43-RE-01).
    pub gear_up: bool,
    /// Fire the seat's countermeasure weapon: BF1943's aircraft bombs (round BOT-15; BF43-FIX-6789).
    pub countermeasure: bool,
    /// A melee swing on `EiaMeleeAttack` (37): the stuck ladder's first stage at a breach (ROADMAP 11.2, round
    /// BOT-44).
    pub melee: bool,
}

/// Dispatched per-bot control output from `OpforNemesisAdapter`.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum BotControlOutput {
    HybridOrder(FrostbiteOrderDispatch),
    DirectInput(FrostbiteEntryInputState),
}

/// Maps a Nemesis `AgentCommand` into Path A (`HybridOrder`) or Path B (`DirectInput`).
///
/// Boats, aircraft, parachute drops, support actions, and vehicle mount/dismount commands
/// automatically escalate to `DirectInput` because DICE's campaign AI does not drive them.
pub fn map_command_to_frostbite(
    cmd: &AgentCommand,
    domain: LocomotionDomain,
    entity_yaw_nem: f32,
    preferred_path: ControlPath,
) -> BotControlOutput {
    let requires_direct = matches!(
        domain,
        LocomotionDomain::Naval | LocomotionDomain::RotaryAir | LocomotionDomain::FixedWingAir
    ) || !matches!(cmd.seat_command, SeatCommand::None)
        || cmd.actions.contains(ActionFlags::DEPLOY_CHUTE)
        || cmd.actions.contains(ActionFlags::HEAL_OR_REVIVE)
        || cmd.actions.contains(ActionFlags::REPAIR)
        || cmd.actions.contains(ActionFlags::RESUPPLY)
        || cmd.actions.contains(ActionFlags::INTERACT);

    let effective_path = if requires_direct {
        ControlPath::DirectInput
    } else {
        preferred_path
    };

    match effective_path {
        ControlPath::HybridOrder => BotControlOutput::HybridOrder(FrostbiteOrderDispatch {
            entity_id: cmd.entity_id,
            intent: cmd.intent,
            target_pos_fb: nemesis_to_fb(cmd.intent_target_pos),
            target_entity: cmd.intent_target_entity,
            spot_target: cmd.actions.contains(ActionFlags::SPOT_TARGET),
        }),
        ControlPath::DirectInput => {
            // BOT-MOVE1: the soldier walks along the aim it is given this same tick (the movement builder 0x6A57F0
            // takes its forward axis from the aim yaw, soldier +0x29C +4), so throttle and strafe are the move
            // direction in the aim's frame, not in the entity transform's (the host's transforms carry no yaw, so
            // that frame was always yaw 0). An agent without an aim faces where it moves.
            let flat = |v: Vec3| Vec3::new(v.x, v.y, 0.0);
            let aim_dir = if flat(cmd.aim_dir).length_sq() > 1e-6 {
                cmd.aim_dir
            } else if flat(cmd.move_dir).length_sq() > 1e-6 {
                flat(cmd.move_dir)
            } else {
                Vec3::new(entity_yaw_nem.cos(), entity_yaw_nem.sin(), 0.0)
            };
            let fwd = flat(aim_dir).normalize_or_zero();
            let right = Vec3::new(fwd.y, -fwd.x, 0.0);
            let speed_scale = if cmd.desired_speed > 0.1 { 1.0 } else { 0.0 };
            let (aim_yaw_rad, aim_pitch_rad) = nemesis_dir_to_fb_yaw_pitch(aim_dir);

            BotControlOutput::DirectInput(FrostbiteEntryInputState {
                entity_id: cmd.entity_id,
                domain,
                move_forward: (cmd.move_dir.dot(fwd) * speed_scale).clamp(-1.0, 1.0),
                move_strafe: (cmd.move_dir.dot(right) * speed_scale).clamp(-1.0, 1.0),
                aim_yaw_rad,
                aim_pitch_rad,
                fire_primary: cmd.actions.contains(ActionFlags::FIRE_PRIMARY),
                fire_secondary: cmd.actions.contains(ActionFlags::FIRE_SECONDARY),
                reload: cmd.actions.contains(ActionFlags::RELOAD),
                zoom: cmd.actions.contains(ActionFlags::ZOOM),
                crouch: cmd.actions.contains(ActionFlags::CROUCH),
                prone: cmd.actions.contains(ActionFlags::PRONE),
                sprint: cmd.actions.contains(ActionFlags::SPRINT),
                jump: cmd.actions.contains(ActionFlags::JUMP),
                deploy_parachute: cmd.actions.contains(ActionFlags::DEPLOY_CHUTE),
                interact: cmd.actions.contains(ActionFlags::INTERACT),
                use_gadget: cmd.actions.contains(ActionFlags::USE_GADGET),
                throw_ordnance: cmd.actions.contains(ActionFlags::THROW_ORDNANCE),
                heal_or_revive: cmd.actions.contains(ActionFlags::HEAL_OR_REVIVE),
                repair: cmd.actions.contains(ActionFlags::REPAIR),
                resupply: cmd.actions.contains(ActionFlags::RESUPPLY),
                spot_target: cmd.actions.contains(ActionFlags::SPOT_TARGET),
                desired_slot: cmd.desired_slot,
                switch_primary: false,
                vehicle_throttle: cmd.vehicle_controls.throttle,
                vehicle_steer: cmd.vehicle_controls.steer,
                vehicle_brake: cmd.vehicle_controls.brake,
                vehicle_pitch: cmd.vehicle_controls.pitch,
                vehicle_roll: cmd.vehicle_controls.roll,
                vehicle_yaw: cmd.vehicle_controls.yaw_rate,
                vehicle_collective: cmd.vehicle_controls.collective,
                seat_command: cmd.seat_command,
                gear_up: cmd.actions.contains(ActionFlags::GEAR_UP),
                countermeasure: cmd.actions.contains(ActionFlags::FIRE_COUNTERMEASURE),
                melee: cmd.actions.contains(ActionFlags::MELEE),
            })
        }
    }
}

/// A virtual player's analog axes this tick as causeway-steer's `SteerOutput`: the command's values read by the
/// seat's controller (foot: move; ground vehicles and boats: throttle / brake / steer; helicopters: collective /
/// pedals / cyclic; aeroplanes: throttle / rudder / pitch / roll), with the vehicle's input model (gains and signs
/// [E], identified in the live run).
pub fn steer_output_for(inp: &FrostbiteEntryInputState) -> causeway_steer::SteerOutput {
    let c = crate::causeway_nav::AxisCommand {
        move_forward: inp.move_forward,
        move_strafe: inp.move_strafe,
        throttle: inp.vehicle_throttle,
        steer: inp.vehicle_steer,
        brake: inp.vehicle_brake,
        pitch: inp.vehicle_pitch,
        roll: inp.vehicle_roll,
        yaw: inp.vehicle_yaw,
        collective: inp.vehicle_collective,
        jump: inp.jump,
        crouch: inp.crouch,
        prone: inp.prone,
        sprint: inp.sprint,
        interact: inp.interact,
        parachute: inp.deploy_parachute,
    };
    crate::causeway_nav::steer_output(
        &c,
        crate::causeway_nav::controller_for(inp.domain),
        crate::causeway_nav::InputModel::default(),
    )
}

/// Applies discrete `FrostbiteEntryInputState` actions to a live Frostbite `EntryInputState*`
/// using the verified `SetEntryInput` (`0x0061_2A00`) function under `levelfix::seh`.
///
/// Only called once AIS-rest2 provides a verified per-bot `EntryInputState*` pointer.
///
/// `change_vehicle`: whether ChangeVehicle is down this frame. The caller decides (BOT-LIVE1, `crate::bot_seats`):
/// on foot the game reads the level (held while the bot is in reach of its seat), in a seat the press (an edge to
/// get out). Seat choices other than the game's first free seat are direct calls, not SelectEntry presses.
#[cfg(target_arch = "x86")]
pub fn write_entry_input_guarded(state_ptr: usize, input: &FrostbiteEntryInputState, change_vehicle: bool) {
    use std::ffi::c_void;
    if state_ptr < 0x1_0000 {
        return;
    }
    type StateSetFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32, i32);
    let set_input: StateSetFn = unsafe { std::mem::transmute(STATE_SET_FN) };
    let push_eia = |eia: i32, on: bool| {
        let _ = crate::host::seh::call(
            || {
                unsafe { set_input(state_ptr as *mut c_void, std::ptr::null_mut(), eia, i32::from(on)) };
                0
            },
            None,
        );
    };
    // Verified BFBC2 EntryInputAction indices (extracted from BFBC2Game.exe TypeInfo):
    push_eia(EIA_FIRE, input.fire_primary);
    push_eia(EIA_ALT_FIRE, input.fire_secondary);
    push_eia(EIA_JUMP, input.jump);
    push_eia(EIA_TOGGLE_PARACHUTE, input.deploy_parachute);
    push_eia(EIA_RELOAD, input.reload);
    push_eia(EIA_ZOOM, input.zoom);
    push_eia(EIA_CHANGE_POSE, input.crouch);
    push_eia(EIA_SPRINT, input.sprint);
    push_eia(EIA_INTERACT, input.interact);
    push_eia(EIA_CHANGE_VEHICLE, change_vehicle);
    push_eia(
        EIA_STATIC_GADGET,
        input.use_gadget || input.heal_or_revive || input.repair || input.resupply,
    );
    push_eia(EIA_THROW_GRENADE, input.throw_ordnance);
    // A spot is pressed only where the era's command display shows spots (round BOT-11-14; BFBC1 Faithful: none).
    push_eia(EIA_ORDER, input.spot_target && BOT_SPOT_INPUT.load(Ordering::Relaxed));
    push_eia(EIA_SWITCH_PRIMARY, input.switch_primary);
    push_eia(EIA_FIRE_COUNTERMEASURE, input.countermeasure);
    push_eia(EIA_MELEE_ATTACK, input.melee);
    // In an aeroplane's seat `EiaDynamicGadget2` is the landing gear, held up (BF43-RE-01; the host's gear watch
    // holds it the same way for the human).
    push_eia(EIA_DYNAMIC_GADGET2, input.gear_up || input.desired_slot == Some(4));
    if let Some(slot) = input.desired_slot {
        match slot {
            2 => push_eia(EIA_STATIC_GADGET, true),
            3 => push_eia(EIA_DYNAMIC_GADGET1, true),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// 5. Stateful Adapter & Global Host Lifecycle Hook (wired from `ai_runtime.rs`)
// ---------------------------------------------------------------------------

/// Stateful `opfor-host` adapter owning `NemesisRuntime`, `TacticalAgentManager`, and optional
/// decoded `pathdata.hpd` route-graph layers.
pub struct OpforNemesisAdapter {
    runtime: NemesisRuntime,
    manager: TacticalAgentManager,
    hpd_layers: Vec<(HpdRouteGraph, HpdLayer)>,
    /// Route graphs with fewer nodes are not used (round BOT-MODES-2; [`MIN_ROUTE_NODES`]).
    min_route_nodes: usize,
    default_path: ControlPath,
    tick: u64,
    last_outputs: Vec<BotControlOutput>,
    /// causeway's bridge when the level runs on it (round CW13).
    nav: Option<NavHandle>,
    /// Vehicle entities already spawned into Nemesis.
    vehicles_in_nemesis: BTreeSet<u32>,
    /// Per-bot settings by the host's entity index (the `ServerPlayer` id), applied to the bot's Nemesis agent once
    /// the runtime has registered it (BOT-MOVE1): the manager keys objectives, roles and profiles by `AgentId`
    /// index, which is Nemesis's spawn order (0, 1, ...), not the player id.
    entity_setup: BTreeMap<u32, EntitySetup>,
    /// `[dev] human_ride_request`: each human's last Ride post (clock seconds).
    human_ride_last: BTreeMap<u32, f32>,
    /// The commanders' last logged postures (round BOT-36).
    posture_watch: crate::mode_state::PostureWatch,
    /// The use board's counters last logged (round BOT-08).
    use_stats_logged: nemesis_ai::UseStats,
    /// When the use board was last logged (clock seconds; round BOT-PERF-2: every 10 s while a claim is held).
    use_logged_s: f32,
    /// Each team's hunt orders last logged (round BOT-12).
    hunt_logged: BTreeMap<u16, Vec<u32>>,
    /// Each seated bot's last logged overwatch (vantages chosen, reason, clock s; round BOT-MODES-2).
    overwatch_logged: BTreeMap<u32, (u32, &'static str, f32)>,
    /// Each bot's target choice last logged (round BOT-TARGET-DOMAIN): target, class, weapon.
    target_logged: BTreeMap<u32, (u32, nemesis_ai::TargetClass, Option<nemesis_ai::Arm>)>,
    /// Each Conquest flag's owner as last told to Nemesis (round BOT-41): a `ZoneControlChanged` goes out only when it
    /// changes. Sending every flag every step invalidated every squad order at every plan, so the squads' 20 s
    /// order hysteresis never held and a squad's order flipped between two flags about every second.
    flag_owner_sent: BTreeMap<u32, Option<u16>>,
    /// Each bot's facing (Nemesis yaw, radians) from its last command's aim, by entity index (round BOT-38). The
    /// host's transforms carry no yaw, so every bot's eyes looked along +X whatever way it faced: its field of view
    /// (`SensorConfig::vision_cos_half_fov`) covered only that half of the map.
    facing: BTreeMap<u32, f32>,
    /// Each bot's last command: (intent, fire primary), by entity index (the combat log's fight state).
    last_command: BTreeMap<u32, (HighLevelIntent, bool)>,
    /// Fire only at live full-awareness sight, and each new sighting (rounds BOT-17 / BOT-18).
    awareness: crate::awareness_audit::AwarenessAudit,
    /// Rounds BOT-20 / BOT-22: reaction, time to first hit, aim error, snaps and movement (`bot_aimstat` lines).
    aim_audit: crate::aim_audit::AimAudit,
}

/// One cover event as a `bot_cover` line (round BOT-44): `{"ev":"bot_cover","t","pid","event","why","source","full",
/// "destructible","pos"}`; `why` is the leave reason (null otherwise), `pos` the spot in the game's frame.
pub fn cover_event_line(now_s: f32, pid: u32, e: &nemesis_ai::CoverEvent) -> String {
    let why = match e.kind {
        nemesis_ai::CoverEventKind::Leave(w) => format!("\"{}\"", w.name()),
        _ => "null".to_string(),
    };
    let p = nemesis_to_fb(e.spot.pos);
    format!(
        r#"{{"ev":"bot_cover","t":{now_s:.1},"pid":{pid},"event":"{}","why":{why},"source":"{}","full":{},"destructible":{},"pos":[{:.1},{:.1},{:.1}]}}"#,
        e.kind.name(),
        e.spot.source.name(),
        e.spot.full,
        e.spot.destructible,
        p[0],
        p[1],
        p[2]
    )
}

/// A bot's cover counters for its `bot_combat` line (round BOT-44): `"cover":"<phase>","cov":{...}`; times in
/// seconds (cumulative over the match).
pub fn cover_json(c: Option<&nemesis_ai::CoverStatus>) -> String {
    let Some(c) = c else {
        return "\"cover\":null".to_string();
    };
    let s = &c.stats;
    format!(
        r#""cover":"{}","cov":{{"moves":{},"arrivals":{},"peeks":{},"baked":{},"sampled":{},"in_s":{:.1},"in_fire_s":{:.1},"open_fire_s":{:.1},"reload_s":{:.1},"heal_s":{:.1},"destroyed":{},"exposed":{},"empty":{}}}"#,
        c.phase.name(),
        s.moves,
        s.arrivals,
        s.peeks,
        s.baked,
        s.sampled,
        s.in_cover_s,
        s.in_cover_fire_s,
        s.open_fire_s,
        s.reload_in_cover_s,
        s.heal_in_cover_s,
        s.dropped_destroyed,
        s.dropped_exposed,
        s.searches_empty
    )
}

/// What the host asked for one bot, by entity index, until (and after) it reaches the bot's agent.
#[derive(Copy, Clone, Debug, Default)]
struct EntitySetup {
    objective: Option<Vec3>,
    role: Option<AgentRole>,
    skill: Option<SkillTier>,
    profile: Option<AgentPerformanceProfile>,
    /// Applied to the agent since the last change.
    applied: bool,
}

/// The adapter in the process-wide slot. `TacticalAgentManager` holds its navigation as a `Box<dyn NavWorld>`
/// (no `Send` bound), so the adapter is not `Send` by type.
struct AdapterSlot(OpforNemesisAdapter);

// SAFETY: the adapter is only reached through `GLOBAL_ADAPTER`'s mutex. The one `NavWorld` the host installs is
// `causeway_nav::SharedNav` (plain data behind its own mutex, see `NavHandle`); nothing in it is thread-bound.
unsafe impl Send for AdapterSlot {}

impl std::ops::Deref for AdapterSlot {
    type Target = OpforNemesisAdapter;
    fn deref(&self) -> &OpforNemesisAdapter {
        &self.0
    }
}

impl std::ops::DerefMut for AdapterSlot {
    fn deref_mut(&mut self) -> &mut OpforNemesisAdapter {
        &mut self.0
    }
}

impl OpforNemesisAdapter {
    pub fn new(seed: u64, bounds_min_fb: [f32; 3], bounds_max_fb: [f32; 3], default_path: ControlPath) -> Self {
        let runtime = NemesisRuntime::new(RuntimeConfig {
            seed: WorldSeed(seed),
            capabilities: HostCapabilities {
                provides_spatial_proxy: true,
                supports_host_raycasts: false,
                supports_dynamic_obstacles: true,
                supports_vehicles: true,
                ..HostCapabilities::default()
            },
            replan_budget: WorkBudget { max_items_per_tick: 16 },
            record_replay: false,
        });
        let bounds = Aabb::new(fb_to_nemesis(bounds_min_fb), fb_to_nemesis(bounds_max_fb));
        let mut manager = TacticalAgentManager::new(bounds, 2.0, 0.5, 0.0, bot_sensor(), TelemetryMask::NONE);
        // Theatre commanders for teams 1 and 2; teams 3 and 4 (Squad Deathmatch) get theirs when their squads are
        // first seen (`sync_squads`; round BOT-SQ1).
        let _ = manager.ensure_commander(FactionId(1));
        let _ = manager.ensure_commander(FactionId(2));

        Self {
            runtime,
            manager,
            hpd_layers: Vec::new(),
            min_route_nodes: MIN_ROUTE_NODES,
            default_path,
            tick: 0,
            last_outputs: Vec::new(),
            nav: None,
            vehicles_in_nemesis: BTreeSet::new(),
            entity_setup: BTreeMap::new(),
            human_ride_last: BTreeMap::new(),
            posture_watch: crate::mode_state::PostureWatch::default(),
            use_stats_logged: nemesis_ai::UseStats::default(),
            use_logged_s: 0.0,
            hunt_logged: BTreeMap::new(),
            overwatch_logged: BTreeMap::new(),
            target_logged: BTreeMap::new(),
            flag_owner_sent: BTreeMap::new(),
            facing: BTreeMap::new(),
            last_command: BTreeMap::new(),
            awareness: crate::awareness_audit::AwarenessAudit::default(),
            aim_audit: crate::aim_audit::AimAudit::default(),
        }
    }

    /// A bot's facing (Nemesis yaw) as its last command aimed, if it has one.
    pub fn facing_of(&self, entity_index: u32) -> Option<f32> {
        self.facing.get(&entity_index).copied()
    }

    /// The contact a bot fights or watches: its target choice (round BOT-TARGET-DOMAIN: what its kit can hurt, which
    /// need not be the perception's top threat), else the perception's top threat. The audits judge fire and aim
    /// against this contact (round BOT-BLINDFIRE: judged against the top threat, a shot at a soldier in sight while a
    /// tank out of sight was the top threat counted as blind).
    fn fight_target(&self, agent: nemesis_proto::AgentId) -> Option<&nemesis_ai::ContactRecord> {
        let belief = self.manager.belief_for(agent)?;
        self.manager
            .target_choice(agent)
            .and_then(|c| belief.contacts().find(|r| r.entity_id == c.target))
            .or_else(|| belief.primary_threat())
    }

    /// One bot's fight state for the combat log: last intent, whether it was told to fire, contacts, contacts in
    /// sight, and its primary threat (entity index, distance in metres).
    pub fn combat_state(&self, entity_index: u32) -> Option<BotCombatState> {
        let agent = self.runtime.agents().agent_for_entity(EntityId::new(entity_index, 0))?;
        let belief = self.manager.belief_for(agent)?;
        let (intent, firing) = self.last_command.get(&entity_index).copied()?;
        let my_pos = self
            .runtime
            .components()
            .transforms
            .get(EntityId::new(entity_index, 0))
            .map(|t| t.position);
        let primary = self.fight_target(agent);
        let threat = primary.map(|c| {
            (
                c.entity_id.index(),
                my_pos.map_or(-1.0, |p| p.distance(c.last_known_pos)),
            )
        });
        Some(BotCombatState {
            intent,
            firing,
            contacts: belief.contact_count() as u32,
            visible: belief.contacts().filter(|c| c.currently_visible).count() as u32,
            threat,
            threat_aw: primary.map(|c| c.awareness()),
            threat_src: primary.map(|c| contact_source_name(c.source)),
            fire_gate: self.awareness.fire_gate(entity_index),
        })
    }

    /// Rounds BOT-17 / BOT-18: counts each bot's fire against its primary threat's awareness (`blind_fire` must stay
    /// 0) and, with `[dev] bot_combat_log`, writes a `bot_aware` line for each new sighting of an enemy.
    fn audit_awareness(&mut self, commands: &[AgentCommand], dt_s: f32) {
        self.awareness.tick(dt_s);
        let log = COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) > 0;
        let components = self.runtime.components();
        let agents = self.runtime.agents();
        let mut lines = Vec::new();
        for cmd in commands {
            let Some(belief) = self.manager.belief_for(cmd.agent_id) else {
                continue;
            };
            let me = cmd.entity_id.index();
            let target = self.fight_target(cmd.agent_id).copied();
            self.awareness
                .count_fire(me, target.as_ref(), cmd.actions.contains(ActionFlags::FIRE_PRIMARY));
            if !log {
                continue;
            }
            let my_faction = components.factions.get(cmd.entity_id).copied();
            let Some(my_pos) = components.transforms.get(cmd.entity_id).map(|t| t.position) else {
                continue;
            };
            let targets: Vec<crate::awareness_audit::AuditTarget> = components
                .factions
                .iter()
                .filter(|(id, f)| *id != cmd.entity_id && my_faction.is_some_and(|m| m.hostile_to(Some(**f))))
                .map(|(id, _)| crate::awareness_audit::AuditTarget {
                    id,
                    flags: components.flags.get(id).copied().unwrap_or(EntityStateFlags::NONE),
                    human: agents.agent_for_entity(id).is_none(),
                })
                .collect();
            let dist = |id: EntityId| {
                components
                    .transforms
                    .get(id)
                    .map_or(-1.0, |t| t.position.distance(my_pos))
            };
            lines.extend(self.awareness.sightings(me, belief, &targets, dist));
        }
        let now = self.awareness.clock_s();
        for s in lines {
            if !self.awareness.take_line() {
                break;
            }
            crate::host::log_line(&s.line(now));
        }
    }

    /// Rounds BOT-20 / BOT-22: each bot's aim and movement this step against the truth the host reads (the threat's
    /// true body, never shown to the bot), plus the hits `shot_stats` credited since the last step; with
    /// `[dev] bot_combat_log` a cumulative `bot_aimstat` line every six log periods.
    fn audit_aim(&mut self, commands: &[AgentCommand], dt_s: f32) {
        self.aim_audit.tick(dt_s);
        for (shooter, target) in crate::aim_audit::take_pending_hits() {
            self.aim_audit.note_hit(shooter, target);
        }
        let components = self.runtime.components();
        let posture = |f: EntityStateFlags| {
            nemesis_ai::posture_index(
                f.contains(EntityStateFlags::CROUCHED),
                f.contains(EntityStateFlags::PRONE),
            )
        };
        for cmd in commands {
            let me = cmd.entity_id.index();
            let flags = components
                .flags
                .get(cmd.entity_id)
                .copied()
                .unwrap_or(EntityStateFlags::NONE);
            let on_foot = flags.contains(EntityStateFlags::ALIVE) && !flags.contains(EntityStateFlags::IN_VEHICLE);
            let primary = self.fight_target(cmd.agent_id).copied();
            let eye = components
                .transforms
                .get(cmd.entity_id)
                .map(|t| t.position + Vec3::new(0.0, 0.0, nemesis_ai::EYE_HEIGHT_M[posture(flags)]));
            let body = primary.and_then(|c| {
                let tf = components
                    .flags
                    .get(c.entity_id)
                    .copied()
                    .unwrap_or(EntityStateFlags::NONE);
                components
                    .transforms
                    .get(c.entity_id)
                    .map(|t| t.position + Vec3::new(0.0, 0.0, nemesis_ai::BODY_AIM_HEIGHT_M[posture(tf)]))
            });
            let view = crate::aim_audit::StepView {
                bot: me,
                on_foot,
                aim: cmd.aim_dir,
                move_dir: cmd.move_dir,
                moving: cmd.desired_speed > 0.1 && cmd.move_dir.length_sq() > 1e-6,
                fire: cmd.actions.contains(ActionFlags::FIRE_PRIMARY),
                crouch: cmd.actions.contains(ActionFlags::CROUCH),
                sprint: cmd.actions.contains(ActionFlags::SPRINT),
                threat: primary.map(|c| (c.entity_id.index(), c.engageable())),
                eye,
                body,
            };
            self.aim_audit
                .observe(&view, dt_s, nemesis_ai::HUMAN_MAX_TURN_RATE_RAD_PER_SEC);
        }
        let every = COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) as f32;
        if every > 0.0 && self.aim_audit.line_due(every * 6.0) {
            crate::host::log_line(&self.aim_audit.line());
        }
    }

    /// The aim audit (rounds BOT-20 / BOT-22).
    pub fn aim_audit(&self) -> &crate::aim_audit::AimAudit {
        &self.aim_audit
    }

    /// Every bot's fire counters summed (`blind_fire` must be 0).
    pub fn fire_gate_totals(&self) -> crate::awareness_audit::FireGate {
        self.awareness.totals()
    }

    /// Whether the next step is a theatre-commander replan (the host reads the mode state for it then).
    pub fn mode_state_due(&self) -> bool {
        (self.tick + 1).is_multiple_of(commander_replan_ticks())
    }

    /// Hands the mode state to the manager on a replan tick (`snap.mode` read for it); keeps the last one when the
    /// snapshot has none or its counters are not found yet.
    fn apply_mode_state(&mut self, snap: &FrostbiteWorldSnapshot) {
        if let Some(st) = snap.mode.as_ref().and_then(crate::mode_state::mode_state)
            && self.manager.mode_state() != Some(&st)
        {
            if self.manager.mode_state().is_none_or(|old| old.mode != st.mode) {
                crate::host::log_line(&format!("opfor_nemesis: mode state: {}", st.mode));
            }
            // HOST-11-LIVE: the objectives and flags as read, once at the start and on each change (a live
            // check that no M-COM reads destroyed at round start and that flags follow captures).
            let key = |m: &nemesis_ai::ModeState| {
                (
                    m.objectives_remaining,
                    m.objectives.iter().map(|o| o.charge).collect::<Vec<_>>(),
                    m.teams.iter().map(|t| t.flags_held).collect::<Vec<_>>(),
                )
            };
            if self.manager.mode_state().is_none_or(|old| key(old) != key(&st)) {
                crate::host::log_line(&crate::mode_state::describe(&st));
            }
            self.manager.set_mode_state(Some(st));
        }
    }

    /// Logs each commander's posture when it changes (on replan ticks).
    fn log_postures(&mut self) {
        for team in 1..=4u16 {
            let Some(posture) = self.manager.team_plan(FactionId(team)).map(|p| p.posture) else {
                continue;
            };
            let before = self.posture_watch.last(team);
            if let Some(line) = self.posture_watch.observe(team, posture, self.manager.mode_state()) {
                crate::host::log_line(&line);
                // The same change as a JSON line (round BOT-MODES-2: train 2's analysis looked for one).
                crate::host::log_line(&format!(
                    r#"{{"ev":"bot_mode","kind":"posture","team":{team},"from":"{before:?}","to":"{posture:?}","mode":"{}"}}"#,
                    self.manager.mode_state().map_or("-", |m| m.mode.as_str()),
                ));
            }
            // Hunting squads (round BOT-12): each team's hunt targets, when they change.
            let hunt: Vec<u32> = self
                .manager
                .team_plan(FactionId(team))
                .map(|p| {
                    p.tasks
                        .iter()
                        .filter_map(|t| t.zone.map(|z| z.0))
                        .filter(|z| *z >= nemesis_ai::HUNT_SEARCH_ZONE_BASE)
                        .collect()
                })
                .unwrap_or_default();
            if !hunt.is_empty() && self.hunt_logged.get(&team) != Some(&hunt) {
                let profile = self.manager.mode_profile(FactionId(team));
                crate::host::log_line(&format!(
                    r#"{{"ev":"bot_mode","kind":"hunt","team":{team},"phase":"{:?}","zones":{hunt:?}}}"#,
                    profile.phase
                ));
                self.hunt_logged.insert(team, hunt);
            }
        }
        // Objectives used by holding interact (round BOT-08): claims, uses started, give-ups.
        let stats = self.manager.use_board().stats;
        let now = self.manager.clock_s();
        let board = self.manager.use_board();
        // round BOT-PERF-2: also every 10 s while a point is claimed, with where the claimant stands and its plan;
        // a diagnostic, so only with `[dev] bot_combat_log` (review BP4 N5), and a restarted clock starts it over
        if now < self.use_logged_s {
            self.use_logged_s = now;
        }
        let claimed = board.points().iter().any(|p| board.claimant(p.zone).is_some());
        let periodic = COMBAT_LOG_EVERY_S.load(Ordering::Acquire) > 0 && claimed && now - self.use_logged_s >= 10.0;
        if stats != self.use_stats_logged || periodic {
            let fb = |v: Vec3| {
                let f = nemesis_to_fb(v);
                format!("[{:.2},{:.2},{:.2}]", f[0], f[1], f[2])
            };
            let points: Vec<String> = board
                .points()
                .iter()
                .map(|p| {
                    let claim = board.claim_state(p.zone).map_or_else(String::new, |(a, stand, using)| {
                        let nav = self.manager.nav_status(a);
                        format!(
                            r#","stand":{},"using":{using},"goal":{},"legs":{},"last_failure":"{:?}""#,
                            stand.map_or_else(|| "null".to_string(), fb),
                            nav.as_ref().and_then(|n| n.goal).map_or_else(|| "null".to_string(), fb),
                            nav.as_ref().map_or(0, |n| n.legs.len()),
                            nav.as_ref().and_then(|n| n.stats.last_failure),
                        )
                    });
                    format!(
                        r#"{{"zone":{},"team":{},"kind":"{:?}","claimant":{},"pos":{},"facing":{}{claim}}}"#,
                        p.zone.0,
                        p.team.0,
                        p.kind,
                        board
                            .claimant(p.zone)
                            .and_then(|a| self.runtime.agents().get(a))
                            .map(|r| r.entity_id)
                            .map_or_else(|| "null".to_string(), |e: EntityId| e.index().to_string()),
                        fb(p.position),
                        p.facing.map_or_else(|| "null".to_string(), fb),
                    )
                })
                .collect();
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_mode","kind":"use","t":{now:.1},"claims":{},"uses_started":{},"timeouts":{},"points":[{}]}}"#,
                stats.claims,
                stats.uses_started,
                stats.timeouts,
                points.join(",")
            ));
            self.use_stats_logged = stats;
            self.use_logged_s = now;
        }
    }

    /// The Nemesis agent index of the host's entity (`None` until the runtime has registered it).
    /// The game's reading of a bot's weapon in hand (round BOT-40, `crate::weapon_state`), handed to its agent.
    pub fn set_weapon_reading(&mut self, entity_index: u32, reading: Option<nemesis_ai::WeaponReading>) {
        if let Some(agent) = self.agent_index_of(entity_index) {
            self.manager.set_weapon_reading(agent, reading);
        }
    }

    pub fn agent_index_of(&self, entity_index: u32) -> Option<u32> {
        self.runtime
            .agents()
            .agent_for_entity(EntityId::new(entity_index, 0))
            .map(|a| a.index())
    }

    /// Active agents with a navigation goal that hold a plan to it, and active agents with a goal (round BOT-PERF-1:
    /// the bot_lock line's share of bots with a plan to their goal); and why those without one have none, by their
    /// last plan failure ([`lock_diag::UNPLANNED_WHY`]; round BOT-PERF-2: MP_012GR's share fell after its first M-COM
    /// fell, with nothing in the log to say why).
    pub fn planned_bots(&self) -> (u32, u32, [u32; 5]) {
        let (mut planned, mut bots) = (0u32, 0u32);
        let mut why = [0u32; 5];
        for r in self.runtime.agents().iter() {
            // active only (review BP1 N4: a spawned agent has not had its first tick to plan)
            if r.state != nemesis_core::lifecycle::AgentLifecycleState::Active {
                continue;
            }
            let Some(s) = self.manager().nav_status(r.agent_id).filter(|s| s.goal.is_some()) else {
                continue;
            };
            bots += 1;
            if s.legs.is_empty() {
                why[lock_diag::unplanned_index(s.stats.last_failure)] += 1;
            } else {
                planned += 1;
            }
        }
        (planned, bots, why)
    }

    /// The bots with a goal and no plan (round BOT-PERF-2: what the planned share's misses are): per bot its entity
    /// index, position and goal (Frostbite frame) and its last plan failure, as JSON objects.
    pub fn unplanned_bots(&self) -> Vec<String> {
        let comps = self.runtime.components();
        let fb = |v: Vec3| {
            let f = nemesis_to_fb(v);
            format!("[{:.1},{:.1},{:.1}]", f[0], f[1], f[2])
        };
        self.runtime
            .agents()
            .iter()
            .filter(|r| r.state == nemesis_core::lifecycle::AgentLifecycleState::Active)
            .filter_map(|r| {
                let s = self.manager().nav_status(r.agent_id)?;
                let goal = s.goal.filter(|_| s.legs.is_empty())?;
                let pos = comps.transforms.get(r.entity_id).map(|t| t.position)?;
                Some(format!(
                    r#"{{"pid":{},"pos":{},"goal":{},"why":"{}"}}"#,
                    r.entity_id.index(),
                    fb(pos),
                    fb(goal),
                    lock_diag::UNPLANNED_WHY[lock_diag::unplanned_index(s.stats.last_failure)],
                ))
            })
            .collect()
    }

    /// Hands every changed per-entity setting to its agent, once the agent exists.
    fn apply_entity_setup(&mut self) {
        for (&entity, setup) in &mut self.entity_setup {
            if setup.applied {
                continue;
            }
            let Some(agent) = self
                .runtime
                .agents()
                .agent_for_entity(EntityId::new(entity, 0))
                .map(|a| a.index())
            else {
                continue;
            };
            if let Some(tier) = setup.skill {
                self.manager.set_skill_tier(agent, tier);
            }
            if let Some(p) = setup.profile {
                self.manager.set_performance_profile(agent, p);
            }
            if let Some(r) = setup.role {
                self.manager.set_agent_role(agent, r);
            }
            if let Some(o) = setup.objective {
                self.manager.set_objective(agent, o);
            }
            setup.applied = true;
        }
    }

    /// `[dev] bot_input_probe = N` (BOT-MOVE1): every `N * 5` steps, each agent's command and navigation state
    /// (intent, move, speed, seat command, contacts, leg phase and plan, the executor's counters, objective).
    fn log_decisions(&self, commands: &[AgentCommand]) {
        let every = BOT_INPUT_PROBE_EVERY.load(Ordering::Relaxed);
        if every == 0
            || !self.tick.is_multiple_of(u64::from(every) * 5)
            || BOT_DECIDE_LINES.fetch_add(commands.len() as u32, Ordering::Relaxed) >= 6000
        {
            return;
        }
        for cmd in commands {
            let e = cmd.entity_id.index();
            let nav = self.manager.nav_status(cmd.agent_id);
            let contacts = self.manager.belief_for(cmd.agent_id).map_or(0, |b| b.contact_count());
            let threat = self
                .manager
                .belief_for(cmd.agent_id)
                .and_then(|b| b.primary_threat())
                .map(|c| c.entity_id.index());
            crate::host::log_line(&format!(
                "bot_decide: tick={} pid={e} agent={} intent={:?} move=({:.2},{:.2}) speed={:.2} seat={:?}                  contacts={contacts} threat={threat:?} phase={:?} leg={}/{:?} stats={:?} objective={:?} goal={:?} perch={:?} lane={:?}",
                self.tick,
                cmd.agent_id.index(),
                cmd.intent,
                cmd.move_dir.x,
                cmd.move_dir.y,
                cmd.desired_speed,
                cmd.seat_command,
                nav.as_ref().map(|n| n.phase),
                nav.as_ref().map_or(0, |n| n.leg_index),
                nav.as_ref().map(|n| n.legs.clone()).unwrap_or_default(),
                nav.as_ref().map(|n| n.stats),
                self.agent_objective_fb(e),
                nav.as_ref().and_then(|n| n.goal).map(nemesis_to_fb),
                nav.as_ref().and_then(|n| n.perch).map(|p| nemesis_to_fb(p.pos)),
                nav.as_ref().and_then(|n| n.lane).map(|l| l.1),
            ));
        }
    }

    /// An entity's Nemesis transform: its position, and the bot's facing when it has one (round BOT-38).
    fn transform_of(&self, entity: EntityId, pos_fb: [f32; 3]) -> Transform {
        let t = Transform::from_position(fb_to_nemesis(pos_fb));
        match self.facing.get(&entity.index()) {
            Some(&yaw_rad) => Transform { yaw_rad, ..t },
            None => t,
        }
    }

    fn setup_mut(&mut self, entity_index: u32) -> &mut EntitySetup {
        let s = self.entity_setup.entry(entity_index).or_default();
        s.applied = false;
        s
    }

    /// Runs the level's bots on causeway: the bridge becomes the manager's `NavWorld` (round CW13).
    pub fn install_causeway(&mut self, nav: NavHandle) {
        // the new bridge's failed-plan memo counters start at zero (re-review BOT-PERF-0b N2)
        lock_diag::memo_reset();
        self.manager.set_nav_world(Box::new(nav.world()));
        self.nav = Some(nav);
    }

    /// A seated bot's eye, by entity index (round BOT-45): its seat's gun or camera; `None` clears it.
    pub fn set_seat_eye(&mut self, entity_index: u32, eye: Option<nemesis_ai::SeatEye>) {
        self.manager.set_seat_eye(EntityId::new(entity_index, 0), eye);
    }

    /// A seated bot's craft, by entity index (round BOT-15; `crate::craft`): a driver of a helicopter, aeroplane or
    /// boat flies or steers it with nemesis's pilot; `None` clears it.
    pub fn set_craft(&mut self, entity_index: u32, craft: Option<nemesis_ai::CraftState>) {
        self.manager.set_craft(EntityId::new(entity_index, 0), craft);
    }

    /// What a bot's pilot did on its last step, by entity index: the output and its axis-sign flips so far.
    pub fn pilot_output(&self, entity_index: u32) -> Option<(nemesis_ai::PilotOutput, u32)> {
        let entity = EntityId::new(entity_index, 0);
        let po = self.manager.pilot_output_of(entity)?;
        Some((po, self.manager.pilot_flips_of(entity)))
    }

    /// Whether a seated bot's seat has a gun of its own (round BOT-45b; `crate::vehicle_weapons`): an armed crew
    /// keeps its seat at the end of a drive, and its driver's overwatch moves it when it sees nothing.
    pub fn set_seat_gun(&mut self, entity_index: u32, armed: bool) {
        self.manager.set_seat_gun(EntityId::new(entity_index, 0), armed);
    }

    /// What a seated soldier is to the other side's weapons, by entity index (round BOT-TARGET-DOMAIN): its seat's
    /// vehicle class; `None` clears it (on foot, or a seat whose vehicle is not known).
    pub fn set_seat_class(&mut self, entity_index: u32, class: Option<nemesis_ai::TargetClass>) {
        self.manager.set_seat_class(EntityId::new(entity_index, 0), class);
    }

    /// Rockets a bot's launcher slot has left (round BOT-TARGET-DOMAIN); `None`: unknown.
    pub fn set_launcher_rounds(&mut self, entity_index: u32, rounds: Option<u32>) {
        if let Some(agent) = self.agent_index_of(entity_index) {
            self.manager.set_launcher_rounds(agent, rounds);
        }
    }

    /// A bot's kit weapons as their DICE data reads (round BOT-TARGET-DOMAIN-2; `crate::weapon_state::kit_arms`);
    /// `None`: the role's kit.
    pub fn set_kit_arms(&mut self, entity_index: u32, arms: Option<nemesis_ai::KitArms>) {
        if let Some(agent) = self.agent_index_of(entity_index) {
            self.manager.set_kit_arms(agent, arms);
        }
    }

    /// A seated bot's seat guns as their DICE data reads (round BOT-TARGET-DOMAIN-2;
    /// `crate::vehicle_weapons::seat_arms`); `None`: on foot, or unread.
    pub fn set_seat_arms(&mut self, entity_index: u32, arms: Option<nemesis_ai::SeatArms>) {
        if let Some(agent) = self.agent_index_of(entity_index) {
            self.manager.set_seat_arms(agent, arms);
        }
    }

    /// AT mines a bot's kit has left (round BOT-TARGET-DOMAIN-2; `crate::weapon_state::mine_rounds`).
    pub fn set_mine_rounds(&mut self, entity_index: u32, rounds: Option<u32>) {
        if let Some(agent) = self.agent_index_of(entity_index) {
            self.manager.set_mine_rounds(agent, rounds);
        }
    }

    /// A bot's `bot_target` line (round BOT-TARGET-DOMAIN), when its target, the target's class or its weapon
    /// changed: `arm` is `primary`, `launcher`, `secondary` (a seat's `EiaAltFire` gun) or `none` (it holds fire:
    /// nothing of use against that class).
    pub fn target_line(&mut self, entity_index: u32, now_s: f32) -> Option<String> {
        let agent = self.runtime.agents().agent_for_entity(EntityId::new(entity_index, 0))?;
        let Some(c) = self.manager.target_choice(agent) else {
            self.target_logged.remove(&entity_index);
            return None;
        };
        let key = (c.target.index(), c.class, c.arm);
        if self.target_logged.get(&entity_index) == Some(&key) {
            return None;
        }
        self.target_logged.insert(entity_index, key);
        let comps = self.runtime.components();
        let dist = comps
            .transforms
            .get(EntityId::new(entity_index, 0))
            .zip(comps.transforms.get(c.target))
            .map_or(-1.0, |(a, b)| a.position.distance(b.position));
        Some(format!(
            r#"{{"ev":"bot_target","t":{now_s:.1},"pid":{entity_index},"target":{},"class":"{}","arm":"{}","dist":{dist:.1}}}"#,
            c.target.index(),
            c.class.label(),
            c.arm.map_or("none", nemesis_ai::Arm::label)
        ))
    }

    /// A seated bot's overwatch line (round BOT-MODES-2; train 2 counted 0 overwatch moves with no line to say
    /// why): logged when it chooses a vantage, and when the reason it stays changes (at most every 10 s).
    pub fn overwatch_line(&mut self, entity_index: u32, now_s: f32) -> Option<String> {
        let agent = self.runtime.agents().agent_for_entity(EntityId::new(entity_index, 0))?;
        let (moves, vantage, why) = self.manager.overwatch_status(agent)?;
        let due = match self.overwatch_logged.get(&entity_index) {
            None => true,
            Some(&(m, w, t)) => m != moves || (w != why && now_s - t >= 10.0),
        };
        if !due {
            return None;
        }
        self.overwatch_logged.insert(entity_index, (moves, why, now_s));
        let vantage = vantage.map(nemesis_to_fb).map_or_else(
            || "null".to_string(),
            |p| format!("[{:.1},{:.1},{:.1}]", p[0], p[1], p[2]),
        );
        Some(format!(
            r#"{{"ev":"bot_veh","t":{now_s:.1},"pid":{entity_index},"kind":"overwatch","moves":{moves},"why":"{why}","vantage":{vantage}}}"#
        ))
    }

    /// The cover events since the last call as `bot_cover` log lines (round BOT-44; positions in the game's frame).
    /// Peeks are left out (counted in the fight-state line's `cov`); claims, arrivals and leaves carry the spot.
    pub fn cover_lines(&mut self, now_s: f32) -> Vec<String> {
        self.manager
            .take_cover_events()
            .into_iter()
            .filter(|e| !matches!(e.event.kind, nemesis_ai::CoverEventKind::Peek))
            .map(|e| cover_event_line(now_s, e.entity.index(), &e.event))
            .collect()
    }

    /// A bot's cover state (round BOT-44), by entity index.
    pub fn cover_of(&self, entity_index: u32) -> Option<nemesis_ai::CoverStatus> {
        let agent = self.runtime.agents().agent_for_entity(EntityId::new(entity_index, 0))?;
        self.manager.cover_status(agent)
    }

    /// The runtime blocks the bots' stuck ladder placed (ROADMAP 11.1 / 11.2): how many are live.
    pub fn area_blocks_live(&self) -> usize {
        self.manager.area_blocks().blocks().len()
    }

    /// The level's ground cover for the bots' sight (round BOT-17; `None`: no grass).
    pub fn set_concealment(&mut self, grid: Option<nemesis_ai::ConcealmentGrid>) {
        self.manager.set_concealment(grid);
    }

    /// The human's grass setting: grass hides soldiers from bots only as far as the human's renderer draws it.
    pub fn set_grass_view(&mut self, view: nemesis_ai::GrassView) {
        self.manager.set_grass_view(view);
    }

    /// causeway's bridge, when installed.
    pub fn causeway(&self) -> Option<&NavHandle> {
        self.nav.as_ref()
    }

    /// The manager (tests, probes).
    pub fn manager(&self) -> &TacticalAgentManager {
        &self.manager
    }

    /// Which of `points_fb` a soldier can walk to from at least one of the others, on the level's navigation
    /// (round BOT-38); `None` without navigation. See [`foot_linked`].
    pub fn foot_linked_fb(&self, points_fb: &[[f32; 3]]) -> Option<Vec<bool>> {
        let nw = self.manager.nav_world()?;
        let pts: Vec<Vec3> = points_fb.iter().map(|p| fb_to_nemesis(*p)).collect();
        Some(foot_linked(nw, &pts))
    }

    /// Hands the polled squads to nemesis (one squad node per game squad under its team's commander; round
    /// BOT-SQ1) and returns every squad action for the game: joins and leaders from this sync, bot leaders'
    /// orders from the command layer's steps since the last call.
    pub fn sync_squads(&mut self, poller: &crate::bot_squads::SquadPoller, now_s: f32) -> Vec<SquadAction> {
        let observed = poller.observations(|pid| self.agent_index_of(pid));
        let mut actions = self.manager.sync_game_squads(&observed, now_s);
        actions.extend(self.manager.take_squad_actions());
        actions
    }

    /// A squad order the game shows (the squad's newest member order).
    pub fn observe_squad_order(&mut self, o: &crate::bot_squads::ObservedOrder, now_s: f32) -> OrderVerdict {
        self.manager.game_squads_mut().observe_order(
            FactionId(o.team),
            o.squad,
            MemberId(o.leader),
            ZoneId(o.zone),
            fb_to_nemesis(o.pos_fb),
            o.kind,
            o.seq,
            now_s,
        )
    }

    /// A human's Ride request (`[dev] human_ride_request`), refreshed at most every 10 s.
    pub fn post_human_ride(&mut self, pid: u32, team_id: u16, pos: Vec3) {
        let now = self.manager.clock_s();
        if self.human_ride_last.get(&pid).is_some_and(|&t| now - t < 10.0) {
            return;
        }
        self.human_ride_last.insert(pid, now);
        let id = self.manager.game_squads_mut().requests_mut(FactionId(team_id)).post(
            MemberId(pid),
            nemesis_ai::RequestKind::Ride,
            pos,
            None,
            now,
        );
        crate::host::log_line(&format!(
            r#"{{"ev":"bot_veh","t":{now:.1},"kind":"ride_request","human":{pid},"team":{team_id},"id":{},"pos":[{:.1},{:.1},{:.1}]}}"#,
            id.0, pos.x, pos.y, pos.z
        ));
    }

    /// Squad Deathmatch's search points (round BOT-12), Frostbite positions with weights.
    pub fn set_search_points_fb(&mut self, points: &[([f32; 3], f32)]) {
        let pts: Vec<nemesis_ai::SearchPoint> = points
            .iter()
            .map(|&(p, weight)| nemesis_ai::SearchPoint {
                position: fb_to_nemesis(p),
                weight,
            })
            .collect();
        self.manager.set_search_points(&pts);
    }

    /// This tick's stationary guns (round BOT-LIVE1).
    pub fn set_emplacements(&mut self, guns: &[nemesis_ai::Emplacement]) {
        self.manager.set_emplacements(guns);
    }

    /// The smallest route graph used as navigation (round BOT-MODES-2; default [`MIN_ROUTE_NODES`]).
    pub fn set_min_route_nodes(&mut self, nodes: usize) {
        self.min_route_nodes = nodes;
    }

    /// The bots' communications since the last call (round BOT-11-14): spots, requests, claims.
    pub fn take_comms(&mut self) -> Vec<nemesis_ai::CommsEvent> {
        self.manager.take_comms_events()
    }

    /// The player id of a bot's agent (its game squad member), for carrying out its communications.
    pub fn pid_of_agent(&self, agent: nemesis_proto::AgentId) -> Option<u32> {
        self.manager
            .game_squads()
            .member_of_agent(agent)
            .map(|(_, m)| m.member.0)
    }

    /// A spot the game shows `team` on the player `pid` (a human's, auto-spot, or a bot's own echoed): that team's
    /// bots count it as spotted from the next tick, as the team's players see it on the minimap.
    pub fn observe_game_spot(&mut self, team: u16, pid: u32) {
        self.manager
            .observe_spot(FactionId(team), EntityId::new(pid, 0), Tick(self.tick));
    }

    /// Decision B2's switch: a bot squad leader hands the lead to a human who joins (on by default).
    pub fn set_squad_lead_to_human(&mut self, on: bool) {
        self.manager.game_squads_mut().config_mut().hand_lead_to_human = on;
    }

    /// Decodes a Kynogon `pathdata.hpd` file and keeps its route graph as one layer of the level's
    /// navigation (used by [`Self::select_nav_source`] when there is no side file).
    pub fn load_hpd_bytes(&mut self, data: &[u8], layer: HpdLayer) -> Result<HpdDecodeSummary, String> {
        let graph = crate::hpd_nav::decode_hpd_route_graph(data)?;
        let summary = graph.summary();
        self.hpd_layers.push((graph, layer));
        Ok(summary)
    }

    /// Picks the level's navigation: the traversal side file when it has polygons, else the decoded
    /// `pathdata.hpd` route graph(s) as a route `NavMesh`, else Nemesis's flat grid. Returns the source to log.
    pub fn select_nav_source(
        &mut self,
        side: Option<(&[NavKitPoly], &[NavKitPortal])>,
        sector_offset_x: f32,
        sector_offset_z: f32,
    ) -> NavSource {
        if let Some((polys, portals)) = side.filter(|(p, _)| !p.is_empty()) {
            self.load_navkit_mesh(sector_offset_x, sector_offset_z, polys, portals);
            return NavSource::TraversalSideFile {
                polys: polys.len(),
                portals: portals.len(),
            };
        }
        // Round BOT-MODES-2: a route graph too small to cover a level is no navigation. DICE's Vietnam levels ship
        // a 3,328-byte infantry pathdata.hpd (NAM_MP_002CQ: 13 nodes, 12 edges, every flag off it); planned on it,
        // live-train-2's bots never left their spawn. Real levels have thousands (BFBC2 / BF1943 / BFBC1: 1,251 to
        // 490,040 infantry nodes in the live logs), so below MIN_ROUTE_NODES the flat grid is used instead.
        let min_nodes = self.min_route_nodes;
        let layers: Vec<(&HpdRouteGraph, HpdLayer)> = self
            .hpd_layers
            .iter()
            .filter(|(g, _)| g.nodes.len() >= min_nodes.max(1))
            .map(|(g, l)| (g, *l))
            .collect();
        if layers.is_empty() {
            return NavSource::FlatGrid;
        }
        let (mesh, stats) = crate::hpd_nav::build_route_navmesh(&layers);
        let counts = layers.iter().map(|(g, l)| (*l, g.nodes.len(), g.edges.len())).collect();
        // BOT-39: the infantry graph as the manager's NavWorld (snapped starts and goals, A* over the edges, the
        // leg executor, terrain sight lines); the polygon mesh alone planned only from on top of a 2 m node square,
        // so bots never left their spawn on a level without a causeway bake (every BF1943 and BFBC1 level).
        let world = layers
            .iter()
            .find(|(_, l)| *l == HpdLayer::Infantry)
            .map(|(g, _)| crate::hpd_world::HpdWorld::from_graph(g));
        self.manager.set_navmesh(mesh);
        if let Some(w) = world.filter(|w| !w.is_empty()) {
            self.manager.set_nav_world(Box::new(w));
        }
        NavSource::HpdRouteGraph {
            layers: counts,
            mesh: stats,
        }
    }

    /// Loads NavKit / traversal v3 polygons & portals into Nemesis's 3D `NavMesh`.
    pub fn load_navkit_mesh(
        &mut self,
        sector_offset_x: f32,
        sector_offset_z: f32,
        polys: &[NavKitPoly],
        portals: &[NavKitPortal],
    ) {
        let mesh = build_nemesis_navmesh(sector_offset_x, sector_offset_z, polys, portals);
        self.manager.set_navmesh(mesh);
    }

    /// A bot's objective, by the host's entity index (the player id; reaches the agent once it exists).
    pub fn set_agent_objective_fb(&mut self, entity_index: u32, pos_fb: [f32; 3]) {
        self.setup_mut(entity_index).objective = Some(fb_to_nemesis(pos_fb));
        self.apply_entity_setup();
    }

    /// A bot's objective (Frostbite position), if one was set.
    pub fn agent_objective_fb(&self, entity_index: u32) -> Option<[f32; 3]> {
        self.entity_setup
            .get(&entity_index)
            .and_then(|s| s.objective)
            .map(nemesis_to_fb)
    }

    /// The objective the team's commander gave a bot's squad (round BOT-37), Frostbite position; `None` while there is
    /// no plan for it (the agent not registered yet, no objectives, no squad, no order on an objective).
    ///
    /// A game squad's current order first (the commander's planned mission once placed, or its human leader's
    /// order), then its planned mission, then the commander plan's task for the squad; a bot outside the game
    /// squads takes its squad node's active order from the command graph. The commander plans only from the team's
    /// own reports and what every player sees (`ModeState`), so this is no knowledge a human in that seat lacks.
    pub fn plan_objective_fb(&self, entity_index: u32) -> Option<[f32; 3]> {
        let agent = self.runtime.agents().agent_for_entity(EntityId::new(entity_index, 0))?;
        let m = &self.manager;
        let pos = if let Some(sq) = m.game_squads().squad_of_agent(agent) {
            sq.order
                .map(|o| o.position)
                .or(sq.planned.map(|p| p.position))
                .or_else(|| {
                    m.team_plan(sq.team)
                        .and_then(|p| p.task(u32::from(sq.squad)))
                        .filter(|t| t.zone.is_some())
                        .map(|t| t.position)
                })
        } else {
            let g = m.command_graph();
            g.node_for_agent(agent)
                .and_then(|n| g.node(n))
                .and_then(|n| n.parent)
                .and_then(|p| g.node(p))
                .and_then(|p| p.active_order)
                .and_then(|o| mission_position(&o.mission))
        }?;
        Some(nemesis_to_fb(pos))
    }

    /// A bot's skill tier, by entity index.
    pub fn set_agent_skill(&mut self, entity_index: u32, tier: SkillTier) {
        let s = self.setup_mut(entity_index);
        s.skill = Some(tier);
        s.profile = None;
        self.apply_entity_setup();
    }

    /// A bot's performance profile, by entity index.
    pub fn set_agent_performance_profile(&mut self, entity_index: u32, profile: AgentPerformanceProfile) {
        self.setup_mut(entity_index).profile = Some(profile);
        self.apply_entity_setup();
    }

    /// Forgets a pid's profile and role (round BOT-JOIN-1: the player left; the engine reuses pids).
    pub fn forget_agent_setup(&mut self, entity_index: u32) {
        self.entity_setup.remove(&entity_index);
    }

    /// A bot's role, by entity index.
    pub fn set_agent_role(&mut self, entity_index: u32, role: AgentRole) {
        self.setup_mut(entity_index).role = Some(role);
        self.apply_entity_setup();
    }

    pub fn export_tactical_memory(&self, team_id: u16) -> Option<Vec<u8>> {
        self.manager.export_tactical_memory(FactionId(team_id))
    }

    pub fn import_tactical_memory(&mut self, team_id: u16, bytes: &[u8]) -> Result<(), MemoryError> {
        self.manager.import_tactical_memory(FactionId(team_id), bytes)
    }

    /// World Reader entry point: ingests a complete `FrostbiteWorldSnapshot` (entities, flags,
    /// M-COMs, tickets), steps Nemesis, and returns mapped Path A / Path B outputs.
    pub fn ingest_world_snapshot(&mut self, snap: &FrostbiteWorldSnapshot) -> &[BotControlOutput] {
        self.tick += 1;
        let mut input = WorldStepInput::empty(Tick(self.tick), snap.dt_seconds.max(1.0 / 120.0));
        let replan = self.tick.is_multiple_of(commander_replan_ticks());
        if replan {
            self.apply_mode_state(snap);
        }

        // Update Conquest flags & emit ZoneControlChanged events.
        for flag in &snap.flags {
            self.manager.upsert_zone_objective(ZoneObjective {
                zone_id: ZoneId(flag.zone_id),
                position: fb_to_nemesis(flag.pos_fb),
                owner: flag.owner_team.map(FactionId),
                strategic_value: if snap.team1_tickets < 25 || snap.team2_tickets < 25 {
                    1.5 // Urgent endgame ticket pressure
                } else {
                    1.0
                },
                contested: flag.contested,
            });
            if self.flag_owner_sent.insert(flag.zone_id, flag.owner_team) != Some(flag.owner_team) {
                input.events.push(WorldEvent::ZoneControlChanged {
                    zone: ZoneId(flag.zone_id),
                    owner: flag.owner_team.map(FactionId),
                });
            }
        }

        // Update Rush M-COMs (armed M-COMs get urgent strategic priority). A later stage's M-COMs are objectives once
        // their stage starts (round BOT-37); a destroyed one leaves the plan through the mode state's charge.
        for mcom in &snap.mcoms {
            if mcom.destroyed || !mcom.in_play {
                continue;
            }
            self.manager.upsert_zone_objective(ZoneObjective {
                zone_id: ZoneId(mcom.zone_id),
                position: fb_to_nemesis(mcom.pos_fb),
                owner: Some(FactionId(mcom.defender_team)),
                strategic_value: if mcom.armed { 2.0 } else { 1.2 },
                contested: mcom.armed,
            });
        }
        // Round BOT-08: the M-COMs in play as use points: unarmed ones for the attackers to arm, armed ones for the
        // defenders to defuse (every player's HUD marks them; a planted charge blinks).
        let uses = use_points(&snap.mcoms);
        self.manager.set_use_points(&uses);

        for s in &snap.spawns {
            let flags = entity_state_flags(s.alive, s.in_vehicle, &s.cues);
            if s.is_ai {
                let e = s.entity_id.index();
                let setup = self.setup_mut(e);
                setup.role = Some(s.role);
                // Ensure newly spawned autonomous bots immediately receive an active map objective.
                if setup.objective.is_none()
                    && let Some(obj_pos) = pick_objective_fb(&snap.flags, &snap.mcoms, s.team_id, s.pos_fb, e)
                {
                    setup.objective = Some(fb_to_nemesis(obj_pos));
                }
            }
            input.spawns.push(EntitySpawn {
                entity_id: s.entity_id,
                faction: FactionId(s.team_id),
                domain: s.domain,
                transform: self.transform_of(s.entity_id, s.pos_fb),
                velocity: fb_to_nemesis(s.vel_fb),
                health: s.health,
                max_health: s.max_health,
                flags,
                autonomous: s.is_ai,
            });
        }

        for u in &snap.updates {
            let flags = entity_state_flags(u.alive, u.in_vehicle, &u.cues);
            input.updates.push(EntityUpdate {
                entity_id: u.entity_id,
                transform: self.transform_of(u.entity_id, u.pos_fb),
                velocity: fb_to_nemesis(u.vel_fb),
                health: u.health,
                flags,
                // Nemesis protocol 0.5 (round BOT-PROTO-05): the side and the seat's domain on every update, so a
                // human who changes team or boards a vehicle is that on this frame. A bot's domain stays out: its
                // seats are driven through the leg executor and nemesis's pilot (BOT-15), and a vehicle domain would
                // hand an air or naval bot to nemesis's simple domain controllers instead.
                faction: Some(FactionId(u.team_id)),
                domain: (!u.is_ai).then_some(u.domain),
            });
        }

        input.despawns.extend_from_slice(&snap.despawns);
        input.events.extend_from_slice(&snap.events);

        // causeway: vehicles as Nemesis entities (the bridge reads their poses in `observe`), registered with the
        // bridge when first seen; navigation events as recorded `WorldEvent::Nav`s.
        if let Some(nav) = self.nav.as_ref() {
            for v in &snap.vehicles {
                let id = v.entity_id.index();
                let pos = fb_to_nemesis(v.pos_fb);
                let transform = Transform {
                    yaw_rad: v.yaw_nem,
                    ..Transform::from_position(pos)
                };
                let flags = EntityStateFlags(if v.alive { EntityStateFlags::ALIVE.0 } else { 0 });
                let health = if v.alive { 100.0 } else { 0.0 };
                if self.vehicles_in_nemesis.insert(id) {
                    let lv = &nav.level;
                    let pos_cw = crate::causeway_nav::fb_to_cw(v.pos_fb);
                    let team = u8::try_from(v.team_id).unwrap_or(0);
                    match crate::causeway_nav::vehicle_template(v.kind, &lv.classes, team, pos_cw, &lv.sites) {
                        Some(t) => nav.register_vehicle(v.entity_id, t),
                        None => crate::host::log_line(&format!(
                            "causeway: vehicle {id:#x} ({:?}) has no class on this level; not plannable",
                            v.kind
                        )),
                    }
                    input.spawns.push(EntitySpawn {
                        entity_id: v.entity_id,
                        faction: FactionId(v.team_id),
                        domain: v.kind.domain(),
                        transform,
                        velocity: fb_to_nemesis(v.vel_fb),
                        health,
                        max_health: 100.0,
                        flags,
                        autonomous: false,
                    });
                } else {
                    input.updates.push(EntityUpdate {
                        entity_id: v.entity_id,
                        transform,
                        velocity: fb_to_nemesis(v.vel_fb),
                        health,
                        flags,
                        faction: Some(FactionId(v.team_id)),
                        domain: Some(v.kind.domain()),
                    });
                }
            }
            for ev in &snap.nav_events {
                if let NavEvent::VehicleGone { vehicle } = ev
                    && self.vehicles_in_nemesis.remove(&vehicle.index())
                {
                    input.despawns.push(*vehicle);
                }
                input.events.push(ev.to_world_event());
            }
        }

        // Feed live human movement directly into Phoenix human-route learning.
        for u in snap.updates.iter().chain(snap.spawns.iter()) {
            if !u.is_ai && u.alive && crate::bot_squads::is_playing_team(u.team_id) {
                let speed_sq = u.vel_fb[0] * u.vel_fb[0] + u.vel_fb[2] * u.vel_fb[2];
                if speed_sq > 0.25 {
                    self.manager
                        .tactical_memory_mut(FactionId(u.team_id))
                        .record_human_route(fb_to_nemesis(u.pos_fb), 0.15);
                }
            }
        }

        // Settings for agents registered in earlier steps, then (after the step registered this one's spawns) for
        // the new ones: they decide without them for their first tick only.
        self.apply_entity_setup();
        let out = self.runtime.step(&input, &mut self.manager);
        self.apply_entity_setup();
        if replan {
            self.log_postures();
        }
        self.log_decisions(&out.commands);
        self.audit_awareness(&out.commands, input.dt_seconds);
        self.audit_aim(&out.commands, input.dt_seconds);
        for cmd in &out.commands {
            let e = cmd.entity_id.index();
            if let Some(yaw) = facing_yaw(cmd) {
                self.facing.insert(e, yaw);
            }
            self.last_command
                .insert(e, (cmd.intent, cmd.actions.contains(ActionFlags::FIRE_PRIMARY)));
        }
        let components = self.runtime.components();
        // A bot flying or steering with nemesis's pilot (round BOT-15) gets its seat's controller: its craft's live
        // domain (the runtime keeps the domain an entity spawned with). Other seats keep the path they had.
        let live_domain: BTreeMap<u32, LocomotionDomain> = snap
            .updates
            .iter()
            .chain(snap.spawns.iter())
            .filter(|u| {
                matches!(
                    u.domain,
                    LocomotionDomain::RotaryAir | LocomotionDomain::FixedWingAir | LocomotionDomain::Naval
                )
            })
            .map(|u| (u.entity_id.index(), u.domain))
            .collect();
        let manager = &self.manager;
        self.last_outputs.clear();
        self.last_outputs.extend(out.commands.iter().map(|cmd| {
            let piloted = live_domain
                .get(&cmd.entity_id.index())
                .copied()
                .filter(|_| manager.pilot_output_of(cmd.entity_id).is_some());
            let domain = piloted.unwrap_or_else(|| {
                components
                    .domains
                    .get(cmd.entity_id)
                    .copied()
                    .unwrap_or(LocomotionDomain::Foot)
            });
            let yaw = components.transforms.get(cmd.entity_id).map_or(0.0, |t| t.yaw_rad);
            map_command_to_frostbite(cmd, domain, yaw, self.default_path)
        }));
        &self.last_outputs
    }
}

/// One bot's fight state (the combat log, round BOT-38).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BotCombatState {
    pub intent: HighLevelIntent,
    pub firing: bool,
    pub contacts: u32,
    pub visible: u32,
    /// The primary threat: entity index and distance (metres; -1 when the bot's own position is unknown).
    pub threat: Option<(u32, f32)>,
    /// The primary threat's awareness, `0..=1` (rounds BOT-17 / BOT-18).
    pub threat_aw: Option<f32>,
    /// How the primary threat was last sensed: `visual`, `heard`, `hit`, `callout`.
    pub threat_src: Option<&'static str>,
    /// The bot's fire counters since the session began.
    pub fire_gate: crate::awareness_audit::FireGate,
}

/// The `bot_combat` line's name of a contact source.
pub fn contact_source_name(s: ContactSource) -> &'static str {
    match s {
        ContactSource::Visual => "visual",
        ContactSource::Auditory => "heard",
        ContactSource::Damage => "hit",
        ContactSource::Report => "callout",
    }
}

/// Round BOT-PROTO-05: the `nemesis_identity` log line, a human's side and seat domain as its Nemesis updates now
/// carry them (once at its spawn, then on each change).
pub fn identity_line(pid: u32, team: u16, domain: LocomotionDomain, t: f32) -> String {
    format!(r#"{{"ev":"nemesis_identity","t":{t:.2},"pid":{pid},"team":{team},"domain":"{domain:?}"}}"#)
}

/// Round BOT-DETECT: the `bot_detect_human` log line when bot `bot` first has human `threat` as its visible primary
/// threat this life (`seen` holds the (bot, human) pairs already logged; a dead bot's pairs are cleared, so each life
/// logs again). `t` is the host clock, seconds; `dist_m` the live distance between them.
pub fn first_human_sight(
    seen: &mut BTreeSet<(u32, u32)>,
    bot: u32,
    bot_alive: bool,
    st: Option<BotCombatState>,
    is_human: impl Fn(u32) -> bool,
    dist_m: impl Fn(u32) -> Option<f32>,
    t: f32,
) -> Option<String> {
    if !bot_alive {
        seen.retain(|&(b, _)| b != bot);
        return None;
    }
    let st = st.filter(|s| s.visible > 0)?;
    let (human, threat_m) = st.threat.filter(|&(h, _)| is_human(h))?;
    if !seen.insert((bot, human)) {
        return None;
    }
    let d = dist_m(human).unwrap_or(threat_m);
    Some(format!(
        r#"{{"ev":"bot_detect_human","t":{t:.2},"pid":{bot},"human":{human},"dist_m":{d:.1},"intent":"{:?}","firing":{}}}"#,
        st.intent, st.firing
    ))
}

/// The facing (Nemesis yaw) a command gives its bot: where it aims, else where it moves; `None` without either
/// (round BOT-38: the soldier turns to the aim it is given, `0x006A_6460`).
pub fn facing_yaw(cmd: &AgentCommand) -> Option<f32> {
    let flat = |v: Vec3| Vec3::new(v.x, v.y, 0.0);
    [cmd.aim_dir, cmd.move_dir]
        .into_iter()
        .map(flat)
        .find(|v| v.length_sq() > 1e-6)
        .map(|v| v.y.atan2(v.x))
}

/// How far a bot can see (round BOT-38): 120 m instead of Nemesis's 60 m default, which let a rifleman shoot a bot
/// from beyond its sight on BFBC2's open maps.
/// Seeing is not knowing: the sight line is checked against the level's terrain and buildings (the `.cwnav` TACT
/// layer through `NavWorld::visible`), and the detection meter still fills slower with distance, off the view
/// centre, in cover and in grass.
pub const BOT_VISION_RANGE_M: f32 = 120.0;

/// The bots' senses: Nemesis's defaults with [`BOT_VISION_RANGE_M`].
#[must_use]
pub fn bot_sensor() -> SensorConfig {
    SensorConfig {
        vision_range: BOT_VISION_RANGE_M,
        ..SensorConfig::default()
    }
}

/// How far from a capture point's position (its flag, often metres above the ground) the walkable surface is
/// looked for, metres.
pub const FLAG_SNAP_M: f32 = 15.0;

/// Which of `points` (Nemesis frame) a soldier can walk to from at least one of the others (round BOT-38). On
/// MP_005 the two base flags stand on ground no foot path reaches: the commanders kept ordering squads there and
/// every plan failed (`NoPath`), so half of each team stood at its spawn for the whole match.
pub fn foot_linked(nw: &dyn nemesis_nav::NavWorld, points: &[Vec3]) -> Vec<bool> {
    let snap: Vec<Option<Vec3>> = points
        .iter()
        .map(|p| nw.nearest(*p, LocomotionDomain::Foot, FLAG_SNAP_M))
        .collect();
    let linked = |a: Vec3, b: Vec3| {
        nw.find_path(a, b, LocomotionDomain::Foot, &nemesis_nav::NoOverlay)
            .is_some_and(|p| p.waypoints.len() >= 2)
    };
    (0..points.len())
        .map(|i| snap[i].is_some_and(|a| (0..points.len()).any(|j| j != i && snap[j].is_some_and(|b| linked(a, b)))))
        .collect()
}

/// The flags a bot may be sent to: those a soldier can walk to (`linked`, from [`foot_linked`]), unless fewer than
/// two are, when every flag stays (a level whose flags are all apart, or navigation that cannot tell).
pub fn reachable_flags(flags: Vec<ConquestFlagSnap>, linked: Option<&[bool]>) -> Vec<ConquestFlagSnap> {
    let Some(linked) = linked.filter(|l| l.len() == flags.len()) else {
        return flags;
    };
    if linked.iter().filter(|&&l| l).count() < 2 {
        return flags;
    }
    flags
        .into_iter()
        .zip(linked)
        .filter_map(|(f, &l)| l.then_some(f))
        .collect()
}

/// Where a command-graph mission sends its squad (round BOT-37): the objective it assaults or holds, the place it
/// moves to; `None` for the squad's own tactical missions (a flank or suppression keeps the objective it had).
#[must_use]
pub fn mission_position(mission: &nemesis_ai::MissionType) -> Option<Vec3> {
    use nemesis_ai::MissionType as M;
    match *mission {
        M::AssaultObjective(p) | M::HoldPosition(p) | M::MoveTo(p) => Some(p),
        M::FlankTarget { .. } | M::SuppressArea { .. } => None,
    }
}

/// Whether two objectives are the same place (1 m).
fn same_objective(a: [f32; 3], b: [f32; 3]) -> bool {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2) < 1.0
}

/// The fewest nodes a level's `pathdata.hpd` route graph needs to be the bots' navigation (round BOT-MODES-2): DICE's
/// Vietnam levels ship placeholder graphs of about a dozen nodes; real levels have over a thousand.
pub const MIN_ROUTE_NODES: usize = 200;

/// DICE's hold times (BFBC2 Rush and BFBC1 Gold Rush alike: `HoldToInteractTime` arm 2 s, defuse 5 s; BOT-RE2 R8d).
pub const ARM_HOLD_S: f32 = 2.0;
pub const DEFUSE_HOLD_S: f32 = 5.0;

/// The use points of the M-COMs in play (round BOT-08): an unarmed one is armed by the attackers (the defenders'
/// other side), an armed one defused by its defenders. Round BOT-RUSH-1: each carries its interaction's own hold
/// time, use radius, use angle and forward axis as DICE's data has them (the hold falls back to [`ARM_HOLD_S`] /
/// [`DEFUSE_HOLD_S`] when unread).
pub fn use_points(mcoms: &[McomSnap]) -> Vec<nemesis_ai::UsePoint> {
    mcoms
        .iter()
        .filter(|m| m.in_play && !m.destroyed)
        .map(|m| {
            let (team, kind, hold_s, params) = if m.armed {
                (
                    m.defender_team,
                    nemesis_ai::UseKind::Defuse,
                    DEFUSE_HOLD_S,
                    m.defuse_use,
                )
            } else {
                (
                    if m.defender_team == 1 { 2 } else { 1 },
                    nemesis_ai::UseKind::Arm,
                    ARM_HOLD_S,
                    m.arm_use,
                )
            };
            let mut p = nemesis_ai::UsePoint::new(
                ZoneId(m.zone_id),
                fb_to_nemesis(m.pos_fb),
                FactionId(team),
                kind,
                params.hold_s.unwrap_or(hold_s),
            );
            p.radius_m = params.radius_m;
            p.angle_deg = params.angle_deg;
            p.facing = params.facing_fb.map(fb_to_nemesis);
            p
        })
        .collect()
}

/// Squad Deathmatch's search points (round BOT-12) from its four squads' base points: each base, the middle (worth
/// more: the shared vehicle and the most traffic) and the midpoint of each pair of bases. Level data every player
/// knows from the map; Frostbite positions with weights.
pub fn search_points_from_bases(bases: &[[f32; 3]]) -> Vec<([f32; 3], f32)> {
    if bases.is_empty() {
        return Vec::new();
    }
    let n = bases.len() as f32;
    let mid = |a: [f32; 3], b: [f32; 3]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
    let centre = [
        bases.iter().map(|b| b[0]).sum::<f32>() / n,
        bases.iter().map(|b| b[1]).sum::<f32>() / n,
        bases.iter().map(|b| b[2]).sum::<f32>() / n,
    ];
    let mut out: Vec<([f32; 3], f32)> = bases.iter().map(|&b| (b, 1.0)).collect();
    out.push((centre, 1.5));
    for i in 0..bases.len() {
        for j in i + 1..bases.len() {
            out.push((mid(bases[i], bases[j]), 1.0));
        }
    }
    // Points closer than 15 m to an earlier one add nothing.
    let mut kept: Vec<([f32; 3], f32)> = Vec::new();
    for (p, w) in out {
        let near = kept
            .iter()
            .any(|(q, _)| (p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2) < 15.0 * 15.0);
        if !near {
            kept.push((p, w));
        }
    }
    kept
}

/// The fallback objective when the commander has no plan for a bot yet (BOT-MOVE1; since round BOT-37 only then):
/// the M-COMs in play when the level has any (Rush: its capture points are only the sides' spawn bases), else the
/// Conquest flags its team does not hold (all flags when it holds every one); the nearest to `pos_fb`, spread over
/// the three nearest by the entity index so a team's bots do not all queue on one. `None` without objectives.
pub fn pick_objective_fb(
    flags: &[ConquestFlagSnap],
    mcoms: &[McomSnap],
    team_id: u16,
    pos_fb: [f32; 3],
    entity_index: u32,
) -> Option<[f32; 3]> {
    let mut cands: Vec<[f32; 3]> = mcoms
        .iter()
        .filter(|m| !m.destroyed && m.in_play)
        .map(|m| m.pos_fb)
        .collect();
    if cands.is_empty() {
        cands = mcoms.iter().filter(|m| !m.destroyed).map(|m| m.pos_fb).collect();
    }
    if cands.is_empty() {
        cands = flags
            .iter()
            .filter(|f| f.owner_team != Some(team_id))
            .map(|f| f.pos_fb)
            .collect();
    }
    if cands.is_empty() {
        cands = flags.iter().map(|f| f.pos_fb).collect();
    }
    if cands.is_empty() {
        return None;
    }
    let d2 = |p: &[f32; 3]| (p[0] - pos_fb[0]).powi(2) + (p[2] - pos_fb[2]).powi(2);
    cands.sort_by(|a, b| d2(a).total_cmp(&d2(b)));
    let spread = cands.len().min(3);
    Some(cands[(entity_index as usize / 2) % spread])
}

/// Batcher frames between two checks of the bots' planned objectives (round BOT-37; the game squads' plan runs every
/// 10 steps).
pub const PLAN_SYNC_FRAMES: u64 = 10;

static GLOBAL_ADAPTER: Mutex<Option<AdapterSlot>> = Mutex::new(None);
static NEMESIS_AI_ACTIVE: AtomicBool = AtomicBool::new(false);
/// The level runs its bots on causeway (round CW13): the vehicle / seat / destruction feed is on.
static CAUSEWAY_ACTIVE: AtomicBool = AtomicBool::new(false);
/// `[dev] causeway_pose_log` (cw13-live): log every player's pose every N frames (0 = off).
static POSE_LOG_EVERY: AtomicU32 = AtomicU32::new(0);
/// `[dev] bot_input_probe` (BOT-MOVE1): log what one push did to a virtual bot's soldier every N pushes (0 = off).
static BOT_INPUT_PROBE_EVERY: AtomicU32 = AtomicU32::new(0);
/// Lines `bot_decide` has written (capped).
static BOT_DECIDE_LINES: AtomicU32 = AtomicU32::new(0);
/// `[dev] bot_scoring_join` (BOT-MOVE1, default on).
static BOT_SCORING_JOIN: AtomicBool = AtomicBool::new(true);
/// The frame each player's pose was last logged at (cw13-live).
static POSE_LOG_LAST: Mutex<std::collections::BTreeMap<u32, u64>> = Mutex::new(std::collections::BTreeMap::new());
/// The (bot, human) pairs whose first sight this life was logged (round BOT-DETECT, [`first_human_sight`]).
static HUMAN_SIGHTS: Mutex<BTreeSet<(u32, u32)>> = Mutex::new(BTreeSet::new());
static CAUSEWAY_CFG: Mutex<Option<CausewayConfig>> = Mutex::new(None);
static AIS_PROBE_ACTIVE: AtomicBool = AtomicBool::new(false);
static AIS_PROBE_LINES: AtomicU32 = AtomicU32::new(0);
static AIS_HOLD_JUMP_PID: AtomicU32 = AtomicU32::new(u32::MAX);
static AIS_HOLD_THROTTLE_PID: AtomicU32 = AtomicU32::new(u32::MAX);
static NEMESIS_VIRTUAL_BOT_COUNT: AtomicU32 = AtomicU32::new(0);
/// `[dev] bot_combat_log` (round BOT-38): seconds between fight-state lines; 0 = off (no deaths or minute lines).
static COMBAT_LOG_EVERY_S: AtomicU32 = AtomicU32::new(0);
/// The live adapter's world bounds (Frostbite Y-up).
const ADAPTER_BOUNDS_MIN_FB: [f32; 3] = [-2048.0, -256.0, -2048.0];
const ADAPTER_BOUNDS_MAX_FB: [f32; 3] = [2048.0, 2048.0, 2048.0];
/// `[dev] host_contract` (round SIM-6): seconds between `host_contract` lines; 0 = off.
static HOST_CONTRACT_EVERY_S: AtomicU32 = AtomicU32::new(0);
/// `[dev] bot_area_guard` (round BOT-38, default on).
static AREA_GUARD_ON: AtomicBool = AtomicBool::new(true);
/// `[dev] round_tickets` (round ROUND-END-STATS, a test aid): Conquest's tickets are set down to it once per level
/// generation (0 = off); [`DEV_ROUND_TICKETS_GEN`] is the generation it was applied on (`u32::MAX`: none yet).
static DEV_ROUND_TICKETS: AtomicU32 = AtomicU32::new(0);
static DEV_ROUND_TICKETS_GEN: AtomicU32 = AtomicU32::new(u32::MAX);
/// The last try of `[dev] round_tickets` that found no counter (review ROUND-END-STATS F9c: at most one a second).
static DEV_ROUND_TICKETS_TRY: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
/// Whether the bots' first join ran (the capture points are looked up then).
static VIRTUAL_BOTS_SPAWNED: AtomicBool = AtomicBool::new(false);
/// The bots' team balance settings (round BOT-JOIN-1, `[dev] bot_join` and friends; set by `init_global`).
static BALANCE_CFG: Mutex<Option<crate::team_balance::BalanceConfig>> = Mutex::new(None);
/// The level's bot spawn gate (round EXIT-CRASH-FIX): wait for the human's team join; stop after a faulted spawn.
static SPAWN_GATE: Mutex<crate::bot_squads::SpawnGate> = Mutex::new(crate::bot_squads::SpawnGate::new());
/// Round STALE-PTR-2 (review REVIEW-SP3): squad orders, target scans, bot spawns, joins and leaves held from a
/// level's teardown (the server level destructor's entry, RoundOver) until a new level has loaded and is live
/// (`bot_squads::LevelHold`; atomics only: the destructor's detour runs on whatever thread frees the level).
static LEVEL_HOLD: crate::bot_squads::LevelHold = crate::bot_squads::LevelHold::new();

/// Whether the level hold is on.
#[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
fn level_held() -> bool {
    LEVEL_HOLD.held()
}

/// Logs a new level hold (`extra`: more JSON fields, each starting with a comma).
fn log_level_hold(cause: crate::bot_squads::HoldCause, level: crate::bot_squads::LevelGen, extra: &str) {
    crate::host::log_line(&format!(
        r#"{{"ev":"level_hold","kind":"held","cause":"{}","generation":{level},"level_loads":{}{extra}}}"#,
        cause.as_str(),
        LEVEL_LOADS.load(Ordering::Acquire)
    ));
}
/// The spawn gate's level key (round EXIT-CRASH-FIX-2, [`level_generation`]): bumped by the detour on the server's
/// level load `0x00574FB0` (LOAD-PH-2, before the level's entities exist), by each multiplayer round end
/// ([`on_mp_round_finalize`]: a restart may not reload the level) and, only while that detour is missing, by each
/// change of the non-zero spawn holder ([`crate::bot_squads::HolderFallback`]).
static LEVEL_GENERATION: AtomicU32 = AtomicU32::new(0);
/// The server level loads alone (the `0x00574FB0` detour's bumps; round BOT-JOIN-1): the bot balance starts a new
/// level on these, or when a bump freed the bots, not on every generation (before ROUND-END-STATS a stats finalize at a
/// human's respawn also bumped one, live BOT-JOIN-1 j1-j3; the host now calls the round end from 0x86FAD0 only).
static LEVEL_LOADS: AtomicU32 = AtomicU32::new(0);
/// The human's per-level join flags (`bot_squads::observe_human`): a fresh join seen on this level opens the gate,
/// a team kept from the last level does not (review EXIT-CRASH-FIX-2 SF1).
static HUMAN_LEVEL_FLAGS: AtomicU64 = AtomicU64::new(0);
/// The human's last non-zero soldier on the level it was read on (`bot_squads::observe_soldier`): a different soldier
/// alive with a team on the same level is a fresh join (review EXIT-CRASH-FIX-2b S1).
static HUMAN_SOLDIER: AtomicU64 = AtomicU64::new(0);
/// The human's `ServerPlayer` on the generation it was seen on (`(generation << 32) | player`; review
/// EXIT-CRASH-FIX-2c F2). The gate assumes ONE local human: the first non-AI player outside the bot set on a
/// generation. A different such player restarts the soldier record (never a "new soldier" edge), so two players
/// alternating can not fake a join.
static HUMAN_PLAYER: AtomicU64 = AtomicU64::new(u64::MAX);
/// What was known at the last bump (`bot_squads::GenStart`, review EXIT-CRASH-FIX-2c F1), one word each, tagged with
/// the generation; `u64::MAX` before any bump (never matches: the alive clock does not run).
static GEN_START_HOLDER: AtomicU64 = AtomicU64::new(u64::MAX);
static GEN_START_SOLDIER: AtomicU64 = AtomicU64::new(u64::MAX);
static GEN_START_LOAD: AtomicU64 = AtomicU64::new(u64::MAX);
/// Whether the level-load detour is in (else the holder fallback keys the levels).
static LEVEL_HOOK_INSTALLED: AtomicBool = AtomicBool::new(false);
/// The holder fallback's last holder (used only while the level-load detour is missing).
static HOLDER_FALLBACK: Mutex<crate::bot_squads::HolderFallback> = Mutex::new(crate::bot_squads::HolderFallback::new());
/// The local human's `ServerPlayer + 0xA8` as last read by the server player update, with the level generation it
/// was read on (`bot_squads::pack_human_team`; `u32::MAX` = no human seen on that level). Reset by each level load.
static HUMAN_ENGINE_TEAM: AtomicU64 = AtomicU64::new(u64::MAX);
/// Inside the engine's spawn call 0x0072D910 (round EXIT-CRASH-FIX-2, `bot_squads::SpawnCallMark`).
static IN_SPAWN_CALL: crate::bot_squads::SpawnCallMark = crate::bot_squads::SpawnCallMark::new();

/// The spawn gate's level key (round EXIT-CRASH-FIX-2): the count of server level loads seen; 0 before the first
/// one or when the level-load hook is missing. For BOT-JOIN-1 and anything else keyed per level.
pub(crate) fn level_generation() -> crate::bot_squads::LevelGen {
    LEVEL_GENERATION.load(Ordering::Acquire)
}

/// The local human's raw engine team read on the current level: `None` while no human ServerPlayer has been seen
/// on it (round EXIT-CRASH-FIX-2; a previous level's team never counts). For BOT-JOIN-1; the gate itself uses
/// [`human_on_level`] (team + fresh join).
#[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
pub(crate) fn human_engine_team() -> Option<u32> {
    crate::bot_squads::human_team_on(HUMAN_ENGINE_TEAM.load(Ordering::Acquire), level_generation())
}

/// The human on `level` as the gate sees it (team read on this level, fresh join seen on this level, and whether
/// it is alive with a team on a generation shown live, `bot_squads::alive_clock_ready`, with `holder` the spawn
/// holder read now).
#[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
pub(crate) fn human_on_level(
    level: crate::bot_squads::LevelGen,
    holder: usize,
) -> Option<crate::bot_squads::HumanRead> {
    let flags = HUMAN_LEVEL_FLAGS.load(Ordering::Acquire);
    let start = crate::bot_squads::GenStart {
        holder: GEN_START_HOLDER.load(Ordering::Acquire),
        soldier: GEN_START_SOLDIER.load(Ordering::Acquire),
        load: GEN_START_LOAD.load(Ordering::Acquire),
    };
    let ready = crate::bot_squads::alive_clock_ready(
        level,
        start,
        holder as u32,
        HUMAN_SOLDIER.load(Ordering::Acquire),
        flags,
    );
    crate::bot_squads::human_read(HUMAN_ENGINE_TEAM.load(Ordering::Acquire), flags, level, ready)
}

/// A new level generation (round EXIT-CRASH-FIX-2): the human's team is unknown on it, and the spawn gate moves to
/// it at its next decision. Atomics and the host's log queue only: it runs on the engine's `ServerLoad` thread
/// (the level load 0x0085F8A0 is that thread's body: 0x0086B8AA creates it through 0x00517BD0 with proc 0x0085FAE0;
/// or inline from 0x0086B8E4), on the round-end listener's thread, or on the server thread (holder fallback).
/// `level_load` is true for the server level load itself: its line reads "server level load #N (0x00574FB0)"; a
/// round end or the holder fallback reads "level generation #N (cause, no level load)" (review EXIT-CRASH-FIX-2b N3:
/// acceptance greps count level loads by the first wording).
/// `holder` is the spawn holder read at the bump (0 for the holder fallback, whose bump is itself a holder change):
/// the alive clock waits for a different one (review EXIT-CRASH-FIX-2c F1).
fn bump_level_generation(why: &str, level_load: bool, holder: u32) -> crate::bot_squads::LevelGen {
    if level_load {
        LEVEL_LOADS.fetch_add(1, Ordering::AcqRel);
    }
    let level = LEVEL_GENERATION.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
    let start =
        crate::bot_squads::GenStart::new(level, holder, HUMAN_SOLDIER.load(Ordering::Acquire) as u32, level_load);
    GEN_START_HOLDER.store(start.holder, Ordering::Release);
    GEN_START_SOLDIER.store(start.soldier, Ordering::Release);
    GEN_START_LOAD.store(start.load, Ordering::Release);
    HUMAN_ENGINE_TEAM.store(crate::bot_squads::pack_human_team(level, u32::MAX), Ordering::Release);
    crate::host::log_line(&if level_load {
        format!("opfor_nemesis: server level load #{level} ({why}): bot spawn gate closed until the human's team join")
    } else {
        format!(
            "opfor_nemesis: level generation #{level} ({why}, no level load): bot spawn gate closed until the human's team join"
        )
    });
    level
}

/// The `0x00574FB0` detour's body (round EXIT-CRASH-FIX-2); `holder` is the spawn holder read at its entry,
/// `level_obj` the server level it loads (its `this`) and `server_obj` the server object of the load 0x0085F8A0 (its
/// esi there: the live level is at +0x9C once the server tick promotes the loaded one from +0xA0).
#[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
fn on_server_level_load(holder: u32, level_obj: usize, server_obj: usize) {
    let level = bump_level_generation("0x00574FB0", true, holder);
    LEVEL_HOLD.on_load_entry(level, level_obj);
    SERVER_OBJ.store(
        (u64::from(level) << 32) | u64::from(server_obj as u32),
        Ordering::SeqCst,
    );
}

/// The server object of the last level load (0x0085F8A0's esi; review REVIEW-SP4 N3), with that load's generation
/// (`(generation << 32) | object`; 0: none). Cleared when the level of the last load entered is torn down (a quit or
/// a cancelled load; review REVIEW-SP5 NIT7): the server object may go with it, and the next load sets it again.
static SERVER_OBJ: AtomicU64 = AtomicU64::new(0);
/// The server's live level (+0x9C of the server object), read at most once per check.
const SERVER_LIVE_LEVEL_OFFSET: usize = 0x9C;

/// The `0x00574FB0` detour's return (review REVIEW-SP3): the level exists; the hold may lift once it is live. Same
/// threads as the entry: atomics and the host's log queue only.
#[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
fn on_server_level_load_done() {
    if let Some(level) = LEVEL_HOLD.on_load_done() {
        crate::host::log_line(&format!(
            r#"{{"ev":"level_load","kind":"done","generation":{level},"level_loads":{},"held":{}}}"#,
            LEVEL_LOADS.load(Ordering::Acquire),
            LEVEL_HOLD.held()
        ));
    }
}

/// The server level destructor's entry (review REVIEW-SP3; `level` the server level, `owner` the game context's
/// level owner and `own` the level's own +0x84 read now, a logged sanity check only), on `tid`, whatever thread that
/// is: hold first, then wait (bounded, about 1 s at most) for the bots' game calls under way on another thread (the
/// server player update's section, review REVIEW-SP4 SF2). Atomics, a short sleep and
/// the host's log queue only: no lock the server thread may hold.
#[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
fn on_server_level_teardown(level_obj: usize, owner: usize, own: Option<u32>, tid: u32) {
    let newly = LEVEL_HOLD.on_teardown(level_obj);
    // review REVIEW-SP5 NIT7: the last entered load's own level goes (a quit, a cancelled load): forget its server
    // object. Keyed by that load's generation, so a newer load's store racing this is kept.
    if let Some((generation, entered)) = LEVEL_HOLD.entered_level()
        && entered as u32 == level_obj as u32 & !1
    {
        let _ = SERVER_OBJ.try_update(Ordering::SeqCst, Ordering::SeqCst, |w| {
            ((w >> 32) as u32 == generation && w != 0).then_some(0)
        });
    }
    let t0 = std::time::Instant::now();
    let drained = LEVEL_HOLD
        .drain(tid, crate::bot_squads::HOLD_DRAIN_STEPS, || {
            std::thread::sleep(std::time::Duration::from_millis(1));
        })
        .map(|_| t0.elapsed().as_millis());
    let own = own.map_or_else(|| "null".to_string(), |o| format!(r#""{o:#x}""#));
    let extra = format!(
        r#","level":"{level_obj:#x}","owner":"{owner:#x}","level_owner":{own},"thread":{tid},"server_thread":{},"newly_held":{newly},"drain_ms":{}"#,
        SERVER_THREAD_ID.load(Ordering::Relaxed),
        drained.map_or_else(|| "null".to_string(), |n| n.to_string())
    );
    log_level_hold(crate::bot_squads::HoldCause::Teardown, level_generation(), &extra);
    if drained.is_none() {
        crate::host::log_line(&format!(
            "opfor_nemesis: WARNING: the server level teardown waited {} ms for the bots' game calls on another thread; the level is freed with them under way",
            t0.elapsed().as_millis()
        ));
    }
}

/// The server thread (the server player update's), for the teardown's log.
static SERVER_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static VIRTUAL_BOT_PLAYERS: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());
/// The same players for the spawn's variant-pass hook, which may not take a lock (round BOT-43, `crate::loadout`).
static BOT_PLAYERS_LOCKFREE: crate::loadout::BotPlayers = crate::loadout::BotPlayers::new();
/// Cached verified `SoldierKit*` pointers observed by `levelfix::diag::detour_team_kit` (`0x006D_C280`):
/// indexed by `[team_id 0..=4][kit_idx 0..MAX_KITS]` (BFBC1 has 5 kits a side; ERA-BOTS-RE).
#[allow(clippy::declare_interior_mutable_const)]
static CACHED_TEAM_KITS: [[AtomicUsize; crate::bot_squads::MAX_KITS]; 5] = {
    const Z: AtomicUsize = AtomicUsize::new(0);
    const ROW: [AtomicUsize; crate::bot_squads::MAX_KITS] = [Z; crate::bot_squads::MAX_KITS];
    [ROW; 5]
};

/// Records a verified `SoldierKit*` pointer returned by Frostbite's `team_kit` (`0x006D_C280`).
pub fn record_team_kit(team: i32, kit: i32, ptr: usize) {
    if (0..=4).contains(&team) && (0..crate::bot_squads::MAX_KITS as i32).contains(&kit) && ptr >= 0x1_0000 {
        CACHED_TEAM_KITS[team as usize][kit as usize].store(ptr, Ordering::Release);
    }
}

// Live ticket/mode counters populated by `AIS_CONQUEST_TICKETS` (`0x0068_1A70`),
// `AIS_RUSH_LIVES` (`0x0068_9200`), and `AIS_RUSH_EVENT` (`0x0068_97D0`). Each counter's team is its data's
// `TeamId` (round BOT-36; before, the first counter seen was taken for team 1).
static LIVE_TEAM1_TICKETS: AtomicI32 = AtomicI32::new(100);
static LIVE_TEAM2_TICKETS: AtomicI32 = AtomicI32::new(100);
/// The Rush defenders' bases (stages) left and `BaseCount` (BOT-GS-8); -1 until read.
static LIVE_RUSH_BASES_LEFT: AtomicI32 = AtomicI32::new(-1);
static LIVE_RUSH_BASE_COUNT: AtomicI32 = AtomicI32::new(-1);

/// Classifies a Frostbite vehicle `NameSid` (`EntityData + 0x210`) into Nemesis `LocomotionDomain`
/// when the controlled entity is a vehicle (returns `None` for infantry/unknown).
pub fn classify_vehicle_domain_opt(name_sid: &str) -> Option<LocomotionDomain> {
    let s = name_sid.to_ascii_lowercase();
    if s.contains("corsair")
        || s.contains("zero")
        || s.contains("f4u")
        || s.contains("a6m")
        || s.contains("plane")
        || s.contains("fighter")
        || s.contains("bomber")
        || s.contains("mig")
        || s.contains("jet")
    {
        Some(LocomotionDomain::FixedWingAir)
    } else if s.contains("uh60")
        || s.contains("uh-60")
        || s.contains("uh1")
        || s.contains("uh-1")
        || s.contains("black hawk")
        || s.contains("ah64")
        || s.contains("ah-64")
        || s.contains("mi-24")
        || s.contains("mi-28")
        || s.contains("mi24")
        || s.contains("mi28")
        || s.contains("havoc")
        || s.contains("apache")
        || s.contains("blackhawk")
        || s.contains("huey")
        || s.contains("cobra")
        || s.contains("hind")
        || s.contains("heli")
        || s.contains("chopper")
        || s.contains("uav")
    {
        Some(LocomotionDomain::RotaryAir)
    } else if s.contains("pbr")
        || s.contains("lcvp")
        || s.contains("rhib")
        || s.contains("pbl")
        || s.contains("boat")
        || s.contains("landing")
        || s.contains("craft")
        || s.contains("patrol")
        || s.contains("jetski")
        || s.contains("ship")
    {
        Some(LocomotionDomain::Naval)
    } else if s.contains("sherman")
        || s.contains("chi-ha")
        || s.contains("chiha")
        || s.contains("m1a2")
        || s.contains("abrams")
        || s.contains("t90")
        || s.contains("t54")
        || s.contains("bradley")
        || s.contains("bmd")
        || s.contains("m3a3")
        || s.contains("tank")
        || s.contains("tracked")
        || s.contains("apc")
        || s.contains("ifv")
    {
        Some(LocomotionDomain::Tracked)
    } else if s.contains("humvee")
        || s.contains("hmmwv")
        || s.contains("vodnik")
        || s.contains("quad")
        || s.contains("jeep")
        || s.contains("truck")
        || s.contains("car")
        || s.contains("buggy")
    {
        Some(LocomotionDomain::Wheeled)
    } else {
        None
    }
}

/// Classifies a Frostbite vehicle `NameSid` (`EntityData + 0x210`) into Nemesis `LocomotionDomain`
/// (defaulting to `Wheeled` when already known to be a vehicle).
pub fn classify_vehicle_domain(name_sid: &str) -> LocomotionDomain {
    classify_vehicle_domain_opt(name_sid).unwrap_or(LocomotionDomain::Wheeled)
}

/// Classifies a Frostbite soldier/kit `NameSid` into Nemesis `AgentRole`.
pub fn classify_agent_role(name_sid: &str) -> AgentRole {
    let s = name_sid.to_ascii_lowercase();
    if s.contains("medic") || s.contains("corpsman") {
        AgentRole::Medic
    } else if s.contains("engineer") || s.contains("mechanic") {
        AgentRole::Engineer
    } else if s.contains("antitank") || s.contains("_at") || s.contains("demolition") {
        AgentRole::AntiArmor
    } else if s.contains("support") || s.contains("machinegun") || s.contains("_mg") {
        AgentRole::Support
    } else {
        AgentRole::Rifleman
    }
}

#[derive(Copy, Clone)]
struct LiveEntityState {
    /// In Nemesis, with the side it was spawned on (`spawned_team`). An entity joins Nemesis once it is on a playing
    /// team (round BOT-DETECT). Since Nemesis protocol 0.5 (round BOT-PROTO-05) every update carries the side, so a
    /// human's team change applies in place on that frame; a bot's is still a despawn then a fresh spawn, because
    /// its agent (squad, command node, objective) is bound to its side when Nemesis registers it.
    spawned: bool,
    spawned_team: u16,
    /// A human's side and domain as last sent to Nemesis (the `nemesis_identity` log line on a change).
    sent_identity: Option<(u16, LocomotionDomain)>,
    has_pos: bool,
    last_pos_fb: [f32; 3],
    last_move_target_fb: [f32; 3],
    vel_fb: [f32; 3],
    alive: bool,
    in_vehicle: bool,
    domain: LocomotionDomain,
    role: AgentRole,
    team_id: u16,
    is_ai: bool,
    cues: SoldierCues,
    fire_hold_s: f32,
    /// The soldier's last health read (0..100), alive and on foot; `None` when not read.
    health: Option<f32>,
}

impl Default for LiveEntityState {
    fn default() -> Self {
        Self {
            spawned: false,
            spawned_team: 0,
            sent_identity: None,
            has_pos: false,
            last_pos_fb: [0.0; 3],
            last_move_target_fb: [0.0; 3],
            vel_fb: [0.0; 3],
            alive: false,
            in_vehicle: false,
            domain: LocomotionDomain::Foot,
            role: AgentRole::Rifleman,
            team_id: 0,
            is_ai: false,
            cues: SoldierCues::default(),
            fire_hold_s: 0.0,
            health: None,
        }
    }
}

/// How far a goal at a capture point may move off an islet (round BOT-PERF-2): within the capture area (the
/// bridge caps it at causeway's `ISLET_REACH`, 12 m).
const FLAG_ISLET_REACH_M: f32 = 12.0;
/// How far a goal at an M-COM may move off an islet when its arm interaction's `UseWithinRadius` is not read (the
/// side-file's): the value read live on MP_012GR, 2 m (the game tests it on the soldier's position in 3-D).
const MCOM_ISLET_REACH_M: f32 = 2.0;

/// Accumulates per-entity observations (both AI bots and human players) across a single server
/// frame and flushes ONE `OpforNemesisAdapter::ingest_world_snapshot()` step per frame boundary.
pub struct FrameBatcher {
    entities: BTreeMap<u32, LiveEntityState>,
    seen_this_frame: BTreeSet<u32>,
    pending_events: Vec<WorldEvent>,
    static_flags: Vec<ConquestFlagSnap>,
    static_mcoms: Vec<McomSnap>,
    /// The bridge the objectives were last handed to (round BOT-PERF-2; [`NavHandle::id`]).
    objectives_sent: Option<usize>,
    cached_outputs: BTreeMap<u32, BotControlOutput>,
    frame_dt: f32,
    frames_stepped: u64,
    /// causeway (CW13): vehicles and seats across frames, this frame's vehicles and navigation events.
    tracker: VehicleTracker,
    vehicles: Vec<VehicleSnap>,
    pending_nav: Vec<NavEvent>,
    feed: FeedCounters,
    /// Bots whose objective is picked again at their next live observation (a new life, new objectives).
    retarget: BTreeSet<u32>,
    /// The mode's state last read (round BOT-36), handed to the next step only.
    mode: Option<crate::mode_state::GameModeSnapshot>,
    /// The level's capture points are only the two sides' spawn bases (Rush, Squad Rush): they are not the
    /// commander's objectives (round BOT-38; a bot still heads toward the enemy's, bounded by the area guard).
    bases_only: bool,
    /// The combat area guard (round BOT-38).
    guard: crate::area_guard::AreaGuard,
    /// Each bot's objective as picked, before the guard's front (by entity index).
    picked: BTreeMap<u32, [f32; 3]>,
    /// The bots whose objective is their squad's from the commander's plan (round BOT-37); the others have the
    /// fallback (`pick_objective_fb`).
    from_plan: BTreeSet<u32>,
    /// The level's M-COMs read live from their interactions (round BOT-37).
    mcom_watch: crate::mcom_watch::McomWatch,
    /// Players that left the server (round BOT-JOIN-1): despawned at the next flush; a new player with the same
    /// pid spawns a frame later (a Nemesis step applies its despawns after its spawns).
    left: Vec<EntityId>,
}

impl Default for FrameBatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameBatcher {
    pub fn new() -> Self {
        Self {
            entities: BTreeMap::new(),
            seen_this_frame: BTreeSet::new(),
            pending_events: Vec::new(),
            static_flags: Vec::new(),
            static_mcoms: Vec::new(),
            objectives_sent: None,
            cached_outputs: BTreeMap::new(),
            frame_dt: 1.0 / 30.0,
            frames_stepped: 0,
            tracker: VehicleTracker::default(),
            vehicles: Vec::new(),
            pending_nav: Vec::new(),
            feed: FeedCounters::default(),
            retarget: BTreeSet::new(),
            mode: None,
            bases_only: false,
            guard: crate::area_guard::AreaGuard::new(),
            picked: BTreeMap::new(),
            from_plan: BTreeSet::new(),
            mcom_watch: crate::mcom_watch::McomWatch::new(),
            left: Vec::new(),
        }
    }

    /// A player left the server (round BOT-JOIN-1): its entity goes at the next flush and nothing of it stays here
    /// (the engine reuses player ids).
    pub fn remove_player(&mut self, pid: u32) {
        if let Some(ent) = self.entities.remove(&pid)
            && ent.spawned
        {
            self.left.push(EntityId::new(pid, 0));
        }
        self.seen_this_frame.remove(&pid);
        self.cached_outputs.remove(&pid);
        self.retarget.remove(&pid);
        self.picked.remove(&pid);
        self.from_plan.remove(&pid);
    }

    /// The combat area guard.
    pub fn guard_mut(&mut self) -> &mut crate::area_guard::AreaGuard {
        &mut self.guard
    }

    /// The objective `pid` was given, as picked (before the guard's front).
    pub fn picked_objective(&self, pid: u32) -> Option<[f32; 3]> {
        self.picked.get(&pid).copied()
    }

    /// Every bot of `team` heading for `objective` picks again (it is out of bounds now: the guard's front).
    pub fn retarget_heading_to(&mut self, team: u16, objective: [f32; 3]) {
        let pids: Vec<u32> = self
            .picked
            .iter()
            .filter(|(pid, o)| **o == objective && self.entities.get(pid).is_some_and(|e| e.team_id == team))
            .map(|(pid, _)| *pid)
            .collect();
        self.retarget.extend(pids);
    }

    /// Every bot picks again (the areas moved: a new Rush stage).
    pub fn retarget_all(&mut self) {
        let all: Vec<u32> = self.entities.keys().copied().collect();
        self.retarget.extend(all);
    }

    /// Whether the level's capture points are only the sides' bases.
    pub fn bases_only(&self) -> bool {
        self.bases_only
    }

    /// The nearest live player of another playing team to `pid`: (pid, distance in metres, position), from the
    /// observations (the combat log's diagnosis only; never a bot's input).
    pub fn nearest_enemy(&self, pid: u32) -> Option<(u32, f32, [f32; 3])> {
        let me = self.entities.get(&pid).filter(|e| e.alive && e.has_pos)?;
        self.entities
            .iter()
            .filter(|(p, e)| {
                **p != pid
                    && e.alive
                    && e.has_pos
                    && e.team_id != me.team_id
                    && crate::bot_squads::is_playing_team(e.team_id)
            })
            .map(|(p, e)| {
                let d = e.last_pos_fb;
                let dist = ((d[0] - me.last_pos_fb[0]).powi(2)
                    + (d[1] - me.last_pos_fb[1]).powi(2)
                    + (d[2] - me.last_pos_fb[2]).powi(2))
                .sqrt();
                (*p, dist, d)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The distance between two live players' last positions (round BOT-40's hit-rate bands).
    pub fn distance_between(&self, a: u32, b: u32) -> Option<f32> {
        let pa = self.entities.get(&a).filter(|e| e.alive && e.has_pos)?.last_pos_fb;
        let pb = self.entities.get(&b).filter(|e| e.alive && e.has_pos)?.last_pos_fb;
        Some(((pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2) + (pa[2] - pb[2]).powi(2)).sqrt())
    }

    /// Whether `pid` is a human player observed this match (not a virtual bot).
    pub fn is_human(&self, pid: u32) -> bool {
        self.entities.get(&pid).is_some_and(|e| !e.is_ai)
    }

    /// The vehicle and seat tracker (fed by the live hooks between frames).
    pub fn tracker_mut(&mut self) -> &mut VehicleTracker {
        &mut self.tracker
    }

    /// The destruction feed's counters.
    pub fn feed_mut(&mut self) -> &mut FeedCounters {
        &mut self.feed
    }

    /// Queues navigation events for the next step.
    pub fn push_nav_events(&mut self, events: impl IntoIterator<Item = NavEvent>) {
        self.pending_nav.extend(events);
    }

    /// Ends the tracker's tick: its seat / gone events are queued and this frame's vehicles staged (positions from
    /// the sightings, velocity from the last two, `dt` seconds apart).
    pub fn end_vehicle_tick(&mut self, dt: f32) {
        let t = self.tracker.end_tick();
        self.pending_nav.extend(t.events);
        for e in t.new {
            self.tracker.mark_registered(e);
        }
        let dt = if dt.is_finite() && dt > 1e-4 { dt } else { 1.0 / 30.0 };
        self.vehicles = self
            .tracker
            .vehicles()
            .filter_map(|v| {
                let kind = Bc2Vehicle::from_name_sid(&v.name_sid)?;
                let p = [v.matrix[12], v.matrix[13], v.matrix[14]];
                let vel = v.prev_pos.map_or([0.0; 3], |q| {
                    let d = [(p[0] - q[0]) / dt, (p[1] - q[1]) / dt, (p[2] - q[2]) / dt];
                    if d.iter().all(|x| x.is_finite() && x.abs() < 150.0) {
                        d
                    } else {
                        [0.0; 3]
                    }
                });
                Some(VehicleSnap {
                    entity_id: v.entity,
                    kind,
                    team_id: v.team,
                    pos_fb: p,
                    vel_fb: vel,
                    yaw_nem: -crate::causeway_nav::fb_matrix_yaw_cw(&v.matrix),
                    alive: v.alive,
                })
            })
            .collect();
    }

    pub fn set_objectives(&mut self, flags: Vec<ConquestFlagSnap>, mcoms: Vec<McomSnap>) {
        // Live M-COMs (round BOT-37) win over the side-file's.
        let mcoms = if self.mcom_watch.is_empty() {
            mcoms
        } else {
            self.static_mcoms.clone()
        };
        self.bases_only = bases_only(&flags, &mcoms);
        // Rush: each side's spawn base is where a bot outside its combat area walks towards (round BOT-38).
        let rush_bases = bases_only(&flags, &[]);
        for team in 1..=2u16 {
            let home = rush_bases
                .then(|| flags.iter().find(|f| f.owner_team == Some(team)).map(|f| f.pos_fb))
                .flatten();
            self.guard.set_home(team, home);
        }
        self.static_flags = flags;
        self.static_mcoms = mcoms;
        self.objectives_sent = None;
        // Every known bot picks again from the new set (the first set is often the fallback before the level's
        // capture points exist).
        // Every entity is marked, not only the ones last observed as AI: the second observer (the AIS hook) passes
        // the player's own `is_ai`, so a virtual bot's entry can read false at this moment; one bot missed here
        // kept the fallback objective for the whole session (BOT-MOVE1 live, MP_005 pid 2). The retarget itself
        // only happens on an AI observation.
        let all: Vec<u32> = self.entities.keys().copied().collect();
        self.retarget.extend(all);
    }

    /// Syncs the M-COMs with the Rush defenders' life counter (`bases_left` = counter +0x9C, `base_count` = data
    /// `BaseCount`, BOT-GS-8): the stages taken are `base_count - bases_left`, so the leading
    /// `(stages taken) x (M-COMs a stage)` M-COMs are destroyed. Negative = not read yet. (Before round BOT-36 the
    /// stages left were taken for M-COMs left, and from whichever life counter raised an event, the attackers'
    /// included: on Rush, half the M-COMs read destroyed at the start.)
    pub fn sync_rush_bases_left(&mut self, bases_left: i32, base_count: i32) {
        if bases_left < 0 || self.static_mcoms.is_empty() {
            return;
        }
        let per_stage =
            crate::mode_state::mcoms_per_stage(self.static_mcoms.len(), u32::try_from(base_count).ok(), None);
        let target_alive = (bases_left as usize).saturating_mul(per_stage as usize);
        let active = self.static_mcoms.iter().filter(|m| !m.destroyed).count();
        if active > target_alive {
            let mut to_destroy = active - target_alive;
            for m in &mut self.static_mcoms {
                if !m.destroyed && to_destroy > 0 {
                    m.destroyed = true;
                    m.armed = false;
                    to_destroy -= 1;
                }
            }
        }
    }

    /// One live read of the level's arm / defuse interactions (round BOT-37, `crate::mcom_watch`): the M-COMs, in
    /// play, armed and destroyed, replace the side-file's (Rush had none live before: the mode state listed 0
    /// M-COMs). A stage taken by the defenders' bases left stays destroyed. Every bot picks again when the M-COMs
    /// in play change (a new stage, a planted charge). Returns whether they changed.
    pub fn observe_mcoms(&mut self, reads: &[crate::mcom_watch::InteractionRead]) -> bool {
        self.observe_mcoms_on(0, reads)
    }

    /// [`Self::observe_mcoms`] for the level whose entity owner is `level` (round BOT-RUSH-1): on another level the
    /// M-COMs read so far, and the stages taken among them, are dropped first.
    pub fn observe_mcoms_on(&mut self, level: usize, reads: &[crate::mcom_watch::InteractionRead]) -> bool {
        if self.mcom_watch.set_level(level) {
            crate::host::log_line("opfor_nemesis: M-COMs: a new level, the last level's M-COMs dropped");
            self.static_mcoms.clear();
            self.bases_only = bases_only(&self.static_flags, &self.static_mcoms);
        }
        if !self.mcom_watch.observe(reads) {
            return false;
        }
        let taken: BTreeSet<u32> = self
            .static_mcoms
            .iter()
            .filter(|m| m.destroyed)
            .map(|m| m.zone_id)
            .collect();
        let mut mcoms = self.mcom_watch.snaps();
        for m in &mut mcoms {
            if taken.contains(&m.zone_id) {
                m.destroyed = true;
                m.armed = false;
                m.in_play = false;
            }
        }
        crate::host::log_line(&format!(
            "opfor_nemesis: M-COMs read: {} known, {} in play, {} armed, {} destroyed",
            mcoms.len(),
            mcoms.iter().filter(|m| m.in_play).count(),
            mcoms.iter().filter(|m| m.armed).count(),
            mcoms.iter().filter(|m| m.destroyed).count(),
        ));
        // Round BOT-RUSH-1: the same read as JSON, timed and with each M-COM, for the live checks.
        let each: Vec<String> = mcoms
            .iter()
            .map(|m| {
                format!(
                    r#"{{"zone":{},"pos":[{:.1},{:.1},{:.1}],"in_play":{},"armed":{},"destroyed":{}}}"#,
                    m.zone_id, m.pos_fb[0], m.pos_fb[1], m.pos_fb[2], m.in_play, m.armed, m.destroyed
                )
            })
            .collect();
        crate::host::log_line(&format!(
            r#"{{"ev":"bot_mode","kind":"mcoms","t":{:.1},"level":"{level:#x}","mcoms":[{}]}}"#,
            update_clock_s(),
            each.join(",")
        ));
        self.static_mcoms = mcoms;
        self.bases_only = bases_only(&self.static_flags, &self.static_mcoms);
        self.retarget_all();
        true
    }

    /// The flags' owners as the mode read found them (round BOT-37: captured flag +0xAC and owner +0x94 of each
    /// capture point, BOT-GS-3), so the commander and the fallback see captures and losses; before, each flag kept
    /// the owner it started with. Every bot picks again when one changed. Returns whether one changed.
    pub fn sync_flag_owners(&mut self, flags: &[crate::mode_state::FlagRead]) -> bool {
        let mut changed = false;
        for f in &mut self.static_flags {
            let Some(read) = flags.iter().find(|r| r.zone_id == f.zone_id) else {
                continue;
            };
            let owner = if read.captured { read.owner } else { None };
            if f.owner_team != owner {
                crate::host::log_line(&format!(
                    "opfor_nemesis: flag zone {} owner {:?} -> {owner:?}",
                    f.zone_id, f.owner_team
                ));
                f.owner_team = owner;
                f.contested = owner.is_none();
                changed = true;
            }
        }
        if changed {
            self.retarget_all();
        }
        changed
    }

    /// Whether a mode state read waits for the next step.
    pub fn has_mode_snapshot(&self) -> bool {
        self.mode.is_some()
    }

    /// The mode's state read for the next step (round BOT-36): the era and this batcher's M-COMs are added, and the
    /// defenders' bases left mark the M-COMs of the stages taken destroyed.
    pub fn set_mode_snapshot(&mut self, mut snap: crate::mode_state::GameModeSnapshot) {
        if let Some(d) = snap.defenders().copied() {
            self.sync_rush_bases_left(
                d.bases_left.map_or(-1, |b| i32::try_from(b).unwrap_or(i32::MAX)),
                d.base_count.map_or(-1, |b| i32::try_from(b).unwrap_or(i32::MAX)),
            );
        }
        if snap.era.is_empty() {
            snap.era = current_era_namespace();
        }
        if !self.bases_only {
            let _ = self.sync_flag_owners(&snap.flags);
        }
        snap.mcoms = self
            .static_mcoms
            .iter()
            .map(|m| crate::mode_state::McomRead {
                zone_id: m.zone_id,
                armed: m.armed,
                destroyed: m.destroyed,
            })
            .collect();
        self.mode = Some(snap);
    }

    pub fn frames_stepped(&self) -> u64 {
        self.frames_stepped
    }

    /// The objectives as the host holds them, as the `host_contract` line's `obj` (round SIM-6): the flags the
    /// commander is given (none on Rush) and the M-COMs.
    pub fn objectives_json(&self) -> String {
        let flags: Vec<(u32, Option<u16>)> = if self.bases_only || !self.static_mcoms.is_empty() {
            Vec::new()
        } else {
            self.static_flags.iter().map(|f| (f.zone_id, f.owner_team)).collect()
        };
        let mcoms: Vec<(u32, bool, bool, bool)> = self
            .static_mcoms
            .iter()
            .map(|m| (m.zone_id, m.in_play, m.armed, m.destroyed))
            .collect();
        crate::host_contract::objectives_json(&flags, &mcoms)
    }

    pub fn update_move_target(&mut self, pid: u32, pos_fb: [f32; 3]) {
        self.entities.entry(pid).or_default().last_move_target_fb = pos_fb;
    }

    /// Records an entity's stance / firing / spotted reads for this frame (after `observe_and_maybe_step`); the
    /// firing cue holds for DICE's [`FIRE_KEEP_S`] after the last shot.
    pub fn observe_cues(&mut self, pid: u32, raw: RawCues) {
        let dt = self.frame_dt;
        let entry = self.entities.entry(pid).or_default();
        entry.fire_hold_s = fire_hold(entry.fire_hold_s, raw.fire_level, dt);
        entry.cues = SoldierCues {
            pose: raw.pose.and_then(pose_cue),
            firing: entry.alive && entry.fire_hold_s > 0.0,
            spotted: raw.spotted_kind.is_some_and(spotted_cue),
        };
    }

    /// Records an entity's health read for this frame (after `observe_and_maybe_step`): Nemesis gets the health in
    /// the snapshot and a `DamageTaken` for every drop of at least [`crate::shot_stats::MIN_DROP`] while alive
    /// (FIX-T5-BOTS: before, only death sent one and the health was always 100, so no living bot was ever under
    /// fire: LIVE-TRAIN-5 MP_005 / MP_012GR logged in-cover and open fire time 0 s with 71 / 103 enemy kills).
    /// `None` (dead, seated, or no read) forgets the last read.
    pub fn observe_health(&mut self, pid: u32, health: Option<f32>) {
        let entry = self.entities.entry(pid).or_default();
        let now = health
            .filter(|h| h.is_finite() && entry.alive)
            .map(|h| h.clamp(0.0, 100.0));
        if let (Some(prev), Some(h)) = (entry.health, now)
            && prev - h >= crate::shot_stats::MIN_DROP
        {
            self.pending_events.push(WorldEvent::DamageTaken {
                victim: EntityId::new(pid, 0),
                attacker: None,
                amount: prev - h,
                impact_pos: fb_to_nemesis(entry.last_pos_fb),
            });
        }
        entry.health = now;
    }

    /// Records a live entity observation (AI or human). If `pid` was already seen in the current
    /// frame, flushes the accumulated frame to `adapter` first (1 Nemesis step per server frame).
    #[allow(clippy::too_many_arguments)]
    pub fn observe_and_maybe_step(
        &mut self,
        adapter: &mut OpforNemesisAdapter,
        pid: u32,
        team_id: u16,
        is_ai: bool,
        alive: bool,
        in_vehicle: bool,
        domain: LocomotionDomain,
        role: AgentRole,
        live_pos_fb: Option<[f32; 3]>,
        dt_seconds: f32,
        team1_tickets: i32,
        team2_tickets: i32,
    ) -> Option<BotControlOutput> {
        // The level's capture points and M-COMs to the causeway bridge, once per set and bridge (round BOT-PERF-2,
        // review BP1 S3: a goal at one of them never moves off an islet beyond arming / capture range).
        if let Some(nav) = adapter.causeway()
            && self.objectives_sent != Some(nav.id())
        {
            // a capture area's reach (the bridge caps it at its islet reach) / an M-COM's arming reach
            let pts: Vec<([f32; 3], f32)> = self
                .static_flags
                .iter()
                .map(|f| (f.pos_fb, FLAG_ISLET_REACH_M))
                .chain(
                    self.static_mcoms
                        .iter()
                        .map(|m| (m.pos_fb, m.arm_use.radius_m.unwrap_or(MCOM_ISLET_REACH_M))),
                )
                .collect();
            nav.set_objectives(&pts);
            self.objectives_sent = Some(nav.id());
        }
        let dt = if dt_seconds.is_finite() && dt_seconds > 1e-4 {
            dt_seconds.min(0.25)
        } else {
            1.0 / 30.0
        };

        // Frame boundary: the same entity is reporting again -> step Nemesis ONCE for the whole frame.
        if self.seen_this_frame.contains(&pid) {
            let t0 = std::time::Instant::now();
            self.flush_frame(adapter, team1_tickets, team2_tickets);
            lock_diag::stepped(u32::try_from(t0.elapsed().as_micros()).unwrap_or(u32::MAX));
        }

        self.frame_dt = dt;
        self.seen_this_frame.insert(pid);

        let entry = self.entities.entry(pid).or_default();
        let was_alive = entry.alive;
        entry.team_id = team_id;
        entry.is_ai = is_ai;
        entry.alive = alive;
        entry.in_vehicle = in_vehicle;
        entry.domain = domain;
        entry.role = role;

        if let Some(p) = live_pos_fb {
            if entry.has_pos {
                let raw_v = [
                    (p[0] - entry.last_pos_fb[0]) / dt,
                    (p[1] - entry.last_pos_fb[1]) / dt,
                    (p[2] - entry.last_pos_fb[2]) / dt,
                ];
                // Clamp finite-difference velocity to guard against spawn/teleport spikes.
                let spd_sq = raw_v[0] * raw_v[0] + raw_v[1] * raw_v[1] + raw_v[2] * raw_v[2];
                entry.vel_fb = if spd_sq <= 120.0 * 120.0 { raw_v } else { [0.0; 3] };
            }
            entry.last_pos_fb = p;
            entry.has_pos = true;
        }

        let last_pos_fb = entry.last_pos_fb;

        // A new life (or new objectives): the bot's objective is its squad's from the commander's plan, else (no plan
        // for it yet) the fallback picked from where it stands (round BOT-37).
        if is_ai && alive && (!was_alive || self.retarget.contains(&pid)) {
            let planned = adapter.plan_objective_fb(pid);
            let obj = planned.or_else(|| {
                live_pos_fb.and_then(|p| pick_objective_fb(&self.static_flags, &self.static_mcoms, team_id, p, pid))
            });
            if let Some(obj) = obj {
                self.set_objective(adapter, pid, team_id, obj, planned.is_some());
                self.retarget.remove(&pid);
            }
        }

        // Emit DamageTaken on alive -> dead transition so TacticalMemory records real kill zones.
        if was_alive && !alive {
            self.pending_events.push(WorldEvent::DamageTaken {
                victim: EntityId::new(pid, 0),
                attacker: None,
                amount: 100.0,
                impact_pos: fb_to_nemesis(last_pos_fb),
            });
        }

        if is_ai {
            self.cached_outputs.get(&pid).copied()
        } else {
            None
        }
    }

    /// Flushes all accumulated entities & events into a single `OpforNemesisAdapter` step.
    pub fn flush_frame(&mut self, adapter: &mut OpforNemesisAdapter, team1_tickets: i32, team2_tickets: i32) {
        if self.entities.is_empty() {
            self.seen_this_frame.clear();
            return;
        }
        let mut snap = FrostbiteWorldSnapshot {
            dt_seconds: self.frame_dt,
            team1_tickets,
            team2_tickets,
            // Rush's capture points are the sides' bases: never objectives, with or without M-COMs known.
            flags: if self.bases_only || !self.static_mcoms.is_empty() {
                Vec::new()
            } else {
                self.static_flags.clone()
            },
            mcoms: self.static_mcoms.clone(),
            mode: self.mode.take(),
            ..FrostbiteWorldSnapshot::default()
        };
        snap.events.append(&mut self.pending_events);
        let left = std::mem::take(&mut self.left);
        snap.despawns.extend(left.iter().copied());
        snap.vehicles = std::mem::take(&mut self.vehicles);
        snap.nav_events.append(&mut self.pending_nav);

        for (&pid, ent) in &mut self.entities {
            let pos_fb = if ent.has_pos {
                ent.last_pos_fb
            } else {
                ent.last_move_target_fb
            };
            let rec = ServerEntitySnap {
                entity_id: EntityId::new(pid, 0),
                team_id: ent.team_id,
                domain: ent.domain,
                role: ent.role,
                pos_fb,
                vel_fb: ent.vel_fb,
                health: if ent.alive { ent.health.unwrap_or(100.0) } else { 0.0 },
                max_health: 100.0,
                alive: ent.alive,
                is_ai: ent.is_ai,
                in_vehicle: ent.in_vehicle,
                cues: ent.cues,
            };
            // Round BOT-DETECT: a human's ServerPlayer ticks for some seconds on team 0 before it joins a side (live
            // train 5, nav-bake probe: 146-366 frames); spawned then, it stayed of no side and no bot ever saw it.
            // Round BOT-PROTO-05: the update carries the side, so only a bot's team change re-adds it.
            if ent.spawned && ent.is_ai && ent.spawned_team != ent.team_id {
                // Despawns come after spawns in a Nemesis step: the fresh spawn waits for the next frame.
                ent.spawned = false;
                snap.despawns.push(rec.entity_id);
            } else if !ent.spawned {
                // a pid that left this frame spawns again only after its despawn (next frame)
                if crate::bot_squads::is_playing_team(ent.team_id) && !left.contains(&rec.entity_id) {
                    ent.spawned = true;
                    ent.spawned_team = ent.team_id;
                    snap.spawns.push(rec);
                }
            } else {
                snap.updates.push(rec);
            }
            // A human's side or seat domain as Nemesis now has it (protocol 0.5): one line per change.
            if ent.spawned && !ent.is_ai && ent.sent_identity != Some((ent.team_id, ent.domain)) {
                ent.sent_identity = Some((ent.team_id, ent.domain));
                crate::host::log_line(&identity_line(
                    pid,
                    ent.team_id,
                    ent.domain,
                    adapter.manager().clock_s(),
                ));
            }
        }

        let outputs = adapter.ingest_world_snapshot(&snap);
        self.cached_outputs.clear();
        for &out in outputs {
            let pid = match out {
                BotControlOutput::HybridOrder(h) => h.entity_id.index(),
                BotControlOutput::DirectInput(d) => d.entity_id.index(),
            };
            self.cached_outputs.insert(pid, out);
        }
        self.seen_this_frame.clear();
        self.frames_stepped += 1;
        if self.frames_stepped.is_multiple_of(PLAN_SYNC_FRAMES) {
            self.follow_plan(adapter);
        }
    }

    /// Gives `pid` the objective `obj` (the guard's front when its team found that out of bounds).
    fn set_objective(
        &mut self,
        adapter: &mut OpforNemesisAdapter,
        pid: u32,
        team_id: u16,
        obj: [f32; 3],
        from_plan: bool,
    ) {
        self.picked.insert(pid, obj);
        if from_plan {
            self.from_plan.insert(pid);
        } else {
            self.from_plan.remove(&pid);
        }
        adapter.set_agent_objective_fb(pid, self.guard.front_for(team_id, obj));
    }

    /// Every living bot whose squad's planned objective moved takes it (round BOT-37); a bot without a plan keeps its
    /// objective (the fallback until the commander plans for it).
    fn follow_plan(&mut self, adapter: &mut OpforNemesisAdapter) {
        let bots: Vec<(u32, u16)> = self
            .entities
            .iter()
            .filter(|(_, e)| e.is_ai && e.alive)
            .map(|(&pid, e)| (pid, e.team_id))
            .collect();
        for (pid, team) in bots {
            let Some(obj) = adapter.plan_objective_fb(pid) else {
                continue;
            };
            let current = self.picked.get(&pid).copied();
            if current.is_none_or(|c| !same_objective(c, obj)) || !self.from_plan.contains(&pid) {
                self.set_objective(adapter, pid, team, obj, true);
            }
        }
    }

    /// Whether `pid`'s objective is its squad's from the commander's plan.
    pub fn objective_from_plan(&self, pid: u32) -> bool {
        self.from_plan.contains(&pid)
    }
}

/// Whether a level's capture points are only the two sides' spawn bases (Rush, Squad Rush: two points, each owned
/// by a side from the start, and no M-COMs known). Conquest levels have neutral flags; their bases are left out at
/// discovery (`initial owner == takeable only by`).
pub fn bases_only(flags: &[ConquestFlagSnap], mcoms: &[McomSnap]) -> bool {
    mcoms.is_empty() && flags.len() == 2 && flags.iter().all(|f| f.owner_team.is_some())
}

/// Decodes optional `config/nemesis_objectives.txt` for Conquest flags and Rush M-COMs:
/// - `FLAG <id> <owner_team:0|1|2> <x,y,z>`
/// - `MCOM <id> <defender_team:1|2> <x,y,z>`
pub fn decode_objectives_sidefile(text: &str) -> (Vec<ConquestFlagSnap>, Vec<McomSnap>) {
    let parse_vec3 = |s: &str| -> Option<[f32; 3]> {
        let mut it = s.split(',');
        let x = it.next()?.trim().parse::<f32>().ok()?;
        let y = it.next()?.trim().parse::<f32>().ok()?;
        let z = it.next()?.trim().parse::<f32>().ok()?;
        Some([x, y, z])
    };
    let mut flags = Vec::new();
    let mut mcoms = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.first().copied() {
            Some("FLAG") if parts.len() >= 4 => {
                if let (Ok(zone_id), Ok(owner), Some(pos_fb)) =
                    (parts[1].parse::<u32>(), parts[2].parse::<u16>(), parse_vec3(parts[3]))
                {
                    flags.push(ConquestFlagSnap {
                        zone_id,
                        pos_fb,
                        owner_team: (owner == 1 || owner == 2).then_some(owner),
                        contested: false,
                    });
                }
            }
            Some("MCOM") if parts.len() >= 4 => {
                if let (Ok(zone_id), Ok(defender_team), Some(pos_fb)) =
                    (parts[1].parse::<u32>(), parts[2].parse::<u16>(), parse_vec3(parts[3]))
                {
                    mcoms.push(McomSnap {
                        zone_id,
                        pos_fb,
                        defender_team,
                        armed: false,
                        destroyed: false,
                        in_play: true,
                        arm_use: Default::default(),
                        defuse_use: Default::default(),
                    });
                }
            }
            _ => {}
        }
    }
    (flags, mcoms)
}

static FRAME_BATCHER: Mutex<Option<FrameBatcher>> = Mutex::new(None);

/// Configuration for the Nemesis + virtual ServerPlayer runtime hooks (parsed from `[dev]` in `config/opfor.ini`).
#[derive(Clone, Default, Debug)]
pub struct AisRest2Config {
    pub nemesis_ai: bool,
    pub nemesis_direct_input: bool,
    pub nemesis_ais_probe: bool,
    pub nemesis_bots: u32,
    pub ai_hold_jump: Option<u32>,
    pub ai_hold_throttle: Option<u32>,
    pub nemesis_hpd: Option<String>,
    pub sector_offsets: Option<(i32, i32)>,
    /// `[dev] level` (the dev start trigger's level): finds its `.cwnav` (or, legacy, its `pathdata.hpd` when
    /// `nemesis_hpd` is unset).
    pub level: Option<String>,
    /// causeway settings (`[dev] nav_backend`, `cwnav`, `causeway_*`; round CW13).
    pub causeway: CausewayConfig,
    /// `[dev] bot_squad_lead_to_human` (decision B2; on unless set false): a bot squad leader hands the lead to a
    /// human who joins its squad.
    pub squad_lead_to_human: bool,
    /// `[dev] bot_teams` (1..=4; 0 or `auto`, the default since round BOT-12: the mode's own teams and team sizes,
    /// `crate::bot_squads::mode_roster`): the teams the virtual bots are dealt to.
    pub bot_teams: u16,
    /// `[dev] bot_seat_takeover` (the user's ruling 2026-12-05; on unless set false): a human may take any seat a
    /// bot holds; the bot moves to a free seat or gets out (`crate::bot_seats`).
    pub seat_takeover: bool,
    /// `[dev] human_ride_request` (a test aid, off by default): a human on foot posts a Ride request on their team's
    /// board every 10 s, so a bot driver comes and waits for them.
    pub human_ride_request: bool,
    /// `[dev] human_takeover_test` (a test aid, off by default): once, the human on foot takes the first bot-held
    /// seat of any vehicle, without the reach test.
    pub human_takeover_test: bool,
    /// `[dev] human_team` (a test aid, 0 = off): the human is moved to this team before their first spawn, so a
    /// test can join either side (BF43-FIX-15).
    pub human_team: u16,
    /// `[dev] human_trace` (a test aid, off by default): the human's spawns, seat changes and position every 5 s.
    pub human_trace: bool,
    /// `[dev] bot_join`, `bot_fill_s`, `bot_refill_delay_s`, `bot_remove_alive`, `bot_switch_room`,
    /// `bot_start_delay_s`, `bot_respawn_delay_s` (round BOT-JOIN-1); `bots` and `team_count` come from
    /// `nemesis_bots` and `bot_teams`.
    pub balance: crate::team_balance::BalanceConfig,
}

/// `[dev] bot_seat_takeover` (on by default).
static SEAT_TAKEOVER: AtomicBool = AtomicBool::new(true);
/// `[dev] human_ride_request` (off by default).
static HUMAN_RIDE_REQUEST: AtomicBool = AtomicBool::new(false);
/// `[dev] human_takeover_test` (off by default; one-shot).
static HUMAN_TAKEOVER_TEST: AtomicBool = AtomicBool::new(false);
/// `[dev] human_team` (0 = off).
static HUMAN_TEAM: AtomicU32 = AtomicU32::new(0);
/// `[dev] human_trace` (off by default).
static HUMAN_TRACE: AtomicBool = AtomicBool::new(false);
/// `ServerPlayer` -> its requested team (read by the auto team join 0x573FC0 while the player has no team).
const PLAYER_REQUESTED_TEAM_OFFSET: usize = 0x140;

/// The active era's kit count (BOT-10): the mode table's (BFBC1: 5, BF1943 Vanilla: 3), else BFBC2's 4.
fn active_kit_count() -> u8 {
    crate::host::active_kit_count().unwrap_or(4)
}

/// Gives the bots the level's ground cover (the `CONC` layer of the level's `.cwnav`, or `[dev] concealment_cwnav`)
/// and the human's grass setting (`[dev] bot_grass`, else the active era's `settings.ini`); round BOT-17. Returns a
/// log line.
pub fn install_concealment(
    adapter: &mut OpforNemesisAdapter,
    opfor_root: &Path,
    cfg: &CausewayConfig,
    level_cwnav: &Path,
) -> String {
    let settings = crate::host::active_documents()
        .map(|d| d.join("BFBC2").join("settings.ini"))
        .and_then(|p| std::fs::read_to_string(p).ok());
    let (grass, from) = crate::causeway_nav::grass_setting(cfg, settings.as_deref());
    let view = grass.view();
    adapter.set_grass_view(view);
    if !cfg.concealment {
        adapter.set_concealment(None);
        return "off ([dev] bot_concealment = false)".into();
    }
    let path = match cfg.concealment_cwnav.as_deref() {
        Some(p) if Path::new(p).is_absolute() => PathBuf::from(p),
        Some(p) => opfor_root.join(p),
        None => level_cwnav.to_path_buf(),
    };
    let grid = crate::causeway_nav::load_static(&path).and_then(crate::causeway_nav::concealment_grid);
    let grass_line = format!(
        "grass {grass:?} from {from} (view scale {}, density scale {}; ViewDistance 55 draws to {} m)",
        view.view_distance_scale,
        view.density_scale,
        view.draw_distance(55.0)
    );
    match grid {
        Ok(Some(g)) => {
            let line = format!(
                "'{}': {} ground-cover cells, {} foliage volumes; {grass_line}",
                path.display(),
                g.cell_count(),
                g.volumes().len()
            );
            adapter.set_concealment(Some(g));
            line
        }
        Ok(None) => {
            adapter.set_concealment(None);
            format!(
                "'{}' has no CONC layer: a stale bake (run Setup's install or repair); bots see through grass; {grass_line}",
                path.display()
            )
        }
        Err(e) => {
            adapter.set_concealment(None);
            format!("'{}': {e}; bots see through grass; {grass_line}", path.display())
        }
    }
}

/// Loads the level's `.cwnav` and installs it as the manager's navigation (`Err`: why the legacy path runs).
pub fn install_causeway_for_level(
    adapter: &mut OpforNemesisAdapter,
    opfor_root: &Path,
    cfg: &CausewayConfig,
    level: Option<&str>,
) -> Result<String, String> {
    if cfg.backend != NavBackendChoice::Causeway {
        return Err("[dev] nav_backend = legacy".into());
    }
    let path = crate::causeway_nav::resolve_level_cwnav(opfor_root, cfg.cwnav.as_deref(), level).ok_or_else(|| {
        format!(
            "no .cwnav for level {level:?} (cwnav={:?}; build it: opfor-cli causeway-bake <level>)",
            cfg.cwnav
        )
    })?;
    let t0 = std::time::Instant::now();
    let nav = NavHandle::load(&path, cfg.rebuild_tiles_per_tick)?.use_rebuild_worker();
    let lv = std::sync::Arc::clone(&nav.level);
    adapter.install_causeway(nav);
    crate::host::log_line(&format!(
        "opfor_nemesis: concealment: {}",
        install_concealment(adapter, opfor_root, cfg, &path)
    ));
    Ok(format!(
        "causeway '{}' ({} bytes, {} classes, foot={:?} light={:?} heavy={:?} boat={:?} heli={:?} plane={:?}, {} destructible objects / {} parts, {} vehicle spawners from the .cwscene, rebuild {} tiles/tick, loaded in {:.0} ms)",
        lv.cwnav.display(),
        lv.bytes,
        lv.classes.all.len(),
        lv.classes.foot.map(|c| c.0),
        lv.classes.light.map(|c| c.0),
        lv.classes.heavy.map(|c| c.0),
        lv.classes.boat.map(|c| c.0),
        lv.classes.heli.map(|c| c.0),
        lv.classes.plane.map(|c| c.0),
        lv.parts.objects(),
        lv.parts.parts(),
        lv.sites.len(),
        cfg.rebuild_tiles_per_tick,
        t0.elapsed().as_secs_f64() * 1000.0
    ))
}

/// Initializes the global `OpforNemesisAdapter` (called from `ai_runtime::install` when
/// `[dev] nemesis_ai = true`, `nemesis_bots > 0`, or `nemesis_ais_probe = true`).
pub fn init_global(opfor_root: &Path, cfg: &AisRest2Config) {
    let active = cfg.nemesis_ai || cfg.nemesis_bots > 0;
    NEMESIS_AI_ACTIVE.store(active, Ordering::Release);
    AIS_PROBE_ACTIVE.store(cfg.nemesis_ais_probe, Ordering::Release);
    AIS_PROBE_LINES.store(0, Ordering::Release);
    AIS_HOLD_JUMP_PID.store(cfg.ai_hold_jump.unwrap_or(u32::MAX), Ordering::Release);
    AIS_HOLD_THROTTLE_PID.store(cfg.ai_hold_throttle.unwrap_or(u32::MAX), Ordering::Release);
    NEMESIS_VIRTUAL_BOT_COUNT.store(cfg.nemesis_bots.min(31), Ordering::Release);
    if let Ok(mut g) = BALANCE_CFG.lock() {
        *g = Some(crate::team_balance::BalanceConfig {
            bots: cfg.nemesis_bots.min(31),
            team_count: cfg.bot_teams.min(crate::bot_squads::MAX_TEAMS),
            ..cfg.balance
        });
    }
    VIRTUAL_BOTS_SPAWNED.store(false, Ordering::Release);
    HUMAN_ENGINE_TEAM.store(
        crate::bot_squads::pack_human_team(level_generation(), u32::MAX),
        Ordering::Release,
    );
    // review EXIT-CRASH-FIX-2b N5: no join flags or soldier carried into a new session on the same generation
    HUMAN_LEVEL_FLAGS.store(u64::from(level_generation()) << 32, Ordering::Release);
    HUMAN_SOLDIER.store(u64::from(level_generation()) << 32, Ordering::Release);
    HUMAN_PLAYER.store(u64::MAX, Ordering::Release);
    for w in [&GEN_START_HOLDER, &GEN_START_SOLDIER, &GEN_START_LOAD] {
        w.store(u64::MAX, Ordering::Release);
    }
    IN_SPAWN_CALL.reset();
    if let Ok(mut g) = SPAWN_GATE.lock() {
        *g = crate::bot_squads::SpawnGate::new();
    }

    if !active {
        crate::host::log_line(&format!(
            "opfor_nemesis: AIS-rest2 probe active (hold_jump={:?}, hold_throttle={:?})",
            cfg.ai_hold_jump, cfg.ai_hold_throttle
        ));
        return;
    }

    // Virtual ServerPlayers always use DirectInput (`EntryInputState`).
    let path = if cfg.nemesis_direct_input || cfg.nemesis_bots > 0 {
        ControlPath::DirectInput
    } else {
        ControlPath::HybridOrder
    };
    let mut adapter = OpforNemesisAdapter::new(795_745, ADAPTER_BOUNDS_MIN_FB, ADAPTER_BOUNDS_MAX_FB, path);
    adapter.set_squad_lead_to_human(cfg.squad_lead_to_human);
    SEAT_TAKEOVER.store(cfg.seat_takeover, Ordering::Relaxed);
    HUMAN_RIDE_REQUEST.store(cfg.human_ride_request, Ordering::Relaxed);
    HUMAN_TAKEOVER_TEST.store(cfg.human_takeover_test, Ordering::Relaxed);
    HUMAN_TEAM.store(u32::from(cfg.human_team), Ordering::Relaxed);
    HUMAN_TRACE.store(cfg.human_trace, Ordering::Relaxed);

    let (off_x, off_z) = cfg.sector_offsets.unwrap_or((0, 0));

    // causeway first (round CW13); the legacy navigation below runs only when it cannot.
    let causeway = install_causeway_for_level(&mut adapter, opfor_root, &cfg.causeway, cfg.level.as_deref());
    match &causeway {
        Ok(msg) => crate::host::log_line(&format!("opfor_nemesis: navigation source: {msg}")),
        Err(why) => crate::host::log_line(&format!("opfor_nemesis: causeway not used ({why}); legacy navigation")),
    }

    // The traversal v3 side-file (`config/nemesis_traversal_v3.txt`) is preferred; without one the level's
    // `pathdata.hpd` route graph(s) are decoded and handed to Nemesis (round NAV-HPD-FIX).
    let side_path = opfor_root.join("config").join("nemesis_traversal_v3.txt");
    let side = std::fs::read_to_string(&side_path)
        .ok()
        .filter(|_| causeway.is_err())
        .map(|text| decode_traversal_v3_sidefile(&text))
        .filter(|(polys, _)| !polys.is_empty());
    if side.is_none() && causeway.is_err() {
        let hpds = resolve_level_hpds(opfor_root, cfg.nemesis_hpd.as_deref(), cfg.level.as_deref());
        if hpds.is_empty() {
            crate::host::log_line(&format!(
                "opfor_nemesis: no pathdata.hpd for this start (nemesis_hpd={:?}, level={:?})",
                cfg.nemesis_hpd, cfg.level
            ));
        }
        for (full, layer) in hpds {
            match std::fs::read(&full) {
                Ok(bytes) => match adapter.load_hpd_bytes(&bytes, layer) {
                    Ok(s) => crate::host::log_line(&format!(
                        "opfor_nemesis: loaded HPD '{}' ({}, v2={}, sectors={}, nodes={} of {} records, \
                         edges={}, heights={:?}, nodes outside their sector={}, bad sectors={}, \
                         file SectorOffsets={:?} ({} of {} sectors){})",
                        full.display(),
                        layer.name(),
                        s.is_v2,
                        s.sectors,
                        s.nodes,
                        s.raw_nodes,
                        s.edges,
                        s.height_range,
                        s.nodes_outside_sector,
                        s.bad_sectors,
                        s.file_sector_offsets,
                        s.sectors_on_offsets,
                        s.sectors,
                        match (cfg.sector_offsets, s.file_sector_offsets) {
                            (Some(c), Some(f)) if c != f => format!(", differs from [dev] sector_offsets {c:?}"),
                            _ => String::new(),
                        }
                    )),
                    Err(e) => crate::host::log_line(&format!(
                        "opfor_nemesis: HPD decode failed for '{}': {e}",
                        full.display()
                    )),
                },
                Err(e) => {
                    crate::host::log_line(&format!("opfor_nemesis: could not read HPD '{}': {e}", full.display()))
                }
            }
        }
    }
    if causeway.is_err() {
        let source = adapter.select_nav_source(
            side.as_ref().map(|(p, q)| (p.as_slice(), q.as_slice())),
            off_x as f32,
            off_z as f32,
        );
        for (g, l) in adapter
            .hpd_layers
            .iter()
            .filter(|(g, _)| g.nodes.len() < adapter.min_route_nodes)
        {
            crate::host::log_line(&format!(
                "opfor_nemesis: {} route graph of {} nodes not used (fewer than {}: a placeholder, no level coverage)",
                l.name(),
                g.nodes.len(),
                adapter.min_route_nodes
            ));
        }
        crate::host::log_line(&format!("opfor_nemesis: navigation source: {source}"));
    }
    CAUSEWAY_ACTIVE.store(causeway.is_ok(), Ordering::Release);
    POSE_LOG_EVERY.store(cfg.causeway.pose_log_every, Ordering::Release);
    BOT_INPUT_PROBE_EVERY.store(cfg.causeway.bot_input_probe_every, Ordering::Release);
    BOT_SCORING_JOIN.store(cfg.causeway.bot_scoring_join, Ordering::Release);
    COMBAT_LOG_EVERY_S.store(cfg.causeway.combat_log_every_s, Ordering::Release);
    AREA_GUARD_ON.store(cfg.causeway.area_guard, Ordering::Release);
    DEV_ROUND_TICKETS.store(cfg.causeway.round_tickets, Ordering::Release);
    HOST_CONTRACT_EVERY_S.store(cfg.causeway.host_contract_every_s, Ordering::Release);
    #[cfg(target_arch = "x86")]
    ais_hooks::reset_host_contract();
    if let Ok(mut c) = CAUSEWAY_CFG.lock() {
        *c = Some(cfg.causeway.clone());
    }

    // The old adapter (the last level's bridge, whose drop joins its rebuild worker) is dropped after the lock is
    // released, so the server thread's readers never wait on that join (review BP2 S4).
    let old = GLOBAL_ADAPTER
        .lock()
        .ok()
        .and_then(|mut guard| guard.replace(AdapterSlot(adapter)));
    drop(old);

    let mut batcher = FrameBatcher::new();
    let obj_path = opfor_root.join("config").join("nemesis_objectives.txt");
    if let Ok(text) = std::fs::read_to_string(&obj_path) {
        let (flags, mcoms) = decode_objectives_sidefile(&text);
        if !flags.is_empty() || !mcoms.is_empty() {
            crate::host::log_line(&format!(
                "opfor_nemesis: loaded {} flags, {} M-COMs from nemesis_objectives.txt",
                flags.len(),
                mcoms.len()
            ));
            batcher.set_objectives(flags, mcoms);
        }
    }
    if let Ok(mut guard) = FRAME_BATCHER.lock() {
        *guard = Some(batcher);
    }
    if let Ok(mut root) = OPFOR_ROOT_DIR.lock() {
        *root = Some(opfor_root.to_path_buf());
    }
    crate::host::log_line(&format!(
        "opfor_nemesis: initialized (path={path:?}, probe={}, hold_jump={:?}, push_site={AI_INPUT_PUSH_ADDR:#010X})",
        cfg.nemesis_ais_probe, cfg.ai_hold_jump
    ));
}

#[derive(Clone, Debug)]
struct ActiveRosterBot {
    roster_id: u32,
    name: String,
    rank: u8,
    team_id: u16,
    preferred_role: AgentRole,
    profile: AgentPerformanceProfile,
    prev_alive: bool,
    deaths_observed: u32,
    ticks_alive: u32,
}

static OPFOR_ROOT_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
static ACTIVE_ROSTER: Mutex<Option<crate::bot_roster::BotRoster>> = Mutex::new(None);
static ACTIVE_MATCH_BOTS: Mutex<BTreeMap<usize, ActiveRosterBot>> = Mutex::new(BTreeMap::new());
/// Bots that left during the match (round BOT-JOIN-1): their roster stats still count at the match's end.
static DEPARTED_MATCH_BOTS: Mutex<Vec<ActiveRosterBot>> = Mutex::new(Vec::new());
static ACTIVE_MATCH_ERA_NS: Mutex<String> = Mutex::new(String::new());
static ACTIVE_MATCH_MAP: Mutex<String> = Mutex::new(String::new());

/// Sets the active OPFOR era namespace (`bc2`, `vietnam`, `bc1`, `pacific`) for per-era
/// `bot_roster.toml` and `TacticalMemory` isolation.
pub fn set_active_era_mode(mode: opfor_vfs::ModeId) {
    let ns = match mode {
        opfor_vfs::ModeId::Bfbc1 => "bc1",
        opfor_vfs::ModeId::Bf1943 => "pacific",
        opfor_vfs::ModeId::Vietnam => "vietnam",
        opfor_vfs::ModeId::Bfbc2 => "bc2",
    };
    if let Ok(mut g) = ACTIVE_MATCH_ERA_NS.lock() {
        *g = ns.to_string();
    }
}

fn current_era_namespace() -> String {
    if let Ok(g) = ACTIVE_MATCH_ERA_NS.lock()
        && !g.is_empty()
    {
        return g.clone();
    }
    "bc2".to_string()
}

fn current_map_slug() -> String {
    if let Ok(m) = ACTIVE_MATCH_MAP.lock()
        && !m.is_empty()
    {
        return m.clone();
    }
    "mp_match".to_string()
}

/// Persists updated virtual bot XP, rank-ups, career stats, and map `TacticalMemory` on
/// a multiplayer round's end: the host calls it from the scoring object's RoundOver handler 0x86FAD0 (round
/// ROUND-END-STATS; before it, from every stats finalize, which also comes mid-round). Strictly bypassed on
/// Singleplayer campaign sessions.
pub fn on_mp_round_finalize() {
    #[cfg(target_arch = "x86")]
    if matches!(crate::host::last_start_type(), Some(3 | 4)) {
        return;
    }
    // EXIT-CRASH-FIX-2 (review SF2): the next round may restart without the server level load 0x00574FB0; a new
    // generation closes the spawn gate until the human's fresh join either way (a reload after it bumps once more).
    // the holder at the round end: the alive clock waits for a new one (review EXIT-CRASH-FIX-2c F1)
    #[cfg(target_arch = "x86")]
    let holder = ais_hooks::server_context_ptrs().0 as u32;
    #[cfg(not(target_arch = "x86"))]
    let holder = 0;
    // STALE-PTR-2: the level may be torn down after the round-over screen; nothing more goes to it from here. Held
    // BEFORE the bump (review REVIEW-SP2 SF3b), bound to the bump's generation: a live read of the round's own
    // generation never lifts it (review REVIEW-SP3 NEW-SF1).
    let level = level_generation();
    let until = level.wrapping_add(1);
    if LEVEL_HOLD.on_round_over(until) {
        log_level_hold(
            crate::bot_squads::HoldCause::RoundOver,
            level,
            &format!(r#","until":{until}"#),
        );
    }
    bump_level_generation("round end", false, holder);
    let opfor_root = match OPFOR_ROOT_DIR.lock() {
        Ok(g) => match g.clone() {
            Some(p) => p,
            None => return,
        },
        Err(_) => return,
    };
    let era_ns = ACTIVE_MATCH_ERA_NS
        .lock()
        .ok()
        .filter(|s| !s.is_empty())
        .map_or_else(|| current_era_namespace().to_string(), |s| s.clone());

    let t1_tickets = LIVE_TEAM1_TICKETS.load(Ordering::Relaxed);
    let t2_tickets = LIVE_TEAM2_TICKETS.load(Ordering::Relaxed);
    let winning_team: Option<u16> = if t1_tickets > t2_tickets {
        Some(1)
    } else if t2_tickets > t1_tickets {
        Some(2)
    } else {
        None
    };

    // 1. Update & atomically save `bot_roster.toml`.
    if let (Ok(mut roster_guard), Ok(bots_guard)) = (ACTIVE_ROSTER.lock(), ACTIVE_MATCH_BOTS.lock())
        && let Some(roster) = roster_guard.as_mut()
    {
        roster.match_counter = roster.match_counter.saturating_add(1);
        let mut updated = 0usize;
        // bots that left during the match count too (round BOT-JOIN-1)
        let departed = DEPARTED_MATCH_BOTS
            .lock()
            .map(|mut d| std::mem::take(&mut *d))
            .unwrap_or_default();
        for bot in bots_guard.values().chain(departed.iter()) {
            if let Some(entry) = roster.get_mut(bot.roster_id) {
                let won = winning_team == Some(bot.team_id);
                // Baseline participation score proportional to active combat ticks (until
                // Frostbite's per-player scoreboard kill/score reader is wired).
                let score = u64::from(bot.ticks_alive / 30).saturating_mul(10);
                entry.record_match_result(0, bot.deaths_observed, score, won);
                updated += 1;
            }
        }
        let path = crate::bot_roster::roster_path_for_era(&opfor_root, &era_ns);
        match roster.save_atomic(&path) {
            Ok(()) => crate::host::log_line(&format!(
                "opfor_nemesis: finalized MP round #{}, persisted {updated} bot(s) to '{}'",
                roster.match_counter,
                path.display()
            )),
            Err(e) => crate::host::log_line(&format!(
                "opfor_nemesis: failed to save bot_roster.toml '{}': {e}",
                path.display()
            )),
        }
    }

    // 2. Persist per-team map `TacticalMemory` for cross-match learning.
    let map_name = current_map_slug();
    if let Ok(adapter_guard) = GLOBAL_ADAPTER.lock()
        && let Some(adapter) = adapter_guard.as_ref()
    {
        for team in [1u16, 2u16] {
            if let Some(bytes) = adapter.export_tactical_memory(team) {
                let mem_path = crate::bot_roster::tactical_memory_path(&opfor_root, &era_ns, &map_name, team);
                if let Some(parent) = mem_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Err(e) = std::fs::write(&mem_path, &bytes) {
                    crate::host::log_line(&format!(
                        "opfor_nemesis: failed to save TacticalMemory team={team} '{}': {e}",
                        mem_path.display()
                    ));
                }
            }
        }
    }
}

/// Lock diagnostics (round BOT-40): which site holds the bot state, on which thread, and how often a server
/// player update found it held (that bot then gets no input for the frame).
/// When a server player update last ran (`seat_clock_s`, f32 bits; 0 = never).
static SERVER_PLAYER_UPDATE_S: AtomicU32 = AtomicU32::new(0);

/// Seconds since the first call (the clock of `SERVER_PLAYER_UPDATE_S`).
fn update_clock_s() -> f32 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f32()
        .max(1e-3)
}

pub(crate) mod lock_diag {
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

    #[cfg(windows)]
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    pub fn tid() -> u32 {
        #[cfg(windows)]
        {
            unsafe { GetCurrentThreadId() }
        }
        #[cfg(not(windows))]
        {
            0
        }
    }

    static HOLDER: AtomicU64 = AtomicU64::new(0);
    static MISSES: [AtomicU32; 64] = [const { AtomicU32::new(0) }; 64];
    static MISS_SITE: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];
    static MISS_SAME_THREAD: AtomicU32 = AtomicU32::new(0);
    static STEP_MAX_US: AtomicU32 = AtomicU32::new(0);
    static STEP_THREAD: AtomicU32 = AtomicU32::new(0);
    /// Round BOT-PERF-0: the window's steps, their summed time and the steps longer than a 30 Hz frame.
    static STEPS: AtomicU32 = AtomicU32::new(0);
    static STEP_SUM_US: AtomicU64 = AtomicU64::new(0);
    static STEPS_OVER_FRAME: AtomicU32 = AtomicU32::new(0);
    /// A 30 Hz server frame, microseconds.
    const FRAME_US: u32 = 33_333;
    /// Round BOT-PERF-0b: the bridge's failed-plan memo, as last read (cumulative per level: hits answered from
    /// memory, misses searched), and as last logged.
    static MEMO_HITS: AtomicU64 = AtomicU64::new(0);
    static MEMO_MISSES: AtomicU64 = AtomicU64::new(0);
    static MEMO_HITS_LOGGED: AtomicU64 = AtomicU64::new(0);
    static MEMO_MISSES_LOGGED: AtomicU64 = AtomicU64::new(0);

    /// Round BOT-PERF-1: the misses by cause (causeway `MISS_CAUSES`), the remembered failures kept over a world change
    /// and the plans the per-frame search budget deferred (cumulative per level as last read, as last logged, carried
    /// over a level change).
    const EXTRA: usize = 10;
    static EXTRA_NOW: [AtomicU64; EXTRA] = [const { AtomicU64::new(0) }; EXTRA];
    static EXTRA_LOGGED: [AtomicU64; EXTRA] = [const { AtomicU64::new(0) }; EXTRA];
    static EXTRA_CARRY: [AtomicU64; EXTRA] = [const { AtomicU64::new(0) }; EXTRA];

    /// The bridge's failed-plan memo counters (read once a second on the server thread with the nav counters).
    pub fn memo(c: &causeway_nemesis::BridgeCounters) {
        MEMO_HITS.store(c.failures_reused, Ordering::Relaxed);
        MEMO_MISSES.store(c.failures_fresh, Ordering::Relaxed);
        for (i, v) in c
            .miss_causes
            .iter()
            .chain([&c.failures_kept, &c.plans_deferred])
            .enumerate()
        {
            if let Some(a) = EXTRA_NOW.get(i) {
                a.store(*v, Ordering::Relaxed);
            }
        }
    }

    /// The previous level's counts not yet logged when a new level's bridge installed (re-review BOT-PERF-0b N2).
    static MEMO_HITS_CARRY: AtomicU64 = AtomicU64::new(0);
    static MEMO_MISSES_CARRY: AtomicU64 = AtomicU64::new(0);

    /// A new level's bridge is installed: its counters start at zero, so the old level's unlogged counts are carried
    /// into the next line and the baselines reset.
    pub fn memo_reset() {
        for (now, logged, carry) in [
            (&MEMO_HITS, &MEMO_HITS_LOGGED, &MEMO_HITS_CARRY),
            (&MEMO_MISSES, &MEMO_MISSES_LOGGED, &MEMO_MISSES_CARRY),
        ] {
            let n = now.swap(0, Ordering::Relaxed);
            let l = logged.swap(0, Ordering::Relaxed);
            carry.fetch_add(n.saturating_sub(l), Ordering::Relaxed);
        }
        for i in 0..EXTRA {
            let n = EXTRA_NOW[i].swap(0, Ordering::Relaxed);
            let l = EXTRA_LOGGED[i].swap(0, Ordering::Relaxed);
            EXTRA_CARRY[i].fetch_add(n.saturating_sub(l), Ordering::Relaxed);
        }
    }

    /// Round BOT-PERF-1: live bots holding a plan and live bots, summed over the window's once-a-second samples.
    static PLANNED: AtomicU64 = AtomicU64::new(0);
    static PLANNED_OF: AtomicU64 = AtomicU64::new(0);

    /// Why a bot with a goal holds no plan: its last plan failure (`none`: it has not failed since its plan was
    /// dropped).
    pub const UNPLANNED_WHY: [&str; 5] = ["none", "unsupported", "off_mesh", "no_path", "work_limit"];
    static UNPLANNED: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

    /// The [`UNPLANNED_WHY`] index of a last plan failure.
    pub fn unplanned_index(last: Option<nemesis_nav::PlanError>) -> usize {
        match last {
            None => 0,
            Some(nemesis_nav::PlanError::Unsupported) => 1,
            Some(nemesis_nav::PlanError::OffMesh) => 2,
            Some(nemesis_nav::PlanError::NoPath) => 3,
            Some(nemesis_nav::PlanError::WorkLimit) => 4,
        }
    }

    /// One sample of live bots holding a plan (`planned`) of `bots`, and the others by [`UNPLANNED_WHY`].
    pub fn planned(planned: u32, bots: u32, why: [u32; 5]) {
        PLANNED.fetch_add(u64::from(planned), Ordering::Relaxed);
        PLANNED_OF.fetch_add(u64::from(bots), Ordering::Relaxed);
        for (u, w) in UNPLANNED.iter().zip(why) {
            u.fetch_add(u64::from(w), Ordering::Relaxed);
        }
    }

    /// The miss causes, kept failures and deferred plans since the last line (round BOT-PERF-1) as JSON members.
    fn extra_json() -> String {
        let d: Vec<u64> = (0..EXTRA)
            .map(|i| delta(&EXTRA_NOW[i], &EXTRA_LOGGED[i], &EXTRA_CARRY[i]))
            .collect();
        let causes: Vec<String> = causeway_nemesis::MISS_CAUSES
            .iter()
            .zip(&d)
            .map(|(n, v)| format!("\"{n}\":{v}"))
            .collect();
        format!(
            ",\"memo_miss_causes\":{{{}}},\"memo_kept\":{},\"plans_deferred\":{},\"bots_planned\":{},\"bot_samples\":{},\
             \"unplanned_why\":{{{}}}",
            causes.join(","),
            d[8],
            d[9],
            PLANNED.swap(0, Ordering::Relaxed),
            PLANNED_OF.swap(0, Ordering::Relaxed),
            UNPLANNED_WHY
                .iter()
                .zip(&UNPLANNED)
                .map(|(n, u)| format!("\"{n}\":{}", u.swap(0, Ordering::Relaxed)))
                .collect::<Vec<_>>()
                .join(",")
        )
    }

    /// Since the last line, with any carried counts of the previous level.
    fn delta(now: &AtomicU64, logged: &AtomicU64, carry: &AtomicU64) -> u64 {
        let n = now.load(Ordering::Relaxed);
        let l = logged.swap(n, Ordering::Relaxed);
        n.saturating_sub(l) + carry.swap(0, Ordering::Relaxed)
    }

    /// Notes that `site` now holds the bot state on this thread.
    pub fn held(site: u32) {
        HOLDER.store((u64::from(site) << 32) | u64::from(tid()), Ordering::Relaxed);
    }

    /// Notes a player update that found the bot state held.
    pub fn missed(pid: u32) {
        if let Some(m) = MISSES.get(pid as usize) {
            m.fetch_add(1, Ordering::Relaxed);
        }
        let h = HOLDER.load(Ordering::Relaxed);
        let site = (h >> 32) as usize;
        if let Some(m) = MISS_SITE.get(site.min(7)) {
            m.fetch_add(1, Ordering::Relaxed);
        }
        if (h & 0xFFFF_FFFF) as u32 == tid() {
            MISS_SAME_THREAD.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Notes one Nemesis step's time.
    pub fn stepped(us: u32) {
        STEP_MAX_US.fetch_max(us, Ordering::Relaxed);
        STEP_THREAD.store(tid(), Ordering::Relaxed);
        STEPS.fetch_add(1, Ordering::Relaxed);
        STEP_SUM_US.fetch_add(u64::from(us), Ordering::Relaxed);
        if us > FRAME_US {
            STEPS_OVER_FRAME.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// A bot's misses since the last call.
    pub fn take_misses(pid: u32) -> u32 {
        MISSES.get(pid as usize).map_or(0, |m| m.swap(0, Ordering::Relaxed))
    }

    /// The log line's text: misses by holding site, misses on the holder's own thread, the longest step and its
    /// thread, (round BOT-PERF-0) the window's step count, mean step and steps longer than a 30 Hz frame, and (round
    /// BOT-PERF-0b) the failed-plan memo's hits and misses since the last line; resets the counters.
    pub fn take_line() -> String {
        let sites: Vec<String> = MISS_SITE
            .iter()
            .map(|m| m.swap(0, Ordering::Relaxed).to_string())
            .collect();
        let steps = STEPS.swap(0, Ordering::Relaxed);
        let sum_us = STEP_SUM_US.swap(0, Ordering::Relaxed);
        format!(
            "\"miss_by_site\":[{}],\"miss_same_thread\":{},\"step_max_ms\":{:.1},\"step_tid\":{},\"tid\":{},\
             \"steps\":{steps},\"step_mean_ms\":{:.2},\"steps_over_frame\":{},\"memo_hits\":{},\"memo_misses\":{}",
            sites.join(","),
            MISS_SAME_THREAD.swap(0, Ordering::Relaxed),
            f64::from(STEP_MAX_US.swap(0, Ordering::Relaxed)) / 1000.0,
            STEP_THREAD.load(Ordering::Relaxed),
            tid(),
            sum_us as f64 / 1000.0 / f64::from(steps.max(1)),
            STEPS_OVER_FRAME.swap(0, Ordering::Relaxed),
            delta(&MEMO_HITS, &MEMO_HITS_LOGGED, &MEMO_HITS_CARRY),
            delta(&MEMO_MISSES, &MEMO_MISSES_LOGGED, &MEMO_MISSES_CARRY),
        ) + &extra_json()
    }
}

/// Steps the global `OpforNemesisAdapter` with a live `FrostbiteWorldSnapshot`.
pub fn step_global(snap: &FrostbiteWorldSnapshot) -> Vec<BotControlOutput> {
    if let Ok(mut guard) = GLOBAL_ADAPTER.lock()
        && let Some(adapter) = guard.as_mut()
    {
        lock_diag::held(3);
        return adapter.ingest_world_snapshot(snap).to_vec();
    }
    Vec::new()
}

// ---------------------------------------------------------------------------
// 5b. Bot names: the player's OnlineIdentity (what the scoreboard prints)
// ---------------------------------------------------------------------------

/// Bytes of `OnlineIdentity`'s name field: 0x80 characters and the NUL (`0x0053_1F00` copies
/// `8 + 0x80 + 1` bytes; `0x0084_1930` fills it with `strncpy(.., 0x80)`).
pub(crate) const ONLINE_ID_NAME_LEN: usize = 0x81;

/// BFBC2's `OnlineIdentity` as `0x0053_1F00` copies it into `player + 0x18`: a 64-bit online id
/// (two dwords) and a NUL-terminated name.
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OnlineIdentity {
    pub id_lo: u32,
    pub id_hi: u32,
    pub name: [u8; ONLINE_ID_NAME_LEN],
}

impl OnlineIdentity {
    /// The name up to its NUL.
    #[must_use]
    pub fn name_str(&self) -> &str {
        let end = self.name.iter().position(|&b| b == 0).unwrap_or(ONLINE_ID_NAME_LEN);
        std::str::from_utf8(&self.name[..end]).unwrap_or("")
    }
}

/// The name a virtual bot plays under: its roster name, kept to what the engine's 8-bit `char`
/// name fields can show (printable ASCII, at most 0x80 bytes, trimmed), else `Nemesis_NN`.
#[must_use]
pub(crate) fn bot_display_name(roster_name: Option<&str>, index: u32) -> String {
    let cleaned: String = roster_name
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .take(ONLINE_ID_NAME_LEN - 1)
        .collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        format!("Nemesis_{:02}", index + 1)
    } else {
        cleaned.to_string()
    }
}

/// The identity a virtual bot gets: online id 0 (no online account; the id test `0x0053_0960`
/// reads it as unset, so no online lookup is made for it) and `name` NUL-terminated.
#[must_use]
pub(crate) fn bot_online_identity(name: &str) -> OnlineIdentity {
    let mut ident = OnlineIdentity {
        id_lo: 0,
        id_hi: 0,
        name: [0; ONLINE_ID_NAME_LEN],
    };
    let bytes = name.as_bytes();
    let n = bytes.len().min(ONLINE_ID_NAME_LEN - 1);
    ident.name[..n].copy_from_slice(&bytes[..n]);
    ident
}

/// One step of making a virtual bot after `create_player` (BOT-NAMES, FIX-T5-BOTS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BotCreateStep {
    /// The `OnlineIdentity` (`0x0053_1F00`): the name the scoreboard rows print.
    OnlineId,
    /// A fresh `EntryInput` (`0x0062_3390` via `0x0053_1C20`).
    EntryInput,
    /// The engine's team join (`0x0056_D980`: cap check, DICE's team setter `0x0054_85D0`, auto squad). Until
    /// round BOT-JOIN-1 this was `0x0053_2F60`, which is not a `ServerPlayer` team setter (it belongs to another
    /// object type and faulted at `0x006D_5687` after storing the team).
    Team,
}

/// The order of [`BotCreateStep`]s, each in its own SEH guard. The identity goes first: DICE's
/// join (`0x0065_3930`) sets it before the scoring join (`0x0086_5D70`), whose rows carry the
/// name from then on, and LIVE-TRAIN-5 showed the team call faulting after it stored the team
/// (`0x0053_2F60` reads its argument as a pointer, `[team + 0x30]`): the identity that came after
/// it in the same guard was never set (431 of 431 bots blank at creation).
pub(crate) const BOT_CREATE_STEPS: [BotCreateStep; 3] =
    [BotCreateStep::OnlineId, BotCreateStep::EntryInput, BotCreateStep::Team];

/// Runs every step of [`BOT_CREATE_STEPS`] in order through `run` (true when the step finished,
/// false when its guard caught a fault); a fault ends only its own step. Returns the steps that
/// faulted.
pub(crate) fn run_bot_create_steps(mut run: impl FnMut(BotCreateStep) -> bool) -> Vec<BotCreateStep> {
    BOT_CREATE_STEPS.iter().copied().filter(|&s| !run(s)).collect()
}

// ---------------------------------------------------------------------------
// 6. Live AIS-rest2 x86 Detour Hooks (BFBC2 build 795745)
// ---------------------------------------------------------------------------

#[cfg(target_arch = "x86")]
mod ais_hooks {
    use super::*;
    use crate::bot_squads::SpawnSkip;

    static mut TRAMP_SLOT7: usize = 0;
    static mut TRAMP_SLOT2: usize = 0;
    static mut TRAMP_SLOT3: usize = 0;
    static mut TRAMP_SLOT4: usize = 0;
    static mut TRAMP_SLOT15: usize = 0;
    static mut TRAMP_POSE: usize = 0;
    static mut TRAMP_TICKETS: usize = 0;
    static mut TRAMP_RUSH_LIVES: usize = 0;
    static mut TRAMP_RUSH_EVENT: usize = 0;
    static mut TRAMP_BFIRE_S5: usize = 0;
    static mut TRAMP_BFIRE_S10: usize = 0;
    static mut TRAMP_BFIRE_S13: usize = 0;
    static mut TRAMP_SERVER_PLAYER_UPDATE: usize = 0;
    static mut TRAMP_SERVER_LEVEL_LOAD: usize = 0;
    static mut TRAMP_SERVER_LEVEL_DTOR: usize = 0;

    #[repr(C)]
    struct EastlStringView {
        begin: *const u8,
        end: *const u8,
        cap: *const u8,
    }

    /// Returns `(server_game_mode_holder_ptr, server_player_manager_ptr)` from
    /// `ServerGameContext::instance()` (`0x0054_7BF0`):
    /// - `ServerPlayerManager*` = `*(ctx + 0x2C)`
    /// - `holder` = `*(*(ctx + 0x30) + 0x78)` where `*(holder + 0x04) = TeamKitTable*` (`0x0066_E7B8`)
    ///   and `*(holder + 0x08) = ServerSpawnManager*` (`0x0055_59E9`).
    pub(super) fn server_context_ptrs() -> (usize, usize) {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let mut holder = 0usize;
        let mut player_mgr = 0usize;
        let _ = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if crate::ptr::is_user_ptr(ctx) {
                    player_mgr = unsafe { *((ctx + 0x2C) as *const usize) };
                    let a = unsafe { *((ctx + 0x30) as *const usize) };
                    if crate::ptr::is_user_ptr(a) {
                        holder = unsafe { *((a + 0x78) as *const usize) };
                    }
                }
                1
            },
            None,
        );
        let ok_h = if crate::ptr::is_user_ptr(holder) { holder } else { 0 };
        let ok_p = if crate::ptr::is_user_ptr(player_mgr) {
            player_mgr
        } else {
            0
        };
        (ok_h, ok_p)
    }

    fn server_player_manager() -> usize {
        server_context_ptrs().1
    }

    /// The number of kits the team's live `TeamData` lists: `*(*(table + 4 * team) + 0x88) + 0x2C` (the `Kits` array
    /// is at `+ 0x30`; read the same way by 0x6DBFE0 and 0x6DC280). `None` when the table, the team's entry or its
    /// `TeamData` is unreadable.
    fn team_kit_count(tbl: usize, team_id: u16) -> Option<u32> {
        let entry = guarded_u32(tbl.wrapping_add(4 * usize::from(team_id)))? as usize;
        if !crate::ptr::is_user_ptr(entry) {
            return None;
        }
        let team_data = guarded_u32(entry.wrapping_add(TEAM_ENTITY_DATA_TEAM_OFFSET))? as usize;
        if !crate::ptr::is_user_ptr(team_data) {
            return None;
        }
        guarded_u32(team_data.wrapping_add(TEAM_DATA_KIT_COUNT_OFFSET))
    }

    /// Looks up a team kit (`0=Assault, 1=Engineer, 2=Medic, 3=Recon`) from the server-side
    /// `TeamKitTable` (`*(holder + 0x04)` via `0x006C_9350` -> `0x006D_C280(team, kit_idx)`,
    /// verified in `0x0066_E7B0..0x0066_E7C4`) and assigns it to `player + 0xD24` with `AddRef`.
    /// The index stays inside the team's live kit list ([`crate::bot_squads::team_kit_index`]).
    fn ensure_virtual_bot_kit(holder: usize, player: usize, team_id: u16, kit_idx: u32) -> Result<usize, SpawnSkip> {
        let existing = guarded_u32(player.wrapping_add(SERVER_PLAYER_KIT_OFFSET)).unwrap_or(0) as usize;
        if crate::ptr::is_user_ptr(existing) {
            return Ok(existing);
        }
        type GetKitTableFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        type GetTeamKitFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32, u32) -> u32;
        type KitLookupFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32) -> usize;
        type AddRefFn = unsafe extern "fastcall" fn(usize, *mut c_void);

        let get_tbl: GetKitTableFn = unsafe { std::mem::transmute(GET_TEAM_KIT_TABLE) };
        let get_kit_id: GetTeamKitFn = unsafe { std::mem::transmute(GET_TEAM_KIT) };
        let kit_lookup: KitLookupFn = unsafe { std::mem::transmute(KIT_LOOKUP_FN) };

        let mut tbl = 0usize;
        let _ = crate::host::seh::call(
            || {
                tbl = unsafe { get_tbl(holder, std::ptr::null_mut()) };
                1
            },
            None,
        );
        if !crate::ptr::is_user_ptr(tbl) {
            return Err(SpawnSkip::NoTeamKitTable);
        }
        let live = team_kit_count(tbl, team_id);
        if live.is_none() {
            return Err(SpawnSkip::NoTeamKitTable);
        }
        // BOT-10: never a kit index past the era's kit set (BF1943 Vanilla has 3 a side), nor past the team's list.
        let Some(kit) = crate::bot_squads::team_kit_index(kit_idx, active_kit_count(), live) else {
            return Err(SpawnSkip::NoTeamKits);
        };

        let mut kit_ptr = 0usize;
        let _ = crate::host::seh::call(
            || {
                // `0x006D_C280` returns the kit asset ID; `0x005D_EB30` on `*[0x0156_D500]` resolves it to `SoldierKit*`.
                let kit_id = unsafe { get_kit_id(tbl, std::ptr::null_mut(), u32::from(team_id), kit) };
                let kit_reg = unsafe { *(KIT_REGISTRY_GLOBAL as *const usize) };
                if !crate::ptr::is_user_ptr(kit_reg) {
                    return 1;
                }
                let kit = unsafe { kit_lookup(kit_reg, std::ptr::null_mut(), kit_id) };
                if crate::ptr::is_user_ptr(kit) {
                    let vt = unsafe { *(kit as *const usize) };
                    if (0x0040_0000..=0x01D2_0000).contains(&vt) {
                        let add_ref_addr = unsafe { *(vt as *const usize) };
                        if (0x0040_0000..=0x01D2_0000).contains(&add_ref_addr) {
                            let add_ref: AddRefFn = unsafe { std::mem::transmute(add_ref_addr) };
                            unsafe { add_ref(kit, std::ptr::null_mut()) };
                        }
                    }
                    unsafe { *((player + SERVER_PLAYER_KIT_OFFSET) as *mut usize) = kit };
                    kit_ptr = kit;
                }
                1
            },
            None,
        );
        if kit_ptr == 0 {
            Err(SpawnSkip::KitLookupFailed)
        } else {
            Ok(kit_ptr)
        }
    }

    /// The last skip reason logged per virtual bot (BOTSPAWN-ERAS): each bot's first reason and each change.
    static SPAWN_SKIP_LOGGED: Mutex<BTreeMap<usize, SpawnSkip>> = Mutex::new(BTreeMap::new());

    fn log_spawn_skip(player: usize, team_id: u16, skip: SpawnSkip, detail: &str) {
        let Ok(mut g) = SPAWN_SKIP_LOGGED.try_lock() else {
            return;
        };
        let prev = g.insert(player, skip);
        if crate::bot_squads::should_log_skip(prev, skip) {
            crate::host::log_line(&format!(
                "opfor_nemesis: spawn skipped player={player:#010X} team={team_id}: {skip:?}{detail}"
            ));
        }
    }

    /// Spawns a dead virtual `ServerPlayer` onto the active stock MP map via Frostbite's exact
    /// verified `ServerSpawnManager` chain (`0x0055_59D5..0x0055_5A10`):
    /// `0x006F_FE90(spawn_mgr, team_id)` -> `0x0061_0F00(spawn_ent)` -> `0x0072_D910(spawn_mgr, player, spawn_id)`.
    fn try_spawn_virtual_bot(player: usize, team_id: u16, slot_hint: u32) -> bool {
        match spawn_virtual_bot_once(player, team_id, slot_hint) {
            Ok(()) => {
                if let Ok(mut g) = SPAWN_SKIP_LOGGED.try_lock() {
                    g.remove(&player);
                }
                true
            }
            Err((SpawnSkip::SpawnFaulted, detail)) => {
                // every time (not once per change): each one is a half-built soldier left in the level
                crate::host::log_line(&format!(
                    "opfor_nemesis: spawn skipped player={player:#010X} team={team_id}: SpawnFaulted{detail}"
                ));
                if let Ok(mut g) = SPAWN_SKIP_LOGGED.try_lock() {
                    g.insert(player, SpawnSkip::SpawnFaulted);
                }
                false
            }
            Err((skip, detail)) => {
                log_spawn_skip(player, team_id, skip, &detail);
                false
            }
        }
    }

    /// The SEH filter for the spawn call: keep the exception code and the faulting address, handle every one.
    unsafe extern "C" fn spawn_fault_filter(ctx: *mut c_void, code: u32, addr: usize) -> u32 {
        if !ctx.is_null() {
            unsafe { *ctx.cast::<(u32, usize)>() = (code, addr) };
        }
        1
    }

    /// The spawn gate for one spawn attempt (rounds EXIT-CRASH-FIX, EXIT-CRASH-FIX-2): `true` to spawn now. Keyed by
    /// the level generation (`level_generation`), with the human's team as read on that level. Logs the level's
    /// first wait, a reminder every 30 s while it waits, and the opening.
    /// STALE-PTR-2 (review REVIEW-SP3): nothing spawns while the level is held, and the gate is not asked then (its
    /// timeout must not count through a teardown or a load; the hold's own tick asks it once the level has loaded).
    fn spawn_gate_allows() -> bool {
        !level_held() && spawn_gate_decide()
    }

    /// The gate's decision for `spawn_gate_allows` and the level hold's tick, logged: `true` when open.
    fn spawn_gate_decide() -> bool {
        use crate::bot_squads::{GateDecision, GateOpen};
        let level = level_generation();
        let (holder, _) = server_context_ptrs();
        let human = human_on_level(level, holder);
        let now = update_clock_s();
        let Ok(mut g) = SPAWN_GATE.try_lock() else {
            return false;
        };
        let human_text = || {
            human.map_or_else(
                || "unseen".to_string(),
                |h| {
                    if h.team != 0 && !h.fresh {
                        format!("{} carried over, no fresh join yet", h.team)
                    } else {
                        h.team.to_string()
                    }
                },
            )
        };
        match g.decide(level, holder, now, human) {
            GateDecision::Wait { first, remind } => {
                if first {
                    crate::host::log_line(&format!(
                        "opfor_nemesis: bot spawn waits for the human's team join (level #{level}, human team {}, at most {:.0} s if no human is seen)",
                        human_text(),
                        crate::bot_squads::SPAWN_GATE_TIMEOUT_S
                    ));
                } else if remind {
                    crate::host::log_line(&format!(
                        "opfor_nemesis: bot spawn still waits for the human's team join (level #{level}, human team {}, {}, waited {:.0} s)",
                        human_text(),
                        if g.human_seen() {
                            "human seen: no timeout"
                        } else {
                            "no human seen yet"
                        },
                        g.waited_s(now)
                    ));
                }
                if g.stuck_warning_due(now) {
                    crate::host::log_line(&format!(
                        "opfor_nemesis: WARNING: the bot spawn gate is still closed {:.0} s into level #{level} with the human seen (human team {}): no join edge, and the generation not shown live (holder change + new soldier); bots wait",
                        g.waited_s(now),
                        human_text()
                    ));
                }
                false
            }
            GateDecision::Go { opened } => {
                match opened {
                    Some(GateOpen::HumanJoined(team)) => crate::host::log_line(&format!(
                        "opfor_nemesis: bot spawn gate open: the human joined team {team} (level #{level}, waited {:.1} s)",
                        g.waited_s(now)
                    )),
                    Some(GateOpen::HumanAlive(team)) => crate::host::log_line(&format!(
                        "opfor_nemesis: bot spawn gate open: the human has been alive on team {team} for {:.0} s with no join edge seen (level #{level}, waited {:.1} s)",
                        crate::bot_squads::SPAWN_GATE_ALIVE_S,
                        g.waited_s(now)
                    )),
                    Some(GateOpen::Timeout) => crate::host::log_line(&format!(
                        "opfor_nemesis: bot spawn gate open: timeout, no human ServerPlayer seen after {:.1} s (level #{level}, spawning anyway)",
                        g.waited_s(now)
                    )),
                    None => {}
                }
                true
            }
            GateDecision::Halted => false,
        }
    }

    /// A faulted spawn: stop the level's bot spawns (logged once per level).
    fn halt_spawns_after_fault(fault_addr: usize) {
        let level = level_generation();
        if let Ok(mut g) = SPAWN_GATE.lock()
            && g.on_fault(level, fault_addr)
        {
            let at = g.halted_at().unwrap_or(fault_addr);
            crate::host::log_line(&format!(
                "opfor_nemesis: bot spawns stopped on this level: a spawn faulted at {at:#010X}, a half-built soldier is in the level"
            ));
        }
    }

    fn spawn_virtual_bot_once(player: usize, team_id: u16, slot_hint: u32) -> Result<(), (SpawnSkip, String)> {
        let (holder, _) = server_context_ptrs();
        if holder == 0 {
            return Err((SpawnSkip::NoHolder, String::new()));
        }
        if !crate::bot_squads::is_playing_team(team_id) {
            return Err((SpawnSkip::NotPlayingTeam, String::new()));
        }
        let spawn_mgr = guarded_u32(holder.wrapping_add(0x08)).unwrap_or(0) as usize;
        if !crate::ptr::is_user_ptr(spawn_mgr) {
            return Err((
                SpawnSkip::NoSpawnManager,
                format!(" (holder {holder:#010X} +0x08 = {spawn_mgr:#010X})"),
            ));
        }
        let kit_ptr = ensure_virtual_bot_kit(holder, player, team_id, slot_hint)
            .map_err(|s| (s, format!(" (holder {holder:#010X})")))?;
        // BOT-42: the kit's own default primary, as the deploy screen's choice does for a human (`crate::loadout`).
        let primary = set_bot_primary(player, kit_ptr);

        type GetTeamSpawnsFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32) -> usize;
        type GetSpawnIdFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> u32;
        type SpawnPlayerFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize, u32) -> u8;
        let get_spawns: GetTeamSpawnsFn = unsafe { std::mem::transmute(SPAWN_MGR_GET_TEAM_SPAWNS) };
        let get_id: GetSpawnIdFn = unsafe { std::mem::transmute(SPAWN_ENTITY_GET_ID) };
        let spawn_player: SpawnPlayerFn = unsafe { std::mem::transmute(SPAWN_MGR_SPAWN_PLAYER) };

        let mut ok_spawn = 0u8;
        let mut chosen_id = 0u32;
        let mut list_count = 0usize;
        let mut tried = 0usize;
        // The first refused entity's facts: its pointer, team (+0x2C) and flags byte (+0x26; 0x72D910 needs bit 3).
        let mut refused: Option<(usize, Option<u32>, Option<u8>)> = None;
        // EXIT-CRASH-FIX: the fault's (code, address) from the filter; whether the body was inside 0x72D910 (a fault
        // there leaks a half-built soldier) is IN_SPAWN_CALL, a static atomic (EXIT-CRASH-FIX-2: a plain local's
        // stores around an extern call could be merged away).
        let mut fault: (u32, usize) = (0, 0);
        // review EXIT-CRASH-FIX-2b N1: relative to the depth before the body, so a nested spawn keeps an outer mark
        let depth_before = IN_SPAWN_CALL.depth();

        let seh_res = crate::host::seh::call(
            || {
                let vec_ptr = unsafe { get_spawns(spawn_mgr, std::ptr::null_mut(), u32::from(team_id)) };
                if !crate::ptr::is_user_ptr(vec_ptr) {
                    return 1;
                }
                let begin = unsafe { *(vec_ptr as *const usize) };
                let end = unsafe { *((vec_ptr + 4) as *const usize) };
                if !crate::ptr::is_user_ptr(begin) || end <= begin || (end - begin) > 4096 {
                    return 1;
                }
                list_count = (end - begin) / 4;
                // Try spawn entities starting from `slot_hint % list_count` until one succeeds.
                for step in 0..list_count.min(8) {
                    let idx = (slot_hint as usize + step) % list_count;
                    let ent_slot = unsafe { *((begin + idx * 4) as *const usize) };
                    if !crate::ptr::is_user_ptr(ent_slot) {
                        continue;
                    }
                    tried += 1;
                    let id = unsafe { get_id(ent_slot, std::ptr::null_mut()) };
                    IN_SPAWN_CALL.enter();
                    let res = unsafe { spawn_player(spawn_mgr, std::ptr::null_mut(), player, id) };
                    IN_SPAWN_CALL.leave();
                    if res != 0 {
                        chosen_id = id;
                        ok_spawn = res;
                        break;
                    }
                    if refused.is_none() {
                        refused = Some((
                            ent_slot,
                            guarded_u32(ent_slot.wrapping_add(0x2C)),
                            guarded_u8(ent_slot.wrapping_add(0x26)),
                        ));
                    }
                }
                1
            },
            Some((spawn_fault_filter, (&raw mut fault).cast())),
        );

        let faulted_in_spawn_call = IN_SPAWN_CALL.ended_inside(depth_before);
        if seh_res.is_err() && faulted_in_spawn_call {
            // written by the filter through the pointer handed to the host: read it back as memory
            let (code, addr) = unsafe { std::ptr::read_volatile(&raw const fault) };
            halt_spawns_after_fault(addr);
            return Err((
                SpawnSkip::SpawnFaulted,
                format!(
                    " (fault at {addr:#010X} code {code:#010X}; spawn_mgr {spawn_mgr:#010X}, {tried} of {list_count} tried)"
                ),
            ));
        }
        if ok_spawn != 0 {
            crate::host::log_line(&format!(
                "opfor_nemesis: SPAWNED virtual bot player={player:#010X} team={team_id} spawn_id={chosen_id:#X} kit={kit_ptr:#010X} slot={slot_hint} (from {list_count} team spawns) primary={primary} t={:.1}",
                update_clock_s()
            ));
            return Ok(());
        }
        if tried == 0 {
            return Err((
                SpawnSkip::NoTeamSpawns,
                format!(" (spawn_mgr {spawn_mgr:#010X}, {list_count} listed, seh {seh_res:?})"),
            ));
        }
        let detail = refused.map_or_else(String::new, |(e, t, f)| {
            format!(" (spawn_mgr {spawn_mgr:#010X}, {tried} of {list_count} tried; first entity {e:#010X} team {t:?} flags {f:?})")
        });
        Err((SpawnSkip::SpawnRefused, detail))
    }

    /// Calls `Player::getSoldier()` (vtable slot 12 = `+0x30`, verified in `0x0058_6EB3` / `0x0057_89B5`).
    /// Nothing while the level is held (review REVIEW-SP5 SF4): the soldier may be a member of a level being freed.
    fn call_player_soldier(player: usize) -> usize {
        if level_held() {
            return 0;
        }
        let Some(vt) = guarded_u32(player).map(|v| v as usize) else {
            return 0;
        };
        if !(0x0040_0000..=0x01D2_0000).contains(&vt) {
            return 0;
        }
        let Some(fn_addr) = guarded_u32(vt.wrapping_add(0x30)).map(|v| v as usize) else {
            return 0;
        };
        if !(0x0040_0000..=0x01D2_0000).contains(&fn_addr) {
            return 0;
        }
        type GetSoldierFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        let f: GetSoldierFn = unsafe { std::mem::transmute(fn_addr) };
        let mut out = 0usize;
        let _ = crate::host::seh::call(
            || {
                out = unsafe { f(player, std::ptr::null_mut()) };
                1
            },
            None,
        );
        if crate::ptr::is_user_ptr(out) { out } else { 0 }
    }

    /// Each virtual bot's player and the name it plays under (BOT-NAMES).
    static BOT_NAMES: Mutex<BTreeMap<usize, String>> = Mutex::new(BTreeMap::new());

    /// BOT-NAMES: re-reads every virtual bot's `OnlineIdentity` name, puts back any that is not
    /// its name (`0x0053_1F00`), and logs the count.
    fn check_bot_names() {
        let Ok(names) = BOT_NAMES.try_lock() else {
            return;
        };
        type SetOnlineIdFn = unsafe extern "fastcall" fn(usize, *mut c_void, *const OnlineIdentity);
        let set_online_id: SetOnlineIdFn = unsafe { std::mem::transmute(SERVER_PLAYER_SET_ONLINE_ID) };
        let (mut ok, mut repaired) = (0usize, 0usize);
        for (&player, name) in names.iter() {
            if read_online_id_name(player) == *name {
                ok += 1;
                continue;
            }
            let identity = bot_online_identity(name);
            let _ = crate::host::seh::call(
                || {
                    unsafe { set_online_id(player, std::ptr::null_mut(), &identity) };
                    1
                },
                None,
            );
            if read_online_id_name(player) == *name {
                repaired += 1;
            }
        }
        crate::host::log_line(&format!(
            "opfor_nemesis: bot names check: named={ok}/{} repaired={repaired}",
            names.len()
        ));
    }

    /// Reads back the name of `player + 0x18`'s `OnlineIdentity` (the name the scoreboard rows
    /// print), for the log's evidence.
    fn read_online_id_name(player: usize) -> String {
        let mut buf = [0u8; ONLINE_ID_NAME_LEN];
        let src = player.wrapping_add(SERVER_PLAYER_ONLINE_ID_OFFSET + 8);
        let ok = crate::host::seh::call(
            || {
                unsafe {
                    std::ptr::copy_nonoverlapping(src as *const u8, buf.as_mut_ptr(), ONLINE_ID_NAME_LEN);
                }
                1
            },
            None,
        );
        if ok.is_err() {
            return String::new();
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(ONLINE_ID_NAME_LEN);
        String::from_utf8_lossy(&buf[..end]).into_owned()
    }

    // ---- Bot joins and leaves (round BOT-JOIN-1) ----------------------------------------------------------------
    //
    // The bots join the server one by one after the human is placed, through the engine's own team join (0x56D980,
    // the human's auto-team path: cap check, DICE's team setter 0x5485D0, auto squad), and leave it the way DICE's
    // own AI players do (0x72B520: 0x572CB0 release, then the manager's delete 0x55BC60; plus the scoring leave
    // 0x865F60 the human's disconnect does, as every bot had the scoring join). `crate::team_balance` decides.

    /// The match's bot roster: loaded at the first join of the process, with spares for replacements.
    struct MatchRoster {
        entries: Vec<crate::bot_roster::BotRosterEntry>,
        match_id: u64,
        /// The next entry to try (round robin over the entries not in play).
        next: usize,
        /// Bots joined so far (the fallback name's index).
        joined: u32,
    }

    static MATCH_ROSTER: Mutex<Option<MatchRoster>> = Mutex::new(None);
    /// The balance (one level at a time).
    static TEAM_BALANCE: Mutex<Option<crate::team_balance::TeamBalance>> = Mutex::new(None);
    /// When the balance last ran (`update_clock_s` bits).
    static BALANCE_LAST_S: AtomicU32 = AtomicU32::new(0);
    /// The balance runs at most this often (seconds): two players' worth of reads per update would be wasted.
    const BALANCE_EVERY_S: f32 = 0.25;
    /// The level the balance last saw and when it first saw it (for the no-human fallback start).
    static BALANCE_LEVEL_SEEN: Mutex<(usize, f32)> = Mutex::new((0, 0.0));
    /// The level generation and the level-load count the balance last saw, and its own level count (round BOT-JOIN-1).
    static BALANCE_GEN_SEEN: AtomicU32 = AtomicU32::new(u32::MAX);
    static BALANCE_LOADS_SEEN: AtomicU32 = AtomicU32::new(0);
    static BALANCE_EPOCH: AtomicUsize = AtomicUsize::new(0);
    /// Players whose scoring join ran (their leave runs the scoring leave).
    static SCORING_JOINED: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());
    /// Bots whose leave faulted in the engine (review S1): they stay in the bot sets (never taken for a human), keep
    /// their slot in the balance, and are never driven, deployed or made to leave again.
    static QUARANTINED: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());
    /// Each joined bot's player id (the pid-keyed state of a bot the engine freed with its level is purged by it).
    static BOT_PIDS: Mutex<BTreeMap<usize, u32>> = Mutex::new(BTreeMap::new());
    /// A leave faulted inside the engine: no more leaves on this level (the level key).
    static LEAVES_HALTED: AtomicUsize = AtomicUsize::new(0);
    /// Join / leave counts (the `team_balance` lines and the host contract check).
    static BALANCE_JOINS: AtomicU32 = AtomicU32::new(0);
    static BALANCE_LEAVES: AtomicU32 = AtomicU32::new(0);
    /// `[dev] bot_leave_test_s` leaves done.
    static LEAVE_TESTS_DONE: AtomicU32 = AtomicU32::new(0);

    /// `ServerPlayerManager` -> its player list (EASTL vector of `ServerPlayer*`, begin / end).
    const PLAYER_MGR_LIST_BEGIN: usize = 0x58;
    const PLAYER_MGR_LIST_END: usize = 0x5C;
    /// The level's team cap table: an EASTL vector (begin `0x0150_5054`, end `0x0150_5058`) of 8-byte entries
    /// indexed by team (`[0]` neutral): `TeamData.MaxPlayerCount`, `TeamData.MaxPlayersPerSquad`. Filled per level
    /// by 0x5616D0; read by the join 0x56D980 and the switch check 0x56DA60.
    const TEAM_CAP_TABLE_BEGIN: usize = 0x0150_5054;
    const TEAM_CAP_TABLE_END: usize = 0x0150_5058;
    /// The engine's team join (cdecl: player, team, auto squad, cap check; returns `al` = joined). The human's auto
    /// team join (0x573FC0, call at 0x57414C) calls it with (player, team, 1, from request).
    const SERVER_PLAYER_JOIN_TEAM: usize = 0x0056_D980;
    /// The player's release (thiscall on the player): leaves its controllable, releases a living soldier, resets
    /// its lists (0x56D6D0). DICE's AI unspawn (0x72B63D) and the connection paths call it before the delete.
    const SERVER_PLAYER_RELEASE: usize = 0x0057_2CB0;
    /// The scoring leave (thiscall on `*(ServerGameContext + 0x48)`, argument the player; skips AI players), the
    /// human's disconnect's (0x65BF59) counterpart of the scoring join 0x865D70.
    const SERVER_SCORING_LEAVE: usize = 0x0086_5F60;
    /// `ServerPlayerManager`'s delete (thiscall on the manager, argument the player, `ret 4`): unlinks the player
    /// (adjusting the update loop's index at `+0x68`, so it is safe inside 0x578A40's loop for any player but the
    /// one being updated), clears its id slot and info row, and runs its deleting destructor.
    const SERVER_PLAYER_MGR_DELETE: usize = 0x0055_BC60;

    /// The level's team caps (`[0]` neutral); empty when the table is unreadable.
    fn read_team_caps() -> Vec<u32> {
        let (Some(begin), Some(end)) = (guarded_u32(TEAM_CAP_TABLE_BEGIN), guarded_u32(TEAM_CAP_TABLE_END)) else {
            return Vec::new();
        };
        let (begin, end) = (begin as usize, end as usize);
        if !crate::ptr::is_user_ptr(begin) || end < begin || (end - begin) % 8 != 0 {
            return Vec::new();
        }
        let n = ((end - begin) / 8).min(crate::team_balance::MAX_TEAMS + 1);
        (0..n).map(|t| guarded_u32(begin + t * 8).unwrap_or(0)).collect()
    }

    /// The caps when the level's table is not readable: DICE's sizes for the mode and era
    /// (`crate::bot_squads::mode_roster`; Squad Deathmatch: as many teams as the level has kill counters).
    fn fallback_team_caps() -> Vec<u32> {
        let snap = read_live_mode();
        let kill_teams = snap
            .counters
            .iter()
            .filter(|c| c.kind == crate::mode_state::CounterKind::Kills)
            .map(|c| c.team)
            .collect::<BTreeSet<_>>()
            .len();
        let r = crate::bot_squads::mode_roster(snap.kind(), &current_era_namespace(), kill_teams);
        std::iter::once(0)
            .chain(std::iter::repeat_n(r.per_team, usize::from(r.teams)))
            .collect()
    }

    /// Every `ServerPlayer` in the manager's list, in its order (the newest join last).
    fn manager_players(mgr: usize) -> Vec<usize> {
        let (Some(begin), Some(end)) = (
            guarded_u32(mgr.wrapping_add(PLAYER_MGR_LIST_BEGIN)),
            guarded_u32(mgr.wrapping_add(PLAYER_MGR_LIST_END)),
        ) else {
            return Vec::new();
        };
        let (begin, end) = (begin as usize, end as usize);
        if !crate::ptr::is_user_ptr(begin) || end < begin || end - begin > 4 * 128 {
            return Vec::new();
        }
        (begin..end)
            .step_by(4)
            .filter_map(|a| guarded_u32(a).map(|p| p as usize))
            .filter(|&p| crate::ptr::is_user_ptr(p))
            .collect()
    }

    /// The balance's view of the server: every player's team, life, seat and squad, and the nearest living enemy.
    fn balance_members(players: &[usize]) -> Vec<crate::team_balance::Member> {
        let bots = VIRTUAL_BOT_PLAYERS.try_lock().map(|s| s.clone()).unwrap_or_default();
        let quarantined = QUARANTINED.lock().map(|s| s.clone()).unwrap_or_default();
        let snaps: Vec<(usize, PlayerSnapRaw)> = players
            .iter()
            .filter_map(|&p| read_player_snapshot(p).map(|s| (p, s)))
            .collect();
        let human_squads: Vec<(Option<u16>, Option<u8>)> = snaps
            .iter()
            .filter(|(p, s)| !s.is_ai && !bots.contains(p))
            .filter_map(|(p, _)| crate::bot_squads::read_squad_fields(&LiveMemory, *p))
            .map(|f| (f.team, f.squad))
            .collect();
        snaps
            .iter()
            .map(|(p, s)| {
                let enemy_dist = s.pos_fb.and_then(|a| {
                    snaps
                        .iter()
                        .filter(|(_, o)| o.alive && o.team_id != s.team_id && o.team_id != 0)
                        .filter_map(|(_, o)| o.pos_fb)
                        .map(|b| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt())
                        .min_by(f32::total_cmp)
                });
                let bot = bots.contains(p);
                let human_squadmate = bot
                    && crate::bot_squads::read_squad_fields(&LiveMemory, *p).is_some_and(|f| {
                        f.squad.is_some_and(|q| u32::from(q) != crate::bot_squads::NO_SQUAD)
                            && human_squads.contains(&(f.team, f.squad))
                    });
                crate::team_balance::Member {
                    key: *p,
                    team: s.team_id,
                    bot,
                    alive: s.alive,
                    in_vehicle: s.in_vehicle,
                    // not read yet (arming / defusing / capturing): BOT-JOIN-2 with the mode state
                    on_objective: false,
                    human_squadmate,
                    enemy_dist,
                    stuck: bot && quarantined.contains(p),
                }
            })
            .collect()
    }

    /// The balance's level key: its own level count ([`balance_generation`]); the level's spawn holder before the
    /// first generation is seen (the level-load hook missing and no holder fallback bump yet).
    fn balance_level_key(holder: usize) -> usize {
        match BALANCE_EPOCH.load(Ordering::Acquire) {
            0 => holder,
            e => e,
        }
    }

    /// The balance's levels (review EXIT-CRASH-FIX-2 bumps, live BOT-JOIN-1): on each new level generation the bots
    /// the engine freed are forgotten ([`forget_freed_bots`]); the balance starts a new level when the generation
    /// came with a server level load or freed bots (quit to the menu and host again, a round restart that drops the
    /// players), and keeps its level when the bots are all still in play (a round end without a reload: no start
    /// hold, roster or leave-test reset; mid-round finalizes no longer bump since ROUND-END-STATS).
    fn balance_generation(players: &[usize]) {
        let generation = level_generation();
        let prev = BALANCE_GEN_SEEN.swap(generation, Ordering::AcqRel);
        if prev == generation {
            return;
        }
        let loads = LEVEL_LOADS.load(Ordering::Acquire);
        let loads_prev = BALANCE_LOADS_SEEN.swap(loads, Ordering::AcqRel);
        let freed = forget_freed_bots(players);
        let new_level = prev == u32::MAX || loads != loads_prev || freed > 0;
        if new_level {
            BALANCE_EPOCH.fetch_add(1, Ordering::AcqRel);
            VIRTUAL_BOTS_SPAWNED.store(false, Ordering::Release);
            LEAVE_TESTS_DONE.store(0, Ordering::Relaxed);
        }
        crate::host::log_line(&format!(
            r#"{{"ev":"team_balance","kind":"generation","generation":{generation},"level_loads":{loads},"players":{},"bots_freed":{freed},"new_level":{new_level},"level":{}}}"#,
            players.len(),
            BALANCE_EPOCH.load(Ordering::Acquire)
        ));
    }

    /// One balance step, from a server player update (`current` is the player being updated: it never leaves in
    /// this step). Rate-limited to [`BALANCE_EVERY_S`].
    fn team_balance_tick(current: usize) {
        let now = update_clock_s();
        if now - f32::from_bits(BALANCE_LAST_S.load(Ordering::Relaxed)) < BALANCE_EVERY_S {
            return;
        }
        BALANCE_LAST_S.store(now.to_bits(), Ordering::Relaxed);
        let (holder, mgr) = server_context_ptrs();
        if holder == 0 || mgr == 0 {
            return;
        }
        balance_generation(&manager_players(mgr));
        // review REVIEW-SP2 SF2: no join or leave on a level being torn down or not yet live; the start and fill
        // timers do not run meanwhile (the hold lifts on the human's join or the gate, never on these)
        if level_held() {
            return;
        }
        let level = balance_level_key(holder);
        let mut new_level = false;
        let level_seen_at = BALANCE_LEVEL_SEEN.lock().map_or(now, |mut g| {
            if g.0 != level {
                new_level = g.0 != 0;
                *g = (level, now);
            }
            g.1
        });
        // a later level of the session draws its replacements from the roster as saved at the last match's end
        // (review N6); the bots in play stay
        if new_level && let Ok(mut r) = MATCH_ROSTER.lock() {
            *r = None;
        }
        let Ok(mut tb_guard) = TEAM_BALANCE.try_lock() else {
            return;
        };
        let tb = tb_guard.get_or_insert_with(|| {
            let mut cfg = BALANCE_CFG.lock().ok().and_then(|g| *g).unwrap_or_default();
            match_roster_once(cfg.bots);
            // the same match fills the same way; the next match differently
            cfg.seed = MATCH_ROSTER
                .lock()
                .ok()
                .and_then(|g| g.as_ref().map(|r| r.match_id))
                .unwrap_or(0);
            crate::team_balance::TeamBalance::new(cfg)
        });
        let players = manager_players(mgr);
        let members = balance_members(&players);
        let caps = read_team_caps();
        let caps = if caps.len() > 1 { caps } else { fallback_team_caps() };
        // the spawn gate's fallback: no human ServerPlayer seen on this level within its timeout (a teamless human
        // that is seen keeps the fill waiting, as the gate does)
        let force_start =
            human_engine_team().is_none() && now - level_seen_at >= crate::bot_squads::SPAWN_GATE_TIMEOUT_S;
        let was_started = tb.started_at().is_some();
        let snap = crate::team_balance::Snapshot {
            now_s: now,
            level,
            level_since_s: level_seen_at,
            members: &members,
            caps: &caps,
            force_start,
            exclude: current,
        };
        let mut actions = tb.step(&snap);
        // `[dev] bot_leave_test_s`: one bot leaves at that time after the start, then every 60 s, three times
        let test_at = tb.config().leave_test_s;
        let done = LEAVE_TESTS_DONE.load(Ordering::Relaxed);
        if test_at > 0.0
            && actions.is_empty()
            && done < 3
            && let Some(at) = tb.started_at()
            && now - at >= test_at + 60.0 * done as f32
            && let Some(team) = members
                .iter()
                .find(|m| !m.bot && m.team != 0)
                .map(|m| m.team)
                .or(Some(1))
        {
            let teams = u16::try_from(caps.len().saturating_sub(1)).unwrap_or(2).clamp(1, 4);
            // the team with the most players (ties: the one a switch of the human's goes to), so the leave never
            // opens a two-player gap: DICE's Server.AutoBalance moved the dead human to the short side in the first
            // live run, and that move's stats finalize read as a round end
            let target = crate::team_balance::switch_target(team, teams);
            let size = |t: u16| members.iter().filter(|m| m.team == t).count();
            let team = (1..=teams).max_by_key(|&t| (size(t), t == target)).unwrap_or(target);
            if let Some(m) = crate::team_balance::pick_leaver(&members, team, true, current) {
                LEAVE_TESTS_DONE.store(done + 1, Ordering::Relaxed);
                crate::host::log_line(&format!(
                    r#"{{"ev":"team_balance","kind":"leave_test","t":{now:.1},"n":{},"team":{team},"player":"{:#x}","alive":{}}}"#,
                    done + 1,
                    m.key,
                    m.alive
                ));
                actions.push(crate::team_balance::Action::Leave {
                    key: m.key,
                    team,
                    alive: m.alive,
                    why: crate::team_balance::LeaveWhy::OverTarget,
                });
            }
        }
        if !was_started && let Some(at) = tb.started_at() {
            crate::host::log_line(&format!(
                r#"{{"ev":"team_balance","kind":"start","t":{at:.1},"caps":{caps:?},"players":{},"bots":{},"to_join":{},"join":"{:?}","room":"{:?}","window_s":{:.1},"force_start":{force_start}}}"#,
                members.len(),
                members.iter().filter(|m| m.bot).count(),
                tb.fill_left(),
                tb.config().join,
                tb.config().switch_room,
                tb.config().fill_window_s,
            ));
            if !VIRTUAL_BOTS_SPAWNED.swap(true, Ordering::AcqRel) {
                LIVE_FLAGS_FOUND.store(false, Ordering::Relaxed);
                DISCOVERY_MISSES.store(0, Ordering::Relaxed);
                // STALE-PTR-2: held, the retry in the player update finds them once the level is live
                if !level_held() {
                    discover_live_capture_points();
                }
            }
        }
        for action in actions {
            match action {
                // a pause that started earlier in this step skips the step's other joins
                crate::team_balance::Action::Join { .. } if tb.joins_paused(now) => {}
                crate::team_balance::Action::Join { team } => match join_one_bot(mgr, team) {
                    Some(player) => {
                        tb.joined(player, now);
                        BALANCE_JOINS.fetch_add(1, Ordering::Relaxed);
                        log_balance_counts("join", now, team, player, &caps);
                    }
                    None => {
                        if tb.join_failed(now) {
                            crate::host::log_line(&format!(
                                r#"{{"ev":"team_balance","kind":"joins_paused","t":{now:.1},"until":{:.1}}}"#,
                                tb.joins_paused_until().unwrap_or(now)
                            ));
                        }
                    }
                },
                crate::team_balance::Action::Leave { key, team, alive, why } => {
                    if leave_bot(level, mgr, key, current) {
                        tb.left(key);
                        BALANCE_LEAVES.fetch_add(1, Ordering::Relaxed);
                        crate::host::log_line(&format!(
                            r#"{{"ev":"team_balance","kind":"leave","t":{now:.1},"team":{team},"player":"{key:#x}","alive":{alive},"why":"{}"}}"#,
                            why.key()
                        ));
                    }
                }
            }
        }
    }

    /// A `team_balance` line with the counts per team after a join.
    fn log_balance_counts(kind: &str, now: f32, team: u16, player: usize, caps: &[u32]) {
        let (_, mgr) = server_context_ptrs();
        let mut counts = [0u32; crate::team_balance::MAX_TEAMS + 1];
        let members = balance_members(&manager_players(mgr));
        for m in &members {
            if let Some(c) = counts.get_mut(usize::from(m.team)) {
                *c += 1;
            }
        }
        // would DICE's check (counts only) let the human switch now? (headroom: yes after the fill)
        let teams = u16::try_from(caps.len().saturating_sub(1)).unwrap_or(2).clamp(1, 4);
        let switch_ok = members.iter().find(|m| !m.bot && m.team != 0).is_some_and(|h| {
            crate::team_balance::switch_passes(
                &members,
                caps,
                h.team,
                crate::team_balance::switch_target(h.team, teams),
            )
        });
        crate::host::log_line(&format!(
            r#"{{"ev":"team_balance","kind":"{kind}","t":{now:.1},"team":{team},"player":"{player:#x}","counts":{:?},"caps":{caps:?},"switch_ok":{switch_ok},"joins":{},"leaves":{}}}"#,
            &counts[1..],
            BALANCE_JOINS.load(Ordering::Relaxed),
            BALANCE_LEAVES.load(Ordering::Relaxed),
        ));
    }

    /// Loads the match's roster (once) and its persisted map memory.
    fn match_roster_once(want: u32) {
        let Ok(mut g) = MATCH_ROSTER.lock() else {
            return;
        };
        if g.is_some() {
            return;
        }
        let era_ns = current_era_namespace();
        let opfor_root = OPFOR_ROOT_DIR.lock().ok().and_then(|g| g.clone());
        let roster = if let Some(ref root) = opfor_root {
            let path = crate::bot_roster::roster_path_for_era(root, &era_ns);
            let r = crate::bot_roster::BotRoster::load_or_default(&path, &era_ns);
            // Load per-team map TacticalMemory if saved from prior MP matches.
            let map_name = current_map_slug();
            if let Ok(mut adapter_guard) = GLOBAL_ADAPTER.lock()
                && let Some(adapter) = adapter_guard.as_mut()
            {
                for team in [1u16, 2u16] {
                    let mem_path = crate::bot_roster::tactical_memory_path(root, &era_ns, &map_name, team);
                    if let Ok(bytes) = std::fs::read(&mem_path)
                        && adapter.import_tactical_memory(team, &bytes).is_ok()
                    {
                        crate::host::log_line(&format!(
                            "opfor_nemesis: loaded persisted TacticalMemory team={team} ({} bytes)",
                            bytes.len()
                        ));
                    }
                }
            }
            r
        } else {
            crate::bot_roster::BotRoster::default_for_era(&era_ns)
        };
        // spares for the bots that join after one left (a different player joins, as on a real server)
        let entries = roster.select_for_match(want as usize + 8);
        let match_id = roster.match_counter;
        if let Ok(mut rg) = ACTIVE_ROSTER.lock() {
            *rg = Some(roster);
        }
        *g = Some(MatchRoster {
            entries,
            match_id,
            next: 0,
            joined: 0,
        });
    }

    /// The next roster entry not in play (`None`: an empty roster, the bot plays under a fallback name), and the
    /// bot's index for that name.
    fn next_roster_entry() -> (Option<crate::bot_roster::BotRosterEntry>, u32, u64) {
        // in play now, or left during this match (its stats are already kept: a rejoin would count the match twice)
        let mut in_play: BTreeSet<u32> = ACTIVE_MATCH_BOTS
            .lock()
            .map(|g| g.values().map(|b| b.roster_id).collect())
            .unwrap_or_default();
        if let Ok(d) = DEPARTED_MATCH_BOTS.lock() {
            in_play.extend(d.iter().map(|b| b.roster_id));
        }
        let Ok(mut g) = MATCH_ROSTER.lock() else {
            return (None, 0, 0);
        };
        let Some(r) = g.as_mut() else {
            return (None, 0, 0);
        };
        let index = r.joined;
        r.joined += 1;
        let n = r.entries.len();
        for i in 0..n {
            let k = (r.next + i) % n;
            if !in_play.contains(&r.entries[k].id) {
                r.next = (k + 1) % n;
                return (Some(r.entries[k].clone()), index, r.match_id);
            }
        }
        (None, index, r.match_id)
    }

    /// Makes one virtual `ServerPlayer` (`is_ai = false`, the CreateFakeClient model) and joins it to `team` through
    /// the engine: create (0x575570, local slot 0), its name (`OnlineIdentity`, 0x531F00), a fresh `EntryInput`
    /// (0x623390 via 0x531C20), the engine's team join (0x56D980), the scoring join (0x865D70); then nemesis's
    /// profile and role from the roster. A refused join deletes the half-made player again. Returns the player.
    fn join_one_bot(mgr: usize, team: u16) -> Option<usize> {
        type CreatePlayerFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32, *const EastlStringView) -> usize;
        type OpNewFn = unsafe extern "cdecl" fn(usize) -> usize;
        type EntryInputCtorFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        type SetEntryInputFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize);
        type JoinTeamFn = unsafe extern "cdecl" fn(usize, u32, u32, u32) -> u32;
        type SetOnlineIdFn = unsafe extern "fastcall" fn(usize, *mut c_void, *const OnlineIdentity);

        let set_online_id: SetOnlineIdFn = unsafe { std::mem::transmute(SERVER_PLAYER_SET_ONLINE_ID) };
        let create_player: CreatePlayerFn = unsafe { std::mem::transmute(SERVER_PLAYER_MGR_CREATE_PLAYER) };
        let fb_new: OpNewFn = unsafe { std::mem::transmute(FB_OPERATOR_NEW) };
        let ei_ctor: EntryInputCtorFn = unsafe { std::mem::transmute(ENTRY_INPUT_CTOR) };
        let set_ei: SetEntryInputFn = unsafe { std::mem::transmute(SERVER_PLAYER_SET_ENTRY_INPUT) };
        let join_team: JoinTeamFn = unsafe { std::mem::transmute(SERVER_PLAYER_JOIN_TEAM) };

        match_roster_once(NEMESIS_VIRTUAL_BOT_COUNT.load(Ordering::Relaxed));
        let (entry, index, match_id) = next_roster_entry();
        let display_name = bot_display_name(entry.as_ref().map(|e| e.name.as_str()), index);
        // create_player copies the view into `player + 0xC2C` (`0x0056_4AE0` -> assign `0x0042_45B0`), so
        // `name_str` may drop after the call.
        let name_str = format!("{display_name}\0");
        let identity = bot_online_identity(&display_name);
        let bytes = name_str.as_bytes();
        let view = EastlStringView {
            begin: bytes.as_ptr(),
            end: unsafe { bytes.as_ptr().add(bytes.len() - 1) },
            cap: unsafe { bytes.as_ptr().add(bytes.len()) },
        };
        let mut player = 0usize;
        // The argument is the player's local-player slot (one-based; the byte at `ServerPlayer + 0xC28`), which the
        // client matches against its own local players: 0 is no local slot, as the engine's own AI players get
        // (0x72D1D8). A slot of 1 made the client take the bot as its local player (BF43-FIX-15).
        let _ = crate::host::seh::call(
            || {
                player = unsafe { create_player(mgr, std::ptr::null_mut(), 0, &view as *const _) };
                1
            },
            None,
        );
        if !crate::ptr::is_user_ptr(player) {
            crate::host::log_line(&format!(
                "opfor_nemesis: bot join team={team}: create_player returned {player:#010X}"
            ));
            return None;
        }
        let mut joined_team = false;
        // Each step in its own guard, the identity first (BOT_CREATE_STEPS): the scoreboard prints the
        // OnlineIdentity's name, not +0xC2C.
        let faulted = run_bot_create_steps(|step| {
            crate::host::seh::call(
                || {
                    match step {
                        BotCreateStep::OnlineId => unsafe {
                            set_online_id(player, std::ptr::null_mut(), &identity);
                        },
                        BotCreateStep::EntryInput => {
                            let existing = unsafe { *((player + SERVER_PLAYER_ENTRY_INPUT_OFFSET) as *const usize) };
                            if existing < 0x1_0000 {
                                let mem = unsafe { fb_new(ENTRY_INPUT_SIZE) };
                                if mem >= 0x1_0000 {
                                    let ei = unsafe { ei_ctor(mem, std::ptr::null_mut()) };
                                    unsafe { set_ei(player, std::ptr::null_mut(), ei) };
                                }
                            }
                        }
                        // the engine's join: auto squad 1, cap check 1 (as the human's auto team join)
                        BotCreateStep::Team => {
                            joined_team = unsafe { join_team(player, u32::from(team), 1, 1) } & 0xFF != 0;
                        }
                    }
                    1
                },
                None,
            )
            .is_ok()
        });
        let engine_team = guarded_u32(player.wrapping_add(PLAYER_TEAM_OFFSET)).unwrap_or(0);
        if !faulted.is_empty() || !joined_team {
            crate::host::log_line(&format!(
                "opfor_nemesis: bot join team={team} player={player:#010X} faulted={faulted:?} joined={joined_team} engine_team={engine_team}"
            ));
        }
        if !joined_team {
            // refused (team full) or faulted: the player goes again, as a never-joined one (no scoring record)
            let (holder, _) = server_context_ptrs();
            delete_player(balance_level_key(holder), mgr, player, false);
            return None;
        }
        let shown = read_online_id_name(player);
        if let Ok(mut names) = BOT_NAMES.lock() {
            names.insert(player, display_name.clone());
        }
        if BOT_SCORING_JOIN.load(Ordering::Relaxed)
            && join_scoring(player)
            && let Ok(mut s) = SCORING_JOINED.lock()
        {
            s.insert(player);
        }
        if let Ok(mut set) = VIRTUAL_BOT_PLAYERS.lock() {
            set.insert(player);
        }
        BOT_PLAYERS_LOCKFREE.insert(player);
        let pid = guarded_u32(player.wrapping_add(PLAYER_ID_OFFSET)).unwrap_or(0);
        if let Ok(mut g) = BOT_PIDS.lock() {
            g.insert(player, pid);
        }
        let squad = guarded_u32(player.wrapping_add(crate::bot_squads::PLAYER_SQUAD_OFFSET)).unwrap_or(u32::MAX);
        if let Some(e) = entry.as_ref() {
            let profile = e.build_performance_profile(WorldSeed(795_745), match_id);
            if let Ok(mut ag) = GLOBAL_ADAPTER.lock()
                && let Some(adapter) = ag.as_mut()
            {
                adapter.set_agent_performance_profile(pid, profile);
                adapter.set_agent_role(pid, e.preferred_role);
            }
            if let Ok(mut bg) = ACTIVE_MATCH_BOTS.lock() {
                bg.insert(
                    player,
                    ActiveRosterBot {
                        roster_id: e.id,
                        name: e.name.clone(),
                        rank: e.rank,
                        team_id: team,
                        preferred_role: e.preferred_role,
                        profile,
                        prev_alive: false,
                        deaths_observed: 0,
                        ticks_alive: 0,
                    },
                );
            }
            crate::host::log_line(&format!(
                "opfor_nemesis: roster bot '{}' (rank={}, role={:?}, base={:.2}, form={:+.2}, eff={:.2}, ready={:.2}) -> pid={pid} team={team}",
                e.name,
                e.rank,
                e.preferred_role,
                profile.base_skill,
                profile.match_form,
                profile.effective_skill(),
                profile.effective_readiness(),
            ));
        }
        crate::host::log_line(&format!(
            "opfor_nemesis: bot joined player={player:#010X} pid={pid} name='{display_name}' online_id_name='{shown}' team={team} engine_team={engine_team} squad={squad}"
        ));
        Some(player)
    }

    /// Forgets everything the host keeps per bot (its pointer and its pid can be reused by the next player).
    fn purge_bot_state(player: usize, pid: u32) {
        fn drop_key<K: Ord, V>(m: &Mutex<BTreeMap<K, V>>, k: &K) {
            if let Ok(mut g) = m.lock() {
                g.remove(k);
            }
        }
        if let Ok(mut s) = VIRTUAL_BOT_PLAYERS.lock() {
            s.remove(&player);
        }
        BOT_PLAYERS_LOCKFREE.remove(player);
        drop_key(&BOT_PIDS, &player);
        if let Ok(mut s) = SCORING_JOINED.lock() {
            s.remove(&player);
        }
        if let Ok(mut bg) = ACTIVE_MATCH_BOTS.lock()
            && let Some(b) = bg.remove(&player)
            && let Ok(mut d) = DEPARTED_MATCH_BOTS.lock()
        {
            d.push(b);
        }
        drop_key(&BOT_NAMES, &player);
        drop_key(&SPAWN_SKIP_LOGGED, &player);
        drop_key(&SPAWN_COOLDOWN_TICKS, &player);
        drop_key(&BOT_INPUT_PROBE_COUNT, &player);
        drop_key(&SEAT_DRIVERS, &player);
        drop_key(&TURRET_AIM, &player);
        drop_key(&TAKEOVER_LAST, &player);
        drop_key(&TAKEOVER_ALIVE_SINCE, &player);
        drop_key(&POSE_LOG_LAST, &pid);
        drop_key(&COVER_SEEN, &pid);
        drop_key(&POSE_CTL, &pid);
        drop_key(&AIR_LOGS, &pid);
        drop_key(&SEAT_EYE_LOGGED, &pid);
        drop_key(&HANDS, &pid);
        drop_key(&FALLS, &pid);
        drop_key(&LAUNCHERS, &pid);
        drop_key(&MINES, &pid);
        drop_key(&SIDEARMS, &pid);
        drop_key(&SCAVENGE_GOAL, &pid);
        drop_key(&FIRE_COUNTERS, &pid);
        drop_key(&COMBAT_LINE_LAST, &pid);
        if let Ok(mut g) = PRIMARY_CHECKED.lock() {
            g.remove(&pid);
        }
        if let Ok(mut g) = HUMAN_SIGHTS.lock() {
            g.retain(|&(b, h)| b != pid && h != pid);
        }
        if let Ok(mut g) = SQUAD_POLLER.lock()
            && let Some(p) = g.as_mut()
        {
            p.forget(pid);
        }
        // at once, not queued (review N2): the server thread holds no batcher or adapter lock here, and a queued
        // removal could drop the entity of a new player that reused the pid
        if let Ok(mut g) = FRAME_BATCHER.lock()
            && let Some(b) = g.as_mut()
        {
            b.remove_player(pid);
        }
        // the profile and role of the pid go too: a replacement without a roster entry starts fresh (review N3)
        if let Ok(mut g) = GLOBAL_ADAPTER.lock()
            && let Some(a) = g.as_mut()
        {
            a.forget_agent_setup(pid);
        }
    }

    /// At a new level generation: the bots the engine freed with the old level (not in the manager's list now) leave
    /// no state behind, so a player at a reused address is not taken for a bot and a reused pid starts fresh; the
    /// balance's fill then joins new bots (EXIT-CRASH-FIX-2's live check: level 2 had no bots while creation ran once
    /// per process). A match left this way is not recorded (its bots' personas are free again). Returns how many.
    fn forget_freed_bots(players: &[usize]) -> usize {
        let listed: Vec<(usize, u32)> = VIRTUAL_BOT_PLAYERS
            .lock()
            .map(|s| s.iter().copied().collect::<Vec<_>>())
            .unwrap_or_default()
            .into_iter()
            .map(|p| {
                (
                    p,
                    BOT_PIDS
                        .lock()
                        .ok()
                        .and_then(|g| g.get(&p).copied())
                        .unwrap_or(u32::MAX),
                )
            })
            .collect();
        // STALE-PTR-1: a bot is gone when its address left the manager's list, and also when the address is in the
        // list again as another player (a freed bot's memory reused by a new level's player: its pid differs).
        // REVIEW-SP1 N1: a quarantined bot (its leave faulted half-way) goes only when its address left the list:
        // while it is listed it stays a bot, never taken for a human, whatever its pid word reads now.
        let quarantined: Vec<usize> = QUARANTINED
            .lock()
            .map(|q| q.iter().copied().collect())
            .unwrap_or_default();
        let gone: Vec<(usize, u32)> = listed
            .into_iter()
            .filter(|&(p, pid)| {
                let listed = players.contains(&p);
                if quarantined.contains(&p) {
                    return !listed;
                }
                crate::bot_squads::bot_gone(listed, pid, guarded_u32(p.wrapping_add(PLAYER_ID_OFFSET)))
            })
            .collect();
        for &(player, pid) in &gone {
            purge_bot_state(player, pid);
        }
        // bots freed with their level: that match ended without a result (quit to the menu), so it is not recorded,
        // and its personas are free again for this level's fill
        if !gone.is_empty()
            && let Ok(mut d) = DEPARTED_MATCH_BOTS.lock()
        {
            d.clear();
        }
        if let Ok(mut q) = QUARANTINED.lock() {
            q.retain(|p| players.contains(p));
        }
        gone.len()
    }

    /// Tells the balance the bot's life; `true` when it is dead and may deploy now.
    fn balance_may_deploy(player: usize, alive: bool) -> bool {
        if QUARANTINED.try_lock().map_or(true, |q| q.contains(&player)) {
            return false;
        }
        let now = update_clock_s();
        let Ok(mut g) = TEAM_BALANCE.try_lock() else {
            return false;
        };
        let Some(tb) = g.as_mut() else {
            return false;
        };
        tb.observe_bot(player, alive, now);
        !alive && tb.may_deploy(player, now)
    }

    /// A bot leaves the server (never `current`, the player whose update runs). `false` when it could not.
    fn leave_bot(level: usize, mgr: usize, player: usize, current: usize) -> bool {
        if player == current || LEAVES_HALTED.load(Ordering::Relaxed) == level {
            return false;
        }
        if !VIRTUAL_BOT_PLAYERS.lock().is_ok_and(|s| s.contains(&player))
            || QUARANTINED.lock().is_ok_and(|q| q.contains(&player))
        {
            return false;
        }
        delete_player(level, mgr, player, true)
    }

    /// The leave sequence of DICE's AI unspawn (0x72B520) with the human disconnect's scoring leave: release
    /// (0x572CB0), the scoring leave (0x865F60, only after a scoring join), the manager's delete (0x55BC60), then the
    /// host's per-bot state (review S1: only once the engine let the player go). A faulted release stops there (no
    /// delete of a half-released player); a faulted release or delete leaves the bot quarantined. Any fault stops
    /// the level's leaves.
    ///
    /// The human disconnect (0x65BE90) also posts (0x26, 0x11, player) through `*(ServerGameContext + 0x18)`'s
    /// vtable +0x18 (at 0x65BF48, the only such post in the exe). It is the counterpart of the connection's own
    /// channel-0x26 join message (0x653C87), which a connectionless bot never sent, so it is not posted here either
    /// (review S5; the live check reads the scoreboard row's removal).
    fn delete_player(level: usize, mgr: usize, player: usize, joined: bool) -> bool {
        type ReleaseFn = unsafe extern "fastcall" fn(usize, *mut c_void);
        type ScoringLeaveFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize);
        type DeleteFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize);
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        let release: ReleaseFn = unsafe { std::mem::transmute(SERVER_PLAYER_RELEASE) };
        let scoring_leave: ScoringLeaveFn = unsafe { std::mem::transmute(SERVER_SCORING_LEAVE) };
        let delete: DeleteFn = unsafe { std::mem::transmute(SERVER_PLAYER_MGR_DELETE) };
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let pid = guarded_u32(player.wrapping_add(PLAYER_ID_OFFSET)).unwrap_or(u32::MAX);
        let scored = SCORING_JOINED.lock().is_ok_and(|s| s.contains(&player));
        let r1 = crate::host::seh::call(
            || {
                unsafe { release(player, std::ptr::null_mut()) };
                1
            },
            None,
        );
        if r1.is_err() {
            LEAVES_HALTED.store(level, Ordering::Relaxed);
            quarantine(player);
            crate::host::log_line(&format!(
                "opfor_nemesis: bot left player={player:#010X} pid={pid} release={r1:?}: faulted, not deleted; quarantined (leaves stopped on this level)"
            ));
            return false;
        }
        let r2 = if scored && joined {
            crate::host::seh::call(
                || {
                    let ctx = unsafe { get_ctx() };
                    let scorer = if crate::ptr::is_user_ptr(ctx) {
                        unsafe { *((ctx + SERVER_CTX_SCORING_OFFSET) as *const usize) }
                    } else {
                        0
                    };
                    if !crate::ptr::is_user_ptr(scorer) {
                        return 0;
                    }
                    unsafe { scoring_leave(scorer, std::ptr::null_mut(), player) };
                    1
                },
                None,
            )
        } else {
            Ok(1)
        };
        let r3 = crate::host::seh::call(
            || {
                unsafe { delete(mgr, std::ptr::null_mut(), player) };
                1
            },
            None,
        );
        if r3.is_ok() {
            // the engine let it go: forget it everywhere (its pointer and pid may be reused from now on)
            purge_bot_state(player, pid);
            if let Ok(mut g) = TEAM_BALANCE.try_lock()
                && let Some(tb) = g.as_mut()
            {
                tb.left(player);
            }
        } else {
            quarantine(player);
        }
        let ok = r2.is_ok() && r3.is_ok();
        if !ok {
            LEAVES_HALTED.store(level, Ordering::Relaxed);
        }
        crate::host::log_line(&format!(
            "opfor_nemesis: bot left player={player:#010X} pid={pid} release={r1:?} scoring_leave={r2:?} delete={r3:?}{}",
            if r3.is_err() {
                " (quarantined; leaves stopped on this level)"
            } else if ok {
                ""
            } else {
                " (leaves stopped on this level)"
            }
        ));
        r3.is_ok()
    }

    /// A bot the engine may still hold after a faulted leave (review S1): kept in the bot sets so nothing takes it for
    /// a human (the spawn gate's human team, the seat takeover, the balance), and never driven or deployed again.
    fn quarantine(player: usize) {
        if let Ok(mut q) = QUARANTINED.lock() {
            q.insert(player);
        }
        if let Ok(mut s) = VIRTUAL_BOT_PLAYERS.lock() {
            s.insert(player);
        }
        BOT_PLAYERS_LOCKFREE.insert(player);
    }

    /// Joins a virtual player to the server's scoring the way a joining client is (0x865D70 on
    /// `*(ServerGameContext + 0x48)`), so score awards to it find its record.
    fn join_scoring(player: usize) -> bool {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        type JoinFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize);
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let join: JoinFn = unsafe { std::mem::transmute(SERVER_SCORING_JOIN) };
        let mut scorer = 0usize;
        let r = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if !crate::ptr::is_user_ptr(ctx) {
                    return 0;
                }
                scorer = unsafe { *((ctx + SERVER_CTX_SCORING_OFFSET) as *const usize) };
                if !crate::ptr::is_user_ptr(scorer) {
                    return 0;
                }
                unsafe { join(scorer, std::ptr::null_mut(), player) };
                1
            },
            None,
        );
        crate::host::log_line(&format!(
            "opfor_nemesis: scoring join player={player:#010X} scorer={scorer:#010X} -> {r:?}"
        ));
        r == Ok(1)
    }

    /// Round BOT-RUSH-1 diagnostics, once a second per bot while it holds interact: the interactable the game's
    /// interact step picked for it (player +0xC98: 0 = no "hold to use" prompt) and its hold accumulator (+0xD7C),
    /// with the aim the bot is given (radians, Frostbite yaw / pitch). For the live check of DICE's use test.
    fn log_use_progress(player: usize, inp: &FrostbiteEntryInputState) {
        static LAST: Mutex<BTreeMap<usize, f32>> = Mutex::new(BTreeMap::new());
        let now = update_clock_s();
        let Ok(mut last) = LAST.try_lock() else {
            return;
        };
        let t = last.entry(player).or_insert(-1.0);
        if now - *t < 1.0 && now >= *t {
            return;
        }
        *t = now;
        let target = guarded_u32(player.wrapping_add(SERVER_PLAYER_USE_TARGET_OFFSET)).unwrap_or(0);
        let hold = guarded_u32(player.wrapping_add(SERVER_PLAYER_USE_HOLD_OFFSET)).map_or(-1.0, f32::from_bits);
        crate::host::log_line(&format!(
            r#"{{"ev":"bot_use","player":"{player:#x}","prompt":"{target:#x}","hold_s":{hold:.2},"yaw":{:.3},"pitch":{:.3}}}"#,
            inp.aim_yaw_rad, inp.aim_pitch_rad
        ));
    }

    /// Pushes a `FrostbiteEntryInputState` directly into a virtual `ServerPlayer`'s `EntryInput*`
    /// (`player + 0xC38`) via `EntryInput::pushState` (`0x0062_34B0`), and sets soldier aim via
    /// `ServerSoldierEntity::setAuthoritativeAim` (`0x006A_6460`) when alive.
    fn push_virtual_player_input(player: usize, dt: f32, inp: &FrostbiteEntryInputState, seat: SeatBits) {
        let entry_input = guarded_u32(player.wrapping_add(SERVER_PLAYER_ENTRY_INPUT_OFFSET)).unwrap_or(0) as usize;
        if !crate::ptr::is_user_ptr(entry_input) {
            return;
        }

        // Reset AFK idle timer (`player + 0xD70 = 0.0f`) so virtual bots are never idle-kicked.
        let _ = crate::host::seh::call(
            || {
                unsafe { *((player + SERVER_PLAYER_IDLE_TIMER_OFFSET) as *mut f32) = 0.0 };
                1
            },
            None,
        );

        if inp.interact {
            log_use_progress(player, inp);
        }

        // Construct a clean 208-byte `EntryInputState` on stack via `0x0061_C790`.
        let mut state_buf = [0u32; 52]; // 208 bytes >= 0xCC
        let state_ptr = state_buf.as_mut_ptr() as usize;
        type StateCtorFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        type PushStateFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize);
        let state_ctor: StateCtorFn = unsafe { std::mem::transmute(ENTRY_INPUT_STATE_CTOR) };
        let push_state: PushStateFn = unsafe { std::mem::transmute(AI_INPUT_PUSH_ADDR) };

        let safe_dt = if dt.is_finite() && dt > 1e-4 {
            dt.min(0.1)
        } else {
            1.0 / 30.0
        };
        // BOT-MOVE1: the state is filled the way DICE's AI input object fills its own (BOT-CTL-3): each analog
        // through the slot-3 pair (0x612810 marks the action set, 0x61C7E0 clamps and stores the level at
        // `+0x08 + eia*4`), the frame time through 0x612B60 (`+0xA0`) and the input tick through 0x612EC0 (`+0xB8`
        // = the server's current frame, `**(ServerGameContext + 0xC)`, as 0x586DC0 stamps it; it was left 0).
        type MarkAnalogFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32, u32);
        type SetLevelFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32, f32);
        type SetU32Fn = unsafe extern "fastcall" fn(usize, *mut c_void, u32);
        type SetF32Fn = unsafe extern "fastcall" fn(usize, *mut c_void, f32);
        let mark_analog: MarkAnalogFn = unsafe { std::mem::transmute(STATE_MARK_ANALOG_FN) };
        let set_level: SetLevelFn = unsafe { std::mem::transmute(STATE_SET_LEVEL_FN) };
        let set_tick: SetU32Fn = unsafe { std::mem::transmute(STATE_SET_TICK_FN) };
        let set_dt: SetF32Fn = unsafe { std::mem::transmute(STATE_SET_DT_FN) };
        let tick = server_frame();
        let steer = super::steer_output_for(inp);
        let analogs = seat.axes.unwrap_or_else(|| {
            let mut a = [NO_AXIS; 8];
            a[..6].copy_from_slice(&steer.eia_analogs());
            a
        });
        let _ = crate::host::seh::call(
            || {
                unsafe { state_ctor(state_ptr, std::ptr::null_mut()) };
                // The axes by the seat's controller, through causeway-steer's `SteerOutput` (round CW13; its
                // `EntryInputAction` indices: 0 throttle, 1 strafe, 2 brake, 4 yaw, 5 pitch, 6 roll; per-controller
                // meaning causeway docs/03 3.9.1).
                unsafe {
                    for (idx, v) in analogs {
                        if idx == usize::MAX {
                            continue;
                        }
                        mark_analog(state_ptr, std::ptr::null_mut(), idx as u32, 1);
                        set_level(state_ptr, std::ptr::null_mut(), idx as u32, v);
                    }
                    set_dt(state_ptr, std::ptr::null_mut(), safe_dt);
                    // `+0xA4` (read by 0x61C520 into the soldier's weapon timing), as before.
                    *((state_ptr + 0xA4) as *mut f32) = safe_dt;
                    if let Some(t) = tick {
                        set_tick(state_ptr, std::ptr::null_mut(), t);
                    }
                }
                1
            },
            None,
        );

        // Populate discrete button bits via verified `STATE_SET_FN` (`0x0061_2A00`); ChangeVehicle as the seat
        // driver decided (`crate::bot_seats`: held on foot in reach, an edge in a seat).
        write_entry_input_guarded(state_ptr, inp, seat.change_vehicle);

        // Push state into `ServerPlayer`'s `EntryInput` double-buffer (`0x0062_34B0`).
        let _ = crate::host::seh::call(
            || {
                unsafe { push_state(entry_input, std::ptr::null_mut(), state_ptr) };
                1
            },
            None,
        );

        // Apply authoritative aim AND dispatch Frostbite's complete per-tick entry-input pipeline
        // via `ServerControllableEntity::processEntryInput(entryIndex = 0)` (`vtable + 0x110`,
        // `0x0069_5ED0` on `ServerSoldierEntity`), which atomically runs:
        //   1. `prePhysicsEntryInput(0, entry_input)` (`vtable + 0x11C`, `0x006B_0780`)
        //   2. `CharacterPhysicsEntity::step(dt)` (`0x00B1_4D40`)
        //   3. `postPhysicsEntryInput(0, entry_input)` (`vtable + 0x120`, `0x006B_0830`)
        //   4. `ServerEntryComponent::postInput()` (`0x006C_F8C0`)
        let soldier = call_player_soldier(player);
        let controllable = call_player_controlled_entity(player);
        if soldier >= 0x1_0000 && inp.aim_yaw_rad.is_finite() && inp.aim_pitch_rad.is_finite() {
            type SetAimFn = unsafe extern "fastcall" fn(usize, *mut c_void, f32, f32);
            let set_aim: SetAimFn = unsafe { std::mem::transmute(SOLDIER_SET_AIM_FN) };
            let _ = crate::host::seh::call(
                || {
                    unsafe { set_aim(soldier, std::ptr::null_mut(), inp.aim_yaw_rad, inp.aim_pitch_rad) };
                    1
                },
                None,
            );
        }
        // F1 (BOT-LIVE1): what a human's network frame does after its input arrives: the player input update
        // 0x578920 for a single-stepped soldier (entry, interact and seat input run in it), then the controlled
        // soldier's vt+0x110 with its entry index; never vt+0x110 on a vehicle (empty there; the vehicle reads every
        // occupant's input in its own pre-physics step).
        let probe_seats = crate::bot_seats::live::LiveSeats;
        // The player's own soldier (+0xC3C) counts as a soldier whatever its reflected class (converted eras).
        let ctype = |e: usize| {
            use crate::bot_seats::SeatProbe;
            if e >= 0x1_0000 && e == soldier {
                Some(crate::bot_seats::TYPE_SERVER_SOLDIER)
            } else {
                (e >= 0x1_0000).then(|| probe_seats.type_of(e)).flatten()
            }
        };
        let stepped = {
            use crate::bot_seats::SeatProbe;
            (controllable >= 0x1_0000)
                .then(|| probe_seats.single_stepped(controllable))
                .flatten()
        };
        let entry_index = guarded_u32(player + crate::bot_seats::PLAYER_CONTROLLED_ENTRY).unwrap_or(0) as i32;
        let f1 = crate::bot_seats::f1_plan(ctype(controllable), stepped, entry_index);
        if !F1_LOGGED.swap(true, Ordering::Relaxed) {
            crate::host::log_line(&format!(
                "bot_seats: F1 first bot: controlled={controllable:#x} type={:?} vt+0x10C={stepped:?} entry={entry_index} -> {f1:?}",
                ctype(controllable)
            ));
        }
        if f1.input_update {
            use crate::bot_seats::SeatCalls;
            crate::bot_seats::live::LiveSeats.input_update(player, safe_dt);
        }
        // The update may have seated the bot: the controlled entity is read again.
        let controllable = call_player_controlled_entity(player);
        let target_ent =
            if f1.process_entry.is_some() && ctype(controllable) == Some(crate::bot_seats::TYPE_SERVER_SOLDIER) {
                controllable
            } else {
                0
            };
        if crate::ptr::is_user_ptr(target_ent) {
            type ProcessEntryInputFn = unsafe extern "fastcall" fn(usize, *mut c_void, i32);
            let vtable = guarded_u32(target_ent).unwrap_or(0) as usize;
            let process_fn_addr = if (0x0040_0000..=0x01AF_0000).contains(&vtable) {
                guarded_u32(vtable + 0x110).unwrap_or(0) as usize
            } else {
                0
            };
            let probe = bot_input_probe_due(player);
            let before = if probe { read_entity_pos_fb(target_ent) } else { None };
            let mut called = false;
            if (0x0040_0000..=0x0140_0000).contains(&process_fn_addr) {
                let process_fn: ProcessEntryInputFn = unsafe { std::mem::transmute(process_fn_addr) };
                let _ = crate::host::seh::call(
                    || {
                        unsafe { process_fn(target_ent, std::ptr::null_mut(), f1.process_entry.unwrap_or(0)) };
                        called = true;
                        1
                    },
                    None,
                );
            }
            if probe {
                log_bot_input_probe(
                    player,
                    entry_input,
                    target_ent,
                    process_fn_addr,
                    called,
                    before,
                    &steer,
                    tick,
                );
            }
        }
    }

    static F1_LOGGED: AtomicBool = AtomicBool::new(false);

    /// The seat driver's input for one push: ChangeVehicle down, and the analog axes when the seat needs its own
    /// (a gunner's seat: none of the driver's; a turret: its rotors' levels toward the aim, round BOT-16). Unused
    /// entries are `(usize::MAX, 0.0)`.
    #[derive(Copy, Clone, Debug, Default)]
    struct SeatBits {
        change_vehicle: bool,
        axes: Option<[(usize, f32); 8]>,
    }

    const NO_AXIS: (usize, f32) = (usize::MAX, 0.0);

    /// The server's current frame (`**(ServerGameContext::instance() + 0xC)`), as DICE's AI input slot 3 stamps
    /// its state's tick (0x586DC0 -> 0x547BF0, `+0xC`, 0x6CA470).
    fn server_frame() -> Option<u32> {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let mut ctx = 0usize;
        let _ = crate::host::seh::call(
            || {
                ctx = unsafe { get_ctx() };
                1
            },
            None,
        );
        if !crate::ptr::is_user_ptr(ctx) {
            return None;
        }
        let clock = guarded_u32(ctx + 0xC)? as usize;
        if !crate::ptr::is_user_ptr(clock) {
            return None;
        }
        guarded_u32(clock)
    }

    /// `[dev] bot_input_probe = N` (BOT-MOVE1): every N pushes per virtual bot, log what reached the soldier.
    fn bot_input_probe_due(player: usize) -> bool {
        let every = BOT_INPUT_PROBE_EVERY.load(Ordering::Relaxed);
        if every == 0 || BOT_INPUT_PROBE_LINES.load(Ordering::Relaxed) >= 6000 {
            return false;
        }
        BOT_INPUT_PROBE_COUNT.try_lock().is_ok_and(|mut m| {
            let c = m.entry(player).or_insert(0);
            *c += 1;
            *c % every == 1
        })
    }

    /// One probe line: the controllable-entity update's gate (0x695ED0: entry 0's player +0xE8, that player's
    /// controllable), the handler's current state (throttle `+0x08`, strafe `+0x0C`, dt `+0xA0`, tick `+0xB8`), the
    /// character physics (`soldier + 0x120`: the step gate `+0x5C`, `+0xBC`, the AI / stepped flags `+0xDC..+0xDF`,
    /// the input block from `+0x120`) and the position before and after the call.
    #[allow(clippy::too_many_arguments)]
    fn log_bot_input_probe(
        player: usize,
        entry_input: usize,
        ent: usize,
        process_fn: usize,
        called: bool,
        before: Option<[f32; 3]>,
        steer: &causeway_steer::SteerOutput,
        tick: Option<u32>,
    ) {
        BOT_INPUT_PROBE_LINES.fetch_add(1, Ordering::Relaxed);
        let rd = |a: usize| guarded_u32(a).unwrap_or(0xDEAD_BEEF);
        let rf = |a: usize| f32::from_bits(rd(a));
        let pid = rd(player + PLAYER_ID_OFFSET);
        let after = read_entity_pos_fb(ent);
        let eb = rd(ent + 0x90) as usize;
        let ee = rd(ent + 0x94) as usize;
        let entry0 = if ee > eb { rd(eb) as usize } else { 0 };
        let entry_player = if entry0 > 0x1_0000 {
            rd(entry0 + 0xE8) as usize
        } else {
            0
        };
        let cur = rd(entry_input + 0x1A0) as usize;
        let phys = rd(ent + 0x120) as usize;
        let pb = |o: usize| guarded_u8(phys + o).map_or(-1, i32::from);
        let input_block: Vec<String> = (0..20).map(|i| format!("{:.2}", rf(phys + 0x120 + i * 4))).collect();
        let d = match (before, after) {
            (Some(a), Some(b)) => ((b[0] - a[0]).powi(2) + (b[2] - a[2]).powi(2)).sqrt(),
            _ => -1.0,
        };
        crate::host::log_line(&format!(
            "bot_input: pid={pid} ent={ent:#x} vt110={process_fn:#x} called={} entries={} entry0_player_ok={} \
             steer=({:.2},{:.2}) tick={tick:?} | cur thr={:.2} str={:.2} dt={:.4} tick={} bits98={:#x} | \
             phys={phys:#x} p5c={} pbc={:#x} dc={} dd={} de={} df={} in=[{}] | aim_yaw={:.3} | moved={d:.3} pos={:?}",
            u8::from(called),
            ee.saturating_sub(eb) / 4,
            u8::from(entry_player == player),
            steer.throttle,
            steer.strafe,
            rf(cur + 0x08),
            rf(cur + 0x0C),
            rf(cur + 0xA0),
            rd(cur + 0xB8),
            rd(cur + 0x98),
            pb(0x5C),
            rd(phys + 0xBC),
            pb(0xDC),
            pb(0xDD),
            pb(0xDE),
            pb(0xDF),
            input_block.join(","),
            rf((rd(ent + 0x29C) as usize).wrapping_add(4)),
            after,
        ));
    }

    static BOT_INPUT_PROBE_COUNT: Mutex<BTreeMap<usize, u32>> = Mutex::new(BTreeMap::new());
    static BOT_INPUT_PROBE_LINES: AtomicU32 = AtomicU32::new(0);

    /// Discovers live `ServerCapturePointEntity` (`TypeInfo = 0x01BF_2E88`) positions in the active
    /// `ServerLevel` (`*(ctx + 0x04) + 0x04` = `EntityManager*`) and registers them as Conquest flags
    /// in `FrameBatcher`. Falls back to the midpoint between US/RU bases if no capture points exist.
    /// Points at least `min_m` apart (on the ground plane) among `pts`, counted greedily.
    fn distinct_points(pts: &[[f32; 3]], min_m: f32) -> usize {
        let mut kept: Vec<[f32; 3]> = Vec::new();
        for p in pts {
            if kept
                .iter()
                .all(|q| (p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2) >= min_m * min_m)
            {
                kept.push(*p);
            }
        }
        kept.len()
    }

    /// Each team's spawn area (round BOT-MODES-2): the middle of the team's spawn points from the spawn manager
    /// (`0x006F_FE90`, the list the spawn screen offers), teams 1 ..= `teams`; a team with no readable spawn point is
    /// left out.
    fn team_spawn_centroids(teams: u16) -> Vec<[f32; 3]> {
        let (holder, _) = server_context_ptrs();
        if holder == 0 {
            return Vec::new();
        }
        let spawn_mgr = guarded_u32(holder.wrapping_add(0x08)).unwrap_or(0) as usize;
        if !crate::ptr::is_user_ptr(spawn_mgr) {
            return Vec::new();
        }
        type GetTeamSpawnsFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32) -> usize;
        let get_spawns: GetTeamSpawnsFn = unsafe { std::mem::transmute(SPAWN_MGR_GET_TEAM_SPAWNS) };
        let mut out = Vec::new();
        for team in 1..=teams {
            let mut ents: Vec<usize> = Vec::new();
            let _ = crate::host::seh::call(
                || {
                    let vec_ptr = unsafe { get_spawns(spawn_mgr, std::ptr::null_mut(), u32::from(team)) };
                    if !crate::ptr::is_user_ptr(vec_ptr) {
                        return 1;
                    }
                    let begin = unsafe { *(vec_ptr as *const usize) };
                    let end = unsafe { *((vec_ptr + 4) as *const usize) };
                    if !crate::ptr::is_user_ptr(begin) || end <= begin || (end - begin) > 4096 {
                        return 1;
                    }
                    for i in 0..(end - begin) / 4 {
                        ents.push(unsafe { *((begin + i * 4) as *const usize) });
                    }
                    1
                },
                None,
            );
            let pos: Vec<[f32; 3]> = ents.into_iter().filter_map(read_entity_pos_fb).collect();
            if !pos.is_empty() {
                let n = pos.len() as f32;
                out.push([
                    pos.iter().map(|p| p[0]).sum::<f32>() / n,
                    pos.iter().map(|p| p[1]).sum::<f32>() / n,
                    pos.iter().map(|p| p[2]).sum::<f32>() / n,
                ]);
            }
        }
        out
    }

    fn discover_live_capture_points() {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        type CreateIterFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize, usize);
        type IterNextFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let create_iter: CreateIterFn = unsafe { std::mem::transmute(ENTITY_MGR_CREATE_ITER) };
        let iter_next: IterNextFn = unsafe { std::mem::transmute(ENTITY_ITER_NEXT) };

        let mut flags = Vec::new();
        // Teams' base points (owned by a team and takeable only by it): Squad Deathmatch's four squads' bases.
        let mut bases: Vec<[f32; 3]> = Vec::new();
        // Round BOT-MODES-2: in Squad Deathmatch every point a squad starts owning is its base, whatever it may be
        // taken by (live-train-2 MP_006SDM: points 0 / 2 / 3 / 4 owned by teams 4 / 1 / 2 / 3, takeable by nobody
        // named, so they passed for four flags and the bases were never seen), and no point is a flag.
        let sdm = read_live_mode().kind() == Some(crate::mode_state::ModeKind::SquadDeathmatch);
        let mut neutral: Vec<[f32; 3]> = Vec::new();
        let mut iter_buf = [0u32; 8];
        // The generation the points are read on, taken BEFORE the walk (round REVIEW-SP1 SF3, as in
        // `scan_squad_targets`): read after an entity, a bump in between would stamp a freed level's point as new.
        let read_gen = level_generation();
        let _ = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if !crate::ptr::is_user_ptr(ctx) {
                    return 1;
                }
                let level = unsafe { *((ctx + 0x04) as *const usize) };
                if !crate::ptr::is_user_ptr(level) {
                    return 1;
                }
                let ent_mgr = unsafe { *((level + 0x04) as *const usize) };
                if !crate::ptr::is_user_ptr(ent_mgr) {
                    return 1;
                }
                unsafe {
                    create_iter(
                        ent_mgr,
                        std::ptr::null_mut(),
                        iter_buf.as_mut_ptr() as usize,
                        CAPTURE_POINT_TYPEINFO,
                    );
                }
                for idx in 0..32u32 {
                    let cp = unsafe { iter_next(iter_buf.as_mut_ptr() as usize, std::ptr::null_mut()) };
                    if !crate::ptr::is_user_ptr(cp) {
                        break;
                    }
                    if let Some(pos_fb) = read_entity_pos_fb(cp) {
                        // BOT-MOVE1: the point's data (entity +0xC) names its initial owner (+0x120) and the one team
                        // that may take it (+0x84; field table of CapturePointEntityData at 0x1C25798 / 0x1C25870).
                        // A team's base point (owned by it and takeable only by it) is nobody's objective; any other
                        // point starts owned by its initial owner.
                        let data = guarded_u32(cp + 0x0C).unwrap_or(0) as usize;
                        // Teams 1-4 (round BOT-12: Squad Deathmatch's bases belong to teams 3 and 4 too; read as
                        // 1-2 only, they passed for neutral flags).
                        let side =
                            |v: Option<u32>| v.and_then(|t| u16::try_from(t).ok()).filter(|t| (1..=4).contains(t));
                        let (initial, only_by) = if crate::ptr::is_user_ptr(data) {
                            (side(guarded_u32(data + 0x120)), side(guarded_u32(data + 0x84)))
                        } else {
                            (None, None)
                        };
                        crate::host::log_line(&format!(
                            "opfor_nemesis: capture point {idx} at {pos_fb:?}: initial owner {initial:?}, takeable only by                              {only_by:?}, owner now {:?}",
                            guarded_u32(cp + 0x7C)
                        ));
                        if initial.is_some() && (initial == only_by || sdm) {
                            bases.push(pos_fb);
                            continue;
                        }
                        if sdm {
                            neutral.push(pos_fb);
                            continue;
                        }
                        flags.push(ConquestFlagSnap {
                            zone_id: idx + 1,
                            pos_fb,
                            owner_team: initial,
                            contested: initial.is_none(),
                        });
                        // A squad order names its target entity: the point is zone idx + 1 (BOT-SQ1), stamped with
                        // the generation it was read on (STALE-PTR-1).
                        if let Ok(mut g) = SQUAD_POLLER.try_lock() {
                            g.get_or_insert_with(SquadPoller::new)
                                .set_target(cp as u32, idx + 1, pos_fb, read_gen);
                        }
                    }
                }
                1
            },
            None,
        );

        // Capture points no soldier can walk to are nobody's objective (round BOT-38).
        if flags.len() > 2 {
            let pts: Vec<[f32; 3]> = flags.iter().map(|f| f.pos_fb).collect();
            let linked = GLOBAL_ADAPTER
                .try_lock()
                .ok()
                .and_then(|g| g.as_ref().and_then(|a| a.foot_linked_fb(&pts)));
            if let Some(l) = linked.as_deref() {
                for (f, ok) in flags.iter().zip(l) {
                    if !ok {
                        crate::host::log_line(&format!(
                            "opfor_nemesis: capture point zone {} at {:?}: no foot path to any other point; not an objective",
                            f.zone_id, f.pos_fb
                        ));
                    }
                }
            }
            flags = reachable_flags(flags, linked.as_deref());
        }

        // Squad Deathmatch (round BOT-12): no flags, only the squads' bases. No fallback objective: the squads hunt,
        // sweeping search points made from the bases (level data every player knows).
        if flags.is_empty() && (bases.len() >= 3 || sdm) {
            // Round BOT-MODES-2: MP_006SDM's four base points all read the same position (206, 104, 190), so the
            // bases are the squads' spawn areas (each team's spawn points' middle, as the spawn screen shows them)
            // when those spread over the map; the points' own positions otherwise.
            let spawn_bases = team_spawn_centroids(crate::bot_squads::MAX_TEAMS);
            let from = if distinct_points(&spawn_bases, 15.0) >= 3 {
                "spawns"
            } else {
                "points"
            };
            if from == "spawns" {
                bases = spawn_bases;
            }
            let mut search = search_points_from_bases(&bases);
            // A point no squad owns (the middle's) is searched too.
            for p in &neutral {
                if search
                    .iter()
                    .all(|(q, _)| (p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2) >= 15.0 * 15.0)
                {
                    search.push((*p, 1.5));
                }
            }
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_mode","kind":"search_points","bases":{},"from":"{from}","points":[{}]}}"#,
                bases.len(),
                search
                    .iter()
                    .map(|(p, w)| format!("[{:.1},{:.1},{:.1},{w}]", p[0], p[1], p[2]))
                    .collect::<Vec<_>>()
                    .join(",")
            ));
            let mut set = false;
            if let Ok(mut g) = GLOBAL_ADAPTER.try_lock()
                && let Some(a) = g.as_mut()
            {
                a.set_search_points_fb(&search);
                set = true;
            }
            if let Ok(mut guard) = FRAME_BATCHER.try_lock()
                && let Some(batcher) = guard.as_mut()
            {
                batcher.set_objectives(Vec::new(), Vec::new());
            }
            // Tried again at the next rediscovery when the adapter was busy.
            LIVE_FLAGS_FOUND.store(set, Ordering::Relaxed);
            return;
        }

        // The level's entities may not exist yet (the first discovery runs during the level load): the fallback
        // central objective only after three empty discoveries (about 30 s; round BOT-38: seeded at once, it became
        // the squads' first order, and those orders kept its position after the live points replaced it).
        if flags.is_empty() && DISCOVERY_MISSES.fetch_add(1, Ordering::Relaxed) < 3 {
            crate::host::log_line("opfor_nemesis: 0 ServerCapturePointEntity found; trying again");
            return;
        }
        // If `ServerCapturePointEntity` iterator returned 0 (e.g. Rush or non-CQ mode), seed a
        // contested central objective so bots still advance out of spawn.
        if flags.is_empty() {
            flags.push(ConquestFlagSnap {
                zone_id: 1,
                pos_fb: FALLBACK_FLAG_FB,
                owner_team: None,
                contested: true,
            });
            crate::host::log_line("opfor_nemesis: 0 ServerCapturePointEntity found; seeded fallback central objective");
        } else {
            crate::host::log_line(&format!(
                "opfor_nemesis: discovered {} live Conquest capture point(s) (first={:?})",
                flags.len(),
                flags[0].pos_fb
            ));
        }

        let live =
            !LIVE_FLAGS_FOUND.load(Ordering::Relaxed) && flags.first().is_some_and(|f| f.pos_fb != FALLBACK_FLAG_FB);
        if let Ok(mut guard) = FRAME_BATCHER.try_lock()
            && let Some(batcher) = guard.as_mut()
            && (batcher.static_flags.is_empty() || live)
        {
            batcher.set_objectives(flags, Vec::new());
            if live {
                LIVE_FLAGS_FOUND.store(true, Ordering::Relaxed);
            }
        }
    }

    /// cw13-live: the live capture points replace the fallback once the level's entities exist (the first discovery
    /// runs at the first server tick, during the level load, and finds none).
    static LIVE_FLAGS_FOUND: AtomicBool = AtomicBool::new(false);
    /// Discoveries that found no capture point (round BOT-38).
    static DISCOVERY_MISSES: AtomicU32 = AtomicU32::new(0);
    const FALLBACK_FLAG_FB: [f32; 3] = [-30.0, 145.0, 35.0];
    static REDISCOVER_TICKS: AtomicU32 = AtomicU32::new(0);

    static SPAWN_COOLDOWN_TICKS: Mutex<BTreeMap<usize, u32>> = Mutex::new(BTreeMap::new());
    static NAME_CHECK_TICKS: AtomicU32 = AtomicU32::new(0);

    // ---- Game squads (round BOT-SQ1) -------------------------------------------------------------------------

    use crate::bot_squads::{GameMemory, SquadCalls, SquadPoller};

    /// Every player's squad fields, polled each server frame (`on_server_player_update`).
    static SQUAD_POLLER: Mutex<Option<SquadPoller>> = Mutex::new(None);

    // ---- Per-level engine pointers (round STALE-PTR-1) ------------------------------------------------------------
    //
    // HANG-REPRO-1: a capture point kept from level 1 reached the order handler on level 2. Every cache below holds
    // engine pointers of ONE level; the engine frees them with it (quit to the menu, the next level), and the same
    // addresses come back as other objects. The squad poller follows the level generation itself
    // (`SquadPoller::on_level`); the bot sets are checked against the manager's players at each generation
    // (`balance_generation` -> `forget_freed_bots`, by address and pid); the vehicle / seat / gun caches go at each
    // server level load (`level_load_key`). The audit with every cache's status: _rounds/stale-ptr-1/results.json.

    /// The level key of the vehicle / seat / gun caches: the server level loads (the 0x00574FB0 detour bumps it
    /// before the level's entities exist), or the level generation while that detour is missing (the holder
    /// fallback bumps only on a new spawn holder: a new level). A round end or a respawn's stats finalize without a
    /// level load keeps the level's vehicles.
    fn level_load_key() -> u32 {
        if LEVEL_HOOK_INSTALLED.load(Ordering::Acquire) {
            LEVEL_LOADS.load(Ordering::Acquire)
        } else {
            level_generation()
        }
    }

    /// The level key the caches were last purged on.
    static PURGED_LEVEL_KEY: AtomicU32 = AtomicU32::new(0);

    /// Whether the bot sets were checked against the manager's players on this generation (the name check calls
    /// 0x531F00 on each listed bot: never on an unchecked list).
    fn bots_verified_on_level() -> bool {
        BALANCE_GEN_SEEN.load(Ordering::Acquire) == level_generation()
    }

    /// Server thread, top of each server player update (cheap: two atomic loads when nothing changed).
    fn stale_pointer_tick() {
        if NEMESIS_VIRTUAL_BOT_COUNT.load(Ordering::Relaxed) > 0 && !bots_verified_on_level() {
            // the balance tick's own gate (a level's manager list is complete once the spawn holder exists)
            let (holder, mgr) = server_context_ptrs();
            if holder != 0 && mgr != 0 {
                balance_generation(&manager_players(mgr));
            }
        }
        let key = level_load_key();
        // STALE-PTR-2: and at each teardown (the destructor's entry), not only at the next load's bump
        let teardowns = LEVEL_HOLD.teardowns();
        let torn = PURGED_TEARDOWNS.swap(teardowns, Ordering::AcqRel) != teardowns;
        if PURGED_LEVEL_KEY.swap(key, Ordering::AcqRel) != key || torn {
            purge_level_caches(key);
        }
        level_hold_tick();
    }

    /// The teardown count the caches were last purged on.
    static PURGED_TEARDOWNS: AtomicU32 = AtomicU32::new(0);
    /// When the hold's tick last asked the spawn gate (`f32` bits of `update_clock_s`).
    static GATE_ASKED_AT: AtomicU32 = AtomicU32::new(0xFF80_0000);

    /// Round STALE-PTR-2 (`bot_squads::LevelHold`, review REVIEW-SP3): server thread, top of the player update, no
    /// lock held. The hold lifts on a generation shown live once a level load entered after the last teardown has
    /// returned; once per generation the `level_live` marker live plans wait on.
    fn level_hold_tick() {
        let level = level_generation();
        let now = update_clock_s();
        if let Some(held_s) = LEVEL_HOLD.remind_due(now) {
            crate::host::log_line(&format!(
                r#"{{"ev":"level_hold","kind":"still_held","cause":"{}","generation":{level},"level_loads":{},"held_s":{held_s:.0}}}"#,
                LEVEL_HOLD.cause().map_or("none", crate::bot_squads::HoldCause::as_str),
                LEVEL_LOADS.load(Ordering::Acquire)
            ));
        }
        let held = LEVEL_HOLD.held();
        if !held && LEVEL_HOLD.marked_on(level) {
            return;
        }
        // review REVIEW-SP4 N3: the loaded level must be the server's live one (+0x9C), not only loaded
        let server = SERVER_OBJ.load(Ordering::SeqCst) as u32 as usize;
        let server_live = if server == 0 {
            0
        } else {
            guarded_u32(server.wrapping_add(SERVER_LIVE_LEVEL_OFFSET)).map_or(0, |v| v as usize)
        };
        if !LEVEL_HOLD.loaded_for(level, server_live) {
            return;
        }
        // review REVIEW-SP3 N2: held, the gate is asked here (no spawn asks it while held), and only once the level
        // has loaded: a session with no human opens it on the gate's timeout counted from after the load. At most
        // every 0.1 s, not on every player's update (review REVIEW-SP4 N4).
        if held && now - f32::from_bits(GATE_ASKED_AT.load(Ordering::Relaxed)) >= 0.1 {
            GATE_ASKED_AT.store(now.to_bits(), Ordering::Relaxed);
            let _ = spawn_gate_decide();
        }
        // live: the spawn gate open on this generation, or the human's join (or alive clock) read on it
        let gate = SPAWN_GATE.try_lock().is_ok_and(|g| g.open_on(level));
        let joined = !gate && {
            let (holder, _) = server_context_ptrs();
            holder != 0 && human_on_level(level, holder).is_some_and(|h| h.team != 0 && (h.fresh || h.alive))
        };
        let live = gate || joined;
        if LEVEL_HOLD.release(level, live, server_live) {
            crate::host::log_line(&format!(
                r#"{{"ev":"level_hold","kind":"lifted","how":"{}","generation":{level},"level_loads":{},"owner":"{:#x}","level":"{:#x}","server_live":"{server_live:#x}"}}"#,
                if gate { "spawn_gate_open" } else { "human_joined" },
                LEVEL_LOADS.load(Ordering::Acquire),
                level_owner(),
                LEVEL_HOLD.loaded_level()
            ));
            // review REVIEW-SP2 N3: the capture points of a start that was held are read now, not ~4000 updates later
            // (review REVIEW-SP5 SF1: a teardown since the lift is seen here, inside the section)
            if NEMESIS_VIRTUAL_BOT_COUNT.load(Ordering::Relaxed) > 0
                && !LIVE_FLAGS_FOUND.load(Ordering::Relaxed)
                && !level_held()
            {
                discover_live_capture_points();
            }
        }
        if LEVEL_HOLD.mark_live(level, live) {
            crate::host::log_line(&format!(
                r#"{{"ev":"level_live","generation":{level},"level_loads":{},"owner":"{:#x}","map":"{}","why":"{}"}}"#,
                LEVEL_LOADS.load(Ordering::Acquire),
                level_owner(),
                current_map_slug(),
                if gate { "spawn_gate_open" } else { "human_joined" }
            ));
        }
    }

    /// Drops every vehicle, seat, gun and kit pointer of the old level (the bots' own per-player state goes with
    /// the bots, `purge_bot_state`).
    fn purge_level_caches(key: u32) {
        fn clear_map<K, V>(m: &Mutex<BTreeMap<K, V>>) -> usize {
            m.lock().map_or(0, |mut g| std::mem::take(&mut *g).len())
        }
        let mut n = 0;
        n += clear_map(&GUNS);
        n += clear_map(&GUN_IDS);
        n += clear_map(&SEAT_CACHE);
        n += clear_map(&SEAT_DRIVERS);
        n += clear_map(&TURRET_RIGS);
        n += clear_map(&TURRET_AIM);
        n += clear_map(&VEHICLE_GUNS);
        n += clear_map(&GUN_SHOTS);
        n += clear_map(&CRAFT_MOTION);
        n += clear_map(&CRAFT_CREW);
        n += clear_map(&AIR_LOGS);
        n += clear_map(&TAKEOVER_LAST);
        n += clear_map(&TAKEOVER_ALIVE_SINCE);
        if let Ok(mut g) = GUNS_FORCE_LOG.lock() {
            n += std::mem::take(&mut *g).len();
        }
        if let Ok(mut g) = PLANNER_VEHICLES.lock() {
            n += std::mem::take(&mut *g).len();
        }
        if let Ok(mut g) = HUMAN_INTENT.lock() {
            *g = None;
        }
        if let Ok(mut g) = LCVP_WATCH.lock() {
            *g = None;
        }
        HUMAN_HELD_VEHICLE.store(0, Ordering::Release);
        for row in &CACHED_TEAM_KITS {
            for k in row {
                k.store(0, Ordering::Release);
            }
        }
        let vehicles = FRAME_BATCHER
            .lock()
            .ok()
            .and_then(|mut g| g.as_mut().map(|b| b.tracker_mut().new_level()))
            .unwrap_or(0);
        crate::host::log_line(&format!(
            r#"{{"ev":"stale_ptr","kind":"level_purge","level_key":{key},"generation":{},"cache_entries":{n},"vehicles_gone":{vehicles}}}"#,
            level_generation()
        ));
    }

    /// Moves the poller to the current level generation (STALE-PTR-1) and logs when that dropped an old level's state.
    /// Round REVIEW-SP1 SF1: the order stop and the order sequences follow the level load (`level_load_key`), the
    /// pointers (players, order targets) the generation.
    fn poller_on_level(poller: &mut SquadPoller, level: crate::bot_squads::LevelGen) {
        let from = poller.level();
        let load = level_load_key();
        if poller.on_level(level, load) {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_cmd","kind":"squad_level","from":{from},"generation":{level},"level_key":{load},"orders_stopped":{}}}"#,
                poller.orders_stopped()
            ));
        }
    }
    /// The level hold's lift count the squad poller last saw (`LevelHold::lifts`).
    static SQUAD_LIFTS_SEEN: AtomicU32 = AtomicU32::new(0);

    /// The bots' game-call section of the server player update (`LevelHold::enter_calls`, review REVIEW-SP4 SF2):
    /// squad orders and scans, team balance joins and leaves, spawns, name checks, soldier and seat reads and
    /// capture-point discovery all run inside it and check `level_held()` after it began; a teardown on another
    /// thread waits for the section under way when it began. Dropping it ends the section (one level of it: a nested
    /// entry, review REVIEW-SP5 NIT5, keeps the outer one).
    struct GameCallSection;

    impl GameCallSection {
        fn enter() -> Self {
            LEVEL_HOLD.enter_calls(lock_diag::tid().max(1));
            Self
        }
    }

    impl Drop for GameCallSection {
        fn drop(&mut self) {
            LEVEL_HOLD.leave_calls();
        }
    }
    /// The last batcher frame the squads were synced on.
    static SQUAD_SYNC_FRAME: AtomicU32 = AtomicU32::new(0);
    /// Squads sync every this many batcher frames (about 1 s).
    const SQUAD_SYNC_EVERY: u64 = 30;

    /// Live game memory: SEH-guarded reads.
    struct LiveMemory;

    impl GameMemory for LiveMemory {
        fn read_u32(&self, addr: usize) -> Option<u32> {
            guarded_u32(addr)
        }

        fn read_u8(&self, addr: usize) -> Option<u8> {
            guarded_u8(addr)
        }
    }

    /// The game's squad calls, SEH-guarded: the capped join 0x54F430 (cdecl: player, squad, 1, 0) and make leader
    /// 0x548E60 (thiscall on the player: leader 1, private 0).
    struct LiveSquadCalls;

    impl SquadCalls for LiveSquadCalls {
        fn join_squad(&mut self, player: usize, squad: u8) -> bool {
            if !crate::ptr::is_user_ptr(player) {
                return false;
            }
            type JoinFn = unsafe extern "C" fn(usize, u32, u32, u32) -> u32;
            let join: JoinFn = unsafe { std::mem::transmute(crate::bot_squads::SQUAD_JOIN_FN) };
            crate::host::seh::call(
                || {
                    let _ = unsafe { join(player, u32::from(squad), 1, 0) };
                    1
                },
                None,
            )
            .unwrap_or(0)
                != 0
        }

        fn make_leader(&mut self, player: usize) -> bool {
            if !crate::ptr::is_user_ptr(player) {
                return false;
            }
            type LeaderFn = unsafe extern "fastcall" fn(usize, *mut c_void, u32, u32);
            let lead: LeaderFn = unsafe { std::mem::transmute(crate::bot_squads::SQUAD_SET_LEADER_FN) };
            crate::host::seh::call(
                || {
                    unsafe { lead(player, std::ptr::null_mut(), 1, 0) };
                    1
                },
                None,
            )
            .unwrap_or(0)
                != 0
        }

        /// 0x659400 with `leader` as the sender, both spot vectors empty, request type 0 and `target`: the server's
        /// own order path for a squad leader (the callee pops 0x6C bytes: 4 + 0x30 + 0x30 + 4 + 4; ecx unused).
        /// An empty fixed vector is begin = end = capacity = 0 (the handler only walks [begin, end) and frees
        /// nothing), so no buffer of ours is ever touched.
        fn place_order(&mut self, leader: usize, target: usize) -> bool {
            if !crate::ptr::is_user_ptr(leader) || !crate::ptr::is_user_ptr(target) {
                return false;
            }
            #[rustfmt::skip]
            type OrderFn = unsafe extern "stdcall" fn(
                u32,
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
                u32,
                u32,
            );
            let handler: OrderFn = unsafe { std::mem::transmute(crate::bot_squads::ORDER_HANDLER_FN) };
            let (l, t) = (leader as u32, target as u32);
            crate::host::seh::call(
                || {
                    #[rustfmt::skip]
                    unsafe {
                        handler(
                            l,
                            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                            0,
                            t,
                        )
                    };
                    1
                },
                None,
            )
            .unwrap_or(0)
                != 0
        }

        /// What 0x659400 does for each enemy in its spot vector: 0x6B6A10(spotter, 2) on the enemy's controllables
        /// (player vtable +0x2C, then +0x30 when it is another one); only across teams.
        fn spot(&mut self, spotter: usize, enemy: usize) -> bool {
            if !crate::ptr::is_user_ptr(spotter) || !crate::ptr::is_user_ptr(enemy) {
                return false;
            }
            let (Some(st), Some(et)) = (
                guarded_u32(spotter + crate::bot_squads::PLAYER_TEAM_OFFSET),
                guarded_u32(enemy + crate::bot_squads::PLAYER_TEAM_OFFSET),
            ) else {
                return false;
            };
            if st == et {
                return false;
            }
            type SpotFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize, u32);
            let spot_fn: SpotFn = unsafe { std::mem::transmute(crate::bot_squads::SPOT_FN) };
            let ctrls = player_controllables(enemy);
            let mut any = false;
            for (i, &c) in ctrls.iter().enumerate() {
                if c == 0 || (i == 1 && c == ctrls[0]) {
                    continue;
                }
                any |= crate::host::seh::call(
                    || {
                        unsafe { spot_fn(c, std::ptr::null_mut(), spotter, crate::bot_squads::SPOT_KIND_ACTIVE) };
                        1
                    },
                    None,
                )
                .unwrap_or(0)
                    != 0;
            }
            any
        }
    }

    /// A player's controllables (player vtable +0x2C and +0x30, thiscall, no args), SEH-guarded; 0 for none.
    fn player_controllables(player: usize) -> [usize; 2] {
        let mut out = [0usize; 2];
        // STALE-PTR-1: the vtable and its slots must be the game's (a freed player's words are called otherwise).
        // REVIEW-SP1 SF2: exactly ServerPlayer's vtable (every player the poller holds is a server player, bots too:
        // their seats are read through the same check); any other first word is not a live server player.
        let Some(vt) = guarded_u32(player)
            .filter(|&v| v == SERVER_PLAYER_VTABLE && crate::ptr::is_game_vtable(v as usize))
            .map(|v| v as usize)
        else {
            return out;
        };
        for (slot, o) in crate::bot_squads::PLAYER_CONTROLLABLE_VSLOTS.iter().zip(out.iter_mut()) {
            let Some(f) = guarded_u32(vt + slot).map(|f| f as usize) else {
                continue;
            };
            if !crate::ptr::is_game_code(f) {
                continue;
            }
            type GetFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
            let get: GetFn = unsafe { std::mem::transmute(f) };
            let mut got = 0usize;
            let _ = crate::host::seh::call(
                || {
                    got = unsafe { get(player, std::ptr::null_mut()) };
                    1
                },
                None,
            );
            *o = if crate::ptr::is_user_ptr(got) { got } else { 0 };
        }
        out
    }

    /// Round STALE-PTR-1: registers this level's capture points as order targets (zone = index + 1, a team's own
    /// base point excluded, none in Squad Deathmatch: the same rule as [`discover_live_capture_points`], without its
    /// objective side effects). Runs from [`squad_tick`] while the poller has no target on the current generation,
    /// so a new generation, also one without a level load (a round end, a respawn's stats finalize), gets its
    /// targets from the live level and never keeps a freed one. Returns how many it registered.
    fn scan_squad_targets(poller: &mut SquadPoller, level: crate::bot_squads::LevelGen) -> usize {
        if read_live_mode().kind() == Some(crate::mode_state::ModeKind::SquadDeathmatch) {
            return 0;
        }
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        type CreateIterFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize, usize);
        type IterNextFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let create_iter: CreateIterFn = unsafe { std::mem::transmute(ENTITY_MGR_CREATE_ITER) };
        let iter_next: IterNextFn = unsafe { std::mem::transmute(ENTITY_ITER_NEXT) };
        let mut points: Vec<(u32, usize)> = Vec::new();
        let mut iter_buf = [0u32; 8];
        let _ = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if !crate::ptr::is_user_ptr(ctx) {
                    return 1;
                }
                let level_obj = unsafe { *((ctx + 0x04) as *const usize) };
                if !crate::ptr::is_user_ptr(level_obj) {
                    return 1;
                }
                let ent_mgr = unsafe { *((level_obj + 0x04) as *const usize) };
                if !crate::ptr::is_user_ptr(ent_mgr) {
                    return 1;
                }
                unsafe {
                    create_iter(
                        ent_mgr,
                        std::ptr::null_mut(),
                        iter_buf.as_mut_ptr() as usize,
                        CAPTURE_POINT_TYPEINFO,
                    );
                }
                for idx in 0..32u32 {
                    let cp = unsafe { iter_next(iter_buf.as_mut_ptr() as usize, std::ptr::null_mut()) };
                    if !crate::ptr::is_user_ptr(cp) {
                        break;
                    }
                    points.push((idx, cp));
                }
                1
            },
            None,
        );
        let side = |v: Option<u32>| v.and_then(|t| u16::try_from(t).ok()).filter(|t| (1..=4).contains(t));
        let mut n = 0;
        for (idx, cp) in points {
            let Some(pos_fb) = read_entity_pos_fb(cp) else {
                continue;
            };
            let data = guarded_u32(cp + 0x0C).unwrap_or(0) as usize;
            if crate::ptr::is_user_ptr(data) {
                let initial = side(guarded_u32(data + 0x120));
                if initial.is_some() && initial == side(guarded_u32(data + 0x84)) {
                    continue;
                }
            }
            if poller.set_target(cp as u32, idx + 1, pos_fb, level) {
                n += 1;
            }
        }
        n
    }

    /// About once a second: the polled squads go to nemesis, its joins and leaders go into the game, bot leaders'
    /// orders are logged (`bot_cmd` lines for BOT-13's runner; placing them in the game waits for R1), and squad
    /// orders the game shows (a human leader's, or a bot's echo) come back to nemesis.
    fn squad_tick(adapter: &mut OpforNemesisAdapter, frame: u64) {
        if frame == 0 || !frame.is_multiple_of(SQUAD_SYNC_EVERY) {
            return;
        }
        if SQUAD_SYNC_FRAME.swap(frame as u32, Ordering::Relaxed) == frame as u32 {
            return;
        }
        let Ok(mut g) = SQUAD_POLLER.try_lock() else {
            return;
        };
        let Some(poller) = g.as_mut() else {
            return;
        };
        // STALE-PTR-1: nothing of an older level generation is used (its entities and players may be freed)
        let level = level_generation();
        poller_on_level(poller, level);
        // STALE-PTR-2: from a level's teardown until a new one is loaded and live, no scan, squad call or order
        // reaches the game (MERGE-RES F1: an order in that window faulted in 0x659400 on the dying level's capture
        // point). This runs inside the player update's game-call section: a teardown on another thread waits for it
        // to end (`LevelHold::drain`, review REVIEW-SP4 SF2).
        if level_held() {
            poller.end_poll();
            return;
        }
        // nothing read before or during a hold is used after it
        let lifts = LEVEL_HOLD.lifts();
        if SQUAD_LIFTS_SEEN.swap(lifts, Ordering::Relaxed) != lifts {
            poller.drop_targets();
        }
        if poller.wants_target_scan() {
            let n = scan_squad_targets(poller, level);
            if n > 0 {
                crate::host::log_line(&format!(
                    r#"{{"ev":"bot_cmd","kind":"targets","generation":{level},"n":{n}}}"#
                ));
            }
        }
        // REVIEW-SP1 N3: right after a reset the poller holds only the players observed since; a sync on that partial
        // roster would read the rest as gone. Wait for one whole poll period.
        if !poller.roster_complete() {
            poller.end_poll();
            return;
        }
        let now_s = adapter.manager().clock_s();
        let actions = adapter.sync_squads(poller, now_s);
        let profile = active_command_profile();
        BOT_SPOT_INPUT.store(profile.spots, Ordering::Relaxed);
        // a teardown since the section began (held) stops the orders now; its free waits for this section to end
        if level_held() {
            poller.end_poll();
            return;
        }
        for e in poller.execute(&actions, &mut LiveSquadCalls, profile, level) {
            crate::host::log_line(&crate::bot_squads::bot_cmd_json(&e, now_s));
        }
        if poller.take_orders_stopped() {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"orders_stopped","generation":{level},"why":"call_failed: the order handler 0x659400 faulted; no squad orders until the next level"}}"#
            ));
        }
        // Round BOT-11-14: the bots' spots / requests / claims, shown per the era's command profile; then the spots
        // the game shows (humans', auto-spot, the bots' own) go back to the spotted players' enemies.
        let comms = adapter.take_comms();
        let done = poller.execute_comms(&comms, &mut LiveSquadCalls, profile, |a| adapter.pid_of_agent(a));
        for e in done {
            crate::host::log_line(&crate::bot_squads::bot_cmd_json(&e, now_s));
        }
        let shown = poller.spots_shown(&LiveMemory, player_controllables);
        for &(team, pid) in &shown {
            adapter.observe_game_spot(team, pid);
        }
        if !shown.is_empty() && frame.is_multiple_of(SQUAD_SYNC_EVERY * 10) {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"spots_seen","n":{}}}"#,
                shown.len()
            ));
        }
        for o in poller.new_orders(&LiveMemory) {
            let verdict = adapter.observe_squad_order(&o, now_s);
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"order_seen","team":{},"squad":{},"leader":{},"zone":{},"attack":{},"seq":{},"verdict":"{verdict:?}"}}"#,
                o.team,
                o.squad,
                o.leader,
                o.zone,
                o.kind == nemesis_ai::OrderKind::Attack,
                o.seq,
            ));
        }
        poller.end_poll();
    }

    /// Per-server-frame hook on `ServerPlayer::update(float dt)` (`0x0057_8960`).
    /// Completely bypassed on Singleplayer (`start_type == 3 | 4`).
    unsafe extern "cdecl" fn on_server_player_update(player: usize, dt_bits: u32, _ret_addr: usize) {
        if is_singleplayer_session() || !NEMESIS_AI_ACTIVE.load(Ordering::Relaxed) {
            return;
        }
        let dt = f32::from_bits(dt_bits);
        SERVER_THREAD_ID.store(lock_diag::tid(), Ordering::Relaxed);
        // STALE-PTR-2 (reviews REVIEW-SP4 SF2, REVIEW-SP5 SF1/SF4): from here on every game call checks `level_held()`
        // inside this section (the hold's own tick and its capture-point read, the spawn gate, team balance, name
        // checks, the soldier reads `call_player_soldier` / `read_soldier_health`, the seat takeover and seat guns,
        // squad orders, spawns); a level teardown on another thread waits (bounded) for the section under way.
        let _calls = GameCallSection::enter();
        // STALE-PTR-1: an old level's engine pointers go before anything of this frame uses them
        stale_pointer_tick();

        // Round BOT-JOIN-1: the bots join one by one once the human is placed and leave when a team holds too many
        // (`crate::team_balance`), through the engine's own join and leave paths.
        let want_bots = NEMESIS_VIRTUAL_BOT_COUNT.load(Ordering::Relaxed);
        if want_bots > 0 {
            team_balance_tick(player);
        }
        // BOT-NAMES: about every 60 s, check that each virtual bot's OnlineIdentity still carries its
        // name (the scoreboard rows print it) and put it back if anything cleared it.
        if want_bots > 0
            && NAME_CHECK_TICKS.fetch_add(1, Ordering::Relaxed) % 24_000 == 23_999
            && bots_verified_on_level()
            && !level_held()
        {
            check_bot_names();
        }
        // cw13-live: retry the capture points about every 10 s (server ticks of all players) until live ones exist.
        if want_bots > 0
            && !LIVE_FLAGS_FOUND.load(Ordering::Relaxed)
            && REDISCOVER_TICKS.fetch_add(1, Ordering::Relaxed) % 4000 == 3999
            && !level_held()
        {
            discover_live_capture_points();
        }

        // review S1: a bot whose leave faulted is never driven again (it stays a bot for every human test)
        if QUARANTINED.try_lock().is_ok_and(|q| q.contains(&player)) {
            return;
        }
        let Some(ps) = read_player_snapshot(player) else {
            return;
        };
        super::SERVER_PLAYER_UPDATE_S.store(super::update_clock_s().to_bits(), Ordering::Relaxed);
        let human = !ps.is_ai && !VIRTUAL_BOT_PLAYERS.try_lock().is_ok_and(|s| s.contains(&player));
        if let Ok(mut g) = SQUAD_POLLER.try_lock() {
            let poller = g.get_or_insert_with(SquadPoller::new);
            poller_on_level(poller, level_generation());
            poller.observe(&LiveMemory, player, ps.pid, human);
        }
        let is_virtual_bot = VIRTUAL_BOT_PLAYERS.try_lock().is_ok_and(|s| s.contains(&player));
        // Round SIM-6: the aim the game holds before this update's command (only with `[dev] host_contract`).
        let contract_yaw = contract_yaw_read(player, &ps, is_virtual_bot);
        if human && SEAT_TAKEOVER.load(Ordering::Relaxed) {
            human_seat_takeover(player, &ps);
        }
        // EXIT-CRASH-FIX: the spawn gate's human is a player the bot set is known not to hold (a busy lock is not a
        // human), and its team is the engine's (`+ 0xA8`), not the requested one. EXIT-CRASH-FIX-2: kept with the
        // level generation it was read on (the generation is read first: a level load in between leaves the value
        // on the old level, where it no longer counts).
        // EXIT-CRASH-FIX-2 (review SF3): without the level-load detour, a new non-zero spawn holder is a new level.
        if !LEVEL_HOOK_INSTALLED.load(Ordering::Relaxed) {
            let (holder, _) = server_context_ptrs();
            if HOLDER_FALLBACK.try_lock().is_ok_and(|mut f| f.changed(holder)) {
                bump_level_generation("holder fallback, the level-load hook is missing", false, 0);
            }
        }
        if !ps.is_ai && VIRTUAL_BOT_PLAYERS.try_lock().is_ok_and(|s| !s.contains(&player)) {
            let level = level_generation();
            let raw = guarded_u32(player.wrapping_add(PLAYER_TEAM_OFFSET)).unwrap_or(0);
            // review EXIT-CRASH-FIX-2b S1: a different soldier on this level is a fresh join too (a restart may swap
            // it within one update, never read dead). Only this update writes HUMAN_SOLDIER.
            let soldier = if ps.alive {
                call_player_soldier(player) as u32
            } else {
                0
            };
            // review EXIT-CRASH-FIX-2c F2: one human per generation; another such player restarts the record
            let me = (u64::from(level) << 32) | u64::from(player as u32);
            let same_player = HUMAN_PLAYER.swap(me, Ordering::AcqRel) == me;
            let (kept, new_soldier) = if same_player {
                crate::bot_squads::observe_soldier(HUMAN_SOLDIER.load(Ordering::Acquire), level, soldier)
            } else {
                // the first read of this player on this generation: its soldier is not "new"
                crate::bot_squads::observe_soldier(u64::from(level) << 32, level, soldier)
            };
            HUMAN_SOLDIER.store(kept, Ordering::Release);
            HUMAN_ENGINE_TEAM.store(crate::bot_squads::pack_human_team(level, raw), Ordering::Release);
            let _ = HUMAN_LEVEL_FLAGS.try_update(Ordering::AcqRel, Ordering::Acquire, |f| {
                Some(crate::bot_squads::observe_human(f, level, raw, ps.alive, new_soldier))
            });
        }
        if human {
            human_vehicle_intent(&ps);
            human_team_test_aid(player, &ps);
            human_trace(&ps);
            human_shot_trace(player, &ps);
        }

        // Track per-match alive ticks & deaths for persistent BotRoster stats, and resolve kit.
        let mut preferred_kit = ps.pid;
        if is_virtual_bot
            && let Ok(mut bg) = ACTIVE_MATCH_BOTS.try_lock()
            && let Some(bot) = bg.get_mut(&player)
        {
            // BC1-BOT-02: the era's kit table, read at spawn time (the mode table is live by then); BFBC2's map for
            // every era but BFBC1
            preferred_kit = crate::bot_roster::kit_index_for_role(bot.preferred_role, active_kit_count());
            if ps.alive {
                bot.ticks_alive = bot.ticks_alive.saturating_add(1);
            } else if bot.prev_alive {
                bot.deaths_observed = bot.deaths_observed.saturating_add(1);
            }
            bot.prev_alive = ps.alive;
        }

        // If a virtual bot is dead/unspawned, trigger a normal MP spawn at its team's spawn entity
        // (rate-limited to once every 90 ticks ≈ 3 seconds).
        // EXIT-CRASH-FIX: not before the human's team join, and never again on a level where a spawn faulted. The
        // gate is asked only when the bot's cooldown is due (EXIT-CRASH-FIX-2: not every tick for every dead bot); a
        // closed gate re-asks after 15 ticks (~0.5 s) instead of costing the bot a whole 90-tick cooldown.
        // BOT-JOIN-1: and not before the level's start hold ends, the bot's deploy screen time or its respawn delay
        // (`crate::team_balance`, DICE's 15 s each; the balance sees every bot's life each tick).
        let may_deploy = is_virtual_bot && balance_may_deploy(player, ps.alive);
        if may_deploy && !ps.alive && crate::bot_squads::is_playing_team(ps.team_id) {
            let due = if let Ok(mut cd) = SPAWN_COOLDOWN_TICKS.try_lock() {
                let c = cd.entry(player).or_insert(0);
                if *c == 0 {
                    true
                } else {
                    *c -= 1;
                    false
                }
            } else {
                false
            };
            if due {
                let go = spawn_gate_allows();
                if let Ok(mut cd) = SPAWN_COOLDOWN_TICKS.try_lock() {
                    cd.insert(player, if go { 90 } else { 15 });
                }
                if go {
                    let _ = try_spawn_virtual_bot(player, ps.team_id, preferred_kit);
                }
            }
        }

        probe_log(|| {
            let p = ps.pos_fb.unwrap_or([0.0; 3]);
            format!(
                "ais_rest2: srv_upd pid={} vbot={} ai={} team={} alive={} dom={:?} pos=({:.1},{:.1},{:.1}) dt={dt:.4}",
                ps.pid,
                u8::from(is_virtual_bot),
                u8::from(ps.is_ai),
                ps.team_id,
                u8::from(ps.alive),
                ps.domain,
                p[0],
                p[1],
                p[2],
            )
        });

        // The bot's weapons as the game keeps them (round BOT-40): the magazine Nemesis fires and reloads by, the
        // sidearm switch and the combat log's shots.
        let weapons = if is_virtual_bot && ps.alive && !ps.in_vehicle {
            crate::weapon_state::read_soldier_weapons(&LiveMemory, call_player_soldier(player))
        } else {
            None
        };
        // BOT-42: deaths drop kit bags (`crate::scavenge`); each bot's primary is checked once a life.
        if let Ok(mut g) = SCAVENGE.try_lock() {
            g.get_or_insert_with(Default::default)
                .observe(seat_clock_s(), ps.pid, ps.alive, ps.pos_fb);
        }
        if is_virtual_bot {
            primary_check(player, &ps);
        }
        let mut aim_target: Option<(u32, f32)> = None;
        // BOT-45b: a seat's own guns (their magazine is the bot's reading; their shots are counted).
        let seat_guns = if is_virtual_bot { seat_gun_step(&ps) } else { None };
        let seat_class = if ps.alive && ps.in_vehicle {
            let info = ps.seat.and_then(|(v, s)| cached_seat_info(v, s));
            crate::bot_seats::seat_target_class(info.as_ref(), ps.domain)
        } else {
            None
        };
        let health = if ps.alive && !ps.in_vehicle {
            read_soldier_health(call_player_soldier(player))
        } else {
            None
        };
        let mut contract_frame = None;
        let maybe_out = if let (Ok(mut batcher_guard), Ok(mut adapter_guard)) =
            (FRAME_BATCHER.try_lock(), GLOBAL_ADAPTER.try_lock())
            && let (Some(batcher), Some(adapter)) = (batcher_guard.as_mut(), adapter_guard.as_mut())
        {
            super::lock_diag::held(1);
            refresh_mode(batcher, adapter);
            // What every seated soldier is to the other side, bots and humans alike (round BOT-TARGET-DOMAIN-2: the
            // seat's DICE data, `crate::bot_seats::seat_target_class`; an open seat is a rifleman's target).
            if crate::bot_squads::is_playing_team(ps.team_id) {
                adapter.set_seat_class(ps.pid, seat_class);
            }
            if is_virtual_bot {
                let armed = seat_guns.as_ref().is_some_and(|g| g.armed);
                adapter.set_weapon_reading(
                    ps.pid,
                    if armed {
                        seat_guns.as_ref().and_then(|g| g.reading)
                    } else {
                        weapons
                            .as_ref()
                            .and_then(crate::weapon_state::SoldierWeapons::reading_in_hand)
                    },
                );
                adapter.set_seat_gun(ps.pid, armed);
                // Round BOT-TARGET-DOMAIN(-2): its launcher's rounds, its kit's and seat's DICE AI data, its mines.
                adapter.set_launcher_rounds(ps.pid, weapons.as_ref().and_then(crate::weapon_state::launcher_rounds));
                adapter.set_kit_arms(ps.pid, weapons.as_ref().and_then(crate::weapon_state::kit_arms));
                adapter.set_mine_rounds(ps.pid, weapons.as_ref().and_then(crate::weapon_state::mine_rounds));
                adapter.set_seat_arms(ps.pid, seat_guns.as_ref().and_then(|g| g.arms));
                if ps.alive
                    && COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) > 0
                    && let Some(line) = adapter.target_line(ps.pid, seat_clock_s())
                {
                    crate::host::log_line(&line);
                }
                if ps.alive
                    && ps.in_vehicle
                    && let Some(line) = adapter.overwatch_line(ps.pid, seat_clock_s())
                {
                    crate::host::log_line(&line);
                }
                let st = adapter.combat_state(ps.pid);
                aim_target = st
                    .and_then(|st| st.threat)
                    .map(|(t, d)| (t, batcher.distance_between(ps.pid, t).unwrap_or(d)));
                if let Ok(mut seen) = super::HUMAN_SIGHTS.try_lock()
                    && let Some(line) = super::first_human_sight(
                        &mut seen,
                        ps.pid,
                        ps.alive,
                        st,
                        |h| batcher.is_human(h),
                        |h| batcher.distance_between(ps.pid, h),
                        seat_clock_s(),
                    )
                {
                    crate::host::log_line(&line);
                }
            }
            let out = batcher.observe_and_maybe_step(
                adapter,
                ps.pid,
                ps.team_id,
                is_virtual_bot, // Virtual bots are autonomous; human players are observation-only.
                ps.alive,
                ps.in_vehicle,
                ps.domain,
                ps.role,
                ps.pos_fb,
                dt,
                LIVE_TEAM1_TICKETS.load(Ordering::Relaxed),
                LIVE_TEAM2_TICKETS.load(Ordering::Relaxed),
            );
            batcher.observe_cues(ps.pid, ps.cues);
            batcher.observe_health(ps.pid, health);
            contract_frame = Some(batcher.frames_stepped());
            if is_virtual_bot {
                seat_eye_step(adapter, &ps);
                craft_step(adapter, &ps);
                cover_step(adapter, &ps, seat_clock_s());
            }
            if CAUSEWAY_ACTIVE.load(Ordering::Relaxed) {
                causeway_after_observe(batcher, adapter, player, &ps, dt);
            }
            if human
                && ps.alive
                && !ps.in_vehicle
                && HUMAN_RIDE_REQUEST.load(Ordering::Relaxed)
                && let Some(pos) = ps.pos_fb
            {
                adapter.post_human_ride(ps.pid, ps.team_id, super::fb_to_nemesis(pos));
            }
            squad_tick(adapter, batcher.frames_stepped());
            let every = POSE_LOG_EVERY.load(Ordering::Relaxed);
            let frame = batcher.frames_stepped();
            let due = every > 0
                && POSE_LOG_LAST.try_lock().is_ok_and(|mut m| {
                    let last = m.entry(ps.pid).or_insert(0);
                    if frame >= *last + u64::from(every) || frame < *last {
                        *last = frame;
                        true
                    } else {
                        false
                    }
                });
            if due {
                let p = ps.pos_fb.unwrap_or([0.0; 3]);
                crate::host::log_line(&format!(
                    "causeway: pose frame={frame} pid={} vbot={} team={} alive={} veh={} dom={:?} pos=({:.2},{:.2},{:.2})",
                    ps.pid,
                    u8::from(is_virtual_bot),
                    ps.team_id,
                    u8::from(ps.alive),
                    u8::from(ps.in_vehicle),
                    ps.domain,
                    p[0],
                    p[1],
                    p[2],
                ));
            }
            out
        } else {
            if is_virtual_bot {
                super::lock_diag::missed(ps.pid);
            }
            None
        };

        let now = seat_clock_s();
        let mut maybe_out = maybe_out;
        if is_virtual_bot && AREA_GUARD_ON.load(Ordering::Relaxed) {
            area_guard_step(player, &ps, now, &mut maybe_out);
        }
        if is_virtual_bot {
            scavenge_step(&ps, now, weapons.as_ref(), &mut maybe_out);
        }
        if COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) > 0
            && (is_virtual_bot || crate::bot_squads::is_playing_team(ps.team_id))
        {
            let inp = match maybe_out {
                Some(BotControlOutput::DirectInput(i)) if is_virtual_bot => Some(i),
                _ => None,
            };
            combat_observe(
                player,
                &ps,
                is_virtual_bot,
                now,
                inp.as_ref(),
                weapons.as_ref(),
                aim_target,
                health,
            );
        }

        let mut contract_cmd = None;
        if is_virtual_bot && let Some(BotControlOutput::DirectInput(mut inp)) = maybe_out {
            if ps.alive && !ps.in_vehicle {
                // The launcher (round BOT-TARGET-DOMAIN) is not a gadget for the hands: its own switch.
                let want_launcher = inp.desired_slot == Some(nemesis_ai::SLOT_LAUNCHER);
                // The AT mines (round BOT-TARGET-DOMAIN-2): their own switch too.
                let want_mine = inp.desired_slot == Some(nemesis_ai::SLOT_AT_MINE);
                if want_launcher || want_mine {
                    inp.desired_slot = None;
                }
                hands_step(&mut inp, ps.pid, now);
                if let Some(w) = weapons.as_ref() {
                    let soldier = call_player_soldier(player);
                    let busy = launcher_step(&mut inp, ps.pid, now, w, soldier, want_launcher)
                        || mine_step(&mut inp, ps.pid, now, w, soldier, want_mine);
                    if !busy {
                        sidearm_step(&inp, ps.pid, now, w, call_player_soldier(player));
                    }
                }
            }
            fall_step(&mut inp, &ps, now);
            if ps.alive {
                probe_log(|| {
                    format!(
                        "ais_rest2: vbot_cmd pid={} fwd={:.2} str={:.2} yaw={:.2} fire={}",
                        ps.pid,
                        inp.move_forward,
                        inp.move_strafe,
                        inp.aim_yaw_rad,
                        u8::from(inp.fire_primary)
                    )
                });
            }
            let (bits, act, event, hold_fire) = seat_step(player, &ps, &inp);
            if hold_fire {
                // A turret fires only when it points near the bot's aim (round BOT-16).
                inp.fire_primary = false;
                inp.fire_secondary = false;
            }
            // BOT-45b: a seat's gun on `EiaAltFire` (a coaxial gun) fires with the main gun's trigger: each gun
            // reads its own input, and a seat that has one there gets it pressed too. Round BOT-TARGET-DOMAIN-2: a
            // seat whose guns' DICE data read is told which trigger by Nemesis (the gun of use), so not coupled.
            if inp.fire_primary && seat_guns.as_ref().is_some_and(|g| g.alt_fire && g.arms.is_none()) {
                inp.fire_secondary = true;
            }
            lcvp_step(&ps, &inp);
            // Round SIM-6: what this update commands (the stance before the pose button's own logic).
            contract_cmd =
                (HOST_CONTRACT_EVERY_S.load(Ordering::Relaxed) > 0).then(|| crate::host_contract::Commanded {
                    stance: if inp.prone { 2 } else { u8::from(inp.crouch) },
                    yaw: inp.aim_yaw_rad,
                    enter: match act {
                        crate::bot_seats::SeatAct::Enter { vehicle, seat } => Some((vehicle, seat)),
                        _ => None,
                    },
                    switch: match act {
                        crate::bot_seats::SeatAct::Switch { seat } => Some(seat),
                        _ => None,
                    },
                    exit: matches!(act, crate::bot_seats::SeatAct::Exit { .. }),
                    chute: inp.deploy_parachute,
                });
            if ps.alive && !ps.in_vehicle {
                pose_step(&mut inp, &ps, now);
            }
            push_virtual_player_input(player, dt, &inp, bits);
            run_seat_act(player, ps.pid, act, event);
        }
        if HOST_CONTRACT_EVERY_S.load(Ordering::Relaxed) > 0 {
            let reads = crate::host_contract::Reads {
                pid: ps.pid,
                team: ps.team_id,
                bot: is_virtual_bot,
                alive: ps.alive,
                in_vehicle: ps.in_vehicle,
                seat: ps.seat,
                seat_class: (ps.alive && ps.in_vehicle).then_some(seat_class.is_some()),
                pos: ps.pos_fb,
                pose: ps.cues.pose,
                yaw: contract_yaw,
                health,
                mag: weapons.as_ref().and_then(|w| {
                    w.reading_in_hand().map(|r| crate::host_contract::Mag {
                        slot: w.current,
                        in_mag: r.in_mag,
                        capacity: r.capacity,
                    })
                }),
            };
            contract_step(now, &reads, contract_frame, contract_cmd.as_ref());
        }
    }

    // ---- The host contract (round SIM-6, `crate::host_contract`) ----------------------------------------------

    static HOST_CONTRACT: Mutex<Option<crate::host_contract::HostContract>> = Mutex::new(None);

    /// Set: the next update starts a fresh host contract (tracks, counters and a new header line).
    static HOST_CONTRACT_RESET: AtomicBool = AtomicBool::new(false);
    /// The level (its entity owner) the host contract was last fed on.
    static HOST_CONTRACT_LEVEL: AtomicUsize = AtomicUsize::new(0);

    /// A fresh host contract for the next level (round SIM-6 review: `init_global` and a level change); taken by the
    /// next `contract_step`, so the hook path never waits on the lock.
    pub(super) fn reset_host_contract() {
        HOST_CONTRACT_RESET.store(true, Ordering::Relaxed);
    }
    /// `ServerSoldierEntity` -> its aim (`+4`: the aim yaw the movement builder `0x006A_57F0` reads; BOT-MOVE1).
    const SOLDIER_AIM_OFFSET: usize = 0x29C;

    /// A bot's aim yaw as the game holds it before this update's command; `None` unless `[dev] host_contract` is on
    /// and the bot is alive on foot.
    fn contract_yaw_read(player: usize, ps: &PlayerSnapRaw, bot: bool) -> Option<f32> {
        if !bot || !ps.alive || ps.in_vehicle || HOST_CONTRACT_EVERY_S.load(Ordering::Relaxed) == 0 {
            return None;
        }
        let soldier = call_player_soldier(player);
        if soldier < 0x1_0000 || guarded_u32(soldier) != Some(SERVER_SOLDIER_VTABLE) {
            return None;
        }
        let aim = guarded_u32(soldier.wrapping_add(SOLDIER_AIM_OFFSET))? as usize;
        if aim < 0x1_0000 {
            return None;
        }
        guarded_u32(aim.wrapping_add(4))
            .map(f32::from_bits)
            .filter(|y| y.is_finite())
    }

    /// One player update into the host contract; its line when due (the objectives and the foot mesh need the
    /// batcher and the adapter: when either is busy the line waits for the next update).
    fn contract_step(
        now: f32,
        reads: &crate::host_contract::Reads,
        frame: Option<u64>,
        cmd: Option<&crate::host_contract::Commanded>,
    ) {
        let every = HOST_CONTRACT_EVERY_S.load(Ordering::Relaxed);
        let Ok(mut g) = HOST_CONTRACT.try_lock() else {
            return;
        };
        if HOST_CONTRACT_RESET.swap(false, Ordering::Relaxed) {
            *g = None;
        }
        let hc = match g.as_mut() {
            Some(hc) => hc,
            None => {
                let hc = crate::host_contract::HostContract::new(every as f32);
                crate::host::log_line(&hc.header_line(
                    NEMESIS_VIRTUAL_BOT_COUNT.load(Ordering::Relaxed),
                    (ADAPTER_BOUNDS_MIN_FB, ADAPTER_BOUNDS_MAX_FB),
                ));
                g.insert(hc)
            }
        };
        if let Some(f) = frame {
            hc.note_frame(f, now);
        }
        hc.observe(now, reads, cmd);
        if !hc.line_due(now) {
            return;
        }
        let (Ok(bg), Ok(ag)) = (FRAME_BATCHER.try_lock(), GLOBAL_ADAPTER.try_lock()) else {
            return;
        };
        let obj = bg
            .as_ref()
            .map_or_else(|| "null".to_string(), FrameBatcher::objectives_json);
        drop(bg);
        let mut mesh = BTreeMap::new();
        if let Some(nav) = ag.as_ref().and_then(|a| a.causeway()) {
            for (pid, p) in hc.mesh_candidates() {
                let near = nav
                    .nearest_foot(fb_to_nemesis(p), crate::host_contract::MESH_SEARCH_M)
                    .map(|n| crate::host_contract::mesh_offset(p, nemesis_to_fb(n)));
                mesh.insert(pid, near);
            }
        }
        drop(ag);
        let line = hc.take_line(now, &mesh, &obj);
        drop(g);
        crate::host::log_line(&line);
    }

    // ---- Cover and stance (round BOT-44) ---------------------------------------------------------------------

    /// Each bot's cover phase as last seen alive (its `bot_cover` death line reads it: Nemesis forgets the spot
    /// once it sees the death).
    static COVER_SEEN: Mutex<BTreeMap<u32, &'static str>> = Mutex::new(BTreeMap::new());
    /// Each bot's pose button (`crate::pose_ctl`).
    static POSE_CTL: Mutex<BTreeMap<u32, crate::pose_ctl::PoseCtl>> = Mutex::new(BTreeMap::new());

    /// The cover events as `bot_cover` lines (with `[dev] bot_combat_log`), and the bot's phase for its death line.
    fn cover_step(adapter: &mut OpforNemesisAdapter, ps: &PlayerSnapRaw, now: f32) {
        let lines = adapter.cover_lines(now);
        if COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) > 0 {
            for l in &lines {
                crate::host::log_line(l);
            }
        }
        if ps.alive
            && let Ok(mut m) = COVER_SEEN.try_lock()
        {
            let phase = adapter.cover_of(ps.pid).map_or("none", |c| c.phase.name());
            m.insert(ps.pid, phase);
        }
    }

    /// The bot's phase as last seen alive.
    fn cover_seen(pid: u32) -> &'static str {
        COVER_SEEN
            .try_lock()
            .ok()
            .and_then(|m| m.get(&pid).copied())
            .unwrap_or("none")
    }

    /// The pose button from the wanted stance and the read pose (`crate::pose_ctl`).
    fn pose_step(inp: &mut FrostbiteEntryInputState, ps: &PlayerSnapRaw, now: f32) {
        if let Ok(mut m) = POSE_CTL.try_lock() {
            let c = m.entry(ps.pid).or_default();
            inp.crouch = c.step(
                inp.crouch,
                ps.cues.pose.map(|p| u8::try_from(p).unwrap_or(u8::MAX)),
                now,
            );
        }
    }

    /// The bot's pose button counters: (presses, seconds the read pose differed from the wanted one).
    fn pose_counters(pid: u32) -> Option<(u32, f32)> {
        POSE_CTL
            .try_lock()
            .ok()
            .and_then(|m| m.get(&pid).map(|c| (c.presses, c.mismatch_s)))
    }

    // ---- Aircraft and boats (round BOT-15, `crate::craft`) -----------------------------------------------------

    /// Per vehicle: its motion (velocity from successive positions).
    static CRAFT_MOTION: Mutex<BTreeMap<usize, crate::craft::Motion>> = Mutex::new(BTreeMap::new());
    /// Per vehicle: (read at, occupied seats, seats), refreshed every second.
    static CRAFT_CREW: Mutex<BTreeMap<usize, (f32, u8, u8)>> = Mutex::new(BTreeMap::new());
    /// Per piloting bot: the vehicle and its `bot_air` log state.
    static AIR_LOGS: Mutex<BTreeMap<u32, (usize, crate::craft::AirLog)>> = Mutex::new(BTreeMap::new());
    /// Landing craft releases asked for by bot drivers.
    static LCVP_WATCH: Mutex<Option<crate::craft::LcvpWatch>> = Mutex::new(None);
    /// `bot_air` periodic lines, seconds.
    const AIR_LOG_EVERY_S: f32 = 2.0;

    fn craft_crew(vehicle: usize, now: f32) -> (u8, u8) {
        let Ok(mut g) = CRAFT_CREW.try_lock() else {
            return (1, 1);
        };
        if let Some(&(t, crew, seats)) = g.get(&vehicle)
            && now - t < 1.0
        {
            return (crew, seats);
        }
        let seats = live_seats(vehicle);
        let crew = seats.iter().filter(|s| s.occupant != 0).count();
        let v = (
            u8::try_from(crew).unwrap_or(u8::MAX),
            u8::try_from(seats.len()).unwrap_or(u8::MAX),
        );
        if g.len() > 512 {
            g.clear();
        }
        g.insert(vehicle, (now, v.0, v.1));
        v
    }

    /// Hands a seated bot's craft (a helicopter, aeroplane or boat it sits in) to nemesis's pilot, and logs what a
    /// piloting bot does (`bot_air`).
    fn craft_step(adapter: &mut OpforNemesisAdapter, ps: &PlayerSnapRaw) {
        let now = seat_clock_s();
        let state = (|| {
            if !ps.alive {
                return None;
            }
            let (vehicle, _) = ps.seat?;
            let kind = crate::craft::craft_kind(ps.domain)?;
            let m = read_entity_matrix_fb(vehicle)?;
            let vel = CRAFT_MOTION.try_lock().ok().map_or(Vec3::ZERO, |mut g| {
                if g.len() > 512 {
                    g.clear();
                }
                g.entry(vehicle).or_default().sample([m[12], m[13], m[14]], now)
            });
            let (crew, seats) = craft_crew(vehicle, now);
            let landing = read_entity_name_sid(vehicle).is_some_and(|s| crate::craft::is_landing_craft(&s));
            Some((vehicle, crate::craft::craft_state(kind, &m, vel, crew, seats, landing)))
        })();
        adapter.set_craft(ps.pid, state.map(|s| s.1));
        let Ok(mut logs) = AIR_LOGS.try_lock() else {
            return;
        };
        let (Some((vehicle, st)), Some((po, flips))) = (state, adapter.pilot_output(ps.pid)) else {
            logs.remove(&ps.pid);
            if state.is_none()
                && let Ok(mut w) = LCVP_WATCH.try_lock()
            {
                w.get_or_insert_with(Default::default).left(ps.pid);
            }
            return;
        };
        let entry = logs.entry(ps.pid).or_insert((vehicle, crate::craft::AirLog::default()));
        if entry.0 != vehicle {
            *entry = (vehicle, crate::craft::AirLog::default());
        }
        for line in crate::craft::air_lines(&mut entry.1, now, ps.pid, vehicle, &st, &po, flips, AIR_LOG_EVERY_S) {
            crate::host::log_line(&line);
        }
    }

    /// A bot driving BF1943's landing craft opens its throttle: the host releases the cradle, as for the human
    /// (BF43-RE-01; the release is the host's spawner hook).
    fn lcvp_step(ps: &PlayerSnapRaw, inp: &FrostbiteEntryInputState) {
        let Some((boat, 0)) = ps.seat else {
            return;
        };
        if ps.domain != LocomotionDomain::Naval {
            return;
        }
        let throttle = inp.vehicle_throttle.abs().max(inp.move_forward.abs());
        let ask = LCVP_WATCH.try_lock().is_ok_and(|mut w| {
            w.get_or_insert_with(Default::default)
                .should_request(ps.pid, boat, true, throttle)
        });
        if !ask || !read_entity_name_sid(boat).is_some_and(|s| crate::craft::is_landing_craft(&s)) {
            return;
        }
        let Some(pos) = read_entity_pos_fb(boat) else {
            return;
        };
        let queued = crate::host::request_lcvp_release(pos);
        crate::host::log_line(&format!(
            r#"{{"ev":"bot_air","t":{:.1},"pid":{},"vehicle":"{boat:#x}","kind":"boat","event":"lcvp_release","queued":{queued},"pos":[{:.1},{:.1},{:.1}]}}"#,
            seat_clock_s(),
            ps.pid,
            pos[0],
            pos[1],
            pos[2]
        ));
    }

    // ---- Seats (round BOT-LIVE1, `crate::bot_seats`) --------------------------------------------------------

    use crate::bot_seats::{SeatAct, SeatCalls, SeatDriver, SeatEvent, SeatGoal, SeatInfo, SeatProbe, SeatView};

    /// Every virtual bot's seat state machine.
    static SEAT_DRIVERS: Mutex<BTreeMap<usize, SeatDriver>> = Mutex::new(BTreeMap::new());
    /// The level's stationary guns by engine address (from the vehicle scan).
    static GUNS: Mutex<BTreeMap<usize, GunSnap>> = Mutex::new(BTreeMap::new());
    /// Stable nemesis ids for guns, by engine address.
    static GUN_IDS: Mutex<BTreeMap<usize, u32>> = Mutex::new(BTreeMap::new());
    /// The next gun id (after `GUN_ID_BASE`; never reused in a process).
    static NEXT_GUN_ID: AtomicU32 = AtomicU32::new(0);
    /// Gun ids start here (vehicles at 0x1_0000, players far below).
    const GUN_ID_BASE: u32 = 0x0002_0000;
    /// The occupant id the planner sees on a seat DICE forbids to bots (U3), or one the vehicle's
    /// `MaxPlayersInVehicle` closes (BOT-16).
    const FORBIDDEN_SEAT_OCCUPANT: u32 = 0xFFFF;
    /// The occupant id the planner sees on the seat held for a human walking to the vehicle (BOT-16).
    const HUMAN_HOLD_OCCUPANT: u32 = 0xFFFE;
    /// The planner's vehicles this scan: address, position, team (for the humans-first hold).
    static PLANNER_VEHICLES: Mutex<Vec<PlannerVehicle>> = Mutex::new(Vec::new());
    /// One planner vehicle: address, position, team.
    type PlannerVehicle = (usize, [f32; 3], Option<u16>);
    /// The human's vehicle intent (`crate::bot_seats::HumanIntent`) and the vehicle it holds (0: none).
    static HUMAN_INTENT: Mutex<Option<crate::bot_seats::HumanIntent>> = Mutex::new(None);
    static HUMAN_HELD_VEHICLE: AtomicUsize = AtomicUsize::new(0);

    /// Humans first (BOT-16): the vehicle of the human's team (or nobody's) a human on foot walks to is held for
    /// them; the scan marks its first free human seat taken, so no bot plans it.
    fn human_vehicle_intent(ps: &PlayerSnapRaw) {
        let pos = if ps.alive && ps.seat.is_none() { ps.pos_fb } else { None };
        let vehicles: Vec<(usize, [f32; 3])> = PLANNER_VEHICLES.try_lock().map_or_else(
            |_| Vec::new(),
            |g| {
                g.iter()
                    .filter(|(_, _, t)| t.is_none_or(|t| t == ps.team_id))
                    .map(|&(v, p, _)| (v, p))
                    .collect()
            },
        );
        let Ok(mut g) = HUMAN_INTENT.try_lock() else {
            return;
        };
        let held = g
            .get_or_insert_with(Default::default)
            .step(seat_clock_s(), pos, &vehicles)
            .unwrap_or(0);
        let before = HUMAN_HELD_VEHICLE.swap(held, Ordering::Relaxed);
        if before != held {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_veh","t":{:.1},"kind":"human_hold","human":{},"vehicle":"{held:#x}"}}"#,
                seat_clock_s(),
                ps.pid
            ));
        }
    }
    /// Seat tables of the planner's vehicles (refreshed every few seconds; occupants come from the players).
    static SEAT_CACHE: Mutex<BTreeMap<usize, (u32, Vec<SeatInfo>)>> = Mutex::new(BTreeMap::new());
    /// `[dev] human_trace` (a test aid, BF43-TR2): a JSON line `{"ev":"human_shot",...}` for each shot the human
    /// fires on foot, counted from the magazine in hand (`crate::weapon_state::ShotTally`), with the slot, the
    /// magazine left, the slot's capacity and its running total, so a live test can count a weapon's shots (BF1943
    /// T5: the kit 1 rifle) instead of judging a muzzle flash in a frame.
    fn human_shot_trace(player: usize, ps: &PlayerSnapRaw) {
        static TALLY: Mutex<Option<crate::weapon_state::ShotTally>> = Mutex::new(None);
        if !HUMAN_TRACE.load(Ordering::Relaxed) {
            return;
        }
        let weapons = if ps.alive && !ps.in_vehicle {
            crate::weapon_state::read_soldier_weapons(&LiveMemory, call_player_soldier(player))
        } else {
            None
        };
        let Ok(mut g) = TALLY.try_lock() else {
            return;
        };
        let Some(shot) = g.get_or_insert_with(Default::default).step(weapons.as_ref()) else {
            return;
        };
        drop(g);
        crate::host::log_line(&format!(
            r#"{{"ev":"human_shot","t":{:.1},"pid":{},"team":{},"slot":{},"rounds":{},"in_mag":{},"capacity":{},"total":{}}}"#,
            super::update_clock_s(),
            ps.pid,
            ps.team_id,
            shot.slot,
            shot.rounds,
            shot.in_mag,
            shot.capacity.map_or(-1, i64::from),
            shot.total
        ));
    }

    /// `[dev] human_trace` (a test aid, BF43-FIX-15): JSON lines `{"ev":"human",...}` when the human spawns or
    /// dies, when their seat changes (vehicle address and seat index), and every 5 s, with team and position, so a
    /// live test can measure where a team spawns and what an LCVP exit does.
    fn human_trace(ps: &PlayerSnapRaw) {
        /// The last trace: alive, the seat (vehicle, index), the time of the last periodic line.
        type Last = (bool, Option<(usize, u8)>, f32);
        static LAST: Mutex<Option<Last>> = Mutex::new(None);
        if !HUMAN_TRACE.load(Ordering::Relaxed) {
            return;
        }
        let now = super::update_clock_s();
        let Ok(mut last) = LAST.try_lock() else {
            return;
        };
        let kind = match *last {
            None => "first",
            Some((alive, _, _)) if alive != ps.alive => {
                if ps.alive {
                    "spawn"
                } else {
                    "death"
                }
            }
            Some((_, seat, _)) if seat != ps.seat => "seat",
            Some((_, _, t)) if now - t >= 5.0 => "tick",
            _ => return,
        };
        *last = Some((ps.alive, ps.seat, now));
        drop(last);
        let pos = ps.pos_fb.map_or_else(
            || "null".to_owned(),
            |p| format!("[{:.1},{:.1},{:.1}]", p[0], p[1], p[2]),
        );
        let seat = ps.seat.map_or_else(
            || "null".to_owned(),
            |(v, i)| format!("{{\"vehicle\":\"{v:#x}\",\"seat\":{i}}}"),
        );
        crate::host::log_line(&format!(
            r#"{{"ev":"human","t":{now:.1},"kind":"{kind}","pid":{},"team":{},"alive":{},"in_vehicle":{},"seat":{seat},"pos":{pos}}}"#,
            ps.pid, ps.team_id, ps.alive, ps.in_vehicle
        ));
    }

    /// `[dev] human_team` (a test aid, BF43-FIX-15): before the server's auto team join, the human's requested team
    /// (`ServerPlayer + 0x140`) is set to the asked one; the join (0x573FC0) takes a requested team over its own
    /// choice (the smaller team, the lower one on a tie) while the player has none, and joins it through the
    /// engine's own path (0x56D980). The first live train called the bots' team setter (0x532F60) on a human who
    /// already had a team instead: it faulted every time.
    fn human_team_test_aid(player: usize, ps: &PlayerSnapRaw) {
        static LOGGED: AtomicU32 = AtomicU32::new(0);
        let want = HUMAN_TEAM.load(Ordering::Relaxed);
        if want == 0 || u32::from(ps.team_id) == want {
            return;
        }
        let at = player.wrapping_add(PLAYER_REQUESTED_TEAM_OFFSET);
        let outcome = if ps.team_id != 0 {
            "too late: the auto team join already ran"
        } else if guarded_u32(at) == Some(want) {
            return;
        } else if crate::host::seh::call(
            || {
                unsafe { *(at as *mut u32) = want };
                1
            },
            None,
        )
        .is_ok()
        {
            "requested"
        } else {
            "faulted"
        };
        if LOGGED.fetch_add(1, Ordering::Relaxed) < 4 {
            crate::host::log_line(&format!(
                "opfor_nemesis: [dev] human_team: human pid={} team {} -> {want}: {outcome}",
                ps.pid, ps.team_id
            ));
        }
    }

    /// Per human: the last takeover attempt (seconds).
    static TAKEOVER_LAST: Mutex<BTreeMap<usize, f32>> = Mutex::new(BTreeMap::new());
    /// Per human: alive since (seconds), for the takeover test aid.
    static TAKEOVER_ALIVE_SINCE: Mutex<BTreeMap<usize, f32>> = Mutex::new(BTreeMap::new());

    #[derive(Clone, Debug)]
    struct GunSnap {
        id: u32,
        pos_fb: [f32; 3],
        matrix: [f32; 16],
        team: Option<u16>,
        occupant_pid: Option<u32>,
        usable: bool,
    }

    fn seat_clock_s() -> f32 {
        static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        T0.get_or_init(std::time::Instant::now).elapsed().as_secs_f32()
    }

    fn live_seats(vehicle: usize) -> Vec<SeatInfo> {
        crate::bot_seats::read_seats(&LiveMemory, &crate::bot_seats::live::LiveSeats, vehicle)
    }

    /// The engine address of a vehicle or gun nemesis names.
    fn vehicle_ptr(e: EntityId) -> Option<usize> {
        // STALE-PTR-1: only a gun of the current scan (GUN_IDS keeps every gun ever seen on the level, destroyed
        // ones too)
        if let Ok(g) = GUNS.try_lock()
            && let Some((&ptr, _)) = g.iter().find(|(_, s)| s.id == e.index())
        {
            return Some(ptr);
        }
        FRAME_BATCHER.try_lock().ok()?.as_mut()?.tracker_mut().ptr_of(e)
    }

    /// Per (vehicle, seat): the turret rig (`crate::turret`), refreshed every few seconds.
    static TURRET_RIGS: Mutex<BTreeMap<(usize, u8), TurretRigEntry>> = Mutex::new(BTreeMap::new());
    /// One turret rig entry: when it was read, the rig, and whether it is valid.
    type TurretRigEntry = (f32, crate::turret::Rig, bool);
    /// Per bot: (vehicle, seat, its aim loops).
    static TURRET_AIM: Mutex<BTreeMap<usize, (usize, u8, crate::turret::TurretAim, u32)>> = Mutex::new(BTreeMap::new());

    /// The seat's turret rig: the seat component's block, its rotation children, the seat's own (logged once).
    fn turret_rig(vehicle: usize, seat_no: u8) -> crate::turret::Rig {
        let now = seat_clock_s();
        if let Ok(g) = TURRET_RIGS.try_lock()
            && let Some(&(t, rig, _)) = g.get(&(vehicle, seat_no))
            && now - t < 10.0
        {
            return rig;
        }
        let seat_ptr = guarded_u32(vehicle + crate::bot_seats::VEHICLE_SEATS_BEGIN)
            .map(|b| b as usize + 4 * usize::from(seat_no))
            .and_then(guarded_u32)
            .map(|p| p as usize)
            .filter(|&p| crate::ptr::is_user_ptr(p));
        let rig = seat_ptr.and_then(|seat| {
            let b = crate::turret::read_block(&LiveMemory, seat)?;
            let rotors = crate::turret::rotors(&LiveMemory, &b);
            // Every seat's component index (by seat number), so a seat's rig leaves the others' guns alone.
            let seats = live_seats(vehicle);
            let mut seat_comps =
                vec![crate::turret::NO_PARENT; seats.iter().map(|s| usize::from(s.index) + 1).max().unwrap_or(0)];
            for s in &seats {
                if let Some(c) = guarded_u8(s.ptr + crate::turret::COMPONENT_INDEX) {
                    seat_comps[usize::from(s.index)] = c;
                }
            }
            Some((
                crate::turret::rig_for_seat(&b.parents, &rotors, &seat_comps, seat_no),
                rotors.len(),
                b.count,
            ))
        });
        let (rig, n_rotors, n_comp) = rig.unwrap_or_default();
        if let Ok(mut g) = TURRET_RIGS.try_lock() {
            let logged = g.get(&(vehicle, seat_no)).is_some_and(|e| e.2);
            if !logged {
                crate::host::log_line(&format!(
                    r#"{{"ev":"bot_veh","t":{now:.1},"kind":"rig","vehicle":"{vehicle:#x}","seat":{seat_no},"components":{n_comp},"rotors":{n_rotors},"traverse":{},"elevation":{}}}"#,
                    rig.traverse
                        .map_or("null".into(), |r| format!(r#"{{"i":{},"eia":{}}}"#, r.index, r.eia)),
                    rig.elevation
                        .map_or("null".into(), |r| format!(r#"{{"i":{},"eia":{}}}"#, r.index, r.eia)),
                ));
            }
            g.insert((vehicle, seat_no), (now, rig, true));
        }
        rig
    }

    /// The rig's measured forward in world space: the elevation rotor's transform when there is one (it carries the
    /// traverse too). The component transforms are world space when their origin is near the vehicle's; otherwise
    /// they are taken as the vehicle's local space and turned by its matrix.
    fn turret_forward(vehicle: usize, rig: &crate::turret::Rig) -> Option<[f32; 3]> {
        let r = rig.elevation.or(rig.traverse)?;
        let (fw, org) = crate::turret::forward_and_origin(&LiveMemory, r.transform)?;
        let m = read_entity_matrix_fb(vehicle)?;
        let d = [org[0] - m[12], org[1] - m[13], org[2] - m[14]];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 20.0 * 20.0 {
            return Some(fw);
        }
        Some([
            fw[0] * m[0] + fw[1] * m[4] + fw[2] * m[8],
            fw[0] * m[1] + fw[1] * m[5] + fw[2] * m[9],
            fw[0] * m[2] + fw[1] * m[6] + fw[2] * m[10],
        ])
    }

    /// Per vehicle: (read at, each gun with the seat it belongs to), refreshed every few seconds (round BOT-45b).
    static VEHICLE_GUNS: Mutex<BTreeMap<usize, (f32, crate::vehicle_weapons::OwnedGuns)>> = Mutex::new(BTreeMap::new());
    /// Vehicles whose next guns read is logged even when unchanged (a crew just boarded; round BOT-MODES-2).
    static GUNS_FORCE_LOG: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());
    /// Per (vehicle, gun index): (last read, its shot counter).
    static GUN_SHOTS: Mutex<BTreeMap<(usize, u8), (f32, crate::vehicle_weapons::ShotCounter)>> =
        Mutex::new(BTreeMap::new());

    /// A vehicle's guns and their seats (`crate::vehicle_weapons`), logged once per vehicle.
    fn vehicle_guns(vehicle: usize) -> crate::vehicle_weapons::OwnedGuns {
        let now = seat_clock_s();
        if let Ok(g) = VEHICLE_GUNS.try_lock()
            && let Some((t, v)) = g.get(&vehicle)
            && now - t < 10.0
        {
            return v.clone();
        }
        let seats = live_seats(vehicle);
        let read = seats.first().and_then(|s0| {
            let b = crate::turret::read_block(&LiveMemory, s0.ptr)?;
            let rotors = crate::turret::rotors(&LiveMemory, &b);
            let mut seat_comps =
                vec![crate::turret::NO_PARENT; seats.iter().map(|s| usize::from(s.index) + 1).max().unwrap_or(0)];
            for s in &seats {
                if let Some(c) = guarded_u8(s.ptr + crate::turret::COMPONENT_INDEX) {
                    seat_comps[usize::from(s.index)] = c;
                }
            }
            let rigs: Vec<crate::turret::Rig> = (0..seat_comps.len())
                .map(|s| crate::turret::rig_for_seat(&b.parents, &rotors, &seat_comps, s as u8))
                .collect();
            let guns = crate::vehicle_weapons::guns(&LiveMemory, &b);
            Some((
                crate::vehicle_weapons::owned_guns(&b.parents, &rigs, &seat_comps, &guns),
                guns.len(),
            ))
        });
        let (owned, n_guns) = read.unwrap_or_default();
        if let Ok(mut g) = VEHICLE_GUNS.try_lock() {
            // Logged when the read changes, not only the first time (round BOT-MODES: MP_004's vehicles were read
            // at 6 s, before their weapons existed, and the train only ever saw that first "guns 0").
            let forced = GUNS_FORCE_LOG.try_lock().is_ok_and(|mut f| f.remove(&vehicle));
            if forced || g.get(&vehicle).is_none_or(|(_, old)| *old != owned) {
                crate::host::log_line(&format!(
                    r#"{{"ev":"bot_veh","t":{now:.1},"kind":"guns","vehicle":"{vehicle:#x}","guns":{n_guns},"owned":[{}]}}"#,
                    owned
                        .iter()
                        .map(|(s, g)| format!(r#"{{"i":{},"seat":{s},"eia":{}}}"#, g.index, g.fire_eia))
                        .collect::<Vec<_>>()
                        .join(","),
                ));
            }
            g.insert(vehicle, (now, owned.clone()));
        }
        owned
    }

    /// The gunner's seats of a vehicle: seats other than the driver's with a gun of their own.
    fn gunner_seats(vehicle: usize) -> Vec<u8> {
        let mut s: Vec<u8> = vehicle_guns(vehicle)
            .into_iter()
            .map(|(s, _)| s)
            .filter(|&s| s != 0)
            .collect();
        s.dedup();
        s
    }

    /// A seated bot's own guns this frame.
    struct SeatGuns {
        /// The seat has a gun of its own.
        armed: bool,
        /// The first gun's magazine (the one on `EiaFire`).
        reading: Option<nemesis_ai::WeaponReading>,
        /// One of its guns reads `EiaAltFire`.
        alt_fire: bool,
        /// Its guns as DICE's AI rates them (round BOT-TARGET-DOMAIN-2; `None`: unread).
        arms: Option<nemesis_ai::SeatArms>,
    }

    /// Reads a seated bot's guns (`crate::vehicle_weapons`) and counts their shots (`bot_veh` kind `shot`). `None`
    /// on foot, dead, or in a seat where the soldier keeps his own weapon.
    fn seat_gun_step(ps: &PlayerSnapRaw) -> Option<SeatGuns> {
        // review REVIEW-SP5 SF4: the vehicle is a member of the level
        if level_held() {
            return None;
        }
        let (vehicle, seat_no) = ps.seat?;
        if !ps.alive || cached_seat_kind(vehicle, seat_no) == Some(crate::bot_seats::SeatKind::Soldier) {
            return None;
        }
        let guns = crate::vehicle_weapons::seat_guns(&vehicle_guns(vehicle), seat_no);
        let now = seat_clock_s();
        let mut reading = None;
        for (k, g) in guns.iter().enumerate() {
            let Some(st) = crate::vehicle_weapons::gun_state(&LiveMemory, g) else {
                continue;
            };
            if k == 0 {
                reading = st.ammo.and_then(|a| a.reading());
            }
            let Ok(mut m) = GUN_SHOTS.try_lock() else {
                continue;
            };
            let e = m.entry((vehicle, g.index)).or_default();
            if now - e.0 > 1.0 {
                e.1.forget();
            }
            e.0 = now;
            if e.1.observe(st.shot_bit) {
                crate::host::log_line(&format!(
                    r#"{{"ev":"bot_veh","t":{now:.1},"pid":{},"kind":"shot","vehicle":"{vehicle:#x}","seat":{seat_no},"gun":{},"eia":{},"shots":{},"in_mag":{},"heat":{:.2},"overheated":{}}}"#,
                    ps.pid,
                    g.index,
                    g.fire_eia,
                    e.1.shots,
                    st.ammo.map_or(-1, |a| i64::from(a.in_mag)),
                    st.heat,
                    st.overheated,
                ));
            }
        }
        Some(SeatGuns {
            armed: !guns.is_empty(),
            reading,
            alt_fire: guns.iter().any(|g| g.fire_eia == EIA_ALT_FIRE as u32),
            arms: crate::vehicle_weapons::seat_arms(&guns),
        })
    }

    /// Vehicles whose gunner's seats were handed to causeway.
    static GUNNER_SEATS_SET: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());
    /// The team-need values last handed to causeway.
    static NEED_LAST: Mutex<Vec<(EntityId, u32)>> = Mutex::new(Vec::new());

    /// Once a second (round BOT-45b): each registered vehicle's gunner's seats to causeway (once), and each
    /// vehicle's value by team need (`crate::causeway_nav::team_need_values`), logged when it changes.
    fn vehicle_need_step(batcher: &mut FrameBatcher, adapter: &OpforNemesisAdapter) {
        let Some(nav) = adapter.causeway() else {
            return;
        };
        let mut needs = Vec::new();
        let tracked: Vec<(EntityId, usize, String, u16, Vec<u8>)> = batcher
            .tracker_mut()
            .vehicles()
            .filter(|v| v.alive && v.registered)
            .map(|v| {
                (
                    v.entity,
                    v.ptr,
                    v.name_sid.clone(),
                    v.team,
                    v.seats.keys().copied().collect(),
                )
            })
            .collect();
        for (entity, ptr, sid, team, occupied) in tracked {
            let Some(kind) = crate::causeway_nav::Bc2Vehicle::from_name_sid(&sid) else {
                continue;
            };
            let guns = vehicle_guns(ptr);
            let gunners = gunner_seats(ptr);
            if !gunners.is_empty() && GUNNER_SEATS_SET.try_lock().is_ok_and(|mut s| s.insert(entity.index())) {
                let ok = nav.set_gunner_seats(entity, &gunners);
                crate::host::log_line(&format!(
                    r#"{{"ev":"bot_veh","t":{:.1},"kind":"gunner_seats","vehicle":"{ptr:#x}","seats":{gunners:?},"ok":{ok}}}"#,
                    seat_clock_s()
                ));
            }
            needs.push(crate::causeway_nav::VehicleNeed {
                entity,
                team,
                kind,
                driver: occupied.contains(&0),
                free_gun_seats: gunners.iter().filter(|s| !occupied.contains(s)).count() as u32,
                armed: !guns.is_empty(),
            });
        }
        let values = crate::causeway_nav::team_need_values(&needs);
        nav.set_vehicle_values(&values);
        if let Ok(mut last) = NEED_LAST.try_lock()
            && *last != values
        {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_veh","t":{:.1},"kind":"need","values":[{}]}}"#,
                seat_clock_s(),
                values
                    .iter()
                    .map(|(e, w)| format!("[{},{w}]", e.index()))
                    .collect::<Vec<_>>()
                    .join(","),
            ));
            *last = values;
        }
    }

    /// Where a seated bot looks from (round BOT-45): its seat's gun (the rig's elevation rotor, else its traverse
    /// rotor: its origin, facing the gun's yaw), else the seat's height over the vehicle's origin; a
    /// passenger who keeps his own weapon looks from his soldier. Frostbite frame; the yaw is Nemesis's (radians,
    /// counter-clockwise from +X). `None` on foot or when nothing is readable.
    fn seat_eye_fb(ps: &PlayerSnapRaw) -> Option<([f32; 3], Option<f32>, &'static str)> {
        let (vehicle, seat_no) = ps.seat?;
        let kind = cached_seat_kind(vehicle, seat_no);
        if kind == Some(crate::bot_seats::SeatKind::Soldier) {
            let p = ps.pos_fb?;
            return Some(([p[0], p[1] + SOLDIER_SEAT_EYE_M, p[2]], None, "soldier"));
        }
        let m = read_entity_matrix_fb(vehicle)?;
        let rig = turret_rig(vehicle, seat_no);
        if let Some(r) = rig.elevation.or(rig.traverse)
            && let Some((_, org)) = crate::turret::forward_and_origin(&LiveMemory, r.transform)
            && let Some(fw) = turret_forward(vehicle, &rig)
        {
            let d = [org[0] - m[12], org[1] - m[13], org[2] - m[14]];
            let world = if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 20.0 * 20.0 {
                org
            } else {
                [
                    m[12] + org[0] * m[0] + org[1] * m[4] + org[2] * m[8],
                    m[13] + org[0] * m[1] + org[1] * m[5] + org[2] * m[9],
                    m[14] + org[0] * m[2] + org[1] * m[6] + org[2] * m[10],
                ]
            };
            let n = super::fb_to_nemesis(fw);
            let yaw = (n.x * n.x + n.y * n.y > 1e-6).then(|| n.y.atan2(n.x));
            return Some(([world[0], world[1] + GUN_SIGHT_OVER_PIVOT_M, world[2]], yaw, "gun"));
        }
        Some(([m[12], m[13] + SEAT_EYE_OVER_ORIGIN_M, m[14]], None, "seat"))
    }

    /// Per bot: the seat whose eye was last logged.
    static SEAT_EYE_LOGGED: Mutex<BTreeMap<u32, (usize, u8, &'static str)>> = Mutex::new(BTreeMap::new());

    /// Hands a seated bot's eye to its perception (round BOT-45; `nemesis_ai::SeatEye`), logged once per seat.
    fn seat_eye_step(adapter: &mut OpforNemesisAdapter, ps: &PlayerSnapRaw) {
        let eye = if ps.alive { seat_eye_fb(ps) } else { None };
        adapter.set_seat_eye(
            ps.pid,
            eye.map(|(e, yaw, _)| nemesis_ai::SeatEye {
                eye: super::fb_to_nemesis(e),
                yaw_rad: yaw,
            }),
        );
        let (Some((e, yaw, src)), Some((v, s))) = (eye, ps.seat) else {
            return;
        };
        let Ok(mut g) = SEAT_EYE_LOGGED.try_lock() else {
            return;
        };
        if g.get(&ps.pid) == Some(&(v, s, src)) {
            return;
        }
        g.insert(ps.pid, (v, s, src));
        let p = ps.pos_fb.unwrap_or([0.0; 3]);
        crate::host::log_line(&format!(
            r#"{{"ev":"bot_veh","t":{:.1},"pid":{},"kind":"eye","vehicle":"{v:#x}","seat":{s},"src":"{src}","eye_over_pos":[{:.2},{:.2},{:.2}],"yaw_deg":{}}}"#,
            seat_clock_s(),
            ps.pid,
            e[0] - p[0],
            e[1] - p[1],
            e[2] - p[2],
            yaw.map_or("null".into(), |y| format!("{:.0}", y.to_degrees())),
        ));
    }

    /// A seat's data from the scan's seat tables (`None` until the vehicle is scanned; round BOT-TARGET-DOMAIN-2).
    fn cached_seat_info(vehicle: usize, seat_no: u8) -> Option<SeatInfo> {
        SEAT_CACHE
            .try_lock()
            .ok()?
            .get(&vehicle)?
            .1
            .iter()
            .find(|i| i.index == seat_no)
            .copied()
    }

    /// A seat's kind from the scan's seat tables (`None` until the vehicle is scanned).
    fn cached_seat_kind(vehicle: usize, seat_no: u8) -> Option<crate::bot_seats::SeatKind> {
        SEAT_CACHE
            .try_lock()
            .ok()?
            .get(&vehicle)?
            .1
            .iter()
            .find(|i| i.index == seat_no)
            .map(|i| i.kind)
    }

    /// The eye over a gun's elevation pivot, metres: 0, the gun aims from its pivot (nemesis aims from the eye).
    const GUN_SIGHT_OVER_PIVOT_M: f32 = 0.0;
    /// A seat without a gun: its eye over the vehicle's origin, metres (a driver's hatch, a jeep's seat) [E].
    const SEAT_EYE_OVER_ORIGIN_M: f32 = 1.8;
    /// A passenger who keeps his own weapon: his eye over his soldier's origin, seated, metres [E].
    const SOLDIER_SEAT_EYE_M: f32 = 1.2;

    /// A seated bot's axes (round BOT-16): a seat with a turret drives its rotors toward the aim (the rotors' own
    /// `RotationInput`, measured on the rotor's world transform; `crate::turret`), keeping the driver's own axes on
    /// a driver's seat of a vehicle; the gun fires only when it points near the aim (`hold_fire`). A gunner's or
    /// passenger's seat without a turret gets none of the driver's axes.
    fn seat_axes(
        player: usize,
        seat: (usize, u8),
        inp: &FrostbiteEntryInputState,
        kind: Option<crate::bot_seats::SeatKind>,
    ) -> (Option<[(usize, f32); 8]>, bool) {
        let mut zero = [NO_AXIS; 8];
        for (i, e) in [EIA_THROTTLE, EIA_STRAFE, EIA_BRAKE, EIA_YAW, EIA_PITCH, EIA_ROLL]
            .into_iter()
            .enumerate()
        {
            zero[i] = (e, 0.0);
        }
        let gun = GUNS.try_lock().ok().is_some_and(|g| g.contains_key(&seat.0));
        // An aircraft's pilot seat flies with pitch and roll; a rotor there would read the same axes (round BOT-15).
        let air_pilot =
            seat.1 == 0 && matches!(inp.domain, LocomotionDomain::RotaryAir | LocomotionDomain::FixedWingAir);
        let rig = if kind == Some(crate::bot_seats::SeatKind::Soldier) || air_pilot {
            crate::turret::Rig::default()
        } else {
            turret_rig(seat.0, seat.1)
        };
        let fw = if rig.is_empty() {
            None
        } else {
            turret_forward(seat.0, &rig)
        };
        let Some(fw) = fw else {
            return ((seat.1 != 0 || gun).then_some(zero), false);
        };
        let mut axes = if seat.1 == 0 && !gun {
            let mut a = [NO_AXIS; 8];
            a[..6].copy_from_slice(&super::steer_output_for(inp).eia_analogs());
            a
        } else {
            zero
        };
        let Ok(mut g) = TURRET_AIM.try_lock() else {
            return (Some(axes), true);
        };
        let st = g
            .entry(player)
            .or_insert((seat.0, seat.1, crate::turret::TurretAim::default(), 0));
        if (st.0, st.1) != seat {
            *st = (seat.0, seat.1, crate::turret::TurretAim::default(), 0);
        }
        let step = crate::turret::aim_step(&rig, &mut st.2, fw, inp.aim_yaw_rad, inp.aim_pitch_rad);
        for (eia, level) in step.axes.into_iter().flatten() {
            let e = eia as usize;
            match axes.iter_mut().find(|a| a.0 == e) {
                Some(a) => a.1 = level,
                None => {
                    if let Some(a) = axes.iter_mut().find(|a| a.0 == usize::MAX) {
                        *a = (e, level);
                    }
                }
            }
        }
        st.3 += 1;
        if st.3.is_multiple_of(60) {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_veh","t":{:.1},"kind":"man","gun":"{:#x}","seat":{},"aim_yaw":{:.3},"gun_yaw":{:.3},"err":{:.3},"aim_pitch":{:.3},"gun_pitch":{:.3},"perr":{:.3},"sign":[{},{}],"flips":[{},{}],"fire":{},"on_target":{}}}"#,
                seat_clock_s(),
                seat.0,
                seat.1,
                inp.aim_yaw_rad,
                step.gun_yaw,
                step.yaw_err,
                inp.aim_pitch_rad,
                step.gun_pitch,
                step.pitch_err,
                st.2.yaw.sign,
                st.2.pitch.sign,
                st.2.yaw.flips,
                st.2.pitch.flips,
                inp.fire_primary,
                step.on_target
            ));
        }
        (Some(axes), !step.on_target)
    }

    /// The bot's seat step: nemesis's seat command through the seat driver, into this frame's ChangeVehicle and
    /// axes, plus a direct call to make after the push.
    fn seat_step(
        player: usize,
        ps: &PlayerSnapRaw,
        inp: &FrostbiteEntryInputState,
    ) -> (SeatBits, SeatAct, Option<SeatEvent>, bool) {
        let now = seat_clock_s();
        let goal = match inp.seat_command {
            SeatCommand::Mount {
                vehicle_entity,
                preferred_seat,
            } => match vehicle_ptr(vehicle_entity) {
                Some(v) => SeatGoal::Mount {
                    vehicle: v,
                    seat: preferred_seat,
                },
                None => SeatGoal::None,
            },
            SeatCommand::Dismount => SeatGoal::Dismount,
            SeatCommand::None => SeatGoal::None,
        };
        let seats = match goal {
            SeatGoal::Mount { vehicle, .. } => live_seats(vehicle),
            _ => Vec::new(),
        };
        let view = SeatView {
            now_s: now,
            me: player,
            current: ps.seat,
            cooldown: crate::bot_seats::seat_cooldown(&LiveMemory, player),
            soldier_pos: if ps.seat.is_none() { ps.pos_fb } else { None },
            seats: &seats,
        };
        let (act, event) = SEAT_DRIVERS
            .try_lock()
            .map(|mut d| d.entry(player).or_default().step(goal, &view))
            .unwrap_or((SeatAct::None, None));
        let kind = ps.seat.and_then(|(v, s)| cached_seat_kind(v, s));
        let (axes, hold_fire) = ps.seat.map_or((None, false), |s| seat_axes(player, s, inp, kind));
        let bits = SeatBits {
            change_vehicle: matches!(act, SeatAct::HoldChangeVehicle | SeatAct::PressChangeVehicle),
            axes,
        };
        (bits, act, event, hold_fire)
    }

    /// The direct call (F2), on the server thread, and its `bot_veh` line.
    fn run_seat_act(player: usize, pid: u32, act: SeatAct, mut event: Option<SeatEvent>) {
        let mut calls = crate::bot_seats::live::LiveSeats;
        let ok = match act {
            SeatAct::Enter { vehicle, seat } => {
                if calls.allowed(vehicle, player, seat) {
                    calls.enter(player, vehicle, seat);
                    let seated = crate::bot_seats::player_seat(&LiveMemory, player) == Some((vehicle, seat));
                    if !seated && let Some(e) = event.as_mut() {
                        e.reason = "allowed, entry did not seat";
                    }
                    Some(seated)
                } else {
                    // BOT-16: name the refusal by the game's own tests (crate::bot_seats::refusal_reason).
                    if let Some(e) = event.as_mut() {
                        e.reason = crate::bot_seats::refusal_reason(&LiveMemory, vehicle, &live_seats(vehicle), seat);
                    }
                    Some(false)
                }
            }
            SeatAct::Switch { seat } => Some(calls.switch_seat(player, seat)),
            SeatAct::Exit { force } => Some(calls.exit(player, force)),
            SeatAct::None | SeatAct::HoldChangeVehicle | SeatAct::PressChangeVehicle => None,
        };
        if let Some(e) = event {
            // Round BOT-MODES-2: a new crew re-reads its vehicle's guns and logs them (live-train-2 m2: the
            // vehicle's one guns line was its 8 s read; the line was logged only on a change).
            if e.kind == "seated" {
                if let Ok(mut g) = VEHICLE_GUNS.try_lock() {
                    g.remove(&e.vehicle);
                }
                if let Ok(mut f) = GUNS_FORCE_LOG.try_lock() {
                    f.insert(e.vehicle);
                }
            }
            crate::host::log_line(&crate::bot_seats::bot_veh_json(seat_clock_s(), pid, &e, ok));
        }
    }

    /// A human takes a seat a bot holds (the user's ruling 2026-12-05): on foot holding ChangeVehicle at a
    /// vehicle whose first human seat a bot holds, or seated pressing SelectEntry n for a bot's seat.
    fn human_seat_takeover(player: usize, ps: &PlayerSnapRaw) {
        // review REVIEW-SP5 SF4: its seat moves call into the level's vehicles
        if level_held() {
            return;
        }
        let now = seat_clock_s();
        let probe = crate::bot_seats::live::LiveSeats;
        let is_bot = |p: usize| VIRTUAL_BOT_PLAYERS.try_lock().is_ok_and(|s| s.contains(&p));
        // `[dev] human_takeover_test` (a test aid, one-shot): the human on foot takes the first bot-held seat of any
        // vehicle, wherever it is, once alive for 20 s.
        let alive_s = TAKEOVER_ALIVE_SINCE.try_lock().ok().map_or(0.0, |mut m| {
            if ps.alive {
                now - *m.entry(player).or_insert(now)
            } else {
                m.remove(&player);
                0.0
            }
        });
        if !ps.alive {
            return;
        }
        let forced = ps.seat.is_none() && HUMAN_TAKEOVER_TEST.load(Ordering::Relaxed) && alive_s >= 20.0;
        let every = if forced { 2.0 } else { 0.5 };
        let due = TAKEOVER_LAST
            .try_lock()
            .is_ok_and(|m| m.get(&player).is_none_or(|&t| now - t >= every));
        if !due {
            return;
        }
        let found = if let Some((veh, cur)) = ps.seat {
            (0..8u8)
                .filter(|&n| n != cur)
                .find(|&n| probe.input_pressed(player, crate::bot_seats::EIA_SELECT_ENTRY0 + i32::from(n)))
                .and_then(|n| crate::bot_seats::takeover_select(veh, &live_seats(veh), n, &is_bot))
                .map(|t| (t, true))
        } else {
            let Some(pos) = ps.pos_fb else { return };
            if !forced
                && (!probe.input_held(player, crate::bot_seats::EIA_CHANGE_VEHICLE)
                    || crate::bot_seats::seat_cooldown(&LiveMemory, player) > 0.0)
            {
                return;
            }
            let mut near: Vec<usize> = Vec::new();
            if let Ok(mut g) = FRAME_BATCHER.try_lock()
                && let Some(b) = g.as_mut()
            {
                near.extend(
                    b.tracker_mut()
                        .vehicles()
                        .filter(|v| {
                            let d = [v.matrix[12] - pos[0], v.matrix[13] - pos[1], v.matrix[14] - pos[2]];
                            forced || d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 100.0
                        })
                        .map(|v| v.ptr),
                );
            }
            if let Ok(g) = GUNS.try_lock() {
                near.extend(
                    g.iter()
                        .filter(|(_, s)| {
                            let d = [s.pos_fb[0] - pos[0], s.pos_fb[1] - pos[1], s.pos_fb[2] - pos[2]];
                            forced || d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 100.0
                        })
                        .map(|(&p, _)| p),
                );
            }
            near.into_iter()
                // Only vehicles a bot sits in get the seat table (its entry-point calls run engine code).
                .filter(|&v| {
                    crate::bot_seats::occupants(&LiveMemory, v)
                        .into_iter()
                        .any(|o| o != 0 && is_bot(o))
                })
                .find_map(|v| {
                    let seats = live_seats(v);
                    // The test aid stands the human at the first seat's entry point (the reach rule is unit-tested).
                    let at = if forced {
                        seats
                            .iter()
                            .find_map(|s| s.entry_point)
                            .map_or(pos, |ep| [ep[0], ep[1] - crate::bot_seats::EYE_HEIGHT_M, ep[2]])
                    } else {
                        pos
                    };
                    crate::bot_seats::takeover_on_foot(v, &seats, at, &is_bot)
                })
                .map(|t| (t, false))
        };
        let Some((t, seated)) = found else { return };
        if let Ok(mut m) = TAKEOVER_LAST.try_lock() {
            m.insert(player, now);
        }
        let outcome = crate::bot_seats::run_takeover(&mut crate::bot_seats::live::LiveSeats, &t, player, seated);
        let bot_pid = guarded_u32(t.bot + PLAYER_ID_OFFSET).unwrap_or(u32::MAX);
        crate::host::log_line(&format!(
            r#"{{"ev":"bot_veh","t":{now:.1},"kind":"takeover","human":{},"bot":{bot_pid},"vehicle":"{:#x}","seat":{},"bot_to":{},"outcome":"{outcome}"}}"#,
            ps.pid,
            t.vehicle,
            t.seat,
            t.bot_to.map_or("\"out\"".to_string(), |s| s.to_string()),
        ));
        if forced {
            let seat_now = crate::bot_seats::player_seat(&LiveMemory, player);
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_veh","t":{now:.1},"kind":"takeover_check","forced":true,"human_seat":"{seat_now:x?}"}}"#
            ));
            if outcome == "taken" {
                HUMAN_TAKEOVER_TEST.store(false, Ordering::Relaxed);
            }
        }
    }

    /// The scan's other vehicles: one-seat guns become emplacements (stable ids, occupant, team, DICE's seat flags);
    /// the planner's vehicles get their forbidden seats marked taken (U3).
    fn scan_guns_and_seats(found: &[usize], tracker: &mut VehicleTracker, frame: u32) -> Vec<nemesis_ai::Emplacement> {
        let probe = crate::bot_seats::live::LiveSeats;
        let mut guns = BTreeMap::new();
        let mut planner_now = Vec::new();
        for &v in found {
            let Some(sid) = read_entity_name_sid(v) else {
                continue;
            };
            let planner = Bc2Vehicle::from_name_sid(&sid).is_some();
            if planner {
                let seats = {
                    let Ok(mut c) = SEAT_CACHE.try_lock() else {
                        continue;
                    };
                    let e = c.entry(v).or_insert((0, Vec::new()));
                    if e.1.is_empty() || frame.wrapping_sub(e.0) > 300 {
                        *e = (frame, live_seats(v));
                    }
                    e.1.clone()
                };
                for s in seats.iter().filter(|s| s.forbidden_for_bots()) {
                    tracker.seat(v, s.index, FORBIDDEN_SEAT_OCCUPANT);
                }
                // BOT-16: a vehicle at its `MaxPlayersInVehicle` refuses every new entry (vt+0x104's last test):
                // its free seats read taken, so no bot walks to a seat the game will refuse.
                let occ = crate::bot_seats::occupants(&LiveMemory, v);
                if let Some((cap, _)) = crate::bot_seats::seat_cap(&LiveMemory, v, &seats)
                    && occ.iter().filter(|&&o| o != 0).count() >= cap.max(0) as usize
                {
                    for (i, _) in occ.iter().enumerate().filter(|(_, o)| **o == 0) {
                        tracker.seat(v, i as u8, FORBIDDEN_SEAT_OCCUPANT);
                    }
                }
                // Humans first: the seat held for a human walking to this vehicle.
                if HUMAN_HELD_VEHICLE.load(Ordering::Relaxed) == v {
                    let live: Vec<SeatInfo> = seats
                        .iter()
                        .map(|s| SeatInfo {
                            occupant: occ.get(usize::from(s.index)).copied().unwrap_or(s.occupant),
                            ..*s
                        })
                        .collect();
                    if let Some(i) = crate::bot_seats::human_hold_seat(&live) {
                        tracker.seat(v, i, HUMAN_HOLD_OCCUPANT);
                    }
                }
                if let Some(m) = read_entity_matrix_fb(v) {
                    planner_now.push((
                        v,
                        [m[12], m[13], m[14]],
                        probe.team_of(v).and_then(crate::bot_squads::team_from_raw),
                    ));
                }
                continue;
            }
            let seats = live_seats(v);
            if !crate::bot_seats::is_emplacement(&sid, seats.len(), planner) {
                continue;
            }
            let Some(m) = read_entity_matrix_fb(v) else {
                continue;
            };
            let id = {
                let Ok(mut ids) = GUN_IDS.try_lock() else {
                    continue;
                };
                // a counter, not the map's size: the map is emptied at each level load (STALE-PTR-1)
                *ids.entry(v)
                    .or_insert_with(|| GUN_ID_BASE + NEXT_GUN_ID.fetch_add(1, Ordering::Relaxed))
            };
            let occ = seats[0].occupant;
            guns.insert(
                v,
                GunSnap {
                    id,
                    pos_fb: [m[12], m[13], m[14]],
                    matrix: m,
                    team: probe.team_of(v).and_then(crate::bot_squads::team_from_raw),
                    occupant_pid: (occ >= 0x1_0000).then(|| guarded_u32(occ + PLAYER_ID_OFFSET)).flatten(),
                    usable: !seats[0].forbidden_for_bots(),
                },
            );
        }
        let out = guns
            .values()
            .map(|g| nemesis_ai::Emplacement {
                entity: EntityId::new(g.id, 0),
                position: super::fb_to_nemesis(g.pos_fb),
                faction: g.team.map(FactionId),
                occupant: g.occupant_pid.map(|p| EntityId::new(p, 0)),
                usable: g.usable,
            })
            .collect();
        if let Ok(mut g) = PLANNER_VEHICLES.try_lock() {
            *g = planner_now;
        }
        if let Ok(mut g) = GUNS.try_lock() {
            if g.len() != guns.len() {
                crate::host::log_line(&format!("bot_seats: {} stationary gun(s) on the level", guns.len()));
            }
            *g = guns;
        }
        out
    }

    static CAUSEWAY_POLLED_FRAME: AtomicU32 = AtomicU32::new(u32::MAX);
    static CAUSEWAY_LOGGED_REGISTER: AtomicBool = AtomicBool::new(false);

    /// Reads an entity's Frostbite world matrix (16 floats) via `TRANSFORM_FN` (`0x0061_0A20`).
    fn read_entity_matrix_fb(ent: usize) -> Option<[f32; 16]> {
        if !crate::ptr::is_user_ptr(ent) {
            return None;
        }
        type TransformFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> *const f32;
        let get_transform: TransformFn = unsafe { std::mem::transmute(TRANSFORM_FN) };
        let mut m = [0.0f32; 16];
        let ok = crate::host::seh::call(
            || {
                let p = unsafe { get_transform(ent, std::ptr::null_mut()) };
                if p.is_null() {
                    return 0;
                }
                for (i, v) in m.iter_mut().enumerate() {
                    *v = unsafe { *p.add(i) };
                }
                1
            },
            None,
        )
        .unwrap_or(0);
        (ok != 0 && m.iter().all(|v| v.is_finite())).then_some(m)
    }

    /// Every live `ServerVehicleEntity` of the server level (TypeInfo `0x01BF_2400`, the entity manager's iterator
    /// as `discover_live_capture_points` uses it; INF-5: that the iterator lists this class's instances is inferred).
    fn scan_vehicles(tracker: &mut VehicleTracker, frame: u32) -> (usize, Vec<nemesis_ai::Emplacement>) {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        type CreateIterFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize, usize);
        type IterNextFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let create_iter: CreateIterFn = unsafe { std::mem::transmute(ENTITY_MGR_CREATE_ITER) };
        let iter_next: IterNextFn = unsafe { std::mem::transmute(ENTITY_ITER_NEXT) };
        let mut found = Vec::new();
        let mut iter_buf = [0u32; 8];
        let _ = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if !crate::ptr::is_user_ptr(ctx) {
                    return 1;
                }
                let level = unsafe { *((ctx + 0x04) as *const usize) };
                if !crate::ptr::is_user_ptr(level) {
                    return 1;
                }
                let ent_mgr = unsafe { *((level + 0x04) as *const usize) };
                if !crate::ptr::is_user_ptr(ent_mgr) {
                    return 1;
                }
                unsafe {
                    create_iter(
                        ent_mgr,
                        std::ptr::null_mut(),
                        iter_buf.as_mut_ptr() as usize,
                        crate::causeway_events::SERVER_VEHICLE_TYPEINFO,
                    );
                }
                for _ in 0..256u32 {
                    let v = unsafe { iter_next(iter_buf.as_mut_ptr() as usize, std::ptr::null_mut()) };
                    if !crate::ptr::is_user_ptr(v) {
                        break;
                    }
                    found.push(v);
                }
                1
            },
            None,
        );
        let mut n = 0;
        let guns = scan_guns_and_seats(&found, tracker, frame);
        for v in found {
            let (Some(sid), Some(m)) = (read_entity_name_sid(v), read_entity_matrix_fb(v)) else {
                continue;
            };
            if Bc2Vehicle::from_name_sid(&sid).is_none() {
                continue;
            }
            // The vehicle's own team (its team interface, as the seat path reads it): causeway's planner skips a vehicle
            // of the other side, so a 0 here sent bots to enemy vehicles that vt+0x104 then refused (live, BOT-LIVE1).
            let team = {
                use crate::bot_seats::SeatProbe as _;
                crate::bot_seats::live::LiveSeats
                    .team_of(v)
                    .and_then(crate::bot_squads::team_from_raw)
                    .unwrap_or(0)
            };
            tracker.see(crate::causeway_events::VehicleSighting {
                ptr: v,
                name_sid: sid,
                team,
                matrix: m,
                alive: true,
            });
            n += 1;
        }
        (n, guns)
    }

    /// causeway's per-frame feed (round CW13), after a player's observation:
    /// - on the first player of a new frame: the vehicle scan, the tracker's tick (seats, vehicles gone), the
    ///   destruction listener's registration and queue;
    /// - for this player: its vehicle (the controlled entity) and seat (`ServerPlayer` +0xC5C / +0xC58).
    fn causeway_after_observe(
        batcher: &mut FrameBatcher,
        adapter: &mut OpforNemesisAdapter,
        player: usize,
        ps: &PlayerSnapRaw,
        dt: f32,
    ) {
        let cfg = CAUSEWAY_CFG.try_lock().ok().and_then(|g| g.clone()).unwrap_or_default();
        let frame = batcher.frames_stepped() as u32;
        if CAUSEWAY_POLLED_FRAME.swap(frame, Ordering::AcqRel) != frame {
            let scanned = if cfg.vehicle_scan {
                let (n, guns) = scan_vehicles(batcher.tracker_mut(), frame);
                adapter.set_emplacements(&guns);
                n
            } else {
                0
            };
            batcher.end_vehicle_tick(dt);
            if cfg.events {
                if let Some(mm) =
                    crate::causeway_events::live::ensure_registered(cfg.state_from_component, cfg.event_log)
                {
                    crate::host::log_line(&format!(
                        "causeway: channel-0x23 listener registered with message manager {mm:#010X}"
                    ));
                    CAUSEWAY_LOGGED_REGISTER.store(true, Ordering::Relaxed);
                }
                let reports = crate::causeway_events::live::drain();
                if cfg.event_log {
                    for (ty, msg) in crate::causeway_events::live::drain_raw() {
                        crate::host::log_line(&format!("causeway: 0x23 type={ty:#04x} msg={msg:#010X}"));
                    }
                    for r in &reports {
                        crate::host::log_line(&format!("causeway: report {r:?}"));
                    }
                }
                if !reports.is_empty()
                    && let Some(nav) = adapter.causeway()
                {
                    let lv = std::sync::Arc::clone(&nav.level);
                    let events = crate::causeway_events::reports_to_events(&reports, &lv.parts, batcher.feed_mut());
                    if cfg.event_log {
                        for e in &events {
                            crate::host::log_line(&format!("causeway: nav event {e:?}"));
                        }
                    }
                    batcher.push_nav_events(events);
                }
            }
            if frame.is_multiple_of(900)
                && let Some(nav) = adapter.causeway()
            {
                let c = nav.counters();
                let f = *batcher.feed_mut();
                crate::host::log_line(&format!(
                    "causeway: frame {frame}: plans={} events={} tiles_rebuilt={} pending={} version={} | \
                     0x23 messages={} part_events={} object_events={} unknown_objects={} ambiguous={} | vehicles scanned={scanned}",
                    c.plans,
                    c.events,
                    c.tiles_rebuilt,
                    c.pending,
                    c.version,
                    crate::causeway_events::live::messages(),
                    f.part_events,
                    f.object_events,
                    f.unknown_objects,
                    f.ambiguous,
                ));
            }
            if frame.is_multiple_of(30) {
                if let Some(nav) = adapter.causeway() {
                    let c = nav.counters();
                    super::lock_diag::memo(&c);
                    let (p, n, why) = adapter.planned_bots();
                    super::lock_diag::planned(p, n, why);
                    // round BOT-PERF-2: who they are, every 10 s, with `[dev] bot_combat_log` (a diagnostic)
                    if cfg.combat_log_every_s > 0 && frame.is_multiple_of(300) && p < n {
                        crate::host::log_line(&format!(
                            r#"{{"ev":"bot_unplanned","t":{:.1},"planned":{p},"bots":{n},"unplanned":[{}]}}"#,
                            adapter.manager().clock_s(),
                            adapter.unplanned_bots().join(",")
                        ));
                    }
                }
                vehicle_need_step(batcher, adapter);
            }
            // Live-run telemetry (docs/dev/how-to/run-a-live-bot-test.md): every occupied vehicle's pose twice a
            // second; speeds, rates and braking come from consecutive lines offline.
            if cfg.event_log && frame.is_multiple_of(15) {
                for v in batcher.tracker_mut().vehicles().filter(|v| !v.seats.is_empty()) {
                    crate::host::log_line(&format!(
                        "causeway: veh frame={frame} ent={:?} sid={} team={} pos=({:.2},{:.2},{:.2}) yaw={:.4} seats={:?}",
                        v.entity,
                        v.name_sid,
                        v.team,
                        v.matrix[12],
                        v.matrix[13],
                        v.matrix[14],
                        crate::causeway_nav::fb_matrix_yaw_cw(&v.matrix),
                        v.seats,
                    ));
                }
            }
        }
        if ps.alive && ps.in_vehicle {
            let ent = call_player_controlled_entity(player);
            let seated_vehicle = guarded_u32(player.wrapping_add(crate::causeway_events::PLAYER_SEATED_VEHICLE))
                .map(|v| v as usize)
                .filter(|&v| crate::ptr::is_user_ptr(v))
                .unwrap_or(ent);
            let seat = guarded_u32(player.wrapping_add(crate::causeway_events::PLAYER_SEATED_SEAT)).unwrap_or(0);
            if let (Some(sid), Some(m)) = (
                read_entity_name_sid(seated_vehicle),
                read_entity_matrix_fb(seated_vehicle),
            ) {
                batcher.tracker_mut().see(crate::causeway_events::VehicleSighting {
                    ptr: seated_vehicle,
                    name_sid: sid,
                    team: ps.team_id,
                    matrix: m,
                    alive: true,
                });
            }
            if seat < 32 {
                batcher.tracker_mut().seat(seated_vehicle, seat as u8, ps.pid);
            }
        }
    }

    /// The server level load's entry (round EXIT-CRASH-FIX-2): every register and the flags kept, the counter
    /// bumped, then the original.
    unsafe extern "cdecl" fn on_server_level_load_entry(level_obj: usize, server_obj: usize) {
        // the spawn holder at the load's start (SEH-guarded reads; review EXIT-CRASH-FIX-2c F1)
        super::on_server_level_load(server_context_ptrs().0 as u32, level_obj, server_obj);
    }

    /// The server level load's return (review REVIEW-SP3).
    unsafe extern "cdecl" fn on_server_level_load_return() {
        super::on_server_level_load_done();
    }

    /// The load's entry: the callback (the level in ecx, the server object in esi from 0x0085F8A0) with every
    /// register and the flags kept, then the original called with the
    /// same five stack arguments (thiscall, `ret 0x14`; its one caller is 0x0085FA48), so that its return comes back
    /// here for the second callback (eax and every other register kept), then `ret 0x14` to the caller. Each
    /// `push [esp + 0x14]` pushes the next argument down (the one before it moved 4 bytes up).
    #[unsafe(naked)]
    unsafe extern "C" fn server_level_load_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "push esi",
            "push ecx",
            "call {cb}",
            "add esp, 8",
            "popfd",
            "popad",
            "push dword ptr [esp + 0x14]",
            "push dword ptr [esp + 0x14]",
            "push dword ptr [esp + 0x14]",
            "push dword ptr [esp + 0x14]",
            "push dword ptr [esp + 0x14]",
            "call dword ptr [{tramp}]",
            "pushad",
            "pushfd",
            "call {done}",
            "popfd",
            "popad",
            "ret 0x14",
            cb = sym on_server_level_load_entry,
            done = sym on_server_level_load_return,
            tramp = sym TRAMP_SERVER_LEVEL_LOAD,
        );
    }

    /// The server level destructor's entry (review REVIEW-SP3): `level` is its `this`.
    unsafe extern "cdecl" fn on_server_level_dtor_entry(level: usize) {
        let own = guarded_u32(level.wrapping_add(0x84));
        super::on_server_level_teardown(level, level_owner(), own, lock_diag::tid());
    }

    /// The destructor's entry: the hold before any member is freed, every register and the flags kept, then the
    /// original (thiscall: `this` in ecx, no stack argument).
    #[unsafe(naked)]
    unsafe extern "C" fn server_level_dtor_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "push ecx",
            "call {cb}",
            "add esp, 4",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_server_level_dtor_entry,
            tramp = sym TRAMP_SERVER_LEVEL_DTOR,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn server_player_update_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "push eax",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_server_player_update,
            tramp = sym TRAMP_SERVER_PLAYER_UPDATE,
        );
    }

    #[inline]
    fn probe_log(msg: impl FnOnce() -> String) {
        if !AIS_PROBE_ACTIVE.load(Ordering::Relaxed) {
            return;
        }
        let n = AIS_PROBE_LINES.fetch_add(1, Ordering::Relaxed);
        if n < AIS_PROBE_LOG_BUDGET {
            crate::host::log_line(&msg());
        } else if n == AIS_PROBE_LOG_BUDGET {
            crate::host::log_line("ais_rest2: probe log budget (20000) reached; silencing further lines");
        }
    }

    #[inline]
    fn guarded_u32(addr: usize) -> Option<u32> {
        if !crate::ptr::is_user_ptr(addr) {
            return None;
        }
        let mut out = 0u32;
        let ok = crate::host::seh::call(
            || {
                out = unsafe { *(addr as *const u32) };
                1
            },
            None,
        )
        .unwrap_or(0);
        (ok != 0).then_some(out)
    }

    #[inline]
    fn guarded_u8(addr: usize) -> Option<u8> {
        if !crate::ptr::is_user_ptr(addr) {
            return None;
        }
        let mut out = 0u8;
        let ok = crate::host::seh::call(
            || {
                out = unsafe { *(addr as *const u8) };
                1
            },
            None,
        )
        .unwrap_or(0);
        (ok != 0).then_some(out)
    }

    /// Reads printable ASCII `NameSid` from an entity's `EntityData` (`*(ent + 0x0C) + 0x210`),
    /// matching the verified reader in `eras/bf1943.rs`.
    fn read_entity_name_sid(ent: usize) -> Option<String> {
        if !crate::ptr::is_user_ptr(ent) {
            return None;
        }
        let data = guarded_u32(ent.wrapping_add(ENTITY_DATA_OFFSET)).unwrap_or(0) as usize;
        if !crate::ptr::is_user_ptr(data) {
            return None;
        }
        let ptr = guarded_u32(data.wrapping_add(ENTITY_NAME_SID_OFFSET)).unwrap_or(0) as usize;
        if !crate::ptr::is_user_ptr(ptr) {
            return None;
        }
        let s = crate::host::seh::read_cstr(ptr, 64)?;
        (!s.is_empty() && s.bytes().all(|b| (0x20..0x7F).contains(&b))).then_some(s)
    }

    pub(super) struct PlayerSnapRaw {
        pub pid: u32,
        pub team_id: u16,
        pub alive: bool,
        pub in_vehicle: bool,
        pub is_ai: bool,
        pub domain: LocomotionDomain,
        pub role: AgentRole,
        pub pos_fb: Option<[f32; 3]>,
        /// The seat (`+0xC5C` vehicle, `+0xC58` seat) of a server player; every seat kind (BOT-LIVE1).
        pub seat: Option<(usize, u8)>,
        /// Stance, fire input and spot kind (BOT-18); see [`super::RawCues`].
        pub cues: super::RawCues,
    }

    /// `ServerSoldierEntity`'s primary vtable (written by its constructor near `0x006C_4040`).
    const SERVER_SOLDIER_VTABLE: u32 = 0x0142_4850;
    /// `ServerSoldierEntity` -> its character physics (read by the `+0xC0` sub-object's `0x0068_E090`).
    const SOLDIER_CHARACTER_PHYSICS_OFFSET: usize = 0x120;
    /// Character physics -> the current `CharacterEntityPoseEnum` (`0x00AF_8140`; `+0x64` is the requested one).
    const CHARACTER_POSE_OFFSET: usize = 0x60;
    /// `EntryInput` -> its current `EntryInputState*` (swapped with `+0x1A4` by `EntryInput::pushState`).
    const ENTRY_INPUT_CURRENT_STATE_OFFSET: usize = 0x1A0;
    /// `EntryInputState` -> `EiaFire`'s analog level (`+8 + 4 * 8`; read by `0x0061_2970`).
    const ENTRY_STATE_FIRE_LEVEL_OFFSET: usize = 0x28;
    /// `ServerControllableEntity` -> its spot kind (0 none, 1 passive, 2 active; `0x006B_2710` / `0x006B_27D0`).
    const CONTROLLABLE_SPOT_KIND_OFFSET: usize = 0x44;

    /// Reads a soldier's stance, the player's fire input and the controlled entity's spot kind, all guarded.
    fn read_cues(player: usize, ent: usize, server_player: bool) -> super::RawCues {
        if ent < 0x1_0000 {
            return super::RawCues::default();
        }
        let soldier = call_player_soldier(player);
        let pose = (soldier >= 0x1_0000 && guarded_u32(soldier) == Some(SERVER_SOLDIER_VTABLE))
            .then(|| guarded_u32(soldier.wrapping_add(SOLDIER_CHARACTER_PHYSICS_OFFSET)))
            .flatten()
            .and_then(|phys| guarded_u32((phys as usize).wrapping_add(CHARACTER_POSE_OFFSET)));
        let fire_level = server_player
            .then(|| guarded_u32(player.wrapping_add(SERVER_PLAYER_ENTRY_INPUT_OFFSET)))
            .flatten()
            .and_then(|ei| guarded_u32((ei as usize).wrapping_add(ENTRY_INPUT_CURRENT_STATE_OFFSET)))
            .and_then(|st| guarded_u32((st as usize).wrapping_add(ENTRY_STATE_FIRE_LEVEL_OFFSET)))
            .map(f32::from_bits);
        let spotted_kind = guarded_u32(ent.wrapping_add(CONTROLLABLE_SPOT_KIND_OFFSET));
        super::RawCues {
            pose,
            fire_level,
            spotted_kind,
        }
    }

    /// `ServerPlayer`'s vtable (its seat fields are read only on server players).
    const SERVER_PLAYER_VTABLE: u32 = 0x0141_88D8;

    /// Calls `Player::getControlledControllable()` (vtable slot 11 = `+0x2C`, verified in
    /// `0x0058_DF80` and `0x0058_DAB0`) under `levelfix::seh`. Works on both `ServerPlayer` and `ClientPlayer`.
    fn call_player_controlled_entity(player: usize) -> usize {
        let Some(vt) = guarded_u32(player).map(|v| v as usize) else {
            return 0;
        };
        if !(0x0040_0000..=0x01D2_0000).contains(&vt) {
            return 0;
        }
        let Some(fn_addr) = guarded_u32(vt.wrapping_add(0x2C)).map(|v| v as usize) else {
            return 0;
        };
        if !(0x0040_0000..=0x01D2_0000).contains(&fn_addr) {
            return 0;
        }
        type GetControlledFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        let f: GetControlledFn = unsafe { std::mem::transmute(fn_addr) };
        let mut out = 0usize;
        let _ = crate::host::seh::call(
            || {
                out = unsafe { f(player, std::ptr::null_mut()) };
                1
            },
            None,
        );
        if crate::ptr::is_user_ptr(out) { out } else { 0 }
    }

    /// Reads live `ServerPlayer` / `ClientPlayer` fields directly under `levelfix::seh`.
    /// Note: `pid == 0` is valid in Frostbite MP (the local human player holds slot 0).
    pub(super) fn read_player_snapshot(player: usize) -> Option<PlayerSnapRaw> {
        if !crate::ptr::is_user_ptr(player) {
            return None;
        }
        let pid = guarded_u32(player.wrapping_add(PLAYER_ID_OFFSET))?;
        let raw_team = guarded_u32(player.wrapping_add(PLAYER_TEAM_OFFSET)).unwrap_or(0);
        // Teams 1..=4 (Squad Deathmatch has four); never made up from pid parity.
        let team_id = crate::bot_squads::team_from_raw(raw_team).unwrap_or(0);
        // Verified Player::getControlledControllable() (vtable + 0x2C) works on both ServerPlayer and ClientPlayer.
        let ent = call_player_controlled_entity(player);
        let alive = ent >= 0x1_0000;
        let is_ai = guarded_u8(player.wrapping_add(PLAYER_IS_AI_OFFSET)).unwrap_or(0) != 0;
        let pos_fb = if alive { read_entity_pos_fb(ent) } else { None };
        let sid = if alive { read_entity_name_sid(ent) } else { None };
        // BOT-LIVE1: the seat fields are the truth for "in a vehicle" (the controlled entity's name misses the
        // passenger seats, where the soldier stays controlled); the domain is the seated vehicle's.
        let seat = (alive && guarded_u32(player) == Some(SERVER_PLAYER_VTABLE))
            .then(|| crate::bot_seats::player_seat(&LiveMemory, player))
            .flatten();
        let (in_vehicle, domain) = if let Some((veh, _)) = seat {
            (
                true,
                read_entity_name_sid(veh)
                    .and_then(|s| classify_vehicle_domain_opt(&s))
                    .unwrap_or(LocomotionDomain::Foot),
            )
        } else if let Some(ref s) = sid {
            if let Some(veh_dom) = classify_vehicle_domain_opt(s) {
                (true, veh_dom)
            } else {
                (false, LocomotionDomain::Foot)
            }
        } else {
            (false, LocomotionDomain::Foot)
        };
        let soldier_sid = if seat.is_some() {
            read_entity_name_sid(call_player_soldier(player))
        } else if !in_vehicle {
            sid.clone()
        } else {
            None
        };
        let role = soldier_sid.as_deref().map_or(AgentRole::Rifleman, classify_agent_role);
        let cues = if alive {
            read_cues(player, ent, guarded_u32(player) == Some(SERVER_PLAYER_VTABLE))
        } else {
            super::RawCues::default()
        };
        Some(PlayerSnapRaw {
            pid,
            team_id,
            alive,
            in_vehicle,
            is_ai,
            domain,
            role,
            pos_fb,
            seat,
            cues,
        })
    }

    fn read_input_player(input_obj: usize) -> Option<PlayerSnapRaw> {
        let player = guarded_u32(input_obj.wrapping_add(0x24)).unwrap_or(0) as usize;
        read_player_snapshot(player)
    }

    /// Reads a controlled entity's world position (Y-up) via verified `TRANSFORM_FN` (`0x0061_0A20`).
    fn read_entity_pos_fb(ent: usize) -> Option<[f32; 3]> {
        if !crate::ptr::is_user_ptr(ent) {
            return None;
        }
        type TransformFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> *const f32;
        let get_transform: TransformFn = unsafe { std::mem::transmute(TRANSFORM_FN) };
        let mut pos = [0.0f32; 3];
        let ok = crate::host::seh::call(
            || {
                let m = unsafe { get_transform(ent, std::ptr::null_mut()) };
                if m.is_null() {
                    return 0;
                }
                pos[0] = unsafe { *m.add(12) };
                pos[1] = unsafe { *m.add(13) };
                pos[2] = unsafe { *m.add(14) };
                1
            },
            None,
        )
        .unwrap_or(0);
        (ok != 0 && pos.iter().all(|v| v.is_finite())).then_some(pos)
    }

    fn set_entry_input_eia(state_ptr: usize, eia: i32, on: i32) {
        if !crate::ptr::is_user_ptr(state_ptr) {
            return;
        }
        type StateSetFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32, i32);
        let f: StateSetFn = unsafe { std::mem::transmute(STATE_SET_FN) };
        let _ = crate::host::seh::call(
            || {
                unsafe { f(state_ptr as *mut c_void, std::ptr::null_mut(), eia, on) };
                0
            },
            None,
        );
    }

    /// Stores a team's tickets (Conquest) or lives (Rush) for the round's end (`on_mp_round_finalize`).
    fn record_team_tickets(team: Option<u32>, value: i32) {
        match team {
            Some(1) => LIVE_TEAM1_TICKETS.store(value, Ordering::Relaxed),
            Some(2) => LIVE_TEAM2_TICKETS.store(value, Ordering::Relaxed),
            _ => {}
        }
    }

    /// A mode entity's data (entity +0xC), when it looks like a pointer.
    fn entity_data(entity: usize) -> Option<usize> {
        guarded_u32(entity.wrapping_add(0x0C))
            .map(|d| d as usize)
            .filter(|d| crate::ptr::is_user_ptr(*d))
    }

    /// Calls `f(index, entity)` for the active level's entities of `typeinfo` (the run-time type object), at most
    /// `max`, through the level's entity iterator (as `discover_live_capture_points`).
    fn for_each_entity(typeinfo: usize, max: u32, mut f: impl FnMut(u32, usize)) {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        type CreateIterFn = unsafe extern "fastcall" fn(usize, *mut c_void, usize, usize);
        type IterNextFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let create_iter: CreateIterFn = unsafe { std::mem::transmute(ENTITY_MGR_CREATE_ITER) };
        let iter_next: IterNextFn = unsafe { std::mem::transmute(ENTITY_ITER_NEXT) };
        let ptr_ok = |p: usize| crate::ptr::is_user_ptr(p);
        let mut iter_buf = [0u32; 8];
        let _ = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if !ptr_ok(ctx) {
                    return 1;
                }
                let level = unsafe { *((ctx + 0x04) as *const usize) };
                if !ptr_ok(level) {
                    return 1;
                }
                let ent_mgr = unsafe { *((level + 0x04) as *const usize) };
                if !ptr_ok(ent_mgr) {
                    return 1;
                }
                unsafe { create_iter(ent_mgr, std::ptr::null_mut(), iter_buf.as_mut_ptr() as usize, typeinfo) };
                for idx in 0..max {
                    let e = unsafe { iter_next(iter_buf.as_mut_ptr() as usize, std::ptr::null_mut()) };
                    if !ptr_ok(e) {
                        break;
                    }
                    f(idx, e);
                }
                1
            },
            None,
        );
    }

    /// `[dev] round_tickets` (round ROUND-END-STATS): once per level generation, each Conquest ticket counter above
    /// N is set to N through DICE's own setter 0x681A70 (`__thiscall(entity, tickets)`, `ret 4`; it clamps at 0 and
    /// runs 0x6805B0, whose zero raises `OnReachZero` / `OnTeamWins`), so deaths and bleed end the round naturally
    /// within a short live run. Off (0) by default; a test aid only.
    fn apply_dev_round_tickets() {
        let n = DEV_ROUND_TICKETS.load(Ordering::Relaxed);
        let generation = level_generation();
        if n == 0 || DEV_ROUND_TICKETS_GEN.load(Ordering::Acquire) == generation {
            return;
        }
        if let Ok(mut last) = DEV_ROUND_TICKETS_TRY.lock() {
            let now = std::time::Instant::now();
            if last.is_some_and(|t| now.duration_since(t) < std::time::Duration::from_secs(1)) {
                return;
            }
            *last = Some(now);
        }
        type SetTicketsFn = unsafe extern "fastcall" fn(usize, *mut c_void, f32);
        let set: SetTicketsFn = unsafe { std::mem::transmute(AIS_CONQUEST_TICKETS) };
        let target = n as f32;
        let mut seen = 0u32;
        let mut lowered = 0u32;
        for_each_entity(crate::mode_state::TICKET_COUNTER_TYPEINFO, 8, |_, e| {
            seen += 1;
            if let Some(v) = guarded_u32(e + 0x80).map(f32::from_bits).filter(|v| v.is_finite())
                && v > target
            {
                let _ = crate::host::seh::call(
                    || {
                        unsafe { set(e, std::ptr::null_mut(), target) };
                        1
                    },
                    None,
                );
                // the setter leaves a counter alone when its +0x8C is set (review F9b): count what it took
                if guarded_u32(e + 0x80)
                    .map(f32::from_bits)
                    .is_some_and(|now| now <= target)
                {
                    lowered += 1;
                }
            }
        });
        // no counter yet (the level's entities not up, or not Conquest): try again on the next refresh
        if seen == 0 {
            return;
        }
        DEV_ROUND_TICKETS_GEN.store(generation, Ordering::Release);
        crate::host::log_line(&format!(
            "opfor_nemesis: [dev] round_tickets {n}: {lowered} of {seen} ticket counter(s) set to {n} (level generation #{generation})"
        ));
    }

    /// Round BOT-36: the mode's counters and flags as every player sees them (offsets and type objects:
    /// `mode_state.rs`). Flags keep `discover_live_capture_points`'s zone ids (iterator index + 1) and skip the
    /// teams' bases the same way.
    fn read_live_mode() -> crate::mode_state::GameModeSnapshot {
        use crate::mode_state::{
            CounterKind, CounterRead, FlagRead, GameModeSnapshot, KILL_COUNTER_TYPEINFO, LIFE_COUNTER_TYPEINFO,
            TICKET_COUNTER_TYPEINFO,
        };
        let mut snap = GameModeSnapshot::default();
        let f32_at = |a: usize| guarded_u32(a).map(f32::from_bits).filter(|v| v.is_finite());
        let int_at = |a: usize| guarded_u32(a).map(|v| v as i32);
        let team_at = |a: usize| {
            guarded_u32(a)
                .and_then(|t| u16::try_from(t).ok())
                .filter(|t| (1..=4).contains(t))
        };
        for_each_entity(TICKET_COUNTER_TYPEINFO, 8, |_, e| {
            if let Some(data) = entity_data(e)
                && let (Some(team), Some(value)) = (team_at(data + 0xA0), f32_at(e + 0x80))
            {
                snap.counters.push(CounterRead {
                    kind: CounterKind::Tickets,
                    team,
                    value,
                    start: f32_at(e + 0x94),
                    attacker: false,
                    bases_left: None,
                    base_count: None,
                });
            }
        });
        for_each_entity(LIFE_COUNTER_TYPEINFO, 8, |_, e| {
            if let Some(data) = entity_data(e)
                && let (Some(team), Some(lives)) = (team_at(data + 0xD4), int_at(e + 0x84))
            {
                snap.counters.push(CounterRead {
                    kind: CounterKind::Lives,
                    team,
                    value: lives as f32,
                    start: int_at(data + 0xD8).map(|v| v as f32),
                    attacker: guarded_u32(data + 0xDC).is_some_and(|v| v & 0xFF != 0),
                    bases_left: int_at(e + 0x9C).and_then(|v| u32::try_from(v).ok()),
                    base_count: int_at(data + 0x94).and_then(|v| u32::try_from(v).ok()),
                });
            }
        });
        for_each_entity(KILL_COUNTER_TYPEINFO, 8, |_, e| {
            if let Some(data) = entity_data(e)
                && let (Some(team), Some(kills)) = (team_at(data + 0x84), int_at(e + 0x80))
            {
                snap.counters.push(CounterRead {
                    kind: CounterKind::Kills,
                    team,
                    value: kills as f32,
                    start: int_at(e + 0x84).map(|v| v as f32),
                    attacker: false,
                    bases_left: None,
                    base_count: None,
                });
            }
        });
        for_each_entity(CAPTURE_POINT_TYPEINFO, 32, |idx, cp| {
            snap.capture_points += 1;
            let side = |v: Option<u32>| v.and_then(|t| u16::try_from(t).ok()).filter(|t| (1..=4).contains(t));
            let (initial, only_by) = entity_data(cp).map_or((None, None), |d| {
                (side(guarded_u32(d + 0x120)), side(guarded_u32(d + 0x84)))
            });
            if initial.is_some() && initial == only_by {
                return;
            }
            snap.flags.push(FlagRead {
                zone_id: idx + 1,
                owner: team_at(cp + 0x94),
                captured: guarded_u32(cp + 0xAC).is_some_and(|v| v & 0xFF != 0),
            });
        });
        snap
    }

    /// Before a step: the Rush M-COMs synced with the defenders' bases (from the life counter's events), and on a
    /// commander replan step the mode's state read for it (round BOT-36).
    fn refresh_mode(batcher: &mut FrameBatcher, adapter: &OpforNemesisAdapter) {
        apply_dev_round_tickets();
        batcher.sync_rush_bases_left(
            LIVE_RUSH_BASES_LEFT.load(Ordering::Relaxed),
            LIVE_RUSH_BASE_COUNT.load(Ordering::Relaxed),
        );
        // Round BOT-RUSH-1: the M-COMs every half second (a few dozen registered entities), so an arm, a defuse or
        // a stage reaches the use board within one read; the mode state on the commander's replan steps.
        let now = update_clock_s();
        let last = f32::from_bits(LAST_MCOM_READ_S.load(Ordering::Relaxed));
        if now - last >= MCOM_READ_INTERVAL_S || now < last {
            LAST_MCOM_READ_S.store(now.to_bits(), Ordering::Relaxed);
            let (level, reads) = read_live_interactions();
            // Round SIM-6 review: a new level starts a fresh host contract (and header).
            if level != 0 && HOST_CONTRACT_LEVEL.swap(level, Ordering::Relaxed) != level {
                reset_host_contract();
            }
            let _ = batcher.observe_mcoms_on(level, &reads);
        }
        if adapter.mode_state_due() && !batcher.has_mode_snapshot() {
            batcher.set_mode_snapshot(read_live_mode());
        }
    }

    /// Seconds between two reads of the registered interactions.
    const MCOM_READ_INTERVAL_S: f32 = 0.5;
    static LAST_MCOM_READ_S: AtomicU32 = AtomicU32::new(0);

    /// Plain reads for a walk that runs inside one SEH guard (a fault ends the whole walk).
    struct RawMemory;

    impl GameMemory for RawMemory {
        fn read_u32(&self, addr: usize) -> Option<u32> {
            crate::ptr::is_user_ptr(addr).then(|| unsafe { std::ptr::read_volatile(addr as *const u32) })
        }

        fn read_u8(&self, addr: usize) -> Option<u8> {
            crate::ptr::is_user_ptr(addr).then(|| unsafe { std::ptr::read_volatile(addr as *const u8) })
        }
    }

    /// The server level's entity owner (the game context +0x04; 0x567DF0 stores it there and at the level +0x84):
    /// it tells one level's interactions from another's. 0 when unreadable.
    fn level_owner() -> usize {
        type CtxFn = unsafe extern "cdecl" fn() -> usize;
        let get_ctx: CtxFn = unsafe { std::mem::transmute(SERVER_GAME_CONTEXT_INSTANCE) };
        let mut owner = 0usize;
        let _ = crate::host::seh::call(
            || {
                let ctx = unsafe { get_ctx() };
                if crate::ptr::is_user_ptr(ctx) {
                    owner = unsafe { *((ctx + 0x04) as *const usize) };
                }
                1
            },
            None,
        );
        if crate::ptr::is_user_ptr(owner) { owner } else { 0 }
    }

    /// Every `ServerInteractionEntity` alive, registered by the create and destroy detours (round BOT-RUSH-1).
    static INTERACTIONS: Mutex<crate::mcom_watch::InteractionRegistry> =
        Mutex::new(crate::mcom_watch::InteractionRegistry::new());
    static ORIG_INTERACTION_CREATE: AtomicUsize = AtomicUsize::new(0);
    static ORIG_INTERACTION_DTOR: AtomicUsize = AtomicUsize::new(0);

    fn registry() -> std::sync::MutexGuard<'static, crate::mcom_watch::InteractionRegistry> {
        INTERACTIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    // Both detours lock and allocate (a BTreeMap insert) inside an `extern "thiscall"` fn: a panic there aborts the
    // process (no catch_unwind); a poisoned lock is already taken over (registry()). Review R2-3, accepted as is.

    /// `GameInteractionEntityData`'s create (0x6FDC20, through the factory record slot 0x01427B90): two stack
    /// arguments, `ret 8`, the entity (or 0) in eax; ecx is passed through untouched. The new entity is registered
    /// with the level owner of the moment.
    unsafe extern "thiscall" fn interaction_create_detour(this: usize, info: usize, memory: usize) -> usize {
        type CreateFn = unsafe extern "thiscall" fn(usize, usize, usize) -> usize;
        let orig: CreateFn = unsafe { std::mem::transmute(ORIG_INTERACTION_CREATE.load(Ordering::Acquire)) };
        let entity = unsafe { orig(this, info, memory) };
        if entity != 0 {
            let owner = level_owner();
            registry().insert(entity, owner);
        }
        entity
    }

    /// `ServerInteractionEntity`'s scalar deleting destructor (vtable 0x01423AA8 slot 3, 0x6A83E0): `this` in ecx,
    /// the flags on the stack, `ret 4`. The entity leaves the registry before it is destroyed.
    unsafe extern "thiscall" fn interaction_dtor_detour(this: usize, flags: u32) -> usize {
        type DtorFn = unsafe extern "thiscall" fn(usize, u32) -> usize;
        registry().remove(this);
        let orig: DtorFn = unsafe { std::mem::transmute(ORIG_INTERACTION_DTOR.load(Ordering::Acquire)) };
        unsafe { orig(this, flags) }
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualProtect(address: *mut c_void, size: usize, new_protect: u32, old_protect: *mut u32) -> i32;
    }

    /// Points the code pointer at `slot` (a vtable or factory record entry in the exe's read-only data) at
    /// `replacement`, only when it holds `expected`: the original, or `None` (another build, or already patched).
    unsafe fn patch_code_pointer(slot: usize, expected: usize, replacement: usize) -> Option<usize> {
        let p = slot as *mut usize;
        if unsafe { std::ptr::read_volatile(p) } != expected {
            return None;
        }
        let mut old = 0u32;
        if unsafe { VirtualProtect(p.cast(), 4, 0x04, &raw mut old) } == 0 {
            return None;
        }
        unsafe { std::ptr::write_volatile(p, replacement) };
        let mut ignored = 0u32;
        unsafe { VirtualProtect(p.cast(), 4, old, &raw mut ignored) };
        Some(expected)
    }

    /// Round BOT-RUSH-1: registers every server interaction at creation and forgets it at destruction (the only way
    /// to find the M-COMs: the per-type iterator never lists them). Installed before any level loads.
    fn install_interaction_registry() -> usize {
        use crate::mcom_watch as mw;
        // The originals are stored before the slots point at the detours.
        ORIG_INTERACTION_CREATE.store(mw::INTERACTION_CREATE, Ordering::Release);
        ORIG_INTERACTION_DTOR.store(mw::INTERACTION_DTOR, Ordering::Release);
        let create = unsafe {
            patch_code_pointer(
                mw::INTERACTION_CREATE_SLOT,
                mw::INTERACTION_CREATE,
                interaction_create_detour as *const () as usize,
            )
        };
        let dtor = create.and_then(|_| unsafe {
            patch_code_pointer(
                mw::INTERACTION_DTOR_SLOT,
                mw::INTERACTION_DTOR,
                interaction_dtor_detour as *const () as usize,
            )
        });
        // MERGE-T8 review R2-1: never the create hook alone. Without the destructor hook freed interactions would stay
        // registered (and the base destructor 0x006A2007 leaves the very vtable the reader's liveness test checks), so
        // the create slot gets its original back and neither is hooked.
        let create = if create.is_some() && dtor.is_none() {
            let restored = unsafe {
                patch_code_pointer(
                    mw::INTERACTION_CREATE_SLOT,
                    interaction_create_detour as *const () as usize,
                    mw::INTERACTION_CREATE,
                )
            };
            crate::host::log_line(&format!(
                "opfor_nemesis: interaction registry: destroy slot 0x01423AB4 not hooked, create slot 0x01427B90 {}",
                if restored.is_some() {
                    "restored"
                } else {
                    "NOT restored (unexpected pointer)"
                }
            ));
            None
        } else {
            create
        };
        crate::host::log_line(&format!(
            "opfor_nemesis: interaction registry: create 0x01427B90 {}, destroy 0x01423AB4 {}",
            if create.is_some() {
                "hooked"
            } else {
                "NOT hooked (unexpected pointer)"
            },
            if dtor.is_some() { "hooked" } else { "NOT hooked" },
        ));
        usize::from(create.is_some()) + usize::from(dtor.is_some())
    }

    /// An entity's transform (`TRANSFORM_FN`): its position and forward axis (rows +0x30 and +0x20), Frostbite.
    fn read_entity_transform_fb(ent: usize) -> Option<([f32; 3], [f32; 3])> {
        if !crate::ptr::is_user_ptr(ent) {
            return None;
        }
        type TransformFn = unsafe extern "fastcall" fn(usize, *mut c_void) -> *const f32;
        let get_transform: TransformFn = unsafe { std::mem::transmute(TRANSFORM_FN) };
        let mut m = [0.0f32; 16];
        let ok = crate::host::seh::call(
            || {
                let p = unsafe { get_transform(ent, std::ptr::null_mut()) };
                if p.is_null() {
                    return 0;
                }
                for (i, v) in m.iter_mut().enumerate() {
                    *v = unsafe { *p.add(i) };
                }
                1
            },
            None,
        )
        .unwrap_or(0);
        let pos = [m[12], m[13], m[14]];
        let fwd = [m[8], m[9], m[10]];
        (ok != 0 && pos.iter().chain(&fwd).all(|v| v.is_finite())).then_some((pos, fwd))
    }

    /// (level owner, total registered, the level's, arm, defuse) of the last `interactions registered` line.
    static REGISTRY_LOGGED: Mutex<(usize, usize, usize, usize, usize)> = Mutex::new((0, 0, 0, 0, 0));

    /// Round BOT-37: the level's arm / defuse interactions (`crate::mcom_watch`). Since round BOT-RUSH-1 from the
    /// creation registry: (the level owner, the reads). An entity that no longer reads as an interaction (its
    /// memory was reused) is forgotten. Logs an `interactions registered` line when the counts change.
    fn read_live_interactions() -> (usize, Vec<crate::mcom_watch::InteractionRead>) {
        use crate::mcom_watch as mw;
        let level = level_owner();
        // MERGE-T8 review R2-2: the registry lock is held for the whole walk, so the destructor detour (which removes
        // under the same lock before it calls DICE's destructor) cannot free an entity while it is read. The walk makes
        // no engine call that creates or destroys entities (TRANSFORM_FN 0x610A20 and read_interaction only read), so
        // the lock is never taken twice on one thread.
        let mut reg = registry();
        let (entities, total, inserts, removals, dropped) =
            (reg.level(level), reg.len(), reg.inserts, reg.removals, reg.dropped);
        let mut out = Vec::new();
        let mut gone = Vec::new();
        for e in entities {
            // STALE-PTR-1: the transform is a game call: only on an entity that still is an interaction (a missed
            // destructor or an old level's entry would hand it freed memory)
            if guarded_u32(e) != Some(mw::INTERACTION_VTABLE) {
                gone.push(e);
                continue;
            }
            let transform = read_entity_transform_fb(e);
            let mut read = None;
            let ok = crate::host::seh::call(
                || {
                    read = mw::read_interaction(&RawMemory, e, transform);
                    1
                },
                None,
            )
            .is_ok();
            match read {
                Some(r) => out.push(r),
                None if !ok || guarded_u32(e) != Some(mw::INTERACTION_VTABLE) => gone.push(e),
                None => {}
            }
        }
        for e in &gone {
            reg.forget(*e);
        }
        drop(reg);
        let arm = out.iter().filter(|r| r.kind == mw::IE_ARM_SDK).count();
        let defuse = out.iter().filter(|r| r.kind == mw::IE_DEFUSE_SDK).count();
        let now = (level, total, out.len(), arm, defuse);
        if let Ok(mut last) = REGISTRY_LOGGED.try_lock()
            && *last != now
        {
            *last = now;
            let p = out
                .iter()
                .find(|r| r.kind == mw::IE_ARM_SDK)
                .map(|r| r.params)
                .unwrap_or_default();
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_mode","kind":"interactions registered","level":"{level:#x}","registered":{total},"read":{},"arm":{arm},"defuse":{defuse},"gone":{},"inserts":{inserts},"removals":{removals},"dropped":{dropped},"arm_hold_s":{:?},"radius_m":{:?},"angle_deg":{:?},"occlusion":{}}}"#,
                out.len(),
                gone.len(),
                p.hold_s.unwrap_or(-1.0),
                p.radius_m.unwrap_or(-1.0),
                p.angle_deg.unwrap_or(-1.0),
                p.occlusion_test,
            ));
        }
        (level, out)
    }

    /// Dispatches a Nemesis `BotControlOutput` directly to a live Frostbite AI input object
    /// using the verified original trampolines (avoiding detour re-entrancy) under SEH.
    fn apply_nemesis_output(input_obj: usize, pos_fb: Option<[f32; 3]>, in_vehicle: bool, output: &BotControlOutput) {
        match output {
            BotControlOutput::HybridOrder(ord) => {
                let tramp = unsafe { TRAMP_SLOT15 };
                if tramp != 0 && ord.target_pos_fb.iter().all(|v| v.is_finite()) {
                    type Slot15Fn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const [f32; 3]);
                    let f: Slot15Fn = unsafe { std::mem::transmute(tramp) };
                    let target = ord.target_pos_fb;
                    let _ = crate::host::seh::call(
                        || {
                            unsafe { f(input_obj as *mut c_void, std::ptr::null_mut(), &target) };
                            0
                        },
                        None,
                    );
                }
            }
            BotControlOutput::DirectInput(inp) => {
                // 1. Infantry movement projection onto verified Slot 15 when on foot.
                if !in_vehicle
                    && let Some(p) = pos_fb
                    && (inp.move_forward.abs() > 0.05 || inp.move_strafe.abs() > 0.05)
                {
                    let tramp15 = unsafe { TRAMP_SLOT15 };
                    if tramp15 != 0 {
                        let (sy, cy) = inp.aim_yaw_rad.sin_cos();
                        // Forward in FB Y-up matches `nemesis_dir_to_fb_yaw_pitch`: (-sin(yaw), 0, cos(yaw)); right
                        // (-cos(yaw), 0, -sin(yaw)).
                        let dx = -sy * inp.move_forward - cy * inp.move_strafe;
                        let dz = cy * inp.move_forward - sy * inp.move_strafe;
                        let target = [p[0] + dx * 3.0, p[1], p[2] + dz * 3.0];
                        if target.iter().all(|v| v.is_finite()) {
                            type Slot15Fn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const [f32; 3]);
                            let f: Slot15Fn = unsafe { std::mem::transmute(tramp15) };
                            let _ = crate::host::seh::call(
                                || {
                                    unsafe { f(input_obj as *mut c_void, std::ptr::null_mut(), &target) };
                                    0
                                },
                                None,
                            );
                        }
                    }
                }
                // 2. Aim yaw/pitch via verified Slot 4.
                let tramp4 = unsafe { TRAMP_SLOT4 };
                if tramp4 != 0 && inp.aim_yaw_rad.is_finite() && inp.aim_pitch_rad.is_finite() {
                    type Slot4Fn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, f32, f32);
                    let f: Slot4Fn = unsafe { std::mem::transmute(tramp4) };
                    let _ = crate::host::seh::call(
                        || {
                            unsafe {
                                f(
                                    input_obj as *mut c_void,
                                    std::ptr::null_mut(),
                                    inp.aim_yaw_rad,
                                    inp.aim_pitch_rad,
                                )
                            };
                            0
                        },
                        None,
                    );
                }
                // 3. Discrete combat actions via verified Slot 2 (6 = fire, 11 = reload).
                let tramp2 = unsafe { TRAMP_SLOT2 };
                if tramp2 != 0 {
                    type Slot2Fn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32, i32);
                    let f: Slot2Fn = unsafe { std::mem::transmute(tramp2) };
                    let _ = crate::host::seh::call(
                        || {
                            unsafe {
                                f(
                                    input_obj as *mut c_void,
                                    std::ptr::null_mut(),
                                    6,
                                    i32::from(inp.fire_primary),
                                );
                                f(
                                    input_obj as *mut c_void,
                                    std::ptr::null_mut(),
                                    11,
                                    i32::from(inp.reload),
                                );
                            };
                            0
                        },
                        None,
                    );
                }
                // 4. Vehicle & aircraft 6-DOF analog axes via verified Slot 3.
                let tramp3 = unsafe { TRAMP_SLOT3 };
                let steer_or_roll = if inp.vehicle_roll.abs() > 1e-3 {
                    inp.vehicle_roll
                } else {
                    inp.vehicle_steer
                };
                let throttle_or_coll = if inp.vehicle_collective.abs() > 1e-3 {
                    inp.vehicle_collective
                } else {
                    inp.vehicle_throttle
                };
                if tramp3 != 0
                    && (steer_or_roll.abs() > 1e-3
                        || inp.vehicle_pitch.abs() > 1e-3
                        || throttle_or_coll.abs() > 1e-3
                        || inp.vehicle_brake.abs() > 1e-3
                        || inp.vehicle_yaw.abs() > 1e-3)
                {
                    type Slot3Fn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32, f32);
                    let f: Slot3Fn = unsafe { std::mem::transmute(tramp3) };
                    let _ = crate::host::seh::call(
                        || {
                            unsafe {
                                // Slot 3 takes BOT-CTL-3's table indices: 0 throttle, 1 strafe, 2 brake, 3 yaw,
                                // 4 pitch, 5 roll (BOT-07-RE side finding: the indices were steer 0, pitch 1,
                                // throttle 2, brake 3, yaw 4). Cars and tanks steer with yaw; aircraft also roll.
                                let yaw = if inp.vehicle_yaw.abs() > 1e-3 {
                                    inp.vehicle_yaw
                                } else {
                                    inp.vehicle_steer
                                };
                                f(input_obj as *mut c_void, std::ptr::null_mut(), 0, throttle_or_coll);
                                f(input_obj as *mut c_void, std::ptr::null_mut(), 2, inp.vehicle_brake);
                                f(input_obj as *mut c_void, std::ptr::null_mut(), 3, yaw);
                                if inp.vehicle_pitch.abs() > 1e-3 {
                                    f(input_obj as *mut c_void, std::ptr::null_mut(), 4, inp.vehicle_pitch);
                                }
                                if inp.vehicle_roll.abs() > 1e-3 {
                                    f(input_obj as *mut c_void, std::ptr::null_mut(), 5, inp.vehicle_roll);
                                }
                            };
                            0
                        },
                        None,
                    );
                }
                // 5. Discrete EntryInputState actions (jump/chute, fire, reload, crouch, sprint, interact/seat).
                write_entry_input_guarded(
                    input_obj.wrapping_add(0x28),
                    inp,
                    matches!(inp.seat_command, SeatCommand::Mount { .. } | SeatCommand::Dismount),
                );
            }
        }
    }

    /// Returns `true` when the active session is Singleplayer/Campaign (`start_type == 3 | 4`),
    /// so DICE's campaign AI always runs 100% natively untouched.
    #[inline]
    pub(super) fn is_singleplayer_session() -> bool {
        matches!(crate::host::last_start_type(), Some(3 | 4))
    }

    unsafe extern "cdecl" fn on_slot7_push(input_obj: usize, dt_bits: u32, ret_addr: usize) {
        if is_singleplayer_session() {
            return;
        }
        let dt = f32::from_bits(dt_bits);
        let Some(ps) = read_input_player(input_obj) else {
            return;
        };
        let pid = ps.pid;
        probe_log(|| {
            let p = ps.pos_fb.unwrap_or([0.0; 3]);
            format!(
                "ais_rest2: slot7 pid={pid} ai={} team={} alive={} veh={} dom={:?} pos=({:.1},{:.1},{:.1}) dt={dt:.4} obj={input_obj:#010X} ret={ret_addr:#010X}",
                u8::from(ps.is_ai),
                ps.team_id,
                u8::from(ps.alive),
                u8::from(ps.in_vehicle),
                ps.domain,
                p[0],
                p[1],
                p[2],
            )
        });

        // AIS-rest2 step 4 write tests: `[dev] ai_hold_jump = <pid>` and `ai_hold_throttle = <pid>`.
        let hold_pid = AIS_HOLD_JUMP_PID.load(Ordering::Relaxed);
        if hold_pid != u32::MAX && pid == hold_pid {
            set_entry_input_eia(input_obj.wrapping_add(0x28), EIA_JUMP, 1);
        }
        let throttle_pid = AIS_HOLD_THROTTLE_PID.load(Ordering::Relaxed);
        if throttle_pid != u32::MAX && pid == throttle_pid {
            let tramp3 = unsafe { TRAMP_SLOT3 };
            if tramp3 != 0 {
                type Slot3Fn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32, f32);
                let f: Slot3Fn = unsafe { std::mem::transmute(tramp3) };
                let _ = crate::host::seh::call(
                    || {
                        // Throttle is table index 0 (BOT-CTL-3; 2 is the brake).
                        unsafe { f(input_obj as *mut c_void, std::ptr::null_mut(), 0, 1.0) };
                        0
                    },
                    None,
                );
            }
        }

        if !NEMESIS_AI_ACTIVE.load(Ordering::Relaxed) {
            return;
        }

        // Ingest ALL players (AI + human) into the per-frame batcher (1 Nemesis step per server frame).
        let maybe_out = if let (Ok(mut batcher_guard), Ok(mut adapter_guard)) =
            (FRAME_BATCHER.try_lock(), GLOBAL_ADAPTER.try_lock())
            && let (Some(batcher), Some(adapter)) = (batcher_guard.as_mut(), adapter_guard.as_mut())
        {
            refresh_mode(batcher, adapter);
            let out = batcher.observe_and_maybe_step(
                adapter,
                pid,
                ps.team_id,
                ps.is_ai,
                ps.alive,
                ps.in_vehicle,
                ps.domain,
                ps.role,
                ps.pos_fb,
                dt,
                LIVE_TEAM1_TICKETS.load(Ordering::Relaxed),
                LIVE_TEAM2_TICKETS.load(Ordering::Relaxed),
            );
            batcher.observe_cues(pid, ps.cues);
            out
        } else {
            None
        };

        // Only apply control outputs to AI bots; human players are observation-only.
        if ps.is_ai
            && let Some(out) = maybe_out
        {
            apply_nemesis_output(input_obj, ps.pos_fb, ps.in_vehicle, &out);
        }
    }

    unsafe extern "cdecl" fn on_slot2_action(input_obj: usize, action_idx: i32, value: i32, ret_addr: usize) {
        let (pid, is_ai) = read_input_player(input_obj).map_or((0, false), |p| (p.pid, p.is_ai));
        probe_log(|| {
            format!(
                "ais_rest2: slot2 pid={pid} ai={} act={action_idx} val={value} ret={ret_addr:#010X}",
                u8::from(is_ai)
            )
        });
    }

    unsafe extern "cdecl" fn on_slot3_analog(input_obj: usize, index: i32, level_bits: u32, ret_addr: usize) {
        let level = f32::from_bits(level_bits);
        let (pid, is_ai) = read_input_player(input_obj).map_or((0, false), |p| (p.pid, p.is_ai));
        probe_log(|| {
            format!(
                "ais_rest2: slot3 pid={pid} ai={} idx={index} lvl={level:.3} ret={ret_addr:#010X}",
                u8::from(is_ai)
            )
        });
    }

    unsafe extern "cdecl" fn on_slot4_aim(input_obj: usize, yaw_bits: u32, pitch_bits: u32, ret_addr: usize) {
        let yaw = f32::from_bits(yaw_bits);
        let pitch = f32::from_bits(pitch_bits);
        let (pid, is_ai) = read_input_player(input_obj).map_or((0, false), |p| (p.pid, p.is_ai));
        probe_log(|| {
            format!(
                "ais_rest2: slot4 pid={pid} ai={} yaw={yaw:.3} pitch={pitch:.3} ret={ret_addr:#010X}",
                u8::from(is_ai)
            )
        });
    }

    unsafe extern "cdecl" fn on_slot15_move(input_obj: usize, pos_ptr: usize, ret_addr: usize) {
        let (pid, is_ai) = read_input_player(input_obj).map_or((0, false), |p| (p.pid, p.is_ai));
        let mut pos = [0.0f32; 3];
        if crate::ptr::is_user_ptr(pos_ptr) {
            let _ = crate::host::seh::call(
                || {
                    let p = pos_ptr as *const f32;
                    pos[0] = unsafe { *p };
                    pos[1] = unsafe { *p.add(1) };
                    pos[2] = unsafe { *p.add(2) };
                    0
                },
                None,
            );
            if is_ai
                && pid != 0
                && pos.iter().all(|v| v.is_finite())
                && let Ok(mut guard) = FRAME_BATCHER.try_lock()
                && let Some(batcher) = guard.as_mut()
            {
                batcher.update_move_target(pid, pos);
            }
        }
        probe_log(|| {
            format!(
                "ais_rest2: slot15 pid={pid} ai={} pos=({:.1},{:.1},{:.1}) ret={ret_addr:#010X}",
                u8::from(is_ai),
                pos[0],
                pos[1],
                pos[2]
            )
        });
    }

    unsafe extern "cdecl" fn on_soldier_pose(iface_obj: usize, pose: i32, ret_addr: usize) {
        probe_log(|| format!("ais_rest2: pose iface={iface_obj:#010X} pose={pose} ret={ret_addr:#010X}"));
    }

    unsafe extern "cdecl" fn on_conquest_tickets(counter_obj: usize, new_val_bits: u32, ret_addr: usize) {
        let val = f32::from_bits(new_val_bits);
        if val.is_finite() {
            let team = entity_data(counter_obj).and_then(|d| guarded_u32(d + 0xA0));
            record_team_tickets(team, val.round() as i32);
        }
        probe_log(|| format!("ais_rest2: tickets obj={counter_obj:#010X} val={val:.2} ret={ret_addr:#010X}"));
    }

    unsafe extern "cdecl" fn on_rush_lives(counter_obj: usize, amount: i32, ret_addr: usize) {
        let cur = guarded_u32(counter_obj.wrapping_add(0x84)).unwrap_or(0) as i32;
        // the lives after this call (it takes `amount`; BOT-GS-8: a death is 0x689200(1))
        let team = entity_data(counter_obj).and_then(|d| guarded_u32(d + 0xD4));
        record_team_tickets(team, cur.saturating_sub(amount).max(0));
        probe_log(|| {
            format!("ais_rest2: rush_lives obj={counter_obj:#010X} cur={cur} delta={amount} ret={ret_addr:#010X}")
        });
    }

    unsafe extern "cdecl" fn on_rush_event(counter_obj: usize, event_ptr: usize, ret_addr: usize) {
        let bases_left = guarded_u32(counter_obj.wrapping_add(0x9C)).unwrap_or(0) as i32;
        let event_hash = guarded_u32(event_ptr).unwrap_or(event_ptr as u32);
        // +0x9C is the bases (stages) left, the defenders' only (BOT-GS-8: `Attacker` data +0xDC false)
        if let Some(data) = entity_data(counter_obj)
            && guarded_u32(data + 0xDC).is_some_and(|v| v & 0xFF == 0)
        {
            LIVE_RUSH_BASES_LEFT.store(bases_left, Ordering::Relaxed);
            if let Some(n) = guarded_u32(data + 0x94) {
                LIVE_RUSH_BASE_COUNT.store(n as i32, Ordering::Relaxed);
            }
        }
        probe_log(|| {
            format!(
                "ais_rest2: rush_event obj={counter_obj:#010X} hash={event_hash:#010X} bases_left={bases_left} ret={ret_addr:#010X}"
            )
        });
    }

    unsafe extern "cdecl" fn on_bfire(bfire_obj: usize, slot: u32, ret_addr: usize) {
        let action_obj = guarded_u32(bfire_obj.wrapping_add(0x10)).unwrap_or(0) as usize;
        let action_vt = if action_obj >= 0x1_0000 {
            guarded_u32(action_obj).unwrap_or(0)
        } else {
            0
        };
        probe_log(|| {
            format!(
                "ais_rest2: bfire_s{slot} obj={bfire_obj:#010X} act={action_obj:#010X} vt={action_vt:#010X} ret={ret_addr:#010X}"
            )
        });
    }

    // Naked x86 trampolines: `pushad` (32B) + `pushfd` (4B) = 0x24 bytes above caller return address.
    // Original stack layout before call: [esp+0x24] = ret_addr, [esp+0x28] = arg1, [esp+0x2C] = arg2.
    #[unsafe(naked)]
    unsafe extern "C" fn slot7_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "push eax",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_slot7_push,
            tramp = sym TRAMP_SLOT7,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn slot2_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "mov ebx, [esp + 0x2C]",
            "push eax",
            "push ebx",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 16",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_slot2_action,
            tramp = sym TRAMP_SLOT2,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn slot3_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "mov ebx, [esp + 0x2C]",
            "push eax",
            "push ebx",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 16",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_slot3_analog,
            tramp = sym TRAMP_SLOT3,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn slot4_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "mov ebx, [esp + 0x2C]",
            "push eax",
            "push ebx",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 16",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_slot4_aim,
            tramp = sym TRAMP_SLOT4,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn slot15_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "push eax",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_slot15_move,
            tramp = sym TRAMP_SLOT15,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn pose_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "push eax",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_soldier_pose,
            tramp = sym TRAMP_POSE,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn tickets_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "push eax",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_conquest_tickets,
            tramp = sym TRAMP_TICKETS,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn rush_lives_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "push eax",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_rush_lives,
            tramp = sym TRAMP_RUSH_LIVES,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn rush_event_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "mov edx, [esp + 0x28]",
            "push eax",
            "push edx",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_rush_event,
            tramp = sym TRAMP_RUSH_EVENT,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn bfire_s5_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "push eax",
            "push 5",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_bfire,
            tramp = sym TRAMP_BFIRE_S5,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn bfire_s10_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "push eax",
            "push 10",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_bfire,
            tramp = sym TRAMP_BFIRE_S10,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn bfire_s13_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x24]",
            "push eax",
            "push 13",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_bfire,
            tramp = sym TRAMP_BFIRE_S13,
        );
    }

    // ---- Combat area guard and combat log (round BOT-38) ---------------------------------------------------------

    /// `ServerCombatAreaTriggerEntity`'s run-time type object (its `getType`, `0x006F_7AE0`).
    const COMBAT_AREA_TYPEINFO: usize = 0x01BF_36E0;
    /// A combat area's list of the players outside it (`+0x7C` begin, `+0x80` end; `0x0072_9AB0`).
    const COMBAT_AREA_OUTSIDE_BEGIN: usize = 0x7C;
    const COMBAT_AREA_OUTSIDE_END: usize = 0x80;
    /// The player-killed handler (`thiscall (victim, killer, damage, ...)`; BOT-SCO-1).
    const PLAYER_KILLED: usize = 0x0086_DC90;
    const PLAYER_KILLED_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];
    static mut TRAMP_PLAYER_KILLED: usize = 0;
    /// Seconds left on a combat area's countdown below which a death is the area's (round BOT-38).
    const AREA_COUNTDOWN_END_S: f32 = 0.5;

    /// The players the game lists outside a combat area with their seconds left, refreshed every quarter second.
    static OUTSIDE: Mutex<(f32, Vec<(usize, f32)>)> = Mutex::new((-1.0, Vec::new()));
    /// The Rush defenders' bases left when the guard last saw them (a change moves the areas).
    static GUARD_BASES_LEFT: AtomicI32 = AtomicI32::new(-1);
    static AREAS_LOGGED: AtomicBool = AtomicBool::new(false);

    fn outside_players(now: f32) -> Vec<(usize, f32)> {
        let Ok(mut g) = OUTSIDE.try_lock() else {
            return Vec::new();
        };
        if g.0 >= 0.0 && now - g.0 < 0.25 {
            return g.1.clone();
        }
        let mut list = Vec::new();
        let mut areas = 0u32;
        for_each_entity(COMBAT_AREA_TYPEINFO, 32, |_, e| {
            areas += 1;
            let begin = guarded_u32(e + COMBAT_AREA_OUTSIDE_BEGIN).unwrap_or(0) as usize;
            let end = guarded_u32(e + COMBAT_AREA_OUTSIDE_END).unwrap_or(0) as usize;
            list.extend(crate::area_guard::listed_players(begin, end, guarded_u32));
        });
        if areas > 0 && !AREAS_LOGGED.swap(true, Ordering::Relaxed) {
            crate::host::log_line(&format!("area_guard: {areas} combat area(s) on the level"));
        }
        *g = (now, list.clone());
        list
    }

    /// The guard's step for one virtual bot: a bot the game lists outside its combat area walks back (its input is
    /// replaced while it is outside), and its objective becomes its team's front.
    fn area_guard_step(player: usize, ps: &PlayerSnapRaw, now: f32, out: &mut Option<BotControlOutput>) {
        let Ok(mut bg) = FRAME_BATCHER.try_lock() else {
            return;
        };
        let Some(batcher) = bg.as_mut() else {
            return;
        };
        let bases_left = LIVE_RUSH_BASES_LEFT.load(Ordering::Relaxed);
        if GUARD_BASES_LEFT.swap(bases_left, Ordering::Relaxed) != bases_left && bases_left >= 0 {
            batcher.guard_mut().reset_fronts();
            batcher.retarget_all();
        }
        let (true, Some(pos)) = (ps.alive, ps.pos_fb) else {
            batcher.guard_mut().forget(ps.pid);
            return;
        };
        let outside = outside_players(now).iter().any(|o| o.0 == player);
        let picked = batcher.picked_objective(ps.pid);
        let was_blocked = picked.is_some_and(|o| batcher.guard_mut().is_blocked(ps.team_id, o));
        let crate::area_guard::GuardAction::ReturnTo(goal) = batcher
            .guard_mut()
            .observe(now, ps.pid, ps.team_id, pos, outside, picked)
        else {
            return;
        };
        // Only when this observation made the front (FIX-T7-BOTS: an airborne bot outside makes none, and is not
        // retargeted or logged every frame). `front` is the front itself; `goal` where this bot walks back to (before,
        // the line logged the goal as `front`).
        if let Some(o) = picked
            && !was_blocked
            && batcher.guard_mut().is_blocked(ps.team_id, o)
        {
            batcher.retarget_heading_to(ps.team_id, o);
            let front = batcher.guard_mut().front_for(ps.team_id, o);
            crate::host::log_line(&format!(
                "{{\"ev\":\"area_guard\",\"t\":{now:.1},\"pid\":{},\"team\":{},\"pos\":[{:.1},{:.1},{:.1}],\"front\":[{:.1},{:.1},{:.1}],\"goal\":[{:.1},{:.1},{:.1}],\"objective\":[{:.1},{:.1},{:.1}],\"turned_back\":{}}}",
                ps.pid,
                ps.team_id,
                pos[0],
                pos[1],
                pos[2],
                front[0],
                front[1],
                front[2],
                goal[0],
                goal[1],
                goal[2],
                o[0],
                o[1],
                o[2],
                batcher.guard_mut().turned_back
            ));
        }
        if ps.in_vehicle {
            return;
        }
        if let Some(BotControlOutput::DirectInput(inp)) = out.as_mut()
            && let Some((forward, strafe, yaw)) = crate::area_guard::walk_toward(pos, goal)
        {
            inp.move_forward = forward;
            inp.move_strafe = strafe;
            inp.aim_yaw_rad = yaw;
            inp.aim_pitch_rad = 0.0;
            inp.sprint = true;
            inp.fire_primary = false;
        }
    }

    /// Every virtual bot's hands (round BOT-38, `crate::weapon_select`).
    static HANDS: Mutex<BTreeMap<u32, crate::weapon_select::WeaponSelect>> = Mutex::new(BTreeMap::new());
    /// Each virtual bot's fall watch and whether its parachute is asked for (round BOT-38).
    static FALLS: Mutex<BTreeMap<u32, (crate::fall_watch::FallWatch, bool)>> = Mutex::new(BTreeMap::new());

    /// A virtual bot falling on foot holds its parachute key (`crate::fall_watch`); logs the first ask of each fall.
    fn fall_step(inp: &mut FrostbiteEntryInputState, ps: &PlayerSnapRaw, now: f32) {
        let Ok(mut m) = FALLS.try_lock() else {
            return;
        };
        let (watch, asked) = m.entry(ps.pid).or_default();
        let pos = match ps.pos_fb {
            Some(p) if ps.alive && !ps.in_vehicle => p,
            _ => {
                watch.reset();
                *asked = false;
                return;
            }
        };
        let chute = watch.step(now, pos[1]);
        if chute && !*asked {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_chute","t":{now:.1},"pid":{},"pos":[{:.1},{:.1},{:.1}]}}"#,
                ps.pid, pos[0], pos[1], pos[2]
            ));
        }
        *asked = chute;
        inp.deploy_parachute |= chute;
    }

    /// A gadget request becomes one use (out, use, away); an enemy puts it away at once.
    fn hands_step(inp: &mut FrostbiteEntryInputState, pid: u32, now: f32) {
        let uses = inp.use_gadget || inp.heal_or_revive || inp.repair || inp.resupply;
        let req = crate::weapon_select::HandsRequest {
            gadget_slot: crate::weapon_select::requested_slot(inp.desired_slot, uses),
            engaging: inp.fire_primary,
        };
        let Ok(mut m) = HANDS.try_lock() else {
            return;
        };
        let p = m.entry(pid).or_default().step(now, req);
        inp.desired_slot = p.gadget_slot;
        inp.use_gadget = false;
        inp.heal_or_revive = false;
        inp.repair = false;
        inp.resupply = false;
        inp.fire_primary |= p.use_gadget;
        inp.switch_primary = p.switch_primary;
    }

    /// Every virtual bot's launcher switch (round BOT-TARGET-DOMAIN, `crate::weapon_state::LauncherSwitch`).
    static LAUNCHERS: Mutex<BTreeMap<u32, crate::weapon_state::LauncherSwitch>> = Mutex::new(BTreeMap::new());

    /// Takes the launcher out while Nemesis asks for it and puts it away after; the trigger waits for it to be in
    /// hand. A rocket fired is logged (`bot_rocket`). Returns whether the launcher is wanted or in hand (the sidearm
    /// switch then stays out of it).
    fn launcher_step(
        inp: &mut FrostbiteEntryInputState,
        pid: u32,
        now: f32,
        w: &crate::weapon_state::SoldierWeapons,
        soldier: usize,
        want: bool,
    ) -> bool {
        // The kit's launcher slot by its weapon class (round BOT-TARGET-DOMAIN-2: an Assault's 40 mm too).
        let Some(slot) = crate::weapon_state::launcher_slot(w) else {
            if want {
                inp.fire_primary = false;
            }
            return want;
        };
        let in_hand = w.current == slot;
        if !want && !in_hand {
            return false;
        }
        let Ok(mut m) = LAUNCHERS.try_lock() else {
            inp.fire_primary = false;
            return true;
        };
        let (select, trigger) = m.entry(pid).or_default().step(now, want, w.current, slot);
        if let Some(to) = select {
            let ok = select_slot(soldier, to);
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_weapon","t":{now:.1},"pid":{pid},"from":{},"to":{to},"ok":{ok},"slots":{}}}"#,
                w.current,
                slots_json(w)
            ));
        }
        if !trigger || !want {
            inp.fire_primary = false;
        } else if inp.fire_primary {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_rocket","t":{now:.1},"pid":{pid},"left":{},"wc":{}}}"#,
                crate::weapon_state::launcher_rounds(w).map_or(-1, i64::from),
                w.classes.get(slot as usize).copied().flatten().map_or(-1, i64::from)
            ));
        }
        true
    }

    /// Every virtual bot's AT-mine switch (round BOT-TARGET-DOMAIN-2; the launcher's switch on the mines' slot).
    static MINES: Mutex<BTreeMap<u32, crate::weapon_state::LauncherSwitch>> = Mutex::new(BTreeMap::new());

    /// Takes the AT mines out while Nemesis lays them (`nemesis_ai::SLOT_AT_MINE`) and puts them away after; the
    /// throw waits for them to be in hand. A mine thrown is logged (`bot_mine`). Returns whether the mines are
    /// wanted or in hand.
    fn mine_step(
        inp: &mut FrostbiteEntryInputState,
        pid: u32,
        now: f32,
        w: &crate::weapon_state::SoldierWeapons,
        soldier: usize,
        want: bool,
    ) -> bool {
        let Some(slot) = crate::weapon_state::mine_slot(w) else {
            if want {
                inp.fire_primary = false;
            }
            return want;
        };
        let in_hand = w.current == slot;
        if !want && !in_hand {
            return false;
        }
        let Ok(mut m) = MINES.try_lock() else {
            inp.fire_primary = false;
            return true;
        };
        let (select, trigger) = m.entry(pid).or_default().step(now, want, w.current, slot);
        if let Some(to) = select {
            let ok = select_slot(soldier, to);
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_weapon","t":{now:.1},"pid":{pid},"from":{},"to":{to},"ok":{ok},"slots":{}}}"#,
                w.current,
                slots_json(w)
            ));
        }
        if !trigger || !want {
            inp.fire_primary = false;
        } else if inp.fire_primary {
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_mine","t":{now:.1},"pid":{pid},"left":{}}}"#,
                crate::weapon_state::mine_rounds(w).map_or(-1, i64::from)
            ));
        }
        true
    }

    /// Every virtual bot's sidearm switch (round BOT-40, `crate::weapon_state`).
    static SIDEARMS: Mutex<BTreeMap<u32, crate::weapon_state::SidearmSwitch>> = Mutex::new(BTreeMap::new());

    /// A dry primary draws the sidearm; a resupplied one is taken back (`crate::weapon_state::SidearmSwitch`). A
    /// gadget in hand, or one being taken out or put away this tick, is the hands' business.
    fn sidearm_step(
        inp: &FrostbiteEntryInputState,
        pid: u32,
        now: f32,
        w: &crate::weapon_state::SoldierWeapons,
        soldier: usize,
    ) {
        if inp.switch_primary || inp.desired_slot.is_some() || w.current > crate::weapon_state::SIDEARM {
            return;
        }
        let Ok(mut m) = SIDEARMS.try_lock() else {
            return;
        };
        if let Some(to) = m.entry(pid).or_default().step(now, w, inp.fire_primary) {
            let ok = select_slot(soldier, to);
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_weapon","t":{now:.1},"pid":{pid},"from":{},"to":{to},"ok":{ok},"slots":{}}}"#,
                w.current,
                slots_json(w)
            ));
        }
    }

    /// `ServerSoldierEntity`'s slot select (`crate::weapon_state::SOLDIER_SELECT_SLOT_FN`), SEH-guarded.
    fn select_slot(soldier: usize, slot: u32) -> bool {
        if !crate::ptr::is_user_ptr(soldier) {
            return false;
        }
        type SelectFn = unsafe extern "thiscall" fn(usize, u32);
        let f: SelectFn = unsafe { std::mem::transmute(crate::weapon_state::SOLDIER_SELECT_SLOT_FN) };
        crate::host::seh::call(
            || {
                unsafe { f(soldier, slot) };
                1
            },
            None,
        )
        .is_ok()
    }

    // ---- Loadout and kit bags (round BOT-42, `crate::loadout`, `crate::scavenge`) ----------------------------

    /// The asset registry (`*[0x0156_D500]`).
    fn asset_registry() -> Option<usize> {
        guarded_u32(KIT_REGISTRY_GLOBAL)
            .map(|v| v as usize)
            .filter(|&p| crate::ptr::is_user_ptr(p))
    }

    /// The registry's id of an object (0x5DEBD0), SEH-guarded; `None` for none.
    fn asset_id(obj: usize) -> Option<u32> {
        let reg = asset_registry()?;
        if !crate::ptr::is_user_ptr(obj) {
            return None;
        }
        type IdFn = unsafe extern "thiscall" fn(usize, usize) -> u32;
        let f: IdFn = unsafe { std::mem::transmute(crate::loadout::ASSET_ID_FN) };
        let mut id = 0u32;
        crate::host::seh::call(
            || {
                id = unsafe { f(reg, obj) };
                1
            },
            None,
        )
        .ok()?;
        crate::loadout::valid_id(id).then_some(id)
    }

    /// The registry's object of an id (0x5DEB30), SEH-guarded.
    fn asset_object(id: u32) -> Option<usize> {
        let reg = asset_registry()?;
        type LookupFn = unsafe extern "thiscall" fn(usize, u32) -> usize;
        let f: LookupFn = unsafe { std::mem::transmute(crate::loadout::ASSET_LOOKUP_FN) };
        let mut obj = 0usize;
        crate::host::seh::call(
            || {
                obj = unsafe { f(reg, id) };
                1
            },
            None,
        )
        .ok()?;
        crate::ptr::is_user_ptr(obj).then_some(obj)
    }

    /// A weapon blueprint's registry id: the candidate (its object, else itself) whose id resolves back to it.
    fn weapon_id(blueprint: usize) -> Option<u32> {
        crate::loadout::id_candidates(&LiveMemory, blueprint)
            .into_iter()
            .find_map(|o| {
                let id = asset_id(o)?;
                (asset_object(id) == Some(o)).then_some(id)
            })
    }

    /// Sets the bot's weapon selection (`ServerPlayer + 0xD88`) to its kit's default primary (`Weapons[0]`), through
    /// the player's own assign 0x6590F0, as the deploy screen's message does for a human. Returns the log's text.
    fn set_bot_primary(player: usize, kit: usize) -> String {
        let Some(bp) = crate::loadout::kit_weapon(&LiveMemory, kit, 0) else {
            return "none (no kit primary)".into();
        };
        let name = crate::loadout::asset_name(&LiveMemory, bp).unwrap_or_else(|| format!("{bp:#010X}"));
        let Some(id) = weapon_id(bp) else {
            return format!("{name} (no registry id: not set)");
        };
        let ids = [id];
        let begin = ids.as_ptr() as usize;
        let src: [usize; 4] = [begin, begin + 4, begin + 4, 0];
        type SetFn = unsafe extern "thiscall" fn(usize, *const usize);
        let f: SetFn = unsafe { std::mem::transmute(crate::loadout::PLAYER_SET_WEAPON_SELECTION_FN) };
        let ok = crate::host::seh::call(
            || {
                unsafe { f(player, src.as_ptr()) };
                1
            },
            None,
        )
        .is_ok();
        format!("{name} id={id:#X} set={ok}")
    }

    /// Bots whose primary was checked this life.
    static PRIMARY_CHECKED: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

    /// Once a life: a `bot_primary` line naming the weapon in the bot's slot 0 and whether it is its kit's default.
    fn primary_check(player: usize, ps: &PlayerSnapRaw) {
        let Ok(mut done) = PRIMARY_CHECKED.try_lock() else {
            return;
        };
        if !ps.alive {
            done.remove(&ps.pid);
            return;
        }
        if done.contains(&ps.pid) {
            return;
        }
        let soldier = call_player_soldier(player);
        let slot0 = guarded_u32(soldier.wrapping_add(crate::weapon_state::SOLDIER_SLOTS_BEGIN))
            .and_then(|b| guarded_u32(b as usize))
            .map(|v| v as usize)
            .filter(|&p| crate::ptr::is_user_ptr(p));
        let Some(slot0) = slot0 else { return };
        done.insert(ps.pid);
        let kit = guarded_u32(player.wrapping_add(SERVER_PLAYER_KIT_OFFSET)).unwrap_or(0) as usize;
        let id = guarded_u32(slot0 + crate::loadout::SLOT_DATA).and_then(|d| asset_id(d as usize));
        let default_id = crate::loadout::kit_weapon(&LiveMemory, kit, 0).and_then(weapon_id);
        // The weapon's name: the kit's default or one of its unlocks with the same id.
        let name = id.and_then(|id| {
            crate::loadout::kit_weapon(&LiveMemory, kit, 0)
                .into_iter()
                .chain(
                    crate::loadout::kit_unlocks(&LiveMemory, kit)
                        .into_iter()
                        .filter(|u| u.slot == 0)
                        .map(|u| u.weapon),
                )
                .find(|&bp| weapon_id(bp) == Some(id))
                .and_then(|bp| crate::loadout::asset_name(&LiveMemory, bp))
        });
        crate::host::log_line(&format!(
            r#"{{"ev":"bot_primary","t":{:.1},"pid":{},"id":{},"name":"{}","kit_default":{}}}"#,
            seat_clock_s(),
            ps.pid,
            id.map_or(-1, i64::from),
            name.unwrap_or_default().replace('"', "'"),
            id.is_some() && id == default_id
        ));
    }

    /// The kit bags on the ground and each bot's errand (`crate::scavenge`).
    static SCAVENGE: Mutex<Option<crate::scavenge::Scavenge>> = Mutex::new(None);
    /// The bag each bot was last sent to (for the `bot_scavenge` line).
    static SCAVENGE_GOAL: Mutex<BTreeMap<u32, [f32; 3]>> = Mutex::new(BTreeMap::new());

    /// BF1943: a bot with every firearm dry walks to the nearest fresh kit bag it saw fall and stands on it while the
    /// game refills it (the installed WW2 kits' automatic ammunition pickup). Other eras' bags hand nothing over by
    /// walking, so nothing happens there; on BF1943's own data (endless reserves) no bot is ever dry.
    fn scavenge_step(
        ps: &PlayerSnapRaw,
        now: f32,
        w: Option<&crate::weapon_state::SoldierWeapons>,
        out: &mut Option<BotControlOutput>,
    ) {
        let (true, false, Some(pos), Some(w)) = (ps.alive, ps.in_vehicle, ps.pos_fb, w) else {
            return;
        };
        if crate::host::active_mode() != Some(opfor_vfs::ModeId::Bf1943) {
            return;
        }
        let dry = crate::scavenge::firearms_dry(w);
        let goal = {
            let Ok(mut g) = SCAVENGE.try_lock() else {
                return;
            };
            g.get_or_insert_with(Default::default).step(now, ps.pid, pos, dry)
        };
        if let Ok(mut last) = SCAVENGE_GOAL.try_lock() {
            match goal {
                Some(goal) if last.get(&ps.pid) != Some(&goal) => {
                    last.insert(ps.pid, goal);
                    crate::host::log_line(&format!(
                        r#"{{"ev":"bot_scavenge","t":{now:.1},"pid":{},"pos":[{:.1},{:.1},{:.1}],"bag":[{:.1},{:.1},{:.1}]}}"#,
                        ps.pid, pos[0], pos[1], pos[2], goal[0], goal[1], goal[2]
                    ));
                }
                None => {
                    last.remove(&ps.pid);
                }
                _ => {}
            }
        }
        let Some(goal) = goal else { return };
        if let Some(BotControlOutput::DirectInput(inp)) = out.as_mut() {
            match crate::area_guard::walk_toward(pos, goal) {
                Some((forward, strafe, yaw)) if crate::scavenge::ON_BAG_M < flat_m(pos, goal) => {
                    inp.move_forward = forward;
                    inp.move_strafe = strafe;
                    inp.aim_yaw_rad = yaw;
                    inp.aim_pitch_rad = 0.0;
                    inp.sprint = true;
                }
                _ => {
                    inp.move_forward = 0.0;
                    inp.move_strafe = 0.0;
                    inp.sprint = false;
                }
            }
            inp.fire_primary = false;
        }
    }

    fn flat_m(a: [f32; 3], b: [f32; 3]) -> f32 {
        let (dx, dz) = (a[0] - b[0], a[2] - b[2]);
        (dx * dx + dz * dz).sqrt()
    }

    /// A soldier's slots as JSON: `[[in_mag, reserve, capacity, magazines], ...]` (-1: none / unlimited).
    fn slots_json(w: &crate::weapon_state::SoldierWeapons) -> String {
        let one = |s: &Option<crate::weapon_state::SlotAmmo>| match s {
            Some(a) => format!(
                "[{},{},{},{}]",
                a.in_mag,
                a.reserve,
                a.capacity.map_or(-1, i64::from),
                a.magazines.map_or(-1, i64::from)
            ),
            None => "null".to_string(),
        };
        format!("[{}]", w.slots.iter().map(one).collect::<Vec<_>>().join(","))
    }

    /// A soldier's health: its `+ 0x2C` component's vtable `+ 0x08` (thiscall, float in ST0), as the capture-area
    /// count 0x724060 reads it. `None`: no soldier or a fault.
    fn read_soldier_health(soldier: usize) -> Option<f32> {
        if !crate::ptr::is_user_ptr(soldier) || level_held() {
            return None;
        }
        let comp = soldier + 0x2C;
        let vt = guarded_u32(comp)? as usize;
        if !(0x0040_0000..=0x01D2_0000).contains(&vt) {
            return None;
        }
        let f = guarded_u32(vt + 8)? as usize;
        if !(0x0040_0000..=0x01D2_0000).contains(&f) {
            return None;
        }
        type HealthFn = unsafe extern "thiscall" fn(usize) -> f32;
        let call: HealthFn = unsafe { std::mem::transmute(f) };
        let mut h = f32::NAN;
        crate::host::seh::call(
            || {
                h = unsafe { call(comp) };
                1
            },
            None,
        )
        .ok()?;
        h.is_finite().then_some(h)
    }

    /// The hit-rate tally per range band (round BOT-40, `crate::shot_stats`).
    static SHOT_STATS: Mutex<Option<crate::shot_stats::ShotStats>> = Mutex::new(None);
    /// The last `bot_aim` line's time.
    static SHOT_LINE_LAST: Mutex<f32> = Mutex::new(0.0);
    static LOCK_LINE_LAST: Mutex<f32> = Mutex::new(0.0);

    static COMBAT_LOG: Mutex<Option<crate::combat_log::CombatLog>> = Mutex::new(None);
    static FIRE_COUNTERS: Mutex<BTreeMap<u32, crate::combat_log::FireCounters>> = Mutex::new(BTreeMap::new());
    static COMBAT_LINE_LAST: Mutex<BTreeMap<u32, f32>> = Mutex::new(BTreeMap::new());

    /// The combat log's share of one player update: deaths, the minute lines, and for a bot its fire counters and,
    /// every `[dev] bot_combat_log` seconds, its fight-state line.
    #[allow(clippy::too_many_arguments)]
    fn combat_observe(
        player: usize,
        ps: &PlayerSnapRaw,
        bot: bool,
        now: f32,
        inp: Option<&FrostbiteEntryInputState>,
        weapons: Option<&crate::weapon_state::SoldierWeapons>,
        aim_target: Option<(u32, f32)>,
        health: Option<f32>,
    ) {
        // Hits and shots per range band (round BOT-40): every player's health, every bot's magazine.
        if let Ok(mut g) = SHOT_STATS.try_lock() {
            let stats = g.get_or_insert_with(crate::shot_stats::ShotStats::new);
            // the update's one health read (alive and on foot; round SIM-6 review)
            if let Some((shooter, target)) = stats.observe_health(now, ps.pid, health) {
                // Round BOT-20: the aim audit's time to first hit (taken on the adapter's next step).
                crate::aim_audit::queue_hit(shooter, target);
            }
            if bot {
                match weapons.and_then(|w| w.slot(w.current).map(|s| (w.current, s.in_mag))) {
                    Some((slot, mag)) => stats.observe_magazine(now, ps.pid, slot, mag, aim_target),
                    None => stats.forget(ps.pid),
                }
            }
            let every = COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) as f32;
            if let Ok(mut last) = SHOT_LINE_LAST.try_lock()
                && now - *last >= every.max(1.0) * 6.0
            {
                *last = now;
                crate::host::log_line(&stats.line(now));
            }
        }
        if let Ok(mut last) = LOCK_LINE_LAST.try_lock()
            && now - *last >= (COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) as f32).max(1.0)
        {
            *last = now;
            crate::host::log_line(&format!(
                "{{\"ev\":\"bot_lock\",\"t\":{now:.1},{}}}",
                super::lock_diag::take_line()
            ));
        }
        if let Ok(mut g) = COMBAT_LOG.try_lock() {
            let log = g.get_or_insert_with(crate::combat_log::CombatLog::new);
            if let Some(i) = inp
                && (i.throw_ordnance || i.use_gadget)
            {
                log.note_explosive(now, ps.pid);
            }
            // the area's countdown about to run out: a death now is the area's
            if ps.alive
                && outside_players(now)
                    .iter()
                    .any(|o| o.0 == player && o.1 <= AREA_COUNTDOWN_END_S)
            {
                log.note_combat_area(now, ps.pid);
            }
            if let Some(d) = log.observe(now, ps.pid, ps.team_id, bot, ps.alive, ps.pos_fb, ps.in_vehicle) {
                crate::host::log_line(&d.line());
                // Round BOT-44: where the bot died, in cover or in the open (its phase as last seen alive).
                if bot && !ps.in_vehicle {
                    let phase = cover_seen(ps.pid);
                    let in_cover = matches!(phase, "hidden" | "peek");
                    crate::host::log_line(&format!(
                        r#"{{"ev":"bot_cover","t":{now:.1},"pid":{},"event":"death","phase":"{phase}","in_cover":{in_cover},"cause":"{}"}}"#,
                        ps.pid,
                        d.cause.name()
                    ));
                }
            }
            if log.minute_due(now) {
                // each team's tickets (Conquest) or lives (Rush) as the mode's counters read now; -1 = none
                let mode = read_live_mode();
                let mut tickets = [-1i32; 2];
                for c in &mode.counters {
                    let slot = match c.team {
                        1 => 0,
                        2 => 1,
                        _ => continue,
                    };
                    if matches!(
                        c.kind,
                        crate::mode_state::CounterKind::Tickets | crate::mode_state::CounterKind::Lives
                    ) && tickets[slot] < 0
                    {
                        tickets[slot] = c.value.round() as i32;
                    }
                }
                if let Some(line) = log.minute_line(now, tickets) {
                    crate::host::log_line(&line);
                }
            }
        }
        if !bot {
            return;
        }
        let counters = FIRE_COUNTERS.try_lock().ok().map(|mut m| {
            let c = m.entry(ps.pid).or_default();
            if inp.is_some_and(|i| i.fire_primary) {
                c.commanded += 1;
            }
            if ps.cues.fire_level.is_some_and(|l| l.is_finite() && l != 0.0) {
                c.seen += 1;
            }
            *c
        });
        let every = COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) as f32;
        let due = COMBAT_LINE_LAST.try_lock().is_ok_and(|mut m| {
            let last = m.entry(ps.pid).or_insert(now);
            if now - *last >= every {
                *last = now;
                true
            } else {
                false
            }
        });
        if !due {
            return;
        }
        if let Ok(mut m) = FIRE_COUNTERS.try_lock() {
            m.remove(&ps.pid);
        }
        let fire = counters.unwrap_or_default();
        let state = GLOBAL_ADAPTER.try_lock().ok().and_then(|g| {
            g.as_ref()
                .map(|a| (a.combat_state(ps.pid), a.facing_of(ps.pid), a.cover_of(ps.pid)))
        });
        let (state, facing, cover) = state.unwrap_or((None, None, None));
        // Round BOT-44: cover phase and counters, the read pose and the pose button's counters.
        let cover_txt = format!(
            "{},\"pose\":{},\"pose_ctl\":{}",
            super::cover_json(cover.as_ref()),
            ps.cues.pose.map_or("null".to_string(), |p| p.to_string()),
            pose_counters(ps.pid).map_or("null".to_string(), |(n, m)| format!("[{n},{m:.1}]"))
        );
        let near = FRAME_BATCHER
            .try_lock()
            .ok()
            .and_then(|g| g.as_ref().and_then(|b| b.nearest_enemy(ps.pid)));
        let sensor = bot_sensor();
        let near_txt = match (near, ps.pos_fb) {
            (Some((epid, dist, epos)), Some(me)) => {
                let d = super::fb_to_nemesis(epos) - super::fb_to_nemesis(me);
                let flat = Vec3::new(d.x, d.y, 0.0).normalize_or_zero();
                let yaw = facing.unwrap_or(0.0);
                let cos_off = flat.dot(Vec3::new(yaw.cos(), yaw.sin(), 0.0));
                let in_view = dist <= sensor.vision_range && cos_off >= sensor.vision_cos_half_fov;
                // before BOT-38 every bot's eyes looked along +X (Nemesis yaw 0)
                let in_yaw0_view = dist <= sensor.vision_range && flat.x >= sensor.vision_cos_half_fov;
                format!(
                    "\"near\":{epid},\"near_m\":{dist:.0},\"near_in_view\":{in_view},\"near_in_yaw0_view\":{in_yaw0_view}"
                )
            }
            _ => "\"near\":null".to_string(),
        };
        let st_txt = match state {
            Some(st) => format!(
                "\"intent\":\"{:?}\",\"firing\":{},\"contacts\":{},\"visible\":{},\"threat\":{},\"threat_m\":{:.0},\"threat_aw\":{},\"threat_src\":{},\"fire_ticks\":{},\"blind_fire\":{}",
                st.intent,
                st.firing,
                st.contacts,
                st.visible,
                st.threat.map_or("null".to_string(), |t| t.0.to_string()),
                // a threat with no known position is -1 too (an infinite distance is not JSON)
                st.threat.map(|t| t.1).filter(|d| d.is_finite()).unwrap_or(-1.0),
                st.threat_aw.map_or("null".to_string(), |a| format!("{a:.2}")),
                st.threat_src.map_or("null".to_string(), |s| format!("\"{s}\"")),
                st.fire_gate.fire_ticks,
                st.fire_gate.blind_fire
            ),
            None => "\"intent\":null".to_string(),
        };
        let p = ps.pos_fb.unwrap_or([0.0; 3]);
        let ammo_txt = weapons.map_or_else(
            || "\"slot\":null".to_string(),
            |w| format!("\"slot\":{},\"slots\":{}", w.current, slots_json(w)),
        );
        crate::host::log_line(&format!(
            "{{\"ev\":\"bot_combat\",\"t\":{now:.1},\"pid\":{},\"team\":{},\"alive\":{},\"veh\":{},\"pos\":[{:.0},{:.0},{:.0}],\"facing_deg\":{:.0},{st_txt},\"fire_cmd\":{},\"fire_seen\":{},\"miss\":{},{ammo_txt},{near_txt},{cover_txt}}}",
            ps.pid,
            ps.team_id,
            ps.alive,
            ps.in_vehicle,
            p[0],
            p[1],
            p[2],
            facing.map_or(-1.0, f32::to_degrees),
            fire.commanded,
            fire.seen,
            super::lock_diag::take_misses(ps.pid)
        ));
    }

    fn player_pid_team(player: usize) -> (Option<u32>, Option<u16>) {
        if !crate::ptr::is_user_ptr(player) {
            return (None, None);
        }
        (
            guarded_u32(player + PLAYER_ID_OFFSET),
            guarded_u32(player + PLAYER_TEAM_OFFSET).and_then(crate::bot_squads::team_from_raw),
        )
    }

    unsafe extern "cdecl" fn on_player_killed(_this: usize, victim: usize, killer: usize) {
        let (Some(vpid), _) = player_pid_team(victim) else {
            return;
        };
        let (killer_pid, killer_team) = player_pid_team(killer);
        if let Ok(mut g) = COMBAT_LOG.try_lock() {
            g.get_or_insert_with(crate::combat_log::CombatLog::new).note_kill(
                seat_clock_s(),
                vpid,
                crate::combat_log::KillReport {
                    killer_pid,
                    killer_team,
                },
            );
        }
    }

    #[unsafe(naked)]
    unsafe extern "C" fn player_killed_entry() {
        std::arch::naked_asm!(
            "pushad",
            "pushfd",
            "mov eax, [esp + 0x28]",
            "mov edx, [esp + 0x2C]",
            "push edx",
            "push eax",
            "push ecx",
            "call {cb}",
            "add esp, 12",
            "popfd",
            "popad",
            "jmp dword ptr [{tramp}]",
            cb = sym on_player_killed,
            tramp = sym TRAMP_PLAYER_KILLED,
        );
    }

    /// The combat log's game hook (only with `[dev] bot_combat_log`; refused when the host's `[debug] kill_probe`
    /// holds the same function).
    fn install_combat_log_hooks() -> usize {
        if COMBAT_LOG_EVERY_S.load(Ordering::Relaxed) == 0 {
            return 0;
        }
        let mut n = 0;
        if let Some(t) = unsafe {
            crate::host::install_detour(
                PLAYER_KILLED,
                &PLAYER_KILLED_PROLOGUE,
                player_killed_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_PLAYER_KILLED = t as usize };
            n += 1;
        }
        crate::host::log_line(&format!("combat_log: {n}/1 hook (player killed 0x0086DC90)"));
        n
    }

    // ---- The spawn's weapon variant pass (round BOT-43, `crate::loadout`) ------------------------------------

    static mut TRAMP_VARIANT_PASS: usize = 0;
    static VARIANT_SKIPS: AtomicU32 = AtomicU32::new(0);
    static VARIANT_RUNS: AtomicU32 = AtomicU32::new(0);

    /// The player's unlock bits (`+0x16C` words, `+0x174` count): (count, bits set), for the log.
    fn unlock_bits(player: usize) -> (i64, u32) {
        let words = guarded_u32(player.wrapping_add(0x16C)).unwrap_or(0) as usize;
        let n = guarded_u32(player.wrapping_add(0x174)).map_or(-1, |v| i64::from(v as i32));
        let mut set = 0u32;
        if crate::ptr::is_user_ptr(words) && (1..=4096).contains(&n) {
            for w in 0..(n as usize).div_ceil(32) {
                set += guarded_u32(words + 4 * w).map_or(0, u32::count_ones);
            }
        }
        (n, set)
    }

    /// Whether the pass runs for this soldier (non-zero) or is skipped for a bot (zero).
    unsafe extern "cdecl" fn on_variant_pass(soldier: usize) -> u32 {
        let player = guarded_u32(soldier.wrapping_add(crate::loadout::SOLDIER_PLAYER)).unwrap_or(0) as usize;
        let runs = crate::loadout::variant_pass_runs(&BOT_PLAYERS_LOCKFREE, player);
        let n = if runs {
            VARIANT_RUNS.fetch_add(1, Ordering::Relaxed)
        } else {
            VARIANT_SKIPS.fetch_add(1, Ordering::Relaxed)
        };
        if n < 6 {
            let (count, set) = unlock_bits(player);
            let pid = guarded_u32(player.wrapping_add(PLAYER_ID_OFFSET)).map_or(-1, i64::from);
            crate::host::log_line(&format!(
                r#"{{"ev":"bot_variant","t":{:.1},"pid":{pid},"bot":{},"pass":"{}","unlock_bits":{count},"owned":{set}}}"#,
                seat_clock_s(),
                !runs,
                if runs { "run" } else { "skipped" }
            ));
        }
        u32::from(runs)
    }

    #[unsafe(naked)]
    unsafe extern "C" fn variant_pass_entry() {
        std::arch::naked_asm!(
            "push ecx",
            "push ecx",
            "call {cb}",
            "add esp, 4",
            "pop ecx",
            "test eax, eax",
            "jz 2f",
            "jmp dword ptr [{tramp}]",
            "2:",
            "ret",
            cb = sym on_variant_pass,
            tramp = sym TRAMP_VARIANT_PASS,
        );
    }

    /// Bots keep the weapon the host selected for them: the spawn's variant pass is skipped for them (BOT-43).
    fn install_variant_pass_hook() -> usize {
        let Some(t) = (unsafe {
            crate::host::install_detour(
                crate::loadout::SOLDIER_VARIANT_PASS_FN,
                &crate::loadout::SOLDIER_VARIANT_PASS_PROLOGUE,
                variant_pass_entry as *const c_void,
            )
        }) else {
            crate::host::log_line("opfor_nemesis: variant pass hook 0x006BD480 NOT installed (prologue mismatch)");
            return 0;
        };
        unsafe { TRAMP_VARIANT_PASS = t as usize };
        crate::host::log_line("opfor_nemesis: variant pass hook 0x006BD480 installed (bots keep their kit's weapon)");
        1
    }

    pub fn install() -> usize {
        install_combat_log_hooks();
        install_variant_pass_hook();
        install_interaction_registry();
        let mut installed = 0usize;
        if let Some(t) = unsafe {
            crate::host::install_detour(AIS_SLOT7_PUSH, &AIS_SLOT7_PUSH_PROLOGUE, slot7_entry as *const c_void)
        } {
            unsafe { TRAMP_SLOT7 = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_SLOT2_ACTION,
                &AIS_SLOT2_ACTION_PROLOGUE,
                slot2_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_SLOT2 = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_SLOT3_ANALOG,
                &AIS_SLOT3_ANALOG_PROLOGUE,
                slot3_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_SLOT3 = t as usize };
            installed += 1;
        }
        if let Some(t) =
            unsafe { crate::host::install_detour(AIS_SLOT4_AIM, &AIS_SLOT4_AIM_PROLOGUE, slot4_entry as *const c_void) }
        {
            unsafe { TRAMP_SLOT4 = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_SLOT15_MOVE,
                &AIS_SLOT15_MOVE_PROLOGUE,
                slot15_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_SLOT15 = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_SOLDIER_POSE,
                &AIS_SOLDIER_POSE_PROLOGUE,
                pose_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_POSE = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_CONQUEST_TICKETS,
                &AIS_CONQUEST_TICKETS_PROLOGUE,
                tickets_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_TICKETS = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_RUSH_LIVES,
                &AIS_RUSH_LIVES_PROLOGUE,
                rush_lives_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_RUSH_LIVES = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_RUSH_EVENT,
                &AIS_RUSH_EVENT_PROLOGUE,
                rush_event_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_RUSH_EVENT = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_BFIRE_SLOT5,
                &AIS_BFIRE_SLOT5_PROLOGUE,
                bfire_s5_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_BFIRE_S5 = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_BFIRE_SLOT10,
                &AIS_BFIRE_SLOT10_PROLOGUE,
                bfire_s10_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_BFIRE_S10 = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                AIS_BFIRE_SLOT13,
                &AIS_BFIRE_SLOT13_PROLOGUE,
                bfire_s13_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_BFIRE_S13 = t as usize };
            installed += 1;
        }
        if let Some(t) = unsafe {
            crate::host::install_detour(
                SERVER_PLAYER_UPDATE,
                &SERVER_PLAYER_UPDATE_PROLOGUE,
                server_player_update_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_SERVER_PLAYER_UPDATE = t as usize };
            installed += 1;
        }
        // EXIT-CRASH-FIX-2: the spawn gate's level generation
        if let Some(t) = unsafe {
            crate::host::install_detour(
                SERVER_LEVEL_LOAD,
                &SERVER_LEVEL_LOAD_PROLOGUE,
                server_level_load_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_SERVER_LEVEL_LOAD = t as usize };
            LEVEL_HOOK_INSTALLED.store(true, Ordering::Release);
            installed += 1;
        } else {
            crate::host::log_line(
                "opfor_nemesis: ERROR: the server level load hook (0x00574FB0) is missing: the bot spawn gate keys levels by the spawn holder instead (a new non-zero holder is a new level)",
            );
        }
        // STALE-PTR-2 (review REVIEW-SP3): the level hold's teardown signal; armed only with the load's return too
        if let Some(t) = unsafe {
            crate::host::install_detour(
                SERVER_LEVEL_DTOR,
                &SERVER_LEVEL_DTOR_PROLOGUE,
                server_level_dtor_entry as *const c_void,
            )
        } {
            unsafe { TRAMP_SERVER_LEVEL_DTOR = t as usize };
            installed += 1;
            if LEVEL_HOOK_INSTALLED.load(Ordering::Acquire) {
                LEVEL_HOLD.arm();
            }
        } else {
            crate::host::log_line(
                "opfor_nemesis: ERROR: the server level destructor hook (0x00570CF0) is missing: no level hold from a teardown (round-over holds only)",
            );
        }
        crate::host::log_line(&format!(
            "opfor_nemesis: installed {installed}/15 Nemesis/AIS-rest2 live hooks (ServerPlayer::update=0x00578960, level load=0x00574FB0, level destructor=0x00570CF0, level hold {})",
            if LEVEL_HOLD.held() {
                "armed: held until the first level is live"
            } else {
                "not armed"
            }
        ));
        installed
    }
}

/// Observes the local human player each frame (called from `eras/bf1943.rs::detour_restrict_input`)
/// so Nemesis bots can see/track human players and Phoenix human-route learning receives human samples.
#[cfg(target_arch = "x86")]
pub fn observe_local_human_player(player_ptr: usize) {
    if !NEMESIS_AI_ACTIVE.load(Ordering::Relaxed) || ais_hooks::is_singleplayer_session() {
        return;
    }
    // The server's player update already observes the human on the server's thread. Observing it here as well, on
    // the client's thread at the client's rate, held the bot state while the server updated the bots (each such bot
    // got no input that frame: a third to a half of all bot updates in a fight) and stepped Nemesis mid-frame (round
    // BOT-40). So this only stands in while no server player update has run for a second.
    let last = f32::from_bits(SERVER_PLAYER_UPDATE_S.load(Ordering::Relaxed));
    if last > 0.0 && update_clock_s() - last < 1.0 {
        return;
    }
    let Some(ps) = ais_hooks::read_player_snapshot(player_ptr) else {
        return;
    };
    if let (Ok(mut batcher_guard), Ok(mut adapter_guard)) = (FRAME_BATCHER.try_lock(), GLOBAL_ADAPTER.try_lock())
        && let (Some(batcher), Some(adapter)) = (batcher_guard.as_mut(), adapter_guard.as_mut())
    {
        lock_diag::held(2);
        let _ = batcher.observe_and_maybe_step(
            adapter,
            ps.pid,
            ps.team_id,
            false, // Human player: observation-only (`autonomous: false`).
            ps.alive,
            ps.in_vehicle,
            ps.domain,
            ps.role,
            ps.pos_fb,
            1.0 / 30.0,
            LIVE_TEAM1_TICKETS.load(Ordering::Relaxed),
            LIVE_TEAM2_TICKETS.load(Ordering::Relaxed),
        );
        batcher.observe_cues(ps.pid, ps.cues);
    }
}

/// Installs the live Nemesis/AIS-rest2 x86 detours when `nemesis_ai`, `nemesis_bots > 0`, or `nemesis_ais_probe` is active.
pub fn install_hooks(opfor_root: &Path, cfg: &AisRest2Config) -> usize {
    if !cfg.nemesis_ai && !cfg.nemesis_ais_probe && cfg.nemesis_bots == 0 {
        return 0;
    }
    init_global(opfor_root, cfg);
    let commands = opfor_vfs::CommandSettings::load(opfor_root);
    let _ = COMMAND_SETTINGS.set(commands);
    crate::host::log_line(&format!(
        "opfor_nemesis: command display (user/commands.ini): bfbc1={} bf1943={}",
        commands.bfbc1.as_str(),
        commands.bf1943.as_str()
    ));
    #[cfg(target_arch = "x86")]
    {
        ais_hooks::install()
    }
    #[cfg(not(target_arch = "x86"))]
    {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn online_identity_matches_the_engines_layout() {
        // 0x531F00 copies 8 id bytes then 0x81 name bytes from the argument.
        assert_eq!(std::mem::offset_of!(OnlineIdentity, id_lo), 0);
        assert_eq!(std::mem::offset_of!(OnlineIdentity, id_hi), 4);
        assert_eq!(std::mem::offset_of!(OnlineIdentity, name), 8);
        assert!(std::mem::size_of::<OnlineIdentity>() >= 8 + 0x81);
        assert_eq!(ONLINE_ID_NAME_LEN, 0x81);
    }

    /// FIX-T5-BOTS: LIVE-TRAIN-5 made every bot with a blank name (431 of 431 `online_id_name=''`):
    /// the team call faulted, and the identity that came after it in the same guard never ran.
    #[test]
    fn a_bot_gets_its_identity_first_even_when_the_team_call_faults() {
        let pos = |s| BOT_CREATE_STEPS.iter().position(|&x| x == s).unwrap();
        assert_eq!(pos(BotCreateStep::OnlineId), 0, "the identity goes first");
        assert!(pos(BotCreateStep::OnlineId) < pos(BotCreateStep::Team));
        // The team call faults (as 0x532F60 did with an integer team): only it is lost.
        let mut done = Vec::new();
        let faulted = run_bot_create_steps(|s| {
            if s == BotCreateStep::Team {
                return false;
            }
            done.push(s);
            true
        });
        assert_eq!(faulted, vec![BotCreateStep::Team]);
        assert_eq!(done, vec![BotCreateStep::OnlineId, BotCreateStep::EntryInput]);
        // Any one step faulting leaves every other step done.
        for &bad in &BOT_CREATE_STEPS {
            let mut ran = 0;
            let f = run_bot_create_steps(|s| {
                ran += 1;
                s != bad
            });
            assert_eq!((f, ran), (vec![bad], BOT_CREATE_STEPS.len()));
        }
    }

    #[test]
    fn bot_identity_carries_the_roster_name() {
        let id = bot_online_identity("Kowalski");
        assert_eq!(id.name_str(), "Kowalski");
        assert_eq!((id.id_lo, id.id_hi), (0, 0), "no online account");
        assert_eq!(id.name[8], 0, "NUL-terminated");
        assert!(id.name[9..].iter().all(|&b| b == 0));
    }

    #[test]
    fn bot_identity_name_is_capped_and_terminated() {
        let long = "A".repeat(300);
        let id = bot_online_identity(&long);
        assert_eq!(id.name_str().len(), ONLINE_ID_NAME_LEN - 1);
        assert_eq!(id.name[ONLINE_ID_NAME_LEN - 1], 0);
    }

    #[test]
    fn bot_display_name_uses_the_roster_or_the_fallback() {
        assert_eq!(bot_display_name(Some("Vance"), 0), "Vance");
        assert_eq!(bot_display_name(Some("  Mercer "), 2), "Mercer");
        assert_eq!(bot_display_name(None, 0), "Nemesis_01");
        assert_eq!(bot_display_name(None, 11), "Nemesis_12");
        assert_eq!(bot_display_name(Some(""), 3), "Nemesis_04");
        // the engine's name fields are 8-bit chars: non-ASCII is dropped, not mangled
        assert_eq!(bot_display_name(Some("Lindqvïst"), 0), "Lindqvst");
        assert_eq!(bot_display_name(Some("Ωμέγα"), 4), "Nemesis_05");
        assert_eq!(bot_display_name(Some("Tab\tName"), 0), "TabName");
    }

    #[test]
    fn every_default_roster_name_reaches_the_identity_unchanged() {
        for era in ["bfbc2", "bf1943", "bfbc1"] {
            let roster = crate::bot_roster::BotRoster::default_for_era(era);
            let picked = roster.select_for_match(32);
            assert!(!picked.is_empty(), "{era}: roster has bots");
            for (i, e) in picked.iter().enumerate() {
                let shown = bot_display_name(Some(&e.name), i as u32);
                assert_eq!(shown, e.name.trim(), "{era}: roster name kept as is");
                assert_eq!(bot_online_identity(&shown).name_str(), shown, "{era}");
            }
        }
    }

    #[test]
    fn yup_zup_conversion_roundtrips_and_preserves_right_handedness() {
        let fb = [12.5, 85.0, -40.0];
        let nem = fb_to_nemesis(fb);
        assert_eq!(nem, Vec3::new(12.5, 40.0, 85.0));
        assert_eq!(nemesis_to_fb(nem), fb);
    }

    #[test]
    fn decodes_synthetic_hpd_v2_and_traversal_v3_sidefile() {
        // A minimal HPD v2: 1 sector, 2 nodes (id, then the world position), 1 edge.
        let mut hpd = vec![0u8; crate::hpd_nav::HPD_V2_HDR_LEN];
        hpd[0..12].copy_from_slice(b"Kynogon HPD\0");
        hpd[0x14..0x18].copy_from_slice(&1u32.to_le_bytes()); // 1 sector

        let mut sec = Vec::new();
        sec.extend_from_slice(&2u32.to_le_bytes()); // 2 nodes
        sec.extend_from_slice(&1u32.to_le_bytes()); // 1 edge
        for (id, p) in [(1u32, [0.0f32, 80.0, 0.0]), (2, [10.0, 82.0, 0.0])] {
            sec.extend_from_slice(&id.to_le_bytes());
            for f in p {
                sec.extend_from_slice(&f.to_le_bytes());
            }
            sec.extend_from_slice(&[0u8; crate::hpd_nav::HPD_NODE_LEN - 16]);
        }
        // Edge 0: cost, from 0, to 1
        sec.extend_from_slice(&0u32.to_le_bytes());
        sec.extend_from_slice(&0u32.to_le_bytes());
        sec.extend_from_slice(&1u32.to_le_bytes());

        let mut entry = [0u8; crate::hpd_nav::HPD_SECTOR_ENTRY_LEN];
        entry[0x20..0x24].copy_from_slice(&(sec.len() as u32).to_le_bytes());
        entry[0x24..0x28].copy_from_slice(&0u32.to_le_bytes());
        hpd.extend_from_slice(&entry);
        hpd.extend_from_slice(&sec);

        let (_graph, summary) = decode_hpd_to_waypoint_graph(&hpd, false).unwrap();
        assert!(summary.is_v2);
        assert_eq!(summary.sectors, 1);
        assert_eq!(summary.nodes, 2);
        assert_eq!(summary.edges, 1);
        assert_eq!(summary.height_range, Some((80.0, 82.0)));

        // Navigation source: the side file wins, else the route graph, else the flat grid.
        let side_polys = vec![NavKitPoly {
            id: 1,
            verts_fb: vec![[-10.0, 0.0, -10.0], [10.0, 0.0, -10.0], [10.0, 0.0, 10.0]],
            walkable: true,
            vehicle_ok: false,
            water: false,
        }];
        let new_adapter = || {
            OpforNemesisAdapter::new(
                1,
                [-2048.0, -256.0, -2048.0],
                [2048.0, 2048.0, 2048.0],
                ControlPath::DirectInput,
            )
        };
        let mut a = new_adapter();
        a.load_hpd_bytes(&hpd, HpdLayer::Infantry).unwrap();
        assert!(matches!(
            a.select_nav_source(Some((&side_polys, &[])), 0.0, 0.0),
            NavSource::TraversalSideFile { polys: 1, portals: 0 }
        ));
        // Round BOT-MODES-2: a graph below MIN_ROUTE_NODES (this one has 2) is no navigation: the flat grid.
        let mut a = new_adapter();
        a.load_hpd_bytes(&hpd, HpdLayer::Infantry).unwrap();
        assert_eq!(a.select_nav_source(Some((&[], &[])), 0.0, 0.0), NavSource::FlatGrid);
        let mut a = new_adapter();
        a.set_min_route_nodes(2);
        a.load_hpd_bytes(&hpd, HpdLayer::Infantry).unwrap();
        let src = a.select_nav_source(Some((&[], &[])), 0.0, 0.0);
        assert!(matches!(&src, NavSource::HpdRouteGraph { layers, .. } if layers == &[(HpdLayer::Infantry, 2, 1)]));
        let mut a = new_adapter();
        assert_eq!(a.select_nav_source(None, 0.0, 0.0), NavSource::FlatGrid);

        // Verify traversal v3 side-file parser.
        let side = "\
            # Boat/Air traversal v3
            POLY 1 WVS -10,0,-10 10,0,-10 10,0,10 -10,0,10
            POLY 2 WVS 10,0,-10 30,0,-10 30,0,10 10,0,10
            PORTAL 1 2 10,0,-10 10,0,10 1.0
        ";
        let (polys, portals) = decode_traversal_v3_sidefile(side);
        assert_eq!(polys.len(), 2);
        assert_eq!(portals.len(), 1);
        assert!(polys[0].water && polys[0].walkable);
    }

    #[test]
    fn bots_fire_only_at_live_full_awareness_sight() {
        // Rounds BOT-17 / BOT-18: two bots of opposite teams 15 m apart; every step's fire is counted against the
        // firer's primary threat, and none may be blind.
        let mut adapter = OpforNemesisAdapter::new(
            795_745,
            [-100.0, -10.0, -100.0],
            [100.0, 120.0, 100.0],
            ControlPath::HybridOrder,
        );
        let soldier = |i: u32, team: u16, x: f32| ServerEntitySnap {
            entity_id: EntityId::new(i, 0),
            team_id: team,
            domain: LocomotionDomain::Foot,
            role: AgentRole::Rifleman,
            pos_fb: [x, 0.0, 0.0],
            vel_fb: [0.0, 0.0, 0.0],
            health: 100.0,
            max_health: 100.0,
            alive: true,
            is_ai: true,
            in_vehicle: false,
            cues: SoldierCues::default(),
        };
        let first = FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            spawns: vec![soldier(0, 1, 0.0), soldier(1, 2, 15.0)],
            ..FrostbiteWorldSnapshot::default()
        };
        let _ = adapter.ingest_world_snapshot(&first);
        for _ in 0..120 {
            let snap = FrostbiteWorldSnapshot {
                dt_seconds: 1.0 / 30.0,
                updates: vec![soldier(0, 1, 0.0), soldier(1, 2, 15.0)],
                ..FrostbiteWorldSnapshot::default()
            };
            let _ = adapter.ingest_world_snapshot(&snap);
        }
        let g = adapter.fire_gate_totals();
        assert_eq!(g.blind_fire, 0, "{g:?}");
        assert!(g.fire_ticks > 0, "the two must fight in 4 s: {g:?}");
        let st = adapter.combat_state(0);
        assert!(st.is_some());
        let Some(st) = st else { return };
        assert_eq!(st.fire_gate, adapter.awareness.fire_gate(0));
        if st.firing {
            assert_eq!(st.threat_src, Some("visual"));
            assert_eq!(st.threat_aw, Some(1.0));
        }
    }

    /// Round BOT-BLINDFIRE: LIVE-TRAIN-8 counted blind_fire 4-37 per BFBC2 session (0 in train 7). Since
    /// BOT-TARGET-DOMAIN a soldier fights the contact his kit can hurt, which need not be the perception's top threat:
    /// with a tank seen close and then gone from sight (remembered, the top threat but not in sight) a rifleman rightly
    /// shoots the soldier he sees, and the audit, which judged the top threat, called that blind. Every shot must be at
    /// a contact in live sight at full awareness, judged on the contact the bot fights.
    #[test]
    fn a_shot_at_a_seen_soldier_with_a_lost_tank_as_top_threat_is_not_blind() {
        let mut adapter = OpforNemesisAdapter::new(
            795_747,
            [-300.0, -10.0, -300.0],
            [300.0, 120.0, 300.0],
            ControlPath::HybridOrder,
        );
        let ent = |i: u32, team: u16, x: f32, tank: bool| ServerEntitySnap {
            entity_id: EntityId::new(i, 0),
            team_id: team,
            domain: if tank {
                LocomotionDomain::Tracked
            } else {
                LocomotionDomain::Foot
            },
            role: AgentRole::Rifleman,
            pos_fb: [x, 0.0, 0.0],
            vel_fb: [0.0, 0.0, 0.0],
            health: 100.0,
            max_health: 100.0,
            alive: true,
            is_ai: !tank,
            in_vehicle: tank,
            cues: SoldierCues::default(),
        };
        // A rifleman (0), an enemy soldier 80 m off (1), and an enemy human's tank 10 m off (2) that drives out of
        // sight (250 m) after 4 s: remembered where it was seen, it stays the top threat for a while.
        let world = |tank_x: f32| vec![ent(0, 1, 0.0, false), ent(1, 2, 80.0, false), ent(2, 2, tank_x, true)];
        let first = FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            spawns: world(10.0),
            ..FrostbiteWorldSnapshot::default()
        };
        let _ = adapter.ingest_world_snapshot(&first);
        let agent = adapter.runtime.agents().agent_for_entity(EntityId::new(0, 0));
        let mut top_threat_not_in_sight = 0;
        let mut fired_at_unseen = 0;
        for step in 0..300 {
            let snap = FrostbiteWorldSnapshot {
                dt_seconds: 1.0 / 30.0,
                updates: world(if step < 120 { 10.0 } else { 250.0 }),
                ..FrostbiteWorldSnapshot::default()
            };
            let before = adapter.awareness.fire_gate(0).fire_ticks;
            let _ = adapter.ingest_world_snapshot(&snap);
            if adapter.awareness.fire_gate(0).fire_ticks > before
                && let Some(a) = agent
                && let Some(belief) = adapter.manager.belief_for(a)
            {
                if !belief.primary_threat().is_some_and(|c| c.engageable()) {
                    top_threat_not_in_sight += 1;
                }
                // The contact it shot at, from Nemesis's own target choice: in live sight at full awareness.
                let shot_at = adapter
                    .manager
                    .target_choice(a)
                    .and_then(|c| belief.contacts().find(|r| r.entity_id == c.target));
                if !shot_at.is_some_and(|c| c.engageable()) {
                    fired_at_unseen += 1;
                }
            }
        }
        assert_eq!(fired_at_unseen, 0, "a shot at a contact not in live sight");
        let g = adapter.fire_gate_totals();
        assert!(
            top_threat_not_in_sight > 0,
            "the scene must have the bot fire while its top threat is out of sight: {g:?}"
        );
        assert_eq!(g.blind_fire, 0, "{g:?}");
    }

    #[test]
    fn the_aim_audit_sees_human_reactions_no_snaps_and_strafes() {
        // Rounds BOT-20 / BOT-22: the same two bots; the audit's reaction, error and movement counters.
        let mut adapter = OpforNemesisAdapter::new(
            795_746,
            [-100.0, -10.0, -100.0],
            [100.0, 120.0, 100.0],
            ControlPath::HybridOrder,
        );
        let soldier = |i: u32, team: u16, x: f32| ServerEntitySnap {
            entity_id: EntityId::new(i, 0),
            team_id: team,
            domain: LocomotionDomain::Foot,
            role: AgentRole::Rifleman,
            pos_fb: [x, 0.0, 0.0],
            vel_fb: [0.0, 0.0, 0.0],
            health: 100.0,
            max_health: 100.0,
            alive: true,
            is_ai: true,
            in_vehicle: false,
            cues: SoldierCues::default(),
        };
        let first = FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            spawns: vec![soldier(0, 1, 0.0), soldier(1, 2, 15.0)],
            ..FrostbiteWorldSnapshot::default()
        };
        let _ = adapter.ingest_world_snapshot(&first);
        for _ in 0..300 {
            let snap = FrostbiteWorldSnapshot {
                dt_seconds: 1.0 / 30.0,
                updates: vec![soldier(0, 1, 0.0), soldier(1, 2, 15.0)],
                ..FrostbiteWorldSnapshot::default()
            };
            let _ = adapter.ingest_world_snapshot(&snap);
        }
        let a = adapter.aim_audit();
        assert!(a.engagements >= 1 && a.fire_steps > 0, "{}", a.line());
        assert_eq!(a.snaps, 0, "{}", a.line());
        // at least the 200 ms floor between full awareness and the first shot
        assert!(a.reactions_ms().iter().all(|&r| r >= 199.0), "{:?}", a.reactions_ms());
        assert!(a.strafe_steps > 0, "a fight at 15 m strafes: {}", a.line());
        // (a queued hit is global: another test's adapter may take it first, so it is not asserted here)
        assert!(a.engagements_hit <= a.engagements);
    }

    #[test]
    fn world_snapshot_ingests_flags_mcoms_tickets_and_dispatches_hybrid_vs_direct() {
        let mut adapter = OpforNemesisAdapter::new(
            795_745,
            [-100.0, -10.0, -100.0],
            [100.0, 120.0, 100.0],
            ControlPath::HybridOrder,
        );
        adapter.set_agent_objective_fb(0, [25.0, 0.0, 0.0]);
        adapter.set_agent_objective_fb(1, [25.0, 90.0, 0.0]);

        let snap = FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            spawns: vec![
                ServerEntitySnap {
                    entity_id: EntityId::new(0, 0),
                    team_id: 1,
                    domain: LocomotionDomain::Foot,
                    role: AgentRole::Rifleman,
                    pos_fb: [0.0, 0.0, 0.0],
                    vel_fb: [0.0, 0.0, 0.0],
                    health: 100.0,
                    max_health: 100.0,
                    alive: true,
                    is_ai: true,
                    in_vehicle: false,
                    cues: SoldierCues::default(),
                },
                ServerEntitySnap {
                    entity_id: EntityId::new(1, 0),
                    team_id: 1,
                    domain: LocomotionDomain::FixedWingAir,
                    role: AgentRole::Rifleman,
                    pos_fb: [0.0, 90.0, 0.0],
                    vel_fb: [20.0, 0.0, 0.0],
                    health: 100.0,
                    max_health: 100.0,
                    alive: true,
                    is_ai: true,
                    in_vehicle: true,
                    cues: SoldierCues::default(),
                },
            ],
            updates: Vec::new(),
            despawns: Vec::new(),
            events: Vec::new(),
            flags: vec![ConquestFlagSnap {
                zone_id: 1,
                pos_fb: [25.0, 0.0, 0.0],
                owner_team: None,
                contested: true,
            }],
            mcoms: vec![McomSnap {
                zone_id: 2,
                pos_fb: [40.0, 0.0, 0.0],
                defender_team: 2,
                armed: true,
                destroyed: false,
                in_play: true,
                arm_use: Default::default(),
                defuse_use: Default::default(),
            }],
            team1_tickets: 15,
            team2_tickets: 40,
            ..FrostbiteWorldSnapshot::default()
        };

        let outputs = adapter.ingest_world_snapshot(&snap);
        assert_eq!(outputs.len(), 2);
        assert!(matches!(outputs[0], BotControlOutput::HybridOrder(_)));
        assert!(matches!(outputs[1], BotControlOutput::DirectInput(_)));
    }

    #[test]
    fn frame_batcher_steps_once_per_frame_ingests_humans_and_parses_objectives() {
        let mut adapter = OpforNemesisAdapter::new(
            795_745,
            [-100.0, -10.0, -100.0],
            [100.0, 120.0, 100.0],
            ControlPath::HybridOrder,
        );
        let mut batcher = FrameBatcher::new();
        let (flags, mcoms) = decode_objectives_sidefile(
            "\
            # Objectives
            FLAG 1 0 25.0,0.0,10.0
            MCOM 2 2 -15.0,0.0,30.0
            ",
        );
        assert_eq!(flags.len(), 1);
        assert_eq!(mcoms.len(), 1);
        batcher.set_objectives(flags, mcoms);

        let dt = 1.0 / 30.0;
        // Frame 1: 16 bots + 1 moving human (pid 100) report -> 0 flushes until frame 2 starts.
        for pid in 1..=16u32 {
            let team = if pid <= 8 { 1 } else { 2 };
            let out = batcher.observe_and_maybe_step(
                &mut adapter,
                pid,
                team,
                true,
                true,
                false,
                LocomotionDomain::Foot,
                AgentRole::Rifleman,
                Some([pid as f32, 0.0, 0.0]),
                dt,
                100,
                100,
            );
            assert!(out.is_none());
        }
        let human_out = batcher.observe_and_maybe_step(
            &mut adapter,
            100,
            1,
            false,
            true,
            false,
            LocomotionDomain::Foot,
            AgentRole::Rifleman,
            Some([0.0, 0.0, 0.0]),
            dt,
            100,
            100,
        );
        assert!(human_out.is_none());
        assert_eq!(batcher.frames_stepped(), 0);

        // Frame 2: pid 1 reports again -> flushes Frame 1 ONCE (not 17 times!), and bot gets output.
        let bot1_out = batcher.observe_and_maybe_step(
            &mut adapter,
            1,
            1,
            true,
            true,
            false,
            LocomotionDomain::Foot,
            AgentRole::Rifleman,
            Some([1.2, 0.0, 0.0]),
            dt,
            100,
            100,
        );
        assert_eq!(batcher.frames_stepped(), 1);
        assert!(bot1_out.is_some());

        // Human moves 1m in 1/30s (30 m/s) -> next flush feeds Phoenix human-route learning.
        let _ = batcher.observe_and_maybe_step(
            &mut adapter,
            100,
            1,
            false,
            true,
            false,
            LocomotionDomain::Foot,
            AgentRole::Rifleman,
            Some([1.0, 0.0, 0.0]),
            dt,
            100,
            100,
        );
        // Bot 2 dies (`alive: true -> false`) -> emits DamageTaken on next flush.
        let _ = batcher.observe_and_maybe_step(
            &mut adapter,
            2,
            1,
            true,
            false,
            false,
            LocomotionDomain::Foot,
            AgentRole::Rifleman,
            None,
            dt,
            99,
            100,
        );
        batcher.sync_rush_bases_left(0, 1);
        assert!(batcher.static_mcoms[0].destroyed);
        batcher.flush_frame(&mut adapter, 99, 100);
        assert_eq!(batcher.frames_stepped(), 2);
        let heat = adapter
            .manager
            .tactical_memory_mut(FactionId(1))
            .human_route_heat_at(fb_to_nemesis([1.0, 0.0, 0.0]));
        assert!(heat > 0.0, "human movement should heat Phoenix human-route memory");
    }

    /// Frames (30 Hz) until bot pid 1 (team 1, at the origin, facing +x) sees the human (pid 0, as live) as its
    /// visible primary threat; `None` within 3 s. The human is observed first for `team0_frames` frames dead on team
    /// 0 (a ServerPlayer before it joins a side), then alive on `team` at `human_fb`, standing still.
    fn frames_to_see_human(team0_frames: u32, team: u16, human_fb: [f32; 3], cover: Option<f32>) -> Option<u32> {
        let mut adapter = OpforNemesisAdapter::new(
            7,
            [-200.0, -10.0, -200.0],
            [200.0, 50.0, 200.0],
            ControlPath::DirectInput,
        );
        if let Some(density) = cover {
            let mut g = nemesis_ai::ConcealmentGrid::new([-200.0, -200.0], 2.0);
            g.add_volume(nemesis_ai::FoliageVolume {
                base: fb_to_nemesis(human_fb),
                radius: 2.0,
                height: 2.5,
                density,
                opaque: false,
            });
            adapter.set_concealment(Some(g));
        }
        let mut b = FrameBatcher::new();
        let dt = 1.0 / 30.0;
        let obs = |b: &mut FrameBatcher, a: &mut OpforNemesisAdapter, pid, team, ai, alive, pos| {
            b.observe_and_maybe_step(
                a,
                pid,
                team,
                ai,
                alive,
                false,
                LocomotionDomain::Foot,
                AgentRole::Rifleman,
                pos,
                dt,
                100,
                100,
            )
        };
        for _ in 0..team0_frames {
            obs(&mut b, &mut adapter, 1, 1, true, true, Some([0.0, 0.0, 0.0]));
            obs(&mut b, &mut adapter, 0, 0, false, false, None);
        }
        for f in 0..90 {
            obs(&mut b, &mut adapter, 1, 1, true, true, Some([0.0, 0.0, 0.0]));
            obs(&mut b, &mut adapter, 0, team, false, true, Some(human_fb));
            if adapter
                .combat_state(1)
                .is_some_and(|s| s.visible > 0 && s.threat.is_some_and(|(t, _)| t == 0))
            {
                return Some(f);
            }
        }
        None
    }

    /// Round BOT-DETECT ("the bots can't detect me at all"): the human's ServerPlayer ticks on team 0 before it joins a
    /// side; spawned into Nemesis then, it had no side for the whole match and no bot ever saw it (live train 5: 0
    /// `bot_aware` on the human, 0 bot threats on it, with it in view at 3-60 m). In the open, in range and in
    /// front, a bot now sees it within a believable reaction time; far or in cover it takes longer (never omniscient).
    #[test]
    fn a_human_who_joins_a_side_late_is_seen_in_the_open_and_cover_still_slows_it() {
        let near = frames_to_see_human(30, 2, [20.0, 0.0, 0.0], None);
        let near = near.expect("a human 20 m in front in the open, after 1 s on team 0, is never seen");
        assert!(
            (2..=30).contains(&near),
            "seen after {near} frames (want 2..=30: not instant, under 1 s)"
        );
        // Joined at once: the same.
        assert_eq!(frames_to_see_human(0, 2, [20.0, 0.0, 0.0], None), Some(near));
        // Far: still seen, more slowly.
        let far = frames_to_see_human(0, 2, [110.0, 0.0, 0.0], None).expect("110 m in the open: seen within 3 s");
        assert!(far > near, "110 m ({far} frames) must take longer than 20 m ({near})");
        let covered = frames_to_see_human(30, 2, [20.0, 0.0, 0.0], Some(0.5));
        assert!(
            covered.is_none_or(|c| c > near),
            "in foliage ({covered:?} frames) must take longer than in the open ({near})"
        );
        // Behind the bot: not seen at all.
        assert_eq!(frames_to_see_human(30, 2, [-20.0, 0.0, 0.0], None), None);
        // Teammate: never a threat.
        assert_eq!(frames_to_see_human(30, 1, [20.0, 0.0, 0.0], None), None);
    }

    #[test]
    fn a_bots_first_sight_of_a_human_is_logged_once_a_life() {
        let st = |visible, threat| {
            Some(BotCombatState {
                intent: HighLevelIntent::Engage,
                firing: false,
                contacts: 1,
                visible,
                threat: Some((threat, 20.0)),
                threat_aw: None,
                threat_src: None,
                fire_gate: Default::default(),
            })
        };
        let human = |h: u32| h == 0;
        let dist = |_| Some(19.5);
        let mut seen = BTreeSet::new();
        // Heard, not seen: no line; a bot as the threat: no line.
        assert!(first_human_sight(&mut seen, 1, true, st(0, 0), human, dist, 1.0).is_none());
        assert!(first_human_sight(&mut seen, 1, true, st(1, 5), human, dist, 1.0).is_none());
        let line = first_human_sight(&mut seen, 1, true, st(1, 0), human, dist, 2.0).expect("first sight");
        assert!(line.contains(r#""ev":"bot_detect_human""#) && line.contains(r#""human":0"#) && line.contains("19.5"));
        assert!(first_human_sight(&mut seen, 1, true, st(1, 0), human, dist, 3.0).is_none());
        // A new life logs again.
        assert!(first_human_sight(&mut seen, 1, false, None, human, dist, 4.0).is_none());
        assert!(first_human_sight(&mut seen, 1, true, st(1, 0), human, dist, 5.0).is_some());
    }

    #[test]
    fn a_human_who_changes_team_is_seen_on_the_new_side() {
        let mut adapter = OpforNemesisAdapter::new(
            7,
            [-200.0, -10.0, -200.0],
            [200.0, 50.0, 200.0],
            ControlPath::DirectInput,
        );
        let mut b = FrameBatcher::new();
        let dt = 1.0 / 30.0;
        let mut seen = None;
        for f in 0..120u32 {
            // On the bot's own team for 1 s, then switches to the other side.
            let team = if f < 30 { 1 } else { 2 };
            let _ = b.observe_and_maybe_step(
                &mut adapter,
                1,
                1,
                true,
                true,
                false,
                LocomotionDomain::Foot,
                AgentRole::Rifleman,
                Some([0.0, 0.0, 0.0]),
                dt,
                100,
                100,
            );
            let _ = b.observe_and_maybe_step(
                &mut adapter,
                0,
                team,
                false,
                true,
                false,
                LocomotionDomain::Foot,
                AgentRole::Rifleman,
                Some([20.0, 0.0, 0.0]),
                dt,
                100,
                100,
            );
            let st = adapter.combat_state(1);
            if f < 30 {
                assert!(
                    st.is_none_or(|s| s.threat.is_none()),
                    "a teammate is a threat at frame {f}"
                );
            } else if seen.is_none() && st.is_some_and(|s| s.visible > 0 && s.threat.is_some_and(|(t, _)| t == 0)) {
                seen = Some(f - 30);
            }
        }
        let seen = seen.expect("a human who switched to the enemy side is never seen");
        assert!(seen <= 30, "seen {seen} frames after the switch (want under 1 s)");
    }

    /// One frame of the protocol-0.5 tests: bot pid 1 (team 1, at the origin, facing +x) and the human pid 0 as
    /// given, flushed as one Nemesis step. Returns what Nemesis holds for the human after it: (in Nemesis, side,
    /// domain).
    #[allow(clippy::too_many_arguments)]
    fn proto05_frame(
        b: &mut FrameBatcher,
        a: &mut OpforNemesisAdapter,
        team: u16,
        in_vehicle: bool,
        domain: LocomotionDomain,
        human_fb: [f32; 3],
    ) -> (bool, Option<FactionId>, Option<LocomotionDomain>) {
        proto05_frame_as(AgentRole::Rifleman, b, a, team, in_vehicle, domain, human_fb)
    }

    /// [`proto05_frame`] with the bot in `role`'s kit.
    fn proto05_frame_as(
        role: AgentRole,
        b: &mut FrameBatcher,
        a: &mut OpforNemesisAdapter,
        team: u16,
        in_vehicle: bool,
        domain: LocomotionDomain,
        human_fb: [f32; 3],
    ) -> (bool, Option<FactionId>, Option<LocomotionDomain>) {
        let dt = 1.0 / 30.0;
        let _ = b.observe_and_maybe_step(
            a,
            1,
            1,
            true,
            true,
            false,
            LocomotionDomain::Foot,
            role,
            Some([0.0, 0.0, 0.0]),
            dt,
            100,
            100,
        );
        let _ = b.observe_and_maybe_step(
            a,
            0,
            team,
            false,
            true,
            in_vehicle,
            domain,
            AgentRole::Rifleman,
            Some(human_fb),
            dt,
            100,
            100,
        );
        b.flush_frame(a, 100, 100);
        let human = EntityId::new(0, 0);
        let c = a.runtime.components();
        (
            c.transforms.get(human).is_some(),
            c.factions.get(human).copied(),
            c.domains.get(human).copied(),
        )
    }

    /// The bot's (pid 1) view of the human: (any state kept on it, detection meter, concealment).
    fn proto05_view(a: &OpforNemesisAdapter) -> (bool, f32, f32) {
        let human = EntityId::new(0, 0);
        a.runtime
            .agents()
            .agent_for_entity(EntityId::new(1, 0))
            .and_then(|ag| a.manager.belief_for(ag))
            .map_or((false, 0.0, 0.0), |bel| {
                (
                    bel.knows(human),
                    bel.detection(human).map_or(0.0, |d| d.meter),
                    bel.concealment_of(human),
                )
            })
    }

    /// Round BOT-PROTO-05 (Nemesis protocol 0.5): a human's team change rides its update. On the first frame on the
    /// bots' side it is no enemy (no contact, no meter, no threat); on the first frame back on the other side the
    /// bot's meter on it is filling. It stays one Nemesis entity throughout (no despawn and re-add as BOT-DETECT).
    #[test]
    fn a_human_who_changes_team_is_an_enemy_or_not_within_one_frame() {
        let mut a = OpforNemesisAdapter::new(
            7,
            [-200.0, -10.0, -200.0],
            [200.0, 50.0, 200.0],
            ControlPath::DirectInput,
        );
        let mut b = FrameBatcher::new();
        let here = [20.0, 0.0, 0.0];
        for _ in 0..30 {
            proto05_frame(&mut b, &mut a, 2, false, LocomotionDomain::Foot, here);
        }
        let st = a.combat_state(1);
        assert!(
            st.is_some_and(|s| s.visible > 0 && s.threat.is_some_and(|(t, _)| t == 0)),
            "enemy 20 m in front not seen"
        );

        // Joins the bots' side.
        let held = proto05_frame(&mut b, &mut a, 1, false, LocomotionDomain::Foot, here);
        assert_eq!(
            held,
            (true, Some(FactionId(1)), Some(LocomotionDomain::Foot)),
            "one entity, side 1 on this frame"
        );
        assert!(
            !proto05_view(&a).0,
            "1 frame after joining the bots' side the bot still keeps state on it"
        );
        assert!(
            a.combat_state(1).is_none_or(|s| s.threat.is_none() && s.contacts == 0),
            "still a threat"
        );
        for f in 0..30 {
            assert!(
                proto05_frame(&mut b, &mut a, 1, false, LocomotionDomain::Foot, here).0,
                "despawned at {f}"
            );
            assert!(!proto05_view(&a).0, "a teammate is a contact at frame {f}");
        }

        // Back to the other side.
        let held = proto05_frame(&mut b, &mut a, 2, false, LocomotionDomain::Foot, here);
        assert_eq!(held, (true, Some(FactionId(2)), Some(LocomotionDomain::Foot)));
        let meter = proto05_view(&a).1;
        assert!(
            meter > 0.0,
            "1 frame after leaving the bots' side the meter has not started ({meter})"
        );
        let mut seen = None;
        for f in 2..=30u32 {
            proto05_frame(&mut b, &mut a, 2, false, LocomotionDomain::Foot, here);
            if seen.is_none()
                && a.combat_state(1)
                    .is_some_and(|s| s.visible > 0 && s.threat.is_some_and(|(t, _)| t == 0))
            {
                seen = Some(f);
            }
        }
        assert!(
            seen.is_some_and(|f| f <= 6),
            "seen at frame {seen:?} after the switch (BOT-DETECT: 4)"
        );
    }

    /// Round BOT-PROTO-05: a human who boards a tank is `Tracked` in Nemesis on that frame (before: `Foot` all
    /// match, BOT-DETECT's secondary note), and the bot's threat handling follows: in dense foliage on foot the human
    /// stays hidden; in the tank the foliage does not hide it, it is seen and engaged; out again on foot, the foliage
    /// counts on the first frame. The bot is an engineer: since round BOT-TARGET-DOMAIN only a kit that can hurt a
    /// tank engages it (a rifleman holds fire and takes cover).
    #[test]
    fn a_human_who_boards_a_tank_is_a_tank_to_the_bots_and_a_soldier_again_on_foot() {
        let mut a = OpforNemesisAdapter::new(
            7,
            [-200.0, -10.0, -200.0],
            [200.0, 50.0, 200.0],
            ControlPath::DirectInput,
        );
        let here = [30.0, 0.0, 0.0];
        let mut g = nemesis_ai::ConcealmentGrid::new([-200.0, -200.0], 2.0);
        g.add_volume(nemesis_ai::FoliageVolume {
            base: fb_to_nemesis(here),
            radius: 3.0,
            height: 2.5,
            density: 4.0,
            opaque: false,
        });
        a.set_concealment(Some(g));
        let mut b = FrameBatcher::new();
        for f in 0..60 {
            let held = proto05_frame_as(
                AgentRole::Engineer,
                &mut b,
                &mut a,
                2,
                false,
                LocomotionDomain::Foot,
                here,
            );
            assert_eq!(held.2, Some(LocomotionDomain::Foot));
            assert!(
                a.combat_state(1).is_none_or(|s| s.visible == 0),
                "seen in dense foliage on foot at frame {f}"
            );
        }

        let held = proto05_frame_as(
            AgentRole::Engineer,
            &mut b,
            &mut a,
            2,
            true,
            LocomotionDomain::Tracked,
            here,
        );
        assert_eq!(
            held,
            (true, Some(FactionId(2)), Some(LocomotionDomain::Tracked)),
            "a tank on this frame"
        );
        let mut seen = None;
        let mut engaged = false;
        for f in 2..=45u32 {
            proto05_frame_as(
                AgentRole::Engineer,
                &mut b,
                &mut a,
                2,
                true,
                LocomotionDomain::Tracked,
                here,
            );
            let st = a.combat_state(1);
            if seen.is_none() && st.is_some_and(|s| s.visible > 0 && s.threat.is_some_and(|(t, _)| t == 0)) {
                seen = Some(f);
            }
            engaged |= st.is_some_and(|s| s.intent == HighLevelIntent::Engage && s.threat.is_some_and(|(t, _)| t == 0));
        }
        assert!(
            seen.is_some_and(|f| f <= 15),
            "the tank in the foliage seen at frame {seen:?}"
        );
        assert!(engaged, "the tank is never engaged");
        assert_eq!(proto05_view(&a).2, 0.0, "foliage hides a tank");

        let held = proto05_frame_as(
            AgentRole::Engineer,
            &mut b,
            &mut a,
            2,
            false,
            LocomotionDomain::Foot,
            here,
        );
        assert_eq!(
            held,
            (true, Some(FactionId(2)), Some(LocomotionDomain::Foot)),
            "on foot again on this frame"
        );
        let conc = proto05_view(&a).2;
        assert!(
            conc > 0.2,
            "1 frame after getting out the foliage does not count (concealment {conc})"
        );
        assert_eq!(
            identity_line(0, 2, LocomotionDomain::Tracked, 12.5),
            r#"{"ev":"nemesis_identity","t":12.50,"pid":0,"team":2,"domain":"Tracked"}"#
        );
    }

    /// Round BOT-TARGET-DOMAIN: a human in a tank 30 m off is watched by a rifleman (`bot_target` arm none, no
    /// fire) and engaged by an engineer with his launcher (`desired_slot` 5); out of the tank he is a rifle target.
    #[test]
    fn a_tank_is_left_to_the_engineers_launcher_and_its_crew_on_foot_to_the_rifle() {
        for (role, arm) in [(AgentRole::Rifleman, "none"), (AgentRole::Engineer, "launcher")] {
            let mut a = OpforNemesisAdapter::new(
                7,
                [-200.0, -10.0, -200.0],
                [200.0, 50.0, 200.0],
                ControlPath::DirectInput,
            );
            let mut b = FrameBatcher::new();
            let here = [30.0, 0.0, 0.0];
            let mut lines = Vec::new();
            let mut fired = 0;
            for f in 0..90 {
                proto05_frame_as(role, &mut b, &mut a, 2, true, LocomotionDomain::Tracked, here);
                lines.extend(a.target_line(1, f as f32 / 30.0));
                fired += u32::from(a.combat_state(1).is_some_and(|s| s.firing));
            }
            let want = format!(r#""target":0,"class":"heavy_armour","arm":"{arm}""#);
            assert!(lines.iter().any(|l| l.contains(&want)), "{role:?}: {lines:?}");
            if role == AgentRole::Rifleman {
                assert_eq!(fired, 0, "a rifleman fired on the tank");
            }
            proto05_frame_as(role, &mut b, &mut a, 2, false, LocomotionDomain::Foot, here);
            let line = a.target_line(1, 3.1).unwrap_or_default();
            assert!(
                line.contains(r#""target":0,"class":"infantry","arm":"primary""#),
                "{role:?} 1 frame after the crew got out: {line}"
            );
        }
    }

    /// Round BOT-PROTO-05: a bot's team change still re-adds it (its agent is bound to its side), and a bot's seat
    /// domain stays out of its updates (its seats run through the leg executor, BOT-15).
    #[test]
    fn a_bots_team_change_re_adds_it_and_its_seat_domain_stays_out() {
        let mut a = OpforNemesisAdapter::new(
            7,
            [-200.0, -10.0, -200.0],
            [200.0, 50.0, 200.0],
            ControlPath::DirectInput,
        );
        let mut b = FrameBatcher::new();
        let dt = 1.0 / 30.0;
        let bot = EntityId::new(2, 0);
        let frame = |b: &mut FrameBatcher, a: &mut OpforNemesisAdapter, team: u16, seat: Option<LocomotionDomain>| {
            let _ = b.observe_and_maybe_step(
                a,
                2,
                team,
                true,
                true,
                seat.is_some(),
                seat.unwrap_or(LocomotionDomain::Foot),
                AgentRole::Rifleman,
                Some([5.0, 0.0, 5.0]),
                dt,
                100,
                100,
            );
            b.flush_frame(a, 100, 100);
            let c = a.runtime.components();
            (
                c.transforms.get(bot).is_some(),
                c.factions.get(bot).copied(),
                c.domains.get(bot).copied(),
            )
        };
        assert_eq!(
            frame(&mut b, &mut a, 1, None),
            (true, Some(FactionId(1)), Some(LocomotionDomain::Foot))
        );
        assert_eq!(
            frame(&mut b, &mut a, 1, Some(LocomotionDomain::RotaryAir)),
            (true, Some(FactionId(1)), Some(LocomotionDomain::Foot)),
            "a bot's seat domain reached Nemesis"
        );
        assert!(!frame(&mut b, &mut a, 2, None).0, "a bot's team change is a despawn");
        assert_eq!(
            frame(&mut b, &mut a, 2, None),
            (true, Some(FactionId(2)), Some(LocomotionDomain::Foot)),
            "then a spawn"
        );
    }

    /// FIX-T5-BOTS (BOT-44): a living bot that loses health is under fire. LIVE-TRAIN-5 logged in-cover and open
    /// fire time 0 s on MP_005 and MP_012GR: the batcher sent health 100 and a `DamageTaken` only on death.
    #[test]
    fn a_health_drop_while_alive_is_damage_taken() {
        let mut batcher = FrameBatcher::new();
        let mut adapter = OpforNemesisAdapter::new(
            795_745,
            [-100.0, -10.0, -100.0],
            [100.0, 120.0, 100.0],
            ControlPath::HybridOrder,
        );
        let dt = 1.0 / 30.0;
        let see = |b: &mut FrameBatcher, a: &mut OpforNemesisAdapter, alive: bool, health: Option<f32>| {
            let _ = b.observe_and_maybe_step(
                a,
                7,
                1,
                true,
                alive,
                false,
                LocomotionDomain::Foot,
                AgentRole::Rifleman,
                Some([3.0, 0.0, 4.0]),
                dt,
                100,
                100,
            );
            b.observe_health(7, health);
        };
        let damage = |b: &FrameBatcher| -> Vec<f32> {
            b.pending_events
                .iter()
                .filter_map(|e| match *e {
                    WorldEvent::DamageTaken { victim, amount, .. } if victim == EntityId::new(7, 0) => Some(amount),
                    _ => None,
                })
                .collect()
        };
        see(&mut batcher, &mut adapter, true, Some(100.0));
        assert!(damage(&batcher).is_empty(), "the first read is no hit");
        batcher.pending_events.clear();
        see(&mut batcher, &mut adapter, true, Some(70.0));
        assert_eq!(damage(&batcher), vec![30.0], "a 30-point drop while alive");
        assert_eq!(batcher.entities[&7].health, Some(70.0));
        batcher.pending_events.clear();
        // Healing and a drop under MIN_DROP are no hits.
        see(&mut batcher, &mut adapter, true, Some(90.0));
        see(&mut batcher, &mut adapter, true, Some(89.8));
        assert!(damage(&batcher).is_empty());
        // Seated (no read), then on foot again: the first read after the gap is no hit.
        see(&mut batcher, &mut adapter, true, None);
        see(&mut batcher, &mut adapter, true, Some(40.0));
        assert!(damage(&batcher).is_empty());
        // Dead: the read is dropped; death's own DamageTaken is the batcher's alive -> dead event.
        batcher.pending_events.clear();
        see(&mut batcher, &mut adapter, false, Some(0.0));
        assert_eq!(damage(&batcher), vec![100.0], "only the death event");
        assert_eq!(batcher.entities[&7].health, None);
    }

    #[test]
    fn classifies_frostbite_vehicle_domains_and_kit_roles() {
        assert_eq!(classify_vehicle_domain("Corsair"), LocomotionDomain::FixedWingAir);
        assert_eq!(classify_vehicle_domain("Zero"), LocomotionDomain::FixedWingAir);
        assert_eq!(classify_vehicle_domain("UH60_Blackhawk"), LocomotionDomain::RotaryAir);
        assert_eq!(classify_vehicle_domain("PBR_PatrolBoat"), LocomotionDomain::Naval);
        assert_eq!(classify_vehicle_domain("LCVP_LandingCraft"), LocomotionDomain::Naval);
        assert_eq!(classify_vehicle_domain("Sherman"), LocomotionDomain::Tracked);
        assert_eq!(classify_vehicle_domain("M1A2_Abrams"), LocomotionDomain::Tracked);
        assert_eq!(classify_vehicle_domain("Humvee"), LocomotionDomain::Wheeled);

        assert_eq!(classify_agent_role("US_Medic"), AgentRole::Medic);
        assert_eq!(classify_agent_role("RU_Engineer"), AgentRole::Engineer);
        assert_eq!(classify_agent_role("US_AntiTank"), AgentRole::AntiArmor);
        assert_eq!(classify_agent_role("US_Support_MG"), AgentRole::Support);
        assert_eq!(classify_agent_role("US_Assault"), AgentRole::Rifleman);
    }

    /// Synthetic server player memory for the squad poller (BOT-SQ1): exact u32 / u8 cells.
    struct SquadMem(BTreeMap<usize, u32>);

    impl crate::bot_squads::GameMemory for SquadMem {
        fn read_u32(&self, addr: usize) -> Option<u32> {
            self.0.get(&addr).copied()
        }

        fn read_u8(&self, addr: usize) -> Option<u8> {
            self.0.get(&addr).map(|v| *v as u8)
        }
    }

    #[test]
    fn squads_of_four_teams_reach_nemesis_through_the_adapter() {
        use crate::bot_squads::{self as bs, SquadPoller};
        let mut mem = BTreeMap::new();
        let mut poller = SquadPoller::new();
        for pid in 0..16u32 {
            let base = 0x1000_0000 + pid as usize * 0x2000;
            let team = pid / 4 + 1;
            mem.insert(base + bs::PLAYER_TEAM_OFFSET, team);
            // Squad Deathmatch: everyone in squad 0 of their team, no leaders yet; one bot squadless in team 1.
            mem.insert(base + bs::PLAYER_SQUAD_OFFSET, if pid == 3 { bs::NO_SQUAD } else { 0 });
            mem.insert(base + bs::PLAYER_SQUAD_FLAGS_OFFSET, 0);
            mem.insert(base + bs::PLAYER_ORDER_TARGET_OFFSET, 0);
            mem.insert(base + bs::PLAYER_ORDER_SEQ_OFFSET, 0);
            mem.insert(base + bs::PLAYER_ORDER_ATTACK_OFFSET, 0);
            poller.observe(&SquadMem(mem.clone()), base, pid, pid == 0);
        }
        let mut adapter = OpforNemesisAdapter::new(
            1,
            [-100.0, -10.0, -100.0],
            [100.0, 50.0, 100.0],
            ControlPath::DirectInput,
        );
        let actions = adapter.sync_squads(&poller, 0.0);
        let gs = adapter.manager().game_squads();
        assert_eq!(
            gs.teams().count(),
            4,
            "a commander and squads for each of the four teams"
        );
        for t in 1..=4u16 {
            assert!(gs.commander(FactionId(t)).is_some());
        }
        // The squadless bot joins team 1's squad 0; the human in team 1's squad takes the lead (B2); the bot
        // squads get their first bot as leader.
        assert!(actions.contains(&SquadAction::Join {
            member: MemberId(3),
            team: FactionId(1),
            squad: 0
        }));
        assert!(actions.contains(&SquadAction::MakeLeader {
            member: MemberId(0),
            team: FactionId(1),
            squad: 0
        }));
        assert!(actions.contains(&SquadAction::MakeLeader {
            member: MemberId(12),
            team: FactionId(4),
            squad: 0
        }));
        // B2's switch off: the bot leader of a squad a human joins keeps the lead.
        let mut adapter = OpforNemesisAdapter::new(
            1,
            [-100.0, -10.0, -100.0],
            [100.0, 50.0, 100.0],
            ControlPath::DirectInput,
        );
        adapter.set_squad_lead_to_human(false);
        let actions = adapter.sync_squads(&poller, 0.0);
        assert!(actions.contains(&SquadAction::MakeLeader {
            member: MemberId(1),
            team: FactionId(1),
            squad: 0
        }));
        assert!(!actions.iter().any(|a| matches!(
            a,
            SquadAction::MakeLeader {
                member: MemberId(0),
                ..
            }
        )));
    }

    // BOT-18: the server reads (stance, fire input, spot kind) as nemesis protocol 0.3 state flags.
    #[test]
    fn soldier_cues_map_to_protocol_0_3_state_flags() {
        let on_foot = |pose: Option<u8>, firing: bool, spotted: bool| {
            entity_state_flags(true, false, &SoldierCues { pose, firing, spotted }).0
        };
        assert_eq!(on_foot(Some(0), false, false), EntityStateFlags::ALIVE.0);
        assert_eq!(
            on_foot(Some(1), false, false),
            EntityStateFlags::ALIVE.0 | EntityStateFlags::CROUCHED.0
        );
        assert_eq!(
            on_foot(Some(2), false, false),
            EntityStateFlags::ALIVE.0 | EntityStateFlags::PRONE.0
        );
        assert_eq!(
            on_foot(None, true, false),
            EntityStateFlags::ALIVE.0 | EntityStateFlags::FIRING.0
        );
        assert_eq!(
            on_foot(None, false, true),
            EntityStateFlags::ALIVE.0 | EntityStateFlags::SPOTTED.0
        );
        // In a vehicle: no stance, but a firing gunner and a spotted vehicle still show.
        let cues = SoldierCues {
            pose: Some(2),
            firing: true,
            spotted: true,
        };
        assert_eq!(
            entity_state_flags(true, true, &cues).0,
            EntityStateFlags::ALIVE.0
                | EntityStateFlags::IN_VEHICLE.0
                | EntityStateFlags::FIRING.0
                | EntityStateFlags::SPOTTED.0
        );
        // The dead carry no cues.
        assert_eq!(entity_state_flags(false, false, &cues).0, 0);
    }

    #[test]
    fn raw_server_reads_decode_to_cues() {
        assert_eq!(
            (0..4).map(pose_cue).collect::<Vec<_>>(),
            vec![Some(0), Some(1), Some(2), None]
        );
        assert_eq!(pose_cue(0x1_0001), None);
        assert_eq!(
            (0..4).map(spotted_cue).collect::<Vec<_>>(),
            vec![false, true, true, false]
        );
        // A shot re-arms DICE's 2 s FireKeepTime; without one it runs down and stops at 0.
        assert_eq!(fire_hold(0.0, Some(1.0), 0.033), FIRE_KEEP_S);
        assert!((fire_hold(FIRE_KEEP_S, Some(0.0), 0.5) - 1.5).abs() < 1e-6);
        assert_eq!(fire_hold(0.2, None, 0.5), 0.0);
        assert_eq!(fire_hold(0.2, Some(f32::NAN), 0.1).max(0.0), fire_hold(0.2, None, 0.1));
    }

    #[test]
    fn batcher_holds_firing_for_fire_keep_time_and_sends_the_flags() {
        let mut adapter = OpforNemesisAdapter::new(
            795_745,
            [-100.0, -10.0, -100.0],
            [100.0, 120.0, 100.0],
            ControlPath::HybridOrder,
        );
        let mut b = FrameBatcher::default();
        let pos = Some([0.0, 0.0, 0.0]);
        let step = |b: &mut FrameBatcher, a: &mut OpforNemesisAdapter, raw: RawCues| {
            let _ = b.observe_and_maybe_step(
                a,
                7,
                1,
                false,
                true,
                false,
                LocomotionDomain::Foot,
                AgentRole::Rifleman,
                pos,
                0.25,
                100,
                100,
            );
            b.observe_cues(7, raw);
            b.entities[&7].cues
        };
        let fired = RawCues {
            pose: Some(1),
            fire_level: Some(1.0),
            spotted_kind: Some(2),
        };
        assert_eq!(
            step(&mut b, &mut adapter, fired),
            SoldierCues {
                pose: Some(1),
                firing: true,
                spotted: true
            }
        );
        let idle = RawCues {
            pose: Some(0),
            fire_level: Some(0.0),
            spotted_kind: Some(0),
        };
        // 0.25 s frames (the batcher's longest): still "firing" for the rest of the 2 s, then not.
        for _ in 0..7 {
            assert!(step(&mut b, &mut adapter, idle).firing);
        }
        let c = step(&mut b, &mut adapter, idle);
        assert_eq!(
            c,
            SoldierCues {
                pose: Some(0),
                firing: false,
                spotted: false
            }
        );
    }

    /// Round BOT-36: a fake Conquest snapshot reaches the commander as its `ModeState` on the first replan step, and
    /// steps between replans keep it.
    #[test]
    fn mode_state_reaches_the_commander_on_replan_steps() {
        use crate::mode_state::{CounterKind, CounterRead, FlagRead, GameModeSnapshot};
        let mut adapter = OpforNemesisAdapter::new(
            1,
            [-100.0, -10.0, -100.0],
            [100.0, 120.0, 100.0],
            ControlPath::HybridOrder,
        );
        let counter = |team, value| CounterRead {
            kind: CounterKind::Tickets,
            team,
            value,
            start: Some(200.0),
            attacker: false,
            bases_left: None,
            base_count: None,
        };
        let mode = GameModeSnapshot {
            era: "bc2".into(),
            counters: vec![counter(1, 40.0), counter(2, 180.0)],
            flags: vec![FlagRead {
                zone_id: 2,
                owner: Some(2),
                captured: true,
            }],
            capture_points: 5,
            mcoms: Vec::new(),
        };
        let every = commander_replan_ticks();
        let mut steps = 0u64;
        while !adapter.mode_state_due() {
            let _ = adapter.ingest_world_snapshot(&FrostbiteWorldSnapshot {
                dt_seconds: 1.0 / 30.0,
                mode: Some(mode.clone()),
                ..FrostbiteWorldSnapshot::default()
            });
            steps += 1;
            assert!(adapter.manager().mode_state().is_none(), "set only on a replan step");
        }
        assert_eq!(steps, every - 1);
        let _ = adapter.ingest_world_snapshot(&FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            mode: Some(mode.clone()),
            ..FrostbiteWorldSnapshot::default()
        });
        let st = adapter.manager().mode_state().expect("the replan step sets it").clone();
        assert_eq!(st, crate::mode_state::mode_state(&mode).unwrap());
        assert_eq!(st.mode, "bc2/conquest");
        assert_eq!(st.team(FactionId(2)).unwrap().flags_held, Some(1));
        let _ = adapter.ingest_world_snapshot(&FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            ..FrostbiteWorldSnapshot::default()
        });
        assert_eq!(adapter.manager().mode_state(), Some(&st), "kept between replans");
    }

    /// Round BOT-36: the Rush defenders' bases left mark whole stages of M-COMs destroyed (two a stage on Rush), and
    /// the batcher hands its M-COMs and the era to the mode state.
    #[test]
    fn rush_bases_left_destroy_whole_stages_and_feed_the_mode_state() {
        use crate::mode_state::{CounterKind, CounterRead, GameModeSnapshot};
        let mut batcher = FrameBatcher::new();
        let mcoms: Vec<McomSnap> = (0..8)
            .map(|i| McomSnap {
                zone_id: 10 + i,
                pos_fb: [i as f32, 0.0, 0.0],
                defender_team: 2,
                armed: false,
                destroyed: false,
                in_play: true,
                arm_use: Default::default(),
                defuse_use: Default::default(),
            })
            .collect();
        batcher.set_objectives(Vec::new(), mcoms);
        batcher.sync_rush_bases_left(4, 4);
        assert_eq!(
            batcher.static_mcoms.iter().filter(|m| m.destroyed).count(),
            0,
            "all four stages left"
        );
        batcher.sync_rush_bases_left(3, 4);
        assert_eq!(
            batcher.static_mcoms.iter().filter(|m| m.destroyed).count(),
            2,
            "stage 1's two M-COMs"
        );
        assert!(batcher.static_mcoms[0].destroyed && batcher.static_mcoms[1].destroyed);
        batcher.set_mode_snapshot(GameModeSnapshot {
            era: "bc1".into(),
            counters: vec![
                CounterRead {
                    kind: CounterKind::Lives,
                    team: 1,
                    value: 50.0,
                    start: Some(75.0),
                    attacker: true,
                    bases_left: None,
                    base_count: None,
                },
                CounterRead {
                    kind: CounterKind::Lives,
                    team: 2,
                    value: 1500.0,
                    start: Some(1500.0),
                    attacker: false,
                    bases_left: Some(2),
                    base_count: Some(4),
                },
            ],
            ..GameModeSnapshot::default()
        });
        assert_eq!(
            batcher.static_mcoms.iter().filter(|m| m.destroyed).count(),
            4,
            "the read synced stage 2 too"
        );
        let snap = batcher.mode.clone().expect("held for the next step");
        let st = crate::mode_state::mode_state(&snap).unwrap();
        assert_eq!(st.mode, "bc1/rush");
        assert_eq!(st.objectives_remaining, Some(4));
        assert_eq!(st.charge(ZoneId(13)), nemesis_ai::ChargeState::Destroyed);
        assert_eq!(st.charge(ZoneId(14)), nemesis_ai::ChargeState::None);
        assert_eq!(st.team(FactionId(1)).unwrap().tickets, Some(50));
    }

    /// Two islands: everything with x < 1000 is one walkable area, the rest another.
    #[derive(Debug)]
    struct Islands;

    impl nemesis_nav::NavWorld for Islands {
        fn is_traversable(&self, _p: Vec3, _d: LocomotionDomain) -> bool {
            true
        }
        fn find_path(
            &self,
            a: Vec3,
            b: Vec3,
            _d: LocomotionDomain,
            _c: &dyn nemesis_nav::CostOverlay,
        ) -> Option<nemesis_nav::NavPath> {
            ((a.x < 1000.0) == (b.x < 1000.0)).then(|| nemesis_nav::NavPath { waypoints: vec![a, b] })
        }
        fn nearest(&self, p: Vec3, _d: LocomotionDomain, _max: f32) -> Option<Vec3> {
            Some(p)
        }
    }

    fn flag(zone_id: u32, x: f32) -> ConquestFlagSnap {
        ConquestFlagSnap {
            zone_id,
            pos_fb: [x, 0.0, 0.0],
            owner_team: None,
            contested: true,
        }
    }

    #[test]
    fn flags_no_soldier_can_walk_to_are_nobodys_objective() {
        // MP_005 (BOT-38): three middle flags joined by foot paths, two base flags on ground no path reaches.
        let flags = [
            flag(1, 0.0),
            flag(2, 2000.0),
            flag(3, 100.0),
            flag(4, 200.0),
            flag(5, 3000.0),
        ];
        let pts: Vec<Vec3> = flags.iter().map(|f| fb_to_nemesis(f.pos_fb)).collect();
        let linked = foot_linked(&Islands, &pts);
        // the two far flags reach each other, so both count as linked; a lone one does not
        assert_eq!(linked, vec![true, true, true, true, true]);
        let lone = vec![flag(1, 0.0), flag(2, 2000.0), flag(3, 100.0), flag(4, 200.0)];
        let pts: Vec<Vec3> = lone.iter().map(|f| fb_to_nemesis(f.pos_fb)).collect();
        let linked = foot_linked(&Islands, &pts);
        assert_eq!(linked, vec![true, false, true, true]);
        let kept: Vec<u32> = reachable_flags(lone, Some(&linked)).iter().map(|f| f.zone_id).collect();
        assert_eq!(kept, vec![1, 3, 4]);
    }

    #[test]
    fn flags_stay_when_fewer_than_two_are_linked_or_navigation_cannot_tell() {
        let two = vec![flag(1, 0.0), flag(2, 2000.0)];
        let linked = [false, false];
        assert_eq!(reachable_flags(two.clone(), Some(&linked)).len(), 2);
        assert_eq!(reachable_flags(two, None).len(), 2);
    }

    /// BOT-LIVE1 (vehicle team 0): every vehicle reached causeway on team 0 (neutral), so bots walked to enemy
    /// vehicles whose entry (vt+0x104) then refused them. The side a sighting reads is the side the staged vehicle
    /// carries to Nemesis and causeway; a later sighting whose team was unreadable (0) keeps it.
    #[test]
    fn a_vehicles_own_team_reaches_the_staged_vehicle_and_an_unread_team_keeps_it() {
        let mut b = FrameBatcher::new();
        let mut m = [0.0f32; 16];
        m[0] = 1.0;
        m[5] = 1.0;
        m[10] = 1.0;
        m[15] = 1.0;
        let tank = |team: u16| crate::causeway_events::VehicleSighting {
            ptr: 0x0900_0000,
            name_sid: "T90".into(),
            team,
            matrix: m,
            alive: true,
        };
        let teams = |b: &FrameBatcher| b.vehicles.iter().map(|v| v.team_id).collect::<Vec<u16>>();
        b.tracker_mut().see(tank(2));
        b.end_vehicle_tick(1.0 / 30.0);
        assert_eq!(teams(&b), vec![2], "the tank's own side");
        b.tracker_mut().see(tank(0));
        b.end_vehicle_tick(1.0 / 30.0);
        assert_eq!(teams(&b), vec![2], "an unread team keeps the side");
    }

    // ---- Round BOT-37: bots follow the commander's plan ----------------------------------------------------------

    /// One frame of `bots` (pid, team, position) through the batcher, then the frame's flush.
    fn bot_frame(b: &mut FrameBatcher, a: &mut OpforNemesisAdapter, bots: &[(u32, u16, [f32; 3])]) {
        for &(pid, team, pos) in bots {
            let _ = b.observe_and_maybe_step(
                a,
                pid,
                team,
                true,
                true,
                false,
                LocomotionDomain::Foot,
                AgentRole::Rifleman,
                Some(pos),
                1.0 / 30.0,
                100,
                100,
            );
        }
        b.flush_frame(a, 100, 100);
    }

    /// Squad 0 of each team for `bots` (no humans), as the game's squad fields show them.
    fn squads_of(bots: &[(u32, u16, [f32; 3])]) -> crate::bot_squads::SquadPoller {
        use crate::bot_squads::{self as bs, SquadPoller};
        let mut mem = BTreeMap::new();
        let mut poller = SquadPoller::new();
        for &(pid, team, _) in bots {
            let base = 0x1000_0000 + pid as usize * 0x2000;
            mem.insert(base + bs::PLAYER_TEAM_OFFSET, u32::from(team));
            mem.insert(base + bs::PLAYER_SQUAD_OFFSET, 0);
            mem.insert(base + bs::PLAYER_SQUAD_FLAGS_OFFSET, 0);
            mem.insert(base + bs::PLAYER_ORDER_TARGET_OFFSET, 0);
            mem.insert(base + bs::PLAYER_ORDER_SEQ_OFFSET, 0);
            mem.insert(base + bs::PLAYER_ORDER_ATTACK_OFFSET, 0);
            poller.observe(&SquadMem(mem.clone()), base, pid, false);
        }
        poller
    }

    #[test]
    fn mission_positions_are_the_objectives_a_squad_is_sent_to() {
        use nemesis_ai::MissionType as M;
        let p = Vec3::new(1.0, 2.0, 3.0);
        let q = Vec3::new(9.0, 9.0, 0.0);
        assert_eq!(mission_position(&M::AssaultObjective(p)), Some(p));
        assert_eq!(mission_position(&M::HoldPosition(p)), Some(p));
        assert_eq!(mission_position(&M::MoveTo(p)), Some(p));
        assert_eq!(
            mission_position(&M::FlankTarget {
                flank_pos: p,
                target: q
            }),
            None
        );
        assert_eq!(mission_position(&M::SuppressArea { target: q, from_pos: p }), None);
    }

    /// Round BOT-37: a bot starts on the fallback objective (no plan for it yet), then takes its squad's objective
    /// from the team commander's plan, and every bot of a squad has the same one.
    #[test]
    fn bots_take_their_squads_objective_from_the_commanders_plan() {
        let mut a = OpforNemesisAdapter::new(
            7,
            [-100.0, -10.0, -100.0],
            [100.0, 50.0, 100.0],
            ControlPath::DirectInput,
        );
        let mut b = FrameBatcher::new();
        let flags = vec![
            ConquestFlagSnap {
                zone_id: 1,
                pos_fb: [-60.0, 0.0, 0.0],
                owner_team: Some(1),
                contested: false,
            },
            ConquestFlagSnap {
                zone_id: 2,
                pos_fb: [0.0, 0.0, 40.0],
                owner_team: None,
                contested: true,
            },
            ConquestFlagSnap {
                zone_id: 3,
                pos_fb: [60.0, 0.0, 0.0],
                owner_team: Some(2),
                contested: false,
            },
        ];
        b.set_objectives(flags.clone(), Vec::new());
        let bots: Vec<(u32, u16, [f32; 3])> = (1..=8u32)
            .map(|pid| {
                let team = if pid <= 4 { 1 } else { 2 };
                let x = if team == 1 { -50.0 } else { 50.0 };
                (pid, team, [x + pid as f32, 0.0, 0.0])
            })
            .collect();
        bot_frame(&mut b, &mut a, &bots);
        // No plan yet: the fallback (a flag the team does not hold).
        for &(pid, team, _) in &bots {
            assert!(!b.objective_from_plan(pid));
            let o = b.picked_objective(pid).expect("a fallback objective");
            assert!(flags.iter().any(|f| f.pos_fb == o && f.owner_team != Some(team)));
        }
        let poller = squads_of(&bots);
        let _ = a.sync_squads(&poller, 0.0);
        for _ in 0..60 {
            bot_frame(&mut b, &mut a, &bots);
        }
        for team in 1..=2u16 {
            let members: Vec<u32> = bots.iter().filter(|x| x.1 == team).map(|x| x.0).collect();
            let plan = a
                .plan_objective_fb(members[0])
                .expect("the commander planned for the squad");
            assert!(flags.iter().any(|f| same_objective(f.pos_fb, plan)), "a flag: {plan:?}");
            for pid in members {
                assert!(b.objective_from_plan(pid), "pid {pid} follows the plan");
                let o = b.picked_objective(pid).unwrap();
                assert!(same_objective(o, plan), "pid {pid}: {o:?} vs the squad's {plan:?}");
                assert!(same_objective(a.agent_objective_fb(pid).unwrap(), plan));
            }
        }
    }

    /// Round BOT-37: the flags' owners follow the live reads (captured + owner), and every bot picks again.
    #[test]
    fn flag_owners_follow_the_live_reads() {
        use crate::mode_state::{FlagRead, GameModeSnapshot};
        let mut b = FrameBatcher::new();
        let mut a = OpforNemesisAdapter::new(
            1,
            [-100.0, -10.0, -100.0],
            [100.0, 50.0, 100.0],
            ControlPath::DirectInput,
        );
        b.set_objectives(vec![flag(1, -60.0), flag(2, 0.0), flag(3, 60.0)], Vec::new());
        bot_frame(&mut b, &mut a, &[(1, 1, [-50.0, 0.0, 0.0])]);
        b.retarget.clear();
        let read = |zone_id, owner, captured| FlagRead {
            zone_id,
            owner,
            captured,
        };
        b.set_mode_snapshot(GameModeSnapshot {
            era: "bc2".into(),
            flags: vec![read(1, Some(1), true), read(2, Some(2), false), read(3, None, false)],
            capture_points: 5,
            ..GameModeSnapshot::default()
        });
        assert_eq!(b.static_flags[0].owner_team, Some(1), "captured by team 1");
        assert!(!b.static_flags[0].contested);
        assert_eq!(b.static_flags[1].owner_team, None, "progress only: nobody's yet");
        assert!(b.retarget.contains(&1), "the bot picks again");
        // Team 1 loses it.
        assert!(b.sync_flag_owners(&[read(1, Some(1), false)]));
        assert_eq!(b.static_flags[0].owner_team, None);
        assert!(!b.sync_flag_owners(&[read(1, Some(1), false)]), "no change");
    }

    /// Round BOT-37: Rush's M-COMs from the live interactions: in play, armed and destroyed reach the snapshot, the
    /// commander's mode state (`ChargeState::Armed`) and the fallback; the bases are never objectives.
    #[test]
    fn live_mcoms_feed_the_snapshot_the_charges_and_the_fallback() {
        use crate::mcom_watch::{IE_ARM_SDK, IE_DEFUSE_SDK, InteractionRead};
        use crate::mode_state::{CounterKind, CounterRead, GameModeSnapshot};
        let mut b = FrameBatcher::new();
        let mut a = OpforNemesisAdapter::new(
            1,
            [-100.0, -10.0, -100.0],
            [100.0, 50.0, 100.0],
            ControlPath::DirectInput,
        );
        // Rush: two capture points, the bases.
        let base = |zone_id, x, team| ConquestFlagSnap {
            zone_id,
            pos_fb: [x, 0.0, 0.0],
            owner_team: Some(team),
            contested: false,
        };
        b.set_objectives(vec![base(1, -90.0, 1), base(2, 90.0, 2)], Vec::new());
        assert!(b.bases_only());
        let io = |kind, x: f32, z: f32, on| InteractionRead {
            kind,
            team: Some(if kind == IE_ARM_SDK { 1 } else { 2 }),
            pos_fb: [x, 0.0, z],
            enabled: on,
            params: Default::default(),
        };
        // Stage 1 (A, B) in play, stage 2 (C, D) not yet; A armed.
        let reads = vec![
            io(IE_ARM_SDK, 10.0, 0.0, false),
            io(IE_DEFUSE_SDK, 10.0, 0.01, true),
            io(IE_ARM_SDK, 20.0, 0.0, true),
            io(IE_DEFUSE_SDK, 20.0, 0.0, false),
            io(IE_ARM_SDK, 50.0, 0.0, false),
            io(IE_DEFUSE_SDK, 50.0, 0.0, false),
            io(IE_ARM_SDK, 60.0, 0.0, false),
            io(IE_DEFUSE_SDK, 60.0, 0.0, false),
        ];
        assert!(b.observe_mcoms(&reads));
        assert_eq!(b.static_mcoms.len(), 4);
        assert!(!b.bases_only(), "M-COMs known");
        assert_eq!(b.static_mcoms.iter().filter(|m| m.in_play).count(), 2);
        assert!(b.static_mcoms[0].armed);
        // The fallback takes an M-COM in play, never the next stage's.
        let o = pick_objective_fb(&b.static_flags, &b.static_mcoms, 1, [55.0, 0.0, 0.0], 0).unwrap();
        assert!(o[0] <= 20.0, "an M-COM in play: {o:?}");
        // The mode state: Rush with the armed charge.
        let lives = |team, attacker| CounterRead {
            kind: CounterKind::Lives,
            team,
            value: 75.0,
            start: Some(if attacker { 75.0 } else { 1500.0 }),
            attacker,
            bases_left: Some(2),
            base_count: Some(2),
        };
        b.set_mode_snapshot(GameModeSnapshot {
            era: "bc2".into(),
            counters: vec![lives(1, true), lives(2, false)],
            capture_points: 2,
            ..GameModeSnapshot::default()
        });
        let st = crate::mode_state::mode_state(b.mode.as_ref().unwrap()).unwrap();
        assert_eq!(st.mode, "bc2/rush");
        let armed = st
            .objectives
            .iter()
            .filter(|o| o.charge == nemesis_ai::ChargeState::Armed)
            .count();
        assert_eq!(armed, 1);
        assert_eq!(st.objectives.len(), 4);
        // The step's snapshot: no base flags, the M-COMs; only the ones in play become zone objectives.
        bot_frame(&mut b, &mut a, &[(1, 1, [0.0, 0.0, 0.0])]);
        let zones: Vec<u32> = b.static_mcoms.iter().filter(|m| m.in_play).map(|m| m.zone_id).collect();
        assert_eq!(zones.len(), 2);
    }

    /// Round BOT-08: M-COMs in play become use points: unarmed ones for the attackers to arm (2 s), armed ones for
    /// their defenders to defuse (5 s); destroyed and later-stage ones none.
    #[test]
    fn mcoms_in_play_are_use_points_for_the_right_side() {
        let m = |zone_id, armed, destroyed, in_play| McomSnap {
            zone_id,
            pos_fb: [10.0, 0.0, 5.0],
            defender_team: 2,
            armed,
            destroyed,
            in_play,
            arm_use: Default::default(),
            defuse_use: Default::default(),
        };
        let pts = use_points(&[
            m(101, false, false, true),
            m(102, true, false, true),
            m(103, false, true, false),
            m(104, false, false, false),
        ]);
        assert_eq!(pts.len(), 2);
        assert_eq!(
            (pts[0].zone, pts[0].team, pts[0].kind, pts[0].hold_s),
            (ZoneId(101), FactionId(1), nemesis_ai::UseKind::Arm, ARM_HOLD_S)
        );
        assert_eq!(
            (pts[1].zone, pts[1].team, pts[1].kind, pts[1].hold_s),
            (ZoneId(102), FactionId(2), nemesis_ai::UseKind::Defuse, DEFUSE_HOLD_S)
        );
        assert_eq!(pts[0].position, fb_to_nemesis([10.0, 0.0, 5.0]));
        assert_eq!(
            (pts[0].radius_m, pts[0].facing),
            (None, None),
            "no DICE values read: the defaults"
        );
    }

    /// Round BOT-RUSH-1: the interactions' own hold time, radius, angle and forward axis reach the use points (the
    /// arm side's for an unarmed M-COM, the defuse side's for an armed one), in Nemesis's frame.
    #[test]
    fn use_points_carry_dice_use_values() {
        use crate::mcom_watch::UseParams;
        let arm = UseParams {
            hold_s: Some(1.5),
            radius_m: Some(2.5),
            angle_deg: Some(45.0),
            occlusion_test: true,
            facing_fb: Some([0.0, 0.0, -1.0]),
        };
        let defuse = UseParams {
            hold_s: Some(6.0),
            radius_m: Some(3.0),
            ..arm
        };
        let m = |zone_id, armed| McomSnap {
            zone_id,
            pos_fb: [10.0, 70.0, 5.0],
            defender_team: 2,
            armed,
            destroyed: false,
            in_play: true,
            arm_use: arm,
            defuse_use: defuse,
        };
        let pts = use_points(&[m(101, false), m(102, true)]);
        assert_eq!(
            (pts[0].hold_s, pts[0].radius_m, pts[0].angle_deg),
            (1.5, Some(2.5), Some(45.0))
        );
        assert_eq!(
            pts[0].facing,
            Some(Vec3::new(0.0, 1.0, 0.0)),
            "Frostbite -z is Nemesis +y"
        );
        assert_eq!((pts[1].hold_s, pts[1].radius_m), (6.0, Some(3.0)));
        // The aim point is the radius ahead on the axis.
        assert_eq!(pts[0].aim_point(), Vec3::new(10.0, -5.0 + 2.5, 70.0));
    }

    /// Round BOT-12: Squad Deathmatch's four bases give the bases, the middle (weighted) and the pairs' midpoints;
    /// points within 15 m of an earlier one are dropped.
    #[test]
    fn squad_deathmatch_search_points_come_from_the_bases() {
        let bases = [
            [0.0, 0.0, 0.0],
            [200.0, 0.0, 0.0],
            [0.0, 0.0, 200.0],
            [200.0, 0.0, 200.0],
        ];
        let pts = search_points_from_bases(&bases);
        // 4 bases + the middle + 6 midpoints, less the two diagonals' midpoints (both the middle).
        assert_eq!(pts.len(), 9);
        assert!(
            pts.iter()
                .any(|(p, w)| *w > 1.0 && (p[0] - 100.0).abs() < 1e-3 && (p[2] - 100.0).abs() < 1e-3)
        );
        assert!(search_points_from_bases(&[]).is_empty());
        // The adapter takes them and its squads hunt in Squad Deathmatch.
        let mut a = OpforNemesisAdapter::new(
            1,
            [-300.0, -10.0, -300.0],
            [300.0, 120.0, 300.0],
            ControlPath::HybridOrder,
        );
        a.set_search_points_fb(&pts);
        assert_eq!(a.manager().search_points().len(), 9);
    }
}
