# WW2 port plan (2026-10-31)

> Origin: project-opfor-bfbc2 `research/WW2_PORT_PLAN.md`, last changed in commit b869f4a 2026-11-20, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** its status is current to 2026-11-20. No WW2 feature has been added since; see the gap analysis's KB1 note. Its 10,852-file rebuild oracle is superseded by WW2-ORC1's 7,945 (2026-11-23, contradiction K18). Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md).

The user's list for the WW2 side project, from Battlefield 1943 (the user's XBLA copy, read through the Project
Rising Sun workspace; ruling: like the console Onslaught data - imported from the user's own copy, never shipped) and
from free models the user added (`research\ww2 models\`, all CC-BY-4.0: credit required, `CREDITS.md`).

## Items

| Item | Source | Kind | Phase |
|---|---|---|---|
| M1903 Springfield, scoped | BF1943 `US_Springfield1903` (4 LODs, 24 animations) | handheld | B |
| M1903 Springfield, unscoped | BF1943's with the scope cut, or the free M1903A3 (Gintoki1234) | handheld | B |
| k98 (BF1943's Japanese sniper rifle), scoped | BF1943 `K98` (4 LODs, 25 animations) | handheld | B |
| k98 / Type 38, unscoped | BF1943's with the scope cut, or the free Type 38 Arisaka (Snijboer; placeholder texture) | handheld | B |
| M1 Garand and Type 5, scoped | BFBC2's rifles with a scope part (BF1943's scope geometry) and zoom data | handheld | B |
| Bazooka, US and Japanese | BF1943 `M18` (two meshes, 4 LODs each, 23 animations; BFBC2 has `m18_jap` with 1 LOD) | handheld | B |
| US long knife | BF1943 `US_LongKnife_Knife` (4 LODs, 18 animations) | melee | B |
| Wrench, US and Japanese | BF1943 `Wrench` (1p + 3p, 29 animations) | gadget | B |
| Parachute | already in BFBC2 (`Objects/Vehicles/Beach/Gen_Parachute`, Vietnam data) | vehicle | done |
| .30 cal window mount | BF1943 `30cal_windowmount` (BFBC2 leftover AGL mount mesh) | fixed gun | C |
| Air-raid bunker | BF1943 `airraidbunker_*` (launches the bombers) | fixed gun | C/E |
| Willys MB | BF1943 (4 LODs, 2 Havok) | vehicle | E |
| M4 Sherman | BF1943 (5 LODs, 1 Havok) | vehicle | E |
| LCVP (Higgins boat) | BF1943 (5 LODs, 2 Havok) | vehicle | E |
| B-25 Mitchell | BF1943 air-raid bomber (4 LODs, 1 Havok) | vehicle | E |
| Ki-21 "Sally" as an air-raid bomber | BF1943 `sally_bomber_plane` (BFBC2's is a flying prop only) | vehicle | E |
| Type 99 LMG (Japan's Support) | free model (Alexander Kirby); animations borrowed or our own | handheld | B |
| BAR M1918 (US Support) | free model (MaX3Dd, CC-BY-4.0, added 2026-10-31); animations borrowed or our own | handheld | B |
| (offered) Type 30 bayonet | free model (swordmanck) | handheld | B |

## Phases

- **A - model port (suite).** BF1943 mesh -> BFBC2 PC MeshData for every LOD (`mesh.decode` with BF1943's layouts,
  re-encoded in a BFBC2 donor part's layout), the mesh set (skinned, rigid - BF1943's rigid sets do not parse yet -
  composite), textures (`texture.convert`; 8-bit formats to add), and the shader-database plan (each part a cloned
  BFBC2 entry with its textures renamed). Oracle: BF1943's Garand / Thompson / Type 5 models are BFBC2's own -
  ported, they must match BFBC2's files. Also a glTF reader for the free models.
- **B - handheld.** Weapon partitions cloned from a BFBC2 analog (bolt-action sniper `US_sni_M24` for the rifles,
  `m18_jap` for the bazookas, the knife for the long knife, a repair tool for the wrench), anim trees cloned with
  BF1943's animations swapped in place (as `melee.py` does for the bayonet), firing values from BF1943's data;
  scoped / unscoped variants (scope cut or added, zoom levels, scope filter).
- **C - fixed guns.** Window mount, air-raid bunker (as data; its bomber launch is phase E).
- **D - physics (suite).** Havok 4.6.1 (BF1943) -> 5.5.0 (BFBC2) for collision shapes. Oracle: the Chi-Ha,
  Kurogane, Zero, Corsair, Bofors and .30 cal exist in both games - converted BF1943 physics must match BFBC2's.
- **E - vehicles.** Willys (data from the M151A1 / Kurogane), Sherman (Chi-Ha / M48), LCVP (PBR / LCRS). The
  B-25 and Ki-21 follow BF1943's own air raid (user's decision 2026-10-31): the bombers launched by the air-raid
  bunker's firing, as in BF1943, ported with their data - not modelled on Vietnam's Phantom strike.
- **F - install and test.** Everything above is built into `work\`; it needs a test bed in the game (a level with
  the WW2 kits and vehicles) before the WW2 map exists - each phase's items are checked there with the user's go.
  Level registration (the user, 2026-11-06): Wake Island is a new level under a new name, so it must be registered
  in bundleManifest and package.mft on both the server and the client - without it the server crashes while
  computing the level checksum. The Onslaught ports already edit both (src\tools\onslaught\console_port.py:
  package.mft blocks; src\tools\merge_manifests.ps1: bundle manifests): the install step reuses them.
  Order of the WW2 builds before install (2026-11-06): the model / port tools (bf1943_weapons, bf1943_vehicles,
  bf1943_objects, wake_level, wake_shaders --clone, winchester1897, type38, rifle_grenades, rg_projectiles,
  shingunto, scopes, attachments, weapons, melee, duplicates, type100, kits, names), then `grime.py --apply` (the
  grime pass: weathers the colour maps that measure cleaner than DICE's of their class, in place; idempotent - each
  tool's own output is kept as <name>.res.orig and the pass starts from it, a tool that writes a texture again is
  picked up as the new original), then pictures.py (its loadout pictures read the weathered textures).

## Status

- 2026-10-31 - phase A started: the suite's `bfbc2-bf1943-import\meshport.py` ports BF1943 models (all LODs,
  mesh set, textures, shader plan); proven on five models BFBC2 shipped (ported = BFBC2's files). Ported and
  checked: Springfield (scoped), k98 (scoped), both bazookas, long knife, wrench 1p / 3p - pictures
  `work\bf1943\port_preview\`. The k98 model is a Mauser Kar98k with a German-style scope; the free Type 38 Arisaka
  (placeholder texture) is the candidate for Japan's bolt-action rifle. Parachute: already in BFBC2.
- Next: rigid / composite mesh sets (vehicles, props), the glTF reader for the free models, the shader-database
  install step, then phase B (weapon data).
- User's decisions (2026-10-31): Japan uses BF1943's k98 for now; the free Type 38 Arisaka is made fully functional
  later, for testing. The unscoped Springfield is built both ways - BF1943's with the scope cut and the free
  M1903A3 - and a playtest decides. The Type 99 LMG (free model) is added for Japan's Support kit; it may need
  animations of our own (a BFBC2 LMG's to start). The suite's meshport commit is pushed.
- Phase B findings (2026-10-31):
  - **DBX partitions port by schema:** BF1943's partitions have BFBC2's types with nearly the same fields
    (Springfield_Mesh against US_sni_M24_Mesh: BFBC2 adds MemoryReportGroup, HighPriorityOccluderMesh,
    RadiosityMesh, RadiosityAlbedoTexture). Next tool: `dbxport` in the suite - a BF1943 partition's XML rewritten in
    BFBC2's field order with BFBC2's extra fields from a template instance of the same type, then DbxEdit
    `import --types` - for meshes, their shader assets, weapons and vehicles alike.
  - **Springfield on the M24:** BFBC2's M24 trees list (1P) bolt action, deploy, fire, idle, lower, reload,
    undeploy, zoom in / out, hands IK and (3P) stand / crouch bolt action, deploy, reload, undeploy, delta fire,
    hands IK, aim poses. BF1943's Springfield has all of them but the 1P lower; its 3P fire is a full animation (the
    M24's delta fire stays) and its aim poses are AimAnimations (converted since 2026-11-08 by the suite's aimanim.py:
    the M24's had held both rifles 7 - 11 cm off their hands in third person; BF1943's stand / crouch aims now). The k98 likewise
    (user, 2026-10-31: yes, BF1943's own animations for the Springfields and the k98).
  - **DBX binary format** is endian-neutral but for its number arrays (strings and varints as BFBC2's), which is
    why the suite's reader opens BF1943's partitions; a direct binary port (numbers swapped by their size, BFBC2's
    extra fields added) is an alternative to the XML route.
- Rigid models and vehicles (2026-10-31): BF1943's rigid mesh sets have no flag byte a LOD (suite `meshset.parse
  (flag=False)`: all 165 read; 37 shared with BFBC2 write as its files). Ported and checked (pictures
  `work\bf1943\port_preview\vehicles_*.png`): Willys, Sherman hull and tracks, LCVP and its shell, B-25, Ki-21, the
  bombing-raid cockpit, the air-raid bunker model, the window mount and AGL stand, the .30 cal. A part with no
  BFBC2 layout of exactly its elements takes the one keeping the most of them.
- Physics (phase D) findings (2026-10-31): BF1943's Havok 4.6.1 packfiles carry no class reflection (empty
  `__types__`) and its executable keeps none, so 4.6.1 layouts are reconstructed from data (the BF1943 suite's
  `havok461.py` has two). The vehicles use: hkConvexVerticesShape, hkListShape (+ ChildInfo), hkConvexTranslateShape,
  hkStorageExtendedMeshShape (+ subparts), hkMoppBvTreeShape (+ hkMoppCode), hkRigidBody, hkPhysicsSystem,
  hkPhysicsData, hkRootLevelContainer. The oracle: the Zero, Kurogane and Corsair are the same physics in both games
  (sizes within 0.1-0.6 %: BF1943 170,112 / 106,583 / 88,386 bytes, BFBC2 169,492 / 106,503 / 87,848); BFBC2's
  5.5.0 layouts are known (from its executable), so matching their values in the 4.6.1 twins gives the 4.6.1 field
  offsets class by class. Then the converter writes 5.5.0 packfiles with those layouts. Bombers: BF1943's own air
  raid, launched by the bunker (user's decision).
- Physics, first measurements (2026-10-31, the Kurogane, Zero and Corsair pairs):
  - Every object keeps its size and its trailing data's size from 4.6.1 to 5.5.0; 5.5.0 renames the physics
    classes hkX -> hkpX (HavokMaterial(s) and hkRootLevelContainer keep their names) and drops one object,
    hkSpatialRigidBodyDeactivator. The two files serialise objects in different orders, so objects are paired by
    walking pointers from the root.
  - Converted in place with BFBC2's 5.5.0 layouts (the console converter's field swaps), the convex vertices, list,
    convex translate and physics-data objects match BFBC2's (a few float last bits aside: DICE re-exported them).
    The MOPP tree shape, MOPP code and mesh subpart storage look the same; the physics system and storage mesh shape
    partly differ; hkRigidBody differs throughout: its collidable has no 40-byte cached bounding volume in 4.6.1
    (fields after it 40 bytes earlier: allowedPenetrationDepth 4.6.1 @48 vs 5.5.0 @0x58, name @72 vs @0x70,
    friction @92 vs @0x84, restitution @96 vs @0x88), a pointer at 144 (the dropped deactivator), and its motion
    48 bytes earlier (type @168 vs @0xd8, transform @176 vs @0xe0, objectRadius @336 vs @0x180).
  - So the converter reads each 4.6.1 object with its own layout (BFBC2's where they agree; reconstructed for the
    rigid body and the storage mesh shape) and writes a new 5.5.0 packfile (class names, signatures, fixups) with
    BFBC2's layouts; fields 5.5.0 adds take the values BFBC2's files hold (the cached bounding volume marked
    invalid, as the console converter's notes say). Check: the three converted vehicles against BFBC2's.
- **Physics converter done (2026-10-31; suite `bfbc2-bf1943-import\havokport.py`, pushed 285c104).** Of the classes
  the vehicles use only hkRigidBody and hkMoppBvTreeShape changed layout (the storage mesh shape, list, convex
  shapes, MOPP code, physics system / data are 5.5.0's already: their apparent differences were 1- and 2-byte fields
  under a blind 4-byte swap). BF1943's Kurogane converts to BFBC2's own object for object (62) and field for field
  but for values rebuilt at load; the Zero and Corsair (re-exported by DICE) pair all but merged subparts. Converted:
  Willys (and wreck), Sherman, LCVP and shell, B-25, Ki-21, the air-raid bunker, the machine-gun mounts. Open, for
  the game: BF1943's MOPP codes (4.6.1-built) in BFBC2's collision.
- **DBX port done (2026-10-31; suite `dbxport.py`, core `dbx.write`, pushed 2ae7bf1).** Same binary format in both
  games; schema aligned per instance on a BFBC2 donor partition; a field referring to a partition neither copy will
  have takes the donor's value (only that field); BF1943's Mesh1p / Mesh3p become Meshes1p / Meshes3p; instances the
  donor lacks (BF1943's embedded PersistentWeapon) left out. BFBC2 ships anim trees compiled, without node instances:
  BF1943's tree partitions are not ported (cloned BFBC2 trees instead). **BFBC2 has no class for BF1943's air raid**
  (AirRaidEffectsData, TeamVehicleProjectileEntityData: the bunker fires the bombers as projectiles); also missing:
  CarHornComponentData, ScorePartComponentData. The raid must be rebuilt with BFBC2's classes (e.g. bombers spawned by
  a level event on the bunker's capture, flying a path and dropping bombs).
- **Weapons built (2026-10-31; OPFOR `src\tools\ww2\bf1943_weapons.py`, `animswap.py`; work\ww2\bf1943, not
  installed):** the scoped Springfield (name m1903) and k98 (K98) on BFBC2's M24 - model, BF1943's weapon, firing,
  mesh and LOD-settings partitions (BF1943's ballistics, magazine, zoom, sway; the M24's recoil, sounds, effects and
  stats entry where BF1943's do not exist in BFBC2), the M24's trees with BF1943's animations (17 / 19 swapped; the
  1P lower and aim poses stay the M24's; the Springfield's 3P delta fire too). All 48 partitions pass DbxEdit's round
  trip.
- **More weapons built (2026-10-31, same script):** the US bazooka (M18_US: BF1943's weapon and model on BFBC2's
  m18_jap, whose trees and firing BFBC2 has), the US long knife (name Knife: BF1943's model on BFBC2's knife, the
  knife's trees with the long knife's 14 animations; its firing is in BFBC2), the wrench (Wrench_US and Wrench_JAP:
  one model 1p / 3p on BFBC2's power tool, whose slots BF1943's wrench fills one for one: 19 animations). 95
  partitions in work\ww2\bf1943, all through DbxEdit's round trip. Still to do in phase B: the scoped Garand and Type
  5, the unscoped Springfield / k98 (below), the HUD names (names.py entries for m1903, K98, M18_US, Wrench_*), and the
  install step (shader entries from the plans in work\ww2\bf1943\<weapon>.json).
- **Vehicles built (2026-10-31; OPFOR `src\tools\ww2\bf1943_vehicles.py`; work\ww2\bf1943_vehicles, not installed):**
  Willys (and wreck), Sherman (hull, tracks and their skeleton, cannon and coax firing, wreck), LCVP, B-25, Ki-21 -
  models, physics (havokport) and 28 data partitions (dbxport on a pool of BFBC2 vehicles, the vehicle's own kind
  first; all pass DbxEdit's round trip). The method checked on the Kurogane both games ship: ported, BF1943's equals
  DICE's BFBC2 version in 91 % of shared fields (1,184 / 1,301; the rest DICE's tuning). Left out: BF1943-only
  classes (air-raid effects, part scores, horn). Kept without a BFBC2 template (to check): JetEngineConfigData,
  RemoteEntryComponentData, VehicleWaterEffectData, AeroDynamicPhysicsData, ObjectData, SkeletonAsset. Seats use the
  donors' anim trees for now (BF1943's seat animations: a later step). Open: the air raid rebuilt with BFBC2 classes
  (the bombers as scripted vehicles launched on the bunker's capture), the bunker's own data, the window mount.
- **Air raid - design (2026-10-31).** How BFBC2 flies a scripted strike (Vietnam's napalm, nam_mp_005cq): a
  `CutsceneVehicleEntityData` (the Phantom model on an animation tree from animations/cutscenes/...: the root bone's
  Granny track is the flight path, 12.5 s, placed in the world by InitialRootBoneTransform) whose `onfinish` enables
  a disabled VehicleSpawnEntityData of the real Phantom at the path's end. Every class exists in BFBC2. The WW2 raid:
  (1) the bunker as a capture point - its team change starts the raid (level events); (2) each bomber (the ported
  B-25 / Ki-21 models) a cutscene vehicle on a flyover path (Vietnam's flyover animations reused and placed per map,
  or moved with granny.py shift); (3) the bombs as explosions along the bomb line on timers / the path's end (and the
  ported gen_bomb model if a spawner can drop it). Built with the WW2 map (positions).
- **Window mount: already in BFBC2** - its `30cal_window` (Operation Aurora's data) is BF1943's window mount adapted
  by DICE (the same gun, firing, mount model and mount physics; BF1943's leftover Kord references removed), and BFBC2
  ships the mount's model and physics. Nothing to port.
- **Seat animations:** the Willys's and Sherman's seat trees exist in BFBC2 (Vietnam's data ships the Willys's), so the
  ported vehicles use them as BF1943 does; the LCVP's driver tree (not in BFBC2) is the PBR's cloned with BF1943's two
  driver animations (bf1943_vehicles.py seat_swaps). 31 vehicle partitions pass DbxEdit's round trip.
- **Scoped Garand / Type 5, unscoped Springfield / k98 - approach:** BFBC2's sniper zoom draws a 2D scope overlay
  (the weapon's scope filter), so a scoped Garand / Type 5 can keep its iron-sight animations (only the raise to the
  eye shows the difference); the scope (the Springfield's tube, rings) goes into the rifle's bayonet stub part,
  whose own material is cloned at install with the Springfield's textures. The lens is a part of its own,
  `jntWpn_1_Glass` in LOD 0 before the depth-only part, drawn with the M40's `Vietnam/Common/Glass` (built as BFBC2's
  M40 builds its lens; the user's choice, 2026-11-13; attachments.py LENSES, clone list `meshes\shaders_scope_glass.json`);
  the lower LODs keep the lens faces in the stub part. Every WW2 scoped rifle's lens (K98, Springfield, Type 38 too)
  draws with that glass. The unscoped bolt-action rifles have no
  overlay: their zoom slots take the Garand's iron-sight zoom animations (similar sight line), or BF1943's moved down by
  the scope height.
- **Built 2026-10-31 (not installed):**
  - Template coverage: the kept vehicle types (SkeletonAsset, JetEngineConfigData, VehicleWaterEffectData,
    AeroDynamicPhysicsData, RemoteEntryComponentData, ObjectData) now have BFBC2 templates (ske01, lcrs, ah60, uav,
    mi24 helirail in the vehicles' pools): 0 instances kept untemplated, 31 partitions through DbxEdit's round trip.
  - scopes.py, unscoped meshes: the scope cut as pieces in the band (LOD 0 of both; the k98's LODs 1-3 weld the
    scope to the body and are cut by triangle above y 1.245 - the ring feet stay there as small bumps). Cut
    triangles made degenerate in the ported files (BF1943's triangle order is kept by meshport: checked per part).
  - Scoped Garand / Type 5 meshes (attachments.py M1Garand_Scoped, Jap_Type5_Scoped): the k98's scope (short tube,
    two rings; 1,559 triangles) forward 6 cm, down 1.7 cm, in the Garand's launcher stub / the Type 5's bayonet stub
    with a metal texture area - no new material. Weapons (weapons.py): M1C / Type5_Scoped with the M24's scope
    (zoom mesh, 0.8 transition, render fov 10, zoom levels) at a 20 degree field of view. (Since 2026-11-08 the zoom
    is the ported K98's; since 2026-11-13 its levels' recoil / recoil-FOV / sway multipliers are 1 / 1 / 0, as the
    rifles keep their own gun sway - DICE's sniper 0.2 / -6 / 0.002 made the zoomed camera NaN: `Status 2026-11-13`.)
  - Zoom finding: a zoom animation brings the body up to a still camera (cameraBase hangs from the root, not Hips);
    at its end the camera is on the rifle's centre line, at the sight's height: Garand 1.2337 above the weapon
    root (its irons: 1.233-1.239), k98 1.263 (its scope axis), Springfield 1.271. The M24 trees' zoomed poses
    (scope/1p) are hidden by the scope. Unscoped weapons (scopes.py, M1903_Iron / K98_Iron): the unscoped mesh,
    the Garand's zoom (no zoom mesh, its levels) and a 1p tree with the Garand's five zoom animations (camera
    within 1.0 cm of the Springfield's iron line, 0.35 cm of the k98's).
  - Ported Springfield / k98: the M24's specialization models (Kobra, scoped) dropped - every specialization draws
    the weapon's own model.
  - HUD names: M1C, Type5_Scoped, M1903_Iron, K98_Iron (60 texts per language).
  - To check in game: the Garand zoom poses' hand fit on the Springfield / k98 (bolt action from the zoom), the
    scoped Garand's raise (the scope shows from 80 %).
- HUD names (2026-10-31, names.py): m1903 WWII M1903 SPRINGFIELD, K98 WWII K98 SCOPED RIFLE, M18_US WWII M1 BAZOOKA,
  M18 WWII BAZOOKA (BFBC2's m18_jap had no entry), Knife WWII LONG KNIFE, Wrench_US / Wrench_JAP WWII WRENCH.
- **Unscoped variants - findings:** the scope is separable in both models (the tube one piece: 1,418 / 606
  triangles; rings and mounts small pieces), but the front sight sits in the same height band, so the cut selects by
  place along the receiver and is checked in pictures. BF1943's zoom animations hold the scope to the eye; without
  it the eye sits above the iron sights, so the unscoped rifles (cut, or the free M1903A3) need iron-sight zoom poses -
  the zoom animations moved down by the scope height (granny.py shift) or new ones (with the Type 99's).

- **Playtest fixes 2026-11-08 (evening):**
  - Scoped Garand / Type 5, arms in the scope view when zoomed (confirmed fixed by the user): the hand IK stays on in
    the scope's zoomed pose and pulls the arms onto the rifle (RenderDoc post-VS: arms 0.5 - 0.9 m ahead, centred).
    The M24's own IK targets would do the same, so DICE turns it off in the *compiled* tree: the scoped trees'
    AnimTreeInfo .res is now built on the M24's (weapons.scoped_res: the rifle's own slot durations and baked hand IK
    targets put back; the zoom slots keep the M24 scope animations' durations). The ZoomRenderFov change (3453f31)
    did nothing and is reverted.
  - Type 38: the front sight's base a low narrow saddle (confirmed), the bolt knob in the hand (confirmed).
  - Vehicle seats: BF1943 entries name InputActionMaps, BFBC2's an InputMapping that dbxport filled from a driver's
    template entry - every gunner seat had driving controls. bf1943_vehicles.gunner_input puts the seats that used
    BF1943's `soldierinvehicle` map on BFBC2's gunner mapping (the PBR's): the LCVP's two gunners, the Sherman's,
    the Willys', the .30 cal tripod's.
  - Carrier landing craft: BF1943 drops each from its cradle (lcvp_shell) when the driver opens the throttle - a
    VehicleStateTrigger input check BFBC2 lacks (no EntryInputAction field, no OnOccupantInputTriggered event).
    wake_level.boat_release rewires the 8 release chains to the spawner's OnPlayerEnter: the boat drops when someone
    gets in.
  - The Zero's propeller (inside the plane): a shader translation fault, see WW2_VISUAL_PARITY.md section 7.
  - Seat hints (the prompts when entering the ported vehicles): BF1943's hint actions are spelled EIA... /
    EIUndefined (BFBC2: Eia... / EiaUndefined - enums resolve by name, so no key was named) and two of its texts are
    not BFBC2's (VH_BOAT_THROTTLE missing; VH_SWITCH without a PC text). Suite dbxport now translates them for every
    ported partition (the vehicles, the handheld weapons, the level): the hints read as BFBC2's vehicles' do, with
    the PC key (prompts.cpp names the pad's when a pad is in use).

- **Vehicles, field by field (2026-11-08, night; suite dbxparity.py / effectport.py):**
  - Steering wheels and gun mounts: BF1943's RotationInput / InputAction numbers were kept as numbers (BFBC2 reads
    enum names): no input - fixed by DICE's pairs (4 Yaw, 5 Pitch, 6 Roll, 7 Fire); damping, UpsideDownAngle,
    collective scales renamed; every converted weapon's recoil (FireLogic.Recoil) now BF1943's.
  - Planes: Wake installed DICE's prologue Zero / Corsair - pilot seat without input (never player-flown), all
    control surfaces on pitch, DICE's guns. Now ported from BF1943 (bf1943_vehicles zero / corsair): the pilot seat
    (BF1943's LandingGearEntryComponentData) a player entry on BFBC2's air controls (its helicopters'), rudder /
    elevator / ailerons on yaw / pitch / roll, the gear down (no gear input in BFBC2), BF1943's guns and bombs with
    their recoil; models, physics, wrecks DICE's (the same models).
  - Bofors: BF1943's flak (the user's choice): 150 rounds/min, 500 m/s, fuse 0.59 +-0.1 s (bursts ~245 - 345 m),
    burst 150 / 13 m within 12 m of a vehicle (BF1943 limits it to the Zero, Corsair, B-25, Ki-21; BFBC2 has the
    radius only - whether it then bursts near ground vehicles is to be seen in game), its own flak-burst effect ported
    (effect_aa_detonationblast). BFBC2's own AA (ZU-23, VADS, AA-BMD3) have no proximity burst at all.
  - Sherman: its 1p cockpit was the Chi-Ha's (BF1943's US cockpit never ported): tankcockpit_us_mesh now ported
    (meshport reproduces DICE's JP cockpit from BF1943's: identical but normal rounding), its shell detonation effect
    ported; engine / cannon sounds still the template's (sound porting not done). The Chi-Ha is DICE's own (correct).
  - meshport: a donor part of the same material kind first (glass to glass).

- **Material grid, merged (2026-11-09; material_grid.py):** Wake ran a copy of Isla Inocentes' grid, which lacks 23
  of BF1943's materials (Medium_Tank, Light_Boat, the airframes, Rock, Grass, Vehicle_explosion, ...): a pair with one
  of them had no damage, impact effect or sound of its own. The merged grid (111 materials, 4,708 relations):
  - each pair's relation from DICE first (any BFBC2 level grid: 3,293 - BFBC2's weapons keep their balance), then
    BF1943's (847, through dbxport), then a stand-in (568: STAND_IN, e.g. an airframe against a shotgun pellet takes
    the attack helicopter's relation);
  - the game finds a material by its Hash (the same name gives the same hash in both games: 56 of 56); the order is
    Isla Inocentes' anyway (52 of the 56 shared materials sit elsewhere in BF1943's list), the new ones after; a
    material both games have keeps DICE's BFBC2 settings;
  - the partition and grid keep the clone's guids (the level names the grid by DB3A724E...): it installs over it
    (wake_install OURS: material_grid after wake);
  - BF1943's 44 impact / destruction / water / wheel-smoke effects BFBC2 lacks ported (suite effectport.port_many:
    192 emitters, 52 textures; Emitter.SampleTextureData, which no BFBC2 file holds, checked against the executable:
    the class and every field are BFBC2's), cached (the template search reads BFBC2's 18,343 emitter documents:
    ~35 min);
  - its impact and footstep sounds BFBC2 lacks ported with the level's sound porter (wake_level.port_sounds: 22
    partitions, 20 waves converted); an effect's own BF1943 sound now goes there too (effectport hands it over -
    it had been aligned on effect templates, its waves left out); the gravel footstep / landing sounds BF1943's
    grid names but neither game ships point at BFBC2's desert gravel ones;
  - every relation's data copied with what it references inside the partition (a sound data's SoldierSettings: a
    first build left 68 such references dangling); the script stops on a dangling reference or a duplicate guid;
  - 0 references left unresolved. To be seen in game: impacts on the planes, tanks and boats, and the water splashes.

## Status 2026-11-09/10

The 2026-11-09 audits (`WW2_SUBSTITUTION_AUDIT.md`, `WW2_FIELD_PARITY_AUDIT.md`, `WW2_SHADER_AUDIO_AUDIT.md`,
`WW2_WEAPON_ANIM_AUDIT.md`, `DBXPORT_DEEP_AUDIT.md`, `PYTHON_CODE_AUDIT.md`, `CPP_CODE_AUDIT.md`,
`PACIFIC_BOUNDARY_AUDIT.md`, `PACIFIC_GAP_ANALYSIS.md`) were turned into stages. What is on OPFOR main (6408622) and
the suite's main (19219e9):

**Done**
- **Stage 0.5, install safety** (merge 39970b9, the C++ audit's fixes, opforcore):
  - `wake_install.py --apply` builds and checks everything first and registers in package.mft / bundleManifest last;
  - shared files are written atomically, and a backup of a file no record knows is refused;
  - the builders start from an empty output (`outdir.clear`);
  - `material_grid` walks the level's own references;
  - `rebuild_all.py` runs every build in the dependency order (step P0);
  - the model group check (0xAB4E58);
  - `import_onslaught.bat` and `setup_game.bat` refuse to overwrite ported state;
  - the DLL's start-up patch batch, the licence flag on every start path, wide paths, byte-order marks, probes off
    by default;
  - the opforcore ledger with its journal (step P1: no callers yet);
  - three test runners (`DEVELOPMENT_NOTES.md` section 3, "Tests").
- **Stage 1, the dbxport rewrite** (suite d9fcc5c, `dbxcatalogue.py` 06c2ea9):
  - ranked templates (counterpart, paired donor, role, the catalogue's class default) instead of the first of the
    type;
  - one reference resolver over (partition, guid), with relocation only for a guid in exactly one partition and
    explicit stand-ins;
  - the schema gate, the bone tables and DICE's weapon conventions (`objects/weapons/` only);
  - structured reports (`Report.records`).

  The callers (`bf1943_weapons`, `bf1943_vehicles`, `bf1943_objects`, `wake_level`, `wake_ambience`,
  `material_grid`, `wake_vo`) pass the catalogue, their donors, `ours=` and `STAND_INS` tables that keep the
  audit's right substitutions as explicit values. Wrong substitutions the audit found are fixed this way: for
  example, the Sherman's cannon / coax sounds instead of the Humvee horn, and the LCVP's own bow spray and rear wake
  (`VEHICLE_STAND_INS`). The five 3p soldier anim trees and the achievements are not portable
  and are refused with a SchemaError (test_dbxport_fair).
- **Stage 3, the converters and the level** (merges 2f166dd in the suite, a4c14b1 here):
  - havokport's model-group w lanes, bit-identical to DICE's on 299 of 299 shapes (`HAVOK_AABB_W.md`);
  - `mopp.py`: BF1943's 4.6.1 MOPP code is valid in BFBC2 (no rebuild);
  - the 3p undeploys get the 25 tracks DICE adds (`granny.add_tracks`). The thumb-donor hook stays off: the M24's
    thumbs measured worse than the deploy's last frame;
  - console texture format 10 and flag bit 1;
  - the texture-coordinate element rule;
  - meshport's `rename=`;
  - Wake's weather in DICE's units with its own sky (MiddleGray capped at 0.15; only Laguna Alta's cloud panorama
    mapping kept);
  - port_sounds' streaming flag;
  - the shader coverage fixes (`WW2_SHADER_AUDIO_AUDIT.md` A.4);
  - the closure checked by guid;
  - the undergrowth stand-ins' whole parameter block.
- **Emitter atlas** (merge f9c8385; `EMITTER_ATLAS.md`): `emitter_atlas.py` merges the 13 atlases Wake's 607
  emitters were authored against into one pair and re-points them. `wake_install` swaps them in after its closure,
  checked by sha1.
- **Textures:**
  - `wake_install`'s texture pass stages our builds' textures (`stage_textures`), skips entries the drawn mesh set
    does not list, and leaves out other BF1943 levels' material variants. In a dry evaluation the textures found
    nowhere went from 69 to 0;
  - `wake_translate` makes entries for missing BF1943 materials on the ported meshes only;
  - `grime` keeps DXT1's 1-bit alpha (the suite's `texwrite.alpha1`).
- Also merged (tonight/misc, 6408622):
  - `wake_vo` on the catalogue;
  - the terrain's `-water` reference as DICE's convention;
  - `test_ww2_scopes` (the scope lens rule);
  - the console loading movie's partition in startup-00 (below);
  - the research write-ups `MATERIAL_SLOTS_RE.md`, `PHYSICS_MATERIALS.md`, `EMITTER_ATLAS.md`, `HAVOK_AABB_W.md`.

**Open**
- **Stage 2, in progress on other branches** (tonight/s2fx, tonight/s2veh; not merged):
  - effects: BF1943's emitter gradients (4,096 floats where DICE writes 2,048) are still kept as BF1943's and
    reported (`schema='report'`). A converter is being built on the suite's s2fx branch;
  - vehicles;
  - the physics-material decisions (`PHYSICS_MATERIALS.md`, `MATERIAL_SLOTS_RE.md` and its playtest probe).
- **Stage 4, in progress** (tonight/s4; the suite's `mesh.relayout` there, not merged).
- **QA, in progress** (not merged): OPFOR's `qa_checks.py` (qa/checks: a read-only QA of a finished build and its
  staging, run by `rebuild_all.py`), and the suite's `texqa` (qa/textures) and `renderqa` (qa/render).
- **Stage 5, the Pacific War separation:** steps P2-P5 of `PACIFIC_BOUNDARY_AUDIT.md` 6.4:
  - P2: cut core -> WW2;
  - P3: the WW2 scripts on `opforcore.paths`;
  - P4: the move to `pacific\`;
  - P5: Wake and the menu on the ledger.
- **Stage 6, the gap roadmap** (`PACIFIC_GAP_ANALYSIS.md` section 3): Wake complete (bots, the air raid, audio,
  loading screen, plane fixes, effects, VO events), then the other maps, then the custom map.
- **Deferred: the Onslaught loading re-apply.** `console_loading` now puts the loading movie's partition into
  startup-00 beside the description that names it (712b8f1). The four Onslaught descriptions in the installed game
  still name a partition that is only in the level / loader bundles. The fix takes effect on the next
  `console_loading --apply`, which has not been run.

## Status 2026-11-13

Playtest 2026-11-13 and its fixes (the user played the first round; the scope fix was tested unattended):
- **Kurogane** (295b7a4): BF1943's own, ported on the M151 as the Willys - DICE's campaign set piece (sp_01) idled at
  RpmMin 0, where its torque is 0, so it could not pull away. `fidelity_checks` checks every ported vehicle's torque
  at idle. Drives fine (user-confirmed in game).
- **Scoped Garand / Type 5, grey zoom:** the cause was the zoom levels' sniper multipliers on the rifles' own gun
  sway (the camera's field of view NaN; RenderDoc), not the lens or the trees. `weapons.zoom_like` gives them 1 / 1 / 0
  (`PLAIN_ZOOM`); zoom in and out checked in game. The lens is the M40-style glass part (beb4fc3;
  `attachments.GLASS_LENS` switches it off). The M24-based compiled 1p trees are back (`weapons.SCOPE_TREE_ON_M24`;
  the rifles' own, 6bf4819, showed the arms in the scope view): checked in game - the zoomed scope view shows the
  world with no arms, the unzoomed view is normal. The Type 5 shares the build and was not zoomed in game.
- **Transparent maps, stretched map edges:** the corner minimap, the pause map and the deploy map drew fully
  transparent on the WW2 levels; with the ocean extension off they were solid but their edges stretched. One cause
  (RenderDoc): the map pass is AlphaTexture (map + alpha map), and `PacificMinimap_Wake` was a Texture clone, so the
  game dropped the draw; the stretching is the map's clamped sampling past the image. `minimap_edges.py` now builds
  the entry from AlphaTexture; checked in game - all three maps solid, the sea past the edges, no stretching.
  `[debug] map_ocean` (default 1) and `map_overlay_bypass` stay as switches. `WAKE_PAUSE_MAP_EDGES_2026-11-12.md`.
- Open from the playtest: none.

Later on 2026-11-13 (the quick wins; Guadalcanal and Iwo Jima played unattended for the first time):
- **Red beech billboards (Guadalcanal, Iwo Jima):** BF1943 numbers its billboard textures (`beech_01_mesh_lod0_ss0_bb_df_0001`
  / `_bb_n_0001`); `wake_shaders.bf_role` / `donor_role` read them as unsuffixed details, so the cloned
  `Beech/Billboard_01` took BF1943's `TestNoise2` for its colour and kept Acacia's normal. Both now read `_bb_df_<n>` /
  `_bb_n_<n>` by role (`test_ww2_billboards`); the beech's own pair is staged. Checked in game: green trees where the red
  cards were.
- **Spawn names:** Guadalcanal's and Iwo Jima's places showed their keys; `names.PLACES` has BF1943's English texts
  (Allied Base, Fuel Dump, Ridge, Outpost, Village, Radio Bunker; Bunkers, Lighthouse, Fishing Village, Mount Suribachi).
  Checked in game.
- **Melee by primary** (the user's rule, `WW2_KITS.md` ruling 3): `kits.melee()`; checked in game (the M1C's knife key
  thrusts the M1 bayonet).
- **Game tips:** `ww2_gametips.py` (BF1943's per-map GameTipAssets in ww2_common), `names.TIPS`, the DLL's tips name per
  level (0x751BC2 / 0x7776EA). The log selects `Guadal_gameTips` / `Iwo_gameTips` / `Wake_gameTips`, and the texts are
  in the installed overlay. The loading screen's lower box stays empty in an offline start - as on Vietnam's own
  NAM_MP_002CQ with its stock tips (checked the same night), so the loading screen shows no tip there; the death
  screen's tip (0x751BA0) is still to be seen in play.
- **Menu music:** `ww2_menu_music.py` (BF1943's `bmus_menu_001`, `Menu/pacific_menuConfig`, the in-match pause menu's
  template on it in ww2_common's level bundle), `menu_install.py` (bundle + marker), the DLL's config name (0x75AEB2).
  The menu loads `pacific_menuConfig` (log); to be heard by the user.
- **Award stings:** `ww2_stings.py` (BF1943's four stings in ww2_common's ingame bundle, marker
  `ingame-00.fbrb.opfor-stings`), the DLL's hook on the HUD's play-by-name (0xF909C0) and its rank-up call (vtable
  0x142B774); by award kind as BF1943 (rank-ups USSting02A, dog tags USSting02B, insignia JPSting02A, pins / stars
  JPSting02B). Not yet heard in game; that slot 4 is the rank-up is inferred (logged on first use).
- Open: a raw key (`...MP_BASE_CANAL_AXIS_BASE...`, overlapping text) drawn small in the HUD's top-left corner on
  Guadalcanal and Iwo Jima (also before these changes); `shader without entry: objects/vegetation/shaders/beech/leaves_rus`
  in the install report (the beech's near leaves - to check up close); the Type 5's zoom; the music and stings to be heard.

## Status 2026-11-14 / 15

Built, installed on every WW2 map and play-tested unattended where noted. The item-by-item state is in
`PACIFIC_GAP_ANALYSIS.md` (current as of 2026-11-15); the research behind each item is in the dated
`*_2026-11-14.md` documents.
- **DMZ** (`wake_level.TEAM_AREAS`): team-restricted combat areas, each the outline with the DMZs cut out plus the
  team's own. The DMZ rings take DICE's Height 0 - BF1943's 20 held the US carrier deck out of its own area (seen in
  play, fixed, re-checked). Coral Sea: each team's soldiers on its own two hulls, the planes' area around them.
- **Repair stations** (`wake_level.repair_stations`, DLL `repair.cpp`): BF1943's RepairStationEntityData as BFBC2
  damage areas with a negative rate, started at round start with the station's team and allowed vehicles; the DLL
  filters the area test. Armed in play on Wake and Coral Sea; a vehicle healed not yet seen.
- **Air Superiority and Coral Sea**: `GameModes/AirSuperiority` (NamConquest's, ModeID airsuperiority) in the shared
  startup patch when an installed level needs it (the first install crashed at load without it, 0x74EAB3); the DLL
  treats the mode as conquest in the UI and names its browser rows. Coral Sea loads with 100 / 100 tickets.
- **Loading screens** (`ww2_loading.py`): BF1943's picture behind BFBC2's loading panel; seen on Wake.
- **Landing gear** (DLL `gear.cpp`, G key): built; the scripted take-off never got airborne, so it waits for a human
  check.
- **Voice-over** (`wake_vo.py`, DLL `voprobe.cpp`): flag losses, round won / lost per map, the multikill (3 kills in
  5 s, raised by the DLL), the Imperial Navy in Japanese, DICE's Japanese battle chatter. To be heard.
- **Crosshairs** (`ww2_crosshairs.py`): BF1943's Sherman / Corsair / Zero cannon crosshairs grafted; seen in the
  Corsair.
- **Deploy list**: each spawn named with its flag letter ("A: SOUTH BASE").
- **Coral Sea's sky** (`wake_sky.py` per level): BF1943's dome with BF1943's state; seen in game.
- **BF1943's soldiers on BF1943's shaders** (`ww2_char_shaders.py`, 2026-11-15): the six soldiers and both
  first-person arm sets, 35 entries on Dx10 / 11. The arms first drew as shards: the suite's Xenos translator set
  the address register (MAXA / MAXAS) before the co-issued half of the instruction read it (suite 7fc8903). Seen in
  game on Wake. The same fix corrects the flags and the Sherman tracks, the only other installed programs with the
  pattern (checked offline with `wake_preview`'s `WAKE_TEST_BONES` palettes). The weapons keep their shaders (the
  user).
- Open: the landing gear, healing, the VO and the third-person soldiers to check by hand; one unreproduced crash
  after a plane death on Coral Sea (0x00F30005); the air raid (next, on `ww2/air-raid`).

Status is also kept in `DEVELOPMENT_NOTES.md` section 4.

## Status 2026-11-20

No WW2 feature added since the small items of 2026-11-16 (`PACIFIC_GAP_ANALYSIS.md`, now current as of 2026-11-20,
has them). 2026-11-16 to 11-19 was speed and process, each change proven to give the same outputs: the builds on
the suite's Rust core, deterministic rebuilds (`rebuild_all`: 10,852 of 10,852 outputs identical to the oracle), the
install plan 602 -> 321 s, DbxEdit / FbrbTool in process, the suite's ruff and mypy rules. The air raid stays on
`ww2/air-raid` (not merged into `main`), on hold in the user's priority order of 2026-11-19 with the rest of the
Pacific War queue; in-game tests are paused by the user (2026-11-20), so the "Open" checks above stay open. The
custom WW2 map: the suite's map editor exports a map as a WW2 Conquest level (`DEVELOPMENT_NOTES.md` section 4, "Map
editor exports"; offline only).
