# Goal: public releases

**Status:** written; checked 2026-11-28 (KB1). **On hold**. The full suite release is the final suite task and starts
only after asking the user (2026-11-22). IN1 (the level installer and users' diagnostics; mostly done in OR15) and
PR1c (names and packaging) come before it. Licensing questions are deferred to the end, before any release (the
user, 2026-11-27).

## What
- **The suite:** one standalone download (prebuilt binaries), without the tests: tests, goldens, replays, BENCHMARKS
  and spec tooling stay in the repo and CI (2026-11-21). Users get diagnostics instead: `bfbc2.exe doctor`, the crash
  reader, install / revert verify, a one-button anonymised bug-report bundle.
- **battlefield-opfor:** end users need only a battlefield-opfor release (with `opfor-cli.exe` and `xenolith.exe`)
  plus their own legal copies of BFBC2 PC, the BFBC1 Xbox 360 disc and / or BF1943 XBLA. No suite, Python or .NET.
- **Never ship EA content.** Each user's console content comes only from their own files.
- **Licences:** everything MIT, except the XMA2 decoder (FFmpeg-derived, LGPL-2.1-or-later by the user's choice,
  2026-11-22), which stays behind a process boundary (`xenolith.exe`) for battlefield-opfor.
- **Credits:** battlefield-opfor has `CREDITS.md` and an MIT `LICENSE` since bfo-fix3 (2026-11-27): project-opfor-bfbc2's
  credits (Napisal, Frankelstner, Heico, OpenSAGE, six CC-BY-4.0 models, an Apache-2.0 font) and the note that
  `x360-xma` is excluded. The licence logic in the host (the Vietnam opt-in, MV0 rank 2) and any other licensing
  question wait for the end (the user, 2026-11-27).
- **Remotes:** battlefield-opfor is public and never pushed without the user's say-so; xenolith is public and may be
  pushed by the coordinator once its checks pass (the user, 2026-11-28).

## Sources
- The rulings of 2026-11-17, 2026-11-21, 2026-11-22, 2026-11-27 and 2026-11-28 ([../decisions/README.md](../decisions/README.md)).
- `<suite>/ROADMAP.md` rows IN1, PR1c, Release.
- `README.md`, `CREDITS.md`, `LICENSE` (this repository's; bfo-fix3 commit 29f5bcf), [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md), `<opfor>/CREDITS.md`.
