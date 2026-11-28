# Pacific War coverage gaps: Battlefield 1943 vs OPFOR's port (current as of 2026-11-20)

> Origin: project-opfor-bfbc2 `research/PACIFIC_GAP_ANALYSIS.md`, last changed in commit b869f4a 2026-11-20, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current as of 2026-11-20, and no row has moved since: the Pacific War queue has been on hold since 2026-11-19, and in-game tests have been paused since 2026-11-20. Later changes outside its rows:
> - the pipeline moved onto the suite's Rust (OR1 to OR15; `install_index.pkl` retired in OR2);
> - WW2-ORC1 regenerated the oracles: 7,945 rebuild files and 21,149 install files (2026-11-23);
> - battlefield-opfor's host carries the WW2 mechanics and the air raid's class registration (HK0, 2026-11-27).
>
> Current truth, summarised: [the Pacific War era article](../../eras/bf1943-pacific-war.md).

First written 2026-11-09. Updated 2026-11-13, 2026-11-14, 2026-11-15, 2026-11-16 and 2026-11-20 (status only: no
row changed): each row says what is true now, with the date of the change. The change log at the end lists what
moved in each update.

This report covers coverage only, not conversion fidelity. Other audits cover:
- template substitutions and dangling references;
- shaders and audio against DICE;
- weapons and animations against DICE;
- props, terrain, sky and Havok, field by field.

These were known on 2026-11-09 and have not been re-checked since:
- the Sherman fires with the Humvee horn;
- the Sherman, Zero and Corsair have no engine sounds;
- the Willys has no horn or radio.

## Evidence

**BF1943 source:** `operation-rising-sun\work\contentresearch\`, the verified inventory of the same extraction that `bf1943import.default_source()` reads:
- `partitions.json` (6,542 partitions in 85 bundles)
- `instances.json`
- `level-content.json`

**OPFOR build:** `work\ww2` (Wake in `wake\`, the other maps in `guadal_canal\`, `iwo_jima_s\`, `coral_sea\` and their
`_objects` / `_fx` folders), the install staging `work\ww2\install\`, `install_index.pkl` (149,964 stock entry names).

**Game copy (read-only):** `Package\levels\*`, `Output\win32\ai\levels`, and a string search of `BFBC2Game.exe`.

**Play-tests:** the unattended runs of 2026-11-13 / 14 / 15 (`research\WW2_*_2026-11-14.md` and the change log below).

**Air raid:** the `ww2/air-raid` branch (worktree `<rounds>/airraid/project-opfor-bfbc2`), specified in that branch's
`research\AIR_RAID_SPEC.md`. Nothing of it is on main yet.

**Status key:**

| Status | Meaning |
|---|---|
| PORTED | BF1943's own data, converted. DICE's own BFBC2 copy of the same asset also counts. |
| STAND-IN | A BFBC2 or Vietnam asset (or OPFOR's own) used instead. |
| PARTIAL | Some of it is there; the row says what's missing. |
| MISSING | Not there. |
| N/A | Xbox-only or BF1943-only, with no BFBC2 meaning. |
| (user) | A ruling of the user's recorded in `research\` or in memory. |
| to check | Built and installed, not yet seen working in game. |

## Counts (147 items)

| Category | Ported | Stand-in | Partial | Missing | N/A |
|---|---|---|---|---|---|
| Maps and level content | 11 | 1 | 4 | 0 | 2 |
| Vehicles | 8 | 1 | 6 | 1 | 0 |
| Stationary weapons | 2 | 1 | 0 | 0 | 1 |
| Handheld weapons | 15 | 6 | 2 | 0 | 1 |
| Kits and factions | 4 | 5 | 0 | 0 | 0 |
| Gameplay systems | 9 | 3 | 1 | 0 | 2 |
| UI and HUD | 6 | 4 | 1 | 0 | 1 |
| Audio | 8 | 1 | 1 | 0 | 1 |
| Effects | 7 | 0 | 1 | 0 | 0 |
| Objects | 6 | 1 | 1 | 0 | 1 |
| Destruction | 3 | 1 | 0 | 0 | 0 |
| Animations | 1 | 2 | 1 | 0 | 0 |
| Localization | 2 | 0 | 1 | 0 | 1 |
| Unlocks and awards | 0 | 0 | 0 | 1 | 1 |
| AI and bots | 3 | 0 | 0 | 4 | 0 |
| **Total (2026-11-15)** | **85** | **26** | **19** | **6** | **11** |
| Total (2026-11-09) | 48 | 34 | 31 | 25 | 9 |

## 1. Inventory and status

### 1.1 Maps

BF1943 ships 5 levels, each with one mode and one layer. There are no other BF1943 levels in the data.

| Level | Mode | Capture points | Soldier / alternate spawns | Vehicle spawners | Other |
|---|---|---|---|---|---|
| Wake | Conquest | 7 (5 flags + 2 carrier bases) | 7 / 32 | 44 (incl. bunker) | 2 DMZ, 3 repair stations, hot zone, 2 carriers |
| Guadalcanal | Conquest | 7 | 7 / 29 | 31 (incl. bunker) | 2 DMZ, 5 repair stations; no carriers, LCVPs or window MGs |
| Iwo Jima | Conquest | 7 | 7 / 32 | 39 (bunker, 6 window mounts, 8 LCVPs) | 2 DMZ, 4 repair stations, 2 carriers |
| Coral Sea | Air Superiority | 6 | 4 / 18 | 16 live (4 Corsair, 4 Zero, 8 Bofors) + 16 dead | 8 DMZ, 8 repair stations, 4 carriers |
| Tutorial | SP training | 10 | 8 | 41 (mostly event-driven, plus the Kord) | 11 objectives, 25 tooltips, 3 kit pickups |

| # | Item | Status | Evidence / what's missing |
|---|---|---|---|
| M1 | Wake level | PARTIAL | Installed and played. Missing: the air raid (G3, on its branch) and bots (G1) |
| M2 | Wake capture points and flags | PORTED | Flag meshes ported at install; the deploy list names each spawn with its flag letter ("A: SOUTH BASE", 2026-11-14) |
| M3 | Wake soldier spawns, alternate spawns, squads | PORTED | Same counts as BF1943 |
| M4 | Wake vehicle spawners | PORTED | 43 of 44 on main; the bunker's spawner is on the air-raid branch |
| M5 | Wake combat area | STAND-IN (user) | BF1943's outline, team-restricted since the DMZ (M6), with BF1943's out-of-bounds shelling since 2026-11-15 (S10). BF1943's ceiling (`Height` 1300 m / `SurroundingHeight`; BFBC2's class lacks both) carried as every outline point's Height since 2026-11-15 (wake_level.ceilings; the reading as a ceiling is inferred), to check in game |
| M6 | DMZ, every map | PORTED (2026-11-14) | `TEAM_AREAS` on: each team's area is the outline with every DMZ cut out plus its own; the enemy base is out of bounds (planes exempt). The rings have DICE's Height 0 (BF1943's 20 held the US carrier deck out of its own area). Coral Sea: each team's soldiers on its own two hulls. Checked in game on Wake |
| M7 | Wake hot zone | N/A (user) | Outlines kept in `hotzones.json` for bots |
| M8 | Ticket counters | PORTED | |
| M9 | Minimaps | PORTED | Vignette fixed. The "9 pruned minimap objects" are one editor placeholder for the minimap bake, absent from DICE's maps too (2026-11-14) |
| M10 | Loading screens, every map | PORTED (2026-11-14) | BFBC2's loader with BF1943's picture: the description's Name is the map's key (`WAKE_ISLAND_S_NAME`), so it loads `Awards/images/loadingScreens/<level>` - BF1943's `load_image_*` at 1280 x 720 (ww2_loading.py). Seen in game on Wake |
| M11 | Game tips, every map | PORTED (2026-11-13) | BF1943's per-map tips, adapted (no tutorial, no "Battlefield 1943"), selected per level by the DLL |
| M12 | Clouds, fog, flies | PORTED | Plus the user's mist, surf and bombardment on Wake; Iwo Jima's `clouds_02`, Guadalcanal's / Iwo Jima's `fog_large`, Coral Sea's `clouds_03` |
| M13 | Wake position light (`effect_poslight_big`) | PORTED (2026-11-14) | Ported and wired (the airfield tower light); the bunker's light on the air-raid branch uses it too |
| M14 | Terrain, water, weather, sky | PORTED | Every map's sky dome drawn with BF1943's own translated program and state (wake_sky: Wake, Coral Sea seen in game; Guadalcanal and Iwo Jima built 2026-11-15, to check) |
| M15 | Guadalcanal | PARTIAL | Built, installed, played (2026-11-13). Missing as on Wake: the air raid (its bunker) and bots |
| M16 | Iwo Jima | PARTIAL | Built, installed, played (2026-11-13). Missing as on Wake: the air raid (its bunker), bots, water navigation for bots |
| M17 | Coral Sea | PARTIAL | Installed 2026-11-14 as Air Superiority; loads, 100 / 100 tickets, carrier repair pads armed, Corsair flown. Missing: bots and plane AI (G1, G2), without which it has no bot play |
| M18 | Tutorial | N/A (user, 2026-11-15) | Left out of Pacific War completely |

**Navmeshes and bots are part of every WW2 map's milestone** (the user, 2026-11-13). Each map - Wake, Guadalcanal,
Iwo Jima, Coral Sea and the custom WW2 map - is complete only with its navmesh (NavKit path data, water navigation
where the map needs it) and bot support (AI layer, bot runtime); the user develops both alongside the map port. See
G1 and section 1.15.

### 1.2 Vehicles

| # | Item | Status | Evidence / what's missing |
|---|---|---|---|
| V1 | Willys (360° gunner, wreck) | PORTED (2026-11-15), to hear | Horn as the M151's Horn weapon on the driver's fire, sounding BF1943's horn; radio and engine present |
| V2 | Kurogane | PORTED | From BF1943's own data since 2026-11-13 (the install had taken DICE's campaign set piece) |
| V3 | Sherman (cannon, coax, US cockpit, tracks, wreck) | PORTED (2026-11-15), to hear | Horn on H (DLL horn.cpp; BF1943's own horn input has no BFBC2 action); engine and BF1943's 75 mm cannon sound present. The tracks' skinning fixed 2026-11-15 |
| V4 | Chi-Ha | PORTED (2026-11-15), to hear | BF1943's own vehicle and cannon firing on DICE's copies: engine set, BF1943's 75 mm report and shell, MG traverse; horn on H; DICE's Name kept for its HUD icon |
| V5 | Corsair (guns, bombs, player pilot) | PARTIAL | BF1943's low-health warning ported (2026-11-15); engine present. Landing gear built (S11, to check); repair pads (S5); propeller spray and plane-start effects ported (2026-11-14) |
| V6 | Zero | PARTIAL | As the Corsair; its wing-loss effects ported (D4) |
| V7 | LCVP (2 gunners, cradle, wreck) | PORTED (2026-11-15) | Launches on the driver's throttle as in BF1943 (BF1943's event raised from the boat's spawner by the DLL; seen in game on Iwo Jima's carrier). Horn as the Willys'. Spray and streak effects ported (2026-11-14) |
| V8 | B-25 | PARTIAL | Raid bomber on the air-raid branch (BF1943's bomb firing, cockpit, engine sounds); not on main |
| V9 | Ki-21 | PARTIAL | As the B-25 |
| V10 | Air-raid cockpit | PARTIAL | On the air-raid branch |
| V11 | Air-raid bunkers (Wake, Guadalcanal, Iwo Jima) and the mechanic | PARTIAL | Wake's bunker ported on the air-raid branch; BF1943's `TeamVehicleProjectileEntityData` registered and run by the DLL there. Not on main, never run in game; Guadalcanal's and Iwo Jima's bunkers not started (G3) |
| V12 | Carriers | PORTED | |
| V13 | Parachute | STAND-IN (equivalent) | BFBC2's soldier parachute data |
| V14 | `gen_bomb` | PORTED | BFBC2's own copy |
| V15 | Vehicle `AIData` | PARTIAL | Present, but no vehicle AI behaviour |
| V16 | Car horn, part scores | MISSING | No BFBC2 classes. The raid planes' ScorePart is registered by the air-raid branch's DLL |

### 1.3 Stationary weapons

BF1943 has no coastal guns.

| # | Item | Status | Evidence |
|---|---|---|---|
| T1 | Bofors | PORTED | BF1943's flak data on DICE's model |
| T2 | .30 cal tripod | PORTED | |
| T3 | .30 cal window mount | STAND-IN | BFBC2's `30cal_window` |
| T4 | Kord | N/A | A BFBC2 leftover used only in the tutorial |

### 1.4 Handheld weapons

**Ported (15):**
- DICE's BFBC2 copies: M1 Garand, Mk 2, Thompson, M1911, Type 5, Type 97, Nambu Type 100, Nambu pistol, Shin Gunto (repainted).
- Garand bayonet melee (BF1943's animations).
- US bazooka.
- Both wrenches.
- Springfield (scoped).
- k98 (scoped).

The weapons keep the shaders they draw with today, DICE's (the user, 2026-11-15): BF1943's weapons have other
animation trees and models, and some cannot aim down the sights. The US bazooka's rendering (BF1943's mask paint)
is on hold for the user's decision.

**Stand-in (6), all from the user's kit plan and rulings:**

| BF1943 item | Stand-in |
|---|---|
| M7 rifle grenade | Modelled M7 / M1A2 |
| US explosive pack | Vietnam's TNT |
| Type 5 bayonet | Type 30 (free model) |
| Type 5 rifle grenade | Type 2 cup |
| Japanese bazooka | BFBC2's 1-LOD `m18_jap` |
| Japanese explosive pack | TNT |

**Partial (2):**
- The US long knife: in the kits since 2026-11-13 for US primaries without a bayonet rifle (the user's melee rule).
  Kept partial for the US kits' Ka-Bar where BF1943 had none.
- Projectiles: the out-of-bounds artillery round is ported (S10, 2026-11-15); the raid's bombs are on the air-raid branch.

**N/A (1):** the M95, which BF1943 never used.

### 1.5 Kits and factions

- **Ported (5):**
  - BF1943's kit bags as the death drop (2026-11-16, kitbags.py): the side's bag with the class symbol, 45 s,
    automatic ammo pickup; the kits had kept Vietnam's dropped weapon. Whether BFBC2 draws a pickup mesh (DICE
    never sets one) is to check in game.
  - The faction names, and the VO persons `Beach_US` / `Beach_JP`.
  - BF1943's six third-person soldiers (soldiers.py, kits.py), drawn with BF1943's own translated shaders on Dx10 / 11
    since 2026-11-15 (ww2_char_shaders.py, 35 entries; offline skinning matches DICE's).
  - BF1943's first-person arms, the same way; seen in game 2026-11-15 (Wake: the Garand and the TNT detonator).
- **Stand-in (5):**
  - The 3-kit rules: the user chose 4 classes per side.
  - The faces: DICE's kits name `Characters/InfluenceMaps/EyePose`, which no game ships (79 DICE kits dangle;
    BF1943 has none); ours name DICE's `Eyes` map instead (kits.py eye_map_ref, 2026-11-12).
  - Soldier sounds: DICE's Vietnam soldier sound with BF1943's sprint sound (2026-11-16); BF1943's ClothesSound
    stays null as in every BFBC2 soldier sound (the footsteps already play those waves).
  - Health and regeneration (equivalent).

### 1.6 Gameplay systems

| # | Item | Status | Evidence |
|---|---|---|---|
| S1 | Conquest | STAND-IN | Vietnam's `namconquest` |
| S2 | Air Superiority | STAND-IN (as S1), installed 2026-11-14 | OPFOR's `GameModes/AirSuperiority` (NamConquest's, ModeID airsuperiority, matchmaking CONQUEST); the DLL reads it as conquest in the UI and names its browser rows. Coral Sea loads in it. Capture from the air: to check |
| S3 | Vehicle spawning | PORTED | |
| S4 | Air raid | PARTIAL | On the air-raid branch (G3); not on main |
| S5 | Repair stations | PORTED (2026-11-14), healing to check | BFBC2's DamageAreaTriggerEntityData with a negative rate; the DLL's repair.cpp keeps each station's team and allowed vehicles. Rate: RepairValue read as % of a 500-point zone per second (inferred). Armed at round start in game (Wake, Coral Sea); a vehicle healed not yet seen. No rearm needed: BF1943's plane weapons are unlimited |
| S6 | Carriers and LCVP launch | PORTED (2026-11-15) | The LCVP launches on the throttle (V7), seen in game |
| S7 | Airfields | PORTED | |
| S8 | DMZ | PORTED (2026-11-14) | As M6 |
| S9 | Hot-zone HUD | N/A | |
| S10 | Out-of-bounds artillery | PORTED (2026-11-15, user), seen in game (Coral Sea: the shell lands at the countdown's end) | BF1943's aoo_projectile (its trail, BF1943's shell mesh and fly-by sound - DICE's same-named copies) as every map's DeserterProjectile; its explosion is DICE's own conversion of BF1943's artillery_shell (same guids and damage, DICE's impulse units and detonation effect) |
| S11 | Landing gear | PORTED (2026-11-14), to check | The gear parts read EiaDynamicGadget2, which the DLL's gear.cpp holds while the pilot's toggle (G) is latched; BF1943's pitch / roll / speed limits, and its 60 m height limit since 2026-11-15 (a downward cast on the server thread; terrain and objects, not the sea surface). The scripted take-off never got airborne: a human check |
| S12 | Parachute | STAND-IN | |
| S13 | End-of-round poses | PORTED | The class is in the exe |
| S14 | Live session, rich presence, trial validator, collectibles | N/A | |
| S15 | Licence items on WW2 maps | PORTED / done (user) | |

### 1.7 UI and HUD

| # | Item | Status | Evidence |
|---|---|---|---|
| U1 | HUD | STAND-IN | Vietnam's, with Pacific War team names; the conquest flag markers as DICE's (2026-11-14) |
| U2 | Crosshairs | PORTED (2026-11-14) | Every hand-held weapon resolves; BF1943's Sherman_cannon / P40_warhawk_us / P40_warhawk_jp grafted into ww2_common's hud_crosshair (ww2_crosshairs.py). Seen in the Corsair |
| U3 | Minimap | PORTED | |
| U4 | Minimap icons | PARTIAL | BFBC2's per-type icons; BF1943's bomber and bunker frames on the air-raid branch |
| U5 | Kill feed and vehicle icons | PORTED | BF1943's own vehicle pictures (2026-11-12); weapon icons OPFOR-made |
| U6 | Scoreboard / end of round | STAND-IN | |
| U7 | Deploy-screen kit pictures | STAND-IN | `KIT_*_NAM` |
| U8 | Loadout pictures | PORTED (OPFOR-made) | |
| U9 | Main menu | STAND-IN (user's design) | |
| U10 | Loading screens | PORTED (2026-11-14) | As M10 |
| U11 | Game tips | PORTED (2026-11-13) | As M11 |
| U12 | Fonts, ESRB and trial screens | N/A | |

### 1.8 Audio

| # | Item | Status | Evidence |
|---|---|---|---|
| A1 | Menu music (`bmus_menu_001`) | PORTED (2026-11-13) | Main menu in Pacific War and the in-match pause menu on WW2 levels |
| A2 | Japanese loading loop | PORTED | |
| A3 | US / JP stings | PORTED (2026-11-13) | Award jingles: rank-ups, dog tags, insignia, pins / stars on WW2 levels (DLL) |
| A4 | Jeep radio | PORTED | The Willys' and Kurogane's radios present (WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15) |
| A5 | Credits | N/A | |
| A6 | Multiplayer VO | PORTED (2026-11-14), to hear | Every event the exe raises that BF1943 voices: captures, flag losses (`ETLostCapturePoint`), tickets, kills, spotting, entering; the round won / lost lines per map (the IJN's in Japanese); the multikill on ETGold raised by the DLL (3 kills in 5 s); the IJN's 40 shared lines in Japanese only; DICE's Japanese battle chatter (`VO_SP_JP_Generic`). Tutorial lines left out (the user). US battle chatter: the user's decision pending |
| A7 | Ambience | PORTED | Wake 22 partitions; the install refuses a Wake build without them (check_ambience, 2026-11-14) |
| A8 | Impact and footstep sounds | PORTED | 22 partitions |
| A9 | Vehicle sounds | PORTED (2026-11-15), to hear | Every gap of WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15 built: horns (jeeps / LCVP on fire, tanks on H), BF1943's Chi-Ha engine set, the planes' warning, BF1943's .30 cal report; the bombers' on the air-raid branch. None heard by a person yet |
| A10 | Weapon sounds | PARTIAL | Re-checked 2026-11-15: the K98, Springfield and wrench fire with BF1943's sounds. The Garand, Thompson, M1911, Type 5 and Type 100 keep DICE's own campaign recordings (no `bsfx` wave under them), the Nambu pistol the MP412's, both bazookas the Carl Gustaf's, the rifle grenades DICE's Garand launcher; BF1943 has its own firefx for each. Reloads have no separate sounds in either game. Swapping to BF1943's: the user's call |
| A11 | UI sounds | STAND-IN | BF1943's six front-end waves (`bsfx_ui_febackwards`, `feforward`, `fescroll`, `fetick`, `logos`, `popup`) are not ported; the menus play DICE's `bc2_menu_*`. How BFBC2's menus choose UI sounds is not decoded (no menu partition names a sound) |

### 1.9 Effects

"BFBC2" means BFBC2 ships an effect of the same name. Re-checked 2026-11-14
(`research\WW2_EFFECTS_EDGEMODELS_MINIMAP_PLAN_2026-11-14.md`).

| # | BF1943 group | Status | What is left |
|---|---|---|---|
| E1 | Impacts (37) | PORTED | |
| E2 | Destruction (58) | PORTED | 6 of the 7 BF1943-only ported and wired; `woodensplinter` is orphaned by the warehouse twin |
| E3 | Detonations (7) | PORTED | `artydetonation`, `gasexplosion` l / m ported; detonation s / m DICE-replaced |
| E4 | Gameplay (8) | PORTED | `poslight_big`, `fog_large`, `clouds_02`, `clouds_03` (Coral Sea) ported |
| E5 | Vehicles (16) | PORTED | Propeller spray, chassis / wheel tarmac ported; the track tarmac smoke is not referenced (DICE's same-role smoke plays) |
| E6 | Weapons (28) | PARTIAL | 9 ported, the rest DICE-replaced or tutorial-only; `air_raid_warningsound` on the air-raid branch |
| E7 | fx (26) | PORTED | Plane-start exhaust, LCVP spray and streaks ported |
| E8 | Fire / smoke (2) | PORTED | `smokepillarsoft`: DICE's same-name version |

### 1.10 Objects

| # | Item | Status | Evidence |
|---|---|---|---|
| O1 | Wake's 70 object blueprints | PORTED | 39 ported, 6 twins, 25 BFBC2 same-name; none left |
| O2 | Guadalcanal | PORTED | Watchtower, razorwire, bamboo, `palm_plant`, beech (`guadal_canal_objects`) |
| O3 | Iwo Jima | PORTED | Lighthouse, the trench set, trench wall, bamboo, `palm_plant` (`iwo_jima_s_objects`) |
| O4 | Coral Sea | PORTED | Stonebridge, `palm_plant`, beech (`coral_sea_objects`) |
| O5 | Tutorial | N/A (user, 2026-11-15) | The tutorial is left out |
| O6 | Undergrowth | STAND-IN | DICE's grass and fern |
| O7 | Sky domes | PORTED (2026-11-15) | Every map's (M14). BF1943 does have Guadalcanal's / Iwo Jima's shader entries (Skydome_guadal / Skydome_Iwo; this row said otherwise until 2026-11-15) |
| O8 | Radar dish, material masks | PORTED | |
| O9 | Textures and shader entries | PORTED (re-checked 2026-11-16) | Textures found nowhere: 62 -> 0 on all four levels. No drawn surface shader lacks an entry: the rest are BF1943's per-level variant sets no placement selects. Fixed: Coral Sea's beech trunk (tree mesh sets were never re-donored for their layouts), a stray staged rowing boat; QA checks every level and only drawn sets |

### 1.11 Destruction

| # | Item | Status | Evidence |
|---|---|---|---|
| D1 | Twinned buildings | STAND-IN (user) | BFBC2 destruction |
| D2 | Ported BF1943 buildings | PORTED (2026-11-14) | `beachhouse_t02`'s edge models resolve |
| D3 | Debris mesh particles | PORTED (2026-11-14) | The 28 `debrishavok` emitters keep BF1943's mesh and physics and collide as DICE's |
| D4 | Plane wing loss | PORTED (2026-11-14) | Both the Corsair's and the Zero's |

### 1.12 Animations

| # | Item | Status | Evidence |
|---|---|---|---|
| N1 | Soldier base sets | STAND-IN (equivalent) | BFBC2's |
| N2 | Weapon animations | PARTIAL | Varies per weapon (weapons audit) |
| N3 | Vehicle seat animations | PORTED / equivalent | |
| N4 | Faces | STAND-IN | |

### 1.13 Localization

| # | Item | Status | Evidence |
|---|---|---|---|
| L1 | Weapon and vehicle names | PORTED (OPFOR texts) | English in all languages |
| L2 | Team names, places, capture messages | PORTED (OPFOR texts) | Every installed map's places; Coral Sea's Air Superiority messages (2026-11-14) |
| L3 | BF1943's own strings | PARTIAL | The game tips, the four AIRRAID texts (air-raid branch); the description and award texts are unused |
| L4 | Non-English VO | N/A | The install is English only (the IJN speaks Japanese, A6) |

### 1.14 Unlocks and awards

| # | Item | Status | Evidence |
|---|---|---|---|
| R1 | Weapon unlocks | N/A | BF1943 has none |
| R2 | BF1943 awards and achievements | MISSING | |

### 1.15 AI and bots

| # | Item | Status | Evidence |
|---|---|---|---|
| B1 | Path data, every WW2 map | MISSING; none to port | BF1943 ships none (its multiplayer is human-only). NavKit generates every map's, as for BFBC2's stock multiplayer maps. The user's work |
| B2 | AI layer, every WW2 map | MISSING | `HasAI` / `HasFlyingAI` false, no AI spawners or orders. Needed as `STOCK_MP_AI_PLAN.md` section 2 |
| B3 | Capture and spawn data for bots | PORTED | Plus `hotzones.json` |
| B4 | Bot loadouts | PORTED | `kits.py` defaults and the donors' AI firing data |
| B5 | Vehicle and plane AI | MISSING (project-wide) | |
| B6 | Water navigation | MISSING | |
| B7 | Japanese call-outs | PORTED (2026-11-14) | As A6 |

## 2. Gaps: effort, dependencies, risks, and what they block

Effort: S = hours to a day; M = days; L = a week or more, or unknown engine work.

**Open:**

| Gap | Effort | Dependencies | Risks | Blocks |
|---|---|---|---|---|
| G1 Bots on every map (B1, B2, B6) | L | NavKit prepare / sample (launches the game) and build; navwater; stockmp adapted to a non-stock level; the DLL's bot runtime. The user's work | Large sampling box; water | Every map's milestone |
| G2 Vehicle and plane AI (B5) | L | OPFOR goal 4; exe research | BFBC2 has no fixed-wing basis | Coral Sea's bot play entirely |
| G3 Air raid (S4, V8-V11, E6, U4, A9) | M-L, **in progress** | The air-raid branch: merge main; the DLL's auto-fire (5 s after entry), release / exit hooks, radar dish, bomb-sight HUD, ScorePart scoring; the test install; Guadalcanal's and Iwo Jima's bunkers | Never run in game; a level holding BF1943's class loads only with the DLL | Wake, Guadalcanal, Iwo Jima |
| G15 Awards (R2) | M-L | WW2_AWARDS_COMPARISON_2026-11-15.md: AI kills score in the round (2026-11-15; BFBC2's career save drops them), so a DLL award engine with its own career with BF1943's rules on Pacific War maps; the user's calls in its 6.3 | | No |
| G20 Vehicle sounds (A9, V1, V3-V7) | **built 2026-11-15**, to hear | WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md: horns (a driver horn weapon as DICE's M151; tanks need the DLL), BF1943's Chi-Ha, the planes' warning, the .30 cal report | Horns are held in BF1943, fired once in BFBC2 | No |
| G22 Dx9 shader port | L (24-35 days); **deferred** (the user, 2026-11-15) | WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md: SM3 output, a Dx9 preview tool, then content step by step; the user's calls D1-D3 | 33 patches over 16 samplers; one shadow cascade on Dx9 | Dx9 players only |
| G23 Bazooka rendering | S-M | The user's choice among the five options (on hold) | | No |

**Done since 2026-11-09:** G4 Air Superiority (2026-11-14), G5 repair stations (2026-11-14), G6 loading screens
(2026-11-14), G7 landing gear (2026-11-14), G8 DMZ (2026-11-14), G9 menu music and stings (2026-11-13), G10 VO
events and Japanese call-outs (2026-11-14), G11 effects (2026-11-14), G12 BF1943 soldier models with their own
shaders (2026-11-15), G13 long knife (2026-11-13), G14 game tips (2026-11-13), G16 minimap objects and crosshairs
(2026-11-14), G17 edge models (2026-11-14), G19 Guadalcanal / Iwo Jima domes (2026-11-15, to check), G21 LCVP on the
throttle (2026-11-15, to check), the out-of-bounds shelling (S10, 2026-11-15, to check). G18 (the tutorial): left
out by the user's ruling (2026-11-15).

**Built, waiting for a human check in game:** the landing gear (G key), a vehicle healed at a repair station, the
VO lines (round won / lost, multikill, the IJN in Japanese), capture from the air on Coral Sea, the third-person
soldiers, a waving flag and a moving Sherman (2026-11-15's translator fix).

**Open faults:**
- One crash after a plane death on Coral Sea (0x00F30005, render path, 2026-11-14); not reproduced. Since
  2026-11-15 the crash log records the stack's return addresses (and jumps outside the image), so a recurrence
  names its caller.
- The stray "Windows cannot find OPFOR BFBC2.exe" dialog: the test harness's launch command (`cmd //c start` from
  Git Bash), not the launcher - launching through PowerShell's Start-Process shows none (2026-11-15).

## 3. Roadmap

1. **The air raid (G3), next when the Pacific War work resumes** (on hold in the user's priority order of 2026-11-19,
   the suite's `ROADMAP.md`; the branch `ww2/air-raid` is not merged into `main`): Wake first, as the user ruled -
   exact BF1943 fidelity (`AIR_RAID_SPEC.md`), then Guadalcanal's and Iwo Jima's bunkers.
2. **The human checks** listed above, and the user's pending rulings (US battle chatter, the bazooka). The
   out-of-bounds artillery is ruled and ported, its ceiling too (2026-11-15).
3. **Bots and navmeshes (G1)**, every map; then vehicle and plane AI (G2), which Coral Sea needs for bot play.
4. **Dx9 shader port (G22)** - deferred by the user (2026-11-15); planned in WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md.
5. Smaller items: vehicle sounds (G20).
6. Awards (G15), approved 2026-11-15: a separate Pacific War career, BF1943's ranks, its Xbox achievements as
   trophies, an OPFOR stars system, content-gated awards shown. AI kills already score in the round. The tutorial is
   out.

### 3.1 The custom WW2 map

- The kit, vehicle and weapon set is already built and installed through Wake.
- It needs a full map editor (the user's ruling of 2026-11-05: no Aurora reuse until then) and the per-level pipeline
  (`ww2_level_build.py`, `ww2_level_install.py`). Since 2026-11-19 the suite's map editor exports a map as a WW2
  Conquest level (its canary: Aurora with the WW2 kits, a radar bunker and a Kurogane spawner placed from
  Guadalcanal's bundle), installed by `src\tools\mapedit\mapedit_install.py`: built and checked offline, not yet
  tested in game (`DEVELOPMENT_NOTES.md` section 4, "Map editor exports").
- It inherits G1, G3 and G5: its milestone includes its navmesh and bot support, which the user develops for it as well.
- Destroyer fire support still needs a design. The Type 92 is shelved; the BAR and Type 99 are experimental.

## 4. Not determined

- Whether BFBC2 draws a kit bag's mesh (UseWeaponMesh false: no DICE kit does it).
- Whether a point's Height works as the combat area's ceiling (inferred; S10, M5).

Settled since 2026-11-09: the crosshair names (U2), how plane bombs reload (unlimited, as BF1943's), the campaign
soldiers (BF1943's own now, G12), the debris mesh particles (D3), the 9 pruned minimap objects (M9); 2026-11-15/16: the planes' and the gear's
height limits, the kit-bag drops, O9, whether stockmp can author a WW2 level's AI layer (its core can, in memory;
the end-to-end run needs path data, WW2 kits and an install inside the WW2 build - planning, not started).

## Change log

**2026-11-20 (status only)**
- No row changed. The air raid is on hold with the rest of the Pacific War queue (the user's priority order of
  2026-11-19); in-game tests are paused by the user (2026-11-20), so the rows waiting on a human or in-game check
  stay as they are. The 2026-11-15 entry's "`ww2/air-raid` merged with main" means main was merged into the branch;
  the branch is not merged into `main`.
- The custom WW2 map (3.1): the suite's map editor can now export a map as a WW2 Conquest level, installed by
  `mapedit_install.py` (offline only so far).

**2026-11-16 (small items)**
- The gear's 60 m height limit (a downward cast on the server thread); the crash log records the stack's callers.
- BF1943's combat-area ceiling on every outline point; the kit bags; the soldiers' sprint sound; sound fields
  BF1943 lacks set as DICE's conversions have them (duplicate-spawn frames by SkipDuplicateSpawns).
- O9 re-checked and closed (Coral Sea's beech trunk fixed); the faces row corrected (our kits name DICE's Eyes map).
- Sounds re-checked: A10 (hand-held weapons on DICE's recordings: the user's call) and A11 (BF1943's six UI waves
  not ported; how BFBC2's menus pick UI sounds not decoded).

**2026-11-15 (QA)**
- The QA sweep's open items closed (research\QA_SWEEP_2026-11-14.md, "Closed 2026-11-15"): one install write path,
  the clean-rebuild install trap, a fingerprint of the plan's own code, DLL markers and tips gate, smaller checks.
- The spectate cameras stop and are disabled when a team wins, as on DICE's levels; the Pacific menu config names its
  assets as DICE's configs do. The Coral Sea crash after a plane death is still not reproduced.
- `ww2/air-raid` merged with main; its DLL gate now guards every install path.

**2026-11-15 (later)**
- Vehicle sounds built (horns, BF1943's Chi-Ha, the planes' warning, the .30 cal report); the LCVP throttle release
  and the out-of-bounds shelling seen in game; the DLL's vehicle read fixed (ClientPlayer+0xC68).
- The tutorial left out by the user's ruling (M18, O5, G18 -> N/A).
- Guadalcanal's and Iwo Jima's sky domes built (BF1943's own entries; O7 had wrongly said BF1943 has none).
- BF1943's out-of-bounds shelling ported (S10); the LCVP launches on the throttle (DLL boatrelease.cpp; V7, S6).
- Vehicle sounds re-audited (WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15): engines and radios present (A4 closed); horns,
  the Chi-Ha's engine set (V4 reopened), the planes' warning and the .30 cal report missing.
- Plans: awards (WW2_AWARDS_COMPARISON_2026-11-15), the Dx9 port (WW2_DX9_SHADER_PORT_PLAN_2026-11-15).

**2026-11-15**
- BF1943's soldiers and first-person arms on BF1943's own shaders (Dx10 / 11). The arms' shards were the suite
  translator's address-register timing (MAXA / MAXAS set a0 before the co-issued half read it; suite 7fc8903).
- The same fix corrects the flags (both) and the Sherman tracks: the only other installed translated programs with
  the pattern (27 of BF1943's 1,398 programs have it; the radar dish, carriers, buildings, terrain, water and sky do
  not). Checked offline with a per-bone test palette (`WAKE_TEST_BONES`): the old translation tore the tracks and
  spiked the flags' corners, the new one deforms smoothly.
- The weapons keep their current shaders (the user); the bazooka on hold.
- Rows re-checked: objects on Guadalcanal / Iwo Jima / Coral Sea (O2-O4), effects (E1-E8), destruction (D2-D4),
  Coral Sea's clouds.

**2026-11-14**
- Built and installed: the DMZ, repair stations, loading screens, landing gear, Air Superiority and Coral Sea, the
  deploy list's flag letters, the VO events (flag losses, round won / lost, multikill, the IJN in Japanese, DICE's
  Japanese chatter), BF1943's three crosshairs, Coral Sea's sky dome.
- Play-tested unattended: Wake (loading picture, flag letters, repair stations armed, the US spawn inside its area
  after the DMZ height fix), Coral Sea (loads as Air Superiority, the Corsair's grafted gunsight, the sky).
- Found out of date and corrected: the effects rows, edge models, the minimap objects.

**2026-11-13**
- Guadalcanal and Iwo Jima built, installed and played; Coral Sea built. Menu music, stings, game tips, the long
  knife, the Kurogane from BF1943's data.

Research behind the rows: `research\README.md` lists every dated WW2 investigation.
