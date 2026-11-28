# Air Superiority: what BF1943's data does, and how BFBC2 can express it (2026-11-14)

> Origin: project-opfor-bfbc2 `research/AIR_SUPERIORITY_RE_2026-11-14.md`, last changed in commit d90d39e 2026-11-14, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. Its design was built the same day: OPFOR's `GameModes/AirSuperiority` on NamConquest, with Coral Sea installed, loading, 100 / 100 tickets and the carrier repair pads armed ([PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md) S2, G4). Still unchecked in game: capture from the air. Missing: bots and plane AI (G2). Its paths into `operation-rising-sun` are the retired repository's (`<archive>/`, 2026-11-27). Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md).

> **KB3 (2026-11-28):** the Pacific systems built in OPFOR's DLL (repair pads, gear, LCVP, VO) stay done there; a
> battlefield-opfor card carries them to the host (HK2 / AIRRAID scope; review decision PAC-SYSTEMS). Bots and plane
> AI (G2) wait on WW2-NAV, on hold and rescoped to bfo and the suite NavKit's WW2 mode. Current truth: [the Pacific
> War era article](../../eras/bf1943-pacific-war.md).

Read-only research. Nothing was written to game\ and the game was not launched.

**Sources:**
- BF1943's `levels/coral_sea.dbx`, `levels/coral_sea_description.dbx` and `menu/gametips/coral_gametips.dbx`, from
  `bf1943import.Source(default_source())`. Wake, Guadalcanal and Iwo Jima were dumped too, for comparison.
- BFBC2: the suite's `dbx_catalogue.pkl` (DICE's schema and values per class), `gamemodes/{conquest,namconquest,goldrush}`,
  `levels/mp_005`, the installed `levels/wake_island_s_description` and `nam_mp_002cq_description` (meshview index).
- BFBC2Game.exe: strings and a linear disassembly with capstone. REA / Ghidra timed out on the full exe, so no
  decompiler output was available.

Scratch dumps are in `<scratch>\as\`:
`coral.xml`, `ev.txt` (the event graph resolved to names), and the `pos.py` / `fl.py` / `poly.py` analysers.

Note: opening the meshview index rebuilt its cache, `work\tools_out\meshview_index.pkl` (timestamp 18:37). It is a
tool cache, not project data.

"Measured" means read from the data or code. "Inferred" means my reading of it.

## 1. BF1943's Air Superiority, from Coral Sea's data (measured)

### 1.1 Game-mode identity

- **There is no game-mode entity or string.**
  - BF1943 has no `GameModeData`.
  - The description (`Levels/Coral_sea_description`, name `CORALSEA2`) has no mode field. Its `AttackerTeam` is
    `TeamNeutral`, its music is `bmus_jploadingloop`, and its tip is `Coral_gameTips`.
- **The mode is the level's own entity graph.** It is BF1943's conquest machinery (`TicketCounterEntityData`,
  `CapturePointEntityData`), set up differently.
- **The only "Air Superiority" identifiers are loc keys:**
  - `CQ_MP_AIRSUPERIORITY` (the flag's LocationName / ControlPointName, and the second SID of the messages);
  - `CQ_MP_ALLIEDHAVE`, `CQ_MP_AXISHAVE` and `CQ_MP_YOURTEAMHAVE`;
  - the tips `CORAL_GAMETIP_01..03` (names.py has the English).
- **What the tips say:**
  - tip 01: "capture an area much like a flag ... rule the sky alone for the amount of time it takes";
  - tip 03: "loses reinforcement tickets just like in conquest, by shooting down enemy fighters".

### 1.2 The capture point: one, in the middle

There are 6 `CapturePointEntityData`. Only 3 are live (in `LevelData.Objects`); the 3 named `Spawn` are unplaced
templates.

| Entity | Position | What it is |
|---|---|---|
| `MP_XX_South_Base`, LocationName `CQ_MP_AIRSUPERIORITY`, Index 5 | (45, 139, -3) | **The** objective |
| `Allies Hangarship` (`CQ_MP_BASE_ALLIED_CARRIER`) | (-634, 98, 825) | US main base |
| `Axis Hangarship` (`CQ_MP_BASE_AXIS_CARRIER`) | (631, 97, -843) | Japanese main base |

**The objective (`MP_XX_South_Base`):**
- **Capture area:** `CaptureRadius 0`, so the area is its `Geometry`: one `SphereGeometryEntityData`, **radius 448.87 m**,
  centred at (2, 60, -7) over open sea. The area therefore spans roughly y -389 to 509 and about 900 m across.
- **Capture times:**
  - `TimeToGetControl 10` and `TimeToLoseControl 10` (seconds);
  - `SeesawCapturing true`;
  - `MinNrToTakeControl 1`;
  - `MaxCaptureMultiplier 3`, `AddedMultiplierPerPlayer 0.5`;
  - `ReturnMultiplier 1`.
- **Ownership and tickets:**
  - `InitialOwnerTeam TeamNeutral`;
  - `OnlyTakeableByTeam 0`;
  - `AreaValueTeam1 / AreaValueTeam2 100 / 100`;
  - `EnemyTicketLossWhenCaptured 0`.
- **Display:**
  - `IsCapturedInUpperSphere false`;
  - `IsVisible true`, `ShowOnMinimap true`;
  - `HoistFlag true`, `StartAtBottom true`, with the `mp_flagpole` object and the neutral / US / JP flag templates;
  - `MapMarker null`: **no marker**;
  - no `Spawners`;
  - `IntruderWarning false`.
- **Who captures it.**
  - **No field limits capture to planes.** The point counts players inside its sphere.
  - "Planes only" comes from geography plus the combat area (section 1.4): the sphere is open sea about 950 m from
    either carrier, and a soldier off his carrier is out of bounds (inferred).

**The carriers** (team-only bases):
- `TimeToGet/LoseControl 0`, `AreaValue 0 / 0`, `UnableToChangeTeam true`, `OnlyTakeableByTeam` 1 / 2;
- `IsVisible true`, `ShowOnMinimap false`, `HoistFlag false`;
- each has a `MapMarkerEntityData`: `MMTGeneric`, `UIHudIcon_ConquestFlagNeutral`, `VisibleForTeam` its own team,
  `DisplayOnMinimap false`, and Sid set to the base's loc key.

### 1.3 Tickets, bleed and the end of the round

There are two `TicketCounterEntityData`: `US` (Team1) and `Axis` (Team2). Their values are identical:

| Field | Coral Sea | Wake (BF1943) | Atacama CQ (BFBC2) |
|---|---|---|---|
| InitialTicketCount | **100** | 130 | 250 |
| TicketLossPerMin | 4 | 4 | 10 |
| TicketLossWhenLostAllBases | **4** | 10 | 10 |
| TicketLossWhenLostAll (BFBC2 only) | - | - | 10 |
| TicketPercentages | {20 %, 4/min, `ETNone`} | {20 %, `ETTicketsLow`}, {80 %, `ETReachTicketPercentage`} | {15 %, 10/min} |
| TicketLossPerMinPointCountScale | 100 | 100 | 100 |
| TicketLossStart | 99 | 99 | 100 |
| HaltTicketLossOnEqualPointCount | **false** | false | true |
| SetBestSquadSpawner | false | (n/a) | true |

- **Bleed.**
  - The flag is the only point with an area value (100 / 100); the carriers have 0.
  - So the team holding the area out-points the other, and the other bleeds.
  - There is no halt at equal points: with the flag neutral both teams have 0 points (inferred: what bleeds then has
    to be seen in game).
  - Deaths cost tickets as in conquest (tip 03). There is no per-death field; it is engine behaviour.
- **The end of the round** (the event graph, `ev.txt`):
  1. `TicketCounter.OnTeamWins` triggers a `MultipleTrigger` (2 s delay), which then:
     - shows `MenuEntity MieVictoryScreen`;
     - activates an `InputRestriction` (everything except the in-game menu and the scoreboard);
     - triggers a `DelayTrigger` (0.0005 s), which starts a static `SpectateEntity` end camera;
     - triggers the 24 `EndOfRoundSoldierSpawn` `GrabPlayer` events (the poses);
     - triggers a `DelayTrigger` (18 s), which sets `MissionEntity.Success`: the round ends.
  2. `TicketCounter.OnReachZero` sets `HumanPlayer.DisablePlayerSpawn`.
  3. The VO entities start on `OnTeamWins` and `OnDisabled`.

  This is the same chain as BF1943's conquest maps. There is no timer and no other end condition.
- **Capture messages.**
  - `CapturePoint.OnCaptured` impulses two `TeamFilter`s (Team1 / Team2).
  - Each filter sends two `MessageEntity`s with `Reciever MrTeam`. For example, `CQ_MP_YOURTEAMHAVE` +
    `CQ_MP_AIRSUPERIORITY` goes to the capturer, and `CQ_MP_ALLIEDHAVE` / `CQ_MP_AXISHAVE` +
    `CQ_MP_AIRSUPERIORITY` to the other team.
  - The text uses **`SecondMessageSid`**, which BFBC2's MessageEntityData does not have.

### 1.4 Spawns, planes and the combat area

- **Players spawn on the carrier deck, not in a plane.**
  - Each team has one live `SoldierSpawnEntityData` on its main base (`Allies/Axis Hangarship_SS01`):
    `SSHumanPlayer`, with **`Vehicle = []`** and `VehiclePos 0`.
  - It has 6 `AlternateSpawnEntityData` on the deck (y ~73-78), spread over both of the team's ships, each 10-15 m
    from a plane spawner.
  - The two other SoldierSpawns are unplaced AI templates.
  - **Correction:** the comment in `ww2_levels.py` (CORAL_SEA) that soldiers are "spawned straight into the planes
    (SoldierSpawnEntityData.Vehicle naming the plane spawners)" does not match the data.
- **There are 4 carriers: two per team, side by side.** The US pair is x -759..-467, z 726..938; the Japanese pair is
  x 481..737, z -974..-722.
- **16 live VehicleSpawnEntityData:**
  - **8 `Airplanes` spawners:** 4 Corsairs (US) and 4 Zeros (JP).
    - `SpawnDelay 2`, `AllowMulipleSpawn true`, `MaxVehicles 8`, `MaxVehiclesPerMap 8`.
    - `TimeUntilAbandoned 10`, `TimeUntilAbandonedIsDestroyed 5`, `WreckDuration 30`,
      `ApplyDamageToAbandondedVehicles true`.
    - `Team TeamNeutral`, `Amount 0`.
  - **8 `AA` spawners** (Bofors, 4 per side): `SpawnDelay 30`, `MaxVehiclesPerMap 8`.
  - The other 16 are dead templates.
- **The combat area** (`CombatArea1`):
  - **Soldier area:** `Geometry` holds exactly the 4 carrier hulls (8-9 points each, base y 45 / 61, height 66).
  - **Plane area:** `SurroundingGeometry` is the whole map (x -1596..1581, z -1788..1924). `Height` and
    `SurroundingHeight` are 1400.
  - `AllowedVehicles` = Zero and Corsair.
  - `TimeToReturn 3`, deserter artillery (`aoo_projectile`, `StrikeRadius 5`).
  - `SpawnHeight 300`, `MaxRandomSpawnHeight 100`, `InitalSpeed 400`. Wake and Guadalcanal carry the same fields
    (300 / 400 and 300 / 300), so they are not specific to this mode.
  - **This is what makes the mode planes only** (inferred): on foot you may stand only on your carriers, and a pilot
    who bails out over the sea has 3 s.
- Other set-up:
  - `PreRound PlayerCountNeeded 6`;
  - `AutoTeam` 6 / 2 / 50 %;
  - `HumanPlayer PlayerKilledDelay 8`;
  - 8 squads of 12;
  - `HotZoneEntityData` with **empty geometry** (`UpdateDelay 60`).

### 1.5 The DMZs and the repair stations

There are 8 of each, but **only 4 of each are live** (2 per team, one per carrier). The other 4 are `TeamNeutral`
templates with no geometry and are referenced by nothing. The gap analysis (8 / 8) and `wake_level.team_areas`'
comment ("Coral Sea has four a side") overstate them.

| Entity | Team | Area (x / z) | Base y, height |
|---|---|---|---|
| DMZ | Team1 | -752..-582 / 738..934 and -651..-482 / 738..934 | 58, 20 m |
| DMZ | Team2 | 592..728 / -967..-747 and 487..623 / -946..-727 | 61, 21 m |
| Repair | Team1 | -750..-580 / 735..931 and -650..-479 / 735..931 | 73, 14.75 m |
| Repair | Team2 | 594..724 / -959..-750 and 485..619 / -939..-728 | 77, 14.75 m |

- **The repair stations** have `RepairValue 14` (the conquest maps' templates have 10) and
  `AllowedVehicles [Zero, Corsair]`. They are a box from the deck up 14.75 m, so a plane is repaired while it sits on
  or skims its own carrier.
- **The DMZs** are a 20 m box over each hull.

### 1.6 HUD and UI hooks

- The capture point is `IsVisible` / `ShowOnMinimap` with no MapMarker (BF1943 draws the sphere itself).
- The carriers' markers are team-only `MMTGeneric` icons, hidden on the minimap.
- Menus:
  - `MieSpawnMenu` on enter, on death timeout and on load;
  - `MieDeath` on death;
  - the follow / static `Spawn Cam` spectates.
- Messages and VO: as in 1.3.
- Not portable: `RichPresence` / `LiveSession` / `TrialValidator`.

## 2. What BFBC2 has for it

### 2.1 How a mode is built in BFBC2 (measured)

- **A mode is data.** `GameSharedResources.GameModeData` holds:
  - `ModeID`;
  - `MatchmakingQueryID`;
  - `Description` (loc key);
  - `HudRoot` / `HudRootName`;
  - `PrimaryLogicLayer` (hudlayer_shared) and `SecondaryLogicLayer` (`hudlayer_mp_flagcapture` for conquest,
    `hudlayer_mp_goldrush` for rush);
  - `InGameMenu`, `Crosshairs` and `Loader`;
  - `AddToLoaderBundleRefs` / `AddToIngameBundleRefs`.
- **The stock modes:**
  - `GameModes/NamConquest` is `conquest` / `CONQUEST` with `nam_hud_root` and the Nam bundle refs.
  - `GameModes/Conquest` is the same with `hud_root`.
- **A level's description picks its mode.** `LevelDescriptionAsset.Description` holds:
  - `GameMode` (Wake: `gamemodes/namconquest`);
  - `MatchmakingModID` (Wake: `PACIFIC`);
  - `Licenses nam`, `KickIfLicenseMissing true`;
  - `KitImages`, factions and the rest.
- **The gameplay itself is the level's entities, exactly as in BF1943.**
  - BFBC2 has `CapturePointEntityData`, `TicketCounterEntityData`, `CombatAreaTriggerEntityData`,
    `SoldierSpawnEntityData`, `VehicleSpawnEntityData`, `AlternateSpawnEntityData`, `MapMarkerEntityData`,
    `TeamFilterEntityData`, `MessageEntityData`, `SpectateEntityData`, `InputRestrictionEntityData`,
    `PreRound`, `HumanPlayer`, `MissionEntityData` and `Entity.SphereGeometryEntityData` (Radius, Weight).
  - Every field of Coral Sea's objective point exists in BFBC2's CapturePointEntityData; BFBC2 adds
    `SquadSpawnRadius`.
  - DICE's own flags use `CaptureRadius 0` plus `Geometry`. Atacama's B point is an `AreaGeometry` polygon; no DICE
    level uses a sphere, but the class is there.
- **Not in BFBC2:**
  - **Classes:** `DmzEntityData`, `RepairStationEntityData` and `HotZoneEntityData` (the catalogue has none; the exe
    has only repair-tool / `RepairTeamVehicle` strings).
  - **Field:** `MessageEntityData.SecondMessageSid`.
- **No capture-by-vehicle-type field exists.**
  - The exe has no field to limit capture to vehicles or planes. CapturePointEntityData's field list (field table
    `0x01C25870`) is the 40 names above.
  - Whether the server counts a player inside a vehicle, and an aircraft high in a sphere, is **not settled
    statically**. The server entity is `ServerCapturePointEntity` (type info `0x1BF2E88`, ghost `SvCapturePoint`
    near `0x6F6C60`); a full decompile was not possible.
  - **Inferred:** yes. BFBC2's Conquest counts players in vehicles in normal play, and `IsCapturedInUpperSphere`
    false is DICE's default everywhere.
  - **Must be verified in game**, or with a `captureprobe.cpp`-style watch on the point's per-team counts.
- **Spawning into a vehicle.**
  - BFBC2's SoldierSpawnEntityData keeps `Vehicle[]` / `VehiclePos`, but no DICE BFBC2 level fills `Vehicle` (the
    catalogue has no prototype for the array).
  - Coral Sea does not need it: BF1943 spawns players on deck too.
- **The combat area matches.**
  - BFBC2's CombatAreaTriggerEntityData has `Geometry`, `SurroundingGeometry`, `AllowedVehicles` (DICE uses it: the
    UAV station), `SpawnHeight`, `InitalSpeed` and the deserter fields.
  - It adds `Team` / `UseTeamRestriction`.
  - So the "soldiers on carriers, planes anywhere" rule ports **as data**.
- **OnlyTakeableByTeam on PC** (Onslaught play test 2026-10-29): neither 1 nor 2 lets the other team take a point.
  This is harmless for the carriers, which are uncapturable anyway.
- **Stats need the CONQUEST query id.** The session code `0x5680C0` maps `MatchmakingQueryID` to the stats category.
  An unknown id (Onslaught's first `ONSLAUGHT`) kept no score or stats, so a new mode must keep `CONQUEST`
  (`src\tools\onslaught\console_mode.py`).
- **The UI's conquest test.** The UI compares `ModeID` with the literal "conquest" (`0x0142ABD8`, 7 sites via
  `0x92AB10`) for the flag HUD and the loading text. `levelfix.cpp`'s `StrEqDetour` (`0x4304D0`) already answers
  true for "onslaught". **This is the precedent for a third mode:** OPFOR's own `GameModes/Onslaught` partition is
  built from PC Conquest with a new ModeID.

### 2.2 The Pacific level path (as installed for Wake, Guadalcanal and Iwo Jima)

- The description has `MatchmakingModID PACIFIC` and `GameMode gamemodes/namconquest`.
- `maps.ini` has a `[LEVEL] Conquest=Levels/...` row written by wake_install.
- The DLL (gamemode.cpp) recognises the level by `IsPacificLevel` / `pacific_levels` and parses its mod as Vietnam
  (`gm::LevelModId` at `0x8FF330`).
- server_browser.cpp maps the maps.ini mode name to the engine key through `DefaultModeKey`; an unknown name needs
  `opfor.ini [modekeys]`.
- New levels also need bundleManifest and package.mft entries (memory: new-level-registration).

## 3. Implementation plan

### A. Data only (the level build and install tools)

1. **The level.**
   - Coral Sea already ports with BFBC2 classes. Keep the objective point as BF1943's: the sphere, 10 s / 10 s,
     seesaw, 100 / 100, and no letter flags.
   - Set the BFBC2-only fields deliberately rather than from mp_005's template:
     - `TicketLossWhenLostAll` = 4 (as `WhenLostAllBases`);
     - `HaltTicketLossOnEqualPointCount` false, as BF1943's;
     - `SetBestSquadSpawner` false;
     - `SquadSpawnRadius` 0.
2. **The marker.**
   - Give the objective a `MapMarkerEntityData` the native flag HUD can draw (`conquest_markers` precedent: Sid "A"
     or an "AIR" key, `MMTMissionObjective`, `UIHudIcon_NeutralFlag`). The BF1943 point has none, and BFBC2's HUD
     (`0x77E8C0`) draws the linked marker.
   - Clear the carriers' links, as for Wake.
3. **The combat area.**
   - Keep BF1943's: the carrier hulls as `Geometry`, the map as `SurroundingGeometry`, Zero / Corsair allowed. This
     is a faithful equivalent.
   - The `TEAM_AREAS` DMZ stand-in maps cleanly. Each team's soldier area is its own two hulls; the planes' surround
     needs the enemy DMZ boxes cut out only if the user wants enemy planes kept off the carriers. BF1943's DMZ is
     20 m high, and a 2D cut-out forbids the whole column.
4. **The messages.** Replace each `MessageSid` + `SecondMessageSid` pair with one combined loc key (for example
   `PW_US_HAVE_AIRSUP` = "Allies have air superiority"), written by names.py.
5. **The game mode.** Add an OPFOR `GameModes/AirSuperiority` partition, built like console_mode.py from PC
   `GameModes/NamConquest`:
   - `ModeID airsuperiority`;
   - `MatchmakingQueryID CONQUEST` (for stats);
   - `Description MP_GAMEMODE_AIRSUPERIORITY_NAME` (new loc);
   - Nam HUD root and bundle refs.

   Point the Coral Sea description at it, and register it in bundleManifest / package.mft.
6. **The description.**
   - `MatchmakingModID PACIFIC`, `Licenses nam`, Nam kit images, BF1943's loading music and image.
   - The tips: re-include Coral's tips once the mode exists (ww2_gametips.py excludes them now).
7. **The registry.**
   - `ww2_levels.CORAL_SEA.installs = True`;
   - `browser_mode` returns "Air Superiority";
   - maps.ini `[CORAL_SEA] Air Superiority=Levels/CORAL_SEA`;
   - `opfor.ini [modekeys] Air Superiority=CONQUEST`, or a default in `server_browser_rules.h`.

### B. DLL

1. **The UI's conquest test.** `levelfix.cpp StrEqDetour`: answer true for "airsuperiority" against the conquest
   literal, so the flag HUD, the ticket bars and the loading text work. This is a one-line extension of the Onslaught
   rule.
2. **The Server Browser / Offline Matches row.** A Coral row carries the CONQUEST key, so it resolves, but it shows
   "Conquest". Add an Air Superiority display mapping as for Onslaught's rows (`kRowModeText`). Keep it in Pacific
   War's list (`IsPacificLevel`).
3. **Repair stations (G5).** These are critical here: there is no other way to repair or rearm a plane. A server-side
   tick heals Zero / Corsair vehicles of the station's team inside the 4 deck boxes (`RepairValue` 14; BF1943's unit
   is to be measured, inferred per second). Read the boxes from a sidecar written by the level build, since BFBC2
   cannot load the entity.
4. **The DMZ.** BF1943's rule ("kills there score nothing", per `team_areas`) needs a hook in kill scoring
   (`0x86C070` path) if wanted beyond the combat-area stand-in.
5. **Verification probe.** Log the objective point's per-team occupant counts and its owner while a plane flies
   through the sphere. This confirms vehicle and air capture, and how `IsCapturedInUpperSphere` behaves.
6. **Bots.** Coral Sea has no infantry play, so bots need plane AI (G2). There is no BFBC2 fixed-wing AI basis.

### C. No faithful equivalent

- **Bots in planes (G2).** Without them, Coral Sea is human-only.
- **The repair stations and DMZs** are DLL re-implementations, not engine entities. Their exact BF1943 rates and
  rules are inferred.
- **The two-part messages** become combined strings.
- **The hot zone** (empty in Coral Sea anyway), rich presence, Live session and trial validator: dropped.
- **The sphere's look on BF1943's HUD.** BFBC2 draws a flag marker and its own capture UI instead.
- **The end-of-round flow, tickets, plane / AA spawners and the combat area** are BFBC2 classes with BF1943's
  values: faithful, subject to the in-game capture check (B5).
