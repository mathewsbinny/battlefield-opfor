//! The checker over a small repository tree written to a temporary folder: every rule fires where it should and
//! nowhere else.

use std::fs;
use std::path::{Path, PathBuf};

use docs_check::{Config, Options, rules::parse_date, run};

const FRONT: &str = "---\ntitle: {T}\ntype: {Y}\naudience: {A}\nstatus: current\nowner: docs\nlast-reviewed: 2026-12-11\n---\n# {T}\n\n";

fn page(title: &str, ty: &str, audience: &str, body: &str) -> String {
    FRONT.replace("{T}", title).replace("{Y}", ty).replace("{A}", audience) + body
}

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("docs-check-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Tree(dir)
    }
    fn write(&self, rel: &str, text: &str) {
        let p = self.0.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    fn check(&self, config: &str, paths: &[&str]) -> Vec<String> {
        let opts = Options {
            root: self.0.clone(),
            paths: paths.iter().map(|p| Path::new(p).to_path_buf()).collect(),
            hygiene: true,
            config: Config::parse(config).unwrap(),
            today: parse_date("2026-12-11").unwrap(),
        };
        let r = run(&opts).unwrap();
        r.findings
            .iter()
            .map(|(rel, f)| {
                format!(
                    "{rel}:{}: {}: {}",
                    f.line,
                    if f.warning { "warning" } else { "error" },
                    f.message
                )
            })
            .collect()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_clean_tree_passes() {
    let t = Tree::new("clean");
    t.write("README.md", "# Project\n\nSee the [docs](docs/README.md).\n");
    t.write(
        "docs/README.md",
        &page(
            "Docs",
            "readme",
            "player, developer",
            "- [Start](user/tutorials/getting-started.md#what-you-need)\n",
        ),
    );
    t.write(
        "docs/user/tutorials/getting-started.md",
        &page(
            "Get started",
            "tutorial",
            "player",
            "## What you need\n\nA PC. Next: [add a game](../how-to/add-a-game.md).\n",
        ),
    );
    t.write(
        "docs/user/how-to/add-a-game.md",
        &page(
            "Add a game",
            "how-to",
            "player",
            "Run `<install>\\utility\\opfor-cli.exe`.\n",
        ),
    );
    t.write(
        "docs/decisions/0001-ship-it.md",
        &page("0001. Ship it", "decision", "developer", "## Context\n").replace("status: current", "status: accepted"),
    );
    t.write("docs/tasks/TASKS.md", "# Tasks\n\n**Generated** by a tool.\n");
    let f = t.check(
        "[generated]\n\"docs/tasks/TASKS.md\" = \"**Generated**\"\n",
        &["docs", "README.md"],
    );
    assert!(f.is_empty(), "{f:#?}");
}

#[test]
fn each_rule_fires() {
    let t = Tree::new("rules");
    t.write(
        "docs/README.md",
        &page(
            "Docs",
            "readme",
            "developer",
            "[gone](dev/gone.md) [anchor](dev/a-page.md#nope) [abs](/etc/x)\n",
        ),
    );
    t.write(
        "docs/dev/a-page.md",
        &page("A page", "explanation", "developer", "## Real\n"),
    );
    t.write("docs/dev/BAD_NAME.md", &page("Bad", "reference", "developer", ""));
    t.write("docs/research/notes.md", &page("Notes", "reference", "developer", ""));
    t.write("docs/dev/no-front.md", "# No front\n");
    t.write(
        "docs/user/how-to/leaky.md",
        &page("Leaky", "how-to", "player", "See [dev](../../dev/a-page.md).\n"),
    );
    t.write(
        "docs/dev/hygiene.md",
        &page(
            "Hygiene",
            "explanation",
            "developer",
            // split, so the source itself holds no auto-name
            concat!(
                "FU",
                "N_00401000 at C:\\Users\\someone\\x, mail a@example.com\npath\tmangled\n"
            ),
        ),
    );
    t.write("docs/tasks/TASKS.md", "# Tasks\n\nedited by hand\n");
    let f = t.check("[generated]\n\"docs/tasks/TASKS.md\" = \"**Generated**\"\n", &["docs"]);
    let want = [
        "docs/README.md:11: error: absolute link `/etc/x`",
        "docs/README.md:11: error: broken link `dev/gone.md`",
        "docs/README.md:11: error: missing anchor `#nope` in `dev/a-page.md`",
        "docs/dev/BAD_NAME.md:0: error: file name `BAD_NAME.md` is not lower-case kebab case",
        "docs/dev/hygiene.md:11: error: decompiler auto-name",
        "docs/dev/hygiene.md:11: error: absolute path into a user profile",
        "docs/dev/hygiene.md:11: error: e-mail address (`...@example.com`)",
        "docs/dev/hygiene.md:12: error: tab character",
        "docs/dev/no-front.md:1: error: no front matter",
        "docs/research/notes.md:0: error: `research/` is not allowed under docs",
        "docs/tasks/TASKS.md:1: error: generated file without its banner",
        "docs/user/how-to/leaky.md:11: error: a player page links only to player pages",
    ];
    for w in want {
        assert!(f.iter().any(|x| x.starts_with(w)), "missing {w} in {f:#?}");
    }
    assert_eq!(f.len(), want.len(), "{f:#?}");
}

#[test]
fn pending_files_warn_and_stale_entries_fail() {
    let t = Tree::new("pending");
    t.write(
        "docs/engine/bots.md",
        "# Bots (old style, no front matter)\n\n[gone](../plans/x.md)\n",
    );
    let f = t.check(
        "[pending]\n\"docs/engine/\" = \"DOCS-STD1b\"\n\"docs/old.md\" = \"DOCS-STD1b\"\n",
        &["docs"],
    );
    assert_eq!(
        f,
        [
            ".docs-check.toml:0: error: pending entry `docs/old.md` (DOCS-STD1b) names no file: remove it",
            "docs/engine/bots.md:3: warning: broken link `../plans/x.md` (pending DOCS-STD1b)",
        ]
    );
}

#[test]
fn files_outside_the_standard_get_links_and_hygiene_only() {
    let t = Tree::new("outside");
    t.write(
        "CONTRIBUTING.md",
        "# Contributing\n\nNo front matter needed. [x](missing.md)\n",
    );
    t.write("assets/ww2/README.md", "# Assets\n");
    let f = t.check("", &["CONTRIBUTING.md", "assets"]);
    assert_eq!(f, ["CONTRIBUTING.md:3: error: broken link `missing.md`"]);
}

#[test]
fn a_link_must_match_the_case_on_disk() {
    let t = Tree::new("case");
    t.write("Notes/Page.md", "# Page\n");
    t.write("CONTRIBUTING.md", "[ok](Notes/Page.md) [bad](notes/page.md)\n");
    let f = t.check("", &["CONTRIBUTING.md"]);
    if Path::new(&t.0.join("notes/page.md")).exists() {
        // a case-insensitive file system: the mismatch is reported
        assert_eq!(f.len(), 1, "{f:#?}");
        assert!(f[0].contains("differs in case"), "{f:#?}");
    } else {
        assert_eq!(f, ["CONTRIBUTING.md:1: error: broken link `notes/page.md`"]);
    }
}
