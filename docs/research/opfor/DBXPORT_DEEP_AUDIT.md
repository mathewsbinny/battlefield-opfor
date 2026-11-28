# dbxport deep analysis: partial, paused (2026-11-09)

> Origin: project-opfor-bfbc2 `research/DBXPORT_DEEP_AUDIT.md`, last changed in commit f426744 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. The "Proposed rewrite (Stage 1)" landed in the suite the same day (d9fcc5ca,
> 2026-11-09: ranked templates, one reference resolver with relocated references, which answers defect 3) and the
> porter is Rust since round E4d (2026-11-18, `rust/bc2-convert/src/dbxport/`); the parity tool is `bfbc2 dbxparity`
> (PR1b - 1d). Line numbers below are of the retired Python. Which of the other ranked defects (BoneId remapping,
> the recoil rule, `drop_untemplated`, kind mismatches) each later round closed was not re-traced in KB1; the WW2
> weapon balance ruling (DICE's BFBC2 conventions) governs them.

A read-only analysis of the suite's `bfbc2-bf1943-import\dbxport.py`, on top of the issues already known from WW2_SUBSTITUTION_AUDIT, WW2_FIELD_PARITY_AUDIT and WW2_WEAPON_ANIM_AUDIT. Those known issues are:
- first-of-type templates;
- a template's value substituted when a reference doesn't resolve;
- EIA only translated in hints;
- types without a template kept as they are;
- bool → number conversion only with a template;
- no DICE weapon conventions;
- pool entries silently dropped;
- an unsorted glob.

Scripts and outputs are in the session scratchpad `dbxport_deep\` and its `out\` folder.

**Done:**
- The code read: dbxport, core dbx, dbxparity, effectport, the tests and the OPFOR callers.
- Fair ports of 50 vehicle partitions and 123 weapon partitions.
- A catalogue of DICE's schema built from 17,003 partitions.
- Snapshot scans against that schema and against the exe's enum names.
- 19 synthetic edge cases.
- A survey of kind changes.
- The BoneId and recoil checks.
- A guid index over all 606,896 BFBC2 instances.
- DbxEdit roundtrip and check on all 756 snapshot outputs: everything is clean and identical.

**Not done (paused):**
- Fair ports of objects, effects, sounds, soldiers and anims.
- Role-dependent counts with the callers' real pools.
- The in-game effect of empty CONTAINER arrays and of the wrong BoneIds.
- Full extraction of the exe's enum tables.
- Profiling, and measuring the effectport speed-up.

## New defects, ranked

1. **Bone indices are never remapped to BFBC2's skeleton** (CONFIRMED).
   - `BoneFakePhysicsData.BoneId` keeps BF1943's number (`_align` ~248). BFBC2's ske01 orders bones differently.
   - DICE recomputed every BoneId: 24 of 24 equal the index of `BoneName` in BFBC2's ske01, and 15 of them differ from BF1943's.
   - **In the snapshot:** 16 wrong values in 8 partitions. On the K98, Springfield and Type38 families (iron, bayonet, scoped), `jntWpn_7` and `jntWpn_8` are 34 and 35 where BFBC2 has 40 and 33. The weapon's fake physics (bolt, sling) drives the wrong bones.
   - **Fix:** a skeleton-aware value pass, taking the target skeleton through granny. Extend it to SoldierIKData BoneIndices, WeaponBoneIndex and Min/MaxMainBoneIndex.
   - **Proof:** 24 of 24 on DICE's shared data, and a snapshot rescan.
2. **The nested recoil rule moves values DICE threw away** (CONFIRMED). `dbxport.py:282-297`.
   - The rule was derived from field names only. DICE zeroed or retuned every nonzero BF1943 recoil:
     - Zero ×4, Corsair ×3, Type 5, Garand RGL, Chi-Ha cannon, Bofors;
     - handheld rifles are set to 0/0/0, with a recoil FOV of 0.6 or 0.5.
   - **In the snapshot:** 13 firings (K98, Springfield, Zero ×4, Corsair ×4, Sherman cannon and coax, Bofors).
   - **Fix:** fold into the DICE-conventions pass.
   - **Proof:** dbxparity's predict mode. Today it gets 12 of 27, and only where both values are zero.
3. **References into moved partitions aren't followed** (CONFIRMED). `_lost` / `resolve` (`dbxport.py:167-180`) work per partition.
   - DICE moved `objects/soldiers/common/beach/defaulthaloaimer` to `objects/soldiers/common/defaulthaloaimer`, keeping the guids.
   - All 6 handheld ports (K98, Springfield, M18, longknife, both wrenches) got the generic `467D…` aimer instead of BF1943's class aimers (`46021992`, `94577843`). This affects controller aim assist.
   - **Fix:** a guid index of BFBC2; rewrite such references and report them as "relocated".
4. **`drop_untemplated` decides by the donor's content, not by whether BFBC2 has the class** (CONFIRMED mechanism; impact LIKELY minor). `dbxport.py:345`.
   - It dropped the longknife mesh's `MeshShaderSetAsset`, so `ShaderSets` was pruned empty; the same happened on the wrench.
   - In the fair run it dropped explosion, grenade and missile data, so `ProjectileData` and `Effects` became null.
   - It also runs before `TYPE_AS`.
   - **Fix:** drop only classes BFBC2 doesn't have, and find templates in a wider pool.
5. **Kind and shape mismatches pass silently, and BF1943's shape is written** (CONFIRMED). `dbxport.py:242-255`.
   - This covers container vs leaf, Vec3 vs Vec4, and an empty curve vs DICE's 8 values. The Kurogane's `StaticCameraData` curves are empty in the fair run.
   - An empty template array (stored as TEXT) leaves BF1943's item schema in place.
   - The enum maps only run when there's a template: the Bofors' `ChildMovingBodyData.InputAction` stays 0 where DICE has EiaFire.
   - None of this is in today's snapshot beyond the known emitters, so it's latent.
   - **Fix:** a mismatch is an error unless a converter handles it, and empty arrays take an item prototype from another instance.
6. **Empty arrays are written as CONTAINER** (CONFIRMED format; LIKELY harmless). DICE writes all 9,400 empty arrays as TEXT. The build has 21:
   - SkinnedMesh ShaderSets ×3;
   - Mitchell Effects ×8 and Components ×6;
   - LevelData LoadingScreens, MinimapObjects and ContextPairs;
   - IndoorDampings.

   DbxEdit round-trips them; the game's reading is undetermined.
7. **ONE_TO_ARRAY loses data silently** (CONFIRMED synthetic; latent):
   - with an empty template `Meshes1p`, `Mesh1p` is dropped without a report;
   - a null `Mesh1p` becomes a one-item array holding null.
8. **The nested hoist can misfire** (CONFIRMED synthetic; not in the build): any BFBC2 struct with a child named like a BF1943 top-level field (`Name`, `Enabled`) takes that value. Fix with an explicit map.
9. **Instances without a template skip all reference handling** (CONFIRMED synthetic; latent). `dbxport.py:377-380`: local references to dropped instances survive.
10. **`primaryInstance` isn't updated when the primary is dropped** (CONFIRMED synthetic and fair-weapon ×50; 0 in the snapshot).
11. **Smaller:**
    - bool → int32 stores the float bits (1065353216). DICE maps false → 1 on some VO emitters.
    - `HINT_ACTIONS` wrongly claims BFBC2 has no `EiaFireCountermeasure` (it is enum value 11).
    - Enum names aren't checked beyond EIA: `VehicleHudType_BombRaid` and the `ET*` VO events (the latter from wake_vo) aren't in the exe.
    - Cross-partition references the template adds aren't resolved, e.g. `ske01_lodsettings`.
    - Report parsing is fragile: `material_grid.py:302`'s regex, and effectport hides the "added", "pruned" and "nulled" lines.
    - A duplicate field name loses its second copy silently.
    - Orphaned instances are kept.
    - effectport's 35-minute template scan is I/O-bound; batch prefetch and a type pre-filter would cut most of it.

**Checked and fine:** endianness (both games are big-endian, copied raw), denormals (no `to_xml` on values), GUID case, writer idempotence and DbxEdit round-trips, instance order, partition attributes, no NUMBERS size changes, and the only kind changes being HFDamping and the enum numbers.

## Proposed rewrite (Stage 1)

1. **Ranked template lookup,** each step recorded:
   - the same-guid counterpart;
   - then a paired donor;
   - then a role-keyed pool entry (type plus a discriminator: InputAction, seat, zoom index, item index);
   - then a class default.

   Keep every candidate, sort the glob, and fail on missing pool entries.
2. **A global reference resolver over (partition, guid),** tried in this order:
   - a local reference that exists and wasn't dropped;
   - a cross-partition reference that exists;
   - a guid that was relocated, which is rewritten;
   - a counterpart's reference;
   - otherwise null, with a report. A cross-role stand-in is allowed only from an explicit `STAND_INS` table.

   This applies to template-added values and to instances without a template too. `primaryInstance` is recomputed.
3. **A schema conformance gate,** checking against DICE's catalogue: shape, count, kind and enum name. Any mismatch is an error unless a registered converter claims it.
4. **Value passes:** EIA → Eia in every enum field, the bone remap, and the DICE conventions (gravity, ammo, zoom, recoil).
5. **Writer:** empty arrays as TEXT.
6. **Structured reports:** path, action, old value, new value and source, instead of text that callers parse.

## Test plan

- **Synthetic cases:** the 19 cases become unit tests.
- **Fair-port regression** across all shared partitions:
  - no "kind" or "schema" classes;
  - `primaryInstance` present;
  - no empty CONTAINER arrays;
  - BoneId 24 of 24;
  - recoil 27 of 27;
  - the halo aimer guid preserved.
- **Snapshot gates:** `snap_scan` and `enum_check` return zero, and DbxEdit roundtrip and check stay clean.
