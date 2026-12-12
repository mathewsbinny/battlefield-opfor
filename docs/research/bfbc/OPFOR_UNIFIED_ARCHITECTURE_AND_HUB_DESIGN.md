# Project OPFOR — Unified 4-Mode Client Architecture, Hub Design, Directory Refactor, and Engine RE Strategy

> Origin: project-opfor-bfbc (not a git repository; the only copy): `OPFOR_UNIFIED_ARCHITECTURE_AND_HUB_DESIGN.md`, sha256 c830d4c4b3d5..., copied in round KB0 (2026-11-27); absolute paths rewritten to the placeholders in `docs/README.md`, the content otherwise unchanged.

> **KB1 (2026-11-28):** superseded as a plan; kept as the source of the hub's design. It unifies the eras inside
> project-opfor-bfbc2's `BFBC2Game.exe` with `dinput8.dll`; the three-repo plan moved that to battlefield-opfor's
> host (K10). Done since: the 256 x 256 sub-tiles and the header expansion (`<xenolith>/engines/frostbite/src/bfbc1/terrain.rs`;
> its sections 2 and 6 list them as to do, K5); the HPD v1 to v2 converter (`xenolith upgrade-hpd`; its "incompatible
> header" is answered by conversion, K4); all 8 BFBC1 Gold Rush maps and 7 SP missions boot (2026-11-26). The hub,
> the native eras and the Xbox menus are the battlefield-opfor phase's rounds (HUB, GM2 / GM3, XBM). Current truth:
> [../../goals/four-era-client.md](../../goals/four-era-client.md), [../../plans/bfo-phase.md](../../plans/bfo-phase.md).

> **KB3 (2026-11-28):** its Oasis is `mp_beachhead_day1`, which is BFBC1's Harvest Day; Oasis is `MP_Ignition_Day1` in
> BFBC1 and `BC1_Oasis` in BFBC2 (K7, settled 2026-11-28). The hub's menus follow the console-menu ruling (2026-11-27:
> Xbox Live buttons removed, EA sign-in gates removed but never ownership checks, the native list screens fed, the
> Gunrack and BFBC1's 3D minimap implemented, rounds GRK and MMAP) and the online-features ruling of 2026-11-28. The
> UI rounds UI4-UI7 shrink to UI7 (review decision). Current truth: [../../eras/bfbc1.md](../../dev/explanation/eras/bfbc1.md),
> [../../engine/menus-apt.md](../../dev/explanation/engine/menus-and-apt.md).

**Document version:** 1.0  
**Date:** 2026-11-24  
**Scope:** Architectural synthesis for unifying **Battlefield 1943**, **Battlefield: Bad Company 2 – Vietnam**, **Battlefield: Bad Company 1**, and **Battlefield: Bad Company 2** inside a single modular `project-opfor-bfbc2` PC client (`BFBC2Game.exe`, Frostbite 1.5, build 795745).  
**Companion Specifications:**
- [BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md](BFBC1_PORTING_SPECIFICATION_AND_VIABILITY.md) — Binary-verified Frostbite 1.0 spec, asset/schema diffs, terrain tile math, and BFBC1 porting roadmap
- [BF1943_SOFTWARE_SPECIFICATION_AND_PORT_GAPS.md](../../dev/reference/bf1943-as-shipped.md) — Binary-verified 85-bundle XBLA spec, Frostbite 1.x trilogy matrix, and Pacific War port gap & accuracy audit
- [BATTLEFIELD_BAD_COMPANY_SOFTWARE_SPECIFICATION.md](../../dev/reference/bfbc1-as-shipped.md) — v1.0 BFBC1 behavioral & gameplay specification

---

## 1. Cross-Title Technical Synthesis (Frostbite 1.0 → 1.5)

Empirical probing of the BFBC1 Xbox 360 ISO, the BF1943 XBLA STFS package, and `project-opfor-bfbc2/game/` confirms that all four titles share a single compatible runtime lineage:

| Dimension | BFBC1 (2008) | BF1943 (2009) | BFBC2 / Vietnam (2010) | Shared Implication for OPFOR |
|---|---|---|---|---|
| **DBX Class Overlap vs. `BFBC2Game.exe`** | **526 / 529 (99.4%)**; 3 missing (`Audio.ValueRef`, `LevelReferencedAssetsData`, `RegroupOrderEntityData`) | **497 / 515 (96.5%)**; 18 missing (Air Raid, RepairStation, DMZ, CarHorn, LandingGear, AwardGrid, UIAnimTex, XBLA) | 100% native | One upgraded `dbxport` (Stage 1 rewrite) serves both console ports |
| **Havok Physics** | `Havok-4.6.1-r1` (v4, BE) | `Havok-4.6.1-r1` (v4, BE) | `Havok-5.5.0-r1` (v5, LE) | `xenolith` `x360-havok::port` serves both; fix `w`-lanes + multi-shape template + 5 BFBC1 edge cases |
| **Skeleton (`ske01.res`)** | 147 bones (**0.0 mm** delta vs. BC2; 0 parent diffs) | 147 bones (142/147 ≤1 mm; 5 face bones 2.9–3.16 cm; 0 parent diffs) | 147 bones | `x360-granny::convert::to_pc` renumbers both cleanly |
| **Shaders & Textures** | `Dx9ShaderDatabase` v117; 92-byte BE `XenonTexture` | `Dx9ShaderDatabase` v117; 92-byte BE `XenonTexture` | `Dx9/10/11ShaderDatabase` v120; 92-byte LE `ITexture` | `x360-xenos-texture` + `x360-xenos-shader` (DX10/11 HLSL) cover both |
| **Terrain Heightfields** | `0x2D` hdr; `2048` main + `128` & **`256`** sub-tiles | `0x2D` hdr; `2048` main + `128` sub-tiles | `0x31` hdr; `1024`/`2048` main + `64`/`128` sub-tiles | One-line `n == 256` addition in `terrain.rs` (`45 + 2×256² + 4×341 = 132,481` exact match); optional `256→128` downsample fallback if runtime caps `N ≤ 128` |
| **Audio (`Wave`)** | `f32` BE rate @ `0x00` + SNR/XMA2 | `f32` BE rate @ `0x00` + SNR/XMA2 | `flags_id` LE @ `0x00` + SPS/EA-XAS v1 | `x360-xma` + `x360-frostbite::wavport` (`bf1943` mode) converts both |
| **UI Runtime (`SwfMovie`)** | EA APT `BIGF` (`.apt`/`.const`/`.geo`) BE | EA APT `BIGF` (`.apt`/`.const`/`.geo`) BE | EA APT `BIGF` (`.apt`/`.const`/`.geo`) LE | **All 4 titles run natively on `BFBC2Game.exe`'s APT engine** once BE→LE converted |
| **AI Navigation (`.hpd`)** | Kynapse `1.3f` LE (13 SP files, incompatible header) | None (0 `.hpd` files) | Kynapse `Kynogon` + `PathdataSectorOffsets` | **BC2 NavKit** regenerates native BFBC2 `.hpd` for both BF1943 and BFBC1 (enabling offline MP bots + BFBC1 SP) |

---

## 2. Porting Accuracy Audit & Prerequisite Fixes

Before scaling to BFBC1, fixing the confirmed pipeline mistakes audited in Pacific War (BF1943) ensures both games reach near-100% DICE parity:

1. **`dbxport` Stage 1 Rewrite** ([DBXPORT_DEEP_AUDIT.md](../opfor/DBXPORT_DEEP_AUDIT.md)):
   - Skeleton-aware `BoneId` remapping (`BoneFakePhysicsData`, `SoldierIKData`, `WeaponBoneIndex`) — fixes 16 wrong bone IDs on BF1943 rifles and prevents the same bug in BFBC1.
   - Global `(partition, guid)` reference resolver — follows relocated GUIDs (fixes `defaulthaloaimer` controller aim assist on 6 ported handhelds).
   - Strict schema conformance gate against `BFBC2Game.exe` TypeInfo — eliminates silent shape/kind mismatches, `drop_untemplated` false drops (`MeshShaderSetAsset`), `ONE_TO_ARRAY` drops, and `bool → int32` float-bit corruption (`1065353216`).
   - Write empty arrays as `TEXT` (matching DICE) rather than `CONTAINER`.
   - Add BFBC1-specific `Audio.ValueRef` lowering/donor pass (4,931 instances).
2. **`havokport` Precision Fixes** ([WW2_FIELD_PARITY_AUDIT.md](../opfor/WW2_FIELD_PARITY_AUDIT.md)):
   - Set `ShapesSubpart.translation.w = 1.0` and add `hkExtendedMeshShape` to `AABB_W`.
   - Provide a multi-shape 5.5.0 template (`hkpListShape`, `hkpBoxShape`, `hkpSphereShape`, `hkpConvexTranslateShape`, `hkpConvexTransformShape`) and resolve the 5/226 BFBC1 Oasis edge-case packfiles.
   - Raycast-verify 4.6.1 MOPP BVH codes against rebuilt 5.5.0 MOPP.
3. **`xenolith` Terrain Patch:**
   - Add `n == 256` to `sub_heightfield` dispatch in `engines/frostbite/src/terrain.rs` (plus an optional `256 → 128` 2× downsample fallback if `BFBC2Game.exe` requires `N ≤ 128`).

---

## 3. Modular 4-Mode APT Hub Design (Tool Suite Design Language)

### 3.1 Layout: 4 Full-Height Chronological "Era Blades" (`1280×720` APT)

Instead of forcing BF1943 and BFBC1 into BFBC2/Vietnam's `main_nav` and 4-kit HUD, the client boots into a neutral **Project OPFOR Hub** styled with the **Tool Suite Design Language** ([tokens.json](file:///<xenolith>/design/tokens.json), Dark theme) — matching `bfbc2-editor.exe` and `xenolith.exe`:

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│  PROJECT OPFOR                             [Profile: Player] [Settings] [X]  │
├──────────────────┬──────────────────┬──────────────────┬─────────────────────┤
│                  │                  │                  │                     │
│   [Pacific Sky   │   [Jungle/Huey   │  [Gold/Smiley    │  [Cold Steel/Ember  │
│    & Corsair]    │    Key Art]      │   Key Art]       │   Key Art]          │
│                  │                  │                  │                     │
│    BATTLEFIELD   │   BFBC2:         │   BATTLEFIELD:   │    BATTLEFIELD:     │
│       1943       │   VIETNAM        │   BAD COMPANY    │    BAD COMPANY 2    │
│   4 Maps · CQ/AS │  5 Maps · MP     │  7 SP · 8 MP     │  13 SP · All MP     │
├──────────────────┴──────────────────┴──────────────────┴─────────────────────┤
│  [◄ ►] Select Era    [Enter / A] Launch    [Tab / Y] Controls    [Esc] Quit  │
└──────────────────────────────────────────────────────────────────────────────┘
```

### 3.2 Exact Tool Suite Token Mapping (`tokens.json` — Dark Theme)

| Hub UI Element | Token | Hex | Purpose |
|---|---|---|---|
| Stage background / outer gutters | `ground` | `#141414` | Neutral canvas behind and between blades |
| Top bar, bottom prompt strip, idle footer plate | `surface-1` | `#1f1f1f` | Anchors global controls and KB+M / gamepad prompt strip |
| Top-bar buttons (hover) & focused blade info plate | `surface-2` | `#2b2b2b` | Subtle elevation for active/hovered elements |
| Pressed controls / active pill | `surface-3` | `#363636` | Pressed tactile feedback |
| Blade & bar dividers | `line` | `#0f0f0f` | Crisp 1 px hairlines separating the 4 blades |
| Secondary button borders | `line-strong` | `#7a7a7a` | `≥ 3:1` contrast control outlines |
| Primary titles & active prompts | `ink` | `#e3e3e3` | High-contrast labels |
| Era metadata (`7 SP · 8 MP`, `4 Maps · CQ/AS`) | `ink-muted` | `#a6a6a6` | Secondary captions |
| Uninstalled / disabled blades (`bfbc2 mods`) | `ink-faint` | `#6c6c6c` | Dimmed `"NOT INSTALLED"` state |
| Hub focus ring / primary CTA / profile badge | `accent` / `on-accent` / `accent-text` | `#3475d0` / `#ffffff` / `#6eaaf0` | Cohesive OPFOR brand accent; focused blade displays full-color era art + subtle era highlight strip (1943 teal `#3BA6A8`, Vietnam amber `#D96B27`, BFBC1 gold `#E0A82E`, BFBC2 ember `#F07B19`) |

### 3.3 APT & Menu Integration Mechanics

- **Minimal APT structure:** 4 fixed-slot sprites (`blade_1943`, `blade_nam`, `blade_bc1`, `blade_bc2`), each with 3 frame labels (`idle`, `focus`, `disabled`), packed into a single `4096×4096` DXT5 `atlas0.res` (script-generated from `tokens.json` + era key art).
- **Mod-aware gating:** `dinput8.dll` exposes `extern.opforInstalledModes` from the install ledger / `modules/` directory; disabled or uninstalled titles show their `disabled` frame and cannot crash on click.
- **Faithful per-game entry:** Clicking a blade triggers a ~300 ms fade-to-black and `FSCommand("opforEnterMode", "<id>")`, switching `menuConfig` (music/UI audio), HUD config, font/loc table, and APT root movie into that title's original menu.
- **Back-to-Hub integration:**
  - **BFBC2 & Vietnam:** Replace their stock side mode-switch tab with a styled **"OPFOR HUB"** button in their native chrome.
  - **BFBC1 & BF1943:** Add an **"OPFOR HUB"** item above Exit in their native main menu list, while keeping their original UI, HUDs, movies, minimaps, fonts, BFBC1's 5-kit deploy screen, and BFBC1's SP campaign menu.
- **Global settings & unified controls:** Profile, Video, Audio Master, and **Normalized Controls (KB+M + native DICE controller support)** live in the Hub's top bar, building on OPFOR's `CONTROLLER_PLAN.md`, `padaimer.cpp`, and `prompts.cpp`.
- **Required APT tooling:** Extend `bfbc2-console-readers/apt.py` into a **BE → LE APT movie converter** (byte-swapping `.apt`, `.const`, `.geo` and 4-byte-aligned AVM1 immediates + KB+M prompt glyphs) and add a per-mode `FSCommand` / `extern.*` bridge in `dinput8.dll`.

---

## 4. Final Release Directory Architecture Refactor

### 4.1 Current Directory Comparison & Clutter Sources

- **BFBC1 (ISO):** `default.xex` + `dist/xenon/` + `Output/xenon/` (AI `.hpd`, `.res` movies).
- **BF1943 (STFS):** `default.xex` + `dist/xenon/` (no `Output/`).
- **BFBC2 PC (`game\`):** `BFBC2Game.exe` + `Dist\win32\` (`game:` mount) + `Package\` (`package:` overlay mount) + `Output\win32\` (`ai/`, `movies/`). Currently cluttered with EA's unused `Support\` folder, legacy `.opfor-last`/`.opfor-*-orig` backups, loose OPFOR `.ini`/`.txt` files in the `.exe` root, and all DLC/mod levels mixed flat inside `Package\levels\`.

### 4.2 Target Modular Release Layout

**Phase 1 — Option A (Zero VFS Hooks, Immediate Cleanup):**
Move all OPFOR configs, user data, logs, and ledger out of `engine\`, strip EA's `Support\` folder, and migrate legacy `.opfor-*` backups into `ledger\`:

```text
OPFOR/
├── OPFOR.exe                       # Launcher (sets cwd = engine\)
├── config/                         # opfor.ini, maps.ini, opfor_console_aimer.ini
├── user/                           # profile.ini, stats.txt, onslaught_times.ini, logs/
├── ledger/                         # Atomic install ledger + disabled mod staging
└── engine/                         # Clean Frostbite runtime (BFBC2Game.exe, dinput8.dll, Dist/, Package/, Output/)
```

**Phase 2 — Option B (True Per-Era `modules/` Layout via Win32 VFS Hook — Zero Engine RE):**
Hook standard Win32 `kernel32.dll` file APIs (`CreateFileA/W`, `GetFileAttributesA/W`, `GetFileAttributesExW`, `FindFirstFileA/W`) inside `dinput8.dll` to route `Package\`, `Output\win32\`, and cached merged manifests (`cache\package.mft`, `bundleManifest`, `startup-00.fbrb`) cleanly to self-contained per-era folders — leaving `engine\` **100% pure, untouched stock BFBC2**:

```text
OPFOR/
├── OPFOR.exe                       # Launcher
├── config/                         # opfor.ini, maps.ini, opfor_console_aimer.ini
├── user/                           # profile.ini, stats.txt, onslaught_times.ini, logs/
├── cache/                          # Auto-merged package.mft, bundleManifest, startup-00.fbrb
├── ledger/                         # Install ledger & mod state
├── engine/                         # 100% untouched stock BFBC2 PC install
└── modules/                        # Self-contained, drop-in era modules
    ├── hub/                        # 4-Blade OPFOR Hub APT + Tool Suite atlas
    ├── bfbc1/                      # bfbc1_common, levels/, menu/, movies/, ai/, manifest.json
    ├── bf1943/                     # ww2_common, levels/, menu/, ai/, manifest.json
    ├── vietnam/                    # nam_* overlays & menu, manifest.json
    └── onslaught/                  # ons_* maps & ai/, manifest.json
```

---

## 5. Targeted Engine Reverse Engineering Strategy (`BFBC2Game.exe`)

### 5.1 What Requires **Zero** Engine RE
- Directory refactoring (both Option A and Option B's Win32 `modules/` VFS).
- All offline console-to-PC asset conversions (`xenolith` + `bfbc2-tool-suite`: textures, meshes, Havok 4.6.1→5.5.0, Granny skeletons/animations, terrain/water, XMA2→EA-XAS audio, DX10/11 Xenos→HLSL shaders, NavKit `.hpd` generation).

### 5.2 High-ROI Targeted Engine RE (Where Data Conversion Hits an Engine Ceiling)

| Target Area | Concrete Payoff |
|---|---|
| **1. True 4-Mode Tables** | Extend the 33 already-mapped mode-reader sites (`WW2_THIRD_MODE.md`) so BFBC1 and BF1943 own independent `menuConfig`, `hudConfig`, `WeaponData` maps, unlock/award trees, and loc tables instead of piggybacking on Vietnam (mode `1`). |
| **2. Missing Gameplay & Entity Classes** | Confirm/lift any hardcoded 4-kit limit for **BFBC1's 5 kits**; verify dormant `ArtilleryStrikeEntityData` & `LaserDesignatorEffectsData` handlers; finalize BF1943's `TeamVehicleProjectileEntityData` / `ScorePartComponentData` (Air Raid) and hold-to-honk `CarHornComponentData`. |
| **3. Fixed-Wing & Vehicle AI (`G2`)** | BFBC2 has no fixed-wing AI; RE of `AISystem` / vehicle pilot controllers is the only path to offline bot play on **Coral Sea** and full combined-arms AI across all 4 modes. |
| **4. Runtime `BundleManager` Mounting** | Optional upgrade over `cache/` merging: mount/unmount `modules\<era>\` manifests directly in memory when switching Hub blades. |
| **5. APT UI Audio, Native Controller & Careers** | Decode BFBC2's menu UI sound lookup (closing BF1943 `A11` + BFBC1 menu SFX); wire unified XInput/gamepad + aim assist cleanly in `InputManager`; hook scoring/round-end events for separate per-era offline careers (`G15`). |
| **6. Hard Crash & Edge-Case Resolution** | Root-cause the Coral Sea post-plane-death crash (`0x00F30005`), verify `UseWeaponMesh` on kit-bag drops, combat-area ceiling `Height`, and native `256×256` terrain sub-tile support. |

### 5.3 Low-ROI RE to Avoid
Do **not** reverse engineer or reimplement Frostbite's renderer, Havok 5.5.0 solver, Granny runtime, FbRB loader, or EA-XAS audio engine — the offline `xenolith` + `bfbc2-tool-suite` pipeline already feeds them native PC data deterministically.

---

## 6. Master Unified Execution Order

1. **Foundation Hardening:** Land `dbxport` Stage 1 rewrite + `havokport` `w`-lane/multi-shape template fixes + `terrain.rs` `256×256` sub-tile patch.
2. **Directory Refactor (Option A → Option B):** Clean up `game\` into `OPFOR/{config,user,ledger,engine}` and add the Win32 `modules/` VFS layer in `dinput8.dll`.
3. **4-Blade OPFOR Hub & APT Converter:** Build the Tool Suite-styled 4-Blade Hub APT, BE→LE APT converter, and `FSCommand`/`extern.*` DLL bridge; complete unified KB+M + DICE controller support.
4. **Close Pacific War (BF1943) Gaps:** Merge/verify `ww2/air-raid` (Wake, Guadalcanal, Iwo Jima), complete human playtests, add NavKit bots + fixed-wing AI, and implement the BF1943 career/awards engine.
5. **BFBC1 Vertical Slice → Full Port:** Build `Audio.ValueRef` lowering and `bfbc1_common` deduplicator → ship **Oasis** (`mp_beachhead_day1`) with BFBC1's native APT UI + NavKit bots → expand to all 8 launch Gold Rush maps, 5 kits, Auto-Injector/Laser Designator, and finally the 7-mission Singleplayer Campaign.
