//! BF1943+ (`bf1943plus`) as its own era, an overlay on BF1943 Vanilla (round BF43-ERA-02).
//!
//! Until BF43-ERA-01 one BF1943 module was switched between two kit sets by `era-tags --kitset`, rewriting the
//! installed bundles. BF1943+ is now an era of its own (`opfor_vfs::EraId::Bf1943Plus`) on BF1943's engine mode, with
//! its own module `modules/bf1943plus`. That module holds only the bundles BF1943+ changes; the router reads every
//! other one from Vanilla's module (`EraId::layers`), so each unchanged bundle is stored once.
//!
//! What BF1943+ changes is a recipe (`assets/bf1943plus/recipes/overlay.recipe`, [`Recipe`]): one `derive` line per
//! changed bundle, built from Vanilla's installed bundle of the same name by the steps the BF1943+ kit-set code always
//! ran (moved here, not rewritten): the Pacific War's kit set ([`crate::kits1943`]), the rebuild's weapon values from
//! the level's `.ww2base` ([`crate::weaponvalues1943`]), BFBC2's 4-card deploy screen ([`crate::deploy1943`]) and the
//! Pacific weapons' presentation ([`crate::weapons1943`]). Vanilla's files are only read.
//!
//! The share list `modules/bf1943plus/base.sha256` records by sha256 every Vanilla file BF1943+ reads as it is
//! (`share`), every Vanilla file it derives its own from (`from`) and its own files (`overlay`). The overlay's files
//! and the list are owned in the install ledger by [`LEDGER_OWNER`], so uninstalling BF1943+ removes exactly them.
//! A rebuild is skipped while every `from` file still has its recorded hash.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::era_tags::{RunReport, WeaponValues, stamp_bundle};
use opfor_vfs::EraId;
use opfor_vfs::kitsets::KitSet;

/// The recipe's first line.
pub const MAGIC_LINE: &str = "# bf1943plus-recipe 1";
/// The shipped recipe (`assets/bf1943plus/recipes/overlay.recipe`).
pub const SHIPPED_RECIPE: &str =
    include_str!("../../../../../assets/bf1943plus/recipes/overlay.recipe");
/// The share list, in BF1943+'s module.
pub const SHARE_LIST: &str = "base.sha256";
/// The share list's first line.
const SHARE_MAGIC: &str = "# bf1943plus-share 1";
/// The install ledger owner of BF1943+'s overlay files and share list (its manifest is `opfor:bf1943plus`'s).
pub const LEDGER_OWNER: &str = "opfor:bf1943plus:overlay";

/// One `derive` line: a bundle of BF1943+'s module and the steps that build it from Vanilla's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derive {
    /// Module-relative path (`/` separators), the same in both modules.
    pub rel: String,
    /// Write the era's kit set into the level's teams and soldiers.
    pub kits: bool,
    /// Put the kit weapons' values back from this bundle: `(module, rel)`.
    pub values: Option<(String, String)>,
    /// Write the kit set's deploy screen.
    pub deploy: bool,
    /// Give every kit weapon its weapon presentation.
    pub weapons: bool,
}

impl Derive {
    fn reads_bundle(&self) -> bool {
        self.kits || self.values.is_some()
    }
}

/// An overlay era's recipe: its base era, its kit set and the bundles it derives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub base: String,
    pub kit_set: String,
    pub items: Vec<Derive>,
}

impl Recipe {
    /// Parses a recipe (`base`, `kitset`, `derive <rel> <step>...` lines; `#` starts a comment).
    ///
    /// # Errors
    /// No magic line, an unknown line or step, a `derive` without steps or given twice, no `base` or `kitset`.
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.lines().next().map(str::trim) != Some(MAGIC_LINE) {
            return Err(format!(
                "not a BF1943+ recipe (first line is not `{MAGIC_LINE}`)"
            ));
        }
        let (mut base, mut kit_set) = (None, None);
        let mut items: Vec<Derive> = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let at = n + 1;
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                ["base", b] => base = Some((*b).to_string()),
                ["kitset", k] => kit_set = Some((*k).to_string()),
                ["derive", rel, steps @ ..] if !steps.is_empty() => {
                    let rel = rel.replace('\\', "/");
                    if items.iter().any(|d| d.rel.eq_ignore_ascii_case(&rel)) {
                        return Err(format!("line {at}: {rel} derived twice"));
                    }
                    let mut d = Derive {
                        rel,
                        kits: false,
                        values: None,
                        deploy: false,
                        weapons: false,
                    };
                    for step in steps {
                        match *step {
                            "kits" => d.kits = true,
                            "deploy" => d.deploy = true,
                            "weapons" => d.weapons = true,
                            // Vanilla's bundle as it is (a step of its own for content BF1943+ adds later)
                            "copy" => {}
                            s => {
                                let Some((module, from)) =
                                    s.strip_prefix("values=").and_then(|v| v.split_once(':'))
                                else {
                                    return Err(format!("line {at}: unknown step `{s}`"));
                                };
                                d.values = Some((module.to_string(), from.replace('\\', "/")));
                            }
                        }
                    }
                    items.push(d);
                }
                _ => return Err(format!("line {at}: not a recipe line: `{line}`")),
            }
        }
        Ok(Self {
            base: base.ok_or("no `base` line")?,
            kit_set: kit_set.ok_or("no `kitset` line")?,
            items,
        })
    }

    /// The shipped recipe.
    ///
    /// # Panics
    /// Never for the committed file (its parse is tested).
    #[must_use]
    pub fn shipped() -> Self {
        Self::parse(SHIPPED_RECIPE).expect("overlay.recipe parses")
    }
}

/// BF1943+'s module folder under the bfo root.
#[must_use]
pub fn module_dir(opfor: &Path) -> PathBuf {
    opfor.join("modules").join(EraId::Bf1943Plus.slug())
}

/// Whether BF1943+ is installed: its module's manifest is there and enabled.
#[must_use]
pub fn installed(opfor: &Path) -> bool {
    fs::read_to_string(module_dir(opfor).join("manifest.toml"))
        .ok()
        .and_then(|t| opfor_vfs::ModuleManifest::parse_str(&t, module_dir(opfor)).ok())
        .is_some_and(|m| m.enabled)
}

/// What [`build`] did or found.
#[derive(Debug, Default, Clone)]
pub struct OverlayReport {
    /// Bundles of BF1943+'s own (derived from Vanilla's).
    pub derived: usize,
    /// Their bytes: BF1943+'s disk overhead.
    pub derived_bytes: u64,
    /// Vanilla files BF1943+ reads as they are.
    pub shared: usize,
    /// Their bytes (stored once, in Vanilla's module).
    pub shared_bytes: u64,
    /// Bundles rebuilt (0: the overlay was up to date).
    pub rebuilt: usize,
    /// Parts checked and found right (`check`).
    pub ok: usize,
    /// What differs (`check`).
    pub mismatches: Vec<String>,
}

impl OverlayReport {
    /// Adds the report to an `era-tags` run's totals.
    pub fn add_to(&self, total: &mut RunReport) {
        total.bundles_scanned += self.derived;
        total.entries_checked += self.ok + self.mismatches.len() + self.rebuilt;
        total.entries_ok += self.ok;
        total.entries_updated += self.rebuilt + self.mismatches.len();
        total.mismatches.extend(self.mismatches.iter().cloned());
    }
}

/// One share-list line: `(kind, sha256, size)` by module-relative path.
type ShareMap = BTreeMap<String, (String, String, u64)>;

fn hash_file(p: &Path) -> Result<(String, u64), String> {
    let size = fs::metadata(p)
        .map_err(|e| format!("{}: {e}", p.display()))?
        .len();
    let sha = xenolith_ledger::sha256::file(&p.to_string_lossy())
        .map_err(|e| format!("hash {}: {e}", p.display()))?;
    Ok((sha, size))
}

fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(base, &p, out);
        } else if let Ok(rel) = p.strip_prefix(base) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn native(dir: &Path, rel: &str) -> PathBuf {
    dir.join(rel.replace('/', "\\"))
}

/// The share list's text: `<kind> <sha256> <size> <rel>` per file, sorted by path.
#[must_use]
pub fn share_text(map: &ShareMap) -> String {
    let mut out = format!(
        "{SHARE_MAGIC}\n# BF1943+ (bf1943plus) reads Vanilla's (bf1943) `share` files as they are, derives its `overlay` \
         files from Vanilla's `from` files (BF43-ERA-02)\n"
    );
    for (rel, (kind, sha, size)) in map {
        out.push_str(&format!("{kind} {sha} {size} {rel}\n"));
    }
    out
}

/// Reads a share list (`None` lines it does not know are skipped).
#[must_use]
pub fn parse_share(text: &str) -> ShareMap {
    let mut map = ShareMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let mut w = line.splitn(4, ' ');
        if let (Some(kind), Some(sha), Some(size), Some(rel)) =
            (w.next(), w.next(), w.next(), w.next())
            && matches!(kind, "share" | "from" | "overlay")
            && let Ok(size) = size.parse()
        {
            map.insert(rel.to_string(), (kind.to_string(), sha.to_string(), size));
        }
    }
    map
}

/// The Vanilla files an overlay derives from: each item's bundle and its `values` source in the base module.
fn from_rels(recipe: &Recipe) -> Vec<String> {
    let mut out = Vec::new();
    for d in &recipe.items {
        out.push(d.rel.clone());
        if let Some((module, rel)) = &d.values
            && module.eq_ignore_ascii_case(&recipe.base)
        {
            out.push(rel.clone());
        }
    }
    out
}

/// Builds (or with `check`, verifies) BF1943+'s overlay module from Vanilla's under the bfo root `opfor`, with the
/// shipped recipe; see the module documentation.
///
/// # Errors
/// Vanilla not installed, a bundle that does not read or write, a ledger refusal.
pub fn build(opfor: &Path, check: bool) -> Result<OverlayReport, String> {
    build_with(opfor, &Recipe::shipped(), check, true)
}

/// [`build`] with a given recipe; `ledger`: record the overlay in the install ledger (`false` in tests).
///
/// # Errors
/// As [`build`].
pub fn build_with(
    opfor: &Path,
    recipe: &Recipe,
    check: bool,
    ledger: bool,
) -> Result<OverlayReport, String> {
    let vdir = opfor.join("modules").join(&recipe.base);
    let pdir = module_dir(opfor);
    if !vdir.join("manifest.toml").is_file() {
        return Err(format!(
            "BF1943+ is an overlay on BF1943 Vanilla: {} has no manifest (install BF1943 first)",
            vdir.display()
        ));
    }
    let set: KitSet = opfor_vfs::kitsets::by_id(&recipe.kit_set)
        .ok_or_else(|| format!("unknown kit set {}", recipe.kit_set))?;
    // only the items whose Vanilla bundle is installed (a level not ported is not derived)
    let items: Vec<&Derive> = recipe
        .items
        .iter()
        .filter(|d| native(&vdir, &d.rel).is_file())
        .collect();
    let mut rep = OverlayReport::default();
    let froms = from_rels(recipe);
    let recorded = fs::read_to_string(pdir.join(SHARE_LIST))
        .map(|t| parse_share(&t))
        .unwrap_or_default();

    // 1. is the overlay current? every `from` file has its recorded hash and every overlay file is there with its own
    let mut current = !recorded.is_empty();
    let mut from_now: BTreeMap<String, (String, u64)> = BTreeMap::new();
    for rel in &froms {
        let p = native(&vdir, rel);
        if !p.is_file() {
            continue;
        }
        let h = hash_file(&p)?;
        if recorded
            .get(rel)
            .is_none_or(|(k, sha, _)| k != "from" || *sha != h.0)
        {
            current = false;
            if check {
                rep.mismatches.push(format!(
                    "{}: Vanilla's {rel} changed since BF1943+ was built (run `opfor-cli era-tags --era bf1943plus`)",
                    pdir.display()
                ));
            }
        }
        from_now.insert(rel.clone(), h);
    }
    for d in &items {
        let p = native(&pdir, &d.rel);
        let ok = p.is_file()
            && recorded
                .get(&format!("+{}", d.rel))
                .is_some_and(|(_, sha, _)| hash_file(&p).is_ok_and(|h| h.0 == *sha));
        if !ok {
            current = false;
            if check && !p.is_file() {
                rep.mismatches
                    .push(format!("{}: BF1943+ has no {}", pdir.display(), d.rel));
            }
        }
    }

    if check {
        // the overlay's own parts are the era's (kits, values, deploy screen, weapons), checked in place
        let mut levels = Vec::new();
        for d in &items {
            let p = native(&pdir, &d.rel);
            if !p.is_file() {
                continue;
            }
            if d.reads_bundle() {
                let base = d
                    .values
                    .as_ref()
                    .map(|(m, r)| native(&opfor.join("modules").join(m), r));
                let w = base.as_deref().map(WeaponValues::Base);
                let k = stamp_bundle(
                    &p,
                    Some("PACIFIC"),
                    true,
                    d.kits.then_some(&set),
                    w.as_ref(),
                )?;
                rep.ok += k.already_ok;
                rep.mismatches.extend(k.mismatches);
                levels.push(p);
            }
        }
        check_or_apply_screens(opfor, &pdir, &items, &set, &levels, true, &mut rep)?;
        rep.derived = items.len();
        return Ok(rep);
    }

    if current {
        println!(
            "[bf1943plus] overlay up to date ({} bundles of its own)",
            items.len()
        );
    } else {
        // 2. rebuild: the old overlay out of the ledger first (its files go), then each bundle copied and derived
        if ledger && owned(opfor)? {
            open_ledger(opfor)?
                .uninstall(LEDGER_OWNER, false)
                .map_err(|e| format!("ledger uninstall {LEDGER_OWNER}: {e}"))?;
        }
        let mut levels = Vec::new();
        for d in &items {
            let src = native(&vdir, &d.rel);
            let dst = native(&pdir, &d.rel);
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
            }
            fs::copy(&src, &dst)
                .map_err(|e| format!("copy {} -> {}: {e}", src.display(), dst.display()))?;
            if d.reads_bundle() {
                let base = d
                    .values
                    .as_ref()
                    .map(|(m, r)| native(&opfor.join("modules").join(m), r));
                let w = base.as_deref().map(WeaponValues::Base);
                stamp_bundle(
                    &dst,
                    Some("PACIFIC"),
                    false,
                    d.kits.then_some(&set),
                    w.as_ref(),
                )?;
                levels.push(dst);
            }
            rep.rebuilt += 1;
            println!("[bf1943plus] derived {}", d.rel);
        }
        check_or_apply_screens(opfor, &pdir, &items, &set, &levels, false, &mut rep)?;
    }

    // 3. the share list: every Vanilla file BF1943+ reads, by hash
    let mut map = ShareMap::new();
    let mut vfiles = Vec::new();
    walk(&vdir, &vdir, &mut vfiles);
    vfiles.sort();
    let derived: Vec<&str> = items.iter().map(|d| d.rel.as_str()).collect();
    for rel in &vfiles {
        if rel.eq_ignore_ascii_case("manifest.toml") {
            continue;
        }
        let (sha, size) = match from_now.get(rel) {
            Some(h) => h.clone(),
            None => hash_file(&native(&vdir, rel))?,
        };
        let kind = if froms.iter().any(|f| f.eq_ignore_ascii_case(rel)) {
            "from"
        } else {
            "share"
        };
        // a derived bundle's Vanilla copy is not read by BF1943+, only derived from
        if kind == "share" && !derived.iter().any(|d| d.eq_ignore_ascii_case(rel)) {
            rep.shared += 1;
            rep.shared_bytes += size;
        }
        map.insert(rel.clone(), (kind.to_string(), sha, size));
    }
    for d in &items {
        let (sha, size) = hash_file(&native(&pdir, &d.rel))?;
        rep.derived += 1;
        rep.derived_bytes += size;
        map.insert(format!("+{}", d.rel), ("overlay".to_string(), sha, size));
    }
    let text = share_text(&map);
    let list = pdir.join(SHARE_LIST);
    if fs::read_to_string(&list).ok().as_deref() != Some(text.as_str()) {
        xenolith_ledger::atomic::write(&list, &[text.as_bytes()])
            .map_err(|e| format!("write {}: {e}", list.display()))?;
    }

    // 4. the ledger owns the overlay's files and the share list (uninstall removes exactly them)
    if ledger && !owned(opfor)? {
        let mut led = open_ledger(opfor)?;
        let slug = EraId::Bf1943Plus.slug();
        let mut entries: Vec<xenolith_ledger::ledger::Adopt> = items
            .iter()
            .map(|d| xenolith_ledger::ledger::Adopt {
                rel: format!("modules/{slug}/{}", d.rel),
                prior: None,
            })
            .collect();
        entries.push(xenolith_ledger::ledger::Adopt {
            rel: format!("modules/{slug}/{SHARE_LIST}"),
            prior: None,
        });
        led.adopt(LEDGER_OWNER, &entries, &[])
            .map_err(|e| format!("ledger adopt {LEDGER_OWNER}: {e}"))?;
    }
    println!(
        "[bf1943plus] {} bundle(s) of its own ({:.1} MB), {} Vanilla file(s) shared by hash ({:.1} MB)",
        rep.derived,
        rep.derived_bytes as f64 / 1_048_576.0,
        rep.shared,
        rep.shared_bytes as f64 / 1_048_576.0
    );
    Ok(rep)
}

/// The deploy screens and the weapon presentation of the overlay's copies, written or checked.
fn check_or_apply_screens(
    opfor: &Path,
    pdir: &Path,
    items: &[&Derive],
    set: &KitSet,
    levels: &[PathBuf],
    check: bool,
    rep: &mut OverlayReport,
) -> Result<(), String> {
    let deploy: Vec<PathBuf> = items
        .iter()
        .filter(|d| d.deploy)
        .map(|d| native(pdir, &d.rel))
        .filter(|p| p.is_file())
        .collect();
    if !deploy.is_empty() {
        let d = crate::deploy1943::apply_deploy_screens_to(opfor, &deploy, &set.id, check)?;
        rep.ok += d.already_ok;
        rep.mismatches.extend(d.mismatches);
    }
    for d in items.iter().filter(|d| d.weapons) {
        let startup = native(pdir, &d.rel);
        let w = crate::weapons1943::apply_weapon_presentation_to(
            &startup,
            std::slice::from_ref(set),
            levels,
            check,
        )?;
        rep.ok += w.already_ok;
        rep.mismatches.extend(w.mismatches);
        for warning in &w.warnings {
            eprintln!("  warning: {warning}");
        }
    }
    Ok(())
}

/// Whether the ledger records BF1943+'s overlay.
fn owned(opfor: &Path) -> Result<bool, String> {
    Ok(!open_ledger(opfor)?
        .owner_files(LEDGER_OWNER)
        .map_err(|e| format!("ledger: {e}"))?
        .is_empty())
}

fn open_ledger(opfor: &Path) -> Result<xenolith_ledger::ledger::Ledger, String> {
    let mut led =
        xenolith_ledger::ledger::Ledger::with_root(opfor, &opfor.join("ledger").join("opfor"));
    led.recover(false)
        .map_err(|e| format!("ledger recovery failed: {e}"))?;
    Ok(led)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_recipe_lists_only_the_plus_differences() {
        let r = Recipe::shipped();
        assert_eq!(r.base, "bf1943");
        assert_eq!(r.kit_set, opfor_vfs::kitsets::BF1943_PACIFIC);
        assert_eq!(Some(r.kit_set.as_str()), EraId::Bf1943Plus.kit_set());
        assert_eq!(
            Some(r.base.as_str()),
            EraId::Bf1943Plus.base().map(EraId::slug)
        );
        let rels: Vec<&str> = r.items.iter().map(|d| d.rel.as_str()).collect();
        assert_eq!(
            rels,
            [
                "levels/coral_sea/level-00.fbrb",
                "levels/guadal_canal/level-00.fbrb",
                "levels/iwo_jima_s/level-00.fbrb",
                "levels/wake_island_s/level-00.fbrb",
                "levels/mp_common/ingame-00.fbrb",
                "levels/ww2_common/ingame-00.fbrb",
                "async/startup-00.fbrb",
            ]
        );
        // every BF1943 level: its kits and the rebuild's values, from its own .ww2base
        for lv in crate::era_tags::BF1943_LEVELS {
            let d = r
                .items
                .iter()
                .find(|d| d.rel == format!("levels/{lv}/level-00.fbrb"))
                .unwrap();
            assert!(d.kits && !d.deploy && !d.weapons);
            assert_eq!(
                d.values,
                Some((
                    "bf1943".into(),
                    format!("levels/{lv}/level-00.fbrb.ww2base")
                ))
            );
        }
        for rel in crate::deploy1943::INGAME_RELS {
            assert!(r.items.iter().any(|d| d.rel == rel && d.deploy && !d.kits));
        }
        assert!(
            r.items
                .iter()
                .any(|d| d.rel == "async/startup-00.fbrb" && d.weapons)
        );
    }

    #[test]
    fn a_recipe_is_checked() {
        let ok =
            format!("{MAGIC_LINE}\nbase b\nkitset k\nderive a/x.fbrb kits values=b:a/x.base\n");
        let r = Recipe::parse(&ok).unwrap();
        assert_eq!(r.items[0].values, Some(("b".into(), "a/x.base".into())));
        assert!(Recipe::parse("base b\nkitset k\n").is_err(), "no magic");
        assert!(
            Recipe::parse(&format!("{MAGIC_LINE}\nkitset k\n")).is_err(),
            "no base"
        );
        assert!(
            Recipe::parse(&format!("{MAGIC_LINE}\nbase b\n")).is_err(),
            "no kitset"
        );
        assert!(
            Recipe::parse(&format!("{MAGIC_LINE}\nbase b\nkitset k\nderive a\n")).is_err(),
            "no steps"
        );
        assert!(
            Recipe::parse(&format!("{MAGIC_LINE}\nbase b\nkitset k\nderive a odd\n")).is_err(),
            "unknown step"
        );
        assert!(
            Recipe::parse(&format!(
                "{MAGIC_LINE}\nbase b\nkitset k\nderive a kits\nderive A kits\n"
            ))
            .is_err(),
            "twice"
        );
    }

    #[test]
    fn the_share_list_reads_back() {
        let mut m = ShareMap::new();
        m.insert("a b/c.fbrb".into(), ("share".into(), "00".into(), 3));
        m.insert("+x.fbrb".into(), ("overlay".into(), "11".into(), 4));
        m.insert("x.fbrb".into(), ("from".into(), "22".into(), 5));
        assert_eq!(parse_share(&share_text(&m)), m);
    }

    fn put(p: &Path, bytes: &[u8]) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }

    fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
        let mut rels = Vec::new();
        walk(dir, dir, &mut rels);
        rels.into_iter()
            .map(|r| {
                let b = fs::read(native(dir, &r)).unwrap();
                (r, b)
            })
            .collect()
    }

    /// The overlay holds only what the recipe derives; Vanilla's files are only read, and the share list records
    /// every other Vanilla file by hash. A recipe of `copy` steps (no bundle parsing) runs on plain files.
    #[test]
    fn the_overlay_stores_only_its_differences_and_leaves_vanilla_alone() {
        let root = std::env::temp_dir().join(format!("opfor-plus-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let v = root.join("modules").join("bf1943");
        put(&v.join("manifest.toml"), b"id = \"bf1943\"\n");
        put(&v.join(r"levels\wake_island_s\terrain-00.fbrb"), b"terrain");
        put(&v.join(r"levels\wake_island_s\loader-00.fbrb"), b"loader");
        put(&v.join(r"async\other-00.fbrb"), b"other");
        put(&v.join(r"ai\x.hpd"), b"nav");
        put(&v.join(r"levels\wake_island_s\vo\en-00.fbrb"), b"vo");
        let recipe = Recipe::parse(&format!(
            "{MAGIC_LINE}\nbase bf1943\nkitset bf1943-pacific\nderive levels/wake_island_s/loader-00.fbrb copy\n\
             derive levels/missing/level-00.fbrb kits\n"
        ))
        .unwrap();
        let before = tree(&v);
        let rep = build_with(&root, &recipe, false, false).unwrap();
        assert_eq!(tree(&v), before, "Vanilla's files are only read");
        assert_eq!((rep.derived, rep.rebuilt), (1, 1));
        assert_eq!(rep.derived_bytes, 6);
        assert_eq!((rep.shared, rep.shared_bytes), (4, 7 + 5 + 3 + 2));
        let p = module_dir(&root);
        let own = tree(&p);
        assert_eq!(
            own.keys().map(String::as_str).collect::<Vec<_>>(),
            ["base.sha256", "levels/wake_island_s/loader-00.fbrb"]
        );
        let share = parse_share(&String::from_utf8(own["base.sha256"].clone()).unwrap());
        assert_eq!(share["levels/wake_island_s/loader-00.fbrb"].0, "from");
        assert_eq!(share["levels/wake_island_s/terrain-00.fbrb"].0, "share");
        assert_eq!(share["+levels/wake_island_s/loader-00.fbrb"].0, "overlay");
        assert!(!share.contains_key("manifest.toml"));
        // a second run finds it current; a check passes
        assert_eq!(build_with(&root, &recipe, false, false).unwrap().rebuilt, 0);
        assert!(
            build_with(&root, &recipe, true, false)
                .unwrap()
                .mismatches
                .is_empty()
        );
        // Vanilla's source changes: the check says so, a build derives again
        put(&v.join(r"levels\wake_island_s\loader-00.fbrb"), b"loader2");
        let c = build_with(&root, &recipe, true, false).unwrap();
        assert_eq!(c.mismatches.len(), 1, "{:?}", c.mismatches);
        assert_eq!(build_with(&root, &recipe, false, false).unwrap().rebuilt, 1);
        assert_eq!(
            fs::read(p.join(r"levels\wake_island_s\loader-00.fbrb")).unwrap(),
            b"loader2"
        );
        // no Vanilla manifest: BF1943+ needs Vanilla
        fs::remove_file(v.join("manifest.toml")).unwrap();
        assert!(build_with(&root, &recipe, false, false).is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
