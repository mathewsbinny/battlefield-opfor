# MP application log

> Origin: project-opfor-bfbc2 `MP_APPLICATION_LOG.md`, last changed in commit 36bd019 2026-11-20, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current as a dated log (its last entry is 2026-10-26; no launch since). Its conclusions (DICE's
> console file is ONS_MP_002's reference, the SectorOffsets asset, the grunt template that made the AI fire, the
> objective floor rule, route-island pruning) are folded into the topic article. Since then: `force_ai` acts at the
> 0x575046 test (AI-START-1; battlefield-opfor `ai_runtime.rs`), the stock-MP tool is the suite's Rust `bfbc2 stockmp`,
> and OPFOR's Onslaught AI tools are being ported in OR13. Paths such as `src/dll/forceai.cpp` and `navkit.py` are
> project-opfor-bfbc2's and the suite's as of the entry's date. Current truth:
> [ai-navkit.md](../../engine/ai-navkit.md).

Moved verbatim from DEVELOPMENT_NOTES.md section 2 (2026-10-20); entries are appended here from now on.

- **MP application log (work order step 7; started 2026-10-20):**
  - **Choice:** ONS_MP_002 (Valparaiso Onslaught) first - MP geometry with HasAI true, AI soldiers, 41 area orders,
    160 soldier spawns and Napisal's path data as control and reference; stock MP_002 (Conquest) after it. Stock MP
    levels have no AI orders: MP_002 has 769 AreaGeometryEntityData points (capture zones, combat areas) but 0
    AreaOrder / PatrolOrder entities, 12 soldier spawns (the players'), HasAI false (mp_005 / mp_009gr the same) - so
    order nodes there sit on zone outlines, and nothing requests paths until AI soldiers exist (AUDIT section 4,
    question 2; Goal 3).
  - **The 25-node island rule on MP geometry:** Napisal's ONS_MP_002 file has 9,781 route nodes in 28 islands -
    7,305 and 2,188, then 70 / 48 / 34, and 22 islands under 25 nodes (102 nodes); DICE's campaign files look alike
    (sp_004_b 3,492 / 2,261 / 634 / 370 / 147). The threshold falls in the gap between pockets and networks; kept.
  - **A parsing gap found:** Napisal's level XML writes an instance's attributes as type="..." guid="..." (DICE:
    guid first); levelobjects.py expected type="..."> and read ONS_MP_002 as 0 placed objects (of 1,292), 0 soldier
    spawns (of 160), 0 dynamic-object triangles and 4 order points (of 774). Fixed (patterns accept either order;
    DICE levels unchanged: sp_004_b 887 order points). ONS_MP_004 / ONS_MP_008 were affected the same way; their
    `prepare` has to be run again, as does ONS_MP_002's.
  - **Sampling boxes:** ONS_MP_002's prepared box (Napisal's path data extent + 20 m: x -130..460, z -550..390)
    is 0.87 M columns per run and holds every soldier spawn, capture point, mission objective and area order - kept.
    MP_002's (objects + 50 m: x -270..1340, z -1620..1130) is 6.9 M columns, pulled out by background objects;
    its playable area is about x -151..193, z -549..435 - to shrink to that + 100 m before sampling.
  - **force_ai** (`src/dll/forceai.cpp`, `[dev] force_ai=1`, needs probes): an observer of `AI: set active`
    (0x005958F0, which stores level.HasAI (+0x3AE) AND Server.IsAiEnabled in the AI system) sets +0x3AE to 1 on
    entry and logs "force_ai: level +3AE = <old> -> 1". Built, off by default; for stock MP_002, not ONS_MP_002.
  - **Parsing check (section 2):** type-first instances only in ONS_MP_002 (4,263 of 40,395, all in its level XML)
    and ONS_MP_004 (6: four area points, two triggers); none in ONS_MP_008, the stock MP levels or any campaign
    level. One more site with the DICE-only pattern: `ordercheck.py` line 33 (reads the AI order / patrol positions
    for the ai_coverage / ai_pairwise measures). core's level reader (`bfbc2core/level.py`, `dbx.py`) looks
    attributes up by name; navdiff / navboundary do not read level XML. No NavKit build of ONS_MP_002, 004 or 008
    exists (the .hpd files under work\xbox_dlc and work\onslaught are the originals).
  - **Shared reader** `core/bfbc2core/xmlinst.py` (`instances(text, type_suffix=None)`, one pass, attributes by
    name); levelobjects.py (3 sites) and ordercheck.py use it. Output-identical on the 13 campaign levels (both
    lists' SHA-256 unchanged: AreaGeometry points and AI orders + patrol waypoints) and ONS_MP_004; `ordercheck`
    on sp_004_b byte-identical (59 lines); navparity on sp_004_b equal to the D_island25 row (ai_coverage 97.8,
    ai_pairwise 91.2). ONS_MP_002: ordercheck's AI orders 0 -> 10 (41 area orders at 10 positions); Napisal's file
    then: 10 / 10 on its areas, 45 / 45 pairs route-connected - before the fix nothing was measured.
  - **Field level too (section 3):** the re-prepare still gave 0 placed objects - Napisal also writes `<field
    name="..." ref="...">` (17,454 of 17,572 reference fields on ONS_MP_002; DICE `ref` first). The section 2
    check had searched for `<instance` / `type=` only, not `<field ref=`. Three sites: levelobjects.py
    `ReferencedObject` (placed objects) and `Mesh` (collision aliases), ordercheck.py `Next` (patrol chains); fixed
    with `xmlinst.field_ref()`. sp_004_b and ONS_MP_004 prepare outputs byte-identical before / after (9 files each);
    ordercheck unchanged on 15 levels. **ONS_MP_002 re-prepared:** soldier spawns 0 -> 160, placed objects 0 ->
    1,292, order points 774, dynamic-object triangles 0 -> 7,968, forbid 1,737,189 -> 1,782,359, exclude 227,022 ->
    258,910, footprint 56,783 -> 75,989, stairs 5,096 -> 5,732; box unchanged. The forbid and dynamic counts equal
    stock MP_002's (same map and objects) - the parse is now complete.
  - **ONS_MP_002's restore point:** Napisal's file, SHA-256 824862ef..., recorded in the play-test restore check
    (`gate_restore.py`). Cosmetic, to fix later: its message calls the original file "DICE's" for every level,
    which is wrong for Napisal's levels (the hash check itself is right).
  - **force_ai diagnostics:** the line now reads "force_ai: level +3AE = <old> -> 1; Server.IsAiEnabled = <0|1>;
    AI will be active = <0|1>", and the AI-init probe adds "AI init started (difficulty = N)".
  - **ONS_MP_002 sampling (2026-10-20, two launches, navkit.sample_run, dev trigger autostart):** run (a), agent
    0.4,0.28,1.9: AI init (difficulty 1) 16:35:16.8, sampling from 16:35:18.5, done in 15 s - 869,803 columns,
    803,849 surfaces, 719,435 standable, 0 faults; `ons_mp_002_navkit.bin` 16.9 MB; exit(0). Run (b), high capsule
    0.4,0.6,1.9: AI init 16:36:49.8, done in 15 s - 803,851 surfaces, 742,560 standable, 0 faults;
    `ons_mp_002_navkit_hi.bin` 16.9 MB; exit(0). No error lines in either (only the resolver probe's point-query
    lines); opfor.ini restored both times (level=Levels/MP_005GR, autostart=0, navsample=0); Napisal's file still in
    place (824862ef). About a minute each end to end. My first run checker stopped after (a) on two checker
    mistakes (the DLL's startup "armed" line taken for the sampler start, the probe's "FAIL" lines taken for errors),
    corrected before (b).
  - **ONS_MP_002 build and offline check (2026-10-20, (c) and (d)):** `navkit.py build ons_mp_002`, 49 s, 57 sectors,
    3.0 MB (Napisal's 56, 4.15 MB). A second in-process build is identical apart from the sector time stamps
    (deterministic). Order points 774: 79 order nodes added, 4 pruned (5.1 %; islands of 1, 1, 1 and 15 nodes).
    Writer checks: sorted 57/57, zero-cost edges 0, border owners 98.6 % (Napisal's file 94.1 %). Route network:
    6,417 nodes in 134 islands, largest 4,178 / 1,351, 125 under 25 nodes (502 nodes); Napisal's 9,781 in 28,
    7,305 / 2,188, 22 under 25. Order points within 1 m of a node: NavKit 58.4 %, Napisal 7.1 % (p50 0.68 / 2.55 m).
    Boundary (absolute): precision 97.1 %, recall 94.8 % - inside the campaign range (precision 95.0-100, recall
    74.2-100). Connectivity 91.6, over-connection 4.0. ordercheck over the 10 AI orders: NavKit 4/10 on an area,
    6/45 pairs (13.3 %); Napisal 10/10, 45/45. Three findings:
    1. **Sector offsets.** ONS_MP_002 (like stock MP_002) ships no Precomputed/Infantry/SectorOffsets partition, so
       prepare took the offsets from the box: floor(box min / 100) = -2, -6, first sector id 0,0. All 13 DICE levels
       follow offset = floor(path-data extent min / 100) - 1 (first id always 1,1), and Napisal's file does too
       (-3, -7). With -2, -6 every sector id is one row and column off Napisal's, so ground parity read 0.04 %;
       built with -3, -7 (offline experiment, no code change) ground parity is 97.2 %, extra ground 9.4 %, nothing
       else moves (same sector lines, different ids). Fix pending approval: the fallback uses the DICE rule.
    2. **Objectives carved out.** The 6 uncovered orders each sit on an `mpobjective` entity (0.0-0.1 m); NavKit
       cuts it from the ground (nearest walkable cell 0.5-1.0 m), Napisal's file keeps ground under it (0.2-0.4 m).
       Every order still has a node within 15 m (the runtime gather radius); "Arm pre last B"'s nearest node is in a
       4-node island.
    3. **Fragmentation.** 134 islands against 28; not caused by the offsets. Not yet diagnosed.
  - **Correction - the reference is DICE's.** The ONS_MP_002 path data installed by Napisal's pack (824862ef) is
    byte-identical to DICE's Xbox 360 DLC file (`work\xbox_dlc\454108A800000002\ai\levels\ons_mp_002`); so are
    ONS_MP_004's and ONS_MP_008's. Every "Napisal" figure above is NavKit against DICE's console Onslaught data.
  - **Fix 1, sector-offset fallback (suite d57bcb3):** a level with no Precomputed/Infantry/SectorOffsets now gets
    offset = floor(lowest path-data extent / 100) - 1 per axis (a new map without path data: its box minimum). All
    15 shipped SectorOffsets follow the rule (13 campaign levels; DICE's Xbox ons_mp_005 -9,-4 and ons_mp_008 -3,-5).
    No PC Onslaught archive ships one (ons_mp_002, 004, 008 scanned). Levels with the asset unchanged: sp_004_b,
    sp_01, sp_006 re-prepared and rebuilt - same offsets, identical content (time stamps aside). Re-prepared:
    ons_mp_002 -3,-7 and ons_mp_004 -3,-5 ("rule: path data extent", both match DICE's ids); ons_mp_008 prepare
    fails on an older problem (Napisal's bundle names its partition MP_008.xml) - the rule gives -3,-5, as DICE's
    Xbox package ships. ONS_MP_002 rebuilt (work\navkit\ons_mp_002, = regress\ons_mp_002_off37): ground parity
    0.04 -> 97.2 %, extra ground 106.6 -> 9.4 %; connectivity 91.6, islands 134, ai_coverage 40 / ai_pairwise 13.3,
    order points within 1 m 58.4 %, sorted 57/57, zero-cost 0, owners 98.6 % - all unchanged (ids only).
  - **Hypothesis (not a finding):** if the runtime takes sector offsets from the SectorOffsets asset rather than the
    file, Napisal's ports - DICE's path data, no asset (the Xbox packages ship one for 005 and 008) - would look up
    sectors with missing or default offsets: wrong-sector resolution, a plausible shape for "the Onslaught files are
    buggy". Untested.
  - **Diagnosis 3 (fragmentation), offline, on the offsets -3,-7 build:**
    - By ground area the networks match DICE's: NavKit's largest two islands 197,412 / 76,440 m2 against DICE's
      203,711 / 71,891 m2 (DICE also has two separate large networks; they map one to one, 73 % / 70 % of DICE's ground
      in the matching NavKit island). "43 % smaller" was node count (6,417 against 9,781 nodes).
    - (a) objectives: 3 of the 125 sub-25 islands lie within 10 m of the 6 uncovered objectives (19 of 502 nodes).
    - (b) one-way pieces: 5,043 dropped (906 within 1 m of a sector line); DICE edges whose ends map to different
      NavKit islands: 31, none within 1.5 m of a dropped piece. Not the cause.
    - (c) the 10 AI orders with the runtime's pick (nearest same-floor node): NavKit connects 36 of DICE's 45 pairs;
      all 9 misses are one order ("Arm pre last B", on an objective), whose nearest node is in a 4-node island at
      107.6, -203.5. ordercheck's 6/45 is mostly its on-an-area condition.
    - (d) sub-25 islands: none under 1 m2; 27 at 1-10 m2, 61 at 10-50, 29 at 50-200, 8 over 200. 83 % of their ground
      has no DICE ground at that height (DICE's ground a median 6.6 m below: roofs and object tops) - NavKit-only
      pockets (part of the 9.4 % extra ground), not pieces of DICE's network.
    - One real split: NavKit's third island (164 nodes, 13,635 m2, the hill at x -102..6, z -510..-324, y 101-150) is
      71 % DICE main-network ground. DICE joins it along one hillside route (12-14 nodes, 74-86 m, 121.6 -> ~97 m, along
      z -510..-498, i.e. the z = -500 sector line); NavKit has no ground there. The sampler recorded it as clear
      terrain, slopes 7-33 deg (limit 40), with some columns at z ~ -512 holding no surface; the water mesh is at
      64.2 m. So the build drops sampled walkable terrain there - cause not found; stopped per the work order.
  - **Fix 2 evidence (no code change):** the mpobjective blueprint sets ForbidPathfinding = true (explicit flag, not
    just collision). DICE's campaign files carve it: 24 mpobjective placements in the 13 campaign levels, DICE ground
    at the origin of 0. DICE's own Onslaught M-COM (communicationstation, ForbidPathfinding false, detailed
    pathfinding) is carved too: DICE's ons_mp_008 path data has no ground within 1.1-1.8 m of any of its 15. Napisal's
    ONS_MP_002 / 004 use the PC Rush objective set (mpobjective + dish + wall mount, as stock MP_002); DICE's console
    data has ground at those spots, most likely because DICE's console layout had no object there. Fix 2 (stop
    carving objectives) would contradict DICE. Side note: over all forbid-flagged objects NavKit keeps ground at
    the origin far more often than DICE (e.g. sp_005 623 / 81) - a separate under-carving question.
  - **Fragmentation headline (corrected):** NavKit's ground networks match DICE's; the differences are node density
    and NavKit-only ground (roofs, object tops); one hillside route is missing - and STEP 1 shows it is missing from
    the samples, not dropped by the build.
  - **STEP 1, hillside split traced (offline, the existing samples):** a sampler coverage hole. In both runs
    (normal and high capsule) sample rows j 0-49 (z -550.4..-511.2) are 89-100 % empty across the full width and row
    50 (z -510.4) is 0 % empty - one straight edge at z ~ -511 the whole length of the map. DICE's ground there:
    6,304 cells, 4,035 m2 (1.43 % of its ground), x -103..402, z -527.2..-510.8, all but 13 cells in DICE's main
    network. The terrain heightfield has heights there (e.g. 110-113 m under the chain), so the level has ground; the
    in-game rays recorded nothing. Per stage under DICE's hillside chain (box x -14..41, z -515..-495, 1,313 columns
    with DICE ground): S0 sampler - 147 columns with no surface (all in rows z -514.4..-512.0), 233 with surfaces but
    none within 1 m of DICE's ground; S2 rules - about 55 surfaces at the hole's edge row (z -511.2) rejected by
    slope (41-71 deg) and 5 by clearance / forbid; S4 - 62 kept surfaces without a cell; S5 - 817 cells (477 island 0,
    340 island 2). Islands 0 and 2 touch in the box at 5 cell pairs between two areas with no portal; DICE's route
    goes through the hole. Not a build stage: the cause is in the sampler (why rays find nothing south of z ~ -511 -
    the box starts at -550.4, so this is not the box edge). Sampler TODO; no builder change.
  - **STEP 2, control playtest (e), DICE's file (2026-10-20):** pre-flight: gate_restore OK; pathdata 824862ef;
    dinput8.dll 99f4bdda; opfor.ini level=Levels/ONS_MP_002, autostart 0, navsample 0, force_ai 0, probes 1; no crash
    report in the game folder. First launch 17:37: the F9 press was not registered (no "trigger:" line; the DLL takes F9
    only with the game window focused) and the user quit at the menu (exit(0)). Second launch 17:41 with the dev
    trigger's timer (autostart=1 - same level and files, started by the timer instead of F9): all 21 signatures,
    41/41 probes; trigger 17:42:04; AI init (difficulty 1), set active, path data world 17:42:15; states 5, 9, 14, 15;
    player doSpawn 17:43:09; first go-to 17:43:51; exit(0) 17:44:52; no force_ai line; no crash report.
    8 pathfinders, 294 go-to requests, 256 true / 38 false:
    | pathfinder | requests | true | false | distinct starts | target |
    | 7934CA10, 781C1AC0, 78DAD3B0, 78693260 | 64 each | 64 each | 0 | 29-36 (shuffling) | one each, 5-15 m away, z 291-295 |
    | 5C9BFEA0, 637A9580, 7C403A10 | 12 each | 0 | 12 each | 1 (never moved) | z 300.3 |
    | 798A3230 | 2 | 0 | 2 | 1 | z 299.5 / 299.8 |
    Failure exits: path resolve false 38 (all code 1, start and destination ids -1); stage-2 result 4 (code 4,
    continue; never code 2); path compute false 0; state-7 start / dest not in result 0; equal ids 0; Kynapse error 0;
    point query 3,000 FAIL / 300 ok, all 17:42:16-24 (load time, x -19..103, z 188..366; 71 % of the FAIL points over
    1 m from DICE ground), none during movement. The exits 0x0107FC33 / 0x0107FCB2 / 0x0107FD6B have no probe in this
    DLL. User: no enemy or friendly bots seen anywhere during the 1-2 minutes.
  - **Reconciling "no bots seen" with the log (addendum A1-A4, offline):**
    - A1: the log carries no player position (doSpawn has none). The two enabled human spawners: "US Base" (Team1,
      MP_ATTACKERS_DEPLOYMENT, x -86.8, z 285.2) - 136 m W of the nearest AI start; "Fishing port" (Team2, x 171.3,
      z 323.3) - 107 m E of it. Which team the player joined is not logged.
    - A2: the AI cluster (x 49-66, z 292-326, y ~79) is the 28 enabled AI spawners named "Village" (x 2..83, z
      209..353), nearest spawner 4.4 m; nearest mpobjective 90 m (143.0, 284.6), nearest capture point "Fishing Port"
      (Team1) 87 m.
    - A3: the failing targets are not raised objectives: 0.5-1.3 m above the terrain (the working unit's target
      +0.90 - the go-to point is ground + ~0.95), no object at them (bushes / cliff mesh 2-5 m), and DICE's file has
      ground at their height (13-31 cells within 3 m). The failing units' starts are on DICE ground too (0.1-0.42 m).
      What separates them: every failing request starts north of the z = 300 sector line (z 308-326; targets 299.5-
      300.3), every working one stays south of it (z 291-295); all in x sector 0..100. Consistent with the sector
      look-up hypothesis (entry above); not proven.
    - A4: 146 AI spawners, all Team1 with US kits (enabled: 10 assault, 8 support, 5 demolition among them) and
      Template defaultsoldier - the same team as "US Base"; 28 enabled from the start (Amount 0, AllowMulipleSpawn
      false); 18 SquadData (MaxPlayerCount 4). 8 pathfinders is a lower bound on the AI present (a soldier that never
      asks for a path never logs); up to 28 could have spawned - shortfall not measurable from this log.
  - **The (f) baseline:** DICE's file is partial on this map: AI starts and plans paths, 4 of 8 pathfinding units get
    paths (short shuffles near their spawn, no advance on an objective in ~1 min), 4 fail every request, all north of
    the z = 300 sector line; the player saw no bots, 100-140 m from the AI cluster. (f) is compared against this
    baseline, not against "DICE's file works", and produces the same per-unit table as STEP 2.
  - **A5 observation run (2026-10-20 17:55, DICE's file, timer trigger):** pre-flight as STEP 2 (gate_restore OK,
    824862ef, 99f4bdda, level=Levels/ONS_MP_002, autostart=1, navsample 0, force_ai 0, probes 1; no crash report).
    Trigger 17:56:19, AI init 17:56:30, doSpawn 17:57:08, exit(0) 17:58:42, no crash. User: enemy AI soldiers had
    spawned but stood at their spawn as if stuck; a couple turned to face the player but did not attack, and none
    could move. Log: 8 pathfinders again, at the same 8 spawn positions as STEP 2 (new object addresses, new process):
    | units | requests | true / false | distinct starts | start sector |
    | 4 (starts z 291-295) | 521 / 266 / 229 / 65 | all true | 36-199, cm apart (no progress; one target each ~10 m away) | 0x309 |
    | 4 (starts z 308-326) | 39 / 18 / 10 / 7 | all false (path resolve false, code 1) | 1 each | 0x30a |
    Every other count as STEP 2: stage 2 code 4 x4, point query 3,000 FAIL / 300 ok at load, no state-7 / compute
    false / equal ids / Kynapse error. So on DICE's own file no AI soldier moves: half get paths and stay put, half get
    none.
  - **STEP B, the z = 300 line in DICE's file (offline):** sector ids with -3,-7: z 200..300 -> 0x309, z 300..400 ->
    0x30a; both in the file (0x309: 166 areas, 383 nodes, 12,060 cells, bounds z 187.2..307.1; 0x30a: 160 areas, 337
    nodes, 7,579 cells, z 286.6..360.0). Every failing request starts in 0x30a (three with the target in 0x30a too,
    one with the target in 0x309), every working one starts and ends in 0x309. Every start and target lies on a DICE
    area (0.13-0.42 m; one target 1.5 m) and all of them - failing and working - are in DICE's main route island
    (7,305 nodes). The file has the routes; the runtime fails on requests starting in sector 0x30a.
  - **STEP C, the SectorOffsets asset:** DICE's console ONS_MP_002 bundle (Update #3, levels/ons_mp_002/
    level-00.fbrb, unpacked to work\xbox_dlc\o2) ships Precomputed/Infantry and Vehicle SectorOffsets, both XOffset
    -3, ZOffset -7 - the rule's value and the file's own ids. Napisal's PC port lacks it (no PC Onslaught archive
    has one). The PC runtime reads it: the level-load code at 0x00F20A83..0x00F20C8E builds
    "<level>/Precomputed/<kind>/SectorOffsets", loads it as a typed resource (call 0x004655D0) and passes its +0x1C
    as "SectorOffsetX" and +0x18 as "SectorOffsetZ" (then SectorSize, SectorOverlap) into the path-data
    configuration (the same four names are used again at 0x01090873..0x0109090C). No null check on the loaded object
    in that stretch and no crash, so the loader returns something when the asset is missing; which offsets the runtime
    then uses is not visible statically - a read-only probe at 0x00F20B48 (X) / 0x00F20BB0 (Z) would log them.
  - **Hypothesis (sharpened, not a finding):** the 4 failing units sit in sector 0x30a of DICE's file, on its main
    network. The port has no SectorOffsets asset; the runtime takes its sector offsets from that asset; with it
    missing, the offsets it uses differ from -3,-7, and a point lookup in 0x30a (at least) misses its sector - every
    request from there fails. It does not yet explain why 0x309 works; the probe above would show the values used.
  - **(f) decision rule that applies:** bots visible (A5), failing sector in one island with the working sector (B),
    asset missing and read by the runtime (C) -> the strongest baseline is DICE's file plus the ported SectorOffsets
    asset (-3,-7). That is a level-data edit - a separate approved step before (f), not done here.
  - **Log size:** this MP application log is about 170 lines now - ready to move to MP_APPLICATION_LOG.md; not split
    yet.
  - **Moved (STEP 0, OPFOR b2f11b2):** the entries above are verbatim from DEVELOPMENT_NOTES.md section 2. An old
    fragment that had sat after the last entry since 66de183 ("All 164 false results ..." / "The pathfinder's
    DataMode is Flat ..." - sp_004_b runtime notes) stays in section 2.
  - **STEP 1, the sector offsets the runtime uses (2026-10-20 18:12):** three probes (OPFOR 0a09f03, DLL 6a715c12;
    44/44 probes byte-checked against the executable offline and at load): after the SectorOffsets load (0x00F20AD2)
    and where XOffset / ZOffset are taken (0x00F20B48 / 0x00F20BB0). One launch, DICE's file 824862ef, level loaded,
    not played. Result, for both loads (Infantry, Vehicle): the loader returns a non-null object (056D3420 /
    056D3480, first word 014755F0 - presumably the PathdataSectorOffsets vtable; its Name fields point at empty
    strings) with +18h = +1Ch = 0; the runtime passes **SectorOffsetX = 0, SectorOffsetZ = 0**. (-3,-7) appears
    nowhere. A missing asset gives a default object with offsets 0,0 - not a crash, not the rule's values. Not yet
    explained: requests in sector 0x309 work with these offsets; only 0x30a fails. The launch was triggered by an F9
    press at 18:12:30, before the timer.
  - **STEP 2, why the working units "don't move" (offline, A5 log, with sp_004_b runs runS (NavKit file) and
    crashDICE (DICE's file) as the moving reference):**
    | run | unit | requests | true | follow branch (state 1) | path end EQUAL | start positions travel | targets |
    | A5 ONS_MP_002 | 784BE220 | 521 | 521 | 521 | 521 | 18.0 m | 1 |
    | A5 ONS_MP_002 | 77FEA750 | 266 | 266 | 266 | 266 | 12.7 m | 1 |
    | A5 ONS_MP_002 | 78C82AE0 | 229 | 229 | 228 | 228 (+1 DIFFERENT, the first: last point 0,0,0) | 10.9 m | 1 |
    | A5 ONS_MP_002 | 649C0F70 | 65 | 65 | 64 | 64 (+1 likewise) | 2.8 m | 1 |
    | sp_004_b runS | three units | 4,100 / 3,810 / 2,090 | all | all | all | 81 / 71 / 40 m | 8 / 6 / 6 |
    | sp_004_b crashDICE | three units | 4,056 / 3,606 / 2,338 | all | all | all | 81 / 70 / 46 m | 8 / 6 / 6 |
    The working units pass the follow gate exactly as the moving sp_004_b units do, and they walk: three reach their
    target (0.5 m at the end, 12.5 / 11.1 / 3.3 m away at the first request) within 2-8 s and stop requesting; one
    ends 2.8 m short. **Correction:** the A5 entry's "cm apart (no progress)" was wrong - consecutive requests are cm
    apart because the unit is walking; the totals are 3-18 m. So the mover works on DICE's file. What they lack is a
    second destination: one target each (sp_004_b: 6-8). The four 0x30a units never move (0.0 m; 14-29 m from their
    targets, 2-4 distinct targets each). Where they stop: not before or at the follow gate, not in the mover - after
    arriving, no new order comes. AI update (per frame) is muted early in every run (line limit), so it says nothing
    here.
  - **Combat (recorded, not investigated):** bots turned to face the player and did not attack (A5). On sp_004_b
    the squad's combat was not in question; whether this is DICE's file, the port's level logic or OPFOR's MP session
    is open.
  - **Open items:** combat (bots do not attack); one destination per defender (behaviour / orders after arrival);
    sampler coverage hole (z < -511); sector 0x30a resolution (STEP 3, pending approval); the SectorOffsets asset (EA
    content, local reference in work\xbox_dlc\o2 only, never committed or shipped).
  - **STEP 3, runtime sector-offset injection (2026-10-20 18:21):** `[dev] sector_offsets=<X>,<Z>` (OPFOR c0b2775,
    `src/dll/sectoroffsets.cpp`; DLL 38d4a6d4; documented in `src/common/opfor.ini` and `game\opfor.ini`): an
    observer of the STEP 1 probes at 0x00F20B48 / 0x00F20BB0 replaces the value about to be stored (eax, reloaded by
    the stub's popad) when the loaded object's own XOffset / ZOffset is 0; off when empty or 0,0 (the default). No level
    data or EA content involved; 44/44 probes byte-checked. Run: DICE's file 824862ef, sector_offsets=-3,-7, timer
    armed (F9 pressed at 18:21:35 before it fired), AI init 18:21:46, both loads (Infantry, Vehicle) "AI: sector
    offsets override X=-3 Z=-7 (asset was 0,0)", doSpawn 18:21:54, AI requests 18:22:02-18:22:22, exit(0) 18:22:27,
    no crash report; sector_offsets set back to 0,0 and gate_restore OK afterwards. User: the soldiers were frozen at
    their spawn point.
    | | A5, offsets 0,0 | STEP 3, offsets -3,-7 |
    | pathfinders | 8 | 23 |
    | requests | 1,155: 1,081 true / 74 false (all path resolve false code 1) | 6,737: all true, 0 false |
    | stage 2 results | code 4 x4 | code 3 (done) x50 |
    | point query (load time) | 3,000 FAIL / 300 ok | 3,000 FAIL / 300 ok |
    | targets | one each, ~3-12 m from the unit | 1-6 each, 67-145 m away for most |
    | walked in the run | 2.8-18 m (4 units), 0 m (4 units) | 0-59 m (22 units; ~20 s of AI activity) |
    Per unit, matched by spawn position (pathfinder addresses change every launch; the spawners used differ between
    runs, so only some units recur):
    | spawn (x, z), sector | A5 (0,0) | STEP 3 (-3,-7) |
    | 52, 316 (0x30a) | 18 req, 0 true, 18 resolve false, 0 m, 16.1 m short | 117 req, all true, walked 12.3 m, reached (0.3 m) |
    | 54, 324 (0x30a) | 39 req, 0 true, 0 m, 24.4 m short | 40 req, all true, walked 1.6 m, 10.5 m short |
    | 64, 326 (0x30a) | 7 req, 0 true, 0 m, 26.1 m short | 2 req, both true, 0 m, 7.0 m short |
    | 52, 308 (0x30a) | 10 req, 0 true, 0 m | not used this run |
    | 49 / 61 / 64, 292; 53, 295 (0x309, A5's working four) | all true, walked 2.8-18 m, 3 reached | not used this run |
    | 15 other 0x309 / 0x30a spawns (x 2..82, z 209..353) | not used | all true; walked 2.3-58.9 m, none reached (targets 67-145 m) |
    Reading: every request resolves with -3,-7, including the three recurring 0x30a units that failed every request at
    0,0 (one of them walks to its target); no 0x309 or 0x30a request fails. With 0,0 the AI got near targets and
    fewer pathfinders; with -3,-7 more units plan and they get far targets (the objectives' side of the map) - the
    offsets change more than resolution. The control (A5's four 0x309 units) could not be repeated unit for unit,
    because those spawns were not used; the 0x309 units used this time all resolve. The user's "frozen at spawn"
    against up to 59 m walked in the log: not reconciled - which soldiers were watched, and that the AI had ~20 s,
    are open.
  - **The 0x309 / 0x30a split:** with 0,0 only requests starting in 0x30a failed; with -3,-7 none fail in either. So
    the offsets are the cause of the 0x30a failures, and 0x309 resolves under both settings. Why 0x309 resolves with
    0,0 is not explained yet (e.g. which sector the runtime's lookup lands in with 0,0 for a point in 0x309, and
    whether that sector's data happen to cover it) - open; a probe of the point -> sector lookup would close it.
  - **One destination per defender (behaviour, separate):** with 0,0 each unit got one near destination; with -3,-7
    most got far ones - the destinations depend on the path-data set-up, so this item moves partly with the offsets.
    Still a level-logic / session question; not in the pathfinding work.
  - **(f) baseline:** STEP 3 works for resolution (0 failures, the recurring 0x30a units resolve) -> by the work
    order's rule, the baseline is DICE's file with sector_offsets=-3,-7, and NavKit's build runs with the same
    setting. Pending the user's re-confirmation.
  - **Open items:** combat (bots face the player, do not attack); destinations per defender; sampler coverage hole
    (z < -511); why 0x309 resolves with 0,0; the "frozen at spawn" observation vs the walked distances; the
    SectorOffsets asset (EA content, local reference only).
  - **STEP 3 repeated (the user's request):** run 2 (18:27) gave no data - the player never left the deploy screen
    (no doSpawn; kit / weapon selection until exit(0) at 19:32), and the AI makes no path request before the player
    spawns (as in every run). Run 3 (21:09, same set-up: 824862ef, DLL 38d4a6d4, sector_offsets=-3,-7, timer):
    override applied to both loads; doSpawn 21:09:59; states 5, 9, 14, 15; exit(0) 21:13:27, about 3.5 minutes in
    game; no crash report; sector_offsets back to 0,0 and gate_restore OK.
    User: some NPCs seemed stuck at spawn, but a sizeable group came forward and captured the objective by
    destroying one M-COM; none of them shot or attacked the player; after that first M-COM they shuffled in place;
    when the player attacked one, the others nearby aimed at him and did not fire.
    Log: 20 pathfinders at the same 20 spawns as STEP 3 run 1 (units recur with -3,-7). The go-to probes reached their
    10,000-line limit at 21:10:34, so requests are logged for the first 26 s only (21:10:08-21:10:34): 10,000 requests,
    all true; per unit walked 2.4-78.0 m toward targets 47-147 m away (8 units over 20 m; most targets ~75 m away,
    toward the mpobjective at 143.0, 284.6 - the M-COM the user saw destroyed), stage 2 code 3. After the mute:
    one pathfinder (80156E50, not among the 20 logged - it started after 21:10:34) failed 186 times from 21:11:17 to
    21:13:22 (path resolve false code 1, A8 = AC = -1, every ~0.7 s), all its targets within ~3 m of that mpobjective
    (x 140.3-145.6, z 281.9-286.7, sector 0x409), where DICE's file has ground at that height (0.27-0.45 m). Its
    start is not logged. No other failure exits (state-7, compute false, equal ids, Kynapse error: 0).
    Reading: with -3,-7 the AI resolve, advance about 75 m and complete an objective on DICE's file - the first
    ONS_MP_002 run where the mission progresses. Open: the unit failing around the destroyed M-COM; the shuffling
    after the first objective (behaviour); combat (they aim, never fire). For (f) the go-to probe limit is too small
    (20 units fill 10,000 lines in 26 s) - per-unit counters, or a higher limit, are needed to compare a full run.
  - **The SectorOffsets question is closed.** The PC port lacks Precomputed/Infantry/SectorOffsets; the runtime then
    uses 0,0 (measured); with 0,0 every request starting in sector 0x30a fails; with DICE's console values -3,-7
    injected (`[dev] sector_offsets`) every request resolves, and the AI advance and destroy an M-COM on DICE's own
    file. Not to be reopened; the only remaining part is why 0x309 resolved at 0,0 (open, minor).
  - **(f) baseline confirmed by the user:** DICE's 824862ef with sector_offsets=-3,-7, timer, 2-3 minutes; NavKit's
    build with the same settings and length; per-unit table matched by spawn (x, z). (f) claims path-resolution
    parity and per-unit arrival only - not long-range routing, combat or mission logic.
  - **STEP A, per-unit counters (OPFOR 39ab9af, DLL bd4c8d66; `src/dll/unitcounters.cpp`):** an observer of the
    existing probes (go-to 0x0107FE80: ecx, start arg1, target arg2+4; result 0x010B1C07; resolve false 0x0107F98D
    with code [esi+110h]; stage 2 0x0107FD0F code; state-7 0x0107FAAB / 0x0107FAFA; equal ids 0x0107FC0E /
    0x0107FC8F; compute false 0x0107F8D8 - pathfinder = esi) keeps per pathfinder: requests, true, false, resolve
    false by code (1 / 2 / other), stage 2 code 2 / code 4, state-7, equal ids, compute false, first / last request
    time, first / last start (x, z), first / last target (x, z), walked metres (sum over consecutive starts) and the
    last start's distance to the last target. Observers run before the line limits, so they count the whole run.
    `[dev] unit_counters_dump=1` logs one header and one line per pathfinder (sorted by requests) at exit (from the
    exit detour) and every `unit_counters_interval_s` (default 60) seconds; off by default; documented in both
    opfor.ini files. The probe observer slots went from 4 to 8 (six modules register one). 44/44 probes byte-checked.
    A dump example comes with the first (f) run (the AI plan no path before the player spawns).
  - **STEP B, the unit failing at the destroyed M-COM (80156E50, offline):** its start cannot be reconstructed from
    this log - it is not one of the 20 pathfinders logged before the go-to probes muted (it first appears at 21:11:17,
    43 s after the mute; a new pathfinder, possibly a respawned or later-spawned soldier), the resolver's two inputs
    (+220h, +2FCh) hold no area, and no other line carries its position. Hypothesis (a), "standing in a footprint
    DICE's file carves", is ruled out at the M-COM: DICE's file has ordinary ground there - nearest same-height cell
    0.28 m from the origin (143.0, 70.2, 284.6), 43 cells within 3 m (open ground nearby: 23-52), route nodes 1.26 m
    away in its main island (7,305 nodes); the M-COM Napisal placed there was not in DICE's console layout (STEP C,
    Fix 2 evidence), so nothing was carved. Its 186 targets are on that ground too. A8 = AC = -1 does not single out
    the start: every code-1 failure so far (A5, offsets 0,0, points on ground) had both -1. Classification: (b),
    cause undetermined; the counters log its first / last start in the next run. Not fixed.
  - **(f) run 1, DICE baseline (2026-10-20 22:19):** 824862ef, DLL bd4c8d66, sector_offsets=-3,-7,
    unit_counters_dump=1, timer; override on both loads; doSpawn 22:20:36; dumps at 22:20:08 (0 pathfinders - before
    the spawn), 22:21:08 (20), 22:22:08 (31), 22:23:08 (42) and exit 22:23:43 (42); exit(0), no crash report;
    settings back off and gate_restore OK afterwards. Totals (exit dump): 42 pathfinders, 94,701 requests, 94,586
    true, 115 false (all resolve false code 1); stage 2 code 4 124, code 2 0; state-7, equal ids, compute false 0.
    By outcome (reached = last start within 10 m of the last target; walked = sum over consecutive starts):
    | outcome | units | detail |
    | reached | 15 | 6 from spawns x 55-81, z 214-298 walked 108-184 m to the Fishing Port objective (144, 332), ending 0-6 m from
    it; 9 spawned there later (0-15 m) |
    | straight +z | 8 | x constant, z +24..+113 m; 7 end at z ~ 349-350 (x 44-56; DICE's ground ends at z 360.4), one (spawn 64,
    326) walked on to z 439.4, off the path data, and then failed 113 requests; targets 100-173 m east |
    | stopped | 18 | 2-308 m walked, 28-146 m short: the north-west four (x 2-22, z 342-353) 3-14 m; the village group
    (x 72-79) lined up at z ~ 249-252; others 37-104 m short |
    | still | 1 | |
    The 115 false: 113 by the unit off the map, 1 each by two straight +z units. User: some bots erratic - moved in a
    straight line off the map and got stuck on obstacles (the straight +z units); another group flanked and took an
    objective (the 15 reached); none initiated battle or attacked. The straight +z walking with targets to the east
    is unexplained - on DICE's own file, so part of the baseline, not NavKit's. The unit failing at the destroyed
    M-COM did not recur as such (no unit failed near 143, 284).
    Dump example (exit): `unit 79035760: 2158 2158 0 | 0 0 0 | 0 5 | 0 0 0 | 22:20:47..22:22:03 | (80.9,214.0) ->
    (145.2,331.6) | (149.3,331.3) -> (144.5,331.7) | 183.6 | 0.8`.
  - **Game mode:** ONS_MP_002 is Napisal's co-op Rush level on Valparaiso - its description sets GameMode
    gamemodes/goldrush (Rush); "Onslaught" is the origin of its path data (DICE's Xbox Onslaught DLC) and of its
    name. The AI attack and destroy M-COMs. Recorded here as "Rush (goldrush) on Napisal's ONS_MP_002".
  - **(f) run 2, NavKit's build (2026-10-20 22:29):** work\navkit\ons_mp_002\pathdata.hpd 5445e915 (offsets -3,-7,
    first sector id 1,1) installed by navkit.py install (DICE's kept as .opfor-orig), DLL bd4c8d66, sector_offsets=
    -3,-7, unit_counters_dump=1, timer; override on both loads; doSpawn 22:30:34; dumps every minute; exit(0)
    22:36:46 (about 6 minutes in game - run 1 had 3); no crash report; DICE's file restored (824862ef), settings off,
    gate_restore OK. User: the enemy bots attacked properly this time, from three directions and in groups.
    What (f) measures: per-request path resolution and per-unit walking / arrival on the same level, mission and
    offsets; not long-range routing quality, combat or mission logic. Matched times: run 1 dump at +2:32 after
    doSpawn, run 2 at +2:46. Targets come from the mission state, which differs between runs, so "reached" is
    against each unit's own last target.
    | | DICE (run 1, +2:32) | NavKit (run 2, +2:46) | NavKit (run 2, exit +6:12) |
    | pathfinders | 42 | 52 | 71 |
    | requests | 79,730 | 58,459 | 114,990 |
    | false | 72 (0.09 %) | 1,032 (1.77 %) | 2,914 (2.53 %) |
    | resolve false code 1 / stage 2 code 2 | 72 / 0 | 541 / 491 | 1,682 / 1,225 |
    | state-7 / equal ids / compute false | 0 | 0 | 0 |
    | reached / stopped / straight +z / still | 15 / 18 / 8 / 1 | 5 / 43 / 3 / 1 | 14 / 54 / 3 / 0 |
    Per unit, matched by spawn within 1.5 m (31 pairs): NavKit same 14, better 10, worse 7. Better: the north-west
    four (x 2-22, z 342-353) walked 224-247 m with NavKit (3-14 m with DICE's file), one reached; six of DICE's eight
    straight +z units walked toward the objectives instead (14-45 m short); two of the village group reached. Worse:
    the group spawning at x 80-82, z 209-226 walked 163-184 m to Fishing Port with DICE's file; with NavKit's they walk
    to (82-83, 254) and stop, failing 111-153 requests each (code 1); and three of DICE's arrivals (spawns x 55-64,
    z 292-298) stop 20-27 m short.
    Where NavKit fails (offline, both files): (1) at (83, 254) NavKit's nearest node is in its second network (1,351
    nodes), DICE's in its main one (7,305) - a NavKit route split the four x 80-82 units cannot cross; (2) both main
    targets, Fishing Port (147, 333) and the M-COM (145, 284), are mpobjective sites NavKit carves (ForbidPathfinding),
    so NavKit has no route node within 4 m of either (DICE: 2-3, its layout had no objects there); stage 2 code 2 (no
    node reached) stops units about 20 m short of them. Both are known classes (fragmentation; the order-inside-
    obstacle item recorded in spec 4.5).
    Verdict: DICE's file resolves better (0.09 % against 1.8-2.5 % false) and gets more units to their targets at
    matched time (15 against 5); NavKit's file gets more units walking (the north-west group, fewer straight +z) -
    matching the user's impression of a broader attack. Not parity.
  - **Work order "fix the two causes", STEP 1 - the "route split at (83, 254)" (offline):** reclassified - it is
    not a route split. An offline rebuild with the builder's state captured (content equal to the product build
    5445e915) shows:
    - the four units' spawns (x 80-82, z 209-226, y 82-84) and their target Fishing Port are in the same NavKit
      network (the main one, 4,178 nodes), as both are in DICE's main network (7,305) - start and target are
      connected in NavKit's graph. The earlier "(83, 254) is in NavKit's second network" took the nearest node at
      any height: that is the level 23-25 m above (y 95-104, NavKit's 1,351-node network, DICE's 2,188 - DICE has
      it separate too); between the two levels the kept ground ends at a drop of about 11 m (step rule: not
      connected) - real geometry;
    - the four units walk on NavKit's path to (82.1-83.2, y 76.9-77.4, 253.5-254.4) - ordinary ground in both files
      (low cells, main network) - and from there every request fails with code 1: [pathfinder+110h] = 1, the start
      point does not resolve to a node;
    - at those stop points NavKit's nearest route node by XZ is on the level above (0.5-1.8 m across, about 24 m
      up, network 1,351); its nearest node on the units' level is 4.7-6.2 m away, and the straight lines from the
      stop points to the six nearest same-level nodes all leave NavKit's ground (5-23 of 27-42 samples off;
      coarse - cells are about 0.8 m apart); DICE's nearest nodes there are all on the units' level, 2.4-3.6 m
      away, the nearest with an almost unbroken line (1 of 14 samples off).
    The rejecting term is the runtime's start resolution (0x0105ED80), not the builder's edge rule: either (a) its
    +-R gather box does not bound height and the node 24 m above is the nearest candidate, or (b) it bounds height
    and every same-level node within 15 m fails its straight-line test on the navmesh. Which one is not decidable
    offline. The four rule classes the work order listed (dedup, the 25-node prune, border owners, one-way
    portals) concern graph splits and do not apply. NavKit-side property behind it: node placement - no route
    node within about 4.7 m on the units' level under an upper level, where DICE has them at 2.4-3.6 m.
    Candidate (a new rule - not implemented): a route node within about 3 m of every walkable cell, by a straight
    walkable line, at least under stacked levels. Confirmation needs the resolver probes (node gather /
    candidate / accept, today filtered to sp_004_b's stairs targets) re-aimed at this point - a DLL change and one
    launch. Stopped for approval.
  - **Resolver probes at (83, 254) (2026-10-20 23:04, OPFOR 488061a, DLL 3643cda9):** filter on the query point only
    (within 1.5 m horizontally and 2 m in height of 82.5, 77.0, 254.0; candidates unfiltered), 4,000 lines each. The
    launch used NavKit's product build 5445e915 (installed by navkit.py install, DICE's kept as .opfor-orig), not
    DICE's file: the start failure at (83, 254) happens only with NavKit's file - DICE's units cross z 254 at x ~ 97.
    sector_offsets=-3,-7, unit_counters_dump=1, timer; exit(0) 23:09:00, no crash report; DICE's file restored,
    settings off, gate_restore OK. User: a group heading for objective B stopped in the middle of the clearing, unable
    to go on; the group heading for objective A got stuck on destructible props but captured it.
    Log: 4,000 gathers at the spot (23:05:10-23:06:40, the cap), R 15.00, 18-28 nodes gathered; 487 candidates, none
    on the upper level (y 72.9-82.8; 0 above y 95), rejection bits 00 (435) / 40 (52); 1,965 accepts, all "no
    checks" and all on the units' level - node 3807 (87.2, 76.1, 256.8; 5.0-6.0 m; sector 0x309, NavKit's main
    network of 4,178 nodes, 4 edges) almost always, node 3770 (78.4, 79.0, 248.8) a few times; no "none" accept.
    The four units (spawns x 80-82, z 209-226) again end at (82.1-84.0, 253.5-254.4) with 116-153 code-1 failures each
    (run 2: 111-153); four more from the same spawns stop there with no failures. 623 path resolve false (23:06:10-
    23:08:54), all code 1 with A8 = AC = -1, all toward Fishing Port (145.5-149.8, 329.8-334.7, 0.2-3.1 m from the
    mpobjective at 148.1, 332.2); the resolver's +2FCh input held no area in 623 / 623, its +220h input in 360 /
    623. The failing targets are on ground in both files (574 / 623 with a same-height cell within 0.45 m, NavKit and
    DICE alike), and 7,349 other requests to Fishing Port were logged before the go-to probe muted.
    **Classification: neither (a) nor (b).** The point -> node resolver 0x0105ED80 succeeds at the stop point every
    time: it bounds height (the node 24 m up is never a candidate) and accepts a same-level node of NavKit's main
    network. The code-1 failure comes from another part of the request not covered by these probes - e.g. the
    second lookup 0x01075FF0, or the point / area step (0x00F09360 / 0x0107ADD0 / snap 0x00F01250); the empty +2FCh
    input cannot decide it, as inputs are logged only on failures. Implication for the coverage rule: as designed
    (a node within 3 m of every walkable cell) it would not address this failure - the start already resolves to a
    good node. Correction: [pathfinder+110h] = 1 was read as "start"; with the start resolving, that reading is in
    doubt. Next evidence, if wanted: the point-query probe (0x00F093E2, its 3,000 failure lines are spent at load)
    and a probe on 0x01075FF0, aimed at this spot.
  - **Obstacle order rule (ORDER_NODES_IN_OBSTACLES, 3 m bound ORDER_IN_OBSTACLE_BOUND) - tried offline, not
    committed** (kept as suite stash@{0}). Reads the level's AreaOrder / PatrolOrder positions and patrol waypoints
    (ordercheck.order_points) - a different set from ORDER_NODES' AreaGeometryEntityData points (order_points.json),
    kept apart: the objective targets come from AreaOrder positions (Arm B 148.1, 71.2, 332.2), while the
    AreaGeometry points near the objectives sit at y 16.5-21.6 and none is within 15 m of the M-COM. Fires where the
    order's own column has no walkable area within 1 m of its height. Results: the campaign no-change check fails -
    sp_004_b, sp_01, sp_006 differ from their builds (the rule fired: nodes added 12 / 6 / 13; points without ground
    129 / 429 / 211 - campaign orders and waypoints off the ground too); on ONS_MP_002 it handles 7 points (2 nodes
    added - Arm B at 148.0, 71.0, 331.2 and 62.4, 90.7, -192.8; 5 with a node already near), but the build's node count
    stays 6,417 and the nearest node to Fishing Port stays 4.24 m: both added nodes got no links and were pruned as
    one-node islands (ORDER_MIN_ISLAND). The M-COM (143, 284.6) has no AreaOrder - its target comes from the M-COM
    object, not an order position - so the rule cannot reach it. Writer checks unchanged (sorted 57/57, zero-cost 0,
    owners 98.6 %); the parity / boundary step did not run (the reference file was moved by the restore while the
    check ran). Stopped per the work order: not committed.
  - **"Code 1 = start" is in doubt (2026-10-20):** [pathfinder+110h] = 1 (written at 0x0107F9B0) was read as "the start
    did not resolve". At (83, 254) the start's point -> node resolution succeeds on every request (1,965 / 1,965
    accepts of a same-level main-network node), yet the requests fail with code 1 - so code 1 is not to be read as
    "the start" until the sub-step that sets it is seen.
  - **Point-resolution probes (2026-10-20 23:18, OPFOR 0ff4659, DLL e9271bda, 50 probes byte-checked):** the request
    resolves a point in 0x00F095C0: point query 0x00F09360 (probe 0x00F093E2) -> node lookup 0x01086CE0, else the
    snap 0x00F01250 (a failed snap stores id -1 and returns true). 0x01086CE0 resolves one point: with no cached id
    it calls 0x0105C440 on the query object and fails at once if that returns 0, else the resolver 0x0105ED80 (0 =
    success); a cached id goes through the typed-slot getter 0x01075FF0 (4 instructions: [ecx + 10h + 4*[arg+0Ch]] -
    not a point lookup, so not probed); a second resolver call is the fallback; exits 0x01086DA3 (cached), 0x01086E26
    (found), 0x01086E32 (failed). 0x0105C440 walks the query chain (+40h) and returns true only if every link's status
    object reads 5 (done) with its failed (+38h) and aborted (+30h) bytes clear. Probes: the point query with its own
    filtered cap; snap entry and result (0x00F09680); node lookup entry and exits; the resolver probes widened to
    the target; all for points within 2 m of the stop point (82.5, 77.0, 254.0) or 3 m of Fishing Port (148.1, 71.2,
    332.2), 20,000 lines each.
    Run: NavKit's build 5445e915, sector_offsets=-3,-7, unit_counters_dump=1, timer; doSpawn 23:20:55 and 23:23:36;
    exit(0) 23:25:36, no crash report; DICE's file restored, settings off, gate_restore OK.
    | step | start spot | Fishing Port target |
    | point query | 370 ok / 643 FAIL | 8,830 ok / 2,053 FAIL (the failures about 1 m from the mpobjective origin) |
    | snap | 364 calls, all succeed | never called |
    | node lookup 0x01086CE0 | 560 calls: 140 found, 420 failed | 136 calls: 61 found, 75 failed |
    | ... failed with no gather (0x0105C440 = 0) | 273 | 27 |
    | ... failed after a gather, nothing accepted | 147 | 48 |
    path resolve false 555, all code 1, A8 = AC = -1 (23:22:00-23:25:30). The resolver's accepts: 5,872 no checks, 347
    checked, 38 fallback. (Pairing of resolver lines to lookups is approximate - the resolver probe keys on its own
    copy of the point; the no-gather failures are a clean group.)
    Units: the four of runs 1-2 (spawns x 80.4-82.5, z 209-226.5) reached their targets this time (final 4-7 m, walked
    166-711 m) with 15-42 code-1 failures each; three units from nearby spawners (x 81.7-83.2, z 216-230) stopped at
    (82.6-83.7, 254) with 36-56 each, toward (99-100, 154-156). The stop recurs at the spot, not with fixed units.
    **Classification: the node lookup fails** - most often at its query-chain check (0x0105C440: a link not done, or
    failed / aborted) before any gather, otherwise in the resolver without an accept. The point query is mixed and
    the snap succeeds where it runs; neither decides it. Not a geometry or node-placement question as such. Next, if
    wanted: a probe on 0x0105C440's false return logging the failing link (status, failed, aborted, its type), and
    the resolver's return value with its rejection mask on the after-gather failures.
  - **(83, 254) parked (user decision, 2026-10-20):** classified as a runtime query-chain-check failure at one spot
    (0x01086CE0 fails at 0x0105C440 before any node search in 273 of 420 start-side and 27 of 75 target-side
    failures; the rest in the resolver without an accept) - not NavKit data, not node placement, not the snap. It
    recurs at the spot, not with fixed units (three different units stopped there in the last run), and stays rare
    overall: 555 code-1 failures in 86,029 requests (0.65 %) that run. Kept as a known confound; not probed further.
    Separately, Fishing Port's destination point fails the point query on the objective's footprint (2,053 of 10,883,
    within about 1 m of the mpobjective origin) - a different problem; if it matters, a mission-layer question (the
    objective's own position is inside a footprint DICE's convention carves), not a pathfinding one.
  - **Stock MP_002 with force_ai (section 6; 2026-10-20 23:30):** pre-flight: no path data for mp_002 in the game
    (no Output\win32\ai\levels\mp_002 folder - stock MP ships none); DLL e9271bda (50 probes); opfor.ini
    level=Levels/MP_002, autostart=1, force_ai=1, sector_offsets=0,0 (no path data, so no sector numbering to
    correct), unit_counters_dump=1, navsample=0, probes=1; no crash report. The level is MP_002 Rush (its description
    sets gamemodes/goldrush; maps.ini Rush=Levels/MP_002), not Conquest.
    Log, in order: "force_ai: on - a level's HasAI is set before the AI start decides" (startup); trigger 23:30:26;
    state 5; "probe AI: server level load" 23:30:31; states 9, 14; doSpawn 23:30:50; unit counters 0 pathfinders at
    23:31:04, 23:32:04 and exit; state 15; exit(0) 23:32:17; no crash report. Absent: the "force_ai: level +3AE ..."
    line, "AI init started", "AI: set active", "AI: path data world"; 0 go-to requests, 0 point queries. User: no
    enemy bots seen.
    Why: AI: server level load (0x00574FB0) itself tests the level's HasAI byte at 0x00575046
    (cmp byte [level+0x3AE], 0 / je 0x005750B3) and, when it is 0, skips the AI init 0x005B33C0, the set-active
    0x005958F0 and the path-data world 0x005AF5F0. force_ai changes the byte inside 0x005958F0 - never reached when
    HasAI is false. So force_ai as built has no effect on a stock MP map, and the AI system never started.
    **Classification: none of the three cases - the section 6 question is not answered.** The test did not reach the
    spawners: AI was never turned on. Answering it needs HasAI set before 0x00575046 (e.g. force_ai observing the
    server level load, or a probe at 0x00575043), a DLL change; not done in this step. Settings restored
    (level=Levels/MP_005GR, autostart=0, force_ai=0, unit_counters_dump=0).
  - **How stock MP differs from Napisal's and DICE's Xbox levels (offline, the converted level files; the Xbox
    ONS_MP_002 bundle converted in work\xbox_dlc\o2):**
    | | PC stock MP_002 | Napisal ONS_MP_002 | Xbox ONS_MP_002 | Xbox ONS_MP_008 |
    | game mode | goldrush (Rush) | goldrush | onslaught | onslaught |
    | HasAI | false | true | true | true |
    | soldier spawners | 12: 11 human, 1 AI (disabled) | 160: 12 human, 148 AI (28 enabled) | 82: 4 human, 78 AI (all enabled) | 53: 3 human, 50 AI |
    | AreaOrder / PatrolOrder | 0 / 0 | 41 / 0 | 32 / 9 | 28 / 3 |
    | AreaGeometry | 769 | 774 | 421 | 303 |
    | objective objects | 10 mpobjective (+ dish, wall mount) | the same | none in the level file | 15 communicationstation |
    | mission objectives / capture points | 5 / 10 | 5 / 10 | 0 / 5 | 0 / 4 |
    | vehicle spawns / alternate spawns | 52 / 111 | 52 / 111 | 15 / 13 | 6 / 10 |
    | path data / SectorOffsets | none / none | DICE's console file / none | own / -3,-7 | own / -3,-5 |
    Stock PC MP is a human-only Rush level with no AI layer. Napisal's ONS_MP_002 is that level with an AI layer
    grafted on (HasAI, 148 AI spawners, 41 AreaOrders, DICE's console path data) and the PC Rush objectives and mode
    kept. DICE's Xbox Onslaught levels are authored separately (Onslaught mode, all AI spawners enabled, patrol
    orders, far fewer spawn points and vehicles, their own objective set, path data and SectorOffsets).
    Consequence for section 6: forcing HasAI on stock MP_002 would start the AI system, but the level has one
    disabled AI spawner and no orders - nothing to spawn or direct. Bots on stock maps need what Napisal added
    (AI spawners, orders, path data with its sector offsets, HasAI) supplied by OPFOR's bot layer or an import step.
  - **force_ai fixed (OPFOR 361b95b, DLL ed7361c8, 51 probes byte-checked):** a probe at the server level load's own
    HasAI test 0x00575046 (cmp byte [ecx+3AEh], 0 - bytes 80 B9 AE 03 00 00 00, 7 bytes, position independent; ecx =
    the level data), and force_ai's observer sets the byte there, before the relocated compare reads it; the
    observer at 0x005958F0 stays (harmless when reached; it confirms the byte). force_ai=0 leaves both unmodified.
    One branch earlier in that function (jne at 0x00575031 -> 0x005750DF) can bypass the test; the new probe logs
    once per level load whether the test is reached. Confirmation launch on stock MP_002: not run (optional, pending
    the user's go).
  - **Combat - why the AI aim and never fire (offline diff, 2026-10-20):** AI spawners (SoldierSpawnEntityData,
    SSAiPlayer) of Napisal's ONS_MP_002 against DICE's Xbox ONS_MP_002 and three campaign levels with working AI:
    | field | Napisal ONS_MP_002 (148) | Xbox ONS_MP_002 (78) | sp_004_b (96) | sp_01 (189) | sp_006 (131) |
    | SoldierKit | MP player kits: us/assault 55, us/support 47, us/demolition 23, ... | absent | absent | absent | absent |
    | Template | defaultsoldier 148 | absent | absent | absent | absent |
    | Squad (array -> SquadEntityData) | empty | 54 of 78 in a squad | 21 in a squad | in squads | in squads |
    | Team | Team1 146, Team2 2 | Team2 78 | Team2 91, Team1 4 | Team2 168, Team1 21 | Team2 128 |
    | Enabled | 28 true, 120 false | 78 true | 91 true | 184 true | 131 true |
    | Amount | 0 | 1 (55), 0 (23) | 1 | 1 | 1 |
    | SpawnEnemyRadius | 2 | 20 | 20 | 20 | 20 |
    | SpawnDelay | 40 (142) | 0-2 | 0-5 | 0 | 0-5 |
    | SpawnSoldierFromBeginning | true 137 | false | false 93 | false 186 | false 128 |
    | InitializedSpawnDelay | 0 / 10 / 5 | 0 | 0 | 0 | 0 |
    | OnSpottedType, SoldierSquadId, PlayerType, AllowMulipleSpawn | same everywhere (OSPlayer, SquadNone, SSAiPlayer, false) | | | | |
    SquadEntityData objects: Napisal's ONS_MP_002 0 (stock MP_002 0); Xbox ONS_MP_002 17 (54 soldiers listed;
    BaseReadiness RLNone 11 / RLReady 5); sp_004_b 16 (21; RLNone 13, RLReady 2, RLCombat 1); sp_01 20 (30; RLCombat
    14, RLPatrol 4). TeamEntityData: Napisal's three teams carry Order_* fields all null (Team1 = objects/teams/us,
    Team2 = ru); the Xbox level's carry no Order_* fields; SquadData MaxPlayerCount 4 x 18 in both.
    Candidates (not proven): (1) no squads - DICE puts its AI in SquadEntityData with a BaseReadiness (readiness
    level), Napisal's level has none: soldiers outside any squad / readiness level may perceive and aim but never
    escalate to firing; (2) the AI carry multiplayer player kits and the defaultsoldier template, which DICE's AI
    spawners never set. Smallest tests (level-data edits on OPFOR's game copy, reversible; awaiting approval): (A)
    clear SoldierKit and Template on the 28 enabled AI spawners; (B) add SquadEntityData for them with BaseReadiness
    RLCombat. (A) is the smaller edit; (B) follows DICE's structure.
  - **Navigation Studio reference and anomaly overlays (suite fceab6e, 07c4158; read-only):** `studio.py <level>
    --compare level:<lv> | xbox:<lv> | <xml>` draws a reference level's AI layer (spawners by type / enabled,
    AreaOrders, patrol chains, objective objects, the reference's path-data outlines; HasAI and SectorOffsets in the
    panel) on a target level, also one without path data; selecting a marker draws the line to the target's nearest
    NavKit node; `overlay.py` gives the same as JSON. The anomaly overlay of a NavKit build colours islands by size
    and flags spawns on islands under 25 nodes, orders without a node within 15 m, sliver areas, lonely nodes.
    First use: none of Napisal's 28 enabled AI spawners lies within 3 m of a DICE console spawner (median 58.9 m);
    38 of his 41 AreaOrders sit on the PC Rush objectives (3 nearer a console AreaOrder) - his AI layer is his own
    placement on the PC Rush layout. Campaign sanity: spawners / AreaOrders / patrol waypoints without a node -
    sp_004_b NavKit 7 / 31 / 0, DICE 7 / 39 / 0; sp_01 NavKit 52 / 56 / 2, DICE 55 / 58 / 3 - DICE's working files
    have as many, so these classes are read against DICE's file, not as absolutes.
  - **Combat test (B): squads with a combat readiness level (2026-10-21).** Structure first (1a / 1b, offline). The
    squad object is SquadEntityData (Name, Enabled, SquadId, BaseReadiness, SquadStartDispersed, Transform, Components,
    Soldiers -> spawners), not SquadData (MaxPlayerCount only); spawners join a squad through their Squad array, and
    SoldierSquadId is SquadNone on every AI spawner of every level, DICE's included. LevelData.Objects lists every
    squad; orders (AreaOrder, PatrolOrder, SearchAndDestroy, Interlude) reference squads in DICE's levels.
    | level | SquadEntityData | BaseReadiness | AI spawners in a squad (Squad array) | SoldierSquadId | team Order_* |
    | sp_004_b | 16 | RLNone 13, RLReady 2, RLCombat 1 | 21 of 96 | SquadNone | no TeamEntityData |
    | sp_01 | 20 | RLCombat 14, RLPatrol 4, RLReady 1, RLNone 1 | 30 of 189 | SquadNone | none |
    | sp_006 | 23 | RLCombat 9, RLNone 14 | 38 of 131 | SquadNone | none |
    | Xbox ONS_MP_002 | 17 | RLNone 11, RLReady 5, RLCombat 1 | 54 of 78 | SquadNone | fields absent |
    | Napisal ONS_MP_002 | 0 | - | 0 of 148 | SquadNone | all null |
    The edit (`src/tools/onslaught/apply_combat_squads.py`, OPFOR 8b4daee; --apply / --revert / --plan; OPFOR's
    game copy, both ons_mp_002 level bundles, Dist and Package): the 28 enabled AI spawners in 7 groups of 4 (nearest
    neighbours); per group the nearest of DICE's Xbox ONS_MP_002 squads, grafted (DbxEdit) from a scratch copy of the
    console file in which the squad keeps one soldier renamed to the group's first spawner (so the graft brings the
    squad alone and its arrays keep an item to copy); BaseReadiness RLCombat; Transform from the group's first
    spawner; the other three soldiers added; each spawner's Squad array set to its squad; the squad added to
    LevelData.Objects. Orders not wired. Built-in check and DbxEdit check: 0 errors (31 warnings, references to other
    bundles). Hashes: Dist 5be78150 -> c17f04c4, Package 04bc660a -> 01242fe7; revert restores both; a second apply
    gives the same hashes (deterministic).
    Launch (2026-10-21 09:58): DICE's path data 824862ef, DLL ed7361c8, force_ai=0, sector_offsets=-3,-7,
    unit_counters_dump=1, timer; AI init, both overrides, doSpawn 09:58:41, exit(0) 10:02:25, no crash report; 41
    pathfinders, 107,735 requests, 203 false (code 1), outcomes reached 7 / stopped 24 / straight +z 10. Reverted,
    gate_restore OK, settings off. User: the level played as before, and they still did not fire.
    **Classification: bots still do not fire after (B)** - squad membership with RLCombat (without orders addressed
    to the squads) is not the cause, or not the whole of it. The campaign question - do campaign AI fire normally in
    the user's play - is not answered yet; it is the deciding input for the next step (engine / OPFOR vs Napisal's
    graft). Next candidates, one per launch: (A) the multiplayer kits / defaultsoldier template on the AI spawners,
    then a combat tracer (per-frame telemetry of one bot's combat decision chain).
  - **User (2026-10-21): campaign AI fire normally in their own play** (sp_004_b, Operation Aurora included) - the
    cause is in Napisal's level data, not the engine or OPFOR.
  - **Test (A) offline step - stopped before editing (2026-10-21).** Correction to 2d7acbd: that diff (and the first
    pass of this one) read only fields written name-first; DICE writes ref fields ref-first, so DICE's SoldierKit and
    Template were reported "absent". Re-read with attributes in any order (28 enabled Napisal AI spawners against
    the AI spawners of DICE's Xbox ONS_MP_002 and three campaign levels):
    | field | Napisal (28 enabled) | Xbox ONS_MP_002 (78) | sp_004_b (96) | sp_01 (189) | sp_006 (131) |
    | SoldierKit | MP player kits: us/assault 10, us/support 8, us/demolition 5, us/recon 5 | AI kits: ons_ru_ai/ai_ru_assault 20, ai_ru_rpg 13, ai_ru_support 11, ai_ru_assault_an94... 7 | AI kits: sp_ru/sp_ru_assault 36, sp_ru_rpg 28, sp_ru_demo 16, ... | AI kits: beach/sp_jp/sp_jp_smg 55, ... | AI kits |
    | Template | templates/defaultsoldier 28 | ons_templates/ons_assault_template 28, ons_rpg_template 18, ons_support_template 16, spawntemplate_enemy_tankdriver 5 | spawntemplate_enemy_demo 37, _grunt 36, _support 9, ... | spawntemplate_enemy_grunt 139, null 24, ... | spawntemplate_enemy_* |
    | SpawnEnemyRadius | 2 (Napisal only) | 20 | 20 | 20 | 20 |
    | SpawnDelay | 40 (Napisal only) | 0-2 | 0-5 | 0 | 0-5 |
    Every other field matches values DICE's AI spawners use. defaultsoldier appears once in DICE's four levels
    (sp_01). 1b: Template defaultsoldier is a SoldierSpawnTemplateData (an AI template, not a loadout) whose Sensing
    is DefaultSoldierSensing - DebugText "FAIL No Template", ViewDistance / HearingDistance / MaximumAlertDistance /
    MaximumReadinessRaiseDistance 0, ReadyFOVMultiplier 0, CombatFOVMultiplier 0, SeeingDistance 55 (identical in
    mp_common and sp_common) - against DICE's Enemy_Grunt_Sense (alert 48, readiness raise 128, hearing 48, view
    25 / 40 / 55, ReadyFOVMultiplier 3.5, CombatFOVMultiplier 6). Its Behaviour (DefaultSoldierBehaviour) holds normal
    combat values. SoldierKit us/assault is a multiplayer player soldier (SoldierEntityData with weapons, 117 weapon
    unlocks, specializations, PlayerEntryComponentData), not an AI kit. DICE's ONS AI kits and templates
    (ons_ru_ai, ons_templates) are not in the PC data (common bundles, Napisal's bundles) - presumably why Napisal used
    MP kits and DefaultSoldier; DICE's campaign ones (sp_ru_*, spawntemplate_enemy_*) are in sp_common.
    **1c: stop.** Test (A) as designed ("null them, as DICE's AI do") rests on the wrong reading: DICE's AI set an AI
    kit and an AI template. The leading candidate is now the template alone - DefaultSoldierSensing (perceive at
    55 m, combat field of view 0, no alert / readiness raise) matches "turn to face, never fire". A null template is
    not a clear alternative (DefaultSoldier reads as the engine's no-template fallback). Proposed single-variable
    test (A'), awaiting approval: Template -> objects/soldiers/templates/spawntemplate_enemy_grunt (sp_common, a
    DICE campaign AI template) on the 28 enabled spawners, kits untouched; risk: sp_common must be resolvable on this
    level (DefaultSoldier itself is an sp_common partition the level already references, which suggests it is).
  - **Combat test (A'): a real AI template, packed into the level bundle (2026-10-21) - THE AI FIRE.**
    *Correction to 2d7acbd, restated:* that diff read only name-first fields and reported that DICE's AI spawners
    set no SoldierKit / Template. They do: AI kits (ons_ru_ai/*, sp_ru/*, sp_jp/*) and AI templates
    (ons_templates/*, spawntemplate_enemy_*); defaultsoldier appears once in DICE's four reference levels. Read
    the table in the test (A) entry above, not 2d7acbd.
    1a / 1b - the two candidate chains (no further refs in either; AllowedKits / AllowedAppearances empty):
    | | ons_assault_template (Xbox mp2_common only) | spawntemplate_enemy_grunt (PC sp_common) |
    | Sensing | Ons_Infantry_Sense: alert 24, readiness raise 128, hearing 48/48/48/12, view 35/50/55, seeing 25, ReadyFOV 3.5, CombatFOV 6 | Enemy_Grunt_Sense: alert 48, readiness raise 128, hearing 48/48/48/12, view 25/40/55, seeing 25, ReadyFOV 3.5, CombatFOV 6 |
    | Behaviour | Ons_Assault_Bhv: TurnAgainstTarget 64, bursts 2-3, accuracy 1, urgency 0 | Enemy_Grunt_Bhv: the same |
    The campaign template was used (PC-native, proven in the campaign; the ONS one is console data); ONS parity is a
    follow-up.
    1c - runtime availability: package.mft gives ONS_MP_002's level-00.fbrb four load targets - its own Dist and
    Package bundles, mp_common, package nam_common; **not sp_common**. DefaultSoldier.dbx is in sp_common (and some
    campaign level bundles, and ons_mp_005gr's Package bundle) only; mp_common has DefaultSoldierSensing /
    DefaultSoldierBehaviour but not DefaultSoldier itself. So Napisal's Template ref
    (objects/soldiers/templates/defaultsoldier) most likely does not resolve on ONS_MP_002 - his AI there ran with no
    template, or the zeroed fallback; either reads as "aim, never fire". On ons_mp_005gr he packed DefaultSoldier,
    SpawnTemplate_Enemy_DeafNotBlind, Enemy_DeafNotBlind_Sense and Enemy_Demo_Bhv into the level's own Package
    bundle (the pattern; campaign_fill.ps1 does the same for ons_mp_004). Probe-first (null vs zeroed template) was
    skipped by decision: either answer leads to the same fix.
    The edit (`src/tools/onslaught/apply_ai_template.py`, OPFOR bb6274d; --apply / --revert / --plan; OPFOR's game
    copy, both ons_mp_002 level bundles): sources from the user's own `game\Dist\win32\levels\sp_common\level-00.fbrb`
    (unpacked to work\combat_a\sp_common_src; byte-identical to work\navkit\common\sp_common - no drift):
    | partition | primary instance |
    | Objects/Soldiers/Templates/SpawnTemplate_Enemy_Grunt.dbx | 2EEDBEF1-52DE-4B20-819C-E71097C15CBE (Sensing -> ai/enemy_grunt_sense/39cfde85-..., Behaviour -> ai/enemy_grunt_bhv/fe4a0390-...) |
    | Objects/Soldiers/Templates/AI/Enemy_Grunt_Sense.dbx | 39CFDE85-7DE4-4960-A4E0-338875585542 |
    | Objects/Soldiers/Templates/AI/Enemy_Grunt_Bhv.dbx | FE4A0390-6F39-420A-975B-F1587A2245C4 |
    The three are added as entries of both level bundles, their manifest lines (`<name>|<non-resource>|00010000|
    <size>`) taken from sp_common's fbrb.manifest and appended at its end (entry order matters; FbrbTool list shows
    them as the bundles' last three entries). The Template field of the 28 enabled SSAiPlayer spawners becomes
    `objects/soldiers/templates/spawntemplate_enemy_grunt/2eedbef1-52de-4b20-819c-e71097c15cbe` (the string
    sp_004_b uses 36 times). Built-in check: exactly 28 lines of the level XML differ, each a Template line; kits,
    SpawnEnemyRadius, SpawnDelay and the 120 other spawners unchanged. DbxEdit check: 0 errors, 0 warnings.
    **Two deviations from the work order, both approved:** (1) *no graft* - grafting the template instances into
    ONS_MP_002.dbx would leave the external ref pointing at a partition that still does not exist (or put the
    template guids into the level partition, colliding with any later pack); the partitions are packed as their
    own bundle entries instead, as on ons_mp_005gr. Do not retry grafting for this. (2) *copyfield, not setfield* -
    a trial setfield on the Template field reported "1 field(s)" but wrote the value as element text and left the
    ref unchanged (`<field name="Template" ref="...defaultsoldier/...">...spawntemplate_enemy_grunt/...</field>`);
    the Template is copied from sp_004_b spawner 021A4205-CC24-456D-A440-AF5996512A0E (whose Template is the
    target), which writes a real ref (ref-first, as DICE writes it).
    Hashes: Dist 5be78150 -> 69136a85, Package 04bc660a -> 2919aaf9; revert restores both; a second apply gives
    69136a85 / 2919aaf9 again (deterministic). Dist\win32\bundleManifest (a3601794) and package.mft (65aeffa5)
    unchanged by the apply.
    Launch (2026-10-21 10:40:59): DICE's path data 824862ef, DLL ed7361c8, force_ai=0, sector_offsets=-3,-7,
    unit_counters_dump=1, navsample=0, probes=1, timer; AI init 10:41:33, both overrides X=-3 Z=-7, doSpawn 10:41:40
    and 10:42:24, exit(0) 10:43:16, no crash report; no log line about a failed partition load or an unresolved
    template. Exit dump: 32 pathfinders, 44,239 requests, 12 false (the session was about 1.5 min of play; test B's
    41 pathfinders / 107,735 requests were over 3.5 min); per-unit movement as in test B (same spawn groups, same
    targets) - the counters do not measure combat.
    **User: "The enemy AI fired at me and performed just as I had hoped. I'm not entirely sure if they take cover at
    all, but the level loaded and played normally and the enemy AI did advance towards the objectives and attempt
    to capture them."** Reverted (5be78150 / 04bc660a), gate_restore OK (824862ef), opfor.ini back to MP_005GR,
    autostart 0, force_ai 0, sector_offsets 0,0, unit_counters_dump 0; no crash report.
    **Classification: bots fire after (A') - the AI template was the cause, and packing it is the fix.** First-launch
    observation: fire seen at the player and objectives advanced on; whether the fire is sustained across all units
    and whether they use cover is not yet validated.
    **Import rule:** a Napisal-style ONS port must pack an AI template (SpawnTemplate_Enemy_Grunt or the appropriate
    one) and its Sensing / Behaviour partitions into the level's own bundle, and set Template on its AI spawners
    (copyfield from a campaign spawner, not setfield). ons_mp_005gr already carries packed templates (Napisal);
    ons_mp_002 did not (fixed by apply_ai_template.py, not yet part of the import step); ons_mp_004 / ons_mp_008
    need the same check before their AI will fire.
  - **Correction to the import rule above (2026-10-21, offline audit of all four ONS maps):** the package.mft
    blocks for each level-00.fbrb, the template entries in each level bundle, and the Template / SoldierKit of each
    level's AI spawners:
    | map | level-00 load targets | AI spawner Template | packed templates |
    | ons_mp_002 | own Dist + Package, mp_common, package nam_common - **no sp_common** | defaultsoldier (28 enabled) - does not resolve | none (apply_ai_template.py packs the grunt chain) |
    | ons_mp_004 | own, mp_common, **sp_common**, opfor_ons_mp_004 | defaultsoldier (23 enabled of 69; kits ru/*) - resolves to the placeholder | SpawnTemplate_Enemy_DeafNotBlind (Dist; not referenced by the spawners) |
    | ons_mp_005gr | own, mp_common, **sp_common** | defaultsoldier (the only template string in its level file) - resolves to the placeholder | DefaultSoldier, SpawnTemplate_Enemy_DeafNotBlind and their AI partitions (Package) |
    | ons_mp_008 (OPFOR's port) | own, mp_common, sp_common, package mp2_common | DICE's: ons_assault / sniper / support / demo / rpg templates, enemy turretmonkey / tankdriver, longsight_360scripted; kits sp_ru/* | ONS_Templates (11 entries, Package); SectorOffsets (Package) |
    So: (1) only ONS_MP_002 needs the *pack* (its level does not load sp_common); (2) ONS_MP_004 and ONS_MP_005GR
    need the *Template swap* only - their DefaultSoldier resolves, but it is the "FAIL No Template" placeholder, so
    their AI are expected to aim and not fire (untested); (3) Atacama does **not** "already have this" - Napisal
    packed DefaultSoldier there, i.e. the placeholder; (4) Nelson Bay already uses DICE's console templates and AI
    kits. Sector offsets for the two untested maps: ons_mp_004 -3,-5 (the rule; matches DICE's ids), ons_mp_005gr
    -9,-4 (its path data is DICE's ons_mp_005 file, 9a001797, whose console asset is -9,-4); ons_mp_008 carries the
    asset. Corrected rule: *give every AI spawner a real AI template, and make sure the template's partitions are
    in a bundle the level loads - pack them only when they are not.* The whole procedure is written up in
    `ONSLAUGHT_PROCEDURE.md`.
  - **SectorOffsets asset instead of the override (2026-10-21, `src/tools/onslaught/apply_sector_offsets.py`, OPFOR
    e15d8d8).** *How the offsets are computed - correction:* from the installed path data's own sector ids (per
    sector floor(centre / 100) - grid id, the most common value), not the extent rule. Validated against every
    shipped PC asset (the user's campaign levels and OPFOR's Nelson Bay):
    | method | infantry (14) | vehicle (13) | total |
    | sector ids | 14 / 14 | 13 / 13 | 27 / 27 |
    | extent rule floor(min / 100) - 1 | 14 / 14 | 6 / 13 | 20 / 27 |
    The extent rule is wrong on 7 of 13 vehicle files (sp_003_b, sp_005_b, sp_006, sp_007, sp_008, sp_01, sp_03) and on
    ONS_MP_002's vehicle file (rule -2,-7; sector ids and DICE's console asset -3,-7). The earlier "all 15 shipped
    values follow the rule" (Fix 1 entry) was checked on infantry only. NavKit's own files are numbered by its own
    offsets, so Fix 1 stays consistent for NavKit builds; for DICE's files the sector ids are the reference.
    Computed: ons_mp_002 infantry -3,-7 (82 % / 100 % of sectors agree), vehicle -3,-7 (100 / 95); ons_mp_004 -3,-5
    both; ons_mp_005gr infantry -9,-4, vehicle -9,-3 (the rule gave -7,-3). The asset: a
    GameSharedResources.PathdataSectorOffsets partition written by OPFOR - Name
    `Levels/<LEVEL>/Precomputed/<Kind>/SectorOffsets` (the engine's string at 0x014A93D0 is `/Precomputed/`; DICE's
    own Name fields say `precomputed`, so the lookup ignores case or goes by entry path), MemoryReportGroup_default,
    XOffset, ZOffset; guids UUIDv5 (NAMESPACE_URL, `opfor:sectoroffsets:<level>:<kind>:partition|instance`; ons_mp_002
    infantry 35BF602B-9459-5776-92DB-06DEE4395FE3 / C2E642B2-764D-516D-8C80-D29F7D5B5396, vehicle
    14DCA93D-75AE-53EC-9E7F-6B2CE1547A26 / 8E0C9305-811C-5786-9C8A-8E0BF1109D8A). Built with DbxEdit import: a
    plain import typed the new XOffset / ZOffset as decimals (big-endian floats; DICE's are big-endian 4-byte
    integers) - new fields take no type from `--types` (a DbxEdit limitation). Workaround: import under the reference
    asset's guids (the user's own sp_004_B infantry asset, in work\ only) so the fields are "changed values" and keep
    the integer type, then `replace` the instance guid and `partguid`; the reference's string table stays (two unused
    strings, its partition guid and name). Entries `Levels/<LEVEL>/Precomputed/<Kind>/SectorOffsets.dbx` appended at
    the tail of both level bundles; DbxEdit check 0 errors (each asset; the level against each unpacked bundle: 0
    errors, 31 warnings as before); package.mft / bundleManifest unchanged. Hashes ONS_MP_002: Dist 5be78150 ->
    21b5e13f, Package 04bc660a -> dea4a9e3; revert restores; second apply identical; an apply on top logs "already
    applied". Each apply records its installed hash; a revert refuses if the bundle changed since.
    Launch (2026-10-21 11:32:56, STEP 1c): sector offsets applied first, the template fix on top (Dist 521044e2,
    Package a02e7eca); **sector_offsets=0,0** (override off), DICE's path data 824862ef, DLL ed7361c8, timer. Log: AI
    init 11:33:30; both loads "sector offsets load handle ...; object X(+1Ch)=-3 Z(+18h)=-7" and "X value=-3",
    "Z value=-7" - the runtime reads the asset; 0 override lines; doSpawn 11:34:46 and 11:36:25; exit(0) 11:36:52;
    no crash report. Exit dump: 34 pathfinders, 62,390 requests, 55 false. **User: "the bots advance on objective,
    play normally, and fire at me."** **Classification: the asset works - ONS_MP_002 no longer needs [dev]
    sector_offsets.** Restored: template revert (-> 21b5e13f / dea4a9e3), offsets revert (-> 5be78150 / 04bc660a),
    gate_restore OK, opfor.ini defaults.
    **Found while preparing STEP 2:** the Template swap so far covers the AI spawners *enabled at level start* (28 of
    148 on ONS_MP_002). 112 of the 120 disabled ones (ONS_MP_004: 47 of 48) are targets of event connections - the
    level logic switches them on later (Rush stages), still with DefaultSoldier. Both launches stayed in the first
    stage. Scope decision taken to the user.
  - **Import with both fixes (2026-10-21, OPFOR dcacc52; offline).** User decision on scope: swap by template, not
    by Enabled - every SSAiPlayer spawner whose Template is defaultsoldier; null and real templates stay; the
    built-in check asserts that exactly that many Template lines changed. `apply_ai_template.py` takes `--level`
    and decides per level from the level's own package.mft block (BundleSource game:levels/<lv>/level-00.fbrb):
    | level | load set | path | Template fields | DbxEdit check |
    | ons_mp_002 | own Dist + Package, mp_common, package nam_common | pack+swap | 148 (28 enabled, 120 disabled) | 0 errors |
    | ons_mp_004 | own, mp_common, sp_common, opfor_ons_mp_004 | swap | 69 (23 / 46; 2 null left alone) | 0 errors |
    | ons_mp_005gr | own, mp_common, sp_common | swap | 84 (24 / 60; level file in the Package bundle only) | 4 errors, the original's |
    | ons_mp_008 | own, mp_common, sp_common, package mp2_common | skip (DICE's console templates) | - | - |
    `import_onslaught.bat` runs, per level after campaign_fill, `apply_sector_offsets.py --apply --level <lv>` then
    `apply_ai_template.py --apply --level <lv>` (stops if Python is missing). Both scripts keep a backup and the
    hash they installed per bundle: a bundle already fixed is left as it is; markers on a bundle that is its
    original again (robocopy restores Napisal's files on every import) are dropped and the fix applied again;
    anything else stops. The template script's check was "0 errors"; the first batch run stopped on ONS_MP_005GR,
    whose unedited level file already has 4 (3 CutsceneVehicleEntityData EntitySpace and 1 SequenceData event
    target pointing at instances not in the file) - the rule is now "the same errors as the original".
    Verification on OPFOR's game copy (backed up first to work\import_backup, 1.1 GB - deleted 2026-11-20, every file
    having another copy: DEVELOPMENT_NOTES.md, "work\ clean-up (round WK1)"; the import run twice - the
    first stopped at 005GR, the second ran through from Napisal's originals):
    | bundle | before | + offsets | + template |
    | ons_mp_002 Dist | 5be78150 | 21b5e13f | 3de42ccf |
    | ons_mp_002 Package | 04bc660a | dea4a9e3 | 8d6b3dc3 |
    | ons_mp_004 Dist | 7a707835 | 21390df9 | c7967b33 |
    | ons_mp_004 Package | 30379b03 | 84527891 | 33be5520 |
    | ons_mp_005gr Dist | 04cb0f45 | b01f83d8 | (no level file) |
    | ons_mp_005gr Package | d9217645 | 515cad48 | 8a358105 |
    Both runs gave the same hashes (deterministic). The SectorOffsets entries (and on 002 the three template
    partitions) are the last entries of each bundle; the built level files hold no DefaultSoldier spawner (002: 148
    grunt; 004: 69 grunt + 2 null; 005GR: 84 grunt). The scripts run again directly: "already applied" on every
    bundle; ons_mp_008 skipped. Unchanged: ons_mp_008's eight bundles, package.mft, bundleManifest,
    opfor_ons_mp_004, all path data. A re-run of the batch is not a pure no-op (robocopy puts the originals back
    first) - it rebuilds to the same hashes.
    **Found: the import drops Nelson Bay's level description.** merge_startup.ps1 rebuilds startup-00.fbrb from the
    stock original plus the three ONS descriptions (6a6902a5 -> fff01d4a), so the hand-added ONS_MP_008_description
    is lost - pre-existing, made visible by the re-run. startup-00.fbrb restored from the backup (6a6902a5, all four
    descriptions). Open issue; fix proposed, not made.
  - **ONS_MP_004 with the import's fixes (2026-10-21 12:00:19, STEP 3).** Pre-flight: Dist c7967b33, Package
    33be5520 (swap + both assets); path data 7888c25f / 71cb144b (DICE's console files, no NavKit build); DLL
    ed7361c8; startup-00.fbrb 6a6902a5 with all four ONS descriptions; opfor.ini level=Levels/ONS_MP_004,
    autostart=1, sector_offsets=0,0, unit_counters_dump=1 (interval 60 s), force_ai=0, navsample=0, probes=1; no
    crash report. Log: AI init 12:00:52; both loads "object X(+1Ch)=-3 Z(+18h)=-5", X value -3, Z value -5 (the
    asset); 0 override lines; no template or partition failure line; doSpawn 12:01:20, 12:02:18, 12:05:09;
    pathfinders at the dumps 0 (12:01:19), 0 (12:02:19), 4 (12:03:19), 21 (12:04:19), 27 (12:05:19), 27 (12:06:19),
    28 at exit (19,479 requests, 352 false); first requests spread 12:02:35-12:06:19, 11 at 12:03:23 - a gradual
    rise, no jump; exit(0) 12:06:51; no crash report. **User: "it functioned properly"; asked about the second
    stage: "Didn't reach stage 2".** **Classification: wider scope applied, verified only to stage 1** - on
    ONS_MP_004 the first-stage AI fire and advance with the swap and the asset (the asset's -3,-5 confirmed); the
    stage-2 spawners carry the grunt template in the built bundles but were not seen in play - a follow-up.
    Restored: opfor.ini defaults (MP_005GR, autostart 0, force_ai 0, sector_offsets 0,0, unit_counters_dump 0);
    the import state kept (user decision): ONS_MP_004 c7967b33 / 33be5520; path data of 002 / 004 / 005GR is
    DICE's (824862ef / 20ed3ca7, 7888c25f / 71cb144b, 9a001797 / f01c3259), no NavKit build installed.
  - **merge_startup.ps1 made additive - the Nelson Bay description issue closed (2026-10-21).** Before: it unpacked
    `<game>\Package\async\startup-00.fbrb.opfor-orig` (OPFOR's backup of the shipped bundle, made on its first
    run), appended each listed ONS description missing from it (from Napisal's startup bundle) and packed the result
    over the current bundle - so every run rebuilt from stock and dropped anything added since (the hand-added
    ONS_MP_008_description). After: it unpacks the current `<game>\Package\async\startup-00.fbrb`, adds each listed
    description or brings it to the source's version in place (manifest line replaced at its position), packs every
    other entry through unchanged, and repacks only when something changed. Checks: from the shipped bundle
    (42dcc51b, no ONS descriptions) it adds the three - fff01d4a, the old script's exact output - and a rerun is
    "3 already present", unchanged; the current bundle restored (6a6902a5, four descriptions) and the full import
    run twice: both runs "0 added, 0 updated, 3 already present", startup-00.fbrb 6a6902a5 after each with
    ONS_MP_002 / 004 / 005GR / 008 descriptions; package.mft 65aeffa5, bundleManifest a3601794 and the six ONS
    level bundles (3de42ccf / 8d6b3dc3, c7967b33 / 33be5520, b01f83d8 / 8a358105) unchanged by both runs.
  - **ONS_MP_005GR (Atacama) with the import's fixes (2026-10-21 15:05:45).** Pre-flight: Dist b01f83d8, Package
    8a358105 (both ending with the two SectorOffsets entries; 84 Template fields swapped in the Package bundle's
    level file); path data 9a001797 / f01c3259; DLL ed7361c8; startup-00.fbrb 6a6902a5 with all four ONS
    descriptions; opfor.ini level=Levels/ONS_MP_005GR, autostart=1, sector_offsets=0,0, unit_counters_dump=1,
    force_ai=0, navsample=0, probes=1; no crash report. Log - the only ONS map whose vehicle offset differs from
    its infantry one:
    | load | object X(+1Ch) / Z(+18h) | X value | Z value | expected |
    | 1st (Infantry) 071EFD80 | -9 / -4 | -9 | -4 | -9,-4 |
    | 2nd (Vehicle) 071EFDC0 | -9 / -3 | -9 | -3 | -9,-3 |
    0 override lines; AI init 15:06:19; doSpawn 15:06:33 and 15:10:31; pathfinders at the dumps 0, 3, 14, 22, 29,
    29, 31, 33 at exit (29,140 requests, 319 false); exit(0) 15:13:11; no crash report; no template or partition
    failure line. **User: "it plays as intended. I also noticed I had friendly ai bots fighting with me on my team
    this time."** **Classification: Atacama works through the swap-only path, and the per-kind asset works** - each
    load reads its own asset (the strongest check so far: on 002 and 004 both kinds share one value); Napisal's
    packed DefaultSoldier and the 4 pre-existing level-file errors did not get in the way. The friendly bots: of
    the three maps only Atacama has AI spawners on both teams - 3 enabled on Team1 (the attackers, AttackerTeam
    Team1) and 81 on Team2 (21 enabled, 60 event-enabled), all on the grunt template now; ONS_MP_002's are Team1
    146 / Team2 2 (disabled), ONS_MP_004's all Team2. Restored: opfor.ini defaults; the import state kept - ONS_MP_002
    3de42ccf / 8d6b3dc3, ONS_MP_004 c7967b33 / 33be5520, ONS_MP_005GR b01f83d8 / 8a358105, startup 6a6902a5.
    (Correction to a later work order's summary: Atacama's pathfinders rose 0, 3, 14, 22, 29, 29, 31, 33 - gradual,
    not "24 -> 33"; that run says nothing about a second stage.)
  - **Stage-2 attempt on ONS_MP_004 (2026-10-21 15:53:19).** Pre-flight: c7967b33 / 33be5520 (import state),
    path data 7888c25f / 71cb144b, DLL ed7361c8, startup 6a6902a5 with four descriptions, opfor.ini
    level=Levels/ONS_MP_004, autostart=1, sector_offsets=0,0, unit_counters_dump=1, force_ai=0, navsample=0,
    probes=1, no crash report. Log: AI init 15:53:53; both loads -3 / -5 from the asset, 0 override lines; doSpawn
    15:54:06 and 15:57:52; pathfinders 0 (15:54:20), 16, 19, 21, 30 (15:58:20), 31 at exit (30,978 requests, 121
    false); exit(0) 15:59:18; no crash report. **User: "I was not able to push through to destroying the first
    MCOM, it was a bit too difficult. However, I'm sure that it works fine."** **Classification: stage 2 not
    reached - wider scope applied, verified only to stage 1** (the user's expectation recorded, not counted as a
    test). Finding: the count jumped 21 -> 30 without a stage change (respawns), so a pathfinder jump is not a
    stage-2 signature; a stage-2 test needs the user's observation or a mission-state signal. Restored: opfor.ini
    defaults; ONS_MP_004 c7967b33 / 33be5520 unchanged.
  - **ONS_MP_008 Nelson Bay (OPFOR's console port, 2026-10-21 16:02:06).** Pre-flight: its eight bundles unchanged
    since before the import work (Dist level 7394c959, Package level 7e4c512e - the import skips it); path data
    4746026b / b52d6376, byte-identical to DICE's Xbox files; DLL ed7361c8; startup 6a6902a5 with four
    descriptions; opfor.ini level=Levels/ONS_MP_008, autostart=1, sector_offsets=0,0, unit_counters_dump=1,
    force_ai=0, navsample=0, probes=1; no crash report. Log: AI init 16:02:37; infantry load object -3 / -5,
    vehicle load object -2 / -5 (its bundle's console assets, each kind its own value), 0 override lines; doSpawn
    16:03:37; pathfinders 0, 4, 9 (16:05:06) and then 9 at every dump to exit (9,625 requests, 101 false) - against
    28-33 on the three Napisal maps; exit(0) 16:10:12; no crash report (the "link n ... status=5" lines are the
    query-chain diagnostic probe at its watched spot, not errors). **User: "Nelson Bay is definitely bugged. One of
    the buildings is indestructible and I cannot enter it. Additionally, the objective A marker seems to be marked
    as a collision object, or unwalkable. Additionally I cannot seem to capture it, and it's not replaced with an
    M-COM station like in the other maps"; asked: enemy AI fired at the player; no friendly AI.**
    **Classification: the AI work (they fire; offsets read from the console assets), but the port's level has its
    own faults** - objective A is not an M-COM (it reads as a collision object and cannot be taken), and a building
    is indestructible and cannot be entered; the flat 9 pathfinders fit a mission stuck at its first objective.
    Not caused by the import (Nelson Bay's bundles are untouched); a console-port problem, not investigated here.
    Unverified pointers for the follow-up: the console Onslaught objectives (15 `communicationstation` objects,
    no mpobjective) grafted onto the Linux server level, and the cull-slot / physics mapping of placed objects
    (the transparent-buildings fix, re-test still pending). Restored: opfor.ini defaults; Nelson Bay's bundles
    unchanged.
  - **M-COM targets in NavKit's files (offline, 2026-10-23):** on ONS_MP_002 / 004, 14 of the 15 AI attack orders
    that sit on an M-COM (`mpobjective`, AreaOrder positions 0.0-0.1 m from its origin; ONS_MP_002 7 of 8, ONS_MP_004
    6 of 6) are on no area in NavKit's current builds, the nearest walkable cell 0.6-1.3 m away; DICE's console file
    has ground under all 15 (0.2-0.5 m). At the first one ("Arm B") NavKit's samples show the M-COM's top 0.8 m up
    (room, flat - kept off the floor by `ForbidPathfinding`) and the ground under it with no room for the soldier
    (its collision): clearing the flag would add a floor island on the M-COM and no ground at its centre. No
    campaign AI order sits on any of the 24 campaign M-COMs. Nelson Bay's own AI orders were not found in its
    converted files, so DICE's own case could not be compared. Planned: NavKit keeps the floor under an AI order
    point lying on a `ForbidPathfinding` object, joined to the ground around it (order point unchanged); then a
    regression and a play test (do bots reach and arm the M-COMs?).
  - **M-COM targets - the objective floor rule (offline, 2026-10-23 / 24):** NavKit `navwalk.OBJECTIVE_FLOOR`.
    Three rounds:
    - first build: the rule took the level's area-geometry points (`order_points.json`) - it never saw the M-COM
      targets (those are `AreaOrder` entities) and fired on campaign objects; regression stopped;
    - with the `AreaOrder` positions: 5 of 14 targets on an area. The samples showed why the rest stayed holes: the
      floor under the M-COM is recorded (0.0-0.2 m below the target) but counts as on a forbidden object itself - the
      M-COM's collision has a bottom face on the ground - and the rule skipped it. That run also found a zero-length
      route edge on sp_007 (a node on a carried border node's position; fixed in `navbuild.build_graph`);
    - the rule takes the floor under the object's top even when it touches the object: **13 of 14 targets on an
      area** (ONS_MP_002 7 of 8, ONS_MP_004 6 of 6 at DICE's own distances), AI coverage ONS_MP_002 30 -> 90 and
      ONS_MP_004 0 -> 100, pairwise routes 6.7 -> 80 and 0 -> 40; the 13 campaign levels unchanged; all 15 levels
      pass with closed boundaries and no structure faults (`regression_det_v8`, the new reference). Open: one
      ONS_MP_002 target 0.87 m from walkable ground; the play test.
    - the last target, ONS_MP_002 "Arm A3" (109.55, 68.43, -3.04): the M-COM stands on a slab 0.9 m above the
      terrain, and the floor was the median of every surface with the object's top 0.3-2 m above - slab and
      terrain - which took the terrain. The floor became the layer nearest the target's height; that broke an
      ONS_MP_004 target sitting on an M-COM's top 0.8 m above its floor (stray hits on the M-COM's sides were
      nearer). Final rule: 0.1 m height bins with at least 2 hits and a quarter of the fullest bin's, the nearest
      of those. An offline comparison over all 15 levels found 3 affected (ONS_MP_002, ONS_MP_004, sp_01); their
      rebuild passes against v8: **all 14 targets on an area**, AI coverage ONS_MP_002 90 -> 100, ONS_MP_004 100,
      sp_01 99.7 (reference updated with these three rows; the previous one kept as
      `regression_before_2026-10-24_slab.json`). Open: the play test.
  - **2026-10-26 (offline; no launch; details in the documents named):**
    - the suite's test harness (`harness.py`, M5) on DICE's console files: every infantry target reached on
      ONS_MP_002 and ONS_MP_004 once vehicle, other-map, base, water and airborne points are classed apart (run
      `mp_reach2`); NavKit's ONS_MP_004 build reached only 67 % of DICE's spawn -> target routes;
    - route-island pruning (NavKit `navislands.SHADOW_ISLANDS`): small object-top pockets next to the main ground had
      taken the nearest-node join; ONS_MP_004 109 -> 41 route islands (DICE 42-44), spawn -> target routes 67 -> 100 %
      of DICE's, AI pairwise 40 -> 100 % (NavKit README "Route islands");
    - D lines and F cells written by NavKit (`regression_df_v1`), vehicle path data (`navvehicle.py`) and boat meshes
      (`navwater_mesh.py`) - NavKit README;
    - stock MP: `PathfindingTypes` found empty on every stock MP level; the stock-MP AI layer tool built Atacama
      Conquest and Valparaiso Rush, validated offline (`STOCK_MP_AI_PLAN.md` §12-14, in-game steps on hold).
    Open: play tests of all of it.
