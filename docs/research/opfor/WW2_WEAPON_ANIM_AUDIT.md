# WW2 port audit: weapons and animations against DICE (2026-11-09)

> Origin: project-opfor-bfbc2 `research/WW2_WEAPON_ANIM_AUDIT.md`, last changed in commit be1b85f 2026-11-13, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. Since this audit:
> - the user ruled that ported weapons follow DICE's BFBC2 conventions (2026-11-09);
> - the rewritten dbxport applies them (OPFOR 83e4c81, 2026-11-09);
> - the K98 and Springfield took DICE's bolt-action class values field for field: damage, 600 m/s, sway, ammo (a8d9193, 2026-11-10; this file's 2026-11-13 lines already say so).
>
> Its proposed fixes 3 (zoom-level templates by position) and 4 (the missing undeploy tracks) are not recorded as done. Current truth: [PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md) section 1.4.

This audit was read-only. The scripts and raw outputs are in the session scratchpad `weapanim\`:
- `shared_bf1943_vs_dice.txt`
- `copies_vs_dice.txt`
- `dice_firings.json` (145 DICE handheld firings)
- `anim_parity.json` (533 animations)
- `aim_parity.json` (33 aim animations)
- `ported_anims.txt`
- `kits_refs.txt`

## A. Weapons

**Copies of DICE partitions are clean.** They differ from DICE's only in names, guids, meshes and anim trees. They cover:
- the Garand, Thompson, M1911, both Nambus, Shin Gunto, Type 4, the Type 5 family and the M1C;
- both rifle grenades and both hand grenades;
- the Vietnam copies;
- the Type 100 and M1897;
- the 5 bayonet melee weapons.

One deliberate exception: the scoped Garand and Type 5 take the ported K98's zoom block (the NaN-camera workaround), except its zoom levels' recoil, recoil-FOV and sway multipliers, which are 1 / 1 / 0 (2026-11-13: the K98's sniper values on the rifles' own gun sway made the zoomed camera NaN again).

**How DICE converted BF1943's data.** BFBC2 ships 109 of BF1943's weapon partitions under the same names and guids. DICE applied these changes everywhere the field occurs:

| Field | BF1943 | DICE |
|---|---|---|
| Bullet Gravity | 0 | -9.81 |
| Shot.InitialSpeed | 400–460 | 600 |
| NumberOfMagazines / AmmoPickup | -1 / 0 | finite |
| UseAutoAiming | true | false |
| ZoomType | hold | press |
| SprintLookSpeedMultiplier | 0.5 | 1 |
| AlwaysAimHead | false | true |
| AnimBaseSet | wabsHgr / wabsShg | wabsHg / wabsRif |

Across all 145 DICE handheld firings, Gravity 0 and NumberOfMagazines -1 appear only on melee weapons, tools, gadgets and AI clones, never on a player firearm.

**Gameplay differences in the BF1943-only ports, by impact.** In every case the snapshot value equals BF1943's.

1. **No bullet drop on the K98, the Springfield and everything on `k98_firing`** (all the Type 38 and K98 variants). Bullet Gravity is 0; the M24, M40 and M95 use -9.81. This is a port bug.
2. **Unlimited ammo on the same firings.** NumberOfMagazines is -1 and AmmoPickup is 0/0. The class values are 5 magazines and a pickup of 3/8. This is a port bug.
3. **Damage on the same firings:** 100 falling to 85 over 5–100 m. The M24 does 100 → 50 over 10–36 m, and on BF1943's own M95, DICE cut 105/90 over 25–60 m to 100/55 over 18–36 m. This is DICE's BFBC2 balancing, not a units error.
4. **Wrench:** 120 damage per hit at 60 rpm, against the power tool's 6.5 at 900 rpm, with the same Powertool material.
   - The repair rate is similar: 120/s against 97.5/s.
   - One hit may kill a soldier. Whether the material grid blocks that is undetermined.
5. **K98 and Springfield sway and zoom:**
   - recoil amplitude max 0 / 1.5; the M24's is 10;
   - stance-change penalty 0; the M24's is 1–5.5;
   - zoomed RecoilMultiplier 1; the M24's is 0.2;
   - AimSteadiness 0; the M24's is 1.

   The scoped Garand and Type 5 inherit this zoom block. (Since a8d9193 the K98 and Springfield have DICE's class values here; the scoped Garand and Type 5 keep 1 / 1 / 0 for the zoomed recoil, recoil-FOV and sway multipliers, since they keep their rifle's gun sway: see the exception above.)
6. **BF1943's zoom settings kept on the K98, Springfield, M18_US and longknife:** hold-to-zoom, SprintLook 0.5 and AlwaysAimHead false.

   The M18_US proves the rule. BF1943's m18 equals its m18_jap, and DICE's m18_jap has press, 1, 0.2 and true.
7. **Zoom level 2 has CameraImpulseMultiplier 1 where DICE has -1.**

   Root cause: `dbxport.Templates` (dbxport.py:30-54) keeps the first instance of each type, so every zoom level takes zoom level 1's DICE-only fields.
8. **The longknife and the wrench use AnimBaseSet wabsHgr.** DICE uses wabsRif on its knife and wabsHg on its power tool. Both values are valid enum entries, so this changes the 3p body set but doesn't crash.

Not gameplay: dbxport swapped the M24's sounds, effects and tracer in for BF1943's. See WW2_SUBSTITUTION_AUDIT.md.

**Kits and names:** every kit reference resolves, and every weapon name has a `names.py` entry. The longknife keeps BF1943's Name 'Knife'; whether that collides with a stock `shared_config` name wasn't checked.

## B. Animations

**The converter is exact where DICE didn't change the content.** BF1943 and BFBC2 share 622 animation resources. Each BF1943 one was converted and compared with DICE's PC file.

- **No file is byte-identical,** but the differences are only the Granny header CRC and reserved words. The decoded data is equal.
- **60 of 533 have every common track equal,** and 59 of those also have an equal bone table.
- **The other 473 are DICE re-authorings,** not converter errors. On average only 24 % of their tracks are identical, and 71 have different durations.
- **The 33 aim animations have identical structure.** Where DICE kept the content, the error is 0 m and 0.05–0.06°. That small rotation error is uniform across bones, which means DICE regenerated the poses.
- **The skeletons differ, but no retargeting is needed.** BFBC2's skeleton binds the forearm-roll and hand bones 70° differently from BF1943's, and the Eyes bone sits 3.16 cm off. DICE did not compensate for the 70°: its raw tracks match ours at 0.000°.

**Ported BF1943-only animations** (K98, Springfield, longknife, wrench, the bayonet set):
- Bone coverage is complete.
- All 17 cloned anim trees resolve, and their compiled files are present.
- Frame rates match the slots they fill, and there is no root motion.

**One systematic defect: the 3p undeploys are missing tracks.**
- Every BF1943 3p undeploy has 63 tracks. DICE's PC versions of all 22 shared undeploys have 88: DICE added 19 weapon bones and 6 thumb bones.
- Our 10 ported undeploys lack those 25 tracks. If a missing track falls back to the bind pose, weapon parts end up 0.39–1.24 m out of place and thumbs 8–19° off.
- **DICE's rule for the weapon bones:** hold them constant at the same weapon's BF1943 deploy last frame. That reproduces DICE's added tracks exactly in 15 of the 22. The outliers are the M18 (37–79 cm), the expack (up to 124°) and the crouching Garand (6.8 cm).
- **The thumbs need another source,** because DICE's thumb tracks are animated.

## Proposed fixes (not applied)

1. **A DICE-conventions pass in dbxport,** using the table above: gravity, ammo, speed, auto-aim, the zoom fields, AimHead, AnimBaseSet.
   - Proof: a "predict" mode in `dbxparity.py` that applies the rules to the 109 shared partitions and counts how many of DICE's values it reproduces.
2. **Explicit balancing overrides in `bf1943_weapons.py`:** damage and falloff, gun sway, the wrench. Take the values from the M24 and the power tool.
   - Proof: a test that checks them against DICE's same-class ranges.
3. **Match `Templates` by position,** so zoom level n takes the donor's zoom level n, instead of first-of-type.
   - Proof: DICE's -1 appears on zoom level 2.
4. **Add the missing undeploy tracks** in `bf1943import.py` or `animswap.convert`.
   - Proof: the 22 shared undeploys (15 exact today). Extend the rule for multi-part weapons and the thumbs.

## Undetermined

- What DICE's per-bone time-interval table means. It differs in 31 of 533 files, all re-authored.
- Whether the wrench can kill soldiers through the material grid.
- Whether 'Knife' collides with a stock name.
- Whether missing tracks really fall back to the bind pose in game. DICE patching all 22 strongly suggests so; a third-person look in game would confirm it.
