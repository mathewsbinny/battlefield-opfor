---
title: 0009. v1 supports Xbox, DualShock 4 and DualSense pads in every game
type: decision
audience: developer
status: accepted
owner: host
last-reviewed: 2026-12-11
decided: 2026-12-04
---
# 0009. v1 supports Xbox, DualShock 4 and DualSense pads in every game

## Context
DICE's PC patch removed every pad binding from BFBC2's input data, and the console games were built for pads. The
project baseline counts DualShock and DualSense support as a minimal quality-of-life change (see
[0004](0004-each-game-matches-its-original.md)). Wider pad support needs drivers or vendor-specific report parsing.
On 2026-12-04 the user set the v1 minimum.

## Decision
In v1, Xbox pads (XInput), DualShock 4 and DualSense pads work in every game. A DualShock 3 works when the player has
installed the DsHidMini driver; bfo installs no drivers itself. Other controllers are medium term.

## Consequences
- The host reads XInput and translates Sony pads through its HID bridge, and Setup writes the per-game pad bindings.
- Setup or the launcher tells the player that a DualShock 3 needs DsHidMini: `HOST-07`.
- Sony detection in the HID bridge is fixed in `HOST-03`.
- Facts may be taken from GPL reference projects, but no GPL code is copied into bfo (see
  [0011](0011-mit-licence-with-an-lgpl-process-boundary.md)).
- See [input](../dev/explanation/engine/input.md).

## Alternatives considered
- Ship or install a pad driver: rejected. bfo must not change the player's system beyond its own folder.
