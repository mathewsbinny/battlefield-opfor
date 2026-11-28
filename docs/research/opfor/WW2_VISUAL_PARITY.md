# WW2 visual parity: converted Wake Island against BFBC2 (2026-11-06)

> **KB1 (2026-11-28):** partly stale. Section 6 is superseded: since 2026-11-12 the terrain patches, since 2026-11-15 the sky domes and the soldiers are translated too; hand-held weapons stay donors (the user, 2026-11-15). Section 7's pause-map approach was replaced by the host's overlay skip and ocean state (2026-11-12 / 13). Sections 1 - 5 are measurements and stand. Current truth: [rendering-shaders.md](../../engine/rendering-shaders.md), [the ledger](../../engine/rendering-ported-content.md).

> **KB3 (2026-11-28):** "hand-held weapons stay donors" is refined (K26, the user, 2026-11-28): the donors stay the
> in-game default because they can aim down sights in first person; translations on Dx9 / Dx10 / Dx11 are made for
> completeness as switchable output, under SC1 (review decision WW2-TRANSLATE). Current truth:
> [rendering-shaders.md](../../engine/rendering-shaders.md).

> Origin: project-opfor-bfbc2 `research/WW2_VISUAL_PARITY.md`, last changed in commit 61a2df6 2026-11-08, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

What would make the BF1943 Wake port look like BFBC2 / Vietnam, measured from the game data (our converted outputs in
work\ww2; BF1943 originals through the suite's bfbc2-bf1943-import; BFBC2's through meshview.Index). References:
Isla Inocentes (mp_004, BFBC2's tropical island), Atacama (mp_005, whose sky / sun / reverb Wake already borrows) and
the Vietnam maps nam_mp_005 / nam_mp_002. "Measured" = read from the data; "inferred" = reasoned from it.

## 1. Detail layers (detail normal maps, dirt, scratch, masks)

Measured - share of shader entries whose textures include a detail / dirt / scratch / mask layer:

| Class | BFBC2 (all levels) | Wake: DICE's own entries | Wake: our cloned / ported entries |
|---|---|---|---|
| objects / props | detail 66 %, dirt 30 %, mask 18 % (2,828) | detail 72 %, dirt 49 % (930) | detail 6 %, dirt 1 % (72) |
| buildings | detail 77 %, dirt 29 %, mask 42 % (997) | (DICE's twins) | - |
| vehicles | detail 23 %, dirt 23 %, mask 19 % (364) | detail 29 %, dirt 26 % (143) | detail 4 %, dirt 4 % (24) |
| weapons | detail 53 %, dirt 37 %, scratch 8 %, mask 36 % (859) | detail 51 %, dirt 48 % (636) | (our weapon lists: see below) |
| terrain | detail 6 %, dirt 11 % (3,592) | 0 % (121) | dirt 11 % (63) |
| vegetation | 0 % | 0 % | 0 % |

The common layers: props - Nm_Atlas_001_Detail, Dt_Rust_001, Dt_Dirt_001 / _002, Dt_Metal_Galvanized_001,
Dt_ConcreteRough, Msk_Generic; buildings - Dt_Dirt_001, Dt_Brick_Plaster_001, Msk_Border_01, Msk_Plaster_Rust,
Msk_Scratch_Tear; vehicles - Msk_Generic, DirtMaskRGB, Nm_General_002 / _003, Dt_Dirt_001 / _002; weapons -
Msk_Generic, DirtMaskRGB, Nm_General_002, Detailmetal_N, Scratches_01_M, Dt_Dirt_001.

Our weapon clone lists: the 1897 / Type 38 use Vietnam's accessories entry (Detailmetal_N kept); the US rifle
grenade rounds keep the Garand grenade shader's Dt_Dirt_002 + BrushedMetal; the K98 / Springfield bayonets draw with
the ported rifle's own entry (no layers); the BF1943 weapon ports' plans clone the Thompson's layouts with BF1943's
own textures.

Two BFBC2 material schemes (measured from the texture names): (a) colour map + normal + a tiled detail normal +
mask (vehicles: Chi-Ha / Corsair "CM, NM, Nm_General_002, VehicleDecals, Sky_Beach, Msk_Generic"; weapons); (b) the
props' "OcRGB" scheme - an occlusion / channel-mask map that blends tiled detail materials (Dt_Rust, Dt_Concrete,
Dt_Metal_Galvanized) - e.g. barrierbox_large_bars, carwreckstatic_car, concretepipe_base. BF1943's ported props are
plain colour maps (scheme a without the layers).

Feasibility (inferred): a ported part can take a donor entry with the layers when the donor's programs read the
same vertex elements (position, normal, tangent, one UV set) and the textures map role for role: the colour and
normal maps renamed to ours, the donor's own detail / dirt / mask textures kept (exactly how the 1897 kept
Detailmetal_N). Scheme (a) donors fit our colour-map assets; scheme (b) needs an OcRGB-style mask authored per
asset - not a rename. Not checked here: which UV set the donors' masks (DirtMaskRGB / Msk_Generic) read - a donor
whose layout has a second UV set would need that set written for our meshes; check each donor's part layout before
cloning. Candidate donors:
- vehicles (Sherman, Willys, LCVP, B-25, Ki-21, Daihatsu): the Chi-Ha's chiha_tank_shader and the Corsair's
  corsair_main (CM + NM + Nm_General_002 + Msk_Generic + VehicleDecals + sky); the Kurogane's kurogane-metal
  (D + metal_smooth1_n + Kurogane_Tile + Msk_Generic) for the jeeps
- weapons: Vietnam's accessories_main (D, N, S, Detailmetal_N); the 870's rem870_main adds Scratches_01_M
- props / wrecks / carriers: scheme (a) prop entries with Nm_Atlas_001_Detail + Dt_Dirt_001 / Dt_Rust_001 (e.g.
  carwreckstatic_car for wrecks, bench_stone concrete for concrete, barrierbox bars for metal) - with our colour map
  in the OcRGB slot only if the shader uses that map as plain colour (to verify per donor; otherwise scheme (a)
  entries only)
- terrain: BFBC2's own levels carry few layers in entries too (detail lives in the terrain material layers) - no
  change needed

## 2. Texture resolution

Measured, like-for-like pairs (size of the colour map):

| BF1943 port | size | BFBC2 counterpart | size | texels relative |
|---|---|---|---|---|
| Springfield (1.1 m) | 1024 x 512 | Garand (1.1 m) | 1024 x 512 | equal |
| K98 (1.1 m) | 1024 x 512 | Thompson | 1024 x 1024 | half |
| Willys MB (3.4 m) | 1024 x 1024 | Kurogane (3.6 m) | 2048 x 2048 | a quarter |
| M4 Sherman (5.8 m) | 2048 x 1024 | Type 97 Chi-Ha (5.5 m) | 1024 x 1024 | double |
| B-25 (16 m) / Ki-21 | 1024 x 512 | Corsair (10 m) | 4096 x 2048 | 1/16 (for a larger plane) |
| LCVP (11 m) | 1024 x 1024 | LCRS | 256 OcRGB + tiled detail | other scheme |

(A class-wide size survey of every converted texture was started and stopped - too slow through the packed bundles;
the pairs above are the evidence.) Upscaling: a classical resample adds
pixels, not detail (sharpening at best). A learned upscaler (Real-ESRGAN / similar: Python + PyTorch, a GPU for
speed, model weights - not installed) invents plausible detail: good on organic / noisy surfaces (wood, rust,
concrete, sand), risky on text, stencils, rivet lines and seams (smearing, invented artefacts across UV islands -
each island would need padding first), and it never helps normal maps reliably. Candidates where it would pay: the
Willys (x2), the bombers (x2-x4, though they are seen from far in the air raid), the K98 (x2 on one axis). The
Sherman, Springfield and most weapons are already at BFBC2's density.

## 3. Ambient effects

Measured:

| Level | effect entities / placements | kinds |
|---|---|---|
| BF1943 Wake (original) | 1 effect entity + 46 effect blueprints placed | 26 effect_clouds_01, 10 effect_flies_01, 6 effect_ambient_fog_medium, 3 _small, 1 position light |
| Wake as converted | 10 placements | effect_flies_01 only (clouds and fog were dropped: their partitions are not ported) |
| Isla Inocentes (mp_004) | 194 | sand mist (18), area fog (11), smoke pillars (5), heavy fire (3), burning debris, ambient war: cruiser battery (42), water impacts (12), boat explosions (11), mountain impacts (10), artillery (6), boat smoke pillars |
| Atacama (mp_005) | 252 | sand mist (36 in 3 sizes), sand ground (11), blowing leaves (6), ground smoke, ambient war (cruiser battery 48 + its smoke 12, water / desert impacts, cruise missiles) |
| nam_mp_005 | 15 | falling leaves (bamboo) (9), still mist (4) |
| nam_mp_002 | 36 | water mist (17), falling leaves (12), water splashes (6), a wreck fire |

No Wake counterpart: area fog / mist, drifting smoke pillars, the distant "ambient war" (BFBC2's beach maps' naval
bombardment set pieces - fitting for Wake), falling / blowing leaves, sand / ground dust, water mist and spray. The
BF1943 clouds and ambient fog could come back by porting their effect partitions (and their emitters / textures).

## 4. Foliage and water

Measured: the forest, tree-mesh and middle-growth entity settings Wake carries equal the BFBC2 levels' (only the
counts differ: Wake's first middle-growth group has 692 instances against 98 on mp_004 and 53 on nam_mp_005);
foliage sway is driven by the weather state's Wind - Wake's active state (sunny_day, inferred from being the first
listed) 0.07 / 0.15 against mp_004's noon 0.2 / 0.2 and Vietnam's 0.3 / 0.3 / 0.5 / 0.5: Wake's palms move least.
Vegetation shaders: the 12 cloned vegetation entries and DICE's 60 carry no layers, as BFBC2's own.
Water: geometry plus a shader entry. mp_004's water entry reads one texture (mp04_water), Atacama's one (a foam tile
normal), Vietnam's Halong water four (WaterFoam_01_D, Water_01_N, Wave_01, waterSpec_N); Wake's is the BF1943
material cloned by signature: WaterTile_t01_C, WavesMedium_02_C and its own sky cube Sky_Beach_Wake (x2) - its
reflection comes from BF1943's converted sky, not BFBC2's. Inferred: closest in kind to mp_004's; the visible
difference is the sky cube it reflects and BF1943's tile textures.

## 5. Shadows, draw distance, fog and grading (weather states)

Measured (Wake's active state inferred as sunny_day; mp_004's playable states are mp04_noon2 / mp04_us_win /
mp04_ru_win, identical in these fields; Vietnam: nam_mp_005r state_01, nam_mp_002's mp_002_default):

| Setting | Wake (sunny_day) | mp_004 noon | nam_mp_005 | nam_mp_002 |
|---|---|---|---|---|
| ViewDistance (meaning inferred: fog / visibility - short on the misty Vietnam maps) | 5000 | 450 | 25 | 30 |
| WorldViewDistance (inferred: draw distance) | 6000 | 2000 | 3500 | 1300 |
| LowResShadowViewDistanceMultiplier | 2 | 3 | 3 | 1 |
| LodDistanceScale | 1.1 | 1.1 | 1.1 | 1.1 |
| ShadowViewDistance | -1 | -1 | -1 | -1 |
| Extended terrain shadows (setup) | not set | true | false | - |
| Linear fog multiplier / exponent | 2.556 / 5.013 | 5 / 0.4 | 1 / 1 | 1 / 1 |
| Sun gain | 1.6 | 50 | 20 | 30 |
| Key light intensity | 6 | 2 | 1 | 4 |
| Sky (top) light | 0.94 / 1.36 / 1.49 x 1 | 0.23 / 0.28 / 0.35 x 0.7 | 0.13 / 0.20 / 0.25 x 0.6 | 0.18 / 0.32 / 0.30 x 1.2 |
| Contrast | 1.1 | 1.2 / 1.2 / 1.35 | 0.94 / 0.96 / 1.08 | 1 / 0.95 / 0.83 |
| Saturation | 1 / 0.95 / 0.95 | 0.8 | 0.62 / 0.61 / 0.55 | 0.66 / 0.65 / 0.57 |
| Bloom | 0.075 | 0.05 | 0.10 / 0.06 / 0.04 | 0.10 / 0.13 / 0.14 |
| Exposure min / max | 1 / 1.2 | 0.1 / 3 | 0.3 / 2.7 | 0.3 / 0.8 |
| Haze colour | 0.65 / 1.07 / 1.1 | 0.08 / 0.08 / 0.09 | 0.08 / 0.16 / 0.2 | 0.17 / 0.63 / 0.78 |

The per-object LodDistance (125) and ShadowViewDistance (-1) are the same on all levels. Inferred: Wake draws three
times as far as mp_004 and fogs far less (BF1943's clear-air look); it is saturated (1.0 against 0.8 / 0.6) and lit
by a strong blue sky term with almost no sun gain - BF1943's lighting balance carried over value for value, which
BFBC2's renderer will show brighter, bluer and flatter than its own maps. Shadows: the same distance logic, a lower
low-res shadow multiplier (2 against 3), extended terrain shadows off.

## 6. Shaders still on BFBC2 stand-ins (audit of 2026-11-08, commit 9e1009e)

Since 2026-11-07 BF1943's own Xbox shaders are translated to PC (wake_translate.py, run as
`wake_translate.py Objects/ -Objects/Weapons`); wake_audit.py proves each translated program reads the vertex data it
read on the Xbox. Of 283 installed meshes: 59 BF1943 imports fully proven, 27 near matches, 145 BFBC2 meshes on their
own BFBC2 shaders (correct), and the rest below. Depth-only (_ZOnly) parts are not counted.

**Imports with parts on BFBC2 donors (37 meshes)**

- Weapons, excluded from the translation run so far (22): Nambu pistol, Type 5, Type 97 grenade (1p, 3p and
  projectile), K98 (and its glass), M18 smoke (US, JP), M1911 (1p, 3p), M1 Garand (with the long knife), Nambu
  Type 100 (1p, 3p), Thompson, Pineapple grenade (1p and projectile), Springfield 1903 (and its glass), wrench (1p, 3p),
  the scope tube / blur; the stationary KORD, its AGL stand and the QLZ ground mount, the weapon leg mesh particle.
- Map objects (6): sandbags (BarrierSandbagCorner_1, BarrierSandbagEnd, Sandbag_1, Sandbag_2), the pillbox bunker's
  sandbag materials, the sandcastle's SwedishSand / SwedishFlag.
- Vehicles: Zero (main body), Kurogane (metal, rubber), Corsair (main frame), the Japanese tank cockpit.
- By design (KEEP_DONOR: BFBC2 draws rotor blur and glass blending its own way): glass of the bomb lamp, the large
  buoy, Willys, Kurogane, Zero, Corsair, the JP tank cockpit; the Corsair's blurred propeller.

**Near matches (27, need a look in game)**: BFBC2's own later model of the same name (usages agree, data not
comparable) or a part index off by one: palms (01, 02, 03, small, and their bangers), acacia and its banger, cattle
fences (05, 10, 15 deg, end), the wooden wall's ruin parts, MEBush, Gen_Bomb, Bofors legs, 30 cal, Chi-Ha manhole and
tracks, brick / plaster / metal plate / branch / leaf mesh particles.

**Flagged (15)**: mostly BFBC2 support meshes the level pulls in but may never draw - cockpit HUD frames (BMD-3,
Bradley, firing port, frame), the cutscene scope HUD, the Humvee, the TOW, the barrack and its top, the 870 shotgun
(no program / no layout for a part); unverified (no BF1943 data to compare): the neutral flag, the 0 deg cattle
fence, the large antenna.

**Not translated at all**: Dx9 (Dx10 / 11 only - the dragon teeth's LOD 1, the fill tree's bark and the boulders
have no Dx9 program); the Acacia / PalmTreeSmall Billboard_01 impostors (no mesh parts).

## 7. Program choice by fetch format, and the all-LOD audit (2026-11-08, playtest)

**The Zero's propeller drew inside the plane.** Not the rotor (its component and part names match, djb2 of the
lower-case MeshName) and not the mesh (BFBC2's composite vertices hold the composite part number, as DICE's M1A2
does; the Zero's are the same). wake_translate picked the Zero body's BF1943 vertex program by offsets only: of two
8-element programs, the one chosen fetched the part index at 32, where this vertex has a texture coordinate (its index
is at 36). Every vertex took part 0, the plane's origin - harmless for the fuselage, fatal for the propeller stored
about its own hub. Fixed: a program must also fetch each element in the BF1943 layout's format (XENOS_FETCH: layout
format 3 / 43 / 6 / 12 / 7 = Xenos fetch format 57 / 16 / 31 / 6 / 32, the fetch type word's low 6 bits).

- The same mistake fed 49 entry-layout records of 20 objects (the beach houses, the edge models, the pillbox bunker,
  the dragon teeth, the acacia, the shed, the bridge, antennas, gas cylinders, the Zero); all re-picked.
- 5 layouts (the beach house's 4-texcoord parts, the dragon teeth's LOD 1) had no program of their material compiled
  for their vertex: they are wired by role (wake_translate.by_role: the k-th fetch of a format takes the layout's k-th
  element of that format - texcoords 0 and 1 and the real part index).
- wake_audit.py now checks this too (verdict FETCH), and reads each program from the BF1943 database it came from
  (the wiring records it: models ported from Coral Sea / Iwo Jima / Guadalcanal use those levels' programs).
- `wake_audit.py --all-lods` (work\ww2\audit\wiring_all_lods.txt): 1,039 colour-pass parts of ported meshes over all
  LODs - no FETCH / MISMATCH / LAYOUT / USAGE; every LOD has its programs. Gaps: the M1911 3p LOD 3 (no layout), the
  Rem870's main parts (no program), 10 parts with no BF1943 data to compare (cattle fences' LOD 2, the wooden wall's
  LOD 2-3 planks, the acacia's LOD 1 shadow card, the large antenna). Meshes translated at some parts and on donors at
  others (Zero, Corsair, Willys, Kurogane, bomb lamp, buoy, JP tank cockpit) are so at every LOD: glass and rotor blur
  kept on BFBC2 programs by design (KEEP_DONOR). 142 installed meshes are wholly on donors: 71 weapons (not
  translated yet) and BFBC2's own models the level places (correct as they are).

**BFBC2 has its own Zero and Corsair** (the campaign prologue's: `sp_01` / `sp_007` hold zero_fighter and us_corsair
with meshes, 4 LODs, textures). The port uses their partitions as templates; the meshes installed are BF1943's.

**The pause-menu map.** BF1943's minimap texture fades its sea to black towards every edge; the pause map shows the
whole texture, so it read as a black surround. minimap.py fills it (wake_level.py's MINIMAP): the sea brought to the
centre's level, a 200 px block of open sea (its 25 px grid on the texture's own) tiled where too dark. Outside the
combat area BFBC2 then dims the map with menu/hud_root's CombatAreaDetailTexture (a black 64 x 64,
textures/ui/minimap/minimapcombatareadetail) - every map's out-of-bounds look, set for all levels.

## 8. Tool parity against DICE's own conversions (2026-11-08)

BFBC2 ships PC versions of 148 BF1943 models (the campaign prologue's Zero and Corsair, the Japanese island's props,
trees, weapons, soldiers) and 213 of its textures by name: DICE converted the same assets, so they are ground truth for
our converters. Suite `bfbc2-bf1943-import\portparity.py` converts each again (meshport, texture.convert) and compares
element by element (report: `work\ww2\parity\portparity.txt` / `.json`).

**The planes in Wake are DICE's** (mesh, LODs, textures: byte-identical to sp_01 / sp_007's), drawn with BF1943's
shaders translated. Compared:
- Corsair: the same model as BF1943's - every LOD's counts and index buffers equal, positions and UVs exact, normal
  frames within 0.12 deg. The canopy glass is rebased onto its part in DICE's (vertices minus the part's pivot, the
  mesh set's part transform moved to match): the same placement, other bookkeeping.
- Zero: another revision (9,199 vs BF1943's 9,257 LOD 0 vertices; glass UVs remapped) and **another livery** -
  BF1943's Zero_CM is tan with white bands (tail BII-135), DICE's light grey with blue bands and yellow leading edges.
  Wake shows DICE's (BF1943's Wake Zero is the tan one). The user's choice (2026-11-08): keep DICE's Zero and
  Corsair textures.
- Textures: DICE's Corsair maps are 4096 x 2048, BF1943's 2048 x 1024 - the same pictures (PSNR 23 / 44 dB at the
  smaller size); DICE made PC textures from the source art.
- Shaders (wake_preview with sp_01's Dx11 database vs ours, same mesh and textures): the same shapes and parts; the
  colour response differs (DICE's PC shaders add a bright sky sheen on the Corsair's wings; the Zero's blue bands
  paler under BF1943's). The Zero texture's alpha is BF1943's UV-island mask (white on every painted area), not the
  cause.

**All 148 models** (after matching DICE's renamed parts by place): 146 parts identical, 164 within precision, 169 of
another revision (other counts), 62 differ, 142 not matched (other part counts), 12 models not convertible.
- Normal frames: DICE's are built from the source art, not from the Xbox's packed 11:11:10 normals - neither the
  decoded nor the renormalized values match theirs bit for bit; about 0.1 deg is the console data's own rounding,
  not a converter fault.
- "Differs" are DICE's own edits: parts rebased onto their pivots, UVs remapped, and per-vertex data in the bytes
  BF1943 uses for part numbers (the pillbox sandbags, gas cylinders, barbed wire, plank piles, water tower: 0-255
  spread, not a part numbering - DICE's shaders use them for something else). No converter fault found in them.
- **Converter gaps found, then closed (same day):** 12 models did not convert.
  - Tree mesh sets: BFBC2 has the same type (164 TreeMeshSets in its bundles: palms, acacias, bushes, birches); a
    tree LOD is a composite LOD (the tree's levels as parts) + the billboard shader's name (the tree far away:
    Objects/Vegetation/Shaders/PalmTree/Billboard_01) + a number (1 palms, 0 bush). Suite meshset reads / writes
    it: all 92 of BFBC2's PC tree sets round-trip byte-identical, all 13 of BF1943's read.
  - The bark "indices beyond their vertex count": triangle strips. A mesh part record's k is its primitive type
    (3 list, 5 strip: triangles + 2 indices, degenerate joins, alternating winding); read as lists, the 1,600-triangle
    bark strip (1,602 indices) overran into the next parts' indices. 81 BF1943 parts are strips (bark, some depth-only
    parts); BFBC2's PC meshes are lists only. mesh.convert unrolls them: the palm's bark top gives DICE's 79 (LOD 1:
    15) triangles exactly, every one with DICE's winding (tests\test_trees.py).
  - Now 147 of 148 shared models convert (objects/ui/uibackground: no layout in BF1943's databases). DICE's palms and
    acacias are another revision (other counts) - converted, not comparable beyond the parts that match.
  - BFBC2's own Xbox data (the Onslaught console ports' work folder) holds 272 strip parts too (trees): whether any
    went through mesh.convert in those ports is to be audited.
- Textures: 14 same picture, 13 close, 2 another picture at the same size (liveries), 6 + 9 DICE larger (same / close
  picture), 3 DICE larger with another picture, 14 DICE has none.

## Also

- Sky: Wake's setup takes Atacama's sky and sun partitions, but its states carry BF1943's sky values (haze, horizon
  coefficients); the water reflects BF1943's converted sky cube.
- Colour grading: BFBC2 grades per state with contrast / saturation (desaturated 0.6-0.8); Vietnam warm and
  desaturated; Wake's states are neutral-to-saturated.
- Next steps this suggests (not done): a Wake state tuned toward mp_004's noon (fog, saturation, contrast, sun / sky
  balance, draw distance), BF1943's cloud / fog effects ported or BFBC2's mist / dust / ambient-war effects placed,
  donor swaps for the vehicles' and props' entries (section 1), selective upscaling (section 2).
