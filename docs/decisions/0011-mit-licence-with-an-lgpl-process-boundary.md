---
title: 0011. bfo is MIT; LGPL code runs only in a separate process
type: decision
audience: developer
status: accepted
owner: setup
last-reviewed: 2026-12-11
decided: 2026-11-22
---
# 0011. bfo is MIT; LGPL code runs only in a separate process

## Context
Xbox 360 audio is XMA2. The Rust XMA2 decoder follows FFmpeg's C decoder step by step, so it carries FFmpeg's licence,
LGPL-2.1-or-later. The user accepted that licence for the decoder on 2026-11-22 and kept everything else MIT. bfo
needs the decoder only while Setup converts audio.

## Decision
bfo's own code is MIT-licensed. LGPL code never links into a bfo binary. XMA2 decoding runs in `utility/xenolith.exe`,
a separate program built from the pinned xenolith commit with its `xma` feature. bfo's crates use xenolith's MIT
crates only, with `default-features = false` so the XMA crate stays out.

## Consequences
- `crates/opfor-cli/Cargo.toml` pins xenolith by `rev` without default features.
- The release workflow builds `xenolith.exe` with the `xma` feature, bundles its LGPL licence text under
  `THIRD_PARTY_LICENSES/` and links it in the release notes.
- The tool suite's `bfbc2.exe`, which a release may bundle as `utility/bfbc2.exe`, is likewise a separate program
  that statically links the decoder. It ships only with the LGPL text and a `THIRD-PARTY-NOTICES.txt` section naming
  the decoder's source URL, exact commit and the relinking note (round LGPL-NOTICES); `tools/release_notices.ps1`
  enforces this in the release and in CI.
- Code from GPL projects (for example pad drivers) is used for facts only, never copied. BSD-licensed code may be
  borrowed with its notice in `CREDITS.md`.
- causeway and nemesis are dual-licensed MIT or Apache-2.0, which fits.

## Alternatives considered
- A clean-room MIT decoder: rejected as costly for no practical gain.
- Keep calling ffmpeg: rejected; it adds an external dependency to every install.
