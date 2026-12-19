//! causeway as the MP bots' navigation (round CW13): the level's `.cwnav` world behind Nemesis's `NavWorld`.
//!
//! - **Where the data comes from**: `modules/<era>/ai/levels/<level>/<level>.cwnav`, built on the user's machine
//!   from their own game files by the suite (`bc2tools causeway bake`, run by Setup / `opfor-cli causeway-bake`);
//!   battlefield-opfor ships the recipe, never the file (docs/dev/explanation/bot-navigation.md). `[dev] cwnav`
//!   names another file. The `.cwscene` the bake leaves beside it gives the vehicle spawners' seats.
//! - **Frames**: causeway's BFBC2 bake turns Frostbite's Y-up frame Z-up as `(x, z, y)` (a mirror), the host's
//!   Nemesis frame is `(x, -z, y)` (`hpd_nav::fb_to_nemesis`). [`SharedNav`] sits between them and mirrors every
//!   point, vector and heading (`y -> -y`, `yaw -> -yaw`), so the rest of the host keeps its frame.
//! - **Ownership**: the `.cwnav` bytes live for the process (one buffer per level file, [`load_static`]; causeway
//!   docs/05 5.7: `'static` for CW13). The bridge sits in an `Arc<Mutex<..>>`: the manager owns a boxed
//!   [`SharedNav`] as its `NavWorld`, the host keeps a [`NavHandle`] to register vehicles and read counters.
//! - **Destruction**: the bridge rebuilds a budgeted slice of tiles per tick (`[dev] causeway_rebuild_tiles`, default
//!   2) in `observe`, which Nemesis calls once a tick.
//! - **Fallback**: `[dev] nav_backend = legacy` (or a level without a `.cwnav`) keeps the HPD / traversal-v3 /
//!   flat-grid path until CW15 removes it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use causeway_build::rebuild::Rebuilder;
use causeway_format::common::{AgentClass, Domain};
use causeway_format::scene::{SEAT_PARACHUTE, SceneView, SiteKind};
use causeway_nemesis::{BridgeCounters, BridgeOptions, CausewayNav, VehicleTemplate};
use causeway_runtime::air::{HeliSpec, PlaneSpec};
use causeway_runtime::multimodal::{MmOptions, SeatInfo, SeatRole, VehicleKind};
use causeway_runtime::vehicle::VehicleSpec;
use causeway_runtime::{AgentClassId, RebuildBudget, World};
use causeway_steer::{Buttons, Controller, SteerOutput};
use nemesis_nav::{
    CostOverlay, LegMode, NavCaps, NavChange, NavCover, NavCoverQuery, NavEvent, NavLane, NavLeg, NavPath, NavPerch,
    NavPlan, NavPlanRequest, NavStart, NavVehicleState, NavWorld, PerchQuery, PlanError, PlanId, ReplanReason,
};
use nemesis_proto::{EntityId, LocomotionDomain, Tick, Vec3};

// ---------------------------------------------------------------------------------------------------------------
// Frames
// ---------------------------------------------------------------------------------------------------------------

/// Host Nemesis frame <-> causeway frame (a mirror, its own inverse): `(x, y, z) -> (x, -y, z)`.
#[inline]
pub const fn mirror(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.y, p.z)
}

/// A Frostbite (Y-up) position in causeway's frame, as the bake wrote it: `(x, z, y)`.
#[inline]
pub const fn fb_to_cw(fb: [f32; 3]) -> [f32; 3] {
    [fb[0], fb[2], fb[1]]
}

/// A vehicle's heading in causeway's frame from its Frostbite world matrix (row-major, 16 floats): the angle of the
/// right axis, as the bake measures its spawner sites (`atan2(m[2], m[0])`).
#[inline]
pub fn fb_matrix_yaw_cw(m: &[f32; 16]) -> f32 {
    m[2].atan2(m[0])
}

// ---------------------------------------------------------------------------------------------------------------
// Configuration (`[dev]` in config/opfor.ini)
// ---------------------------------------------------------------------------------------------------------------

/// Which navigation the MP bots use.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub enum NavBackendChoice {
    /// causeway's `.cwnav` world (the default since CW13); falls back to [`Self::Legacy`] when the level has none.
    #[default]
    Causeway,
    /// The traversal-v3 side file, else the level's `pathdata.hpd` route graph, else the flat grid (removed in CW15).
    Legacy,
}

impl NavBackendChoice {
    /// `causeway` | `legacy` (also `hpd`).
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "causeway" | "cw" | "cwnav" => Some(Self::Causeway),
            "legacy" | "hpd" | "navkit" => Some(Self::Legacy),
            _ => None,
        }
    }
}

/// causeway settings (`[dev] nav_backend`, `cwnav`, `causeway_*`).
#[derive(Clone, Debug)]
pub struct CausewayConfig {
    /// `nav_backend`.
    pub backend: NavBackendChoice,
    /// `cwnav`: a `.cwnav` path (absolute or under the install root); else found by the level.
    pub cwnav: Option<String>,
    /// `causeway_rebuild_tiles`: tiles rebuilt per tick after destruction (at least 1).
    pub rebuild_tiles_per_tick: u32,
    /// `causeway_events`: register the channel-0x23 listener (destruction feed).
    pub events: bool,
    /// `causeway_vehicle_scan`: enumerate `ServerVehicleEntity`s each tick (empty vehicles; inferred iterator use).
    pub vehicle_scan: bool,
    /// `causeway_state_from_component`: read a part's state byte from its component (inferred list layout) instead
    /// of deriving it from the message's destroyed flag.
    pub state_from_component: bool,
    /// `causeway_event_log`: log every channel-0x23 message and vehicle / seat change (the live run's checks).
    pub event_log: bool,
    /// `causeway_pose_log`: every N frames, log every player's pose (both backends; the live run's lane / perch
    /// checks); 0 = off.
    pub pose_log_every: u32,
    /// `bot_input_probe`: every N input pushes per virtual bot, log what reached its soldier (BOT-MOVE1); 0 = off.
    pub bot_input_probe_every: u32,
    /// `bot_scoring_join`: join each virtual bot to the server's scoring as a client join does (BOT-MOVE1; default on;
    /// off reproduces MP_012GR's null-record crash for the A/B check).
    pub bot_scoring_join: bool,
    /// `bot_concealment`: grass and foliage hide soldiers from bots (BOT-17; default on). Off: no ground cover (the
    /// detection meter still runs).
    pub concealment: bool,
    /// `concealment_cwnav`: the `.cwnav` whose `CONC` layer gives the ground cover (absolute or under the install
    /// root); default: the level's own `.cwnav`.
    pub concealment_cwnav: Option<String>,
    /// `bot_grass`: the grass setting bots assume (`low`, `medium`, `high`, `enhanced`, or a view-distance scale);
    /// default: the human's `settings.ini` `[Graphics] Undergrowth` (BOT-17).
    pub grass: Option<GrassSetting>,
    /// `bot_combat_log`: every N seconds one fight-state line per bot, plus every death's cause and a line per minute
    /// (round BOT-38); 0 = off.
    pub combat_log_every_s: u32,
    /// `bot_area_guard`: bots listed outside their combat area walk back, and their objective there becomes the
    /// team's front (round BOT-38; default on).
    pub area_guard: bool,
    /// `round_tickets` (a test aid, round ROUND-END-STATS): each Conquest ticket counter above N is set to N once
    /// per level generation, through DICE's own setter 0x681A70, so a round ends naturally within a short live run;
    /// 0 = off (default).
    pub round_tickets: u32,
    /// `host_contract`: every N seconds one `host_contract` line (the reads, round trips and feed of the per-era
    /// host contract check; round SIM-6); 0 = off.
    pub host_contract_every_s: u32,
}

impl Default for CausewayConfig {
    fn default() -> Self {
        Self {
            backend: NavBackendChoice::Causeway,
            cwnav: None,
            rebuild_tiles_per_tick: 2,
            events: true,
            vehicle_scan: true,
            state_from_component: false,
            event_log: false,
            pose_log_every: 0,
            bot_input_probe_every: 0,
            bot_scoring_join: true,
            concealment: true,
            concealment_cwnav: None,
            grass: None,
            combat_log_every_s: 0,
            area_guard: true,
            round_tickets: 0,
            host_contract_every_s: 0,
        }
    }
}

impl CausewayConfig {
    /// Applies one `[dev]` key; `false` when the key is not one of causeway's.
    pub fn apply_key(&mut self, key: &str, val: &str) -> bool {
        let truthy = matches!(val.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on");
        match key {
            "nav_backend" => {
                if let Some(b) = NavBackendChoice::parse(val) {
                    self.backend = b;
                }
            }
            "cwnav" => self.cwnav = Some(val.trim().to_string()).filter(|v| !v.is_empty()),
            "causeway_rebuild_tiles" => {
                if let Ok(n) = val.trim().parse::<u32>() {
                    self.rebuild_tiles_per_tick = n.clamp(1, 64);
                }
            }
            "causeway_events" => self.events = truthy,
            "causeway_vehicle_scan" => self.vehicle_scan = truthy,
            "causeway_state_from_component" => self.state_from_component = truthy,
            "causeway_event_log" => self.event_log = truthy,
            "causeway_pose_log" => self.pose_log_every = val.trim().parse::<u32>().unwrap_or(0),
            "bot_input_probe" => self.bot_input_probe_every = val.trim().parse::<u32>().unwrap_or(0),
            "bot_scoring_join" => self.bot_scoring_join = truthy,
            "bot_concealment" => self.concealment = truthy,
            "concealment_cwnav" => self.concealment_cwnav = Some(val.trim().to_string()).filter(|v| !v.is_empty()),
            "bot_grass" => self.grass = GrassSetting::parse(val),
            "bot_combat_log" => self.combat_log_every_s = val.trim().parse::<u32>().unwrap_or(0),
            "bot_area_guard" => self.area_guard = truthy,
            "round_tickets" => self.round_tickets = val.trim().parse::<u32>().unwrap_or(0),
            "host_contract" => self.host_contract_every_s = val.trim().parse::<u32>().unwrap_or(0),
            _ => return false,
        }
        true
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Concealment (round BOT-17): the level's ground cover and the human's grass setting
// ---------------------------------------------------------------------------------------------------------------

/// The human's grass (undergrowth) setting, which decides how far grass is drawn and so how far it hides anyone.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum GrassSetting {
    /// DICE `Undergrowth=low`: view distance and density scale 0.5.
    Low,
    /// `medium` / `high`: both 1.0 (DICE's two settings are the same for grass).
    MediumHigh,
    /// GFX-04's Enhanced graphics: DICE's maximum view-distance scale (`ViewDistanceScaleMax` 2.0) until GFX-04
    /// settles its own value, which it sets through [`GrassSetting::Scale`] (`[dev] bot_grass = <scale>`).
    Enhanced,
    /// An explicit view-distance scale (density 1.0).
    Scale(f32),
}

/// DICE's `ViewDistanceScaleMax` (BFBC2 PC, the VisualTerrain constructor 0x138DDF0).
pub const GRASS_ENHANCED_SCALE: f32 = 2.0;

impl GrassSetting {
    /// `low`, `medium`, `high`, `enhanced`, `0`-`2` (DICE's quality numbers) or a scale such as `1.5`.
    pub fn parse(v: &str) -> Option<Self> {
        let t = v.trim().to_ascii_lowercase();
        Some(match t.as_str() {
            "low" | "0" => Self::Low,
            "medium" | "high" | "1" | "2" => Self::MediumHigh,
            "enhanced" | "ultra" => Self::Enhanced,
            _ => {
                let s = t.parse::<f32>().ok().filter(|s| s.is_finite() && *s >= 0.0)?;
                Self::Scale(s.min(8.0))
            }
        })
    }

    /// Nemesis's grass view.
    pub fn view(self) -> nemesis_ai::GrassView {
        match self {
            Self::Low => nemesis_ai::GrassView::dice_quality(0),
            Self::MediumHigh => nemesis_ai::GrassView::dice_quality(2),
            Self::Enhanced => nemesis_ai::GrassView {
                view_distance_scale: GRASS_ENHANCED_SCALE,
                ..nemesis_ai::GrassView::default()
            },
            Self::Scale(s) => nemesis_ai::GrassView {
                view_distance_scale: s,
                ..nemesis_ai::GrassView::default()
            },
        }
    }
}

/// The `Undergrowth` item of a BFBC2 `settings.ini` (`[Graphics] Undergrowth=low|medium|high`); `None` when absent.
pub fn undergrowth_setting(settings_ini: &str) -> Option<GrassSetting> {
    let mut graphics = false;
    for raw in settings_ini.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            graphics = line.eq_ignore_ascii_case("[graphics]");
            continue;
        }
        if !graphics {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case("undergrowth")
        {
            return GrassSetting::parse(v).filter(|s| !matches!(s, GrassSetting::Scale(_)));
        }
    }
    None
}

/// The grass setting bots assume: `[dev] bot_grass`, else the human's `settings.ini`, else Medium / High (the
/// game's default). Returns the setting and where it came from.
pub fn grass_setting(cfg: &CausewayConfig, settings_ini: Option<&str>) -> (GrassSetting, &'static str) {
    if let Some(g) = cfg.grass {
        return (g, "[dev] bot_grass");
    }
    match settings_ini.and_then(undergrowth_setting) {
        Some(g) => (g, "settings.ini Undergrowth"),
        None => (GrassSetting::MediumHigh, "default (medium / high)"),
    }
}

/// Why a `.cwnav` is a stale bake, if it is (round CONC-ALL): it has no concealment layer (`CONC`). Every bake since
/// causeway's `.cwnav` 1.6 writes one (empty, with its reason in `META` `conc_none`, when the level has no ground
/// cover), so a file without it was baked before and its missing ground cover cannot be told from a level without
/// any. The host refuses it (the level's bots fall back as for a level without a bake) and Setup's
/// `causeway-navmeshes` step bakes it again (install or repair).
pub fn stale_bake(nav: &[u8]) -> Option<String> {
    match causeway_format::nav::NavView::open(nav) {
        Ok(v) if v.conc.is_none() => Some(format!(
            "stale bake (.cwnav {}.{} without the concealment layer CONC); run Setup's install or repair to bake it again",
            v.container.header.major, v.container.header.minor
        )),
        _ => None,
    }
}

/// The ground cover of a `.cwnav` (its `CONC` layer) in the host's Nemesis frame; `None` when it has none.
pub fn concealment_grid(nav: &[u8]) -> Result<Option<nemesis_ai::ConcealmentGrid>, String> {
    causeway_nemesis::concealment::concealment_grid(nav, causeway_nemesis::concealment::ConcFrame::MirrorY)
        .map_err(|e| format!("CONC: {e:?}"))
}

// ---------------------------------------------------------------------------------------------------------------
// Finding and loading a level's `.cwnav`
// ---------------------------------------------------------------------------------------------------------------

/// The level's slug (`Levels/MP_005` -> `mp_005`).
pub fn level_slug(level: &str) -> Option<String> {
    level
        .rsplit(['/', '\\'])
        .next()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
}

/// Where a level's `.cwnav` lives in the install: `modules/<era>/ai/levels/<slug>/<slug>.cwnav`.
pub fn cwnav_path(root: &Path, era_module: &str, slug: &str) -> PathBuf {
    root.join("modules")
        .join(era_module)
        .join("ai")
        .join("levels")
        .join(slug)
        .join(format!("{slug}.cwnav"))
}

/// The level's `.cwnav`: `configured` (absolute, or under `root`) if set, else the first module (by name) holding
/// `ai/levels/<slug>/<slug>.cwnav`.
pub fn resolve_level_cwnav(root: &Path, configured: Option<&str>, level: Option<&str>) -> Option<PathBuf> {
    if let Some(c) = configured.map(str::trim).filter(|c| !c.is_empty()) {
        let p = Path::new(c);
        let full = if p.is_absolute() { p.to_path_buf() } else { root.join(p) };
        return full.is_file().then_some(full);
    }
    let slug = level_slug(level?)?;
    let mut mods: Vec<PathBuf> = std::fs::read_dir(root.join("modules"))
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    mods.sort();
    mods.into_iter()
        .filter_map(|m| {
            m.file_name()
                .and_then(|n| n.to_str())
                .map(|n| cwnav_path(root, n, &slug))
        })
        .find(|p| p.is_file())
}

/// The `.cwscene` the bake writes beside a `.cwnav`.
pub fn scene_beside(cwnav: &Path) -> PathBuf {
    cwnav.with_extension("cwscene")
}

static LOADED: Mutex<BTreeMap<PathBuf, &'static [u8]>> = Mutex::new(BTreeMap::new());

/// A `.cwnav`'s bytes for the rest of the process: read once per distinct file (a level loaded again reuses its
/// buffer, so repeated rounds on one map do not grow memory).
pub fn load_static(path: &Path) -> Result<&'static [u8], String> {
    let key = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut g = LOADED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(b) = g.get(&key) {
        return Ok(b);
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    g.insert(key, leaked);
    Ok(leaked)
}

// ---------------------------------------------------------------------------------------------------------------
// Agent classes, part states, vehicles
// ---------------------------------------------------------------------------------------------------------------

/// The level's agent classes by role (the suite's BFBC2 bake names them; the domain is the fallback).
#[derive(Clone, Debug, Default)]
pub struct LevelClasses {
    pub foot: Option<AgentClassId>,
    pub light: Option<AgentClassId>,
    pub heavy: Option<AgentClassId>,
    pub boat: Option<AgentClassId>,
    pub heli: Option<AgentClassId>,
    pub plane: Option<AgentClassId>,
    /// Every class record (the rebuilder's input).
    pub all: Vec<AgentClass>,
}

impl LevelClasses {
    /// From the world's `CLAS` chunk.
    pub fn of(world: &World<'_>) -> Self {
        let recs = world.classes();
        let all: Vec<AgentClass> = (0..recs.len()).filter_map(|i| recs.get(i)).collect();
        let mut out = Self { all, ..Self::default() };
        for c in &out.all {
            let id = Some(AgentClassId(c.id));
            match c.name_str().as_str() {
                "infantry" => out.foot = id,
                "light_vehicle" => out.light = id,
                "heavy_vehicle" => out.heavy = id,
                "boat" => out.boat = id,
                "helicopter" => out.heli = id,
                "aeroplane" => out.plane = id,
                _ => {}
            }
        }
        for c in &out.all {
            let id = Some(AgentClassId(c.id));
            match Domain::from_u8(c.domain) {
                Some(Domain::Foot) if out.foot.is_none() => out.foot = id,
                Some(Domain::GroundVehicle) if out.light.is_none() => out.light = id,
                Some(Domain::Boat) if out.boat.is_none() => out.boat = id,
                Some(Domain::RotaryWing) if out.heli.is_none() => out.heli = id,
                Some(Domain::FixedWing) if out.plane.is_none() => out.plane = id,
                _ => {}
            }
        }
        out
    }

    fn record(&self, id: AgentClassId) -> Option<&AgentClass> {
        self.all.iter().find(|c| c.id == id.0)
    }
}

/// Each destructible part's state count, keyed as the game keys it: (object reference, part number). The game
/// stores a part's states lowest health first (DSTR-STATE-2); causeway numbers them healthiest first (0 = intact).
#[derive(Clone, Debug, Default)]
pub struct PartTable {
    states: BTreeMap<(u32, u16), u16>,
    objects: usize,
}

impl PartTable {
    /// From a `.cwnav`'s `PART` chunk.
    pub fn from_nav(bytes: &[u8]) -> Result<Self, String> {
        let v = causeway_format::nav::NavView::open(bytes).map_err(|e| format!("{e:?}"))?;
        let g = &v.parts;
        let mut states = BTreeMap::new();
        for oi in 0..g.objects.len() {
            let Some(o) = g.objects.get(oi) else { continue };
            for pi in o.part_first..o.part_first.saturating_add(o.part_count) {
                if let Some(p) = g.parts.get(pi as usize) {
                    states.insert((o.object_ref, p.part_number), p.state_count);
                }
            }
        }
        Ok(Self {
            states,
            objects: g.objects.len(),
        })
    }

    /// Objects in the graph.
    pub fn objects(&self) -> usize {
        self.objects
    }

    /// Parts in the graph.
    pub fn parts(&self) -> usize {
        self.states.len()
    }

    /// Whether the graph knows the object (the live check of entity +8 against the placed `Enumeration`).
    pub fn knows_object(&self, object: u32) -> bool {
        self.states.range((object, 0)..=(object, u16::MAX)).next().is_some()
    }

    /// Every (object, part) key, in order (tests).
    #[cfg(test)]
    pub fn keys(&self) -> Vec<(u32, u16)> {
        self.states.keys().copied().collect()
    }

    /// A part's state count.
    pub fn state_count(&self, object: u32, part: u16) -> Option<u16> {
        self.states.get(&(object, part)).copied()
    }

    /// causeway's state for a part from what the game reported: the game's state index when read (lowest health
    /// first), else the destroyed flag (destroyed: the last state; alive: intact for one- and two-state parts,
    /// unknown for more). `None`: unknown part, or a damaged multi-state part without its index.
    pub fn cw_state(&self, object: u32, part: u16, game_index: Option<i8>, destroyed: bool) -> Option<u8> {
        let n = self.state_count(object, part)?.max(1);
        if let Some(g) = game_index.filter(|&g| g >= 0 && (g as u16) < n) {
            return Some((n - 1 - g as u16).min(255) as u8);
        }
        if destroyed {
            Some((n - 1).min(255) as u8)
        } else if n <= 2 {
            Some(0)
        } else {
            None
        }
    }
}

/// BFBC2's vehicles as causeway plans them (CW-RE2's classes).
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum Bc2Vehicle {
    /// HMMWV, Vodnik, Cobra, CAV, trucks, cars (`light_vehicle`, `VehicleSpec::JEEP`).
    Jeep,
    /// Quad bike (`light_vehicle`, `VehicleSpec::QUAD`).
    Quad,
    /// M1A2, T-90 (`heavy_vehicle`, `VehicleSpec::TANK`).
    Tank,
    /// M3A3, BMD-3, AA BMD-3 (`heavy_vehicle`, `VehicleSpec::APC`).
    Apc,
    /// Patrol boat (`boat`, `VehicleSpec::RHIB`).
    PatrolBoat,
    /// Personal watercraft (`boat`, `VehicleSpec::RHIB` [E]: DICE caps its jet at 80 km/h).
    Jetski,
    /// UH-60, AH-64, Mi-24, Mi-28 (`helicopter`, `HeliSpec`).
    Helicopter,
    /// The converted Pacific levels' aeroplanes (`aeroplane`, `PlaneSpec`).
    Aeroplane,
}

impl Bc2Vehicle {
    /// From the controlled entity's `NameSid` (`EntityData + 0x210`); `None` for soldiers, emplacements and the UAV.
    pub fn from_name_sid(name_sid: &str) -> Option<Self> {
        let s = name_sid.to_ascii_lowercase();
        let any = |ks: &[&str]| ks.iter().any(|k| s.contains(k));
        if any(&["uav", "stationary", "kord", "30cal", "tow", "mortar"]) {
            None
        } else if any(&["corsair", "zero", "f4u", "a6m", "b25", "plane", "fighter", "bomber"]) {
            Some(Self::Aeroplane)
        } else if any(&[
            "uh60",
            "uh-60",
            "uh1",
            "uh-1",
            "black hawk",
            "ah-64",
            "mi-24",
            "mi-28",
            "ah60",
            "ah64",
            "mi24",
            "mi28",
            "havoc",
            "apache",
            "blackhawk",
            "huey",
            "cobra_heli",
            "hind",
            "heli",
            "chopper",
        ]) {
            Some(Self::Helicopter)
        } else if any(&["pwc", "jetski"]) {
            Some(Self::Jetski)
        } else if any(&[
            "pbl",
            "pbr",
            "rhib",
            "lcvp",
            "landing craft",
            "landingcraft",
            "boat",
            "patrol",
        ]) {
            Some(Self::PatrolBoat)
        } else if any(&[
            "m1a2", "abrams", "t90", "t-90", "sherman", "chiha", "chi-ha", "type97", "tank",
        ]) {
            Some(Self::Tank)
        } else if any(&["m3a3", "bradley", "bmd", "apc", "ifv"]) {
            Some(Self::Apc)
        } else if any(&["quad"]) {
            Some(Self::Quad)
        } else if any(&[
            "humvee", "hmmwv", "vodnik", "cobra", "cav", "jeep", "truck", "car", "buggy", "kurogane",
        ]) {
            Some(Self::Jeep)
        } else {
            None
        }
    }

    /// Nemesis's locomotion domain.
    pub fn domain(self) -> LocomotionDomain {
        match self {
            Self::Jeep | Self::Quad => LocomotionDomain::Wheeled,
            Self::Tank | Self::Apc => LocomotionDomain::Tracked,
            Self::PatrolBoat | Self::Jetski => LocomotionDomain::Naval,
            Self::Helicopter => LocomotionDomain::RotaryAir,
            Self::Aeroplane => LocomotionDomain::FixedWingAir,
        }
    }

    /// The level class it moves on.
    pub fn class(self, c: &LevelClasses) -> Option<AgentClassId> {
        match self {
            Self::Jeep | Self::Quad => c.light,
            Self::Tank | Self::Apc => c.heavy.or(c.light),
            Self::PatrolBoat | Self::Jetski => c.boat,
            Self::Helicopter => c.heli,
            Self::Aeroplane => c.plane,
        }
    }

    /// causeway's kind and dynamics (CW-RE2's presets; [E] values are identified in the live run).
    pub fn kind(self, c: &LevelClasses) -> Option<VehicleKind> {
        Some(match self {
            Self::Jeep => VehicleKind::Ground(VehicleSpec::JEEP),
            Self::Quad => VehicleKind::Ground(VehicleSpec::QUAD),
            Self::Tank => VehicleKind::Ground(VehicleSpec::TANK),
            Self::Apc => VehicleKind::Ground(VehicleSpec::APC),
            Self::PatrolBoat | Self::Jetski => VehicleKind::Boat(VehicleSpec::RHIB),
            Self::Helicopter => VehicleKind::Heli(HeliSpec::default()),
            Self::Aeroplane => VehicleKind::Plane(PlaneSpec::for_class(c.record(c.plane?)?)),
        })
    }

    /// Whether an occupant may parachute out.
    pub fn air(self) -> bool {
        matches!(self, Self::Helicopter | Self::Aeroplane)
    }
}

/// What each vehicle class is worth over walking, per mille of its time (round BOT-45; causeway
/// `MmOptions::class_time_permille`): armour and a main gun (tanks, APCs) 600, a transport (jeeps, quads) or a boat
/// 800, a helicopter 900. With time alone the planner walked whenever walking was a few seconds faster, so bots
/// rarely boarded (BOT-16: 2-9 boardings in 10-30 min on MP_005); a vehicle's value is the time it saves plus the
/// fight it brings. The value grows with the distance driven, so a far objective favours a vehicle more.
pub fn vehicle_values(c: &LevelClasses) -> Vec<(AgentClassId, u32)> {
    [(c.heavy, 600), (c.light, 800), (c.boat, 800), (c.heli, 900)]
        .into_iter()
        .filter_map(|(id, w)| id.map(|id| (id, w)))
        .collect()
}

impl Bc2Vehicle {
    /// Its class's value over walking, per mille ([`vehicle_values`]); 1000 for an aeroplane (no class value).
    #[must_use]
    pub const fn base_value(self) -> u32 {
        match self {
            Self::Tank | Self::Apc => 600,
            Self::Jeep | Self::Quad | Self::PatrolBoat | Self::Jetski => 800,
            Self::Helicopter => 900,
            Self::Aeroplane => 1000,
        }
    }
}

/// One vehicle as the team-need rule sees it (round BOT-45b).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct VehicleNeed {
    pub entity: EntityId,
    /// Its team (0: nobody's).
    pub team: u16,
    pub kind: Bc2Vehicle,
    /// Someone sits in the driver's seat.
    pub driver: bool,
    /// Seats with a gun of their own (other than the driver's) that nobody sits in.
    pub free_gun_seats: u32,
    /// The vehicle has a gun (the driver's or a gunner's).
    pub armed: bool,
}

/// What the team gains from a driverless armed vehicle when all of its team's armed vehicles stand empty, per mille
/// off the class value [E].
pub const NEED_IDLE_ARMOUR_PM: u32 = 250;
/// What the team gains from a crewed vehicle's empty gun seat, per mille off the class value [E].
pub const NEED_EMPTY_GUN_PM: u32 = 150;

/// Each vehicle's value over walking, by team need (round BOT-45b; causeway `MmOptions::vehicle_time_permille`):
/// the class value ([`Bc2Vehicle::base_value`]), less
/// - for an armed vehicle nobody drives: [`NEED_IDLE_ARMOUR_PM`] times the share of its team's armed vehicles that
///   nobody drives (a team whose armour all stands empty needs a crew most);
/// - for a vehicle with a driver and a free gun seat: [`NEED_EMPTY_GUN_PM`] (a rider fills the gun before a
///   passenger's seat; causeway's ride order).
///
/// An unarmed vehicle and a full one keep the class value. Clamped to causeway's 100..=1000. Uses only what the team
/// can see of its own vehicles; never an enemy's.
#[must_use]
pub fn team_need_values(vehicles: &[VehicleNeed]) -> Vec<(EntityId, u32)> {
    let mut armed: BTreeMap<u16, (u32, u32)> = BTreeMap::new();
    for v in vehicles.iter().filter(|v| v.armed) {
        let e = armed.entry(v.team).or_default();
        e.0 += 1;
        if !v.driver {
            e.1 += 1;
        }
    }
    vehicles
        .iter()
        .map(|v| {
            let base = v.kind.base_value();
            let off = if v.armed && !v.driver {
                let (total, idle) = armed.get(&v.team).copied().unwrap_or((1, 1));
                NEED_IDLE_ARMOUR_PM * idle / total.max(1)
            } else if v.driver && v.free_gun_seats > 0 {
                NEED_EMPTY_GUN_PM
            } else {
                0
            };
            (v.entity, base.saturating_sub(off).clamp(100, 1000))
        })
        .collect()
}

/// A vehicle spawner of the level's scene (the `.cwscene` beside the `.cwnav`): seats in the spawner's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnerSite {
    /// Agent class of the vehicle.
    pub class: u16,
    pub team: u8,
    /// causeway frame.
    pub pos: [f32; 3],
    /// causeway frame (right axis).
    pub yaw: f32,
    pub seats: Vec<SeatInfo>,
}

/// The vehicle spawners of a `.cwscene`.
pub fn read_spawner_sites(scene_bytes: &[u8]) -> Result<Vec<SpawnerSite>, String> {
    let s = SceneView::open(scene_bytes).map_err(|e| format!("{e:?}"))?;
    let mut out = Vec::new();
    for i in 0..s.sites.len() {
        let Some(site) = s.sites.get(i) else { continue };
        if SiteKind::from_u8(site.kind) != Some(SiteKind::VehicleSpawner) {
            continue;
        }
        let mut seats = Vec::new();
        for k in 0..site.seat_count {
            let Some(st) = s.seats.get((site.seat_first + k) as usize) else {
                continue;
            };
            seats.push(SeatInfo {
                index: st.seat,
                role: if st.seat == 0 {
                    SeatRole::Driver
                } else {
                    SeatRole::Passenger
                },
                entry: st.entry.map(f64::from),
                exit: st.exit.map(f64::from),
                radius: f64::from(st.radius).max(1.0),
                occupant: None,
                parachute: st.flags & SEAT_PARACHUTE != 0,
            });
        }
        out.push(SpawnerSite {
            class: site.class,
            team: site.team,
            pos: site.pos,
            yaw: site.yaw,
            seats,
        });
    }
    Ok(out)
}

/// Seats for a vehicle no spawner describes: a driver's seat 2 m to the left, radius 3 m [E].
pub fn default_seats(v: Bc2Vehicle) -> Vec<SeatInfo> {
    vec![SeatInfo {
        index: 0,
        role: SeatRole::Driver,
        entry: [0.0, 2.0, 0.0],
        exit: [0.0, 2.0, 0.0],
        radius: 3.0,
        occupant: None,
        parachute: v.air(),
    }]
}

/// A vehicle's causeway template: the class and kind of `v`, the seats of the nearest spawner of its class within
/// 40 m of where it was first seen (causeway frame), else [`default_seats`].
pub fn vehicle_template(
    v: Bc2Vehicle,
    classes: &LevelClasses,
    team: u8,
    first_seen_cw: [f32; 3],
    sites: &[SpawnerSite],
) -> Option<VehicleTemplate> {
    let class = v.class(classes)?;
    let kind = v.kind(classes)?;
    let d2 = |p: [f32; 3]| (p[0] - first_seen_cw[0]).powi(2) + (p[1] - first_seen_cw[1]).powi(2);
    let seats = sites
        .iter()
        .filter(|s| s.class == class.0 && !s.seats.is_empty() && d2(s.pos) <= 40.0 * 40.0)
        .min_by(|a, b| d2(a.pos).total_cmp(&d2(b.pos)))
        .map_or_else(|| default_seats(v), |s| s.seats.clone());
    Some(VehicleTemplate {
        class,
        kind,
        team,
        seats,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// The bridge, shared between the manager and the host
// ---------------------------------------------------------------------------------------------------------------

/// What the host loaded for a level.
#[derive(Clone, Debug)]
pub struct LoadedLevel {
    pub cwnav: PathBuf,
    pub bytes: usize,
    pub classes: LevelClasses,
    pub parts: PartTable,
    pub sites: Vec<SpawnerSite>,
}

/// The host's handle on the bridge (the manager holds a [`SharedNav`] over the same bridge).
#[derive(Clone)]
pub struct NavHandle {
    inner: Arc<Mutex<CausewayNav>>,
    pub level: Arc<LoadedLevel>,
    /// The level's tile builder, built once and shared by the in-line path and the worker (review BP2 N3).
    rebuilder: Arc<Rebuilder>,
}

/// The shared [`Rebuilder`] run in-line.
struct InLine(Arc<Rebuilder>);

impl causeway_runtime::TileBuilder for InLine {
    fn build(&self, job: &causeway_runtime::RebuildJob) -> Option<causeway_format::nav::NavTile> {
        causeway_runtime::TileBuilder::build(&*self.0, job)
    }
}

impl std::fmt::Debug for NavHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NavHandle")
            .field("cwnav", &self.level.cwnav)
            .finish_non_exhaustive()
    }
}

// SAFETY: the bridge holds plain data (the world's slices into a process-lifetime buffer, vectors, and the tile
// rebuilder, itself plain data) and is only reached through the mutex. It is not `Send` only because
// `CausewayNav` stores its rebuilder as a `Box<dyn TileBuilder>` without a `Send` bound (nemesis's manager likewise
// holds a `Box<dyn NavWorld>`); nothing in it is tied to a thread. Proposed upstream: `+ Send` on both boxes.
unsafe impl Send for NavHandle {}
unsafe impl Sync for NavHandle {}

fn lock(m: &Mutex<CausewayNav>) -> MutexGuard<'_, CausewayNav> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The per-frame plan budget (causeway `BridgeOptions::plan_budget_us`; round BOT-PERF-1): none. Measured on MP_012GR
/// and MP_005 with 31 bots, a 4 ms budget kept every frame under 21 ms without destruction but left only 8-64% of
/// the bots with a goal holding a plan: a plan's set-up (10-50 ms, not sliceable) is most of its cost. Unbudgeted,
/// 99-100% hold one. Set it once set-ups are cheap (BOT-PERF-1 results.json, follow-ups).
pub const PLAN_BUDGET_US: Option<u64> = None;

impl NavHandle {
    /// Loads `cwnav` (and the `.cwscene` beside it when present) and builds the bridge: foot / ground / boat classes
    /// from the level, 30 Hz, a tile rebuilder with `rebuild_tiles` tiles per tick.
    ///
    /// A stale bake (no `CONC`, [`stale_bake`]; round CONC-ALL) is refused: the level runs as without a bake until
    /// Setup bakes it again.
    pub fn load(cwnav: &Path, rebuild_tiles: u32) -> Result<Self, String> {
        let bytes = load_static(cwnav)?;
        if let Some(why) = stale_bake(bytes) {
            return Err(format!("{}: {why}", cwnav.display()));
        }
        Self::from_bytes(
            cwnav,
            bytes,
            std::fs::read(scene_beside(cwnav)).ok().as_deref(),
            rebuild_tiles,
        )
    }

    /// The bridge over loaded bytes (tests; `scene`: the `.cwscene`, if any).
    pub fn from_bytes(
        cwnav: &Path,
        bytes: &'static [u8],
        scene: Option<&[u8]>,
        rebuild_tiles: u32,
    ) -> Result<Self, String> {
        let world = World::load(bytes).map_err(|e| format!("{}: {e:?}", cwnav.display()))?;
        let classes = LevelClasses::of(&world);
        drop(world);
        let parts = PartTable::from_nav(bytes)?;
        let sites = scene.map(read_spawner_sites).transpose()?.unwrap_or_default();
        let foot = classes
            .foot
            .ok_or_else(|| format!("{}: no foot class", cwnav.display()))?;
        let opts = BridgeOptions {
            foot,
            ground: classes.light,
            boat: classes.boat,
            tick_hz: 30,
            rebuild_budget: Some(RebuildBudget::tiles(rebuild_tiles.max(1))),
            plan_budget: None,
            plan_budget_us: PLAN_BUDGET_US,
            mm: MmOptions {
                class_time_permille: vehicle_values(&classes),
                ..MmOptions::default()
            },
            ..BridgeOptions::default()
        };
        let rebuilder = Arc::new(Rebuilder::new(&classes.all));
        let nav = CausewayNav::new(bytes, opts)
            .map_err(|e| format!("{}: {e:?}", cwnav.display()))?
            .with_rebuilder(Box::new(InLine(Arc::clone(&rebuilder))));
        Ok(Self {
            // Send is asserted by `NavHandle` (server thread only); upstream `+ Send` would remove it.
            #[allow(clippy::arc_with_non_send_sync)]
            inner: Arc::new(Mutex::new(nav)),
            level: Arc::new(LoadedLevel {
                cwnav: cwnav.to_path_buf(),
                bytes: bytes.len(),
                classes,
                parts,
                sites,
            }),
            rebuilder,
        })
    }

    /// Builds destroyed tiles on a worker thread from now on (round BOT-PERF-2; causeway
    /// `CausewayNav::with_rebuild_worker`): the server thread keeps only the swap and the tactical refresh of each
    /// tile (one MP_012GR / MP_005 tile took 20-50 ms to build on it). The game's loader turns it on; tests that
    /// rebuild with `rebuild_step` and read the world at once keep the in-line builder.
    pub fn use_rebuild_worker(self) -> Self {
        lock(&self.inner).set_rebuild_worker(Arc::clone(&self.rebuilder) as _);
        self
    }

    /// The `NavWorld` to give the manager.
    pub fn world(&self) -> SharedNav {
        SharedNav {
            inner: Arc::clone(&self.inner),
        }
    }

    /// This bridge's identity (equal for clones of one handle).
    pub fn id(&self) -> usize {
        Arc::as_ptr(&self.inner) as usize
    }

    /// The level's objectives (Frostbite positions, each with its use reach in metres) for the bridge's islet goals
    /// (round BOT-PERF-2).
    pub fn set_objectives(&self, fb: &[([f32; 3], f32)]) {
        let cw: Vec<([f32; 3], f32)> = fb.iter().map(|&(p, r)| (fb_to_cw(p), r)).collect();
        lock(&self.inner).set_objectives(&cw);
    }

    /// Registers a vehicle entity (once, when first seen).
    pub fn register_vehicle(&self, entity: EntityId, template: VehicleTemplate) {
        lock(&self.inner).register_vehicle(entity, template);
    }

    /// Marks the seats with a gun of their own as gunners' (round BOT-45b; the driver's seat keeps its role).
    pub fn set_gunner_seats(&self, entity: EntityId, seats: &[u8]) -> bool {
        let roles: Vec<(u8, SeatRole)> = seats.iter().map(|&s| (s, SeatRole::Gunner)).collect();
        lock(&self.inner).set_seat_roles(entity, &roles)
    }

    /// Each vehicle's value over walking by team need ([`team_need_values`]).
    pub fn set_vehicle_values(&self, values: &[(EntityId, u32)]) {
        lock(&self.inner).set_vehicle_values(values);
    }

    /// The nearest foot-mesh point to `p` (the host's Nemesis frame) within `max_m` (round SIM-6's host contract).
    pub fn nearest_foot(&self, p: Vec3, max_m: f32) -> Option<Vec3> {
        NavWorld::nearest(&self.world(), p, LocomotionDomain::Foot, max_m)
    }

    /// The bridge's counters.
    pub fn counters(&self) -> BridgeCounters {
        lock(&self.inner).counters()
    }

    /// Rebuilds queued tiles now (tests; the host rebuilds per tick in `observe`).
    #[cfg(test)]
    pub fn rebuild_step(&self, tiles: u32) -> usize {
        lock(&self.inner).rebuild_step(RebuildBudget::tiles(tiles.max(1)))
    }

    /// Runs `f` on the bridge (in causeway's frame; tests).
    #[cfg(test)]
    pub fn with<R>(&self, f: impl FnOnce(&mut CausewayNav) -> R) -> R {
        f(&mut lock(&self.inner))
    }
}

/// The bridge as the manager's `NavWorld`, in the host's Nemesis frame (see the module text).
pub struct SharedNav {
    inner: Arc<Mutex<CausewayNav>>,
}

// SAFETY: as for `NavHandle`.
unsafe impl Send for SharedNav {}

impl std::fmt::Debug for SharedNav {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedNav").finish_non_exhaustive()
    }
}

/// The host's overlay seen from causeway's frame.
struct MirroredOverlay<'a>(&'a dyn CostOverlay);

impl CostOverlay for MirroredOverlay<'_> {
    fn cost_per_mille(&self, mode: LegMode, p: Vec3) -> u32 {
        self.0.cost_per_mille(mode, mirror(p))
    }
}

fn mirror_start(s: NavStart) -> NavStart {
    match s {
        NavStart::Foot(p) => NavStart::Foot(mirror(p)),
        NavStart::InVehicle { vehicle, seat, pos } => NavStart::InVehicle {
            vehicle,
            seat,
            pos: mirror(pos),
        },
        NavStart::Swimming(p) => NavStart::Swimming(mirror(p)),
        NavStart::Falling { pos, parachute } => NavStart::Falling {
            pos: mirror(pos),
            parachute,
        },
    }
}

fn mirror_leg(mut l: NavLeg) -> NavLeg {
    l.start = mirror(l.start);
    l.end = mirror(l.end);
    for w in &mut l.points {
        w.pos = mirror(w.pos);
    }
    l.end_yaw = l.end_yaw.map(|y| -y);
    l
}

fn mirror_plan(mut p: NavPlan) -> NavPlan {
    p.legs = p.legs.into_iter().map(mirror_leg).collect();
    p
}

fn mirror_event(e: &NavEvent) -> NavEvent {
    match *e {
        NavEvent::BlockerCylinder {
            id,
            center,
            radius,
            height,
        } => NavEvent::BlockerCylinder {
            id,
            center: mirror(center),
            radius,
            height,
        },
        ref other => other.clone(),
    }
}

impl NavWorld for SharedNav {
    fn is_traversable(&self, point: Vec3, domain: LocomotionDomain) -> bool {
        lock(&self.inner).is_traversable(mirror(point), domain)
    }

    fn find_path(&self, start: Vec3, goal: Vec3, domain: LocomotionDomain, cost: &dyn CostOverlay) -> Option<NavPath> {
        let p = lock(&self.inner).find_path(mirror(start), mirror(goal), domain, &MirroredOverlay(cost))?;
        Some(NavPath {
            waypoints: p.waypoints.into_iter().map(mirror).collect(),
        })
    }

    fn capabilities(&self) -> NavCaps {
        lock(&self.inner).capabilities()
    }

    fn air_floor(&self, x: f32, y: f32) -> Option<f32> {
        lock(&self.inner).air_floor(x, -y)
    }

    fn nearest(&self, point: Vec3, domain: LocomotionDomain, max_dist: f32) -> Option<Vec3> {
        lock(&self.inner).nearest(mirror(point), domain, max_dist).map(mirror)
    }

    fn raycast(&self, from: Vec3, to: Vec3, domain: LocomotionDomain) -> Option<Vec3> {
        lock(&self.inner).raycast(mirror(from), mirror(to), domain).map(mirror)
    }

    fn posture_at(&self, point: Vec3, domain: LocomotionDomain) -> nemesis_nav::NavPosture {
        lock(&self.inner).posture_at(mirror(point), domain)
    }

    fn plan(&mut self, req: &NavPlanRequest, cost: &dyn CostOverlay) -> Result<NavPlan, PlanError> {
        let mut r = req.clone();
        r.start = mirror_start(r.start);
        r.goal = mirror(r.goal);
        lock(&self.inner).plan(&r, &MirroredOverlay(cost)).map(mirror_plan)
    }

    fn refine_leg(&mut self, plan: PlanId, leg: usize, from: Option<Vec3>) -> Option<NavLeg> {
        lock(&self.inner)
            .refine_leg(plan, leg, from.map(mirror))
            .map(mirror_leg)
    }

    fn check_plan(&self, plan: PlanId, entity: EntityId, now: Tick) -> Result<(), ReplanReason> {
        lock(&self.inner).check_plan(plan, entity, now)
    }

    fn release_plan(&mut self, plan: PlanId, entity: EntityId) {
        lock(&self.inner).release_plan(plan, entity);
    }

    fn reserve_seat(&mut self, vehicle: EntityId, seat: u8, entity: EntityId, now: Tick, until: Tick) -> bool {
        lock(&self.inner).reserve_seat(vehicle, seat, entity, now, until)
    }

    fn release_seat(&mut self, vehicle: EntityId, seat: u8, entity: EntityId) {
        lock(&self.inner).release_seat(vehicle, seat, entity);
    }

    fn observe(&mut self, now: Tick, vehicles: &[NavVehicleState]) {
        let v: Vec<NavVehicleState> = vehicles
            .iter()
            .map(|s| NavVehicleState {
                position: mirror(s.position),
                velocity: mirror(s.velocity),
                yaw_rad: -s.yaw_rad,
                ..*s
            })
            .collect();
        lock(&self.inner).observe(now, &v);
    }

    fn apply_event(&mut self, event: &NavEvent) -> NavChange {
        lock(&self.inner).apply_event(&mirror_event(event))
    }

    fn version(&self) -> u64 {
        lock(&self.inner).version()
    }

    fn cover(&self, q: &NavCoverQuery, out: &mut Vec<NavCover>) {
        let q = NavCoverQuery {
            center: mirror(q.center),
            threat: q.threat.map(mirror),
            ..*q
        };
        let mut v = Vec::new();
        lock(&self.inner).cover(&q, &mut v);
        out.extend(v.into_iter().map(|c| NavCover {
            pos: mirror(c.pos),
            dir: mirror(c.dir),
            ..c
        }));
    }

    fn visible(&self, from: Vec3, to: Vec3) -> Option<bool> {
        lock(&self.inner).visible(mirror(from), mirror(to))
    }

    fn exposure(&self, p: Vec3) -> Option<f32> {
        lock(&self.inner).exposure(mirror(p))
    }

    fn perches(&self, q: &PerchQuery, out: &mut Vec<NavPerch>) {
        let mut q = q.clone();
        q.center = q.center.map(mirror);
        for f in &mut q.front {
            f.0 = mirror(f.0);
        }
        let mut v = Vec::new();
        lock(&self.inner).perches(&q, &mut v);
        out.extend(v.into_iter().map(|p| NavPerch {
            pos: mirror(p.pos),
            ..p
        }));
    }

    fn perch_valid(&self, id: u32) -> bool {
        lock(&self.inner).perch_valid(id)
    }

    fn lanes(&self, from: Vec3, to: Vec3, mode: LegMode, out: &mut Vec<NavLane>) {
        let mut v = Vec::new();
        lock(&self.inner).lanes(mirror(from), mirror(to), mode, &mut v);
        out.extend(v.into_iter().map(|mut l| {
            for p in &mut l.points {
                *p = mirror(*p);
            }
            l
        }));
    }

    fn avoid(
        &self,
        me: (Vec3, Vec3, f32),
        neighbours: &[(Vec3, Vec3, f32)],
        pref_vel: Vec3,
        max_speed: f32,
    ) -> Option<Vec3> {
        let m = |a: &(Vec3, Vec3, f32)| (mirror(a.0), mirror(a.1), a.2);
        let nb: Vec<_> = neighbours.iter().map(m).collect();
        lock(&self.inner)
            .avoid(m(&me), &nb, mirror(pref_vel), max_speed)
            .map(mirror)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Steering output: Nemesis's command -> BFBC2 `EntryInputAction` axes through causeway-steer
// ---------------------------------------------------------------------------------------------------------------

/// Per-vehicle input calibration: gains and signs between causeway-steer's axes (+ = right / nose up) and what the
/// game does with them. 1.0 everywhere [E] until the live run identifies them
/// (docs/dev/how-to/run-a-live-bot-test.md).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct InputModel {
    pub throttle: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

impl Default for InputModel {
    fn default() -> Self {
        Self {
            throttle: 1.0,
            yaw: 1.0,
            pitch: 1.0,
            roll: 1.0,
        }
    }
}

/// The axes and buttons one virtual player's command asks for this tick (the host's staged
/// `FrostbiteEntryInputState` values, by the seat's controller).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct AxisCommand {
    pub move_forward: f32,
    pub move_strafe: f32,
    pub throttle: f32,
    pub steer: f32,
    pub brake: f32,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
    pub collective: f32,
    pub jump: bool,
    pub crouch: bool,
    pub prone: bool,
    pub sprint: bool,
    pub interact: bool,
    pub parachute: bool,
}

/// causeway-steer's per-tick output for a command, by controller (causeway docs 03 3.9.1's table): on foot
/// throttle / strafe; ground vehicles and boats throttle, brake and steer on `EiaYaw`; helicopters collective on
/// `EiaThrottle`, pedals on `EiaYaw`, cyclic on pitch / roll; aeroplanes throttle, rudder, pitch, roll.
pub fn steer_output(c: &AxisCommand, controller: Controller, m: InputModel) -> SteerOutput {
    let mut b = Buttons::NONE;
    for (on, bit) in [
        (c.jump, Buttons::JUMP),
        (c.crouch, Buttons::CROUCH),
        (c.prone, Buttons::PRONE),
        (c.sprint, Buttons::SPRINT),
        (c.interact, Buttons::INTERACT),
        (c.parachute, Buttons::PARACHUTE),
    ] {
        if on {
            b = b.with(bit);
        }
    }
    let mut o = SteerOutput {
        controller,
        buttons: b,
        ..SteerOutput::default()
    };
    match controller {
        Controller::Idle | Controller::Infantry => {
            o.throttle = c.move_forward;
            o.strafe = c.move_strafe;
        }
        Controller::Ground => {
            o.throttle = c.throttle * m.throttle;
            o.brake = c.brake.max(0.0);
            o.yaw = c.steer * m.yaw;
        }
        Controller::Helicopter => {
            o.throttle = c.collective * m.throttle;
            o.yaw = c.yaw * m.yaw;
            o.pitch = c.pitch * m.pitch;
            o.roll = c.roll * m.roll;
        }
        Controller::FixedWing => {
            o.throttle = c.throttle * m.throttle;
            o.yaw = c.yaw * m.yaw;
            o.pitch = c.pitch * m.pitch;
            o.roll = c.roll * m.roll;
            o.brake = c.brake.max(0.0);
        }
    }
    o
}

/// The controller for a seat's domain.
pub fn controller_for(domain: LocomotionDomain) -> Controller {
    match domain {
        LocomotionDomain::Foot | LocomotionDomain::Stationary => Controller::Infantry,
        LocomotionDomain::Wheeled
        | LocomotionDomain::Tracked
        | LocomotionDomain::Amphibious
        | LocomotionDomain::Naval => Controller::Ground,
        LocomotionDomain::RotaryAir => Controller::Helicopter,
        LocomotionDomain::FixedWingAir => Controller::FixedWing,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use causeway_build::{BakeOptions, bake, corpus};
    use nemesis_nav::NoOverlay;

    use super::*;

    fn wall_nav() -> &'static [u8] {
        static NAV: OnceLock<Vec<u8>> = OnceLock::new();
        NAV.get_or_init(|| {
            bake(&corpus::destructible_wall().to_bytes(), BakeOptions::default())
                .expect("bake")
                .0
        })
    }

    #[test]
    fn mirror_is_its_own_inverse_and_matches_the_bakes_frame() {
        let fb = [12.0, 3.5, -40.0];
        let nem = crate::hpd_nav::fb_to_nemesis(fb);
        let cw = fb_to_cw(fb);
        assert_eq!(mirror(nem), Vec3::new(cw[0], cw[1], cw[2]));
        assert_eq!(mirror(mirror(nem)), nem);
    }

    #[test]
    fn config_keys() {
        let mut c = CausewayConfig::default();
        assert_eq!(c.backend, NavBackendChoice::Causeway);
        assert!(c.apply_key("nav_backend", "legacy"));
        assert_eq!(c.backend, NavBackendChoice::Legacy);
        assert!(c.apply_key("causeway_rebuild_tiles", "500"));
        assert_eq!(c.rebuild_tiles_per_tick, 64);
        assert!(c.apply_key("cwnav", "modules/bfbc2/ai/levels/mp_005/mp_005.cwnav"));
        assert!(c.cwnav.is_some());
        assert!(c.apply_key("causeway_event_log", "on") && c.event_log);
        assert!(!c.apply_key("nemesis_bots", "4"));
    }

    #[test]
    fn resolves_the_install_layout() {
        let root = std::env::temp_dir().join(format!("opfor-cw13-resolve-{}", std::process::id()));
        let p = cwnav_path(&root, "bfbc2", "mp_005");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"x").unwrap();
        assert_eq!(resolve_level_cwnav(&root, None, Some("Levels/MP_005")), Some(p.clone()));
        assert_eq!(resolve_level_cwnav(&root, None, Some("Levels/MP_006")), None);
        let rel = "modules/bfbc2/ai/levels/mp_005/mp_005.cwnav";
        assert_eq!(resolve_level_cwnav(&root, Some(rel), None), Some(root.join(rel)));
        assert_eq!(scene_beside(&p).extension().and_then(|e| e.to_str()), Some("cwscene"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn vehicles_map_to_causeways_classes() {
        for (sid, v) in [
            ("HMMWV", Bc2Vehicle::Jeep),
            ("Vodnik", Bc2Vehicle::Jeep),
            ("QuadBike", Bc2Vehicle::Quad),
            ("M1A2", Bc2Vehicle::Tank),
            ("T90", Bc2Vehicle::Tank),
            ("M3A3", Bc2Vehicle::Apc),
            ("BMD3", Bc2Vehicle::Apc),
            ("PBL", Bc2Vehicle::PatrolBoat),
            ("PWC", Bc2Vehicle::Jetski),
            ("UH-1 Huey", Bc2Vehicle::Helicopter),
            ("Landing Craft", Bc2Vehicle::PatrolBoat),
            ("AH64", Bc2Vehicle::Helicopter),
            ("Mi24", Bc2Vehicle::Helicopter),
            ("UH60", Bc2Vehicle::Helicopter),
        ] {
            assert_eq!(Bc2Vehicle::from_name_sid(sid), Some(v), "{sid}");
        }
        assert_eq!(Bc2Vehicle::from_name_sid("UAV"), None);
        assert_eq!(Bc2Vehicle::from_name_sid("US_Assault"), None);
        let classes = LevelClasses {
            foot: Some(AgentClassId(0)),
            light: Some(AgentClassId(1)),
            heavy: Some(AgentClassId(2)),
            boat: Some(AgentClassId(3)),
            heli: Some(AgentClassId(4)),
            ..LevelClasses::default()
        };
        let sites = vec![SpawnerSite {
            class: 2,
            team: 1,
            pos: [10.0, 10.0, 0.0],
            yaw: 0.0,
            seats: default_seats(Bc2Vehicle::Tank)
                .into_iter()
                .chain(default_seats(Bc2Vehicle::Tank))
                .collect(),
        }];
        let t = vehicle_template(Bc2Vehicle::Tank, &classes, 1, [12.0, 9.0, 0.0], &sites).expect("tank");
        assert_eq!((t.class, t.seats.len()), (AgentClassId(2), 2));
        assert!(matches!(t.kind, VehicleKind::Ground(s) if s.name == "tank"));
        let far = vehicle_template(Bc2Vehicle::Tank, &classes, 1, [500.0, 9.0, 0.0], &sites).expect("tank");
        assert_eq!(far.seats.len(), 1);
        assert!(vehicle_template(Bc2Vehicle::Aeroplane, &classes, 1, [0.0; 3], &sites).is_none());
    }

    #[test]
    fn steering_axes_follow_the_controller() {
        let c = AxisCommand {
            move_forward: 0.5,
            throttle: 0.8,
            steer: -0.4,
            brake: 0.2,
            collective: 0.6,
            yaw: 0.3,
            pitch: -0.2,
            roll: 0.1,
            sprint: true,
            ..AxisCommand::default()
        };
        let m = InputModel::default();
        let foot = steer_output(&c, Controller::Infantry, m);
        assert_eq!(foot.eia_analogs()[0], (0, 0.5));
        assert_eq!(foot.buttons.eia().collect::<Vec<_>>(), vec![31]);
        let car = steer_output(&c, Controller::Ground, m);
        assert_eq!(
            car.eia_analogs(),
            [(0, 0.8), (1, 0.0), (2, 0.2), (4, -0.4), (5, 0.0), (6, 0.0)]
        );
        let heli = steer_output(&c, Controller::Helicopter, m);
        assert_eq!(
            heli.eia_analogs(),
            [(0, 0.6), (1, 0.0), (2, 0.0), (4, 0.3), (5, -0.2), (6, 0.1)]
        );
        let flipped = steer_output(&c, Controller::Ground, InputModel { yaw: -1.0, ..m });
        assert_eq!(flipped.eia_analogs()[3], (4, 0.4));
        assert!(car.is_sane() && heli.is_sane());
    }

    #[test]
    fn part_states_map_lowest_health_first_to_intact_first() {
        let t = PartTable::from_nav(wall_nav()).expect("parts");
        assert!(t.parts() > 0 && t.knows_object(200));
        let n = t.state_count(200, 1).expect("wall part");
        assert_eq!(t.cw_state(200, 1, None, true), Some((n - 1) as u8));
        assert_eq!(t.cw_state(200, 1, Some(0), false), Some((n - 1) as u8));
        assert_eq!(t.cw_state(200, 1, Some((n - 1) as i8), false), Some(0));
        assert_eq!(t.cw_state(9999, 1, None, true), None);
    }

    #[test]
    fn shared_nav_answers_in_the_hosts_frame_and_rebuilds_per_tick() {
        let h = NavHandle::from_bytes(Path::new("wall.cwnav"), wall_nav(), None, 1).expect("bridge");
        let mut w = h.world();
        // The wall corpus in causeway's frame: a gap test across the wall (docs: causeway-nemesis tests/bridge.rs).
        let (a, b) = (mirror(Vec3::new(13.5, 8.0, 0.0)), mirror(Vec3::new(13.5, 22.0, 0.0)));
        let len = |p: &NavPath| p.waypoints.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        let round = w.find_path(a, b, LocomotionDomain::Foot, &NoOverlay).expect("path");
        assert!(
            round.waypoints.iter().all(|p| p.y <= 0.0),
            "points come back in the host's frame"
        );
        assert!(
            w.apply_event(&NavEvent::PartState {
                object: 200,
                part: 1,
                state: 1
            })
            .world_changed
        );
        assert!(h.counters().pending > 0);
        let mut t = 0;
        while h.counters().pending > 0 && t < 64 {
            t += 1;
            w.observe(Tick(t), &[]);
        }
        assert_eq!(h.counters().pending, 0);
        let through = w.find_path(a, b, LocomotionDomain::Foot, &NoOverlay).expect("path");
        assert!(len(&through) + 2.0 < len(&round));
    }

    #[test]
    fn team_need_favours_idle_armour_and_empty_guns() {
        let v = |i: u32, team: u16, kind: Bc2Vehicle, driver: bool, free_gun_seats: u32, armed: bool| VehicleNeed {
            entity: EntityId::new(i, 0),
            team,
            kind,
            driver,
            free_gun_seats,
            armed,
        };
        // Team 1: two tanks nobody drives, a jeep; team 2: a crewed tank with an empty gun seat, an idle APC, a
        // full crewed tank.
        let all = [
            v(1, 1, Bc2Vehicle::Tank, false, 1, true),
            v(2, 1, Bc2Vehicle::Tank, false, 1, true),
            v(3, 1, Bc2Vehicle::Jeep, false, 0, false),
            v(4, 2, Bc2Vehicle::Tank, true, 1, true),
            v(5, 2, Bc2Vehicle::Apc, false, 0, true),
            v(6, 2, Bc2Vehicle::Tank, true, 0, true),
        ];
        let got: Vec<u32> = team_need_values(&all).into_iter().map(|(_, w)| w).collect();
        // All of team 1's armour idle: 600 - 250; the jeep keeps 800. Team 2: a gun seat to fill 600 - 150, one of
        // three idle 600 - 83, a full crewed tank 600.
        assert_eq!(got, vec![350, 350, 800, 450, 517, 600]);
        assert!(team_need_values(&[]).is_empty());
    }
}
