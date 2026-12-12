---
title: Physics materials
type: explanation
audience: developer
status: current
owner: engine
last-reviewed: 2026-12-11
---
# Physics materials

This page explains which material slot on an object decides damage, penetration and impact effects in the BFBC2
engine, and what that means for content ported from BF1943 and BFBC1. Read it before you change a converter that
writes physics data.

## The problem
An object carries up to three material slots, and different engine paths read different slots. A converter that
writes the wrong slot gives an object the wrong health, lets bullets through the wrong walls, or plays no impact
effect. BF1943's and BFBC1's objects also use materials that BFBC2's level grids do not know.

## How it works

### The material grid
One grid partition per level holds only that level's materials, in its own order. A relation between two materials
carries damage, effect, sound and penetration data (MAT-GRID-1 to MAT-GRID-8). A material the grid lacks has no
relations (MAT-FX-3). The runtime material id is the grid index plus flag bits (Penetrable 0x80000000, SeeThrough
0x20000000), built at 0x10029E0.

### The three slots
| Slot | Where it is stored | Read for |
|---|---|---|
| **part material** | one byte per destructible part in the physics wrapper's `.res`, indexing the wrapper's material list and mirroring the DBX `PartInfoData.MaterialName`; read per health state | bullet and explosion damage to a destructible part (server 0x722990, client 0x8D6730, explosions 0x6A19A0) |
| **face material** | per `hkpExtendedMeshShape` subpart (its first `hkpMeshMaterial`), not per triangle; read at 0xAAEEE0 / 0xAADE10 | the hit material on a static model-group member; vehicle contacts on mesh and MOPP shapes (0xAB0710) |
| **default material** | the entity (`entity+0x30`) | damage to an object without parts |

The rules are MAT-SLOT-1 to MAT-SLOT-6. In one sentence: **damage follows the part material; penetration, effects
and sounds follow the hit material**, which is the face material on model-group members and probably the part
material on everything else.
- **Penetration** uses the hit material's Penetrable flag, unless the relation sets NeverPenetrate (0x6F6570;
  MAT-PEN-1).
- **Impact effect, sound and decal** use the hit material (0x822D60; relation lookup 0x6F0550; MAT-FX-1, MAT-FX-2).
- **The hit material on a plain placed object** is probably the part material (MAT-PEN-3, inferred). The hit path's
  last step (0xAB5430, reached from 0x8F47F0 through 0xB059D0) chooses between the per-part byte and the subpart's
  face material on one condition of the physics object, which depends on its runtime physics. **Static only.**

### Model-group AABB w lanes
DICE's model-group physics (forest, middle growth, static and rigid groups: one `hkpExtendedMeshShape` whose subparts
are the placed objects) carry non-zero `w` lanes in `aabbCenter` and `aabbHalfExtents`; BF1943's Havok 4.6.1 files
have 0. The rule that reproduces DICE's values bit for bit on all 299 model-group shapes is HAVOK-AABBW-1: the w lanes
of the subparts' rotation columns, from each subpart's quaternion, run through the AABB arithmetic in f32. Whether
the game reads the w lanes is unknown; the converters write DICE's values either way.

## Design choices
- **Write the part byte and the DBX together,** as DICE's files keep them (MAT-SLOT-2). Every conversion that
  writes physics follows this: the BF1943 port, the BFBC1 port and the map editor's prefabs.
- **BF1943-only objects get DICE's rules by role.** DICE re-assigned the physics materials of 47 of the 88 objects
  both games share. The user approved copying DICE's rules onto the BF1943-only objects by role, with each ambiguous
  case reviewed. The conversion lives in xenolith's `x360_frostbite::physmat`, which the suite re-exports. Examples:
  - a wooden wall panel goes from Wood to Wood_Fragile, and the antenna bangers to Metal;
  - the Zero's and Corsair's part materials stay BF1943's airframe materials instead of DICE's Metal_Light, which
    takes about three times the rifle damage; the bombers keep Bomber_Airframe;
  - the dragon's teeth (Brick), the vehicle shed's panels (Metal_Light), the log wall (Brick), the number plates and
    the wire faces (wood) are kept.
- **Face lists on model groups are gameplay data.** BF1943's face lists in Wake's static model group are the hit
  material of every member, so razorwire that keeps ChickenWire faces plays no bullet effect on its 176 placed copies.

## Limits
- The hit material on plain placed objects (MAT-PEN-3) needs a live probe: a hangar wall, a ladder, a group-placed
  fence and a rammed jetty settle it.
- Whether the engine reads the AABB w lanes is unknown.

## See also
- Spec: `<suite>/spec/engine/materials.md` (MAT-GRID-*, MAT-SLOT-*, MAT-PEN-*, MAT-FX-*),
  `<suite>/spec/formats/havok.md` (HAVOK-RUN-*, HAVOK-AABBW-1), `<suite>/spec/formats/collision.md` (COLL-MG-1).
- [Rendering of ported content](../../../engine/rendering-ported-content.md) for the visual side of the same objects.
