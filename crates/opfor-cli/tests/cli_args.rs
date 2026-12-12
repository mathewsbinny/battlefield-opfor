//! SETUP-09: the built `opfor-cli` refuses options a command does not take, and names its option table.
use std::path::PathBuf;
use std::process::{Command, Output};

fn scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("opfor-cli-args-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn run(cwd: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_opfor-cli"))
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap()
}

#[test]
fn version_prints_the_option_table_fingerprint() {
    let dir = scratch("version");
    let out = run(&dir, &["version"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        opfor_vfs::cli_spec::parse_identity(&stdout),
        Some(opfor_vfs::cli_spec::fingerprint().as_str()),
        "{stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unknown_options_fail_and_change_nothing() {
    let dir = scratch("unknown");
    let opfor = dir.display().to_string();
    for args in [
        // the BOTSPAWN-LIVE case, misspelt
        vec![
            "era-tags",
            "--era",
            "bf1943",
            "--kit-set",
            "bf1943-pacific",
            "--opfor",
            &opfor,
        ],
        // the kit-set switch is gone (BF43-ERA-01): no command takes `--kitset`
        vec![
            "install",
            "--kitset",
            "bf1943-pacific",
            "--opfor",
            &opfor,
            "--dry-run",
        ],
        // a help flag after a command used to run the command
        vec!["install", "--help", "--opfor", &opfor],
        vec!["bf1943", "navmeshes", "--froce", "--opfor", &opfor],
        vec!["write-manifests", "--opfor"],
    ] {
        let out = run(&dir, &args);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{args:?} succeeded");
        assert!(
            stderr.contains("does not take option") || stderr.contains("needs a value"),
            "{args:?}: {stderr}"
        );
    }
    // nothing was written
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}
