# Battlefield OPFOR knowledge base

This folder is the project's engineering knowledge base. It holds the goals, rulings, architecture, engine
knowledge, era status, research summaries, plans, tasks, deliverables and known issues for battlefield-opfor and
the repositories it is built from. Started in round KB0, 2026-11-27; every document audited and the structure revised in round KB1, 2026-11-28.

It is a map, not a copy. The proofs stay where they were made: the suite's specification and benchmark records,
the round reports, and the commits. Each article says what is true now and then lists those sources.

## Index

| Folder | What it holds | Start here |
|---|---|---|
| [goals/](goals/README.md) | the project's goals and scope, one article per goal | [goals/README.md](goals/README.md) |
| [decisions/](decisions/README.md) | the rulings and decisions log, newest first | [decisions/README.md](decisions/README.md) |
| [architecture/](dev/explanation/repositories.md) | the repositories, their remotes, processes and how they relate (the three-repo plan) | [architecture/README.md](dev/explanation/repositories.md) |
| [engine/](dev/explanation/engine/README.md) | topic articles on the BFBC2 PC engine (build 795745), grouped by theme, each linked to the spec's rules; the host's patch trail in [engine/host-patching/](engine/host-patching/README.md) | [engine/README.md](dev/explanation/engine/README.md) |
| [eras/](eras/README.md) | BFBC2, Vietnam, BF1943 (Pacific War), BFBC1, Onslaught: content, status, gaps | [eras/README.md](eras/README.md) |
| [plans/](plans/README.md) | round plans by family, with sizes, order and state; project-opfor-bfbc2's plans in [plans/opfor/](plans/README.md) | [plans/README.md](plans/README.md) |
| [tasks/](tasks/TASKS.md) | every task of every repository by lane, **generated** from the suite's task registry (`<suite>/tasks/registry/`, one file per lane; round TK0); the spec chapters' playtests and reverse engineering behind some of its tasks in [tasks/spec-task-notes.md](tasks/spec-task-notes.md) (KB2) | [tasks/TASKS.md](tasks/TASKS.md) |
| [deliverables/](deliverables/README.md) | what exists and works today, and how it is proven | [deliverables/README.md](deliverables/README.md) |
| [procedures/](procedures/README.md) | step-by-step procedures (installs, imports, ports, the dev start trigger) | [procedures/README.md](procedures/README.md) |
| [issues/](issues/README.md) | known defects, open questions and [contradictions between sources](issues/contradictions.md) | [issues/README.md](issues/README.md) |
| [research/](research/README.md) | the dated sources: [round reports](research/rounds/README.md), [project-opfor-bfbc2's research](research/opfor/README.md), [the BFBC1 and unified specs](research/README.md#other-document-sets) | [research/README.md](research/README.md) |

Reading order for a newcomer: [goals](goals/README.md), [architecture](dev/explanation/repositories.md),
[eras](eras/README.md), then the [engine](dev/explanation/engine/README.md) article for the topic at hand.

## Conventions

### Status tags
Articles, tasks and issues use these tags in bold:

| Tag | Meaning |
|---|---|
| **issued** | a round is working on it now (its branch exists) |
| **queued** | on the queue, not started |
| **completed** | merged, with a proof (its round's record says which) |
| **on hold** | stopped until the user picks it up |
| **written** | a KB article with its content in place |
| **stub** | a KB article with only its scope and its sources; to be written by a later KB round |
| **to confirm** | the sources disagree or are silent; check before relying on it |
| **static only** | read from the executable or the data, never run in game |

In-game tests have been paused since 2026-11-20, apart from verification runs the user approves. So most engine
findings are **static only**, and the articles say so.

### Dates
Dates are ISO (`2026-11-27`). A fact carries the date of its source. When two sources disagree, the newer one wins
unless an article says otherwise, and the disagreement is listed in
[issues/contradictions.md](issues/contradictions.md).

### Sources and paths
Every article ends with a **Sources** section. The repositories sit side by side, so paths outside this repository
are written with a placeholder for the repository root:

| Placeholder | Repository or folder |
|---|---|
| (none) | battlefield-opfor, this repository: paths are relative to its root |
| `<suite>` | bfbc2-tool-suite: the authoring tools, the specification, the proof harness |
| `<opfor>` | project-opfor-bfbc2: the original BFBC2 mod (C++ `dinput8.dll` module and Python pipelines) |
| `<xenolith>` | xenolith: the Xbox 360 to PC porting toolkit |
| `<private>` | the private decompilation repository (`battlefield-decomp-work/bfbc2-decomp`; no remote, ever): the decompiled database and, under `opfor-research/`, project-opfor-bfbc2's decompiler-derived research (moved there in round DOC1). Named here, never quoted |
| `<bfbc>` | project-opfor-bfbc: the BFBC1 specifications (not a git repository; its five specs are copied into [research/bfbc/](research/README.md#other-document-sets)) |
| `<rounds>` | the round worktrees and reports, kept outside every repository (the round reports are copied into [research/rounds/](research/README.md#round-reports-2026-11-27-static-research-for-battlefield-opfor)) |
| `<archive>` | the retired BF1943 repositories' documents (`_archive/bf1943-legacy` beside the repositories), kept outside every repository; its private part moved to `battlefield-decomp-work/bf1943-decomp` (2026-11-27) |
| `<bf1943-suite>` | bf1943-tool-suite, the BF1943 tools (retired 2026-12-10; GitHub repository archived, bundle in `<data>/archive`) |
| `<projects>` | the folder that holds these repositories side by side |
| `<data>` | the suite's data root (round DA0): `BFBC2_DATA`, else `<projects>/_data` |
| `<bfbc2-install>`, `<bf1943-install>`, `<napisal-install>`, `<games>` | the user's game installs (the base BFBC2 install, the BF1943 copy, the community mod's install, their parent folder) |
| `<Documents>`, `<user-profile>` | the user's Documents folder and profile folder |
| `<scratch>`, `<temp>`, `<tools>` | a session's scratch folder (not kept), the temporary folder, the folder of third-party tools |

The documents moved from project-opfor-bfbc2 in KB0 had their absolute paths rewritten to these placeholders; each
carries an origin line with its original path and commit. The table of what went where:
[research/opfor/MIGRATION.md](research/opfor/MIGRATION.md).

Links inside this knowledge base are relative Markdown links. Paths into other repositories are code spans, not
links, because a worktree does not have the sibling layout.

Spec rules are cited by ID (for example `ERA-NAT-3`) together with their chapter
(`<suite>/spec/engine/eras.md`). The rule is the source of truth; the article only summarises it.

### Kinds of document, and their names
| Kind | Where | Name | Edited? |
|---|---|---|---|
| **section index** | every folder's `README.md` | `README.md` | yes: one row per document in the folder, with its status or verdict |
| **topic article** (current truth) | goals/, architecture/, engine/, eras/, procedures/, deliverables/, issues/, plans/ (the KB's own plans) | lower-case words joined by hyphens (`ai-navkit.md`) | yes: the body is kept true; facts carry dates |
| **log** | decisions/README.md, issues/contradictions.md | as is | rows are added and moved |
| **generated** | tasks/TASKS.md | as is | never edited: written by `<suite>/tasks/build.py` from the task registry |
| **dated source** | research/ (rounds/, opfor/, bfbc/) and plans/opfor/ | the original name (`CA0_REPORT_2026-11-27.md`, `WW2_MENU.md`); a round summary is `<round>-summary.md` beside its report | the body is frozen; only a dated note under the title, and mechanical fixes (links, paths, lost characters) |

A topic article starts with a status line, then the current truth, then `## Sources` (newest first where it
matters):

```
**Status:** written; checked 2026-11-28 (KB1).
```

A dated source carries, right under its title and above KB0's origin line, one note per audit:

```
> **KB1 (2026-11-28):** partly stale. <what is no longer true, with the evidence>. Current truth: [article](...).
```

The verdicts an audit gives are **current** (true as written, or true as a record of its date), **partly stale**
(some statements overtaken; the note lists them), **superseded** (overtaken; kept as a source), **duplicate** (merged
into another document and deleted) and **misplaced** (moved). A duplicate or wholly folded document is deleted only
after its unique content is in the canonical article, and the deletion is recorded in
[research/opfor/MIGRATION.md](research/opfor/MIGRATION.md#kb1-2026-11-28-moves-and-deletions-inside-the-knowledge-base)
with where the content went. Round reports are never deleted unless one is an exact copy of another.

Addresses cited in articles are checked against DC0's database (`bc2tools exedb --info <address>`) and, for patch sites,
the suite's patch-site table (`<suite>/spec/engine/patch_sites/*.toml`, on the suite's `hk0` branch until it merges).
An address that is not a function start says so (a fault site, a data address, an instruction inside a function).

### Checking
```
python tools/docs_check.py --hygiene docs README.md CREDITS.md
```
It checks every relative link and heading anchor (GitHub's slugs) and the hygiene rules below, and must report
0 problems before a KB change merges. `python tools/docs_check.py --self-test` tests the checker itself.

### What never goes in here
This repository has a public remote and may be published.
- No EA content: no game files, no extracted strings or bytecode dumps, no decompiled code or pseudo-C. Engine
  facts as addresses and plain-language descriptions are fine; the suite's specification publishes the same.
- Nothing from `<private>/opfor-research/research/notes` (decompiler output), the private decompiled databases
  (`battlefield-decomp-work/bfbc2-decomp`, `bf1943-decomp`), or the archive's former private folder. DC0's lookup tool
  (`bc2tools exedb`) may be used to check an address; its output is never pasted here.
- No personal details: no user names, e-mail addresses, real names or absolute paths into a user profile. The
  user is "the user" (they / them).
- No generated binaries. Plain Markdown only (the checker lives outside `docs/`, in `tools/`).

### What changed on 2026-12-04 (the render audits)
- **Render audit of BFBC1 and BF1943:** [eras/render-audit-2026-12-04.md](eras/render-audit-2026-12-04.md): the
  per-API numbers of rounds AUD-BC1 and AUD-BF43, their clusters with the new task codes (`RX-BC1-*`, `RX-BF43-*`,
  `RX-TOOLS-*`, `RX-LIVE-1`, `RX-XENIA-1`), the user's rulings of 2026-12-04, what is verified offline and what only
  in game, the Xenia shot list, and the tracker corrections (SCR4b, SCR9-DONORS, SC1b-1, SCR7a, SCR7b reopened).
  Linked from [eras/bfbc1.md](eras/bfbc1.md) and [eras/bf1943-pacific-war.md](eras/bf1943-pacific-war.md); the
  rulings are in [decisions/README.md](decisions/README.md).

### What changed on 2026-12-03 (the audit)
- **The decompiled-database tool is renamed `exedb`:** `bc2tools exedb` (the suite's `tools/exedb/`), formerly
  `bfbc2 decomp` / `decomp.py`; `bc2tools decomp` still forwards for one release. The private database itself
  (`battlefield-decomp-work`, `BFBC2_DECOMP_DB`) keeps its name.
- **Round reports:** the round folders under `<rounds>` that this KB cites by round name (results / trace / audit JSON,
  REPORT copies) were deleted in the 2026-12-01 / 02 clean-up and not archived. Citations by round name stay as the
  record of where a fact came from; the files themselves are no longer available (`<rounds>\xbm1` and
  `<rounds>\xbm34-0` remain).
- **Decompiler names:** the last decompiler auto-names in public text (code comments and this KB) were replaced by
  plain addresses, per the public-text rule.
- **BFBC1 status** brought up to date: [eras/bfbc1.md](eras/bfbc1.md) "Status 2026-12-03" (FIX7b's live results; the
  2026-12-01 / 02 converter and guard work; what the next live block must confirm).
- **The suite's retired tools:** `tasks/build.py`, `spec/trace.py` and `run_tests.py` were deleted in PX2-PX7 with no
  Rust replacement yet (suite task TOOLS-RS1); [tasks/TASKS.md](tasks/TASKS.md) is kept in step by hand until then.

### What changed on 2026-11-28 (round DOC2)
Brought up to date from the day's rounds, cited by round name: [eras/](eras/README.md) (VR3's first live run: BFBC2
campaign and multiplayer and Vietnam pass; BFBC1, BF1943 and Onslaught diagnosed, FIX7b's fixes pending live proof;
the conversion audit and the BC1-DICE finding), [issues/](issues/README.md) (rows B44-B52, C11-C12, Q4 answered; B13,
B26, B28, B37 updated), [engine/menus-apt.md](dev/explanation/engine/menus-and-apt.md) (XBM34-0, XBM6-0), [engine/input.md](engine/input.md)
(CUI0 and the controller-look rulings), [engine/ai-navkit.md](dev/explanation/engine/dice-ai.md) and
[plans/navkit-gaps.md](plans/navkit-gaps.md) (WW2-BOT0, BOTM-AIR0, NAP-AI0, NAV-GAPS0),
[goals/map-editor.md](goals/map-editor.md) (Asset Viewer, level inspector, the Sandtable rename),
[decisions/](decisions/README.md) (five new rows). Task status stays in [tasks/TASKS.md](tasks/TASKS.md).

### Keeping it current
- A round that changes a fact updates the article that states it and adds its report or record to the article's
  sources. Old reports are not edited; they are dated sources, and a later audit adds a dated note.
- A new document gets a row in its folder's `README.md`; a moved or deleted one gets a row in MIGRATION.md and every
  link to it is repointed (the checker finds the ones missed).
- A round that starts, finishes or stops changes its task's lane in the suite's task registry
  (`<suite>/tasks/registry/<lane>.toml`; `<suite>/tasks/README.md`) and runs the suite's `bc2tools tasks`, which
  writes [tasks/TASKS.md](tasks/TASKS.md) here. Nothing in this repository keeps a status of its own: other pages
  cite a task by its code.
- A new ruling gets a row in [decisions/README.md](decisions/README.md) and, if it changes a goal, an edit to the
  goal's article.
- A **stub** lists the sources a writer needs. Writing one is a small KB round of its own.
- The suite's `ROADMAP.md` and [tasks/TASKS.md](tasks/TASKS.md) are two views of the same registry: the ROADMAP
  shows the suite's and xenolith's tasks, TASKS.md every repository's.
