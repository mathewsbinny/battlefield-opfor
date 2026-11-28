# Migration of project-opfor-bfbc2's documents (KB0, 2026-11-27)

Every tracked document of project-opfor-bfbc2 on main f3a70ec, where it went in this knowledge base, and why.
Nothing was deleted in project-opfor-bfbc2 in KB0. **Round DOC1 (2026-11-27)** checked every `moved` and `merged`
row against its original (the text after the placeholders and links, the merged articles' facts), restored six
moved reports' Windows-1252 characters that KB0's move had turned into U+FFFD, and deleted the 62 verified
originals from project-opfor-bfbc2 (`CREDITS.md` stays: OPFOR still ships the attributed WW2 content; `README.md`
was rewritten to point here). The `left private` and `summarised (original left out)` rows, and
`research/README.md` (its workspace section documents them), moved to the private decompilation repository
(`<private>/opfor-research/`, the same paths) and left project-opfor-bfbc2; `DEVELOPMENT_NOTES.md` is copied there
and leaves project-opfor-bfbc2 once the open OPFOR branch that edits it has merged.

For every moved file: absolute paths were rewritten to the placeholders in [../../README.md](../../README.md),
relative links were pointed at the files' new places (links to code became `<opfor>/...` code spans), an origin
line was added under the title, and the result was scanned for decompiler patterns and personal details.

| OPFOR path | KB destination | Action | Last OPFOR commit | Notes |
|---|---|---|---|---|
| `CONTROLLER_PLAN.md` | [docs/plans/opfor/CONTROLLER_PLAN.md](../../plans/opfor/CONTROLLER_PLAN.md) | moved | be1b85f 2026-11-13 |  |
| `CREDITS.md` | [CREDITS.md](../../../CREDITS.md) | moved | f3a201e 2026-11-27 | to the repository root: battlefield-opfor had no credits (MV0 #6) |
| `DEVELOPMENT_NOTES.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | b2fa763 2026-11-27 | Ghidra auto-names and pointer expressions; its facts summarised there and in the engine / eras articles; DOC1: the original in `<private>/opfor-research/` |
| `MP_APPLICATION_LOG.md` | [docs/research/opfor/MP_APPLICATION_LOG.md](MP_APPLICATION_LOG.md) | moved | 36bd019 2026-11-20 |  |
| `ONSLAUGHT_PROCEDURE.md` | [docs/procedures/ONSLAUGHT_PROCEDURE.md](../../procedures/ONSLAUGHT_PROCEDURE.md) | moved | ec26965 2026-11-21 |  |
| `README.md` | [docs/research/opfor/OPFOR_README.md](OPFOR_README.md) | moved | 987f669 2026-11-27 | the old project's overview, kept as history (KB0 put it at `docs/architecture/opfor-readme.md`; KB1 moved it here, 2026-11-28, as a dated source); current truth in architecture/project-opfor-bfbc2.md |
| `README_UNLOCKS.md` | [docs/engine/persistence.md](../../engine/persistence.md#promotional-unlock-codes) | merged into an article | 857487e 2026-10-19 | the OPFOR implementation note added to the promo-codes page (`docs/PROMO_UNLOCKS.md`); KB1 (2026-11-28) folded that page into engine/persistence.md and deleted it |
| `STOCK_MP_AI_PLAN.md` | [docs/plans/opfor/STOCK_MP_AI_PLAN.md](../../plans/opfor/STOCK_MP_AI_PLAN.md) | moved | 2450330 2026-11-21 |  |
| `research/AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md` | [docs/research/opfor/AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md](AA_EFFECTS_RECOIL_REVIEW_2026-11-11.md) | moved | 465a44f 2026-11-13 |  |
| `research/AA_WATER_WEATHERING_REVIEW_2026-11-11.md` | [docs/research/opfor/AA_WATER_WEATHERING_REVIEW_2026-11-11.md](AA_WATER_WEATHERING_REVIEW_2026-11-11.md) | moved | 465a44f 2026-11-13 |  |
| `research/AIR_SUPERIORITY_RE_2026-11-14.md` | [docs/research/opfor/AIR_SUPERIORITY_RE_2026-11-14.md](AIR_SUPERIORITY_RE_2026-11-14.md) | moved | d90d39e 2026-11-14 |  |
| `research/AUDIT.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | 08cb281 2026-10-29 | Ghidra auto-names; summarised; DOC1: the original in `<private>/opfor-research/` |
| `research/BF1943_WW2_ASSETS.md` | [docs/research/opfor/BF1943_WW2_ASSETS.md](BF1943_WW2_ASSETS.md) | moved | 6f38927 2026-10-31 |  |
| `research/BFBC2_CONSOLE_RESEARCH.md` | [docs/research/opfor/BFBC2_CONSOLE_RESEARCH.md](BFBC2_CONSOLE_RESEARCH.md) | moved | 8a66088 2026-10-31 |  |
| `research/BFBC2_DECOMP_RESEARCH.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | 8a66088 2026-10-31 | decompiler-derived reference; section list only; recommend the private decompiled-database repo; DOC1: the original in `<private>/opfor-research/` |
| `research/BFBC2_NAPISAL_RESEARCH.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | b107002 2026-10-21 | Ghidra auto-names; summarised; DOC1: the original in `<private>/opfor-research/` |
| `research/CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md` | [docs/research/opfor/CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md](CONVERSION_RECURRENCE_PREVENTION_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/CPP_CODE_AUDIT.md` | [docs/research/opfor/CPP_CODE_AUDIT.md](CPP_CODE_AUDIT.md) | moved | daf86fa 2026-11-09 | one wording edit: a calling-convention keyword spelled out in words |
| `research/DBXPORT_DEEP_AUDIT.md` | [docs/research/opfor/DBXPORT_DEEP_AUDIT.md](DBXPORT_DEEP_AUDIT.md) | moved | f426744 2026-11-09 |  |
| `research/EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md` | [docs/research/opfor/EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md](EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md) | moved | 465a44f 2026-11-13 |  |
| `research/EMITTER_ATLAS.md` | [docs/research/opfor/EMITTER_ATLAS.md](EMITTER_ATLAS.md) | moved | eb0195c 2026-11-09 |  |
| `research/HAVOK_AABB_W.md` | [docs/research/opfor/HAVOK_AABB_W.md](HAVOK_AABB_W.md) | moved | eb0195c 2026-11-09 |  |
| `research/MATERIAL_SLOTS_RE.md` | [docs/research/opfor/MATERIAL_SLOTS_RE.md](MATERIAL_SLOTS_RE.md) | moved | eb0195c 2026-11-09 |  |
| `research/PACIFIC_BOUNDARY_AUDIT.md` | [docs/research/opfor/PACIFIC_BOUNDARY_AUDIT.md](PACIFIC_BOUNDARY_AUDIT.md) | moved | 366ef83 2026-11-09 |  |
| `research/PACIFIC_GAP_ANALYSIS.md` | [docs/research/opfor/PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md) | moved | b869f4a 2026-11-20 |  |
| `research/PHYSICS_MATERIALS.md` | [docs/research/opfor/PHYSICS_MATERIALS.md](PHYSICS_MATERIALS.md) | moved | eb0195c 2026-11-09 |  |
| `research/PYTHON_CODE_AUDIT.md` | [docs/research/opfor/PYTHON_CODE_AUDIT.md](PYTHON_CODE_AUDIT.md) | moved | b2a7228 2026-11-09 |  |
| `research/QA_SWEEP_2026-11-14.md` | [docs/research/opfor/QA_SWEEP_2026-11-14.md](QA_SWEEP_2026-11-14.md) | moved | 0849530 2026-11-15 |  |
| `research/README.md` | [docs/research/opfor/README.md](README.md) | merged into an article | b869f4a 2026-11-20 | rewritten as the index of the moved research; the Ghidra-workspace section dropped (private) |
| `research/RUST_PORT_PLAN.md` | [docs/plans/opfor/RUST_PORT_PLAN.md](../../plans/opfor/RUST_PORT_PLAN.md) | moved | 4506b5a 2026-11-20 |  |
| `research/WAKE_ALL_VEHICLE_POSE_AUDIT_2026-11-12.md` | [docs/research/opfor/WAKE_ALL_VEHICLE_POSE_AUDIT_2026-11-12.md](WAKE_ALL_VEHICLE_POSE_AUDIT_2026-11-12.md) | moved | b774cd1 2026-11-12 |  |
| `research/WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md` | [docs/research/opfor/WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md](WAKE_BRIDGE_FENCE_HUT_REVIEW_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_BUILDING_SAMPLERS_2026-11-12.md` | [docs/research/opfor/WAKE_BUILDING_SAMPLERS_2026-11-12.md](WAKE_BUILDING_SAMPLERS_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md` | [docs/research/opfor/WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md](WAKE_CONCRETE_OCCUPANT_REVIEW_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md` | [docs/research/opfor/WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md](WAKE_CONCRETE_SOURCE_RECHECK_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md` | [docs/research/opfor/WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md](WAKE_CURRENT_DONORS_AND_OMISSIONS_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_FOLLOWUP_FIXES_2026-11-11.md` | [docs/research/opfor/WAKE_FOLLOWUP_FIXES_2026-11-11.md](WAKE_FOLLOWUP_FIXES_2026-11-11.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md` | [docs/research/opfor/WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md](WAKE_MACHINE_GUN_EXIT_REVIEW_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_PAUSE_MAP_EDGES_2026-11-12.md` | [docs/research/opfor/WAKE_PAUSE_MAP_EDGES_2026-11-12.md](WAKE_PAUSE_MAP_EDGES_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md` | [docs/research/opfor/WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md](WAKE_PLAYTEST_FOLLOWUP_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md` | [docs/research/opfor/WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md](WAKE_SEAT_ALIGNMENT_REANALYSIS_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md` | [docs/research/opfor/WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md](WAKE_SHORELINE_DEEP_REVIEW_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_SKY_COMPARISON_2026-11-12.md` | [docs/research/opfor/WAKE_SKY_COMPARISON_2026-11-12.md](WAKE_SKY_COMPARISON_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md` | [docs/research/opfor/WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md](WAKE_SKY_OPTION_B_PROTOTYPE_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md` | [docs/research/opfor/WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md](WAKE_TERRAIN_COLOUR_REVIEW_2026-11-11.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_VEHICLE_SEATED_POSE_2026-11-12.md` | [docs/research/opfor/WAKE_VEHICLE_SEATED_POSE_2026-11-12.md](WAKE_VEHICLE_SEATED_POSE_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md` | [docs/research/opfor/WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md](WAKE_VIEW_DISTANCE_REVIEW_2026-11-11.md) | moved | b774cd1 2026-11-12 |  |
| `research/WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md` | [docs/research/opfor/WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md](WAKE_VISUAL_CONVERSION_REVIEW_2026-11-11.md) | moved | 465a44f 2026-11-13 |  |
| `research/WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md` | [docs/research/opfor/WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md](WAKE_WATER_FIDELITY_REVIEW_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md` | [docs/research/opfor/WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md](WILLYS_WHEEL_TEXTURE_REVIEW_2026-11-11.md) | moved | 465a44f 2026-11-13 |  |
| `research/WW2_AWARDS_COMPARISON_2026-11-15.md` | [docs/research/opfor/WW2_AWARDS_COMPARISON_2026-11-15.md](WW2_AWARDS_COMPARISON_2026-11-15.md) | moved | 231a240 2026-11-16 |  |
| `research/WW2_BOT_ROUTES_PLANNING_2026-11-16.md` | [docs/plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md) | moved | e57a425 2026-11-16 |  |
| `research/WW2_CROSSHAIR_ANALYSIS_2026-11-14.md` | [docs/research/opfor/WW2_CROSSHAIR_ANALYSIS_2026-11-14.md](WW2_CROSSHAIR_ANALYSIS_2026-11-14.md) | moved | d90d39e 2026-11-14 |  |
| `research/WW2_DANGLING_TABLES.md` | [docs/research/opfor/WW2_DANGLING_TABLES.md](WW2_DANGLING_TABLES.md) | moved | 7e5a4e3 2026-11-09 |  |
| `research/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md` | [docs/plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md) | moved | 4a0b259 2026-11-15 |  |
| `research/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md` | [docs/plans/opfor/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md](../../plans/opfor/WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md) | moved | d90d39e 2026-11-14 |  |
| `research/WW2_FIELD_PARITY_AUDIT.md` | [docs/research/opfor/WW2_FIELD_PARITY_AUDIT.md](WW2_FIELD_PARITY_AUDIT.md) | moved | 4d03444 2026-11-09 |  |
| `research/WW2_KITS.md` | [docs/plans/opfor/WW2_KITS.md](../../plans/opfor/WW2_KITS.md) | moved | 5fbba9a 2026-11-14 |  |
| `research/WW2_LANDING_GEAR_RE2_2026-11-14.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | d90d39e 2026-11-14 | reconstructed pseudo-code; summarised; DOC1: the original in `<private>/opfor-research/` |
| `research/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | d90d39e 2026-11-14 | a reconstructed line of menu script; summarised; DOC1: the original in `<private>/opfor-research/` |
| `research/WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md` | [docs/research/opfor/WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md](WW2_MAP_VISIBILITY_REVIEW_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WW2_MENU.md` | [docs/research/opfor/WW2_MENU.md](WW2_MENU.md) | moved | 06b5331 2026-11-08 | one wording edit: an inline fragment of a menu movie's logic restated in words |
| `research/WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md` | [docs/research/opfor/WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md](WW2_PAUSE_MAP_ACTIVATION_FIX_2026-11-12.md) | moved | 465a44f 2026-11-13 |  |
| `research/WW2_PORT_PLAN.md` | [docs/plans/opfor/WW2_PORT_PLAN.md](../../plans/opfor/WW2_PORT_PLAN.md) | moved | b869f4a 2026-11-20 |  |
| `research/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | d90d39e 2026-11-14 | pointer and cast expressions; summarised; DOC1: the original in `<private>/opfor-research/` |
| `research/WW2_SHADER_AUDIO_AUDIT.md` | [docs/research/opfor/WW2_SHADER_AUDIO_AUDIT.md](WW2_SHADER_AUDIO_AUDIT.md) | moved | 6e1fbe0 2026-11-09 |  |
| `research/WW2_SUBSTITUTION_AUDIT.md` | [docs/research/opfor/WW2_SUBSTITUTION_AUDIT.md](WW2_SUBSTITUTION_AUDIT.md) | moved | 7e5a4e3 2026-11-09 |  |
| `research/WW2_SUBSTITUTION_TABLES.md` | [docs/research/opfor/WW2_SUBSTITUTION_TABLES.md](WW2_SUBSTITUTION_TABLES.md) | moved | 7e5a4e3 2026-11-09 |  |
| `research/WW2_THIRD_MODE.md` | [docs/research/opfor/WW2_THIRD_MODE.md](WW2_THIRD_MODE.md) | moved | d735edb 2026-11-14 |  |
| `research/WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md` | [docs/research/opfor/WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md](WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md) | moved | c5e442c 2026-11-15 |  |
| `research/WW2_VISUAL_PARITY.md` | [docs/research/opfor/WW2_VISUAL_PARITY.md](WW2_VISUAL_PARITY.md) | moved | 61a2df6 2026-11-08 |  |
| `research/WW2_VO_EVENTS_RE_2026-11-14.md` | [docs/research/opfor/left-out-summaries.md](left-out-summaries.md) | summarised (original left out) | d90d39e 2026-11-14 | C / C++ signatures; summarised; DOC1: the original in `<private>/opfor-research/` |
| `research/WW2_WEAPON_ANIM_AUDIT.md` | [docs/research/opfor/WW2_WEAPON_ANIM_AUDIT.md](WW2_WEAPON_ANIM_AUDIT.md) | moved | be1b85f 2026-11-13 |  |
| `research/notes/* (256 files)` | - | left private | - | decompiler output; never in this repository; for the private decompiled-database repo; DOC1: in `<private>/opfor-research/` |
| `research/notes/havok461/* (6 files)` | - | left private | - | part of research/notes; Havok 4.6.1 analysis scripts; private; DOC1: in `<private>/opfor-research/` |
| `research/ghidra_scripts/Probe.java` | - | left private | - | Ghidra script; private; DOC1: in `<private>/opfor-research/` |
| `research/probe.ps1` | - | left private | - | analysis runner; private; DOC1: in `<private>/opfor-research/` |
| `src/tools/ons_mp_004_fill.txt` | - | not a document | - | tool data (a fill list, a test scenario); stays with its tool |
| `src/tools/testrun/scenarios/wake_smoke.txt` | - | not a document | - | tool data (a fill list, a test scenario); stays with its tool |

## Only copies from outside any repository (copied, not moved)
These had no copy in any repository, so KB0 copied them in full (absolute paths rewritten, an origin line with the
file's sha256 prefix added, the hygiene scan passed). The originals are untouched.

| Origin | KB destination | Action | Notes |
|---|---|---|---|
| `<bfbc>/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md` | [../bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](../bfbc/BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md) | copied | project-opfor-bfbc is not a git repository |
| `<bfbc>/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md` | [../bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) | copied | |
| `<bfbc>/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md` | [../bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](../bfbc/BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) | copied | |
| `<bfbc>/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md` | [../bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](../bfbc/OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md) | copied | one wording edit: calling-convention keywords spelled out in words |
| `<bfbc>/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md` | [../bfbc/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md](../bfbc/OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md) | copied | |
| `<rounds>/xbm0/REPORT.md` | [../rounds/XBM0_REPORT_2026-11-27.md](../rounds/XBM0_REPORT_2026-11-27.md) | copied | summary: [xbm0-summary.md](../rounds/xbm0-summary.md) |
| `<rounds>/mc0/REPORT.md` | [../rounds/MC0_REPORT_2026-11-27.md](../rounds/MC0_REPORT_2026-11-27.md) | copied | summary: [mc0-summary.md](../rounds/mc0-summary.md) |
| `<rounds>/xb3d0/REPORT.md` | [../rounds/XB3D0_REPORT_2026-11-27.md](../rounds/XB3D0_REPORT_2026-11-27.md) | copied | summary: [xb3d0-summary.md](../rounds/xb3d0-summary.md) |
| `<rounds>/ca0/REPORT.md` | [../rounds/CA0_REPORT_2026-11-27.md](../rounds/CA0_REPORT_2026-11-27.md) | copied | summary: [ca0-summary.md](../rounds/ca0-summary.md) |
| `<rounds>/mv0/REPORT.md` | [../rounds/MV0_REPORT_2026-11-27.md](../rounds/MV0_REPORT_2026-11-27.md) | copied | summary: [mv0-summary.md](../rounds/mv0-summary.md) |
| `<rounds>/ep0/` | [../rounds/EP0_REPORT_2026-11-27.md](../rounds/EP0_REPORT_2026-11-27.md) | condensed | no REPORT.md; the round's final message, condensed by the coordinator in KB0's follow-up (cea4643); scratch only otherwise (EA-derived dumps, private) |
| `<rounds>/bfo-live/scratch` | - | summarised | logs and screenshots; findings recorded in [../README.md](../README.md) "Live runs" from the fix rounds' commits |

## KB1 (2026-11-28): moves and deletions inside the knowledge base
Round KB1 audited every document and reorganised a few. Nothing left the knowledge base except the three loose pages
below, whose whole content now lives in topic articles.

| Was | Now | Action | Notes |
|---|---|---|---|
| `docs/CONTROLLER_AIM_ASSIST.md` | [../../engine/input.md](../../engine/input.md) | folded, deleted | KB0's feature page at the docs root: the controllers, the three kinds of button prompt, the console aimer |
| `docs/PROMO_UNLOCKS.md` | [../../engine/persistence.md](../../engine/persistence.md#promotional-unlock-codes) | folded, deleted | the five public promotional codes and battlefield-opfor's behaviour (OPFOR's `README_UNLOCKS.md`, row above) |
| `docs/STOCK_MP_AI.md` | [../../engine/ai-navkit.md](../../engine/ai-navkit.md) | folded, deleted | the stock-MP bot layer and the Onslaught AI, now sections 2 and 5 |
| `docs/architecture/opfor-readme.md` | [OPFOR_README.md](OPFOR_README.md) | moved | a dated source (OPFOR's old README body), not architecture |
| `docs/research/2026-11-27-<round>.md` (ca0, mc0, mv0, xb3d0, xbm0) | `docs/research/rounds/<round>-summary.md` ([index](../rounds/README.md)) | moved | the summaries beside their reports |
| - | [../rounds/README.md](../rounds/README.md) | new | the round reports' index |
| - | [../../engine/rendering-ported-content.md](../../engine/rendering-ported-content.md), [../../engine/materials-physics.md](../../engine/materials-physics.md), [../../procedures/dev-start-trigger.md](../../procedures/dev-start-trigger.md) | new | topic articles and a procedure written from these sources |

## KB4 (2026-11-28): cleaned public copies of the left-out documents
Round KB4 wrote a cleaned public version of each of the eight documents KB0 left out (see
[left-out-summaries.md](left-out-summaries.md)), from the private originals that round DOC1 moved to
`<private>/opfor-research/`. Nothing left the knowledge base; the private originals are unchanged.

| Private source | Now | Kind |
|---|---|---|
| `<private>/opfor-research/DEVELOPMENT_NOTES.md` | [clean/DEVELOPMENT_NOTES.md](clean/DEVELOPMENT_NOTES.md) | chronological digest (date, what, outcome) |
| `<private>/opfor-research/research/AUDIT.md` | [clean/AUDIT.md](clean/AUDIT.md) | cleaned copy |
| `<private>/opfor-research/research/BFBC2_DECOMP_RESEARCH.md` | [clean/BFBC2_DECOMP_RESEARCH.md](clean/BFBC2_DECOMP_RESEARCH.md) | structured index (subsystems, addresses, what each does) |
| `<private>/opfor-research/research/BFBC2_NAPISAL_RESEARCH.md` | [clean/BFBC2_NAPISAL_RESEARCH.md](clean/BFBC2_NAPISAL_RESEARCH.md) | cleaned copy |
| `<private>/opfor-research/research/WW2_VO_EVENTS_RE_2026-11-14.md` | [clean/WW2_VO_EVENTS_RE_2026-11-14.md](clean/WW2_VO_EVENTS_RE_2026-11-14.md) | cleaned copy |
| `<private>/opfor-research/research/WW2_LANDING_GEAR_RE2_2026-11-14.md` | [clean/WW2_LANDING_GEAR_RE2_2026-11-14.md](clean/WW2_LANDING_GEAR_RE2_2026-11-14.md) | cleaned copy |
| `<private>/opfor-research/research/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md` | [clean/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md](clean/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md) | cleaned copy |
| `<private>/opfor-research/research/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md` | [clean/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md](clean/WW2_REPAIR_STATIONS_LANDING_GEAR_RE_2026-11-14.md) | cleaned copy |
| - | [clean/README.md](clean/README.md) | new: the section index |
