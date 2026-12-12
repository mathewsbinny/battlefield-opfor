# Project OPFOR — Re-Hosted Engine Architecture (`OPFOREngine.exe`)

> Origin: project-opfor-bfbc (not a git repository; the only copy): `OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md`, sha256 d14fbe572355..., copied in round KB0 (2026-11-27); absolute paths rewritten to the placeholders in `docs/README.md`, the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale; the host it designs exists (`crates/opfor-host`, `OPFOREngine.exe`). Wrong or
> out of date:
> - **Havok:** BFBC2 uses Havok 5.5.0, not "6.5" (`<suite>/spec/formats/havok.md`; K8).
> - **Milestone 1** says "all 4 eras" and lists three; the fourth is BFBC1 (K9).
> - **Guards:** "187 / 187 on BFBC1, 6 / 6 on BF1943, 2 / 2 on BFBC2 / Vietnam" (section 7) is the 2026-11-26 count.
>   HK0 (2026-11-27) counts 275 level-fix sites on main: 7 in every era, 29 more in BF1943 and BFBC1, 239 more in
>   BFBC1 alone ([../../engine/host-patching/levelfix.md](../../dev/reference/host-patches/levelfix.md); K3).
> - **Saves:** the per-era folders are now `<Documents>\Battlefield OPFOR\<era>\`, through the game's real lookup
>   `SHGetSpecialFolderPathA` (bfo-fix3, 7de94c9), not `Documents\Project OPFOR\`.
> - **The proxy:** `opfor-dll` (`dinput8.dll`) is still in main but is being removed by HK1 (**issued**).
> - **TLS:** HK1 (HK1a-5) removes the TLS index write at 0x187AC7C that this design prescribes.
>
> Current truth: [../../architecture/battlefield-opfor.md](../../dev/explanation/architecture.md),
> [../../engine/host-patching/README.md](../../dev/reference/host-patches/README.md).

> **KB3 (2026-11-28):** pointers brought to tonight's state. bfo-fix3 is merged (4036e32: the network guard by
> address, the per-era user-data redirect, the start-queue hook at 0x951E00, the engine guards). The proxy's removal
> (HK1a-1, 863d3ca) and the TLS change (HK1a-5, df19d0e) are on the hk1 branch, **pending** with HK1's other fixes
> (the era setter's caller check, the per-level parser tag, the hit counters and one pointer rule for the guards, the
> host checking itself against the patch-site table). Milestone 4 (the entity factory) is merged into the EP1-EP4
> rounds, with the BF1943 air-raid classes under AIRRAID, now a bfo host round (review decisions BFBC-M4, AIRRAID).
> Licensing is deferred to the end of the project (the user, 2026-11-27). Current truth:
> [../../engine/host-patching/README.md](../../dev/reference/host-patches/README.md),
> [../../issues/README.md](../../issues/README.md).

> **Status:** Architecture & Engineering Design Specification (Binary-Verified against `BFBC2Game.exe` PC Build 795745)
> **Scope:** Replacing external `dinput8.dll` proxy injection with a custom 32-bit Rust host executable (`opfor-host` → `OPFOREngine.exe`) that maps `BFBC2Game.exe` at its native fixed base (`0x00400000`) as an in-process binary engine library, while leaving Frostbite 1.5's 3D rendering, Havok 6.5 physics, destruction, and audio middleware intact.

---

## 1. Executive Summary & Rationale

### The Problem with External Proxy Hooking (`dinput8.dll`)
When Windows launches stock `BFBC2Game.exe` with a `dinput8.dll` proxy:
- **Frostbite owns `WinMain`, process identity, and startup order.** It creates its own window, sets its own PE icon, runs its intro movie state machine, mounts the stock BFBC2 menu, and only *afterward* can our DLL react (e.g., intercepting `CreateWindowEx`, hiding `.res` movies via Win32 VFS, waiting for `MainMenuDispatcher` to capture `menuSelf`, and firing `changeGameMod` asynchronously).
- Every behavioral change fights stock startup timing, causing edge cases like 2-second black screens during skipped intro movies, brief BFBC2 title flashes before switching to Vietnam or 1943, and fragile late-binding UI hooks.

### Why "Binary-as-a-Library" Re-Hosting Is the Right Solution
| Approach | Effort | Keeps Frostbite 3D/Havok/Audio? | Owns `WinMain`, Boot, Window, Icon & VFS? | Incremental Subsystem Replacement? |
| :--- | :--- | :--- | :--- | :--- |
| External `dinput8.dll` Proxy | Low | Yes | Partial (reactive, late-bound) | Limited by stock boot order |
| **Re-Hosted `OPFOREngine.exe` (Chosen)** | **Moderate (days for loader, incremental after)** | **Yes (100% untouched)** | **Yes (from instruction 0)** | **Yes ("Ship of Theseus" by subsystem)** |
| Full Decompilation & Recompilation | Extreme (multi-year) | No (must rewrite/relink all ~19 MB) | Yes | Only after massive upfront work |

**Core principle:** Treat `BFBC2Game.exe` as a **read-only compiled engine payload** (`engine/BFBC2Game.exe` or `engine/frostbite.bin`) loaded into memory by our own `OPFOREngine.exe`. We keep Frostbite's DX9/10/11 renderer, shaders, Havok 6.5 physics, destruction, and audio intact, while incrementally taking ownership of startup, windowing, splash/UI, VFS, game modes, networking, and custom BF1943/BFBC1 entity adapters in clean Rust.

---

## 2. Architecture Split: 32-Bit Engine Host + 64-Bit Tool Suite

`BFBC2Game.exe` is 32-bit x86 machine code with 4-byte pointers and x86 calling conventions (thiscall, stdcall, cdecl). A 64-bit Windows process cannot directly execute 32-bit machine code or share 4-byte Frostbite structs (`UiManager`, `eastl::string`, Havok bodies) without full emulation.

Therefore, Project OPFOR uses a **clean dual-architecture Rust workspace**:

| Component | Target Triple | Role |
| :--- | :--- | :--- |
| **`OPFOREngine.exe`** (`crates/opfor-host`) | `i686-pc-windows-msvc` (32-bit x86, `/LARGEADDRESSAWARE`) | Native engine host. Maps `BFBC2Game.exe` at `0x00400000`, owns `WinMain`, icon, splash, IAT/VFS, boot flow, and engine hooks. Gets a full **4 GB** virtual address space on 64-bit Windows. |
| **`OPFOR.exe`** (`crates/opfor-launcher`) | `x86_64-pc-windows-msvc` (64-bit) | 4-Blade Hub frontend, settings, module manager, and profile manager. |
| **`opfor-cli.exe`** & converters (`crates/opfor-cli`, `opfor-apt`, `opfor-vfs`) | `x86_64-pc-windows-msvc` (64-bit) | Asset/bundle/APT/DBX/Havok tooling and cache synthesis with unlimited RAM. |

---

## 3. Binary-Verified PE Profile of `BFBC2Game.exe` (Build 795745)

Inspected directly from the untouched `19,322,816`-byte (`18.43 MiB`) `BFBC2Game.exe` build 795745 binary:

### 3.1 Core PE Header Facts
| Field | Value | Implication for Re-Hosting |
| :--- | :--- | :--- |
| **Machine** | `0x014C` (`IMAGE_FILE_MACHINE_I386`) | 32-bit x86 host required (`i686-pc-windows-msvc`). |
| **ImageBase** | `0x00400000` | Fixed base. Host must link at a higher base (e.g., `0x10000000`). |
| **SizeOfImage** | `0x01913000` (`25.07 MB`) | Mapped span is **`0x00400000 .. 0x01D13000`**. |
| **EntryPoint** | RVA `0x00852199` (**VA `0x00C52199`**) | CRT startup entry (`WinMainCRTStartup`). |
| **Characteristics** | `0x0123` | `RELOCS_STRIPPED` (`0x0001`), `EXECUTABLE_IMAGE` (`0x0002`), `LARGE_ADDRESS_AWARE` (`0x0020`), `32BIT_MACHINE` (`0x0100`). |
| **DllCharacteristics** | `0x0000` | **No ASLR, no NX_COMPAT, no SafeSEH.** |
| **BaseReloc (`Dir[5]`)** | Absent (`0`) | Cannot be relocated; mapping at `0x00400000` is mandatory and keeps all known build-795745 addresses 100% valid. |
| **LoadConfig (`Dir[10]`)** | Absent (`0`) | **No SafeSEH table.** Standard x86 `fs:[0]` SEH works seamlessly when host links with `/SAFESEH:NO`. |
| **TLS (`Dir[9]`)** | RVA `0x010D97C4`, Size `0x18` | **Only 9 bytes** of static TLS (`0x01C48000..0x01C48009`), `IndexVA = 0x0187AC7C`, **0 TLS callbacks** (`CallbacksVA = 0x01408CB8` points directly to `0`). |
| **CRT Runtime** | Dynamic (`MSVCR80.dll`, `MSVCP80.dll`) | **Zero CRT collision** with a Rust host linked against modern UCRT/VCRuntime. |

### 3.2 Section Layout (`9` Sections)
| Section | Virtual Address | Virtual Size | Raw Offset | Raw Size | Permissions | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `.text` | `0x00401000` | `0x00F84B7B` | `0x00001000` | `0x00F85000` | `R-X` | Main Frostbite + Havok + game code (~15.5 MB). |
| `ctr` | `0x01386000` | `0x0007D72A` | `0x00F86000` | `0x0007E000` | `R-X` | Static C++ constructors & registration thunks. |
| `CONST` | `0x01404000` | `0x00000050` | `0x01004000` | `0x00001000` | `R-X` | Small read-only/exec constant block. |
| `.rdata` | `0x01405000` | `0x000EA10F` | `0x01005000` | `0x000EB000` | `R--` | Strings, vtables, IAT (`0x01405000`), Import/Export/TLS dirs. |
| `.data` | `0x014F0000` | `0x006FF780` | `0x010F0000` | `0x00059000` | `RW-` | Initialized globals + ~6.6 MB zero-filled BSS (includes `UiManager` global at `0x019A4CA8` and TLS index at `0x0187AC7C`). |
| `typeinfo` | `0x01BF0000` | `0x00022D18` | `0x01149000` | `0x00023000` | `RW-` | Frostbite runtime `TypeInfo` reflection descriptors (~142 KB). |
| `fieldinf` | `0x01C13000` | `0x00034E60` | `0x0116C000` | `0x00035000` | `RW-` | Frostbite runtime `FieldInfo` reflection descriptors (~216 KB). |
| `.tls` | `0x01C48000` | `0x0000000A` | `0x011A1000` | `0x00001000` | `RW-` | 9-byte static TLS template. |
| `.rsrc` | `0x01C49000` | `0x000C9C00` | `0x011A2000` | `0x000CA000` | `R--` | Embedded stock icons/version/resources (host provides its own). |

### 3.3 Imported DLLs (`29` Total)
- **OS / Core:** `KERNEL32.dll`, `USER32.dll`, `GDI32.dll`, `ADVAPI32.dll`, `SHELL32.dll`, `PSAPI.DLL`, `MSIMG32.dll`, `ole32.dll`, `OLEAUT32.dll`, `COMCTL32.dll`, `comdlg32.dll`, `gdiplus.dll`, `dbghelp.dll`
- **CRT:** `MSVCR80.dll`, `MSVCP80.dll`
- **Graphics / Video / Audio / Input:** `d3d9.dll`, `d3dx9_42.dll`, `d3dx10_42.dll`, `d3dx11_42.dll`, `D3DCompiler_42.dll`, `binkw32.dll`, `DSOUND.dll`, `WINMM.dll`, `DINPUT8.dll`, `XINPUT1_3.dll`
- **Networking (intercepted for offline safety):** `WS2_32.dll`, `WINHTTP.dll`, `iphlpapi.dll`, `NETAPI32.dll`

> **Key Takeaway:** Because `BFBC2Game.exe` has **zero TLS callbacks**, **only 9 bytes of static TLS**, **no SafeSEH**, and **dynamic `MSVCR80` CRT**, it is an unusually clean target for manual PE mapping.

---

## 4. Virtual Memory Map & Host Loader Design (`crates/opfor-host`)

### 4.1 Process Virtual Address Space (32-bit LAA, 4 GB Total)
```text
0x00000000 - 0x000FFFFF   NULL guard / low allocations
0x00100000 - 0x003FFFFF   OPFOREngine.exe headers, .text, .rdata, .data (/BASE:0x00100000 /FIXED; HOST-11: about
                          1.2 MB, CI keeps at least 256 KB free), then its BSS arena, which holds the game's range
0x00400000 - 0x01D12FFF   Mapped BFBC2Game.exe payload (25.07 MB, exact native addresses), inside the arena
  ├─ 0x00401000           .text    (Frostbite + Havok + game code)
  ├─ 0x01386000           ctr      (C++ static constructors)
  ├─ 0x01405000           .rdata   (vtables, strings, IAT)
  ├─ 0x014F0000           .data    (globals, UiManager @ 0x019A4CA8)
  ├─ 0x01BF0000           typeinfo (Frostbite class reflection)
  └─ 0x01C13000           fieldinf (Frostbite field reflection)
0x01D13000 - ...          the rest of the arena, then the host's .rsrc; free space / dynamic heaps
0x10000000 - ...          opfor_bots.dll (the bot code: Nemesis, causeway, the bot bridge; preferred base, HOST-11)
...        - 0xFFFFFFFF   OS DLLs, D3D/Havok allocations, heaps (up to 4 GB via /LARGEADDRESSAWARE)
```

### 4.2 Linker Flags for `crates/opfor-host` (`i686-pc-windows-msvc`)
In `crates/opfor-host/build.rs`:
- `/BASE:0x00100000` — the host's code and statics sit below `0x00400000` and its BSS arena covers
  `0x00400000..0x01D13000`. The link map (`/MAP`, next to the exe) feeds `crates/opfor-host/tools/host_headroom.ps1`,
  which fails CI under 256 KB of room (HOST-11). The bot code is in `opfor_bots.dll` (`crates/opfor-bots`,
  `/BASE:0x10000000`), loaded by the host from its own folder; the boundary is `crates/opfor-bots-abi`.
- `/DYNAMICBASE:NO` and `/FIXED` — prevents Windows ASLR from accidentally relocating `OPFOREngine.exe` down into `0x00400000`.
- `/LARGEADDRESSAWARE` — unlocks 4 GB virtual address space on 64-bit Windows.
- `/SAFESEH:NO` — allows Frostbite's un-registered x86 SEH handlers in `0x00400000..0x01D13000` to execute cleanly.
- Embed `config/opfor.ico` and `OPFOREngine` version info via `rc.exe` directly in our host PE resources.

### 4.3 Step-by-Step PE Loader Sequence
When `OPFOREngine.exe` starts (`fn main()`):
1. **Host Initialization (Before Frostbite Exists):**
   - Initialize logging (`user/logs/opfor.log`), Vectored Exception Handler (VEH crash logger), `config/launch.ini`, and `VfsRouter` (`opfor-vfs`).
   - Optionally display our native splash screen immediately.
2. **Reserve & Map `BFBC2Game.exe` at `0x00400000`:**
   - Call `VirtualAlloc(0x00400000 as *mut c_void, 0x01913000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE)`.
   - Verify the returned address is strictly `0x00400000`.
   - Copy PE headers (`0x1000` bytes) and each of the 9 sections from `engine/BFBC2Game.exe` into `0x00400000 + section.VirtualAddress` (zeroing any `VirtualSize - RawSize` BSS tail).
3. **Resolve Imports with First-Class Interception:**
   - Walk `Dir[1]` (Import Directory at RVA `0x010E53B4`).
   - For each imported DLL, call `LoadLibraryA`.
   - For each imported function (by name or ordinal), check our **OPFOR Import Override Table** first:
     - `KERNEL32.dll`: `CreateFileA/W`, `GetFileAttributesA/W`, `GetFileAttributesExW` → `opfor-vfs` Option B router.
     - `KERNEL32.dll`: `GetModuleHandleA/W(NULL)` & `GetModuleFileNameA/W(NULL)` → return `0x00400000` or engine path when Frostbite asks for its own module/resources, while preserving host identity where needed.
     - `WS2_32.dll` / `WINHTTP.dll`: offline network guard (loopback-only enforcement).
     - `USER32.dll`: `CreateWindowExA/W` → native OPFOR icon & era window title.
     - `binkw32.dll` (optional): direct intercept for intro movie skipping or custom splash playback.
   - Write resolved function pointers directly into Frostbite's IAT (`0x01405000`).
4. **Apply Final Section Memory Protections:**
   - Set `PAGE_EXECUTE_READ` on `.text`, `ctr`, `CONST`; `PAGE_READONLY` on `.rdata`, `.rsrc`; `PAGE_READWRITE` on `.data`, `typeinfo`, `fieldinf`, `.tls`.
   - Call `FlushInstructionCache`.
5. **Initialize the 9-Byte Static TLS Slot:**
   - Inspect how Frostbite reads `_tls_index` (`0x0187AC7C`) via `mov eax, [0x0187AC7C]; mov ecx, fs:[0x2C]; mov edx, [ecx + eax*4]`.
   - Option A (cleanest): Reserve a small static `#[thread_local]` block in `opfor-host` (so Windows allocates slot `0` in `fs:[0x2C]` for every thread automatically) and copy the 9-byte `.tls` template (`0x01C48000..0x01C48009`) into it, writing the host's `_tls_index` into `0x0187AC7C`—or allocate a dedicated TLS array slot for worker threads via `DllMain`/thread hook.
6. **Apply Code Patches / Subsystem Detours & Enter Frostbite:**
   - Install all verified build-795745 patches and detours *before* Frostbite executes a single instruction.
   - In Milestone 1: jump to `0x00C52199` (`WinMainCRTStartup`).
   - In Milestone 2+: run CRT static init, then invoke Frostbite's `Main::init` / `GameLoop` directly from our own `WinMain`.

---

## 5. Phased "Ship of Theseus" Roadmap

Every milestone keeps the game runnable and testable before moving to the next:

### Milestone 1 — Boot-Intact Re-Host (`crates/opfor-host` Prototype)
- **Goal:** `OPFOREngine.exe` maps `engine/BFBC2Game.exe` at `0x00400000`, resolves all 29 DLLs with OPFOR's VFS + net-guard + window-brand overrides, handles the 9-byte TLS slot, installs our existing Tier 1 hooks, and boots to the main menu cleanly—**with `dinput8.dll` removed completely**.
- **Success Criteria:**
  - `OPFOREngine.exe` displays native `opfor.ico` in Explorer and the Windows taskbar without any runtime `WM_SETICON` hacks.
  - All 4 eras (BFBC2, Vietnam, 1943) boot and run identically to or better than the `dinput8.dll` build.
  - Zero crashes under VEH logger; clean exit returns control to `OPFOR.exe`.

### Milestone 2 — `WinMain` & Startup Takeover (Eliminating Boot Friction)
- **Goal:** Use Ghidra to map the 5–10 functions from `0x00C52199` (`WinMainCRTStartup`) → `WinMain` → `Main::init` → `MoviePlayer` → `UiManager::init`.
- **What Changes:**
  - Replace Frostbite's stock intro movie state machine so there is **no 2-second black screen** and **no BFBC2 title screen flash**.
  - Pass the chosen era (`BFBC2`, `Vietnam`, `BF1943`, `BFBC1`)—and optionally a direct target map—into Frostbite's startup configuration *before* `UiManager` loads its first frame.
  - Display our native matte-black **BATTLEFIELD OPFOR** splash seamlessly inside the same window until the chosen era's menu (or map) is ready.

### Milestone 3 — Full Subsystem Ownership (Clean Rust Replacements)
- **Goal:** Migrate proven `project-opfor-bfbc2` features directly into `crates/opfor-host` modules with clean internal interfaces:
  - `vfs.rs`: Option B `modules/<era>/` + `cache/` routing (and optional hook into Frostbite's internal `IFileSystem`).
  - `modes.rs`: Unified 4-mode controller (`BFBC2`, `Vietnam`, `BF1943`, `BFBC1`) with per-era `menuConfig` music, tips, stings, and map previews.
  - `session.rs`: Local in-memory transport, `hostMultiplayerLocal`, direct level launch (`QueueHostLocal`), offline scoring, and server browser population.
  - `profile.rs` & `persistence.rs`: Isolated `user/` save directory, player name/clan tag, unlocks, and stats.
  - `bf1943.rs`: Dedicated 1943 gameplay mechanics (`repair`, `gear`, `boatrelease`, `horn`).

### Milestone 4 — Frostbite Reflection & Entity Factory Extension (`BFBC1` & `BF1943`)
- **Goal:** Leverage Frostbite's dedicated `typeinfo` (`0x01BF0000`) and `fieldinf` (`0x01C13000`) sections to register custom Rust/C++ entity adapters alongside stock Frostbite classes.
- **Payoff:** Enables clean native support for the remaining BF1943-only and BFBC1-only classes (e.g., BFBC1 `ArtilleryEntity`, `GoldCrate`, `DynamicModelEntity` adapters, and BF1943 carrier/air-raid entities) without hacking existing stock classes.

---

## 6. Risks, Mitigations & Non-Goals

| Risk | Mitigation |
| :--- | :--- |
| **`GetModuleHandle(NULL)` / `FindResource` calls inside Frostbite** | Intercept `GetModuleHandleA/W(NULL)` for callers inside `0x00400000..0x01D13000` if Frostbite looks up its own `.rsrc` section, while keeping OS/taskbar identity on `OPFOREngine.exe` (`0x10000000`). |
| **Static TLS (`0x01C48000`, 9 bytes) on Frostbite worker threads** | Bind Frostbite's `_tls_index` (`0x0187AC7C`) to a host-declared `#[thread_local]` slot so the Windows loader automatically provisions it on *every* thread Frostbite spawns (`CreateThread`). |
| **Anti-virus false positives on manual PE mapping** | Keep the loader clean, transparent, open-source in our workspace, reading only the local verified `BFBC2Game.exe` (SHA-256 / build-795745 checked) with no obfuscation or packing. |
| **Legal / distribution cleanliness** | `OPFOREngine.exe` never embeds EA's binary; it loads the user's own local copy of `BFBC2Game.exe` from `engine/` at runtime. |

### Explicit Non-Goals
- **No rewriting of Frostbite's DX9/10/11 renderer, shader compiler, Havok 6.5 physics, destruction solver, or audio mixer.** Those stay 100% intact inside the mapped `0x00400000` image.
- **No 64-bit translation of `BFBC2Game.exe`.** Only the frontend Hub and tooling are 64-bit; `OPFOREngine.exe` stays 32-bit LAA (4 GB).

---

## 7. Implemented Milestones (2026-11-26)
- **Milestones 1–3 Live (`crates/opfor-host` → `OPFOREngine.exe`):** Full manual PE mapping of `engine/frostbite.bin` at `0x00400000`, IAT VFS routing (`opfor-vfs`), native 4-Blade Hub (`OPFOR.exe`), and `Setup.exe` (`opfor-setup`).
- **Native Singleplayer Boot (`START_TYPE_SINGLEPLAYER = 3`):** `server_browser.rs` routes `/sp_` levels through Frostbite's native SP start type (`case 3` at `0x00951FEC`, stripping the redundant `"Levels/"` prefix so `LevelDescriptionAsset` lookup succeeds cleanly for both stock BC2 SP and all 7 BFBC1 SP missions).
- **Per-Era Savegame Isolation (`imports.rs`):** `SHGetFolderPathA/W(CSIDL_PERSONAL)` routes under `Documents\Project OPFOR\` (`BFBC1/`, `BF1943/`, and `Project OPFOR\` for BFBC2/Vietnam) with automatic `settings.ini` seeding.
- **BFBC1 UI, Movies, Audio & Navmesh Parity:** Era-isolated `MorganSnLining` fonts (`modules/bfbc1/menu/shared/fonts_us-00.fbrb`), +6,320 additive English localization strings (`cache/overlay-00.fbrb`), per-level `SP01`–`SP08` loading music in `loader-00.fbrb`, 9 upgraded campaign Bink movies (`64B → 72B`), 13 Kynogon HPD v1 → v2 navmeshes (`xenolith upgrade-hpd`), and era-gated `levelfix.rs` guards (`187/187` on BFBC1, `6/6` on BF1943, `2/2` on BFBC2/Vietnam).
