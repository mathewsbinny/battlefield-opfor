# Physics materials: slots, damage, penetration, impact effects

**Status:** **written** (KB1, 2026-11-28). The engine side is **static only** (project-opfor-bfbc2's RE of
2026-11-09, carried into the suite's spec); one row is still **to confirm** in game. Addresses checked against DC0's
database on 2026-11-28.

## 1. Current truth: what the engine reads
- **The material grid.** One grid partition per level holds only the level's materials, in its own order; a relation
  between two materials carries damage, effect, sound and penetration data (MAT-GRID-1 to MAT-GRID-8). A material
  the grid lacks has no relations (MAT-FX-3). The runtime material id is the grid index plus flag bits (Penetrable
  0x80000000, SeeThrough 0x20000000), built at 0x10029E0.
- **Three slots on an object** (MAT-SLOT-1 to MAT-SLOT-6):
  - the **part material**: one byte per destructible part in the physics wrapper's `.res`, indexing the wrapper's
    material list and mirroring the DBX `PartInfoData.MaterialName` (922 of DICE's 991 object HavokAssets; the other
    69 use one shared byte); read per health state;
  - the **face material**: per `hkpExtendedMeshShape` subpart (its first `hkpMeshMaterial`), not per triangle; read at
    0xAAEEE0 / 0xAADE10;
  - the entity's **default material** (`entity+0x30`) for objects without parts.
- **Verdicts** (MATERIAL_SLOTS_RE, spec MAT-SLOT-5, MAT-PEN-1, MAT-FX-1, MAT-FX-2):

  | What | Slot | Grade |
  |---|---|---|
  | Bullet and explosion damage to a destructible part | part material (server 0x722990, client 0x8D6730, explosions 0x6A19A0) | observed in code |
  | Damage to an object without parts | the entity's default material | observed in code |
  | Penetration | the hit material's Penetrable flag, unless the relation sets NeverPenetrate (0x6F6570) | observed in code |
  | The hit material on a static model-group member | the group's face material | observed in code |
  | The hit material on a plain placed object | **probably the part material** (MAT-PEN-3) | inferred, **to confirm** |
  | Impact effect, sound and decal | the hit material (0x822D60; relation lookup 0x6F0550) | observed in code |
  | Vehicle rams and contacts | the face on mesh / MOPP shapes, the part on convex shapes (0xAB0710) | observed in code |

  In one sentence: damage follows the part material; penetration, effects and sounds follow the hit material, which is
  the face on model-group members and probably the part on everything else.
- **The open row, narrowed (KB1, 2026-11-28).** The hit path's last step (0xAB5430, reached from 0x8F47F0 through
  0xB059D0) chooses between two reads on one condition of the physics object: the per-part byte (per health state)
  or the subpart's face material. Which branch a plain placed object takes depends on its runtime physics, not on the
  code, so the row stays **to confirm**; the play-test probe plan (MATERIAL_SLOTS_RE section 4: a hangar wall, a
  ladder, a group-placed fence, a rammed jetty) settles it.

## 2. The model groups' AABB w lanes
DICE's model-group physics (forest, middle growth, static and rigid groups: one `hkpExtendedMeshShape` whose subparts
are the placed objects) carry non-zero `w` lanes in `aabbCenter` and `aabbHalfExtents`; BF1943's Havok 4.6.1 files
have 0. The rule that reproduces DICE's values bit for bit on all 299 model-group shapes (HAVOK-AABBW-1): the w lanes
of the subparts' rotation columns, from each subpart's quaternion, run through the AABB arithmetic in f32. It lives in
the suite's `rust/bc2-convert/src/havokport.rs` (`subpart_w_lanes`, `aabb_w`; ported from `havokport.py` in round F2b,
2026-11-18). Whether the game reads the w lanes at all is not known; the suite writes DICE's values either way.

## 3. OPFOR's decisions for its BF1943 objects (the user, 2026-11-09)
DICE re-assigned the physics materials of 47 of the 88 objects both games share. The user approved copying DICE's
rules onto the BF1943-only objects by role, with each ambiguous case reviewed
([PHYSICS_MATERIALS.md](../../../research/opfor/PHYSICS_MATERIALS.md) section 1):
- **applied** (project-opfor-bfbc2, 2026-11-10, `physmat.py` and `bf1943_objects`; in the suite's Rust since OR4,
  2026-11-27): WallWooden's panel Wood to Wood_Fragile; the two antenna bangers to Metal; the Zero's and Corsair's
  part materials back to BF1943's airframe materials instead of DICE's Metal_Light (which takes about three times the
  rifle damage), the bombers keeping Bomber_Airframe;
- **kept**: the dragon's teeth (Brick), the vehicle shed's panels (Metal_Light), the log wall (Brick), the number
  plates, the wire faces (wood);
- **gameplay targets independent of the open row:** BF1943's face lists in Wake's static model group are the hit
  material of every member (razorwire keeping ChickenWire faces means no bullet effect on 176 placed copies).

## 4. Where it applies
These rules govern every conversion that writes physics: the BF1943 port (Pacific War), the BFBC1 port, and the map
editor's prefabs. The suite's install and import tools write the part byte and the DBX together, as DICE's files
keep them (MAT-SLOT-2).

## Sources
- `<suite>/spec/engine/materials.md` (MAT-GRID-*, MAT-SLOT-*, MAT-PEN-*, MAT-FX-*, MAT-TEX-*),
  `<suite>/spec/formats/havok.md` (HAVOK-RUN-1 to HAVOK-RUN-3, HAVOK-AABBW-1), `<suite>/spec/formats/collision.md`
  (COLL-MG-1).
- [MATERIAL_SLOTS_RE.md](../../../research/opfor/MATERIAL_SLOTS_RE.md) (2026-11-09),
  [PHYSICS_MATERIALS.md](../../../research/opfor/PHYSICS_MATERIALS.md) (2026-11-09),
  [HAVOK_AABB_W.md](../../../research/opfor/HAVOK_AABB_W.md) (2026-11-09).
- project-opfor-bfbc2 commits 4f2782a and 3201e3d (2026-11-10: the decisions applied) and merge 706b909 (round OR4,
  2026-11-27: physmat on the suite's Rust); the suite's ROADMAP row F2b (2026-11-18).
- DC0's database (`bc2tools exedb`, read 2026-11-28) for the narrowed open row.
