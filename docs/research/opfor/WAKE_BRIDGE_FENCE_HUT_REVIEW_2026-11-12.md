# Wake bridge, corrugated fence and hut-floor follow-up (2026-11-12)

> **KB1 (2026-11-28):** current as a record (C5, built). The hut floor is followed up in [WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md](WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md) (a t01 fallback, unconfirmed). Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

## Playtest report and status

The user reports the bridge itself becoming dark/opaque while approaching or running over it, malformed corrugated fences near the radio tower, and missing floors in waterfront stilt huts. They clarify that the floor problem is the concrete perimeter around a central wooden floor, and that the player falls through it. This is a collision/asset problem in addition to rendering. The particular hut family is not yet identified; a question distinguishes the small rectangular hut from the larger extended/L-shaped one.

A demonstrated texture-sampling defect is repaired in the producers and installed for the bridge, fence and stilt-foundation materials. The camera-dependent bridge opacity symptom still requires runtime confirmation. The missing concrete perimeter is **not declared fixed** by this shader repair.

## Confirmed sampler defects

The bridge and corrugated fence retained native donor sampler states rather than BF1943's distinct per-texture states. The source separates point/clamped lookups, anisotropic/clamped lookups and repeating surface textures. Sampling everything through the donor's sampler 1 can extend edge pixels over a surface instead of repeating its texture.

The previously audited building sampler scope already matched BeachHouse_t02's stilt foundations, but the targeted migration and fidelity check only looked in Wake's source shader database. Three foundation material definitions exist in Iwo Jima's database instead. The installed migration missed them. The clean translator's foreign-entry path already applies the scope, but the old installed migration and gate did not establish that coverage.

The sampler scope now also covers COM_Bridge_t07, Metal_Fence_01 and BeachHouse_t01/PoleGround. A new coverage helper searches Wake first and other source level databases for remaining audited names, failing on uncovered names. The final fidelity gate validates the source descriptors from both databases, rather than skipping absent Wake definitions. Two new tests verify the added scope, foreign floor coverage, Wake priority and failure on a coverage gap.

The rebuilt databases validate 25 materials: 22 defined in Wake and three in Iwo Jima. They preserve program keys, vertex shader bytecode, unrelated code and material parameters. Changes affect 168 DX10 and 84 DX11 pixel-program records. DX9 is unchanged. Unsupported sampler encodings still fail instead of being guessed. Material render-state differences were recorded but not blindly copied or decoded from their raw flag values.

## Render and GPU evidence

The diagnostic preview uses actual installed/prepared sampler descriptors. Before/after renders show the fence's corrugated sheet texture and bridge's stone support textures restored from stretched dark bands. These are controlled off-screen renders, not live game screenshots. They do not simulate the exact player-dependent bridge state or prove a physics fix.

Before (`<opfor>/work/ww2/bridge-fence-hut-20261112/before.png`)

After (`<opfor>/work/ww2/bridge-fence-hut-20261112/after.png`)

Four 64-sample differential fixtures compare the translated GPU shader with source Xenos execution, using out-of-range UVs and the source sampler addressing. Old addressing mismatches are 17/64 for bridge stone, 18/64 for bridge wood, 64/64 for corrugated sheet and 22/64 for the foreign floor planks. Correct addressing gives zero mismatches in all 256 samples, with finite output.

## Concrete-floor investigation: unresolved

The main BeachHouse_t02 and PoleGround references remain enabled and their geometry is present. Fresh source conversion reproduces both main-house LODs and the foundation LOD exactly. Independent decoded comparisons across 15 mesh parts establish exact triangle indices and vertex positions. The main mesh's low floor-like geometry is in its `ruin` part; the inspected source and PC ruin health states retain the same mesh name and health. These checks do not establish that the engine activates its collision/render state correctly at runtime.

The larger hut also references `objects/architecture/beach/beachhouse_t02/stoneground/stoneground/15ec2cd2-5631-4cba-bfbe-5f0ab431db24`. Its converter report records dropping that child because the target asset cannot be resolved. Searching all 6,502 DBX partitions in the source set finds that GUID only at the referring hut, with no defining partition. Only the t01 StoneGround asset is present. The native inventory also has the concrete base under House_12_14x8, used by the smaller-hut replacement.

This unresolved child is a concrete lead, not proof that it causes the reported gap: the affected hut family and runtime object-set selection are still unknown. The available source t01 base has bounds about 14.02 x 10.36 metres, while the t02 main hut extends roughly 17.68 metres along its long axis. Substituting the smaller base wholesale would not establish correct fit or restore missing source geometry faithfully. No such substitution, synthetic collision slab, seat/structure relocation or speculative health change was installed.

A placement audit records 17 small/large hut reference instances. The next step is to identify the affected hut, then inspect its selected concrete-base object set and collision. If it is a small rectangular hut, follow the native House_12_14x8/StoneGround path. If it is the extended imported hut, follow the missing t02 base and distinguish an unused legacy reference from an intended missing component. The bridge opacity issue also needs another moving-camera playtest after the demonstrated sampler repair.

## Verification and installation

The quick suite passes 167 tests, zero failures, six slow checks skipped. The complete fidelity gate and targeted syntax/import/undefined-name lint pass. The user chose to exit the game themselves; no game process was terminated. Installation began only after the process was absent and validation passed. Normal installer verification succeeds.

Independent streaming hashes confirm only the DX10 and DX11 shader databases changed in the level bundle, with all 4,848 other entries byte-identical and no additions/removals. Read-back checks the source sampler states for all 25 materials against both source databases and verifies all existing program keys and vertex bytecode are retained. Backups of generated shader databases, wiring, and the prior installed level/record are under the evidence directory. The game remains stopped.

Installed level SHA-256: `133ac66b24daee6ba45d4a9ed5972d5c4b061adb511fda30620c45780dd85377`.

Evidence directory: `work/ww2/bridge-fence-hut-20261112`, including `states-samplers.json`, `sampler-rebuild.json`, `sampler-gpu-proof.json`, preview PNGs/logs, source/PC hut XML, `hut-geometry-proof.json`, `hut-vertex-proof.json`, `hut-floor-health.json`, `hut-placements.json`, `concrete-base-search.json`, `fidelity.json`, `tests.log`, `install.log` and `installed-verification.json`. Repeatable build/proof/read-back scripts are included there.

## Evidence folder removed 2026-11-13

`work/ww2/bridge-fence-hut-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
