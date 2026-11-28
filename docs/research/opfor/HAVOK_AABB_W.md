# Havok model-group AABB w lanes: DICE's rule, decoded (2026-11-09)

> Origin: project-opfor-bfbc2 `research/HAVOK_AABB_W.md`, last changed in commit eb0195c 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current. The rule is the suite's spec rule HAVOK-AABBW-1 and lives in Rust since round F2b
> (2026-11-18): `rust/bc2-convert/src/havokport.rs` (`subpart_w_lanes`, `aabb_w`); the Python `havokport.py` and the
> branch `stage3/aabb-w` named below are history. Current truth:
> [materials-physics.md](../../engine/materials-physics.md) section 2.

BFBC2's model-group physics files (forest, middle growth, static and rigid model groups: one hkpExtendedMeshShape
whose shape subparts are the placed objects) carry non-zero values in the **w** lane of `aabbCenter` and
`aabbHalfExtents`. BF1943's Havok 4.6.1 files have 0 there. To convert BF1943's model groups the way DICE's files
look, havokport has to write the same w values. This write-up records the rule that reproduces them.

**Result:** the rule below gives `aabbCenter.w` and `aabbHalfExtents.w` **bit-identical to DICE's on all 299
model-group shapes** of BFBC2's levels (the 299 are shapes, i.e. hkpExtendedMeshShapes built of shape subparts, across
the levels' `*_havokasset.res` files). The previous rule matched 146.

**Where it is:**
- Suite, both `<suite>` (branch `stage3/aabb-w`) and
  `<suite>` (`main`): commit `364c206`, in
  `bfbc2-bf1943-import\havokport.py` (`subpart_w_lanes`, `aabb_w`, called from `shape_subparts_to_550`). The two
  worktrees' `havokport.py` are identical.
- The earlier rule: commit `c3013ab` (146 of 299 exact).
- Test: `bfbc2-bf1943-import\tests\test_havokport.py`, `model_group_w`: DICE's mp_004 / mp_005 model groups with every
  w lane zeroed come back with all 7 shapes bit-identical and every file byte for byte.
- Scratch: `<scratch>\aabbw\`:
  `a1.py` … `a19.py` (the search), `a3_out.pkl` (per-shape errors of the old rule), `proposed.py` (the rule),
  `verify.py` (the check over every DICE model-group file). The inputs are DICE's shapes in `..\s3\dice_ems.pkl`.

## 1. What is in the w lanes

- Each shape subpart has a transform: a quaternion (x, y, z, w) turned into three rotation columns, plus a
  translation. The rotation is 3 × 3, but Havok stores each column as a 4-vector, and DICE's exporter leaves
  **non-zero w lanes** in them. They are not part of the rotation (Havok ignores them).
- `translation.w` is 1.0 on every subpart with children (all 277,950 such subparts in BFBC2's levels); Havok's empty
  last subpart keeps 0 (commit `c3013ab`).
- `hkpExtendedMeshShape::addShapesSubpart` builds the shape's AABB from the subparts' transforms. The stored
  `aabbCenter.w` / `aabbHalfExtents.w` behave exactly as if the w lanes went through the same box arithmetic as x, y
  and z (the likely explanation is 4-wide vector maths; that part is an inference, not read from Havok's code).

## 2. The rule

**Rotation columns' w lanes** (float32):

```
lane0 = 2(yz - xw)      # column 0's w = column 2's y (R12)
lane1 = 2(yw + xz)      # column 1's w = column 2's x (R02)
lane2 = 0
```

**The box,** subpart by subpart in file order:
1. For each child (a convex shape: box or convex vertices) of the subpart:
   - centre.w = 1.0 (translation.w) + lanes · child box centre (x, y, z);
   - half.w = |lanes| · child half extents + the child's convex radius;
   - the subpart's lo / hi are the min / max of centre.w ∓ half.w over its children.
2. If a box is already stored, widen lo / hi by the stored box (centre ∓ half).
3. Store centre = (hi + lo) / 2 and half = (hi − lo) / 2 **in float32**, then go on to the next subpart.

Subparts without children are skipped. A shape that also has triangle subparts gets no w from this rule.

```python
import numpy as np

def subpart_w_lanes(q):
    x, y, z, w = (np.float32(v) for v in q)
    two = np.float32(2)
    return np.array([two * (y * z - x * w), two * (y * w + x * z), np.float32(0)], np.float32)

def aabb_w(parts):                      # parts: [(quaternion, [(centre xyz, half xyz, radius)])]
    cen = half = None
    one, h5 = np.float32(1), np.float32(0.5)
    for q, children in parts:
        if not children:
            continue
        cw = subpart_w_lanes(q)
        lo = hi = None
        for c, h, r in children:
            cc = one + np.float32(np.dot(cw, np.asarray(c, np.float32)))
            he = np.float32(np.abs(cw * np.asarray(h, np.float32)).sum()) + np.float32(r)
            lo = cc - he if lo is None else min(lo, cc - he)
            hi = cc + he if hi is None else max(hi, cc + he)
        if cen is not None:                                   # merge into the stored box
            lo, hi = min(cen - half, lo), max(cen + half, hi)
        cen, half = (hi + lo) * h5, (hi - lo) * h5            # stored in float32 after every subpart
    return None if cen is None else (float(cen), float(half))
```

(`proposed.py`, as committed in `havokport.py`.)

## 3. How it was found

- **The old rule** (`c3013ab`): lanes `(2(xw − yz), 2(yw + xz), 0)` and one box over all children. It matched 146 of
  299 shapes; half were within 0.001 and 90 % within 0.1.
- **`a3.py` / `a9.py` / `a10.py`:** in the shapes that missed, specific children landed outside DICE's box; the
  misses were on tilted placements of tall children (the error shows only where `yz − xw` is large).
- **`a14.py`:** tried every signed rotation-matrix element (and zero) for lanes 0 and 1 against the missed shapes;
  `a15.py` compared the two signs of lane 0 directly.
- **The lane-0 sign rule:** lane 0 is `2(yz − xw)`, i.e. +R12, column 2's y; the old `2(xw − yz)` had the sign
  reversed.
- **`a16.py` / `a17.py`:** float32 evaluation orders for the lanes, the centre and the half extents, and alternative
  ways to store centre / half (`hi − c`, `lo + h`, multiplying by 0.5 first), counted bit for bit.
- **`a18.py` / `a19.py`:** the merge order. Merging child by child reached 296; merging **subpart by subpart**, with
  centre / half re-stored in float32 after each, reached all of them. One box over all children is off by rounding.
- **`verify.py`:** runs the suite's `shape_subparts_to_550` on every DICE model-group `*_havokasset.res` under
  `levels/` with the w lanes it writes zeroed, once with the old functions and once with `proposed.py`'s, and counts
  shapes whose 32 bytes of `aabbHalfExtents` + `aabbCenter` come back bitwise equal, plus whole files byte for byte.
  Its printed output was not saved in the scratch folder; the 299 / 299 figure is the one recorded in commit
  `364c206` and in the `aabb_w` docstring.

## 4. Does the game use w?

**Probably not.** The suite's docstring states that Havok ignores the w lanes of the rotation columns, and the AABB
w values look like a by-product of the box arithmetic rather than authored data. No RE of BFBC2Game.exe's reads of `aabbCenter.w` /
`aabbHalfExtents.w` is in the notes, so this is an inference, not a finding. Writing DICE's values anyway costs
nothing and keeps converted files byte-comparable with DICE's (the test checks files byte for byte).
