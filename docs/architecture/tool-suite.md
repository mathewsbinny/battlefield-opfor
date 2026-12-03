# bfbc2-tool-suite

**Status:** written; checked 2026-11-28 (KB1).

**Current truth (2026-11-28).** Version 0.37.0 (main 8742ea7: OR15 merged as 0.37.0, then DOC1). OR13's branch takes
0.38.0. The authoring tools and proof harness for BFBC2 modding: the map editor (`bfbc2-editor.exe`), the command
line (`bfbc2.exe`, about every tool as a subcommand), NavKit, the converters, the mod manager (`bfbc2 mods`), the
install engine (`bc2_install`, with one install ledger since OR15: `bc2_gamefs::ledger`), `bfbc2 doctor` /
`settings`, and the specification.

## Shape
- `rust/`: the Rust crates. Examples named in the records: `bc2-formats`, `bc2-convert`, `bc2-install`,
  `bc2-navbuild`, `bc2-levelwrite`, `bc2-render`, `bc2-editor`, `bc2-terragen`, `bc2-shader`, `bc2-xma` (LGPL),
  `bc2-harness`, `bc2-cli`; `bc2_native` is the Python binding.
- Python folders that remain, each with its retiring round (`ROADMAP.md` "Python left", `PYTHON_STATUS.md`: 393
  files, 17 live, 19 partly ported, 56 twins, 24 ported, 3 retired-pending, 81 that stay, 193 tests). The Python
  exit PX1-PX7 (queued 2026-11-27; PX1 **issued**) removes them.
- `spec/`: the specification ([../goals/specification.md](../goals/specification.md)).
- `tools/exedb/`: the build scripts and lookup tool (`bc2tools exedb`) for the private decompiled database (DC0); since
  DOC1 the database is read from `battlefield-decomp-work/bfbc2-decomp` (or `BFBC2_DECOMP_DB`).
- Records: `ROADMAP.md` (priorities, queue, done), `CHANGELOG.md` and `VERSION`, `RELEASING.md`, `rust/BENCHMARKS.md`
  (each round's measured result), `RETIRED.md` (retired tools), `PYTHON_STATUS.md`.
- No C# is left (GR4, 2026-11-21).

## How a round lands
A round works on its own branch and worktree, writes its section in `rust/BENCHMARKS.md`, moves its `ROADMAP.md`
row to Done with a one-line result, and takes the next version when it removes something. CI runs the quick tier's
game-free part; the game tier runs only on the development PC because it needs the game copy. XM0 found that
versions taken at branch time collide (OR15 and OR13 both claimed 0.37.0; OR13 moved to 0.38.0) and proposes
versions assigned at merge.

The ROADMAP's own header is stale on 2026-11-28 ("Last updated: 2026-11-22", "Version: 0.13.0") and its "In
progress" table is empty while OR13, OR16, PX1, DP1, DA0, XM2 and HK0's suite half have open branches
([../issues/contradictions.md](../issues/contradictions.md) K16).

## Open suite branches (2026-11-28)
| Branch | What |
|---|---|
| `or13` | the Onslaught console port's last stages (0.38.0) |
| `or16`, `px1` | the remaining Python orchestration (NavKit's DICE-parity row in Rust so far); the Python exit part 1 |
| `dp1` | goldens recomputed; quick tier 136 / 139 |
| `da0` | the data architecture: one data root, its registry, the doctor's privacy scan |
| `xm2` | `bc2-xma` behind an `xma` feature of `bc2-convert` |
| `hk0` | the patch-site table (`spec/engine/patch_sites/*.toml`, 471 records, `spec/probes/patch_sites.py`): not on main, so the KB's citations of it point at this branch until it merges |

## Relation to battlefield-opfor
Today battlefield-opfor copies content the suite and project-opfor-bfbc2 built. After the three-repo plan the shared
formats and the port pipelines live in xenolith, the suite depends on xenolith by tag, and battlefield-opfor builds
its content from xenolith's pipelines. The suite's install ledger and installer (OR15, IN1) are to be adopted by
battlefield-opfor (XM5). The spec cites this knowledge base as `bfo:` and the private research as `private:` (DOC1).

## Sources
- `<suite>/ROADMAP.md`, `<suite>/CHANGELOG.md`, `<suite>/VERSION`, `<suite>/PYTHON_STATUS.md`,
  `<suite>/rust/BENCHMARKS.md`, `<suite>/spec/README.md`, `<suite>/tools/exedb/README.md`.
- The suite's branches and merges on 2026-11-28; [XM0 report](../research/rounds/XM0_REPORT_2026-11-27.md).
