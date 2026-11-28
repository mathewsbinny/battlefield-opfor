# WW2 port audit: Wake's shader coverage and audio against DICE (2026-11-09)

> Origin: project-opfor-bfbc2 `research/WW2_SHADER_AUDIO_AUDIT.md`, last changed in commit 6e1fbe0 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. Its A.4 fixes were applied (OPFOR 896945d, a4c14b1, 2026-11-09). Shader coverage was re-checked on 2026-11-16: no drawn surface shader lacks an entry on any WW2 level ([PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md) O9). Its audio findings became spec rules SND-WAVE-1 / SND-WAVE-2. Current truth: [audio](../../engine/audio.md), [rendering and shaders](../../engine/rendering-shaders.md).

> **KB3 (2026-11-28):** the hand-held weapons keep donors as the in-game default; their translations on Dx9 / Dx10 /
> Dx11 are switchable output, under SC1 (K26, the user, 2026-11-28). The Dx9 port is kept and re-estimated after SC1
> (review decision DX9-PORT). Current truth: [rendering and shaders](../../engine/rendering-shaders.md).

This audit was read-only. Its scripts are in the session scratchpad `shaudio\` (s1–s7: shaders, b1–b7: audio).

Sources:
- **Installed level:** `game\Package\levels\wake_island_s`. It is byte-identical to `work\ww2\install` (02:10, Nov 9).
- **Translate wiring:** `wake\translate_wiring.json` (23:30, Nov 8).
- **Stock data:** meshview's index.
- **BF1943 data:** `bf1943import.Source`.

## Summary

**Shaders:**
- 291 of the 298 meshes Wake draws are fully covered in Dx10 and Dx11.
- Terrain, water, roads, decals and undergrowth are covered in all three databases.
- The log line "106 of 160 covered" is a false alarm: 39 of the 41 "missing" entries are folders without a mesh, and the other 2 are covered later.
- Translated entries bind the right vertex layout at every LOD.

**Audio:**
- On the same recording, `audio.convert` matches DICE: median correlation 0.992, level within +0.05 dB, block layout and segment split exact.
- The remaining differences are DICE's own edits: resampling, replaced recordings, and flag values set per sound category.
- Two porter defects are in the installed data (section B.3).

## A. Shader coverage

### A.1 What Wake draws (s2_graph, s3_meshes, s4_cover)

**The walk:**
- It starts from the level and the ingame bundle and follows references through Wake's partitions and the stock ones. Sound, animation, UI and persistence partitions are skipped.
- 3,250 partitions are reached, naming 296 mesh sets: 242 from Wake's bundle and 54 stock. The 2 undergrowth meshes bring the total to 298.

**Shader sets:**
- 4,589 `MeshShaderSet` references are null, so those placements draw set 0.
- The LCVP spawns use sets 1 and 2; both are covered.
- The set ≥1 gaps are BF1943's per-level variants, and nothing draws them.

**What was checked:** for every LOD, part and set-0 shader, in Dx9, Dx10 and Dx11:
- the entry exists;
- the part exists;
- a program is keyed to the part's layout, and colour parts have a main-pass program.

The check covers 1,917 part rows per database. Meshes with gaps: 8 in Dx9, 7 in Dx10, 7 in Dx11.

### A.2 Gaps, ranked by visibility

1. **The Vietnam projectile meshes have no entries in any database.** These are `nam_projectiles_{medkit,ammobox,at_mine,tnt}_mesh`.
   - **How they're reached:** `ww2_jp` kits → `nam_gadget_*_ww2` → stock `nam_gadget_*_firing` → the projectile.
   - **When they're drawn:** every time one is dropped in game.
   - **Root cause:** `wake_install.shader_dbs` only collects meshes that staged partitions name (`S.level_meshes(stage)`), and these are named only by stock firing partitions.
   - **Donors:** nam_mp_002cq and nam_mp_005r have every entry.
2. **The M1897's slug and frag specialisations draw the Vietnam 870, which has no entries.**
   - `us_shg_m1897.dbx` names the stock `nam_shg_870_slug` / `_frag` assets, and their `Meshes1p` / `Meshes3p` are `NAM_shg_870_Mesh` / `_Mesh3p`.
   - The result is the wrong gun with no material.
   - Fix: give the M1897 its own slug and frag assets in `winchester1897.py`, or drop those specialisations. Don't merge the 870's entries.
3. **`flag_neutral_mesh` ZOnly parts at LOD 0 and 1, Dx10 and Dx11:** no program for that layout, so the depth pass falls back.
4. **Dx9 only:**
   - The dragon teeth (17 placements, plus 5 merged) have no program for the LOD 0 and 1 layouts.
   - `fill_tree_mesh` is missing its Bark and Tree_Cut entries, because `foreign_entries()` only clones for Dx10 and Dx11.
5. **Case-only matches (unverified, low risk):**
   - 372 part names on 68 ported meshes exist only in lower case. Those meshes work in game.
   - Cliff_02's set-0 `Boulder_wake` entry exists only under a lower-case mesh prefix.
6. **Flagged earlier by wake_audit, but nothing draws them:**
   - Barrack, Humvee, HUD frames, TOW, KORD and XM312. wake_audit scans whole folders, so it picked these up.
   - The M1911 3p "LOD 3" is an orphan `_lod3_data.res`.
7. **The sandcastle placement names shader-set guid `c7f75269`.** That is BF1943's set; the stock nam_common sandcastle only has `C5096CB1`. The game still loads.

### A.3 Translated entries

Checked with `wake_audit.audit(all_lods=True)` against the snapshot wiring.

**Verdicts:**
- No FETCH, MISMATCH, LAYOUT or USAGE verdicts.
- ok: 239
- ok~: 60
- usage-ok: 53
- unverified: 12 (no BF1943 layout to compare against)

**Entries:**
- Dx10 and Dx11 each have 157 entries translated and 2 kept; the 2 kept are the impostors.
- Dx9 and the weapons stay on donor entries.

### A.4 Fixes

| # | Where | Fix | Proof |
|---|---|---|---|
| 1 | `wake_install.shader_dbs` | Walk into stock partitions too (about 30 s with batched `fbrb.read`; s2_graph is a model) | s4_cover shows no set-0 "no entry" rows |
| 2 | `winchester1897.py` | Give the M1897 its own slug / frag assets | The walk no longer reaches `nam_shg_870_mesh*` |
| 3 | `fix_layouts` | A ZOnly part with no program gets a depth program from a donor with its layout (mp_008cq's `Flag_Neutral`) | |
| 4 | `foreign_entries()` | Also clone Dx9 donors (fill_tree); give the dragon teeth a Dx9 donor | |
| 5 | Autoclone | Write entries under the mesh asset's `Name`, as cased | |
| 6 | `wake_shaders.meshes()`, wake_translate | `meshes()` lists only folders that hold mesh sets. Make `Objects/ -Objects/Weapons` the wake_translate default, so a bare run isn't a no-op | |
| 7 | wake_audit | Take its mesh list from the reference walk | |

## B. Audio against DICE

### B.1 Pairs

Wake's bundles hold 579 waves. 77 share a name with a stock wave, and all 77 are DICE's own bytes: `port_sounds` skips names BFBC2 already has.

The ground-truth test therefore ran `audio.convert` on BF1943's version of the 793 waves both games ship and compared each to DICE's PC wave. All 793 headers were compared, and 177 waves were decoded and compared as audio.

### B.2 Results

**Headers (793 waves):**

| Field | Result |
|---|---|
| Intro / loop / outro split | Equal in 793 / 793 |
| Channels | Equal in 788 |
| Id half of word 0x00 | Equal in 790 |
| Sample rate | Equal in 626. DICE resampled the rest: 44.1 → 48 kHz in 110, 48 → 44.1 kHz in 46 |
| Length | Differs in 286. In the 121 of those with the same rate, DICE re-cut or replaced the recording |
| Flags (high half of word 0x00) | Differ in 646, always as one value per BFBC2 category (footsteps 3 → 1, impacts 1 → 2, death screams 0x22 → 0x23). On BF1943's Beach_SFX, DICE kept BF1943's flags in 60 of 61 |
| Word 0x14 | Non-zero in 193 of DICE's files, none of them Beach_SFX. Our 0 matches |

**Decoded audio (129 pairs of the same recording):**

| Measure | Result |
|---|---|
| Correlation | Median 0.992 (p5 0.949, p95 0.999) |
| Lag | 0 in 123 of 129 |
| RMS difference | Median +0.05 dB (p90 +0.25) |
| Peak difference | Median 0.00 dB |
| Block layout | Equal in 126 / 126 |
| File size | Equal in 124 / 126 |

**Other findings:**
- **The two size mismatches** (Willys stuck, 75 mm turret) are mono in BF1943 and stereo in DICE's version, and DICE's is polarity-inverted. DICE re-authored them.
- **Encoder loss:** median SNR 34 dB (minimum 19.7) against the decoded XMA. This is the 4-bit ADPCM limit.
- **Clipping:** ours has 4,987 clipped samples, DICE's 2,813. The clipping comes from BF1943's XMA decode, which clips even more, so it is inherent in the console data.

### B.3 Sound partition fields

All 1,080 same-named BF1943 partitions were ported in memory with the template pool `port_sounds` uses, then compared field by field to DICE's.

**Mostly equal:**
- `LengthInSeconds`: 719 / 940
- `IsOnDemand`: 927 / 940
- `Normalize`: 930 / 940
- Wave references: 1,025 / 1,044
- `BasePitch`: 1,037 / 1,044

**Fields DICE retuned:** Loudness (52 / 119), DistanceSlope (42), AttenuationType Log → Linear (27), MaxInstanceCount 1 → 30 (16), and the sound graphs.

**Defects in the installed data:**

1. **IsStreaming without a stream.**
   - Five converted waves keep `IsStreaming=true` although their audio is in memory:
     - `bsfx_amb_wake_global_01` (50.9 s)
     - `sandybeach_01` (45 s)
     - `wake_material_grass_01`
     - `wake_material_water_03`
     - `object_carrier_01` (76.7 s)
   - In DICE's data the flag is true exactly when the audio is streamed. That holds in all 75 stock waves in Wake's bundle and all 793 pairs.
   - **Risk:** these ambiences may be silent.
   - **Root cause:** `port_sounds` keeps the dbx flag and converts the audio into memory.
   - **Fix:** in `port_sounds`, set IsStreaming to false after an in-memory conversion.
   - **Proof:** the invariant check in b6_waveasset.py.
2. **Untemplated SoundSourceConeEmitter.**
   - Seven instances keep BF1943's format: `HFDamping*` is a bool and `HFDampingOcclusion` is missing. They are in radarspin, oneshots, airraidsiren_001–004 and higgins_boatdrop.
   - **Root cause:**
     - wake_level's `SOUND_DONORS` pool has no emitter template.
     - dbxport only converts bool → 1.0 (`_converted_kind`) when a template is present.
     - `port_sounds` drops the "no template" report lines.
     - material_grid's port passes donors, so its emitters came out right.
   - **Fix:** add an emitter donor, for example `sound/weapons/handheld/jp_nambu_type_100/jp_nambu_fire_01`, and make `port_sounds` fail or log on untemplated types.
   - **Proof:** a per-type schema check against DICE.
3. **Minor: template-filled defaults.** Fields only DICE has take the first template's value. Examples: `PreventDuplicateSpawnFrameCount` is 3 where DICE uses 10–300; HFDamping true becomes 1.0 where DICE sometimes has 0.9 or 0.97.

**Voice-over:** the 476 BF1943 VO waves are converted in memory as EA-XAS (58 MB), while DICE streams every VO (EALayer3). No names are shared, so there is nothing to compare against. Whether in-memory VO plays needs an in-game check.

## Fine

- Set-0 coverage, apart from the 7 meshes in A.2.
- Terrain, water, decals and undergrowth.
- The translated bindings.
- The weapon and vehicle donor entries.
- The audio converter on the same recording.
- `LengthInSeconds` = samples / rate.

## Undetermined

- What the engine does with a missing shader entry; game\logs has no shader messages.
- Whether shader entry lookup is case-sensitive.
- What happens with the sandcastle's dangling shader-set guid.
- Whether `IsStreaming=true` with in-memory audio plays, and whether in-memory VO plays.
- What the wave flags and word 0x14 do at runtime.
