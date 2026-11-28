# Effects, weapons, vehicles and PC prompts - 2026-11-11

> **KB1 (2026-11-28):** partly stale. The LCVP "candidate mitigation" is superseded by the throttle release (2026-11-15, OPFOR's DLL); the AA muzzle bursts and the PC prompts were seen fixed on 2026-11-12. The audio connection rebuild is now the suite's sound porter (round OR8, 2026-11-27). Its hashes, test counts and `work/ww2/...` evidence are historical (folders deleted 2026-11-13; the levels rebuilt since, WW2-ORC1 2026-11-23). Current truth: [the ledger](../../engine/rendering-ported-content.md).

> **KB3 (2026-11-28):** the LCVP's throttle release lives in OPFOR's DLL; a battlefield-opfor card carries it to the
> host (review decision PAC-SYSTEMS; HK2 / AIRRAID scope). Current truth: [the
> ledger](../../engine/rendering-ported-content.md).

> Origin: project-opfor-bfbc2 `research/EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md`, last changed in commit 465a44f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Rebuilt and installed into this project's `game` copy. The game was not launched. Source fixes are in the toolkit's `dbxport.py` and OPFOR's `bf1943_fx.py` / `bf1943_vehicles.py`; generated copies and derived landing craft were updated before the normal Wake installer ran.

## Corrections

**Silent weapon / vehicle audio.** BF1943 shares audio port wire indices with control wiring. BFBC2 needs dedicated audio buffers and numeric `SoundTemplate.AudioConnections` matching those buffers. Converted graphs retained incompatible source port indices and unrelated donor connections. `dbxport.rebuild_audio_connections` now derives directed edges from the source's explicit port connections, allocates audio buffer indices above the control WireCount, and rebuilds the PC connection list. Control connections, wave references and already valid native graphs remain intact. The initial audit found 36 invalid graph partitions, including Arisaka and Springfield firing, vehicle engines, carrier boat-drop audio and ambience. Existing generated graphs were migrated; the FX producer was rebuilt. Installed verification now checks 222 SoundTemplate partitions with no repairs still needed. This establishes graph consistency, not an audible playtest of every weapon.

**AA bursts near the muzzle.** The Bofors shell had zero arming delay. It now takes BFBC2's native 0.2-second arming delay, preserving BF1943's speed, lifetime, blast and proximity radius. The muzzle explosion reference itself is disabled in both source and conversion and has no detonation effect. The arming change is a compatibility correction to test, not proof of the reported burst's sole cause. BF1943's aircraft-only `VehicleDetonationTargets` list has no matching PC schema field and remains unsupported; nearby non-aircraft vehicles may still trigger armed shells.

**Palm destruction debris.** An existing PC palm destruction effect referred to an emitter absent from the loaded bundles and the stock asset index. Its BF1943 effect/emitter dependency set is now ported. The normal installer also converts its missing branch mesh resource and LOD data. The new mesh has shader/layout coverage. Post-install traversal finds no missing emitter references.

**Fighter camera snap-back.** Zero and Corsair cockpit cameras retained absolute, non-accumulating stick input on the flight roll/pitch actions. They now use the native AH-60 pilot's separate `EiaCameraYaw` / `EiaCameraPitch` axes, accumulation and free-look sensitivity. Normal-view zero sensitivity, camera limits, flight actions, aerodynamic physics and alternate-view steering suppression are preserved. This addresses the camera input mismatch; actual flight response and free-look still require a playtest. It does not establish that every reported control problem is resolved.

**Keyboard/mouse prompts.** Unavailable BF1943 labels `VH_BOMBRAID_FIRE` and `VH_TANK_COAX` are replaced with native `VEHICLE_HINT_FIRE` labels. The associated HintAction is preserved so the HUD resolves the configured binding. Ten label fields across five generated vehicle partitions change, including the unplaced bombers. Existing valid camera/seat labels remain. Installed `game/opfor.ini` now selects `[input] prompts=pc`; all other bytes, including custom pad-aim settings, are preserved. Prompt names and key text need visual confirmation in-game. Source default remains auto; the installed preference persists through normal Wake installs.

**Carrier landing boats - candidate mitigation.** The existing port releases the cradle on driver entry because BF1943's throttle-trigger event is unsupported. Native BFBC2 data confirms the spawner's OnPlayerEnter event is valid. The LCVP now disables standstill sleeping only, addressing the possibility that support disappears while its physics body remains asleep. Brake, gravity, mass and collision data are preserved. The derived Daihatsu copy inherits the setting; it is not placed in the currently installed Wake bundle. This is a candidate, not a proven fix or exact restoration of throttle-triggered release. Runtime event/physics observation remains necessary if it still hangs.

## Vehicle texture audit

All 16 generated vehicle texture resources were compared with fresh source conversion. Fifteen match byte-for-byte, including mip chains, format and color-space flags. The B-25 diffuse differs due to the previously authorized `grime.py --apply` weathering pass; its `.orig` matches fresh conversion exactly. This intentional customization was preserved. The bombers are not currently placed on Wake.

Zero, Corsair and Bofors reuse DICE's native PC maps and native vehicle shaders. These textures have real platform differences: higher PC resolutions, different Zero diffuse compression and a different Zero normal-map aspect ratio. These differences alone are not conversion defects, and the PC assets were retained with their matching native shaders. No translated Zero/Corsair entries occur in the translation wiring map. Exact visual equivalence to BF1943 is not established by this check.

Every drawn vehicle LOD was audited: 185 parts across 18 meshes - 82 matching translated layouts, one within tolerance, 102 native donor programs. No missing declared layouts or programs. Off-screen installed-shader previews of the landing craft, Sherman/tracks and Willys have textures present. Preview limitations include shadows, destruction visibility and full vehicle component assembly; this is not gameplay validation.

## Validation and installation

- Project quick tests: 115 passed, 0 failed, 6 skipped. Toolkit quick checks previously passed 64/64 after the audio converter change.
- Rebuilt effect atlas: all 814 alpha and 719 normal image checks pass; 615 emitter trees differ only in their intended texture fields.
- Actual installed dependency traversal: 4,534 partitions, no parse errors or external GUID mismatches. The 168 wave resources absent from always-loaded bundles all declare on-demand loading; they are not counted as proven missing audio. Virtual shader/atlas references remain in the raw missing-reference inventory and must not be presented as thousands of broken assets.
- Installer: 299/299 drawn meshes covered on Dx9/10/11, no texture resources found nowhere, 12 install-time resource conversions with zero failures, four model groups / 29 members checked, bundle and registration verification passed.
- Both rebuilt Dx10/11 databases preserve all previous pixel shaders byte-for-byte: 5,179 and 2,827 respectively, with none removed. Earlier shadow/material repairs remain present. A full-record comparison also retains every prior distinct vertex/pixel shader record, including parameter, resource-binding and register tables (Dx10: 3,207 VS / 5,181 PS; Dx11: 2,006 VS / 2,829 PS). Native GUIDs can repeat with different metadata, so this check compares complete records.
- Installed data confirms both pilot camera fixes, Bofors arming at 0.2 seconds and LCVP sleeping disabled.

Installed level SHA-256: `eb54d4806da1bf23fcad97a9831bb764b04fed35e812ac1154856101ef824c18`.

Rollback snapshot and original hashes: `work/ww2/effects-weapons-audit-20261111/pre-install-files.json`, with copies under `before-install`. Final hashes and critical fields: `post-install-verification.json`. Build log: `rebuild-install.log`. Texture, shader, audio and atlas evidence and vehicle preview are in the same artifact directory.

## Still requires runtime confirmation

Test Type 38 firing/bolt/reload, Springfield and other weapons; AA firing near the mount and against aircraft; pilot flight versus held free-look; displayed keyboard/mouse hints; boat release on entry; vehicle damage/destruction effects. The remaining coastline/bridge black patches and moving shadow from the earlier review are not declared resolved by these changes. Legacy emitter collision processors and exact aircraft-only AA filtering remain follow-up fidelity work.


## Subsequent installed follow-up

See [Wake follow-up fixes](WAKE_FOLLOWUP_FIXES_2026-11-11.md): the requested maximum view distances are now installed, the static visibility-palette bug has been corrected, the carrier-cradle indestructibility threshold is fixed, and saved vehicle profiles now provide F11 seat cycling. Earlier values/statuses in this report describe the preceding snapshot. Runtime and Willys-specific uncertainties are recorded in the follow-up.

## Evidence folder removed 2026-11-13

`work/ww2/effects-weapons-audit-20261111` was deleted on 2026-11-13 to free disk space (the user's call). It held diagnostic copies, renders and backups only; no build step or tool reads it, and the findings above are the record. The paths and hashes above are historical.
