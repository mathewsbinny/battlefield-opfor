---
title: 0007. Navigation meshes ship pre-built with the release
type: decision
audience: developer
status: accepted
owner: nav
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0007. Navigation meshes ship pre-built with the release

## Context
Bots need navigation data for every level. A fresh install could only get it by running the suite's tools at install
time, and the release workflow fetched an unpinned suite binary for that. Players would then need the editor suite
installed, and two installs could get different meshes. The user ruled on 2026-12-04 that navigation meshes are a
neutral data format for nemesis to read, and that bfo ships its own.

## Decision
The release pipeline bakes the causeway navigation meshes with the pinned causeway version and ships them with the
bfo release. Setup installs them and checks their hashes. No editor suite is needed at install or run time.

## Consequences
- A shipped mesh carries a digest of only the inputs its bake reads. On a digest mismatch Setup reports it, still
  loads the mesh, and Setup's repair offers a re-bake.
- The meshes are bfo's own data, made from geometry the bake reads; they contain no EA files (see
  [0012](0012-never-ship-ea-content.md)).
- Open work: `SETUP-03`.

## Alternatives considered
- Bake at install time with the suite's tools: rejected. It makes the suite a run-time dependency and slows Setup.
