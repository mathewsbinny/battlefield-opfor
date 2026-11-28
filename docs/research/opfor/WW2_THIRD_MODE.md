# A third game mode: "Pacific War" beside BFBC2 and Vietnam

> Origin: project-opfor-bfbc2 `research/WW2_THIRD_MODE.md`, last changed in commit d735edb 2026-11-14, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale. The semi third mode it designed is built and in use: OPFOR's module, and battlefield-opfor's mode table (`crates/opfor-vfs/src/modes.rs`), where mode 2 (`BFBC2143`) rides on engine mode 1. That mode is Vietnam's engine mode with the Pacific flag on top. Its section 5 (a real engine mode) is superseded by the suite's GM0 / GM1 / GM4 research and the native-eras decision of 2026-11-27 (GM2): the era follows the loaded level's `MatchmakingModID` (contradiction S2). Rechecked in DC0 on 2026-11-28: the setter 0x75FCB0, the parser 0x8FF330, the sign-in post 0x920C00 and the dispatcher case at 0x77D866 (inside the main-menu dispatcher). The getter 0x731340 is not a function in DC0's database (unconfirmed). Current truth: [eras and game modes](../../engine/eras-and-game-modes.md).

> **KB3 (2026-11-28):** the getter 0x731340 is settled (K28): a function start DC0's database lacks (after int3
> padding, a one-field getter), not code inside another function. On the hk1 branch (**pending**) the setter 0x75FCB0
> checks its caller again (HK1a-2, 1de3dd9) and the parser 0x8FF330 reads each level's own tag (HK1a-3, fb30823;
> defect B10). Current truth: [eras and game modes](../../engine/eras-and-game-modes.md),
> [../../issues/contradictions.md](../../issues/contradictions.md).

Status (2026-11-06):
- The user approved the semi third mode: Vietnam's engine mode with an OPFOR flag on top.
- Implemented in OPFOR's DLL: plan steps 1, 2, 3 and 5 (section 3). It builds, and its rules pass the offline unit
  tests. It has not been run in the game yet.
- Step 4 (the menu art and the selector's third state) waits for the user's approval of the art.
- Section 5 is the deep research into a real engine mode.

Addresses are in BFBC2Game.exe (build 795745, image base 0x400000), found by short, targeted disassembly. "Measured"
means read from the code or data; "inferred" means my reading of it.

## 1. How the game holds and switches the mode (measured)

### The store and the setter

- **The store.** The UiManager at `[0x19A4CA8]` holds two fields:
  - `+0xC8C8C`: the current mode;
  - `+0xC8C90`: the requested mode.

  0 = BFBC2 and 1 = Vietnam. The getter is `0x731340`. The constructor zeroes both at `0x9563E5`.
- **The setter, `0x75FCB0`** (thiscall `(ui, int mode)`, `ret 4`).
  1. If `[ui+0xC38D4]` is null and the mode is not 0, it calls `0x920C00(1)` and returns. That function stores the
     requested mode and posts the online sign-in request.
     - `+0xC38D4` is the client's copy of the EA session / stats (stats_screens.cpp), **not** a Vietnam content
       object (the first draft of this note had that wrong).
     - OPFOR's `[patches] vietnam` (patches.cpp) jumps this gate at `0x75FCC9`.
  2. It stores the mode in both fields, then reloads:
     - `0x75F880`, which reloads `nam_menuConfig` / `menuConfig` through `0x75AE80`;
     - `0x753740`;
     - the helper `+0x1C18` (`0x924CC0`).

     **There is no early return when the mode is unchanged**: Vietnam -> Vietnam re-runs the whole switch.
  3. It raises the menu event **gameModChange(label)**. The label is built by String::assign(begin, end) from two
     pushes:
     - mode 0: `0x141DEC4` "BFBC2";
     - mode 1: `0x75FDB7` `push 0x142B274` (end) and `0x75FDBC` `push 0x142B26C` ("BFBC2Nam");
     - **any other value: an empty string**.
  4. Mode 1 also raises "showNamRedeemPopup" (`0x75FE32`). The Vietnam patch skips it at `0x75FE35`.

### Callers and writers

- **Callers of the setter** (all three):
  - `0x77D87A`: the main-menu dispatcher's changeGameMod case, at `0x77D866`. It runs `atoi(arg)` (`[0x14054FC]`) with
    **no range check**. Its return address is `0x77D87F`.
  - `0x94EB3F`: on presenceConnected, it re-applies `+0xC8C90` when that differs from `+0xC8C8C`.
  - `0x964E4A`: a UI message, with the mode taken from the message's `+0x28`.
- **Writers that bypass the setter** (they store both fields):
  - `0x775D0A`: at startup, from the profile setting `gameMod` (`0x7FF060()->+0x38->+0x44+0x108`).
  - `0x77332C`: from a settings load, `0x772DD0`, via `+0x84`.

  Both parse the setting with **`0x8FF330`**: "BC2" -> 0, "VIETNAM" -> 1, anything else -> 0. **The profile can never
  hold or restore 2 or 3.**
- **The profile writer.** Two main-menu dispatcher cases (`0x77C994`, `0x77D0C3`) store the setting
  `gameMod = (mode == 1 ? "VIETNAM" : "BC2")` through `0x775930`, then post message 0x25. So a raw mode 3 would be
  saved as BC2.
- **Exposed to the menus.** `extern.gameMod` is the raw `+0xC8C8C` (`0x95D7CE` in the UI extern getter `0x95A1B0`).

## 2. What the mode switches: every reader, classified (measured unless marked)

**33 instructions touch `+0xC8C8C`** and 8 touch `+0xC8C90`. Leaving out the store, getter, setters and writers
above, the readers are listed below.

The "a raw 3 / mode 2-3" column gives what a raw engine value of 2 or 3 does today, and what a real third mode would
need at that site.

### Content selection: "mode == 1 -> Vietnam's, else BFBC2's"

| Site (function) | Switches | A raw 3 today | A real mode needs |
|---|---|---|---|
| `0x751BC2` (`0x751BA0`), `0x7776EA` (`0x7774A0`) | game tips: "Menu/GameTips/nam_GameTips" vs "Menu/GameTips/GameTips" | BFBC2's | a third asset name, or Vietnam's |
| `0x7584A2` (`0x758480`, called at startup `0x775D62`) | HUD configuration: `nam_hudConfig` vs `hudConfig` | BFBC2's HUD | a third config, or Vietnam's |
| `0x75AEA1` (`0x75AE80`, from the setter's reload `0x75F897`) | menu configuration: `nam_menuConfig` vs `menuConfig` (inferred: menu music and menu assets) | BFBC2's | a third config |
| `0x775D16` (`0x775BC0`, startup) | mode 1 loads extra content (`0xF9C9E0` on `ui+0x275F4` with `[0x150A278]`; failure aborts startup; inferred: mounts Vietnam's content) | not loaded | the same load, or its own content |
| `0x76FCDE` (main-menu extern getter `0x76EC30`) | an extern: true when mode 1 **and** the profile licences (`profile+0x1E34`) contain "nam" (`0x649ED0`) | false | a licence test per mode |
| `0x93C4E1` (`0x93C4D0`), `0x93C561` (`0x93C550` = FindWeaponData) | lookups that try Vietnam's override map first (`+0xC89DC` / `+0xC89FC`), then the base map: this is the **WeaponDataVietnam vs WeaponData** choice | base data only | a third override map, or Vietnam's |
| `0x93D14F` (`0x93CF40`, from the in-game `0x7866D3`) | the unlock tree: `Menu/shared_config` `+0x90` (Vietnam) vs `+0xB0` (BFBC2). The same pair is read at `0x9208D0`, `0x94C5AC` and `0x957574` (the last two read both) | BFBC2's tree | a third tree (shared_config has two) |
| `0x9469D5`, `0x946A75`, `0x946B35` (`0x9469B0` from `0x76F1CE`; `0x946A50` / `0x946B10` from `0x95C195` / `0x95C248`) | per-mode lists `+0x138` (Vietnam) vs `+0x134` (BFBC2); inferred: kit / unlock lists | BFBC2's | a third list |
| `0x920CF8`, `0x920E45`, `0x920F88`, `0x9210D5` (`0x920CE0` / `0x920E30` / `0x920F70` / `0x9210C0` on `ui+0xC8A38`; from the command handler `0x9636A8` and the extern getter `0x95A1B0`) | walk a tree whose entries carry `+0x10` = 1 (BFBC2 only) or 2 (Vietnam only): mode 1 skips 1s, the others skip 2s | treated as BFBC2 | a third tag value plus its test |
| `0x785CEF`, `0x786BCD` (in-game UI update `0x785140`), `0x78824F` (`0x7875B0`) | Vietnam-only in-game behaviour (HUD health element; a weapon-name branch); not identified further | off | decided per site |

### Tags (mode -> string)

| Site | Builds | Used for | A raw 3 today |
|---|---|---|---|
| `0x942247` (`0x9421F0`, the **multiplayerMaps** builder) | 0 "BC2", 1 "VIETNAM", else "" | keeps only the records whose game-mod string (`record+0x30`, the level's `MatchmakingModID`) equals the tag (`0x508440`): **the Offline Matches / Play Now level list** | an empty list |
| `0x9519AC` (`0x951910`, from extern case `0x76FC04`) | the same tag | **built and freed, never compared**. The function lists the levels of one game-mode key (100-byte catalog entries) filtered by licence (`0x649ED0`) and rank (`profile+0x2864`) | no effect |
| `0x77C994`, `0x77D0C3` (dispatcher) | 1 "VIETNAM", else "BC2" | the profile setting `gameMod` | saved as BC2 |
| `0x9201A0` (no direct callers) | 0 "BC2", 1 "VIETNAM", else "" | unknown (vtable or unused) | n/a |
| server `0x865087` (`0x864E50`) | a level's mod string, defaulting to "BC2" when empty | the server's game-mod attribute (per level, not per client mode) | n/a |

### Other readers

- `0x95D7CE`: `extern.gameMod`.
- `0x95FE92`: settings apply (requested = current).
- `0x94EB34`: the login re-apply.

### The levels' side (level description assets, measured)

- **Vietnam's levels** (e.g. NAM_MP_002CQ) carry `Licenses = nam`, `KickIfLicenseMissing = true`,
  `MatchmakingModID = VIETNAM` and `KIT_*_NAM` kit images.
- **BFBC2's levels** carry `MatchmakingModID = BC2` and no licence.
- **Wake as installed** is NAM_MP_002CQ's description: `VIETNAM`, `nam`, `KIT_*_NAM`.

### Menu music

- I found no "music" switch in code beside `nam_menuConfig` / `menuConfig`. The menu config pair is the likely
  place (inferred).
- Level loading music is per level: the `Music` field of the description.

### DICE's hints of a third mode

- **In the exe: none.**
  - There is no "BFBC2143", "Beach", "1943" or "PACIFIC" string.
  - No reader tests for 2 or 3; every reader tests `== 1` or `== 0`.
  - The one "BF1943" string (`0x141D864`) is the default name of a network object's member, next to the address
    "0.0.0.0". It is set in the constructor `0x64F4E0`, which is called on the server at `0x86B188`: Frostbite code
    shared with BF1943, not a mode.
- **In the menus** (research/WW2_MENU.md):
  - main_nav has frames `BFBC2Beach` (mode 2) and `BFBC2143` (mode 3) in bgBar / loggo_mc, and an empty `BFBC2143`
    frame in gameModBackground.
  - sprite 471 tests `extern.gameMod` for 1, 2 and 3.
  - **So DICE planned two more mods on the menu side only. The engine never got past 0 / 1.**

## 3. What is built (OPFOR DLL, src\dll)

### The design

Pacific War is **engine mode 1 plus an OPFOR flag**. Wake and the WW2 kits already use Vietnam's content paths:
`KIT_*_NAM`, the nam HUD and menu config, the Vietnam unlock tree and weapon data, the `nam` licence. The engine
therefore only ever sees 0 or 1.

**The menu value is 3**, not 2. DICE's movie reserves 2 for Beach and 3 for 1943 (`BFBC2143`), so Pacific War takes
DICE's 1943 slot. 2 is accepted as an alias.

### gamemode.cpp / gamemode.h

**The setter hook at `0x75FCB0`** (8-byte prologue, verified):

| Argument | Result |
|---|---|
| 3 or 2 | engine mode 1, flag on |
| 0 | flag off |
| 1 from the menu (return address `0x77D87F`) | flag off: the player picked Vietnam |
| 1 from a replay (`0x94EB3F` login, `0x964E4A` UI message) | flag kept |
| anything else | passed through unchanged, flag off |

- The flag only counts while the engine is really in mode 1. A refused switch (no Vietnam patch) leaves it off.

**The label.**
- The two pushes at `0x75FDB7` / `0x75FDBC` (10 bytes, verified) now point at OPFOR's 9-byte buffer, which holds
  "BFBC2Nam" or "BFBC2143". Both labels are 8 characters, so the setter's begin / end pair stays valid.
- The menu's gameModChange listeners then go to DICE's `BFBC2143` frames. They are empty until step 4 lands, and an
  empty background is the visible proof that the label works.

**Persistence.**
- The flag is kept in `game\profile.ini [gamemode] pacific`, written only when it changes. It is restored at
  startup.
- The engine's own setting stores VIETNAM (`0x77C994`), and its parser can't produce 2 or 3, so nothing raw leaks
  into the profile.

**Menu externs** (served from stats_screens.cpp's hook of the main-menu extern getter `0x76EC30`, which is now
installed even with `[stats] screens=0`):
- `extern.opforPacific`: 0 / 1.
- `extern.opforGameMod`: 0 / 1 / 3.
- `extern.gameMod` stays the engine's own value (1 in Pacific War), so every stock Vietnam test in the menus keeps
  working.

**Settings** (`opfor.ini`):
- `[gamemode] pacific_war=1` is the default; 0 turns the feature off.
- `[gamemode] pacific_levels=Levels/WAKE_ISLAND_S` is the default: a comma list of levels that count as Pacific
  War's even before their description says PACIFIC.
- The feature needs `[patches] vietnam=1`, and says so in the log when it is missing.

### server_browser.cpp: level filters

**The multiplayerMaps builder hook `0x9421F0`** (Offline Matches) is now always installed.
- It hands the builder a filtered copy of the records:
  - In Pacific War, Pacific's records are re-tagged VIETNAM (the engine's tag) and Vietnam's records are dropped.
  - Elsewhere, Pacific's records are tagged PACIFIC, which no engine tag matches.
- A record counts as Pacific's when its `MatchmakingModID` is PACIFIC (remembered as it is seen) or the level is in
  `pacific_levels`.
- The engine's own vector is never changed. When nothing needs changing (no Pacific records, no Onslaught records),
  the original runs as is.

**OPFOR's Server Browser list.** Pacific War lists only Pacific levels; BFBC2 and Vietnam never list them. Otherwise
the list is unchanged: BFBC2 and Vietnam still list each other's levels, as before.

### Tests and build

- **Unit tests:** `src\dll\tests\gamemode_rules_test.cpp` covers gamemode_rules.h (pure logic): the request mapping,
  the engine never seeing 2 / 3, the flag's validity, the level list, the record actions and the browser filter.
  - The build command is in the file. Result: 67 checks, 0 failures.
- **Build:** build.bat (gamemode.cpp added) is clean at /W4.
- extern.isLive is untouched. There is no entitlement change beyond the Vietnam ruling.

### The description change still needed (the install agent's)

In `Levels/WAKE_ISLAND_S_description` (`wake_install.py description()`), change:

`<field name="MatchmakingModID">VIETNAM</field>` -> `<field name="MatchmakingModID">PACIFIC</field>`

Keep `Licenses = nam` and `KickIfLicenseMissing = true`: the licence the Vietnam ruling grants.

Until the change lands, `pacific_levels` gives the same result in OPFOR's lists.

The server attribute (`0x865087`) then says PACIFIC, which matters only online.

### In-game test points (for the user; no launch was made)

1. **Log at startup** (`game\logs\opfor.log`):
   - `hook setGameMod @ 0x0075FCB0 installed`;
   - `game mode: Pacific War ready (...)`;
   - the main-menu extern getter and the multiplayerMaps builder hooks installed.
2. **Pacific War from the menu.** Until step 4 adds a button, use the dev trigger:
   - in `opfor.ini [dev]`, set `start_command=changeGameMod` and `start_args=3` (new). `level=` must be non-empty,
     because it arms the trigger.
   - In the main menu, press F9. It runs through the dispatcher's original, so the setter sees the menu's return
     address.
   - Expect: `game mode: request 3 (menu) -> engine mod 1, Pacific War`.
   - Expect the menu background to go **empty** (the `BFBC2143` frame).
   - `profile.ini [gamemode] pacific=1`.
3. **Vietnam button (changeGameMod 1)** -> Vietnam art, `pacific=0`. **BFBC2 (0)** -> BFBC2 art.
4. **Offline Matches (Play Now):**
   - in Pacific War, only Wake (Conquest);
   - in Vietnam, Vietnam's maps and no Wake;
   - in BFBC2, BFBC2's maps.
5. **Server Browser:** in Pacific War only the Wake rows; in BFBC2 / Vietnam no Wake rows. Join Wake from Pacific War:
   the WW2 kits, nam HUD and Wake level load as before.
6. **Restart while in Pacific War:**
   - the game starts in Vietnam's mode (profile VIETNAM);
   - OPFOR restores the flag: `extern.opforPacific` = 1 and Pacific's lists;
   - the background shows Vietnam's art until step 4 teaches main_nav's load-time test `extern.opforGameMod == 3`.
7. **Regression:**
   - `[stats] screens=0` still gives stock Weapons & Gadgets;
   - BFBC2 and Vietnam lists, kits and HUD are unchanged;
   - Onslaught rows are still present in Offline Matches.

### Residual gaps

- **The levels-by-game-mode list** (`0x951910`) has no mode filter in the engine. It filters by game-mode key, so Wake
  (namconquest) appears with Vietnam's Conquest maps wherever that list is shown. I didn't identify which extern it
  answers; it is a hook candidate if a menu shows it.
- **The tree at `ui+0xC8A38`** (entries tagged 1 / 2) and the per-mode lists `+0x134` / `+0x138`: Pacific War shows
  Vietnam's, by design.
- **Startup art in Pacific War** waits for step 4.

## 4. Risks (semi mode)

- **The Vietnam patch is required.** Without it the switch to mode 1 is refused offline and the flag never sets.
- **Kits, HUD, unlock tree and weapon data are Vietnam's.** That is by design (the WW2 kits ride `KIT_*_NAM`). Pacific
  War can't have a separate unlock tree or kit list without the real mode.
- **Vietnam -> Pacific War re-runs the full switch**, including the menu reload. Expect a reload flicker. This is the
  same cost as a stock switch.
- **Only offline / LAN.** Unpatched clients see a PACIFIC level's servers under no mode.

## 5. A real engine mode 2 / 3: what it would take

### Patch points (from section 2)

1. **Content selection, ~18 sites.** For each "== 1" site, decide whether mode 3 means Vietnam's content, its own, or
   BFBC2's.
   - "Like Vietnam" is a one-byte change per site (`cmp ..., 1` / `jne` -> `jb` with `cmp ..., 1` reversed, or
     `!= 0`), about 18 patches.
   - **Its own content needs new data the engine has no slot for:**
     - a third unlock tree in shared_config (the asset class has two fields, `+0x90` / `+0xB0`);
     - a third weapon-data override map (`+0xC89DC` / `+0xC89FC`, filled at load from a WeaponDataVietnam field: a
       type with two fields);
     - a third per-mode list (`+0x134` / `+0x138`);
     - a third item tag value in the `+0xC8A38` tree;
     - hudConfig / menuConfig / GameTips names: these are only strings, which is the easy part.
   - The new slots mean either new reflected fields (not possible without the engine's type system) or OPFOR-side
     storage with detours on each accessor.
2. **Tags, 5 sites.** Add "PACIFIC" at:
   - `0x942247` (the Offline Matches list);
   - `0x77C994` / `0x77D0C3` (profile save);
   - `0x8FF330` (profile parse);
   - `0x9201A0`.

   Without the parse change, a saved third mode comes back as BFBC2.
3. **The setter's label**: one more branch at `0x75FDB2` (a code cave or a detour). The redeem popup and the gate are
   already handled.
4. **Writers:** none beyond the setter and the two parsers. The login / UI-message replays pass the stored value
   through.
5. **The menus:** every ActionScript test of `extern.gameMod == 1` that should also be true in mode 3 (main_nav,
   MainMenu.gameModChanged, sprites 48 / 53 / 58 / 63 / 73 / 118, the backend's kit and unlock pages). They are many
   and spread across several movies; the menu agent found about 10 in main_nav alone.
6. **Server / matchmaking:** per level (`MatchmakingModID`), already free-form, so no engine change is needed.
   Unpatched clients would not match.
7. **Persistence and stats:** stats are per kit category and per item. With Vietnam's kits there is no change. Its own
   kit categories would need new `KIT_*` categories (an enum in the type system: not possible) or re-used ones.

### Estimate

- **"Like Vietnam" (no new content slots):** about 25 byte patches plus a label detour, 5 tag patches and about 15
  menu ActionScript edits.
  - About 2-3 days of work and testing.
  - The gain over the semi mode is small: `extern.gameMod` would read 3 natively, and that is all. Everything else
    behaves the same as the semi mode.
- **Its own content** (unlock tree, kit lists, weapon-data overrides): a detour on each of about 10 accessors with
  OPFOR-held data, plus new data authoring.
  - About 1-2 weeks.
  - **High risk.** The accessors run in the menu and the in-game HUD. A missed reader silently falls back to
    BFBC2's data (a wrong unlock tree, missing weapon names) rather than crashing, which makes the gaps hard to
    find.
  - New kit categories are not possible in the type system.
- **Recommendation:** stay with the semi mode.
  - Move to "its own content" one accessor at a time, behind the flag, only where Pacific War needs something
    Vietnam's slots can't hold. The likely first one is an unlock tree of its own (`0x93CF40` / `0x9208D0`).
  - The flag already gives every such detour its switch, so no engine mode value is needed for it.

## OPFOR's own content per site (2026-11-13)

The first "own content" accessors, behind the Pacific War flag / level context (src\dll\gamemode.cpp):
- **Game tips** (`0x751BC2`, `0x7776EA`): the mod-1 `mov eax, nam_GameTips` becomes `mov eax, [g_tipsName]`: BF1943's
  per-map assets (`Menu/GameTips/<map>_gameTips`, ww2_common) on a Pacific level, all twelve in the Pacific menu.
- **Menu config** (`0x75AEB2`, the mod-1 push in `0x75AE80`): `nam_menuConfig` or `pacific_menuConfig` (BF1943's menu
  music), set before the mode setter reloads it; only while menu_install's marker matches the main-menu bundle.
- **Award sounds** (not a mode site): the HUD's play-by-name `0xF909C0` and its rank-up call (vtable `0x142B774`) play
  BF1943's stings on a Pacific level; only while wake_install's marker matches ww2_common's ingame bundle.
