# Wake vehicle occupant pose investigation - 2026-11-12

> **KB1 (2026-11-28):** current as a record (the eye joints and eye mask repaired, built); the symptom was clarified the same day as seated but misaligned ([WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md](WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md)), still open. The Kurogane is built from BF1943's data since 2026-11-13. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23).

> Origin: project-opfor-bfbc2 `research/WAKE_VEHICLE_SEATED_POSE_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The player reports a standing soldier on boats, Willys and Kurogane in third person. Other seats are suspected; aircraft and tanks are unconfirmed. This is a runtime symptom, and no post-repair game frame has yet been observed.

## Findings

The driver/gunner seat trees are present. A recursive staged/native dependency walk covers 52 partitions, with all required animation/tree resources present. The sole missing partition in that walk is the existing native Ske01 LOD-settings reference. Direct trees, animation lists and rig bindings were inspected; this does not prove that the engine activates a seat tree at runtime. The native Kurogane uses its shipped driver, gunner and Humvee passenger trees; the Willys uses native Willys trees. The landing craft uses the converted BF1943 driver pose on a native compiled PBR tree and the source-referenced Sherman gunner tree.

Three landing-craft infantry passenger entries have null animation trees in BF1943 itself. Their standing/free-weapon behavior must not be mistaken for a missing conversion. These entries and all seat offsets/transforms are preserved.

Two shared soldier setup problems were found:

* `kits.body_parts` searched the campaign XML from the first KitJoints reference. On the actual campaign donor, that first reference is null in the first-person tree. The following regex therefore captured its empty StaticJoints list, discarding the third-person tree's seven eye-related joint translations. This is a confirmed producer defect affecting all eight generated kits.
* The kits retain a StaticPoseInfluenceMap reference to `Characters/InfluenceMaps/EyePose`, absent from both inspected source inventories. DICE's campaign and Vietnam kits also contain this dangling reference, so its presence alone is not evidence that conversion causes the reported standing pose. The engine's behavior for a missing mask has not been established.

The custom kit-joint tree's influence map is restricted to kit joints; the inspected tree does not deliberately apply its standing skeleton pose to hips or legs. The shared third-person soldier tree uses the same native Ske01 skeleton as the seat trees.

## Producer corrections

The producer now selects the third-person SoldierAnimationTreeData explicitly and preserves that donor's eye-joint list. It resolves the shipped native `Characters/InfluenceMaps/Eyes` map by its actual GUID and verifies the native Ske01 rig plus exactly six active eyelid/eyeball bones. This is an available eye-only mask, not a reconstruction of the missing EyePose asset; equivalent behavior of the missing original is not claimed. The full-body static pose remains the converted source pose, with its original kit-joint tree. First-person static-pose fields remain null.

The producer validates the emitted mask and donor joint list, and the mandatory final fidelity gate checks all eight kits against their campaign donors. Tests cover first/third-person selection, ambiguous/missing tree rejection, preserving actual third-person joints, rejecting masks affecting the hips, and refusing a dangling mask or changed joint list. The original generated kits and preceding installed bundle/record are backed up under `work/ww2/seat-pose-review-20261112`.

These changes correct asset setup and provide a candidate for the observed occupant issue. They are **not a confirmed runtime fix**. The next playtest should check Willys/Kurogane driver (F1), front passenger and gunner separately, plus landing-craft driver and gunners. A gunner may correctly stand at the mounted weapon, and source-authored infantry passengers need not use a seated driving pose. If the driving pose remains wrong, the next step is to isolate custom soldier setup versus seat-tree activation, rather than lowering all seats to hide a standing animation.

## Verification

Generated semantic comparison: exactly eight kit files changed; differences are restricted to StaticPoseInfluenceMap and StaticJoints. Seat/vehicle data, body meshes, loadouts and animation references are unchanged. All eight kits pass source-donor checks and the complete fidelity gate, including the previous water, building-sampler, flag, AA and emitter-atlas checks. Installation/read-back results follow below when complete.

Evidence: `work/ww2/seat-pose-review-20261112/seat-trees.json`, `dependencies.json`, `producer-diff.json`, `fidelity.json`, `replay-proof.json`, `tests.log`, `install.log` and `installed-verification.json`.

### Completed installation

The normal installer completed with `verify: ok`. Independent streaming hashes of every level-bundle entry confirm exactly the eight intended kit partitions changed; all 4,842 other entries are identical, with no added or removed entries. Thus the previously installed shader, texture, AA/effect, water, flag, terrain and vehicle data remain intact. Read-back of the eight installed kits passes the donor-joint and resolved-mask checks. Custom unresolved references fell from five to four; the 69 existing stock unresolved references remain.

All eight kits were built twice into separate destinations and reproduced byte-for-byte. The project quick suite passes 162 tests with zero failures and six slow checks skipped. Targeted syntax/import/undefined-name lint and `git diff --check` pass. The game remains stopped; runtime occupant-pose confirmation is outstanding.

Installed level SHA-256: `93a3b6814f57e3d9d4dbcf0d1856145e19ac40934990406d24adc2c4c7c48254`.

## Evidence folder removed 2026-11-13

`work/ww2/seat-pose-review-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
