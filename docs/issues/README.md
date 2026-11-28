# Known defects and open questions

Status tags: **open**, **fixed** (with the commit), **to confirm**, **on hold**. Contradictions between sources are in
[contradictions.md](contradictions.md).

## battlefield-opfor defects
| # | Defect | Severity | Status | Source |
|---|---|---|---|---|
| B1 | Winsock network guard never installs (ordinal imports bypass the override); DNS and several send paths unguarded | high (offline guarantee) | **open**; bfo-fix3 likely on it (**to confirm**) | MV0 #1 |
| B2 | Documents redirect probably misses `SHGetSpecialFolderPathA`; no registry, mutex, window-name redirects | high (shares data with the base game) | **open** | MV0 #2 |
| B3 | every licensed item granted in every era; all five promo bits set unredeemed | ruling breach | **on hold** (fix when the user asks) | MV0 #3 |
| B4 | the era setter's sign-in gate and the redeem popup patched unconditionally (Vietnam opt-in ignored) | ruling breach | **on hold** | MV0, XB3D0 D |
| B5 | no start-queue hook (per-level licence decision, dev trigger) | medium | **open** | MV0 #4 |
| B6 | missing engine guards; BFBC2-era Onslaught ports lose guards gated to BF1943 / BFBC1 | crash risk | **open** | MV0 #5 |
| B7 | no LICENSE file | release | **open** (CREDITS added in KB0) | MV0 #6 |
| B8 | content copied from OPFOR's game copy (BF1943 690 MB, Onslaught 430 MB, Vietnam 31 files) | provenance | **open** | MV0 #7 |
| B9 | OPFOR's 12 BFBC2 menu patches not applied: the BFBC2 blade shows the online login | high | **open** | MV0 #8 |
| B10 | the era parser detour forces the active era on every level (ERA-OPF-2) | wrong era data | **open** (GM2) | XBM0 K4, GM0 |
| B11 | era numbers disagree (ModeId, `menu_code()`, hub layout) | confusion | **open** (XBM1 / GM2) | XBM0 K5 |
| B12 | era_ui hooks the loading screen's handler, not the HUD's | HUD shims never run | **open** (XBM2) | XBM0 K6 |
| B13 | era 1 loads Vietnam-named HUD config and icons for BF1943 and BFBC1 | crash or wrong render | **open** (GM2 / GM3) | CA0 #1, #3 |
| B14 | BFBC1 menu config missing | hang at the main menu | **fixed** dcb259d | CA0 #2 |
| B15 | BF1943 `ww2_common/ingame` replaced by a stripped copy | crash or wrong HUD | **to confirm** | CA0 #4 |
| B16 | BFBC1 package.mft blocks not stacked | crash | **fixed** 4aabbda | CA0 #5 |
| B17 | cross-era router leaks | wrong UI | **fixed** for Package / Output paths (14739c5); rest **to confirm** | CA0 #6 |
| B18 | BF1943 native bundle without `pacific_menuConfig`, with a stock BFBC2 main_root | hang | config **fixed** 5293621; root **to confirm** | CA0 #7 |
| B19 | BFBC1 font map with 4 of 13 proxies | missing text | **fixed** a2710b4 | CA0 #9 |
| B20 | APT atlases with Xbox texture names | missing images | **open** | CA0 #10 |
| B21 | BFBC1 VO stubbed (6,449 of 6,570 Waves) | silent VO | **open** | CA0 #11 |
| B22 | a startup tombstone hides the stock minimap overlay in every era | wrong overlay | **open** | CA0 #13 |
| B23 | registration hygiene (bundleManifest gaps, LF-only lines, a non-`-00` name) | low | **open** | CA0 #14 |
| B24 | the BFBC1 Gunrack draws nothing (donor shaders, Xbox meshes, no scene glue) | feature missing | **open** (GR rounds) | CA0 rank 1, XB3D0 A |
| B25 | BFBC1 mp_beachhead_day1 has no PC shader path | render | **open** (SC1) | CA0 rank 2 |
| B26 | BFBC1 saved-games list probably empty (a profile hook bypasses the engine case) | likely bug | **to confirm** | XB3D0 C |
| B27 | BF1943's empty leaderboard / friends list requests read past their argument | crash risk | **open** (shim) | XB3D0 C |
| B28 | the host sends BF1943 the wrong presence event, BFBC1 Connected without Connecting, "PS3" where movies test "Ps3" | menu flow | **open** (LV1) | XB3D0 D |
| B29 | the BF1943 boot hang after `changeResolution` (a DXGI render-dispatch deadlock) | hang | **fixed** f121e1c, 1a87039 | live runs |
| B30 | BF1943's black screen (stalled intro list) | hang | **fixed** 2c46139 (a watchdog) | MC0 #1 |
| B31 | BFBC1's NaN hang in EventManager loops | hang | **fixed** 5575f3a | MC0 #2 |
| B32 | BFBC1's injected mouse code broke APT rules (End opcodes) | menu faults | **fixed** 4e201a2 | XBM0 K1 |
| B33 | `config/launch.ini`'s working copy holds a player name and clan tag | privacy | **fixed** in XM1: untracked and gitignored; `config/launch.ini.example` is the template the launcher, host and dll create it from | MV0 #9, XM0 |
| B34 | opfor.ini keys read by no code | low | **open** | MV0 #9 |
| B35 | `stats.txt` not atomic and shared by every era | data loss risk | **open** | MV0 |

## Content defects carried from project-opfor-bfbc2
| # | Defect | Status | Source |
|---|---|---|---|
| C1 | Isla Inocentes' road signs crash the renderer at 0x98BD6E | **open** | OPFOR notes |
| C2 | explosive objects disabled on all four console Onslaught maps | **open** | OPFOR notes |
| C3 | Nelson Bay's stage 2 a hand-run merge | **open** | OPFOR notes |
| C4 | ONS_MP_004 stage 7 Dx9 merge fails its read-back check | **open**; a fix on OR13's branch (**to confirm**) | OR10, ONS4-S7 |
| C5 | ONS_MP_002: units walk to the map edge, attackers shuffle after the first M-COM, a parked route failure; no second Rush stage reached | **open** | OPFOR notes |
| C6 | see-through houses likely on the community mod's Valparaiso and Isla Inocentes | **to confirm** | community mod research |
| C7 | Wake: the hut's concrete floor missing (players fall through), seat alignment off, null input concepts on tripod and window MGs, Vietnam team names | **open** | Wake reviews |
| C8 | Coral Sea: a crash after a plane death (0x00F30005), not reproduced | **open** | QA sweep |
| C9 | 11 `dbxport` defects; Havok w-lane errors | **open** | BF1943 gap spec |
| C10 | bot kills never reach the career save | **open** | PERS-SCORE-2 |

## Open questions
| # | Question | Needs | Source |
|---|---|---|---|
| Q1 | does the PC aimer code apply the `Suck*` aim-assist terms at all? | INP0 static, live run L7 | XBM0 |
| Q2 | does BF1943's ported `DefaultHaloAimer` (yaw = pitch = 5000) win the shared GUIDs? | INP0 | XBM0 |
| Q3 | is the main-menu bundle reloaded on each return to the front end, and can a front-end reload run with no level? | HUB0 / UI0, live runs L11-L12 | XBM0 |
| Q4 | do `userLogin` / `settingsLoaded` fire at boot on PC, and in what order? | live runs L3, L-MC3 | XBM0, MC0 |
| Q5 | does the 3D minimap's mode 1 still draw, update and zoom? | MMAP1 | XB3D0 |
| Q6 | do stats from a full round reach the stats object before the commit? | a full-round test | OPFOR notes |
| Q7 | which Documents folder does the BFBC2 era write in battlefield-opfor? | a live check | MV0 |
| Q8 | where did battlefield-opfor's installed BF1943 Dx9 translations and BFBC1's translated shaders come from? | SC1 | CA0 |
| Q9 | the loaders' tolerance of null menu / HUD / icon assets; a package.mft block's targets; a big-endian database typed Dx9; whether the atlas lookup is platform-suffixed | ER0 | CA0 |
| Q10 | which material slot a plain placed object reports as the hit material | a play-test probe | material slots research |
| Q11 | what EP0 found besides the rank count | EP0's report | (none found) |

## Sources
`<rounds>/{xbm0,mc0,xb3d0,ca0,mv0}/REPORT.md`; battlefield-opfor commits; [../research/opfor/](../research/opfor/README.md)
and [../research/opfor/left-out-summaries.md](../research/opfor/left-out-summaries.md); `<suite>/ROADMAP.md`.
