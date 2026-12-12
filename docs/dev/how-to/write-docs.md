---
title: Write docs
type: how-to
audience: developer
status: current
owner: docs
last-reviewed: 2026-12-11
---
# Write docs

Use this before you add, move or change a page under `docs/`. It is this repository's copy of the documentation
standard: where a page goes, its front matter, its name, its shape and its style, and how to check it.

## Before you start

- A working build ([build and test](../tutorials/build-and-test.md)), so you can run the docs checker.
- Decide who reads the page: a **player** (someone who installs and plays) or a **developer** (someone who changes this
  repository). A page has one audience.

## Steps

1. **Pick the type.** Every page answers one reader's need:

   | Type | The reader wants to | Shape |
   |---|---|---|
   | tutorial | learn by doing, from nothing to a working result | one path, numbered steps, a known end state |
   | how-to | get one job done, and already knows the basics | a goal, prerequisites, numbered steps, a check |
   | reference | look up a fact | tables and lists, complete, no narrative |
   | explanation | understand why and how something works | prose and diagrams, no steps |
   | decision | know what was ruled and why | Context, Decision, Consequences |

   If a page needs two types, write two pages and link them.

2. **Pick the folder:**

   ```text
   docs/
     README.md                 the docs home: every page, one line each
     user/                     players only
       tutorials/ how-to/ reference/ explanation/
     dev/                      developers
       tutorials/ how-to/ reference/ explanation/
     decisions/                decision records: NNNN-short-title.md, numbered from 0001, never renumbered
     tasks/TASKS.md            generated; never edit
   ```

   - A type folder exists only when it holds a page. Never add an empty or placeholder folder.
   - These folders are not allowed under `docs/`: `research/`, `plans/`, `goals/`, `issues/`, `archive/`, `rounds/`,
     `procedures/`, `deliverables/`. Plans and defects are tasks in the tool suite's task registry. Research either
     becomes reference or explanation, or it stays out of the repository.

3. **Name the file.** Lower case, words joined by hyphens, `.md`:
   - how-to: starts with a verb (`register-a-new-level.md`);
   - tutorial: `getting-started.md`, or a verb phrase for the result (`build-and-test.md`);
   - reference: a noun (`config-files.md`);
   - explanation: a noun or "how-x-works" (`architecture.md`, `how-bfo-works.md`);
   - decision: `NNNN-short-title.md` (`0003-bf1943-vanilla-in-v1.md`).

   Never put a date, a round or task code, a number prefix (except decisions) or a person's name in a file name.
   Upper-case names are allowed only where convention puts them: `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md`,
   `CREDITS.md`, `LICENSE`.

4. **Start with the front matter,** then one H1 that is identical to `title`, then a lead of one or two sentences that
   says what the page is for and who should read it:

   ```markdown
   ---
   title: Add a game to your install
   type: how-to                 # tutorial | how-to | reference | explanation | decision | readme | record | generated
   audience: player             # player | modder | developer (one or two, comma-separated)
   status: current              # draft | current | deprecated; decisions: proposed | accepted | superseded
   owner: setup                 # a code area or lane (setup, host, bots, nav, docs, ...), never a person
   last-reviewed: 2026-12-11    # the date someone last confirmed the page is true
   ---
   # Add a game to your install
   ```

   Optional keys: `applies-to` (a version or build, for example `BFBC2Game.exe 795745`), `tasks` (task codes the page
   tracks, for example `[HOST-07]`), and for decisions `decided` and `superseded-by`. The root files (`README.md`,
   `CHANGELOG.md`, `CONTRIBUTING.md`, `CREDITS.md`) and generated files carry no front matter.

5. **Follow the shape of the type:**
   - tutorial and how-to: Goal (the lead), Before you start, numbered steps with one action each and the expected
     result after each step that changes something, Check that it worked, If something goes wrong (a symptom / cause /
     fix table), Next steps or See also;
   - reference: tables first, then entries in the same shape, sorted; no steps and no opinions;
   - explanation: The problem, How it works (with a `text` diagram for any flow of more than three steps), Design
     choices (link the decision record), Limits, See also;
   - decision: Context, Decision, Consequences, Alternatives considered. History is allowed in Context and nowhere else
     in the docs. When a decision is overturned, set `status: superseded` and `superseded-by`, keep the file, and write
     a new record.

   Split a page past about 400 lines or 40 KB, unless it is a reference table.

6. **Write it in this style:**
   - Write like an engineer briefing a new colleague: exact, plain, enough detail that a junior developer can follow
     each step without asking.
   - Active voice, present tense, short sentences (one idea, about 25 words or fewer). A list goes in a list.
   - Second person ("Run ...") in tutorials and how-tos; third person in reference and explanation.
   - State what is true now. No "what changed on" sections, no dated status paragraphs, no "who found it in which
     round". `git log -p <file>` holds the history.
   - No marketing words. Bold only for a term on first use and for warnings.
   - Spell out each abbreviation once per page: "voice-over (VO)". Keep British spelling ("behaviour", "colour").
   - Player pages never mention round codes, internal repositories, retired tools or how the project got here. They
     say "game", not "era".
   - Task codes go in backticks (`HOST-07`), in developer pages only, and only to say where open work is tracked. A
     page never states a task's status; the registry does.
   - Spec rules are cited by id plus chapter: `ERA-NAT-3` (`<suite>/spec/engine/eras.md`). The rule is the source of
     truth; the page summarises it.
   - Evidence labels for engine facts, in bold, at most once per claim: **verified live**, **verified offline**,
     **static only**.
   - Mark planned behaviour as planned in the heading or first sentence ("Planned: ..."). Never mix it into a
     description of what exists.

7. **Write paths and commands safely:**
   - Fence every code block with a language tag: `powershell`, `text`, `toml`, `ini`, `rust`, `json`. One command per
     line, runnable as written from the folder the step names.
   - Placeholders look like `<install>`, `<bfbc2>`, `<repo>`, `<suite>`; define each on first use. Never write an
     absolute path or a real user folder.
   - Developer pages use forward slashes for repository paths (`crates/opfor-host/src/levelfix/vo.rs`). Player pages use
     Windows backslashes, because that is what players see (`<install>\config\opfor.ini`).
   - Put every path in a code span or code block, never in bare prose: in a code span a backslash is literal.
   - Write pages with an editor, never with shell heredocs, `echo`, `printf`, `sed` replacements or `python -c`
     strings. A shell can turn `\t` into a tab and `\f` into a form feed, and paths like `config\fonts` silently lose
     characters.
   - Before you commit, scan the staged diff for tabs and form feeds:

     ```powershell
     git diff --cached | Select-String -Pattern "[\x09\x0C]"
     ```

     It must print nothing (tabs are allowed only inside a fenced Makefile or TSV block).

8. **Link correctly:**
   - Use relative Markdown links inside this repository, with GitHub's heading anchors:
     `[config files](../reference/config-files.md#paths)`.
   - Link the other public repositories by their full GitHub URL on `main`, with `<owner>` for the account name. Write
     private or local-only places as code spans, never as links.
   - Player pages never link to developer pages or to other repositories, except the release download page and the
     issue tracker.
   - Name the target in the link text, never "click here".
   - When you move a page, leave no stub: repoint every inbound link in the same commit. Make the move itself a commit
     with no content change, so open branches merge through git's rename detection.

9. **Add the page to [the docs home](../../README.md),** in the right section, with one line saying what it is for.

10. **Run the checker** from the repository root:

    ```powershell
    cargo run --locked -p docs-check -- --hygiene docs README.md CREDITS.md CONTRIBUTING.md CHANGELOG.md assets tools/docs-check
    ```

## Check that it worked

The checker reports 0 errors. It checks:
- relative links and heading anchors, with the file name's exact case (GitHub is case-sensitive);
- that player pages link only to other player pages;
- hygiene: no decompiler auto-names, profile paths or e-mail addresses
  ([what never goes in the docs](../../../CONTRIBUTING.md#what-never-goes-in-the-docs));
- front matter: present, with valid values, and an H1 equal to the title;
- file names and forbidden folders;
- control characters outside fenced code blocks;
- that generated files keep their banner.

It warns, without failing, when a `current` page was last reviewed more than 180 days ago. Its configuration is
`.docs-check.toml` at the repository root: the exempt files, the generated files with their banners, and pages that a
later change still has to bring under the standard.

## Generated files

`docs/tasks/TASKS.md` is written by the tool suite's `bc2tools tasks` from the task registry
(`<suite>/tasks/registry/<lane>.toml`). Never edit it by hand: change the registry in a suite branch and run
`bc2tools tasks`, which regenerates the page here. On a merge conflict in it, take `main`'s side and regenerate.

## If something goes wrong

| Symptom | Cause | Fix |
|---|---|---|
| `broken link` | the target moved or was deleted | repoint the link; if the target was deleted, link its replacement or drop the link |
| `missing anchor` | the heading was renamed | link the new heading's anchor (lower case, punctuation dropped, spaces to hyphens) |
| `front matter` errors | a key is missing, misspelt or has a value outside its list | compare with the block in step 4 |
| `control character` | a tab or form feed outside a code block, often from a shell-written path | retype the line in an editor |
| `decompiler auto-name` | a `FUN_` / `DAT_` style name in the text | write the address and a plain description instead |

## See also

- [Contributing](../../../CONTRIBUTING.md): the other checks a change must pass.
