//! Build facts for the per-level port cache (round ISK-2): the git revision opfor-cli was built from and whether the
//! sources that make up the build were clean. A dirty or unknown build never gets the cheap cache key: its own stage
//! versions are replaced by the executable's content hash (`level_cache::Versions`). Only the paths that go into the
//! build count (`crates`, the workspace manifests, the toolchain file): the user's local `config\launch.ini` or an
//! untracked folder elsewhere in the checkout does not make a build dirty.
#![allow(clippy::print_stdout, reason = "a build script talks to cargo on stdout")]

use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
}

fn main() {
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default();
    let manifest = Path::new(&manifest);
    let root = manifest.join("../..");
    let rev = git(manifest, &["rev-parse", "HEAD"]).filter(|r| r.len() == 40);
    let paths = ["crates", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"];
    let mut args = vec!["--no-optional-locks", "status", "--porcelain", "--"];
    args.extend(paths);
    let status = git(&root, &args);
    let clean = rev.is_some() && status.is_some_and(|s| s.is_empty());
    println!("cargo:rustc-env=OPFOR_GIT_REV={}", rev.as_deref().unwrap_or(""));
    println!("cargo:rustc-env=OPFOR_GIT_CLEAN={}", u8::from(clean));

    // run again when the commit or a build source changes; not on the index
    let mut git_paths = vec!["HEAD".to_owned(), "packed-refs".to_owned()];
    git_paths.extend(git(manifest, &["symbolic-ref", "-q", "HEAD"]));
    for p in &git_paths {
        if let Some(path) = git(manifest, &["rev-parse", "--git-path", p]).map(|p| manifest.join(p))
            && path.is_file()
        {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
    for p in paths {
        let path = root.join(p);
        if path.exists() {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}
