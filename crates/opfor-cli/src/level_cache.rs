//! The per-level cache of `port-bfbc1` (round ISK-2; design `INSTALL-STEP-KEYS-0` §2.2): `ledger\level-cache.json`.
//!
//! The port command holds the cache itself, so a port run by hand (a train script) uses and updates it as `install`
//! does. Each level's sub-steps are keyed on the **content** of their real inputs (the raw Xbox bundles, BFBC2's
//! files, the Havok template, the registered description, the shader donors) and on the **versions** of the stages
//! that write their output: xenolith's from the running `xenolith.exe`'s `contract` (`stage_versions`), opfor-cli's
//! own from [`OWN_STAGES`]. No path and no mtime is part of a key. A dirty or unknown build never gets the cheap key:
//! xenolith without `stage_versions` or with `build.clean` false, or an opfor-cli built from changed sources, is keyed
//! on its executable's SHA-256 instead.
//!
//! A sub-step is skipped only when its key matches the recorded one **and** every output it installed still hashes
//! (full SHA-256) to what was recorded at the end of the last port or install (`final`), so a hand edit, a restored
//! backup or any outside writer makes it run again. `--rebuild <era>[:<level>,...]` and `OPFOR_NO_STEP_CACHE=1` force
//! runs; `install --repair` forces every level.
//!
//! The in-place passes that rewrite a level's bundles after the port (in the port: `fn2-fix`, `refs-case`,
//! `era-tags`; in `install`: the BFBC1 loaders, navmesh injection, era parity, GM3 data, the MP navmeshes) are
//! versioned in [`OWN_STAGES`] and folded into every level key (the design's rule (a)): bumping one re-ports every
//! level. A pass may leave the keys only once a test shows it converges (`convergent`); none does yet.
#![deny(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use xenolith_ledger::sha256::Sha256;

/// The cache file's schema; a file with any other schema is ignored (everything runs once).
pub const SCHEMA: &str = "opfor-level-cache/1";
/// Set to `1` to disable every skip (the port and `install` run everything; records are still written).
pub const ENV_NO_CACHE: &str = "OPFOR_NO_STEP_CACHE";

/// One of opfor-cli's own output-producing stages: bumped by hand in the commit that changes what it writes
/// (`tests/data/own_stage_sources.lock` catches a source change without a bump; see the tripwire test below).
#[derive(Debug, Clone, Copy)]
pub struct OwnStage {
    pub id: &'static str,
    pub version: u32,
    /// Rewrites installed level bundles in place after the port: its version is in every level's key.
    pub in_place: bool,
    /// `pass(previous version's output) == pass(fresh port)`, proven by a test: then it leaves the level keys.
    pub convergent: bool,
    /// The files (relative to the crate) that implement it, for the source tripwire.
    #[allow(dead_code, reason = "read by the source tripwire test")]
    pub sources: &'static [&'static str],
}

const fn own(id: &'static str, version: u32, in_place: bool, sources: &'static [&'static str]) -> OwnStage {
    OwnStage {
        id,
        version,
        in_place,
        convergent: false,
        sources,
    }
}

const PORT_RS: &str = "src/port.rs";
const BFBC1_RS: &str = "src/games/bfbc1/bfbc1.rs";

/// opfor-cli's own stages (design §2.1). The first four write inside the port; the rest are in-place passes.
pub const OWN_STAGES: &[OwnStage] = &[
    // the shader-database strip and the registered description swapped into level-00
    own("bfbc1.port.strip", 1, false, &[PORT_RS, BFBC1_RS]),
    own("bfbc1.port.gamemode", 1, false, &["src/games/bfbc1/level_gamemode.rs"]),
    own("bfbc1.loader-ingame", 1, false, &[PORT_RS, BFBC1_RS, "src/dbxio.rs"]),
    own("bfbc1.streaming.filter", 1, false, &[PORT_RS, BFBC1_RS]),
    own("fn2-fix", 1, true, &["src/fn2_fix.rs", BFBC1_RS]),
    own("refs-case", 1, true, &["src/refs_case.rs", BFBC1_RS]),
    own("era-tags", 1, true, &["src/era_tags.rs", BFBC1_RS]),
    own(
        "bfbc1.ui-parity",
        1,
        true,
        &[BFBC1_RS, "src/games/bfbc1/bfbc1_fonts.rs"],
    ),
    own("bfbc1.movies", 1, true, &[BFBC1_RS]),
    own("bfbc1.mp-loaders", 1, true, &[BFBC1_RS]),
    own("navmesh-inject.bfbc1", 1, true, &[BFBC1_RS]),
    own(
        "era-parity.bfbc1",
        1,
        true,
        &[
            "src/era_parity.rs",
            "src/games/bfbc1/bfbc1_ui.rs",
            "src/era_kit_minimap.rs",
        ],
    ),
    own("gm3-data", 1, true, &["src/gm3_data.rs"]),
    own(
        "mp-navmeshes",
        1,
        true,
        &["src/games/bfbc2/stockmp_ai.rs", "src/suite_cli.rs"],
    ),
];

/// The xenolith stages `port-fbrb` runs for any BFBC1 bundle (ISK-1b: `apt.bigf` and `port.inline` included).
pub const PORT_FBRB_STAGES: &[&str] = &[
    "fbrb.container",
    "dbx.upgrade.bfbc1",
    "dbx.cutscene.bfbc1",
    "anim.tree",
    "texture.x360",
    "mesh",
    "havok.550",
    "terrain",
    "wave",
    "sound.template",
    "granny",
    "shaderdb.strip",
    "hpd.upgrade",
    "apt.bigf",
    "port.inline",
];
/// The xenolith stages after `port-fbrb` in a level's level-00 chain.
pub const CHAIN_STAGES: &[&str] = &[
    "fbrb.container",
    "register-level",
    "dedup.bfbc1",
    "shaders.bfbc1-level",
    "xenos.hlsl",
    "shaderdb.strip",
];
/// The xenolith stages of the streaming sounds bundle.
pub const STREAMING_STAGES: &[&str] = &["fbrb.container", "streaming.xma", "wave"];

// ---------------------------------------------------------------------------------------------------------------
// Hashing
// ---------------------------------------------------------------------------------------------------------------

/// Streams `size` bytes (all of them when None) of `r` into one SHA-256, a whole MiB per update.
///
/// `xenolith_ledger::sha256::Sha256::update` (at xenolith 99d36ad / b283e29) drops its buffered bytes when one call
/// does not complete a 64-byte block, so every update here but the last is a whole number of blocks: the buffer is
/// filled completely before it is hashed (a short `read` is not a short update).
fn sha_stream(r: &mut impl Read, size: Option<u64>, what: &Path) -> Result<String, String> {
    let mut s = Sha256::default();
    let mut buf = vec![0u8; 1 << 20];
    let mut left = size.unwrap_or(u64::MAX);
    loop {
        let want = usize::try_from(left.min(buf.len() as u64)).unwrap_or(buf.len());
        let mut got = 0;
        while got < want {
            let n = r
                .read(&mut buf[got..want])
                .map_err(|e| format!("read {}: {e}", what.display()))?;
            if n == 0 {
                break;
            }
            got += n;
        }
        s.update(&buf[..got]);
        left -= got as u64;
        if got < want || left == 0 {
            break;
        }
    }
    if size.is_some() && left != 0 {
        return Err(format!("{}: short read ({left} bytes missing)", what.display()));
    }
    Ok(s.hexdigest())
}

/// A file's SHA-256 (streamed, a MiB at a time).
///
/// # Errors
/// The file does not read.
pub fn sha_file(p: &Path) -> Result<String, String> {
    let mut f = fs::File::open(p).map_err(|e| format!("open {}: {e}", p.display()))?;
    sha_stream(&mut f, None, p)
}

/// SHA-256 of bytes.
#[must_use]
pub fn sha_bytes(b: &[u8]) -> String {
    xenolith_ledger::sha256::hex(b)
}

/// SHA-256 of `size` bytes at `offset` of `path` (an ISO entry).
///
/// # Errors
/// The file does not read.
pub fn sha_range(path: &Path, offset: u64, size: u64) -> Result<String, String> {
    let mut f = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    f.seek(SeekFrom::Start(offset))
        .map_err(|e| format!("seek {}: {e}", path.display()))?;
    sha_stream(&mut f, Some(size), path)
}

/// `len|mtime_ns` of a file, for the memo of immutable sources only (never part of a key).
fn stamp(p: &Path) -> Option<String> {
    let m = fs::metadata(p).ok()?;
    let ns = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Some(format!("{}|{ns}", m.len()))
}

/// A cache key: SHA-256 of the schema, a kind and sorted `name=value` lines (no paths, no mtimes).
#[derive(Debug, Clone, Default)]
pub struct Key {
    parts: BTreeMap<String, String>,
}

impl Key {
    #[must_use]
    pub fn new(kind: &str) -> Self {
        let mut k = Self::default();
        k.put("kind", kind);
        k
    }

    pub fn put(&mut self, name: &str, value: impl Into<String>) -> &mut Self {
        self.parts.insert(name.to_owned(), value.into());
        self
    }

    /// The key: the text hashed in one update (see [`sha_stream`] on the hasher's partial updates).
    #[must_use]
    pub fn finish(&self) -> String {
        let mut text = format!("{SCHEMA}\n");
        for (k, v) in &self.parts {
            text.push_str(k);
            text.push('=');
            text.push_str(v);
            text.push('\n');
        }
        sha_bytes(text.as_bytes())
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Stage versions
// ---------------------------------------------------------------------------------------------------------------

/// The stage versions a key is built from: xenolith's from its contract, opfor-cli's own from [`OWN_STAGES`], each
/// replaced by `exe:<sha256>` when its build is dirty, unknown or too old to report versions.
#[derive(Debug, Clone)]
pub struct Versions {
    xen: BTreeMap<String, u32>,
    /// `exe:<sha256 of xenolith.exe>` when the contract cannot be trusted (then used for every stage).
    xen_fallback: Option<String>,
    xen_exe: String,
    own_fallback: Option<String>,
    no_cutoff: BTreeSet<String>,
    /// One line for the log: where the versions came from.
    pub summary: String,
}

/// Whether this opfor-cli was built from clean, committed sources (`build.rs`).
#[must_use]
pub fn own_build_clean() -> bool {
    env!("OPFOR_GIT_CLEAN") == "1"
}

impl Versions {
    /// From a `xenolith contract` JSON (None: unreadable or no contract), the xenolith exe's SHA-256, whether
    /// opfor-cli's build is clean and its own exe's SHA-256.
    #[must_use]
    pub fn from_contract(contract: Option<&str>, xen_exe_sha: &str, own_clean: bool, own_exe_sha: &str) -> Self {
        let v: Option<serde_json::Value> = contract.and_then(|t| serde_json::from_str(t).ok());
        let mut xen = BTreeMap::new();
        let mut no_cutoff = BTreeSet::new();
        let mut why_not: Option<&str> = None;
        let mut rev = String::new();
        match &v {
            None => why_not = Some("no readable contract"),
            Some(c) => {
                if c.get("schema").and_then(|s| s.as_str()) != Some("xenolith-cli-contract/1") {
                    why_not = Some("unknown contract schema");
                } else if c.get("stage_schema").and_then(serde_json::Value::as_u64) != Some(1) {
                    why_not = Some("no stage_versions (an older xenolith)");
                } else if c.pointer("/build/clean").and_then(serde_json::Value::as_bool) != Some(true) {
                    why_not = Some("a dirty or unknown build");
                }
                if let Some(r) = c.pointer("/build/git_rev").and_then(|s| s.as_str()) {
                    rev = r.chars().take(12).collect();
                }
                if let Some(m) = c.get("stage_versions").and_then(|s| s.as_object()) {
                    for (k, n) in m {
                        if let Some(n) = n.as_u64().and_then(|n| u32::try_from(n).ok()) {
                            xen.insert(k.clone(), n);
                        }
                    }
                } else if why_not.is_none() {
                    why_not = Some("no stage_versions (an older xenolith)");
                }
                if let Some(a) = c.get("stage_no_early_cutoff").and_then(|s| s.as_array()) {
                    no_cutoff.extend(a.iter().filter_map(|s| s.as_str().map(str::to_owned)));
                }
            }
        }
        let xen_fallback = why_not.map(|_| format!("exe:{xen_exe_sha}"));
        let own_fallback = (!own_clean).then(|| format!("exe:{own_exe_sha}"));
        let summary = format!(
            "xenolith {}: {}; opfor-cli: {}",
            if rev.is_empty() { "?" } else { &rev },
            why_not.map_or_else(
                || format!("{} stage versions", xen.len()),
                |w| format!(
                    "{w}, keyed on its exe sha256 {}",
                    &xen_exe_sha[..12.min(xen_exe_sha.len())]
                )
            ),
            if own_clean {
                "clean build, own stage versions".to_owned()
            } else {
                format!(
                    "dirty or unknown build, keyed on its exe sha256 {}",
                    &own_exe_sha[..12.min(own_exe_sha.len())]
                )
            }
        );
        Self {
            xen,
            xen_fallback,
            xen_exe: xen_exe_sha.to_owned(),
            own_fallback,
            no_cutoff,
            summary,
        }
    }

    /// Runs `xenolith contract` and resolves the versions for this opfor-cli.
    ///
    /// # Errors
    /// `xenolith.exe` or opfor-cli's own exe does not hash.
    pub fn resolve(xenolith: &Path) -> Result<Self, String> {
        let contract = std::process::Command::new(xenolith)
            .arg("contract")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
        let xen_sha = sha_file(xenolith)?;
        let own_exe = std::env::current_exe().map_err(|e| format!("current exe: {e}"))?;
        let own_sha = sha_file(&own_exe)?;
        Ok(Self::from_contract(
            contract.as_deref(),
            &xen_sha,
            own_build_clean(),
            &own_sha,
        ))
    }

    /// xenolith stage `id`'s version (`v<n>`), or the exe hash when the contract is not trusted or lacks the stage.
    #[must_use]
    pub fn xen(&self, id: &str) -> String {
        if let Some(f) = &self.xen_fallback {
            return f.clone();
        }
        self.xen
            .get(id)
            .map_or_else(|| format!("exe:{}", self.xen_exe), |n| format!("v{n}"))
    }

    /// opfor-cli stage `id`'s version, or its exe hash on a dirty build.
    #[must_use]
    pub fn own(&self, id: &str) -> String {
        if let Some(f) = &self.own_fallback {
            return f.clone();
        }
        OWN_STAGES
            .iter()
            .find(|s| s.id == id)
            .map_or_else(|| format!("unknown:{id}"), |s| format!("v{}", s.version))
    }

    /// Puts xenolith stages `ids` into `key`.
    pub fn put_xen(&self, key: &mut Key, ids: &[&str]) {
        for id in ids {
            key.put(&format!("xen:{id}"), self.xen(id));
        }
    }

    /// Puts opfor-cli stages `ids` into `key`.
    pub fn put_own(&self, key: &mut Key, ids: &[&str]) {
        for id in ids {
            key.put(&format!("own:{id}"), self.own(id));
        }
    }

    /// Puts every in-place pass that is not convergent into `key` (rule (a)).
    pub fn put_post_passes(&self, key: &mut Key) {
        for s in OWN_STAGES.iter().filter(|s| s.in_place && !s.convergent) {
            key.put(&format!("post:{}", s.id), self.own(s.id));
        }
    }

    /// Whether the steps after stages `ids` may be skipped when their output hash is unchanged (none is listed in
    /// `stage_no_early_cutoff`, and the contract is trusted).
    #[must_use]
    pub fn early_cutoff(&self, ids: &[&str]) -> bool {
        self.xen_fallback.is_none() && !ids.iter().any(|id| self.no_cutoff.contains(*id))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The BFBC1 keys
// ---------------------------------------------------------------------------------------------------------------

/// `terrain-00` or `vo/en-00`: its raw bundle, `port-fbrb`'s stages and options, the in-place passes.
#[must_use]
pub fn bundle_key(v: &Versions, sub: &str, raw: &str) -> String {
    let mut k = Key::new("bfbc1.bundle");
    k.put("sub", sub)
        .put("raw", raw)
        .put("game", "bfbc1")
        .put("platform", "x360");
    v.put_xen(&mut k, PORT_FBRB_STAGES);
    v.put_post_passes(&mut k);
    k.finish()
}

/// level-00's `port-fbrb` step: the raw level, BFBC2's exe (Havok), the Havok template, `port-fbrb`'s stages.
#[must_use]
pub fn port_key(v: &Versions, raw: &str, bfbc2_exe: &str, havok_template: &str) -> String {
    let mut k = Key::new("bfbc1.level-00.port");
    k.put("raw", raw)
        .put("bfbc2_exe", bfbc2_exe)
        .put("havok_template", havok_template);
    v.put_xen(&mut k, PORT_FBRB_STAGES);
    k.finish()
}

/// The inputs of a level's group (level-00 after `port-fbrb`, the ui bundles, loader/ingame) other than the
/// `port-fbrb` output, the registered description and the shader donors.
#[derive(Debug, Clone, Default)]
pub struct GroupInputs {
    pub level: String,
    /// The `*_common` bundle level-00 is deduplicated against.
    pub common: String,
    /// BFBC2's files the shader and loader steps read, `(name, sha256 or "missing")`.
    pub shared: Vec<(String, String)>,
    /// The level's raw ui bundles, `(name, sha256 or "none")`.
    pub ui_raw: Vec<(String, String)>,
}

/// The group's key from the `port-fbrb` output hash, the registered description and the shader donors' id.
#[must_use]
pub fn group_key(v: &Versions, g: &GroupInputs, port_out: &str, desc: Option<&[u8]>, donors: &str) -> String {
    let mut k = Key::new("bfbc1.level-00.group");
    k.put("level", g.level.as_str())
        .put("port_out", port_out)
        .put("desc", desc.map_or_else(|| "none".to_owned(), sha_bytes))
        .put("common", g.common.as_str())
        .put("shader_donors", donors);
    for (n, h) in g.shared.iter().chain(&g.ui_raw) {
        k.put(n, h.as_str());
    }
    v.put_xen(&mut k, PORT_FBRB_STAGES);
    v.put_xen(&mut k, CHAIN_STAGES);
    v.put_own(
        &mut k,
        &["bfbc1.port.strip", "bfbc1.port.gamemode", "bfbc1.loader-ingame"],
    );
    v.put_post_passes(&mut k);
    k.finish()
}

/// The streaming bundle: the raw streams and every level's raw wave bundles `(name, sha256)`.
#[must_use]
pub fn streaming_key(v: &Versions, raw: &str, waves: &[(String, String)]) -> String {
    let mut k = Key::new("bfbc1.streaming");
    k.put("raw", raw);
    for (n, h) in waves {
        k.put(&format!("wave:{n}"), h.as_str());
    }
    v.put_xen(&mut k, STREAMING_STAGES);
    v.put_own(&mut k, &["bfbc1.streaming.filter"]);
    v.put_post_passes(&mut k);
    k.finish()
}

// ---------------------------------------------------------------------------------------------------------------
// Forced runs
// ---------------------------------------------------------------------------------------------------------------

/// What `--rebuild` and `OPFOR_NO_STEP_CACHE` force for one era.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Force {
    pub all: bool,
    pub items: BTreeSet<String>,
}

/// The era names `--rebuild` takes.
const ERAS: &[&str] = &["vietnam", "bfbc1", "bf1943", "bf1943plus", "onslaught"];

impl Force {
    /// `--rebuild` values (`all`, `<era>` or `<era>:<item>,...`; the flag may repeat) for `era`.
    ///
    /// # Errors
    /// An unknown era or an empty item list.
    pub fn parse(values: &[String], era: &str) -> Result<Self, String> {
        let mut f = Self::default();
        for v in values {
            let v = v.trim().to_ascii_lowercase();
            let (e, items) = match v.split_once(':') {
                Some((e, i)) => (e.trim().to_owned(), Some(i.to_owned())),
                None => (v.clone(), None),
            };
            if e == "all" && items.is_none() {
                f.all = true;
                continue;
            }
            if !ERAS.contains(&e.as_str()) {
                return Err(format!(
                    "--rebuild: unknown era `{e}` (expected all or {}[:<level>,...])",
                    ERAS.join("|")
                ));
            }
            if e != era {
                continue;
            }
            match items {
                None => f.all = true,
                Some(i) => {
                    let list: Vec<String> = i
                        .split(',')
                        .map(|s| s.trim().to_owned())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if list.is_empty() {
                        return Err(format!("--rebuild {e}: no level named after the colon"));
                    }
                    f.items.extend(list);
                }
            }
        }
        Ok(f)
    }

    /// `--rebuild` from `args` plus `OPFOR_NO_STEP_CACHE=1` (forces everything).
    ///
    /// # Errors
    /// As [`Force::parse`].
    pub fn from_args(args: &[String], era: &str) -> Result<Self, String> {
        let mut f = Self::parse(&rebuild_values(args), era)?;
        if no_cache_env() {
            f.all = true;
        }
        Ok(f)
    }

    #[must_use]
    pub fn hits(&self, item: &str) -> bool {
        self.all || self.items.contains(&item.to_ascii_lowercase())
    }
}

/// Every `--rebuild <value>` in `args`.
#[must_use]
pub fn rebuild_values(args: &[String]) -> Vec<String> {
    args.windows(2)
        .filter(|w| w[0] == "--rebuild")
        .map(|w| w[1].clone())
        .collect()
}

/// `OPFOR_NO_STEP_CACHE=1`.
#[must_use]
pub fn no_cache_env() -> bool {
    std::env::var(ENV_NO_CACHE).is_ok_and(|v| v.trim() == "1")
}

// ---------------------------------------------------------------------------------------------------------------
// The cache file
// ---------------------------------------------------------------------------------------------------------------

/// One sub-step's record.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SubRec {
    /// The key it ran with.
    pub key: String,
    /// Installed outputs (module-relative, `/`) and their final SHA-256 (after the port's and install's passes).
    #[serde(default)]
    pub outputs: BTreeMap<String, String>,
    /// The level-00 chain: the key of its `port-fbrb` step and that step's output hash (early cutoff).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port_out_sha256: Option<String>,
    /// The level-00 chain: the SHA-256 of the level's description in `cache\startup-00.fbrb` at the end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desc_sha256: Option<String>,
    /// The outputs' hashes are their state after the port's in-place passes (false between a sub-step and the end of
    /// its port run: a skipped but unsettled output still goes through the passes).
    #[serde(default)]
    pub settled: bool,
    /// Milliseconds of each part, the last time it ran.
    #[serde(default)]
    pub timings_ms: BTreeMap<String, u64>,
}

/// `ledger\level-cache.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LevelCache {
    pub schema: String,
    /// Per era, per level, per sub-step.
    #[serde(default)]
    pub eras: BTreeMap<String, BTreeMap<String, BTreeMap<String, SubRec>>>,
    /// Hashes of immutable sources by `<path>|<len>|<mtime_ns>` (the disc image's entries, BFBC2's files), so they
    /// are read once; a memo, never a key.
    #[serde(default)]
    pub memo: BTreeMap<String, String>,
}

impl LevelCache {
    #[must_use]
    pub fn path(opfor: &Path) -> PathBuf {
        opfor.join("ledger").join("level-cache.json")
    }

    /// The cache, or an empty one when the file is missing, unreadable or of another schema.
    #[must_use]
    pub fn load(opfor: &Path) -> Self {
        fs::read_to_string(Self::path(opfor))
            .ok()
            .and_then(|t| serde_json::from_str::<Self>(&t).ok())
            .filter(|c| c.schema == SCHEMA)
            .unwrap_or_else(|| Self {
                schema: SCHEMA.to_owned(),
                ..Self::default()
            })
    }

    /// Writes the cache atomically.
    ///
    /// # Errors
    /// The ledger folder or the file cannot be written.
    pub fn save(&self, opfor: &Path) -> Result<(), String> {
        let p = Self::path(opfor);
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
        }
        let mut c = self.clone();
        c.schema = SCHEMA.to_owned();
        let text = serde_json::to_string_pretty(&c).map_err(|e| e.to_string())? + "\n";
        xenolith_ledger::atomic::write(&p, &[text.as_bytes()]).map_err(|e| format!("write {}: {e}", p.display()))
    }

    #[must_use]
    pub fn sub(&self, era: &str, level: &str, sub: &str) -> Option<&SubRec> {
        self.eras.get(era)?.get(level)?.get(sub)
    }

    pub fn set_sub(&mut self, era: &str, level: &str, sub: &str, rec: SubRec) {
        self.eras
            .entry(era.to_owned())
            .or_default()
            .entry(level.to_owned())
            .or_default()
            .insert(sub.to_owned(), rec);
    }

    pub fn remove_sub(&mut self, era: &str, level: &str, sub: &str) {
        if let Some(l) = self.eras.get_mut(era).and_then(|e| e.get_mut(level)) {
            l.remove(sub);
        }
    }

    /// A file's SHA-256 through the memo (for immutable sources: BFBC2's files, the shader donors).
    ///
    /// # Errors
    /// The file does not read.
    pub fn memo_file(&mut self, p: &Path) -> Result<String, String> {
        let Some(st) = stamp(p) else {
            return Ok("missing".to_owned());
        };
        let id = format!("{}|{st}", p.display().to_string().to_ascii_lowercase());
        if let Some(h) = self.memo.get(&id) {
            return Ok(h.clone());
        }
        let h = sha_file(p)?;
        self.memo_insert(&id, h.clone());
        Ok(h)
    }

    /// An ISO entry's SHA-256 through the memo.
    ///
    /// # Errors
    /// The image does not read.
    pub fn memo_range(&mut self, iso: &Path, offset: u64, size: u64) -> Result<String, String> {
        let st = stamp(iso).ok_or_else(|| format!("missing {}", iso.display()))?;
        let id = format!(
            "{}|{st}|{offset}+{size}",
            iso.display().to_string().to_ascii_lowercase()
        );
        if let Some(h) = self.memo.get(&id) {
            return Ok(h.clone());
        }
        let h = sha_range(iso, offset, size)?;
        self.memo_insert(&id, h.clone());
        Ok(h)
    }

    /// Inserts a memo entry, dropping the same source's entries under an older stamp.
    fn memo_insert(&mut self, id: &str, h: String) {
        // `<path>|<len>|<mtime_ns>[|<offset>+<size>]`: the same source (path and entry) under another stamp goes
        let source = |k: &str| {
            let p: Vec<&str> = k.split('|').collect();
            (
                p.first().copied().unwrap_or_default().to_owned(),
                p.get(3).copied().unwrap_or_default().to_owned(),
            )
        };
        let me = source(id);
        self.memo.retain(|k, _| source(k) != me);
        self.memo.insert(id.to_owned(), h);
    }
}

/// The record name of a module's own items (the streaming bundle) beside its levels.
pub const MODULE_ITEM: &str = "_module";

/// `module` joined with a `/`-separated relative path.
#[must_use]
pub fn under(module: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .filter(|s| !s.is_empty())
        .fold(module.to_path_buf(), |p, s| p.join(s))
}

/// Whether every recorded output of `rec` under `module` exists and hashes to its recorded final SHA-256 (an empty
/// record never matches).
#[must_use]
pub fn finals_ok(rec: &SubRec, module: &Path) -> bool {
    !rec.outputs.is_empty()
        && rec
            .outputs
            .iter()
            .all(|(rel, sha)| sha_file(&under(module, rel)).is_ok_and(|h| &h == sha))
}

/// The SHA-256 of each existing file of `rels` under `module` (missing ones left out).
///
/// # Errors
/// A file that exists but does not read.
pub fn hash_outputs(module: &Path, rels: &[String]) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    for r in rels {
        let p = under(module, r);
        if p.is_file() {
            out.insert(r.clone(), sha_file(&p)?);
        }
    }
    Ok(out)
}

/// The SHA-256 of `levels/<level>_description.dbx` in the startup bundle, if it is there.
#[must_use]
pub fn desc_sha(startup: &Path, level: &str) -> Option<String> {
    let (_, entries) = crate::bfbc1::read_fbrb(startup).ok()?;
    let want = format!("levels/{level}_description.dbx");
    entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case(&want))
        .map(|e| sha_bytes(&e.data))
}

/// The SHA-256 of every `levels/<level>_description.dbx` in the startup bundle, read once.
#[must_use]
pub fn desc_shas(startup: &Path) -> BTreeMap<String, String> {
    let Ok((_, entries)) = crate::bfbc1::read_fbrb(startup) else {
        return BTreeMap::new();
    };
    entries
        .iter()
        .filter_map(|e| {
            let l = e.name.to_ascii_lowercase();
            l.strip_prefix("levels/")
                .and_then(|r| r.strip_suffix("_description.dbx"))
                .map(|lv| (lv.to_owned(), sha_bytes(&e.data)))
        })
        .collect()
}

/// The BFBC1 sub-steps a level's installed state is made of.
pub const BFBC1_SUBS: &[&str] = &["terrain", "vo", "group"];

/// The BFBC1 levels whose installed bundles and description are exactly as recorded (before `install` runs its
/// in-place passes; see [`refresh_finals`]).
#[must_use]
pub fn verified_bfbc1_levels(opfor: &Path) -> BTreeSet<String> {
    let cache = LevelCache::load(opfor);
    let module = opfor.join("modules").join("bfbc1");
    let descs = desc_shas(&opfor.join("cache").join("startup-00.fbrb"));
    let mut ok = BTreeSet::new();
    let Some(levels) = cache.eras.get("bfbc1") else {
        return ok;
    };
    for (lv, subs) in levels {
        let Some(group) = subs.get("group") else { continue };
        let desc_ok = group.desc_sha256.as_ref() == descs.get(lv);
        if desc_ok && subs.values().all(|r| r.settled && finals_ok(r, &module)) {
            ok.insert(lv.clone());
        }
    }
    ok
}

/// After a successful `install`: records the final state of `levels` (their outputs' hashes and descriptions) so the
/// in-place passes `install` ran after the port are part of what the next port compares against. Only levels known
/// current at the start of the install or ported during it are passed here; any other level stays as recorded and is
/// ported again next time.
///
/// # Errors
/// The cache or an output cannot be read or written.
pub fn refresh_finals(opfor: &Path, levels: &BTreeSet<String>) -> Result<usize, String> {
    if levels.is_empty() {
        return Ok(0);
    }
    let mut cache = LevelCache::load(opfor);
    let module = opfor.join("modules").join("bfbc1");
    let descs = desc_shas(&opfor.join("cache").join("startup-00.fbrb"));
    let mut n = 0;
    if let Some(era) = cache.eras.get_mut("bfbc1") {
        for lv in levels {
            let Some(subs) = era.get_mut(lv) else { continue };
            // a level whose registration is gone from the startup bundle is not current: leave it to the next port
            if subs.get("group").is_some_and(|g| g.desc_sha256.is_some()) && !descs.contains_key(lv) {
                continue;
            }
            for (name, rec) in subs.iter_mut() {
                let rels: Vec<String> = rec.outputs.keys().cloned().collect();
                rec.outputs = hash_outputs(&module, &rels)?;
                if name == "group" {
                    rec.desc_sha256 = descs.get(lv).cloned();
                }
            }
            n += 1;
        }
    }
    cache.save(opfor)?;
    Ok(n)
}

#[cfg(test)]
#[path = "level_cache_tests.rs"]
mod tests;
