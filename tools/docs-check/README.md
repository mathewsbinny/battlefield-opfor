---
title: docs-check
type: readme
audience: developer
status: current
owner: docs
last-reviewed: 2026-12-11
---
# docs-check

`docs-check` checks a repository's Markdown against the documentation standard: links and anchors, public-text
hygiene, front matter, file names, forbidden folders, control characters and generated-file banners. CI runs it on
every push; run it yourself before you commit a docs change.

## Usage
From the repository root:

```powershell
cargo run --locked -p docs-check -- --hygiene docs README.md CREDITS.md CONTRIBUTING.md CHANGELOG.md assets tools/docs-check
```

```text
docs/dev/how-to/example.md:12: error: broken link `../reference/gone.md`
docs/engine/bots.md:40: warning: broken link `../plans/x.md` (pending DOCS-STD1b)
docs-check: 92 files, 1480 links, 1 errors, 1 warnings
```

| Option | Meaning |
|---|---|
| `--hygiene` | also check public-text hygiene: decompiler auto-names, paths into a user profile, e-mail addresses |
| `--deny-warnings` | exit 1 on warnings too |
| `--quiet` | no count line on stderr |
| `--root <dir>` | the repository root the rules see paths from (default: the current folder) |
| `--config <file>` | the configuration (default: `<root>/.docs-check.toml`; without one, the standard's layout) |

Exit codes: 0 no errors, 1 errors, 2 a usage or configuration problem.

Another repository's CI can install it without the bfo workspace's other crates; it has no dependencies:

```powershell
cargo install --locked --git https://github.com/<owner>/battlefield-opfor docs-check
docs-check --hygiene docs README.md CONTRIBUTING.md
```

## What it checks
| Rule | Applies to |
|---|---|
| relative links name an existing file or folder; `#anchors` name a heading (GitHub's slug) or an `<a id>` | every file given |
| no absolute links | every file given |
| player pages (`player` in the config) link only to other player pages | player pages |
| no form feed or other control character; no tab outside a fenced `makefile` / `tsv` block | every file given |
| no `FUN_` / `DAT_` / `LAB_` / `PTR_` / `SUB_` names, `param_N`, `undefinedN`, profile paths or e-mail addresses | with `--hygiene` |
| front matter with `title`, `type`, `audience`, `status`, `owner`, `last-reviewed` and valid values | pages under `standard` |
| one H1, equal to `title`, first in the body | pages under `standard` |
| the type matches its folder (`how-to/` holds how-tos; `decisions/` holds decision records) | pages under `standard` |
| lower-case kebab-case file and folder names, no dates; decision records `NNNN-title.md` | pages under `standard` |
| no `forbidden-dirs` folder | pages under `standard` |
| `status: current` reviewed more than `review-days` (180) ago: a warning | pages under `standard` |
| the generator's banner stays in the first five lines | `[generated]` files |
| link problems are warnings; the standard's rules are skipped | `[pending]` files and folders |
| every `[pending]` and `[generated]` entry names an existing file | the config |

## Configuration
`.docs-check.toml` in the repository root, a small subset of TOML:

```toml
standard = ["docs"]                       # pages that follow the standard
player = ["docs/user"]                    # player pages
forbidden-dirs = ["research", "plans"]    # folders never allowed under docs/
exempt = ["docs/some-record.md"]          # skip the standard's rules (records)
review-days = 180

[generated]
"docs/tasks/TASKS.md" = "**Generated** by the suite's `bc2tools tasks`"

[pending]
"docs/engine/" = "DOCS-STD1b"             # a folder: every page under it
```

## Layout
| Path | What |
|---|---|
| `src/main.rs` | the command line |
| `src/lib.rs` | file collection, the link checks, the per-file rule selection |
| `src/markdown.rs` | fences, code spans, link targets, headings and GitHub slugs |
| `src/rules.rs` | front matter, names, control characters, hygiene |
| `src/config.rs` | `.docs-check.toml` |
| `tests/tree.rs` | the rules over a small repository tree in a temporary folder |

## Tests
```powershell
cargo test -p docs-check
```

## See also
- [Write docs](../../docs/dev/how-to/write-docs.md): the standard the rules come from.
