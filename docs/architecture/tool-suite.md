# bfbc2-tool-suite

**Current truth (2026-11-27).** Version 0.37.0 (main cc669ec, OR15 merged). The authoring tools and proof harness for BFBC2 modding: the map editor
(`bfbc2-editor.exe`), the command line (`bfbc2.exe`, about every tool as a subcommand), NavKit, the converters, the
mod manager (`bfbc2 mods`), the install engine (`bc2_install`), and the specification.

## Shape
- `rust/`: the Rust crates. Examples named in the records: `bc2-formats`, `bc2-convert`, `bc2-install`,
  `bc2-navbuild`, `bc2-levelwrite`, `bc2-render`, `bc2-editor`, `bc2-terragen`, `bc2-shader`, `bc2-xma` (LGPL),
  `bc2-harness`, `bc2-cli`; `bc2_native` is the Python binding.
- Python folders that remain, each with its retiring round (`ROADMAP.md` "Python left", `PYTHON_STATUS.md`).
- `spec/`: the specification ([../goals/specification.md](../goals/specification.md)).
- `tools/decomp/`: the build scripts and lookup tool for the private decompiled database (DC0).
- Records: `ROADMAP.md` (priorities, queue, done), `CHANGELOG.md` and `VERSION`, `RELEASING.md`, `rust/BENCHMARKS.md`
  (each round's measured result), `RETIRED.md` (retired tools), `PYTHON_STATUS.md`.
- No C# is left (GR4, 2026-11-21).

## How a round lands
A round works on its own branch and worktree, writes its section in `rust/BENCHMARKS.md`, moves its `ROADMAP.md`
row to Done with a one-line result, and takes the next version when it removes something. CI runs the quick tier's
game-free part; the game tier runs only on the development PC because it needs the game copy.

## Relation to battlefield-opfor
Today battlefield-opfor copies content the suite and project-opfor-bfbc2 built. After the three-repo plan the shared
formats and the port pipelines live in xenolith, the suite depends on xenolith, and battlefield-opfor builds its
content from xenolith's pipelines. The suite's install ledger and installer (OR15, IN1) are to be adopted by
battlefield-opfor.

## Sources
- `<suite>/ROADMAP.md`, `<suite>/CHANGELOG.md`, `<suite>/PYTHON_STATUS.md`, `<suite>/rust/BENCHMARKS.md`,
  `<suite>/spec/README.md`.
