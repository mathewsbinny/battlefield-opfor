# Eras and menus: the era setter, the level parser, the menu config, the HUD and tips

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 16 sites: 10 keep, 4 fix, 1 replace, 1 move.

How one engine runs four eras: the game-mod setter (0x75FCB0) and its sign-in gate and redeem popup patches, the
`BFBC2Nam` label pushes, the level-era parser (0x8FF330), the menu config name (0x75AEA1), the main menu's value
getter (0x76EC30), the intro watchdog's list read, era_ui's in-game command hook, the era names on the HUD, and the
Pacific War's tips, minimap and sound sites (GM*, ERA-*, MENU-*).

**HK0's findings.**
- The sign-in gate (0x75FCC9) and redeem-popup (0x75FE35) patches are applied in every era; OPFOR gated them on
  `[patches] vietnam`, and ERA-LIC-2 keeps the redeem range (0x75FE32 + 5) untouched. Gating them naively would stop
  BF1943 and BFBC1 switching (they ride engine mod 1): the fix has to know the era (GM2's gate cave, or an event
  filter).
- The era setter reads every caller's argument as a menu code; its second caller (the presence re-apply, 0x94E990 at
  0x94EB3F) passes an engine mod. OPFOR told them apart by the return address 0x77D87F; restore that.
- The level-era parser returns the session's era for every level, so a level of another era loads on the wrong base
  (ERA-OPF-2).
- era_ui hooks 0x753540, the loading screen's handler (vtable 0x142B210, slot +0x30); the HUD's handler is 0x7764F0
  (HUD vtable 0x142B7A0, slot +0x30, prologue `81 EC B4 00 00 00`, `ret 8`, in bytes DC0 left unanalysed). None of the
  HUD shims run in a match. Move it, or better, replace it with the per-era command registry XBM2 plans.
- The intro watchdog reads the intro list through the stale main-menu pointer: walk [0x19A4CA8] -> [UI + 0x82B24]
  (vtable 0x142B4E8) -> the list at +0x114 / +0x118 (12-byte entries), index UI + 0x82CC8, flag byte UI + 0x82CCC.

## Hooks DC0 shows we need but do not have

- **userLogin sender** 0x0094F490: the console profile handshake: sends userLogin (0x929A70 on the UI manager), runs 0x94C310, sets UI +0xC3EFC = 1 and the interface flag +0x40DD4. The host calls it through the interface (ecx = ui + 0x82AFC, vtable slot 0) on readyToLogin / after startPressed for BF1943 and BFBC1; not a patch. DC0: confirmed function (69 bytes, decompile ok), 0 static callers: slot 0 of the UI interface vtable 0x14407F0, whose vptr is stored at UI +0x82AFC by 0x955A2E (constructor 0x9559D0, caller spec_session_constructor) and 0x957F83; the virtual call site is still unfound. Round: HK3 (console handshake, with XBM2/XBM3); live L-MC3.
- **settingsLoaded sender** 0x0094C1D0: sets UI +0xC8C28 = 1, +0xC8A38 bit 0 on / bit 3 off, +0xC38D2 = 1, runs 0x943E10, and sends settingsLoaded only while UI byte +0xC400D is 0. The host calls it after userLogin; first prove whether the PC fires it at boot (XBM0 L3), or the movie's one-time catch waits forever. DC0: confirmed function (209 bytes), 0 static callers per DC0; its call at 0x964F8B is inside 0x9640FE, a body DC0 found by orphan (the UI message switch). Round: HK3.
- **list builder** 0x0090CAC0 (one of a template family): no hook needed: the host builds lbList / friends / award rows with MakeArray itself, as stats_screens does; the leaderboard / stats row sources are likely 0x952690 and 0x944D50 (both from the main-menu getter, with kills / deaths) DC0: found among MakeArray 0xF7C610's 34 callers: identical 166-byte instances 0x90C830, 0x90C930, 0x90CAC0, 0x90CD20 and 0x914080 ... 0x9156D0, all confirmed; 0x90CAC0 serves the level list extern 0x951910, 0x90C830 / 0x90CD20 the multiplayerMaps builder 0x9421F0, 0x90C930 is called from 0x950320. Round: HK2 static note for LS1 / XBM4.
- **HUD value getter** 0x00777B30: answers the console HUD values missing from the name table (actionState, damageLevels, deathMessage, top5Scores, topSquadScores, localScores, rplWpns, vehWpns, t90, getHudScoreEvents, hitA) per era DC0: confirmed (spec_HUD_getter), 0 static callers: HUD vtable 0x142B7A0 slot +0x2C (0x142B7CC); falls through to the generic getter at 0x77B82A. Round: HK2 (value registry, XBM2/UI4).
- **generic value getter** 0x0095A1B0: one place for values both screens share (profile / online E* values: hasProfile, canSave, displayAutoSaveWarning, isPresenceConnected ...), overridden per era; the screen getters keep screen-specific names DC0: confirmed (spec_manager_s_generic_getter, 14243 bytes); callers 0x76EAD8 and 0x76FD2A (main-menu getter) and 0x77B82A (HUD getter). Round: HK2.
- **menu FSCommand callback** 0x00FA5380 (pointer 0x01BEAAF8; body 0x00FA4930): XBM0's one command registry: swap the pointer 0x1BEAAF8 after 0xFA6BC0 (a data write, no code patch) so every movie's command passes a per-era pass / rename / emulate / drop table before the engine's callback and the screens; replaces era_ui's 0x753540 hook, should_shim_mainmenu_fscommand and profile.rs's dispatch DC0: 0xFA5380 is a 26-byte function DC0 found by orphan (0 callers); its install site 0xFA71AD (mov dword [0x1BEAAF8], 0xFA5380, inside the APT init 0xFA6BC0, caller 0x94A1E0) and the Apt runtime's calls through [0x1BEAAF8] at 0x13043CF / 0x131F5F8 / 0x131F6EC confirm it is live; 0xFA4930 confirmed (156 bytes, sole caller 0xFA5380). Round: HK2.
- **UI 3D scene glue (Gunrack, 3D minimap)** 0x00FA8D80 / 0x00FA4BF0 / 0x00FA4550 / 0x00FA7EB0: calls, not hooks: the host implements load3D / bind3D / pop3D / unload3D (empty callback cases on PC) on loadScene, the bind body (createView + the named-texture map at textureHost +0x214) and the map erase, with rotation / zoom in the view camera (+0x40-+0x7C) DC0: loadScene 0xFA8D80 confirmed (203 bytes, caller the HUD minimap init 0x9330C0, ends in a tail jump); bind body 0xFA4BF0 confirmed but 0 callers (the orphan console bind, ret 0x14); createView 0xFA4550 confirmed (callers 0x9330C0 and 0xFA4BF0, ret 0x14); 0xFA7EB0 confirmed (the scene object constructor setting vtable 0x14AF568, ret, 4 callers). Round: HK4 (with GRK0 / GRK3 and MMAP1).
- **engine event filter** 0x00929A70 / 0x009299B0: drops or renames engine-sent presence, couch, invite, veteran and redeem events per era (XB3D0 E2), e.g. showNamRedeemPopup for eras 2 / 3 instead of the 0x75FE35 byte patch; the host's own sends must call the trampoline so they are not filtered DC0: both confirmed: SendMenuEvent (309 bytes, 64 callers), QueueMenuEvent (184 bytes, 36 callers). Round: HK2 (LV1).
- **requestLBList / requestFLList argument over-read** 0x0077C16F / 0x0077C20E: a shim in the existing 0x77BC10 detour: an argument without a comma (BF1943 sends "") is answered by the host list service or rewritten to a full pair before the original runs DC0: case bodies inside the confirmed main-menu dispatcher 0x77BC10. Round: HK1 (small correctness fix).
- **HUD command handler (era_ui move target)** 0x007764F0: the console HUD shims era_ui meant to apply (list protocol, clearDeathMessages, setActiveAwardInRound, the BF1943 legacy set), if the callback registry is not done first DC0: not defined in DC0 (no function at the address); referenced only by the HUD vtable slot 0x142B7D0. Round: HK1 (move) or folded into HK2.
- **OPFOR browser redirects not ported** 0x00956C2F / 0x0095178F / 0x009421F0: Conquest / Air Superiority share CONQUEST, digitless WW2 level names stay in the catalogue, Onslaught records and era order in the maps list (MOD-BRWS-1) DC0: inside AddServerRow 0x956A80, BuildLevelCatalog 0x951480, and the multiplayerMaps builder 0x9421F0 (all confirmed). Round: HK2 (onslaught family).

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`era.hooks.mod_switch_gate`](#era-hooks-mod_switch_gate) | 0x0075FCC9 | byte_patch | all | **fix** | 2 |
| [`era.hooks.nam_redeem_event`](#era-hooks-nam_redeem_event) | 0x0075FE35 | byte_patch | all | **fix** | 2 |
| [`era.hooks.nam_label_pushes`](#era-hooks-nam_label_pushes) | 0x0075FDB7 | byte_patch | all | **keep** | 1 |
| [`era.hooks.set_game_mod`](#era-hooks-set_game_mod) | 0x0075FCB0 | detour | all | **fix** -> fixed (HK1a) | 3 |
| [`era.hooks.menu_extern_getter`](#era-hooks-menu_extern_getter) | 0x0076EC30 | detour | console | **keep** | 2 |
| [`era.hooks.parse_game_mod`](#era-hooks-parse_game_mod) | 0x008FF330 | detour | all | **fix** -> fixed (HK1a) | 2 |
| [`era.hooks.menu_config_pick`](#era-hooks-menu_config_pick) | 0x0075AEA1 | byte_patch | all | **keep** | 1 |
| [`era.intro_watchdog.intro_list`](#era-intro_watchdog-intro_list) | 0x019A4CA8 | scanner | console | **replace** | 2 |
| [`era.era_ui.ingame_fscommand_dispatcher`](#era-era_ui-ingame_fscommand_dispatcher) | 0x00753540 | detour | console | **move** | 3 |
| [`era.era_names.hud_push`](#era-era_names-hud_push) | 0x007584AD | byte_patch | console | **keep** | 0 |
| [`era.era_names.icons_load`](#era-era_names-icons_load) | 0x00775D1F | byte_patch | console | **keep** | 1 |
| [`era.pacific.tips_sites`](#era-pacific-tips_sites) | 0x00751BC9 (+1) | byte_patch | console | **keep** | 1 |
| [`era.pacific.map_overlay_start`](#era-pacific-map_overlay_start) | 0x00921CF7 | detour | dev | **keep** | 1 |
| [`era.pacific.map_image_start`](#era-pacific-map_image_start) | 0x00921CDB | detour | dev | **keep** | 2 |
| [`era.pacific.play_ui_sound`](#era-pacific-play_ui_sound) | 0x00F909C0 | detour | bf1943 | **keep** | 0 |
| [`era.pacific.hud_rank_slot`](#era-pacific-hud_rank_slot) | 0x0142B774 | vtable_slot | all | **keep** | 0 |

## Trail, site by site

<a id="era-hooks-mod_switch_gate"></a>

### `era.hooks.mod_switch_gate`: 0x0075FCC9 (byte_patch)

**What it is.** Skips the EA sign-in request 0x920C00 (posts message 0x25 when there is no online session) so the game-mod switch runs offline, for every engine mode.

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, +0x19; original `75 16`; patch: EB 23.
- **Gate:** always (OPFOR: ini [patches] vietnam, default 1; spec: the user's Vietnam opt-in) (era `all`).
- **Convention:** mid-function branch (flags from cmp [ui+0xC38D4],0 at 0x75FCC0).
- **What it must preserve:** a pure branch retarget: jne 0x75FCE1 becomes jmp 0x75FCEE, the switch itself; nothing else changes
- **Callers and reach:** SetGameMod has 2 callers per DC0: the main-menu dispatcher (changeGameMod, call at 0x77D87A) and the presence-connected handler 0x94E990 (re-apply at 0x94EB3F); a third call from the UI message body 0x964E4A is in a DC0 orphan body
- **Why it exists:** root cause **engine**: the setter treats any mod change without an online session as needing a sign-in first; offline the request never completes
- **A better hook:** GM2's gate cave (ERA-NAT-4) at 0x75FCC0+15: eras 2 and 3 always pass, era 1 (Vietnam) passes only with the opt-in flag
- **Evidence:** spec rules MOD-PATCH-1 (`<suite>/spec/engine/module.md`), ERA-LIC-1 (`<suite>/spec/engine/gamemodes.md`), ERA-NAT-4 (`<suite>/spec/engine/eras.md`); exe 0x75FCC0-0x75FCEE: cmp [ui+0xC38D4],0 / jne 0x75FCE1 / mode!=0 -> 0x920C00(1) and return; spec eras.md:155-161 and 494, module.md:129; XB3D0 section D "Flagged".
- **OPFOR:** src/dll/patches.cpp:99-110 PatchVietnamOffline: same bytes, behind [patches] vietnam
- **Risks and defects found by HK0:**
  - Applied unconditionally: the Vietnam ruling and module.md MOD-PATCH-1 make the era-1 path an opt-in (`[patches] vietnam`); the host has no such key (XB3D0 flagged this).
  - BF1943 and BFBC1 ride engine mode 1, so today they need this patch to switch at all; gating it naively would break them - the gate must be era-aware (the GM2 cave).
- **How it is verified:** static: probe gamemodes.py ERA-SITE ranges; live: Vietnam with the opt-in off stays BFBC2 offline, BF1943 / BFBC1 still switch
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:487`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.hooks.mod_switch_gate`.

<a id="era-hooks-nam_redeem_event"></a>

### `era.hooks.nam_redeem_event`: 0x0075FE35 (byte_patch)

**What it is.** Stops the setter sending `showNamRedeemPopup` (0x929A70) after a switch to engine mode 1, so Vietnam, BF1943 and BFBC1 do not open the Vietnam code-redeem dialog.

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, +0x185; original `75 10`; patch: EB 10.
- **Gate:** always (OPFOR: ini [patches] vietnam, default 1) (era `all`).
- **Convention:** mid-function branch after cmp ebp,1 at 0x75FE32 (ebp = the new engine mode).
- **What it must preserve:** same target (0x75FE47), only the condition goes: the showNamRedeemPopup send at 0x75FE37-0x75FE42 is never reached; registers and stack unchanged
- **Callers and reach:** as SetGameMod (above)
- **Why it exists:** root cause **engine**: engine mode 1 is Vietnam's, so every era riding it inherits Vietnam's ownership pop-up
- **A better hook:** an era-aware branch (GM2 / ERA-N tables): skip the event for eras 2 and 3 (their own value), keep DICE's test for era 1 unless the Vietnam opt-in is set; or drop the event in the 0x929A70 event filter by era
- **Evidence:** spec rules MOD-PATCH-1 (`<suite>/spec/engine/module.md`), ERA-LIC-2 (`<suite>/spec/engine/eras.md`), ERA-NAT-5 (`<suite>/spec/engine/eras.md`); exe 0x75FE32: cmp ebp,1 / jne 0x75FE47 / push "showNamRedeemPopup" / call 0x929A70; spec probes/gamemodes.py KEEP_SITES redeem 0x75FE32+5; XB3D0 section D.
- **OPFOR:** src/dll/patches.cpp:99-110: same bytes, behind [patches] vietnam
- **Risks and defects found by HK0:**
  - ERA-LIC-2 lists the redeem test (kept range 0x75FE32+5) among Vietnam's ownership checks that no patch may touch; this 2-byte write sits inside that kept range and is unconditional.
  - The XB3D0 report names hooks.rs:314-315 for this; the code is now hooks.rs:487-488 (same patches).
- **How it is verified:** static: the gamemodes probe's keep-range check fails against the patched image today; live: a Vietnam switch with the opt-in off shows DICE's pop-up, BF1943 / BFBC1 never do
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:488`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.hooks.nam_redeem_event`.

<a id="era-hooks-nam_label_pushes"></a>

### `era.hooks.nam_label_pushes`: 0x0075FDB7 (byte_patch)

**What it is.** The gameModChange label that the menus receive for engine mode 1 becomes the active era's label (BFBC2Nam, BFBC2143, BFBC2BC1) from the mode table.

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, +0x107; original `68 74 B2 42 01 68 6C B2 42 01`; patch: 68 <&LABEL_BUF+8> 68 <&LABEL_BUF> (a host static 9-byte buffer holding the era's 8-char label).
- **Gate:** always (the buffer holds BFBC2Nam for Vietnam) (era `all`).
- **Convention:** mid-function (two pushes of end / begin for the string assign at 0x75FDC5, lea ecx,[esp+0x18] after).
- **What it must preserve:** same instruction count and stack depth, so lea ecx,[esp+0x18] at 0x75FDC1 still points at the local string: yes
- **Callers and reach:** as SetGameMod; only the ebp == 1 path reaches it (cmp ebp,1 / jne at 0x75FDB2)
- **Why it exists:** root cause **engine**: the exe holds only two labels (BFBC2, BFBC2Nam); a third era needs its own
- **A better hook:** GM2's push thunk that pushes DICE's own pointers for era 1 (eras.md:180-185); today the host copy is equivalent for era 1
- **Evidence:** spec rules ERA-NEW-2 (`<suite>/spec/engine/gamemodes.md`), ERA-NAT-5 (`<suite>/spec/engine/eras.md`), MENU-HUD-5 (`<suite>/spec/engine/menus.md`), MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0x75FDB2-0x75FDC5; string 0x142B26C BFBC2Nam, 0x142B274 its end.
- **OPFOR:** src/dll/gamemode.cpp (label buffer, MOD-MODE-1): same idea
- **Risks and defects found by HK0:**
  - LABEL_BUF is 9 bytes and the end pointer is fixed at +8: a label shorter than 8 characters keeps the trailing bytes (the copy always writes 8 bytes, padded by the mode table), fine today, but the length is not derived from the label.
- **How it is verified:** static: bytes; live: gameModChange label in the menu log per era
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:502`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.hooks.nam_label_pushes`.

<a id="era-hooks-set_game_mod"></a>

### `era.hooks.set_game_mod`: 0x0075FCB0 (detour)

**What it is.** Turns the requested menu code into the host's era, refreshes the label / menu-config / tips / HUD-name buffers, and passes the era's engine value (0 or 1) to the original.

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, at its start; original `83 EC 0C 55 8B 6C 24 14`; patch: E9 <rel32 to detour_set_game_mod> + 3 x 90; trampoline = the 8 bytes + jmp 0x75FCB8.
- **Gate:** always (era `all`).
- **Convention:** thiscall(ecx = the main-menu screen, 1 stack arg = mode, ret 4); the detour is fastcall(ecx, edx, i32), which pops 4 too: matches.
- **What it must preserve:** the prologue copy holds no relative branch, so the trampoline is safe; ecx passed through
- **Callers and reach:** 2 per DC0 (main-menu dispatcher changeGameMod at 0x77D87A; presence handler 0x94E990, re-apply at 0x94EB3F) plus the UI message body 0x964E4A (DC0 orphan)
- **Why it exists:** root cause **engine**: the engine knows two mods; the host maps four eras onto them
- **Evidence:** spec rules ERA-MOD-1 (`<suite>/spec/engine/gamemodes.md`), ERA-LIC-1 (`<suite>/spec/engine/gamemodes.md`), ERA-NEW-1 (`<suite>/spec/engine/gamemodes.md`), GAME-MODE-6 (`<suite>/spec/engine/gameplay.md`), MENU-RT-8 (`<suite>/spec/engine/menus.md`), MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0x75FCDE / 0x75FE62 ret 4; exe 0x94EB2E-0x94EB3F re-apply when +0xC8C90 != +0xC8C8C; exe 0x77D87A call, return 0x77D87F; spec module.md:146.
- **OPFOR:** src/dll/gamemode.cpp: hooks the same setter but tells the menu's call (return address 0x77D87F) from a replay; the host does not
- **Risks and defects found by HK0:**
  - The argument is read as a menu code for every caller: the presence re-apply (0x94EB3F) and the UI message (0x964E4A) pass the engine value, and engine value 1 maps to Vietnam, so a re-apply during a BF1943 or BFBC1 session would switch the host to Vietnam (OPFOR checked the return address 0x77D87F).
  - Menu codes disagree in three places (XBM0 K5: ModeId 2/3, menu_code 3/4, hub layout), so a console menu sending changeGameMod("2") selects BF1943 while its menu_code() answers 3.
  - The log line runs on every call, including replays (harmless).
- **How it is verified:** static: check the caller return address in the detour; live: BF1943 session after a presence answer keeps BF1943; HK1a: cargo test opfor-host hooks::tests::setter_replays_keep_the_era_that_rides_the_engine_mod; exe 0x77D87A call 0x75FCB0 (return 0x77D87F), 0x94EB3F push [esi+0xC8C90]; live L1: a BF1943 / BFBC1 session after a presence answer logs 'SetGameMod: replay request=1 ... mode=bf1943|bfbc1' with no [era changed]
- **Verdict (HK0):** **fix**, confidence medium.
- **Status (HK1a):** fixed (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: the naked entry set_game_mod_entry passes the caller's return address; only the menu's changeGameMod (return 0x77D87F, OPFOR's kMenuSetterReturn) is read as a menu code; a replay (presence re-apply 0x94EB3F, UI message 0x964E4A) carries the engine mod, which keeps an era that rides it and otherwise moves the era to base 0 / 1 (hooks::setter_request); the log line names menu / replay and the caller.
- **Code:** `crates/opfor-host/src/hooks.rs:516`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.hooks.set_game_mod`.

<a id="era-hooks-menu_extern_getter"></a>

### `era.hooks.menu_extern_getter`: 0x0076EC30 (detour)

**What it is.** Answers the host's extern.opfor* values (installed eras, active era, kit count ...), the console presence value, and the offline stats screens (playerStats, unlockGrid, vehicleGrid, weaponProficiency) with values built through MakeInt / MakeArray.

- **Site:** in DC0's function 0x0076EC30 (MenuExternGetter), 4415 bytes, at its start; original `81 EC DC 00 00 00`; patch: E9 <rel32 to detour_extern_getter> + 1 x 90; trampoline = sub esp,0DCh + jmp 0x76EC36.
- **Gate:** always; values only for the host's own names, isPresenceConnected for BF1943 / BFBC1, and stats_screens values when the online stats holder ui+0xC38D4 is null (era `console`).
- **Convention:** thiscall(ecx = main-menu screen, 1 stack arg = value name, ret 4), returns an APT value handle in eax; detour fastcall(ecx, edx, name) -> u32: matches.
- **What it must preserve:** no relative branch in the copy; trampoline safe
- **Callers and reach:** 0 static callers per DC0 (found by orphan): main-menu vtable 0x142B4E8 slot +0x2C (0x142B514)
- **Why it exists:** root cause **engine**: the PC getter has no case for host or console names; offline the stats come from EA's holder that is absent
- **A better hook:** keep it as the screen-level part of XBM0's value registry, and add the generic getter 0x95A1B0 and the HUD getter 0x777B30 (missing_hooks)
- **Evidence:** spec rules APT-LOAD-3 (`<suite>/spec/formats/apt.md`), GAME-AWARD-1 (`<suite>/spec/engine/gameplay.md`), MENU-EVT-3 (`<suite>/spec/engine/menus.md`), MOD-PERS-1 (`<suite>/spec/engine/module.md`); exe ret 4 only; vtable 0x142B4E8: +0x18 0x764790 update, +0x2C 0x76EC30, +0x30 0x77BC10.
- **OPFOR:** src/dll/gamemode.cpp and stats_screens.cpp: same getter
- **Risks and defects found by HK0:**
  - opforActiveMode returns the ModeId discriminant, opforGameMod the menu code: two numberings for one fact (XBM0 K5).
  - stats_screens unlockGrid marks every item unlocked, SPECACT kits and promo weapons included (stats_screens.rs:281 comment), against the licence ruling.
- **How it is verified:** static; live: extern.opfor* in the menu log
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:525`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.hooks.menu_extern_getter`.

<a id="era-hooks-parse_game_mod"></a>

### `era.hooks.parse_game_mod`: 0x008FF330 (detour)

**What it is.** Meant to pick the engine mod at start-up; in fact it decides the engine mod of every level load.

- **Site:** in DC0's function 0x008FF330 (ParseGameMod), 49 bytes, at its start; original `56 8B 74 24 08 56`; patch: E9 <rel32 to detour_parse_game_mod> + 1 x 90.
- **Gate:** always; forces the era whenever hub_active is false, which launch.ini mode= always makes so (XBM0 K4) (era `all`).
- **Convention:** cdecl(const char* level mod string) -> int; detour cdecl: matches.
- **What it must preserve:** no relative branch in the copy; trampoline safe
- **Callers and reach:** 1 per DC0: spec_loading_screen 0x772DD0 (the level's era string, "VIETNAM" -> 1)
- **Why it exists:** root cause **n/a**: a host design error, not an engine fault: 0x8FF330 is the level's era parser (ERA-MOD-2), not a profile parser
- **Evidence:** spec rules ERA-MOD-2 (`<suite>/spec/engine/gamemodes.md`), ERA-MOD-3 (`<suite>/spec/engine/gamemodes.md`), ERA-NEW-1 (`<suite>/spec/engine/gamemodes.md`), ERA-NEW-2 (`<suite>/spec/engine/gamemodes.md`), ERA-OPF-2 (`<suite>/spec/engine/gamemodes.md`), GAME-MODE-6 (`<suite>/spec/engine/gameplay.md`), MOD-MODE-1 (`<suite>/spec/engine/module.md`); spec gamemodes.md:514-528 ERA-OPF-2; XBM0 K4.
- **OPFOR:** src/dll/gamemode.cpp: parses the level string and maps the era tags (PACIFIC -> 1); the host differs
- **Risks and defects found by HK0:**
  - Returns the active era's engine value for every level, ignoring the string: a BFBC2 level in a Vietnam / BF1943 / BFBC1 session loads as mode 1 (Vietnam HUD config and icon set on a BFBC2 common bundle) and a Vietnam level in a BFBC2 session as 0 (ERA-OPF-2).
  - Calls sync_mode_buffers (and logs) on every level load.
- **How it is verified:** static unit test of the string mapping; live: ERA-OPF-2 pending playtest (another era's level in an era session); HK1a: cargo test opfor-vfs modes::tests::level_tags_parse_like_the_exe_with_the_era_tags, opfor-host hooks::tests::levels_load_in_their_own_era; live L1 / ERA-OPF-2: a Vietnam level in a BFBC2 session logs 'ParseGameMod: level tag Some("VIETNAM") in a Bfbc2 session -> Vietnam (engine mod 1)' and shows Vietnam's icon set
- **Verdict (HK0):** **fix**, confidence high.
- **Status (HK1a):** fixed (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: parses the level's own MatchmakingModID (the eastl::string read under levelfix::seh): BC2 0, VIETNAM 1, PACIFIC (BF1943) and BC1 / BFBC1 (BFBC1) on their base (1 today), anything else 0 (ModeId::from_level_tag, hooks::level_era); measured exception: the console eras' converted level-00 descriptions carry the donor's BC2 (15 BFBC1, 4 BF1943), so in a BF1943 / BFBC1 session a BC2 or unknown tag is read as the session's era until the conversions write BC1 / PACIFIC; the mode-1 name buffers are refilled for the level's era only when it changes; one log line per change.
- **Code:** `crates/opfor-host/src/hooks.rs:554`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.hooks.parse_game_mod`.

<a id="era-hooks-menu_config_pick"></a>

### `era.hooks.menu_config_pick`: 0x0075AEA1 (byte_patch)

**What it is.** The mode-1 main-menu configuration name (nam_menuConfig) becomes the era's: Pacific menu music for BF1943, the stock menuConfig for BFBC1.

- **Site:** in DC0's function 0x0075AE80, 275 bytes, +0x21; 8B 80 8C 8C 0C 00 83 F8 01 8B 0D A8 4C 9A 01 75 63 68 64 B1 42 01 (22 verified; 4 written at +18); patch: the push imm32 at 0x75AEB3 becomes &MENU_CONFIG_BUF (a host 32-byte static).
- **Gate:** always; only engine mode 1 reads it (era `all`).
- **Convention:** mid-function (mode-1 branch of the main-menu config / music pick).
- **What it must preserve:** operand-only write: yes
- **Callers and reach:** 1 per DC0: 0x75F880 (called from SetGameMod at 0x75FCFC)
- **Why it exists:** root cause **engine**: one mode-1 asset name in the exe
- **The fix that would retire it:** an era bundle could carry its own nam_menuConfig instance under DICE's name, which removes the patch (XBM5 per-era bundles)
- **Evidence:** spec rules ERA-MOD-1 (`<suite>/spec/engine/gamemodes.md`), ERA-RES-1 (`<suite>/spec/engine/gamemodes.md`), MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0x75AEA1-0x75AEB7; string 0x142B164 nam_menuConfig.
- **OPFOR:** src/dll/gamemode.cpp: same push, marker file gated
- **Risks and defects found by HK0:**
  - OPFOR gated the Pacific music on a marker file (mainmenu-00.fbrb.opfor-pacific-music); the host always redirects, so a missing asset in an era bundle is silent.
- **How it is verified:** static; live: menu music per era
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/hooks.rs:561`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.hooks.menu_config_pick`.

<a id="era-intro_watchdog-intro_list"></a>

### `era.intro_watchdog.intro_list`: 0x019A4CA8 (scanner)

**What it is.** Detects a stalled intro list and sends skipMovie, then forces the list end.

- **Site:** n/a (reads: UI +0x82CCC flag, +0x82CC8 index; screen +0x114/+0x118 list, 12-byte entries); patch: writes UI +0x82CC8 = n + 1 on a forced end (WriteProcessMemory on its own process).
- **Gate:** console eras (BF1943, BFBC1) (era `console`).
- **Convention:** data reads through ReadProcessMemory; the screen pointer is MENU_SELF from the dispatcher.
- **What it must preserve:** mirrors 0x760270's end-of-list step (stop movies, index to n + 1, exitIntroState): yes
- **Callers and reach:** the engine side: 0x760270 runs every frame from the main-menu update 0x764790 (vtable 0x142B4E8 slot +0x18, this = the main-menu screen)
- **Why it exists:** root cause **data**: MC0: a console intro list entry never reports finished on PC (0xF91E40)
- **The fix that would retire it:** the console menu staging (XBM5 / XBM6) should give the root an intro list whose movies exist on PC
- **A better hook:** a pointer walk instead of MENU_SELF: ui = [0x19A4CA8]; screen = [ui + 0x82B24] (the main-menu screen, 0x1D50 bytes, built by 0x783560 from 0x951D30, deleted by 0x909710 which nulls the field), check [screen] == 0x142B4E8; list = eastl vector at screen + 0x114 (begin) / + 0x118 (end), entries 12 bytes (0x760310 reads entry word 0 as the movie for 0x75FE70); index = dword ui + 0x82CC8, flag = byte ui + 0x82CCC (set by the legalDone case)
- **Evidence:** spec rules MENU-RT-8 (`<suite>/spec/engine/menus.md`); exe 0x760291-0x7603B2; exe 0x951D8F store, 0x90974B clear; vtable 0x142B4E8: +0x18 0x764790 (calls 0x760270 at 0x7647C2).
- **OPFOR:** absent
- **Risks and defects found by HK0:**
  - MENU_SELF can be stale or another screen; the walk above is exact and needs no capture.
  - When the list is unreadable the count is u32::MAX - 1, so the done test (index > count) never fires and only the Force path (which then refuses) ends it.
- **How it is verified:** static: read the walk in a dump; live: L-MC1
- **Verdict (HK0):** **replace**, confidence high.
- **History:** added 2026-11-27 2c46139; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/intro_watchdog.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.intro_watchdog.intro_list`.

<a id="era-era_ui-ingame_fscommand_dispatcher"></a>

### `era.era_ui.ingame_fscommand_dispatcher`: 0x00753540 (detour)

**What it is.** Meant to shim the console HUD's removed FSCommands (list protocol, clearDeathMessages -> clearServerMessages, setActiveAwardInRound, BF1943 legacy) and track the pause menu for the cursor.

- **Site:** in DC0's function 0x00753540 (UI_command_generic), 123 bytes, at its start; original `83 EC 0C 53 55 8B 6C 24 18`; patch: E9 <rel32 to detour_ingame_fscommand> + 4 x 90.
- **Gate:** era: bf1943 + bfbc1 (installed only when the launch era is one of them) (era `console`).
- **Convention:** thiscall(ecx = screen, name, args; ret 8) - the body ignores ecx and forwards ids other than 0 and 0xF to the shared handler 0x95E680; detour fastcall(ecx, edx, name, args): matches.
- **What it must preserve:** copy ends on a boundary, no relative branch; trampoline safe
- **Callers and reach:** 0 static callers per DC0; the only reference is vtable slot 0x142B240 = vtable 0x142B210 slot +0x30 (constructed at 0x75F629 / 0x764635): the loading screen (MENU-RT-7)
- **Why it exists:** root cause **engine**: the PC HUD handler has no case for the console HUD's commands (XBM0 1.2), which the shared handler then drops
- **The fix that would retire it:** MC0: rename / remove at conversion (clearDeathMessages etc.) where the movie can be rewritten
- **A better hook:** the HUD command handler 0x7764F0 (HUD vtable 0x142B7A0 slot +0x30 = 0x142B7D0; prologue 81 EC B4 00 00 00, thiscall ret 8; DC0 has no function there (not defined), so define it in DC0 first), or better the menu callback 0xFA5380 (pointer 0x1BEAAF8) as XBM0's one registry
- **Evidence:** spec rules MENU-EVT-1 (`<suite>/spec/engine/menus.md`), MENU-RT-7 (`<suite>/spec/engine/menus.md`); exe 0x753579-0x7535AD: name -> id (0x929C40), ids 0 and 0xF dropped, else 0x95E680; spec menus.md MENU-RT-7 table; XBM0 K6, L4.
- **OPFOR:** absent
- **Risks and defects found by HK0:**
  - Wrong handler (XBM0 K6): 0x753540 is the loading screen's; in-game HUD commands go to 0x7764F0, so none of the shims run in a match.
  - INGAME_MENU_OPEN (pauseGame / enterMenu) is therefore never set, so the WM_SETCURSOR cursor logic in dx_overlay never sees the pause menu.
  - The module doc says vtable 0x142B228 slot +0x18; the slot address 0x142B240 is right but the vtable starts at 0x142B210 (slot +0x30, the same command slot as the main menu and the HUD).
- **How it is verified:** static: vtable reads; live: XBM0 L4 (the HUD shims on 0x7764F0 in a match)
- **Verdict (HK0):** **move**, confidence high.
- **History:** added 2026-11-27 0838b42; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/era_ui.rs:306`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.era_ui.ingame_fscommand_dispatcher`.

<a id="era-era_names-hud_push"></a>

### `era.era_names.hud_push`: 0x007584AD (byte_patch)

**What it is.** BFBC1 (riding engine mode 1) loads its HUD config under the stock name its content holds.

- **Site:** in DC0's function 0x00758480, 268 bytes, +0x2D; original `68 40 B0 42 01`; patch: 68 <&HUD_NAME> (host 64-byte static).
- **Gate:** always; the buffer holds nam_hudConfig for Vietnam and BF1943, hudConfig for BFBC1 (era `console`).
- **Convention:** mid-function (push of the mode-1 HUD config name before push "/" and the path join 0xF7A310).
- **What it must preserve:** operand-only, verified first: yes
- **Callers and reach:** 0 static callers per DC0 (vtable / indirect)
- **Why it exists:** root cause **data**: BFBC1's converted HUD bundles carry Menu/hudConfig, not nam_hudConfig, and the HUD loader does not check for a missing asset (CA0 #1 / #3)
- **The fix that would retire it:** the BFBC1 HUD conversion could publish its config as nam_hudConfig (or the era-name thunk of ERA-SITE-2 takes over); then retire
- **Evidence:** spec rules ERA-NEW-1 (`<suite>/spec/engine/gamemodes.md`), ERA-NEW-2 (`<suite>/spec/engine/gamemodes.md`), ERA-RES-1 (`<suite>/spec/engine/gamemodes.md`); exe 0x7584A1-0x7584B7: cmp [ui+0xC8C8C],1 / jne / push nam_hudConfig.
- **OPFOR:** absent (CA0 leftover)
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: BFBC1 HUD loads
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 c85202f (CA0 leftovers); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/era_names.rs:72`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.era_names.hud_push`.

<a id="era-era_names-icons_load"></a>

### `era.era_names.icons_load`: 0x00775D1F (byte_patch)

**What it is.** BFBC1 on engine mode 1 loads the minimap icon set its content holds.

- **Site:** **in no DC0 function** (bytes DC0 left unanalysed); A1 7C A2 50 01 8B 0D 78 A2 50 01 (with cmp [ebp+0xC8C8C],1 at 0x775D16 verified); patch: A1 <&ICON_PTRS+4> 8B 0D <&ICON_PTRS> (the loads read host pointers to the era's icon set / data names).
- **Gate:** always; Vietnam / BF1943 get DICE's names, BFBC1 the stock icons0 / icons_data (era `console`).
- **Convention:** mid-function: eax = icon data name, ecx = icon set name, then push eax / push ecx / call 0xF9C9E0.
- **What it must preserve:** same lengths, same registers, same order (set in ecx, data in eax): yes
- **Callers and reach:** unknown: 0x775D16-0x775D2A is in the DC0-not defined region 0x775BFF-0x776435 (the HUD; minimap init from 0x775F47 per XB3D0)
- **Why it exists:** root cause **data**: BFBC1 content ships menu/minimap/icons0 / icons_data, mode 1 asks for icons_nam0 / icons_nam_data
- **The fix that would retire it:** publish the BFBC1 icon set under the mode-1 names, or the ERA-SITE name thunk; then retire
- **Evidence:** spec rules ERA-NEW-1 (`<suite>/spec/engine/gamemodes.md`), ERA-NEW-2 (`<suite>/spec/engine/gamemodes.md`), ERA-RES-1 (`<suite>/spec/engine/gamemodes.md`), ERA-MOD-1 (`<suite>/spec/engine/gamemodes.md`); exe 0x775D16-0x775D32; globals 0x150A27C -> 0x142A20C, 0x150A278 -> 0x142A228 (string pointers).
- **OPFOR:** absent
- **Risks and defects found by HK0:**
  - The containing function is not defined in DC0 (region 0x775BFF-0x776435): no caller or convention proof.
- **How it is verified:** DC0: define the region; live: BFBC1 minimap icons
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-27 c85202f; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/era_names.rs:83`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.era_names.icons_load`.

<a id="era-pacific-tips_sites"></a>

### `era.pacific.tips_sites`: 0x00751BC9, 0x007776F1 (byte_patch)

**What it is.** The death and loading screens' game tips come from the era's tips asset on engine mode 1.

- **Site:** in DC0's function 0x00751BA0, 262 bytes, +0x29; original `B8 CC AD 42 01`; patch: A1 <&TIPS_NAME_PTR> (mov eax, [host pointer to the era's tips name]).
- **Gate:** always; the pointer is DICE's nam_GameTips for Vietnam, pacific_GameTips for BF1943, stock GameTips for BFBC1 (era `console`).
- **Convention:** mid-function: cmp [esi+0xC8C8C],1 / mov eax,nam_tips / je / mov eax,stock_tips / push eax.
- **What it must preserve:** mov does not touch flags, so the je after it still sees the cmp: yes
- **Callers and reach:** 0x751BA0 (the death screen's tips) and 0x7774A0 (loading screen tips) both have 0 static callers per DC0 (0x7774A0 found by orphan)
- **Why it exists:** root cause **data**: mode 1 hard-codes Menu/GameTips/nam_GameTips and the tips path 0x751C10 does not check for a missing asset
- **The fix that would retire it:** the WW2 and BFBC1 bundles could carry their tips as nam_GameTips (era-isolated), which retires the patch
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0x751BC2-0x751BD5; strings 0x142ADCC nam_GameTips, 0x142ADB4 GameTips.
- **OPFOR:** src/dll/gamemode.cpp: same sites, behind a marker file
- **Risks and defects found by HK0:**
  - Unlike OPFOR there is no marker check, so an era whose tips asset is missing gets a silent empty tips path.
- **How it is verified:** live: loading-screen tips per era
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/pacific.rs:323`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.pacific.tips_sites`.

<a id="era-pacific-map_overlay_start"></a>

### `era.pacific.map_overlay_start`: 0x00921CF7 (detour)

**What it is.** Skips the minimap's second quad (the combat-area overlay) on Pacific levels.

- **Site:** in DC0's function 0x00921680, 4937 bytes, +0x677; original `8B 0D A8 4C 9A 01`; patch: E9 <rel32 to a stub> + 1 x 90; stub: pushfd / pushad / save FPU (fxsave, 16-aligned) / call should_hide_map_overlay / restore / test al / popad / popfd / jmp 0x921E29 when set, else the trampoline.
- **Gate:** era: bf1943 (pacific_active), every level of the session (OPFOR: [debug] map_overlay_bypass=1) (era `dev`).
- **Convention:** mid-function in the minimap draw (esi = minimap, edi = packet, ebx live).
- **What it must preserve:** all registers, flags and FPU/SSE state saved; the skipped range 0x921CF7-0x921E28 is stack-balanced (every push feeds a thiscall) and 0x921E29 re-derives edi before use: yes
- **Callers and reach:** 1 per DC0: 0x94F4E0
- **Why it exists:** root cause **data**: the converted WW2 levels' combat-area overlay (shader at minimap +0x264C4) draws wrong or has no WW2 counterpart
- **The fix that would retire it:** the WW2 level converter should emit a proper combat-area overlay (or none in the minimap description); then retire
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0x921CF7-0x921E29 (overlay packet built and submitted through 0xFA0660).
- **OPFOR:** src/dll/gamemode.cpp: same skip, ini-gated
- **Risks and defects found by HK0:**
  - Gated on the session era, not the level: a non-Pacific level hosted in a BF1943 session also loses its overlay.
- **How it is verified:** live: Wake minimap with and without the hook
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/pacific.rs:348`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.pacific.map_overlay_start`.

<a id="era-pacific-map_image_start"></a>

### `era.pacific.map_image_start`: 0x00921CDB (detour)

**What it is.** Binds a host-built shader state for Systems/UI/Shaders/PacificMinimap_Wake to the minimap image packet (+0xC4) for the Wake ocean.

- **Site:** in DC0's function 0x00921680, 4937 bytes, +0x65B; original `8B 0D A8 4C 9A 01`; patch: E9 <rel32 to a stub> + 1 x 90; stub saves all state, calls configure_wake_map_image(packet = edi, minimap = esi), restores, then the trampoline.
- **Gate:** era: bf1943 (OPFOR: [debug] map_ocean=1) (era `dev`).
- **Convention:** mid-function before the image packet's submit (push edi / push 1 / 0xF7A5A0 / 0xF7C070 / 0xFA0660).
- **What it must preserve:** full register / flag / FPU save; argument order (edi first, esi second as cdecl) correct
- **Callers and reach:** as above
- **Why it exists:** root cause **data**: the minimap image material cannot name a level-specific shader
- **The fix that would retire it:** the WW2 converter could give the Wake minimap texture / UI material that already carries the ocean look; then retire
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0x921CC5-0x921CF2; renderer getter 0xF82BC0 and lookup site 0x9214B4 verified.
- **OPFOR:** src/dll/gamemode.cpp: same
- **Risks and defects found by HK0:**
  - The shader state is created once and cached by (renderer, manager) address and never released; after a device re-create at the same address (changeResolution) the cached state may be stale.
  - Looks up shader manager vtable slot 7 and renderer slot 8 by index with no type check.
- **How it is verified:** live: Wake minimap ocean, then a resolution change
- **Verdict (HK0):** **keep**, confidence medium.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/pacific.rs:381`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.pacific.map_image_start`.

<a id="era-pacific-play_ui_sound"></a>

### `era.pacific.play_ui_sound`: 0x00F909C0 (detour)

**What it is.** Swaps BFBC2's award sounds for BF1943's stings (dog tag, unlock, trophies).

- **Site:** in DC0's function 0x00F909C0 (spec_argument_to_the_sound), 313 bytes, at its start; original `83 EC 18 53 33 DB`; patch: E9 <rel32 to detour_play_ui_sound> + 1 x 90.
- **Gate:** era: bf1943 (pacific_active) for non-music sounds (era `bf1943`).
- **Convention:** thiscall(ecx = UI sound owner, String* name, bool music; ret 8); detour fastcall(ecx, edx, ptr, i32): matches.
- **What it must preserve:** no relative branch in the copy; the replacement String is an engine-heap string made once with 0x4014C0 and never freed (the callee only reads it)
- **Callers and reach:** 4 per DC0
- **Why it exists:** root cause **data**: the award sounds are named in BFBC2's HUD / award data
- **The fix that would retire it:** the WW2 award data (Pacific career) could name the stings directly; then retire
- **Evidence:** spec rules MENU-HUD-4 (`<suite>/spec/engine/menus.md`), MENU-RT-6 (`<suite>/spec/engine/menus.md`), MOD-MODE-1 (`<suite>/spec/engine/module.md`), PERS-WW2-4 (`<suite>/spec/engine/persistence.md`); exe ret 8; [esp+0x28] after the prologue = the String*.
- **OPFOR:** src/dll/gamemode.cpp: same, marker gated
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: an award in a Pacific match
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/pacific.rs:403`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.pacific.play_ui_sound`.

<a id="era-pacific-hud_rank_slot"></a>

### `era.pacific.hud_rank_slot`: 0x0142B774 (vtable_slot)

**What it is.** The HUD rank-up call plays BF1943's rank sting.

- **Site:** the slot must hold 0x0073EB90; 90 EB 73 00 (= 0x0073EB90); patch: <a 30-byte stub address>.
- **Gate:** installed only if the PlayUiSound hook went in and the slot holds 0x73EB90 with its bytes; active on bf1943 (era `all`).
- **Convention:** vtable 0x142B764 slot 4 (vtable set at 0x782EB2 / 0x783E01); 0x73EB90 is thiscall with 6 stack args (ret 0x18), arg 4 = String* sound (read as begin / end at 0x73EC41).
- **What it must preserve:** the stub keeps ecx, replaces [esp+0x10] (arg 4) with the sting String*, jumps through HUD_RANK_ORIG; only eax / edx clobbered at entry (scratch): yes
- **Callers and reach:** 0 static callers per DC0 (orphan, reached through the vtable)
- **Why it exists:** root cause **data**: as play_ui_sound
- **The fix that would retire it:** as play_ui_sound
- **Evidence:** spec rules MENU-HUD-4 (`<suite>/spec/engine/menus.md`), MOD-CNT-1 (`<suite>/spec/engine/module.md`), MOD-MODE-1 (`<suite>/spec/engine/module.md`); exe 0x73ED22 ret 0x18; vtable 0x142B764: 0x783550, 0x731EB0, 0x73E950, 0x73E980, 0x73EB90 ....
- **OPFOR:** src/dll/gamemode.cpp: same slot
- **Risks and defects found by HK0:** none.
- **How it is verified:** live: a rank-up in a Pacific match
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-26 68d3323 (initial Rust workspace; no round named); audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/pacific.rs:428`. **Table record:** `<suite>/spec/engine/patch_sites/era_menus.toml`, id `era.pacific.hud_rank_slot`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/era_menus.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
