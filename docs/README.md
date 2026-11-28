# Battlefield OPFOR knowledge base

This folder is the project's engineering knowledge base. It holds the goals, rulings, architecture, engine
knowledge, era status, research summaries, plans, tasks, deliverables and known issues for battlefield-opfor and
the repositories it is built from. Started in round KB0, 2026-11-27.

It is a map, not a copy. The proofs stay where they were made: the suite's specification and benchmark records,
the round reports, and the commits. Each article says what is true now and then lists those sources.

## Index

| Folder | What it holds | Start here |
|---|---|---|
| [goals/](goals/README.md) | the project's goals and scope, one article per goal | [goals/README.md](goals/README.md) |
| [architecture/](architecture/README.md) | the repositories, their processes and how they relate (the three-repo plan) | [architecture/README.md](architecture/README.md) |
| [engine/](engine/README.md) | topic articles on the BFBC2 PC engine (build 795745), each linked to the spec's rules | [engine/README.md](engine/README.md) |
| [eras/](eras/README.md) | BFBC2, Vietnam, BF1943 (Pacific War), BFBC1, Onslaught: content, status, gaps | [eras/README.md](eras/README.md) |
| [research/](research/README.md) | dated research reports, summarised, with where the full report lives | [research/README.md](research/README.md) |
| [decisions/](decisions/README.md) | the rulings and decisions log | [decisions/README.md](decisions/README.md) |
| [plans/](plans/README.md) | round plans by family, with sizes and order | [plans/README.md](plans/README.md) |
| [tasks/](tasks/TASKS.md) | every task, by status: issued, queued, completed, on hold | [tasks/TASKS.md](tasks/TASKS.md) |
| [deliverables/](deliverables/README.md) | what exists and works today, and how it is proven | [deliverables/README.md](deliverables/README.md) |
| [procedures/](procedures/README.md) | step-by-step procedures (installs, imports, ports) | [procedures/README.md](procedures/README.md) |
| [issues/](issues/README.md) | known defects, open questions and contradictions between sources | [issues/README.md](issues/README.md) |

Feature references kept from before KB0:
- [CONTROLLER_AIM_ASSIST.md](CONTROLLER_AIM_ASSIST.md): controllers, the three kinds of button prompt, the console aimer.
- [PROMO_UNLOCKS.md](PROMO_UNLOCKS.md): the five public promotional unlock codes.
- [STOCK_MP_AI.md](STOCK_MP_AI.md): the stock-MP bot layer and Onslaught AI.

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
| `<archive>` | the retired BF1943 repositories' documents, kept outside every repository |
| `<bf1943-suite>` | bf1943-tool-suite, the BF1943 tools (public, still alive) |
| `<projects>` | the folder that holds these repositories side by side |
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

### What never goes in here
This repository has a public remote and may be published.
- No EA content: no game files, no extracted strings or bytecode dumps, no decompiled code or pseudo-C. Engine
  facts as addresses and plain-language descriptions are fine; the suite's specification publishes the same.
- Nothing from `<private>/opfor-research/research/notes` (decompiler output), the private decompiled database, or the archive's
  private folder.
- No personal details: no user names, e-mail addresses, real names or absolute paths into a user profile. The
  user is "the user" (they / them).
- No generated binaries. Plain Markdown only.

### Keeping it current
- A round that changes a fact updates the article that states it and adds its report or record to the article's
  sources. Old reports are not edited; they are dated sources.
- A round that starts, finishes or stops moves its row in [tasks/TASKS.md](tasks/TASKS.md).
- A new ruling gets a row in [decisions/README.md](decisions/README.md) and, if it changes a goal, an edit to the
  goal's article.
- A **stub** lists the sources a writer needs. Writing one is a small KB round of its own.
- The suite's `ROADMAP.md` stays the master queue for suite rounds. [tasks/TASKS.md](tasks/TASKS.md) mirrors it and
  adds the battlefield-opfor, research and KB rounds that the roadmap does not carry.
