//! The committed `Cargo.lock` must resolve the xenolith crates from their pinned git source.
//!
//! A local `[patch."https://github.com/<owner>/xenolith.git"]` in `.cargo/config.toml` (README, "Building against a
//! local xenolith checkout") makes cargo rewrite the lock with path entries: the `x360-*` packages lose their
//! `source = "git+..."` line, and a clean clone's `cargo build --locked` then fails. This test fails on such a lock,
//! so the patched lock is noticed before it is committed.
//!
//! With such a local patch active, the working-copy lock is expected to carry path entries, so the test checks the
//! committed lock (`git show HEAD:Cargo.lock`) instead: that is the lock a clean clone and CI build from. Without the
//! patch (CI, a clean clone) the working-copy lock is checked as before.

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn workspace_file(name: &str) -> String {
    let path = workspace_root().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// Whether `.cargo/config.toml` patches the xenolith git source with a local checkout.
fn local_xenolith_patch_active() -> bool {
    std::fs::read_to_string(workspace_root().join(".cargo").join("config.toml")).is_ok_and(|cfg| {
        cfg.lines()
            .map(str::trim)
            .filter(|l| !l.starts_with('#'))
            .any(|l| l.starts_with("[patch.") && l.contains("xenolith.git"))
    })
}

/// The lock to check: the committed one while a local xenolith patch rewrites the working copy, else the working copy.
fn lock_to_check() -> Option<String> {
    if !local_xenolith_patch_active() {
        return Some(workspace_file("Cargo.lock"));
    }
    let out = Command::new("git")
        .args(["show", "HEAD:Cargo.lock"])
        .current_dir(workspace_root())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The `rev = "..."` values of opfor-cli's xenolith git dependencies.
fn pinned_revs() -> Vec<String> {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    manifest
        .lines()
        .filter(|l| l.trim_start().starts_with("x360-") && l.contains("xenolith.git"))
        .map(|l| {
            let rest = &l[l.find("rev = \"").expect("a pinned rev") + 7..];
            rest[..rest.find('"').unwrap()].to_string()
        })
        .collect()
}

#[test]
fn xenolith_crates_resolve_from_the_pinned_git_rev() {
    let revs = pinned_revs();
    assert!(
        !revs.is_empty(),
        "opfor-cli/Cargo.toml names no pinned xenolith dependency"
    );
    assert!(
        revs.iter().all(|r| r == &revs[0]),
        "the xenolith dependencies pin different revs: {revs:?}"
    );
    let want = format!("?rev={0}#{0}", revs[0]);

    let Some(lock) = lock_to_check() else {
        eprintln!(
            "skipped: a local xenolith patch is active and the committed Cargo.lock could not be read through git"
        );
        return;
    };
    let mut seen = 0;
    for block in lock.split("[[package]]").skip(1) {
        let name = block
            .lines()
            .find_map(|l| l.strip_prefix("name = \""))
            .map(|n| n.trim_end_matches('"'));
        let Some(name) = name.filter(|n| n.starts_with("x360-")) else {
            continue;
        };
        seen += 1;
        let source = block.lines().find_map(|l| l.strip_prefix("source = \""));
        match source {
            None => panic!(
                "Cargo.lock: {name} has no source line - the lock was written with a local xenolith patch active \
                 (README, \"Building against a local xenolith checkout\")"
            ),
            Some(s) => assert!(
                s.starts_with("git+https://github.com/")
                    && s.contains("/xenolith.git")
                    && s.contains(&want),
                "Cargo.lock: {name} resolves from {s}, not xenolith.git at the pinned rev {}",
                revs[0]
            ),
        }
    }
    assert!(seen > 0, "Cargo.lock lists no x360-* package");
}
