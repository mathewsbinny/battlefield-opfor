//! `docs-check [--hygiene] [--quiet] [--deny-warnings] [--root <dir>] [--config <file>] <file-or-folder>...`
//!
//! Prints `path:line: error: problem` (or `warning:`) for each finding and a count line on stderr. Exit codes:
//! 0 no errors, 1 errors (or warnings with `--deny-warnings`), 2 a usage or configuration problem.
//! Paths are taken from the current folder; `--root` (default: the current folder) is the repository root the
//! rules see paths from, and `--config` defaults to `<root>/.docs-check.toml` (the standard's layout without one).

use std::path::PathBuf;
use std::process::ExitCode;

use docs_check::{Config, Options, run, today};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut hygiene = false;
    let mut quiet = false;
    let mut deny_warnings = false;
    let mut root: Option<PathBuf> = None;
    let mut config: Option<PathBuf> = None;
    let mut paths = Vec::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--hygiene" => hygiene = true,
            "--quiet" => quiet = true,
            "--deny-warnings" => deny_warnings = true,
            "--root" | "--config" => {
                let Some(v) = args.next() else {
                    eprintln!("docs-check: {a} needs a value");
                    return ExitCode::from(2);
                };
                if a == "--root" {
                    root = Some(v.into())
                } else {
                    config = Some(v.into())
                }
            }
            s if s.starts_with("--") => {
                eprintln!("docs-check: unknown option {s}");
                return ExitCode::from(2);
            }
            _ => paths.push(PathBuf::from(a)),
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let root = root.map_or(cwd.clone(), |r| if r.is_absolute() { r } else { cwd.join(r) });
    if paths.is_empty() {
        paths.push(root.clone());
    }
    let paths = paths
        .into_iter()
        .map(|p| if p.is_absolute() { p } else { cwd.join(p) })
        .collect();
    let config_path = config.unwrap_or_else(|| root.join(".docs-check.toml"));
    let config = match std::fs::read_to_string(&config_path) {
        Ok(text) => match Config::parse(&text) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("docs-check: {}: {e}", config_path.display());
                return ExitCode::from(2);
            }
        },
        Err(_) => Config::standard_layout(),
    };
    let opts = Options {
        root,
        paths,
        hygiene,
        config,
        today: today(),
    };
    let report = match run(&opts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("docs-check: {e}");
            return ExitCode::from(2);
        }
    };
    for (rel, f) in &report.findings {
        let kind = if f.warning { "warning" } else { "error" };
        println!("{rel}:{}: {kind}: {}", f.line, f.message);
    }
    if !quiet {
        eprintln!(
            "docs-check: {} files, {} links, {} errors, {} warnings",
            report.files,
            report.links,
            report.errors(),
            report.warnings()
        );
    }
    if report.errors() > 0 || (deny_warnings && report.warnings() > 0) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
