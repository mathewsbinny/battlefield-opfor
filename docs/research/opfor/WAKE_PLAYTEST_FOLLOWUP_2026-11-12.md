# Wake playtest follow-up - 2026-11-12

> **KB1 (2026-11-28):** partly stale. The flags' rig was repaired here; their skinning was corrected again on 2026-11-15 (the translator's address-register timing, C11). The Kurogane is built from BF1943's data since 2026-11-13. Its "Runtime confirmations" section is the user's own check of 2026-11-12. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

## Runtime observations

The user confirms the black beach spots are fixed and water color/shoreline blending are fixed in the build launched at 00:18 local time. Remaining reports: a pale rectangular region under bunker openings; incorrectly hoisting capture flags; broken-looking buildings beside objectives; one Kurogane that did not drive and opened in third-person; a request to verify AA muzzle effects. The user shot a problematic building. The session log ends at 00:28:16 with exit(0); this alone does not establish destruction correctness, but no new crash was established by this session evidence. No camera or movement inputs were sent by the agent.

## Flag repair

Both imported US and Japanese skinned flag meshes had Skeleton=null, even though the source skeleton was converted separately. The source model's singular AnimTree binding was also lost when converting to PC's AnimTrees/Animation fields. Installed models had empty AnimTrees and Animation=null. Native capture flags bind their mesh skeleton, own animation and native compiled prop tree.

The repair preserves the BF1943 flag meshes and own skeleton/animation, converts their full Granny resources, and uses a native single-animation tree cloned onto those source assets. The compiled tree's duration is set to the source 3.96666694 seconds; its cyclic/play-from-beginning flags are taken from the source animation node. Both models start and loop the animation. Capture ownership, progress timing, flag-template references and objective transforms are unchanged. The producer integration ensures later object rebuilds retain these bindings.

This repairs confirmed missing rig/animation wiring. It does not yet establish that every aspect of flag hoisting now matches runtime expectations; the flags must be recaptured in a fresh session.

## Bunker dirt overlay

The military bunker dirt material is a one-texture overlay. GPU fixtures verify its RGB is 1 minus the dirt mask, with alpha=1: zero dirt exports opaque white if drawn as an ordinary opaque material. Its source program state is (0x4183,0x7f), but conversion inherited the opaque donor (0x180,0x7f). This is consistent with the pale rectangle reported under the bunker openings.

A narrowly scoped adapter restores the authored state for this one translated entry: eight DX10 and four DX11 main programs. Shader code, bindings, program keys, depth programs and unrelated materials are preserved. DX9 remains native. The exact PC blend-factor interpretation of 0x4183 has not been independently decoded; restoration of the source state is a candidate runtime repair, not a claim that the rectangle has already disappeared. The off-screen preview renderer draws opaquely and cannot validate the blend correction.

Evidence includes bunker-overlay-gpu-proof.json, the original source HLSL, pre-fix previews and generated migration checks in work/ww2/playtest-followup-20261112. A native analysis-provider request was unavailable because its configured Java runtime was missing; no REA/client configuration was changed.

## Buildings: narrowed, unresolved

Three objectives have the same BeachHouse_t02 model within roughly 7-10 metres. Other points include the native house_12_14x8 replacement and a military bunker. The complete nearby-asset ledger is capture-buildings.json. All nine BeachHouse_t02 material texture-slot lists and four military-bunker lists match their source. Close/base previews render textured geometry without nonfinite output. Both house LODs also render consistently from both sides after fixing a texture-cache collision in the temporary multi-LOD diagnostic script. That diagnostic collision was not a game conversion defect and caused no production texture changes.

The reported in-game building textures remain unresolved. Neither these base previews nor matching slot names establish destruction-state, runtime instance override or material-mask correctness. No speculative replacement building, texture repaint or LOD-distance change was applied. Further runtime identification should distinguish the named house from the nearby native replacement and whether the defect precedes damage.

## Kurogane: narrowed, unresolved

The Kurogane uses native BFBC2 vehicle data. Its driver entry has the normal native vehicle input mapping. Seven level spawns reference it; every audited spawn transform matches BF1943. Nearest terrain samples lie within roughly 0.1 metre of their spawn origins. These checks do not establish clearance against nearby objects, actual runtime seat selection, vehicle damage or the runtime input state. Third-person view alone does not prove a bad conversion or that the driver seat is occupied. A follow-up asks which spawn and whether F1 changes the behavior. No physics or camera retuning was applied.

## AA muzzle verification

Installed read-back confirms the source first-person HMG muzzle effect at offset (0,0,1) and the separate third-person Bofors effect at (0,0,0.3). The former is the effect named by BF1943 itself; it is no longer replaced with the native third-person HMG fallback. Source firing/projectile audio/tracer and flak detonation references remain correct. Five effect-root GUIDs and 15 direct emitter/sound dependencies pass. This proves the installed assets referenced, not an observed muzzle flash frame. The unsupported source aircraft-only proximity target filter remains a separate possible cause of unexpectedly nearby flak bursts.

## Validation and installation

148 quick tests pass, six slow checks skipped. New tests cover rig restoration, native animation playback bindings, preservation of existing mesh references, idempotence and scoped material-state restoration. Targeted Ruff checks and git diff --check pass. Original generated files and the preceding installed level/record are backed up. Installation completed with verify: ok. Final installed read-back confirms both flag mesh skeletons, both model animation/tree bindings, exact fresh-converted source skeleton/animation resources, native tree flags/duration and all 12 bunker state records. Capture-level DBX remains byte-identical to the pre-update package. All shader code, keys and unrelated program bytes remain identical. Six animation/skeleton/tree resources were newly included. A second flag build reproduces all ten output files byte-for-byte and cleans its temporary directory. AA reference/dependency checks still pass after installation. Existing unresolved references remain unchanged at five custom and 69 stock.

Final installed level SHA-256: `28f364e90ebee0bb0fab2bebdd9f445a9e31792d53aacbca502c03567b8c38b0`. The game is stopped. Flag hoisting and the bunker overlay require a new runtime playtest; the building and Kurogane symptoms remain open.

## Producer hardening follow-up

See [conversion recurrence prevention](CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md). The repairs are integrated into producers, a single-flag incremental-build skip was corrected, and rebuild_all now ends with a mandatory direct-output fidelity gate. Project regressions pass 153 tests with six slow checks skipped. This infrastructure update does not change the runtime confirmation status of the bunker, flag, building or Kurogane observations.

## Additional user clarification

The Kurogane that failed to drive spawned near the player after capturing an objective. Its exact objective and F1/seat-switch result are still unspecified; investigation should prioritize the post-capture vehicle spawn path and initial seat/input state. The building textures were already malformed before the player shot the building, so destruction is not required to trigger that visual symptom. Both issues remain unresolved.

## Building texture repair follow-up

The pre-damage stretched-texture symptom is now reproduced with the actual installed sampler states. Translated shaders used sampler 1 universally while some native donor sampler-1 states clamp repeating textures. Source per-texture sampler routing and faithful preview binding are implemented, tested and installed for BeachHouse_t02 and the military bunker. See [the sampler repair report and before/after](WAKE_BUILDING_SAMPLERS_2026-11-12.md). The final package changes only the DX10/11 shader databases. Runtime confirmation remains pending; the single Kurogane failure is still unresolved.

## Runtime confirmations (user playtest, 2026-11-12)

Confirmed fixed in game: the bunker dirt overlay (no pale rectangle under the openings), the AA muzzle bursts, the carrier landing-boat release on entry, and the keyboard / mouse button prompts. Still open: the seated-but-misaligned occupants, the Kurogane that would not drive after a capture, the hut's concrete perimeter (fallback base unconfirmed), flag hoisting (not yet recaptured), and the building sampler repair (not yet re-checked in game).

## Evidence folder removed 2026-11-13

`work/ww2/playtest-followup-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
