# Wake follow-up: visibility, PC bindings and carrier release - 2026-11-11

> **KB1 (2026-11-28):** partly stale. The visibility-palette fix (C3) and the view distances stand. The cradle release on entry is superseded: the LCVP launches on the throttle as in BF1943 since 2026-11-15 (OPFOR's DLL). The Willys wheel follow-up is C12. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the Wake defect ledger](../../engine/rendering-ported-content.md).

> **KB3 (2026-11-28):** the throttle release is OPFOR DLL code; a battlefield-opfor card carries it to the host
> (review decision PAC-SYSTEMS). Current truth: [the Wake defect ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_FOLLOWUP_FIXES_2026-11-11.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Rebuilt and installed into this project's `game` copy. Final values and hashes were read back from the installed bundles. The game was not launched. Artifacts: `work/ww2/wake-followup-20261111`.

## Requested view distances

Wake sunny_day ViewDistance increases 5,000 -> 10,000 and WorldViewDistance 6,000 -> 20,000, matching the largest values in the ten-map base-game comparison. Only those two fields change. The producer hook is `wake_level.wake_view_distances`; other map weather states, transparency fades, LOD scales and shadow settings are preserved. These renderer settings do not eliminate per-asset culling or establish a measured 20-km visibility range.

## Confirmed disappearing-object shader defect

BF1943 uses `boneMatrices` / `boneVectors` for two different roles: actual per-part transform matrices and vector palettes whose `.x` is a visibility flag. The kind9 compatibility path in `xenos_hlsl._Emitter.const` incorrectly replaced the first three relative rows for either type with world-matrix rows. Lamppost source VS613 explicitly tests a vector palette flag separately from its world transform. The substituted test depended on worldMatrix[0].x: rotating a placed object could hide it or its parts.

The substitution now applies only to matrix_rows/matrix_columns CTAB constants. Vector visibility lookups stay on the engine palette. The source wiring audit identifies 87 unique vertex shaders, 65 material entries and 18 reusable mesh assets affected. Families include lampposts, corrugated metal fence, beachhouse_t02, industrial vehicle shed, com_bridge_t07, antennas and vegetation. This count is not a count of placed objects or individually playtested repairs. A complete list is in `willys-poles/visibility-palette-affected.json`.

GPU regressions cover visible and hidden flags at identity, 90-degree and 180-degree rotations for both palette names; a separate matrix case verifies that the earlier genuine transform adaptation remains. All 12 asset-accuracy tests pass. Rebuilt source databases retain identical program IDs, keys and pixel shader bytecode. Only vertex bytecode changes: 2,128 program records on Dx10 and 1,392 on Dx11.

The off-screen preview previously used identity transforms and matrix palettes even for static visibility flags, masking this defect. It now supplies a static visibility palette and supports `--yaw` for static kinds0/9. The before/after proof at 180 degrees uses the same camera, lighting, geometry and textures: the beach house, lamp post and fence are absent with the old database and present with the rebuilt one. Articulated vehicle yaw previews are refused until their separate pose semantics are validated.

Old shader, 180-degree instances (`<opfor>/work/ww2/wake-followup-20261111/rotated-before.png`)

Corrected shader, same instances (`<opfor>/work/ww2/wake-followup-20261111/rotated-after.png`)

## Keyboard/mouse seat-change prompts

The actual saved land/air profiles under redirected Documents had a pad-only ConceptNextPosition action (`IDB_Rdown`), explaining R DOWN / empty CHANGE POSITION even though the game log confirms prompts=pc. The asset references alone were insufficient to find this because the saved profiles override their defaults.

Added an F11 PC seat-cycle binding to land/air only. F1-F6 direct-seat bindings, E exit, C camera, existing mouse axes/fire, W throttle and S brake were preserved. All 159 existing action instances compare unchanged; infantry/shared profiles remain byte-identical. F7 was initially selected but caught during the native hotkey audit (OPFOR already uses F6-F8 for aiming); only the two new repair-created actions were migrated to F11 before completion. Original and intermediate backups are preserved. No DLL changes were needed.

`vehicle_input_profile.py` provides a checked, idempotent repair, and `controller/make_pad_bindings.py` calls it so a later controller rebuild does not recreate the pad-only gap. Existing custom PC cycle choices win; conflicting keys and reserved F6-F10 are refused. Nine isolated-profile regressions pass. F11 applies to land/air contexts; passenger contexts retain the existing F1-F6 behavior. Actual prompt rendering and cycling require a restarted-game check.

## Confirmed carrier-cradle destruction defect

Native x86 evidence: ServerStaticModelEntity event handler 0x714C90 recognizes Destroy hash 0xEFA23F67 and calls 0x70F400. That routine calls predicate 0x7A7EF0, which reads the final HealthStates entry and compares its Health against float 100000 at 0x1423798. At0x7A7F49, JB takes the below-threshold path; otherwise the predicate returns true. Destroy skips such parts at 0x70F528. The original BF1943 cradle uses exactly 100000, which the PC implementation treats as indestructible even for this scripted Destroy event.

`bf1943_objects.carrier_cradle_destructible` reduces only that cradle's final shell Health from 100000 to 99999. The zero/dead state, mesh, collision and all other fields remain unchanged. Generated data and producer are updated; three targeted tests cover typed numeric data, scope and idempotence. The existing OnPlayerEnter -> relay -> Destroy connection remains. This corrects a confirmed blocker; release is still on entry rather than restored BF1943 throttle-triggered release, and actual drop behavior must be playtested. The earlier no-sleep mitigation is not the identified root cause. Native assembly, PE fingerprint and findings are in carrier-cradle-native-evidence.txt and carrier-cradle-native-ledger.json. REA decompilation was unavailable due to its JDK/provider configuration; the static conclusion uses the installed executable's disassembled instructions.

## Remaining reported issues

The user locates the defects near the airfield and the island leg facing the US carrier, including beach black patches. The confirmed visibility fix directly covers several reported object families, but does not establish that every bunker detail or beach patch is resolved. The inspected195 placements of the building/fence/pole/bunker families have no non-null instance material overrides. Base-texture previews alone were not sufficient; the rotation proof demonstrates why.

Willys wheel metadata is preserved across all four source LODs; wheel health names, transforms, masks and steering values match source/native M151 practice. Its source shaders are kind1, so the kind9 visibility fix does not affect its wheel shaders. The exact wheel symptom (texture, position, or steering/rotation) remains to be identified, and no speculative wheel retuning was applied. Carrier release, actual PC hints/controls, remaining bunker surfaces and beach patches still need runtime observations.

## Validation / installation

Final project quick checks: 127 passed, 0 failed, 6 skipped. Final profile checks: 9 passed. Asset accuracy:12 passed. Full toolkit quick checks: 64/64 passed, including whole-toolkit Ruff and strict mypy. Normal installer verification passed; 299/299 drawn meshes are covered on Dx9/10/11, no needed texture was found nowhere, and four model groups / 29 member objects match their collision data. A focused post-install audit checks45 parts across7 repaired mesh assets at all declared LODs: 45/45 pass. The installed rotated preview is pixel-identical to the successful rebuilt-database preview. Pre-install file copies and hashes are in pre-install-files.json / before-install; shader producer copies are in before-translation; saved player-profile backups are separate.


Installed level SHA-256: `258a05dfffc30b487c18fd5bad603ebb26d8b42f91ac668e3aec5bff4cfcbdfa`. `post-install-verification.json` confirms ViewDistance 10000  / WorldViewDistance 20000, cradle shell Health 99999, final profile hashes and IDK_F11. Program IDs and keys are unchanged, with zero changed pixel programs and zero added/removed programs in both installed Dx10/11 databases.

Next playtest: use F11 tocycle seats (F1-F6 direct), enter a carrier landing craft to test release, inspect the airfield lamps/fence/buildings from several angles, and revisit bunker details and beach patches. The Willys wheel symptom remains open pending position/texture/animation detail.

## Subsequent Willys texture follow-up

The user clarified that the wheel issue concerns texture appearance. A close-up isolated shared vehicle decals overlaying the four road-wheel metal rims. A scoped wheel-part mask now removes that overlay while preserving the original texture artwork, tire material and body markings. It has been rebuilt and installed; 129 project tests pass (zero failed, six skipped), and the installed bundle read-back confirms the previous view-distance and cradle fixes remain present. The earlier wheel-status paragraphs and level hash above describe the preceding build.

Current installed level SHA-256: `78035b599debdcabe73f9608a420d7483d25b0b64591697f306c76dac4b60064`.

See [Willys wheel texture investigation, before/after and validation](WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md). Runtime confirmation of the wheels, carrier release, keyboard/mouse hints and remaining beach/bunker defects is still pending.

## Subsequent terrain colour investigation

See [terrain colour, lighting and coastal-patch investigation](WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md). Installed source-derived ground aliases protected from optional weathering, packed-concrete base colour reconstruction, and a common outdoor-light scale that corrects the previous relative amplification of bottom light. 133 project tests pass; installed bundle read-back passes. Current installed level SHA-256: `1badb487b984d8b549e3f0ac044fdca2a8f49df679de8e975f72f5e8fde91039`. The preceding hashes above describe earlier builds. Remaining coastal black patches and full BF1943 procedural terrain colour equivalence are not claimed fixed.

## Evidence folder removed 2026-11-13

`work/ww2/wake-followup-20261111` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
