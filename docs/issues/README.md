# Known defects and open questions

Status tags: **open**, **fixed** (with the commit), **pending** (fixed on an unmerged branch, named with its commit),
**to confirm**, **on hold**. Contradictions between sources are in
[contradictions.md](contradictions.md).

## battlefield-opfor defects
**KB3 (2026-11-28)** checked every row against battlefield-opfor main (2f09351, after bfo-fix3's merge 4036e32, KB1
and HK0's docs) and the two pending branches: **bfo-fix4** (`c44175f`, 6 commits) and **hk1** (`944e5c2`, 15 commits).
"pending" names the branch and commit that fixes a row; it becomes **fixed** when the branch merges.

**DOC2 (2026-11-28)** added the rows the live run VR3 opened (B44-B52, C11-C12) and updated B13, B26, B28 and B37 from VR3,
FIX7b, XBM34-0 and XBM6-0, and Q4. FIX7a's results do not exist yet: its rows stay as VR3 diagnosed them.

| # | Defect | Severity | Status | Source |
|---|---|---|---|---|
| B1 | Winsock network guard never installs (ordinal imports bypass the override); DNS and several send paths unguarded | high (offline guarantee) | **fixed** 5c978fd (bfo-fix3): the guard routes every import by resolved address, ordinals included; DNS (`gethostbyname`, `gethostbyaddr`, `getaddrinfo`), `send` / `sendto` / `WSASendTo`, WinHttp and ICMP covered; a live traffic check is still to run (NET-WIRESHARK, merged into LIVE-RUNS) | MV0 #1 |
| B2 | Documents redirect probably misses `SHGetSpecialFolderPathA`; no registry, mutex, window-name redirects | high (shares data with the base game) | **fixed** 7de94c9 (bfo-fix3): `SHGetSpecialFolderPathA` hooked, per-era folders under `<Documents>/Battlefield OPFOR/<era>`, the ROME registry key moved to the host's own, `BFBC2*` mutex / event / semaphore names suffixed; `FindWindowA` only logged | MV0 #2 |
| B3 | every licensed item granted in every era; all five promo bits set unredeemed | ruling breach | **on hold**: licensing is deferred to the end of the project (the user, 2026-11-27); 18058ba leaves the per-level licence decision out on purpose (`TODO(licensing)` in `start_queue.rs`) | MV0 #3 |
| B4 | the era setter's sign-in gate and the redeem popup patched unconditionally (Vietnam opt-in ignored) | ruling breach | **on hold** (licensing deferred). Related, **pending** hk1 1de3dd9 (HK1a-2): the setter checks its caller again, so only the menu's era change passes a menu code; the unconditional gate patch itself stays until the licensing round (the console-menu ruling removes EA sign-in gates, never ownership checks) | MV0, XB3D0 D |
| B5 | no start-queue hook (per-level licence decision, dev trigger) | medium | **fixed** 18058ba (bfo-fix3): the hook at 0x951E00 and the `[dev]` trigger; the licence decision is deferred (B3). bfo-fix4 44b12a5 adds the trigger's keys to `opfor.ini` (**pending**) | MV0 #4 |
| B6 | missing engine guards; BFBC2-era Onslaught ports lose guards gated to BF1943 / BFBC1 | crash risk | **fixed** 70e84e2 (bfo-fix3): OPFOR's 0x577390 / 0x4EB4B0 / 0x5DEB30 guards and probes, the VO and texture-binding guards in every era. Follow-ups **pending**: hk1 (HK1b-1 to HK1b-5: hit counters, one pointer rule, four guards that broke the engine's bookkeeping, dead guards removed) and bfo-fix4 c44175f (a nested guard dropped) | MV0 #5 |
| B7 | no LICENSE file | release | **fixed** 29f5bcf (bfo-fix3): MIT `LICENSE`, `CREDITS.md` | MV0 #6 |
| B8 | content copied from OPFOR's game copy (BF1943 690 MB, Onslaught 430 MB, Vietnam 31 files) | provenance | **open** (XM9-XM11: bfo builds from the xenolith ports) | MV0 #7 |
| B9 | OPFOR's 12 BFBC2 menu patches not applied: the BFBC2 blade shows the online login | high | **pending** sp2 (SP-2, 2026-11-28): `opfor-cli bfbc2-menus` applies them into `modules/bfbc2/menu/main/mainmenu-00.fbrb` (and the Vietnam module's), with the catalogue hooks 0x95178F / 0x956C2F / 0x9421F0 and the Dog Tags tab hidden (`mp_stats_dog_tags.patch`); the Onslaught menu picture and loading text not ported; no live run | MV0 #8 |
| B10 | the era parser detour forces the active era on every level (ERA-OPF-2) | wrong era data | **pending** hk1 fb30823 (HK1a-3): the parser at 0x8FF330 reads each level's own tag; the console eras' converted levels still carry the donor's BC2 tag, so they read as the session's era until the conversions tag them (GM2) | XBM0 K4, GM0 |
| B11 | era numbers disagree (ModeId, `menu_code()`, hub layout) | confusion | **open** (XBM1 / GM2) | XBM0 K5 |
| B12 | era_ui hooks the loading screen's handler, not the HUD's | HUD shims never run | **open** (XBM2): main still detours 0x753540 | XBM0 K6 |
| B13 | era 1 loads Vietnam-named HUD config and icons for BF1943 and BFBC1 | crash or wrong render | BFBC1 **fixed** c85202f (bfo-fix3: the mode table names BFBC1's stock `hudConfig`, `icons0` / `icons_data`, `GameTips`); BF1943 **pending** bfo-fix4 4f4a663 (its own `hudConfig` and `icons0` / `icons_data`, not Vietnam's); VR3 (2026-11-28, live) still hit the null-group guard 0xF9CAA0 108 times on Wake, see B49 | CA0 #1, #3, VR3 |
| B14 | BFBC1 menu config missing | hang at the main menu | **fixed** dcb259d | CA0 #2 |
| B15 | BF1943 `ww2_common/ingame` replaced by a stripped copy | crash or wrong HUD | **fixed** c85202f (bfo-fix3): rebuilt only from the conversion's own base, refused if it lacks the HUD assets | CA0 #4 |
| B16 | BFBC1 package.mft blocks not stacked | crash | **fixed** 4aabbda | CA0 #5 |
| B17 | cross-era router leaks | wrong UI | **fixed** (`14739c5`, `c85202f`, confirmed): `VfsRouter::for_era_with` isolates `Package/`, `Output/`, `Dist/` base layer, `package-<era>.mft`, and `startup-00.fbrb` strictly to `active_mode` + era-neutral modules | CA0 #6 |
| B18 | BF1943 native bundle without `pacific_menuConfig`, with a stock BFBC2 main_root | hang | **fixed** (`5293621` + `xbm5.rs`, confirmed): `stage_bf1943_mainmenu` stages BF1943's pristine Xbox 360 `main_root.res` and mirrors `Menu/pacific_menuConfig.dbx` | CA0 #7 |
| B19 | BFBC1 font map with 4 of 13 proxies | missing text | **fixed** a2710b4 | CA0 #9 |
| B20 | APT atlases with Xbox texture names | missing images | **fixed** c85202f (bfo-fix3: `opfor-cli rename-xenon-atlases`, `_textures_xenon` to `_textures_Win32` in place); applies to an install on its next sync | CA0 #10 |
| B21 | BFBC1 VO stubbed (6,449 of 6,570 Waves) | silent VO | **fixed** (`cv2` merged): `port-bfbc1`'s streaming stage reads the `vo\` and `ui\` bundles with `level-00`, so `sound/vo` streams are kept and transcoded (`opfor-cli port-bfbc1-streaming`); live listening check open | CA0 #11, CT1 |
| B22 | a startup tombstone hides the stock minimap overlay in every era | wrong overlay | **fixed** c85202f (bfo-fix3: `sync-cache` drops the tombstones) | CA0 #13 |
| B23 | registration hygiene (bundleManifest gaps, LF-only lines, a non-`-00` name) | low | LF-only lines and the non-`-00` name **fixed** c85202f (bfo-fix3); the bundleManifest gaps **open** | CA0 #14 |
| B24 | the BFBC1 Gunrack draws nothing (donor shaders, Xbox meshes, no scene glue) | feature missing | **open** (GRK0-GRK4; SC1 builds the Gunrack's databases) | CA0 rank 1, XB3D0 A |
| B25 | BFBC1 mp_beachhead_day1 has no PC shader path | render | **open** (SC1, branch bfo-shaders, not merged) | CA0 rank 2 |
| B26 | BFBC1 saved-games list probably empty (a profile hook bypasses the engine case) | likely bug | **fixed** (`LS3` merged in `console_lists.rs` / `console_menu.rs`): `savedGames` rows and campaign save/resume routes are served offline | XB3D0 C, XBM6-0 |
| B27 | BF1943's empty leaderboard / friends list requests read past their argument | crash risk | **pending** hk1 f5ae977 (HK1a-6: the argument padded to two fields before 0x77C1D2 / 0x77C271 read them) | XB3D0 C |
| B28 | the host sends BF1943 the wrong presence event, BFBC1 Connected without Connecting, "PS3" where movies test "Ps3" | menu flow | **open** (LV1); the "Ps3" spelling is CUI-PS3FIX (CUI0 confirmed that PlayStation art needs exactly "Ps3"); the missing `userLogin` / `settingsLoaded` handshake is B45 | XB3D0 D |
| B29 | the BF1943 boot hang after `changeResolution` (a DXGI render-dispatch deadlock) | hang | **fixed** f121e1c, 1a87039 | live runs |
| B30 | BF1943's black screen (stalled intro list) | hang | **fixed** 2c46139 (a watchdog) | MC0 #1 |
| B31 | BFBC1's NaN hang in EventManager loops | hang | **fixed** 5575f3a | MC0 #2 |
| B32 | BFBC1's injected mouse code broke APT rules (End opcodes) | menu faults | **fixed** 4e201a2 | XBM0 K1 |
| B33 | `config/launch.ini`'s working copy holds a player name and clan tag | privacy | **fixed** in XM1: untracked and gitignored; `config/launch.ini.example` is the template the launcher and host create it from; d4b6e51 applies the game's clan-tag rule (ASCII letters and digits, at most 4) | MV0 #9, XM0 |
| B34 | opfor.ini keys read by no code | low | **fixed**: removed all 11 dead keys from `config/opfor.ini` and added `ini::tests::repo_opfor_ini_has_no_dead_keys` regression guard | MV0 #9 |
| B35 | `stats.txt` not atomic and shared by every era | data loss risk | **fixed**: atomic write (`d4b6e51`) + per-era isolation (`persistence::rules::stats_paths_for_era` & `EP4` `stats_paths_for_era_idx`: `user/bfbc1/`, `user/bf1943/`, while BC2/Vietnam keep `user/`) | MV0 |
| B36 | the "Oasis" labels and `opfor-cli port-bfbc1 --mode oasis` name `mp_beachhead_day1`, which is BFBC1's Harvest Day; Oasis is `MP_Ignition_Day1` | wrong name | **open** (new in KB3, from K7: `crates/opfor-cli/src/port.rs:758`, `crates/opfor-host/src/menu_canvas.rs`, `ui_state.rs`, `config/maps.ini` `[BFBC1_OASIS]`) | [contradictions.md](contradictions.md) K7 |
| B37 | BFBC1 hangs InMenu: the game window ran on a render worker, not the engine's message-pump thread | hang | **pending** bfo-fix4 6d1784d (VR3's live run did not reproduce a hang: its stall after `startPressed` is B45) | bfo-fix4, VR3 |
| B38 | the display settings' mode was read as an integer, so the same-mode check never fired | needless mode changes | **pending** bfo-fix4 4a0a4c7 | bfo-fix4 |
| B39 | the UI frame hook 0x92A160 could call into a freed main-menu screen | crash risk | **pending** hk1 2b1b4cb (HK1a-4) | HK0 audit |
| B40 | the exe's TLS: the host wrote a TLS index at 0x187AC7C and left a slot-0 thread local unplaced | crash risk | **pending** hk1 df19d0e (HK1a-5) | HK0 audit |
| B41 | the WW2 handlers (input frame, LCVP spawner, repair, landing gear's ground probe, the air raid's minimap selector) read game memory unguarded | crash risk | **pending** hk1 cd022bd (HK1a-7) | HK0 audit |
| B42 | `opfor-dll` (`dinput8.dll`) still built and deployed beside the host | dead path | **pending** hk1 863d3ca (HK1a-1: removed; Setup removes a deployed one only when it is ours) | K10 |
| B43 | the stats commit detour (`persistence.rs`) ignored the hand-over argument (0 = the 300 s checkpoint, 1 = the finalize): every campaign save rewrote `stats.txt` from the campaign player's stats, and the first checkpoint ended the Onslaught clock | high (career data loss) | **pending** sp2 (SP-2, 2026-11-28): only a finalize writes; a multiplayer round's end writes `stats.txt` and ends the Onslaught clock, a campaign save writes `user\stats_campaign.txt`; the session from the engine's single-player byte (UI manager +0x82CC0); offline tests; no live run yet | DQ7 |
| B44 | Offline Matches' JOIN GAME sends `startFindServer` with the level `any` (mode in the third field), so the engine's own matchmaking runs and crashes at 0x5FD30A reading a null server list (2 of 2, deterministic) | high (offline multiplayer from the menu) | **open** (VR3 A1: FIX6's profile-dialog fix works, V5 is only half fixed); FIX7a routes the join to a hosted local level, **in progress** | VR3 |
| B45 | the PC executable never sends `userLogin` / `settingsLoaded` (sender 0x94F490 has no caller), so BFBC1's menu waits forever after `startPressed`; the host's handshake was BF1943-only | high (BFBC1 menu) | **pending** fix7b 63d9b40 (the handshake for BFBC1, once per era); live proof not run | VR3, FIX7b, XBM34-0 |
| B46 | BFBC1's Xbox partitions write reference values upper case; the PC loader resolves none, so every level object is null and the load crashes at 0x547FFB (Harbour, SP_01) | high (BFBC1 levels) | **pending** fix7b 63d9b40 (`opfor-cli console-refs-case`, run by `port-bfbc1`; 80 installed bundles repaired); live proof not run, later faults possible | VR3, FIX7b |
| B47 | Onslaught levels need their base (Dist) bundle: the terrain's undergrowth meshes live there, and battlefield-opfor copied only the patch halves, so ONS_MP_002 hangs in the level load (2 of 2) | high (Onslaught) | **pending** fix7b 63d9b40 (the VFS's module base layer; 19 base files, 340 MB, staged); live proof not run | VR3, FIX7b |
| B48 | a crash through the engine's main-loop handler ends with process exit code 0, so a launcher or watchdog cannot tell a crash from a quit | low | **open** (the crash report itself works, V7) | VR3 |
| B49 | BF1943 Wake: the null-group guard 0xF9CAA0 fires 108 times, then a crash at 0xF90DD4 on the main thread, although the translated icon data is installed | high (the Pacific War) | **open**, FIX7a **in progress** (B46's upper-case reference cause does not apply: Wake's references are lower case) | VR3, FIX7b |
| B50 | BF1943's native menu: four rows show raw keys (`MENU_TITLE_PRIVATEMATCH`, `_ACHIEVE`, `_BUY_FULL`, `_ARCADE`), a "Test" sticker over the logo, an X prompt with no label | low (cosmetic) | **open** | VR3 |
| B51 | BFBC1 and BF1943's console menus call `addProperty` and related script functions the PC APT runtime lacks (getters and setters never run: `dice.JoypadEvent.enabled`, award progress, list cells, the crosshair; also `getTextWidth` for the HUD round counter, `setNewTextFormat`); an undefined extern's `.length` is the menu-editor crash class | medium (silent wrong reads) | **open** (answer in the host's value registry or the runtime) | XBM34-0 |
| B52 | BFBC1's campaign menu path: `newSP` / `continueSP` intercepted by the host (difficulty lost, save ignored), a failed continue never answers the menu, mission-select rows not served, 85 cutscene bundles not ported | high (BFBC1 campaign) | **open**; plan XBM6 (core), LS3, XBM6-CUT, XBM6-PERS | XBM6-0 |

## Content defects carried from project-opfor-bfbc2
| # | Defect | Status | Source |
|---|---|---|---|
| C1 | Isla Inocentes' road signs crash the renderer at 0x98BD6E | **fixed offline** (`CV1` shader-db mesh-part merge + `ONS-SIGN1` 36-byte PC rigid-mesh vertex decl in `xenolith/ports/bfbc2-console`); live render check open | OPFOR notes |
| C2 | explosive objects disabled on all four console Onslaught maps | **open** | OPFOR notes |
| C3 | Nelson Bay's stage 2 a hand-run merge | **open** | OPFOR notes |
| C4 | ONS_MP_004 stage 7 Dx9 merge fails its read-back check | **open**; a fix on OR13's branch (**to confirm**) | OR10, ONS4-S7 |
| C5 | ONS_MP_002: units walk to the map edge, attackers shuffle after the first M-COM, a parked route failure; no second Rush stage reached | **open** | OPFOR notes |
| C6 | see-through houses likely on the community mod's Valparaiso and Isla Inocentes | **to confirm** | community mod research |
| C7 | Wake: the hut's concrete floor missing (players fall through), seat alignment off, null input concepts on tripod and window MGs, Vietnam team names | **open** | Wake reviews |
| C8 | Coral Sea: a crash after a plane death (0x00F30005), not reproduced | **open** | QA sweep |
| C9 | 11 `dbxport` defects; Havok w-lane errors | **open** | BF1943 gap spec |
| C10 | bot kills never reach the career save | **open** | PERS-SCORE-2 |
| C11 | the DBX XML printer writes a tiny float (a positive denormal) as its integer bits, so NavKit's object reader took two nam_mp_006 trench placements (and about 20 others on seven levels) as rotated slabs millions of metres wide: straight gaps up to 276 m in the Vietnam 006 maps' ground samples | **open** (suite; fix: read placement transforms from the binary values; the printer stays, round trips depend on it) | NAV-GAPS0 |
| C12 | the installed Wake `level-00` holds the older converter's output for 17 L8 textures | **open** (stale install; reinstall Wake from the WW2 pipeline, then re-run the shader step) | AUD-FIX1 |

## Open questions
| # | Question | Needs | Source |
|---|---|---|---|
| Q1 | does the PC aimer code apply the `Suck*` aim-assist terms at all? | INP0 static, live run L7 | XBM0 |
| Q2 | does BF1943's ported `DefaultHaloAimer` (yaw = pitch = 5000) win the shared GUIDs? | INP0 | XBM0 |
| Q3 | is the main-menu bundle reloaded on each return to the front end, and can a front-end reload run with no level? | HUB0 / UI0, live runs L11-L12 | XBM0 |
| Q4 | do `userLogin` / `settingsLoaded` fire at boot on PC, and in what order? | **answered statically** (XBM34-0, 2026-11-28): the sender 0x94F490 has no caller, so the PC never sends `userLogin`; the host must send it, then `settingsLoaded`, once per era after `readyToLogin` / `startPressed` (B45); the order is confirmed live only after FIX7b's runs | XBM0, MC0, XBM34-0 |
| Q5 | does the 3D minimap's mode 1 still draw, update and zoom? | MMAP1 | XB3D0 |
| Q6 | do stats from a full round reach the stats object before the commit? | **answered statically** (DQ7, 2026-11-28; PERS-SAVE-2 / PERS-SCORE-2): the round's results are in the scoring record and, through its stats pointer, in the stats object, which the hand-overs pass on; a full-round test with the kill probe still confirms it (bot kills: C10) | OPFOR notes, DQ7 |
| Q7 | which Documents folder does the BFBC2 era write in battlefield-opfor? | a live check | MV0 |
| Q8 | where did battlefield-opfor's installed BF1943 Dx9 translations and BFBC1's translated shaders come from? | SC1 | CA0 |
| Q9 | the loaders' tolerance of null menu / HUD / icon assets; a package.mft block's targets; a big-endian database typed Dx9; whether the atlas lookup is platform-suffixed | ER0 | CA0 |
| Q10 | which material slot a plain placed object reports as the hit material | a play-test probe | material slots research |
| Q11 | what EP0 found besides the rank count | EP0's report | (none found) |

## Sources
`<rounds>/{xbm0,mc0,xb3d0,ca0,mv0}/REPORT.md`; round results of 2026-11-28 (VR3, FIX7b, XBM34-0, XBM6-0, NAV-GAPS0, AUD-FIX1); battlefield-opfor commits (KB3: main 2f09351, bfo-fix4 c44175f, hk1
944e5c2); [../research/opfor/](../research/opfor/README.md)
and [../research/opfor/left-out-summaries.md](../research/opfor/left-out-summaries.md); `<suite>/ROADMAP.md`.
