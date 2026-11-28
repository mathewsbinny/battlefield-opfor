# WW2 port audit: template substitutions and dangling references (2026-11-09)

> Origin: project-opfor-bfbc2 `research/WW2_SUBSTITUTION_AUDIT.md`, last changed in commit 7e5a4e3 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. Since this audit:
> - dbxport was rewritten the same day counterpart-first: each partition on its paired donor, with `STAND_INS` keeping the right substitutions as explicit donor values (OPFOR 83e4c81, 2026-11-09);
> - the tank pool's dropped M48 entry was fixed (fc86a20);
> - the vehicle-sound substitutions (the Sherman's horn as its gun, the missing engines) were re-audited and built on 2026-11-15 ([WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md](WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md));
> - its proposed dbxport changes are mostly in the rewrite, but no re-audit of the 104 rows has been done.
>
> Current truth: [PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md), [the Pacific War era article](../../eras/bf1943-pacific-war.md).

This audit was read-only. The full per-row tables are beside this file:
- [WW2_SUBSTITUTION_TABLES.md](WW2_SUBSTITUTION_TABLES.md): all 104 substitutions. Each row gives the report, partition, field, intended reference, the written and installed values, the template partition, a class, the symptom and the fix.
- [WW2_DANGLING_TABLES.md](WW2_DANGLING_TABLES.md): the dangling references.

The scripts and raw data are in the session scratchpad `subs\`: collect, scan_bundles, dangle, meshres, make_tables. The staged `level-00.fbrb` has the same SHA-256 as the installed one.

## A. Substitutions

There are 104 lines across 16 reports. bf1943_objects, material_grid, wake_vo and wake_install's ports have none.

| Class | Count | Notes |
|---|---|---|
| OK | 77 | |
| WRONG | 15 | |
| UNCLEAR | 6 | |
| KNOWN | 6 | Engine sounds of the Sherman, Zero and Corsair |

The 7,167 "added … (BFBC2's value)" lines were also checked for silent cases:
- **WRONG:**
  - The radar dish's `AnimationEntityData.Animation` in the level is `ai_rif/3p/ai_standidle_spotted_09`, a soldier idle clip.
  - The B-25 and Ki-21 got a UAV remote entry and a motion-sensor beep. They aren't installed.
- **UNCLEAR:**
  - The Sherman's seat inputs come from the Chi-Ha. The driver gets `venicetankinputconcepts` + `defaultcarinputmapping`; the gunner gets `venicetank` concepts + `bfbc2gunnerinputmapping`. BFBC2's MP tanks (M1A2, T-90) use `bfbc2vehicle*`.
  - The K98 and Springfield get the M24's bullet smoke trail.

## B. Dangling references

There are 2,630 dbx references. The walk followed references out of everything in the level bundle, 5,339 partitions in all, and checked both the partition and the guid.

| Group | References | Verdict |
|---|---|---|
| Field classes that dangle the same way in stock mp_005, nam_mp_002cq, mp_common and nam_common (see below) | 2,428 | Benign by DICE precedent |
| Emitter texture references: 31 textures | 193 | Benign as dbx refs; stock leaves 85–95 % of these unresolved too |
| Zero / Corsair pilot anim trees, absent from the whole game | 2 | **WRONG** |
| Sandcastle placement's `MeshShaderSet`: BF1943's guid C7F75269 | 1 | Unresolved |
| mp_005 EmitterSystem havok meshes (TOW, Kornet, stoneblock_m_02), hidden by nam_common's deleted markers in ww2_common | 3 | Missing physics; crash risk if spawned |
| Stock copies that dangle exactly as in stock: fence sign, propane-tank ladder, box_medium_darker | 3 | Benign |

The benign field classes are:
- Classification: 1,433
- SurfaceShaders: 822
- ExportQuality: 125
- terrain decals, influence maps, edge models, weather Sky/Sun, ske01 LODSettings, and others

**Mesh-set resources**, checked with `meshset.parse`:
- **Fill_Tree's LOD settings `Vegetation_Lod1` exist nowhere.** That is the null-read class (0x8D59FB).
- **5 shader entries are missing for sets in use:**
  - Fill_Tree's Bark and Tree_Cut, on Dx9 only;
  - NAM_shg_870_Mesh, on every DX version.
- **Benign:** the 37 missing entries for unused variant sets and the 6 for tree billboards. Stock has none of those either.
- **Sherman shaders:** the tank mesh set uses only `US_ShermanM4_tank_Shader`, which has Dx9/10/11 entries. The tracks skeleton's `ske01_lodsettings` is null in the install.

## Top 10 visible issues

1. The Sherman's cannon and coax fire with `humvee_horn`.
2. The Zero and Corsair pilot anim trees (`jap_zero_fighter_driveranimtree`, `us_corsair_driveranimtree`) point at missing partitions. The pilot has no tree; crash risk.
3. The Zero and Corsair bombs explode with `fx_vexp_air`, the plane's own death explosion. DICE's bomb partitions use `fx_detonation_l`.
4. The Sherman's seat inputs come from the SP-only Chi-Ha. Needs a drive test.
5. The radar dish entity is told to play a soldier idle clip.
6. The LCVP's bow spray (×2) and rear wake are all `fx_waterstreaks_front_s`.
7. Three EmitterSystem havok meshes are masked.
8. Fill_Tree's LOD settings are missing, and Dx9 has no Bark or Tree_Cut entries.
9. The sandcastle's shader set doesn't resolve.
10. Same-role stand-ins that are wrong for the era:
    - the tripod .30 cal gunner uses the KORD window tree;
    - the K98 and Springfield fire with the M24's sound;
    - the Willys radio plays the Vietnam M151's radio;
    - the planes' engine-start puff became a continuous smoke trail;
    - the wrench uses the power-tool repair sound.

Not installed: the B-25 and Ki-21 bomb weapons fire the Corsair's `us_corsair_1p_camera` gun (6 WRONG lines).

## Fixes

| Field | Replace with |
|---|---|
| Sherman cannon fire sound | The Chi-Ha's `57mm_cannon_firing_sound`, or port BF1943's `gen 75 mm` |
| Sherman coax fire sound | `type97_lmg_fire_sound` + `reflections_762mm_01` |
| Zero / Corsair bomb detonation | `fx/explostions/detonations/generic/fx_detonation_l` |
| LCVP rear wake | `fx_waterstreaks_rear_s` |
| LCVP bow spray | `fx_waterint_waterspray_s` |
| Pilot anim trees | animswap seat-tree clones, as was done for the LCVP driver |

## Root cause of the template choice

- **Type only, first instance wins.** `dbxport.Templates` keeps the first instance of each type in the given order. When a reference doesn't resolve, `_align` copies the template's field verbatim. The report line shows neither the value nor its source, so a horn looks the same as a null.
- **Pool order picked the wrong templates.** Every WW2 build passes an explicit list, so the unsorted glob isn't the cause here.
  - Tank partitions hold no FiringFunctionData, so the first one in the pool is the M151A1's horn weapon. The same applies to the Willys, LCVP, B-25 and Ki-21.
  - The Zero and Corsair pools list the plane before `*_bombs_firing`.
- **A missing pool entry is dropped silently.** `bf1943_vehicles.TANK` names `m48pattontank/m48pattontank`, but the partition is `.../m48`. So the Chi-Ha is the only tank template.

## Proposed dbxport changes

1. Pick templates counterpart-first: the same-GUID instance, then an explicitly paired donor partition, then the type pool.
2. No cross-role reference substitution: write null and report it, unless the template is a counterpart or a `STAND_INS` entry.
3. A path-class role guard (weapon sound vs horn, detonation vs vehicle explosion), with a strict mode that fails loudly.
4. For substituted lines, added reference fields and nested copies, report the written value and its source partition.
5. Fail on missing pool entries, keep every template candidate per type, and sort the glob.
6. wake_install's closure check should compare guids, not just partitions. It missed the sandcastle.

## Undetermined

- Whether the 31 emitter textures are in mp_005's renamed EmitterTextureAlpha atlas. The atlas .dbx has no name table.
- Runtime symptoms of the pilot trees, the Sherman inputs and the radar dish. These need a playtest.
- What opfor.log shows. It logs no asset lookups by name. Both recent Wake sessions do show:
  - 25 "pixel shader texture slot … released view – bound empty" lines each, which fits the install report's 66 textures "found nowhere";
  - "voice-over walk: null object";
  - no crash.
- How many deleted markers ww2_common carries. It is 10,246, while the comment in wake_install says 7,711.
