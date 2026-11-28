# Wake machine-gun post control and exit review (2026-11-12)

> **KB1 (2026-11-28):** current as a record (the input pair repaired, built); exit clearance and the historical trapped-player report are unconfirmed in game. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [../../eras/bf1943-pacific-war.md](../../eras/bf1943-pacific-war.md).

> Origin: project-opfor-bfbc2 `research/WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

The user remembers entering a machine-gun post and being unable to exit in an earlier playthrough. The precise post and current-build reproduction are not yet known. The earlier occupant-pose audit checked animation dependencies; it did not certify control bindings or usable exits.

## Confirmed current defect

The converted tripod .30-cal entry has a null InputConceptDefinition, although its InputMapping is the native gunner mapping. The level also remaps BF1943 window mounts to BFBC2's campaign 30cal_window, whose entry has BOTH InputConceptDefinition and InputMapping null. These are incomplete compared with the playable multiplayer KORD and KORD-window, which use BFBC2VehicleInputConcepts plus BFBC2GunnerInputMapping.

The earlier gunner-input repair supplied the mapping while deliberately retaining the donor concept definition. That left the tripod's campaign-donor null definition untouched. The window mount bypassed the vehicle converter because the level directly substitutes the campaign asset. Both paths therefore needed explicit PC multiplayer setup. The data defect is established; that it caused the historical trapped-player incident remains unproven without reproduction.

## Exit and placement audit

Wake's installed level has eight MG VehicleSpawnEntityData entries: six tripods and two window mounts. All eight spawn transforms match the original BF1943 level exactly. The tripod has three attached exit-point components; the window mount has four. They are not missing or orphaned. Both allow exit in air; their input/exit arrangements were compared with the native multiplayer HMGs. No blanket relocation of guns or exit points was justified.

The native gunner mapping contains ConceptChangeVehicle -> EiaChangeVehicle, along with firing, aim, zoom and seat actions. The earlier saved active keyboard audit associates ConceptChangeVehicle with E. This pass did not change the user's keyboard bindings. An attempted check of the standard Windows Documents/BFBC2/input path did not locate a profile there, so the older saved binding audit should not be treated as a fresh live-profile observation.

Exit-point presence and unchanged authored spawn transforms do not prove collision clearance. Checking all candidates against live Havok collision, including damaged structures and the player's current state, requires runtime observation. This remains open, especially if the affected post can be identified. The surviving native window variant also differs from BF1943's source mount; complete visual/pose/geometry equivalence is not claimed.

## Producer repair and recurrence prevention

The HMG producer now restores the complete input pair from the native multiplayer KORD for both variants. Building hmg30_tripod also emits a level-local 30cal_window override, retaining that asset's existing GUIDs, mesh, weapon, collision, camera and exit graph. The build hook runs from the vehicle build function, so partial and full builds both apply it. No shared native bundle is edited directly.

Only three reference fields change in total: the tripod's concept definition, and the window mount's concept definition and mapping. Binary comparison against an independently edited expected partition proves that every other field remains unchanged. Applying the repair again is byte-identical.

The mandatory fidelity gate now rejects either variant with missing/wrong input references or without an enabled exit reachable through the vehicle component graph. Three new tests cover complete input repair with unrelated bytes preserved, rejecting a null-input campaign donor, idempotence, and rejecting orphan exit candidates. The complete project quick suite passes 165 tests, with zero failures and six slow checks skipped. Targeted syntax/import/undefined-name lint passes. Earlier water/shader, AA, flags, atlas and soldier-pose fidelity checks still pass.

Backups, source/native XML, eight spawn records, placement proofs, tests, producer/rebuild proofs and installation evidence are in `work/ww2/mg-exit-audit-20261112`. Installation/read-back results are appended when complete. Runtime testing should include entering, aiming, firing, stopping fire and exiting both a tripod and window mount using the user's exit/use key. Passing asset checks is not a substitute for that test.


## Completed rebuild/install

The clean isolated HMG build reproduces both repaired output partitions byte-for-byte. The normal installer completed with `verify: ok`. Independent streaming hashes across every installed level entry confirm that exactly `30cal_tripod.dbx` and `30cal_window.dbx` changed, with no additions/removals and all other 4,848 entries identical. Read-back passes the complete-input and attached-exit gate and equals the producer files. Prior soldier, flag, shader/texture, AA/effect, water/terrain and other vehicle assets remain intact. The game remains stopped; the reported historical trap is not yet reproduced or confirmed resolved in-game.

Final level SHA-256: `b2dce9f05471195901278841128b9b8e9a94e464f77e45fcad0f34bd45575c92`.

## Evidence folder removed 2026-11-13

`work/ww2/mg-exit-audit-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
