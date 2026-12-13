//! The era port steps' writes through the ledger, and the single-era uninstall (round UNINSTALL-ERAS, the user's ruling
//! of 2026-12-11): every era port step records what it wrote under its own owner, so `uninstall --era <era>` removes
//! exactly that era's files, gives back what it replaced, and leaves the other eras and the core as an install without
//! that era would have them.
//!
//! - **Owners**: `opfor:<era>:<step>` (`opfor:bfbc1:bfbc1-port`, `opfor:bf1943:era-tags-bf1943`, ...). The era port
//!   steps ([`capture_spec`]: every step of BFBC1, BF1943 and Onslaught) record everything under their era. The core
//!   steps that write into the eras' modules (`gm3-data`, `console-movies`, `mp-navmeshes`, `mp-bots`, `sync-cache`'s
//!   `modules\` writes, `causeway-navmeshes` once NAV-BAKE is merged) record a write
//!   under `modules\<era>\` under that era (`opfor:bfbc1:mp-navmeshes`) and the rest under the core
//!   (`opfor:core:mp-navmeshes`). BF1943+'s overlay writes through the ledger itself (`opfor:bf1943plus:overlay`).
//! - **Capture** ([`EraCapture`]): `engine\`, `cache\` and `modules\` (and `work\ww2_assets\` for `bf1943-port`) are
//!   listed (size, time) before the step. The files another era (or the core) holds that the step may rewrite (the
//!   shared `cache\` bundles, another era's module files: everything held outside `engine\`, up to
//!   [`SNAPSHOT_MAX`]), and the files nobody holds outside the module the step's write would be recorded in (an
//!   install from before this round left the other eras' files unrecorded), are copied aside first. After the step,
//!   each file it created or changed is recorded:
//!   - a file nobody holds is adopted by the step's owner, over its bytes from before the install (else its copy from
//!     before the step, else none);
//!   - a file its own era (or, for a core write, the core) holds is restated by the owner on top;
//!   - a file another era or the core holds gets a new layer: the copy goes back, and the owner installs the step's
//!     bytes on top through the ledger (its prior is the other owner's file), so taking the era out gives the file
//!     back as the other owner left it. A file that could not be copied (over [`SNAPSHOT_MAX`], under `engine\`) is
//!     restated by its owner instead, with a warning: that write cannot be taken out alone.
//! - **Single-era uninstall** ([`uninstall_owner`]): the era's owners go from the last step to the first. A file where
//!   the era's layer is buried under another era's (the shared startup bundle: BFBC1's level registration under
//!   BF1943's kit set) is separated: the era's own change (its prior against the layer above's prior, i.e. its
//!   value) is taken out of the file entry by entry (bundles) or line by line (text) ([`unmerge_for`]), the layer is
//!   spliced out and the owner on top restates the result. An entry a later layer changed again is refused, but for
//!   one the later layers gave back its prior bytes and for the era's own level registrations ([`era_entry`]: what
//!   gm3-data's licence clean did to them goes with the era). A file the era created goes whole, with the layers other
//!   eras put on it. The era's manifest is then written as an install without the era writes it (`enabled = false`),
//!   and `sync-cache` runs again (recorded).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use x360_frostbite::fbrb::{Bundle, BundleEntry, Layout};
use xenolith_ledger::ledger::{Adopt, Ledger};

use super::restore::{PreInstall, Stat, dirs_under, scan};
use super::{EraScope, INSTALL_GRAPH, open_ledger};

/// The largest file copied aside before an era step (a bigger one another owner holds is restated, not layered).
pub const SNAPSHOT_MAX: u64 = 16 * 1024 * 1024;

/// The module folders that are an era's: a write under `modules\<slug>\` by a core step is that era's.
const ERA_MODULES: [&str; 5] = ["vietnam", "bfbc1", "bf1943", "bf1943plus", "onslaught"];

/// The core steps whose writes into an era's module are that era's (see the module docs). `sync-cache` is one too
/// for `modules\` (it registers the console levels in the eras' startups and stamps their era tags); its `cache\`
/// writes are the core capture's (`restore::capture_spec`).
const MULTI_ERA_STEPS: [&str; 6] = [
    "gm3-data",
    "console-movies",
    "mp-navmeshes",
    "mp-bots",
    "sync-cache",
    // NAV-BAKE / CONC-ALL (unmerged at this round): the causeway bakes, modules/<era>/ai/levels/<lv>/<lv>.cwnav
    "causeway-navmeshes",
];

/// Whose a captured step's writes are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribution {
    /// All of them are this era's.
    Era(&'static str),
    /// A write under `modules\<era>\` is that era's, the rest the core's.
    ByPath,
}

impl Attribution {
    /// The family (`core`, `bfbc1`, ...) a write to `rel` is recorded under.
    #[must_use]
    pub fn family(self, rel: &str) -> &'static str {
        match self {
            Self::Era(e) => e,
            Self::ByPath => family_of_path(rel).unwrap_or("core"),
        }
    }
}

/// The era whose module `rel` is in (`modules/bfbc1/...` -> `bfbc1`).
#[must_use]
pub fn family_of_path(rel: &str) -> Option<&'static str> {
    let low = rel.replace('\\', "/").to_ascii_lowercase();
    let rest = low.strip_prefix("modules/")?;
    let slug = rest.split('/').next()?;
    ERA_MODULES.iter().copied().find(|m| *m == slug)
}

/// The family of an owner: `opfor:bfbc1:bfbc1-port` and `opfor:bfbc1` -> `bfbc1`; another tool's owner is its own.
#[must_use]
pub fn family_of_owner(owner: &str) -> &str {
    let mut parts = owner.split(':');
    match (parts.next(), parts.next()) {
        (Some("opfor"), Some(f)) => f,
        _ => owner,
    }
}

/// The owner a step's write of family `family` is recorded under.
#[must_use]
pub fn owner_for(step: &str, family: &str) -> String {
    format!("opfor:{family}:{step}")
}

/// Whose `step`'s writes are; None for a step captured otherwise (the core steps of `restore::capture_spec`,
/// `write-manifests`, the BF1943+ overlay) or writing nothing (`preflight`).
#[must_use]
pub fn capture_spec(step: &str) -> Option<Attribution> {
    if MULTI_ERA_STEPS.contains(&step) {
        return Some(Attribution::ByPath);
    }
    let spec = INSTALL_GRAPH.iter().find(|s| s.id == step)?;
    match spec.era {
        EraScope::Bfbc1 | EraScope::Bf1943 | EraScope::Onslaught => Some(Attribution::Era(spec.era.as_str())),
        _ => None,
    }
}

/// The folders a captured step's writes are looked for in.
fn scope_of(step: &str) -> Vec<&'static str> {
    if step == "sync-cache" {
        return vec!["modules"];
    }
    let mut s = vec!["engine", "cache", "modules"];
    if step == "bf1943-port" {
        // WW2B5: the committed WW2 assets reassembled for the port
        s.push("work/ww2_assets");
    }
    s
}

/// Whether `p` is a link or junction (never followed: a checkout's folders may be linked to another one's).
fn is_link(p: &Path) -> bool {
    let Ok(m) = fs::symlink_metadata(p) else { return false };
    if m.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn scan_scope(opfor: &Path, scope: &[&'static str]) -> BTreeMap<String, Stat> {
    let roots: Vec<&str> = scope.iter().copied().filter(|r| !is_link(&opfor.join(r))).collect();
    scan(opfor, &roots)
}

/// Every file the ledger holds (lowercase) -> (its path as recorded, the families of its holders).
fn held(led: &Ledger) -> Result<BTreeMap<String, (String, BTreeSet<String>)>, String> {
    let owners: Vec<String> = led.records().map_err(|e| format!("ledger: {e}"))?.into_keys().collect();
    let mut out: BTreeMap<String, (String, BTreeSet<String>)> = BTreeMap::new();
    for o in &owners {
        for f in led.owner_files(o).map_err(|e| format!("ledger: {e}"))? {
            out.entry(f.to_ascii_lowercase())
                .or_insert_with(|| (f.clone(), BTreeSet::new()))
                .1
                .insert(family_of_owner(o).to_string());
        }
    }
    Ok(out)
}

/// The top layer of `rel`: (owner, the sha256 it wrote).
pub(crate) fn top_of(led: &Ledger, rel: &str) -> Result<Option<(String, Option<String>)>, String> {
    let layers = led.file_layers(rel).map_err(|e| format!("ledger: {e}"))?;
    Ok(layers.last().map(|(o, c)| {
        let sha = c
            .get("value")
            .and_then(|v| v.get("sha"))
            .and_then(|v| v.as_str())
            .map(str::to_string);
        (o.clone(), sha)
    }))
}

fn snapshot_dir(opfor: &Path) -> PathBuf {
    opfor.join("ledger").join("era-snapshot")
}

// ------------------------------------------------------------------------------------------------------------ capture

/// An era step's folders as they were before it ran, and the copies of the files other owners hold.
pub struct EraCapture {
    step: String,
    attr: Attribution,
    scope: Vec<&'static str>,
    before: BTreeMap<String, Stat>,
    /// lowercase path -> the copy of the file before the step
    snaps: BTreeMap<String, PathBuf>,
}

impl EraCapture {
    /// Lists the step's folders and copies aside the files another owner holds; None for a step not captured here.
    ///
    /// # Errors
    /// The ledger cannot be read, or a copy failed.
    pub fn begin(opfor: &Path, step: &str) -> Result<Option<Self>, String> {
        let Some(attr) = capture_spec(step) else {
            return Ok(None);
        };
        let scope = scope_of(step);
        let before = scan_scope(opfor, &scope);
        let dir = snapshot_dir(opfor);
        let _ = fs::remove_dir_all(&dir);
        let held = if opfor.join("ledger").join("opfor").is_dir() {
            held(&open_ledger(opfor)?)?
        } else {
            BTreeMap::new()
        };
        // copied aside: a file another family holds, and a file nobody holds outside the module the step's write to
        // it would be recorded in (an install from before this round left the other eras' files unrecorded: their
        // bytes before the step are what an uninstall of this era gives back)
        let mut snaps = BTreeMap::new();
        for (rel, (size, _)) in &before {
            let low = rel.to_ascii_lowercase();
            if low.starts_with("engine/") || *size > SNAPSHOT_MAX {
                continue;
            }
            let fam = attr.family(rel);
            let foreign = match held.get(&low) {
                Some((_, fams)) => fams.iter().any(|f| f != fam),
                None => family_of_path(rel) != Some(fam),
            };
            if !foreign {
                continue;
            }
            let p = opfor.join(rel);
            fs::create_dir_all(&dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
            let dst = dir.join(format!("{}.bin", snaps.len()));
            fs::copy(&p, &dst).map_err(|e| format!("copy {} aside: {e}", p.display()))?;
            snaps.insert(low, dst);
        }
        Ok(Some(Self {
            step: step.to_string(),
            attr,
            scope,
            before,
            snaps,
        }))
    }

    /// Records what the step created or changed (see the module docs). Returns one summary line per owner and the
    /// warnings.
    ///
    /// # Errors
    /// The ledger refused a record (or could not be opened), or a file could not be read or put back.
    pub fn finish(self, opfor: &Path) -> Result<Vec<String>, String> {
        let r = self.record(opfor);
        let _ = fs::remove_dir_all(snapshot_dir(opfor));
        r
    }

    #[allow(
        clippy::too_many_lines,
        reason = "one pass: classify, then the adoptions, layers and restatements"
    )]
    fn record(&self, opfor: &Path) -> Result<Vec<String>, String> {
        let after = scan_scope(opfor, &self.scope);
        let mut changed: Vec<String> = after
            .iter()
            .filter(|(k, v)| self.before.get(*k) != Some(*v))
            .map(|(k, _)| k.clone())
            .collect();
        let gone: Vec<&String> = self.before.keys().filter(|k| !after.contains_key(*k)).collect();
        let mut led = open_ledger(opfor)?;
        let held = held(&led)?;
        let pre = PreInstall::load(opfor);
        // an era step's own module files left unrecorded by an install from before this round: the era's too
        if let Attribution::Era(fam) = self.attr {
            let mine = format!("modules/{fam}/");
            for rel in after.keys() {
                let low = rel.to_ascii_lowercase();
                if low.starts_with(&mine)
                    && !held.contains_key(&low)
                    && pre.as_ref().is_none_or(|p| p.preimage(opfor, rel).is_none())
                    && !changed.contains(rel)
                {
                    changed.push(rel.clone());
                }
            }
        }
        let mut adopt: BTreeMap<String, Vec<Adopt>> = BTreeMap::new();
        let mut layer: BTreeMap<String, Vec<(String, Vec<u8>)>> = BTreeMap::new();
        let mut restate: Vec<(String, String)> = Vec::new();
        let mut warnings = Vec::new();
        for rel in changed {
            let low = rel.to_ascii_lowercase();
            let fam = self.attr.family(&rel);
            let owner = owner_for(&self.step, fam);
            if !held.contains_key(&low) {
                // its bytes before the install, else (a file left unrecorded) its bytes before the step, else none
                let prior = pre
                    .as_ref()
                    .and_then(|p| p.preimage(opfor, &rel))
                    .or_else(|| self.snaps.get(&low).and_then(|p| fs::read(p).ok()));
                adopt.entry(owner).or_default().push(Adopt { rel, prior });
                continue;
            }
            let Some((top, top_sha)) = top_of(&led, &rel)? else {
                continue;
            };
            if family_of_owner(&top) == fam {
                restate.push((top, rel));
                continue;
            }
            let snap = self.snaps.get(&low).and_then(|p| fs::read(p).ok());
            let p = opfor.join(&rel);
            let new = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
            // FIX-T5-UNINST: a repair re-runs the step and writes the bytes the file holds already (its own change is
            // in there, under another era's layer): nothing new to record. Layering it again moved the owner's
            // contribution to the top over a prior that already held its change, so the uninstall kept it.
            if snap.as_deref() == Some(new.as_slice()) {
                continue;
            }
            // the owner's own change is buried under another era's: a second layer of the same owner would replace
            // it (losing its prior), so the new change rides on the owner on top, with a warning
            if led.holders(&rel).map_err(|e| format!("ledger: {e}"))?.contains(&owner) {
                warnings.push(format!(
                    "{rel}: {owner}'s change sits under {top}'s, and {} changed it again: restated by {top}",
                    self.step
                ));
                restate.push((top, rel));
                continue;
            }
            match snap {
                Some(old) if top_sha.as_deref() == Some(xenolith_ledger::sha256::hex(&old).as_str()) => {
                    // the other owner's file back, so the step's bytes go on top of it through the ledger
                    xenolith_ledger::atomic::write(&p, &[&old]).map_err(|e| format!("write {}: {e}", p.display()))?;
                    layer.entry(owner).or_default().push((rel, new));
                }
                _ => {
                    warnings.push(format!(
                        "{rel}: {top}'s file rewritten by {} could not be layered (not copied aside): restated by {top}",
                        self.step
                    ));
                    restate.push((top, rel));
                }
            }
        }
        for rel in gone {
            if let Some((r, fams)) = held.get(&rel.to_ascii_lowercase()) {
                warnings.push(format!(
                    "{r}: removed by {} while {} hold(s) it (not recorded)",
                    self.step,
                    fams.iter().cloned().collect::<Vec<_>>().join(", ")
                ));
            }
        }

        let mut out = Vec::new();
        for (owner, entries) in &adopt {
            led.adopt(owner, entries, &[])
                .map_err(|e| format!("ledger: {owner} adopting {}'s files: {e}", self.step))?;
        }
        let mut layered: BTreeMap<&str, usize> = BTreeMap::new();
        for (owner, files) in &layer {
            match led.install_keep(
                owner,
                files,
                false,
                &format!("{} over another owner's file", self.step),
                false,
            ) {
                Ok(_) => {
                    layered.insert(owner, files.len());
                }
                Err(e) => {
                    // not layered: the step's bytes stay, restated by the owner on top
                    for (rel, bytes) in files {
                        let p = opfor.join(rel);
                        xenolith_ledger::atomic::write(&p, &[bytes])
                            .map_err(|e| format!("write {}: {e}", p.display()))?;
                        if let Some((top, _)) = top_of(&led, rel)? {
                            restate.push((top, rel.clone()));
                        }
                    }
                    warnings.push(format!("{owner}: the ledger refused its layer ({e}): restated instead"));
                }
            }
        }
        let mut restated: BTreeMap<String, usize> = BTreeMap::new();
        for (top, rel) in &restate {
            match led.restate(top, rel, true, None, &format!("rewritten by {}", self.step)) {
                Ok(()) => *restated.entry(top.clone()).or_default() += 1,
                Err(e) => warnings.push(format!("{rel}: {e}")),
            }
        }
        let mut owners: BTreeSet<&str> = adopt.keys().map(String::as_str).collect();
        owners.extend(layered.keys().copied());
        for owner in owners {
            out.push(format!(
                "{owner}: {} new file(s) recorded, {} layered on another owner's file(s)",
                adopt.get(owner).map_or(0, Vec::len),
                layered.get(owner).copied().unwrap_or(0)
            ));
        }
        for (top, n) in &restated {
            out.push(format!("{top}: {n} rewritten file(s) restated"));
        }
        if out.is_empty() {
            out.push(format!("{}: nothing new to record", self.step));
        }
        out.extend(warnings.into_iter().map(|w| format!("warning: {w}")));
        Ok(out)
    }
}

// ---------------------------------------------------------------------------------------------- single-era uninstall

/// The index of `step` in the install graph (None: not a step).
fn graph_index(step: &str) -> Option<usize> {
    INSTALL_GRAPH.iter().position(|s| s.id == step)
}

/// The step owners of family `family` (`opfor:<family>:<step>`), in the order they are taken out: owners that are
/// not a step's first (BF1943+'s overlay), then the steps from the last to the first.
///
/// # Errors
/// A damaged record.
pub fn step_owners(led: &Ledger, family: &str) -> Result<Vec<String>, String> {
    let prefix = format!("opfor:{family}:");
    let mut owners: Vec<(Option<usize>, String)> = led
        .records()
        .map_err(|e| format!("ledger: {e}"))?
        .into_keys()
        .filter_map(|o| o.strip_prefix(&prefix).map(|s| (graph_index(s), o.clone())))
        .collect();
    owners.sort_by(|a, b| match (a.0, b.0) {
        (None, None) => a.1.cmp(&b.1),
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(x), Some(y)) => y.cmp(&x),
    });
    Ok(owners.into_iter().map(|(_, o)| o).collect())
}

/// Takes `owner` out of the install (see the module docs): its buried layers separated first, then the ledger's
/// uninstall. Returns a one-line summary.
///
/// # Errors
/// A layer that cannot be separated (both eras changed the same bundle entry or line: uninstall the other era
/// first), a ledger refusal, a file that cannot be read or written. Nothing of the refused file is written.
pub fn uninstall_owner(led: &mut Ledger, opfor: &Path, owner: &str, dry_run: bool) -> Result<String, String> {
    let le = |e| format!("ledger: {e}");
    let mut separated = 0usize;
    let mut dropped = 0usize;
    for rel in led.owner_files(owner).map_err(le)? {
        let layers = led.file_layers(&rel).map_err(le)?;
        let Some(pos) = layers.iter().position(|(o, _)| o == owner) else {
            continue;
        };
        if pos + 1 == layers.len() {
            continue;
        }
        let above: Vec<String> = layers[pos + 1..].iter().map(|(o, _)| o.clone()).collect();
        let prior = led.before(owner, &rel).map_err(le)?.flatten();
        let Some(prior) = prior else {
            // the era made this file: it goes whole, with what others put on it
            if !dry_run {
                for o in above.iter().rev() {
                    led.uninstall_files(o, std::slice::from_ref(&rel), false)
                        .map_err(|e| format!("ledger uninstall {o} ({rel}): {e}"))?;
                }
            }
            dropped += 1;
            continue;
        };
        let value = layers[pos + 1]
            .1
            .get("prior")
            .and_then(|p| p.get("blob"))
            .and_then(|b| b.as_str())
            .map(|b| led.blob_path(b))
            .ok_or_else(|| format!("{rel}: {}'s layer keeps no copy of {owner}'s file", above[0]))?;
        let read = |p: &Path| fs::read(p).map_err(|e| format!("read {}: {e}", p.display()));
        let path = opfor.join(&rel);
        let own = era_entry(family_of_owner(owner));
        let new = unmerge_for(&read(&path)?, &read(&prior)?, &read(&value)?, &own).map_err(|e| {
            format!(
                "{rel}: {owner}'s change cannot be taken out from under {} ({e}); uninstall that era first",
                above.join(", ")
            )
        })?;
        if !dry_run {
            // spliced out (the layer above inherits its prior), then the file without its change, restated on top
            led.uninstall_files(owner, std::slice::from_ref(&rel), false)
                .map_err(|e| format!("ledger uninstall {owner} ({rel}): {e}"))?;
            xenolith_ledger::atomic::write(&path, &[&new]).map_err(|e| format!("write {}: {e}", path.display()))?;
            let top = above.last().map_or(owner, String::as_str);
            led.restate(top, &rel, true, None, &format!("{owner} taken out from under it"))
                .map_err(|e| format!("ledger restate {top} ({rel}): {e}"))?;
        }
        separated += 1;
    }
    let plan = led
        .uninstall(owner, dry_run)
        .map_err(|e| format!("ledger uninstall {owner}: {e}"))?;
    let verb = if dry_run { "would be reverted" } else { "reverted" };
    let mut s = if plan.writes.is_empty() && separated == 0 && dropped == 0 {
        format!("{owner}: nothing recorded in ledger")
    } else {
        format!("{owner}: {} file(s) {verb}", plan.writes.len())
    };
    if dropped > 0 {
        s.push_str(&format!(", {dropped} file(s) of its own taken with the layers on them"));
    }
    if separated > 0 {
        s.push_str(&format!(
            ", {separated} shared file(s) {} from under another era",
            if dry_run { "would be separated" } else { "separated" }
        ));
    }
    Ok(s)
}

/// Removes the folders an era's uninstall left empty (deepest first): under `engine\`, `cache\` and `modules\` when
/// the pre-install record lists the folders that were there before (those stay), else under `modules\<family>\`
/// only. Returns how many went.
///
/// # Errors
/// A folder that cannot be removed.
pub fn prune_empty_dirs(opfor: &Path, families: &[&str]) -> Result<usize, String> {
    let pre = PreInstall::load(opfor).filter(|p| !p.legacy);
    let roots: Vec<String> = match &pre {
        Some(_) => ["engine", "cache", "modules"]
            .iter()
            .map(|r| (*r).to_string())
            .collect(),
        None => families.iter().map(|f| format!("modules/{f}")).collect(),
    };
    let keep = pre.map(|p| p.dirs).unwrap_or_default();
    let mut n = 0;
    for root in roots {
        if is_link(&opfor.join(&root)) {
            continue;
        }
        let mut dirs = dirs_under(opfor, &root);
        dirs.sort_by_key(|d| std::cmp::Reverse(d.matches('/').count()));
        for d in dirs {
            let p = opfor.join(&d);
            if keep.contains(&d) || is_link(&p) || !fs::read_dir(&p).is_ok_and(|mut rd| rd.next().is_none()) {
                continue;
            }
            fs::remove_dir(&p).map_err(|e| format!("remove {}: {e}", p.display()))?;
            n += 1;
        }
    }
    Ok(n)
}

// ------------------------------------------------------------------------------------------------------------ unmerge

/// Whether a shared bundle's entry is era `family`'s own: the registration of one of its levels (`Levels/<level>.dbx`,
/// `Levels/<level>_description.dbx`, as [`crate::era_tags::era_tag_for_level_entry`] names them). Another era's and
/// the core's entries are not.
pub fn era_entry(family: &str) -> impl Fn(&str) -> bool + use<> {
    let tag = match family {
        "bf1943" => Some("PACIFIC"),
        "bfbc1" => Some("BC1"),
        _ => None,
    };
    move |name: &str| tag.is_some() && crate::era_tags::era_tag_for_level_entry(name) == tag
}

/// `current` without the change one layer of era `own`'s made (`prior` -> `value`), the later layers' changes kept:
/// entry by entry for FbRB bundles, line by line for text. A bundle entry the layer changed and a later layer changed
/// again is no clash (round FIX-T7-UNINST) when:
/// - the later layers gave it back its prior bytes: nothing of the layer's change is left in it;
/// - it is the era's own (`own`, [`era_entry`]): what a later layer did to it was done to the era's entry (gm3-data
///   cleaning the licences of the era's level descriptions in `cache\startup-00.fbrb`), so with the era taken out it
///   goes back to its prior.
///
/// # Errors
/// The layer's change and a later one touch the same entry (any other) or line, or the file is neither a bundle nor
/// text.
pub fn unmerge_for(current: &[u8], prior: &[u8], value: &[u8], own: &dyn Fn(&str) -> bool) -> Result<Vec<u8>, String> {
    let is_fbrb = |b: &[u8]| b.starts_with(b"FbRB");
    if is_fbrb(current) && is_fbrb(prior) && is_fbrb(value) {
        return unmerge_fbrb(current, prior, value, own);
    }
    match (
        std::str::from_utf8(current),
        std::str::from_utf8(prior),
        std::str::from_utf8(value),
    ) {
        (Ok(c), Ok(p), Ok(v)) => unmerge_text(c, p, v).map(String::into_bytes),
        _ => Err("neither a bundle nor a text file".into()),
    }
}

fn same(a: &BundleEntry, b: &BundleEntry) -> bool {
    a.name == b.name && a.type_name == b.type_name && a.flags == b.flags && a.data == b.data
}

fn unmerge_fbrb(current: &[u8], prior: &[u8], value: &[u8], own: &dyn Fn(&str) -> bool) -> Result<Vec<u8>, String> {
    let parse = |b: &[u8]| Bundle::parse(b).map_err(|e| e.to_string());
    let (c, p, v) = (parse(current)?, parse(prior)?, parse(value)?);
    let first = |b: &Bundle| -> BTreeMap<String, BundleEntry> {
        let mut m = BTreeMap::new();
        for e in &b.entries {
            m.entry(e.name.clone()).or_insert_with(|| e.clone());
        }
        m
    };
    let (pm, vm) = (first(&p), first(&v));
    let mut out: Vec<BundleEntry> = Vec::with_capacity(c.entries.len());
    for e in &c.entries {
        match (pm.get(&e.name), vm.get(&e.name)) {
            // the layer added it
            (None, Some(_)) => {}
            // the layer changed it
            (Some(pe), Some(ve)) if !same(pe, ve) => {
                if same(e, ve) || own(&e.name) {
                    out.push(pe.clone());
                } else if same(e, pe) {
                    // a later layer gave it back its prior bytes
                    out.push(e.clone());
                } else {
                    return Err(format!("entry {} changed again later", e.name));
                }
            }
            _ => out.push(e.clone()),
        }
    }
    // the entries the layer removed: back after the entry before them in the prior
    for (i, pe) in p.entries.iter().enumerate() {
        if vm.contains_key(&pe.name) {
            continue;
        }
        if out.iter().any(|o| o.name == pe.name) {
            return Err(format!("entry {} added again later", pe.name));
        }
        let at = p.entries[..i]
            .iter()
            .rev()
            .find_map(|q| out.iter().position(|o| o.name == q.name))
            .map_or(0, |x| x + 1);
        out.insert(at, pe.clone());
    }
    // the current file's layout when it reads back as it is (the packer's own), else the packer's for its form
    let layout = if c.to_bytes().is_ok_and(|b| b == current) {
        c.layout
    } else {
        Layout {
            zipped: c.layout.zipped,
            ..Layout::default()
        }
    };
    Bundle {
        version: c.version,
        layout,
        entries: out,
    }
    .to_bytes()
    .map_err(|e| e.to_string())
}

fn unmerge_text(current: &str, prior: &str, value: &str) -> Result<String, String> {
    let lines = |s: &str| -> Vec<String> { s.split_inclusive('\n').map(str::to_string).collect() };
    let (c, p, v) = (lines(current), lines(prior), lines(value));
    // the multiset differences: the lines the layer added and removed
    let diff = |a: &[String], b: &[String]| -> Vec<String> {
        let mut left: BTreeMap<&str, usize> = BTreeMap::new();
        for l in b {
            *left.entry(l.as_str()).or_default() += 1;
        }
        let mut out = Vec::new();
        for l in a {
            match left.get_mut(l.as_str()) {
                Some(n) if *n > 0 => *n -= 1,
                _ => out.push(l.clone()),
            }
        }
        out
    };
    let added = diff(&v, &p);
    let removed = diff(&p, &v);
    let mut out = c;
    for a in &added {
        let i = out
            .iter()
            .rposition(|l| l == a)
            .ok_or_else(|| format!("line {:?} changed again later", a.trim_end()))?;
        out.remove(i);
    }
    let mut rem: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &removed {
        *rem.entry(r.as_str()).or_default() += 1;
    }
    for (i, pl) in p.iter().enumerate() {
        match rem.get_mut(pl.as_str()) {
            Some(n) if *n > 0 => *n -= 1,
            _ => continue,
        }
        let at = p[..i]
            .iter()
            .rev()
            .find_map(|q| out.iter().position(|o| o == q))
            .map_or(0, |x| x + 1);
        out.insert(at, pl.clone());
    }
    Ok(out.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layer of no era's own entries.
    fn unmerge(current: &[u8], prior: &[u8], value: &[u8]) -> Result<Vec<u8>, String> {
        unmerge_for(current, prior, value, &|_| false)
    }

    fn bundle(entries: &[(&str, &[u8])]) -> Vec<u8> {
        Bundle {
            version: 2,
            layout: Layout {
                zipped: false,
                ..Layout::default()
            },
            entries: entries
                .iter()
                .map(|(n, d)| BundleEntry::new(*n, "<non-resource>", d.to_vec()))
                .collect(),
        }
        .to_bytes()
        .unwrap()
    }

    #[test]
    fn unmerge_takes_one_layers_entries_out_and_keeps_the_later_ones() {
        let prior = bundle(&[("a", b"a"), ("b", b"b"), ("gone", b"g")]);
        // the layer: adds x, changes a, removes gone
        let value = bundle(&[("a", b"a2"), ("b", b"b"), ("x", b"x")]);
        // a later layer: adds y, changes b
        let current = bundle(&[("a", b"a2"), ("b", b"b3"), ("x", b"x"), ("y", b"y")]);
        let want = bundle(&[("a", b"a"), ("b", b"b3"), ("gone", b"g"), ("y", b"y")]);
        assert_eq!(unmerge(&current, &prior, &value).unwrap(), want);
        // the later layer changed the layer's own change: refused
        let clash = bundle(&[("a", b"a9"), ("b", b"b"), ("x", b"x")]);
        assert!(unmerge(&clash, &prior, &value).is_err());
    }

    /// LIVE-TRAIN-7: `install --only bf1943 --repair` re-registered Wake in `cache\startup-00.fbrb` (bf1943-port's
    /// layer), gm3-data cleaned its licences again (the core's layer on top), and `uninstall --era bf1943` refused:
    /// "entry Levels/WAKE_ISLAND_S_description.dbx changed again later".
    #[test]
    fn unmerge_for_an_era_takes_its_level_entries_back_from_under_a_later_layer() {
        let wake = "Levels/WAKE_ISLAND_S_description.dbx";
        // before the repair: Wake registered and cleaned by an earlier install, a core entry
        let prior = bundle(&[(wake, b"wake clean"), ("Menu/core.dbx", b"core")]);
        // the port registers it again (with its licence)
        let value = bundle(&[(wake, b"wake licensed"), ("Menu/core.dbx", b"core")]);
        let bf1943 = era_entry("bf1943");
        // gm3-data cleans it back to the prior's bytes: nothing of the port's change is left, for any era
        let current = bundle(&[(wake, b"wake clean"), ("Menu/core.dbx", b"core 2")]);
        let want = bundle(&[(wake, b"wake clean"), ("Menu/core.dbx", b"core 2")]);
        assert_eq!(unmerge(&current, &prior, &value).unwrap(), want);
        assert_eq!(unmerge_for(&current, &prior, &value, &bf1943).unwrap(), want);
        // a later layer made something else of it: BF1943's own level entry goes back to its prior ...
        let current = bundle(&[(wake, b"wake licensed, cleaned"), ("Menu/core.dbx", b"core 2")]);
        let e = unmerge(&current, &prior, &value).unwrap_err();
        assert_eq!(e, format!("entry {wake} changed again later"));
        assert_eq!(unmerge_for(&current, &prior, &value, &bf1943).unwrap(), want);
        // ... but not for another era, and not a core entry
        assert!(unmerge_for(&current, &prior, &value, &era_entry("bfbc1")).is_err());
        let value = bundle(&[(wake, b"wake clean"), ("Menu/core.dbx", b"core bf1943")]);
        let current = bundle(&[(wake, b"wake clean"), ("Menu/core.dbx", b"core bf1943 + gm3")]);
        assert!(unmerge_for(&current, &prior, &value, &bf1943).is_err());
        // the eras' level entries
        assert!(bf1943("Levels/CORAL_SEA.dbx") && bf1943("levels/iwo_jima_s_description.dbx"));
        assert!(!bf1943("Levels/MP_012_description.dbx") && !bf1943("Menu/pacific_shared_config.dbx"));
        let bfbc1 = era_entry("bfbc1");
        assert!(bfbc1("Levels/MP_HARBOUR_DAY1_description.dbx") && !bfbc1(wake));
        assert!(!era_entry("onslaught")(wake) && !era_entry("core")(wake));
    }

    #[test]
    fn unmerge_text_by_lines() {
        let prior = "one\ntwo\nthree\n";
        let value = "one\ntwo-b\nthree\nbc1\n";
        let current = "one\ntwo-b\nthree\nbc1\nww2\n";
        let got = unmerge(current.as_bytes(), prior.as_bytes(), value.as_bytes()).unwrap();
        assert_eq!(String::from_utf8(got).unwrap(), "one\ntwo\nthree\nww2\n");
        assert!(unmerge(b"\xff\x00", b"a", b"b").is_err());
    }

    #[test]
    fn owners_and_paths_map_to_their_era() {
        assert_eq!(family_of_owner("opfor:bfbc1:bfbc1-port"), "bfbc1");
        assert_eq!(family_of_owner("opfor:core"), "core");
        assert_eq!(family_of_owner("suite:navkit"), "suite:navkit");
        assert_eq!(family_of_path("modules/bfbc1/ai/x.hpd"), Some("bfbc1"));
        assert_eq!(family_of_path("modules/bfbc2/ai/x.hpd"), None);
        assert_eq!(family_of_path("cache/startup-00.fbrb"), None);
        assert_eq!(capture_spec("bfbc1-port"), Some(Attribution::Era("bfbc1")));
        assert_eq!(capture_spec("era-tags-bf1943"), Some(Attribution::Era("bf1943")));
        assert_eq!(capture_spec("onslaught-port"), Some(Attribution::Era("onslaught")));
        assert_eq!(capture_spec("mp-navmeshes"), Some(Attribution::ByPath));
        assert_eq!(capture_spec("causeway-navmeshes"), Some(Attribution::ByPath));
        assert_eq!(Attribution::ByPath.family("modules/bfbc1/ai/x"), "bfbc1");
        assert_eq!(Attribution::ByPath.family("modules/stockmp/x"), "core");
        assert_eq!(capture_spec("sync-cache"), Some(Attribution::ByPath));
        assert_eq!(scope_of("sync-cache"), ["modules"]);
        for core in ["preflight", "stage-engine", "write-manifests", "bf1943plus-overlay"] {
            assert_eq!(capture_spec(core), None, "{core}");
        }
        // every step but preflight is captured one way or the other
        for s in INSTALL_GRAPH {
            let captured = capture_spec(s.id).is_some()
                || super::super::restore::capture_spec(s.id).is_some()
                || ["preflight", "write-manifests", "bf1943plus-overlay"].contains(&s.id)
                // PAD-AIM-ERA-2: writes only config/opfor_console_aimer.ini, a player setting (SETTINGS_FILES) that
                // uninstall keeps, so it is not a ledger write
                || s.id == "console-aimers";
            assert!(captured, "{} writes outside the ledger", s.id);
        }
    }
}
