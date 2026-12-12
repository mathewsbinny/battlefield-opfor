---
title: 0017. The render dispatch deadlock fix is installed in every era
type: decision
audience: developer
status: accepted
owner: host
last-reviewed: 2026-12-12
decided: 2026-12-11
---
# 0017. The render dispatch deadlock fix is installed in every era

## Context
In a threaded frame the engine starts its `uiUpdate` job and then its `renderDispatch` job without waiting between
them. For each UI layer the dispatch takes the display object's lock at 0x5CA178 and then calls the layer's draw. For
the UI manager's layer that draw (0x8FEB30) spins until `uiUpdate` is done, while the lock is held. `uiUpdate`'s HUD
update takes the same lock at 0x94F9CB every frame. When the dispatch reaches the lock before the HUD update has
passed its locked section, the two jobs wait on each other for ever and the game freezes.

The race is in DICE's code, so stock BFBC2 has it too. BFBC1's lighter render (no terrain) reaches the lock early far
more often, which is where it was found. On 2026-12-11 the user first asked for the fix in the console ports only,
then, once the race was explained, ruled that it stays in every era.

## Decision
`crates/opfor-host/src/render_sync.rs` installs a detour at 0x5CA178 in every era, BFBC2 and Vietnam included. The
detour runs the UI layer's own wait before the lock is taken, so the draw finds the job done and the HUD update can
always take the lock. It waits only when the layer's draw is 0x8FEB30 and the job is still pending; otherwise it runs
the original instruction (`mov esi, [0x1572A60]`). DICE's order of work is kept.

## Consequences
- `render_sync` is never gated by era. A change that gates it reopens the freeze in every game.
- The site is a record of the patch-site table and is checked by `patch_sites_check`, like every host site
  ([host patches](../dev/reference/host-patches/README.md)).
- Stock BFBC2 sessions run one more detour; when the race does not occur it costs one compare per UI layer.

## Alternatives considered
- Console ports only: rejected. The race is DICE's and stock BFBC2 can hit it.
- Drop the frame's threading: rejected. It changes DICE's frame timing in every game.
