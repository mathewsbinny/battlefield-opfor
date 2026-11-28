# Onslaught (a mode in the BFBC2 era)

**Status:** four console Onslaught levels ported from the user's Xbox 360 files (ONS_MP_002 Valparaiso, ONS_MP_004
Isla Inocentes, ONS_MP_005 Atacama, ONS_MP_008 Nelson Bay) plus ONS_MP_005GR from the community mod's install. The
port pipeline is Rust for stages 2 to 13 (OR9-OR12, each byte-identical to the retired Python's work files on all four
levels); OR13 (stage 14, the shader audit, the mod-level fixes, the driver) is **issued**. None of the four has been
played since the ports.

## The console port's 14 stages (XCONS-STG-1, order load-bearing)
1 the level from the console level and the PC map; 2 Linux server gameplay; 3 the Onslaught mode; 4 the `mp2_common`
load set; 5 vehicles (console-only spawns dropped); 6 console soldiers and kits; 7 shader databases (DICE's compiled
programs merged, nothing translated); 8 the Mark V boat; 9 PC input for console seats; 10 missing PC partitions;
11 cull-tree places; 12 the loading video; 13 the HUD; 14 the Mark V's HUD icon. Three stages exist because
unconverted data crashed the PC game: console vehicles, console action maps, and signs with no PC vertex layout.

## Known issues
- ONS_MP_004's stage 7 Dx9 merge fails its read-back check ("32 programs in no entry group") under both Python and
  Rust (ONS4-S7, after OR13; the merger suspected). OR13's branch has a commit addressing it (**to confirm**).
- Isla Inocentes' road signs crash the renderer at 0x98BD6E (a part with no program for its layout); explosive objects
  disabled on all four maps; Nelson Bay's stage 2 still a hand-run merge.
- The community mod's Valparaiso and Isla Inocentes likely have Nelson Bay's cull-slot mismatch (see-through houses).
- ONS_MP_002 with DICE's path data: units walk to the map edge, attackers shuffle after the first M-COM, one route
  failure parked; no test reached a second Rush stage.
- battlefield-opfor copies 20 pre-staged Onslaught files (430 MB) from OPFOR instead of building them; the BFBC2-era
  ports lose guards gated to BF1943 / BFBC1 (MV0).

## The mode
Console Onslaught is Conquest-style flag capture with the mode id `onslaught`; the PC community ports run it as Rush.
Nelson Bay's objective A is a capture point, not an M-COM (an older note called it a fault).

## Goal
A more faithful port with no dependence on the community mod (**on hold**; keep the mod install for now).

## Sources
- [../procedures/ONSLAUGHT_PROCEDURE.md](../procedures/ONSLAUGHT_PROCEDURE.md),
  [../research/opfor/MP_APPLICATION_LOG.md](../research/opfor/MP_APPLICATION_LOG.md),
  [../research/opfor/left-out-summaries.md](../research/opfor/left-out-summaries.md) (the community mod research).
- `<suite>/spec/transforms/console.md` (XCONS-*), `<suite>/spec/engine/onslaught.md` (ONS-*).
- `<suite>/rust/BENCHMARKS.md` OR9-OR12; `<suite>/ROADMAP.md` rows OR13, ONS4-S7.
- [MV0 report](../research/rounds/MV0_REPORT_2026-11-27.md).
