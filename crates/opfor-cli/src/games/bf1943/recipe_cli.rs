//! The commands over [`super::recipe`] (round BF43-SETUP-01):
//! - `bf1943-recipe derive`: a recipe per WW2-built bundle of an installed BF1943 module (a developer step; the
//!   recipes are committed under `assets/bf1943/recipes`);
//! - `bf1943-recipe made`: an installed module's made entries copied into a made store;
//! - `bf1943-assemble`: the WW2-built bundles assembled from the player's BFBC2 folder, xenolith's port of their XBLA
//!   package and the made store (what `port-bf1943` runs on a fresh install).

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::recipe::{self, Recipe, Roots, SourceIndex, SrcKind, TARGETS};
use crate::bfbc1::flag_val;

fn targets_arg(args: &[String]) -> Vec<String> {
    let only: Vec<String> = args
        .iter()
        .position(|a| a == "--targets")
        .and_then(|i| args.get(i + 1))
        .map(|s| {
            s.split(',')
                .map(|t| t.trim().replace('\\', "/"))
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if only.is_empty() {
        TARGETS.iter().map(|t| (*t).to_owned()).collect()
    } else {
        only
    }
}

/// A recipe at or past this size is written gzipped (`.recipe.gz`): the repository keeps every file under 1 MB
/// (ww2_common's level bundle, Vietnam's nam_common with ten thousand deleted markers, is about 2 MB as text).
const GZIP_FROM: usize = 900_000;

fn read_recipe(dir: &Path, target: &str) -> Result<Recipe, String> {
    let p = dir.join(recipe::recipe_file_name(target));
    let text = if p.is_file() {
        fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?
    } else {
        let gz = p.with_extension("recipe.gz");
        let raw = fs::read(&gz).map_err(|e| format!("{}: {e}", gz.display()))?;
        let mut text = String::new();
        flate2::read::GzDecoder::new(raw.as_slice())
            .read_to_string(&mut text)
            .map_err(|e| format!("{}: {e}", gz.display()))?;
        text
    };
    Recipe::parse(&text).map_err(|e| format!("{}: {e}", p.display()))
}

fn write_recipe(dir: &Path, r: &Recipe) -> Result<PathBuf, String> {
    let p = dir.join(recipe::recipe_file_name(&r.target));
    let text = r.to_text();
    let gz = p.with_extension("recipe.gz");
    let _ = fs::remove_file(&p);
    let _ = fs::remove_file(&gz);
    if text.len() < GZIP_FROM {
        fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
        return Ok(p);
    }
    // no file name or time in the gzip header: the same recipe writes the same bytes
    let mut e = flate2::GzBuilder::new().write(Vec::new(), flate2::Compression::best());
    e.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    let bytes = e.finish().map_err(|e| e.to_string())?;
    fs::write(&gz, bytes).map_err(|e| format!("{}: {e}", gz.display()))?;
    Ok(gz)
}

/// `opfor-cli bf1943-recipe derive|made ...`.
///
/// # Errors
/// Missing arguments, unreadable bundles.
pub fn cmd_bf1943_recipe(args: &[String]) -> Result<(), String> {
    let usage = "usage: opfor-cli bf1943-recipe derive --install <modules/bf1943> --bfbc2 <dir> --out <dir> [--targets a,b]\n\
                 \x20      opfor-cli bf1943-recipe made --install <modules/bf1943> --recipes <dir> --out <made dir> [--targets a,b]";
    let sub = args.first().ok_or(usage)?;
    let install = flag_val(args, "--install").ok_or(usage)?;
    let out = flag_val(args, "--out").ok_or(usage)?;
    let targets = targets_arg(args);
    match sub.as_str() {
        "derive" => {
            let bfbc2 = flag_val(args, "--bfbc2").ok_or(usage)?;
            let mut index = SourceIndex::default();
            let mut report = Vec::new();
            for top in ["Package", "Dist"] {
                let root = bfbc2.join(top);
                let before = index.sources.len();
                index.add_tree(&root, SrcKind::Stock, &mut report);
                // the stock sources' paths are under the BFBC2 folder
                for s in index.sources.iter_mut().skip(before) {
                    s.rel = format!("{top}/{}", s.rel);
                }
            }
            index.add_tree(&install.join("ported"), SrcKind::Ported, &mut report);
            for r in &report {
                println!("  {r}");
            }
            println!(
                "[bf1943-recipe] {} source bundles indexed",
                index.sources.len()
            );
            fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
            for t in &targets {
                let r = recipe::derive(&install.join(t), t, &index)?;
                write_recipe(&out, &r)?;
                let (mut stock, mut ported, mut made) = (0, 0, 0);
                for l in &r.lines {
                    match &l.from {
                        recipe::From::Src(i, _) => match r.sources.get(*i).map(|s| s.kind) {
                            Some(SrcKind::Stock) => stock += 1,
                            _ => ported += 1,
                        },
                        recipe::From::Made(_) => made += 1,
                        recipe::From::Marker => {}
                    }
                }
                println!(
                    "  {t}: {} entries - {stock} stock, {ported} ported, {made} made {:?}",
                    r.lines.len(),
                    r.made_groups()
                );
            }
            Ok(())
        }
        "rewrite" => {
            // the recipes in --install (a recipe folder) written again in the current form (text or gzip)
            for t in &targets {
                let r = read_recipe(&install, t)?;
                write_recipe(&out, &r)?;
            }
            Ok(())
        }
        "made" => {
            let recipes = flag_val(args, "--recipes").ok_or(usage)?;
            let mut total = 0;
            for t in &targets {
                let r = read_recipe(&recipes, t)?;
                let n = recipe::extract_made(&r, &install.join(t), &out)?;
                println!("  {t}: {n} made entries");
                total += n;
            }
            println!("[bf1943-recipe] {total} made entries -> {}", out.display());
            Ok(())
        }
        _ => Err(usage.into()),
    }
}

/// What [`assemble_module`] did.
#[derive(Debug, Default)]
pub struct ModuleReport {
    /// Targets written.
    pub written: Vec<String>,
    /// Targets written byte for byte as the recipe's reference.
    pub identical: usize,
    /// Targets kept because they exist (not forced).
    pub kept: Vec<String>,
    /// Targets not written: their made entries missing, by producer group.
    pub missing: BTreeMap<String, BTreeMap<String, usize>>,
    /// Entries whose bytes differ from the recipe's (target, entry, what).
    pub mismatched: Vec<(String, String, String)>,
}

impl ModuleReport {
    /// The missing made entries summed by producer group.
    #[must_use]
    pub fn missing_by_group(&self) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for g in self.missing.values() {
            for (k, v) in g {
                *out.entry(k.clone()).or_insert(0) += v;
            }
        }
        out
    }
}

/// Assembles the BF1943 module's WW2-built bundles ([`TARGETS`] or `only`) into `<opfor>/modules/bf1943` from the
/// stock BFBC2 folder, `modules/bf1943/ported` and the made store. A target that exists is kept unless `force`. A
/// `.ww2base` target also seeds the bundle beside it when that is missing.
///
/// # Errors
/// A recipe or source that cannot be read, a write error.
pub fn assemble_module(
    opfor: &Path,
    bfbc2: &Path,
    recipes: &Path,
    made: &Path,
    force: bool,
    only: &[String],
) -> Result<ModuleReport, String> {
    let mod_dir = opfor.join("modules").join("bf1943");
    let ported = mod_dir.join("ported");
    let stage = opfor.join("work").join("bf1943").join("assemble_stage");
    let mut rep = ModuleReport::default();
    let targets: Vec<String> = if only.is_empty() {
        TARGETS.iter().map(|t| (*t).to_owned()).collect()
    } else {
        only.to_vec()
    };
    for t in &targets {
        let out = mod_dir.join(t);
        if out.is_file() && !force {
            rep.kept.push(t.clone());
            continue;
        }
        let r = read_recipe(recipes, t)?;
        let roots = Roots {
            stock: bfbc2,
            ported: &ported,
            made,
            stage: &stage,
        };
        let o = recipe::assemble(&r, &roots, &out)?;
        if !o.missing_made.is_empty() {
            rep.missing.insert(t.clone(), o.missing_made.clone());
        }
        for (n, w) in o.mismatched {
            rep.mismatched.push((t.clone(), n, w));
        }
        if o.written {
            println!(
                "  [BF1943 assemble] {t}: {} stock, {} ported, {} made entries{}",
                o.from_stock,
                o.from_ported,
                o.from_made,
                if o.file_identical {
                    " (file identical to the reference)"
                } else {
                    ""
                }
            );
            if o.file_identical {
                rep.identical += 1;
            }
            rep.written.push(t.clone());
            if let Some(plain) = t.strip_suffix(".ww2base") {
                let p = mod_dir.join(plain);
                if !p.is_file() {
                    fs::copy(&out, &p)
                        .map_err(|e| format!("{} -> {}: {e}", out.display(), p.display()))?;
                }
            }
        }
    }
    Ok(rep)
}

/// The made store's default place.
#[must_use]
pub fn default_made(opfor: &Path) -> PathBuf {
    opfor.join("work").join("bf1943").join("made")
}

/// The recipes' default place (shipped with bfo's assets).
#[must_use]
pub fn default_recipes(opfor: &Path) -> PathBuf {
    opfor.join("assets").join("bf1943").join("recipes")
}

/// The error a fresh install stops with while made entries are missing.
#[must_use]
pub fn missing_message(rep: &ModuleReport, made: &Path) -> String {
    let groups: Vec<String> = rep
        .missing_by_group()
        .iter()
        .map(|(g, n)| format!("{g} {n}"))
        .collect();
    format!(
        "BF1943: {} of the WW2-built bundles need entries only the retired WW2 rebuild made, and the made store {} \
         does not hold them (by producer: {}). Their producers are not ported to Rust yet (BF43-SETUP-01 follow-ups); \
         the stock BFBC2 and ported XBLA entries of the same bundles assemble from the player's own files.",
        rep.missing.len(),
        made.display(),
        groups.join(", ")
    )
}

/// `opfor-cli bf1943-assemble [--opfor <dir>] --bfbc2 <dir> [--recipes <dir>] [--made <dir>] [--force] [--targets a,b]`.
///
/// # Errors
/// Missing arguments; made entries missing or differing; read and write errors.
pub fn cmd_bf1943_assemble(default_root: &Path, args: &[String]) -> Result<(), String> {
    let opfor = flag_val(args, "--opfor").unwrap_or_else(|| default_root.to_path_buf());
    let bfbc2 = flag_val(args, "--bfbc2").ok_or(
        "usage: opfor-cli bf1943-assemble [--opfor <dir>] --bfbc2 <dir> [--recipes <dir>] [--made <dir>] [--force] [--targets a,b]",
    )?;
    let recipes = flag_val(args, "--recipes").unwrap_or_else(|| default_recipes(&opfor));
    let made = flag_val(args, "--made").unwrap_or_else(|| default_made(&opfor));
    let force = args.iter().any(|a| a == "--force");
    let only: Vec<String> = if args.iter().any(|a| a == "--targets") {
        targets_arg(args)
    } else {
        Vec::new()
    };
    let rep = assemble_module(&opfor, &bfbc2, &recipes, &made, force, &only)?;
    println!(
        "[bf1943-assemble] {} written ({} identical to the reference), {} kept",
        rep.written.len(),
        rep.identical,
        rep.kept.len()
    );
    for (t, n, w) in &rep.mismatched {
        println!("  mismatch {t}: {n}: {w}");
    }
    if !rep.mismatched.is_empty() {
        return Err(format!(
            "{} entries differ from their recipes",
            rep.mismatched.len()
        ));
    }
    if !rep.missing.is_empty() {
        return Err(missing_message(&rep, &made));
    }
    Ok(())
}
