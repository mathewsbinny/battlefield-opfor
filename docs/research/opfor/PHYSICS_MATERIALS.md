# Physics materials for OPFOR's BF1943 objects: DICE's rules, the review table and the decisions (2026-11-09)

> Origin: project-opfor-bfbc2 `research/PHYSICS_MATERIALS.md`, last changed in commit eb0195c 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current as the decision record. The decisions were applied in project-opfor-bfbc2 on
> 2026-11-10 (4f2782a: WallWooden, the antennas; 3201e3d: the planes' airframe materials) and moved to the suite's
> Rust in OR4 (2026-11-27). Section 2's "inferred" slot reading is partly corrected by
> [MATERIAL_SLOTS_RE.md](MATERIAL_SLOTS_RE.md) (contradiction K23). Current truth:
> [materials-physics.md](../../engine/materials-physics.md).

The user approved copying DICE's re-assignment of physics materials (DICE changed 47 of the 88 objects both games
share) onto our BF1943-only objects, "but intelligently":
- not a blind name-to-name table;
- rules derived from DICE's pairs per object role (fence, crate, furniture, jetty, ladder, vehicle);
- each object's real composition and size checked, with its effect on gameplay (bullet penetration, banger
  destruction, impact effects);
- the ambiguous objects flagged for the user to review.

Section 1 is the user's decisions. Sections 2 to 6 reproduce the review table they were made on
(`...\scratchpad\physmat\TABLE.md`, a read-only analysis; nothing was applied). Which material slot the game reads
for damage, penetration, effects and rams is in [MATERIAL_SLOTS_RE.md](MATERIAL_SLOTS_RE.md); read it with
section 2 below, whose "inferred" reading it partly corrects.

Here `...\scratchpad` is
`<scratch>`.

## 1. Decisions (2026-11-09)

**When:** applied in **Stage 2**, after the Stage 1 dbxport rewrite. Per the conversion-depth rule, as a table in the
porting step (dbxport / bf1943_objects), not as hand edits.

| Item | Decision | Slot (MATERIAL_SLOTS_RE) |
|---|---|---|
| WallWooden panel (part_2) | **Apply:** Wood → **Wood_Fragile** | Part: damage certain; effect and sound unchanged (wood either way) |
| antenna_01 / antenna_02 bangers | **Apply:** defaultMaterial → **Metal** | Part: damage certain; the effect change follows the playtest probe |
| A1 dragonteeth chunks | **Keep Brick** (not DICE's Wood_Furniture) | — |
| A2 ind_vehicle_shed panels | **Keep BF1943's Metal_Light** (not BFBC2's Brick wall convention) | — |
| A3 woodwall_01 log wall | **Keep Brick** | — |
| A4 numbers_t01 plates | **Keep as is** | — |
| A5 wire faces | **Keep as is** (wood). The user asked for pictures of both options; see below | Face: matters only if the wire's faces are the hit material (see MATERIAL_SLOTS_RE §5) |
| A6 godRay02 | **Drop its physics** if Wake places it somewhere playable | — |
| A7 / F1 planes | **Zero and Corsair back on BF1943's airframe material** (Aircraft_Airframe / Aircraft_Airframe_corsair) instead of DICE's Metal_Light, which takes about 3× rifle damage. **The bombers keep Bomber_Airframe.** | Part (part damage); whole-entity damage uses the entity default material, to check alongside |
| A8 antenna_01 lattice mast | Not listed among the decisions; the table recommends keeping Metal_Light | — |

**A5 pictures** (both options):
- `...\scratchpad\physmat\a5\A5_comparison.png`: (a) keep wood faces (marked chosen) against (b) Default faces as on
  DICE's wires; per option, the effect, sound and decal of the (Bullet, face) relation in Wake's merged grid and every
  emitter it spawns (wood: 3 emitters, at most 11 particles per hit; Default: 9 emitters, at most 31).
- `...\scratchpad\physmat\a5\A5_object.png`: the wires on Wake (83 placed: 70 wire_13m, 13 wire_8m) and each mesh alone.
- `...\scratchpad\physmat\a5\A5_effects.png`.
- Making these pictures exposed the emitter atlas mismatch; see [EMITTER_ATLAS.md](EMITTER_ATLAS.md)
  (`A5_atlas_mismatch.png`, and the fix's `...\scratchpad\atlas\sheets\A5_atlas_merged.png`).

## 2. What the two material slots do

A ported physics object has materials in two places:
- **Face materials:** per triangle or shape, indexing the file's material list. They appear in the dbx
  `FaceMaterials` and in the wrapper's tail hash list.
- **Part material:** `PartInfoDatas[].MaterialName` in the HavokAsset dbx, one per part. Each part is a health-state
  mesh of the blueprint.

DICE keeps the material list in sync in three places: the dbx `MaterialMappings`, the wrapper's tail hashes and the
packfile's `HavokMaterials`. For example, DICE's ladder lists `metal, metal_seethrough` in all three, while its convex
shape's `userData` still points at index 0 (`metal`).

**The table's reading (inferred from DICE's edits, not proven by RE):** the part material decides damage, penetration
and see-through; the face material decides the impact effect and sound. The evidence:
- Ladders and harbour fences: DICE changed the part only, Metal → Metal_Seethrough. Both have the same damage
  relations (×0 against everything), so the edit only makes sense if the part's Penetrable and SeeThrough flags are
  read.
- Harbour fences: the face also changed, ChickenWire → Metal. ChickenWire has no bullet effect or sound in the grid;
  Metal has sparks and a hollow-metal sound.
- Trenches and pole grounds: DICE uses a Concrete part (not penetrable) under wood faces.

**What the RE says** ([MATERIAL_SLOTS_RE.md](MATERIAL_SLOTS_RE.md)):
- Damage to parts follows the part material: CONFIRMED.
- Penetration follows the hit material's Penetrable flag: CONFIRMED.
- The hit material is the **face** on static model group members (CONFIRMED in code) and probably the **part** on plain
  placed objects (LIKELY; a playtest probe is planned). So on plain objects the effect and sound probably follow the
  part too, not the face as the table assumed.
- Rams follow the contact material: the face on mesh / MOPP shapes, the part on convex shapes.

**Reading the grid:**
- `DamageProtectionMultiplier` / `Threshold` act as "damage multiplier / minimum damage" on the part. Every
  `*_indestructible`, Metal and Concrete relation has ×0.
- `CollisionDamageMultiplier` against a vehicle material is the ramming factor.
- `NeverPenetrate` and the material's `Penetrable` flag control bullet penetration.

**Data used:**
- BF1943's source, read through `bf1943import.Source`; BFBC2's stock data through `meshview.Index`.
- Our ports: `work\ww2\bf1943_objects`, `work\ww2\bf1943_vehicles` and `work\ww2\install`.
- The merged grid: `work\ww2\material_grid\levels\wake_island_s\materials_xenon.dbx` (110 materials, 4,616 relations).
- Scripts in `...\scratchpad\physmat\`: `ext.py` (→ `shared.json`, `ours.json`), `census.py` (→ `census.json`: the
  part and face materials of all 991 BFBC2 object HavokAssets), `grid.py` (→ `grid.json`), `diff.py`;
  `shared_diff.txt` lists the shared files that differ.

## 3. DICE's re-assignments on the shared objects

**Totals:**
- 48 of the 88 shared HavokPhysicsData files differ between BF1943 and DICE (the earlier audit's 47, plus the Chi-Ha,
  whose part list is only reordered).
- 6 differ only in list order: rowing_boat, acacia_01, palmtree_02_banger, palmtree_03_banger, palmtreesmall_01 and
  chiha_mb.
- 11 change only faces.
- 31 change part materials.

**Part material changes:**

| # | Object | Role | Part (size, m) | BF1943 → DICE (part) | Faces BF1943 → DICE | Rule |
|---|---|---|---|---|---|---|
| 1 | airtowerladder_t01 | ladder | ladder 0.5×13.2×0.1 | Metal → **Metal_Seethrough** | metal (kept) | R5 |
| 2 | laddermetal_t03v01 | ladder | ladder1 0.6×4.1×0.2 | Metal → **Metal_Seethrough** | metal (kept) | R5 |
| 3-5 | harbour_fence_1/2/3 | chain-link fence | 0.1×1.0×2.9-5.9 | Metal → **Metal_Seethrough** | chickenwire → metal | R5 |
| 6 | jettybig | jetty / walkway | parts 2-5 (deck sections; whole jetty 5.8×8.7×36) | Brick → **Bridge** (part 1 Metal kept) | wood | R1 |
| 7-9 | jettysmall_1/2/3 | jetty | deck parts 2.0-2.2 × 0.6-0.9 × 3.2-4.4 | Brick → **Bridge** | wood → wood, wood_fragile | R1 |
| 10 | box_medium | crate (dynamic) | 0.8×0.8×0.8 | Wood → **Wood_Banger** | wood_fragile → wood | R2 |
| 11 | pallet_t01v01_br_dy | pallet (dynamic) | 1.2×0.2×1.2 | Wood → **Wood_Banger** | wood_seethrough → wood | R2 |
| 12 | gardenchair | furniture | 0.8×1.0×0.8 | Wood_Furniture → **Wood_Banger** | wood_fragile | R2 |
| 13 | gardentable | furniture | 1.2×0.8×2.0 | Wood_Furniture → **Wood_Banger** | wood_fragile | R2 |
| 14 | pileplanks_t01v01_br | plank pile | 4.5×0.0×0.2 | Brick → **Wood_Banger** | wood | R2 |
| 15 | pileplanks_t02v01_br | plank pile | 5.0×0.2×0.2 | Brick → **Wood_Banger** | wood → wood_log | R2 |
| 16 | pileplanks_t03v01_br | plank pile (2 parts) | 2.5×0.3×1.0 each | part01 Brick → **Wood** (part02 already Wood) | wood → wood_log | R3 |
| 17 | pileplanks_t04v01_br | plank pile (2 parts) | 5.1×1.3×1.3 | Brick → **Wood** ×2 | wood → wood_log, metal | R3 |
| 18 | marketstand_table | table (static) | 4.2×1.4×1.2 | Brick → **Wood** | wood | R3 |
| 19 | shed_t01v01 | small shed | shed_part1 2.5×1.4×3.5 | Brick → **Wood** (ruin Brick kept) | re-export, + metal, wood | R3 |
| 20 | fencecattleend | fence post / rail | part_01 0.1×2.9×0.2 | Wood → **Wood_Fragile** (part_02 Metal kept) | wood_fragile | R4 |
| 21 | wallwooden_t01v01_br | wooden wall panel | DICE re-modelled: 6 parts | (part_2 Wood, ruin Metal) → posts part_01/02 **Wood** (0.6-0.7 m), panels part_03-06 **Wood_Fragile** (1.0-1.5 m) | wood_fragile | R4 |
| 22 | heattank | metal tank | 2.3×1.6×1.4 | Metal → **Metal_Light** | metal | R6 |
| 23 | oildrumexplosive_t01v01_br_dy | barrel | 0.6×0.9×0.5 | Metal_Solid_Cylinder → **Metal_Light** | → metal | R6 |
| 24 | razorwire | wire obstacle | 1.1×1.0×2.2 | RazorWire → **Metal_Light** | chickenwire → razorwire | R7 |
| 25 | razorwire_stand | wire obstacle | 1.3×1.2×2.3 | RazorWire → **Metal_Light** | chickenwire, metal | R7 |
| 26 | propanetank | tank in an enclosure | part1 2.6×4.3×5.9 | Metal → **Wood_Fragile** (ruin Metal) | concrete → chickenwire | re-authored |
| 27 | dragonteeth | tank-trap block + 4 chunks | chunks 0.5-1.5 × 1.2-1.3 × 0.6-1.5 (boxes identical in both games) | Brick → **Wood_Furniture** ×4 (main block Concrete kept) | + metal | outlier |
| 28 | zero_fighter | aircraft | 20 parts | Aircraft_Airframe / Invisible_material / Glass_bulletproof → **Metal_Light** (all 20) | airframe → default | R8 |
| 29 | us_corsair | aircraft | 22 parts | Aircraft_Airframe_corsair / … → **Metal_Light** (all 22) | airframe → default | R8 |
| 30 | aa_bofors_mesh | stationary AA gun | 7 parts | Stationary_Metal → **Stationary_Metal_AA** | stationary_metal | R9 |
| 31 | hmg_agl_windowmount | weapon mount | base | defaultMaterial → **Stationary_Metal** | default → metal | R9 |

**Face-only changes (11),** mostly re-export clean-up (R11):
- boat_house, harbour_04 and harbour_ramp drop concrete_indestructible / metal.
- fencemetalbarbwire_00_t02v01: defaultMaterial → razorwire.
- metal_hedgehog: metal → default.
- oildrumempty: metal_light → metal.
- speakerhorn and watertower drop defaultMaterial.
- mebush_01: tree_static_branch → MiddleGrowth.
- m203grenade gains 40mm_Grenade.
- hmg_agl_stand gains glass_nopenetrate.

**What DICE did not touch:**
- **Brick is not a defect in itself.** It is BFBC2's standard destructible-part material: 957 parts in 991 BFBC2
  files, on building walls including corrugated metal and wood (hangar ×32, nam_vehicleshed ×14), metal cabinets,
  the water tower and 17 ruins.
- **Vehicle class materials stay:** the Kurogane keeps Light_Jeep and the Chi-Ha keeps Medium_Tank.

### Derived rules

| Rule | DICE's re-assignment | When it applies | Rationale and gameplay |
|---|---|---|---|
| **R1** | Destructible deck sections of walkable wooden structures: Brick → **Bridge** | Jetties and piers. BFBC2's stilts_*, com_bridge_wood and parkbridge are all Bridge. | Bridge rams at ×0 against every vehicle (Brick: jeep ×7, tank ×30, boat ×5). Grenades, vehicle explosions and tank-shell explosions do ×0. C4 1/290, rockets 1/100 and bombs ×0.25 still destroy it. Not penetrable. A vehicle can't drive through and collapse the walkway. |
| **R2** | Small loose wooden props (≤ ~5 m; crates, pallets, plank piles, garden furniture; mostly `_Dy`): → **Wood_Banger** | Objects that are physics props | ×0 against every weapon and explosion (Wood_Banger is BFBC2-only). Vehicles still smash them (jeep ×20, tank ×100). Penetrable, wood effect and sound. They get thrown around instead of shredded. |
| **R3** | Static wooden planks, tables and shed planking that BF1943 had given its placeholder Brick part: → **Wood** | BF1943 used Brick on non-masonry pieces | Wood is penetrable (bullets ×0.8, no NeverPenetrate). RPG 1/80, tank shell ×1, bombs ×1 and vehicle explosions ×1 now damage it (Brick: ×0 / ×0.3 / ×0.25 / ×0). Rams: jeep ×20, tank ×100. Wood effect and sound. |
| **R4** | Thin wooden fence panels and rails: → **Wood_Fragile**. Posts and stubs: Wood or Metal | Wooden fences and walls | Small arms break it (×1, AA ×2.5). Grenade 0.5/50. ClientDestructible. |
| **R5** | Open metal (ladders, chain-link, rails) on **indestructible** parts: Metal → **Metal_Seethrough**. Faces that have no hit effect (ChickenWire) → Metal | Ladders, railings, mesh fences | Same damage as Metal (×0). Adds Penetrable and SeeThrough, so bullets and AI line of sight pass. DICE never put Metal_Seethrough in place of a destructible material. |
| **R6** | Thin metal tanks and barrels: → **Metal_Light** | Containers | Bullets ×1.5 / HMG ×0.5, grenade 0.35/35. Penetrable and ClientDestructible. |
| **R7** | Razor wire: part → Metal_Light, face → RazorWire | Wire obstacles | Same pattern as R6, plus RazorWire's hit response on the faces |
| **R8** | Materials BFBC2's grid does not have (Aircraft_Airframe*, Invisible_material): → nearest BFBC2 material (Metal_Light), faces → Default | **Forced by the grid**, not a design choice | **Does not apply to OPFOR:** the merged grid has these materials with BF1943's relations |
| **R9** | BFBC2's gameplay materials on weapon hardware: Stationary_Metal_AA (AA guns), Stationary_Metal (mount bases), 40mm_Grenade, Glass_NoPenetrate | Weapons | Stationary_Metal_AA: bombs ×0.3, large or vehicle explosions ×0 (Stationary_Metal: ×1-2 / ×1.5 / ×0.3) |
| **R10** | Vehicle class materials kept | Vehicles | No change |
| **R11** | Face lists cleaned on re-export | | Cosmetic |
| (outlier) | dragonteeth chunks Brick → Wood_Furniture | Only this object | No other BFBC2 concrete object uses Wood_Furniture. It makes the chunks shootable (×1, HMG ×2). See A1. |

**Two constraints for any remap:**
- **Use only materials the merged grid holds.** Wood_Log and Glass_NoPenetrate, which DICE uses on the plank piles
  and the HMG stand, are **not** in it. A part named with a missing material gets no relations.
- **Keep the material list in sync.** A new part material must be added to MaterialMappings, the wrapper tail and
  HavokMaterials, as DICE does. (The RE also found the wrapper's per-part byte run that mirrors
  `PartInfoData.MaterialName` in 922 of 991 DICE files; see MATERIAL_SLOTS_RE §1.)

## 4. Proposal for our BF1943-only objects

**Scope:** 55 `*_Havok.res` in `bf1943_objects` and 6 in `bf1943_vehicles`. DragonTeeth and WallWooden are included:
they are BF1943 ports placed at BFBC2's own paths (`install` holds our port, not DICE's copy; checked against both
games' lists).

**Confidence:** **H**: DICE's rule or DICE's own copy of the same object decides it. **M**: an analogous DICE object
decides it. **L**: a judgement call.

### Changes proposed (all three approved)

| Object (file) | Part (size, m) | Current part / faces | Proposed | Rule | Conf. |
|---|---|---|---|---|---|
| street_objects/wallwooden_t01v01_br (WallWooden_t01v01_Br_Havok) | part_2: the intact panel, 0.1×2.4×2.0 (health 100) | Wood / wood_fragile | **Wood_Fragile** | R4; DICE's own copy of this wall uses Wood_Fragile on its panels | **H** |
| same | ruin: the stumps, 0.1×0.8×1.9 (health-0 state) | Metal | keep | DICE's wallwooden_t01v02/v03 use Metal posts | H |
| beach_objects/antenna_01 (Antenna_01_Banger_Havok) | banger 0.3×4.7×0.1 | defaultMaterial / metal | **Metal** | DICE's metal bangers: all ~20 (lamppost_01_banger, sign bangers, steelcrate, metalgate) use Metal | M |
| beach_objects/antenna_02 (Antenna_02_Banger_Havok) | polySurface5428 0.1×4.8×0.1 | defaultMaterial / metal | **Metal** | as above | M |

**WallWooden panel (Wood → Wood_Fragile):**
- Small arms now break the panel: bullet, sniper, HMG, shotgun and melee go from ×0 to ×1; AA from ×0.1 to ×2.5.
- Grenade 0.35/35 → 0.5/50. 40 mm 0 → 0.25/25.
- Rams: tank ×100 → ×20, jeep ×20 → ×10, armoured jeep ×3 → ×10.
- Gains ClientDestructible. Still penetrable. Effect and sound unchanged (wood).

**Antenna bangers (defaultMaterial → Metal):**
- The fallen mast takes ×0 from all weapons. Before, bullets did ×1 and explosives had no relation.
- Hit effect and sound: concrete_xs / dirt → metal sparks / hollow metal (if the part is the hit material on plain
  objects; see MATERIAL_SLOTS_RE).
- Rams ×3-5. Low stakes: it is debris.

**Applying them:** all three proposed materials are already in each file's material list (WallWooden: wood_fragile;
the bangers: metal). Only the dbx `PartInfoDatas.MaterialName` changes (and, per the RE, the wrapper's per-part byte
must index the same entry), with no new hash.

### Kept (no DICE rule applies, or the rule already holds)

| Object | Parts (size, m): current | Why keep | Conf. |
|---|---|---|---|
| beachhouse_t01/poleground, beachhouse_t02/poleground | Concrete (14×3×12-20) under wood faces, no health parts | Identical to DICE's house_12_14x8/poleground (Concrete part, wood faces) | H |
| beachhouse_t01/stoneground | Concrete | Identical to DICE's stoneground | H |
| beachhouse_t02 | part_01-16 Brick (2.6-7.0 m wall chunks, health 100); ruin Brick | BFBC2 building walls are Brick (house_12_14x8: Brick ×11). The ruin has only a health-0 state, so its material can't change destruction; DICE ruins use Brick 17 times. | H |
| com_bridge_t07 | part_1-3 Bridge (12-13 m spans); ruin Stone | Already R1 (DICE's com_bridge_wood: Bridge ×3) | H |
| radarbunker_t01, mil_bunker_t01v01 | Concrete_indestructible (9-11 m) | DICE's bunker_1 is Concrete; indestructible by design | H |
| wreck_t01 / wreck_t02 | Metal (ship hulks, 36-55 m) | DICE's boatwreck: Metal | H |
| aircraftcarrier Jap / US | Metal_ship (235 m) | Not BFBC2 data; the grid has Metal_ship with BF1943's relations (R8 does not apply) | H |
| houseeffects fire / fog / smoke | part1 Wood_Fragile (0.1 m trigger, health 10-35) | Effect triggers; no DICE analog | M |
| ind_vehicle_shed_t01v01 | 24 × Metal_Light panels (~2.5×2.1), ruin Metal | BF1943's shoot-through corrugated sheet; see A2 | M |
| antenna_01 | part_1 Metal_Light (2.0×6.8×2.0 mast, health 100, spawns banger); ruin Metal | R5 never replaces a destructible material. DICE's antenna_t01v01_br: Metal_Light. | M |
| antenna_02 | part_1 Metal_Light (0.1×4.8 whip) | as above | H |
| big_radar_dish | Metal (19×6×11, static) | Static, no parts | H |
| bomb_lamp | Metal (0.2×0.5) | No parts; faces already stationary_metal / glass | H |
| bouy_02 (Bouy_01) | S_Buoy_01 Metal_Light (0.3×0.6, health 100), face plastic | Small thin-metal destructible (R6 pattern) | M |
| invisible_boat_wall (LCVP_shell), radar_dish_2 (invisible collision) | invisible_material, metal_radardish | BF1943-only materials that the grid holds | H |
| lamppost_01 (beach_objects) | Level02-04 Wood (fragile parts, 2.5-3.1 m), ruin Metal (1.1 m stump) | DICE's own objects/lamppost_01 and lamppost_woodtobanger: Wood parts, Metal stump | H |
| locker_01 | locker Brick (2.0×2.0×0.6, health 100), faces metal_light | DICE's metal cabinets (cabinetlow/large_metal, server cabinets): Brick part, metal faces | M |
| metal_fence_01 (S_MetalFence_01) | sheet metal_light (3.5×5.2), wreck metal | Solid sheet (MetalSheet shader), not open mesh, so R5 doesn't apply; R6 pattern | H |
| signpost | metal_light (0.1×3.7×1.0, health 400) | DICE: tiresign Metal_Light, other signs Metal | M |
| sp11_godrays (godRay02) | Metal (9×17×8, health 100) | See A6 | L |
| trenches curved_90 / straight_18m | Concrete under wood faces (18-25 m) | Identical to DICE's nam_trenchstraight (Concrete, wood / mud faces) | H |
| vegetation/fill_tree | part1-4 Wood_Seethrough (9-10 m palms, health 400), ruin Concrete | BFBC2-native see-through destructible; no DICE analog | M |
| wires Wire_13m / Wire_8m | cable Metal (10-20 m); faces wood, defaultmaterial | DICE's objects/wires/wire_*: Metal part; faces default. Faces in A5. | H (part) |
| objects/antenna (radio tower, 42 m) | Antenna_State1/2 Ceramic (health 300/100) | BF1943's deliberate C4-only class (Ceramic: C4 1/290, Expack 0.5, everything else ×0); no DICE analog | M |
| dragonteeth | main block Concrete (1.7×3.5×1.7) | DICE: Concrete | H |
| dragonteeth | Part1-4 Brick | See A1 | n/a |
| dragonteeth_merged | Concrete (54 m row, static) | Static | H |
| numbers_t01 (Eight / One / Two / Three) | Brick part, ChickenWire faces (flat 1.2×0.6 plates) | See A4 | L |
| woodwall_01 | Brick under wood faces (0.3×0.8×3.2 log wall, no health parts) | See A3 | n/a |
| buoylarge_t01v01_static | Metal (1.6×6.1, no parts) | Static | H |
| boulder_02, boulder_10-17, cliff_01/02 | Rock / Stone (0.7-18 m, RigidModel, no parts) | DICE's rocks and cliffs: Stone / Rock / Concrete_indestructible; all are ×0 or have no relation | H |
| LCVP (gen_Landingcraft) | 8 parts Light_Boat | R10 | H |
| M4 Sherman | 25 parts Medium_Tank | R10 (Chi-Ha kept Medium_Tank) | H |
| Willys-MB | Light_Jeep + Glass_breakable | R10 (Kurogane kept Light_Jeep + Glass_breakable) | H |
| Willys-MB wreck | Light_Jeep_wreck + Glass_breakable | In the grid | H |
| Mitchell, Sally | 3 parts each Bomber_Airframe | R8 does not apply (the grid has Bomber_Airframe); see A7 | M |

## 5. Ambiguous cases and the user's calls

| # | Object / part | Options | Grid effect of the change | Notes | **Decision** |
|---|---|---|---|---|---|
| **A1** | dragonteeth Part1-4: 4 chunks, 0.5-1.5 m, health 100, Brick | (a) **Wood_Furniture**, DICE's own value on this asset (part boxes identical to 0.1 m); (b) keep Brick | (a): bullets and sniper ×0 → ×1, HMG ×2, AA ×1. Grenade 0.35/35 → 0.5/50, RPG 0 → 0.5/50, bombs 0.25 → 1, vehicle explosion 0 → 1, Expack 1 → 0.5. Rams: jeep ×7 → ×20, boat ×5 → ×20, tank ×30 → ×10. NeverPenetrate is lost. Effect and sound concrete → wood. | Parity says (a); gameplay intuition says (b): concrete chips that rifles destroy and that make a wood sound. (a) also needs Wood_Furniture added to the file's material list in all three places. | **(b) keep Brick** |
| **A2** | ind_vehicle_shed_t01v01: 24 corrugated panels, Metal_Light | (a) keep (BF1943); (b) **Brick**, BFBC2's convention for building walls (hangar ×32, nam_vehicleshed ×14, shed_1, all with metal_light faces) | (b): bullets ×1.5 → ×0, HMG ×0.5 → ×0. Penetration lost (NeverPenetrate). Bombs ×1 → ×0.25. Rams: jeep / boat ×100 → ×7 / ×5. Effect metal → concrete. | DICE also uses Metal_Light on panels: doorwarehouse_t01v01 ×4. With (a), a squad can shred the shed with rifles, as in BF1943. | **(a) keep Metal_Light** |
| **A3** | woodwall_01: 3.2 m log wall, Brick, no health parts | (a) keep Brick: not penetrable, logs are cover; (b) **Wood**, by analogy with R3 | (b): bullets penetrate (×0.8), effect concrete → wood. Damage doesn't matter (no health parts). | DICE's own log material (Wood_Log, timberpile) is not in the merged grid. Recommend (a). | **(a) keep Brick** |
| **A4** | numbers_t01 ×4: 0-thickness 1.2×0.6 plates, Brick part, ChickenWire faces | (a) keep; (b) part → Wood_Fragile or Metal_Light, so a plate that bullets pass through can also be shot down | (a): explosives only (grenade 0.35/35, C4 1/290). (b): small arms break it. | No BFBC2 analog. Check where Wake places them before deciding. | **(a) keep as is** |
| **A5** | wires: wood faces on a cable | (a) keep; (b) faces → Default, as on DICE's own wires | Cosmetic only: wood splinters and wood sound → concrete_xs and dirt sound | It needs the havok face list changed (MOPP material index); not worth it alone | **(a) keep as is** (pictures of both options made; §1) |
| **A6** | godRay02: Metal collision on a light-shaft mesh, 9×17×8 m | (a) keep; (b) drop its physics if Wake places it in a playable spot | Solid metal volume: blocks bullets and players | Check whether Wake uses it (sp11 name). It may only be in the bundle as a dependency. | **(b) drop its physics if placed somewhere playable** |
| **A7** | Bombers (Mitchell, Sally): Bomber_Airframe | (a) keep BF1943's material and relations; (b) Metal_Light to match the installed Zero and Corsair | See F1 for the size of the gap | Only consistent with the planes once F1 is settled | **(a) keep Bomber_Airframe**; the fighters move back to BF1943's airframe (F1) |
| **A8** | antenna_01 lattice mast: Metal_Light | (a) keep; (b) Metal_Seethrough (R5) | (b) makes the mast indestructible (×0) and loses its banger destruction | R5 never replaced a destructible part. Recommend (a). | No decision recorded |

## 6. Related findings outside the scope (shared objects already installed)

**F1: the flyable Zero and Corsair use DICE's re-material.** The install ships DICE's `Zero_Fighter_Havok` /
`US_corsair_Havok`: 20 and 22 parts, all Metal_Light, faces Default. So the WW2 fighters on Wake are damaged as light
metal props, not with BF1943's airframe relations. Against Aircraft_Airframe, Metal_Light takes:
- bullets ×0.5 → ×1.5, sniper ×0.85 → ×1.5, shotgun ×0 → ×1.5;
- HMG ×1.6 → ×0.5;
- C4 ×3 → 1/290, rifle grenade ×3 → ×1, hand grenade ×1.5 → 0.35/35;
- tank ram ×50 → ×20.

DICE's change was forced by its grid (R8), but ours has the airframe materials. **Decision:** the Zero and Corsair go
back to BF1943's airframe material (Stage 2). The table noted that vehicle damage should be checked in game, since the
vehicle health path may use other data too; the RE adds that whole-entity damage reads the entity's default material
(MATERIAL_SLOTS_RE §2).

**F2: Wake's static model group carries BF1943's face materials for shared objects.**
`StaticModelGroupEntity_HavokAsset.res` is converted from BF1943. Its list: Sandbags, Wood_Fragile, Wood_Seethrough,
defaultMaterial, Wood, Metal, ChickenWire, RazorWire, Brick. The members (fencecattleend ×518, razorwire ×176,
fencecattle_00deg ×163, razorwire_stand ×131, barriersandbag_1 ×95, fencemetalbarbwire ×79, …) point at BFBC2's
member assets for part data, but their faces are BF1943's, so DICE's R5 and R7 face fixes don't reach Wake's placed
copies: razorwire keeps ChickenWire faces, which have no bullet effect. The RE confirms in code that a group member's
hit material is its face material, so these faces decide penetration, effect and sound for every member. No decision
on F2 is recorded.

**F3: DICE materials missing from the merged grid.** Wood_Log and Glass_NoPenetrate appear in DICE files the install
ships (pileplanks_t03 faces in the static group; the hmg_agl_stand, if installed). A relation against them falls back
to none. Consider adding them to material_grid. No decision recorded.

## Summary

- DICE's 31 part changes reduce to 7 role rules (R1-R7). R8 is forced by DICE's grid and does not apply to OPFOR.
- Applied to our 61 BF1943-only files, the rules call for 3 confident changes, all approved: WallWooden's panel →
  Wood_Fragile, and the two antenna bangers → Metal.
- Of the 8 ambiguous cases, the user kept the current material on A1-A5, chose to drop godRay02's physics if it is
  playable (A6), and kept Bomber_Airframe on the bombers (A7). A8 has no recorded decision.
- The biggest effect found, F1, is reversed: the Zero and Corsair go back to BF1943's airframe material.
- Everything is applied in Stage 2, after the Stage 1 dbxport rewrite.
