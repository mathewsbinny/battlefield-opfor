# Wake Option B in-engine prototype — 2026-11-12

> **KB1 (2026-11-28):** current: accepted by the user in game (2026-11-12, recorded in [WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md](WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md)); every map's dome translated by 2026-11-15. Dx9 not adapted in OPFOR's pipeline. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The real prototype is installed and Wake reached session state 3 (in game) 41.1 seconds after launch. This is not the generated concept image. Live screen capture could not initialize, so the final visual result has not been observed by the assistant.

## Installed configuration

- Original BF1943 dome placement retained: `62A948E8-C34C-4755-B011-AA273100A7C1`.
- Original dome geometry, blueprint and sky_1 texture match a fresh source conversion. See `resource-proof.json`.
- Original translated sky color/animation programs remain, with authored 0x981 / 0x7f render state on both main and depth passes. These previously inherited opaque donor state 0x180.
- Source sampler filtering/addressing is preserved for this material.
- Original Wake static-cloud partition is referenced. Its donor panoramic textures are null, and the Sunny_Day panoramic-layer transparency is zero.
- Native cloud-plane rendering remains enabled. Initial trial settings: linear mask 0.55–0.8, gradient 0/0/-0.5568183/0.6345881, native parallax scale 64. These are prototype coverage choices, not a measured guarantee of the concept sheet's exact cloud amount.
- Existing scene lighting/exposure and other map content are retained by this profile. Native static outdoor-light/fog adapters still exist; this is not a complete original-engine atmospheric reconstruction.
- Rebuilt source-sky programs: 10 DX10 and 6 DX11. At build time, all 27,247 unrelated DX10 and 17,295 unrelated DX11 program records were unchanged.

The current playtest is DX11. This prototype rebuilds DX10/11 source sky programs; DX9 was not adapted or visually validated. Final colorScale/HDR equivalence, layer order/visibility, cloud coverage and motion must be judged in the running engine. A matching static concept is not a fidelity proof.

## Tools and recurrence

`src/tools/ww2/wake_sky.py` owns the explicit `PROFILE='option_b'` prototype selection. The installer applies it only when its caller's level is Wake. Other Pacific maps retain their own sky setup. The reproducible build runs wake_sky.py after the usual shader translation and before emitter_atlas.py and the read-only fidelity gate.

The installer requires authored sky shader state before applying this profile. Its remap scratch directory is now an overridable PATCHED setting, and mesh-plan lookup follows the configured resource-port directory, allowing isolated build plans.

To return to the previous hybrid, select another PROFILE value, rebuild the sky/normal shaders as appropriate and run the normal installer after exiting the game. This document does not authorize overwriting active gameplay files; the prototype is currently running.

## Checks

- 178 quick regression tests passed, zero failed, six slow tests skipped. Four focused sky tests cover state preservation, invalid source-state rejection, isolated weather edits and other-map scoping.
- Existing fidelity gate passed, including 1,559 atlas image proofs.
- Installed-package readback confirmed the source dome, source cloud reference, disabled donor panorama, cloud trial values and authored DX10/11 sky states.
- Installer report ended `verify: ok`; its installation record matches level SHA256 `2c528d8cc3e4becf9514bd49a8aafb5a94f6df28810f52441eb71aef39070dea`.
- Launch precheck: zero errors and zero warnings. The game remains open under `testrun.py --play` for the user to inspect.

## Build coordination and capture limits

A separate installer was concurrently using the normal staging folders. The first prototype packaging attempt failed on a remap scratch file before reaching its install step. Automatic approval review rejected an overlapping installation because concurrent writes could corrupt the game packages. An isolated build-only plan was prepared instead. The separate installer then completed with the Option B code included; readback confirmed the full profile and its installation record. The redundant isolated plan was stopped, and no second overlapping install was performed.

Both the Node-based computer-use connection and unified game-view connection exited during helper initialization. No screenshot was captured, no image-generated mockup is being presented as gameplay, and no camera/movement inputs were sent.

Artifacts: `work/ww2/sky-option-b-20261112/`: shader build log, regression/fidelity logs, fresh resource proof, installed profile readback, before-build backups, and `playtest.log`.

## Evidence folder removed 2026-11-13

`work/ww2/sky-option-b-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
