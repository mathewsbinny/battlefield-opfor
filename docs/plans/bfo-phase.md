# battlefield-opfor's phase: the round plans

**Status:** written; checked 2026-11-28 (KB1).

All **queued** unless marked; all static first, with in-game proof when tests resume. Sizes as the reports give
them. Sources: the suite's task registry (`<suite>/tasks/registry.toml`, each task's `scope`: GM2, GM3, UI0-UI3, UI7,
XBM1-XBM7, INP0-INP6, HUB0-HUB5; until 2026-11-28 the ROADMAP's rows); the reports XBM0,
MC0, XB3D0, CA0, MV0, HK0; the round branches on 2026-11-28 ([../research/README.md](../research/README.md)).

## 0. Safety and isolation first (MV0's ranked list)
| Item | Size | State (2026-11-28) |
|---|---|---|
| network guard by resolved address | S | **completed** (bfo-fix3, 5c978fd) |
| licence logic as OPFOR's and the opt-in gate | S-M | **deferred** to the end by the user (2026-11-27) |
| the user-data redirect (Documents, registry, named objects) | S | **completed** (bfo-fix3, 7de94c9) |
| CREDITS / LICENSE | XS | **completed** (KB0 CREDITS; bfo-fix3 29f5bcf) |
| the start-queue hook | S | **completed** (bfo-fix3, 18058ba, at 0x951E00) |
| the missing guards | S | **completed** (bfo-fix3, 70e84e2) |
| stop copying OPFOR's content | L | queued (XM10) |
| the WW2 pipeline into xenolith | XL | queued (XM7) |
| the BFBC2 menu patches and catalogue hooks | M | queued |
| input | L | queued (INP) |
| persistence hardening | M | queued |
| the map-editor export install | M | queued |
| dev hooks and the harness retargeted | M | queued |
| retire the proxy DLL's duplicates | S | **issued** (HK1's branch deletes `opfor-dll`; XM10) |
| port the C++ tests and move private notes | M | private notes moved (DOC1); the tests queued |

Full table: [mv0-summary.md](../research/rounds/mv0-summary.md). bfo-fix4 (**issued**) follows the
2026-11-27 live runs (the window thread on the engine's own message pump, the display mode, exit diagnostics,
BF1943's own HUD config and icons).

## HK: the host's patch sites
HK0 (done) audited every hook, patch, guard and probe against DC0 and wrote the trail in
[../engine/host-patching/README.md](../engine/host-patching/README.md); its fix plan is
[section 5 of its report](../research/rounds/HK0_REPORT_2026-11-27.md#5-the-fix-plan-hk1-onward). HK1 is
**issued**: so far the UI frame hook never calls into a freed main-menu screen (HK1a-4), the level-era parser at
0x8FF330 parses each level's own tag (HK1a-3, part of GM2's work), the era setter at 0x75FCB0 checks its caller
again (HK1a-2), and the proxy crate removed.

## GM: native eras
| Round | Work |
|---|---|
| GM2 | the engine patch set for native eras in the host, exactly as ERA-SITE-1 lists it: the level-tag parser (0x8FF330) learning `PACIFIC` / `BC1`, the setter clamp and a sign-in cave for eras 2 / 3 (era 1 byte-identical), the label thunk, the four name tables, per-era `UISharedConfigAsset` getters with host-built weapon maps, the tag thunks; on GM4's host era table; the tracker's page caves; battlefield-opfor's `ModeId`, menu codes and labels aligned to ERA-NAT-1; every range digest-checked first |
| GM3 | each era's full data set: game-mode partitions with the era's HUD root, loading movies, `<era>_menuConfig`, `<era>_hudConfig`, `<era>_GameTips`, the icon set, a full shared-config clone, award / stats categories, suffix strings and pictures, registered as the engine expects; level descriptions with their own tag and no licence |
| GM0-rest | the readers GM0 did not find; the mode-kind objects' virtual functions; OPFOR's module work (HUD config and icons for Pacific levels) and the parser fix (ERA-OPF-2) |

## UI: the APT menu viewer, editor and in-engine hub
UI0 static RE (the menu callback, unknown command ids, the HUD and generic getters, name aliasing, the main-menu
bundle lifetime, frame-label case, Morph and Button layouts); UI1 formats and byte-exact round trips; UI2 a viewer
(display list, renderer, atlas and glyph text, frame scrubber, binding inspector); UI3 edit and export (an action IR
compiled by the graft builder, layout edits, recipes, never EA content); UI4 (= XBM2) the registries in the host;
UI5 the in-engine hub; UI6 era switch without restart; UI7 console / PC variants by input device. UI0-UI3 are suite
work after the OR rounds. Since the user's decision of 2026-11-28 (TK0's review), UI4-UI7 is UI7 alone: UI4 is XBM2,
UI5 HUB3-HUB4 and UI6 HUB1-HUB2, so each piece of work has one owner.

## XBM: the original Xbox menus
| Round | Work | Size |
|---|---|---|
| XBM1 | Setup stops overwriting OPFOREngine.exe; BFBC1's menu re-staged from pristine without the mouse code; a Rust aptcheck gate on every staged movie; the BIGF writer on DICE's layout (done in bfo-fix); era codes aligned with ERA-NAT-1; the console-call rewrite pass at conversion (rename, remove Xbox-only buttons and screens, constant externs; every edit through the assembler, aptcheck-gated, verified against the pristine movie) | S-M |
| XBM2 (= UI4) | one command registry at the menu callback, one value registry over the three getters, one event sender; a per-era pass / rename / emulate / drop table; era_ui moved off the loading screen's handler | M |
| XBM3 | the console services that keep state, per era: the profile handshake, saves, settings and stats into the era's own Documents folder | S-M |
| XBM4 | the console list service: leaderboards, awards, dog tags, saved games (MC0: M, not L) | M |
| XBM5 | BF1943's Xbox bundle under its own name, name thunks at the two bundle-name sites, its fonts, the Coral Sea / music / trial / tutorial mappings; the re-skin kept as a fallback | M |
| XBM6 | BFBC1's bundle: the campaign flow and the Gunrack (host 3D path, see GRK) | M-L |
| XBM7 | keyboard and mouse in the console menus by host translation to pad events, replacing the injected mouse listener | M |

## INP: input per era
INP0 static (where the aimer applies `Suck*`, the pad dead zone, plane input, the 5000 values) S; INP1 port MOD-IN-1
M; INP2 the bindings writer and HUD prompt names M; INP3 the standard scheme complete S; INP4 per-era aimer /
auto-aim / binding sets swapped on era and device change M; INP5 BFBC1's weapon cycle, BF1943's planes and bombing
raid, a prone decision M-L; INP6 rumble and presets M.

## HUB: the in-engine 4-blade hub
HUB0 static (the front-end bundle's lifetime and reload trigger, digests for the patch ranges) S-M; HUB1 a mutable
router, era hooks always installed and gated at run time, era codes aligned, a host-only hub era M; HUB2 superset
bundle registration, the bundle-name thunk, a front-end reload with no level, a hidden soft-restart fallback M; HUB3
the hub drawn by the host overlay, `opforEnterMode`, back by remapping each game's own quit (a chord for BFBC1) S-M;
HUB4 an APT hub movie from OPFOR's own art and class names M-L; HUB5 grafted Back buttons, append-only S per game.

## GRK, MMAP, LS, LV (from XB3D0)
- **GRK (Gunrack):** GRK0 static S; GRK1 meshes and textures M; GRK2 per-scene shaders M-L; GRK3 host glue and the weapon
  row M; GRK4 polish S.
- **MMAP (3D minimap):** MMAP0 static S; MMAP1 one level M; MMAP2 the other 14 levels M.
- **LS (list screens):** LS0 static S; LS1 the service core M; LS2 BFBC1 server list S; LS3 BFBC1 saves S-M; LS4
  leaderboards and friends M; LS5 per-era careers and BF1943's grid M; LS6 BFBC1 award import and engine L; LS7 BFBC1
  dog tags M.
- **LV (Live and sign-in removal):** LV0 static S; LV1 host value answers and command remaps S-M; LV2 the operand
  patch table S; LV3 the appended filters M; LV4 live runs S. The decisions needed before LV3 were made by the user (2026-11-28): achievements and quick
  match kept, leaderboards and dog tags hidden ([../decisions/README.md](../decisions/README.md)).

## SC: shader coverage
SC1 (**issued**; battlefield-opfor branch `bfo-shaders`, xenolith branch `sc1`): from CA0's ranking: the Gunrack's per-scene shaders, BFBC1 mp_beachhead_day1's
PC shader path, BF1943's hand-held weapons and Dx9 soldiers, Wake water, the minimap collections, rifle grenades,
stragglers; and the provenance of the translated shaders already installed. So far (2026-11-28): xenolith's new
`x360-frostbite-shaders` crate (PC shader databases for ported Xbox content), CLI coverage commands
(`shader-coverage`, `gunrack-shaders`, `bfbc1-level-shaders`, `bf1943-level-shaders`), SM3 samplers in
`x360-xenos-shader` (work in progress), and `opfor-cli` building the databases in the install (work in progress).
XM4 merges the translator back with the suite's `bc2-shader`.

## Order (XBM0 and XB3D0 combined)
1. XBM1, GM2, UI0 + HUB0, INP0; GRK0, MMAP0, LS0, LV0 (all static first).
2. XBM2 (UI4), INP1, INP2; LV1, LS1-LS4 on XBM2's registries.
3. HUB1 + HUB3 (an early proof of switching, restart hidden).
4. XBM3, XBM5 (BF1943), XBM7, XBM4, XBM6 (BFBC1); GRK1 / GRK2 and MMAP1, then GRK3.
5. HUB2 (UI6), INP3-INP5.
6. HUB4, HUB5 after the suite's UI1-UI3.

## Live runs these plans need (none done)
XBM0 L1-L15, MC0 L-MC1 to L-MC3, XB3D0 L-GRK1 to L-GRK4, MV0's three checks. All wait for approved verification runs.
The coordinator's approved runs of 2026-11-27 (`<rounds>/bfo-live`) checked boot and menus for the fix rounds, not
these plans' items.
