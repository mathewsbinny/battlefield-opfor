---
title: 0004. Each game matches its original, except the Xbox 360 menu buttons
type: decision
audience: developer
status: accepted
owner: host
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0004. Each game matches its original, except the Xbox 360 menu buttons

## Context
bfo runs console games on a PC engine. Every port step can drift from the original: converted textures, shaders,
sounds, menus, weapon values. Early ports took shortcuts (donor assets from BFBC2, values copied from scripts rather
than from DICE's data). The user ruled on 2026-11-08 that every conversion is compared with DICE's own version and
fixed at its root cause, and on 2026-12-04 that the target is the original games themselves.

## Decision
Each game matches DICE's PC data and the console originals as closely as possible. A difference is allowed only where
the original makes no sense on a PC or offline.
- **Conversion depth:** every import is compared with DICE's own data, decoded to the root cause and fixed in the
  converter, then proven over every file of that type. Outputs are never patched by hand.
- **Minimal quality-of-life changes only:** DualShock and DualSense support, key-cap and pad-prompt art, and the
  light menu changes offline play needs. Nothing that changes gameplay.
- **The exception:** the Xbox 360-specific menu and UI buttons of the ported games. Each is rewired or removed, one
  by one, in a dedicated session with the user: `MENU-X360`. They are not decided before that session.

## Consequences
- A donor asset (taken from another game) is a defect unless it is byte-identical to DICE's PC copy.
- The suite's specification records DICE's behaviour as rules; bfo's code cites them.
- Menu work on the Xbox Live buttons waits for `MENU-X360`.

## Alternatives considered
- Adapt each game to BFBC2's conventions: rejected for Vanilla games. BF1943+ (see
  [0003](0003-bf1943-plus-is-a-separate-later-era.md)) is where BFBC2 conventions belong.
