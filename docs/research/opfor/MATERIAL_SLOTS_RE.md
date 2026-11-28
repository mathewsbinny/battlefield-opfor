# Physics-material slots in BFBC2Game.exe: which one the game reads (2026-11-09)

> Origin: project-opfor-bfbc2 `research/MATERIAL_SLOTS_RE.md`, last changed in commit eb0195c 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current. Its verdicts are the suite's spec rules MAT-SLOT-5, MAT-SLOT-6, MAT-PEN-1 to MAT-PEN-3
> and MAT-FX-1 / MAT-FX-2; every address below was rechecked against DC0's database. The open row (section 3) stays
> open but is narrowed: the hit path's last step chooses between the part byte and the face material on one condition
> of the physics object, so the play-test probe (section 4) still decides it. The Ghidra project and scratch files
> named below are not kept. Current truth: [materials-physics.md](../../engine/materials-physics.md).

A static, read-only RE of BFBC2Game.exe in Ghidra. It answers one question for the physics-material work
(PHYSICS_MATERIALS.md): when a bullet, an explosion or a vehicle hits an object, which of the object's material slots
does the game read? Nothing was run in game. One question is still open and needs the playtest probe in section 4.

The raw material is in the session scratchpad
`<scratch>\matslot\`:
- `c1.txt` … `c62.txt`: the Probe.java command files (`dec:`, `callers:`, `xref:`, `strhas:`, `vtable:`, `range:`);
- `out\g*.txt` / `out\s1.txt`: the probe output (decompiles, callers, string hits), with `.log` files beside them;
- `run.sh`: the headless Ghidra driver (a read-only copy of the BC2 project in `gp\`);
- `scripts\run_census.py`, `run_bytes.py`, `rbone.py`, `rbnames.py`, `pe.py`: the data-side checks;
- `out\census_run.txt` / `out\census_runs.json`: the wrapper byte census over DICE's 991 object HavokAssets.

## 1. The three slots

| Slot | Where it lives | How the game reads it |
|---|---|---|
| **Part material** | The physics wrapper `.res`'s per-part byte run (one byte per part, indexing the wrapper's tail material list). It mirrors the dbx `PartInfoData.MaterialName`. | Vtable+0xE0 (`0xAAED90`); per health state at `0x6D84D0`. |
| **Face material** | Per hkpExtendedMeshShape **subpart**: the subpart's first hkpMeshMaterial. It is **not** per triangle. | `0xAAEEE0` / `0xAADE10`. |
| **Runtime material id** | Built from the material grid: the grid index plus flag bits (Penetrable `0x80000000`, SeeThrough `0x20000000`, …). | Built at `0x10029E0`. |

**Census of the part byte run** (`run_census.py` over DICE's 991 HavokAssets, `out\census_run.txt`):
- In 922 of 991 files the per-part bytes name exactly the materials of `PartInfoData.MaterialName`.
- The other 69 use a single shared byte instead of one per part. Examples: com_bridge_old, tow2, shed_1, ice_01,
  camonet_01, the stationary weapon mounts and the Vietnam tanks.
- In 403 files the tail material list equals the dbx face material list.
- The most common prefix before the per-part bytes is `00 00 01` (666 files).

**Relation lookups:**
- Relations between two materials are read by `0x1005730`.
- Damage relation: `0x6E44A0`.
- Effect and sound relation: `0x6F0550`.
- Vehicle relation: `0x6F0680`.

## 2. Verdicts

| Question | Slot used | Addresses | Confidence |
|---|---|---|---|
| Bullet damage to a destructible part | Part material | `0x722990` (server), `0x8D6730` (client), `0x6122B0` | CONFIRMED |
| Explosion damage to a destructible part | Part material | `0x6A19A0` | CONFIRMED |
| Whole-entity damage (no parts) | The entity's default material (`entity+0x30`) | — | CONFIRMED |
| Does the bullet penetrate? | The hit material's Penetrable flag, unless the relation sets NeverPenetrate | `0x6F6570` | CONFIRMED |
| Which material is "the hit material" on a plain placed object | Part material | path `0x8F47F0` → `0xB059D0` → `0xAB5430` | **LIKELY** (to confirm in game) |
| Which material is "the hit material" on a static model group member | Face material | — | CONFIRMED in code |
| Bullet impact effect, sound and decal | The hit material (part on plain objects, face on group members) | `0x822D60` | CONFIRMED (the slot it reads); which slot feeds it on plain objects is the LIKELY row above |
| Vehicle rams and collisions | The contact material: the face for mesh / MOPP shapes, the part for convex shapes | `0xAB0710`; `0x70F720` | CONFIRMED in code |

What this means in one sentence: **damage always follows the part material; penetration, effects and sounds follow
"the hit material", which is the face on model-group members and (probably) the part on everything else; rams follow
the face or the part depending on the shape type.**

This partly contradicts the working assumption in PHYSICS_MATERIALS.md section 0 (the review table's "inferred, not
proven by RE" reading: part = damage and penetration, face = effect and sound). The RE agrees on damage and
penetration, but on plain placed objects the effect and sound probably come from the part as well.

## 3. Still open

Only one row is not settled: **the hit material on plain placed objects.** The path from the ray hit to the
material (`0x8F47F0` → `0xB059D0` → `0xAB5430`) points at the part, but it was not followed to the end with certainty.
If it comes back as the face material, then faces drive penetration and impact effects everywhere, not just on
model-group members.

## 4. Playtest probe plan

Two probes, read-only breakpoints or logging hooks (nothing patched):
- **Probe A, `0x722990`:** server-side part damage. Log the material id it receives (grid index and flag bits) and
  the part index.
- **Probe B, `0x8D6730`:** client-side part damage, the same log; plus **`0x822D60`:** the impact effect's hit
  material (the material it passes to the effect / sound / decal lookup).

**Shots:**

| # | Target | What it carries | Expected (per section 2) | If instead … |
|---|---|---|---|---|
| 1 | A hangar wall | Part **Brick**, faces **metal_light** | A and B see Brick. `0x822D60` sees Brick: concrete effect, no penetration (Brick has NeverPenetrate). | `0x822D60` sees metal_light (metal sparks, bullets go through): **faces are the hit material on plain objects**. Damage would still be Brick at A / B. |
| 2 | A ladder | DICE's ladder: part **Metal_Seethrough**, faces **metal** | `0x822D60` sees Metal_Seethrough; bullets pass (Penetrable). | It sees metal and bullets stop: faces again. This is the cleanest penetration check, since only the part has the Penetrable flag. |
| 3 | A group-placed fence | A static model group member (e.g. Wake's razorwire / fencecattle copies, whose group faces are BF1943's) | `0x822D60` sees the **face** material of the group's subpart (CONFIRMED in code). A / B are not expected to fire unless the member has destructible parts. | Anything else means the code reading was wrong; recheck `0xAAEEE0` / `0xAADE10`. This shot is the control. |
| 4 | A jeep rammed into a jetty | Jetty: part **Bridge** (×0 against every vehicle), faces **wood** (jeep ×20) | The contact material is the face if the jetty's collision is a mesh / MOPP shape, the part if it is convex (`0xAB0710`). | The notes don't record which shape type the jetty uses, so the expected result depends on that; check the jetty's HavokAsset first. A ram that damages the walkway means the face (wood) decided it; one that does nothing means the part (Bridge). |

No probe address for the ram is fixed in the plan. The candidates from the RE are the vehicle relation lookup
`0x6F0680` and the collision paths `0xAB0710` / `0x70F720`.

**Reading the outcomes:**
- **Shots 1 and 2 show the part:** the LIKELY row becomes CONFIRMED. Part edits control damage, penetration and
  effects on plain objects; face edits only matter on model-group members and for rams on mesh shapes.
- **Shots 1 and 2 show the face:** faces drive penetration and impact effects everywhere; parts only drive damage.
  Then every face list we port matters for gameplay, not just for looks.
- **Shot 3** should show the face either way. If it does, the BF1943 face lists in Wake's static model group
  (PHYSICS_MATERIALS.md F2) are live gameplay data today.
- **Shot 4** tells whether a jetty's walkway can be rammed; it follows the shape type, not either slot alone.

## 5. Implications for the physics-material decisions

Which slot to edit for which effect:

| Gameplay effect wanted | Edit | Certainty |
|---|---|---|
| How much damage a destructible part takes (small arms, explosives) | Part material: dbx `PartInfoDatas[].MaterialName` **and** the wrapper's per-part byte, with the material in the dbx MaterialMappings, the wrapper tail and the packfile HavokMaterials | CONFIRMED |
| Damage to an object without parts | The entity's default material | CONFIRMED |
| Bullet penetration / AI see-through on a plain placed object | Part material (if the probe confirms); faces otherwise | LIKELY |
| Impact effect, sound and decal on a plain placed object | Part material (if the probe confirms); faces otherwise | LIKELY |
| Penetration, effect and sound on a static model group member | The group's face material (the group's own HavokAsset face list, not the member's file) | CONFIRMED |
| Ram damage | Face for mesh / MOPP collision, part for convex collision | CONFIRMED in code |

What this does to the decisions in PHYSICS_MATERIALS.md:
- **WallWooden panel → Wood_Fragile and the antenna bangers → Metal:** both are part edits, so their damage change is
  certain. Their effect and sound change follows the probe.
- **A5 (wire faces kept as wood):** if the probe confirms the part as the hit material, the wires' faces do nothing
  for bullets on a plain placed wire (their part is Metal), and the keep / change choice is moot. The notes don't
  record whether Wake places the wires as plain objects or as model-group members; if they are group members, the
  group's faces decide.
- **F2 (BF1943 faces in Wake's static model group):** these faces are the hit material for every group member
  (CONFIRMED in code). Razorwire keeping ChickenWire faces means no bullet effect on 176 placed razorwire copies.
  This is a real gameplay target, independent of the probe.
- **A7 / F1 (planes):** part damage follows the part materials (Metal_Light now; BF1943's airframe material after
  Stage 2). Whole-entity damage uses the entity default material, which the notes do not record for the Zero or
  Corsair; check it alongside the part change.
- **If the probe shows faces drive hits on plain objects:** faces drive penetration and effects everywhere. Then the
  face lists of every ported object need the same review the part materials got, and DICE's face-only changes (R5's
  ChickenWire → Metal on fences, R7's RazorWire faces) become gameplay changes, not clean-up.
