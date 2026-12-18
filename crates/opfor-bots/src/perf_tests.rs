//! Bot step cost on a real level (round BOT-PERF-0): the live path (`FrameBatcher` per player per frame, the
//! adapter's per-bot reads and log lines, one Nemesis step per frame) on a real `.cwnav` with its concealment layer,
//! 0 / 8 / 16 / 31 bots and one human, timed per frame.
//!
//! `cargo test --release --target i686-pc-windows-msvc -p opfor-bots perf_ -- --ignored --nocapture` (the game's
//! own target; add `--features nemesis-prof` with `BOT_PERF_PROF=1` for the per-phase split). `BOT_PERF_CWNAV` names the `.cwnav` (else
//! `BFO_ROOT`'s MP_012GR), `BOT_PERF_BOTS` the counts (`0,8,16,31`), `BOT_PERF_FRAMES` the measured frames (1800,
//! one minute at 30 Hz, after 150 warm-up frames). One `bot-perf-level {...}` JSON line per count; `digest` hashes
//! every bot command of the run, so two builds that must behave the same show the same digest. `BOT_PERF_GATE=1`
//! makes the 31-bot run a regression gate ([`GATE_US`]). `BOT_PERF_JITTER_MM` (round BOT-PERF-0b) nudges every bot
//! by up to that many millimetres each frame, as the game's physics does (a refused bot here otherwise stays bit
//! for bit still, the failed-plan memo's best case); `memo` reports the bridge's failed plans answered from memory
//! (`hits`) against the leg executors' failures.
//!
//! The game is not here: no memory reads, no input pushes, no damage (nobody dies), and the bots move kinematically
//! (3.5 m/s along their commands, at the foot mesh's height, a step off the mesh refused). What the figures cover is
//! the bot code's own time on the server thread.

use std::path::PathBuf;
use std::time::Instant;

use causeway_format::scene::{SceneView, SeedKind};
use nemesis_proto::LocomotionDomain;

use crate::causeway_nav::NavHandle;
use crate::opfor_nemesis::{BotControlOutput, ConquestFlagSnap, ControlPath, FrameBatcher, OpforNemesisAdapter};

/// A causeway-frame point as Frostbite's Y-up position (the bake's `(x, z, y)` undone).
fn cw_to_fb(p: [f32; 3]) -> [f32; 3] {
    [p[0], p[2], p[1]]
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let i = ((sorted.len() as f64 - 1.0) * q).round() as usize;
    sorted[i.min(sorted.len() - 1)]
}

/// median / p95 / p99 / max of `v` (microseconds).
fn stats(v: &[f64]) -> [f64; 4] {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    [
        percentile(&s, 0.5),
        percentile(&s, 0.95),
        percentile(&s, 0.99),
        s.last().copied().unwrap_or(0.0),
    ]
}

fn stats_json(v: &[f64]) -> String {
    let [m, p95, p99, max] = stats(v);
    format!("{{\"median_us\":{m:.1},\"p95_us\":{p95:.1},\"p99_us\":{p99:.1},\"max_us\":{max:.1}}}")
}

fn level_path() -> PathBuf {
    let rel = crate::causeway_nav::cwnav_path(std::path::Path::new(""), "bfbc2", "mp_012gr");
    opfor_vfs::game_tier::path("BOT_PERF_CWNAV", &rel.to_string_lossy())
}

struct Level {
    path: PathBuf,
    spawns: [Vec<[f32; 3]>; 2],
    flags: Vec<ConquestFlagSnap>,
}

fn load_level() -> Level {
    let path = level_path();
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    if let Some(why) = crate::causeway_nav::stale_bake(&raw) {
        panic!("{}: {why}", path.display());
    }
    drop(raw);
    let scene_bytes = std::fs::read(crate::causeway_nav::scene_beside(&path)).expect("the .cwscene");
    let scene = SceneView::open(&scene_bytes).expect("scene");
    let (mut spawns, mut flags) = ([Vec::new(), Vec::new()], Vec::new());
    for i in 0..scene.seeds.len() {
        let s = scene.seeds.get(i).expect("seed");
        if s.kind == SeedKind::SoldierSpawn as u8 && (1..=2).contains(&s.team) {
            spawns[usize::from(s.team - 1)].push(cw_to_fb(s.pos));
        } else if s.kind == SeedKind::Objective as u8 {
            flags.push(ConquestFlagSnap {
                zone_id: 1 + flags.len() as u32,
                pos_fb: cw_to_fb(s.pos),
                owner_team: None,
                contested: true,
            });
        }
    }
    assert!(
        !spawns[0].is_empty() && !spawns[1].is_empty(),
        "{}: no soldier spawns for both teams",
        path.display()
    );
    Level { path, spawns, flags }
}

/// The phase split from nemesis's timers (`nemesis-prof` feature), mean microseconds per frame.
#[cfg(feature = "nemesis-prof")]
fn take_phases(frames: usize) -> String {
    use nemesis_core::prof::{Phase, take, take_max};
    let t = take();
    let max = take_max();
    let n = frames.max(1) as f64;
    // mean microseconds per frame, calls per frame, the longest single call (microseconds)
    let parts: Vec<String> = Phase::ALL
        .iter()
        .map(|p| {
            let i = *p as usize;
            format!(
                "\"{}\":[{:.1},{:.2},{:.0}]",
                p.name(),
                t[i].0 as f64 / 1000.0 / n,
                t[i].1 as f64 / n,
                max[i] as f64 / 1000.0
            )
        })
        .collect();
    format!("{{{}}}", parts.join(","))
}

#[cfg(not(feature = "nemesis-prof"))]
fn take_phases(_frames: usize) -> String {
    "null".into()
}

#[cfg(feature = "nemesis-prof")]
fn reset_phases() {
    let _ = nemesis_core::prof::take();
    let _ = nemesis_core::prof::take_max();
}

#[cfg(not(feature = "nemesis-prof"))]
fn reset_phases() {}

/// One run: `bots` bots (alternating sides, team 1 first) and the human (pid 0, team 1, standing at its base).
/// One run's report line and its step figures (median, p99, mean; microseconds) for the gate.
struct RunReport {
    line: String,
    step: [f64; 3],
}

fn run(level: &Level, bots: u32, frames: u32) -> RunReport {
    const WARMUP: u32 = 150;
    let dt = 1.0 / 30.0;
    let mut a = OpforNemesisAdapter::new(
        0x0B07_9E4F,
        [-2048.0, -200.0, -2048.0],
        [2048.0, 800.0, 2048.0],
        ControlPath::DirectInput,
    );
    // a fresh bridge per run: no plans, claims or counters carried over
    // BOT_PERF_REBUILD_TILES: tiles rebuilt per tick after destruction (default 2, the game's: causeway_rebuild_tiles)
    let rebuild_tiles: u32 = std::env::var("BOT_PERF_REBUILD_TILES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2);
    let nav = NavHandle::load(&level.path, rebuild_tiles).expect("load");
    // BOT_PERF_WORKER=1: tiles built on a worker, as the game's loader does (round BOT-PERF-2; the digest then
    // depends on when the worker finishes); by default in-line on the server thread, so digests are deterministic
    // (review BP2 N4)
    let nav = if std::env::var("BOT_PERF_WORKER").ok().as_deref() == Some("1") {
        nav.use_rebuild_worker()
    } else {
        nav
    };
    // BOT_PERF_PLAN_BUDGET: the per-frame plan budget in search work ("none": unlimited, BOT-PERF-0b's behaviour)
    if let Ok(v) = std::env::var("BOT_PERF_PLAN_BUDGET") {
        let b = v.parse::<u64>().ok();
        nav.with(|n| n.set_plan_budget(b));
    }
    // BOT_PERF_PLAN_BUDGET_US: the per-frame plan time budget, microseconds ("none": unlimited)
    if let Ok(v) = std::env::var("BOT_PERF_PLAN_BUDGET_US") {
        let b = v.parse::<u64>().ok();
        nav.with(|n| n.set_plan_budget_us(b));
    }
    // Round BOT-PERF-1: BOT_PERF_LIVE=1 adds what live play has and the plain bench lacks: an object of the level
    // collapsing every second (destruction moves the bridge's version, as Rush does) and up to 8 team vehicles at
    // their ground spawners driving back and forth 15 m (their board points move between polygons).
    let live = std::env::var("BOT_PERF_LIVE").ok().as_deref() == Some("1");
    // BOT_PERF_COLLAPSE_EVERY: frames between collapses with BOT_PERF_LIVE (default 30; 0: none)
    let collapse_every: u32 = std::env::var("BOT_PERF_COLLAPSE_EVERY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let objects: Vec<u32> = {
        let mut o: Vec<u32> = nav.level.parts.keys().into_iter().map(|(o, _)| o).collect();
        o.dedup();
        o
    };
    let light = nav.level.classes.light.map(|c| c.0);
    let vehicles: Vec<(usize, u16, [f32; 3])> = if live {
        nav.level
            .sites
            .iter()
            .filter(|s| Some(s.class) == light && (1..=2).contains(&s.team))
            .take(8)
            .enumerate()
            .map(|(i, s)| (0x2000_0000 + i * 0x1000, u16::from(s.team), cw_to_fb(s.pos)))
            .collect()
    } else {
        Vec::new()
    };
    let ground = nav.world();
    a.install_causeway(nav);
    let grid = crate::causeway_nav::load_static(&level.path).and_then(crate::causeway_nav::concealment_grid);
    let concealment = matches!(grid, Ok(Some(_)));
    a.set_concealment(grid.ok().flatten());
    let mut b = FrameBatcher::new();
    b.set_objectives(level.flags.clone(), Vec::new());
    let human_pos = level.spawns[0][0];
    let mut pos: Vec<(u32, u16, [f32; 3])> = (1..=bots)
        .map(|pid| {
            let team = if pid % 2 == 1 { 1u16 } else { 2 };
            let seeds = &level.spawns[usize::from(team - 1)];
            let k = (pid as usize - 1) / 2;
            let s = seeds[k % seeds.len()];
            // a little apart when seeds repeat
            let off = (k / seeds.len()) as f32 * 1.5;
            (pid, team, [s[0] + off, s[1], s[2] + off])
        })
        .collect();
    // round BOT-PERF-1: on the ground, as the game spawns a soldier: a spawn seed above the walkable surface (MP_005
    // has seeds 10 m up) left bots standing in the air, every plan from there OffMesh
    for slot in &mut pos {
        use nemesis_nav::NavWorld;
        if let Some(q) = ground.nearest(crate::hpd_nav::fb_to_nemesis(slot.2), LocomotionDomain::Foot, 30.0) {
            slot.2 = crate::opfor_nemesis::nemesis_to_fb(q);
        }
    }
    let (mut frame_us, mut step_us, mut host_us) = (Vec::new(), Vec::new(), Vec::new());
    let (mut lines, mut line_bytes, mut firing_frames) = (0usize, 0usize, 0usize);
    let mut digest = 0xCBF2_9CE4_8422_2325u64;
    let jitter_m: f32 = std::env::var("BOT_PERF_JITTER_MM")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(0.0)
        / 1000.0;
    let nav = a.causeway().expect("causeway installed").clone();
    let mut planned_samples = (0u32, 0u32);
    for frame in 0..WARMUP + frames {
        if jitter_m > 0.0 {
            for &mut (pid, _, ref mut p) in &mut pos {
                // deterministic, in [-1, 1] per axis
                let h = (frame.wrapping_mul(0x9E37_79B9) ^ pid.wrapping_mul(0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35);
                let u = |k: u32| ((h >> k) & 0xFF) as f32 / 127.5 - 1.0;
                p[0] += jitter_m * u(0);
                p[2] += jitter_m * u(8);
            }
        }
        if frame == WARMUP {
            reset_phases();
            lines = 0;
            line_bytes = 0;
            firing_frames = 0;
        }
        let now = frame as f32 * dt;
        let f0 = Instant::now();
        let mut host = 0.0f64;
        for (i, &(ptr, team, p)) in vehicles.iter().enumerate() {
            // deterministic: a 20 s back-and-forth along x, phase by index
            let ph = frame as f32 * dt * std::f32::consts::TAU / 20.0 + i as f32;
            let mut m = [0.0f32; 16];
            m[0] = 1.0;
            m[5] = 1.0;
            m[10] = 1.0;
            m[15] = 1.0;
            m[12] = p[0] + 15.0 * ph.sin();
            m[13] = p[1];
            m[14] = p[2];
            b.tracker_mut().see(crate::causeway_events::VehicleSighting {
                ptr,
                name_sid: "Vehicles/Humvee/Humvee".to_string(),
                team,
                matrix: m,
                alive: true,
            });
        }
        if live && collapse_every > 0 && frame > 0 && frame % collapse_every == 0 && !objects.is_empty() {
            let object = objects[(frame / collapse_every) as usize % objects.len()];
            b.push_nav_events([nemesis_nav::NavEvent::ObjectCollapsed { object }]);
        }
        b.end_vehicle_tick(dt);
        let h0 = Instant::now();
        let _ = b.observe_and_maybe_step(
            &mut a,
            0,
            1,
            false,
            true,
            false,
            LocomotionDomain::Foot,
            nemesis_ai::AgentRole::Rifleman,
            Some(human_pos),
            dt,
            100,
            100,
        );
        host += h0.elapsed().as_secs_f64();
        let mut outs = Vec::with_capacity(pos.len());
        for &(pid, team, p) in &pos {
            let h0 = Instant::now();
            // the host's per-bot reads and lines (the `[dev] bot_combat_log` ones, as in every live train)
            if let Some(l) = a.target_line(pid, now) {
                lines += 1;
                line_bytes += l.len();
            }
            let _ = a.combat_state(pid);
            let out = b.observe_and_maybe_step(
                &mut a,
                pid,
                team,
                true,
                true,
                false,
                LocomotionDomain::Foot,
                nemesis_ai::AgentRole::Rifleman,
                Some(p),
                dt,
                100,
                100,
            );
            b.observe_health(pid, Some(100.0));
            for l in a.cover_lines(now) {
                lines += 1;
                line_bytes += l.len();
            }
            host += h0.elapsed().as_secs_f64();
            outs.push(out);
        }
        // The frame boundary: live, the first player of the next frame triggers it.
        let s0 = Instant::now();
        b.flush_frame(&mut a, 100, 100);
        let step = s0.elapsed().as_secs_f64();
        let total = f0.elapsed().as_secs_f64();
        let mut any_fire = false;
        for out in &outs {
            // every command, bit for bit (Debug prints floats exactly): equal digests, equal behaviour
            for b in format!("{out:?}").bytes() {
                digest = (digest ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3);
            }
        }
        for (slot, out) in pos.iter_mut().zip(outs) {
            if let Some(BotControlOutput::DirectInput(inp)) = out {
                any_fire |= inp.fire_primary;
                // Throttle along the aim, strafe along its right (as the live test moves them).
                let (sy, cy) = inp.aim_yaw_rad.sin_cos();
                let dx = -sy * inp.move_forward - cy * inp.move_strafe;
                let dz = cy * inp.move_forward - sy * inp.move_strafe;
                let mut p = slot.2;
                p[0] += dx * 3.5 * dt;
                p[2] += dz * 3.5 * dt;
                // on the ground as the game keeps a soldier: the foot mesh's height there; a step off it is refused
                use nemesis_nav::NavWorld;
                if let Some(q) = ground.nearest(crate::hpd_nav::fb_to_nemesis(p), LocomotionDomain::Foot, 2.0) {
                    let fb = crate::opfor_nemesis::nemesis_to_fb(q);
                    slot.2 = [p[0], fb[1], p[2]];
                }
            }
        }
        if frame >= WARMUP && frame.is_multiple_of(30) {
            // round BOT-PERF-1: the share of bots holding a plan (legs) once a second
            for &(pid, ..) in &pos {
                let st = a
                    .agent_index_of(pid)
                    .and_then(|i| a.manager().nav_status(nemesis_proto::AgentId::new(i, 0)));
                // bots with a goal (as the live line counts them): a bot at its goal holds no plan
                if let Some(s) = st.filter(|s| s.goal.is_some()) {
                    planned_samples.1 += 1;
                    planned_samples.0 += u32::from(!s.legs.is_empty());
                }
            }
        }
        if frame >= WARMUP {
            frame_us.push(total * 1e6);
            step_us.push(step * 1e6);
            host_us.push(host * 1e6);
            firing_frames += usize::from(any_fire);
        }
    }
    // The leg executors' plan counters over the whole run (warm-up included): plans and what asked for them.
    let mut legs = [0u32; 5];
    let mut fail_kinds = std::collections::BTreeMap::new();
    for &(pid, ..) in &pos {
        let st = a
            .agent_index_of(pid)
            .and_then(|i| a.manager().nav_status(nemesis_proto::AgentId::new(i, 0)))
            .map(|s| s.stats);
        let full = a
            .agent_index_of(pid)
            .and_then(|i| a.manager().nav_status(nemesis_proto::AgentId::new(i, 0)));
        if let Some(s) = full.as_ref().filter(|s| s.legs.is_empty())
            && std::env::var("BOT_PERF_DUMP").ok().as_deref() == Some("1")
        {
            // P1 evidence: a bot without a plan at the end, its position, goal and last failure (Frostbite frame)
            let p = pos.iter().find(|x| x.0 == pid).map(|x| x.2).unwrap_or_default();
            let g = s.goal.map(crate::opfor_nemesis::nemesis_to_fb);
            println!(
                "bot-perf-noplan {{\"pid\":{pid},\"pos\":[{:.1},{:.1},{:.1}],\"goal\":{},\"last_failure\":\"{:?}\",\"failures\":{},\"plans\":{}}}",
                p[0],
                p[1],
                p[2],
                g.map_or("null".into(), |g| format!("[{:.1},{:.1},{:.1}]", g[0], g[1], g[2])),
                s.stats.last_failure,
                s.stats.failures,
                s.stats.plans
            );
        }
        if let Some(st) = st {
            if let Some(e) = st.last_failure {
                *fail_kinds.entry(format!("{e:?}")).or_insert(0u32) += 1;
            }
            let v = [
                st.plans,
                st.replans_world,
                st.replans_check,
                st.replans_stuck,
                st.failures,
            ];
            for (acc, v) in legs.iter_mut().zip(v) {
                *acc += v;
            }
        }
    }
    let c = nav.with(|n| n.counters());
    let causes: Vec<String> = causeway_nemesis::MISS_CAUSES
        .iter()
        .zip(c.miss_causes)
        .map(|(n, v)| format!("\"{n}\":{v}"))
        .collect();
    let memo1 = format!(
        "{{\"hits\":{},\"misses\":{},\"hit_rate\":{:.3},\"causes\":{{{}}},\"kept\":{},\"deferred\":{},\"crossing_hits\":{},\"version\":{},\"live\":{live},\"vehicles\":{}}}",
        c.failures_reused,
        c.failures_fresh,
        c.failures_reused as f64 / (c.failures_reused + c.failures_fresh).max(1) as f64,
        causes.join(","),
        c.failures_kept,
        c.plans_deferred,
        c.crossing_hits,
        c.version,
        vehicles.len()
    );
    let planned_share = f64::from(planned_samples.0) / f64::from(planned_samples.1.max(1));
    // the live bar's figure (round BOT-PERF-1): the worst step of each 1 s window, their median and max
    let windows: Vec<f64> = step_us
        .chunks(30)
        .map(|w| w.iter().copied().fold(0.0, f64::max))
        .collect();
    let [wm, _, _, wmax] = stats(&windows);

    let n = frames.max(1) as f64;
    let per_bot = |v: f64| if bots == 0 { 0.0 } else { v / f64::from(bots) };
    let [fm, f95, ..] = stats(&frame_us);
    let [sm, _, s99, _] = stats(&step_us);
    let step_mean = step_us.iter().sum::<f64>() / step_us.len().max(1) as f64;
    let line = format!(
        "bot-perf-level {{\"cwnav\":\"{}\",\"bots\":{bots},\"frames\":{frames},\"concealment\":{concealment},\
         \"frame\":{},\"step\":{},\"host_other\":{},\"per_bot_median_us\":{:.2},\"per_bot_p95_us\":{:.2},\
         \"phase_mean_us\":{},\"log_lines_per_s\":{:.1},\"log_bytes_per_s\":{:.0},\"firing_frame_share\":{:.3},\
         \"digest\":\"{digest:016x}\",\"jitter_mm\":{:.1},\"memo\":{{\"hits\":{},\"executor_failures\":{}}},\"memo1\":{memo1},\"planned_share\":{planned_share:.3},\"window_worst_step\":{{\"median_us\":{wm:.0},\"max_us\":{wmax:.0}}},\"legs_total\":{{\"frames\":{},\"plans\":{},\"world\":{},\"check\":{},\"stuck\":{},\"failures\":{},\"last_failure_by_bot\":{:?}}}}}",
        level
            .path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default(),
        stats_json(&frame_us),
        stats_json(&step_us),
        stats_json(&host_us),
        per_bot(fm),
        per_bot(f95),
        take_phases(frames as usize),
        lines as f64 / (n * dt as f64),
        line_bytes as f64 / (n * dt as f64),
        firing_frames as f64 / n,
        jitter_m * 1000.0,
        nav.with(|n| n.failures_reused()),
        legs[4],
        WARMUP + frames,
        legs[0],
        legs[1],
        legs[2],
        legs[3],
        legs[4],
        fail_kinds,
    );
    RunReport {
        line,
        step: [sm, s99, step_mean],
    }
}

/// The bot budget (round BOT-PERF-0): bots at most 2 ms of a server frame at 31 bots on the reference laptop (Ryzen 7
/// 8845HS, i686 release) is the goal; the gate holds what round BOT-PERF-0 reached on MP_012GR (median 2.2 ms, mean
/// 5.7 ms, p99 130 ms; before it 1.9 ms, 68.7 ms and 1,790 ms) with room for a busy machine. Override with
/// `BOT_PERF_MEDIAN_US`, `BOT_PERF_MEAN_US`, `BOT_PERF_P99_US`.
const GATE_US: [(&str, f64); 3] = [
    ("BOT_PERF_MEDIAN_US", 4_000.0),
    ("BOT_PERF_P99_US", 250_000.0),
    ("BOT_PERF_MEAN_US", 15_000.0),
];

/// `BOT_PERF_GATE=1`: the 31-bot run must stay within [`GATE_US`].
fn gate(r: &RunReport) {
    if std::env::var("BOT_PERF_GATE").ok().as_deref() != Some("1") {
        return;
    }
    for ((name, default), got) in GATE_US.iter().zip(r.step) {
        let limit = std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(*default);
        assert!(got <= limit, "31 bots: {name} {got:.0} us over {limit:.0} us");
    }
}

#[test]
#[ignore = "benchmark: BFO_ROOT with a baked MP_012GR .cwnav (or BOT_PERF_CWNAV); --release, --nocapture"]
fn perf_bot_step_cost_on_a_real_level() {
    let level = load_level();
    let counts: Vec<u32> = std::env::var("BOT_PERF_BOTS")
        .ok()
        .map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![0, 8, 16, 31]);
    let frames: u32 = std::env::var("BOT_PERF_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1800);
    for bots in counts {
        let r = run(&level, bots.min(31), frames);
        println!("{}", r.line);
        if bots >= 31 {
            gate(&r);
        }
    }
}
