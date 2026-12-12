---
title: 0012. bfo never ships EA content; it ships recipes
type: decision
audience: developer
status: accepted
owner: setup
last-reviewed: 2026-12-11
decided: 2026-11-27
---
# 0012. bfo never ships EA content; it ships recipes

## Context
Everything bfo runs is built from EA's games: the engine, the levels, the art, the sound, the menus. The repository is
public and the release is a public download. The user ruled on 2026-11-27 that each game's data is imported from the
player's own files and never shipped, and the project baseline of 2026-12-04 confirmed the install model built on it
(see [0001](0001-bfo-builds-its-own-install-from-the-players-files.md)).

## Decision
No EA or DICE file, or part of one, is committed to the repository or included in a release. Where bfo needs a file
that the player's copies do not contain as is, it ships a **recipe**: instructions that rebuild the file from the
player's own data, with each input checked by hash. bfo's own assets, and third-party assets under licences that allow
it, may ship with their notices.

## Consequences
- Setup assembles levels and bundles from recipes (for example `assets/bf1943/recipes`).
- Public text holds engine facts as addresses and plain descriptions only: no decompiled code, no extracted strings,
  no game files.
- Third-party assets in `assets/` carry their licences in `assets/ww2/licences/` and `CREDITS.md`.

## Alternatives considered
- Ship converted files: rejected. It distributes EA content.
