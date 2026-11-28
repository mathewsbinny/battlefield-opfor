# Goal: a formal specification of the engine and its data

**Status:** written; checked 2026-11-28 (KB1). On the suite's main (8742ea7): 1,675 rules (1,007 verified, 152
implemented, 435 observed, 81 inferred; counted from `spec/rules/`) across 50 covered systems. Layers 3 (engine
subsystems) and 4 (the suite's transformations) grow with every round; open branches add more (OR13: XCONS-ONS-14 to
17; HK0: the patch-site table, 471 records under the MOD-SITE rules). KB0 counted 595 rules with no test on
2026-11-27 (not recounted).

## What
`<suite>/spec/` describes how BFBC2 ships and loads its data, how the suite reads, writes and transforms it, and
names for each rule the code that implements it and the test that checks it. Unknowns are listed as open questions,
never guessed. It holds no EA data: structure, counts and value ranges only.

- Layers: 1 formats (`spec/formats/`), 2 the data model (`spec/model/`), 3 engine subsystems (`spec/engine/`),
  4 transformations (`spec/transforms/`).
- Rule IDs are `<AREA>-<SECTION>-<n>`, stable: corrected in place or withdrawn, never renumbered.
- Grades: **verified** (a test checks it), **implemented** (code relies on it), **observed** (seen in real files or
  the executable, with counts), **inferred** (reasoned).
- `spec/trace.py` checks the rule index on every CI run; `spec/CENSUS.md` lists everything in DICE's files with the
  rules that cover it (630 of 630 DBX classes, 1,900 of 1,900 typeinfo records).
- The decompiled database (DC0) is private, in `<private>` (moved there in DOC1). Rules cite `[exe: address]`, and
  since DOC1 the private research as `private:` and this knowledge base as `bfo:`; decompiled code
  is never pasted into a committed file.

This knowledge base links the specification and summarises it; it does not copy it. The engine articles in
[../engine/README.md](../engine/README.md) name the chapters and rule families they rest on.

## Sources
- `<suite>/spec/README.md`, `<suite>/spec/COVERAGE.md`, `<suite>/spec/CENSUS.md`, `<suite>/spec/glossary.md`.
- The ruling of 2026-11-19 (process formalisation: one reverse-engineering reference).
