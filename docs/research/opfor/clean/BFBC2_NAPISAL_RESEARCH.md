# BFBC2 Napisal research – BBC2 ModPack v5

> **KB4 (2026-11-28):** cleaned public copy of the private source (`<private>/opfor-research/research/BFBC2_NAPISAL_RESEARCH.md`); decompiled code, decompiler auto-names and reconstructed script removed, every fact, finding, decision, date and address kept. Functions are named by their entry address. Addresses rechecked in DC0's database on 2026-11-28: 0x00BD2D30, 0x005A5A00, 0x008F4720, 0x006EFBC0 and 0x008FC260 are function starts; 0x006EFF8A is an instruction inside the function at 0x006EFBC0; 0x00AF7144 (a fault address) is in no function DC0 has.

Analysis of Napisal's BBC2 ModPack v5 (status 2026-10-14), installed by the user at
`<napisal-install>` and analysed read-only (nothing from it was run). Extracts used for this
document: `<opfor>/work/napisal/` (levels), `<opfor>/work/catalog/napisal/` (level descriptions). Related:
[BFBC2_DECOMP_RESEARCH.md](BFBC2_DECOMP_RESEARCH.md) (engine), [../BFBC2_CONSOLE_RESEARCH.md](../BFBC2_CONSOLE_RESEARCH.md) (Xbox 360 disc).

**Credit and use.** Napisal released his work for open use by the BFBC2 community; he has passed
away. Decision (2026-10-14): OPFOR may reuse and adapt his ideas and level work, always credited
([CREDITS.md](../../../../CREDITS.md)). EA-owned content inside the modpack (console Onslaught data, game assets) is taken
from the user's own install by an OPFOR import step at setup time, not bundled with OPFOR.

---

## 1. The install

| Item | Finding |
|---|---|
| Size | 14.16 GB, 1 568 files – a complete game install (the installer shipped the whole game) |
| Installer | `BBC2 ModPack v5.exe` + 7.7 GB `.nsisbin` (NSIS; 7-Zip cannot open it – the data is in the external `.nsisbin`) |
| `BFBC2Game.exe` | **byte-identical to the retail/OPFOR executable** (SHA-256 `C603F686…`) – the mod is data only |
| `dinput8.dll` | Emulator Nexus "BC2" 0.8.0.0 (an older Project Rome) – not needed by OPFOR |
| `xinput1_3.dll` | 11 KB hook (not Microsoft's) – not needed |
| Other | `Nexus.dll`, `winui.dll`, `BFBC2Updater.exe`, uninstallers |
| Data | `Dist/win32/levels/` (new level bundles), `Package/levels/` (overlays, also for stock levels), `Output/win32/ai/levels/` (path data) |

## 2. Level catalogue

All stock levels are present with unchanged game modes. Napisal adds no new game-mode types: every
variant uses the Conquest or Rush rules (or their Vietnam versions).

**Playable additions** (description and level data present; "AI" = has Kynapse path data):

| Group | Level id | Display name | Mode | AI |
|---|---|---|---|---|
| Onslaught | ONS_MP_002 | (Valparaiso) | Rush | yes |
| | ONS_MP_004 | Onslaught Mod Isla | Rush | yes |
| | ONS_MP_005GR | Onslaught Mod Atacama | Rush | yes |
| Campaign maps as MP | MP_SP_001GR | Operation Aurora | Rush | yes |
| | MP_SP_001CQ | Aurora CQ | Conquest | – |
| | MP_SP_003GR | Beni River GR | Rush | yes |
| | MP_SP_004 | Snowblind Co-op CQ | Conquest | yes |
| | MP_SP_004CQ | Snowblind CQ | Conquest | – |
| | MP_SP_004GR | (Snowblind Rush) | Rush | yes |
| | MP_SP_006 | Atacama Co-op | Conquest | yes |
| | MP_SP_006CQ | Sangre del Toro CQ | Conquest | – |
| | MP_SP_008 | Las Montanas CQ | Conquest | – |
| | MP_SP_008CQ | Las Montanas Co-op CQ | Conquest | yes |
| | MP_SP_008GR | Las Montanas Rush Co-op | Rush | yes |
| Air Superiority | AIR_MP_004 | Air Superiority Isla | Rush | – |
| | AIR_MP_SP_001CQ | Air superiority: Aurora | Conquest | – |
| | AIR_MP_SP_004CQ | Snowblind CQ | Conquest | – |
| Tank Battle | MP_TANKBATTLE_001 | Tank Battle | Conquest | – |
| | MP_TANKBATTLE_002 | Tank Battle Co-op | Conquest | yes |
| Other | MP_NAPIMAP_001 | Napisal mod map #1 | Conquest | – |
| | NAM_NAM_005CQ | Cao Son Temple BC2 | Conquest | – |
| | MP_ZOMBIE_MOD_001 | Zombie Horror Mod | Conquest | yes (its description says `MP_ZOMBIE_MOD`, the data is `MP_ZOMBIE_MOD_001`) |

**Description only – no level data in this install** (~40 entries, probably from other Napisal
releases): night versions of Atacama (MP_NIGHT_005), Arica Harbor (MP_n_006CQ) and all five Vietnam
maps in all four modes (NAM_MP_112–117), Clear Sky (MP_112CQ, MP_DF_012CQ), Laguna Air (MP_113),
Atacama Revolutions (MP_115), Fight for Dam (MP_119CQ), Arica Harbor NAM / Valparaiso NAM
(MP_456NAM, MP_556NAM), Desert Raid (MP_BC1_AD), Air Dogfight (MP_BC2_DF), Lost City (MP_bc2_lc),
Panama Air (MP_BC3_DF), HM Air Combat (MP_SP_115CQ), Big/Harvest Air Combat (BC1_air_CQ,
BC1_Hair_CQ), BC2 Harvest Day (BC2_Harvest_Day_CQ), No One Gets Left Behind (+ WW2) and Operation
Aurora (NAM_MP_127CQ, 227R, 337R, 447R), test levels (MP_SP_TEST001GR, MP_SP_TESTMOD_006).

## 3. Path data for MP-sized maps

`Output/win32/ai/levels/` (infantry / vehicle `pathdata.hpd`):

| Level | Infantry | Vehicle | Origin |
|---|---|---|---|
| ONS_MP_002 | 4 154 480 (56 sectors) | 344 100 (19) | new, dated 2014-04-12 |
| ons_mp_004 | 3 142 584 (27) | 470 192 | new, 2014-04-12 |
| ONS_MP_005GR | 2 791 612 (65) | 903 284 | new, 2014-04-12 |
| MP_SP_003GR | identical to ONS_MP_005GR | identical | same files – "Beni River" is probably built on the Atacama terrain |
| MP_SP_001GR, MP_SP_008CQ/GR | same sizes as sp_008 | same as sp_008 | campaign data (size match) |
| MP_SP_004, MP_SP_004GR | = sp_04 (SHA-256 identical to the retail sp_04) | same size as sp_04 | campaign copy (hash-verified) |
| MP_SP_006, MP_TANKBATTLE_002, MP_ZOMBIE_MOD_001 | same sizes as sp_006 | same as sp_006 | campaign data (size match) |

Format: identical to EA's files ("Kynogon HPD" v2, little-endian, one `KynogonRuntimeMesh` per sector,
no tool metadata). **Provenance:** most likely the console Onslaught DLC's files copied unchanged –
the Onslaught levels are console content (see section 5) and console path data is byte-identical to
PC path data ([../BFBC2_CONSOLE_RESEARCH.md](../BFBC2_CONSOLE_RESEARCH.md)). Not proven, because the Onslaught DLC is not on the
user's disc. The PC Linux server data (`<games>/Mods/BFBC2 Emu 0.9/…/dist/linux`) contains no path
data and no Onslaught levels.

**Coverage of stock MP maps by this data:** Valparaiso, Isla Inocentes, Atacama (Rush layouts; the
Atacama Conquest / Squad Rush areas still need checking against the data's extent). Nelson Bay was
the fourth console Onslaught map but is not in the modpack.

## 4. Onslaught level: ONS_MP_005GR (Atacama)

`Package/levels/ons_mp_005gr/level-00.fbrb` (254 MB overlay, 5 956 entries).
- Description: "Onslaught Mod Atacama", `GameMode = gamemodes/goldrush` (Rush), `AttackerTeam` Team1,
  factions Team1 RUS / Team2 US, `StartDelayTime` 15, Rush loading movie and minimap of MP_005.
- Level data: `HasAI` true, `HasFlyingAI` true, `PathfindingTypes` infantry + vehicles,
  `PathObjectCount` 26, `MaterialGrid levels/mp_sp_005cq/materials_linux/…` (built from Linux-server
  data), `MaxVehicleHeight` 150, `HardcorePlayerHealthModifier` 0.6.
- Entities: `SoldierSpawnEntityData` ×99, `VehicleSpawnEntityData` ×93, `AlternateSpawnEntityData`
  ×104, `SquadData` ×9, `TeamFilterEntityData` ×6, `LifeCounterEntityData` ×5,
  `MissionObjectiveEntityData` ×4, `TeamEntityData` ×3, `PatrolOrderEntityData` ×4,
  `SearchAndDestroyOrderEntityData`, `AreaOrderEntityData`, `FollowClosestHumanOrderEntityData`,
  `AutoTeamEntityData` (TamFullTeams, ForceIntoSquad), `HumanPlayerEntityData`.
- Spawners by player type: Team2 AI 81 (73 infantry, 8 in vehicles; 60 start disabled – presumably
  enabled stage by stage through event connections), Team1 AI 3 (friendly AI), human spawners 15
  (Team1 4, Team2 11; 2 enabled at start) with MP `AlternativeSpawnPoints` (e.g. 25 on one spawn).
  Sampled AI spawners: kit `objects/soldiers/us/demolition`, template `defaultsoldier`,
  `SpawnDelay` 36–45 s, `SpawnSoldierFromBeginning` true.
- Tickets: `LifeCounterEntityData` Team1_Attackers `StartingLifeCount` 400.
- Orders are few (patrols, one search-and-destroy with `SpeedState` running and `Aggressive` true):
  Onslaught is scripted co-op against stage-bound defenders, not free-roaming MP bots.

**What it proves:** a real MP game mode (Rush), AI soldiers, AI vehicles and path data run together
in this executable; humans and AI use the same spawn entity.

## 5. Console origin

- `AI/Difficulty.dbx` in the Onslaught levels has the profiles `Ons_Casual`, `Ons_Normal`,
  `Ons_Hard`, `Ons_Hardcore` – the four difficulties of console Onslaught.
- `AI/Settings.dbx` and `AI/Difficulty.dbx` are overridden in the level bundle (the stock versions
  live in `sp_common`).

## 6. AI tuning for MP-sized maps (`AI/Settings.dbx`, stock → Napisal)

| Field | Stock | Napisal |
|---|---|---|
| LoiterActivityDistance | 10 | 280 |
| LoiterAllowedEnemyDistance | 30 | 330 |
| LoiterHumanActivityTime / LoiterMemberActivityTime | 25 | 225 |
| MaxPlayerHurtDistance | 40 | 340 |
| SearchRange | 10 | 30 |
| HitSearchRange | 3 | 13 |
| MaxMobileVehicles | 16 | 32 |
| MaxDynamicObjects | 25 | 32 |
| MaxPathObjects | 30 | 32 |
| MinDistanceToMoveStanding | 8 | 15 |
| MaxDistance (two entries) | 25 / 30 | 85 / 99 |

`Ons_*` difficulty entries: `EnemiesHealthModifier` 0.25–0.5, `HumanHealthModifier` 0.6–1.25,
`AccuracyIncreaseTimeModifier` 0.34–2, `FinalAccuracyModifier*` 0.75–1, `ReadinessReactionTime`
0.5–1.5, `HelicopterHoverTimeMultiplier` 0.5–2, `CriticalHealthJesusModeTimeModifier` 0–1.67, plus
human aim-assist boxes `SnapBoxModifier` (1/1/1 … 2.5/2/2.5) and `StickyBoxModifier` (1/1/1).

## 7. Campaign maps as MP: MP_SP_004GR (Snowblind Rush)

- Campaign terrain and AI/path data of sp_04 with the MP Rush set-up added: description with
  `gamemodes/goldrush` and `AttackerTeam` Team1, `AutoTeamEntityData`, `TeamEntityData` ×3,
  `HumanPlayerEntityData`, `LifeCounterEntityData` ×2, `MissionObjectiveEntityData` ×4,
  `SquadEntityData` ×3, `TeamFilterEntityData` ×6, human MP spawns (Team1).
- AI: 187 `SSAiPlayer` spawners on Team2 (12 in squads, 10 in vehicles, 60 disabled at start;
  sampled ones `Amount` 1, `SpawnDelay` 5, one alternative spawn point), human spawners 4 on Team1,
  `HasAI` true, `HasFlyingAI` true, `SpawnPointManager` set, `MaterialGrid` from MP_012.
- This MP set-up is what a campaign level needs to run as a match: OPFOR's test with stock SP_005
  (no MP entities) stalled in session state 14.

## 8. Relevance for OPFOR

- Test bed: the Onslaught levels are the only real MP layouts with AI and path data – the first
  end-to-end bot experiments can load them from the user's install.
- Design reference: spawner set-ups for AI, stage-wise enabling, AI vehicles, MP-scale AI settings,
  difficulty profiles.
- Import plan: a setup step finds the user's Napisal install and copies or converts what OPFOR uses
  (path data, AI settings, selected level set-ups); OPFOR ships only its own code and patch recipes.

## 9. Onslaught in OPFOR (imported 2026-10-15)

`import_onslaught.bat [Napisal dir]` copies the three Onslaught levels from the user's install into
OPFOR's `game/` and registers them; all three load offline (hostMultiplayerLocal) and run with AI and
path data (session 14 -> 3, AI updating).

What a level from another install needs, besides its folders (`Dist/win32/levels/<lvl>`,
`Package/levels/<lvl>`, `Output/win32/ai/levels/<lvl>`):
1. **Bundle registration:** its entries in `Dist/win32/package.mft` (`BundleSource` blocks with the
   bundles that load with it: its overlay, `mp_common`, `sp_common`, `mp1_common` VO - except ONS_MP_002,
   whose level bundle loads `nam_common` and not `sp_common`, which matters for its AI template) and
   `Dist/win32/bundleManifest` (one line per bundle). `<opfor>/src/tools/merge_manifests.ps1` copies only the
   level's entries (33 blocks, 31 lines). Napisal's `mp_005` ingame change is not taken.
2. **Level description** in `Package/async/startup-00.fbrb` (`Levels/<LVL>_description.dbx`): without
   it the engine crashes during load (state 13, `_stricmp` in the level-name table function at 0x00BD2D30).
   `<opfor>/src/tools/merge_startup.ps1` adds the three descriptions to the shipped bundle; the level list query
   and everything else stay stock.
3. **Data its bundles do not carry** (Isla Inocentes only): the level references stock campaign data -
   TOW Humvee, its firing set-ups, the campaign XM312 firing, the TOW2 vehicle mesh, five Humvee engine
   sounds - that no bundle loaded with it contains (Napisal's own copies sit under
   `Objects/Vehicles/Common/lf/...`, and his `napi_common` / `napi2_common` are not loaded with
   `ons_mp_004`). Missing weapon firing data leaves a `WeaponComponentData` subclass with a null
   reference (+0xD8) and the AI path-data world set-up crashes (in the function at 0x005A5A00). A reference closure over
   the level's converted data found exactly 10 entries, all in stock `sp_005`;
   `<opfor>/src/tools/campaign_fill.ps1` builds `Dist/win32/levels/opfor_ons_mp_004/level-00.fbrb` from the
   user's own sp_005 bundles and adds it as a load target of `ons_mp_004`'s level bundle.

Not needed: `napi_common`, Napisal's menus (same content as stock), `database.dbmanifest` (identical).

**Provenance confirmed:** all six Onslaught `pathdata.hpd` files (infantry / vehicle) are byte-identical
to the console Onslaught DLC's (Xbox 360 Update #2 and #3, [../BFBC2_CONSOLE_RESEARCH.md](../BFBC2_CONSOLE_RESEARCH.md) §8). The console
packages also hold the fourth map, **Nelson Bay (`ons_mp_008`)**, with its path data; its level bundles
are console builds, so a PC Onslaught Nelson Bay means porting the Onslaught set-up onto PC MP_008 the
way Napisal did for the other three.

OPFOR's Server Browser lists an "Onslaught" row for each imported map (`maps.ini` `Onslaught=` keys,
shown as the map's Rush entry, starting the ONS level).

**Missing sector offsets (2026-10-20):** the ports carry DICE's console path data but none of the
`Precomputed/<kind>/SectorOffsets` assets DICE's console level bundles have (ONS_MP_002: -3,-7). The engine then
uses 0,0 and AI route requests from some sectors fail (ONS_MP_002: sector 0x30a, half the first wave's units).
Supplying the values (OPFOR `[dev] sector_offsets`) fixes it. A likely part of why the ports' AI was called buggy.
Their objectives are the PC Rush set (`mpobjective` with dish / wall-mount props, as stock MP_002), not the
console layout DICE's path data was made for. Details: OPFOR's [MP_APPLICATION_LOG.md](../MP_APPLICATION_LOG.md).

**No squads (2026-10-21):** DICE's levels group their AI spawners in `SquadEntityData` (BaseReadiness, SquadId,
Soldiers; listed in LevelData.Objects; orders reference them); Napisal's ONS_MP_002 has none, and its AI spawners
carry multiplayer player kits and the defaultsoldier template (DICE's AI spawners set AI kits and AI templates
instead - an earlier reading that they set none was wrong; see below). His AI aim at the
player and never fire. Adding squads with RLCombat (OPFOR's apply_combat_squads.py) did not make them fire, so the
missing squads are not, alone, the cause.

**MP kits and the DefaultSoldier template (2026-10-21):** his AI spawners carry multiplayer player kits
(us/assault ...) and the DefaultSoldier template; DICE's AI spawners carry AI kits (ons_ru_ai/*, sp_ru/*) and real AI
templates (ons_templates/*, spawntemplate_enemy_*). DefaultSoldier's sensing (DebugText "FAIL No Template") has a
combat field of view of 0 and no alert range - the leading candidate for "aim, never fire". DICE's ONS AI kits and
templates are not in the PC data, which is presumably why he used these.

**The AI template is the cause; packing it is the fix (2026-10-21, OPFOR test A'):** DefaultSoldier is an sp_common
partition, and ONS_MP_002's level bundle loads its own bundles, mp_common and nam_common - not sp_common - so the
template most likely does not resolve there at all. Packing DICE's campaign grunt template chain
(SpawnTemplate_Enemy_Grunt -> Enemy_Grunt_Sense, Enemy_Grunt_Bhv, from the user's own sp_common) into the level's
own bundles and pointing the 28 enabled AI spawners' Template at it made the AI fire and advance on the objectives
(first launch).

**The other maps (offline audit, 2026-10-21):** ONS_MP_002 is the only one of his levels whose level bundle does not
load sp_common (its package.mft block lists nam_common instead). Isla Inocentes and Atacama load sp_common, so their
DefaultSoldier resolves - but DefaultSoldier is itself the placeholder ("FAIL No Template", combat field of view 0),
so their AI are expected to aim and not fire as well (not yet play-tested). On Atacama he packed DefaultSoldier
and SpawnTemplate_Enemy_DeafNotBlind into the Package bundle, but the spawners point at DefaultSoldier. Both maps
need the Template swap, not a pack. OPFOR's Nelson Bay uses DICE's console templates and AI kits. The step-by-step
procedure is OPFOR's [ONSLAUGHT_PROCEDURE.md](../../../procedures/ONSLAUGHT_PROCEDURE.md).

**In OPFOR's import (2026-10-21):** each level gets its two SectorOffsets assets written by OPFOR (values from the
path data's own sector ids; Name `Levels/<LEVEL>/Precomputed/<Kind>/SectorOffsets`, appended to its level bundles),
and the template is decided per level from its package.mft load set - pack+swap where sp_common is not loaded
(ONS_MP_002), swap where it is (ONS_MP_004, ONS_MP_005GR), skip where the spawners already use real templates
(Nelson Bay). ONS_MP_002 and ONS_MP_004 then play with moving, firing bots and no developer option.

## 10. Console Onslaught Nelson Bay (ons_mp_008) - work in progress (2026-10-15)

`<opfor>/src/tools/onslaught/console_onslaught.py <OPFOR> <Xbox Update #3 package> ons_mp_008 mp_008` builds the
fourth Onslaught map from the console DLC (the user's own Xbox files) on PC Nelson Bay, with
`tools/DbxEdit.exe` (binary DBX editor: exact round trip on 47,919 game files; replace, replaceprefix,
drop, dropfield, graft). Findings, each fixed in the builder:
- Binary DBX and path data are the same format on console and PC; resources (meshes, physics, audio) are not.
- World data comes from the PC map: the console terrain / static / rigid / middle-growth / forest groups are
  replaced by the PC map's (grafted with their members); material grid (same object ID on both) and cull
  trees re-pointed; weather re-pointed to the PC map's own (the console level uses the Conquest weather).
- Console soldier blueprints cannot load on PC (console field InputActionMaps vs PC InputMapping): Onslaught
  AI soldiers map to the campaign SP_RU soldiers, the Onslaught US kits to the MP US kits (by type).
- Data the level needs that PC has in a campaign bundle is taken from there (BMD3_Adv in sp_005), console
  data only where PC has none (Onslaught game mode, AI templates, teams); console-only fields
  (AutobalanceTeams, LoseOnWholeTeamDead) removed; music cues and the position-smoke effect dropped.
- The PC map's bundles carry *deleted* markers for shared data its own mode does not use (Nelson Bay
  deletes the Kord and BMD3 firing data) - stripped in the Onslaught copies.
- The level's own data (SectorOffsets, model groups) is looked up under the loaded level's name: console
  Precomputed data included; PC sub-files moved to Levels/ONS_MP_008/.

Status (later 2026-10-15): loads to in game with the AI running (state 3, AI update every frame, player
spawns). What it took, after the status above:
- Busy-wait fixed Napisal-style: the PC sub-files are copied (not moved) under Levels/ONS_MP_008/ with new
  partition GUIDs, the originals stay.
- PC client Nelson Bay is not a usable base for an AI level: its static-group physics lack the parts the
  AI-side set-up (the function at 0x008F4720) looks up. The official Linux dedicated-server build (R34) has them, plus
  materials_linux; its level, renamed and given the console AI LevelData fields, loads to state 3.
- Merge = Linux level, every non-world instance dropped, every non-world console instance grafted
  (3,236 grafts), console LevelData fields copied over (Objects, EventConnections, VoiceOvers,
  DestructibleLocalPathfindingParts, GameMode, teams, RichPresence, ...). Two bugs fixed:
  - The console Objects list still named the console envmap (not in the file): the Md5Buffer pass over
    LevelData Objects (the function at 0x006EFBC0) takes the null entry and faults at 0x6EFF8A (an instruction
    inside that function). Re-pointed to the Linux envmap; the Linux terrain, forest and three model groups added
    (DbxEdit `additem=`).
  - The drop list removed the mesh entities and physics data the kept world groups refer to (49 null
    MeshEntityType, 4 null PhysicsData); a model-group entity constructor (the function at 0x008FC260) faulted on it
    (fault address 0xAF7144). Everything reachable from the kept world instances is now kept.

Play test (user, 2026-10-15): "seems to play fine", but houses and cars turned transparent while moving.
- `ReferenceObjectData.Enumeration` is the object's slot in the level's static cull tree (`StaticCullTree_Client`
  / `_Exclusive`, referenced from LevelData). The values are unique per level, and 0 means "not in the
  tree" (dynamic props such as chairs and oil drums). PC and Linux Nelson Bay use the same object GUIDs
  but different slots for 1,142 objects.
- The merged level used the Linux cull trees with the console objects' slots: none of the 438 objects it
  shares with the Linux level by GUID had the Linux slot. So the client culled each object using another
  object's bounds.
- Fix (`enum_map.py` → `enum.cmd`, DbxEdit `setfield=`): every object takes the slot of the same object
  in the Linux level, matched by GUID (438), else blueprint + position (1,047), else the nearest unused
  same-blueprint object within 50 m (6). Objects with no counterpart get 0 (16 console-only placements).
  The result has 1,378 slots changed and no duplicate non-zero slot. Re-test pending.
- Napisal's maps: Valparaiso and Isla Inocentes use byte-identical copies of the PC cull trees, but
  1,073 of 1,292 and 1,319 of 1,632 objects carry other slots, so the same glitch is expected there.
  Atacama ships its own cull tree (272,433 bytes vs PC 271,425) and still needs checking.

Next: re-test, then fold the merge into the builder and the import step (Xbox package + Linux server
data from the user's own copies) and enable the maps.ini row.
