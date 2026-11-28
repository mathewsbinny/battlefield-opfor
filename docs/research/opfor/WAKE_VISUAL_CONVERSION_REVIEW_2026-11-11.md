# Wake conversion review: vehicles, boats, aircraft, weapons

> **KB1 (2026-11-28):** current as a record (C1, C2). The shoreline black was seen fixed on 2026-11-12; the carrier-shaped following shadow (C2) has not been re-checked in game. "Dx9 uses native donor shaders" still holds for OPFOR's pipeline, not for battlefield-opfor's install ([rendering-shaders.md](../../engine/rendering-shaders.md)). Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Reviewed 2026-11-11 against the staged install. The reviewed shader, billboard and destruction repairs were subsequently rebuilt and installed with user authorization. The game was not launched or controlled.

## Confirmed shader metadata defect

`wake_translate.translate_db` copied each donor shader's section-3 engine texture table despite compiling a different shader. These tables bind the outdoor shadow texture (id 38, kind 0x40) and reflection cube (id 39, kind 0x42). Their texture slots must agree with the translated bytecode.

In the current Dx11 database, 146 translated pixel shader records differ from their compiled resource declarations:

- 120 bind an engine texture over a live material slot.
- 8 omit a required engine binding.
- 18 retain only unused extra bindings (no demonstrated visual failure).

These mismatches occur across 45 material entries; a material can have multiple shader permutations. The 146 count is not 146 distinct objects. Native donor tables sometimes retain unused bindings; those records were preserved in the prepared repair.

The US carrier's US_E material and the Sherman's main material each have four affected programs. Both contain live texture-slot overwrites. Buildings, shoreline wave planes, and other objects are also affected.

GPU evidence: archived RenderDoc capture `wake_frame14374.rdc`, draw 1848, at black coastline pixels (102,696) and (1789,872). The wave shader declares material resources at t0/t1/t2, while the capture binds a 4096-square shadow map at t0 and a reflection target at t1. This draw writes black over the coastline. Current wake_scroll programs also retain an inappropriate shadow binding. The capture predates the current install, so it demonstrates the failure mechanism, not a post-fix playtest. The bridge and player-following shadow still need runtime verification; neither is independently proven fixed.

Fix: `pcbuild.resource_table_dxbc` derives engine bindings from the compiled RDEF; `wake_translate.resource_table_index` stores and deduplicates the resulting tables. Donor tables remain unchanged. Real ps_4_0 and ps_5_0 compilation regressions cover material t0, relocated engine slots, cube reflection, and optimized-away resources.

## Vehicle and weapon geometry audit

The corrected all-LOD audit follows the level's reference closure: 298 drawn meshes and 3,214 reached partitions. Filtering Vehicles and Weapons yields 774 declared parts on 112 meshes:

- 82 parts: translated shader inputs match the source data.
- 1 part: converted data differs within the audit's tolerance.
- 691 parts: native donor shader path. These are covered, but this audit does not establish BF1943 visual equivalence for them.
- No missing programs, missing declared layouts, FETCH, MISMATCH, LAYOUT, or USAGE failures reported.

The initial audit falsely reported 256 missing programs because it searched colour passes for depth-only parts. Every one has a depth-pass program. It also inspected two orphan M1911 LOD3 parts outside the mesh set's declared LODs. `wake_audit.py` now selects the appropriate pass and only declared LODs.

Native shader use for the Zero, Corsair, Chi-Ha and several other shared vehicles is intentional in `twin_shaders.json`. Weapons are generally excluded from the default translation pass; donor rendering is not evidence that their BF1943 shader semantics were reproduced. Propeller/rotor/glass materials also deliberately retain donor handling because engine parameters/blending differ.

## Texture dependencies

Checked 149 materials on 63 BF1943 vehicle/weapon meshes against staged install manifests and loaded bundle entries, including deletion masks. No missing texture dependencies found in this selection. This establishes availability, not correct UVs, channel meanings, shader behavior, animation, damage states, or appearance.

The earlier tree review found three missing billboard materials and twelve missing billboard textures. The installer fixes now follow standalone TreeMeshSet billboard references and include their texture dependencies.

## Destruction rendering

The earlier crash investigation found missing packed-half instance layouts/programs for destruction edge meshes. Prepared databases add 30/29/19 programs for Dx9/10/11 respectively. Vertex shader math remains unchanged; instance input declarations decode the packed half data. A bazooka destruction retest is still needed to confirm the crash is resolved in game.

## Prepared repair and validation

`work/ww2/visual-repair-20261111` contains isolated repaired databases, twelve extracted billboard textures, before/after SHA-256 hashes, source texture bundle provenance, the preparation script, and detailed audit output. These were initially prepared separately; the authorized installation below has now replaced Wake's level bundle and synchronized the build stage. The same 146 resource records were corrected in both Dx10 and Dx11. All three repaired databases serialize, reparse, and pass ShaderDb.check(). A final check found no remaining resource-table mismatches among translated shaders in either repaired DX10/DX11 database. Original staging hashes were verified before installation; the build stage now contains the installed repair. All twelve extracted textures match their recorded stock-source hashes.

Toolkit validation: 64/64 quick checks passed, including lint, all mypy folders, real shader compilation/rendering regressions, and existing converter tests. Project validation: 104 quick tests passed, 0 failed, 6 skipped (including the new resource-table regression). The corrected real-data all-LOD audit was rerun after its changes.

The rebuild/install is complete. A user-controlled playtest is still required. Check the shoreline and bridge, near/far trees, Sherman and carrier surface shading, both aircraft propellers and damage states, weapon first/third-person views, and hut destruction. Do not interpret static coverage or synthetic shader tests as complete engine fidelity.


## Authorized rebuild and installation completed

Rebuilt Wake's `game/Package/levels/wake_island_s/level-00.fbrb` from the currently installed bundle. Verified the packed result by unpacking it again and hashing every entry before the atomic installation:

- 3 shader databases replaced; 12 billboard textures added.
- All 4,769 other entries retain identical bytes.
- DX10 and DX11 each include the 146 corrected resource tables, plus missing billboard materials and destruction half-instancing programs.
- The normal installer hash record and matching tool markers were updated.
- Existing install staging and generated translation databases were synchronized, so a later install retains these fixes.
- Post-install verification passed: all five Wake bundles open; level registration appears exactly once; description/UI checks pass; 4 model groups and 29 member objects match their physics.

Installed bundle SHA-256: `48caf016b3daf7fad2d09f96b1d88363f6c83fe149de01646a70ce9a7793eafe`.

Pre-install bundle backup: `<opfor>\work\ww2\visual-repair-20261111\install-20261111-115051\before-install\level-00.fbrb`.

Installation record and full verification: `<opfor>\work\ww2\visual-repair-20261111\install-20261111-115051\install-record.json` and `<opfor>\work\ww2\visual-repair-20261111\install-20261111-115051\post-install-verification.txt`.

This is an installation of the reviewed shader/billboard/destruction repair, not a rebuild of every unrelated Pacific War asset. Runtime appearance, bridge/coastline behavior, the player-following shadow, and the bazooka destruction crash still require playtesting. The game remains under the user's control.


## Follow-up: carrier-shaped shadow after the first playtest

The user reports that many visual glitches are resolved, but some black patches and a moving shadow remain; on the carrier its silhouette resembles the carrier. Reviewed the new 89-second recording `Screen Recording 2026-11-11 115738.mp4`. This is evidence of a remaining problem, not proof that shadow caster geometry is wrong.

A second, independent mismatch was found in the shadow receiver calculations:

- The original carrier pixel shader selects a cascade and adds 0.5 to its local XY coordinates. At a cascade's centre, this samples UV (0.5, 0.5).
- Native BFBC2 PC object shaders use three atlas quadrants: cascade 0 at (0.25, 0.25), cascade 1 at (0.75, 0.25), cascade 2 at (0.25, 0.75). Their local coordinate scale includes 255/256 to avoid borders.
- The BF1943 code also computes the normalized cascade centres 1/6, 1/2, 5/6 in the third encoded source component. The previous 2D translation did not use that component. The reference interpreter observed these selector values, plus the outside-cascade sentinel 0, across all 644 shadow-using pixel shaders in the Wake source database (64 randomized inputs each).

The fix is an explicit `Interface(pc_shadow_atlas=True)` compatibility mode, enabled by Wake's converter. It preserves the console material/shadow comparison calculations but maps their lookup coordinates to the native PC atlas. Both depth taps and interpolation weights use the adapted coordinates. The raw console mode remains the default for differential verification. This does not change instruction dimensionality: the [Xenia instruction definitions](https://github.com/xenia-project/xenia/blob/master/src/xenia/gpu/xenos.h) distinguish ordinary 2D fetches from stacked/3D fetches, so the generic decoder was left unchanged.

Validation: GPU renders with a distinct colour in every atlas quadrant select the expected near/middle/far region for all four source swizzles observed in Wake (xyz, yzw, xyw, xzw). Ten asset-accuracy tests pass; toolkit quick checks pass 64/64; project tests pass 104 with 6 skipped. All translated Wake shaders were rebuilt successfully. Strict comparison against the previous generated databases verifies identical program sets, keys, vertex bytecode and vertex input layouts; only pixel shaders that consume the engine shadow texture change. The installed-database update changes 666 pixel shader records in each of Dx10 and Dx11; Dx9 uses native donor shaders and is not part of this update.

Artifacts and logs: `work/ww2/shadow-atlas-repair-20261111`. Runtime confirmation is still required; this is a confirmed coordinate mismatch and a tested conversion correction, not proof that it explains every remaining black patch or shadow artifact.

The shadow-atlas update is now installed. Repacking/unpacking verified all 4,784 entries: only the two intended shader databases differ; all 4,782 other entries retain identical bytes. Build staging is synchronized. Model groups, all Wake bundles and registration checks pass. Installed SHA-256: `42315eecbaa121dbe8ad0e745418e38ee270ee879ca4d070fb30534b37da15bd`. Pre-update bundle backup: `<opfor>\work\ww2\shadow-atlas-repair-20261111\install-20261111-123031\before-install\level-00.fbrb`. Game launching and runtime retesting remain under user control.


## Count of affected assets across both installed updates

Comparing program/shader metadata before and after each update identifies 79 unique mesh assets directly affected. Adding the standalone billboard material/texture owners contributes two additional meshes, for **81 distinct mesh assets** across both updates. There are 157 affected material entries, including standalone billboard entries. Breakdown: 21 vegetation meshes, 23 beach-object meshes, 11 architecture meshes, 8 vehicle meshes, 5 debris/mesh-particle meshes, 5 edge-model meshes, 4 general-object meshes, 2 street-object meshes and 2 gameplay meshes. This counts reusable mesh assets, not world placements or visually verified outcomes. Detailed names and before/after counts: `work/ww2/visual-repair-20261111/affected-assets-count.json`.


## Follow-up: effects, weapon audio, vehicles and PC prompts

The next rebuild is installed and verified. See [Effects, weapons and vehicles review](EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md) for confirmed audio graph and particle dependency repairs, the PC fighter camera and prompt changes, AA arming compatibility, the explicitly unproven landing boat mitigation, texture audit evidence and remaining runtime checks.


## Subsequent installed follow-up

See [Wake follow-up fixes](WAKE_FOLLOWUP_FIXES_2026-11-11.md): the requested maximum view distances are now installed, the static visibility-palette bug has been corrected, the carrier-cradle indestructibility threshold is fixed, and saved vehicle profiles now provide F11 seat cycling. Earlier values/statuses in this report describe the preceding snapshot. Runtime and Willys-specific uncertainties are recorded in the follow-up.

## Evidence folders removed 2026-11-13

`work/ww2/visual-repair-20261111`, `work/ww2/shadow-atlas-repair-20261111` were deleted on 2026-11-13 to free disk space (the user's call). They held diagnostic copies, renders and backups only; no build step or tool reads them, and the findings above are the record. The paths and hashes above are historical.
