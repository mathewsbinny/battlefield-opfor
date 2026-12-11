//! The options every `opfor-cli` command accepts, and the CLI's identity (SETUP-09).
//!
//! `opfor-cli` parses its arguments by hand (`--flag value` lookups). Before SETUP-09 an option a command did not
//! read was ignored without a word: the Dec 3 `opfor-cli.exe` took an option it did not know (`era-tags --kitset`, since
//! BF43-ERA-01 gone: each era has its own kit set) and stamped nothing. This table is what `opfor-cli` checks its arguments against before it runs a command
//! ([`check`]): an option the command does not take, a value-taking option without its value, or a positional
//! argument the command has no place for is an error.
//!
//! The table is shared with Setup, which (1) checks in its tests that the arguments it builds are accepted, and
//! (2) refuses to run an `opfor-cli.exe` whose [`fingerprint`] (`opfor-cli version`) is not its own: a CLI from
//! another build (one without the `version` command, or with other commands or options) is stale for this Setup.
//!
//! Adding or changing a command's options means changing this table (a test in `opfor-cli` fails when a parsed
//! option is missing here), and that changes the fingerprint, so a Setup built with the new table refuses the old
//! CLI. Bump [`REVISION`] when a behaviour Setup relies on changes without any option changing.

/// Bumped by hand when the CLI's behaviour that Setup relies on changes and no option does (see the module docs).
pub const REVISION: u32 = 1;

/// How many positional (non-option) arguments a command takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Positionals {
    /// At most this many.
    UpTo(usize),
    /// Any number (bundle or folder lists).
    Any,
}

/// One command's accepted options.
#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    pub name: &'static str,
    /// Options followed by a value (`--opfor <dir>`).
    pub values: &'static [&'static str],
    /// Options without a value (`--check`).
    pub switches: &'static [&'static str],
    pub positionals: Positionals,
}

const fn cmd(
    name: &'static str,
    values: &'static [&'static str],
    switches: &'static [&'static str],
    positionals: Positionals,
) -> CommandSpec {
    CommandSpec {
        name,
        values,
        switches,
        positionals,
    }
}

const NONE: Positionals = Positionals::UpTo(0);

/// Every leaf command `opfor-cli` dispatches (the `bfbc1` / `bf1943` / `bfbc2` group aliases forward to these).
pub const COMMANDS: &[CommandSpec] = &[
    cmd("version", &[], &[], NONE),
    cmd("setup-engine", &["--host"], &[], Positionals::UpTo(1)),
    cmd("sync-cache", &[], &[], NONE),
    cmd("build-hub", &[], &[], NONE),
    cmd(
        "stext-check",
        &["--opfor", "--json"],
        &["--staging"],
        Positionals::Any,
    ),
    cmd("apt-info", &[], &[], Positionals::UpTo(1)),
    cmd("setup-bfbc2", &["--bfbc2", "--opfor", "--host"], &[], NONE),
    cmd("build-havok-template", &[], &[], Positionals::UpTo(2)),
    cmd(
        "port-bf1943",
        &[
            "--xbla",
            "--bfbc2",
            "--opfor",
            "--recipes",
            "--made",
            "--ww2-weapon-shaders",
        ],
        &[],
        NONE,
    ),
    cmd(
        "port-onslaught",
        &["--source", "--onslaught-dir", "--bfbc2", "--opfor"],
        &[],
        NONE,
    ),
    cmd(
        "bf1943-level-shaders",
        &["--opfor", "--xenon", "--levels", "--ww2-weapon-shaders"],
        &[],
        NONE,
    ),
    cmd(
        "port-bfbc1",
        &["--iso", "--bfbc2", "--opfor", "--mode", "--levels"],
        &["--skip-streaming"],
        NONE,
    ),
    cmd(
        "port-bfbc1-streaming",
        &["--opfor", "--xenolith", "--out"],
        &[],
        NONE,
    ),
    cmd(
        "bfbc1-ui-parity",
        &["--opfor", "--bfbc2", "--iso"],
        &[],
        NONE,
    ),
    cmd(
        "bfbc1-mainmenu",
        &["--opfor", "--bfbc2", "--iso"],
        &[],
        NONE,
    ),
    cmd("bfbc1-movies", &["--opfor", "--iso"], &[], NONE),
    cmd(
        "bfbc1-cutscenes",
        &["--opfor", "--iso", "--source", "--xenolith"],
        &["--force"],
        NONE,
    ),
    cmd("bfbc1-sp-loaders", &[], &[], NONE),
    cmd("bfbc1-mp-loaders", &[], &[], NONE),
    cmd("bfbc1-navmeshes", &["--opfor", "--iso"], &["--force"], NONE),
    cmd("bfbc1-level-gamemode", &["--opfor"], &["--check"], NONE),
    cmd("era-tags", &["--opfor", "--era"], &["--check"], NONE),
    cmd("kitset-capture", &["--bundle", "--id", "--team"], &[], NONE),
    cmd("gm3-data", &["--opfor"], &["--check"], NONE),
    cmd(
        "era-ui-input-parity",
        &["--era", "--opfor", "--ww2-common-out", "--ww2-common-base"],
        &["--check-only"],
        NONE,
    ),
    cmd("apt-mouse-fix", &[], &[], Positionals::UpTo(2)),
    cmd("rename-xenon-atlases", &[], &[], Positionals::UpTo(2)),
    cmd("startup-strip-tombstones", &[], &[], Positionals::UpTo(2)),
    cmd(
        "bfbc1-menu-fix",
        &["--in", "--out", "--pristine"],
        &["--no-mouse"],
        NONE,
    ),
    cmd(
        "bfbc2-menus",
        &["--opfor", "--era", "--in", "--out"],
        &[],
        NONE,
    ),
    cmd(
        "console-menus",
        &["--game", "--in", "--out", "--report", "--dump"],
        &[],
        NONE,
    ),
    cmd("apt-fn2-fix", &["--opfor"], &["--check"], Positionals::Any),
    cmd(
        "console-refs-case",
        &["--opfor", "--era"],
        &["--check"],
        Positionals::Any,
    ),
    cmd("bf1943-icons-fix", &["--opfor"], &["--check"], NONE),
    cmd(
        "bf1943-menu-fix",
        &["--opfor"],
        &["--check"],
        Positionals::Any,
    ),
    cmd("bf1943-hud-fix", &["--opfor"], &["--check"], NONE),
    cmd(
        "bf1943-native-menu",
        &["--in", "--out", "--config-from"],
        &[],
        NONE,
    ),
    cmd(
        "bf1943-fonts",
        &[
            "--stock-package",
            "--bf1943-fonts",
            "--bf1943-overlay",
            "--out",
        ],
        &[],
        NONE,
    ),
    cmd(
        "bf1943-loc-merge",
        &["--in", "--overlay", "--movies"],
        &[],
        NONE,
    ),
    cmd(
        "xbm9-convert",
        &["--in", "--out", "--game"],
        &["--drop-bc2-pages"],
        NONE,
    ),
    cmd("xbm5-stage", &["--in", "--opfor", "--out"], &[], NONE),
    cmd(
        "bfbc1-fonts-merge",
        &["--stock", "--bfbc1", "--out"],
        &[],
        NONE,
    ),
    cmd(
        "era-startup-fonts",
        &["--base", "--stock", "--era-fonts", "--descriptors", "--out"],
        &[],
        NONE,
    ),
    cmd("bfbc1-era-ui", &["--opfor"], &["--check"], NONE),
    cmd(
        "era-fix-font-borders",
        &["--fonts-us", "--stock", "--border"],
        &["--strip-us-fonts"],
        NONE,
    ),
    cmd(
        "apply-ai-template",
        &["--bundle", "--opfor"],
        &["--pack-grunt"],
        NONE,
    ),
    cmd(
        "apply-sector-offsets",
        &["--bundle", "--level", "--hpd", "--layer"],
        &[],
        NONE,
    ),
    cmd("bf1943-navmeshes", &["--opfor"], &["--force"], NONE),
    cmd(
        "mp-navmeshes",
        &["--opfor", "--era", "--levels"],
        &["--force"],
        NONE,
    ),
    cmd(
        "mp-bots",
        &["--opfor", "--era", "--bots-per-team"],
        &["--force"],
        NONE,
    ),
    cmd(
        "author-stockmp-ai",
        &["--level", "--opfor", "--bots-per-team"],
        &[],
        NONE,
    ),
    cmd(
        "extract-console-aimer",
        &["--pc", "--xbox", "--out"],
        &[],
        NONE,
    ),
    cmd("ww2-assets", &["--assets", "--out"], &[], NONE),
    cmd(
        "bf1943-recipe",
        &["--install", "--out", "--bfbc2", "--recipes", "--targets"],
        &[],
        Positionals::UpTo(1),
    ),
    cmd(
        "bf1943-assemble",
        &["--opfor", "--bfbc2", "--recipes", "--made", "--targets", "--xenolith", "--xbla-dist"],
        &["--force", "--fill"],
        NONE,
    ),
    cmd(
        "bf1943-weapon-audit",
        &["--source", "--json"],
        &[],
        Positionals::UpTo(1),
    ),
    cmd(
        "verify-module",
        &["--module-dir", "--cache-dir", "--oracles", "--json"],
        &["--detail"],
        Positionals::UpTo(1),
    ),
    cmd(
        "capture-baseline",
        &["--module-dir", "--out"],
        &[],
        Positionals::UpTo(1),
    ),
    cmd(
        "bundle-hashes",
        &["--prefix", "--out"],
        &[],
        Positionals::UpTo(1),
    ),
    cmd(
        "preflight",
        &[
            "--bfbc2",
            "--opfor",
            "--xenolith",
            "--bfbc1-iso",
            "--bf1943-xbla",
            "--min-disk-gb",
        ],
        &["--json"],
        NONE,
    ),
    cmd("bootstrap-cache", &["--opfor"], &["--force"], NONE),
    cmd("write-manifests", &["--opfor", "--era"], &[], NONE),
    cmd(
        "vietnam-toggle",
        &["--opfor"],
        &["--enable", "--disable"],
        NONE,
    ),
    cmd(
        "suite-check",
        &["--opfor", "--suite-cli"],
        &["--json"],
        NONE,
    ),
    cmd(
        "causeway-bake",
        &["--era", "--opfor", "--suite-cli"],
        &[],
        Positionals::UpTo(1),
    ),
    cmd(
        "mapedit-install",
        &[
            "--opfor",
            "--stage",
            "--level",
            "--era",
            "--name",
            "--mode",
            "--max-players",
            "--description",
            "--game-tips",
            "--loading-music",
            "--bots",
        ],
        &["--force"],
        NONE,
    ),
    cmd(
        "mapedit-uninstall",
        &["--opfor", "--level", "--era"],
        &[],
        NONE,
    ),
    cmd("mapedit-list", &["--opfor", "--era"], &[], NONE),
    cmd("input-maps", &["--opfor", "--out"], &[], NONE),
    cmd(
        "install",
        &[
            "--bfbc2",
            "--opfor",
            "--host",
            "--bfbc1-iso",
            "--bf1943-xbla",
            "--onslaught-dir",
            "--bfbc1-mode",
            "--ww2-weapon-shaders",
            "--only",
            "--era",
        ],
        &[
            "--no-vietnam",
            "--no-bfbc1",
            "--no-bf1943",
            "--bf1943plus",
            "--no-bf1943plus",
            "--no-onslaught",
            "--repair",
            "--dry-run",
            "--json",
            "--status",
            "--uninstall",
            "--keep-settings",
            "--verify",
        ],
        NONE,
    ),
    // UNINSTALL-RESTORE: `install --uninstall`'s own name; `--era all` (the default) returns the folder to its state
    // before the install, `--keep-settings` keeps the player's settings and saves
    cmd(
        "uninstall",
        &["--opfor", "--era"],
        &["--keep-settings", "--dry-run"],
        NONE,
    ),
];

/// The accepted options of `command`, or `None` for a command `opfor-cli` does not have.
#[must_use]
pub fn spec(command: &str) -> Option<&'static CommandSpec> {
    COMMANDS.iter().find(|c| c.name == command)
}

fn is_option(arg: &str) -> bool {
    arg.len() > 1 && arg.starts_with('-')
}

/// Checks `args` (the arguments after the command name) against `command`'s accepted options.
///
/// # Errors
/// An unknown command; an option the command does not take; a value-taking option at the end with no value; more
/// positional arguments than the command takes. The message names the command and what it accepts.
pub fn check(command: &str, args: &[String]) -> Result<(), String> {
    let spec = spec(command).ok_or_else(|| format!("unknown command `{command}`"))?;
    let mut positionals = 0usize;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if is_option(a) {
            if spec.values.contains(&a) {
                if i + 1 >= args.len() {
                    return Err(format!("`opfor-cli {command}`: option `{a}` needs a value"));
                }
                i += 2;
                continue;
            }
            if spec.switches.contains(&a) {
                i += 1;
                continue;
            }
            return Err(unknown_option(spec, a));
        }
        positionals += 1;
        if let Positionals::UpTo(n) = spec.positionals
            && positionals > n
        {
            return Err(if n == 0 {
                format!(
                    "`opfor-cli {command}` takes no positional argument, got `{a}` (options: {})",
                    accepted(spec)
                )
            } else {
                format!(
                    "`opfor-cli {command}` takes at most {n} positional argument(s), got `{a}` too"
                )
            });
        }
        i += 1;
    }
    Ok(())
}

fn accepted(spec: &CommandSpec) -> String {
    let mut all: Vec<String> = spec.values.iter().map(|v| format!("{v} <value>")).collect();
    all.extend(spec.switches.iter().map(|s| (*s).to_string()));
    if all.is_empty() {
        "none".to_string()
    } else {
        all.join(", ")
    }
}

fn unknown_option(spec: &CommandSpec, opt: &str) -> String {
    format!(
        "`opfor-cli {}` does not take option `{opt}` (it would be ignored, so nothing runs); accepted: {}",
        spec.name,
        accepted(spec)
    )
}

/// A fingerprint of [`COMMANDS`] and [`REVISION`] (FNV-1a 64, hex): two builds with the same table and revision
/// accept the same arguments. `opfor-cli version` prints it; Setup compares it with its own.
#[must_use]
pub fn fingerprint() -> String {
    let mut text = format!("rev={REVISION}\n");
    for c in COMMANDS {
        let pos = match c.positionals {
            Positionals::UpTo(n) => n.to_string(),
            Positionals::Any => "*".to_string(),
        };
        text.push_str(&format!(
            "{}|{}|{}|{pos}\n",
            c.name,
            c.values.join(","),
            c.switches.join(",")
        ));
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The line `opfor-cli version` prints: `opfor-cli <package version> cli-spec <fingerprint>`.
#[must_use]
pub fn identity_line(package_version: &str) -> String {
    format!("opfor-cli {package_version} cli-spec {}", fingerprint())
}

/// The fingerprint an `opfor-cli version` output names (`cli-spec <fingerprint>`), if any.
#[must_use]
pub fn parse_identity(output: &str) -> Option<&str> {
    output.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        while let Some(w) = words.next() {
            if w == "cli-spec" {
                return words.next();
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn accepts_the_known_options_and_rejects_the_rest() {
        assert!(check("era-tags", &v(&["--era", "bf1943plus"])).is_ok());
        // BF43-ERA-01: there is no kit-set switch any more; each era has its own set
        let err = check("era-tags", &v(&["--kitset", "bf1943-pacific"])).unwrap_err();
        assert!(err.contains("does not take option `--kitset`"), "{err}");
        assert!(check("install", &v(&["--bf1943-kitset", "bf1943-pacific"])).is_err());
        assert!(check("install", &v(&["--bf1943plus", "--repair"])).is_ok());
        assert!(check("era-tags", &v(&["--check"])).is_ok());
        // the BOTSPAWN-LIVE case, on a command that does not take it
        let err = check("install", &v(&["--kitset", "bf1943-pacific"])).unwrap_err();
        assert!(err.contains("`--kitset`"), "{err}");
        // a typo
        let err = check("era-tags", &v(&["--kitsets", "bf1943-pacific"])).unwrap_err();
        assert!(err.contains("does not take option `--kitsets`"), "{err}");
        // a help flag after a command no longer runs the command
        assert!(check("install", &v(&["--help"])).is_err());
        assert!(check("install", &v(&["-h"])).is_err());
    }

    #[test]
    fn values_are_skipped_and_must_be_there() {
        // a value that looks like an option is still the value
        assert!(check("install", &v(&["--opfor", "-weird-dir", "--repair"])).is_ok());
        let err = check("install", &v(&["--repair", "--opfor"])).unwrap_err();
        assert!(err.contains("needs a value"), "{err}");
        // a switch does not take the next argument as its value
        assert!(check("install", &v(&["--repair", "stray"])).is_err());
    }

    #[test]
    fn positionals_are_counted() {
        assert!(check("apt-mouse-fix", &v(&["a.fbrb", "b.fbrb"])).is_ok());
        assert!(check("apt-mouse-fix", &v(&["a", "b", "c"])).is_err());
        assert!(check("stext-check", &v(&["a", "b", "c", "--staging"])).is_ok());
        let err = check("era-tags", &v(&["bf1943"])).unwrap_err();
        assert!(err.contains("takes no positional argument"), "{err}");
        assert!(check("no-such-command", &[]).is_err());
    }

    #[test]
    fn the_table_is_well_formed() {
        for (i, c) in COMMANDS.iter().enumerate() {
            assert!(
                COMMANDS[..i].iter().all(|o| o.name != c.name),
                "{} listed twice",
                c.name
            );
            for o in c.values.iter().chain(c.switches) {
                assert!(o.starts_with("--"), "{}: {o}", c.name);
                assert_eq!(
                    c.values
                        .iter()
                        .chain(c.switches)
                        .filter(|x| *x == o)
                        .count(),
                    1,
                    "{}: {o} listed twice",
                    c.name
                );
            }
        }
    }

    #[test]
    fn the_identity_line_round_trips() {
        let line = identity_line("0.1.0");
        assert_eq!(parse_identity(&line), Some(fingerprint().as_str()));
        assert_eq!(fingerprint().len(), 16);
        assert_eq!(parse_identity("error: unknown command `version`"), None);
    }
}
