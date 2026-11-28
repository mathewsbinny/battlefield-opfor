# project-opfor-bfbc2's research documents

> Origin: replaces project-opfor-bfbc2 `research/README.md` (last changed b869f4a, 2026-11-20; main f3a70ec) as the
> index of that project's research, moved here in round KB0 (2026-11-27). The original's section on the Ghidra
> workspace is not carried over: the workspace, its scripts and `research/notes` are private.

These are dated investigations from project-opfor-bfbc2 (October and November 2026), kept as sources. They are frozen:
the topic articles ([../../engine/README.md](../../engine/README.md), [../../eras/README.md](../../eras/README.md))
carry the current truth and cite them. The plans among them moved to [../../plans/opfor/](../../plans/README.md), the
Onslaught procedure to [../../procedures/](../../procedures/README.md). Eight documents were left out for hygiene and
are summarised in [left-out-summaries.md](left-out-summaries.md). Where each file came from: [MIGRATION.md](MIGRATION.md).

**KB1 (2026-11-28)** checked every document here against the code, the git history and the later rounds. Each now
carries a `KB1` note under its title saying what is no longer true; the last column below is that verdict. The
current truth lives in the topic articles named at the head of each section.

## The project's overview
| Document | Date | Finding | KB1 verdict (2026-11-28) |
|---|---|---|---|
| [OPFOR_README.md](OPFOR_README.md) | to 2026-11-27 | project-opfor-bfbc2's README body before DOC1 rewrote it: features, build, the Pacific War, the tools | partly stale (DOC1, OR15); current truth in [../../architecture/project-opfor-bfbc2.md](../../architecture/project-opfor-bfbc2.md) |

## Engine and game research
Current truth: [input](../../engine/input.md), [materials and physics](../../engine/materials-physics.md), [AI and NavKit](../../engine/ai-navkit.md).

| Document | Date | Finding | KB1 verdict (2026-11-28) |
|---|---|---|---|
| [BFBC2_CONSOLE_RESEARCH.md](BFBC2_CONSOLE_RESEARCH.md) | 2026-10-14 | the Xbox 360 disc against PC: path data byte-identical; the console aimer and soldier values are the reference | data current; tooling stale (the disc reader is Rust now) |
| [MATERIAL_SLOTS_RE.md](MATERIAL_SLOTS_RE.md) | 2026-11-09 | damage follows the part material, effects follow the hit material; one row open | current; the open row narrowed ([materials-physics](../../engine/materials-physics.md)) |
| [HAVOK_AABB_W.md](HAVOK_AABB_W.md) | 2026-11-09 | the model-group shape AABB w-lane rule, bit-identical to DICE's on 299 of 299 shapes | current (spec HAVOK-AABBW-1, in Rust) |
| [MP_APPLICATION_LOG.md](MP_APPLICATION_LOG.md) | from 2026-10-20 | the run log of the Onslaught AI work: sector offsets, the AI template fix, force-AI, the parked route failure | current as a log; folded into [ai-navkit](../../engine/ai-navkit.md) |
| [CPP_CODE_AUDIT.md](CPP_CODE_AUDIT.md) | 2026-11-09 | the DLL audit: a start-up freeze, a stale WW2 licence flag, a non-ASCII path; most fixed | partly stale: fix commit per finding in its note |
| [PYTHON_CODE_AUDIT.md](PYTHON_CODE_AUDIT.md) | 2026-11-09 | the tools audit: re-import mixing, registering before bundles exist, overwritten backups; most fixed | superseded as a to-do list (fixed; the Python is being retired) |
| [QA_SWEEP_2026-11-14.md](QA_SWEEP_2026-11-14.md) | 2026-11-14 | QA of 11-09 to 11-14: findings O1-O15, most closed 11-15; a Coral Sea crash open | partly stale: O1-O6 fixed |

## The Pacific War (BF1943 content)
Current truth: [the Pacific War era](../../eras/bf1943-pacific-war.md), [its goal](../../goals/pacific-war.md), [audio](../../engine/audio.md), [rendering](../../engine/rendering-shaders.md).

| Document | Date | Finding | KB1 verdict (2026-11-28) |
|---|---|---|---|
| [BF1943_WW2_ASSETS.md](BF1943_WW2_ASSETS.md) | 2026-10-31 | BF1943 XBLA as a source; skeletons match BFBC2's (147 bones); import only from the user's copy | partly stale (the inventory stands) |
| [PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md) | to 2026-11-20 | **the item-by-item state**: 147 items, 85 ported, 26 stand-in, 19 partial, 6 missing | current to 2026-11-20; no row moved since |
| [PACIFIC_BOUNDARY_AUDIT.md](PACIFIC_BOUNDARY_AUDIT.md) | 2026-11-09 | where WW2 touches the OPFOR core; the add-on design (the ledger), hazards H1-H8 | partly stale (the ledger, MM1, the three-repo plan) |
| [WW2_THIRD_MODE.md](WW2_THIRD_MODE.md) | 2026-11-06 | the engine's mode store and its readers; Pacific War as mode 1 plus OPFOR's flag, menu value 3 | partly stale: section 5 superseded by GM0 / GM1 / GM4 |
| [WW2_MENU.md](WW2_MENU.md) | 2026-11-06 / 08 | the PACIFIC WAR menu grafted into DICE's `BFBC2143` frames; confirmed in game | partly stale: bfo routes the native Xbox menu instead |
| [AIR_SUPERIORITY_RE_2026-11-14.md](AIR_SUPERIORITY_RE_2026-11-14.md) | 2026-11-14 | BF1943 has no Air Superiority mode entity; OPFOR adds one | partly stale: built 2026-11-14 |
| [WW2_AWARDS_COMPARISON_2026-11-15.md](WW2_AWARDS_COMPARISON_2026-11-15.md) | 2026-11-15 | recommends one DLL award engine with its own career; AI kills scored first | partly stale: the engine is not built (G15) |
| [WW2_CROSSHAIR_ANALYSIS_2026-11-14.md](WW2_CROSSHAIR_ANALYSIS_2026-11-14.md) | 2026-11-14 | three seat crosshair names unknown to BFBC2's movie fail silently; grafted from BF1943 | superseded as a to-do (fixed 2026-11-14) |
| [WW2_SUBSTITUTION_AUDIT.md](WW2_SUBSTITUTION_AUDIT.md) | 2026-11-09 | 104 substitutions (77 OK, 15 wrong, 6 unclear, 6 known); 2,630 dangling references | partly stale: dbxport rewritten; rows never re-audited |
| [WW2_SUBSTITUTION_TABLES.md](WW2_SUBSTITUTION_TABLES.md) | 2026-11-09 | the audit's 104 rows | partly stale (as the audit) |
| [WW2_DANGLING_TABLES.md](WW2_DANGLING_TABLES.md) | 2026-11-09 | the dangling references | partly stale (as the audit) |
| [WW2_FIELD_PARITY_AUDIT.md](WW2_FIELD_PARITY_AUDIT.md) | 2026-11-09 | Havok 4.6.1 to 5.5.0 correct; weather brought into DICE's ranges | partly stale: w lanes fixed; material remap and MOPP open |
| [WW2_WEAPON_ANIM_AUDIT.md](WW2_WEAPON_ANIM_AUDIT.md) | 2026-11-09 | DICE's copies are clean; scoped rifles use 1 / 1 / 0 zoom multipliers (the NaN fix) | partly stale: DICE-convention values applied |
| [DBXPORT_DEEP_AUDIT.md](DBXPORT_DEEP_AUDIT.md) | 2026-11-09 | bone ids never remapped to BFBC2's skeleton; the rewrite merged (Stage 1) | partly stale: defect 3 fixed; the porter is Rust |
| [PHYSICS_MATERIALS.md](PHYSICS_MATERIALS.md) | 2026-11-09 | DICE re-assigned 47 of 88 shared objects' materials; the user's decisions | current as the decision record ([materials-physics](../../engine/materials-physics.md)) |
| [EMITTER_ATLAS.md](EMITTER_ATLAS.md) | 2026-11-09 | Wake's emitters pointed into other levels' atlases; a merged atlas fixes it | current as a design record |
| [CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md](CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md) | 2026-11-12 | repairs live in producers; the fidelity checks are a mandatory gate | current |
| [WW2_SHADER_AUDIO_AUDIT.md](WW2_SHADER_AUDIO_AUDIT.md) | 2026-11-09 | 291 of 298 drawn meshes covered; audio correlation 0.992 | partly stale: fixes applied; audio now SND-WAVE-1 / 2 |
| [WW2_VISUAL_PARITY.md](WW2_VISUAL_PARITY.md) | 2026-11-06 | ported entries lack detail and dirt layers | partly stale: sections 6 and 7 superseded |
| [WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md](WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md) | 2026-11-15 | horns, the Chi-Ha engine, the plane warning, the .30 cal: built, to hear | superseded as a to-do (built 2026-11-15, not yet heard) |
| [EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md](EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md) | 2026-11-11 | silent audio: the port's wiring was incompatible; AudioConnections rebuilt | partly stale: the LCVP mitigation superseded |
| [AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md](AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md) | 2026-11-11 | the Bofors' roll and FOV kick restored from the source fields | current as a record |
| [AA_WATER_WEATHERING_REVIEW_2026-11-11.md](AA_WATER_WEATHERING_REVIEW_2026-11-11.md) | 2026-11-11 | the grime pass was too broad; 29 textures restored exactly | current as a record |
| [WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md](WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md) | 2026-11-12 | the combat-area shader pass; a DLL bypass | current |
| [WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md](WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md) | 2026-11-12 | the pause-map hook now uses a per-level map context | current for OPFOR (bfo gates on the session era) |

## Wake Island reviews (2026-11-11 and 2026-11-12)
Current truth: [the Wake defect ledger](../../engine/rendering-ported-content.md) (each review mapped to its defect classes).

| Document | Finding | KB1 verdict (2026-11-28) |
|---|---|---|
| [WAKE_FOLLOWUP_FIXES_2026-11-11.md](WAKE_FOLLOWUP_FIXES_2026-11-11.md) | view distance 10 km, world 20 km; a bone-matrix misuse made objects vanish | partly stale: the cradle fix superseded |
| [WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md](WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md) | three faults fixed: weathering, packed channels, exposure | current as a record |
| [WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md](WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md) | weather and view distances against 10 maps | partly stale |
| [WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md](WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md) | 146 Dx11 records had donor engine bindings; repaired | current as a record |
| [WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md](WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md) | the wheel lettering comes from the shared vehicle decals texture | current |
| [WAKE_ALL_VEHICLE_POSE_AUDIT_2026-11-12.md](WAKE_ALL_VEHICLE_POSE_AUDIT_2026-11-12.md) | 13 configurations, 32 entries; no seat resource missing | partly stale: the Kurogane rebuilt 2026-11-13 |
| [WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md](WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md) | donor sampler states wrong, fixed; the hut floor not fixed | current |
| [WAKE_BUILDING_SAMPLERS_2026-11-12.md](WAKE_BUILDING_SAMPLERS_2026-11-12.md) | the translator used one sampler for every fetch; now per texture | current (its Kurogane section stale) |
| [WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md](WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md) | a documented fallback material for the hut concrete | current as a record |
| [WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md](WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md) | the missing material is absent from BF1943's own release | current |
| [WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md](WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md) | a hybrid port; the omissions listed | partly stale: most omissions since closed |
| [WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md](WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md) | the tripod .30 cal has a null input concept | current as a record |
| [WAKE_PAUSE_MAP_EDGES_2026-11-12.md](WAKE_PAUSE_MAP_EDGES_2026-11-12.md) | clamped UV streaks; an ocean extension shader | current |
| [WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md](WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md) | beach spots and water fixed; flags had a null skeleton | partly stale: flags fixed again 2026-11-15 |
| [WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md](WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md) | occupants seated but misaligned: an anchor or root-convention issue | partly stale |
| [WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md](WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md) | an opaque donor blend state; the source state restored | current |
| [WAKE_SKY_COMPARISON_2026-11-12.md](WAKE_SKY_COMPARISON_2026-11-12.md) | the hybrid sky differs substantially from BF1943's | superseded by Option B (kept for its tables) |
| [WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md](WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md) | BF1943's dome and texture in the engine; accepted by the user | current; accepted in game |
| [WAKE_VEHICLE_SEATED_POSE_2026-11-12.md](WAKE_VEHICLE_SEATED_POSE_2026-11-12.md) | seat trees present; BF1943's LCVP passengers have no poses | current as a record |
| [WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md](WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md) | Wake's own ocean programs on Dx10 / 11; geometry exact | current |

## Left out (summarised in [left-out-summaries.md](left-out-summaries.md))
DEVELOPMENT_NOTES, AUDIT, BFBC2_DECOMP_RESEARCH, BFBC2_NAPISAL_RESEARCH, WW2_VO_EVENTS_RE_2026-11-14,
WW2_LANDING_GEAR_RE2_2026-11-14, WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14,
WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.

**KB4 (2026-11-28):** cleaned public versions of all eight are in [clean/](clean/README.md).

| Document | Date | Finding | Verdict |
|---|---|---|---|
| [clean/](clean/README.md) | 2026-11-28 (KB4), from sources of 2026-10-14 to 2026-11-27 | the eight left-out documents rewritten without decompiled code: six cleaned copies, a structured index of BFBC2_DECOMP_RESEARCH, a chronological digest of DEVELOPMENT_NOTES | dated sources, as their originals |
