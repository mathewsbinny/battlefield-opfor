# WW2 loading screens and voice-over: research (2026-11-14)

> **KB4 (2026-11-28):** cleaned public copy of the private source (`<private>/opfor-research/research/WW2_LOADING_SCREENS_VO_RESEARCH_2026-11-14.md`); decompiled code, decompiler auto-names and reconstructed script removed, every fact, finding, decision, date and address kept. The original's reconstructed lines of the loader movie's script (section 1.1) are described in words. Correction already recorded: ETNone is 124, not 123 (the enum has 125 entries; [WW2_VO_EVENTS_RE_2026-11-14.md](WW2_VO_EVENTS_RE_2026-11-14.md) section 1, spec SND-EVT-1, contradiction K24 in [../../../issues/contradictions.md](../../../issues/contradictions.md)).

Read-only research for the Pacific War levels (Wake Island, Guadalcanal, Iwo Jima installed; Coral Sea built). Covers
gap-analysis items U10 / M10 / G6 (loading screens) and A6 / G10 (multiplayer voice-over, Japanese call-outs). Nothing
in `game/` or in the project was changed. All findings come from the user's game copy, OPFOR's staging
(`<opfor>/work/ww2/install*`) and BF1943's extracted Xbox bundles (`bf1943import.Source(default_source())`).

---

## Part 1 - Loading screens

### 1.1 How BFBC2 draws its multiplayer loading screen

There are two layers.

1. **Background picture (every MP level).** The loader movie `Menu/loading_mp` (in each `loader-00` bundle;
   `nam_common`'s copy is the one the WW2 levels load) runs `initLoadingScreen`. Read with the suite's APT dumper
   (`bfbc2-console-readers/apt/apt.py dump`, around offset 0x000E82), it does this:
   - it asks the engine interface for the map info and takes the first entry's name;
   - it cuts that name at the first `_NAME` and keeps the part before it;
   - if that part is not empty, it sets the background image to `Awards/images/loadingScreens/` followed by that part
     (the image manager turns this into an FSCommand `loadTexture`);
   - it then makes the background visible.

   The name it reads is the level description's `Description.Name`, which is the map-name localization key. Every stock
   name follows the pattern: `NAM_MP_002_NAME` -> `nam_mp_002`, `MP_005_NAME` -> `mp_005`, `BC1_OASIS_NAME` ->
   `bc1_oasis`, `MP_SP_002...` -> `mp_sp_002`. The textures are in the on-demand awards bundles:

   | Bundle | Pictures |
   |---|---|
   | `Dist/win32/async/ondemand_awards-00.fbrb` | `awards/images/loadingscreens/mp_001`...`mp_012`, `sp_01`...`sp_09` (with _a / _b) |
   | `Package/async/ondemand_awards-00.fbrb` | `nam_mp_002/003/005/006/007`, `bc1_oasis`, `bc1_harvest`, `mp_sp_002/005`, `nam_any` (512 x 256 collage) |

   **Format (every map picture):** a PC ITexture with the on-demand wrapper (`RES\x02` + `ITexture` padded to 56 bytes,
   payload size twice, then the payload). Header: version 3, type 0, **format 0 (DXT1), flags 1, 1280 x 720, one mip
   level** (460,800 bytes of blocks; 460,956 bytes in all). The size is not a power of two. The format matches
   `texwrite`'s award-image layout except for the size.

2. **Bink flythrough (Rome maps only).** `Description.LoadingMovie` names a `Render.BinkMemoryAsset` (for example
   `Levels/MP_005/UI/MP05_RUSH`: `Bink = Levels/MP_005/UI/MP05_RUSH.bik`; the partition is in `startup-00` and in the
   level's bundles, and the `.res` is in the level's `loader-00`), shown at `LoadingMovieTopLeft` 0/0 with
   `LoadingMovieDimensions` 1280/720. **Every Vietnam, BC1 and MP_SP description has `LoadingMovie` null**, so those
   maps show only the still picture. `LoadingScreens` is an empty array in every MP description.

3. **The panel on top** is `Menu/loadingscreen_mp`. It shows:
   - the map name (`getMapName`, the same map-info name, localized);
   - the game mode (`MP_LOADING_GAME_MODE_CQ` ...);
   - the objective text (`getMapDesc` picks `MP_LOADING_OBJECTIVE_CQ` / `_GR_n` / `_TDM` by mode, not the
     description's `Description` field);
   - the team names (the key `MP_LOADING_TEAM`, then the game-mod string from `getGModStringExtensino`, then
     `_CQ_n`, which reads `MP_LOADING_TEAM_PW_CQ_n` in Pacific War: US MARINES / IMPERIAL JAPANESE NAVY, already done);
   - server info and the server banner;
   - a conquest flag icon, `crateIcon`. When `extern.gameMod` is 1 it uses the frames `friendly_nam` / `enemy_nam`.

### 1.2 What the WW2 levels hold now

`<opfor>/work/ww2/install/desc/WAKE_ISLAND_S_description.xml` is built by `wake_install.description()` from
`NAM_MP_002CQ_description`. Guadalcanal and Iwo Jima get the same treatment through `ww2_level_install` binding
`DESC_SEED` / `DESC_TITLE`:

- `Description.Name` = `WAKE ISLAND` (literal text, `DESC_TITLE`). **Because there is no `_NAME`, the cut finds
  nothing and no picture is ever requested.** This is the root cause of U10 / M10: the black background is caused by
  the name, not by the missing BF1943 movie (the loader skips the picture when the cut-off name is empty, and any other
  result names a texture that does not exist).
- `Description.Description` = `WAKE ISLAND 1943 - WW2 TEST BED`, a literal. The loading panel does not show it.
- `LoadingMovie` null (inherited from Vietnam's description, which is correct for this style); `LoadingScreens` empty.
- `Music` = BF1943's `bmus_jploadingloop_wave` (ported, A2).
- `RichPresence` still reads "Playing Vietnam" / `NAM_MP_002` (cosmetic, unrelated).

### 1.3 BF1943's own loading pictures

From `ww2_levels.py` `load_image`, all in `levels/<lv>/ui/multiplayer-00.fbrb`:

| Asset | Console header |
|---|---|
| `levels/wake_island_s/ui/load_image_wake` | XenonTexture, **format 9 (32-bit A8R8G8B8), 1024 x 512, 1 mip**, 2,097,244 bytes |
| `levels/guadal_canal/ui/load_image_guadal` | same |
| `levels/iwo_jima_s/ui/load_image_iwo` | same |
| `levels/coral_sea/ui/load_image_coral` | same |

The suite does not convert format 9 (`texture.convert` raises "format 9 (32-bit) is not converted"). I decoded it here
by untiling with `texture.tiled(x, y, pitch=1024, log_bpp=2)` on texels (not blocks) and taking bytes as A, R, G, B
(big-endian ARGB). Alpha is 255 throughout, and the picture is correct (Wake: an aerial view of the atoll under
clouds). There is no byte swap for 32-bit texels. BF1943's `menu/loading_mp_cq` is a Scaleform SwfMovie (159 KB) that
APT cannot use. The `textures/ui/startupsplash/islands_splash1-5` partitions exist, but their `.res` files are not in
the extracted source. None of this is needed.

Style difference: BF1943's pictures are 2:1 clean renders. BFBC2's are 16:9 at 1280 x 720. Vietnam's are graded like
aged photographs (sepia / green tint, paper grain, dark vignette). Rome's are clean in-engine shots.

### 1.4 Build plan

1. **Pictures (new producer `<opfor>/src/tools/ww2/ww2_loading.py`, or a function in `pictures.py`, which already writes
   on-demand award textures).** For each level in `ww2_levels.LEVELS`:
   - Read `level.load_image + '.res'` from the BF1943 source and decode format 9 as above. The decoder belongs in the
     suite, in `bfbc2-console-convert/texqa.read_xbox` / `texture.py` (format 9 -> PC format 9 B8G8R8A8, or decoded
     pixels), with a test.
   - Fill 16:9: scale 1024 x 512 to 1440 x 720 (x1.40625, Lanczos) and crop 80 px from each side to 1280 x 720. The
     alternative is to fit by width (1280 x 640) and pad 40 px above and below with the vignette.
   - Optional "BFBC2 look", user's choice: Vietnam's grade (desaturate / tint, grain, vignette), matched on
     `nam_mp_00x` statistics. The default is BF1943's picture as is (a fidelity rule), with the grade as an option.
   - Encode DXT1 with one level: `texwrite.resource(0, 1, 1280, 720, [texwrite.dxt1(rgb)])`. `texwrite.texture()`
     refuses non-power-of-two sizes, but `dxt1()` works on 4 x 4 blocks. Then apply `texwrite.wrapped(...)`.
   - Output: `<opfor>/work/ww2/loading/awards/images/loadingscreens/<lv>.res` (`wake_island_s`, `guadal_canal`,
     `iwo_jima_s`, `coral_sea`), plus a PNG preview. QA: re-read the result with `texqa.read_pc`, check the PSNR against
     the scaled source, and confirm the size is 460,956 bytes.
2. **Name keys (`names.py`).** Add `WAKE_ISLAND_S_NAME` = "WAKE ISLAND", `GUADAL_CANAL_NAME` = "GUADALCANAL",
   `IWO_JIMA_S_NAME` = "IWO JIMA" and `CORAL_SEA_NAME` = "CORAL SEA" to a new dict included in `pairs()`. Optionally
   add `<LV>_DESC` keys with BF1943's map blurbs, for the menus that show the description.
3. **Description (`wake_install.description()`, bound per level by `ww2_level_install.py`).** Set `Description.Name`
   to the level's `<NAME>_NAME` key instead of `DESC_TITLE`, so the prefix equals the level folder in upper case and the
   loader asks for `Awards/images/loadingScreens/WAKE_ISLAND_S`, which matches the lower-case entry. Keep `LoadingMovie`
   null (Vietnam style). Optionally replace `Description` with the `_DESC` key. Update `tests/test_ww2_levels.py` (it
   asserts `DESC_TITLE == 'WAKE ISLAND'`).
4. **Install (`wake_install.build_shared`).** Add the pictures to the `od` dict:
   `{'awards/images/loadingscreens/<lv>.res': ('ITexture', path)}` for every installed level (the shared on-demand
   patch is already built once for all levels). Extend `WW2_ENTRY` (the `ww2_marks` backup-pollution check) with
   `awards/images/loadingscreens/(wake_island_s|guadal_canal|iwo_jima_s|coral_sea)`. Add a check to `verify` that each
   installed level's picture is in `ONDEMAND`.
5. **Menu / Flash side: nothing is needed for the picture** (the loader's own code loads it). Optional work:
   - `crateIcon` shows Vietnam's flag icon when gameMod is 1. A Pacific frame would need an `aptgraft` edit of
     `loadingscreen_mp` (new image character plus atlas entry) in `wake_ui.py` `MOVIES['loader']`.
   - Check the main menu's map pictures (`getMPMaps` -> `MapImageTexture`) in the Pacific War menu (`menu_install.py`)
     separately.
6. **Check in game:** Wake, Guadalcanal and Iwo Jima show their picture, the localized name and US MARINES / IMPERIAL
   JAPANESE NAVY. Server-browser rows and the Pacific War map list still show "WAKE ISLAND" (they read the localized
   key). Check `server_browser.cpp` / maps.ini consumers that might print the raw Name.

---

## Part 2 - Voice-over and call-outs

### 2.1 What is ported (wake_vo.py, `<opfor>/work/ww2/vo/report.txt`)

BF1943's single `Sound/VO_Triggers/VO_Triggers` VOAsset has 74 events across 22 event types. Its lines are merged
into BFBC2's `VO_EN` (+126 lines) and `VO_Common` (+40), and 476 waves are converted (EN/MP Beach_MP_US, Beach_MP_Jap,
Beach_Tutorial; Common/MP/Beach_MP_Jap). The level's `VoiceOvers` lists only this asset (75 lines). The kits' `VOTypes`
are set to exactly one person each, Beach_US `1d511415` or Beach_JP `32c03542` (`wake_install.kit_voices`).

| Status | Event types |
|---|---|
| Kept (10) | ETAvengeKill, ETIncomingGrenade, ETReachTicketPercentage, ETSoldierKilled, ETSpottedObject, ETThrowGrenade, ETTicketsLow, ETTicketsMirror, ETVehicleKilled, ETWonCapturePoint |
| Mapped (4) | ETEnterVehicle -> ETPlayerEnterEntry; ETOrderAttackEnemy / ETOrderAttackNeutral -> ETPlaceAttackFocusPoint; ETOrderDefend -> ETPlaceDefendFocusPoint |
| Dropped (8 types, 16 events) | see 2.2 |

### 2.2 The 8 dropped events: why, and what could raise them

The reason for every drop is the same: BFBC2's `VOEventType` enum has no such name. The enum's type table is at
`.rdata` 0x01C33688 to 0x01C34228 (24-byte entries, name string at +0). It runs from ETLoiteringSquad (0) to ETNone
(123; corrected to 124 by the VO events study). The order probably equals the value, which would give
ETWonCapturePoint = 0x3E, ETLostCapturePoint = 0x3F, ETRoundWon = 0x40, ETRoundLost = 0x41, ETTicketsLow = 0x42 and
ETSoldierKilled = 0x11.

| BF1943 event | Line(s) (Source) | Proposal |
|---|---|---|
| ETHeadshotKill | BVOX_*_HeadShot (inflictor) | No BFBC2 event, and no condition can tell a headshot. **DLL:** on a headshot kill (the kill feed already knows), raise a spare enum value that WW2 levels never use, e.g. ETTracerDartAttached (3) or ETLaserDesignator (1). wake_vo maps ETHeadshotKill to that spare value |
| ETRoadkill | BVOX_*_RoadKill | Data approximation: ETSoldierKilled + VOVehicleParam(PEInflictor, car / tank) + listener. But vehicle-gun kills would match too. **Exact: DLL carrier** on collision-damage kills |
| ETPlacedExplosive | BVOX_*_TnT | **Data, to test:** ETSoldierFire + VOWeaponParam(PEInflictor, BF1943's TNT weapon type `788832c0`, already used by TntKill). Needs the WW2 TNT weapon's VO weapon type to match that type |
| ETVehicleRepaired | BVOX_*_Repped | No "repaired" event (ETOrderLetMeRepair is the offer before a repair). **DLL carrier** when a repair brings the vehicle to full health |
| ETAwayGrief, ETHomeGrief | BVOX_*_AwayGrief / HomeGrief (SInflictorFriend) | Flag-loss lines. **ETLostCapturePoint** exists in the enum. Map one event with two 50% groups (Home / Away). This works only if BFBC2 raises it (see 2.4); otherwise use a DLL carrier on flag loss (the DLL already tracks flags for the HUD) |
| ETSoldierSpawned | BVOX_*_MapS (SInflictorFriend) | No spawn event. **DLL carrier** on spawn (or leave it out) |
| ETSoldierEnableParachute | BVOX_*_BailedOut | BFBC2 has no parachute. Leave it out until bail-out / parachutes exist (air-raid / plane track). ETOrderBailOut is a different meaning (an order) |

Lines with **no trigger at all** in BF1943's asset are probably played by BF1943's game-mode code:

- `bvox_*_generic_win / _lose` and per-map `bvox_*_wakeisland_win / _lose`, `guadalcanal_*`, `iwojima_*`. These can go
  on **ETRoundWon / ETRoundLost**: a per-level trigger asset (e.g. `sound/vo_triggers/ww2/<lv>_gameinfo`) with the
  map's lines, added to each level's `LevelData.VoiceOvers` next to the shared asset. This works only if BFBC2 raises
  those events (2.4).
- `bvox_*_multikill`: no event; a DLL carrier would be needed.

**Known data gap in the mapped events.** The six squad-order events condition on persons in `Sound/VO/VO_Types`
(`5af5cfa6`, `1d71da62`), which neither game has, and wake_vo writes those references as null. Whether a null
VOPersonParam matches every soldier or none is untested. The safer fix is to retarget them to Beach_US / Beach_JP.

### 2.3 Japanese call-outs and how BFBC2 picks a voice

- **Voice choice.** A soldier's kit blueprint carries `VOTypes` (a list of VOPerson types). Each trigger's
  VOPersonParam (inflictor / victim / listener) matches against that list. Vietnam kits list a class person plus a
  nation person (e.g. `4d0d82f0` US, which 122 conditions of `NAM_VO_MP_US_Generic` use). Lines resolve through
  `VO_<lang>` (language-specific) or `VO_Common` (foreign-language soldiers, e.g. `Common/bc2_ru`, `Common/bc2_jp`).
- **BF1943** has no soldier battle chatter. All its MP VO is the bvox call-out set above. The Japanese side's lines
  exist twice: the English-language folder `EN/MP/Beach_MP_Jap` (47 stems) and Japanese speech in
  `Common/MP/Beach_MP_Jap` (40 stems, no squad-order / win / lose lines). **The same 40 hashed names are in both
  merged banks.** These are the only collisions in the merged EN + Common banks, so which one the game plays (English or
  Japanese for the IJN side) is decided by the engine's lookup order. That order is unverified, and is the actual
  "Japanese speech untested" item.
- **BFBC2 already ships Japanese soldier chatter** from the WW2 campaign prologue (SP_01):
  `Sound/VO_triggers/SP/Japanese/VO_SP_JP_Generic` (`Dist/win32/levels/sp_01/level-00.fbrb`). It has 15 event types:
  ETContact, ETHeardObject, ETSpottedNewEnemy, ETSpottedKnownEnemy, ETReacquiredEnemy, ETReadinessChangeAlert,
  ETSoldierFire x2, ETSoldierReloading, ETSoldierTakingCover, ETSoldierLeavingCover, ETIncomingGrenade, ETManDown,
  ETSoldierKilled x2, ETMeleeAttack, ETProjectileImpact x3.
  - **19 of its person conditions are Beach_JP**, the person our JP kits already carry.
  - Its 17 lines `voai_jp_*` are in `VO_Common` (tree path `Sound/VO/Common/bc2_jp/ge/v/`, 20 entries, already in the
    merged bank).
  - Its waves are in `Dist/win32/levels/mp_common/vo/<lang>-00.fbrb` (44-byte stubs) with their data in
    `streaming_sounds-00.fbrb`. They already ship with multiplayer.
  - Several of its events are AI sensing events (Contact, Heard, Readiness), which suits the bots.
  - `ons_mp_005gr` already carries this asset (an OPFOR precedent).
- For the US side, `VO_SP_WW2_Squad_Generic` (SP_01) is English WW2 chatter, but it speaks through the named campaign
  squadmates (Faraday / McKee / Owens persons; only 10 conditions are Beach_US). The MP-useful choice is Vietnam's
  `NAM_VO_MP_US_Generic` (medic / ammo / repair requests, reloading, man down, spotted, revive).
- BFBC2 has no Japanese lines for the MP request events (ETOrderRequestMedic, ETOrderRequestAmmo and so on), so the
  IJN side stays silent on those.

### 2.4 Plan

1. **Verify that the kept and proposed events are raised** (this blocks the data work). No stock BFBC2 MP trigger set
   uses ETWonCapturePoint, ETLostCapturePoint, ETRoundWon / Lost, ETTicketsLow, ETTicketsMirror or
   ETReachTicketPercentage. BFBC2's own capture and ticket VO uses gameinfo events (ETGainedReinforcements,
   ETCommentFightHarder ...). So the enum names exist, but the raise sites may not. RE step, with REA on
   `BFBC2Game.exe`: find the VO event dispatch (xref the VOEventType table and the `VOEvent` / `VOAsset` type info),
   add a `[debug] vo_probe=1` DLL logger for every raised type, and play a round. Any event that is never raised moves
   to a DLL carrier. (Answered statically the same day: [WW2_VO_EVENTS_RE_2026-11-14.md](WW2_VO_EVENTS_RE_2026-11-14.md).)
2. **wake_vo.py:**
   - `EVENTS`: ETPlacedExplosive -> ETSoldierFire (with the weapon condition kept); ETAwayGrief / ETHomeGrief ->
     ETLostCapturePoint (if raised); ETHeadshotKill / ETRoadkill / ETVehicleRepaired / ETSoldierSpawned -> spare
     carrier values (only once the DLL raises them).
   - Retarget the null `VO_Types` persons to Beach_US / Beach_JP.
   - Write per-level gameinfo assets for the win / lose lines on ETRoundWon / ETRoundLost.
   - Keep the test that every value written is an exe enum name.
3. **Japanese chatter:** port `VO_SP_JP_Generic` with dbxport (same templates as the stock trigger sets; its lines and
   waves already resolve) into `ww2_common` or each level, and add it to `LevelData.VoiceOvers` in `wake_install`'s
   level edit (`edit_level`, next to BF1943's asset). JP kits need no change (Beach_JP).
4. **US chatter (optional, user's call):** add `NAM_VO_MP_US_Generic` to `VoiceOvers` and give the US kits
   `VOTypes = [Beach_US, the Vietnam US nation + class persons]` in `kit_voices` (Vietnam's US voices, period-neutral).
5. **Decide the IJN language:** test which bank wins for the 40 colliding hashes. If English plays and Japanese is
   wanted (BF1943's default for every language except JP), drop the 40 `BVOX_Jap_*` tree entries from the merged
   `VO_EN` in `wake_vo.bank()`.
6. **Check in game (unattended playtest):** captures, ticket thresholds, a grenade throw, a TNT placement, a JP soldier
   reloading or spotting (Japanese speech), and bots' contact chatter.

### 2.5 Files

- Producers: `<opfor>/src/tools/ww2/wake_vo.py` (events, banks, waves), `<opfor>/src/tools/ww2/wake_install.py`
  (`edit_level` VoiceOvers, `kit_voices`, `build_shared` / `od`, `description`), `<opfor>/src/tools/ww2/ww2_level_install.py`
  (per-level bindings), `<opfor>/src/tools/ww2/names.py` (keys), `<opfor>/src/tools/ww2/pictures.py` / new
  `ww2_loading.py` (loading textures), `<opfor>/src/tools/ww2/wake_ui.py` (optional loader movie edit).
- DLL (carriers, probe): `<opfor>/src/dll/gamemode.cpp` area.
