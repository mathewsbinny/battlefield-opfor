//! The bot contract between nemesis (decisions), causeway (navigation) and this DLL's host bridge, pinned at the
//! revisions this crate builds against (round BOT-CONTRACT1).
//!
//! The producing crates test their own halves: nemesis pins its wire values and replay bytes and runs its
//! `NavWorld` conformance suite (`nemesis_nav::conformance`), causeway runs that suite on `CausewayNav` and pins what
//! a bake writes (`goldens/contract.txt`). This module is the one cross-crate check in bfo:
//!
//! - the pins: `Cargo.toml`'s causeway and nemesis revisions and the one nemesis the lock resolves (causeway's own
//!   nemesis pin must be the same commit, or the build would carry two);
//! - what those revisions speak: the `.cwnav` version and the baker's algorithm tags, the nemesis protocol, the
//!   nav-event kinds and causeway's mode order;
//! - the baker / runtime skew: a `.cwnav` baked by causeway at the suite's pin (`bc2-causeway`, the baker of every
//!   installed level) loads in this runtime, and while the algorithm tags agree it is byte-identical to this
//!   revision's bake of the same scene;
//! - the event flow: destruction reports decoded from the game's messages become nav events that survive the replay
//!   record (`WorldEvent::Nav`, `.nemreplay`) and change the bridge's world alike;
//! - the game tier (`#[ignore]`, `BFO_ROOT`): every installed `.cwnav` opens, has this reader's major version and
//!   loads into the host's bridge.
//!
//! When a pin moves: update the constants below with the new revision, re-run, and re-bake the fixture if the
//! suite's pin moved (the fixture's doc comment says how).

use std::path::{Path, PathBuf};

use causeway_build::{BAKER_VERSION, BakeOptions, bake};
use causeway_format::common::{META, decode_meta};
use causeway_format::{NavView, nav};
use nemesis_nav::{LegMode, NavEvent, NavWorld, nav_event_kind};
use nemesis_proto::{
    CURRENT_PROTOCOL_VERSION, HostCapabilities, LocomotionDomain, ProtocolVersion, ReplayFile,
    ReplayFrame, ReplayHeader, Tick, Vec3, WorldSeed, WorldStepInput,
};

use crate::causeway_events::{
    DecodeOptions, FeedCounters, MSG_PART_LIST, MemRead, decode_message, reports_to_events,
};
use crate::causeway_nav::{NavHandle, concealment_grid};

/// causeway, as `Cargo.toml` pins it.
const CAUSEWAY_REV: &str = "fda5bf73f2594a5aa6fb606331c744ca6fd1a28f";
/// nemesis, as `Cargo.toml` pins it (and causeway at [`CAUSEWAY_REV`] pins it).
const NEMESIS_REV: &str = "fed8044ea3bf57786ad60f907afa9d69e1efd1e2";
/// The `.cwnav` version causeway at [`CAUSEWAY_REV`] reads and writes (its `goldens/contract.txt`, `@reader`).
const CWNAV_VERSION: (u16, u16) = (1, 5);
/// The baker's algorithm tags at [`CAUSEWAY_REV`] (`@baker`): equal tags, equal bytes for equal scenes.
const BAKER_TAGS: &str = "navmesh-2 hpa-1 cache-3 water-1 tact-1";
/// nemesis's protocol at [`NEMESIS_REV`].
const PROTOCOL: ProtocolVersion = ProtocolVersion { major: 0, minor: 3 };

/// The suite's causeway pin (`bfbc2-tool-suite` `rust/bc2-causeway/Cargo.toml`), the baker of the fixture.
const SUITE_CAUSEWAY_REV: &str = "d825101abbd8d0fc91d4ffa6b1b450c376e3e08f";
/// causeway's `conc::meadow()` corpus scene (ground cover, foliage, tactical layer) baked by causeway-build at
/// [`SUITE_CAUSEWAY_REV`] with `BakeOptions::default()`. Re-bake after a suite pin move: a scratch crate with
/// `causeway-build` at the suite's revision calling `bake(&conc::meadow().to_bytes(), BakeOptions::default())`
/// (round BOT-CONTRACT1's `_rounds/bot-contract1/fixture-baker`).
const SUITE_MEADOW: &[u8] = include_bytes!("../tests/fixtures/meadow_suite_pin.cwnav");

fn algorithm_tags(baker: &str) -> String {
    baker
        .split_whitespace()
        .skip(2)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `rev = "..."` values of the git dependencies on `repo` in a manifest.
fn revs(manifest: &str, repo: &str) -> Vec<String> {
    manifest
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#') && l.contains(&format!("/{repo}.git\"")))
        .filter_map(|l| l.split("rev = \"").nth(1))
        .filter_map(|r| r.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn the_manifest_and_the_lock_pin_the_recorded_revisions() {
    let manifest = include_str!("../Cargo.toml");
    let cw = revs(manifest, "causeway");
    let ne = revs(manifest, "nemesis");
    assert_eq!(cw.len(), 5, "causeway crates: {cw:?}");
    assert!(cw.iter().all(|r| r == CAUSEWAY_REV), "{cw:?}");
    assert_eq!(ne.len(), 4, "nemesis crates: {ne:?}");
    assert!(ne.iter().all(|r| r == NEMESIS_REV), "{ne:?}");
    // One nemesis in the lock: bfo's pin and causeway's own nemesis pin resolve to the same commit.
    let lock = include_str!("../../../Cargo.lock");
    let mut sources: Vec<&str> = lock
        .lines()
        .filter_map(|l| l.strip_prefix("source = \"git+https://github.com/mathewsbinny/"))
        .filter(|l| l.starts_with("nemesis.git") || l.starts_with("causeway.git"))
        .collect();
    sources.sort_unstable();
    sources.dedup();
    assert_eq!(
        sources,
        [
            format!("causeway.git?rev={CAUSEWAY_REV}#{CAUSEWAY_REV}\""),
            format!("nemesis.git?rev={NEMESIS_REV}#{NEMESIS_REV}\""),
        ],
        "the lock resolves exactly one causeway and one nemesis"
    );
}

#[test]
fn the_pinned_crates_speak_the_recorded_versions() {
    assert_eq!((nav::MAJOR, nav::MINOR), CWNAV_VERSION);
    assert_eq!(algorithm_tags(BAKER_VERSION), BAKER_TAGS);
    assert_eq!(CURRENT_PROTOCOL_VERSION, PROTOCOL);
    assert_eq!(
        [
            nav_event_kind::PART_STATE,
            nav_event_kind::OBJECT_COLLAPSED,
            nav_event_kind::LINK_STATE,
            nav_event_kind::BLOCKER_CYLINDER,
            nav_event_kind::BLOCKER_REMOVE,
            nav_event_kind::SEAT_OCCUPANCY,
            nav_event_kind::VEHICLE_GONE,
            nav_event_kind::CUSTOM_FIRST,
        ],
        [1, 2, 3, 4, 5, 6, 7, 0x8000]
    );
    // causeway's modes are nemesis's leg modes in the same order (the bridge converts by index).
    for m in LegMode::ALL {
        let cw = causeway_nemesis::mode_of(m);
        assert_eq!(cw.index(), m as usize, "{m:?}");
        assert_eq!(causeway_nemesis::leg_mode(cw), m);
    }
}

/// The fixture's `META` baker line.
fn baker_of(bytes: &[u8]) -> String {
    let v = NavView::open(bytes).expect("the fixture opens");
    let meta = v
        .container
        .chunk(META)
        .map(|c| decode_meta(c).expect("META"))
        .unwrap_or_default();
    meta.into_iter()
        .find(|(k, _)| k == "baker")
        .map(|(_, v)| v)
        .unwrap_or_default()
}

#[test]
fn a_cwnav_baked_at_the_suites_pin_loads_in_this_runtime() {
    let v = NavView::open(SUITE_MEADOW).expect("the suite pin's bake opens in this reader");
    let h = v.container.header;
    assert_eq!(h.major, nav::MAJOR, "file major version");
    assert!(
        v.tact.is_some() && v.conc.is_some(),
        "tactical and concealment layers"
    );
    // It loads into the host's bridge and answers.
    let nav_h = NavHandle::from_bytes(Path::new("meadow.cwnav"), SUITE_MEADOW, None, 2)
        .expect("the host bridge loads it");
    let caps = nav_h.world().capabilities();
    assert!(caps.multimodal && caps.cover && caps.perches, "{caps:?}");
    let grid = concealment_grid(SUITE_MEADOW)
        .expect("CONC")
        .expect("a grid");
    assert!(grid.cell_count() > 0);
    // The skew check: while the suite's baker and this runtime's causeway share the algorithm tags, their bakes of
    // the same scene are the same bytes; different tags mean the two pins bake different worlds (align them).
    let baker = baker_of(SUITE_MEADOW);
    assert_eq!(
        algorithm_tags(&baker),
        algorithm_tags(BAKER_VERSION),
        "the suite's baker ({baker}) and this runtime's causeway ({BAKER_VERSION}) differ: align the pins \
         (suite {SUITE_CAUSEWAY_REV}, bfo {CAUSEWAY_REV}) or re-bake the fixture"
    );
    let (ours, _) = bake(
        &causeway_build::conc::meadow().to_bytes(),
        BakeOptions::default(),
    )
    .expect("bake");
    assert!(
        ours == SUITE_MEADOW,
        "same tags, different bytes: causeway {CAUSEWAY_REV} bakes the meadow differently from the suite's \
         {SUITE_CAUSEWAY_REV} ({} vs {} bytes); a baker change without a tag bump",
        ours.len(),
        SUITE_MEADOW.len()
    );
}

/// The suite's checkout: `BFBC2_SUITE`, else `bfbc2-tool-suite` beside this repository.
fn suite_root() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("BFBC2_SUITE") {
        return Some(PathBuf::from(p));
    }
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let beside = repo.join("..").join("bfbc2-tool-suite");
    beside.is_dir().then_some(beside)
}

#[test]
#[ignore = "cross-repo: reads the suite's checkout (BFBC2_SUITE, or bfbc2-tool-suite beside bfo)"]
fn the_suites_baker_pin_is_the_fixtures() {
    let root = suite_root().expect("the suite's checkout (set BFBC2_SUITE)");
    let path = root.join("rust").join("bc2-causeway").join("Cargo.toml");
    let manifest =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // The suite names the repository without `.git`.
    let pins: Vec<String> = manifest
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#') && l.contains("github.com/mathewsbinny/causeway"))
        .filter_map(|l| l.split("rev = \"").nth(1))
        .filter_map(|r| r.split('"').next())
        .map(str::to_string)
        .collect();
    assert!(!pins.is_empty(), "no causeway pin in {}", path.display());
    assert!(
        pins.iter().all(|p| p == SUITE_CAUSEWAY_REV),
        "the suite now bakes with causeway {pins:?}, the fixture with {SUITE_CAUSEWAY_REV}: re-bake the fixture \
         (and check the skew against bfo's {CAUSEWAY_REV})"
    );
}

/// Game memory holding channel-0x23 type-0x11 messages (object, part, destroyed byte), as the listener reads them.
#[derive(Default)]
struct Mem(std::collections::BTreeMap<usize, u8>);

impl Mem {
    fn put(&mut self, a: usize, bytes: &[u8]) {
        for (i, b) in bytes.iter().enumerate() {
            self.0.insert(a + i, *b);
        }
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

fn wall() -> &'static [u8] {
    static NAV: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    NAV.get_or_init(|| {
        bake(
            &causeway_build::corpus::destructible_wall().to_bytes(),
            BakeOptions::default(),
        )
        .expect("bake")
        .0
    })
}

#[test]
fn host_events_survive_the_replay_record_and_change_the_bridge_alike() {
    // The game reports the wall's part 1 (object 200) destroyed, then an object the level does not know.
    const MSG: usize = 0x0200_0000;
    let mut events = Vec::new();
    let mut feed = FeedCounters::default();
    let live = NavHandle::from_bytes(Path::new("wall.cwnav"), wall(), None, 64).expect("bridge");
    for (object, part) in [(200u32, 1u32), (9999, 0)] {
        let mut m = Mem::default();
        m.put(MSG + 0x28, &object.to_le_bytes());
        m.put(MSG + 0x2C, &part.to_le_bytes());
        m.put(MSG + 0x50, &[1]);
        let r = decode_message(&m, MSG_PART_LIST, MSG, DecodeOptions::default());
        events.extend(reports_to_events(&r, &live.level.parts, &mut feed));
    }
    assert_eq!((feed.part_events, feed.unknown_objects), (1, 1), "{feed:?}");
    assert_eq!(events.len(), 1);
    // Through nemesis's record and the replay file, as a recorded session carries them.
    let mut input = WorldStepInput::empty(Tick(30), 1.0 / 30.0);
    input
        .events
        .extend(events.iter().map(NavEvent::to_world_event));
    let replay = ReplayFile {
        header: ReplayHeader {
            protocol_version: CURRENT_PROTOCOL_VERSION,
            seed: WorldSeed(7),
            capabilities: HostCapabilities::default(),
        },
        frames: vec![ReplayFrame {
            input,
            expected_state_hash: None,
        }],
    };
    let decoded = ReplayFile::decode(&replay.encode()).expect("replay decodes");
    let replayed: Vec<NavEvent> = decoded.frames[0]
        .input
        .events
        .iter()
        .filter_map(|e| match e {
            nemesis_proto::WorldEvent::Nav(rec) => NavEvent::from_record(rec),
            _ => None,
        })
        .collect();
    assert_eq!(replayed, events);
    // The live events and the replayed ones change two bridges alike: the same change reports, versions, part
    // state and path through the breach.
    let again = NavHandle::from_bytes(Path::new("wall.cwnav"), wall(), None, 64).expect("bridge");
    let apply = |h: &NavHandle, evs: &[NavEvent]| {
        h.with(|n| {
            let changes: Vec<_> = evs.iter().map(|e| n.apply_event(e)).collect();
            n.rebuild_step(causeway_runtime::RebuildBudget::tiles(64));
            let w = n.world();
            let state = w.part_index(200, 1).map(|i| w.part_state(i));
            let path = n.find_path(
                Vec3::new(13.5, 8.0, 0.0),
                Vec3::new(13.5, 22.0, 0.0),
                LocomotionDomain::Foot,
                &nemesis_nav::NoOverlay,
            );
            (changes, n.version(), state, path)
        })
    };
    let a = apply(&live, &events);
    let b = apply(&again, &replayed);
    assert!(a.0.iter().all(|c| c.world_changed), "{:?}", a.0);
    assert_eq!(a.2, Some(1), "the wall part is destroyed");
    assert_eq!(a, b);
}

/// `BFO_ROOT`'s installed `.cwnav` files: `modules/<era>/ai/levels/<level>/<level>.cwnav`.
fn installed_bakes(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(mods) = std::fs::read_dir(root.join("modules")) else {
        return out;
    };
    for m in mods.filter_map(Result::ok) {
        let Ok(levels) = std::fs::read_dir(m.path().join("ai").join("levels")) else {
            continue;
        };
        for l in levels.filter_map(Result::ok) {
            let name = l.file_name().to_string_lossy().to_string();
            let p = l.path().join(format!("{name}.cwnav"));
            if p.is_file() {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

#[test]
#[ignore = "game: BFO_ROOT's installed .cwnav bakes"]
fn installed_bakes_meet_the_runtime_contract() {
    let root = PathBuf::from(std::env::var_os("BFO_ROOT").expect("BFO_ROOT"));
    let bakes = installed_bakes(&root);
    assert!(!bakes.is_empty(), "no .cwnav under {}", root.display());
    let mut failures = Vec::new();
    let mut stale = 0usize;
    for p in &bakes {
        let bytes = std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let len = bytes.len();
        // The bridge needs `'static` bytes; they are reclaimed below once every borrower is dropped (a whole
        // install's bakes would not fit in memory at once).
        let ptr: *mut [u8] = Box::into_raw(bytes.into_boxed_slice());
        // SAFETY: `ptr` is a live allocation from `Box::into_raw`, freed only below.
        let bytes: &'static [u8] = unsafe { &*ptr };
        let t = std::time::Instant::now();
        let outcome = (|| -> Result<String, String> {
            let v = NavView::open(bytes).map_err(|e| format!("open: {e:?}"))?;
            let h = v.container.header;
            if h.major != nav::MAJOR {
                return Err(format!("major {} (reader {})", h.major, nav::MAJOR));
            }
            let baker = baker_of(bytes);
            let tags_ok = algorithm_tags(&baker) == BAKER_TAGS;
            let scene = std::fs::read(p.with_extension("cwscene")).ok();
            let nav_h = NavHandle::from_bytes(p, bytes, scene.as_deref(), 2)?;
            let caps = nav_h.world().capabilities();
            let conc = concealment_grid(bytes)?.map_or(0, |g| g.cell_count());
            let sites = nav_h.level.sites.len();
            drop(nav_h);
            Ok(format!(
                "{{\"file\":\"{}.{}\",\"bytes\":{len},\"baker_tags_match\":{tags_ok},\"baker\":\"{baker}\",\
                 \"tactical\":{},\"conc_cells\":{conc},\"spawner_sites\":{sites}",
                h.major, h.minor, caps.cover
            ))
        })();
        // SAFETY: `bytes` came from `Box::leak` above and every value borrowing it (the view, the handle, the
        // bridge and its world) was dropped inside the closure; nothing else holds it.
        unsafe { drop(Box::from_raw(ptr)) };
        let level = p
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        match outcome {
            Ok(fig) => {
                if fig.contains("\"baker_tags_match\":false") {
                    stale += 1;
                }
                eprintln!(
                    "contract-bake {fig},\"level\":\"{level}\",\"s\":{:.1}}}",
                    t.elapsed().as_secs_f64()
                );
            }
            Err(e) => failures.push(format!("{}: {e}", p.display())),
        }
    }
    eprintln!(
        "contract-bakes {} files, {} failed, {stale} baked with other algorithm tags than {BAKER_TAGS}",
        bakes.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:#?}");
}
