//! Headless Project OPFOR step-graph installer (`SETUP-G1`):
//! - Explicit DAG of install steps with topological execution and dependency validation.
//! - Per-step SHA-256 input-hash cache (`ledger/step-cache.json`, written atomically via `xenolith-ledger`).
//! - `xenolith-ledger` (`opfor-ledger/1`) ownership for repair, per-era opt-out, crash recovery, and uninstall.
//! - Headless CLI entrypoint: `opfor-cli install [...]` (called directly or by `Setup.exe`).
#![deny(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use opfor_vfs::ModeId;
use xenolith_ledger::ledger::Ledger;

use crate::bfbc1::flag_val;
use crate::preflight::{Level, PreflightOpts, run_preflight};
use crate::setup_bootstrap::render_mode_manifest;

const CACHE_SCHEMA: &str = "opfor-step-cache/1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EraScope {
    Core,
    Vietnam,
    Bfbc1,
    Bf1943,
    Onslaught,
}

impl EraScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Vietnam => "vietnam",
            Self::Bfbc1 => "bfbc1",
            Self::Bf1943 => "bf1943",
            Self::Onslaught => "onslaught",
        }
    }

    pub fn ledger_owner(self) -> &'static str {
        match self {
            Self::Core => "opfor:core",
            Self::Vietnam => "opfor:vietnam",
            Self::Bfbc1 => "opfor:bfbc1",
            Self::Bf1943 => "opfor:bf1943",
            Self::Onslaught => "opfor:onslaught",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepAction {
    Run,
    SkipCached,
    SkipOptOut,
    SkipNoSource,
}

impl StepAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Run => "RUN",
            Self::SkipCached => "SKIP (cached)",
            Self::SkipOptOut => "OPT-OUT",
            Self::SkipNoSource => "SKIP (no source)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct StepSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub era: EraScope,
    pub deps: &'static [&'static str],
}

/// Canonical ordered install DAG (every dependency appears strictly before its dependents).
pub const INSTALL_GRAPH: &[StepSpec] = &[
    StepSpec {
        id: "preflight",
        label: "Preflight validation (BFBC2, tools, sources, disk/RAM)",
        era: EraScope::Core,
        deps: &[],
    },
    StepSpec {
        id: "stage-engine",
        label: "Stage stock BFBC2 runtime & OPFOREngine.exe",
        era: EraScope::Core,
        deps: &["preflight"],
    },
    StepSpec {
        id: "write-manifests",
        label: "Write per-era module manifests (via install ledger)",
        era: EraScope::Core,
        deps: &["stage-engine"],
    },
    StepSpec {
        id: "bootstrap-cache",
        label: "Seed cache/ overlay files from engine/",
        era: EraScope::Core,
        deps: &["stage-engine"],
    },
    StepSpec {
        id: "input-maps",
        label: "Build per-user input map bases (pad layouts, HOST-02)",
        era: EraScope::Core,
        deps: &["stage-engine"],
    },
    StepSpec {
        id: "build-hub",
        label: "Build Hub chrome & layout",
        era: EraScope::Core,
        deps: &["stage-engine"],
    },
    StepSpec {
        id: "bfbc2-menus",
        label: "Patch BFBC2 & Vietnam offline menus (B9)",
        era: EraScope::Core,
        deps: &["stage-engine", "write-manifests"],
    },
    StepSpec {
        id: "bfbc1-port",
        label: "Port BFBC1 levels & streaming sounds",
        era: EraScope::Bfbc1,
        deps: &["bootstrap-cache", "write-manifests"],
    },
    StepSpec {
        id: "bfbc1-ui-parity",
        label: "Build BFBC1 fonts, localization & HUD bundles",
        era: EraScope::Bfbc1,
        deps: &["bfbc1-port"],
    },
    StepSpec {
        id: "bfbc1-mainmenu",
        label: "Port BFBC1 mainmenu & Gunrack shaders",
        era: EraScope::Bfbc1,
        deps: &["bfbc1-port"],
    },
    StepSpec {
        id: "bfbc1-movies",
        label: "Extract BFBC1 campaign movies & wire SP loaders",
        era: EraScope::Bfbc1,
        deps: &["bfbc1-port"],
    },
    StepSpec {
        id: "bfbc1-cutscenes",
        label: "Convert & stage BFBC1 cutscene async bundles",
        era: EraScope::Bfbc1,
        deps: &["bfbc1-port"],
    },
    StepSpec {
        id: "bfbc1-mp-loaders",
        label: "Wire BFBC1 MP loading screens",
        era: EraScope::Bfbc1,
        deps: &["bfbc1-port"],
    },
    StepSpec {
        id: "bfbc1-navmeshes",
        label: "Upgrade BFBC1 navmeshes & inject SectorOffsets",
        era: EraScope::Bfbc1,
        deps: &["bfbc1-port"],
    },
    StepSpec {
        id: "bf1943-port",
        label: "Port BF1943 XBLA bundles, fonts, native menu & shaders",
        era: EraScope::Bf1943,
        deps: &["bootstrap-cache", "write-manifests"],
    },
    StepSpec {
        id: "bf1943-era-parity",
        label: "Apply BF1943 UI/input parity & ww2_common overlay",
        era: EraScope::Bf1943,
        deps: &["bf1943-port"],
    },
    // `era-tags --era bf1943` rewrites the shared startup bundles; `bfbc1-era-ui` (inside `bfbc1-era-parity`) builds its
    // output from them, so it must run after this step or its output goes stale (SETUP-07).
    StepSpec {
        id: "era-tags-bf1943",
        label: "Stamp BF1943 era tags & kit set (era-tags --era bf1943)",
        era: EraScope::Bf1943,
        deps: &["bf1943-port"],
    },
    StepSpec {
        id: "bfbc1-era-parity",
        label: "Apply BFBC1 UI/input parity & loop guards (bfbc1-era-ui, after era-tags)",
        era: EraScope::Bfbc1,
        deps: &["bfbc1-ui-parity", "bfbc1-mainmenu", "era-tags-bf1943"],
    },
    StepSpec {
        id: "onslaught-port",
        label: "Port console Onslaught levels & Mark V native shaders (SETUP-ONS1)",
        era: EraScope::Onslaught,
        deps: &["bootstrap-cache", "write-manifests"],
    },
    // gm3-data adds the GM3 entries to the bundles; era-ui-input-parity (both eras) rewrites those files and drops
    // them, so it must run after every era-ui-input-parity step (SETUP-08).
    StepSpec {
        id: "gm3-data",
        label: "Add GM3 data & clean level licences (gm3-data, after era-ui-input-parity)",
        era: EraScope::Core,
        deps: &["bfbc1-era-parity", "bf1943-era-parity", "era-tags-bf1943"],
    },
    // every console module's movies must draw their static text: checked once the last step that writes them is done
    // (APT-REPORT-01; a movie converted by a xenolith without BF43-FIX-10 crashes the game when it draws its text)
    StepSpec {
        id: "console-movies",
        label: "Check every console movie's static text (BFBC1, BF1943, Onslaught)",
        era: EraScope::Core,
        deps: &[
            "bfbc1-era-parity",
            "bf1943-era-parity",
            "onslaught-port",
            "gm3-data",
        ],
    },
    StepSpec {
        id: "sync-cache",
        label: "Merge cache/package.mft & strip shared tombstones",
        era: EraScope::Core,
        deps: &[
            "write-manifests",
            "bootstrap-cache",
            "build-hub",
            "bfbc2-menus",
            "bfbc1-movies",
            "bfbc1-cutscenes",
            "bfbc1-mp-loaders",
            "bfbc1-navmeshes",
            "bfbc1-era-parity",
            "bf1943-era-parity",
            "era-tags-bf1943",
            "onslaught-port",
            "gm3-data",
            "console-movies",
        ],
    },
    StepSpec {
        id: "bf1943-navmeshes",
        label: "Build & wire BF1943 navmeshes, PathfindingTypes & SectorOffsets",
        era: EraScope::Bf1943,
        deps: &["sync-cache", "bf1943-port"],
    },
    StepSpec {
        id: "mp-navmeshes",
        label: "Build MP infantry & vehicle navmeshes via k-navbuild (NAV-SETUP1)",
        era: EraScope::Core,
        deps: &["sync-cache"],
    },
    StepSpec {
        id: "mp-bots",
        label: "Author Stock-MP bot AI overlays for MP levels (BOT-SETUP1)",
        era: EraScope::Core,
        deps: &["mp-navmeshes"],
    },
    StepSpec {
        id: "causeway-navmeshes",
        label: "Bake causeway navmeshes (.cwnav) for every MP level of the installed eras (NAV-CONSOLE-01)",
        era: EraScope::Core,
        deps: &["mp-navmeshes", "bf1943-navmeshes"],
    },
];

#[derive(Debug, Clone)]
pub struct InstallOpts {
    pub bfbc2: PathBuf,
    pub opfor: PathBuf,
    pub host: Option<PathBuf>,
    pub bfbc1_iso: Option<PathBuf>,
    pub bf1943_xbla: Option<PathBuf>,
    pub onslaught_dir: Option<PathBuf>,
    pub bfbc1_mode: String,
    pub ww2_weapon_shaders: String,
    pub enable_vietnam: bool,
    pub enable_bfbc1: bool,
    pub enable_bf1943: bool,
    pub enable_onslaught: bool,
    /// `--bf1943-kitset bf1943-vanilla|bf1943-pacific` (BF43-SETUP-03): BF1943's kit set. Without the flag, the one
    /// the install records (`modules/bf1943/manifest.toml`), else Vanilla. Written into the BF1943 manifest through
    /// the ledger (`write-manifests`) and into the BF1943 levels, ingame bundles and manifest by `era-tags`
    /// (`sync-cache`).
    pub bf1943_kit_set: String,
    /// `--only <era,...>` (round PORT-FRESH1): re-port these eras into an existing install and leave the rest alone.
    /// Empty: every step. Otherwise only the listed eras' steps run, plus `preflight`, `sync-cache` and, with `bfbc1`,
    /// `mp-navmeshes` for BFBC1's MP levels (it wires their navmeshes into the re-ported level bundles); the core
    /// staging steps and the other eras are skipped, so manifests, menus and other modules stay as they are.
    pub only: Vec<EraScope>,
    pub repair: bool,
    pub dry_run: bool,
    pub json: bool,
}

/// Whether a step's outputs are current (round CONC-ALL): `causeway-navmeshes` is not while any `.cwnav` in the
/// install is a stale bake (no `CONC`), so an install or repair bakes those again; every other step is.
fn outputs_current(step: &str, opfor: &Path) -> bool {
    step != "causeway-navmeshes" || crate::suite_cli::stale_cwnavs(opfor).is_empty()
}

/// Whether `--only` leaves `step` out (see [`InstallOpts::only`]).
fn only_skips(step: &StepSpec, only: &[EraScope]) -> bool {
    if only.is_empty() {
        return false;
    }
    match step.era {
        EraScope::Core => match step.id {
            "preflight" | "gm3-data" | "console-movies" | "sync-cache" => false,
            "mp-navmeshes" => !only.contains(&EraScope::Bfbc1),
            // a re-ported era's levels get their bakes again (round NAV-BAKE)
            "causeway-navmeshes" => !only
                .iter()
                .any(|e| matches!(e, EraScope::Vietnam | EraScope::Bfbc1 | EraScope::Bf1943)),
            _ => true,
        },
        era => !only.contains(&era),
    }
}

/// `--only bfbc1,bf1943`: the era names of [`EraScope`] other than `core`.
fn parse_only(v: &str) -> Result<Vec<EraScope>, String> {
    let mut out = Vec::new();
    for name in v.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let era = match name.to_ascii_lowercase().as_str() {
            "vietnam" => EraScope::Vietnam,
            "bfbc1" => EraScope::Bfbc1,
            "bf1943" => EraScope::Bf1943,
            "onslaught" => EraScope::Onslaught,
            other => {
                return Err(format!(
                    "--only: unknown era `{other}` (expected vietnam|bfbc1|bf1943|onslaught)"
                ));
            }
        };
        if !out.contains(&era) {
            out.push(era);
        }
    }
    if out.is_empty() {
        return Err("--only needs at least one era".into());
    }
    Ok(out)
}

/// `--bf1943-kitset`: one of [`opfor_vfs::kitsets::BF1943_KIT_SETS`]; without it, the installed one.
fn parse_kit_set(v: Option<String>, opfor: &Path) -> Result<String, String> {
    match v {
        None => Ok(opfor_vfs::kitsets::installed_bf1943(opfor).to_string()),
        Some(v) => opfor_vfs::kitsets::BF1943_KIT_SETS
            .into_iter()
            .find(|k| k.eq_ignore_ascii_case(v.trim()))
            .map(str::to_string)
            .ok_or_else(|| {
                format!(
                    "--bf1943-kitset: unknown kit set `{v}` (expected {})",
                    opfor_vfs::kitsets::BF1943_KIT_SETS.join(" or ")
                )
            }),
    }
}

#[derive(Debug, Clone)]
pub struct PlannedStep {
    pub spec: StepSpec,
    pub action: StepAction,
    pub input_hash: String,
}

/// Persistent per-step input-hash cache (`ledger/step-cache.json`).
#[derive(Debug, Clone, Default)]
pub struct StepCache {
    pub entries: BTreeMap<String, String>,
}

impl StepCache {
    pub fn path(opfor: &Path) -> PathBuf {
        opfor.join("ledger").join("step-cache.json")
    }

    pub fn load(opfor: &Path) -> Self {
        let p = Self::path(opfor);
        let Ok(text) = fs::read_to_string(&p) else {
            return Self::default();
        };
        let mut entries = BTreeMap::new();
        for line in text.lines() {
            let trimmed = line.trim().trim_end_matches(',');
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = unquote_json(k.trim());
                let val = unquote_json(v.trim());
                if !key.is_empty() && key != "schema" && !val.is_empty() {
                    entries.insert(key, val);
                }
            }
        }
        Self { entries }
    }

    pub fn save(&self, opfor: &Path) -> Result<(), String> {
        let p = Self::path(opfor);
        if let Some(dir) = p.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
        }
        let mut out = String::from("{\n");
        out.push_str(&format!("  \"schema\": \"{CACHE_SCHEMA}\""));
        for (k, v) in &self.entries {
            out.push_str(&format!(
                ",\n  \"{}\": \"{}\"",
                escape_json(k),
                escape_json(v)
            ));
        }
        out.push_str("\n}\n");
        xenolith_ledger::atomic::write(&p, &[out.as_bytes()])
            .map_err(|e| format!("write {}: {e}", p.display()))
    }

    pub fn clear_era(&mut self, era: EraScope) {
        for spec in INSTALL_GRAPH {
            if spec.era == era {
                self.entries.remove(spec.id);
            }
        }
        self.entries.remove("gm3-data");
        self.entries.remove("sync-cache");
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn unquote_json(s: &str) -> String {
    let Some(inner) = s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) else {
        return String::new();
    };
    inner.replace("\\\"", "\"").replace("\\\\", "\\")
}

/// Fast file fingerprint (`path|len|mtime_secs`) for input-hash caching without hashing multi-GB ISOs.
fn fingerprint_path(p: &Path) -> String {
    match fs::metadata(p) {
        Ok(m) => {
            let secs = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            format!("{}|{}|{}", p.display(), m.len(), secs)
        }
        Err(_) => format!("{}|missing", p.display()),
    }
}

/// Post-install check (SETUP-07): the per-user input map bases (`cache\input\base`) must exist, or no pad binding is
/// written and the soldier never moves. Returns the missing files' names.
pub fn missing_input_bases(opfor: &Path) -> Vec<String> {
    let base = crate::input_maps::base_dir(opfor);
    opfor_vfs::inputmap::USER_MAPS
        .iter()
        .map(|m| format!("{m}.dbx"))
        .filter(|f| !base.join(f).is_file())
        .collect()
}

/// Validate that [`INSTALL_GRAPH`] is a valid topological DAG (every dep exists and precedes its dependent).
pub fn validate_graph() -> Result<(), String> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for step in INSTALL_GRAPH {
        for &dep in step.deps {
            if !seen.contains(dep) {
                return Err(format!(
                    "step `{}` depends on `{dep}` which is not earlier in INSTALL_GRAPH",
                    step.id
                ));
            }
        }
        if !seen.insert(step.id) {
            return Err(format!("duplicate step `{}` in INSTALL_GRAPH", step.id));
        }
    }
    Ok(())
}

/// Compute the deterministic input hash and expected output paths for a step.
fn step_hash_and_outputs(step: &StepSpec, opts: &InstallOpts) -> (String, Vec<PathBuf>) {
    let xenolith = opts.opfor.join("utility").join("xenolith.exe");
    let mut material = format!("{CACHE_SCHEMA}|step={}|", step.id);
    material.push_str(&fingerprint_path(&xenolith));
    material.push('|');
    if let Ok(cli_exe) = std::env::current_exe() {
        material.push_str(&fingerprint_path(&cli_exe));
        material.push('|');
    }

    let mut outputs: Vec<PathBuf> = Vec::new();
    match step.id {
        "preflight" => {
            material.push_str(&fingerprint_path(&opts.bfbc2.join("BFBC2Game.exe")));
        }
        "stage-engine" => {
            material.push_str(&fingerprint_path(&opts.bfbc2.join("BFBC2Game.exe")));
            if let Some(ref h) = opts.host {
                material.push('|');
                material.push_str(&fingerprint_path(h));
            }
            outputs.push(opts.opfor.join("engine").join("frostbite.bin"));
            outputs.push(
                opts.opfor
                    .join("engine")
                    .join("Dist")
                    .join("win32")
                    .join("package.mft"),
            );
        }
        "write-manifests" => {
            material.push_str(&format!(
                "vietnam={}|bfbc1={}|bf1943={}|onslaught={}|kitset={}",
                opts.enable_vietnam,
                opts.enable_bfbc1,
                opts.enable_bf1943,
                opts.enable_onslaught,
                opts.bf1943_kit_set
            ));
            for m in ModeId::HUB_ORDER {
                let slug = opfor_vfs::ModeTable::new(0x0F).spec(m).slug;
                outputs.push(opts.opfor.join("modules").join(slug).join("manifest.toml"));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("onslaught")
                    .join("manifest.toml"),
            );
        }
        "input-maps" => {
            for p in [
                opts.opfor
                    .join("engine")
                    .join("Package")
                    .join("async")
                    .join("startup-00.fbrb"),
                opts.opfor
                    .join("engine")
                    .join("Dist")
                    .join("win32")
                    .join("async")
                    .join("startup-00.fbrb"),
            ] {
                material.push_str(&fingerprint_path(&p));
                material.push('|');
            }
            let base = crate::input_maps::base_dir(&opts.opfor);
            for m in opfor_vfs::inputmap::USER_MAPS {
                outputs.push(base.join(format!("{m}.dbx")));
            }
        }
        "bootstrap-cache" => {
            material.push_str(&fingerprint_path(
                &opts
                    .opfor
                    .join("engine")
                    .join("Package")
                    .join("async")
                    .join("startup-00.fbrb"),
            ));
            outputs.push(opts.opfor.join("cache").join("startup-00.fbrb"));
            outputs.push(opts.opfor.join("cache").join("build_overlay-00.fbrb"));
            outputs.push(opts.opfor.join("cache").join("bundleManifest"));
            outputs.push(opts.opfor.join("cache").join("overlay-00.fbrb"));
        }
        "build-hub" => {
            outputs.push(opts.opfor.join("modules").join("hub").join("layout.toml"));
        }
        "bfbc2-menus" => {
            material.push_str(&format!("vietnam={}|", opts.enable_vietnam));
            material.push_str(&fingerprint_path(
                &opts
                    .opfor
                    .join("engine")
                    .join("Package")
                    .join("menu")
                    .join("main")
                    .join("mainmenu-00.fbrb"),
            ));
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc2")
                    .join("menu")
                    .join("main")
                    .join("mainmenu-00.fbrb"),
            );
            if opts.enable_vietnam {
                outputs.push(
                    opts.opfor
                        .join("modules")
                        .join("vietnam")
                        .join("menu")
                        .join("main")
                        .join("mainmenu-00.fbrb"),
                );
            }
        }
        "bfbc1-port" => {
            material.push_str(&format!("mode={}|", opts.bfbc1_mode));
            if let Some(ref iso) = opts.bfbc1_iso {
                material.push_str(&fingerprint_path(iso));
            }
            for lv in crate::port::bfbc1_levels_for_mode(&opts.bfbc1_mode, "") {
                outputs.push(
                    opts.opfor
                        .join("modules")
                        .join("bfbc1")
                        .join("levels")
                        .join(lv)
                        .join("level-00.fbrb"),
                );
            }
        }
        "bfbc1-ui-parity" => {
            if let Some(ref iso) = opts.bfbc1_iso {
                material.push_str(&fingerprint_path(iso));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc1")
                    .join("menu")
                    .join("shared")
                    .join("fonts_us-00.fbrb"),
            );
        }
        "bfbc1-mainmenu" => {
            if let Some(ref iso) = opts.bfbc1_iso {
                material.push_str(&fingerprint_path(iso));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc1")
                    .join("menu")
                    .join("main")
                    .join("mainmenu-00.fbrb"),
            );
        }
        "bfbc1-movies" => {
            if let Some(ref iso) = opts.bfbc1_iso {
                material.push_str(&fingerprint_path(iso));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc1")
                    .join("movies")
                    .join("intro.res"),
            );
        }
        "bfbc1-cutscenes" => {
            if let Some(ref iso) = opts.bfbc1_iso {
                material.push_str(&fingerprint_path(iso));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc1")
                    .join("async")
                    .join("cutscenes.tsv"),
            );
        }
        "bfbc1-mp-loaders" => {
            material.push_str(&format!("mode={}", opts.bfbc1_mode));
            outputs.push(opts.opfor.join("cache").join("startup-00.fbrb"));
        }
        "bfbc1-navmeshes" => {
            if let Some(ref iso) = opts.bfbc1_iso {
                material.push_str(&fingerprint_path(iso));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc1")
                    .join("ai")
                    .join("levels")
                    .join("sp_01_greenacres")
                    .join("infantry")
                    .join("pathdata.hpd"),
            );
        }
        "bfbc1-era-parity" => {
            material.push_str(&fingerprint_path(
                &opts
                    .opfor
                    .join("modules")
                    .join("bfbc1")
                    .join("menu")
                    .join("main")
                    .join("mainmenu-00.fbrb"),
            ));
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc1")
                    .join("menu")
                    .join("main")
                    .join("mainmenu-00.fbrb"),
            );
        }
        "bf1943-port" => {
            material.push_str(&format!("weapons={}|", opts.ww2_weapon_shaders));
            if let Some(ref xbla) = opts.bf1943_xbla {
                material.push_str(&fingerprint_path(xbla));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bf1943")
                    .join("menu")
                    .join("shared")
                    .join("fonts_us-00.fbrb"),
            );
        }
        "bf1943-era-parity" => {
            material.push_str(&fingerprint_path(
                &opts
                    .opfor
                    .join("modules")
                    .join("bf1943")
                    .join("menu")
                    .join("hud")
                    .join("hud_multiplayer_cq-00.fbrb"),
            ));
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bf1943")
                    .join("levels")
                    .join("mp_common")
                    .join("ingame-00.fbrb"),
            );
        }
        "era-tags-bf1943" => {
            material.push_str(&format!("kitset={}|", opts.bf1943_kit_set));
            material.push_str(&fingerprint_path(
                &opts
                    .opfor
                    .join("modules")
                    .join("bf1943")
                    .join("manifest.toml"),
            ));
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bf1943")
                    .join("manifest.toml"),
            );
        }
        "bf1943-navmeshes" => {
            let bf1943 = opts.opfor.join("modules").join("bf1943");
            for &lv in crate::stockmp_ai::BF1943_LEVELS {
                let inf = bf1943
                    .join("ai")
                    .join("levels")
                    .join(lv)
                    .join("infantry")
                    .join("pathdata.hpd");
                let veh = bf1943
                    .join("ai")
                    .join("levels")
                    .join(lv)
                    .join("vehicle")
                    .join("pathdata.hpd");
                let bundle = bf1943.join("levels").join(lv).join("level-00.fbrb");
                material.push_str(&fingerprint_path(&inf));
                material.push_str(&fingerprint_path(&veh));
                if bundle.is_file() {
                    outputs.push(bundle);
                }
            }
            if outputs.is_empty() {
                outputs.push(
                    bf1943
                        .join("levels")
                        .join("wake_island_s")
                        .join("level-00.fbrb"),
                );
            }
        }
        "onslaught-port" => {
            if let Some(ref ons) = opts.onslaught_dir {
                material.push_str(&fingerprint_path(ons));
            }
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("onslaught")
                    .join("levels")
                    .join("ons_mp_002")
                    .join("level-00.fbrb"),
            );
        }
        "sync-cache" => {
            material.push_str(&format!(
                "vietnam={}|bfbc1={}|bf1943={}|onslaught={}|kitset={}",
                opts.enable_vietnam,
                opts.enable_bfbc1,
                opts.enable_bf1943,
                opts.enable_onslaught,
                opts.bf1943_kit_set
            ));
            outputs.push(opts.opfor.join("cache").join("package.mft"));
            outputs.push(opts.opfor.join("ledger").join("state.toml"));
        }
        "mp-navmeshes" => {
            material.push_str(&format!(
                "vietnam={}|bfbc1={}",
                opts.enable_vietnam, opts.enable_bfbc1
            ));
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("bfbc2")
                    .join("ai")
                    .join("levels")
                    .join("mp_001")
                    .join("infantry")
                    .join("pathdata.hpd"),
            );
        }
        "mp-bots" => {
            material.push_str(&format!("vietnam={}", opts.enable_vietnam));
            outputs.push(
                opts.opfor
                    .join("modules")
                    .join("stockmp")
                    .join("levels")
                    .join("mp_001")
                    .join("level-00.fbrb"),
            );
        }
        "causeway-navmeshes" => {
            material.push_str(&causeway_eras(opts).join(","));
            // the bake format (round CONC-ALL): a cache entry from before every bake carried CONC does not count
            material.push('|');
            material.push_str(crate::suite_cli::CWNAV_CURRENT);
            outputs.push(crate::suite_cli::SuiteTool::cwnav_path(
                &opts.opfor,
                "bfbc2",
                "mp_001",
            ));
        }
        _ => {}
    }

    (xenolith_ledger::sha256::hex(material.as_bytes()), outputs)
}

/// Build the execution plan for all steps in [`INSTALL_GRAPH`].
pub fn plan_install(opts: &InstallOpts, cache: &StepCache) -> Result<Vec<PlannedStep>, String> {
    validate_graph()?;
    let mut plan = Vec::with_capacity(INSTALL_GRAPH.len());
    let mut will_run: BTreeSet<&str> = BTreeSet::new();

    for spec in INSTALL_GRAPH {
        let (input_hash, outputs) = step_hash_and_outputs(spec, opts);
        let action = match spec.era {
            _ if only_skips(spec, &opts.only) => StepAction::SkipOptOut,
            EraScope::Bfbc1 if !opts.enable_bfbc1 => StepAction::SkipOptOut,
            EraScope::Bfbc1 if opts.bfbc1_iso.is_none() => StepAction::SkipNoSource,
            EraScope::Bf1943 if !opts.enable_bf1943 => StepAction::SkipOptOut,
            EraScope::Bf1943 if opts.bf1943_xbla.is_none() => StepAction::SkipNoSource,
            EraScope::Onslaught if !opts.enable_onslaught => StepAction::SkipOptOut,
            EraScope::Onslaught if opts.onslaught_dir.is_none() => StepAction::SkipNoSource,
            _ => {
                let dep_rerunning = spec.deps.iter().any(|d| will_run.contains(d));
                let outputs_present = !outputs.is_empty() && outputs.iter().all(|p| p.exists());
                let outputs_current = outputs_current(spec.id, &opts.opfor);
                let cached_ok = !opts.repair
                    && !dep_rerunning
                    && spec.id != "preflight"
                    && cache.entries.get(spec.id) == Some(&input_hash)
                    && outputs_present
                    && outputs_current;
                if cached_ok {
                    StepAction::SkipCached
                } else {
                    StepAction::Run
                }
            }
        };
        if action == StepAction::Run && spec.id != "preflight" {
            will_run.insert(spec.id);
        }
        plan.push(PlannedStep {
            spec: spec.clone(),
            action,
            input_hash,
        });
    }
    Ok(plan)
}

fn open_ledger(opfor: &Path) -> Result<Ledger, String> {
    let mut led = Ledger::with_root(opfor, &opfor.join("ledger").join("opfor"));
    let recovered = led
        .recover(false)
        .map_err(|e| format!("ledger recovery failed: {e}"))?;
    for msg in recovered {
        println!("[ledger] recovered interrupted transaction: {msg}");
    }
    Ok(led)
}

/// Commit per-era `modules/<slug>/manifest.toml` files through `xenolith-ledger` so each era's
/// manifest is owned, repairable, and cleanly revertible via `--uninstall`.
fn commit_manifests_via_ledger(opts: &InstallOpts) -> Result<(), String> {
    let mut led = open_ledger(&opts.opfor)?;
    let table = opfor_vfs::ModeTable::new(0x0F);
    let era_modes: [(EraScope, ModeId, bool); 4] = [
        (EraScope::Core, ModeId::Bfbc2, true),
        (EraScope::Vietnam, ModeId::Vietnam, opts.enable_vietnam),
        (EraScope::Bfbc1, ModeId::Bfbc1, opts.enable_bfbc1),
        (EraScope::Bf1943, ModeId::Bf1943, opts.enable_bf1943),
    ];
    for (scope, mode, enabled) in era_modes {
        let slug = table.spec(mode).slug;
        let rel = format!("modules/{slug}/manifest.toml");
        let bytes = render_mode_manifest(mode, enabled, &opts.bf1943_kit_set).into_bytes();
        led.install(
            scope.ledger_owner(),
            &[(rel, bytes)],
            false,
            &format!("SETUP-G1 manifest ({slug}, enabled={enabled})"),
            false,
        )
        .map_err(|e| format!("ledger install {}: {e}", scope.ledger_owner()))?;
    }
    let ons_manifest = format!(
        "id = \"onslaught\"\r\n\
         name = \"Onslaught Co-op\"\r\n\
         era_order = 4\r\n\
         enabled = {}\r\n\
         matchmaking_mod_id = \"BC2\"\r\n\
         label = \"BFBC2Ons\"\r\n\
         accent_hex = \"#f07b19\"\r\n\
         subtitle = \"4 Co-op Maps · AI\"\r\n\
         menu_config = \"menuConfig\"\r\n\
         hud_config = \"hudConfig\"\r\n\
         game_tips = \"Menu/GameTips/GameTips\"\r\n\
         kit_count = 4\r\n",
        opts.enable_onslaught
    );
    led.install(
        EraScope::Onslaught.ledger_owner(),
        &[(
            "modules/onslaught/manifest.toml".to_string(),
            ons_manifest.into_bytes(),
        )],
        false,
        &format!(
            "SETUP-G1 manifest (onslaught, enabled={})",
            opts.enable_onslaught
        ),
        false,
    )
    .map_err(|e| format!("ledger install {}: {e}", EraScope::Onslaught.ledger_owner()))?;
    Ok(())
}

fn execute_step(step_id: &str, opts: &InstallOpts) -> Result<(), String> {
    let opfor_s = opts.opfor.display().to_string();
    let bfbc2_s = opts.bfbc2.display().to_string();
    match step_id {
        "preflight" => {
            let rep = run_preflight(&PreflightOpts {
                bfbc2: opts.bfbc2.clone(),
                opfor: opts.opfor.clone(),
                xenolith: None,
                bfbc1_iso: opts.bfbc1_iso.clone(),
                bf1943_xbla: opts.bf1943_xbla.clone(),
                min_disk_bytes: None,
            });
            for item in &rep.items {
                if item.level != Level::Pass {
                    println!(
                        "  [preflight:{}] {}: {}",
                        item.level.as_str(),
                        item.id,
                        item.detail
                    );
                }
            }
            if rep.has_failures() {
                return Err("preflight failed; fix errors above before installing".to_string());
            }
            Ok(())
        }
        "stage-engine" => {
            let mut a = vec!["--bfbc2".into(), bfbc2_s, "--opfor".into(), opfor_s];
            if let Some(ref h) = opts.host {
                a.push("--host".into());
                a.push(h.display().to_string());
            }
            crate::port::cmd_setup_bfbc2(&opts.opfor, &a)
        }
        "write-manifests" => commit_manifests_via_ledger(opts),
        "bootstrap-cache" => {
            let _ = crate::setup_bootstrap::bootstrap_cache(&opts.opfor, opts.repair)?;
            Ok(())
        }
        "input-maps" => {
            crate::input_maps::build(&opts.opfor, &crate::input_maps::base_dir(&opts.opfor))
                .map(|_| ())
        }
        "build-hub" => crate::cmd_build_hub(&opts.opfor),
        "bfbc2-menus" => {
            let mut eras = vec!["bfbc2"];
            if opts.enable_vietnam {
                eras.push("vietnam");
            }
            for era in eras {
                let a = vec![
                    "--opfor".into(),
                    opfor_s.clone(),
                    "--era".into(),
                    era.into(),
                ];
                crate::bfbc2_menus::cmd_bfbc2_menus(&opts.opfor, &a)?;
            }
            Ok(())
        }
        "bfbc1-port" => {
            let iso = opts
                .bfbc1_iso
                .as_ref()
                .ok_or("bfbc1-port requires --bfbc1-iso")?;
            let a = vec![
                "--iso".into(),
                iso.display().to_string(),
                "--bfbc2".into(),
                bfbc2_s,
                "--opfor".into(),
                opfor_s,
                "--mode".into(),
                opts.bfbc1_mode.clone(),
            ];
            crate::port::cmd_port_bfbc1(&opts.opfor, &a)
        }
        "bfbc1-ui-parity" => {
            let mut a = vec!["--opfor".into(), opfor_s, "--bfbc2".into(), bfbc2_s];
            if let Some(ref iso) = opts.bfbc1_iso {
                a.push("--iso".into());
                a.push(iso.display().to_string());
            }
            crate::bfbc1::cmd_bfbc1_ui_parity(&opts.opfor, &a)
        }
        "bfbc1-mainmenu" => {
            let iso = opts
                .bfbc1_iso
                .as_ref()
                .ok_or("bfbc1-mainmenu requires --bfbc1-iso")?;
            let a = vec![
                "--iso".into(),
                iso.display().to_string(),
                "--bfbc2".into(),
                bfbc2_s,
                "--opfor".into(),
                opfor_s,
            ];
            crate::bfbc1::cmd_bfbc1_mainmenu(&opts.opfor, &a)
        }
        "bfbc1-movies" => {
            let iso = opts
                .bfbc1_iso
                .as_ref()
                .ok_or("bfbc1-movies requires --bfbc1-iso")?;
            let a = vec![
                "--iso".into(),
                iso.display().to_string(),
                "--opfor".into(),
                opfor_s,
            ];
            crate::bfbc1::cmd_bfbc1_movies(&opts.opfor, &a)
        }
        "bfbc1-cutscenes" => {
            let iso = opts
                .bfbc1_iso
                .as_ref()
                .ok_or("bfbc1-cutscenes requires --bfbc1-iso")?;
            let mut a = vec![
                "--iso".into(),
                iso.display().to_string(),
                "--opfor".into(),
                opfor_s,
            ];
            if opts.repair {
                a.push("--force".into());
            }
            crate::bfbc1::cmd_bfbc1_cutscenes(&opts.opfor, &a)
        }
        "bfbc1-mp-loaders" => crate::bfbc1::wire_bfbc1_mp_loader_screens(&opts.opfor),
        "bfbc1-navmeshes" => {
            let iso = opts
                .bfbc1_iso
                .as_ref()
                .ok_or("bfbc1-navmeshes requires --bfbc1-iso")?;
            let mut a = vec![
                "--iso".into(),
                iso.display().to_string(),
                "--opfor".into(),
                opfor_s,
            ];
            if opts.repair {
                a.push("--force".into());
            }
            crate::bfbc1::cmd_bfbc1_navmeshes(&opts.opfor, &a)
        }
        "bfbc1-era-parity" => {
            let a = vec!["--era".into(), "bfbc1".into(), "--opfor".into(), opfor_s];
            crate::era_parity::cmd_era_ui_input_parity(&opts.opfor, &a)
        }
        "bf1943-port" => {
            let xbla = opts
                .bf1943_xbla
                .as_ref()
                .ok_or("bf1943-port requires --bf1943-xbla")?;
            // WW2B5: reassemble & SHA-256 verify committed assets/ww2 into work/ww2_assets/
            let ww2_manifest = opts.opfor.join("assets").join("ww2").join("manifest.toml");
            if ww2_manifest.is_file() {
                let ww2_out = opts.opfor.join("work").join("ww2_assets");
                let wa = vec![
                    "--assets".into(),
                    opts.opfor.join("assets").join("ww2").display().to_string(),
                    "--out".into(),
                    ww2_out.display().to_string(),
                ];
                crate::ww2_assets::cmd_ww2_assets(&opts.opfor, &wa)?;
            }
            let a = vec![
                "--xbla".into(),
                xbla.display().to_string(),
                "--bfbc2".into(),
                bfbc2_s,
                "--opfor".into(),
                opfor_s.clone(),
                "--ww2-weapon-shaders".into(),
                opts.ww2_weapon_shaders.clone(),
            ];
            crate::port::cmd_port_bf1943(&opts.opfor, &a)?;
            // WW2B5: run WW2B3 verify-module gate on the installed bf1943 module when configured
            let verify_cfg = opts.opfor.join("config").join("verify_bf1943.toml");
            if verify_cfg.is_file() {
                let va = vec!["--era".into(), "bf1943".into(), "--opfor".into(), opfor_s];
                crate::verify_module::cmd_verify_module(&opts.opfor, &va)?;
            }
            Ok(())
        }
        "bf1943-era-parity" => {
            let a = vec!["--era".into(), "bf1943".into(), "--opfor".into(), opfor_s];
            crate::era_parity::cmd_era_ui_input_parity(&opts.opfor, &a)
        }
        "era-tags-bf1943" => {
            // BF1943's kit set (BF43-SETUP-03): its kits in the levels, its deploy screen, its manifest lines
            let rep = crate::era_tags::stamp_root(
                &opts.opfor,
                Some("bf1943"),
                false,
                Some(&opts.bf1943_kit_set),
            )?;
            println!(
                "  kit set {}: {} entries updated, {} already ok",
                opts.bf1943_kit_set, rep.entries_updated, rep.entries_ok
            );
            Ok(())
        }
        "bf1943-navmeshes" => {
            let mut a = vec!["--opfor".into(), opfor_s];
            if opts.repair {
                a.push("--force".into());
            }
            crate::stockmp_ai::cmd_bf1943_navmeshes(&opts.opfor, &a)
        }
        "onslaught-port" => {
            let ons_dir = opts
                .onslaught_dir
                .as_ref()
                .ok_or("onslaught-port requires --onslaught-dir")?;
            let a = vec![
                "--source".into(),
                ons_dir.display().to_string(),
                "--bfbc2".into(),
                bfbc2_s,
                "--opfor".into(),
                opfor_s,
            ];
            crate::port::cmd_port_onslaught(&opts.opfor, &a)
        }
        "console-movies" => crate::stext_guard::guard(&opts.opfor),
        "sync-cache" => {
            if !opts.enable_bf1943 && opts.opfor.join("modules").join("bf1943").is_dir() {
                let _ = crate::setup_bootstrap::toggle_bf1943(&opts.opfor, false)?;
            }
            crate::cmd_sync_cache(&opts.opfor)
        }
        "gm3-data" => {
            let gm3 = crate::gm3_data::apply_gm3_root(&opts.opfor, false)?;
            println!(
                "  gm3-data: {} bundles updated, {} assets ok, {} added, {} licenses cleaned",
                gm3.bundles_touched, gm3.assets_ok, gm3.assets_added, gm3.licenses_cleaned
            );
            Ok(())
        }
        "mp-navmeshes" => {
            let mut eras = if opts.only.is_empty() {
                vec!["bfbc2"]
            } else {
                Vec::new()
            };
            if opts.enable_vietnam && opts.only.is_empty() {
                eras.push("vietnam");
            }
            if opts.enable_bfbc1 {
                eras.push("bfbc1");
            }
            let mut a = vec!["--opfor".into(), opfor_s, "--era".into(), eras.join(",")];
            if opts.repair {
                a.push("--force".into());
            }
            crate::stockmp_ai::cmd_mp_navmeshes(&opts.opfor, &a)
        }
        "mp-bots" => {
            let mut eras = vec!["bfbc2"];
            if opts.enable_vietnam {
                eras.push("vietnam");
            }
            let mut a = vec!["--opfor".into(), opfor_s, "--era".into(), eras.join(",")];
            if opts.repair {
                a.push("--force".into());
            }
            crate::stockmp_ai::cmd_mp_bots(&opts.opfor, &a)
        }
        "causeway-navmeshes" => {
            let mut a = vec![
                "--opfor".into(),
                opfor_s,
                "--era".into(),
                causeway_eras(opts).join(","),
            ];
            if opts.repair {
                a.push("--force".into());
            }
            crate::suite_cli::cmd_causeway_bakes(&opts.opfor, &a)
        }
        other => Err(format!("unknown install step `{other}`")),
    }
}

/// The eras whose MP levels the `causeway-navmeshes` step bakes (round NAV-BAKE): BFBC2 and every enabled era, or
/// with `--only` the listed (enabled) eras alone.
fn causeway_eras(opts: &InstallOpts) -> Vec<&'static str> {
    let wanted = |e: EraScope| opts.only.is_empty() || opts.only.contains(&e);
    let mut eras = Vec::new();
    if opts.only.is_empty() {
        eras.push("bfbc2");
    }
    if opts.enable_vietnam && wanted(EraScope::Vietnam) {
        eras.push("vietnam");
    }
    if opts.enable_bfbc1 && wanted(EraScope::Bfbc1) {
        eras.push("bfbc1");
    }
    if opts.enable_bf1943 && wanted(EraScope::Bf1943) {
        eras.push("bf1943");
    }
    eras
}

/// Uninstall one or all eras through `xenolith-ledger`, clearing their step-cache entries and
/// refreshing `cache/package.mft`.
pub fn uninstall_eras(
    opfor: &Path,
    era_filter: &str,
    dry_run: bool,
) -> Result<Vec<String>, String> {
    let scopes: Vec<EraScope> = match era_filter.to_ascii_lowercase().as_str() {
        "all" => vec![
            EraScope::Onslaught,
            EraScope::Bf1943,
            EraScope::Bfbc1,
            EraScope::Vietnam,
            EraScope::Core,
        ],
        "onslaught" => vec![EraScope::Onslaught],
        "vietnam" => vec![EraScope::Vietnam],
        "bfbc1" => vec![EraScope::Bfbc1],
        "bf1943" => vec![EraScope::Bf1943],
        "core" => vec![EraScope::Core],
        other => {
            return Err(format!(
                "unknown --era `{other}` (expected vietnam|bfbc1|bf1943|onslaught|core|all)"
            ));
        }
    };

    let mut led = open_ledger(opfor)?;
    let mut cache = StepCache::load(opfor);
    let mut actions = Vec::new();

    for scope in scopes {
        let owner = scope.ledger_owner();
        let plan = led
            .uninstall(owner, dry_run)
            .map_err(|e| format!("ledger uninstall {owner}: {e}"))?;
        let summary = if plan.writes.is_empty() {
            format!("{owner}: nothing recorded in ledger")
        } else {
            format!(
                "{owner}: {} file(s) {}",
                plan.writes.len(),
                if dry_run {
                    "would be reverted"
                } else {
                    "reverted"
                }
            )
        };
        actions.push(summary);
        if !dry_run {
            cache.clear_era(scope);
        }
    }

    if !dry_run {
        cache.save(opfor)?;
        if opfor
            .join("engine")
            .join("Dist")
            .join("win32")
            .join("package.mft")
            .is_file()
        {
            let _ = crate::cmd_sync_cache(opfor);
        }
    }
    Ok(actions)
}

/// Print install status (cached steps + ledger owners).
pub fn cmd_install_status(opfor: &Path, json: bool) -> Result<(), String> {
    let led = open_ledger(opfor)?;
    let cache = StepCache::load(opfor);
    let owners = [
        EraScope::Core,
        EraScope::Vietnam,
        EraScope::Bfbc1,
        EraScope::Bf1943,
        EraScope::Onslaught,
    ];
    if json {
        let mut out = String::from("{\n  \"owners\": {\n");
        for (i, scope) in owners.iter().enumerate() {
            let files = led
                .owner_files(scope.ledger_owner())
                .map_err(|e| e.to_string())?;
            if i > 0 {
                out.push_str(",\n");
            }
            out.push_str(&format!(
                "    \"{}\": {}",
                scope.ledger_owner(),
                files.len()
            ));
        }
        out.push_str("\n  },\n  \"cached_steps\": [\n");
        for (i, k) in cache.entries.keys().enumerate() {
            if i > 0 {
                out.push_str(",\n");
            }
            out.push_str(&format!("    \"{}\"", escape_json(k)));
        }
        out.push_str("\n  ]\n}");
        println!("{out}");
    } else {
        println!("[install:status] opfor={}", opfor.display());
        for scope in owners {
            let files = led
                .owner_files(scope.ledger_owner())
                .map_err(|e| e.to_string())?;
            println!(
                "  ledger {:14} {} file(s)",
                scope.ledger_owner(),
                files.len()
            );
        }
        println!(
            "  BF1943 kit set: {}",
            opfor_vfs::kitsets::installed_bf1943(opfor)
        );
        println!("  cached steps: {}", cache.entries.len());
        for (k, v) in &cache.entries {
            let short = &v[..v.len().min(12)];
            println!("    {k:20} {short}..");
        }
    }
    Ok(())
}

/// CLI entrypoint:
/// `opfor-cli install --bfbc2 <dir> [--opfor <dir>] [--host <exe>] [--bfbc1-iso <iso>] [--bf1943-xbla <pkg>]`
/// `  [--bfbc1-mode oasis|mp|sp|all] [--ww2-weapon-shaders donor|translated] [--bf1943-kitset <id>]`
/// `  [--no-vietnam] [--no-bfbc1] [--no-bf1943] [--only <era,...>] [--repair] [--dry-run] [--json]`
/// `opfor-cli install --status [--opfor <dir>] [--json]`
/// `opfor-cli install --uninstall [--era vietnam|bfbc1|bf1943|core|all] [--opfor <dir>] [--dry-run]`
pub fn cmd_install(root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| root.to_path_buf());
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let json = args.iter().any(|a| a == "--json");

    if args.iter().any(|a| a == "--verify") {
        let mut verified = 0usize;
        for era in ["bfbc1", "bf1943", "onslaught"] {
            if let Ok(store) = crate::verify_module::default_store(&opfor, era)
                && store.join("verify.toml").is_file()
                && opfor.join("modules").join(era).is_dir()
            {
                println!(
                    "[install:verify] verifying `{era}` against {}",
                    store.display()
                );
                crate::verify_module::cmd_verify_module(&opfor, &[era.to_string()])?;
                verified += 1;
            }
        }
        if verified == 0 {
            println!(
                "[install:verify] no installed eras have a recorded baseline oracle yet (use `opfor-cli capture-baseline <era>`)"
            );
        }
        return Ok(());
    }

    if args.iter().any(|a| a == "--status") {
        return cmd_install_status(&opfor, json);
    }

    if args.iter().any(|a| a == "--uninstall") {
        let era = flag_val(args, "--era")
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "all".to_string());
        let actions = uninstall_eras(&opfor, &era, dry_run)?;
        for a in actions {
            println!("[install:uninstall] {a}");
        }
        return Ok(());
    }

    let opts = parse_install_opts(&opfor, args)?;

    let mut cache = StepCache::load(&opfor);
    let plan = plan_install(&opts, &cache)?;
    run_plan(&opts, &mut cache, &plan)
}

/// The install options of `opfor-cli install` (the arguments Setup builds; `opfor` is `--opfor` or the working
/// folder).
///
/// # Errors
/// An unknown `--bf1943-kitset` or `--only` value.
fn parse_install_opts(opfor: &Path, args: &[String]) -> Result<InstallOpts, String> {
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let json = args.iter().any(|a| a == "--json");
    let bfbc2 = flag_val(args, "--bfbc2")
        .unwrap_or_else(|| PathBuf::from(r"C:\Games\Battlefield Bad Company 2"));
    let host = flag_val(args, "--host");
    let bfbc1_iso = flag_val(args, "--bfbc1-iso");
    let bf1943_xbla = flag_val(args, "--bf1943-xbla");
    let onslaught_dir = flag_val(args, "--onslaught-dir");
    let bfbc1_mode = flag_val(args, "--bfbc1-mode")
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "all".to_string());
    let ww2_weapon_shaders = flag_val(args, "--ww2-weapon-shaders")
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "donor".to_string());

    Ok(InstallOpts {
        bfbc2,
        opfor: opfor.to_path_buf(),
        host,
        bfbc1_iso,
        bf1943_xbla,
        onslaught_dir,
        bfbc1_mode,
        ww2_weapon_shaders,
        enable_vietnam: !args.iter().any(|a| a == "--no-vietnam"),
        enable_bfbc1: !args.iter().any(|a| a == "--no-bfbc1"),
        enable_bf1943: !args.iter().any(|a| a == "--no-bf1943"),
        enable_onslaught: !args.iter().any(|a| a == "--no-onslaught"),
        bf1943_kit_set: parse_kit_set(
            flag_val(args, "--bf1943-kitset").map(|p| p.to_string_lossy().into_owned()),
            opfor,
        )?,
        only: match flag_val(args, "--only") {
            Some(v) => parse_only(&v.to_string_lossy())?,
            None => Vec::new(),
        },
        repair: args.iter().any(|a| a == "--repair"),
        dry_run,
        json,
    })
}

/// Prints (`--dry-run`) or runs the planned steps, caching each one that ran.
fn run_plan(opts: &InstallOpts, cache: &mut StepCache, plan: &[PlannedStep]) -> Result<(), String> {
    let opfor = opts.opfor.clone();
    if opts.dry_run {
        if opts.json {
            let mut out = String::from("{\n  \"dry_run\": true,\n  \"steps\": [\n");
            for (i, s) in plan.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&format!(
                    "    {{\"id\": \"{}\", \"era\": \"{}\", \"action\": \"{}\", \"hash\": \"{}\"}}",
                    s.spec.id,
                    s.spec.era.as_str(),
                    s.action.as_str(),
                    &s.input_hash[..12]
                ));
            }
            out.push_str("\n  ]\n}");
            println!("{out}");
        } else {
            println!("[install:dry-run] {} steps planned:", plan.len());
            for s in plan {
                println!(
                    "  {:18} [{:7}] {:16} {}",
                    s.spec.id,
                    s.spec.era.as_str(),
                    s.action.as_str(),
                    s.spec.label
                );
            }
        }
        return Ok(());
    }

    let total = plan.len();
    for (idx, step) in plan.iter().enumerate() {
        let num = idx + 1;
        if step.action != StepAction::Run {
            println!(
                "[{num}/{total}] {:18} {} ({})",
                step.spec.id,
                step.action.as_str(),
                step.spec.label
            );
            continue;
        }
        println!(
            "[{num}/{total}] {:18} RUN - {}",
            step.spec.id, step.spec.label
        );
        execute_step(step.spec.id, opts)?;
        if step.spec.id != "preflight" {
            cache
                .entries
                .insert(step.spec.id.to_string(), step.input_hash.clone());
            cache.save(&opfor)?;
        }
    }
    let missing = missing_input_bases(&opfor);
    if !missing.is_empty() {
        return Err(format!(
            "install finished but {} is missing {} (the `input-maps` step did not produce it; pad bindings would not be written). Run `opfor-cli input-maps` or Repair.",
            crate::input_maps::base_dir(&opfor).display(),
            missing.join(", ")
        ));
    }
    println!("[install] Complete.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn tmp(tag: &str) -> Tmp {
        let p = std::env::temp_dir().join(format!("opfor-g1-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }

    fn base_opts(root: &Path) -> InstallOpts {
        InstallOpts {
            bfbc2: root.join("bfbc2"),
            opfor: root.join("opfor"),
            host: None,
            bfbc1_iso: None,
            bf1943_xbla: None,
            onslaught_dir: None,
            bfbc1_mode: "all".into(),
            ww2_weapon_shaders: "donor".into(),
            enable_vietnam: true,
            enable_bfbc1: true,
            enable_bf1943: true,
            enable_onslaught: true,
            bf1943_kit_set: "bf1943-vanilla".into(),
            only: Vec::new(),
            repair: false,
            dry_run: true,
            json: false,
        }
    }

    #[test]
    fn the_bf1943_kit_set_is_recorded_through_the_ledger() {
        let t = tmp("kitset");
        let mut opts = base_opts(&t.0);
        fs::create_dir_all(&opts.opfor).unwrap();
        // no flag and nothing installed: Vanilla
        assert_eq!(parse_kit_set(None, &opts.opfor).unwrap(), "bf1943-vanilla");
        assert!(parse_kit_set(Some("bf1943-plus".into()), &opts.opfor).is_err());
        opts.bf1943_kit_set = parse_kit_set(Some("BF1943-Pacific".into()), &opts.opfor).unwrap();
        commit_manifests_via_ledger(&opts).unwrap();
        let text = fs::read_to_string(opts.opfor.join("modules/bf1943/manifest.toml")).unwrap();
        assert!(text.contains("kit_set = \"bf1943-pacific\""), "{text}");
        assert!(text.contains("kit_count = 4"), "{text}");
        // a repair without the flag keeps the installed set
        assert_eq!(parse_kit_set(None, &opts.opfor).unwrap(), "bf1943-pacific");
        // the steps that write it re-run when it changes
        let hash = |o: &InstallOpts, id: &str| {
            let spec = INSTALL_GRAPH.iter().find(|s| s.id == id).unwrap();
            step_hash_and_outputs(spec, o).0
        };
        let mut vanilla = opts.clone();
        vanilla.bf1943_kit_set = "bf1943-vanilla".into();
        for id in ["write-manifests", "sync-cache"] {
            assert_ne!(hash(&opts, id), hash(&vanilla, id), "{id}");
        }
        commit_manifests_via_ledger(&vanilla).unwrap();
        let text = fs::read_to_string(opts.opfor.join("modules/bf1943/manifest.toml")).unwrap();
        assert!(text.contains("kit_set = \"bf1943-vanilla\""), "{text}");
        assert!(text.contains("kit_count = 3"), "{text}");
        // the manifest era-tags would write is the one the ledger holds
        assert_eq!(
            opfor_vfs::kitsets::with_manifest_kit_set(&text, &opfor_vfs::kitsets::bf1943_vanilla()),
            text
        );
    }

    /// The `Kits` of team `team` in the level bundle at `path`, as `<soldier partition>` (the GUID dropped).
    fn team_kits(path: &Path, team: &str) -> Vec<String> {
        let (_, entries) = crate::bfbc1::read_fbrb(path).unwrap();
        let e = entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(&format!("{team}.dbx")))
            .unwrap();
        crate::kits1943::tests::refs(&e.data, b".TeamData", b"Kits")
            .iter()
            .map(|r| r.rsplit_once('/').unwrap().0.to_string())
            .collect()
    }

    fn soldiers_of(set: &opfor_vfs::kitsets::KitSet, team: &str) -> Vec<String> {
        set.teams
            .iter()
            .find(|t| t.team == team)
            .unwrap()
            .kits
            .iter()
            .map(|k| k.soldier.to_ascii_lowercase())
            .collect()
    }

    /// SETUP-09: Setup's BF1943+ switch (a Repair with the Pacific War's kit set) reaches the CLI as
    /// `--bf1943-kitset bf1943-pacific`, the CLI accepts it, plans the kit-set steps again, and those steps write the
    /// kit set into the levels and the manifest. On a fake install tree: no game data, no xenolith.
    #[test]
    fn setups_bf1943_plus_switch_stamps_the_pacific_kit_set() {
        use opfor_vfs::kitsets::{bf1943_pacific, bf1943_vanilla, installed_bf1943};
        let t = tmp("plus");
        let opfor = t.0.join("opfor");
        let xbla = t.0.join("bf1943.xbla");
        fs::create_dir_all(&opfor).unwrap();
        fs::write(&xbla, b"fake").unwrap();
        // one BF1943 level holding both sets' partitions, installed as Vanilla
        let level = opfor.join("modules/bf1943/levels/wake_island_s/level-00.fbrb");
        let (vanilla, pacific) = (bf1943_vanilla(), bf1943_pacific());
        let bundle = crate::kits1943::tests::level_bundle_for(&[vanilla.clone(), pacific.clone()]);
        crate::bfbc1::write_fbrb(&level, 2, &bundle, true).unwrap();
        let mut v = base_opts(&t.0);
        v.opfor.clone_from(&opfor);
        v.bf1943_xbla = Some(xbla.clone());
        v.dry_run = false;
        for id in ["write-manifests", "era-tags-bf1943"] {
            execute_step(id, &v).unwrap();
        }
        let us = "Objects/Teams/WW2_US";
        assert_eq!(team_kits(&level, us), soldiers_of(&vanilla, us));
        assert_eq!(installed_bf1943(&opfor), "bf1943-vanilla");
        // a finished Vanilla install's step cache
        let mut cache = StepCache::default();
        for s in plan_install(&v, &StepCache::default()).unwrap() {
            cache.entries.insert(s.spec.id.to_string(), s.input_hash);
        }

        // the arguments Setup builds for Repair with BF1943+ chosen (opfor-setup's
        // `the_bf1943_plus_switch_reaches_the_cli_with_its_kit_set` asserts the same list)
        let s = |p: &Path| p.display().to_string();
        let args: Vec<String> = [
            "install",
            "--bfbc2",
            &s(&t.0.join("bfbc2")),
            "--opfor",
            &s(&opfor),
            "--bfbc1-mode",
            "all",
            "--ww2-weapon-shaders",
            "donor",
            "--no-vietnam",
            "--no-bfbc1",
            "--bf1943-xbla",
            &s(&xbla),
            "--bf1943-kitset",
            "bf1943-pacific",
            "--no-onslaught",
            "--repair",
        ]
        .iter()
        .map(|a| (*a).to_string())
        .collect();
        opfor_vfs::cli_spec::check("install", &args[1..]).unwrap();
        let opts = parse_install_opts(&opfor, &args[1..]).unwrap();
        assert_eq!(opts.bf1943_kit_set, "bf1943-pacific");
        assert!(opts.repair && opts.enable_bf1943 && !opts.enable_bfbc1);
        // the steps that write the kit set run, and would without --repair too (their input hashes changed)
        let mut no_repair = opts.clone();
        no_repair.repair = false;
        for o in [&opts, &no_repair] {
            let plan = plan_install(o, &cache).unwrap();
            for id in ["write-manifests", "era-tags-bf1943", "sync-cache"] {
                let step = plan.iter().find(|p| p.spec.id == id).unwrap();
                assert_eq!(step.action, StepAction::Run, "{id}");
                assert_ne!(Some(&step.input_hash), cache.entries.get(id), "{id}");
            }
        }
        for id in ["write-manifests", "era-tags-bf1943"] {
            execute_step(id, &opts).unwrap();
        }
        assert_eq!(team_kits(&level, us), soldiers_of(&pacific, us));
        let jp = "Objects/Teams/WW2_JP";
        assert_eq!(team_kits(&level, jp), soldiers_of(&pacific, jp));
        assert_eq!(soldiers_of(&pacific, us).len(), 4);
        let manifest = fs::read_to_string(opfor.join("modules/bf1943/manifest.toml")).unwrap();
        assert!(
            manifest.contains("kit_set = \"bf1943-pacific\""),
            "{manifest}"
        );
        assert!(manifest.contains("kit_count = 4"), "{manifest}");
        assert_eq!(installed_bf1943(&opfor), "bf1943-pacific");

        // the command BOTSPAWN-LIVE ran by hand, through the CLI's dispatch: back to Vanilla
        let era_tags: Vec<String> = [
            "era-tags",
            "--era",
            "bf1943",
            "--kitset",
            "bf1943-vanilla",
            "--opfor",
            &s(&opfor),
        ]
        .iter()
        .map(|a| (*a).to_string())
        .collect();
        crate::dispatch(&t.0, &era_tags).unwrap();
        assert_eq!(team_kits(&level, us), soldiers_of(&vanilla, us));
        assert_eq!(installed_bf1943(&opfor), "bf1943-vanilla");
        // and a misspelt option there is refused before anything is written
        let before = fs::read(&level).unwrap();
        let mut typo = era_tags.clone();
        typo[3] = "--kit-set".into();
        typo[4] = "bf1943-pacific".into();
        assert!(crate::dispatch(&t.0, &typo).is_err());
        assert_eq!(fs::read(&level).unwrap(), before);
        assert_eq!(installed_bf1943(&opfor), "bf1943-vanilla");
    }

    #[test]
    fn only_reports_the_listed_eras_and_leaves_the_rest() {
        let t = tmp("only");
        let mut opts = base_opts(&t.0);
        opts.bfbc1_iso = Some(t.0.join("bfbc1.iso"));
        opts.bf1943_xbla = Some(t.0.join("bf1943.xbla"));
        opts.only = parse_only("bfbc1").unwrap();
        let plan = plan_install(&opts, &StepCache::default()).unwrap();
        let action = |id: &str| plan.iter().find(|s| s.spec.id == id).unwrap().action;
        for id in [
            "bfbc1-port",
            "bfbc1-navmeshes",
            "bfbc1-era-parity",
            "sync-cache",
            "mp-navmeshes",
        ] {
            assert_eq!(action(id), StepAction::Run, "{id}");
        }
        for id in [
            "stage-engine",
            "write-manifests",
            "bootstrap-cache",
            "bfbc2-menus",
            "bf1943-port",
            "bf1943-navmeshes",
            "mp-bots",
        ] {
            assert_eq!(action(id), StepAction::SkipOptOut, "{id}");
        }
        opts.only = parse_only("bf1943").unwrap();
        let plan = plan_install(&opts, &StepCache::default()).unwrap();
        let action = |id: &str| plan.iter().find(|s| s.spec.id == id).unwrap().action;
        assert_eq!(action("bf1943-port"), StepAction::Run);
        assert_eq!(action("mp-navmeshes"), StepAction::SkipOptOut);
        assert_eq!(action("bfbc1-port"), StepAction::SkipOptOut);
        assert!(parse_only("core").is_err());
        assert!(parse_only("").is_err());
    }

    #[test]
    fn install_sequence_runs_input_maps_and_era_tags_before_bfbc1_era_ui() {
        let pos = |id: &str| {
            INSTALL_GRAPH
                .iter()
                .position(|s| s.id == id)
                .unwrap_or_else(|| panic!("step {id} missing"))
        };
        let maps = pos("input-maps");
        assert!(maps < pos("sync-cache"), "input-maps runs before sync-cache");
        // bfbc1-era-ui runs inside bfbc1-era-parity; it must follow era-tags --era bf1943, in order and by dependency
        let tags = pos("era-tags-bf1943");
        let ui = pos("bfbc1-era-parity");
        assert!(tags < ui, "era-tags (bf1943) must precede bfbc1-era-ui");
        assert!(INSTALL_GRAPH[ui].deps.contains(&"era-tags-bf1943"));
        assert!(pos("bf1943-port") < tags);
        assert!(tags < pos("sync-cache") && ui < pos("sync-cache"));
        // gm3-data must follow every era-ui-input-parity step, in order and by dependency (SETUP-08)
        let gm3 = pos("gm3-data");
        for parity in ["bfbc1-era-parity", "bf1943-era-parity"] {
            assert!(pos(parity) < gm3, "{parity} must precede gm3-data");
            assert!(INSTALL_GRAPH[gm3].deps.contains(&parity));
        }
        assert!(gm3 < pos("sync-cache"));
        // the console movies are checked after every step that writes them, before the cache is synced (APT-REPORT-01)
        let movies = pos("console-movies");
        for writer in [
            "bfbc1-era-parity",
            "bf1943-era-parity",
            "onslaught-port",
            "gm3-data",
        ] {
            assert!(pos(writer) < movies, "{writer} must precede console-movies");
            assert!(INSTALL_GRAPH[movies].deps.contains(&writer));
        }
        assert!(
            movies < pos("sync-cache")
                && INSTALL_GRAPH[pos("sync-cache")]
                    .deps
                    .contains(&"console-movies")
        );
        validate_graph().unwrap();
    }

    #[test]
    fn post_install_check_reports_a_missing_input_base() {
        let t = tmp("inputbase");
        let missing = missing_input_bases(&t.0);
        assert_eq!(missing.len(), opfor_vfs::inputmap::USER_MAPS.len());
        let base = crate::input_maps::base_dir(&t.0);
        std::fs::create_dir_all(&base).unwrap();
        for m in opfor_vfs::inputmap::USER_MAPS {
            std::fs::write(base.join(format!("{m}.dbx")), b"x").unwrap();
        }
        assert!(missing_input_bases(&t.0).is_empty());
    }

    #[test]
    fn step_graph_is_valid_dag_and_respects_opt_outs() {
        validate_graph().unwrap();
        let t = tmp("dag");
        let mut opts = base_opts(&t.0);
        opts.enable_bfbc1 = false;
        opts.bf1943_xbla = Some(t.0.join("bf1943.xbla"));
        let plan = plan_install(&opts, &StepCache::default()).unwrap();

        let bfbc1_port = plan.iter().find(|s| s.spec.id == "bfbc1-port").unwrap();
        assert_eq!(bfbc1_port.action, StepAction::SkipOptOut);

        let bf1943_port = plan.iter().find(|s| s.spec.id == "bf1943-port").unwrap();
        assert_eq!(bf1943_port.action, StepAction::Run);
    }

    #[test]
    fn step_cache_skips_when_hash_matches_and_reruns_on_repair_or_missing_output() {
        let t = tmp("cache");
        let opts = base_opts(&t.0);
        fs::create_dir_all(opts.opfor.join("modules/hub")).unwrap();
        fs::write(opts.opfor.join("modules/hub/layout.toml"), b"ok").unwrap();
        // Also satisfy stage-engine outputs so build-hub's dependency doesn't force a rerun
        fs::create_dir_all(opts.opfor.join("engine/Dist/win32")).unwrap();
        fs::write(opts.opfor.join("engine/frostbite.bin"), b"pe").unwrap();
        fs::write(opts.opfor.join("engine/Dist/win32/package.mft"), b"mft").unwrap();

        let mut cache = StepCache::default();
        let p0 = plan_install(&opts, &cache).unwrap();
        for s in &p0 {
            if matches!(s.spec.id, "stage-engine" | "build-hub") {
                cache
                    .entries
                    .insert(s.spec.id.to_string(), s.input_hash.clone());
            }
        }
        cache.save(&opts.opfor).unwrap();

        let reloaded = StepCache::load(&opts.opfor);
        assert_eq!(
            reloaded.entries.get("build-hub"),
            cache.entries.get("build-hub")
        );

        // Cached steps whose outputs exist must be skipped (preflight is read-only and does not cascade)
        let p1 = plan_install(&opts, &reloaded).unwrap();
        assert_eq!(
            p1.iter()
                .find(|s| s.spec.id == "stage-engine")
                .unwrap()
                .action,
            StepAction::SkipCached
        );
        assert_eq!(
            p1.iter().find(|s| s.spec.id == "build-hub").unwrap().action,
            StepAction::SkipCached
        );

        // --repair must force cached steps to re-run
        let mut repair_opts = opts.clone();
        repair_opts.repair = true;
        let p_rep = plan_install(&repair_opts, &reloaded).unwrap();
        assert_eq!(
            p_rep
                .iter()
                .find(|s| s.spec.id == "build-hub")
                .unwrap()
                .action,
            StepAction::Run
        );

        // Deleting an output must invalidate that step's cache hit
        fs::remove_file(opts.opfor.join("modules/hub/layout.toml")).unwrap();
        let p_miss = plan_install(&opts, &reloaded).unwrap();
        assert_eq!(
            p_miss
                .iter()
                .find(|s| s.spec.id == "build-hub")
                .unwrap()
                .action,
            StepAction::Run
        );

        // Clear era should drop sync-cache + era steps only
        let mut c2 = reloaded.clone();
        c2.entries.insert("bfbc1-port".into(), "abc".into());
        c2.entries.insert("sync-cache".into(), "def".into());
        c2.clear_era(EraScope::Bfbc1);
        assert!(!c2.entries.contains_key("bfbc1-port"));
        assert!(!c2.entries.contains_key("sync-cache"));
        assert!(c2.entries.contains_key("build-hub"));
    }

    /// A `.cwnav` container header and chunk table with these chunk ids (what `suite_cli::cwnav_current` reads).
    fn cwnav_bytes(minor: u16, ids: &[&[u8; 4]]) -> Vec<u8> {
        let mut b = b"CWNV".to_vec();
        for v in [1u16, minor, 64, 32] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&[1, 1, 0, 0]);
        b.extend_from_slice(&(ids.len() as u32).to_le_bytes());
        b.extend_from_slice(&64u32.to_le_bytes());
        b.resize(64, 0);
        for id in ids {
            let mut e = [0u8; 32];
            e[0..4].copy_from_slice(*id);
            b.extend_from_slice(&e);
        }
        b
    }

    #[test]
    fn a_stale_cwnav_in_the_install_reruns_the_causeway_step() {
        // round CONC-ALL: a bake without the concealment layer (CONC) never counts as cached
        let t = tmp("conc");
        let opts = base_opts(&t.0);
        let lv = opts.opfor.join("modules/bfbc2/ai/levels");
        let write = |name: &str, body: Vec<u8>| {
            fs::create_dir_all(lv.join(name)).unwrap();
            fs::write(lv.join(name).join(format!("{name}.cwnav")), body).unwrap();
        };
        write("mp_001", cwnav_bytes(6, &[b"CLAS", b"CONC", b"META"]));
        assert!(outputs_current("causeway-navmeshes", &opts.opfor));
        // an old bake without CONC elsewhere in the install: the step's outputs are not current (it runs)
        write("mp_012gr", cwnav_bytes(5, &[b"CLAS", b"TACT", b"META"]));
        assert!(!outputs_current("causeway-navmeshes", &opts.opfor));
        assert!(outputs_current("mp-navmeshes", &opts.opfor), "only the causeway step looks at .cwnav files");
        let step = |p: &[PlannedStep]| p.iter().find(|s| s.spec.id == "causeway-navmeshes").unwrap().action;
        let mut cache = StepCache::default();
        for s in plan_install(&opts, &cache).unwrap() {
            cache.entries.insert(s.spec.id.to_string(), s.input_hash.clone());
        }
        assert_eq!(step(&plan_install(&opts, &cache).unwrap()), StepAction::Run);
        // re-baked current: current again
        write("mp_012gr", cwnav_bytes(6, &[b"CLAS", b"TACT", b"CONC", b"META"]));
        assert!(outputs_current("causeway-navmeshes", &opts.opfor));
        // the step's cache key names the bake format, so an entry made before CONC-ALL does not match it
        let (hash, _) = step_hash_and_outputs(
            INSTALL_GRAPH.iter().find(|s| s.id == "causeway-navmeshes").unwrap(),
            &opts,
        );
        assert_ne!(Some(&hash), Some(&"from-nav-bake".to_owned()));
        assert_eq!(cache.entries.get("causeway-navmeshes"), Some(&hash));
    }

    #[test]
    fn ledger_install_status_and_uninstall_round_trip() {
        let t = tmp("ledger");
        let opts = base_opts(&t.0);
        fs::create_dir_all(&opts.opfor).unwrap();

        commit_manifests_via_ledger(&opts).unwrap();
        assert!(opts.opfor.join("modules/vietnam/manifest.toml").is_file());
        assert!(opts.opfor.join("modules/bfbc1/manifest.toml").is_file());

        let led = open_ledger(&opts.opfor).unwrap();
        assert_eq!(
            led.owner_files(EraScope::Vietnam.ledger_owner()).unwrap(),
            vec!["modules/vietnam/manifest.toml"]
        );

        // Uninstall Vietnam only via ledger
        let msgs = uninstall_eras(&opts.opfor, "vietnam", false).unwrap();
        assert!(msgs[0].contains("1 file(s) reverted"), "{msgs:?}");
        assert!(!opts.opfor.join("modules/vietnam/manifest.toml").exists());
        assert!(opts.opfor.join("modules/bfbc1/manifest.toml").is_file());
    }
}
