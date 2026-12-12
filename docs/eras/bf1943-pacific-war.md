# Battlefield 1943: the Pacific War (era 2)

**Status:** written; checked 2026-11-28 (KB1); eras split 2026-12-07 (BF43-ERA).

## In short (2026-11-28)
- **project-opfor-bfbc2 (where the port was built).**
  - Wake Island, Guadalcanal and Iwo Jima play there as Conquest, and Coral Sea as Air Superiority. All four were
    installed and played in unattended test runs by 2026-11-14.
  - No WW2 feature has been added since the small items of 2026-11-16.
  - Since then the pipeline has moved onto the suite's Rust core (rounds OR1 to OR15). Each move was proven
    output-identical. After round WW2-ORC1 (2026-11-23) the rebuild oracle is 7,945 files and the install oracle
    21,149.
- **battlefield-opfor.**
  - Mode 2 (`bf1943`, matchmaking id `PACIFIC`, label `BFBC2143`) rides on engine mode 1 until GM2 patches the
    native eras.
  - It boots BF1943 with the native Xbox 360 menu routed (bfo-fix, switchable) and its own fonts. The boot hang
    after a resolution change was fixed in bfo-fix / bfo-fix2.
  - Its host carries OPFOR's WW2 mechanics, ported from OPFOR's module (below).
- **Open:**
  - bots and path data (G1);
  - vehicle and plane AI (G2);
  - the air raid (G3, **on hold**; its content on an unmerged branch);
  - the Dx9 shader port (G22, **on hold**);
  - awards (G15: decided, table built, engine not built);
  - every "built, to check in game" item, since in-game tests have been paused since 2026-11-20.
- **Where it is going:** under the three-repo plan (2026-11-27), the WW2 pipeline migrates from project-opfor-bfbc2
  into xenolith, and battlefield-opfor is rebuilt on it. The two BF1943 repositories (project-opfor-bf1943,
  operation-rising-sun) were retired the same day ([../architecture/retired-and-planned.md](../architecture/retired-and-planned.md)).

## The live run (round VR3, 2026-11-28)
- **Menu:** the native Xbox menu shows with text on PLAY NOW, SQUADS, STATS, OPTIONS and LEADERBOARD (V6); four rows
  still show raw keys (`MENU_TITLE_PRIVATEMATCH`, `_ACHIEVE`, `_BUY_FULL`, `_ARCADE`), a "Test" sticker covers the logo,
  and an X prompt has no label.
- **Wake Island fails in the load:** the null-group guard at 0xF9CAA0 still fires 108 times even with the translated
  icon data installed (109 groups, 160 infos in `mp_common` and `ww2_common`), then the game crashes at 0xF90DD4.
  FIX7a is investigating (its hypothesis, an upper-case reference defect like BFBC1's, does not apply: the Wake level
  references are already lower case, FIX7b).
- **Stale install (AUD-FIX1):** the installed Wake `level-00` still holds the older converter's output for 17 L8
  textures (wrong small mips); the current WW2 pipeline's staged copy is clean, so the fix is to reinstall Wake and
  re-run the shader step. The audit's other BF1943 counts: 116 items defect-found, 82 proven, 37 texture names with
  more than one content (17 of them this).
- **Console services (XBM34-0):** 75 of the 135 console service rows are BF1943's; the profile handshake, saves,
  trophies and platform strings are planned as XBM3.

## Content (BF1943, XBLA)
- **Bundles and levels:** 85 bundles and five levels: Wake Island, Guadalcanal, Iwo Jima, Coral Sea (Air
  Superiority) and a tutorial, left out completely by ruling (2026-11-15).
- **Factions.** BF1943's own texts name them **US MARINES** and **IMPERIAL NAVY**; its data calls the Japanese team
  `ru`. The port's texts show **US MARINES** and **IMPERIAL JAPANESE NAVY**, short US / IJN (`<opfor>/src/tools/ww2/names.py`).
  The user's kit plan calls the Japanese side the IJN Special Naval Landing Forces (SNLF), the navy's infantry.
- **Kits.** BF1943 has three kits a side (Rifleman, Infantry, Scout). The retired Pacific War used BFBC2's four
  classes ([WW2_KITS.md](../plans/opfor/WW2_KITS.md)): Assault, Demolition, Support and Recon (contradiction K29).
  Since the baseline of 2026-12-04, BF1943 Vanilla has BF1943's own three kits and BF1943+ four (BF43-SETUP-01).
  - BF43-FIX-03 (2026-12-04): BF1943's own deploy screen (`Menu/igm_mp_cq`, the ported Xbox 360 HUD) lists a kit
    only when the team kit's `SoldierEntityData.Name` is `Infantry`, `Rifleman` or `Scout` (its `extern.kits`, which
    the HUD getter answers at case 0x778553 with `[name, index]` per team kit). The installed levels' Pacific War
    kits (`KIT_ASSAULT_NAM` ...) matched none, so the screen sent `selectKit('undefined')` and nobody spawned.
  - The kit set is data: `crates/opfor-vfs/data/kitsets/bf1943_vanilla.kits` (names, order, weapons by slot, the
    BF1943 kit each reproduces). `opfor-cli era-tags` writes it into every installed BF1943 level (the teams list
    the three kits; each kit's soldier gets its name and weapons); the mode table's `kit_count` (3) comes from it.
    A BF1943+ set is a second file of the same form.
  - Weapons and their values (BF43-FIX-05, 2026-12-06). Each Vanilla kit names BF1943's own kit weapons as the
    installed levels carry them: BF1943's blueprints as the WW2 rebuild converted them, under BF1943's partition
    names where the rebuild kept them (`m18`, `springfield1903`, `wrench`, `wrench_jap`, `k98`, ...; FIX-03's
    stand-ins NAM wrench and Type 38 scoped are gone). The one stand-in left is BF1943's expack / expack_jap ->
    `NAM_Gadget_TNT_WW2`: BF1943's expack is in the player's levels-common only, never converted (it needs the
    weapons producer, BF43-SETUP-04).
    - The rebuild had rebalanced every weapon to BFBC2's conventions (the WW2 balance ruling, now BF1943+ only):
      BFBC2 magazines (Garand 8 x 6, Thompson 30 x 4, Springfield / k98 5 x 5, pistols 7 x 4) where BF1943's own data
      gives endless reserves (`Ammo.NumberOfMagazines` -1), no self-refill on the rifle grenades and the Type 97
      grenade (BF1943: `AutoReplenishMagazine`), BFBC2 damage (Garand 39-28 against BF1943's 55-35), bullet drop
      (`Gravity` -9.81; BF1943's bullets fly straight), rate of fire, sway and zoom. So riflemen and the Japanese
      kits (no sidearm) ran dry (BOT-40 / BOT-42).
    - `opfor-cli era-tags` with the Vanilla set now writes BF1943's own values into each kit weapon
      (`crates/opfor-cli/src/games/bf1943/weaponvalues1943.rs`): from the weapon's `SoldierWeaponData` it follows the
      references both sides share (firing, fire function, projectile, explosion, sway, camera recoil, aiming, zoom
      levels) and copies every value field BF1943's instance has under the same path (BF1943's flat `FireLogic`
      recoil fields are BFBC2's `FireLogic.Recoil`). Kept by rule: presentation tied to the installed meshes, effects
      and materials; the PC platform's input (`UseAutoAiming`, `ZoomType`, `TriggerPullWeight`, rumble); BF1943
      fields BFBC2 has no field for. BF1943+'s overlay copy of each level gets each of those partitions back from
      the level's `.ww2base` (the rebuild's BFBC2-convention values; BF43-ERA-02). BFBC2's engine honours -1 reserves on a
      finite magazine (its M1A2 cannon and Huey rocket pods are 1 x -1 and 4 x -1).
    - The kit bags are BF1943's own already (`DynamicWeaponPickupEntityData`: automatic ammo pickup, 2.5 m, 45 s).
    - `opfor-cli bf1943-weapon-audit <level-00.fbrb> [--source <levels-common-00.fbrb>] [--json <file>]` reports
      every field against BF1943's data.
  - Auto-spawn: the screen sends `selectSpawnPoint('-1')` when no spawn point is picked (the Xbox engine chose
    one). BFBC2's case (0x76DDA0) stores it at HUD +0x271F4 and `doSpawn` (0x764020) asks 0x749660 for that spawn
    point, which gives none below 0, so the request was dropped. The host passes it on as the first spawn point
    whose data team is the player's own (`era_ui`, BF43-FIX-04; BF43-FIX-03 passed 0). The capture points'
    spawners are neutral in BF1943's data: the HUD lists them for both teams, but the server gives each the team
    of its capture point (0 until captured) and refuses a spawn whose spawner team differs from the player's
    (0x72D910). Index 0 on Wake is the neutral airfield, so 0 was always refused; the team's HQ spawner is chosen
    now. The client's list (0x740B10) is not in LevelData order: live on Wake it reads data teams
    `[0, 0, 0, 0, 0, 2, 1]`, so the Allies' carrier is 6 and the Axis' 5. Which point the Xbox picked is still open
    (MENU-X360).
  - Spawn proven live (BF43-LIVE-03, 2026-12-05): with the team pick, a soldier spawns with each of Vanilla's three
    kits on all four levels. The spawn request is message 0x19 (0x23 is the kit configuration); the server's spawn
    (0x555990) returns 1 on the team's own spawner. BF43-FIX-03's run with spawn point 5 picked the Axis carrier
    for an Allied player, which the same team check refused: there is no second refusing check.
  - `[dev] deploy_kit = N` (with `deploy_delay_ms`) makes the host itself select kit N and deploy once the deploy
    screen has been up for the delay (up to three tries), for unattended runs that cannot hold the window's focus.
  - BF43-SETUP-03 (2026-12-04): **two kit sets**, at first chosen in Setup and recorded as `kit_set` in
    `modules/bf1943/manifest.toml`. Since BF43-ERA (2026-12-07) each set belongs to one era, with no choice: see
    "Two eras" below.
    - `bf1943-vanilla`: BF1943's original three kits, shown by BF1943's own deploy screen (`Menu/igm_mp_cq` laid
      over `Menu/igm_mp`).
    - `bf1943-pacific` (BF1943+): the retired Pacific War's four kits a side (`KIT_ASSAULT_NAM`, `KIT_ENGINEER_NAM`,
      `KIT_MEDIC_NAM`, `KIT_RECON_NAM`, BFBC2-donor weapons and their weapon unlocks), captured from the four
      installed levels (identical on all four) into `crates/opfor-vfs/data/kitsets/bf1943_pacific.kits` with
      `opfor-cli kitset-capture`. Its deploy screen is BFBC2's 4-card one: stock `Menu/igm_mp` from BFBC2's
      `mp_common` ingame bundle, with the CV10b kit portraits.
      Not shown yet (live, BF43-LIVE-03): the HUD (BF1943's `hud_root_cq`, laid over `Menu/hud_root`) loads the
      movie part `igm_mp_cq` by name, not `igm_mp`, so the Pacific set still gets BF1943's 3-card screen. Its
      readKits() keeps only Infantry / Rifleman / Scout, so the cards are blank and it sends `selectKit('undefined')`.
      The Pacific kits themselves spawn (host-chosen kits 0-3 on all four levels).
      BF43-FIX-11 (2026-12-06), once BFBC2's screen showed (BF43-FIX-07 / -10):
      - **Empty weapon slots:** the screen's kit rows (HUD getter 0x778750, rows from 0x94E260) are keyed by the
        weapon's own `SoldierWeaponData.Name` and looked up by `UIWeaponData.WeaponName` (0x93C4D0, the map 0x9381F0
        builds from `Menu/shared_config`'s `WeaponData`, the only list era 2 reads). The WW2 rebuild's names
        (`WW2 Garand`, `WW2 TNT` ...) had no entry (MENU-WPN-1), so every weapon slot drew empty. `era-tags` now
        gives every weapon of either kit set an entry in the BF1943 startup's `Menu/shared_config`, copied from the
        entry of its `PersistentWeapon` id (`m1`, `c4`, `ppshv` ...; Vietnam's list first for the Vietnam donors),
        `crates/opfor-cli/src/games/bf1943/weapons1943.rs`. Both kit sets use these weapons, so the switch leaves
        the startup bundle as it is. Live, the slots show the weapon names; their pictures still draw as white boxes
        (the Vietnam donors' too), an open gap.
      - **No spawn:** BFBC2's PC screen deploys from its ENTER BATTLE button (`GoToBattle_btn`'s release ->
        `spawn()` -> `doSpawn`); no pad or key press reached it live (BF43-FIX-10), as on BFBC2 itself (HOST-08,
        the PC screen's pad path). `[dev] deploy_kit` keyed "the screen
        resends its commands every frame" on the mode, so on BF1943+ it waited for a resend that never came; it now
        follows the installed screen and is also checked every frame, whatever the host's scene says (a main-menu
        command landing during the level load leaves the scene at InMenu for the whole match).
    - `opfor-cli era-tags --era bf1943` writes Vanilla's set into the BF1943 levels (kits), the two BF1943 ingame
      bundles (deploy screen, `crates/opfor-cli/src/games/bf1943/deploy1943.rs`) and the manifest; idempotent,
      `--check` aware. `--kitset` is gone (BF43-ERA-01): a level still holding the Pacific set goes back to Vanilla.
    - A fresh install still lacks the Pacific set's content: its soldier partitions (`Objects/Soldiers/WW2_US|JP/*`
      as the Pacific War built them), the WW2 weapons and the Vietnam donor gadgets come from the WW2 rebuild,
      which BF43-SETUP-01 ports; until then BF1943+'s overlay build stops with "not in the bundle" on a level
      without them.
- **Two eras (BF43-ERA, 2026-12-07).** `bf1943` is BF1943 Vanilla everywhere (kits, weapon values, deploy screen,
  menus, bots); Setup and the Hub no longer offer a variant. `bf1943plus` (BF1943+) is an era of its own on the same
  engine mode (`opfor_vfs::EraId`, `crates/opfor-vfs/src/modes.rs`):
  - **Module:** `modules/bf1943plus/` holds only what BF1943+ changes, built by `opfor-cli era-tags --era bf1943plus`
    (or Setup's `bf1943plus-overlay` step, `crates/opfor-cli/src/games/bf1943/plus1943.rs`) from Vanilla's installed
    bundles by the recipe `assets/bf1943plus/recipes/overlay.recipe`: the four `level-00` (Pacific kits, the
    `.ww2base` weapon values), the two ingame bundles (BFBC2's 4-card deploy screen) and the startup (weapon
    presentation). Every other bundle is Vanilla's, read through the router (BF1943+ first, then Vanilla) and
    recorded by hash in `modules/bf1943plus/base.sha256`. Building or removing BF1943+ never writes a Vanilla file.
  - **Install:** optional, not installed by default; Setup offers it as an extra era ("Also install BF1943+").
    The install ledger owns its manifest (`opfor:bf1943plus`) and its overlay files and share list
    (`opfor:bf1943plus:overlay`); `opfor-cli install --uninstall --era bf1943plus` removes exactly those.
    `cache/package-bf1943plus.mft` is written when the module is there.
  - **Play:** its own Hub blade and launcher title (BATTLEFIELD 1943+), `mode=bf1943plus` in `launch.ini`, server
    rows titled `OPFOR 1943+`, and a career of its own (`user/bf1943plus/stats.txt`, separate from Vanilla's).
- **Requires the Vietnam DLC** (the user, 2026-11-28). The WW2 kits are built on Vietnam's kit data (the NAM_US /
  NAM_NVA kits, the M2, the 870, the PPSh, the TT-33, the icons), so Setup offers the Pacific War only when the
  Vietnam DLC is installed. The presence check is round WW2B4 (waits on XM5).
- **Source assets.** The free models and the font the WW2 builders read are in battlefield-opfor's `assets/ww2/`
  (WW2B1), split into parts under 1 MB with a sha256 manifest ([WW2B0 report](../research/rounds/WW2B0_REPORT_2026-11-28.md)).
- **DBX classes:** 497 of BF1943's 515 classes exist in BFBC2. Of the 18 missing ones, the air raid's three are
  registered at run time by a type-map hook. Others are re-expressed: the car horn becomes a horn weapon, as on
  DICE's M151. Some are dropped, such as the part scores (gap analysis V16).

## Port status (project-opfor-bfbc2, the 147-item gap analysis, current as of 2026-11-20)
85 ported, 26 stand-in, 19 partial, 6 missing, 11 not applicable. Nothing has moved since; the WW2 work is on hold
in the user's priority order of 2026-11-19.

| Gap | Severity | State (2026-11-28) |
|---|---|---|
| G1 navmeshes and infantry / water bots, every map | critical | not started. BF1943 ships no path data. WW2 navmesh planning is **on hold** (a WW2 mode in the AI toolkit, so no modern kits). Bot-route planning notes of 2026-11-16 ([WW2_BOT_ROUTES_PLANNING_2026-11-16.md](../plans/opfor/WW2_BOT_ROUTES_PLANNING_2026-11-16.md)) |
| G2 vehicle and plane AI | critical | not started. BFBC2 has no fixed-wing AI, so Coral Sea has no bot play |
| G3 the air raid and bunkers | high | **on hold** (next when the Pacific War resumes): see below |
| G15 awards, postcards, stamps, career | medium | decided 2026-11-15. BF1943's award table is generated (`<opfor>/src/tools/ww2/ww2_awards.py`, nothing installed). The award engine is not built. The award stings already play |
| G20 vehicle sounds | low | built 2026-11-15, not heard yet |
| G22 the Dx9 shader port | deferred | **on hold** (planned at 24-35 days, [WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md)) |
| G23 bazooka rendering | low | the user's choice among five options (on hold) |

**Done by 2026-11-15:** G4 Air Superiority and G5 repair stations (both 2026-11-14), loading screens, landing gear,
the DMZ, menu music and stings, voice-over events and Japanese call-outs, effects, BF1943's soldier models with their
own shaders, the long knife, game tips, minimap objects and crosshairs, edge models, the domes, the LCVP on the
throttle, and the out-of-bounds shelling.

**Built, waiting for a human check in game:**
- the landing gear (G key);
- healing at a repair station;
- the voice-over lines;
- capture from the air on Coral Sea;
- the third-person soldiers;
- the waving flag and the moving Sherman.

**Other open items:**
- mixed weapon sounds (the user's call) and BF1943's six UI waves not ported;
- one crash after a plane death on Coral Sea (0x00F30005, render path), not reproduced;
- **conversion defects found by the 2026-11-09 audits:**
  - `dbxport`: the port was rewritten the same day on paired donors, DICE's catalogue and DICE's conventions
    (OPFOR 83e4c81), and the K98 / Springfield took DICE's bolt-action values (a8d9193, 2026-11-10). The rewritten
    port was never re-audited as a whole ([DBXPORT_DEEP_AUDIT.md](../research/opfor/DBXPORT_DEEP_AUDIT.md) was
    paused part-way).
  - Havok: the model-group w lanes are fixed, bit-identical to DICE's on 299 shapes
    ([HAVOK_AABB_W.md](../research/opfor/HAVOK_AABB_W.md)). The MOPP code is still BF1943's 4.6.1 build, not
    re-checked ([WW2_FIELD_PARITY_AUDIT.md](../research/opfor/WW2_FIELD_PARITY_AUDIT.md)).
- the Wake findings of 2026-11-12: the hut floor, seat alignment, and the null input concepts on tripod and window
  MGs ([../research/opfor/README.md](../research/opfor/README.md)).

## The air raid
- **What the user ruled (2026-11-12):** it must look and work exactly as BF1943's, through DLL / reverse-engineering
  work rather than substitute mechanics. Bots may use the bunker.
- **The old branch is retired (2026-12-04):** project-opfor-bfbc2's `ww2/air-raid` (never merged, never run by a
  human) was deleted; its history stays in the archived OPFOR bundle. Its specification and reverse engineering
  moved here: [../research/bf1943/air-raid-spec.md](../research/bf1943/air-raid-spec.md). Its Python data half is
  not ported: the raid's level data is to be rewritten in Rust from BF1943's own entries (task BF43-HOST-01).
  Guadalcanal's and Iwo Jima's bunkers are not started.
- **battlefield-opfor's host** already carries the raid's runtime, ported from that branch's module
  (`crates/opfor-host/src/eras/airraid.rs`):
  - it registers the three BF1943-only classes (TeamVehicleProjectileEntityData, AirRaidEffectsData,
    ScorePartComponentData) before the type map is built (0x004872C0);
  - it gives the bombers and bunkers their minimap icons (0x0090A920);
  - it drives the bunker seat's auto-fire.
- **HK0 (2026-11-27)** found fidelity gaps in both OPFOR's and the host's code: the TimeToLive message is never
  posted, stop-watching is ignored, three of BF1943's reads are assumed, and ScorePart's score is never awarded
  ([../engine/host-patching/ww2.md](../engine/host-patching/ww2.md)).

## battlefield-opfor's host: the WW2 mechanics
- **Gameplay** (`crates/opfor-host/src/bf1943.rs`):
  - the client input-frame hook: landing gear, boat release, tank horn on H, the bunker;
  - the repair stations' damage-area filter;
  - the LCVP cradle release on throttle.
- **Presentation** (`crates/opfor-host/src/pacific.rs`): the game-tips redirect, the minimap overlay bypass and
  Wake's ocean minimap shader, and the award and rank-up stings.
- **HK0's verdict on the 9 WW2 sites:** 7 keep, 2 fix. The input-frame and ground-probe handlers read game memory
  without fault guards. OPFOR's `[gamemode]` switches are gone, so the keys are fixed to H and G.

## Shaders
> **Render audit (2026-12-04):** this section predates it. Current truth:
> [render-audit-2026-12-04.md](render-audit-2026-12-04.md) (round AUD-BF43): of BF1943's own 163 rendered meshes,
> 45.4% (Dx9) and 55.2% (Dx10 / 11) are translated and verified; Dx9 no longer keeps donors wholesale, but SM3
> sampler allocation breaks the soldiers (RX-BF43-1); emitters, WaterOcean and the weather Environment programs run
> DICE donors (RX-BF43-2); the far ocean draws near-black (RX-BF43-3); BF1943's buildings and 56 objects were swapped
> for BFBC2 twins (RX-BF43-6; the user's ruling: port BF1943's own). Rendering does not block play.

- **Dx10 / 11** run BF1943's own shader code, translated from Xenos microcode by the suite. Dx9 kept DICE donor
  programs with BF1943 textures (the plan of 2026-11-15).
- **CA0 (2026-11-27)** found battlefield-opfor's installed BF1943 levels (written 2026-11-26) newer than OPFOR's.
  They contain Dx9 translations (Wake: 5,966 shaders from our compiler) and translated soldiers on Dx10 / 11.
  Provenance **to confirm**: round SC1 is issued, and the KB keeps contradiction K1 open
  ([../issues/contradictions.md](../issues/contradictions.md)).
- **Still donors:**
  - hand-held weapons: 82 entries per level, 6 translated;
  - Dx9 soldiers: 42 entries;
  - Wake water on Dx9 (mixed on Dx11);
  - rifle grenades: 4 entries per level;
  - vegetation and architecture stragglers.
- Rendering in general: [../engine/rendering-shaders.md](../engine/rendering-shaders.md).

## Menus and HUD in battlefield-opfor
- **The main menu:** the default BF1943 main-menu bundle was BFBC2's movie set re-skinned. BF1943's native Xbox menu
  is now routed (bfo-fix). A hybrid bundle exists, but the router could not load it (XBM0 K2, K2b).
- **`pacific_menuConfig`** is carried into the bundle (bfo-fix2, 5293621).
- **CA0's era-asset findings, fixed in code on main** (c85202f, 2026-11-27; not yet seen in game):
  - BF1943's HUD config push and minimap icon loads now come from the host's mode table: `nam_hudConfig`, the nam
    icon sets, its Pacific tips (CA0 #1 / #3);
  - `ww2_common/ingame` is rebuilt only from the conversion's own base, so it keeps the HUD config, root, icons,
    compass, tips and tdm atlas that the stock-based copy lost (CA0 #4);
  - each era has its own `package.mft`, so `ww2_common` blocks are not registered in other eras (CA0 #6).
- **XBM5** registers BF1943's Xbox bundle under its own name with its fonts and the Coral Sea, music, trial and
  tutorial mappings.
- **The console list screens** (leaderboards, awards, dog tags) are plans LS4 / LS5. The user's decision for LV3:
  keep achievements and quick match, and hide leaderboards and dog tags until LS4 / LS7 land
  ([../plans/bfo-phase.md](../plans/bfo-phase.md)).
- **BF1943 Vanilla's content (the user's rulings of 2026-12-06, round BF43-FRESH).** Vanilla is built from the
  player's own files through xenolith's producers and the recipes (BF43-SETUP-04). It differs from the BF1943+
  (Pacific) set as follows:
  - Minimap: Vanilla keeps the rebuild's minimap edge repair (the vignette fill and sea beyond the texture, for
    BFBC2's pause-menu map). This is a documented difference from BF1943, which has no such fill.
  - Pause-menu music: BF1943's own. BF1943's in-match bundles hold no music wave (its only menu track,
    `BMUS_Menu_001`, is in the main-menu bundle), so its pause menu is silent. Vanilla's is silent too: in
    `Sound/NAM_SoundStates`, the `Menu` state's `BypassSound` is null, as in DICE's own `Default` state
    (`xenolith bf1943-made --no-vietnam-donor`). The Vietnam donor partition `NAM_InGame_Menu_01` is not
    re-pointed. BF1943+ keeps that donor, which plays BF1943's menu music.
  - Pictures: the 254 BF1943+ weapon pictures (BFBC2-style loadout pictures) and the Pacific/Vietnam kit cards stay
    out of Vanilla. BF1943's deploy screen has its own art.
  - BF1943+-only content also stays out of Vanilla (the BF43-FRESH round's audit): the Vietnam donor weapons and
    gadgets, the Pacific War custom weapons, Wake's Vietnam sea mist and splashes, the Isla Inocentes bombardment
    and shoreline sounds, and the SP_01 Japanese chatter.
  - Until the Vanilla recipe set lands (it needs the level build, BF43-PORT-12), an install assembles the BF1943+
    recipes; the Vanilla producers are ready in xenolith.
- In project-opfor-bfbc2 the Pacific War is a third mode on BFBC2's own menu (the PACIFIC WAR button under VIETNAM,
  2026-11-06; [WW2_MENU.md](../research/opfor/WW2_MENU.md), [WW2_THIRD_MODE.md](../research/opfor/WW2_THIRD_MODE.md)).

## Audio
Ported: the menu music, the stings, the voice-over and the ambience. The hand-held weapons are mixed. See
[../engine/audio.md](../engine/audio.md).

## Rulings
- Standalone and opt-out (2026-11-09).
- Licence items on WW2 levels only (2026-11-06).
- Weapon balance by BFBC2's conventions (2026-11-09).
- The air raid exact (2026-11-12).
- The tutorial excluded (2026-11-15).
- Awards with a separate career and BF1943's 50 ranks (2026-11-15).
- WW2 kits only in the AI toolkit (2026-11-15).
- Planes are single-seaters for bot routing (2026-11-16).
- Four kit classes a side; Setup requires the Vietnam DLC; the source assets committed, the LCVP photo pending
  (2026-11-28).
- BF1943 Vanilla (2026-12-06): the minimap edge repair kept, as a documented difference; the pause menu silent, as
  BF1943's, with no Vietnam donor; the 254 BF1943+ weapon pictures and kit cards left out.

See [../goals/pacific-war.md](../goals/pacific-war.md) and [../decisions/README.md](../decisions/README.md).

## Sources
- Round results of 2026-11-28, by round name: VR3, FIX7b, XBM34-0, AUD-CV1, AUD-FIX1.
- [../research/opfor/PACIFIC_GAP_ANALYSIS.md](../research/opfor/PACIFIC_GAP_ANALYSIS.md) (current as of 2026-11-20),
  [../plans/opfor/WW2_PORT_PLAN.md](../plans/opfor/WW2_PORT_PLAN.md) (status to 2026-11-20),
  [../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md](../plans/opfor/WW2_DX9_SHADER_PORT_PLAN_2026-11-15.md),
  [../research/opfor/README.md](../research/opfor/README.md) (the Wake reviews and WW2 audits),
  [BF1943_WW2_ASSETS.md](../research/opfor/BF1943_WW2_ASSETS.md) (the factions' own names, 2026-10-31).
- [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../research/bfbc/BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md) (2026-11-24).
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md), [XBM0 report](../research/rounds/XBM0_REPORT_2026-11-27.md),
  [MC0 report](../research/rounds/MC0_REPORT_2026-11-27.md), [HK0 report](../research/rounds/HK0_REPORT_2026-11-27.md).
- battlefield-opfor: `crates/opfor-vfs/src/modes.rs` (mode 2), `crates/opfor-host/src/{bf1943,airraid,pacific,era_names}.rs`,
  commits 5293621, c85202f.
- project-opfor-bfbc2: `src/tools/ww2/` (`names.py`, `ww2_awards.py`), the branch `ww2/air-raid`; its commits
  84cff72 (WW2-ORC1) and the OR rounds' merges.
- `<suite>/spec/transforms/ww2.md` (XWW2-*), `<suite>/spec/formats/bf1943.md` (B43-*), `<suite>/spec/engine/persistence.md`
  (PERS-WW2-*); `<suite>/ROADMAP.md` "On hold".
- `<archive>/` (the retired native-client research: navigation built for the four maps, BF1943 movement values).
