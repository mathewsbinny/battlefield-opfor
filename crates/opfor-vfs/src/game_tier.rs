//! The game-data test tier (docs/dev/how-to/run-the-game-data-tests.md; rounds CI-32BIT1, TEST-DATA1).
//!
//! Tests that read a real install or game files are marked `#[ignore = "game: ..."]`, so a plain `cargo test` (and
//! CI) lists them as ignored instead of letting them return early and pass. They run on request:
//!
//! ```text
//! cargo test --workspace -- --ignored --show-output
//! ```
//!
//! (`tools/game_tier.ps1` does that). Each input has a default, so the tier needs no variables on a machine with the
//! data:
//! - the install ([`root`]): `BFO_ROOT`, else the checkout the test was built from when it holds an install
//!   (`engine\` and `modules\`);
//! - the stock BFBC2 folder ([`stock_bfbc2`]): `OPFOR_BFBC2_DIR`, else the installer's default
//!   `<system drive>\Games\Battlefield Bad Company 2` (the suite data registry's `bfbc2-retail` set);
//! - the suite's data root ([`data_root`]): `BFBC2_DATA`, else the `_data` folder of the projects folder above the
//!   checkout (as the suite's `bc2_gamefs::data::registry`);
//! - a test's own input ([`input`], [`inputs`]): its variable, else the first of its defaults that exists.
//!
//! A variable that is set but names nothing fails its test. When an input has no variable and none of its defaults
//! exists, the test prints `game tier: SKIPPED: <why>` and returns ([`skip`]); `BFO_GAME_TIER_STRICT=1` turns
//! every skip into a failure, so a run can prove that nothing was skipped.

use std::path::{Path, PathBuf};

/// The variable naming the install the tier reads: a battlefield-opfor checkout with `engine\` and `modules\`.
pub const ROOT_VAR: &str = "BFO_ROOT";
/// The variable naming the stock BFBC2 folder (the one with `BFBC2Game.exe`).
pub const STOCK_VAR: &str = "OPFOR_BFBC2_DIR";
/// The suite's data-root variable (`bc2_gamefs::data::registry::DATA_ENV`).
pub const DATA_VAR: &str = "BFBC2_DATA";
/// Set to `1`: a skip fails its test instead.
pub const STRICT_VAR: &str = "BFO_GAME_TIER_STRICT";

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The checkout this test binary was built from (`crates/opfor-vfs/../..`).
fn checkout() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    here.canonicalize().unwrap_or(here)
}

fn has_install(p: &Path) -> bool {
    p.join("engine").is_dir() && p.join("modules").is_dir()
}

/// The install the tier reads: `BFO_ROOT` (which must name a folder), else the checkout the test was built from
/// when it holds an install. None when neither.
pub fn default_root() -> Option<PathBuf> {
    if let Some(p) = env_path(ROOT_VAR) {
        assert!(p.is_dir(), "game tier: {ROOT_VAR}={} is not a folder", p.display());
        return Some(p);
    }
    Some(checkout()).filter(|p| has_install(p))
}

/// The install the tier reads ([`default_root`]). Panics when there is none (only game-tier tests call this).
pub fn root() -> PathBuf {
    default_root().unwrap_or_else(|| {
        panic!(
            "game tier: set {ROOT_VAR} to a battlefield-opfor checkout with its install ({} holds none)",
            checkout().display()
        )
    })
}

/// The stock BFBC2 folder: `OPFOR_BFBC2_DIR` (which must hold `BFBC2Game.exe`), else the installer's default
/// `<system drive>\Games\Battlefield Bad Company 2` when it holds `BFBC2Game.exe`. Never written.
pub fn stock_bfbc2() -> Option<PathBuf> {
    if let Some(p) = env_path(STOCK_VAR) {
        assert!(
            p.join("BFBC2Game.exe").is_file(),
            "game tier: {STOCK_VAR}={} holds no BFBC2Game.exe",
            p.display()
        );
        return Some(p);
    }
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
    Some(PathBuf::from(format!(r"{drive}\Games\Battlefield Bad Company 2")))
        .filter(|p| p.join("BFBC2Game.exe").is_file())
}

/// The suite's data root: `BFBC2_DATA`, else the first `_data` folder at or above the checkout (a round's worktree,
/// `_rounds\<round>\battlefield-opfor`, finds the projects folder's).
pub fn data_root() -> Option<PathBuf> {
    if let Some(p) = env_path(DATA_VAR) {
        return Some(p);
    }
    checkout().ancestors().map(|a| a.join("_data")).find(|d| d.is_dir())
}

/// `rels` below [`default_root`] (none without an install).
pub fn in_root(rels: &[&str]) -> Vec<PathBuf> {
    default_root().map_or_else(Vec::new, |r| rels.iter().map(|x| r.join(x)).collect())
}

/// `rels` below [`stock_bfbc2`] (none without the stock game).
pub fn in_stock(rels: &[&str]) -> Vec<PathBuf> {
    stock_bfbc2().map_or_else(Vec::new, |r| rels.iter().map(|x| r.join(x)).collect())
}

/// `rels` below [`data_root`] (none without it).
pub fn in_data(rels: &[&str]) -> Vec<PathBuf> {
    data_root().map_or_else(Vec::new, |r| rels.iter().map(|x| r.join(x)).collect())
}

fn strict() -> bool {
    std::env::var(STRICT_VAR).is_ok_and(|v| v.trim() == "1")
}

/// A test that cannot find its data: prints `game tier: SKIPPED: <why>` (the caller then returns), or fails with
/// `BFO_GAME_TIER_STRICT=1`.
pub fn skip(why: &str) {
    assert!(!strict(), "game tier ({STRICT_VAR}=1): {why}");
    println!("game tier: SKIPPED: {why}");
}

fn listed(defaults: &[PathBuf]) -> String {
    if defaults.is_empty() {
        "no install, stock game or data folder found".to_owned()
    } else {
        defaults
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// A test's input path: `name` when set (it must exist), else the first of `defaults` that exists. None after a
/// [`skip`] when neither.
pub fn input(name: &str, defaults: &[PathBuf]) -> Option<PathBuf> {
    if let Some(p) = env_path(name) {
        assert!(p.exists(), "game tier: {name}={} not found", p.display());
        return Some(p);
    }
    if let Some(p) = defaults.iter().find(|p| p.exists()) {
        println!("game tier: {name} unset, reading {}", p.display());
        return Some(p.clone());
    }
    skip(&format!(
        "{name} is unset and none of its defaults exists ({})",
        listed(defaults)
    ));
    None
}

/// A test's `;`-separated input paths: `name` when set (each must exist), else every one of `defaults` that exists.
/// None after a [`skip`] when neither gives one.
pub fn inputs(name: &str, defaults: &[PathBuf]) -> Option<Vec<PathBuf>> {
    if let Ok(v) = std::env::var(name)
        && !v.trim().is_empty()
    {
        let list: Vec<PathBuf> = v
            .split(';')
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .collect();
        for p in &list {
            assert!(
                p.exists(),
                "game tier: {name} names {}, which is not found",
                p.display()
            );
        }
        return Some(list);
    }
    let found: Vec<PathBuf> = defaults.iter().filter(|p| p.exists()).cloned().collect();
    if found.is_empty() {
        skip(&format!(
            "{name} is unset and none of its defaults exists ({})",
            listed(defaults)
        ));
        return None;
    }
    for p in &found {
        println!("game tier: {name} unset, reading {}", p.display());
    }
    Some(found)
}

/// A test's own input variable (a path, or a `;`-separated list of paths), with no default. Panics naming it when
/// unset or empty.
pub fn var(name: &str) -> String {
    match std::env::var(name) {
        Ok(v) if !v.trim().is_empty() => v,
        _ => panic!("game tier: this test reads {name}; set it (docs/dev/how-to/run-the-game-data-tests.md)"),
    }
}

/// A test's input path: `name` when set, else `<root>\<rel>`. Panics when neither names an existing file or folder.
pub fn path(name: &str, rel: &str) -> PathBuf {
    let p = match std::env::var_os(name) {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => root().join(rel),
    };
    assert!(
        p.exists(),
        "game tier: {} not found (set {name}, or {ROOT_VAR} to an install with {rel})",
        p.display()
    );
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "game tier: this test reads OPFOR_GAME_TIER_SELFTEST_UNSET")]
    fn an_unset_input_fails_loudly() {
        var("OPFOR_GAME_TIER_SELFTEST_UNSET");
    }

    /// An input with no variable and no default that exists skips (prints, gives None); the first default that
    /// exists is taken; every existing default for a list.
    #[test]
    fn defaults_are_taken_in_order_and_a_missing_input_skips() {
        if strict() {
            return; // the strict switch is for the game tier; this checks the plain skip
        }
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let none = here.join("no such file");
        let a = here.join("Cargo.toml");
        let b = here.join("src");
        assert_eq!(
            input("OPFOR_GAME_TIER_SELFTEST_UNSET", std::slice::from_ref(&none)),
            None
        );
        assert_eq!(input("OPFOR_GAME_TIER_SELFTEST_UNSET", &[]), None);
        assert_eq!(
            input("OPFOR_GAME_TIER_SELFTEST_UNSET", &[none.clone(), a.clone(), b.clone()]),
            Some(a.clone())
        );
        assert_eq!(
            inputs("OPFOR_GAME_TIER_SELFTEST_UNSET", &[a.clone(), none, b.clone()]),
            Some(vec![a, b])
        );
    }

    /// The checkout is the repository root (it holds the workspace's Cargo.toml and crates).
    #[test]
    fn the_checkout_is_the_repository_root() {
        let c = checkout();
        assert!(
            c.join("Cargo.toml").is_file() && c.join("crates").join("opfor-vfs").is_dir(),
            "{}",
            c.display()
        );
    }
}
