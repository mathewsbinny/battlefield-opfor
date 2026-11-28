# Awards: Battlefield 1943 vs BFBC2 and the Vietnam DLC (2026-11-15)

> Origin: project-opfor-bfbc2 `research/WW2_AWARDS_COMPARISON_2026-11-15.md`, last changed in commit 231a240 2026-11-16, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

Research only. Nothing was installed, committed or launched. Scope: what each game's data defines as awards (kinds,
counts, criteria, where they are shown, how they persist), what OPFOR has today, and a recommended way to bring
awards back offline.

Legend used below: **[V]** checked in data, the exe or the log during this research. **[I]** inferred, not checked.

## 0. Sources and method

- **BF1943:** the user's extraction (`bf1943import.Source(default_source())` = `operation-rising-sun\work\extracted\
  dist\xenon`), converted with `attachments.dbx.to_xml`. English texts: `operation-rising-sun\work\contentresearch\
  loc-english.json` (BF1943's `build_overlay-00.fbrb`, 1,614 entries keyed by hash), looked up with the BFBC2 key hash
  (`bc2loc.khash`: h = h * 33 + byte from 0xFFFFFFFF; the same hash works for BF1943). Award textures:
  `contentresearch\entries.json` (bundle listing).
- **BFBC2:** the game copy, read only. `Package\async\startup-00.fbrb` holds the patched (Vietnam-era) award data and
  takes precedence over the older copy in `Dist\win32\async\startup-00.fbrb`. The Package copy of
  `Persistence/MP_Awards` matches its `.opfor-orig` backup, so OPFOR has not changed it [V]. English texts:
  `bc2loc.load('english')` (the overlay; 7,346 entries).
- **Exe:** string presence in `game\BFBC2Game.exe`. **Log:** `game\logs\opfor.log` (unattended test rounds up to
  2026-11-15 02:39).
- The BF1943 XEX pseudocode (`operation-rising-sun\work\xex-analysis\decompiled\`, 33,232 files) has no symbol or
  award names. It was not used. How BF1943's own code grants awards is **not** researched here.
- Scratch scripts and full dumps (not in the repo): `<temp>\awards_research\`.
  - `tree1943.txt`: BF1943's award tree.
  - `flatpkg.txt` / `flatbc2.txt`: every BFBC2 award with its criteria (patched / Dist).
  - `x1943\`, `xbc2\`, `xpkg\`: the XML.

## 1. Battlefield 1943's award system (its data)

### 1.1 Partitions

| Partition | Content |
|---|---|
| `persistence/mp_awards` | `AwardDataTree` "Persistence/MP_Awards". It has 74 `AwardData` (60 awards and 14 group nodes) and 79 `CriteriaData`, plus 38 stat-event `Scales` and `GlobalScaleFactor` 3 |
| `awards/pointsystemparams` | Points per event, 50 `RankLevelData` (60 in the file, 50 referenced) and 3 `DogTagData` |
| `awards/awardgrid` | `AwardGridAsset`: an 8 x 6 grid holding the 48 visible awards |
| `persistence/mp_achievements` | 71 `AchievementData` |
| `persistence/mp_template` | 432 persistent values (the stats) |
| `awards/beachweapons`, `beachvehicles`, `beachplayerkits`, `beachlevels`, `victorycategories`, `sidecategories`, `difficultycategories`, `levelcategories` | The stat categories the criteria point at |
| `async/ondemand_awards-00.fbrb` | 105 Xenon textures: 24 `postcards/`, 24 `stamps/`, 50 `ranks/` (r001-r050), `dt1-3` (dog tags), and `popup_rank`, `popup_vet`, `popup_eloup`, `popup_elodn`. `bf1943import.Source` does not index this bundle; it lists only `awards/images/ranks/r001-r025` from elsewhere |
| `sound/beach_music/bmus_{us,jp}sting02{a,b}_wave` | The four award stings |

The award texts are in BF1943's loc as `AWARD_POST_*_NAME` / `_REQ` and `AWARD_STAMP_*_NAME` / `_REQ` [V].

`awards/levelcategories` still lists Bad Company 1's SP and MP levels (Harvest Day, Oasis, ...). BF1943's own maps are
in `awards/beachlevels`: Wake, Guadalcanal, Iwo Jima, Coral Sea and the tutorial [V].

### 1.2 Award kinds and counts [V]

| Kind (BF1943 name) | `Group` / `Repeat` | Count | Criteria scope | Score | Sound |
|---|---|---|---|---|---|
| **Postcards** (once-only) | `AwardGroup_PatchShield` / `OnceGlobally` | 24 visible | 22 career (`GLOBAL_AllTimeTotal`), 2 in a round (`IAR_InARound`): The Best, Goodbye Blue Sky | 0 | `JPSting02A` (12 of them; the 12 `op*` ones use `USSting02A`) |
| **Stamps** (repeatable) | `AwardGroup_Trophy` / `Unlimited` | 24 visible | All in a round (`IAR`) | 10-50 (bonus bucket) | `JPSting02B` |
| **Hidden achievement trackers** | `Achievement`, `Visible` false | 12 (`ac2`-`ac12`, `pq3`, `p6`) | Mixed | 0 | none |
| **Ranks** | `RankLevelData` | 50 | Career score | - | `USSting02A`, VO `ETRank1`-`ETRank21`, then `ETReceivedNewOrder` |
| **Dog tags** | `DogTagData` | 3 tiers | Melee kill ("DOG TAG TAKEN!", 3 pts) | - | `USSting02B` |
| **Xbox achievements** | `MP_Achievements` | 12 MP entries linked to the hidden trackers; 59 leftover BC1 single-player entries | - | - | - |

There are no weapon stars, insignia, unlocks or pins in BF1943's sense of BFBC2.

Note on the stings: `src\dll\gamemode_rules.h` assumes postcards use `JPSting02A`. That holds only for half of them.
The 12 "old_achievements" postcards (`op1`-`op12`) name `USSting02A`, the same sting as the rank-up [V].

### 1.3 Postcards (24) [V]

| Code | Name | Requirement (BF1943's text) | Criteria (data) |
|---|---|---|---|
| p5 | THE BEST | Get the highest score in a match | FirstPosition >= 1, in a round |
| p7 | TRULY ELITE | Get ten thousand kills | KillOf >= 10000 |
| p1 | MASTER BLASTER | 50 kills with grenades, rifle grenades or explosives | KillWith Explosives >= 50 |
| p3 | RIFLEMAN | 50 kills with a semi-automatic rifle | KillWith Rifle (Garand, Type5) >= 50 |
| p2 | INFANTRYMAN | 50 kills with a submachine gun | KillWith SMG (Thompson, Nambu100) >= 50 |
| p4 | SNIPER! | 50 kills with a scoped rifle | KillWith Sniper (m1903, K98) >= 50 |
| p12 | WHEELMAN | 50 kills each using any vehicle | KillOf In All-vehicles >= 50 |
| p11 | FIGHTER ACE | 50 kills using fighter planes | KillOf In Planes (Corsair, Zero) >= 50 |
| p22 | GOODBYE BLUE SKY | Launch an air raid killing at least one enemy | KillOf In Bombers (bombraid, bombraid2, 500lb) >= 1, in a round |
| p10 | LIFER | Reach top rank | RankUp >= 50 |
| pq2 | SQUAD AVENGER | Avenge 100 squad members | SquadAvenger >= 100 |
| pq4 | SQUAD ASSISTER | 100 squad assists | SquadAssist >= 100 |
| op1 | ATTACKER | Capture 30 flags | CaptureCapturePoint >= 30 |
| op2 | BEST SQUAD | Best squad three times on each map | BestSquad_On Wake / Iwo / Guadal >= 3 each |
| op3 | DEFENDER | Defend 20 flags | DefensiveKill >= 20 |
| op4 | MASTER OF YOUR DOMAIN | 17 kills playing as each class | KillWith As Assault / Support / Specialist >= 17 each |
| op5 | MELEE MAN | 20 melee kills | KillWith melee (wrenches, bayonets, Shingunto, Knife) >= 20 |
| op6 | MILK RUN | Fly a plane for 20 minutes | SecondsIn Planes >= 1200 |
| op7 | MOTORMAN | 25 kills each with a car, tank and plane | KillOf In Air / Tanks / Jeep >= 25 each |
| op88 | PARACHUTIST | Use the parachute twice | SecondsIn Parachute >= 20 |
| op9 | THE PACIFIC CAMPAIGN | Win twice on every map as any team | Outcome Win On Guadal / Iwo / Wake >= 2 each |
| op10 | TOUR OF DUTY I | Play 50 matches | Outcome >= 50 |
| op11 | TOUR OF DUTY II | Play 130 matches | Outcome >= 130 |
| op12 | VETERAN | Capture 50 enemy flags | CaptureCapturePoint >= 50 |

The text of `op7` ("TWENTY FIVE KILLS EACH WITH A CAR, TANK AND PLANE") matches its data. The "Air" category also
holds the bombers and the parachute.

### 1.4 Stamps (24, repeatable, all in a round) [V]

| Code | Name | Criterion | Score |
|---|---|---|---|
| s3 | KNIFE EFFICIENCY | 4 melee kills | 20 |
| s2 | EXPLOSIVES EFFICIENCY | 4 kills, grenades / explosives | 20 |
| s1 | ANTI TANK EFFICIENCY | 4 kills, anti-tank (M18 US / JAP) | 20 |
| s6 | RIFLE GRENADE EFFICIENCY | 4 kills, rifle grenades | 25 |
| s4 | PISTOL EFFICIENCY | 4 kills, pistols (m1911, Nambu) | 25 |
| s5 | RIFLE EFFICIENCY | 4 kills, rifles | 20 |
| s7 | SMG EFFICIENCY | 4 kills, SMGs | 20 |
| s8 | SNIPER EFFICIENCY | 4 kills, scoped rifles | 20 |
| s24 | VEHICLE DESTROYER | 6 vehicles destroyed (CleanDestroy) | 30 |
| s22 | FIGHTER EFFICIENCY | 5 kills, fighter | 20 |
| s17 | AIR DEFENSE EFFICIENCY | 2 kills in AA (Bofors) | 20 |
| s20 | CAR EFFICIENCY | 4 kills, car (Willys, Kurogane) | 20 |
| s23 | TANK EFFICIENCY | 4 kills, tank (Sherman, Chi-Ha) | 20 |
| s18 | BOAT EFFICIENCY | 2 kills in the LCVP | 20 |
| s21 | HMG EFFICIENCY | 4 kills, stationary HMG | 20 |
| s19 | BOMBING EFFICIENCY | 4 kills with bombing raids | 25 |
| s11 | DEFENDER EFFICIENCY | 5 defensive kills | 20 |
| s10 | ATTACKER EFFICIENCY | 5 flag captures | 20 |
| s16 | VEHICLE ASSIST EFFICIENCY | 5 vehicle kill assists | 20 |
| s9 | AIR SUPERIORITY | Shoot down 3 bombers | 20 |
| s13 | LEATHERNECK | 20 kills | 50 |
| sq1 | BEST SQUAD | Best squad of the round | 20 |
| sq85 | TEAMPLAYER | 10 squad assists | 10 |
| sq564 | SQUAD EXCELLENCE | "Each squad member gets any one stamp and ten kills" | 50 |

For `sq564`, the data holds only SquadAssist >= 1 and KillOf >= 10. The squad-wide part of the text is not in the
criteria [V]; it may be in BF1943's code [I].

### 1.5 Ranks and dog tags [V]

- **50 ranks**, from RANK_NAME_01 "PRIVATE BRONZE" (50 points) to RANK_NAME_50 "GENERAL OF THE ARMY" (160,000).
  RANK_NAME_00 "RECRUIT" is the starting rank.
  - Each grade has bronze, silver and gold steps (Private ... Brigadier General), then General and General of the Army.
  - Thresholds: 50, 125, 250, 450, 700, 1000, 1350, 1600, 2000, 2500, 3000, 3500, 4000, 4500, 5000, 5800, 6500, 7300,
    8500, 9500, 10500, 11500, 12500, 13500, 14500, 15500, 16500, 17500, 18500, 20000, 22000, 24000, 26000, 28000,
    30000, 35000, 40000, 45000, 50000, 55000, 60000, 65000, 70000, 75000, 80000, 90000, 100000, 120000, 140000,
    160000.
  - `UnlockCredits` is 7 on rank 13 and 0 on all others. This is a leftover; BF1943 has no unlocks.
- **Points** (`PointSystemParams`; a different layout from BFBC2's):
  - kill 10, headshot +5, melee kill 3 ("DOG TAG TAKEN!")
  - flag capture 30, capture assist 10, objective destroyed 30
  - kill assist 3 (squad 5), avenger 5, savior 5, defensive / offensive kill bonus 3
  - repair team vehicle 10 (squad 15), vehicle / driver assists 5 (squad 10), tagged kill assist 10
  - penalties: team kill -15, suicide -10, team damage -10
- **Dog tags:** bronze, silver and gold, at `Rank` 0, 10 and 20 (`Awards/images/DT1-3`, sting `USSting02B`).
  - Stats `dogt`, `udogt` (unique), `dogr`.
  - BFBC2's tiers start at ranks 0, 21 and 41.
  - That the tier follows the victim's rank is [I] (it is what BFBC2 does).

### 1.6 Where BF1943 shows them [V: movie strings and loc; layout I]

- **In the round:**
  - `menu/hud_root_cq` has the award popup: event `uAward` with `awardName`, `awardRank`, `awardImage`,
    `awardSound`, `GoldAward`, `winAward`, `gotAward`.
  - `hud_popups` / `igm_mp_cq` have `popupRankup`.
  - The melee kill shows "DOG TAG TAKEN!" as a point event.
- **End of round:** `igm_mp_cq` ("END OF ROUND!") shows the score, kills, deaths, flags captured, "Rank progress score
  gained this round" (`EOR_MP_RANKPROGRESS`) and rank images `rank_01`-`rank_50`. No award list was found in its
  strings.
- **Main menu:** `main_nav` has "STATS & AWARDS" with tabs POSTCARDS / STAMPS / INSIGNIA (= ranks) / DOG TAGS ("TOTAL
  DOG TAGS TAKEN", `dogtagsRecievedTimes`). The 8 x 6 `awardGrid` matches `awards/awardgrid`:
  - rows 0-2: the 24 postcards
  - rows 3-5: the 24 stamps
- **Persistence:** the same scheme as BFBC2. Each award has `<code>_00` / `<code>_01` values, and each criterion a
  counter `c_<code>_<X>_<Y>_<stat>_g` (e.g. `c_op1___ccp_g`, `c_ac2_win_wake_out_g`). In BF1943 these lived on EA's
  servers.

## 2. BFBC2's award system and the Vietnam DLC's additions

### 2.1 Partitions [V]

`Package\async\startup-00.fbrb` holds:
- `Persistence/MP_Awards` (451 top-level awards)
- `MP_Template` (2,066 persistent values, 245 `UnlockToken`)
- `Ons_Awards` / `Ons_Template` (Onslaught)
- `MP_Achievements`, `Awards/ModCategories`, `WeaponCategories`, `DifficultyCategories`

`Dist\win32\async\startup-00.fbrb` holds `Awards/PointSystemParams` and the other category trees. The main menu has its
own copies in `menu\main\mainmenu-00.fbrb` (Package and Dist).

Award textures:
- `Dist\win32\async\ondemand_awards-00.fbrb`: 889 entries (pins, insignias, stars, ranks, weapons, levels, ...)
- `Package\async\ondemand_awards-00.fbrb`: the Vietnam images, the SPECACT pins / insignias, and OPFOR's own WW2
  loading screens and weapon pictures

Sounds: `Sound/UI/Award_Trophies_01_Wave` (pins, stars), `Award_Unlock_Separate_01_Wave` (insignia, rank-ups),
`Award_DogTag_01_Wave`.

### 2.2 Kinds and counts (patched data) [V]

| Kind | `Group` / `Repeat` | Count | Criteria | Score |
|---|---|---|---|---|
| **Pins** | `Pin` / `Unlimited` | 48 = 40 stock (p01-p40) + 8 SPECACT (dp01-dp08, licences ka/ke/km/kr) | In a round (`IAR`); p13 / p14 and dp05-08 in a life (`IAS_InASpawn`, kill streaks) | 100 or 200 |
| **Insignias** | `Insignia` / `OnceGlobally` | 54 = 50 stock (i01-i50) + 4 SPECACT (di01-di04) | Career; 11 of them are meta-insignias by `Dependencies` (all pins, all bronze stars, 10 silver, 5 gold, 2 platinum ...) | 5000 or 10000 |
| **Stars** | `Star` | 300 = 75 items x bronze / silver / gold / platinum | Career kills with the item, e.g. C4 10 / 25 / 50 / 500, Garand-class 25 / 50 / 100 / 1000; platinum repeats up to 9 times (`Limited`, `MaxRepetitions` 9) | 500 / 1000 / 5000 / 10000 |
| **Trophies / achievements** | `Achievement`, hidden | 44, including 20 TA31-TA50, 4 SPECACT DLC TA, 10 Vietnam TA, `ut` (unlock token) and helper nodes | Mixed | 0 |
| **Onslaught** | `Ons_Awards` | 8 (ota01-ota08: each map "conquered" / "veteran" by difficulty) | Level completed at difficulty | 0 |
| **Ranks** | `PointSystemParams.Ranks` | 50, from 6,500 (P_RANK_NAME_01) to 5,400,000 (P_RANK_NAME_50); 22 carry an `Unlock` | Career score (sum of `sc_*`) | - |
| **Dog tags** | `DogTagData` | 3 tiers at ranks 0 / 21 / 41 | Knife kill | - |

The Dist copy, from before Vietnam, has 244 stars and 34 achievements [V].

### 2.3 What Vietnam added [V]

- **56 weapon stars:** 14 weapons x 4 tiers. The weapons are AK-47, M14, M16A1, M21, M2, M40, M60, MAC-10, PPSh, RPK,
  SVD, TT-33, Uzi and XM22 (codes `br|si|go|pl<weapon>v`).
- **10 hidden Vietnam trophies** (vta01-vta10, licence `nam`). Examples: a win on every Vietnam map, silver / gold stars
  on all Vietnam weapons, 50 Huey kills, destroy a Hanoi Hannah speaker (`StatEvent_SpeakerDestroyed`), 20
  flamethrower kills, best squad on Operation Hastings.
- The images in `Package\async\ondemand_awards-00.fbrb` and the `nam_vomp_*_rank_up` VO lines.
- No new pins, insignias, ranks or dog tags.

### 2.4 Where BFBC2 shows them [V: movie and exe strings, DEVELOPMENT_NOTES 4]

- **In the round:**
  - The HUD's `uAward` event (`hudlayer_shared`). The DLL's rank-up wrapper sits on its rank call 0x73EB90 (vtable
    0x142B774).
  - The sound plays by name through 0xF909C0.
- **End of round:**
  - `Menu/eor` (`levels\mp_common\loader-00.fbrb`): `getRoundAwards`, `animateAwards` (up to 9 award slots),
    `animateRank`, rank progress, `MENU_EOR_UNLOCKS`, `dogtag_large`.
  - The exe has `roundAwards` and `latestAward`.
- **Main menu:**
  - My Stats > Awards (`mp_awards`: `awardGrid`, `awardGridHeaders`, `awardDetails$`)
  - My Stats > Dog Tags (`mp_dog_tags`: `requestDogTags`, `dogTagList`, `dogTagTotal`, `dogTagUnique`)
  - Weapons & Gadgets proficiency stars (`weaponProficiency$`)

### 2.5 What the BFBC2 client can still do offline

- **[V] The definitions load offline.** `0x94FA20` loads `Persistence/MP_Awards` (DEVELOPMENT_NOTES 4).
- **[V] The menu's award list does not.** The menu reads the award list `UiManager+0xC3D58` and the stats copy
  `UiManager+0xC38D4`. Both are created only by EA's stats download (`0x9644A0`), so both are absent offline.
  - That is why `stats_screens.cpp` leaves the Awards and Dog Tags tabs and the award fields of `weaponProficiency$`
    alone.
  - Recreating the EA stats copy was rejected earlier (2026-10-26): several engine paths treat a non-null `+0xC38D4`
    as "stats downloaded".
- **[V] Offline scoring.** The game's "under 4 players: no scoring / stats" rule is patched out
  (`patches.cpp` PatchOfflineScoring, 5 sites, `[patches] offline_scoring=1`; logged 272 times).
  - Scoring runs through the game-event dispatcher 0x870070 -> player killed 0x86DC90 -> kill scoring 0x86C070 ->
    score award 0x86BE20, whose entry +0 is the `P_POINT_` key.
  - The stats object of the local player is filled from and saved to `game\stats.txt` at round end (persistence.cpp).
    Award counters would land there with no extra work, because every non-zero stat is saved.
- **[V] No award has been seen offline yet.**
  - `opfor.log` holds 180 round saves, every one "score 0, rank -1".
  - It has 5 sessions with the stings on, and not one `award sting:` or "HUD rank call" line.
  - The current `stats.txt` has deaths but no kills.
  - So in unattended rounds the local player either earned nothing or nothing was credited. Kills of AI soldiers
    scoring nothing is still the open `killprobe.cpp` question.
- **[I] The server-side evaluator.** Whether BFBC2's in-process award evaluator (the code that tests `CriteriaData`
  against the stats object and grants an award) runs offline is unknown. Its entry is not identified.

## 3. Side by side

| | BF1943 | BFBC2 (patched) | Vietnam DLC (inside BFBC2) |
|---|---|---|---|
| Repeatable in-round awards | 24 stamps (in a round, 10-50 pts) | 48 pins (in a round or in a life, 100-200 pts) | none new |
| Once-only awards | 24 postcards (mostly career, 2 in a round) | 54 insignias (career, 11 meta) | none new |
| Weapon / vehicle mastery | none | 300 stars, 4 tiers, platinum x9 | +56 stars (14 weapons) |
| Hidden achievements | 12 trackers + 12 Xbox achievements | 34-44 trophies (TA*) + 8 Onslaught | +10 (vta, licence `nam`) |
| Ranks | 50, 50 -> 160,000 pts, no unlocks | 50, 6,500 -> 5,400,000 pts, 22 unlocks | Rank-up VO only |
| Dog tags | 3 tiers (rank 0 / 10 / 20), melee | 3 tiers (rank 0 / 21 / 41), knife | same |
| Point scale | kill 10, capture 30 | kill 50 (KillScore), revive 50, squad revive 80 ... | same |
| Criteria types | `GLOBAL_AllTimeTotal`, `IAR_InARound` | + `IAS_InASpawn` (exe also `IAD_InADeathStreak`, `IfNotTrue`) | same |
| In-round display | `uAward` popup + sting, rank-up popup | `uAward` popup + Award_* sound, rank-up | same |
| End of round | Rank progress, scoreboard | Round awards (up to 9), rank, unlocks, dog tag | same |
| Menu | STATS & AWARDS: 8 x 6 grid, insignia (ranks), dog tags | My Stats: Awards grid, Dog Tags; W&G stars | same |
| Persistence then | EA servers | EA servers | EA servers |
| Persistence offline (OPFOR) | n/a | Ranks / unlocks / kit scores in `stats.txt`; awards and dog tags none | same |

### 3.1 How closely the two systems are related [V]

- Both games use the same data types: `AwardDataTree`, `AwardData`, `CriteriaData`, `StatsCategoryData`,
  `DogTagData`.
- `Awards/PointSystemParams` has the same partition and instance GUIDs in both games (5724DE91 / 1C63D854), and the
  three `DogTagData` share their GUIDs. BFBC2's award data descends from BF1943's.
- **Differences BFBC2 adds:**
  - `AwardData`: `License`, `UIArgument`, `MaxRepetitions`, the star types
  - `CriteriaData`: `ReadableByClient` / `Server`
  - `PointSystemParams`: score entries (`UIString`, `Score`, `Bucket`) where BF1943 has flat `StringFor*` /
    `PointsFor*`
- **What BFBC2's exe lacks.** It has no `AwardGroup_PatchShield` or `AwardGroup_Trophy`; its groups are Achievement,
  Insignia, Pin and Star. It also lacks two of BF1943's 15 stat events:
  - `StatEvent_CaptureCapturePoint` (BFBC2 uses `FlagCaptured`)
  - `StatEvent_VehicleKillAssist_X` (no BFBC2 equivalent; BFBC2 has `KillAssist`, `SpotAssist`, ...)
- The other 13 exist, including `CleanDestroy_X_In_Y`, `Destroy_X_In_Y`, `Outcome_X_As_Y` and `SecondsIn_X`.
- **Mapping.** BF1943's awards could be re-expressed as BFBC2 awards: postcards -> Insignia, stamps -> Pin, capture ->
  FlagCaptured. One stamp (s16) needs a substitute or the DLL.
- **Name matching.** BF1943's category members are weapon and vehicle names (`Garand`, `Type5`, `US_riflegrenade`,
  `US-HG`, `Corsair`, `LCVP`, `bombraid` ...). OPFOR's ported weapons do not all carry those names (`weapons.NAMES`:
  `M7 Rifle Grenade`, `Mk2 Grenade`, `Type5_Scoped`, bayonet variants ...). A member mapping is needed in any option.

## 4. What OPFOR has today

| Area | State | Where |
|---|---|---|
| Local stats, rank, kit scores, unlocks | Built: `stats.txt` is read into the server's stats object at join and saved at round end; the game's own unlock computation runs on it | `persistence.cpp`, `stats_model.h` |
| Offline scoring | The 4-player minimum is patched out; AI kills score in the round (2026-11-15: section 6, step 1); BFBC2's career save still records none | `patches.cpp`, `killprobe.cpp` |
| My Stats / W&G | `playerStats`, `unlockGrid`, `vehicleGrid`, `weaponProficiency$` (award fields left undefined) | `stats_screens.cpp` |
| Player profile | Name and clan tag | `profile.cpp` |
| Award stings | BF1943's four stings replace BFBC2's award sounds on Pacific levels; never heard yet (no log line) | `ww2_stings.py`, `gamemode.cpp` (0xF909C0, 0x73EB90) |
| HUD events from the DLL | A proven path (0x920360 / 0x588910 / 0x588940 / 0x9299B0) | `onslaught_hud.cpp` |
| Award images | Proven install path for on-demand award textures (loading screens) | `ww2_loading.py` |
| **Missing** | Awards (BFBC2 and BF1943), dog tags, round awards at end of round, Awards / Dog Tags menu tabs, star fields; gap G15 / R2 in `PACIFIC_GAP_ANALYSIS.md` | - |

## 5. Options

### Option A: BF1943's awards on Pacific War maps only

BF1943's postcards, stamps, ranks and dog tags. Two ways to build it:

- **A1: data merge.** Translate BF1943's tree into BFBC2's schema. Add it to `Persistence/MP_Awards` and its values to
  `MP_Template`, and let the engine evaluate it.
  - It edits shared stock partitions, which breaks the clean opt-out the Pacific War installer must allow.
  - It needs the stock evaluator to work offline, which is unknown.
  - It needs the DLL anyway, to keep BF1943's awards off stock maps and BFBC2's awards off Pacific maps.
  - It cannot express s16, or BF1943's own point scale for its ranks.
- **A2: DLL-evaluated (recommended for A).**
  - A suite-side generator (`src\tools\ww2\ww2_awards.py`) turns BF1943's award, rank and dog-tag data into a rule
    table the DLL loads. It covers codes, criteria, thresholds, scopes, scores, texts (BF1943's English) and category
    members mapped to OPFOR's weapon and vehicle names. It is tested against BF1943's partitions, per the "conversion
    depth" ruling.
  - A DLL module counts BF1943's stat events from hooks that are already mapped:
    - score award 0x86BE20: the `P_POINT_` key gives captures, defends, avenger, savior, squad assists, repairs,
      heals ...
    - kill scoring 0x86C070: the weapon or vehicle and the headshot
    - the game-event dispatcher 0x870070
    - round end at stats commit (persistence.cpp)
  - It keeps a separate Pacific career (e.g. `game\stats_pacific.txt` in the `stats.txt` format, with BF1943's own
    value names `<code>_00`, `c_..._g`, `dogt`).
  - It shows awards through the HUD's own `uAward` popup, with BF1943's image, name and sting. It answers the menu's
    Awards / Dog Tags / round-award externs while Pacific War is the context.
  - Gated like the stings: only with the installed WW2 bundles' markers, so opting out removes it.
  - Ranks on Pacific maps follow BF1943's 50 ranks and point table (fidelity), computed by the DLL from the same
    events. BFBC2's own rank, unlocks and `stats.txt` are not touched on WW2 maps.

### Option B: BFBC2's own awards revived offline, everywhere except Pacific War

BFBC2's pins, insignias, stars, trophies and dog tags, with Vietnam's stars and trophies.

- First find out whether the stock evaluator runs in-process offline. If it does, the counters already flow into
  `stats.txt`, and what is left is the client side:
  - the HUD popup (likely already wired)
  - the menu's award list `+0xC3D58` built offline, or the externs answered from the data, as `stats_screens.cpp`
    does for the other tabs
  - dog tags and end-of-round awards
- If it does not run, the DLL has to evaluate BFBC2's ~450 awards from the same events, with the generic engine A2
  builds.
- **Licences, per the rulings:**
  - SPECACT awards (ka / ke / km / kr) stay hidden outside WW2 maps, as `stats_screens.cpp` hides SPECACT items.
  - `nam` counts as held with `[patches] vietnam=1`.
  - On WW2 maps every licence item is granted, but BFBC2's awards do not run there under this plan.

### Option C: both (recommended)

Build one engine and run two rule sets: BF1943's on Pacific levels and BFBC2's / Vietnam's elsewhere. The parts both
need are the same:
- event counting
- per-round and career state
- persistence
- the HUD popup
- the end-of-round list
- the menu externs

Only the rule tables and the career file differ.

## 6. Recommended path and order

1. **Probe first (S, RE).** This settles B's cost and unblocks everything.
   - Fix or explain the "AI kills score nothing / score 0" issue (`killprobe.cpp`). Without credited kills no award
     can be earned in any option.
   - **Answered 2026-11-15 (later):** AI kills ARE scored in the round since the 2026-10-29 offline-scoring patch.
     The player-killed handler 0x86DC90 tests the server scoring flag (`cmp byte [ebp+0x2A],0` at 0x86DD97) and,
     with it set, runs the kill scoring 0x86C070 (deaths and team kills through the stats add 0x7D27A0) and the
     award 0x86BE20 (KillScore, +0x360): the log before the patch skips it, every AI kill after it is scored. What
     stays empty is BFBC2's career save: the persistence save after those kills still wrote score 0, and
     stats.txt has no kills or score. So the Pacific engine counts its events from its own hooks on 0x86C070 /
     0x86BE20 / 0x870070 and keeps its own career file (stats_pacific.txt); nothing blocks the awards any more.
   - Then find BFBC2's server award evaluator. Start from the code that reads `CriteriaData` / `AwardData` (the
     `AwardableTreeBase` / `CriteriaAward` type names in the exe) and from the stats writes of `p01_00`-style values.
   - Log any `uAward` raised (0x73EB90 already has a wrapper) in a round where the player earns an obvious pin, e.g. 4
     knife kills.
2. **Generator + tests (S).** Write `ww2_awards.py`: BF1943 rules, texts and member mapping, plus the award textures:
   - source: BF1943's `async/ondemand_awards-00.fbrb` (24 postcards, 24 stamps, 50 ranks, 3 dog tags), converted like
     the loading screens
   - target: an OPFOR-owned on-demand bundle entry
   - the check: every BF1943 award, threshold and member matches BF1943's data (the parity rule).
3. **DLL award engine for Pacific War (M).**
   - Host-testable rules header (`awards_rules.h`, like `gamemode_rules.h`).
   - Event hooks, the in-a-round / career scopes, and `stats_pacific.txt`.
   - BF1943's ranks and dog tags.
   - HUD popups through `uAward` with BF1943's stings. The existing sting mapping should name `USSting02A` for the
     `op*` postcards, as BF1943's data does.
4. **Menus and end of round (M).**
   - My Stats > Awards / Dog Tags answered from the Pacific career while the menu is in Pacific War. The layout is
     BF1943's 8 x 6 grid in rows (postcards, stamps), if BFBC2's grid accepts it [I].
   - The end-of-round round awards (`getRoundAwards` / `roundAwards`).
5. **BFBC2 and Vietnam (M-L).** Same engine:
   - If step 1 shows the stock evaluator alive: only the client list and externs.
   - Otherwise: BFBC2's ~450 rules generated from `Persistence/MP_Awards` (Package) by the same generator.

**Why this order.**
- BF1943's set is small (48 visible awards + 50 ranks + dog tags) and fully known from data.
- It respects the standalone and opt-out rulings (no stock partition changes).
- It meets the fidelity ruling (BF1943's own thresholds and point scale).
- The engine it produces is what B needs anyway.

**Fit with the current queue.** G15 is marked optional in the gap analysis; the Pacific War queue is air raid ->
repair stations -> Air Superiority. Steps 1-2 are small and can run alongside. Steps 3-5 come after the queue. Three BF1943
awards depend on the air raid (p22 Goodbye Blue Sky, s19 Bombing Efficiency, s9 Air Superiority). The fighter, AA and
boat stamps also need bots that use those vehicles (G2) before they come up in normal play.

### 6.1 Effort and risks

| Item | Effort | Risk |
|---|---|---|
| AI-kill scoring | Done (in-round scoring works; the career save is the engine's own) | None now |
| Stock evaluator RE | M | May be tied to EA's stats service (`+0xC38D4` "downloaded" checks) |
| Generator + textures | S | Xenon -> PC texture conversion is already proven |
| Pacific DLL engine | M | BF1943 semantics not in data (sq564's squad-wide rule, s16 vehicle kill assist, "best squad", "defensive kill"); BF1943's code is not researched |
| Menus / end of round | M | Grid shape and extern field layouts must be read from `mp_awards` / `eor` (apt.py) |
| BFBC2 rules (if needed) | M-L | ~450 awards, 11 meta-insignias by `Dependencies`, platinum repeats |

### 6.2 Reverse engineering needed

- Why BFBC2's career save drops the round's kills (only matters for option B).
- The server award evaluator and how an award reaches the client's `uAward` (the arguments of 0x73EB90 and the
  message that carries them).
- The extern field lists of `awardGrid` / `awardGridHeaders` / `awardDetails$`, `dogTagList`, `getRoundAwards`.
- How squad events (best squad, squad assist, avenger) are raised offline with AI squads.

### 6.3 Decisions for the user

1. Separate Pacific career (recommended) or one shared career?
2. Does Pacific War use BF1943's ranks (50, BF1943's point scale) instead of BFBC2's rank on WW2 maps?
3. BF1943's 12 hidden Xbox-achievement trackers: skip (recommended; they duplicate postcards at lower thresholds) or
   show them?
4. Stamps that need content Pacific War does not have yet (air raid, plane AI): show them as locked, or hide them until
   the content lands?

**The user's answers (2026-11-15):** the recommended path (section 6), with
1. a **separate Pacific War career**;
2. **BF1943's ranks** on Pacific War;
3. BF1943's 12 Xbox-achievement trackers **converted into trophies** (BFBC2's hidden-trophy style), not skipped;
4. awards that need content not yet in are **shown** (earnable once the content lands);
5. and, beyond BF1943, **an OPFOR stars system** for Pacific War in BFBC2's style (BF1943 has no stars) - to design
   on the WW2 weapons and vehicles.

## 7. Verified vs inferred, summary

- **Verified [V]:**
  - All counts, codes, thresholds, scopes, scores, sounds, texts and grid positions above.
  - Package vs Dist and the Vietnam additions.
  - The shared types and GUIDs, and the exe enum gaps.
  - That OPFOR's `MP_Awards` is unmodified.
  - The log facts (no award or rank-up line; score 0).
- **Inferred [I]:**
  - The dog-tag tier rule (victim's rank).
  - Where BF1943 runs its squad-wide stamp rule.
  - That BFBC2's evaluator is server-side and does not run (or never got a credited kill) offline.
  - That BFBC2's Awards grid can show BF1943's 8 x 6 layout.
  - The exact HUD popup arguments.
