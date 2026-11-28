# Battlefield: Bad Company (Xbox 360 Gold Edition)

> Origin: project-opfor-bfbc (not a git repository; the only copy): `BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md`, sha256 a3b1bfffb546..., copied in round KB0 (2026-11-27); absolute paths rewritten to the placeholders in `docs/README.md`, the content otherwise unchanged.

> **KB1 (2026-11-28):** current as a description of BFBC1 as shipped (it makes no claims about the port). Its 25
> named ranks are BFBC1's (BF1943 has 50; contradiction S1). One point is still open: its map table (9.3) names
> `MP_Ignition_Day1` "Oasis" and `MP_Beachhead_Day1` "Harvest Day", while the porting spec and the port's
> `opfor-cli port-bfbc1 --mode oasis` (`crates/opfor-cli/src/port.rs`) call `mp_beachhead_day1` "Oasis"; settling it
> needs the level descriptions' localised names (contradiction K7). Current truth: [../../eras/bfbc1.md](../../eras/bfbc1.md).

> **KB3 (2026-11-28):** current. The open point is settled (K7, 2026-11-28): its 9.3 table is right. The BFBC1 data
> names `MP_Ignition_Day1` Oasis (`LOADING_MP_OASIS_NAME`) and `MP_Beachhead_Day1` Harvest Day
> (`LOADING_MP_HARVEST_NAME`); BFBC2 has its own version of Oasis, the level `BC1_Oasis`. The port's "Oasis" labels
> are wrong (defect B36). Current truth: [../../eras/bfbc1.md](../../eras/bfbc1.md),
> [../../issues/contradictions.md](../../issues/contradictions.md).

## Reverse-engineered software and gameplay specification

**Document version:** 1.0  
**Artifact analyzed:** `Battlefield - Bad Company (USA) (En,Fr) (Gold Edition).iso`  
**Artifact SHA-256:** `44EDF84A558BF7C2D73C6F89B7CCA2B81D1698B183798BC7A65137CFE8354FDA`  
**Analysis date:** 2026-11-23  
**Target build:** Xbox 360, North American English/French Gold Edition, one disc  
**Purpose:** Describe the observable product, gameplay rules, content, runtime architecture, data layout, interfaces, persistence, and external-service dependencies well enough to guide preservation, testing, or a clean-room reimplementation.

---

## 1. Scope, evidence, and interpretation

This is an **as-shipped behavioral specification**, not original DICE source documentation. It combines:

1. direct observations from the supplied disc;
2. configuration and Lua files recovered from the shipped `config.zz`;
3. metadata and embedded names recovered from the XEX2 executable header;
4. decoded resource-bundle indices and UI strings;
5. the official Xbox 360 game manual and EA's Frostbite documentation; and
6. clearly marked external corroboration for facts not encoded on this disc, especially post-launch content and Xbox achievements.

### 1.1 Evidence grades

| Grade | Meaning |
|---|---|
| A | Directly observed in the supplied shipped artifact. |
| B | Stated in first-party EA/Microsoft documentation. |
| C | Corroborated by a secondary catalogue or preservation source. |
| I | Inference from multiple observations; exact implementation remains unknown. |

Normative words such as **shall** describe the behavior a conforming reconstruction needs to reproduce. Exact numeric values are normative only where this document gives a direct source.

### 1.2 Important boundaries

- The disc is readable as an XGD2/XDVDFS image and contains 305 files in 89 directories. [A:S1]
- The retail executable is an encrypted/compressed Xbox 360 XEX2 image. Its clear header is inspectable, but the connected REA native provider rejected XEX2 as an unsupported binary format. Function-level decompilation was therefore not available.
- Static inspection does not prove runtime behavior. Configuration flags are treated as intended defaults, not as executed traces.
- The disc contains the launch-era eight Gold Rush multiplayer levels. Conquest and later map packs depended on post-launch delivery and are specified separately.
- EA retired the original online services on 2023-12-08. The original network mode is therefore a historical interface, not a currently usable service. [B:S9]

---

## 2. Product definition

### 2.1 Product summary

*Battlefield: Bad Company* is a first-person combined-arms action game built by DICE on the first generation of Frostbite. It has:

- a seven-mission, offline, story-driven single-player campaign;
- large outdoor combat spaces with infantry, vehicles, stationary weapons, water, foliage, and destructible structures;
- a 24-player class-based online mode;
- five multiplayer kits;
- ranked progression, unlocks, dog tags, and an in-game award system;
- English and French voice/UI resources on this North American disc; and
- Gold Edition content consisting of five early weapon unlocks and nine extra movies (one behind-the-scenes feature and eight multiplayer strategy videos). [A:S1, A:S5, B:S7]

EA describes Frostbite 1 as having been built alongside this game for large-scale multiplayer in dynamic, destructible environments. [B:S8]

### 2.2 Design pillars

1. **Battlefield freedom:** objectives permit approach by foot, vehicle, long-range fire, flanking, or direct demolition.
2. **Tactical destruction:** walls, vegetation, bridges, and cover can be damaged to create routes and sight lines.
3. **Combined arms:** infantry roles and multiple vehicle armor classes counter one another.
4. **Readable squad play:** HUD, minimap, tags, spawn-on-squad, healing, repair, spotting, and objective markers support team coordination.
5. **Character-led campaign:** a comic military-adventure tone follows four mismatched soldiers who abandon their official mission to pursue mercenary gold.

### 2.3 Supported product states

| State | Required behavior |
|---|---|
| First boot | Request or select an Xbox user profile and storage device before persistent progress is written. |
| Offline | Campaign, settings, local statistics, collectibles, and offline achievements remain usable without EA services. |
| Online (historical) | Authenticate through Xbox Live/EA, matchmake into a ranked 24-player session, synchronize progression, awards, and stats. |
| No online service | Fail gracefully, preserve offline play, and do not corrupt local save data. This is the present-day expected state. |

---

## 3. Build and platform identity

| Field | Observed value |
|---|---|
| Container | Xbox 360 XGD2 disc image with XDVDFS game partition |
| Disc bytes | 7,835,492,352 |
| XDVDFS partition offset | `0x0FD90000` |
| XDVDFS volume descriptor | `0x0FDA0000`, signature `MICROSOFT*XBOX*MEDIA` |
| Game payload bytes represented by files | 6,611,555,424 |
| Executable | `default.xex`, 13,316,096 bytes |
| Executable SHA-256 | `AE42F7CC30AB3217AF04F1C3C6A5DDB7E640D1E7DF73B32F2877905A7D4D2670` |
| XEX format | XEX2 |
| Original PE name | `Frost.Game_Xenon_Retail.exe` |
| Xbox title ID | `0x454107F9` |
| Media ID | `0x75F7BA6A` |
| Version/base version raw value | `8` / `8` |
| Disc number/count | `1` / `1` |
| Image base | `0x82000000` |
| Entry-point header value | `0x8291F8C0` |
| Default stack | 262,144 bytes |
| Default filesystem cache | 8,704 bytes |
| Network protocol/version | protocol `52`; string `V0.53.312850` |
| Network client cap | 24 |
| Voice languages on disc | English, French |
| Gold/Special Edition switch | `Client.IsSpecialEdition true` |
| Region switch | `Client.IsNorthAmerica true` |

The complete decoded values are in analysis/xex2_metadata.json (`<bfbc>/analysis/xex2_metadata.json`) and the filesystem inventory is in analysis/disc_inventory.csv (`<bfbc>/analysis/disc_inventory.csv`). [A:S1, A:S2, A:S3, A:S4]

### 3.1 Linked Xbox libraries

The clear XEX header names the following static/import libraries: `XNET`, `XONLINE`, `XMP`, `LIBCPMT`, `XAPILIB`, `XBOXKRNL`, `XAUD`, `D3DX9`, `XGRAPHC`, and `D3D9LTCG`. [A:S4]

These names establish use of Xbox networking/online APIs, the Xbox kernel and application library, Xbox audio, and the Xbox Direct3D 9 graphics toolchain. They do not by themselves identify every called API.

---

## 4. Application flow

### 4.1 Boot flow

A conforming implementation shall perform this logical sequence:

1. Initialize the platform, storage, renderer, audio, input, networking stubs, and Frostbite resource manager.
2. Load global settings, game defaults, platform settings, and any command-line/custom overrides in that order. The shipped Lua configuration explicitly follows this precedence. [A:S2]
3. Mount final resource bundles and loose streaming resources.
4. Present publisher/technology logos and the attraction/intro sequence unless movies are disabled.
5. Require or select a user profile for achievements and saves.
6. Enter the main menu.

### 4.2 Main-menu capabilities

The menu shall expose, subject to platform/service availability:

- Continue/new single-player campaign;
- mission replay after a mission has been completed;
- multiplayer quick/custom match and squad invite;
- collectibles/progress views;
- multiplayer ranks, unlocks, awards, and statistics;
- Extras/Movies, including Gold Edition strategy videos;
- gameplay, controller, audio, and display settings;
- profile/storage selection; and
- credits.

The shipped menu resources include separate root, navigation, popup, settings, loading, collectibles, awards, and text-manager assets. [A:S5]

### 4.3 Loading state

Each level has a loading presentation with:

- operation/mission name;
- descriptive text;
- map or scene image;
- contextual gameplay tips; and
- level-specific loading music.

Loading is threaded on the shipped Xbox configuration. Preloading, deferred loading, streaming audio, and on-demand bundles are separate resource paths. [A:S2]

---

## 5. Input specification

### 5.1 Soldier controls

| Action | Default Xbox 360 input |
|---|---|
| Move | Left stick |
| Sprint | Hold left-stick click |
| Look | Right stick |
| Crouch | Right-stick click |
| Fire/use selected item | Right trigger |
| Zoom/aim | Left trigger |
| Toggle weapon or cycle attachment | Right bumper |
| Toggle item | Left bumper |
| Draw/use knife | Y |
| Reload | X |
| Jump | A |
| Enter/exit/use/pick up | B |
| Multiplayer screenshot | D-pad Up |
| Pause/menu | Start |
| Multiplayer scoreboard | Back |

Soldier controls are fixed in the original product; vehicle and helicopter layouts may have alternatives. [B:S7]

### 5.2 Ground-vehicle controls

| Action | Default input |
|---|---|
| Steering | Left stick |
| View/turret | Right stick |
| Throttle | Left trigger or A |
| Brake/reverse | Left bumper or X |
| Fire | Right trigger |
| Change seat | Y |
| Exit | B |
| Tank smoke | Right bumper |
| Camera view | Right-stick click |
| Radio station | D-pad Down |

### 5.3 Helicopter controls

| Action | Default input |
|---|---|
| Pitch/yaw | Right stick |
| Roll/throttle | Left stick |
| Ascend | Left bumper |
| Descend | Left trigger |
| Fire | Right trigger |
| Change seat | Y |
| Exit | B |
| Camera view | Right-stick click |

### 5.4 Input options

The application shall support aim sensitivity, vertical-look inversion, controller vibration, and alternate vehicle/helicopter layouts. The shipped configuration defaults to pitch inversion off, aim scale `1.0`, and pad rumble on. [A:S2, B:S7]

---

## 6. HUD and feedback

### 6.1 Required soldier HUD

The HUD shall present:

- center reticle and contextual interaction prompts;
- current weapon/item and attachment state;
- magazine/reserve ammunition;
- player health;
- minimap with player, squad, objective, vehicle, support, and threat information;
- mission or match objective text;
- friendly/enemy name tags according to visibility rules;
- hit, damage, kill, award, unlock, and rank feedback;
- death/kill messages in multiplayer; and
- scoreboard when held.

The official manual explicitly identifies enemy, minimap, weapon, health, and ammunition regions. Decoded UI code also exposes health, stamina, weapon name, ammo, active/secondary objectives, team scores, VOIP channels, vehicle state, minimap objects, server messages, and death messages. [A:S6, B:S7]

### 6.2 Readability rules

- Squad members use bright-blue tags.
- Objective direction remains available through minimap markers.
- Support needs are represented by healing and repair symbols.
- Damage shall provide visual, audio, and controller-rumble feedback.
- Critical health shall be clearly distinguishable from normal combat feedback.

---

## 7. Core player simulation

### 7.1 Soldier state

The soldier state machine shall include at least:

`alive -> damaged -> critical/dead -> respawn or checkpoint restore`

Orthogonal locomotion states include idle, walk, sprint, crouch, jump/fall, swimming/wading where supported, mounted, and passenger/gunner. Prone is not part of the original control scheme.

### 7.2 Health and recovery

- Incoming weapon, explosion, collision, vehicle, fall, and out-of-bounds effects can reduce health.
- Single-player exposes a reusable auto-injector as a healing item.
- Multiplayer healing is a Support-kit responsibility using the medic kit.
- Death in campaign restores the most recent checkpoint.
- Death in multiplayer enters the deployment/respawn flow.

Exact health values, damage multipliers, invulnerability windows, and regeneration timing are not established by the available static evidence and must be measured from runtime for a frame-accurate clone.

### 7.3 Inventory and interaction

- The player has a primary firearm, its configured alternate/attachment, kit or mission items, hand grenades where assigned, and an always-available knife.
- World weapons or defeated-soldier kits can be picked up through the interaction button.
- Ammunition can be replenished from ammo crates or compatible dropped kits.
- Vehicles and stationary weapons use the same contextual interaction path.
- Campaign weapon pickups update collectible discovery when the weapon is unique and not already recorded.

### 7.4 Weapon behavior

Each firearm requires data for:

- fire mode and cyclic rate;
- projectile or hitscan behavior;
- base and range-dependent damage;
- magazine and reserve capacity;
- reload timing and animation;
- spread, recoil, zoom, and crouch modifiers;
- material penetration/destruction response;
- muzzle, tracer, impact, audio, and controller effects; and
- faction/kit/unlock availability.

The game shall permit attachment cycling on weapons such as assault rifles with grenade launchers. Focused zoom and crouching improve precision. [B:S7]

### 7.5 Destruction

The destruction system shall:

- accept damage events from explosives, projectiles, vehicles, and scripted sequences;
- apply material- and object-specific thresholds;
- remove or replace wall sections and selected structural pieces;
- fell destructible trees and vegetation;
- allow selected bridges and cover to be destroyed;
- update collision, navigation implications, particles, decals, soot, sound, and replication;
- preserve major terrain and protected structural cores needed for level completion; and
- reject destruction outside the active combat area when the corresponding server rule is disabled.

The shipped configuration enables structure and tree destruction, soot, effects, decals, water physics, and Havok-backed physics jobs. It sets `Server.AllowDestructionOutsideCombatArea false`. [A:S2]

---

## 8. Single-player campaign

### 8.1 Campaign premise and cast

The player controls Private Preston Marlowe, newly assigned to the U.S. Army's 222nd Battalion, B Company. The four-person squad is:

| Character | Function |
|---|---|
| Preston Marlowe | Player character |
| Sgt. Samuel D. Redford (“Sarge”) | Squad leader |
| Pvt. Terrence Sweetwater | Technical/communications specialist |
| Pvt. George Gordon Haggard Jr. | Explosives specialist |

The squad discovers that the Legionnaire's mercenaries are paid in gold and pursues the treasure across the conflict, eventually operating outside its orders. [B:S7]

### 8.2 Mission inventory

| # | Public mission | Internal level | Primary product function |
|---:|---|---|---|
| 1 | Welcome to Bad Company | `SP_01_GreenAcres` | Tutorialize squad movement, infantry combat, interaction, destruction, and basic vehicles. |
| 2 | Acta Non Verba | `SP_02_Traitor_of_Zabograd` | Establish the gold pursuit and broaden open-area objectives. |
| 3 | Crossing Over | `SP_03_Crossroads` | Cross the border and escalate combined-arms encounters. |
| 4 | Par for the Course | `SP_05_Par_for_the_course` | Vehicle-heavy pursuit through the palace/golf-course region. |
| 5 | Air Force One | `SP_06_Hot_Zone` | Center the mission on an attack-helicopter sequence and recovery. |
| 6 | Crash and Grab | `SP_07_POW` | Rescue/recovery operation leading toward the final pursuit. |
| 7 | Ghost Town | `SP_08_Ghost_Town` | Final urban/desert operation and confrontation over the gold. |

There is no shipped `SP_04` mission directory. The numbering gap is an internal production fact, not missing disc content. [A:S1, A:S5]

### 8.3 Mission composition

Each mission shall combine a subset of:

- free movement through a large bounded environment;
- ordered primary and optional/secondary objectives;
- squad-led dialogue and scripted scenes;
- infantry fire fights with cover and destruction;
- vehicle traversal or combat;
- stationary weapons;
- checkpoint save points;
- collectible weapon discovery; and
- gold-bar discovery after the first mission.

### 8.4 Difficulty

The user shall be able to select at least Normal and Hard, as independently tracked by the Xbox achievements. Difficulty affects combat challenge, not mission order or narrative content. The shipped configuration delegates difficulty to the UI (`Server.DifficultyMode UI`). [A:S2, C:S10]

Exact AI accuracy, damage, perception, and health scaling per difficulty remain unverified.

### 8.5 AI requirements

Enemy AI shall support:

- navigation across terrain, roads, structures, and combat spaces;
- cover selection and firing positions;
- infantry weapon roles;
- mounted/stationary weapon use;
- vehicle driving, gunnery, and target selection;
- reaction to destruction and lost cover;
- alert, search, attack, retreat/reposition, and death states; and
- regulated update throttling under load.

Friendly squad AI shall advance with mission flow, engage enemies, enter scripted vehicles/positions, and preserve required narrative characters. The disc carries separate infantry and vehicle path data for the seven campaign environments. [A:S1, A:S2]

### 8.6 Checkpoints and replay

- Autosave occurs at checkpoints and mission completion.
- Loading a campaign resumes the last valid checkpoint.
- A completed mission becomes replayable.
- Mission replay retains profile-level achievement and collectible state.
- Interrupted or failed saves shall not replace the last valid save.

These user-visible rules are documented in the official manual. [B:S7]

### 8.7 Collectibles

| Collectible | Required behavior |
|---|---|
| Unique weapons | Record the first pickup of each campaign collectible weapon; 29 are recognized by the complete campaign achievement set. |
| Gold bars | Record 30 total: none in mission 1 and five in each of missions 2–7. |

Collection progress shall persist in the user profile/save and be viewable from the menu. [A:S5, C:S10]

---

## 9. Multiplayer

### 9.1 Common match model

- Maximum network clients: 24. [A:S3, B:S7]
- Two opposing teams.
- Players choose a kit before deployment and may change it for the next spawn.
- Squads contain up to four players; the menu can invite three friends.
- A player may spawn on eligible living squad mates.
- Voice communication, team/squad channels, scoreboard, kill feed, and objective markers are supported.
- Ranked matches feed persistent rank, unlock, statistics, dog-tag, and award systems.
- Team killing is tracked for kick enforcement; the shipped threshold is six team kills with a decaying value system. [A:S3]

### 9.2 Gold Rush

Gold Rush is the launch mode and the primary multiplayer design.

#### Attackers

1. Begin with a finite reinforcement pool.
2. Destroy both gold crates in the current base.
3. Receive additional reinforcements when crates are destroyed.
4. Advance the active combat area to the next base after both crates fall.
5. Win by destroying all bases before reinforcements reach zero.

#### Defenders

1. Protect both crates at the current base.
2. Reduce attacker reinforcements through kills.
3. Fall back when both current crates are destroyed.
4. Win by exhausting attacker reinforcements before the final base is lost.

Objectives can be damaged directly and through surrounding combat/destruction. Exact crate health and reinforcement counts are level/server tunables not recovered here. [B:S7]

### 9.3 Launch Gold Rush maps

The decoded bundles establish the internal-to-public mapping below. [A:S6]

| Public operation | Internal level | Manual characterization |
|---|---|---|
| Harvest Day | `MP_Beachhead_Day1` | Vehicle and infantry; European farmland |
| Over and Out | `MP_Beachhead_Day2` | Infantry; mountainside communications station |
| Valley Run | `MP_Harbour_Day1` | Infantry; militarized Russian forest |
| Deconstruction | `MP_Harbour_Day2` | Infantry; Russian industrial zone |
| Oasis | `MP_Ignition_Day1` | Vehicle; Middle Eastern river valley and city |
| Final Ignition | `MP_Ignition_Day2` | Infantry; Middle Eastern industrial area |
| End of the Line | `MP_Monastery_Day1` | Vehicle; barren Russian landscape |
| Ascension | `MP_Monastery_Day2` | Infantry; Russian mountain village |

### 9.4 Conquest post-launch mode

Conquest is a post-launch extension rather than launch-disc content. A conforming complete historical product model should support:

- multiple capturable flags;
- team ticket pools;
- ticket drain based on flag control and player deaths;
- spawning at eligible controlled flags, home base, or squad mates; and
- victory when the opposing ticket pool reaches zero.

The eight known Conquest operations are Acta Non Verba, Ascension, Crossing Over, End of the Line, Ghost Town, Harvest Day, Oasis, and Par for the Course. Four reuse launch multiplayer spaces and four adapt campaign locations. [C:S12]

### 9.5 Multiplayer kits

| Kit | Battlefield role | Standard equipment model | Unlock item called out by manual |
|---|---|---|---|
| Assault | General-purpose infantry | Automatic rifle, rifle grenade launcher, hand grenade, knife | LIFE-2 auto-injector |
| Demolition | Close combat/anti-vehicle | Shotgun, rocket launcher, hand grenade, knife | Anti-tank mine |
| Recon | Long range/spotting | Sniper rifle, handgun, motion sensor, knife | Laser designator |
| Specialist | Close combat/sabotage | Compact automatic weapon, tracer gun, hand grenade, knife | Remote explosives/C4 |
| Support | Suppression/heal/repair | Light machine gun, medic kit, power tool, knife | Mortar strike |

Kit abilities are intentionally interdependent: tracer tags guide Demolition rockets; Support heals infantry and repairs vehicles; Recon reveals enemies; and Specialist attacks objectives/vehicles with C4. [B:S7]

### 9.6 Rank and award progression

- Rank progression contains 25 named rank levels plus the unranked/base state.
- The disc includes assets for 42 trophies, 48 patches (16 bronze, 16 silver, 16 gold), and 30 wildcards.
- Knife kills collect unique opponent dog tags.
- Rank and awards unlock weapons and presentation items.
- Gold Edition sets the five Gold weapons available without waiting for rank 25.

The award-asset counts are direct bundle observations; eligibility formulas need runtime/server data for exact reproduction. [A:S5]

---

## 10. Weapons and equipment catalogue

Names below normalize internal asset names and public HUD names. The disc contains separate faction, AI, single-player, attachment, mesh, audio, UI, and award references, so duplicate internal assets do not imply distinct player weapons. [A:S1, A:S5]

### 10.1 Firearms

| Category | Weapons |
|---|---|
| Sidearms | M9, MP-443 Grach, MP-412 REX |
| Shotguns | TOZ-194, 870 MCS, SPAS-12, NS2000/Neostead, SPAS-15, Saiga-12/S20K, USAS-12 |
| Compact/assault carbines | PP-2000, Uzi, UMP-45, XM8C, SCAR-L, 9A-91, AKS-74U, M416/HK416 |
| Assault rifles | M16A2, XM8, AEK-971, AN-94 Abakan, F2000, Steyr AUG |
| Light machine guns | XM8 LMG, MG36, MG3, M249/FN Minimi, M60, PKM, QJY-88 |
| Sniper/special rifles | VSS Vintorez, SVU, QBU-88, M24, SV-98, GOL, M95 |

### 10.2 Launchers and attachments

| Type | Items |
|---|---|
| Rifle grenade launchers | M203, GP-30, XM320, GL1 variants tied to their host rifles |
| Anti-vehicle launchers | RPG-7, Carl Gustaf/M2CG, M136 AT4 |

### 10.3 Gadgets and melee

| HUD/internal family | Function |
|---|---|
| KNIV-1 | Combat knife; instant melee attack and multiplayer dog-tag collection |
| HG-2 | Hand grenade |
| LIFE-2 | Auto-injector/personal healing |
| ATM-00 | Anti-tank mine |
| MTN-55 | Motion sensor |
| LZ-537 | Laser designator |
| DTN-4 | Remote C4 explosives/detonator |
| TRCR-357 | Tracer dart gun |
| MDK-132 | Medic kit |
| MRTR-5 | Mortar strike designator |
| PWR-200 | Repair power tool |

### 10.4 Gold Edition unlock set

The special-edition entitlement shall unlock one additional weapon per kit:

- Assault: AN-94;
- Demolition: SPAS-15;
- Recon: VSS Vintorez;
- Specialist: XM8C; and
- Support: MG3.

### 10.5 “Find All Five” set

The original product also defined five promotional unlocks: F2000, USAS-12, QBU-88, Uzi, and M60. Their historical online acquisition paths no longer function; a preservation build should expose them through an offline-safe entitlement or completion rule. [C:S12]

---

## 11. Vehicles and emplacements

### 11.1 Vehicle classes

The official gameplay model groups vehicles by survivability and role:

| Class | Function |
|---|---|
| Soft armor | Light transports, trucks, and stationary weapons |
| Light armor | Armored transports and patrol boats |
| Medium armor | Infantry fighting vehicles |
| Heavy armor | Main battle tanks |
| Attack helicopters | Light gunships |

### 11.2 Vehicle catalogue

| Category | Representative shipped vehicles |
|---|---|
| Main battle tanks | M1A2 Abrams, T-90, Black Eagle |
| IFV/anti-air | M3A3 Bradley, BMD-3, 2T Stalker, BMD-3 Bakhcha AA |
| Light/transport | Vodnik, Cobra 4WD, HMMWV, CAV, M939 truck, golf cart |
| Helicopters | Mi-28 Havoc, AH-64 Apache, Ka-52; campaign Black Hawk and Mi-24 Hind |
| Boats | Patrol Boat Light; campaign Mark V patrol boat |
| Emplacements | Heavy machine guns, automatic grenade launchers, TOW/Kornet anti-tank launchers, ZU-23-2/VADS anti-air, artillery |

### 11.3 Vehicle simulation requirements

- Vehicles have faction, seat, weapon, armor, health, collision, camera, and audio definitions.
- Seat switching shall preserve vehicle state and update the available weapon/control set.
- Tanks expose driver-controlled main fire and smoke; other seats expose mounted weapons as configured.
- Vehicles shall damage destructible objects through collision and weapons.
- Repair tools restore friendly vehicle health while in valid range.
- Tracer darts create a temporary guided-rocket lock target.
- Vehicle destruction shall produce lethal damage, wreck/debris presentation, audio, and network events.

Exact armor facings, damage values, seat layouts, and respawn timers remain content-level tunables requiring runtime measurement.

---

## 12. Audio, music, dialogue, and localization

### 12.1 Audio model

The product shall provide:

- positional weapon, impact, explosion, debris, vehicle, environment, and dialogue audio;
- streaming music and long-form audio;
- on-demand sound bundles;
- menu/UI feedback sounds;
- radio music channels in transports and trucks;
- dynamic mix behavior for critical health and combat; and
- lip synchronization for dialogue.

The configuration caps a client at 40 simultaneous sounds, enables varied voice-over, sound, lip sync, and streaming/on-demand paths. [A:S2]

### 12.2 User audio profiles

| Profile | Intended output |
|---|---|
| Home Cinema | Full dynamic range for loud playback and large speakers |
| Hi-Fi | Default/normal dynamic range for headphones or medium speakers |
| TV | Reduced dynamic range for quieter playback/small speakers |

### 12.3 Localization

- This disc shall offer English and French UI/text/voice resources.
- Subtitles are supported and enabled by the base game configuration.
- Text must be rendered through the UI text manager, not baked into logic.
- Language-specific fonts are supplied as `fonts_us` and `fonts_fr` bundles.

The build scripts mention additional production languages, but their mention does not mean this North American disc contains those resources. [A:S1, A:S2]

---

## 13. Rendering and presentation

### 13.1 Xbox render feature set

Observed configuration enables:

- V-sync;
- normal/nice shadows;
- foreground and full-screen blur;
- fades and film grain;
- decals and soot;
- effects and Havok emitters;
- terrain undergrowth and dynamic terrain masks;
- dynamic cubemap updates;
- irradiance volumes;
- water rendering/physics; and
- Xbox shader dispatch and rendering jobs.

The common tool configuration uses a 1280x720 window for development, consistent with a 720p content target, but the static evidence does not prove the exact internal render resolution or every Xbox scaler mode. [A:S2]

### 13.2 Camera and presentation

- On-foot gameplay uses a first-person camera.
- Vehicles support first/third-person or alternate camera views according to vehicle type.
- The weapon model, reticle, recoil, hit response, damage effects, HUD, and post-processing compose the player view.
- Cutscenes may be in-engine or pre-rendered `.res` movies and shall integrate with mission/checkpoint flow.

### 13.3 Movie inventory

The disc includes publisher/technology logos, attraction and intro movies, mission movies, credits, tutorials in English/French, one Gold Edition behind-the-scenes movie, and eight Gold Edition multiplayer strategy movies corresponding to the launch maps. [A:S1]

---

## 14. Persistence and platform services

### 14.1 Save model

Persistent data shall be associated with the selected Xbox user profile and storage device. It includes at least:

- campaign checkpoint and completed missions;
- selected difficulty;
- collectible weapons and gold bars;
- unlocked extras/movies;
- settings;
- achievement progress delegated to the platform; and
- historically, multiplayer rank, unlocks, awards, dog tags, and statistics.

### 14.2 Save integrity

- Use an atomic or two-phase save so interruption cannot destroy the last valid state.
- Version saved data and reject incompatible/corrupt records with a recoverable message.
- Do not require a working EA connection for campaign saves.
- Mission replay shall not regress the latest campaign progress.

### 14.3 Xbox achievements

The Xbox product defines 50 achievements totaling 1,000 Gamerscore. They cover:

- 14 mission-completion goals (Normal and Hard for seven missions);
- campaign kills, destruction, vehicles, healing, and special feats;
- 29 weapon collectibles and 30 gold bars;
- ranked-match participation and placement;
- squad spawning, dog tags, vehicle kills, ranks, awards, screenshots, and 10,002 online kills.

Because the EA service is retired, online-only achievements are no longer obtainable through the unmodified historical service path. A preservation implementation must not silently award them under the original title ID unless it reproduces the platform contract lawfully and intentionally. [B:S9, C:S10]

---

## 15. Networking and online-service architecture

### 15.1 Shipped network settings

| Setting | Value |
|---|---:|
| Network string version | `V0.53.312850` |
| Protocol version | `52` |
| Title/network ID | `4` |
| Client port | `1001` |
| Server port | `1003` |
| Maximum ghost count | `8192` |
| Maximum clients | `24` |
| Ranked default | `true` |
| Playlist default | `Default` |

These are engine/game settings, not a guarantee that public Internet traffic used these ports unchanged through Xbox Live/NAT layers. [A:S2, A:S3]

### 15.2 Logical online components

A historical implementation requires:

1. Xbox user identity and entitlement;
2. EA account/service association where required;
3. matchmaking/custom-match query;
4. squad invite and presence;
5. session establishment and migration/failure handling;
6. authoritative game-state host/server logic;
7. replicated player, vehicle, objective, projectile, and destruction state;
8. voice channels;
9. anti-abuse/team-kill enforcement;
10. ranked-stat, award, dog-tag, and unlock persistence; and
11. post-match results.

### 15.3 Replication requirements

- The authority decides damage, death, objective state, score, tickets, unlock credit, and match result.
- Clients predict local movement and vehicle response sufficiently to remain playable under latency.
- Replication prioritizes nearby players, vehicles, active objectives, and gameplay-relevant destruction.
- Late joiners receive a complete current snapshot for objectives, tickets, team assignments, destructible state required for play, and active vehicles.
- Timeouts return users to a safe menu state without losing already-committed progression.

The archive contains explicit development settings for latency, packet loss, duplication, reordering, and corruption simulation, demonstrating that adverse-network testing was part of the engine workflow. Those simulators are disabled by default. [A:S2]

### 15.4 Present-day behavior

EA's online shutdown means the original title shall be expected to fail online authentication/matchmaking while retaining offline campaign behavior. Any replacement service is a new compatibility layer and must be identified as such rather than represented as the original EA service. [B:S9]

---

## 16. Runtime architecture

### 16.1 Major subsystems

The shipped configuration and resource types establish these logical components:

| Layer | Responsibilities |
|---|---|
| Platform/bootstrap | XEX startup, memory, storage, Xbox profile, timing, input, platform APIs |
| Core/configuration | Lua startup, key/value configuration, logging, command-line overrides |
| Resource manager/VFS | XDVDFS access, FbRB bundle mounts, streaming, on-demand assets, resource identity |
| Game server simulation | Rules, AI, destruction authority, damage, objectives, spawn, persistence events |
| Game client | Input, camera, HUD, menu, local prediction, presentation, platform integration |
| Network | Sessions, ghost replication, ranking/stat-service calls, voice/presence integration |
| Physics | Havok rigid bodies, vehicle dynamics, character collision, destruction debris, water interaction |
| Animation | Soldier, weapon, vehicle, cutscene, and lip-sync animation jobs |
| Renderer | Terrain, meshes, overgrowth, shadows, water, decals, particles, post-process, UI composition |
| Audio | Streaming/on-demand waves, classification/mixing, spatial audio, UI and music |
| UI | Scaleform/SWF-style movies, text manager, menus, loading, HUD, awards, collectible views |
| AI/navigation | Infantry and vehicle path data, perception, behavior, throttling |

### 16.2 Client/server split

The configuration defines `Client` and `Server` settings even in a single executable. A clean reconstruction should preserve this logical split:

- **Server simulation:** authoritative world and rules, usable in single-player locally and multiplayer through a network host/service.
- **Client presentation:** input, camera, UI, rendering, audio, and interpolation/prediction.

This separation is supported by the shipped server scripts and standalone server configurations, although the retail Xbox disc does not expose a user-operated dedicated server. [A:S2]

### 16.3 Xbox concurrency

The Xbox configuration enables job threads 1, 2, 3, and 5 and disables 0 and 4 for the Frostbite job system. It separately enables server, animation, physics, emitter, world-render, shader-dispatch, and threaded-loading jobs. [A:S2]

A reimplementation need not preserve thread numbers, but shall preserve:

- deterministic authoritative results where gameplay requires them;
- safe lifetime/ownership of streamed resources;
- bounded frame-time work for AI, physics, animation, rendering, and destruction; and
- no data races between destruction, collision, rendering, audio, and replication.

---

## 17. Data and content architecture

### 17.1 Disc layout

| Path | Function |
|---|---|
| `default.xex` | Xbox 360 executable |
| `dist/xenon/config.zz` | ZIP archive of runtime, server, platform, pipeline, and Lua configuration |
| `dist/xenon/build_overlay-00.fbrb` | Shared build/runtime bundle |
| `dist/xenon/streaming_sounds-00.fbrb` | Large streaming-audio bundle |
| `dist/xenon/async/*` | On-demand awards, sound, cutscene, and weapon bundles |
| `dist/xenon/levels/*` | Level, terrain, UI, and localized voice bundles |
| `dist/xenon/menu/*` | Main menu, HUD, shared fonts |
| `Output/xenon/ai/levels/*/*.hpd` | Infantry/vehicle path data |
| `Output/xenon/movies/*` | Pre-rendered movies and Gold Edition extras |
| `Output/xenon/levels/*/aerialheightmap.res` | Selected aerial/terrain resources |
| `$SystemUpdate/*` | Xbox system-update payload, not game logic |

### 17.2 Resource formats

- `.fbrb` begins with `FbRB`, followed by a concatenated gzip payload.
- Decompressed bundles contain resource/path indices and serialized Frostbite assets including `.dbx` metadata and `.res` bulk resources.
- `.hpd` carries compiled AI path data.
- `.res` is a generic compiled-resource carrier used here for movies, textures, maps, waves, and height data.
- `config.zz` is an ordinary ZIP despite its custom extension.

### 17.3 Bundle mounts

The game explicitly mounts:

- `streaming_sounds` at `/sound/streaming/`;
- `async/ondemand_sounds` at `/sound/ondemand/`; and
- `async/ondemand_awards` at `/async/awards/`.

Level, menu, weapon, movie, and path resources are loaded through additional bundle or loose-file paths. [A:S2]

### 17.4 Asset counts

| Extension | Files | Primary use |
|---|---:|---|
| `.fbrb` | 258 | Frostbite bundles |
| `.res` | 31 | Movies and other compiled bulk resources |
| `.hpd` | 13 | AI navigation/path data |
| `.xex` | 1 | Executable |
| `.zz` | 1 | Configuration ZIP |
| no extension | 1 | Xbox system update payload |

---

## 18. Non-functional requirements

### 18.1 Performance

- Gameplay shall remain responsive during combined infantry, vehicle, physics, audio, particle, and destruction load.
- Expensive systems shall use bounded jobs and distance/visibility prioritization.
- Streaming shall avoid long main-thread stalls during ordinary traversal.
- Network state shall prioritize gameplay relevance over cosmetic debris.
- V-sync is enabled in the shipped Xbox configuration.

The original frame-rate target is commonly reported as 30 fps, but the provided static files do not encode a definitive cap. Treat exact pacing, resolution, and worst-case budgets as runtime-verification items.

### 18.2 Reliability

- Campaign must remain playable without network availability.
- Save operations must be power-loss tolerant.
- Missing/corrupt optional movies shall not invalidate campaign progress.
- Match/session failure must return to a recoverable menu.
- Resource decompression and deserialization must validate bounds and reject malformed data.

### 18.3 Accessibility and user options

The original product supports subtitles, sound dynamic-range profiles, aim sensitivity, vertical inversion, controller vibration, brightness/display adjustment through settings UI, and alternate vehicle controls. A preservation/remaster implementation should additionally support remapping, caption scaling, color alternatives, and modern safe-area configuration, clearly marked as extensions.

### 18.4 Security and trust boundaries

- Treat disc assets as trusted only after container/path/bounds validation.
- Treat online identity, ranked results, and unlock grants as authority-controlled.
- Do not let clients authoritatively report kills, awards, objective destruction, or rank.
- Validate all serialized bundle offsets, decompressed sizes, save records, and network messages.

---

## 19. Acceptance criteria for a conforming reconstruction

### 19.1 Minimum offline conformance

1. Boot to a functional menu with profile and settings persistence.
2. Support all seven missions in order with checkpoints and replay.
3. Implement first-person infantry controls, weapons, gadgets, knife, pickups, health, and auto-injector.
4. Implement friendly/enemy AI, infantry and vehicle navigation, scripted objectives, and dialogue flow.
5. Implement driveable/gunnable land, sea, and air vehicles required by campaign progression.
6. Implement gameplay-relevant destruction of walls, vegetation, selected bridges/cover, and vehicle collision with structures.
7. Track 29 collectible weapons and 30 gold bars.
8. Render the required HUD, minimap, prompts, subtitles, and loading screens.
9. Support English and French resources for this SKU.
10. Complete the campaign without any EA online dependency.

### 19.2 Historical multiplayer conformance

1. Host and join a 24-client match.
2. Implement four-person squads and spawn-on-squad.
3. Implement all five kits and their cooperative gadgets.
4. Complete a Gold Rush round as either team on all eight launch maps.
5. Correctly transition bases, objectives, combat boundaries, reinforcements, and win/loss states.
6. Synchronize soldiers, vehicles, objectives, damage, and gameplay-relevant destruction.
7. Record ranks, weapon unlocks, dog tags, awards, and match statistics.
8. Handle disconnect, timeout, full session, and service-unavailable states without save corruption.

### 19.3 Full lifecycle conformance

In addition to the above, implement the Conquest update, its eight maps, post-launch entitlements, and the final historical award/unlock catalogue. These features shall be versioned separately from the launch Gold Edition disc baseline.

---

## 20. Residual unknowns and required runtime probes

The following are intentionally not fabricated:

- exact weapon damage, spread, recoil, magazine, and reload tables;
- exact soldier health, armor, movement speeds, jump physics, and damage falloff;
- exact vehicle health, armor facings, acceleration, steering, and weapon values;
- AI perception, accuracy, reaction, and difficulty-scaling constants;
- Gold Rush reinforcement counts, crate health, spawn delays, and per-map combat-area timing;
- Conquest ticket counts and flag-capture rates by playlist version;
- exact renderer resolution, frame cap, anti-aliasing mode, and per-level performance budgets;
- wire protocol, packet schemas, encryption/authentication, NAT behavior, and host migration;
- complete save-file schema and platform stat-service calls;
- every DBX field and the binary layout of `.res` and `.hpd`; and
- post-launch executable/title-update differences.

Closing these gaps requires controlled runtime capture on compatible hardware/emulation, a legally obtained decrypted executable for function-level analysis, and preserved title updates/DLC. Measurements should be recorded per build and never generalized across versions without comparison.

---

## 21. Evidence index

### Local shipped-artifact evidence

- **S1 — Disc inventory:** analysis/disc_inventory.csv (`<bfbc>/analysis/disc_inventory.csv`) and analysis/disc_inventory.json (`<bfbc>/analysis/disc_inventory.json`)
- **S2 — Frostbite/game configuration:** analysis/extracted/config/Game.cfg (`<bfbc>/analysis/extracted/config/Game.cfg`), analysis/extracted/config/Scripts/Game/Configure.lua (`<bfbc>/analysis/extracted/config/Scripts/Game/Configure.lua`), and analysis/extracted/config/Scripts/Game/Settings.lua (`<bfbc>/analysis/extracted/config/Scripts/Game/Settings.lua`)
- **S3 — Network/game settings:** analysis/extracted/config/GameSettings.cfg (`<bfbc>/analysis/extracted/config/GameSettings.cfg`)
- **S4 — XEX2 metadata:** analysis/xex2_metadata.json (`<bfbc>/analysis/xex2_metadata.json`) and analysis/xex_strings.tsv (`<bfbc>/analysis/xex_strings.tsv`)
- **S5 — Decoded main-menu/resource strings:** analysis/mainmenu_strings.tsv (`<bfbc>/analysis/mainmenu_strings.tsv`)
- **S6 — Decoded multiplayer-bundle strings:** analysis/fbrb_decompressed_strings.tsv (`<bfbc>/analysis/fbrb_decompressed_strings.tsv`)

### External documentation

- **S7 — Official Xbox 360 manual:** [Microsoft-hosted Battlefield: Bad Company manual](https://nxeassets.xbox.com/shaxam/0201/20/b2/20b26088-3535-4e99-8adc-26c786705c0d.PDF)
- **S8 — Engine provenance:** [EA Frostbite — The Engine](https://www.ea.com/frostbite/engine?isLocalized=true)
- **S9 — Service lifecycle:** [EA Online Services Shutdown — A–H](https://www.ea.com/legal/service-updates/a-h)
- **S10 — Xbox achievement catalogue:** [Exophase — Battlefield: Bad Company achievements](https://www.exophase.com/game/battlefield-bad-co-xbox-360/achievements/)
- **S11 — Historical Frostbite presentation:** [EA/DICE GDC presentation referencing Bad Company and Frostbite 1](https://media.contentapi.ea.com/content/dam/eacom/frostbite/files/gdc11-lightingyouupinbattlefield3.pdf)
- **S12 — Post-launch/content corroboration:** [Battlefield Wiki — Battlefield: Bad Company](https://battlefield.fandom.com/wiki/Battlefield:_Bad_Company)

---

## 22. Reproducibility tools produced during analysis

- tools/xdvdfs_inventory.py (`<bfbc>/tools/xdvdfs_inventory.py`) reads the XDVDFS tree, hashes/extracts selected files, and emits CSV/JSON inventories.
- tools/xex2_metadata.py (`<bfbc>/tools/xex2_metadata.py`) parses non-secret XEX2 header metadata.
- tools/fbrb_decompress.py (`<bfbc>/tools/fbrb_decompress.py`) validates the `FbRB` marker and decompresses the concatenated gzip payload.
- tools/binary_strings.py (`<bfbc>/tools/binary_strings.py`) extracts offset-tagged ASCII and UTF-16 strings for evidence review.

All four tools are read-only with respect to the source ISO. Extraction outputs are written under `analysis/`.
