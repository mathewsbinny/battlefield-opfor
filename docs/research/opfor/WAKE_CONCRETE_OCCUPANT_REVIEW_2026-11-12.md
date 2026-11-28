# Wake concrete perimeter and occupant-height investigation — 2026-11-12

> **KB1 (2026-11-28):** current as a record: the t01 base is a provisional fallback and occupant height is open. Its Kurogane reasoning predates the Kurogane built from BF1943's data (2026-11-13). The address 0x7CE330 (a client entry-component function) and 0x403970 were rechecked against DC0 on 2026-11-28. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The user identified Kurogane and landing-craft occupants as seated/crouched but floating too high. The missing hut floor is the concrete perimeter around the central wooden floor, and the player falls through it.

## Installed concrete candidate

The imported extended BeachHouse_t02 referenced a StoneGround blueprint absent from the available BF1943 inventory. The converter previously omitted that physical child. The t01 family has an authored StoneGround mesh and collision asset. The converter now explicitly uses that same-family base when the original t02 base is unavailable, retaining the original child GUID, placement and object-set membership. An available authored t02 base takes priority.

This is a documented fallback, not a reconstructed original t02 base. The t01 footprint covers the shared front portion, approximately 14.02 × 10.36 m; the extended t02 building reaches farther back. Runtime coverage, selection, visual fit and walkability remain unverified. Four imported t02 placements can use the repaired blueprint. Thirteen other hut placements use a native House12 replacement and were not changed by this repair. The user's exact affected hut has not been matched to a placement.

The converter also now resolves already-built dependencies during partial object rebuilds. An isolated first replay had dropped four unrelated children because it could not see the other producer outputs. That replay was rejected. The corrected replay added only the concrete child and its object-set link, with no removed instances or changes to other instances.

The concrete shader was added to source sampler-state restoration. A mandatory fidelity check requires the child, its object-set membership, referenced blueprint, mesh, vertex resource and collision resource. Two regression tests cover explicit fallback/idempotence/preservation and preference for the original base when available.

## Verification and installation

- Quick checks: 169 passed, 0 failed, 6 slow checks skipped.
- Installer finished with `verify: ok`.
- Independent installed-package readback validated the concrete dependency chain and source sampler states for DX10 and DX11.
- Compared with the preceding installed build: only the hut blueprint and the DX10/DX11 shader databases changed; 4,847 entries were unchanged; no entries added or removed. The concrete resource dependencies were already present.
- Installed level SHA256: `2ac430ac9288ab2f7190dc1dfcd2241056b8d3b75affea694693fc9abe16c99b`.
- Artifacts: `work/ww2/occupant-concrete-fix-20261112/{concrete-proof,installed-verification,fidelity}.json`, `tests.log`, `install.log`.

## Occupant height — unresolved

No blanket seat or soldier height correction was installed. Native Kurogane already uses native DICE vehicle/driver data, whereas the landing craft uses a native compiled donor graph with source clips and offsets. Their common symptom does not prove that both need the same numeric correction.

Local engine analysis succeeded with an installed Java 26.0.2 runtime using a process-only JAVA_HOME; no system or REA configuration was changed. In the inspected executable (SHA256 `c603f686b2ea9cc7ec84e8548fddf3b2e8e0be5a62f3f4860148e543906b0162`), the PlayerEntry schema puts SoldierOffset at 0x80 and AnimationOffset at 0x90. Function 0x7ce330 reads AnimationOffset and passes it through 0x403970, which rotates the vector using the entry orientation without adding the matrix translation. This establishes one native operation, not the full final skinning/root-motion equation. See `seat-vfuncs.c`, `seat-more.c` and `seat-soldier.c`.

A controlled comparison fixture replaces only the US Assault third-person body with native NAM body data and clears custom hidable parts, preserving the soldier animation controller, seat data, weapons, cameras and physics. It is a diagnostic, not a fidelity repair. The comparison must use the same F1 Kurogane driver seat: native-body alignment would implicate custom skinning/body conventions; both bodies high would point toward a shared soldier/entry/animation path. The normal installed package retains the WW2 body.

## Required playtest

Walk over the formerly missing concrete perimeter, especially the rear extension, and check its visual fit. Test Kurogane and landing-craft occupants in identified seats. Occupant-height correction remains pending a controlled runtime comparison; the concrete candidate remains pending runtime fit and collision confirmation.

The diagnostic is now packed separately as `work/ww2/occupant-concrete-fix-20261112/native-body-diagnostic-level-00.fbrb` (SHA256 `7d375fe85beb08925a54d6f1c648fd0b1d90bdede6b11f67467dd52264345568`). Readback confirms exactly one changed entry, US Assault. Field comparison against the actual installed kit confirms only Meshes3p and HidableMeshParts differ, and the one new mesh reference/GUID resolves in the loaded nam_common bundle. It has not been installed. Evidence is `native-body-diagnostic-proof.json`; the concrete repair remains the currently installed build.

Follow-up source recheck: all 85 original bundles were verified against the STFS package, and 9,211 DBX copies were searched including normally skipped bundles. The t02 StoneGround GUID is referenced but never defined. This is an unresolved shipped reference, possibly an unused variant, not demonstrated extraction loss or a proven cause of the player's floor gap. See [the source recheck](WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md). The t01 fallback remains provisional.

## Evidence folder removed 2026-11-13

`work/ww2/occupant-concrete-fix-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
