# AA effects and recoil fidelity - 2026-11-11

> **KB1 (2026-11-28):** current as a record (built 2026-11-12). The aircraft-only proximity list and the two emitter fields are still unsupported. Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Compared BF1943's Bofors gun/firing data, current generated/installed data and native PC gun data. Source/native/installed XML evidence and numeric comparisons are in work/ww2/aa-water-weathering-20261111/aa.

## Corrections

- The generic converter deliberately selects PC donor recoil when it moves flat source fields into native FireLogic.Recoil. That erased BF1943's camera roll range (-1..1), FOV kick (0.2..0.2) and RecoilFollowsDispersion=false, replacing them with zero kick and true. source_bofors_firing restores the nine source recoil fields inside the native nested schema. Only the Bofors producer opts in; other weapons' recoil conventions are unchanged. This restores camera recoil, not a new physical barrel animation.
- Source FireSoundEffect and TrailEffect were replaced with PC donors because two required effect roots were not ported. They are sound-named EffectAsset graphs, not SoundTemplates. The source fire graph contains two audio entities. The source projectile graph contains a cannon tracer, glow-sprite tracer and projectile audio. Both roots are now explicit bf1943_fx.EFFECTS entries. The Bofors adapter restores their original source GUID references after checking both dependencies are built. Missing dependencies fail closed.
- Final bundle verification exposed an additional installer defect: its old compatibility table replaced an already converted first-person source HMG flash with a native third-person flash. The installer now retains the built source HMG and two built cannon muzzle roots, validates their effect-root type, and keeps native fallback behavior when a source root is unavailable. The atlas is rebuilt for the newly reachable source emitters. Source muzzle references are: first-person HMG flash at offset (0,0,1), third-person Bofors flash at offset (0,0,0.3). The flak detonation effect remains separate. No unsupported assumption that every muzzle burst was caused by a wrong effect reference was used.

## Preserved and remaining differences

Source fire rate 150/min, speed 500 m/s, fuse 0.59 +/-0.1 seconds, zero gravity, vehicle proximity radius 12 and activation delay 0.05 are preserved. The previous compatibility correction TimeToArmExplosion=0.2 remains. Vehicle WeaponComponent ImpulseStrength=2500, camera impulse settings, body transforms and rotation settings were already retained; no physical recoil retuning was justified.

A raw comparison finds 304 common numeric fields exact in the gun partition, 99 in the firing partition, 123/88/118 in the three flak emitter templates and 23 in the detonation root. The sole differing common numeric field is TimeToArmExplosion (source 0, PC compatibility value 0.2). This is a bounded check of common fields, not proof that source-only omitted fields are supported.

Two source emitter fields remain unsupported in the matching PC schema: ClipScaleAlphaThreshold is 0.005 on all three flak emitters and 0.03 on the Bofors flame/initflash; OnCollisionSpeedThreshold is zero on those five. AlphaAsColorBlendFactor is present on PC but is not an established replacement for clipping/scaling behavior. No speculative mapping was made. Raw field evidence: aa/unsupported-emitter-fields.json.

BF1943 restricts proximity detonation to its four aircraft via VehicleDetonationTargets. PC has no matching data field. This limitation remains, so nearby non-aircraft vehicles may trigger a flak shell. Static data does not establish whether TimeToArmExplosion gates this separate proximity mechanism. Runtime observation is still required to identify every reported burst near the muzzle and assess the restored camera kick. No game was launched and no native executable was modified.

## Validation / integration

Three focused regression tests pass: typed source recoil mapping and idempotence; preservation of PC arming/source projectile settings; dependency/schema rejection; correct effect-root classification and Bofors-only opt-in. The new test passes Ruff; git diff --check passes.

Integration order: rebuild bf1943_fx.py; apply work/ww2/aa-water-weathering-20261111/aa/migrate_firing.py --apply to the one generated firing partition; rebuild emitter_atlas.py; then normal Wake installation. The migration preserves a before-copy and a JSON change ledger. It does not rebuild vehicles or touch their textures.

Post-install verification script: python -B work/ww2/aa-water-weathering-20261111/aa/verify_installed.py. It reads the actual installed bundle, checks source recoil/fire rate/speed and muzzle/audio/tracer references, preserves arming/fuse/proximity values, verifies effect GUIDs, and checks direct emitter/SoundTemplate dependencies against the level plus loaded bundles. Its JSON result is the installation status; this report alone does not assert that the parent rebuild has already finished.

Final integration completed on 2026-11-12. The normal installer passes, and installed-verification.json confirms source recoil/fire rate/speed and muzzle/audio/tracer references, preserved native arming/source fuse and proximity settings, five valid effect roots and 15 direct emitter/sound dependencies. Atlas rebuild covers 628 partitions with 836 alpha and 723 normal image proofs passing. This validates installed data; runtime recoil and remaining proximity behavior still need a playtest.

## Evidence folder removed 2026-11-13

`work/ww2/aa-water-weathering-20261111` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
