# Goal: the tools in Rust, faithful to DICE

**Status:** written; checked 2026-11-28 (KB1). The suite is mostly Rust: every `bfbc2.exe` command parses its
arguments in Rust; no C# is left (GR4). OPFOR's pipeline is in Rust except the leftovers of OR13 and OR16 (both
**issued**; OR15, one install ledger, merged 2026-11-27 as 0.37.0). 393 Python files remain (17 live, 19 partly
ported, 56 twins kept for parity, 24 ported thin callers, 3 retired-pending, 81 that stay, 193 tests;
`PYTHON_STATUS.md`). The Python exit PX1-PX7 (the user, 2026-11-27: delete every Python leftover and set
functionality, performance and parity baselines for the Rust suite) takes in PY1 (PX4) and Tests in Rust (PX5); PX1
is **issued**, the rest **queued**.

## What
- Rust is the suite's preferred language (2026-11-17): new code defaults to Rust, and anything Rust makes even
  slightly faster is ported. Every port is measured and proven identical to the Python on real data before the
  Python stops being used.
- Fidelity is to BFBC2 and DICE, not to Python (2026-11-21): a port first matches its Python twin (with the bc2-pyrt
  emulation where needed); once the twin is retired, every Python accident (hash order, rounding, float order,
  JSON layout) is kept with DICE evidence, replaced by a spec rule, or decided against DICE's data.
- Conversion depth (2026-11-08): every import or conversion is compared with DICE's own version of the asset where
  one exists, decoded to the root cause, fixed in the suite's converter (not per asset), and proven over every file
  of the type.
- The process is formal (2026-11-19): `ROADMAP.md`, versions and `CHANGELOG.md`, CI before merge, a synthetic test
  corpus, one reverse-engineering reference.
- OPFOR's code is held to the suite's lint and type rules (2026-11-18; mypy 0 reached).

## Sources
- `<suite>/ROADMAP.md` (priority order, "Python left", rows PX1-PX7), `<suite>/PYTHON_STATUS.md`,
  `<suite>/CHANGELOG.md` (version 0.37.0 on 2026-11-27, OR15).
- The rulings in [../decisions/README.md](../decisions/README.md).
