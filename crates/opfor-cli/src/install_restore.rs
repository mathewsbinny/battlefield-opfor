//! Uninstall back to the folder as it was before the install (round UNINSTALL-RESTORE, the user's ruling of
//! 2026-12-11): `opfor-cli uninstall --era all` (or `install --uninstall --era all`) leaves the install folder exactly
//! as it was before Setup first ran in it; `--keep-settings` keeps the player's settings and saves ([`is_setting`]).
//!
//! Three parts:
//! - **The pre-install record** (`ledger\pre-install.tsv`, pre-images in `ledger\pre-install\<sha256>.bin`): written
//!   by the first install run, before any step writes. It lists the folders and files that were there under the
//!   folders the installer and the engine write ([`SWEEP_ROOTS`]), with each file's bytes, and the settings files of
//!   `config\` ([`SETTINGS_FILES`]) with their bytes or as absent. An install made before this round (a `ledger\`
//!   already there, no record) is a *legacy* install: what it left under `engine\`, `cache\`, `modules\` and `user\` was
//!   made by the installer or the game, so the record lists none of it.
//! - **Step capture**: the core steps that wrote outside the ledger ([`capture_spec`]: `stage-engine`,
//!   `bootstrap-cache`, `input-maps`, `build-hub`, `bfbc2-menus`, `sync-cache`) now record what they wrote. Each step's
//!   folders are listed (size, time) before it runs; after it, every file it created or changed there is recorded in
//!   the ledger under the step's own owner (`opfor:core:<step>`): a file no owner held is adopted with the bytes it had
//!   before the install (the pre-install record's, or none), and a file an owner held already is restated by the
//!   owner on top (its prior, the file from before the install, stays). That makes the menus' `modules\bfbc2\
//!   manifest.toml` the `stage-engine` owner's, under `write-manifests`' layer, so an uninstall removes it.
//! - **The full uninstall** ([`restore_all`]): every file the ledger holds goes back to what was there before its first
//!   owner (removed when nothing was); then everything under [`SWEEP_ROOTS`] that the pre-install record does not list
//!   is removed (the engine's logs and flags, the eras' work files), the files it lists get their recorded bytes back,
//!   the `config\` settings files too, the new folders go, and `ledger\` itself (the ledger store, `state.toml`,
//!   `step-cache.json`, the pre-install record) is removed last. With `--keep-settings` the files [`is_setting`] names
//!   are left exactly as they are.
//!
//! Outside the install folder nothing is touched: the stock BFBC2 folder is never written, and the per-era game
//! settings the engine keeps under `Documents\Battlefield OPFOR\<era>` (the default `[paths] userdata`) stay.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use xenolith_ledger::ledger::Adopt;

use super::open_ledger;

/// The pre-install record's format line.
const FORMAT: &str = "opfor-preinstall/1";

/// The folders the installer and the engine write (all gitignored, none in the release zip). Swept by the full
/// uninstall against the pre-install record. `ledger\` is not one: it is removed whole, last.
pub const SWEEP_ROOTS: [&str; 5] = ["engine", "cache", "modules", "work", "user"];

/// The settings files under `config\` the Hub, the launcher and the host write or the player edits: kept by
/// `--keep-settings`, otherwise put back as they were before the install (or removed when they were not there).
/// - `opfor.ini`: the host's and Hub's options (`[paths]`, `[input]`, `[dev]`, ...), edited by the player;
/// - `display.ini`: the Hub's resolution / fullscreen choice (`save_display`);
/// - `maps.ini`: the offline match catalogue the server browser reads;
/// - `launch.ini`: the Hub's handoff to the engine (player name, clan tag, era, level);
/// - `opfor_console_aimer*.ini`: each console game's aim-assist values `extract-console-aimer(s)` writes from the
///   player's discs (`opfor_vfs::aimer_sets::AIMER_SET_INIS`: BFBC2, BF1943, Onslaught, BFBC1).
pub const SETTINGS_FILES: [&str; 8] = [
    "config/opfor.ini",
    "config/display.ini",
    "config/maps.ini",
    "config/launch.ini",
    "config/opfor_console_aimer.ini",
    "config/opfor_console_aimer_bf1943.ini",
    "config/opfor_console_aimer_onslaught.ini",
    "config/opfor_console_aimer_bfbc1.ini",
];

/// Whether `rel` (install-relative, `/`-separated) is one of the player's settings or saves: the [`SETTINGS_FILES`],
/// and everything under `user\` but its logs (`profile.ini`, `stats.txt` / `stats_campaign.txt` and each era's
/// folder of them, `eras\` (the console eras' state and game settings), `base_bfbc2\`, `onslaught_times.ini`, and
/// `docs\` when `[paths] userdata` points the game's Documents there). `user\logs\` (the host's log, crash records,
/// captures) is not kept.
#[must_use]
pub fn is_setting(rel: &str) -> bool {
    let low = rel.replace('\\', "/").to_ascii_lowercase();
    SETTINGS_FILES.contains(&low.as_str()) || (low.starts_with("user/") && !low.starts_with("user/logs/"))
}

/// The ledger owner and the folders (or files) of a core step whose writes are captured; None: the step writes
/// through the ledger itself (`write-manifests`, the BF1943+ overlay) or is an era's.
#[must_use]
pub fn capture_spec(step: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match step {
        // the staged runtime, the Hub logos, the BFBC2 / Vietnam menus (and the bfbc2 manifest), Vietnam's levels
        "stage-engine" => (
            "opfor:core:stage-engine",
            &["engine", "modules/hub", "modules/bfbc2", "modules/vietnam"][..],
        ),
        "bootstrap-cache" => ("opfor:core:bootstrap-cache", &["cache"][..]),
        "input-maps" => ("opfor:core:input-maps", &["cache/input"][..]),
        "build-hub" => ("opfor:core:build-hub", &["modules/hub"][..]),
        "bfbc2-menus" => ("opfor:core:bfbc2-menus", &["modules/bfbc2", "modules/vietnam"][..]),
        "sync-cache" => ("opfor:core:sync-cache", &["cache", "ledger/state.toml"][..]),
        _ => return None,
    })
}

/// The owners of [`capture_spec`], in install order.
#[cfg(test)]
pub const CAPTURE_OWNERS: [&str; 6] = [
    "opfor:core:stage-engine",
    "opfor:core:bootstrap-cache",
    "opfor:core:input-maps",
    "opfor:core:build-hub",
    "opfor:core:bfbc2-menus",
    "opfor:core:sync-cache",
];

pub(super) type Stat = (u64, u128);

fn stat_of(p: &Path) -> Option<Stat> {
    let m = fs::metadata(p).ok()?;
    let t = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Some((m.len(), t))
}

/// Every file under `opfor\<rel>` (or that one file), install-relative and `/`-separated, with its size and time.
pub(super) fn scan(opfor: &Path, rels: &[&str]) -> BTreeMap<String, Stat> {
    fn walk(opfor: &Path, dir: &Path, out: &mut BTreeMap<String, Stat>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                walk(opfor, &p, out);
            } else if ft.is_file()
                && let Some(st) = stat_of(&p)
            {
                out.insert(rel_of(opfor, &p), st);
            }
        }
    }
    let mut out = BTreeMap::new();
    for r in rels {
        let p = opfor.join(r);
        if p.is_file() {
            if let Some(st) = stat_of(&p) {
                out.insert((*r).to_string(), st);
            }
        } else {
            walk(opfor, &p, &mut out);
        }
    }
    out
}

fn rel_of(opfor: &Path, p: &Path) -> String {
    p.strip_prefix(opfor).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// Every folder under `opfor\<root>` (the root included when it is there), install-relative.
pub(super) fn dirs_under(opfor: &Path, root: &str) -> Vec<String> {
    fn walk(opfor: &Path, dir: &Path, out: &mut Vec<String>) {
        out.push(rel_of(opfor, dir));
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                walk(opfor, &e.path(), out);
            }
        }
    }
    let mut out = Vec::new();
    let p = opfor.join(root);
    if p.is_dir() {
        walk(opfor, &p, &mut out);
    }
    out
}

// ------------------------------------------------------------------------------------------------ pre-install record

/// What was in the install folder before the first install run (see the module docs).
#[derive(Debug, Default, Clone)]
pub struct PreInstall {
    /// An install from before this record existed: the sweep roots' contents were not recorded.
    pub legacy: bool,
    /// The folders under the sweep roots.
    pub dirs: BTreeSet<String>,
    /// The files under the sweep roots and the settings files that were there: their pre-image's sha256 (None: listed
    /// only, `work\`).
    pub files: BTreeMap<String, Option<String>>,
    /// The settings files that were not there.
    pub absent: BTreeSet<String>,
}

impl PreInstall {
    #[must_use]
    pub fn path(opfor: &Path) -> PathBuf {
        opfor.join("ledger").join("pre-install.tsv")
    }

    fn blob_dir(opfor: &Path) -> PathBuf {
        opfor.join("ledger").join("pre-install")
    }

    /// The record, when there is one.
    #[must_use]
    pub fn load(opfor: &Path) -> Option<Self> {
        let text = fs::read_to_string(Self::path(opfor)).ok()?;
        let mut lines = text.lines();
        if lines.next()? != FORMAT {
            return None;
        }
        let mut rec = Self::default();
        for line in lines {
            let mut f = line.split('\t');
            match (f.next(), f.next(), f.next()) {
                (Some("legacy"), Some(v), _) => rec.legacy = v == "1",
                (Some("dir"), Some(d), _) => {
                    rec.dirs.insert(d.to_string());
                }
                (Some("file"), Some(r), sha) => {
                    rec.files
                        .insert(r.to_string(), sha.filter(|s| *s != "-").map(str::to_string));
                }
                (Some("absent"), Some(r), _) => {
                    rec.absent.insert(r.to_string());
                }
                _ => {}
            }
        }
        Some(rec)
    }

    /// The bytes `rel` had before the install (None: it was not there, or only its name was kept).
    #[must_use]
    pub fn preimage(&self, opfor: &Path, rel: &str) -> Option<Vec<u8>> {
        let low = rel.to_ascii_lowercase();
        let sha = self
            .files
            .iter()
            .find(|(r, _)| r.to_ascii_lowercase() == low)?
            .1
            .as_ref()?;
        fs::read(Self::blob_dir(opfor).join(format!("{sha}.bin"))).ok()
    }

    fn listed(&self, rel: &str) -> Option<&Option<String>> {
        let low = rel.to_ascii_lowercase();
        self.files
            .iter()
            .find(|(r, _)| r.to_ascii_lowercase() == low)
            .map(|(_, v)| v)
    }

    /// Takes the record when there is none yet (the first install run, before any step writes). Returns whether it
    /// was written now.
    ///
    /// # Errors
    /// A file that cannot be read or a record that cannot be written.
    pub fn ensure(opfor: &Path) -> Result<bool, String> {
        if Self::path(opfor).is_file() {
            return Ok(false);
        }
        let ledger = opfor.join("ledger");
        let legacy = ["step-cache.json", "state.toml", "opfor"]
            .iter()
            .any(|n| ledger.join(n).exists());
        let mut rec = Self {
            legacy,
            ..Self::default()
        };
        let blobs = Self::blob_dir(opfor);
        let keep = |rel: &str, rec: &mut Self| -> Result<(), String> {
            let p = opfor.join(rel);
            let bytes = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
            let sha = xenolith_ledger::sha256::hex(&bytes);
            let b = blobs.join(format!("{sha}.bin"));
            if !b.is_file() {
                fs::create_dir_all(&blobs).map_err(|e| format!("mkdir {}: {e}", blobs.display()))?;
                xenolith_ledger::atomic::write(&b, &[&bytes]).map_err(|e| format!("write {}: {e}", b.display()))?;
            }
            rec.files.insert(rel.to_string(), Some(sha));
            Ok(())
        };
        for root in SWEEP_ROOTS {
            // a legacy install's engine\ / cache\ / modules\ / user\ are the installer's and the game's own
            if legacy && root != "work" {
                continue;
            }
            for d in dirs_under(opfor, root) {
                rec.dirs.insert(d);
            }
            for rel in scan(opfor, &[root]).into_keys() {
                if root == "work" {
                    // the eras' work files: listed (kept), not copied
                    rec.files.insert(rel, None);
                } else {
                    keep(&rel, &mut rec)?;
                }
            }
        }
        for rel in SETTINGS_FILES {
            if opfor.join(rel).is_file() {
                keep(rel, &mut rec)?;
            } else {
                rec.absent.insert(rel.to_string());
            }
        }
        let mut out = format!("{FORMAT}\nlegacy\t{}\n", u8::from(rec.legacy));
        for d in &rec.dirs {
            out.push_str(&format!("dir\t{d}\n"));
        }
        for (r, sha) in &rec.files {
            out.push_str(&format!("file\t{r}\t{}\n", sha.as_deref().unwrap_or("-")));
        }
        for r in &rec.absent {
            out.push_str(&format!("absent\t{r}\n"));
        }
        let p = Self::path(opfor);
        fs::create_dir_all(&ledger).map_err(|e| format!("mkdir {}: {e}", ledger.display()))?;
        xenolith_ledger::atomic::write(&p, &[out.as_bytes()]).map_err(|e| format!("write {}: {e}", p.display()))?;
        Ok(true)
    }
}

// ------------------------------------------------------------------------------------------------------ step capture

/// A core step's folders as they were before it ran (see [`capture_spec`]).
pub struct StepCapture {
    step: String,
    owner: &'static str,
    scope: &'static [&'static str],
    before: BTreeMap<String, Stat>,
}

impl StepCapture {
    /// Lists the step's folders; None for a step that is not captured.
    #[must_use]
    pub fn begin(opfor: &Path, step: &str) -> Option<Self> {
        let (owner, scope) = capture_spec(step)?;
        Some(Self {
            step: step.to_string(),
            owner,
            scope,
            before: scan(opfor, scope),
        })
    }

    /// Records what the step created or changed in its folders: unowned files adopted by the step's owner (with the
    /// bytes from before the install, or none), owned ones restated by the owner on top. Returns a one-line summary.
    ///
    /// # Errors
    /// The ledger refused the adoption (or could not be opened).
    pub fn finish(self, opfor: &Path) -> Result<String, String> {
        let after = scan(opfor, self.scope);
        let changed: Vec<String> = after
            .iter()
            .filter(|(k, v)| self.before.get(*k) != Some(*v))
            .map(|(k, _)| k.clone())
            .collect();
        if changed.is_empty() {
            return Ok(format!("{}: nothing new to record", self.owner));
        }
        let mut led = open_ledger(opfor)?;
        let owners: Vec<String> = led.records().map_err(|e| format!("ledger: {e}"))?.into_keys().collect();
        let mut owned = BTreeSet::new();
        for o in &owners {
            for f in led.owner_files(o).map_err(|e| format!("ledger: {e}"))? {
                owned.insert(f.to_ascii_lowercase());
            }
        }
        let pre = PreInstall::load(opfor);
        let mut adopt = Vec::new();
        let mut restate = Vec::new();
        for rel in changed {
            if owned.contains(&rel.to_ascii_lowercase()) {
                restate.push(rel);
            } else {
                // `adopt` takes the file as it is now, over the bytes it had before the install (none: it was new)
                let prior = pre.as_ref().and_then(|p| p.preimage(opfor, &rel));
                adopt.push(Adopt { rel, prior });
            }
        }
        if !adopt.is_empty() {
            led.adopt(self.owner, &adopt, &[])
                .map_err(|e| format!("ledger: {} adopting {}'s files: {e}", self.owner, self.step))?;
        }
        let mut restated = 0usize;
        let mut notes = Vec::new();
        for rel in &restate {
            let top = led.holders(rel).map_err(|e| format!("ledger: {e}"))?.pop();
            let Some(top) = top else { continue };
            match led.restate(&top, rel, true, None, &format!("rewritten by {}", self.step)) {
                Ok(()) => restated += 1,
                Err(e) => notes.push(format!("{rel}: {e}")),
            }
        }
        for n in &notes {
            println!("  [ledger] warning: {n}");
        }
        Ok(format!(
            "{}: {} new file(s) recorded, {restated} rewritten file(s) restated",
            self.owner,
            adopt.len()
        ))
    }
}

// --------------------------------------------------------------------------------------------------- full uninstall

/// What a full uninstall did (or, dry, would do).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RestoreReport {
    /// Files written back to their bytes from before the install.
    pub restored: usize,
    /// Files removed (the installer's, the engine's).
    pub removed: usize,
    /// Settings and saves left as they are (`--keep-settings`).
    pub kept: Vec<String>,
    /// Folders removed.
    pub dirs_removed: usize,
}

fn write_back(p: &Path, bytes: &[u8], dry_run: bool) -> Result<bool, String> {
    if fs::read(p).ok().as_deref() == Some(bytes) {
        return Ok(false);
    }
    if !dry_run {
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
        }
        xenolith_ledger::atomic::write(p, &[bytes]).map_err(|e| format!("write {}: {e}", p.display()))?;
    }
    Ok(true)
}

fn remove(p: &Path, dry_run: bool) -> Result<bool, String> {
    if !p.is_file() {
        return Ok(false);
    }
    if !dry_run {
        fs::remove_file(p).map_err(|e| format!("remove {}: {e}", p.display()))?;
    }
    Ok(true)
}

/// `--era all`: the install folder back to the pre-install record (see the module docs); `keep_settings` leaves the
/// [`is_setting`] files as they are. `dry_run` writes nothing and counts what it would do.
///
/// # Errors
/// The ledger cannot be read, a pre-image is missing, or a file cannot be written or removed (rerun: every step is
/// idempotent, and the ledger is removed only at the end).
pub fn restore_all(opfor: &Path, keep_settings: bool, dry_run: bool) -> Result<RestoreReport, String> {
    let mut rep = RestoreReport::default();
    let pre = PreInstall::load(opfor);

    // 1. every file the ledger holds: back to what was there before its first owner
    let mut handled: BTreeSet<String> = BTreeSet::new();
    let ledger_dir = opfor.join("ledger");
    if ledger_dir.join("opfor").is_dir() {
        let led = open_ledger(opfor)?;
        let owners: Vec<String> = led.records().map_err(|e| format!("ledger: {e}"))?.into_keys().collect();
        let mut files: BTreeMap<String, String> = BTreeMap::new();
        for o in &owners {
            for f in led.owner_files(o).map_err(|e| format!("ledger: {e}"))? {
                files.entry(f.to_ascii_lowercase()).or_insert(f);
            }
        }
        for rel in files.values() {
            if keep_settings && is_setting(rel) {
                continue;
            }
            handled.insert(rel.to_ascii_lowercase());
            let p = opfor.join(rel);
            match led.original(rel).map_err(|e| format!("ledger: {e}"))? {
                Some(blob) => {
                    let bytes = fs::read(&blob)
                        .map_err(|e| format!("{rel}: the file from before the install ({}): {e}", blob.display()))?;
                    if write_back(&p, &bytes, dry_run)? {
                        rep.restored += 1;
                    }
                }
                None => {
                    if remove(&p, dry_run)? {
                        rep.removed += 1;
                    }
                }
            }
        }
    }

    // 2. the folders the installer and the engine write: what the record lists comes back, the rest goes
    let pre_ref = pre.as_ref();
    for root in SWEEP_ROOTS {
        // a legacy install's work\ is not swept (the eras' work files of a checkout may be the developer's)
        if pre_ref.is_none_or(|p| p.legacy) && root == "work" {
            continue;
        }
        for rel in scan(opfor, &[root]).into_keys() {
            // put back by step 1 (a dry run counts it once)
            if dry_run && handled.contains(&rel.to_ascii_lowercase()) {
                continue;
            }
            let p = opfor.join(&rel);
            match pre_ref.and_then(|r| r.listed(&rel)) {
                Some(Some(_)) => {
                    if keep_settings && is_setting(&rel) {
                        rep.kept.push(rel);
                        continue;
                    }
                    let bytes = pre_ref
                        .and_then(|r| r.preimage(opfor, &rel))
                        .ok_or_else(|| format!("{rel}: its pre-install copy is missing"))?;
                    if write_back(&p, &bytes, dry_run)? {
                        rep.restored += 1;
                    }
                }
                Some(None) => {}
                None => {
                    if keep_settings && is_setting(&rel) {
                        rep.kept.push(rel);
                    } else if remove(&p, dry_run)? {
                        rep.removed += 1;
                    }
                }
            }
        }
    }
    // the listed files that are gone, and the settings files of config\
    if let Some(r) = pre_ref {
        for (rel, sha) in &r.files {
            if sha.is_none() || (keep_settings && is_setting(rel)) {
                continue;
            }
            // a file under a swept folder that is there was put back by the sweep above
            let swept = SWEEP_ROOTS.iter().any(|root| rel.starts_with(&format!("{root}/")));
            if swept && opfor.join(rel).is_file() {
                continue;
            }
            let bytes = r
                .preimage(opfor, rel)
                .ok_or_else(|| format!("{rel}: its pre-install copy is missing"))?;
            if write_back(&opfor.join(rel), &bytes, dry_run)? {
                rep.restored += 1;
            }
        }
        for rel in &r.absent {
            if keep_settings {
                if opfor.join(rel).is_file() {
                    rep.kept.push(rel.clone());
                }
            } else if remove(&opfor.join(rel), dry_run)? {
                rep.removed += 1;
            }
        }
    } else {
        // no record (an install from before UNINSTALL-RESTORE, never re-run): config\ is left as it is
        println!(
            "[install:uninstall] no pre-install record: config\\ is left as it is (its settings files are the player's)"
        );
    }
    if keep_settings && let Some(r) = pre_ref {
        for rel in SETTINGS_FILES {
            if r.listed(rel).is_some() && opfor.join(rel).is_file() {
                rep.kept.push(rel.to_string());
            }
        }
    }

    // 3. the folders (not on a dry run): new empty ones go (deepest first), the recorded ones come back
    let keep_dirs = pre_ref.map(|r| r.dirs.clone()).unwrap_or_default();
    if !dry_run {
        for root in SWEEP_ROOTS {
            if pre_ref.is_none_or(|p| p.legacy) && root == "work" {
                continue;
            }
            let mut dirs = dirs_under(opfor, root);
            dirs.sort_by_key(|d| std::cmp::Reverse(d.matches('/').count()));
            for d in dirs {
                let p = opfor.join(&d);
                if keep_dirs.contains(&d) || !fs::read_dir(&p).is_ok_and(|mut rd| rd.next().is_none()) {
                    continue;
                }
                fs::remove_dir(&p).map_err(|e| format!("remove {}: {e}", p.display()))?;
                rep.dirs_removed += 1;
            }
        }
        for d in &keep_dirs {
            let p = opfor.join(d);
            if !p.is_dir() {
                fs::create_dir_all(&p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
            }
        }
    }

    // 4. last: the ledger, the module state, the step cache and the pre-install record
    if !dry_run && ledger_dir.exists() {
        fs::remove_dir_all(&ledger_dir).map_err(|e| format!("remove {}: {e}", ledger_dir.display()))?;
    }
    rep.kept.sort();
    rep.kept.dedup();
    Ok(rep)
}
