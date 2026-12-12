//! The game-data test tier (README, "Game-data tests (the BFO_ROOT tier)"; round CI-32BIT1).
//!
//! Tests that read a real install or game files are marked `#[ignore = "game: ..."]`, so a plain `cargo test` (and
//! CI) lists them as ignored instead of letting them return early and pass. They run on request:
//!
//! ```text
//! BFO_ROOT=<a battlefield-opfor checkout with its install> cargo test --workspace -- --ignored
//! ```
//!
//! (`tools/game_tier.ps1` does that, and skips by name the tests whose own input variable is unset). Inside the tier
//! a missing input fails the test with the variable to set; it never passes silently.

use std::path::PathBuf;

/// The variable naming the install the tier reads: a battlefield-opfor checkout with `engine\` and `modules\`.
pub const ROOT_VAR: &str = "BFO_ROOT";

/// `BFO_ROOT`, which must name a folder. Panics otherwise (only game-tier tests call this).
pub fn root() -> PathBuf {
    let Some(v) = std::env::var_os(ROOT_VAR) else {
        panic!("game tier: set {ROOT_VAR} to a battlefield-opfor checkout with its install");
    };
    let p = PathBuf::from(v);
    assert!(p.is_dir(), "game tier: {ROOT_VAR}={} is not a folder", p.display());
    p
}

/// A test's own input variable (a path, or a `;`-separated list of paths). Panics naming it when unset or empty.
pub fn var(name: &str) -> String {
    match std::env::var(name) {
        Ok(v) if !v.trim().is_empty() => v,
        _ => panic!("game tier: this test reads {name}; set it (README, \"Game-data tests\")"),
    }
}

/// A test's input path: `name` when set, else `BFO_ROOT\<rel>`. Panics when neither names an existing file or folder.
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
}
