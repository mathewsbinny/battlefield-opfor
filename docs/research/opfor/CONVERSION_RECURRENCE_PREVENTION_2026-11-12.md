# Conversion recurrence prevention - 2026-11-12

> **KB1 (2026-11-28):** current: the producer rule and the fidelity gate (`fidelity_checks.py`, the last step of `rebuild_all`) still stand. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Confirmed repairs belong in their producers; generated-file migrations and installed bundle edits are not sufficient. This pass reviewed both the shared toolkit and the OPFOR asset pipeline.

## Producer coverage

- Shared toolkit: texture/alpha conversion, texture-register binding, static visibility palettes and the opt-in native PC shadow-atlas adapter are in the converter source with regression coverage.
- Wake shaders: source water resources and color programs are rebuilt by wake_shaders; shoreline blend states and the candidate military-bunker dirt state are applied by wake_translate when it creates programs. They do not depend on the one-off database migration scripts.
- Effects/AA: FX roots are built before vehicle conversion; Bofors source recoil/audio/tracer bindings are producer policy. The installer retains already converted muzzle roots instead of overriding them with the old donor fallbacks. Emitter atlas generation runs after all effect producers.
- Weathering: source artwork is protected by default, custom styling requires explicit opt-in, stale originals cannot overwrite newer producer edits, and final encoded linear luminance is checked.
- Flags: the object builder creates the own-rig source skeleton/animation and native compiled tree bindings. An additional incremental-build bug was fixed here: repairing one requested flag no longer requires both flag outputs to exist. Missing output for a requested flag fails instead of silently skipping its repair. Unrelated existing flag output is not treated as selected input.

## Mandatory generated-output gate

The final rebuild_all step is now fidelity_checks.py, immediately after the last asset producer, emitter_atlas.py. It reads producer outputs directly, including active translated databases, rather than treating the previous install staging as evidence of a successful rebuild. It rejects lost flag rigs, model/tree/animation mismatches, missing dependencies, lost AA recoil/effects, opaque shoreline/bunker states, donor water textures, wrong water register headers or depth/height slots, incomplete atlases, failed image proofs and atlas bytes differing from their proof manifest. Source water textures must equal fresh conversion.

A failed gate stops the rebuild before recording new hashes or running baseline QA. This remains active with --no-qa; that option skips the separate baseline QA stage. The gate is also independently runnable:

```
python src/tools/ww2/fidelity_checks.py
```

The gate is a check of known data invariants. It does not prove visual fidelity for every material or resolve the still-open building/Kurogane symptoms. The bunker state restoration and flag hoisting still require their stated runtime retest.

## Validation

The current generated output passes the new gate: both flags, both Bofors firing/projectile instances, source water textures, DX10/11 overlay/water records and 1,559 atlas image proofs. A clean isolated single-flag build was replayed from pre-fix inputs, with no second flag present: the rig/animation bindings were repaired and a repeat produced identical bytes. No installed game files were changed by this hardening pass.

Project quick regressions: 153 passed, zero failed, six slow checks skipped. Tests include deliberate missing-rig/opaque-overlay failures and a rebuild that must stop before hash publication and QA. Shared-toolkit quick regressions: 64 of 64 passed. Results are recorded in toolkit-quick.log in the evidence directory. A full multi-step clean content rebuild was not performed in this pass; the isolated producer replay and direct-output gate are the additional evidence collected here.

Evidence: work/ww2/playtest-followup-20261112/producer-fidelity-checks.json, producer-replay-one-flag.json, tests-producer-hardening.log and toolkit-quick.log.

## Sampler-addressing follow-up

The stretched-building investigation added explicit per-texture sampler routing to the shared translator, source-descriptor conversion for the audited house/bunker families, and sampler-state binding in the preview. The generated-output gate rejects donor sampler regressions. Native texture-header lookup also covers stock L8 resources. Current project quick suite passes 157 tests (six slow checks skipped); shared toolkit quick suite passes 64/64. See [the building sampler report](WAKE_BUILDING_SAMPLERS_2026-11-12.md).


## Vehicle occupant follow-up: soldier static-pose setup

`kits.py` now selects the third-person donor animation instance before copying StaticJoints; the old regex selected the first-person empty list. It also resolves and validates a shipped eye-only mask instead of retaining the absent EyePose reference. The mandatory producer-output gate validates all eight generated kits against their campaign donor joint lists and the native eye mask. Five new regression tests cover selection, preservation and rejection of unsafe masks/lost joint data. This is an asset setup repair and candidate for the standing-occupant report; runtime causality is unconfirmed. See [the seat-pose investigation](WAKE_VEHICLE_SEATED_POSE_2026-11-12.md).


## Machine-gun control/exit follow-up

The tripod .30 cal retained a null campaign input-concept reference, and the directly substituted native window .30 cal had both control references null. The partial/full HMG producer now emits both assets with the complete playable multiplayer HMG input pair. A final fidelity check requires both references and at least one enabled exit reachable from the vehicle component graph. Tests reject null-input donors and orphan exit candidates and verify unrelated data is preserved. A fresh isolated producer rebuild reproduces both repaired partitions byte-for-byte. See [the machine-gun exit review](WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md); runtime exit/collision confirmation remains outstanding.


## Bridge, fence and foreign stilt-foundation material coverage

Source sampler addressing now covers the audited bridge, corrugated fence and both stilt-foundation families. Source lookup prioritizes Wake and then covers missing audited definitions from other source level databases, refusing any remaining coverage gap. The mandatory fidelity gate validates all 25 audited material definitions, including three foundation materials from Iwo Jima that the earlier Wake-only migration/check missed. A 256-sample GPU comparison has zero corrected mismatches; the off-screen before/after shows repaired bridge stone and corrugated fence textures. The concrete perimeter floor/collision report is separately unresolved; see [this follow-up](WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md).

## Evidence folder removed 2026-11-13

`work/ww2/playtest-followup-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
