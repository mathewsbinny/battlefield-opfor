# Goal: public releases

**Status:** **on hold**. The full suite release is the final suite task and starts only after asking the user
(2026-11-22). IN1 (the level installer and users' diagnostics) and PR1c (names and packaging) come before it.

## What
- **The suite:** one standalone download (prebuilt binaries), without the tests: tests, goldens, replays, BENCHMARKS
  and spec tooling stay in the repo and CI (2026-11-21). Users get diagnostics instead: `bfbc2.exe doctor`, the crash
  reader, install / revert verify, a one-button anonymised bug-report bundle.
- **battlefield-opfor:** end users need only a battlefield-opfor release (with `opfor-cli.exe` and `xenolith.exe`)
  plus their own legal copies of BFBC2 PC, the BFBC1 Xbox 360 disc and / or BF1943 XBLA. No suite, Python or .NET.
- **Never ship EA content.** Each user's console content comes only from their own files.
- **Licences:** everything MIT, except the XMA2 decoder (FFmpeg-derived, LGPL-2.1-or-later by the user's choice,
  2026-11-22), which stays behind a process boundary (`xenolith.exe`) for battlefield-opfor.
- **Credits:** battlefield-opfor has no CREDITS or LICENSE file yet (MV0); project-opfor-bfbc2's credits (community
  modders, CC-BY-4.0 models, an Apache-2.0 font) must come with the content that uses them.
- battlefield-opfor and xenolith have public remotes: never pushed without the user's say-so.

## Sources
- The rulings of 2026-11-17, 2026-11-21, 2026-11-22 and 2026-11-27 ([../decisions/README.md](../decisions/README.md)).
- `<suite>/ROADMAP.md` rows IN1, PR1c, Release.
- `README.md` (this repository's), [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md), `<opfor>/CREDITS.md`.
