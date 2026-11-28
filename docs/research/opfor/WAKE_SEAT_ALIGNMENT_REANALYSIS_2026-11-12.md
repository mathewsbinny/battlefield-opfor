# Vehicle seat alignment reanalysis (2026-11-12)

> **KB1 (2026-11-28):** partly stale: the "native Kurogane" rows predate the Kurogane built from BF1943's data (2026-11-13). Occupant alignment is still open. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

## The symptom is clarified

The user confirms that occupants are **seated/crouched but misaligned**, rather than simply remaining upright. This points toward the spatial fit of an active pose: seat anchor, animation-root convention, entry/animation offsets, pose blend or donor clip fit. It is not evidence that the current driver clip is absent or literally a standing animation. The exact current vehicle, seat and error direction remain requested. No speculative offsets or clips were changed by this audit.

The earlier repair restored a discarded third-person eye-joint list and resolved the absent eye-mask reference. These were actual data/setup corrections, but they were never runtime proof of correct seat placement. The later dependency audit proved availability and rig bindings; it did not verify the final posed body inside the cockpit. Do not treat either as a confirmed alignment fix.

## New clip-level checks

An offline forward-kinematics evaluation decodes the current clip tracks on native Ske01. The skeleton has the same 147 named bones as the source skeleton. Driver/pilot clip rotations produce bent legs. As an illustration, the decoded Zero/Corsair knee angles at time zero are approximately 106/106 and 112/111 degrees, versus approximately 170/170 in the static standing skeleton pose. Willys and Kurogane driving clips evaluate around 123/132 degrees. These are diagnostic values from the project's existing evaluator, not measurements from the game. It uses rest transforms for absent/identity curve components; it does not reproduce the compiled tree, root-motion extraction, IK, seat transforms or engine animation evaluation.

The stronger source comparison evaluates source clips on the source rig and current clips on the native rig at the same sample. The inspected core bones are Hips, Spine, Head, both thighs, lower legs and feet:

| Clip | Maximum inspected bone-position difference |
| --- | ---: |
| Willys driver | 0.000167 m (about 0.17 mm) |
| Zero pilot | 0 |
| Corsair pilot | 0 |
| Landing-craft driver | 0 |

This makes a gross source-clip corruption or bone-name/order mismatch an unlikely explanation for these particular poses. It does not show the source pose is correctly positioned by the game.

The native Kurogane clip differs from BF1943 by about 1.419 m at the inspected bones in this clip-local diagnostic. Its native entry also changes SoldierOffset and AnimationOffset, while the entry transform remains the same: source offsets are (0,-0.35,0.05) and (0,0.35,-0.05), native offsets (0,-0.3,0) and (0,0,0). The project uses the complete native Kurogane, not a source body with only its driver clip swapped. Root-motion/coordinate conventions and native geometry must be evaluated together. The diagnostic difference is NOT a measured world-space seating error and must not be converted into an arbitrary -1.419 m correction.

## Active seat provenance and limits

| Vehicle/entry | Current setup | Alignment risk / interpretation |
| --- | --- | --- |
| Willys driver | Native Willys tree/clip on converted source vehicle | Clip closely matches source. Check final anchor/blend/root placement, not a blanket clip replacement. |
| Willys passenger/gunner | Native Willys trees, common weapon/IK dependencies | Valid resources do not certify exact hip/hand/foot fit for every blend angle. |
| Native Kurogane driver/gunner | DICE native vehicle and trees | Source-to-native local pose/offset differences are substantial. Use a native-soldier control test before changing native data. |
| Kurogane extra passenger | Native Humvee passenger tree | Generic donor fit should be checked; this entry is not the same source-authoring case as the driver. |
| Landing-craft driver | Native PBR compiled tree clone with source driver/leaning clips | Correct source clips and preserved source offsets, but a source clip on a donor graph still needs actual root/anchor/blend validation. A helm operator need not use a car-style sitting pose. |
| Landing-craft gunners | Source-referenced Sherman gunner tree | This reuse exists in source authoring. Standing/part-crouched mounted-gun behavior alone is not a bug. Check mount and hand fit. |
| Landing-craft infantry | Three source-authored null fixed-pose trees | Free infantry posture should not be mistaken for a missing driving pose. |
| Zero/Corsair pilots | Native Mi-24 passenger compiled-tree clones with source pilot idle | Source pose is preserved; graph origin is still native. Verify cockpit alignment and root/offset application. |
| Tanks | Hidden drivers, exposed native Sherman-style gunner | Source visibility design is intentional. Audit the exposed mount pose independently. |
| Tripod .30 cal | Native KORD-window gunner tree | Genuine pose donor; gun/window-mount fit is not established for the source tripod. Controls are now repaired, but that does not repair pose geometry. |
| Type 95 boat | Native wooden rowboat with Humvee passenger poses | Explicit hull/pose stand-in, generated but absent from the inspected installed Wake configuration. |

The previous audit's missing-animation/GUID checks still matter: no new missing seat clip or rig reference was found. They answer a narrower question than this misalignment report.

## Why an exact cause is not claimed yet

Several rigs and tree paths are reused, but the Willys and pilot clip comparisons argue against simply replacing all of them. A source clip can be valid while being applied in the wrong entry frame or with an inappropriate offset. A donor tree can also carry IK/pose conventions not captured by a list of animation references. The current user report indicates a pose is active, but the actual frame, selected seat, root transform and blend state have not been observed.

The next useful controlled test is one identified F1 driver seat with a stated error direction. Compare the same native vehicle with a native multiplayer soldier and the custom WW2 soldier, then compare a converted vehicle using the same soldier. A problem confined to custom soldiers points toward shared soldier/root setup; a problem confined to one vehicle points toward that seat's anchor/offset/graph. Record hands, hips and feet relative to the steering wheel and seat. Only then adjust the relevant coordinate transform in the producer, with a regression fixture and review of first-person camera/collision effects.

This audit does not install a guessed alignment fix. The current build remains unchanged. Evidence is in `work/ww2/seat-provenance-20261112/{pose-metrics,source-native-pose-comparison,kurogane-anchor-comparison}.json`, with `pose_metrics.py` retained for repetition. See also [the complete donor/omission audit](WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md).

## Evidence folder removed 2026-11-13

`work/ww2/seat-provenance-20261112` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
