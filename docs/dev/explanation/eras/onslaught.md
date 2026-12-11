# Onslaught (a mode in the BFBC2 era)

**Status:** four console Onslaught levels ported from the user's Xbox 360 files (ONS_MP_002 Valparaiso, ONS_MP_004
Isla Inocentes, ONS_MP_005 Atacama, ONS_MP_008 Nelson Bay) plus ONS_MP_005GR from the community mod's install. The
port pipeline is Rust for stages 2 to 13 (OR9-OR12, each byte-identical to the retired Python's work files on all four
levels); OR13 (stage 14, the shader audit, the mod-level fixes, the driver) is **issued**: its branch is complete
(suite version 0.38.0, every work and game file identical to the retired Python's) and waits to merge (2026-11-28).
None of the four has been played since the ports. Checked 2026-11-28 (KB1).

## The live run and the front end (2026-11-28)
- **VR3:** ONS_MP_002 (dev trigger) reaches the loading screen and then hangs in the level load, 2 of 2 (the window
  stops responding after the terrain bundle opens).
- **Cause (FIX7b, fixed in code, not yet proven live):** the loader thread holds a lock inside the server level load
  (0x567DF0, down to the terrain set-up 0xA2A7C0) and waits for an undergrowth mesh of the level's terrain that never
  loads, while the main thread waits on the same lock (0x47A690). The terrain refers to undergrowth meshes that only
  the level's base (Dist) bundle holds: OPFOR's Onslaught levels are base plus patch pairs, and battlefield-opfor had
  copied only the patch halves. The virtual file system now serves a module base layer (`modules/<id>/dist/`) for the
  Dist paths, the manifest registers a level's base with a self target, and 19 base files (340 MB) were staged. FIX7a
  or a later run has to prove it.
- **The front end (XBM34-0, static; the user's ruling):** keep DICE's PC main menu for Onslaught, with a host-fed
  Onslaught page that follows the Xbox page's flow, rows, texts and command string; the Xbox front end follows later.
  The Xbox DLC menu is a full BFBC2 and Vietnam main menu, not an add-on, so switching to it now would replace the PC
  front end and every host feature built on it. The Onslaught page's data is three calls (`levelList$onslaught`, the
  `svSetKey` / `svSetValue` / `svValue` family, `startPeerHostedGame`), two of which the PC already answers; four text
  keys are missing from DICE's table and come from the Xbox table. Open: the difficulty-to-profile index, the licence
  filter on the level list, the lobby.

## The console port's 14 stages (XCONS-STG-1, order load-bearing)
1 the level from the console level and the PC map; 2 Linux server gameplay; 3 the Onslaught mode; 4 the `mp2_common`
load set; 5 vehicles (console-only spawns dropped); 6 console soldiers and kits; 7 shader databases (DICE's compiled
programs merged, nothing translated); 8 the Mark V boat; 9 PC input for console seats; 10 missing PC partitions;
11 cull-tree places; 12 the loading video; 13 the HUD; 14 the Mark V's HUD icon. Three stages exist because
unconverted data crashed the PC game: console vehicles, console action maps, and signs with no PC vertex layout.

## Known issues
- ONS_MP_004's stage 7 Dx9 merge failed its read-back check ("32 programs in no entry group") under both Python and
  Rust since OR10 (ONS4-S7). Cause, found by OR13 (13f467a2 on the suite's `or13` branch, 2026-11-27): the base
  database was hand-edited on 2026-10-30 (the 40 km/h sign's entries taken out, their programs left). The merger now
  leaves a base's unowned programs out (rule SHDB-MRG-1), and the merge equals the user's installed database byte for
  byte. Fixed when OR13 merges.
- Isla Inocentes' road signs crash the renderer at 0x98BD6E (a part with no program for its layout); explosive objects
  disabled on all four maps; Nelson Bay's stage 2 still a hand-run merge.
- The community mod's Valparaiso and Isla Inocentes likely have Nelson Bay's cull-slot mismatch (see-through houses).
- ONS_MP_002 with DICE's path data: units walk to the map edge, attackers shuffle after the first M-COM, one route
  failure parked; no test reached a second Rush stage.
- battlefield-opfor copies 20 pre-staged Onslaught files (430 MB) from OPFOR instead of building them (MV0 rank 7,
  open). Each OPFOR level is a pair, as DICE's are: a base bundle in `game\Dist\win32\levels\ons_*` and the ported
  patch bundle in `game\Package\levels\ons_*`. Only the patch halves had been copied, so ONS_MP_002's terrain set-up
  (0xA2A7C0) waited forever, holding the resource lock 0x154C490, for undergrowth meshes only the base holds
  (`Terrains/MP_002/Undergrowth/*`; VR3 D1, the load hang). Since FIX7b the bases are the module's base layer,
  `modules\onslaught\dist\levels\ons_*` (19 files, 340 MB), which the router serves for `Dist\win32\levels\ons_*` and
  `sync-cache` registers as OPFOR's install did (the `game:` self target, then `mp_common`, `sp_common`).
  MV0's other finding, that the BFBC2-era ports lost guards gated to BF1943 / BFBC1, is fixed: the VO walk
  (0x6EA340) and texture-binding (0x9BC68E / 0x9BC661) guards run in every era since bfo-fix3 (70e84e2). Whether the
  ports load without the rest is a live check still to do.

## The mode
Console Onslaught is Conquest-style flag capture with the mode id `onslaught`; the PC community ports run it as Rush.
Onslaught has no M-COMs: 4 - 5 capture points taken in turn under one mission entity, with a spawn-point manager
(ONS-MODE-1; OPFOR's ONS_MP_002 port holds 5 `CapturePointEntityData`, round SPG2, 2026-11-22). So Nelson Bay's
objective A is a capture point; the procedure's 2026-10-21 note that it "is not an M-COM and can't be captured" read
it as a Rush objective (contradiction K20, settled).

## Goal
A more faithful port with no dependence on the community mod (**on hold**; keep the mod install for now).

## Sources
- [../procedures/ONSLAUGHT_PROCEDURE.md](../../../procedures/ONSLAUGHT_PROCEDURE.md),
  [../research/opfor/MP_APPLICATION_LOG.md](../../../research/opfor/MP_APPLICATION_LOG.md),
  [../research/opfor/left-out-summaries.md](../../../research/opfor/left-out-summaries.md) (the community mod research).
- `<suite>/spec/transforms/console.md` (XCONS-*), `<suite>/spec/engine/onslaught.md` (ONS-*).
- `<suite>/rust/BENCHMARKS.md` OR9-OR12; `<suite>/ROADMAP.md` rows OR13, ONS4-S7; the suite's `or13` branch (its
  Done row and commit 13f467a2, 2026-11-27 / 28).
- battlefield-opfor commit 70e84e2 (bfo-fix3, 2026-11-27).
- [MV0 report](../../../research/rounds/MV0_REPORT_2026-11-27.md).
- Round results (by round name, 2026-11-28): VR3, FIX7b, XBM34-0.
