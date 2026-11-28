# BF1943 hut concrete source recheck — 2026-11-12

> **KB1 (2026-11-28):** current: the t02 StoneGround target is referenced but defined in no shipped bundle. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The requested BeachHouse_t02 StoneGround target is not present in the available original BF1943 XBLA release. This is an unresolved shipped reference; it is not evidence that extraction lost the asset, and its relationship to the reported floor gap remains unproven.

## Search coverage

- Inspected all 85 original extracted FbRB bundles, including levels/levels-common, all level bundles, async bundles and build_overlay.
- Independently read the three bundles that the production Source reader normally skips because their payload/layout violates its strict convention. Their directory entries and DBX payloads were inspected without weakening that production reader. All DBX copies in the complete search parsed successfully.
- Searched 9,211 DBX copies, preserving duplicate partitions across bundles instead of searching only Source.entries' first copy. Searched both the complete asset path and target GUID, including occurrences under other partition names.
- Verified every one of the 85 extracted bundles byte-for-byte by SHA256 against the file read directly from the original STFS package. None is missing or different.
- Checked another 170 bundles across the two Xenia game copies. 168 match original bundle hashes; only their two main-menu bundles differ. Those modified bundles contain neither the target name nor target GUID.
- The other 1,055 bundles found under work/sp01-comparison/host are BFBC2 comparison data, not another BF1943 source release. The additional work/ui/mod bundle is generated menu work.

## Exact result

Target partition: `objects/architecture/beach/beachhouse_t02/stoneground/stoneground`.

Target GUID: `15ec2cd2-5631-4cba-bfbe-5f0ab431db24`.

Both appear only as references in the BeachHouse_t02 blueprint, in four level bundles: Guadalcanal, Iwo Jima, Wake Island and Wake tutorial. No partition or instance defines the target GUID. There is no t02 StoneGround mesh/collision resource under that path either.

BeachHouse_t01 does have its StoneGround blueprint, mesh, collision and associated resources, in each of those four level bundles. That is the explicitly documented fallback used by the current candidate; it is not a recovered t02 asset.

## Interpretation and correction

The initial wording, "original asset missing", was too strong: we have a source reference naming an asset, not proof that an authored asset ever shipped. A stale reference or a variant excluded during cooking is plausible, but the reason cannot be established from this inventory alone. Object-set definitions can contain alternatives; an unresolved optional branch does not prove that it contributed physical ground in the original game.

The current concrete fallback remains a provisional repair. It should not be treated as proof of the floor-gap cause, a complete t02 foundation, or a verified restoration. Correct source/native variant selection and the exact affected placement still need confirmation. No converter or installed game files were changed during this recheck.

## Evidence

Artifacts: `work/ww2/occupant-concrete-fix-20261112/source-recheck/` contains `bundle-audit.json`, `other-game-copies.json`, both search scripts and XML snapshots of the four referencing blueprints.

Original STFS package SHA256: `36f96e27f65c10fb227eaf96e887887d4bcb983ee9e964e447339e19b5bb6550`.

## Evidence folder removed 2026-11-13

`work/ww2/occupant-concrete-fix-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
