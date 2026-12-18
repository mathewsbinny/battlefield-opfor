//! Host-side tests of the causeway path (round CW13): the adapter on a synthetic level with a recorded-style event
//! stream, and the headless check on a real level's `.cwnav` (MP_005, built by the suite from the user's files).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use causeway_build::{BakeOptions, bake, corpus, mcorpus};
use causeway_format::scene::{SceneView, SeedKind};
use nemesis_ai::SkillTier;
use nemesis_nav::{NavEvent, NavPlanRequest, NavStart, NavWorld, NoOverlay};
use nemesis_proto::{AgentId, EntityId, FactionId, LocomotionDomain, Tick, Vec3};

use crate::causeway_events::{
    DecodeOptions, FeedCounters, MSG_GROUP_PART, MSG_OBJECT_DESTROYED, MSG_PART_STATE, MemRead, decode_message,
    reports_to_events,
};
use crate::causeway_nav::{Bc2Vehicle, NavHandle, mirror};
use crate::opfor_nemesis::{
    BotControlOutput, ControlPath, FrostbiteWorldSnapshot, OpforNemesisAdapter, ServerEntitySnap, SoldierCues,
    VehicleSnap,
};

fn baked(cell: &'static OnceLock<Vec<u8>>, scene: fn() -> causeway_format::scene::Scene) -> &'static [u8] {
    cell.get_or_init(|| bake(&scene().to_bytes(), BakeOptions::default()).expect("bake").0)
}

fn wall() -> &'static [u8] {
    static NAV: OnceLock<Vec<u8>> = OnceLock::new();
    baked(&NAV, corpus::destructible_wall)
}

fn coast() -> &'static [u8] {
    static NAV: OnceLock<Vec<u8>> = OnceLock::new();
    baked(&NAV, mcorpus::mm_coast)
}

/// A causeway-frame point as Frostbite's Y-up position (the bake's `(x, z, y)` undone).
fn cw_to_fb(p: [f32; 3]) -> [f32; 3] {
    [p[0], p[2], p[1]]
}

fn soldier(pid: u32, team: u16, pos_cw: [f32; 3], ai: bool) -> ServerEntitySnap {
    ServerEntitySnap {
        entity_id: EntityId::new(pid, 0),
        team_id: team,
        domain: LocomotionDomain::Foot,
        role: nemesis_ai::AgentRole::Rifleman,
        pos_fb: cw_to_fb(pos_cw),
        vel_fb: [0.0; 3],
        health: 100.0,
        max_health: 100.0,
        alive: true,
        is_ai: ai,
        in_vehicle: false,
        cues: SoldierCues::default(),
    }
}

/// Memory holding one channel-0x23 message (the shape doc 07 gives, as the listener reads it).
#[derive(Default)]
struct MsgMem(std::collections::BTreeMap<usize, u8>);

impl MsgMem {
    fn put32(&mut self, a: usize, v: u32) {
        for (i, b) in v.to_le_bytes().into_iter().enumerate() {
            self.0.insert(a + i, b);
        }
    }
}

impl MemRead for MsgMem {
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

/// A type-0x10 message: part `part` of the static model whose entity +8 is `object`, new health `health`.
fn part_state_message(object: u32, part: u32, health: f32) -> MsgMem {
    let mut m = MsgMem::default();
    m.put32(MSG + 0x28, part);
    m.put32(MSG + 0x50, ENT as u32);
    m.put32(MSG + 0x60, health.to_bits());
    m.put32(ENT + 8, object);
    m
}

#[test]
fn adapter_runs_bots_on_causeway_with_a_recorded_event_stream() {
    let h = NavHandle::from_bytes(Path::new("wall.cwnav"), wall(), None, 2).expect("bridge");
    let mut a = OpforNemesisAdapter::new(7, [-50.0, -10.0, -50.0], [80.0, 40.0, 80.0], ControlPath::DirectInput);
    a.install_causeway(h.clone());
    for i in 0..3 {
        a.set_agent_skill(i, SkillTier::Veteran);
        a.set_agent_objective_fb(i, cw_to_fb([15.0, 25.0, 0.0]));
    }
    let mut feed = FeedCounters::default();
    // The recorded stream: a fence hit (state 1, alive), then the wall part destroyed, an unknown object, and a
    // group member report the level does not have.
    let stream: Vec<(u32, MsgMem)> = vec![
        (MSG_PART_STATE, part_state_message(200, 0, 40.0)),
        (MSG_PART_STATE, part_state_message(200, 1, 0.0)),
        (MSG_PART_STATE, part_state_message(9999, 0, 0.0)),
        (MSG_GROUP_PART, {
            let mut m = MsgMem::default();
            m.put32(MSG + 0x28, 4242);
            m.put32(MSG + 0x2C, 0);
            m.put32(MSG + 0x60, 1);
            m
        }),
    ];
    let mut version_before = 0;
    let mut outputs = 0usize;
    for tick in 0..90u32 {
        let mut snap = FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            ..FrostbiteWorldSnapshot::default()
        };
        let bots = [(0u32, [13.0, 5.0, 0.0]), (1, [15.0, 5.0, 0.0]), (2, [17.0, 5.0, 0.0])];
        for (pid, p) in bots {
            let s = soldier(pid, 1, p, true);
            if tick == 0 {
                snap.spawns.push(s)
            } else {
                snap.updates.push(s)
            }
        }
        if tick == 30 {
            version_before = h.counters().version;
            for (ty, m) in &stream {
                let r = decode_message(m, *ty, MSG, DecodeOptions::default());
                snap.nav_events.extend(reports_to_events(&r, &h.level.parts, &mut feed));
            }
        }
        outputs += a
            .ingest_world_snapshot(&snap)
            .iter()
            .filter(|o| matches!(o, BotControlOutput::DirectInput(_)))
            .count();
    }
    assert_eq!((feed.part_events, feed.unknown_objects), (2, 2), "{feed:?}");
    let c = h.counters();
    assert!(c.events >= 2 && c.tiles_rebuilt > 0 && c.pending == 0, "{c:?}");
    assert!(c.version > version_before, "{c:?}");
    assert!(c.plans > 0, "the bots planned on causeway: {c:?}");
    assert!(outputs > 0);
    // The wall part is at its destroyed state in the world.
    let state = h.with(|n| {
        let w = n.world();
        w.part_index(200, 1).map(|i| w.part_state(i))
    });
    assert_eq!(state, Some(1));
}

#[test]
fn vehicles_reach_the_bridge_with_seats_and_go_away() {
    // The coast corpus has a jeep's road; a jeep snapshot registers it, a seat event occupies it, then it is gone.
    let h = NavHandle::from_bytes(Path::new("coast.cwnav"), coast(), None, 2).expect("bridge");
    let mut a = OpforNemesisAdapter::new(9, [-50.0, -50.0, -50.0], [400.0, 60.0, 400.0], ControlPath::DirectInput);
    a.install_causeway(h.clone());
    let jeep = EntityId::new(crate::causeway_events::VEHICLE_ID_BASE, 0);
    let pos_cw = [30.0, 150.0, 2.0];
    for tick in 0..4u32 {
        let mut snap = FrostbiteWorldSnapshot {
            dt_seconds: 1.0 / 30.0,
            ..FrostbiteWorldSnapshot::default()
        };
        // One bot (the manager runs its navigation layer for its agents).
        let bot = soldier(5, 1, [25.0, 150.0, 2.0], true);
        if tick == 0 {
            snap.spawns.push(bot)
        } else {
            snap.updates.push(bot)
        }
        snap.vehicles.push(VehicleSnap {
            entity_id: jeep,
            kind: Bc2Vehicle::Jeep,
            team_id: 0,
            pos_fb: cw_to_fb(pos_cw),
            vel_fb: [0.0; 3],
            yaw_nem: 0.0,
            alive: tick < 3,
        });
        if tick == 1 {
            snap.nav_events.push(NavEvent::SeatOccupancy {
                vehicle: jeep,
                seat: 0,
                occupant: Some(EntityId::new(5, 0)),
            });
        }
        if tick == 3 {
            snap.nav_events.push(NavEvent::VehicleGone { vehicle: jeep });
        }
        let _ = a.ingest_world_snapshot(&snap);
        if tick == 1 {
            assert_eq!(h.counters().events, 1, "the seat event reached the bridge");
        }
    }
    // Registered (a plan may board it), occupied, then gone: two events, and Nemesis despawned it.
    assert_eq!(h.counters().events, 2);
    assert!(a.manager().nav_world().is_some());
}

/// The real-level check (game tier): `CW13_CWNAV`, else `BFO_ROOT`'s baked MP_005, and the `.cwscene` beside it.
fn real_level() -> (PathBuf, Vec<u8>) {
    let rel = crate::causeway_nav::cwnav_path(Path::new(""), "bfbc2", "mp_005");
    let nav = opfor_vfs::game_tier::path("CW13_CWNAV", &rel.to_string_lossy());
    // round CONC-ALL: the host loader refuses a stale bake (no CONC); re-bake it with Setup first
    let bytes = std::fs::read(&nav).unwrap_or_else(|e| panic!("{}: {e}", nav.display()));
    if let Some(why) = crate::causeway_nav::stale_bake(&bytes) {
        panic!("{}: {why}", nav.display());
    }
    let scene_path = crate::causeway_nav::scene_beside(&nav);
    let scene = std::fs::read(&scene_path).unwrap_or_else(|e| panic!("{}: {e}", scene_path.display()));
    (nav, scene)
}

#[test]
#[ignore = "game: BFO_ROOT with a baked MP_005 .cwnav (or CW13_CWNAV)"]
fn a_real_levels_cwnav_loads_plans_and_rebuilds_in_the_host_path() {
    let (path, scene_bytes) = real_level();
    let t0 = std::time::Instant::now();
    let h = NavHandle::load(&path, 4).expect("load");
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let scene = SceneView::open(&scene_bytes).expect("scene");
    let (mut spawns, mut objectives) = (Vec::new(), Vec::new());
    for i in 0..scene.seeds.len() {
        let s = scene.seeds.get(i).expect("seed");
        if s.kind == SeedKind::SoldierSpawn as u8 {
            spawns.push((s.team, s.pos));
        } else if s.kind == SeedKind::Objective as u8 {
            objectives.push(s.pos);
        }
    }
    assert!(!spawns.is_empty() && !objectives.is_empty());
    let mut w = h.world();
    // Spawn -> objective routes on foot (host frame in, host frame out), as the manager asks for them: every
    // soldier spawn to every objective, both snapped onto the mesh within 15 m (botmeasure's rule; CW14 measured
    // 81 of 123 pairs on MP_005, the rest on other islands).
    let (mut tried, mut found, mut off, mut ms) = (0usize, 0usize, 0usize, Vec::new());
    let nv = |p: [f32; 3]| mirror(Vec3::new(p[0], p[1], p[2]));
    for &(_, sp) in &spawns {
        for &ob in &objectives {
            tried += 1;
            let (Some(a), Some(b)) = (
                w.nearest(nv(sp), LocomotionDomain::Foot, 15.0),
                w.nearest(nv(ob), LocomotionDomain::Foot, 15.0),
            ) else {
                off += 1;
                continue;
            };
            let t = std::time::Instant::now();
            let p = w.find_path(a, b, LocomotionDomain::Foot, &NoOverlay);
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
            found += usize::from(p.is_some_and(|p| p.waypoints.len() >= 2));
        }
    }
    // One multimodal plan, the way the leg executor asks.
    let (sp, ob) = (spawns[0].1, objectives[0]);
    let t = std::time::Instant::now();
    let plan = w.plan(
        &NavPlanRequest {
            agent: AgentId::new(1, 0),
            entity: EntityId::new(1, 0),
            faction: FactionId(u16::from(spawns[0].0.max(1))),
            start: NavStart::Foot(mirror(Vec3::new(sp[0], sp[1], sp[2]))),
            goal: mirror(Vec3::new(ob[0], ob[1], ob[2])),
            now: Tick(1),
            profile: nemesis_nav::NavAgentProfile::default(),
            vehicles: None,
        },
        &NoOverlay,
    );
    let plan_ms = t.elapsed().as_secs_f64() * 1000.0;
    // Destruction: the first part (in the graph's order) whose state change queues tiles, through the listener's
    // decoding of a type-0x10 message.
    let lv = std::sync::Arc::clone(&h.level);
    let mut feed = FeedCounters::default();
    let mut destroyed = None;
    let candidates = lv.parts.keys();
    for (object, part) in candidates.into_iter().take(4000) {
        let r = decode_message(
            &part_state_message(object, u32::from(part), 0.0),
            MSG_PART_STATE,
            MSG,
            DecodeOptions::default(),
        );
        let ev = reports_to_events(&r, &lv.parts, &mut feed);
        let Some(e) = ev.first() else { continue };
        let ch = w.apply_event(e);
        if ch.world_changed && h.counters().pending > 0 {
            destroyed = Some((object, part, h.counters().pending));
            break;
        }
    }
    let (object, part, queued) = destroyed.expect("a part with tiles");
    let t = std::time::Instant::now();
    let mut ticks = 0u64;
    while h.counters().pending > 0 && ticks < 10_000 {
        ticks += 1;
        w.observe(Tick(ticks), &[]);
    }
    let rebuild_ms = t.elapsed().as_secs_f64() * 1000.0;
    let c = h.counters();
    // Collapse through a type-0x14 message for the same object.
    let mut om = MsgMem::default();
    om.put32(MSG + 0x2C, ENT as u32);
    om.put32(ENT + 8, object);
    let collapse = reports_to_events(
        &decode_message(&om, MSG_OBJECT_DESTROYED, MSG, DecodeOptions::default()),
        &lv.parts,
        &mut feed,
    );
    let ch = collapse.first().map(|e| w.apply_event(e));
    while h.counters().pending > 0 && ticks < 20_000 {
        ticks += 1;
        w.observe(Tick(ticks), &[]);
    }
    ms.sort_by(f64::total_cmp);
    eprintln!(
        "cw13 real level {}: {} bytes, load {load_ms:.0} ms, {} classes, {} objects / {} parts, {} spawner sites; \
         routes {found}/{tried} ({off} with a point off the mesh; median {:.2} ms, max {:.2} ms); plan {:?} legs in {plan_ms:.1} ms; destroyed \
         object {object} part {part}: {queued} tiles queued, rebuilt {} at 4 tiles/tick in {ticks} ticks \
         ({rebuild_ms:.0} ms), version {}; collapse {:?}, pending after {}",
        path.display(),
        lv.bytes,
        lv.classes.all.len(),
        lv.parts.objects(),
        lv.parts.parts(),
        lv.sites.len(),
        ms[ms.len() / 2],
        ms[ms.len() - 1],
        plan.as_ref().map(|p| p.legs.len()),
        c.tiles_rebuilt,
        c.version,
        ch,
        h.counters().pending,
    );
    assert!(found * 2 >= tried, "routes found {found} of {tried}");
    assert!(plan.is_ok_and(|p| !p.legs.is_empty()));
    assert!(c.tiles_rebuilt > 0 && c.pending == 0 && queued > 0);
    assert_eq!(h.rebuild_step(4), 0);
}

/// BOT-MOVE1: CW13-LIVE's MP_005 scene headless (the twelve bots at the spawn points the live run logged, the
/// capture points, the human observer pid 0, empty team-0 vehicles parked at both bases as the live scan reports
/// them), through the live path (`FrameBatcher` per player per frame) with the bots moved by their own commands.
/// Every bot must get a plan and walk towards its objective (the empty vehicles were taken for enemies before).
#[test]
#[ignore = "game: BFO_ROOT with a baked MP_005 .cwnav (or CW13_CWNAV)"]
fn real_level_bots_plan_and_walk_through_the_frame_batcher() {
    use crate::opfor_nemesis::{ConquestFlagSnap, FrameBatcher};
    let (path, scene_bytes) = real_level();
    let h = NavHandle::load(&path, 4).expect("load");
    let scene = SceneView::open(&scene_bytes).expect("scene");
    let mut objectives = Vec::new();
    for i in 0..scene.seeds.len() {
        let s = scene.seeds.get(i).expect("seed");
        if s.kind == SeedKind::Objective as u8 {
            objectives.push(cw_to_fb(s.pos));
        }
    }
    // MP_005's capture points as the live run read the first one; the rest from the scene's objective seeds.
    let mut flags = vec![ConquestFlagSnap {
        zone_id: 1,
        pos_fb: [-111.024_15, 60.282_57, 163.330_46],
        owner_team: None,
        contested: true,
    }];
    for (i, o) in objectives.iter().enumerate() {
        flags.push(ConquestFlagSnap {
            zone_id: 2 + i as u32,
            pos_fb: *o,
            owner_team: None,
            contested: true,
        });
    }
    let spawns: [(u32, u16, [f32; 3]); 12] = [
        (1, 1, [229.22, 68.60, 464.33]),
        (2, 2, [-439.89, 67.83, -132.04]),
        (3, 1, [211.27, 67.95, 474.69]),
        (4, 2, [-421.78, 67.11, -137.81]),
        (5, 1, [223.72, 67.95, 480.40]),
        (6, 2, [-442.88, 66.95, -120.32]),
        (7, 1, [247.52, 69.00, 444.76]),
        (8, 2, [-431.46, 66.88, -89.56]),
        (9, 1, [228.32, 68.60, 465.82]),
        (10, 2, [-446.09, 66.88, -89.53]),
        (11, 1, [209.58, 67.95, 473.44]),
        (12, 2, [-439.19, 67.83, -131.90]),
    ];
    let mut a = OpforNemesisAdapter::new(
        795_745,
        [-1024.0, -100.0, -1024.0],
        [1024.0, 400.0, 1024.0],
        ControlPath::DirectInput,
    );
    a.install_causeway(h.clone());
    let mut b = FrameBatcher::new();
    b.set_objectives(flags.clone(), Vec::new());
    let mut pos: std::collections::BTreeMap<u32, [f32; 3]> = spawns.iter().map(|&(p, _, s)| (p, s)).collect();
    let mut moving_frames: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    // The last command per bot (forward, strafe, fire, interact), printed for the ones that stop.
    let mut last: std::collections::BTreeMap<u32, (f32, f32, bool, bool, bool)> = std::collections::BTreeMap::new();
    let dt = 1.0 / 30.0;
    // Empty vehicles parked at both bases, as the live scan reports them (team 0: the scan reads no team).
    let parked: [(usize, &str, [f32; 3]); 4] = [
        (0x1000_0000, "Vehicles/Humvee/Humvee", [220.0, 68.0, 470.0]),
        (0x1000_1000, "Vehicles/M1A2/M1A2", [235.0, 68.6, 455.0]),
        (0x1000_2000, "Vehicles/Vodnik/Vodnik", [-435.0, 67.8, -125.0]),
        (0x1000_3000, "Vehicles/T90/T90", [-440.0, 66.9, -100.0]),
    ];
    for _frame in 0..900u32 {
        for &(ptr, sid, p) in &parked {
            let mut m = [0.0f32; 16];
            m[0] = 1.0;
            m[5] = 1.0;
            m[10] = 1.0;
            m[15] = 1.0;
            m[12] = p[0];
            m[13] = p[1];
            m[14] = p[2];
            b.tracker_mut().see(crate::causeway_events::VehicleSighting {
                ptr,
                name_sid: sid.to_string(),
                team: 0,
                matrix: m,
                alive: true,
            });
        }
        b.end_vehicle_tick(dt);
        // The human observer (pid 0, not deployed) ticks first, as on the server.
        let _ = b.observe_and_maybe_step(
            &mut a,
            0,
            1,
            false,
            false,
            false,
            LocomotionDomain::Foot,
            nemesis_ai::AgentRole::Rifleman,
            None,
            dt,
            100,
            100,
        );
        for &(pid, team, _) in &spawns {
            let out = b.observe_and_maybe_step(
                &mut a,
                pid,
                team,
                true,
                true,
                false,
                LocomotionDomain::Foot,
                nemesis_ai::AgentRole::Rifleman,
                pos.get(&pid).copied(),
                dt,
                100,
                100,
            );
            if let Some(BotControlOutput::DirectInput(inp)) = &out {
                last.insert(
                    pid,
                    (
                        inp.move_forward,
                        inp.move_strafe,
                        inp.fire_primary,
                        inp.interact,
                        matches!(inp.seat_command, nemesis_proto::SeatCommand::Mount { .. }),
                    ),
                );
            }
            if let Some(BotControlOutput::DirectInput(inp)) = out
                && (inp.move_forward.abs() > 0.05 || inp.move_strafe.abs() > 0.05)
            {
                *moving_frames.entry(pid).or_default() += 1;
                // Throttle along the aim, strafe along its right, as the game moves a soldier (live, BOT-MOVE1):
                // Frostbite forward (-sin yaw, cos yaw) in x / z, right (-cos yaw, -sin yaw).
                let (sy, cy) = inp.aim_yaw_rad.sin_cos();
                let dx = -sy * inp.move_forward - cy * inp.move_strafe;
                let dz = cy * inp.move_forward - sy * inp.move_strafe;
                let p = pos.get_mut(&pid).expect("pos");
                p[0] += dx * 3.5 * dt;
                p[2] += dz * 3.5 * dt;
            }
        }
    }
    let c = h.counters();
    let flat = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    // (pid, metres moved, frames with movement, objective distance at the start, at the end)
    let moved: Vec<(u32, f32, u32, f32, f32)> = spawns
        .iter()
        .map(|&(pid, _, s)| {
            let p = pos[&pid];
            let obj = a.agent_objective_fb(pid).unwrap_or([f32::NAN; 3]);
            (
                pid,
                flat(p, s),
                moving_frames.get(&pid).copied().unwrap_or(0),
                flat(s, obj),
                flat(p, obj),
            )
        })
        .collect();
    // Direct plans from each raw spawn to the nearest flag, as the leg executor asks (no snapping).
    let mut w = h.world();
    let mut direct = Vec::new();
    for &(pid, team, s) in &spawns {
        let goal = flags
            .iter()
            .map(|f| f.pos_fb)
            .min_by(|x, y| {
                let dx = (x[0] - s[0]).hypot(x[2] - s[2]);
                let dy = (y[0] - s[0]).hypot(y[2] - s[2]);
                dx.total_cmp(&dy)
            })
            .expect("flag");
        let r = w.plan(
            &NavPlanRequest {
                agent: AgentId::new(pid, 0),
                entity: EntityId::new(pid, 0),
                faction: FactionId(team),
                start: NavStart::Foot(crate::hpd_nav::fb_to_nemesis(s)),
                goal: crate::hpd_nav::fb_to_nemesis(goal),
                now: Tick(1),
                profile: nemesis_nav::NavAgentProfile::default(),
                vehicles: None,
            },
            &NoOverlay,
        );
        direct.push((pid, r.map(|p| p.legs.len()).map_err(|e| format!("{e:?}"))));
    }
    eprintln!(
        "bot-move1 real level: flags {:?}\n  bridge {c:?}\n  moved (pid, metres, frames with movement) {moved:?}\n  direct plans {direct:?}",
        flags.iter().map(|f| f.pos_fb).collect::<Vec<_>>()
    );
    for m in moved.iter().filter(|m| m.1 <= 10.0 || m.4 + 10.0 >= m.3) {
        let p = pos[&m.0];
        let near = parked
            .iter()
            .map(|v| (v.1, flat(p, v.2)))
            .min_by(|x, y| x.1.total_cmp(&y.1));
        eprintln!(
            "  stopped pid {} at {p:?}: last command {:?}, nearest parked vehicle {near:?}",
            m.0,
            last.get(&m.0)
        );
    }
    // A bot whose plan starts with a parked vehicle walks to it and asks to mount (the harness seats nobody, the
    // game does): that counts as following its plan, as walking towards the objective does.
    let boarding = |m: &(u32, f32, u32, f32, f32)| {
        let p = pos[&m.0];
        last.get(&m.0).is_some_and(|l| l.4) && parked.iter().any(|v| flat(p, v.2) < 8.0)
    };
    let walkers = moved.iter().filter(|m| m.1 > 10.0 || boarding(m)).count();
    let closer = moved.iter().filter(|m| m.4 + 10.0 < m.3 || boarding(m)).count();
    let firing = last.values().filter(|l| l.2).count();
    assert!(walkers >= 10, "only {walkers} of 12 bots walked: {moved:?}");
    assert!(
        closer >= 10,
        "only {closer} of 12 bots got closer to their objective: {moved:?}"
    );
    assert_eq!(firing, 0, "bots fire with no enemy in sight: {last:?}");
}

/// Round NAV-BAKE (NAV-CONSOLE-01): any level's bake through the host's own loader. `NAV_BAKE_CWNAV` names the
/// `.cwnav` (its `.cwscene` beside it); run once per level, since the host keeps a loaded file for the process.
/// The level must load as the host loads it (classes, part table, spawner sites), have a foot class, carry the
/// tactical layer, and route on foot from a soldier spawn to an objective; one `nav-bake-host {...}` line gives the
/// figures (load time, classes per domain, cover / perches / lanes / chokes, routes, one multimodal plan).
#[test]
fn a_baked_levels_cwnav_loads_in_the_host_loader() {
    let Some(path) = std::env::var_os("NAV_BAKE_CWNAV").map(PathBuf::from) else {
        eprintln!("nav-bake: NAV_BAKE_CWNAV not set; skipped");
        return;
    };
    // round CONC-ALL: every bake carries the concealment layer (empty with a reason when the level has no grass)
    let raw = std::fs::read(&path).expect("the .cwnav");
    assert_eq!(crate::causeway_nav::stale_bake(&raw), None, "a stale bake");
    let t0 = std::time::Instant::now();
    let h = NavHandle::load(&path, 4).expect("the host loader");
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let lv = std::sync::Arc::clone(&h.level);
    assert!(lv.classes.foot.is_some(), "no foot class");
    let bytes = crate::causeway_nav::load_static(&path).expect("bytes");
    let world = causeway_runtime::World::load(bytes).expect("world");
    let (covers, perches, lanes, chokes) = causeway_runtime::tact::Tactical::load(&world).map_or((0, 0, 0, 0), |t| {
        let v = t.view();
        (v.covers.len(), v.perches.len(), v.lanes.len(), v.chokes.len())
    });
    drop(world);
    let scene_bytes = std::fs::read(crate::causeway_nav::scene_beside(&path)).expect("the .cwscene");
    let scene = SceneView::open(&scene_bytes).expect("scene");
    let (mut spawns, mut objectives) = (Vec::new(), Vec::new());
    for i in 0..scene.seeds.len() {
        let s = scene.seeds.get(i).expect("seed");
        if s.kind == SeedKind::SoldierSpawn as u8 {
            spawns.push((s.team, s.pos));
        } else if s.kind == SeedKind::Objective as u8 {
            objectives.push(s.pos);
        }
    }
    let mut w = h.world();
    let nv = |p: [f32; 3]| mirror(Vec3::new(p[0], p[1], p[2]));
    let (mut tried, mut found, mut off) = (0usize, 0usize, 0usize);
    for &(_, sp) in spawns.iter().take(40) {
        for &ob in objectives.iter().take(12) {
            tried += 1;
            let (Some(a), Some(b)) = (
                w.nearest(nv(sp), LocomotionDomain::Foot, 15.0),
                w.nearest(nv(ob), LocomotionDomain::Foot, 15.0),
            ) else {
                off += 1;
                continue;
            };
            found += usize::from(
                w.find_path(a, b, LocomotionDomain::Foot, &NoOverlay)
                    .is_some_and(|p| p.waypoints.len() >= 2),
            );
        }
    }
    let plan_legs = match (spawns.first(), objectives.first()) {
        (Some(&(team, sp)), Some(&ob)) => w
            .plan(
                &NavPlanRequest {
                    agent: AgentId::new(1, 0),
                    entity: EntityId::new(1, 0),
                    faction: FactionId(u16::from(team.max(1))),
                    start: NavStart::Foot(nv(sp)),
                    goal: nv(ob),
                    now: Tick(1),
                    profile: nemesis_nav::NavAgentProfile::default(),
                    vehicles: None,
                },
                &NoOverlay,
            )
            .map_or(0, |p| p.legs.len()),
        _ => 0,
    };
    let c = &lv.classes;
    eprintln!(
        "nav-bake-host {{\"cwnav\":\"{}\",\"bytes\":{},\"load_ms\":{load_ms:.0},\"classes\":{},\"foot\":{},\
         \"ground\":{},\"boat\":{},\"heli\":{},\"plane\":{},\"objects\":{},\"parts\":{},\"spawner_sites\":{},\
         \"covers\":{covers},\"perches\":{perches},\"lanes\":{lanes},\"chokes\":{chokes},\"spawns\":{},\
         \"objectives\":{},\"routes_tried\":{tried},\"routes_found\":{found},\"routes_off_mesh\":{off},\
         \"plan_legs\":{plan_legs}}}",
        path.display().to_string().replace('\\', "/"),
        lv.bytes,
        c.all.len(),
        c.foot.is_some(),
        c.light.is_some() || c.heavy.is_some(),
        c.boat.is_some(),
        c.heli.is_some(),
        c.plane.is_some(),
        lv.parts.objects(),
        lv.parts.parts(),
        lv.sites.len(),
        spawns.len(),
        objectives.len(),
    );
    assert!(covers > 0, "no tactical layer (cover points)");
    // an air level (BF1943's Coral Sea: carriers and islets, objectives in the air) has no spawn -> objective foot
    // route, in DICE's .hpd either: NAV_BAKE_FOOT_ROUTES=0 says so
    let foot_routes = std::env::var("NAV_BAKE_FOOT_ROUTES").map_or(true, |v| v.trim() != "0");
    if foot_routes && !spawns.is_empty() && !objectives.is_empty() {
        assert!(found > 0, "no spawn -> objective route of {tried} ({off} off the mesh)");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Concealment (round BOT-17)
// ---------------------------------------------------------------------------------------------------------------

fn meadow() -> &'static [u8] {
    static NAV: OnceLock<Vec<u8>> = OnceLock::new();
    baked(&NAV, causeway_build::conc::meadow)
}

#[test]
fn grass_setting_comes_from_dev_then_settings_ini() {
    use crate::causeway_nav::{CausewayConfig, GrassSetting, grass_setting, undergrowth_setting};
    let ini = "[WindowSettings]\r\nWidth=1280\r\n[Graphics]\r\nDxVersion=auto\r\nUndergrowth=low\r\n";
    assert_eq!(undergrowth_setting(ini), Some(GrassSetting::Low));
    assert_eq!(
        undergrowth_setting("[Graphics]\nUndergrowth = High\n"),
        Some(GrassSetting::MediumHigh)
    );
    // Only [Graphics] counts; no item: none.
    assert_eq!(undergrowth_setting("[Other]\nUndergrowth=low\n"), None);
    assert_eq!(undergrowth_setting("[Graphics]\nTerrain=high\n"), None);

    let mut cfg = CausewayConfig::default();
    assert_eq!(grass_setting(&cfg, Some(ini)).0, GrassSetting::Low);
    assert_eq!(grass_setting(&cfg, None).0, GrassSetting::MediumHigh);
    assert!(cfg.apply_key("bot_grass", "enhanced"));
    assert_eq!(
        grass_setting(&cfg, Some(ini)),
        (GrassSetting::Enhanced, "[dev] bot_grass")
    );
    assert!(cfg.apply_key("bot_grass", "1.5"));
    assert_eq!(cfg.grass, Some(GrassSetting::Scale(1.5)));
    // DICE's draw distances for the common ViewDistance 55: 16 m Low, 48 m Medium / High, 96 m Enhanced (x2).
    assert_eq!(GrassSetting::Low.view().draw_distance(55.0), 16.0);
    assert_eq!(GrassSetting::MediumHigh.view().draw_distance(55.0), 48.0);
    assert_eq!(GrassSetting::Enhanced.view().draw_distance(55.0), 96.0);
    assert!(cfg.apply_key("bot_concealment", "off"));
    assert!(!cfg.concealment);
}

/// The wall's bake as an install's old bake looks: its `CONC` chunk dropped and the file written as 1.5 (from before
/// every bake carried `CONC`), as causeway's own `a_cwnav_without_conc_is_a_stale_bake` makes it.
fn wall_without_conc() -> Vec<u8> {
    use causeway_format::container::{Container, ContainerWriter};
    use causeway_format::{conc::CONC, nav};
    let c = Container::parse(wall(), nav::MAGIC, nav::MAJOR).expect("container");
    let mut w = ContainerWriter::new(nav::MAGIC, nav::MAJOR, 5, c.header.source_hash);
    for ch in c.chunks.iter().filter(|ch| ch.id != CONC) {
        w.add(ch.id, ch.major, ch.minor, ch.data.to_vec());
    }
    w.finish()
}

#[test]
fn the_host_loader_refuses_a_stale_bake_without_conc() {
    // round CONC-ALL: since .cwnav 1.6 every bake carries CONC (the wall's is empty, with its reason); an install's
    // old bake is a 1.5 file without it: the wall's bake with its CONC chunk dropped, as causeway's own test makes it
    assert_eq!(crate::causeway_nav::stale_bake(wall()), None);
    assert_eq!(crate::causeway_nav::stale_bake(meadow()), None);
    let old = wall_without_conc();
    assert!(
        crate::causeway_nav::stale_bake(&old).is_some_and(|w| w.starts_with("stale bake (.cwnav 1.5")),
        "{:?}",
        crate::causeway_nav::stale_bake(&old)
    );
    let dir = std::env::temp_dir().join(format!("opfor-conc-all-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let stale = dir.join("wall.cwnav");
    std::fs::write(&stale, &old).expect("write");
    let err = NavHandle::load(&stale, 2).err().expect("refused");
    assert!(err.contains("stale bake"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_levels_conc_layer_reaches_the_bots_in_the_hosts_frame() {
    let grid = crate::causeway_nav::concealment_grid(meadow())
        .expect("CONC")
        .expect("grid");
    assert_eq!(grid.cell_count(), 3704);
    // causeway (x, y) is the host's Nemesis (x, -y): the tall grass at causeway (-10.5, 3.5).
    let c = grid.cover_at(-10.5, -3.5).expect("tall grass");
    assert_eq!(c.height, 0.75);
    // The wall has no ground cover: its CONC (always written since .cwnav 1.6) holds no cells.
    assert!(
        crate::causeway_nav::concealment_grid(wall())
            .expect("open")
            .is_none_or(|g| g.cell_count() == 0)
    );

    // install_concealment: the level's .cwnav (here a named file), the grass setting from [dev].
    let dir = std::env::temp_dir().join(format!("opfor-bot17-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let file = dir.join("meadow.cwnav");
    std::fs::write(&file, meadow()).expect("write");
    let h = NavHandle::from_bytes(Path::new("wall.cwnav"), wall(), None, 2).expect("bridge");
    let mut a = OpforNemesisAdapter::new(7, [-50.0, -10.0, -50.0], [80.0, 40.0, 80.0], ControlPath::DirectInput);
    a.install_causeway(h);
    let mut cfg = crate::causeway_nav::CausewayConfig::default();
    assert!(cfg.apply_key("bot_grass", "low"));
    let line = crate::opfor_nemesis::install_concealment(&mut a, &dir, &cfg, &file);
    assert!(line.contains("3704 ground-cover cells"), "{line}");
    assert!(line.contains("draws to 16 m"), "{line}");
    assert_eq!(a.manager().concealment().map(|g| g.cell_count()), Some(3704));
    assert_eq!(a.manager().grass_view().view_distance_scale, 0.5);
    // A level with no ground cover: its CONC (always written since .cwnav 1.6) holds no cells.
    let plain = dir.join("wall.cwnav");
    std::fs::write(&plain, wall()).expect("write");
    let line = crate::opfor_nemesis::install_concealment(&mut a, &dir, &cfg, &plain);
    assert!(line.contains(" 0 ground-cover cells"), "{line}");
    assert!(a.manager().concealment().is_none_or(|g| g.cell_count() == 0));
    // An old bake without CONC: no grid, the bots see through grass (logged).
    let old = dir.join("wall_1_5.cwnav");
    std::fs::write(&old, wall_without_conc()).expect("write");
    let line = crate::opfor_nemesis::install_concealment(&mut a, &dir, &cfg, &old);
    assert!(line.contains("no CONC layer"), "{line}");
    assert!(a.manager().concealment().is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Round BOT-45b: the host's gunner's seats and team-need values reach causeway's planner. On the coast, a jeep
/// with a driver's seat and a second seat: marked a gunner's seat, a bot that boards behind a coming driver takes it
/// as a gunner; the jeep's value by team need (its team's armour all idle) makes the drive cheaper, the route the
/// same.
#[test]
fn gunner_seats_and_team_need_reach_the_planner() {
    use causeway_runtime::multimodal::{SeatInfo, SeatRole, VehicleKind};
    use causeway_runtime::vehicle::VehicleSpec;
    use nemesis_nav::{LegMode, NavVehicleState};

    let h = NavHandle::from_bytes(Path::new("coast.cwnav"), coast(), None, 2).expect("bridge");
    let jeep = EntityId::new(crate::causeway_events::VEHICLE_ID_BASE, 0);
    let seat = |index: u8, role: SeatRole, y: f64| SeatInfo {
        index,
        role,
        entry: [0.0, y, 0.0],
        exit: [0.0, y, 0.0],
        radius: 2.0,
        occupant: None,
        parachute: false,
    };
    let me = EntityId::new(5, 0);
    let request = |entity: EntityId| NavPlanRequest {
        agent: AgentId::new(entity.index(), 0),
        entity,
        faction: FactionId(1),
        start: NavStart::Foot(Vec3::new(20.0, 150.0, 2.0)),
        goal: Vec3::new(220.0, 150.0, 2.0),
        now: Tick(30),
        profile: nemesis_nav::NavAgentProfile::default(),
        vehicles: None,
    };
    let plain = h.with(|nav| {
        nav.register_vehicle(
            jeep,
            causeway_nemesis::VehicleTemplate {
                class: h.level.classes.light.expect("light class"),
                kind: VehicleKind::Ground(VehicleSpec::JEEP),
                team: 0,
                seats: vec![seat(0, SeatRole::Driver, 1.6), seat(1, SeatRole::Passenger, -1.6)],
            },
        );
        nav.observe(
            Tick(30),
            &[NavVehicleState {
                entity: jeep,
                faction: FactionId(1),
                domain: LocomotionDomain::Wheeled,
                position: Vec3::new(30.0, 150.0, 2.0),
                yaw_rad: 0.0,
                velocity: Vec3::ZERO,
                alive: true,
            }],
        );
        let p = nav.plan(&request(me), &NoOverlay).expect("plan");
        nav.release_plan(p.id, me);
        p
    });
    assert!(h.set_gunner_seats(jeep, &[1]));
    assert!(
        !h.set_gunner_seats(EntityId::new(0x7777, 0), &[1]),
        "an unknown vehicle"
    );
    let need = crate::causeway_nav::team_need_values(&[crate::causeway_nav::VehicleNeed {
        entity: jeep,
        team: 1,
        kind: Bc2Vehicle::Jeep,
        driver: false,
        free_gun_seats: 1,
        armed: true,
    }]);
    assert_eq!(need, vec![(jeep, 550)]);
    h.set_vehicle_values(&need);
    let (q, rider) = h.with(|nav| {
        let q = nav.plan(&request(me), &NoOverlay).expect("plan");
        // A second bot boards behind the first (its plan holds the driver's seat): the gun seat, as a gunner.
        let r = nav.plan(&request(EntityId::new(6, 0)), &NoOverlay).expect("plan");
        (q, r)
    });
    let modes = |p: &nemesis_nav::NavPlan| p.legs.iter().map(|l| l.mode).collect::<Vec<_>>();
    assert_eq!(modes(&q), modes(&plain));
    assert!(modes(&q).contains(&LegMode::Ground));
    assert!(q.cost < plain.cost, "{} vs {}", q.cost, plain.cost);
    assert!(
        rider.legs.iter().any(|l| l.vehicle == Some(jeep) && l.seat == Some(1)),
        "the rider takes the gun seat: {:?}",
        rider
            .legs
            .iter()
            .map(|l| (l.mode, l.vehicle, l.seat))
            .collect::<Vec<_>>()
    );
}
