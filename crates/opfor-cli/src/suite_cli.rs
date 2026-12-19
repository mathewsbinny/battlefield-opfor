//! Versioned CLI contract bridge to the pinned `bfbc2-tool-suite` binary (`SETUP-SUITE-CLI`).
//!
//! User ruling 2026-11-28: NavKit (`navkit`) and the bot layer (`stockmp`, `botmeasure`) stay in
//! `bfbc2-tool-suite`; `battlefield-opfor` invokes a pinned copy of `bfbc2.exe` (or `bc2tools.exe`
//! after `CLI-RENAME`) through this versioned contract. `NAV-SETUP1`, `BOT-SETUP1`, and `BOT-GATE1`
//! call through [`SuiteTool`].
#![deny(unsafe_code)]
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::bfbc1::flag_val;

/// Contract schema version between `battlefield-opfor` and `bfbc2-tool-suite`. Version 2 (round BFO-DATA4): the root
/// is named with `--root` (the suite still takes `--opfor`) and is battlefield-opfor itself - no legacy-shaped NavKit
/// roots (`work\navkit_mp`, `work\navkit_bf1943`); where the suite keeps its prepared levels and NavKit's outputs is
/// asked with `navkit where`.
pub const SUITE_CONTRACT_VERSION: u32 = 2;
/// Minimum required suite binary version: the first with contract 2 (`--root` on every tool battlefield-opfor runs,
/// `navkit where`, module levels by name) - round BFO-DATA4's merge; the coordinator sets the number it merges as.
pub const MIN_SUITE_VERSION: (u32, u32, u32) = (0, 39, 0);

/// Parsed version from `<bfbc2|bc2tools> --version` (e.g. `bfbc2 0.38.0`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SuiteVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub binary_name: String,
}

impl SuiteVersion {
    /// Parse `bfbc2 X.Y.Z` or `bc2tools X.Y.Z` from `--version` stdout.
    pub fn parse(stdout: &str) -> Result<Self, String> {
        let first = stdout
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .ok_or("suite CLI --version produced empty output")?;
        let mut parts = first.split_whitespace();
        let bin = parts.next().ok_or("suite CLI --version missing binary name")?;
        let ver = parts
            .next()
            .ok_or_else(|| format!("suite CLI --version missing semver in `{first}`"))?;
        let ver_clean = ver.trim_start_matches('v');
        let mut nums = ver_clean.split('.');
        let major: u32 = nums
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("invalid major version in `{ver}`"))?;
        let minor: u32 = nums
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("invalid minor version in `{ver}`"))?;
        let patch: u32 = nums
            .next()
            .and_then(|s| s.split('-').next())
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("invalid patch version in `{ver}`"))?;
        Ok(Self {
            major,
            minor,
            patch,
            binary_name: bin.to_owned(),
        })
    }

    #[must_use]
    pub fn meets_minimum(&self) -> bool {
        (self.major, self.minor, self.patch) >= MIN_SUITE_VERSION
    }

    #[must_use]
    pub fn as_semver(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Handle to the pinned `bfbc2.exe` / `bc2tools.exe` binary.
#[derive(Debug, Clone)]
pub struct SuiteTool {
    pub exe: PathBuf,
}

impl SuiteTool {
    /// Locate the pinned suite binary:
    /// 1. Explicit `override_path` (`--suite-cli`)
    /// 2. `OPFOR_SUITE_CLI` environment variable
    /// 3. `<opfor>/utility/bc2tools.exe` (post-`CLI-RENAME`)
    /// 4. `<opfor>/utility/bfbc2.exe` (current pinned name)
    pub fn discover(opfor_dir: &Path, override_path: Option<PathBuf>) -> Option<Self> {
        if let Some(p) = override_path
            && p.is_file()
        {
            return Some(Self { exe: p });
        }
        if let Ok(env_p) = std::env::var("OPFOR_SUITE_CLI") {
            let p = PathBuf::from(env_p);
            if p.is_file() {
                return Some(Self { exe: p });
            }
        }
        for name in ["bc2tools.exe", "bfbc2.exe"] {
            let cand = opfor_dir.join("utility").join(name);
            if cand.is_file() {
                return Some(Self { exe: cand });
            }
        }
        None
    }

    /// Run `<exe> --version` and validate against [`MIN_SUITE_VERSION`].
    pub fn probe_version(&self) -> Result<SuiteVersion, String> {
        let out = Command::new(&self.exe)
            .arg("--version")
            .output()
            .map_err(|e| format!("run {} --version: {e}", self.exe.display()))?;
        if !out.status.success() {
            return Err(format!(
                "{} --version failed (exit {:?}): {}",
                self.exe.display(),
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let ver = SuiteVersion::parse(&String::from_utf8_lossy(&out.stdout))?;
        if !ver.meets_minimum() {
            return Err(format!(
                "{} version {} is below contract minimum {}.{}.{}",
                self.exe.display(),
                ver.as_semver(),
                MIN_SUITE_VERSION.0,
                MIN_SUITE_VERSION.1,
                MIN_SUITE_VERSION.2
            ));
        }
        Ok(ver)
    }

    /// Build contracted arguments for `navkit prepare <level> --root <root>`.
    #[must_use]
    pub fn navkit_prepare_args(opfor_root: &Path, level: &str) -> Vec<String> {
        vec![
            "navkit".into(),
            "prepare".into(),
            level.into(),
            "--root".into(),
            opfor_root.display().to_string(),
        ]
    }

    /// Build contracted arguments for `navkit sample <level> --offline [--vehicle] --root <root>`.
    #[must_use]
    pub fn navkit_sample_offline_args(opfor_root: &Path, level: &str, vehicle: bool) -> Vec<String> {
        let mut a = vec!["navkit".into(), "sample".into(), level.into(), "--offline".into()];
        if vehicle {
            a.push("--vehicle".into());
        }
        a.push("--root".into());
        a.push(opfor_root.display().to_string());
        a
    }

    /// Build contracted arguments for `navkit build <level> --root <root>`.
    #[must_use]
    pub fn navkit_build_args(opfor_root: &Path, level: &str) -> Vec<String> {
        vec![
            "navkit".into(),
            "build".into(),
            level.into(),
            "--root".into(),
            opfor_root.display().to_string(),
        ]
    }

    /// Build contracted arguments for `navvehicle build <level> --sectors all --root <root>` (contract 2).
    #[must_use]
    pub fn navvehicle_build_args(opfor_root: &Path, level: &str) -> Vec<String> {
        vec![
            "navvehicle".into(),
            "build".into(),
            level.into(),
            "--sectors".into(),
            "all".into(),
            "--root".into(),
            opfor_root.display().to_string(),
        ]
    }

    /// Build contracted arguments for `navkit where --root <root>` (contract 2): one line of JSON,
    /// `{"root": .., "game": .., "work": ..}` ([`SuiteTool::work_of`] reads `work`).
    #[must_use]
    pub fn navkit_where_args(opfor_root: &Path) -> Vec<String> {
        vec![
            "navkit".into(),
            "where".into(),
            "--root".into(),
            opfor_root.display().to_string(),
        ]
    }

    /// The `work` folder of `navkit where`'s JSON line: where the suite keeps the root's prepared levels and
    /// NavKit's outputs (`levels\<lv>`, `navkit\<lv>\pathdata.hpd`, `navvehicle\<lv>\pathdata.hpd`, `navsample\`,
    /// `navsample_offline\`) - for battlefield-opfor, the suite's data root (`work\prepared-levels\bfo`).
    #[must_use]
    pub fn work_of(where_json: &str) -> Option<PathBuf> {
        let key = "\"work\"";
        let at = where_json.find(key)? + key.len();
        let rest = where_json[at..].trim_start().strip_prefix(':')?.trim_start();
        let rest = rest.strip_prefix('"')?;
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => return (!out.is_empty()).then(|| PathBuf::from(out)),
                '\\' => match chars.next()? {
                    'u' => {
                        let hex: String = chars.by_ref().take(4).collect();
                        out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                    }
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    other => out.push(other),
                },
                c => out.push(c),
            }
        }
        None
    }

    /// Ask the suite where it keeps the root's prepared levels and NavKit's outputs (`navkit where`).
    pub fn work_dir(&self, opfor_root: &Path) -> Result<PathBuf, String> {
        let out = self.run(&Self::navkit_where_args(opfor_root))?;
        Self::work_of(&out).ok_or_else(|| {
            format!(
                "{} navkit where: no work folder in `{}` (suite older than contract 2?)",
                self.exe.display(),
                out.trim()
            )
        })
    }

    /// Build contracted arguments for `stockmp all <level> --bots <n> --work <dir>`.
    #[must_use]
    pub fn stockmp_all_args(work_dir: &Path, level: &str, bots: u32) -> Vec<String> {
        vec![
            "stockmp".into(),
            "all".into(),
            level.into(),
            "--bots".into(),
            bots.to_string(),
            "--work".into(),
            work_dir.display().to_string(),
        ]
    }

    /// Build contracted arguments for `stockmp validate <level> --work <dir>`.
    #[must_use]
    pub fn stockmp_validate_args(work_dir: &Path, level: &str) -> Vec<String> {
        vec![
            "stockmp".into(),
            "validate".into(),
            level.into(),
            "--work".into(),
            work_dir.display().to_string(),
        ]
    }

    /// Build contracted arguments for `botmeasure <level> --work <dir>`.
    #[must_use]
    pub fn botmeasure_args(work_dir: &Path, level: &str) -> Vec<String> {
        vec![
            "botmeasure".into(),
            level.into(),
            "--work".into(),
            work_dir.display().to_string(),
        ]
    }

    /// Where a level's causeway nav file lives in battlefield-opfor (round CW13):
    /// `modules/<era>/ai/levels/<level>/<level>.cwnav`. The bake writes the `.cwscene` beside it.
    #[must_use]
    pub fn cwnav_path(bfo_root: &Path, era: &str, level: &str) -> PathBuf {
        bfo_root
            .join("modules")
            .join(era)
            .join("ai")
            .join("levels")
            .join(level)
            .join(format!("{level}.cwnav"))
    }

    /// Build contracted arguments for `causeway bake <level> --out <file.cwnav> --root <root>`.
    #[must_use]
    pub fn causeway_bake_args(bfo_root: &Path, era: &str, level: &str) -> Vec<String> {
        vec![
            "causeway".into(),
            "bake".into(),
            level.into(),
            "--out".into(),
            Self::cwnav_path(bfo_root, era, level).display().to_string(),
            "--root".into(),
            bfo_root.display().to_string(),
        ]
    }

    /// Build contracted arguments for `prepare_level <level> --root <root>` (round NAV-BAKE): NavKit's prepare of the
    /// level (objects, collision, ladders, spawns; a module level's era commons with it) and its terrain unpack, what
    /// `causeway bake` reads.
    #[must_use]
    pub fn prepare_level_args(bfo_root: &Path, level: &str) -> Vec<String> {
        vec![
            "prepare_level".into(),
            level.into(),
            "--root".into(),
            bfo_root.display().to_string(),
        ]
    }

    /// The `bc2-causeway` binary `causeway ...` forwards to: `BC2_CAUSEWAY_EXE`, else beside the suite binary.
    #[must_use]
    pub fn causeway_exe(&self) -> Option<PathBuf> {
        std::env::var_os("BC2_CAUSEWAY_EXE")
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| {
                let p = self.exe.with_file_name("bc2-causeway.exe");
                p.is_file().then_some(p)
            })
    }

    /// Execute a contracted suite command and return its stdout on exit 0.
    pub fn run(&self, args: &[String]) -> Result<String, String> {
        let out = Command::new(&self.exe)
            .args(args)
            .output()
            .map_err(|e| format!("run {} {}: {e}", self.exe.display(), args.join(" ")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            return Err(format!(
                "{} {} failed (exit {:?}): {}{}",
                self.exe.display(),
                args.join(" "),
                out.status.code(),
                stderr.trim(),
                if stderr.trim().is_empty() { stdout.trim() } else { "" }
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

/// CLI entrypoint: `opfor-cli suite-check [--opfor <dir>] [--suite-cli <exe>] [--json]`
pub fn cmd_suite_check(root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| root.to_path_buf());
    let override_path = flag_val(args, "--suite-cli");
    let json = args.iter().any(|a| a == "--json");

    let tool = SuiteTool::discover(&opfor, override_path).ok_or_else(|| {
        format!(
            "suite CLI (bfbc2.exe / bc2tools.exe) not found in {}\\utility (or pass --suite-cli)",
            opfor.display()
        )
    })?;
    let ver = tool.probe_version()?;
    if json {
        println!(
            "{{\"ok\":true,\"contract\":{},\"binary\":\"{}\",\"version\":\"{}\",\"path\":\"{}\"}}",
            SUITE_CONTRACT_VERSION,
            ver.binary_name,
            ver.as_semver(),
            tool.exe.display().to_string().replace('\\', "\\\\")
        );
    } else {
        println!(
            "[suite-check] PASS contract=v{} {} {} ({})",
            SUITE_CONTRACT_VERSION,
            ver.binary_name,
            ver.as_semver(),
            tool.exe.display()
        );
    }
    Ok(())
}

/// CLI entrypoint: `opfor-cli causeway-bake <level> [--era <era>] [--opfor <dir>] [--suite-cli <exe>]`.
///
/// Bakes the level's causeway nav file (and its `.cwscene`) from the locally prepared level through the suite
/// (`bc2tools causeway bake`) into `modules/<era>/ai/levels/<level>/`, where the host finds it
/// (docs/dev/explanation/bot-navigation.md). Nothing baked is committed: the files come from the user's game data.
pub fn cmd_causeway_bake(root: &Path, args: &[String]) -> Result<(), String> {
    // the level is the first argument (every flag takes a value)
    let level = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .ok_or("usage: opfor-cli causeway-bake <level> [--era <era>] [--opfor <dir>] [--suite-cli <exe>]")?
        .to_ascii_lowercase();
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| root.to_path_buf());
    let era = flag_val(args, "--era").map_or_else(|| "bfbc2".to_owned(), |p| p.display().to_string());
    let tool = SuiteTool::discover(&opfor, flag_val(args, "--suite-cli")).ok_or_else(|| {
        format!(
            "suite CLI (bfbc2.exe / bc2tools.exe) not found in {}\\utility (or pass --suite-cli)",
            opfor.display()
        )
    })?;
    tool.probe_version()?;
    let out = SuiteTool::cwnav_path(&opfor, &era, &level);
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let stdout = tool.run(&SuiteTool::causeway_bake_args(&opfor, &era, &level))?;
    print!("{stdout}");
    println!("[causeway-bake] {level}: {}", out.display());
    Ok(())
}

/// The `.cwnav` format a current bake has (round CONC-ALL): causeway's file 1.6, which writes the concealment
/// layer (`CONC`) in every bake, empty with its reason (`META` `conc_none`) for a level without ground cover.
pub const CWNAV_CURRENT: &str = "cwnav-1.6+CONC";

/// The baker's algorithm tags a current bake carries (round CW-V1-NAV): the `META` `baker` value past its name and
/// version, as causeway at the suite's pin ([`crate`]'s `SUITE_CAUSEWAY_REV`, opfor-bots `contract_tests.rs`
/// `BAKER_TAGS`) writes them. Equal tags, equal bytes for equal scenes; a bake with other tags was made by an older
/// (or newer) baker and is baked again, so an install never keeps a navmesh from before a baker fix.
pub const CWNAV_BAKER_TAGS: &str = "navmesh-5 hpa-1 cache-3 water-1 tact-1";

/// Whether a baked `.cwnav` is current (round CONC-ALL): `Err(why)` when it is missing, not a `.cwnav`, or a stale
/// bake without the concealment layer (`CONC`) - from before every bake carried one, so its missing ground cover
/// cannot be told from a level without any. A stale bake is re-baked by `causeway-bakes` (and so by the install
/// step `causeway-navmeshes`), and the host refuses it. Reads the container header and chunk table only
/// (causeway docs/06-format.md 6.1).
pub fn cwnav_current(path: &Path) -> Result<(), String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut head = [0u8; 64];
    f.read_exact(&mut head)
        .map_err(|e| format!("{}: not a .cwnav ({e})", path.display()))?;
    let u16_at = |o: usize| u16::from_le_bytes([head[o], head[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([head[o], head[o + 1], head[o + 2], head[o + 3]]);
    if &head[0..4] != b"CWNV" || u16_at(4) != 1 || u16_at(10) != 32 || u32_at(20) != 64 {
        return Err(format!("{}: not a .cwnav 1.x", path.display()));
    }
    let count = u32_at(16) as usize;
    if count > 4096 {
        return Err(format!("{}: chunk count {count}", path.display()));
    }
    let mut table = vec![0u8; count * 32];
    f.read_exact(&mut table)
        .map_err(|e| format!("{}: truncated chunk table ({e})", path.display()))?;
    let entries = table.as_chunks::<32>().0;
    if !entries.iter().any(|e| e.starts_with(b"CONC")) {
        return Err(format!(
            "{}: stale bake (.cwnav 1.{} without the concealment layer CONC; current is {CWNAV_CURRENT})",
            path.display(),
            u16_at(6)
        ));
    }
    // round CW-V1-NAV: the baker's algorithm tags (META `baker=<name> <version> <tags>`)
    let tags = entries
        .iter()
        .find(|e| e.starts_with(b"META"))
        .and_then(|e| {
            use std::io::{Seek, SeekFrom};
            let at = u64::from_le_bytes(e[8..16].try_into().ok()?);
            let size = u64::from_le_bytes(e[16..24].try_into().ok()?);
            if size > 1 << 20 {
                return None;
            }
            let mut meta = vec![0u8; usize::try_from(size).ok()?];
            f.seek(SeekFrom::Start(at)).ok()?;
            f.read_exact(&mut meta).ok()?;
            let text = String::from_utf8(meta).ok()?;
            text.lines()
                .find_map(|l| l.strip_prefix("baker="))
                .map(|b| b.split_whitespace().skip(2).collect::<Vec<_>>().join(" "))
        })
        .unwrap_or_default();
    if tags == CWNAV_BAKER_TAGS {
        Ok(())
    } else {
        Err(format!(
            "{}: stale bake (baker tags '{tags}', current is '{CWNAV_BAKER_TAGS}')",
            path.display()
        ))
    }
}

/// The installed bakes (`modules/<era>/ai/levels/<lv>/<lv>.cwnav`) that are not current ([`cwnav_current`]), with
/// why (round CONC-ALL).
#[must_use]
pub fn stale_cwnavs(opfor: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let Ok(mods) = std::fs::read_dir(opfor.join("modules")) else {
        return out;
    };
    let mut mods: Vec<PathBuf> = mods.flatten().map(|e| e.path()).collect();
    mods.sort();
    for m in mods {
        let Ok(levels) = std::fs::read_dir(m.join("ai").join("levels")) else {
            continue;
        };
        let mut levels: Vec<PathBuf> = levels.flatten().map(|e| e.path()).collect();
        levels.sort();
        for l in levels {
            let Some(name) = l.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let nav = l.join(format!("{name}.cwnav"));
            if nav.is_file()
                && let Err(why) = cwnav_current(&nav)
            {
                out.push((nav, why));
            }
        }
    }
    out
}

/// The eras `causeway-bakes` knows, in install order.
pub const CAUSEWAY_ERAS: &[&str] = &["bfbc2", "vietnam", "bfbc1", "bf1943"];

/// The installed multiplayer levels of an era whose injected bots navigate on causeway (round NAV-BAKE): every
/// level the host can load by name, so the bake's folder is the host's slug.
/// - `bfbc2`: the MP levels of `engine\Dist` and `engine\Package` (`mp_*`, and the Package-only `bc1_*` maps);
/// - `vietnam`, `bfbc1`: as `mp-navmeshes` finds them;
/// - `bf1943`: every level of `modules\bf1943\levels` (Wake, Guadalcanal, Iwo Jima, Coral Sea).
#[must_use]
pub fn causeway_levels_for_era(opfor: &Path, era: &str) -> Vec<String> {
    let listed = |dir: &Path, prefix: &str| -> Vec<String> {
        std::fs::read_dir(dir)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().join("level-00.fbrb").is_file())
                    .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
                    .filter(|n| n.starts_with(prefix) && !n.ends_with("_common"))
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut out: std::collections::BTreeSet<String> = match era {
        "bfbc2" | "vietnam" | "bfbc1" => crate::stockmp_ai::discover_mp_levels_for_era(opfor, era)
            .into_iter()
            .collect(),
        "bf1943" => listed(&opfor.join("modules").join("bf1943").join("levels"), "")
            .into_iter()
            .collect(),
        _ => std::collections::BTreeSet::new(),
    };
    if era == "bfbc2" {
        out.extend(listed(&opfor.join("engine").join("Package").join("levels"), "bc1_"));
    }
    out.into_iter().collect()
}

/// CLI entrypoint: `opfor-cli causeway-bakes [--era bfbc2,vietnam,bfbc1,bf1943|all] [--levels a,b] [--force]
/// [--threads <n>] [--keep-prepared] [--opfor <dir>] [--suite-cli <exe>]` (round NAV-BAKE, NAV-CONSOLE-01).
///
/// Bakes the causeway nav file of every installed MP level of the eras (one at a time) into
/// `modules/<era>/ai/levels/<level>/<level>.cwnav` (with its `.cwscene`), where the host finds it: the level is
/// prepared (`prepare_level`: NavKit's prepare with the era's own common bundles, and the terrain), baked
/// (`causeway bake`), and its prepared copy deleted again (as `mp-navmeshes` does). A level with a current bake is
/// skipped unless `--force`; a stale one (no `CONC`, [`cwnav_current`]; round CONC-ALL) is baked again, and a bake
/// that comes out without `CONC` counts as failed. Like `mp-navmeshes`, a missing suite binary (or `bc2-causeway.exe` beside it) skips the step,
/// and a level that fails is reported and the rest go on; the host falls back to the level's `.hpd` there. Nothing
/// is committed: the files come from the user's own game data.
pub fn cmd_causeway_bakes(root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| root.to_path_buf());
    let force = args.iter().any(|a| a == "--force");
    let keep = args.iter().any(|a| a == "--keep-prepared");
    let text = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map(|s| s.trim().to_ascii_lowercase())
    };
    let eras: Vec<&str> = match text("--era").as_deref() {
        None | Some("all") => CAUSEWAY_ERAS.to_vec(),
        Some(list) => CAUSEWAY_ERAS
            .iter()
            .copied()
            .filter(|e| list.split(',').any(|x| x.trim() == *e))
            .collect(),
    };
    let only: Option<Vec<String>> = text("--levels").map(|s| s.split(',').map(|x| x.trim().to_owned()).collect());
    let threads = text("--threads");
    let Some(tool) = SuiteTool::discover(&opfor, flag_val(args, "--suite-cli")) else {
        println!("[causeway] suite binary (bc2tools.exe / bfbc2.exe) not found; skipping the causeway bakes");
        return Ok(());
    };
    if tool.causeway_exe().is_none() {
        println!(
            "[causeway] bc2-causeway.exe not found beside {} (or BC2_CAUSEWAY_EXE); skipping the causeway bakes",
            tool.exe.display()
        );
        return Ok(());
    }
    tool.probe_version()?;
    let work = crate::stockmp_ai::suite_work(&tool.exe, &opfor);
    let (mut baked, mut skipped, mut failed) = (0usize, 0usize, Vec::<String>::new());
    let mut restaled = 0usize;
    for era in eras {
        for lv in causeway_levels_for_era(&opfor, era) {
            if only.as_ref().is_some_and(|o| !o.contains(&lv)) {
                continue;
            }
            let out = SuiteTool::cwnav_path(&opfor, era, &lv);
            if out.is_file() && !force {
                match cwnav_current(&out) {
                    Ok(()) => {
                        skipped += 1;
                        continue;
                    }
                    Err(why) => {
                        println!("[causeway] ({era}) {lv}: {why}; baking it again");
                        restaled += 1;
                    }
                }
            }
            if let Some(dir) = out.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            println!("[causeway] ({era}) {lv}: preparing and baking ...");
            let mut bake = SuiteTool::causeway_bake_args(&opfor, era, &lv);
            if let Some(t) = &threads {
                bake.extend(["--threads".to_owned(), t.clone()]);
            }
            // the gate (round CONC-ALL): a bake without the concealment layer is not a bake
            let r = tool
                .run(&SuiteTool::prepare_level_args(&opfor, &lv))
                .and_then(|_| tool.run(&bake))
                .and_then(|stdout| cwnav_current(&out).map(|()| stdout));
            match r {
                Ok(stdout) => {
                    print!("{stdout}");
                    baked += 1;
                }
                Err(e) => {
                    eprintln!("[causeway] ({era}) WARN: {lv}: {e}");
                    failed.push(format!("{era}/{lv}"));
                }
            }
            // the prepared copy is scratch (hundreds of MB a level): gone again, as mp-navmeshes leaves it
            if !keep && let Some(w) = &work {
                let _ = std::fs::remove_dir_all(w.join("levels").join(&lv));
            }
        }
    }
    println!(
        "[causeway] Done: baked {baked} ({restaled} of them stale bakes again), skipped {skipped} (current), failed {}.",
        failed.len()
    );
    if !failed.is_empty() {
        println!("[causeway] Failed (their bots use the .hpd): {}", failed.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A container header + chunk table with these chunk ids (what [`cwnav_current`] reads); a `META` chunk holds a
    /// `baker` line with the current tags.
    fn fake_cwnav(dir: &Path, name: &str, minor: u16, ids: &[&[u8; 4]]) -> PathBuf {
        fake_cwnav_baked(dir, name, minor, ids, CWNAV_BAKER_TAGS)
    }

    /// [`fake_cwnav`] with the `META` `baker` line's algorithm tags.
    fn fake_cwnav_baked(dir: &Path, name: &str, minor: u16, ids: &[&[u8; 4]], tags: &str) -> PathBuf {
        let mut b = Vec::new();
        b.extend_from_slice(b"CWNV");
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&minor.to_le_bytes());
        b.extend_from_slice(&64u16.to_le_bytes());
        b.extend_from_slice(&32u16.to_le_bytes());
        b.extend_from_slice(&[1, 1, 0, 0]);
        b.extend_from_slice(&(ids.len() as u32).to_le_bytes());
        b.extend_from_slice(&64u32.to_le_bytes());
        b.resize(64, 0);
        let meta = format!("scene_hash=0\nbaker=causeway-build 0.1.0 {tags}\n").into_bytes();
        let payload = (64 + 32 * ids.len()) as u64;
        for id in ids {
            let mut e = [0u8; 32];
            e[0..4].copy_from_slice(*id);
            if *id == b"META" {
                e[8..16].copy_from_slice(&payload.to_le_bytes());
                e[16..24].copy_from_slice(&(meta.len() as u64).to_le_bytes());
            }
            b.extend_from_slice(&e);
        }
        if ids.contains(&b"META") {
            b.extend_from_slice(&meta);
        }
        let p = dir.join(name);
        std::fs::write(&p, b).unwrap();
        p
    }

    #[test]
    fn a_cwnav_from_another_baker_is_stale() {
        let root = std::env::temp_dir().join(format!("opfor-cw-v1-nav-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let d = root
            .join("modules")
            .join("bfbc2")
            .join("ai")
            .join("levels")
            .join("mp_004");
        std::fs::create_dir_all(&d).unwrap();
        let ids: &[&[u8; 4]] = &[b"CLAS", b"TILE", b"CONC", b"META"];
        // the Dec 4 bakes' kind: CONC, but navmesh-4 (one baker fix behind)
        let old = fake_cwnav_baked(&d, "mp_004.cwnav", 6, ids, "navmesh-4 hpa-1 cache-3 water-1 tact-1");
        let why = cwnav_current(&old).unwrap_err();
        assert!(why.contains("stale bake (baker tags 'navmesh-4"), "{why}");
        // no META: no baker named, stale
        let bare = fake_cwnav_baked(&d, "bare.cwnav", 6, &[b"CLAS", b"CONC"], CWNAV_BAKER_TAGS);
        assert!(cwnav_current(&bare).is_err());
        let cur = fake_cwnav(&d, "cur.cwnav", 6, ids);
        assert!(cwnav_current(&cur).is_ok());
        assert_eq!(
            stale_cwnavs(&root).len(),
            1,
            "only <lv>/<lv>.cwnav is an installed bake"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The tags here and opfor-bots' runtime contract (`BAKER_TAGS`, the pinned causeway's baker) move together.
    #[test]
    fn the_baker_tags_are_the_runtime_contracts() {
        let contract = include_str!("../../opfor-bots/src/contract_tests.rs");
        let line = contract
            .lines()
            .find(|l| l.starts_with("const BAKER_TAGS: &str = "))
            .expect("BAKER_TAGS in contract_tests.rs");
        assert_eq!(line, format!("const BAKER_TAGS: &str = \"{CWNAV_BAKER_TAGS}\";"));
    }

    #[test]
    fn a_cwnav_without_conc_is_stale_and_found_in_the_install() {
        let root = std::env::temp_dir().join(format!("opfor-conc-all-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let lv = |era: &str, l: &str| {
            let d = root.join("modules").join(era).join("ai").join("levels").join(l);
            std::fs::create_dir_all(&d).unwrap();
            d
        };
        let cur = fake_cwnav(
            &lv("bfbc2", "mp_005"),
            "mp_005.cwnav",
            6,
            &[b"CLAS", b"TILE", b"CONC", b"META"],
        );
        let old = fake_cwnav(
            &lv("bfbc2", "mp_004"),
            "mp_004.cwnav",
            5,
            &[b"CLAS", b"TILE", b"TACT", b"META"],
        );
        // a 1.5 bake of a level with grass had CONC: current (with the current baker)
        let grass = fake_cwnav(
            &lv("vietnam", "nam_mp_002cq"),
            "nam_mp_002cq.cwnav",
            5,
            &[b"CLAS", b"CONC", b"META"],
        );
        assert!(cwnav_current(&cur).is_ok());
        assert!(cwnav_current(&grass).is_ok());
        let why = cwnav_current(&old).unwrap_err();
        assert!(
            why.contains("stale bake (.cwnav 1.5 without the concealment layer CONC"),
            "{why}"
        );
        assert!(cwnav_current(&root.join("none.cwnav")).is_err());
        std::fs::write(root.join("junk.cwnav"), b"CWSC").unwrap();
        assert!(cwnav_current(&root.join("junk.cwnav")).is_err());
        let stale = stale_cwnavs(&root);
        assert_eq!(stale.len(), 1, "{stale:?}");
        assert_eq!(stale[0].0, old);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn parses_bfbc2_and_bc2tools_versions_and_enforces_minimum() {
        let v1 = SuiteVersion::parse("bfbc2 0.39.0\n").unwrap();
        assert_eq!(v1.binary_name, "bfbc2");
        assert_eq!(v1.as_semver(), "0.39.0");
        assert!(v1.meets_minimum());

        // contract 2 (--root, navkit where): the 0.38 releases are too old
        assert!(!SuiteVersion::parse("bfbc2 0.38.0").unwrap().meets_minimum());

        let v2 = SuiteVersion::parse("bc2tools 0.39.2-dev").unwrap();
        assert_eq!(v2.binary_name, "bc2tools");
        assert!(v2.meets_minimum());

        let old = SuiteVersion::parse("bfbc2 0.37.9").unwrap();
        assert!(!old.meets_minimum());

        assert!(SuiteVersion::parse("").is_err());
        assert!(SuiteVersion::parse("bfbc2 notaversion").is_err());
    }

    #[test]
    fn builds_the_causeway_bake_args_and_the_cwnav_path() {
        let root = Path::new(r"C:fo");
        let nav = [r"C:fo", "modules", "bfbc2", "ai", "levels", "mp_005", "mp_005.cwnav"]
            .iter()
            .collect::<PathBuf>();
        assert_eq!(SuiteTool::cwnav_path(root, "bfbc2", "mp_005"), nav);
        assert_eq!(
            SuiteTool::causeway_bake_args(root, "bfbc2", "mp_005"),
            [
                "causeway".to_owned(),
                "bake".into(),
                "mp_005".into(),
                "--out".into(),
                nav.display().to_string(),
                "--root".into(),
                r"C:fo".into()
            ]
        );
    }

    #[test]
    fn builds_contracted_navkit_stockmp_and_botmeasure_args() {
        let root = Path::new(r"C:\OPFOR");
        assert_eq!(
            SuiteTool::navkit_prepare_args(root, "mp_005"),
            ["navkit", "prepare", "mp_005", "--root", r"C:\OPFOR"]
        );
        assert_eq!(
            SuiteTool::navkit_sample_offline_args(root, "mp_005", true),
            [
                "navkit",
                "sample",
                "mp_005",
                "--offline",
                "--vehicle",
                "--root",
                r"C:\OPFOR"
            ]
        );
        assert_eq!(
            SuiteTool::navkit_build_args(root, "mp_005"),
            ["navkit", "build", "mp_005", "--root", r"C:\OPFOR"]
        );
        assert_eq!(
            SuiteTool::stockmp_all_args(root, "mp_002", 8),
            ["stockmp", "all", "mp_002", "--bots", "8", "--work", r"C:\OPFOR"]
        );
        assert_eq!(
            SuiteTool::stockmp_validate_args(root, "mp_002"),
            ["stockmp", "validate", "mp_002", "--work", r"C:\OPFOR"]
        );
        assert_eq!(
            SuiteTool::botmeasure_args(root, "mp_002"),
            ["botmeasure", "mp_002", "--work", r"C:\OPFOR"]
        );
    }

    /// Contract 2 (round BFO-DATA4): the root by `--root`, `navvehicle build`, and `navkit where`'s work folder.
    #[test]
    fn builds_contract_2_args_and_reads_the_work_folder() {
        let root = Path::new(r"C:\bfo");
        assert_eq!(
            SuiteTool::navvehicle_build_args(root, "wake_island_s"),
            [
                "navvehicle",
                "build",
                "wake_island_s",
                "--sectors",
                "all",
                "--root",
                r"C:\bfo"
            ]
        );
        assert_eq!(
            SuiteTool::navkit_where_args(root),
            ["navkit", "where", "--root", r"C:\bfo"]
        );
        let line = r#"{"game":"C:\\bfo\\engine","root":"C:\\bfo","work":"D:\\data\\work\\prepared-levels\\bfo"}"#;
        assert_eq!(
            SuiteTool::work_of(line),
            Some(PathBuf::from(r"D:\data\work\prepared-levels\bfo"))
        );
        assert_eq!(
            SuiteTool::work_of(r#"{"work": "caf\u00e9"}"#),
            Some(PathBuf::from("café"))
        );
        assert_eq!(SuiteTool::work_of("usage: navkit ..."), None);
        assert_eq!(SuiteTool::work_of(r#"{"work":""}"#), None);
    }
}
