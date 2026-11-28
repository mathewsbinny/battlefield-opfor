# Battlefield 1943 (XBLA) as a source for the WW2 side project

> Origin: project-opfor-bfbc2 `research/BF1943_WW2_ASSETS.md`, last changed in commit 6f38927 2026-10-31, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. The inventory stands, and its factions' own names (US MARINES, IMPERIAL NAVY) settle contradiction K25. The Rising Sun workspace it reads from was retired and archived on 2026-11-27 (`<archive>/operation-rising-sun`). The port it scoped is built (status in [PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md)). Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md).

> **KB3 (2026-11-28):** the hand-held weapons it lists keep their donor shaders as the in-game default; their
> translations on Dx9 / Dx10 / Dx11 are switchable output (K26, the user, 2026-11-28). Current truth: [rendering and
> shaders](../../engine/rendering-shaders.md).

Study of 2026-10-31. The question: what player models, weapons, vehicles, gadgets and equipment does the user's
Battlefield 1943 (Xbox Live Arcade) copy hold, and what can it give the WW2 side project (`DEVELOPMENT_NOTES.md` §4)
that BFBC2's own files lack?

**Ruling (user, 2026-10-31):** BF1943 assets are used under the same terms as the console Onslaught data: EA content
taken from the user's own copy by an import step, never shipped and never committed. Read from the Rising Sun
project, write only into OPFOR's `work\`.

## Source

- The user's BF1943 XBLA package and its verified extraction live in the separate project
  `<archive>/operation-rising-sun` (its `AGENTS.md`: the package and the extraction are read-only
  evidence). Bundles: `work\extracted\dist\xenon\` (85 FbRB bundles, Xbox 360, big-endian).
- Rising Sun's content study of 2026-10-30, `research\UNUSED_CONTENT.md`, already lists the kits, weapons and
  vehicles per level (all used; leftovers: the BFBC2 M95 as data only, the Kord HMG in the tutorial). Its inventory
  of every bundle entry is `work\contentresearch\entries.json`.
- Tools: the BF1943 suite's bundle reader (`<bf1943-suite>\bf1943-fbrb-tool\fbrb1943.py`,
  `list` / `extract`) and the BFBC2 suite's console converter (`bfbc2-console-convert\mesh.py`), whose MeshData
  parser reads BF1943's Xbox 360 meshes unchanged (big-endian).
- Extracted for this study: `work\bf1943\rifles\` (the Garand's and the Type 5's entries from
  `levels\levels-common-00.fbrb`), pictures in `work\bf1943\rifles\preview\`.

## What BF1943 holds

Counts are from the inventory: mesh sets, MeshData LODs and textures per folder. Everything below has its mesh and
textures unless marked.

**Factions** (the game's own texts): **US MARINES** and **IMPERIAL NAVY** (Japan; the data calls the team `ru`).

**Player models** (`characters\beach\`): third person US and Japanese Rifleman, Infantry and Scout (4 LODs each; 26
US and 16 Japanese shared textures); first-person arms: US Infantry, Japanese Rifleman; kit-bag pickups for both
sides. Skeleton `characters\skeletons\ske01` (the same name as BFBC2's).

**Kits** (3 per side: Rifleman, Infantry, Scout; 22 handheld weapons, all in use):

| Kit | US Marines | Imperial Navy |
|---|---|---|
| Rifleman | M1 Garand, Garand bayonet, M7 rifle grenade, Mk 2 pineapple | Type 5, Type 5 bayonet, Type 5 rifle grenade, Type 97 grenade |
| Infantry | M1A1 Thompson, bazooka (`m18`), wrench, Mk 2 | Type 100 SMG (`nambu100`), bazooka (`m18_jap`, its own mesh), wrench, Type 97 |
| Scout | M1903 Springfield (scoped), explosive pack + detonator, M1911A1, long knife | Arisaka (folder `k98`; scoped), explosive pack, Nambu pistol, Shin Gunto |

Melee animations (1p, 3p stand and crouch): the long knife, the Garand bayonet, the Shin Gunto and the wrench.

**Gadgets and equipment:** bazooka (projectile `m18_projectile`), explosive pack (`expack`, `expack_projectile`),
wrench, hand and rifle grenades, the parachute (`gen_parachute`). No medkit, ammo box, mines, mortar, binoculars or
spotting in BF1943 (only leftover BFBC2 icons and texts).

**Vehicles and stationary weapons:**

| Category | US Marines | Imperial Navy |
|---|---|---|
| Jeep | Willys MB (360° MG gunner) | Kurogane |
| Tank | M4 Sherman (cannon, coaxial MG) | Type 97 Chi-Ha |
| Fighter | F4U Corsair | A6M Zero |
| Boat | LCVP landing craft (Higgins boat) | none |
| Air raid bomber | B-25 Mitchell | Ki-21 "Sally" |
| Stationary | 40 mm Bofors AA, .30 cal tripod, .30 cal window mount | the same |
| Static | aircraft carriers, the air-raid bunker | the same |

The air raid: the bunker's firing launches the bombers (shared cockpit mesh `cockpit_bombingraid_us`), with their
own bomb (`gen_bomb`). Maps: Wake Island, Guadalcanal, Iwo Jima, Coral Sea (air only), the Wake tutorial.

## Compared with BFBC2's WW2 content

| Gap in BFBC2 | In BF1943 |
|---|---|
| No Sherman (the US has no tank) | M4 Sherman |
| Willys MB: animations and sounds, no model | Willys MB |
| No Higgins boat (the LCRS stands in) | LCVP |
| No B-25; the Ki-21 only a background prop | B-25 and Ki-21 |
| No bayonet melee; `US_LongKnife` firing data only | bayonet, long knife and sword melee animations, the long knife's mesh |
| A bazooka (`m18_jap`, one LOD) - found by the survey below | the same bazooka with 4 LODs, and its rocket |
| No Recon rifles (no scoped Type 5) | Springfield and `k98` (both scoped) |
| The explosive pack - found by the survey below; no wrench | the wrench, 1p and 3p |
| BFBC2's campaign WW2 soldiers (classes not checked) | 6 class soldiers and 1p arms |

## The rifles' attachment parts (checked 2026-10-31)

In BFBC2 the Garand's and the Type 5's bayonet, launcher and grenade parts are 1-8 triangle stubs in every PC and
console copy (`DEVELOPMENT_NOTES.md` §4). In BF1943 they are real geometry. LOD0 parts (`M1Garand_Mesh_lod0_data`,
`Jap_Type5_Mesh_lod0_data`; BF1943's Garand ships only LOD0):

| Rifle | Part | Triangles | Bone | What it is |
|---|---|---|---|---|
| M1 Garand | `jntWpn_1_M1Garand_Main` | 5,830 | 1 (+ moving parts) | the rifle |
| | `jntWpn_6_US_LongKnife_knife` | 967 | 6 | M1905 bayonet: the same model as the long knife |
| | `jntWpn_7_M1Garand_rgl_M1Garand_Main` | 580 | 7 | M7 launcher tube with its clamp and arm |
| | `jntWpn_7_Grenade` | 1,722 | 7 | Mk 2 pineapple with spoon and pin; **no M1A2 fins** |
| Type 5 | `jntWpn_1_Jap_Type5` | 5,086 | 1 (+ moving parts) | the rifle |
| | `jntWpn_6_Jap_Type5_M1_shader` | 967 | 6 | the same M1905 bayonet |
| | `jntWpn_7_Jap_Type97_Shader` | 1,215 | 7 | Type 97 with a short stem; no separate launcher part |

Each mesh also has a depth-only (`_ZOnly`) copy. Vertices: 36-byte stride, position big-endian float3 at offset 0,
bone-local (the attachments sit near their bone origin, as in BFBC2). Pictures:
`work\bf1943\rifles\preview\bf1943_garand_attachments.png`, `bf1943_type5_attachments.png`, `bf1943_rifles.png`
(untextured).

What follows:
- DICE's own bayonet exists and is the long knife. BFBC2's surviving `longknife_D` texture is its atlas, so the
  original can replace OPFOR's modelled bayonet (same texture, the original's UVs), and BF1943's long knife can be
  the hand-held melee weapon.
- BF1943's rifle grenade is a plain pineapple on the M7 tube. OPFOR's M1A2 adapter with fins (modelled from the
  `US_FragGrenade_CM` texture) is more accurate historically but not DICE's design. Keep or replace: open.
- BF1943's bayonet melee animations (`M1Garand_Bayonet\1P\1P_Melee1`, `3P\StandMelee1`, `CrouchMelee1`) are the
  missing piece for bayonet melee in BFBC2; the skeletons match (below).

## The skeletons (checked 2026-10-31)

BF1943's `characters\skeletons\ske01` (big-endian Granny, read with the suite's `granny.py` since 2026-10-31) has
BFBC2's 147 bones with the same parents, in a different order. The body and weapon bones bind within 1.3 mm of
BFBC2's (130 of 147 within 1 mm); only the face (eyes, lids, brows) differs, by up to 3 cm. Bone lists:
`work\bf1943\skeleton\bones_bf1943.txt`, `bones_bfbc2.txt`. So BF1943's animations fit BFBC2's soldiers. Granny binds
tracks by bone name, but DICE's per-bone table at the start of each animation resource holds bone indices, which a
port has to renumber from BF1943's order to BFBC2's.

## Weapon model survey (2026-10-31)

Every part of every WW2-era weapon model in both games (handheld, projectiles, stationary), per LOD:
`work\bf1943\variants\weapon_parts.txt` / `.json` (script in the session scratchpad; the BFBC2 side read through the
mesh viewer's index, the BF1943 side straight from the bundles). Pictures: `work\bf1943\variants\bc2\` (textured) and
`work\bf1943\variants\bf1943\bf1943_weapons.png` (untextured).

**Variants in BFBC2 not counted before** (all complete: definition in `levels\sp_01`, models and animations in the
on-demand bundle `async\weapon\<name>`):
- **Bazooka** (`m18_jap`, weapon name "M18"): an M9-style bazooka with the US texture `US_M18_CM`, one LOD (3,325
  triangles; BF1943's has 4 LODs, 3,649). It is in Operation Aurora's data, so BFBC2 already has an anti-tank weapon
  for the WW2 kits.
- **Explosive pack** (`expack`, name `Expack_US`): a TNT bundle and a detonator box, the same models as BF1943's.
- `m1garand_assault`, `thompson_assault` (in `mp2_common`): the Assault kit's copies of the all-kit WW2 weapons -
  the same models, wired to that kit's specialization slot (C4); not new variants.
- AI copies: `ai_type5`, `ai_thompson`, `ai_nambu100`, `ai_handgrenade_jap` (AI firing data, the players' models).
- Vietnam's WW2-era guns carry extra parts: the Garand and the Thompson an `Accessories` part (field tape wraps)
  and a cartridge part (`Bullets`); the flamethrower its flame cone; the M60 and MG34 emplacements belt parts.

**Same model in both games:** Thompson, Nambu pistol, Type 100 (`nambu100`), Shin Gunto, Type 97 and Mk 2 grenades
(held and thrown), M1911A1, explosive pack, .30 cal tripod. The Bofors differs by 22 triangles. BFBC2's 1p Garand is
BF1943's model split into wood and metal parts (2,005 + 3,825 = 5,830 triangles), with the attachment parts cut to
stubs; BFBC2's Type 5 likewise (4,748 against 5,086, stubs).

**Only in BF1943:** the US bazooka model (`M18_mesh`; the Japanese one is the same geometry), the Springfield and
the `k98` rifle - both modelled **with the scope** (the scope is part of the rifle mesh; a separate `Glass` part is
the lens), so neither has an unscoped version; the `k98` model looks like a Mauser Kar98k, not an Arisaka, although
its firing uses Arisaka sounds - the long knife (the bayonet), the wrench (1p and 3p), the sniper scope view model
(`Scope_Mesh`), the bazooka rocket, and the BFBC2 leftovers (Kord, mounts, cruise platform, M203 grenade).

**Only in BFBC2:** the Vietnam weapons (Garand, Thompson, M1911, flamethrower, Ka-Bar, M1919, M60, MG34), the
generic knife.

No hidden variant turned up: no unused sight, magazine or barrel part in either game; the only cut parts are the
rifles' bayonet / launcher / grenade stubs in BFBC2.

## Porting tools (2026-10-31)

- **Animations:** the suite's `bfbc2-anim-tools\granny.py topc` converts an Xbox 360 Granny resource to the PC's
  format (as Granny reverses a file: by section part, then the mixed-marshalling objects by type) and renumbers
  DICE's per-bone table onto another skeleton by bone name, kept sorted as DICE writes it. Proven on BFBC2's own
  Xbox `mp_common` / `sp_common`: all 2,654 Granny resources with a PC twin of the same size convert to that twin
  (DICE's table and strings byte for byte, every value of the object tree). BF1943: all 654 animations, 91 delta
  animations and 11 skeletons convert and read back; 31 come out exactly equal to BFBC2's own copy, the others
  differ where DICE re-compressed or edited them for BFBC2 (other curve formats; the eye and eyelid tracks).
- **DICE's per-bone table** (before the string table): animations n records {bone, k, k x (start, end)};
  delta animations their n bones, then such records; skeletons none. Bone indices in the skeleton's order.
- **Pipeline:** the suite's `bfbc2-bf1943-import\bf1943import.py` (`list`, `import`, `check`) reads the Rising Sun
  extraction and writes to `work\bf1943\import\` with `import.json` (per resource: source, SHA-256, what was done or
  why not). Converted: animations, skeletons, textures (DXT/BC5). Not yet: meshes and mesh sets (PC vertex layouts),
  Havok, DBX, aim animations (memory addresses inside), anim trees. First import: the Garand bayonet's 20 resources
  (melee animations included; the 1P thrust holds the bayonet bone at the muzzle, z 1.23).

## Porting: open questions

- Formats: BF1943's MeshData parses with the BFBC2 console converter; the mesh sets, the textures (`XenonTexture`),
  Havok (`HavokPhysicsData`) and Granny animations still need checking against the converter's Xbox 360 BFBC2 rules.
  A first test: the Sherman (`objects\vehicles\beach\m4-sherman`, in `levels\guadal_canal\reduced-level-00.fbrb`).
- Vertex layouts: the PC shader database needs entries for each ported mesh (the suite's `shaderdb.py clone_entry`).
- Data: BF1943's DBX partitions (vehicle and weapon blueprints, firing data) are a different game's data. Which
  fields BFBC2 reads differently is not studied.
- Animations: done (porting tools above). Still needed to play one: DBX animation entries and anim trees for a
  weapon in BFBC2's data.
- How BFBC2 plays a melee weapon (knife, read 2026-10-31): `knife.dbx` (SoldierWeaponData: 1p / 3p meshes, AnimTree1p
  / AnimTree3p, `knife_firing` with a melee "bullet", MeleeWeaponEffectsData) -> `knife_animtree1p/3p.dbx`
  (SpecificAnimTreeData: a list of animation partitions, on the shared `weaponanimtree1p/3p` template) -> each
  animation partition an `AnimationAsset` whose `Name` is the Granny resource's path (`1p_fire` is the stab). The
  compiled tree (`knife_animtree1p.res`, AnimTreeInfo) is a pointer dump with no animation guid or name in it, so it
  most likely binds animations by their place in the partition's list. A bayonet thrust weapon could then be: the
  knife cloned onto the Garand-with-bayonet meshes, its trees cloned with the compiled .res copied and each animation
  swapped in place (stab -> 1P_Melee1, idle -> 1P_Idle1, ...), new AnimationAsset partitions for the converted BF1943
  animations. Untested: needs the game.
- Aim animations (`*_generatedAimAnimation`): another format that holds memory addresses (they differ between
  BFBC2's own Xbox and PC copies); not decoded.
