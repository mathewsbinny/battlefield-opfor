//! docs-check: the documentation checker of battlefield-opfor and its sibling repositories.
//!
//! For every Markdown file under the paths it is given, it checks:
//! - **links:** every relative link (`[text](path)`, `![alt](path)`, `[id]: path`) names a file or folder that
//!   exists; a `#fragment` names a heading (GitHub's slug) or an `<a id>` of the target page. Links with a scheme
//!   are not fetched; code spans and fenced blocks hold no links. Player pages link only to other player pages.
//! - **control characters:** no form feed or other C0 character; no tab outside a fenced Makefile / TSV block.
//! - **hygiene** (`--hygiene`): no decompiler auto-names, no paths into a user profile, no e-mail addresses.
//! - **the standard** (pages under the configured `standard` paths): YAML front matter with valid title, type,
//!   audience, status, owner and last-reviewed; one H1 equal to the title; the type matches its folder; lower-case
//!   kebab-case names, ADRs `NNNN-title.md`; no forbidden folders. A `status: current` page reviewed more than
//!   `review-days` ago is a warning.
//! - **generated files** keep their generator's banner; the standard's rules skip them, the link checks do not.
//! - **pending files** (a later round brings them under the standard): the standard's rules skip them and their
//!   link problems are warnings. A pending entry that names no file is an error.
//!
//! The configuration is `.docs-check.toml` in the repository root (`config.rs`). Errors exit 1; warnings exit 0
//! unless `--deny-warnings`.

pub mod config;
pub mod markdown;
pub mod rules;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub use config::Config;
use rules::Finding;

/// The folders a walk never enters.
const SKIP_DIRS: [&str; 5] = [".git", "target", "node_modules", "__pycache__", ".cargo"];

pub struct Options {
    pub root: PathBuf,
    pub paths: Vec<PathBuf>,
    pub hygiene: bool,
    pub config: Config,
    /// Days since 1970-01-01.
    pub today: i64,
}

#[derive(Default)]
pub struct Report {
    pub files: usize,
    pub links: usize,
    /// (path from the root, finding), sorted.
    pub findings: Vec<(String, Finding)>,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.findings.iter().filter(|(_, f)| !f.warning).count()
    }
    pub fn warnings(&self) -> usize {
        self.findings.iter().filter(|(_, f)| f.warning).count()
    }
}

/// Today as days since 1970-01-01 (UTC).
pub fn today() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    (secs / 86_400) as i64
}

/// Every Markdown file under the given paths, as (path on disk, path from the root with `/`).
fn collect(root: &Path, paths: &[PathBuf]) -> Result<Vec<(PathBuf, String)>, String> {
    let mut out = Vec::new();
    for p in paths {
        let full = if p.is_absolute() { p.clone() } else { root.join(p) };
        if full.is_file() {
            if is_md(&full) {
                out.push(full);
            }
        } else if full.is_dir() {
            walk(&full, &mut out);
        } else {
            return Err(format!("{}: no such file or folder", p.display()));
        }
    }
    let mut seen = HashSet::new();
    let mut res = Vec::new();
    for f in out {
        let rel = rel_path(root, &f);
        if seen.insert(rel.clone()) {
            res.push((f, rel));
        }
    }
    Ok(res)
}

fn is_md(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for e in entries {
        let name = e
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if e.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(&e, out);
            }
        } else if is_md(&e) {
            out.push(e);
        }
    }
}

/// `p` relative to `root`, with `/` separators (the path itself when it is outside the root).
pub fn rel_path(root: &Path, p: &Path) -> String {
    let p = normalize(p);
    let r = normalize(root);
    let rel = p.strip_prefix(&r).unwrap_or(&p);
    rel.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Removes `.` and resolves `..` without touching the file system.
pub fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

struct Checker<'a> {
    opts: &'a Options,
    anchors: HashMap<PathBuf, HashSet<String>>,
    listings: HashMap<PathBuf, HashSet<String>>,
}

impl Checker<'_> {
    /// The first component of `dest` below the root whose case differs from the folder listing (Windows and
    /// macOS find the file anyway; GitHub and Linux do not).
    fn case_mismatch(&mut self, dest: &Path) -> Option<String> {
        let root = normalize(&self.opts.root);
        let rel = dest.strip_prefix(&root).ok()?;
        let mut dir = root.clone();
        for c in rel.components() {
            let Component::Normal(name) = c else { return None };
            let name = name.to_string_lossy().into_owned();
            let listing = self.listings.entry(dir.clone()).or_insert_with(|| {
                fs::read_dir(&dir)
                    .map(|rd| {
                        rd.filter_map(Result::ok)
                            .map(|e| e.file_name().to_string_lossy().into_owned())
                            .collect()
                    })
                    .unwrap_or_default()
            });
            if !listing.contains(&name) {
                return Some(name);
            }
            dir.push(&name);
        }
        None
    }

    fn anchors_of(&mut self, p: &Path) -> &HashSet<String> {
        self.anchors
            .entry(p.to_path_buf())
            .or_insert_with(|| markdown::anchors(&fs::read_to_string(p).unwrap_or_default()))
    }

    /// The link findings of one page, and how many relative links it has.
    fn links(&mut self, path: &Path, rel: &str, text: &str) -> (Vec<Finding>, usize) {
        let mut out = Vec::new();
        let mut count = 0;
        let base = path.parent().unwrap_or(Path::new("."));
        let player = self.opts.config.is_player(rel);
        let (prose, _) = markdown::split(text);
        for line in &prose {
            for target in markdown::link_targets(line.text) {
                if markdown::has_scheme(&target) {
                    continue;
                }
                count += 1;
                let (part, frag) = target.split_once('#').unwrap_or((&target, ""));
                let part = markdown::percent_decode(part);
                let frag = markdown::percent_decode(frag);
                let b = part.as_bytes();
                if part.starts_with('/')
                    || (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/'))
                {
                    out.push(Finding::error(line.number, format!("absolute link `{target}`")));
                    continue;
                }
                let dest = if part.is_empty() {
                    path.to_path_buf()
                } else {
                    normalize(&base.join(&part))
                };
                if !dest.exists() {
                    out.push(Finding::error(line.number, format!("broken link `{target}`")));
                    continue;
                }
                if let Some(bad) = self.case_mismatch(&dest) {
                    out.push(Finding::error(
                        line.number,
                        format!(
                            "link `{target}`: `{bad}` differs in case from the name on disk (GitHub is case-sensitive)"
                        ),
                    ));
                    continue;
                }
                if player {
                    let drel = rel_path(&self.opts.root, &dest);
                    if !self.opts.config.is_player(&drel) {
                        out.push(Finding::error(
                            line.number,
                            format!("a player page links only to player pages, not `{target}`"),
                        ));
                    }
                }
                if !frag.is_empty() && dest.is_file() && is_md(&dest) && !self.anchors_of(&dest).contains(&frag) {
                    let what = if part.is_empty() {
                        "this file".to_owned()
                    } else {
                        part.clone()
                    };
                    out.push(Finding::error(
                        line.number,
                        format!("missing anchor `#{frag}` in `{what}`"),
                    ));
                }
            }
        }
        (out, count)
    }

    fn page(&mut self, path: &Path, rel: &str, report: &mut Report) {
        let text = match fs::read(path) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => {
                report
                    .findings
                    .push((rel.to_owned(), Finding::error(0, format!("cannot read: {e}"))));
                return;
            }
        };
        let cfg = &self.opts.config;
        let pending = cfg.pending_round(rel).map(str::to_owned);
        let (mut found, n) = self.links(path, rel, &text);
        report.links += n;
        if let Some(round) = &pending {
            for f in &mut found {
                f.warning = true;
                f.message = format!("{} (pending {round})", f.message);
            }
        }
        found.extend(rules::check_control(&text));
        if self.opts.hygiene {
            found.extend(rules::check_hygiene(&text));
        }
        if let Some(banner) = cfg.generated.get(rel) {
            let head: Vec<&str> = text.lines().take(5).collect();
            if !head.iter().any(|l| l.contains(banner.as_str())) {
                found.push(Finding::error(
                    1,
                    format!("generated file without its banner `{banner}`: regenerate it, never edit it"),
                ));
            }
        } else if pending.is_none() && !cfg.is_exempt(rel) && cfg.under_standard(rel) {
            found.extend(rules::check_names(rel, &cfg.forbidden_dirs));
            found.extend(rules::check_front_matter(
                rel,
                &text,
                cfg.is_player(rel),
                self.opts.today,
                cfg.review_days,
            ));
        }
        report.files += 1;
        report.findings.extend(found.into_iter().map(|f| (rel.to_owned(), f)));
    }
}

/// Checks the pages and returns the report; `Err` for a usage problem (a path that does not exist).
pub fn run(opts: &Options) -> Result<Report, String> {
    let files = collect(&opts.root, &opts.paths)?;
    let mut report = Report::default();
    let mut checker = Checker {
        opts,
        anchors: HashMap::new(),
        listings: HashMap::new(),
    };
    for (path, rel) in &files {
        checker.page(path, rel, &mut report);
    }
    for (entry, round) in &opts.config.pending {
        if !opts.root.join(entry.trim_end_matches('/')).exists() {
            report.findings.push((
                ".docs-check.toml".to_owned(),
                Finding::error(0, format!("pending entry `{entry}` ({round}) names no file: remove it")),
            ));
        }
    }
    for entry in opts.config.generated.keys() {
        if !opts.root.join(entry).is_file() {
            report.findings.push((
                ".docs-check.toml".to_owned(),
                Finding::error(0, format!("generated entry `{entry}` names no file")),
            ));
        }
    }
    report.findings.sort();
    Ok(report)
}
