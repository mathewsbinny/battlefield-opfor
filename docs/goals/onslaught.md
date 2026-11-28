# Goal: a faithful Xbox Onslaught port

**Status:** four console Onslaught levels (ONS_MP_002, 004, 005, 008) are OPFOR's own ports from the Xbox data;
ONS_MP_005GR still comes from a community mod install. The port pipeline is in Rust for stages 2 to 13
(OR9 to OR12); OR13 (stage 14, the shader audit, the community-mod level fixes and the driver, and the fix for
ONS_MP_004's stage 7 merge) is **issued**, its branch finished and waiting to merge (2026-11-28). Independence from
the community mod is **on hold**. Checked 2026-11-28 (KB1).

## What
- Onslaught, the Xbox 360 co-op DLC mode, on PC, converted from the user's own Xbox files.
- Later (ruled 2026-11-19): a more faithful port that needs none of the community mod pack's work. Keep that mod's
  install for now.

## Why
Onslaught never came to PC. The community port runs Onslaught as Rush; the console mode is Conquest-style flag
capture with its own mode id.

## Status
See [../eras/onslaught.md](../eras/onslaught.md).

## Sources
- The ruling of 2026-11-19 ([../decisions/README.md](../decisions/README.md)).
- [ONSLAUGHT_PROCEDURE.md](../procedures/ONSLAUGHT_PROCEDURE.md), `<private>/opfor-research/research/BFBC2_NAPISAL_RESEARCH.md`.
- `<suite>/spec/engine/onslaught.md` (ONS-*), `<suite>/spec/transforms/console.md` (XCONS-*).
- `<suite>/rust/BENCHMARKS.md` sections OR9 to OR12.
