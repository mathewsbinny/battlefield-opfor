---
title: 0016. New bot action flags bump the bot protocol to 0.4
type: decision
audience: developer
status: accepted
owner: bots
last-reviewed: 2026-12-12
decided: 2026-12-11
---
# 0016. New bot action flags bump the bot protocol to 0.4

## Context
The bots' decisions come from nemesis, a separate repository that bfo's `opfor-bots` crate links. The two sides talk
through nemesis's protocol: each frame bfo sends the world state and nemesis returns actions, with flags for what a
bot does. Planes and vehicles needed three new actions: firing countermeasures, raising the landing gear and melee.
Adding bits to a set that both sides read is a protocol change, even when the old reader ignores them. On 2026-12-11
the user ruled that the three new action flags bump the protocol to 0.4.

## Decision
nemesis speaks protocol 0.4. It adds the action flags `FIRE_COUNTERMEASURE` (bit 16), `GEAR_UP` (bit 17) and `MELEE`
(bit 18). `opfor-bots` pins a nemesis revision that speaks 0.4, and its contract tests
(`crates/opfor-bots/src/contract_tests.rs`) assert the pinned nemesis and causeway revisions and that nemesis's
`CURRENT_PROTOCOL_VERSION` equals the version bfo expects.

## Consequences
- `opfor-bots` does not emit or read the new bits yet. It tests each known bit on its own, so bits 16 to 18 map to no
  input until a bot task wires them.
- causeway pins nemesis too, so bfo, causeway and nemesis move together: one nemesis revision in the lock.
- Any later change to the flag set or the frame layout bumps the protocol again, and the contract test changes with
  it.
- See [bots](../dev/reference/bots.md).

## Alternatives considered
- Add the bits without a version change: rejected. A mismatched pair would pass the contract test and silently drop
  actions.
