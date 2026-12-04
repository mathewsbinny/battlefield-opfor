# Render audit of the BFBC1 and BF1943 ports (2026-12-04)

**Status:** current as of 2026-12-04. Two read-only audits, AUD-BC1 and AUD-BF43, checked every shaded element of the
installed BFBC1 and BF1943 modules on Dx9, Dx10 and Dx11 against DICE's PC data and offline renders; round AUD-REG
turned their findings into tasks in the suite's registry (`<suite>/tasks/registry.toml`, codes `RX-*`) and applied the
user's rulings of 2026-12-04. Task status lives in the registry and [../tasks/TASKS.md](../tasks/TASKS.md), not here.

Both audits read battlefield-opfor's installed bundles in place (BFBC1 built 2026-12-01 / 02, BF1943 2026-12-02), so
what was rendered is what is installed.

## Headline numbers

### BFBC1 (15 levels, 5,765 unique shader entries per API)
| API | Translated and verified | Translated at all | Verified | Unverified | Donor | Missing | Broken |
|---|---|---|---|---|---|---|---|
| Dx9 | 38.2% | 85.0% | 2,200 | 2,700 | 77 | 25 | 763 |
| Dx10 | 44.8% | 97.7% | 2,583 | 3,050 | 15 | 25 | 92 |
| Dx11 | 44.8% | 97.7% | 2,583 | 3,050 | 15 | 25 | 92 |

"Verified" means an offline render that passes a comparison (Dx10 against Dx11, Dx9 against Dx11, or against DICE's
own PC copy where one exists). Offline renders: 735 meshes; Dx10 = Dx11 on all 735; Dx9 = Dx11 on 639 (96 fail, 47 of
them below SSIM 0.8); 23 meshes render black on Dx11. Whole levels: 15 levels x 3 views on Dx11; the MP levels are
plausible (terrain, objects, post) but no level draws any water, and 9 levels lose terrain patches to a refused input
layout. Most of the unverified share is bounded by tooling: no particles, no SP terrains, no UI scenes offline.

### BF1943 (4 levels; 163 of BF1943's own meshes rendered per API)
| API | Translated and verified | Verified | Unverified | Donor | Donor, broken | Broken |
|---|---|---|---|---|---|---|
| Dx9 | 45.4% | 74 | 14 | 55 | 9 | 11 |
| Dx10 | 55.2% | 90 | 14 | 59 | 0 | 0 |
| Dx11 | 55.2% | 90 | 14 | 59 | 0 | 0 |

Coverage per level on Dx11 (xenolith shader-coverage): Wake 180 translated / 113 native (sha1-identical DICE twins) /
155 donor; Iwo Jima 203 / 114 / 155; Guadalcanal 187 / 109 / 153; Coral Sea 103 / 35 / 151. Its "missing 530" on every
level is an artefact: those are ww2_common's Vietnam meshes, sha1-identical to DICE's, never hash-checked by
`--meshes-of`. The "native" count hides that BF1943's own buildings and 56 smaller objects were replaced by BFBC2
twins (below). Rendering does not block play on BF1943: PLAY1 loaded all 4 levels to deploy on Dx11; its spawn
blocker is VR4-BF43-4.

## The user's rulings (2026-12-04)
Recorded as decisions on the tasks they govern.

**Standing:** every shaded element is 100% translated on Dx9, Dx10 and Dx11; fixes go to the translator's root cause;
donors only where sha1-identical to DICE's PC copy; Dx9 cuts are made the DICE way, and only where D3D9's 16-sampler
limit forces them.

**BFBC1:**
- Emitters are fixed first, then shipped: the faithful BFBC1 translation becomes the default, mixed emitters do not
  ship as the default, and the BFBC2-VTex backup switch stays (RX-BC1-3).
- BFBC1's own WorldRenderSettings are translated, undoing xenolith cf7d1ea's silent PC defaults; Xbox-only settings go
  to the user with evidence (RX-BC1-9).
- SP_01's `_Keep_Shader_Green` is resolved the way the Xbox build draws it (RX-BC1-8).
- Dx9 two-pass terrain for the 20-sampler Harbour patches through a host DLL detour (approved), registered in the
  patch-site table (RX-BC1-4).
- The stream-2 TEXCOORD2 patch input layout behind the terrain holes on 9 levels is a translator bug: no DICE PC patch
  does it (RX-BC1-1).

**BF1943:**
- Port BF1943's own buildings and its 56 smaller objects; drop the BFBC2 look-alike swap; keep a BFBC2 asset only if
  it is byte-identical to DICE's PC copy (RX-BF43-6, RX-BF43-4).
- Translate BF1943's own 12 emitter programs, WaterOcean and its 3 weather programs: no DICE donors there (RX-BF43-2).
- Weapons with no BF1943 source (Type 38, M1897, Type 100, the glass materials) use the BFBC2 weapon shader as native
  and are excluded from the 100% count; the M1 Garand 3p pass-5 vs pass-0 bug is still fixed (RX-BF43-5).
- A Xenia reference-capture round, driven by the user with their own BF1943 copy, from the shot list below
  (RX-XENIA-1).

## BFBC1 clusters and tasks
| Task | Cluster (items, entries) | What | Root cause and fix home | Est | Blocks play |
|---|---|---|---|---|---|
| RX-BC1-1 | C-PATCH-IL (T1, 25) | D3D11 refuses 66-343 patch draws per level on 9 levels: terrain holes | translated patch VS reads TEXCOORD2 per-instance from stream 2, which no PC patch layout supplies; xenolith translate.rs (vfetch to DICE's PC patch VS input signature) | 8 h | **yes** (lane next, top of priority group 1) |
| RX-BC1-2 | C-WATER (W1, W2; 25) | no water on any level or API; UgCache entries missing | system entries (`_water`, `_ugcache`) never cloned from the base database's templates, so never translated; xenolith build.rs | 8 h | **yes** (lane next, top of priority group 1) |
| RX-BC1-3 | C-EMIT (E1; 12) | all 12 Systems/Emitter entries ship DICE's BFBC2 VTex mixed with ours by default | plan.rs does not recognise BFBC1's emitter VTex fragment; plan.rs + translate.rs | 10 h | no |
| RX-BC1-4 | C-DX9-TERR (T2-T4; 236) | Dx9 patches false colour / magenta / black on 4 levels; Harbour's 20-sampler patches cut a colour layer; 5 patches keep base programs | sampler / binding renumbering out of step after the SCR9 ladder; no two-pass; silent base fallback; xenolith dx9.rs + the host detour | 20 h | Dx9 only |
| RX-BC1-5 | C-BLACK (V1; 57) | 23 meshes black offline (CAV, cockpits, SPAS15 3p, heads, edge models) | unconfirmed: texture binding or lighting constant; register diff against DICE's PC CAV | 6 h | visible |
| RX-BC1-6 | C-DX9-MESH (V2; 474) | 96 meshes differ Dx9 vs Dx11 | unconfirmed: alpha-test / sRGB in the Dx9 path; baseline the harness with DICE meshes first | 8 h | Dx9 only |
| RX-BC1-7 | C-DX9-DONOR (M1, U1, D1; 61) | MatMask 41, UgMask 16, Lotus_01, Smallstones, Debug still donor on Dx9 | Dx9 path keeps base / DICE programs; dx9.rs / plan.rs | 7 h | no |
| RX-BC1-8 | C-LAYOUT + C-TEX (O1-O3) | ~30 materials per level with no program for a mesh's PC layout; `_Keep_Shader_Green`; missing `_JUNGLE` textures | plan.rs programs per PC layout; Xbox resolution of the placeholder; port-bfbc1 texture export | 7 h | possible |
| RX-BC1-9 | C-INGAME (S1) | WorldRenderSettings replaced by PC defaults | xenolith cf7d1ea; translate BFBC1's own values | 4 h | no |

Play blockers besides the two above are runtime, not database content: VR4-BC1-3's no-terrain / black meshes in game
while offline renders of the same bundles draw terrain and lit objects (ShaderStateCache / ShaderParameterBlock guards,
HK-R6), and the freeze / deploy-crash fixes not yet proven live (VR4-BC1-1, VR4-BC1-2).

## BF1943 clusters and tasks
| Task | Cluster / items | What | Root cause and fix home | Est |
|---|---|---|---|---|
| RX-BF43-1 | CL1-dx9-sm3 | Dx9 fails on 3p / 1p soldiers (SSIM 0.03-0.88 vs the donor baseline p10 0.933), fill_tree, beech_01, cliff_01, stoneground, trench, branches; Dx9-only donors (nambu, Bark, Trench_wood, Concrete_t01, godRays) | SM3 layer-fallback sampler allocation; silent Dx9 donor fallback; xenolith SM3 mode | 16 h |
| RX-BF43-2 | CL2-engine-contract | 12 emitter programs, WaterOcean, 3 weather Environment programs on DICE donors | "EngineContract": BF1943's constant blocks are not written by name by the PC engine; map them and translate | 30 h |
| RX-BF43-3 | CL3-ocean-far | deep ocean near-black (Wake 48.8% / 58.3% of frame), no ocean past the terrain square | WaterOcean inputs (RX-BF43-2) + no far-field ocean plane in the converted levels; bfo build | 16 h |
| RX-BF43-4 + SCR4b | CL4-matched-donors | DragonTeeth (LOD1 streaks), Pillbox, WallWooden, House_06 bricks, ConcreteShard, Coral boulders; undergrowth Beach_grass_01 / Fern02 (SCR4b) | DICE-named modified meshes kept on donors; pass 0 / MatMask permutations; hash-check | 10 h + 8 h |
| RX-BF43-5 | CL5-weapons-translated | 49 BF1943 weapon entries still donor with `--weapons` | pass-0 instanced permutations for kind-1 3p weapons (M1 Garand family); the rest ruled native | 8 h |
| RX-BF43-6 | CL6-substitution | BF1943's buildings and 56 objects replaced by BFBC2 twins; some meshes not converted | conversion mapping swaps by name / role; port BF1943's own (the air raid stays AIRRAID) | 38 h |
| RX-BF43-7 | CL7-textures | 32 DICE textures missing (black hedgehogs) | texture dependency closure for placed DICE assets; bfo build | 4 h |
| RX-BF43-8 | V-tree-cards, D-kind9 | distant tree cards as squares; 81-122 entries per level without a depth-only program | billboard alpha / depth pass for alpha-tested entries | 10 h |
| RX-BF43-9 | W-minimap | streaked minimap ocean image | console minimap shader with no PC entry | 6 h |
| RX-BF43-10 | T-terrain | 27 spline / 69 quad decals and 60 strips disabled; dead MP_005 entries | decals not converted | 12 h |

## Shared rounds
| Task | What | Est | Lane |
|---|---|---|---|
| RX-TOOLS-1 | bc2-render loads bfo's `modules\` layout (the audit's bc1view pattern), SP terrain names, placements without unpacked editor folders; renderqa skips refused layouts, reads WW2 weather, draws instanced-only parts; shaderdb-entry empty-part panic; coverage hash-checks `--meshes-of` and stops filing "Sweetwater" heads under water; shader-inventory reads unrouted scene databases (Gunrack, minimap) | 8 h | next |
| RX-TOOLS-2 | whole-level World path on Dx9 and Dx10 | 14 h | next |
| RX-TOOLS-3 | emitter / particle renderer | 12 h | next |
| RX-TOOLS-4 | real shadow maps (the renderer's is 1x1, always lit) | 6 h | later |
| RX-TOOLS-5 | LOD and impostor switching | 5 h | later |
| RX-LIVE-1 | the in-game render pass (list below) | 6 h | hold: a live run needs the user's approval and the live slot, which PLAY1 holds |
| RX-XENIA-1 | BF1943 console reference captures (list below) | 3 h | next: needs the user present |

Totals: BFBC1 78 h in RX-BC1-1..9; BF1943 150 h in RX-BF43-1..10 (plus SCR4b's 8 h); shared 54 h.

## Verified offline vs only in game
**Verified offline** (bc2-render World on Dx11, renderqa apicompare / patches on Dx9, Dx10, Dx11): static meshes,
vehicles, characters and weapons in rest pose, MP terrain patches, sky domes, BF1943's carrier and LCVP, cross-API
agreement, DICE references where DICE has the same asset (mp_005, the CAV).

**Only in game (RX-LIVE-1), BFBC1:** emitters on mp_harbour_day1 (a rocket into the warehouse wall, a vehicle
explosion); real shadows on mp_beachhead_day1 at noon; fog / exposure from mp_monastery_day2's hill spawn; the Gunrack
scene; the 3D minimap on mp_ignition_day1; water (Harbour dock, SP_08 river) and Beachhead's patches after their fixes;
SP_01's fields; skinned characters and 1p arms in motion; destruction stages and LOD at 300 m on Harbour; the CAV at
Ignition's RU base after RX-BC1-5.

**Only in game, BF1943:** the horizon band from Wake's carrier deck and the shore; emitters in a firefight and at
burning houseeffects; palm-grove tree cards from 300 m; dragon-teeth LOD1 at 40-150 m; undergrowth at jungle edges;
LCVP colour; scopes and the mortar zoom; the carrier's moving shadow; 1p arms on Dx9; the minimap image; Wake's black
hedgehogs.

### Xenia shot list (RX-XENIA-1)
One screenshot per shot (and a GPU frame trace where Xenia offers one), filed by id.

| Id | Level | Place and camera | Settles |
|---|---|---|---|
| X01 | Wake | US carrier bow, open sea at 0-5 deg pitch, towards and away from the sun | far ocean, horizon band (RX-BF43-3, RX-BF43-2) |
| X02 | Wake | main beach waterline, out to sea at 0 deg, then 30 deg down | near / deep water transition (RX-BF43-3) |
| X03 | Wake | plane at ~300 m over the island, past the edge at 20-30 deg down | ocean beyond the terrain, distant tree cards (RX-BF43-3, RX-BF43-8) |
| X04 | Wake | runway, 45 deg up towards and away from the sun | sky, clouds, fog, Environment programs (RX-BF43-2) |
| X05 | Iwo Jima | landing beach facing Suribachi | Iwo sky dome (no reference today), fog (RX-BF43-2) |
| X06 | Coral Sea | plane between the carriers, level then 30 deg down | Coral sky and ocean (RX-BF43-2, RX-BF43-3) |
| X07 | Wake | a burning destroyed building at 10 m and 50 m | houseeffects fire / smoke / fog, emitter look (RX-BF43-2, RX-TOOLS-3) |
| X08 | Guadalcanal | open ground: rifle muzzle flash (1p), grenade on sand at 10 m | muzzle, explosion, dust emitters (RX-BF43-2) |
| X09 | Wake | jetty shallows: shots / grenade into water at 15 m; follow a moving boat at 20 m | splashes; boat wakes wake_1 / wake_2 (RX-BF43-2) |
| X10 | Iwo Jima | plane at 300+ m over the palm groves, 30 deg down | tree cards as squares? (RX-BF43-8) |
| X11 | Iwo Jima | dragon teeth on the beach at 40, 100 and 150 m | LOD1 streaks (RX-BF43-4) |
| X12 | Guadalcanal | jungle edge, grass and ferns at 0-30 m | undergrowth (SCR4b) |
| X13 | Iwo Jima | 3p beside a beached LCVP in daylight | LCVP colour |
| X14 | Wake | scoped rifle down the sights; mortar zoom | scope / zoom overlays (RX-BF43-5) |
| X15 | Wake | carrier deck at midday, sun behind, deck and plane shadows | carrier shadow, lighting (RX-TOOLS-4) |
| X16 | Wake, Guadalcanal, Iwo Jima | deploy-screen map, then the HUD minimap | minimap ocean image (RX-BF43-9) |
| X17 | Wake | 1p idle with the default rifle, US then Japanese | 1p arms reference for Dx9 soldiers (RX-BF43-1) |
| X18 | Wake | an air raid: bombers in flight, the bombing-raid cockpit if reachable | air raid meshes (AIRRAID) |

## Tooling gaps
Folded into RX-TOOLS-1..5 above. DXVK (zlib licence, a read-only local checkout, nothing built or run) settles the
16-sampler limit (`src/d3d9/d3d9_caps.h`: `MaxTexturesPS = 16`), and its shader front ends are a reference for SM3
semantics (Dx9 rounds) and DXBC input signatures (RX-BC1-1); DXVK with RenderDoc on Vulkan is a capture path for the
live round where a D3D9 / D3D11 capture fails.

## Tracker corrections
Tasks marked done that the audits contradict were reopened (lane next) with a note, each closing with the `RX-*` task
that now carries the work:
- **SCR4b:** BF1943's undergrowth (Beach_grass_01, Fern02) is still donor on every API.
- **SCR9-DONORS:** "15/15 verified" does not hold: BFBC1 keeps 77 unique donor entries on Dx9 and 15 on Dx10 / 11;
  BF1943 keeps its EngineContract systems and matched meshes on donors.
- **SC1b-1:** the two-pass split for 17+ sampler Dx9 patches was never made, and the faithful emitter default is not in
  effect.
- **SCR7a, SCR7b:** the MatMask Dx9 fix is not in the installed bundles (41 unique entries still DICE's).

Also corrected in the registry: VR4-BC1-3 (the offline evidence narrows it to runtime causes plus RX-BC1-1 / RX-BC1-5)
and AIRRAID (its four meshes are not converted). Stale text noted by the audit and not changed here:
[../SHADER_DATABASES.md](../SHADER_DATABASES.md) still says rotors, propellers and glass are kept on donor, and the
BF1943 era page's Shaders section predates this audit (see the note there); battlefield-opfor's
`modules/bfbc1/levels/*/opfor-<level>-installed.json` records are from 2026-11-25, older than the bundles.

## Sources
- Round results by round name (in `<rounds>`): AUD-BC1 (`results.json`, `entries.json`: every unique entry's status per
  API), AUD-BF43 (`results.json`), AUD-REG (`results.json`, and the static tracker page `tracker/index.html` with the
  filterable item table).
- The suite's task registry, tasks `RX-BC1-1..9`, `RX-BF43-1..10`, `RX-TOOLS-1..5`, `RX-LIVE-1`, `RX-XENIA-1`, and the
  reopened SCR4b, SCR9-DONORS, SC1b-1, SCR7a, SCR7b.
- [bfbc1.md](bfbc1.md), [bf1943-pacific-war.md](bf1943-pacific-war.md), [../engine/rendering-shaders.md](../engine/rendering-shaders.md).
