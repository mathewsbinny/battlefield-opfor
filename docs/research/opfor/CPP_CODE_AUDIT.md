# OPFOR C++ code audit: DLL, launcher, common (2026-11-09)

> Origin: project-opfor-bfbc2 `research/CPP_CODE_AUDIT.md`, last changed in commit daf86fa 2026-11-09, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** partly stale: most findings were fixed in project-opfor-bfbc2 on 2026-11-09 (C1 acd01d7, H1
> e0b43b8, H2 daf86fa, M1 0727ae5, M2 480a7c2, M4 / M9 ea8a5fc, M5 89d8c80, M6 / M7 8230372, M8 b590feb, lows 1, 3, 5,
> 6, 8, 10 - 13 in 602b5f9, 9c275bb, 3f7f6d9; the proposed tests in 36007f4). No fix commit names M3 (daf86fa's
> message covers "membership edge cases"; not traced further). The
> audit is of OPFOR's C++ module, which battlefield-opfor's Rust host replaces; each ported site's state is now the
> patch-site table's (HK0) and [host-patching/](../../engine/host-patching/README.md). battlefield-opfor's
> `padaimer.rs` carries the M5 fix (it checks an instance before writing).

> **KB3 (2026-11-28):** the C++ module's tests are not ported to battlefield-opfor; behaviour tests are written
> against the Rust host instead (review decision MV0-15). The hk1 branch (**pending**) retires `opfor-dll`, gives
> every level-fix guard a hit counter and one pointer rule, and removes dead guards. Current truth:
> [host-patching/](../../engine/host-patching/README.md), [../../issues/README.md](../../issues/README.md).

This was a read-only audit of `src\dll`, `src\dll\tests`, `src\launcher`, `src\common` and the `build.bat` flags. Its scratch files are in the session scratchpad `codeaudit_cpp\`: w4.bat, w4.txt, lstest.cpp and edge.cpp.

**Compile and test:**
- All 27 DLL sources and `launcher.cpp` build with the exact `build.bat` flags and give **zero** /W4 warnings.
- `gamemode_rules_test` passes: 83 checks, 0 failures.

**Status:** CONFIRMED means proven by a test, a compile or a clear code path. LIKELY means found by reading.

## Critical

### C1. Startup freeze risk (LIKELY)

**Where:** `opfor.cpp:272-299`.

**What goes wrong:**
- `SetOtherThreadsSuspended(true)` freezes every other thread.
- Then the `Install*` functions run. They log through `fprintf` (the file lock), read ini files with `GetPrivateProfile*` (kernel32's profile lock), allocate (the heap lock), open files and create threads.
- Game threads can be holding those same locks. They pass through OPFOR's IAT wrappers installed from DllMain: `userdata.cpp`'s `LogOnce` → `fprintf`, and the `net.cpp` wrappers.
- The log shows a game-thread line (`userdata: CreateMutexA`) in the same millisecond that `InitThread` starts.
- The suspend window runs from .689 to .746.

**Result:** an intermittent hang at startup, with no window and no crash report.

**Fix:**
- Do every ini read, allocation and stub, plus the logging, first.
- Suspend the threads only around the byte writes: `memcpy`, `VirtualProtect`, `FlushInstructionCache`.
- Log from a buffer afterwards.
- Check each thread's EIP with `GetThreadContext`, and skip threads whose EIP is inside a patched range.

## High

### H1. Licence ruling uses a stale WW2 flag (code path CONFIRMED, scenario LIKELY)

**Where:** `persistence.cpp:457-460`.

**What goes wrong:**
- `g_ww2Level` is set only by `PersistenceLevelStarted`, which is called only from `QueueHostLocal` (`opfor.cpp:178`).
- Offline Matches' Play Now goes through the engine's `startFindServer` (`server_browser.cpp:619-642`) and never reaches that call.

**Result:**
- Wake started from Offline Matches doesn't unlock the licence items. The WW2 Garand, M1911 and Thompson stay locked.
- After a Wake match started from Ad-Hoc, a stock map started from Offline Matches unlocks **every** licence item, SPECACT included.

**Fix:** decide the flag on a path every start passes through: the server level load (0x574FB0), or a level-name read in `UnlocksComputeDetour`.

### H2. Non-ASCII install path disables Pacific War and erases the saved flag (CONFIRMED by test)

**Where:** `gamemode.cpp:157-162`: `sprintf_s(path, "%ls\\%s", dir, ...)` with `GetFileAttributesA`.

**What goes wrong:**
- With a Cyrillic directory, the call returns -1 and an empty path.
- Characters above U+00FF also fail, even ones in cp1252 (€, Œ, Ž).
- `g_content` becomes false, and lines 167-169 then write `pacific=0` into `profile.ini`.

**Fix:** build the path wide (`swprintf_s(L"%s\\%S")` with `GetFileAttributesW`), as `server_browser.cpp:122` already does.

**Status:** fixed (see the commit after this report).

## Medium

### M1. Stats are never loaded or saved for some profile names (CONFIRMED by test)

**Where:** `persistence.cpp:182-189`.

**What goes wrong:**
- `IsLocalName` compares the raw `[profile] name`, while the engine is given `CleanName(name)` (`profile.cpp:53-63`, `74-78`, `114-121`).
- Example: "Jörg Schmidt-Mueller" becomes "Jrg Schmidt-Muel", and "Al" becomes "", which becomes "Player".

**Result:** if the name is non-ASCII, longer than 16 or shorter than 3, `stats.txt` is never loaded or saved.

**Fix:** export the effective name from `profile.cpp` and compare against that.

### M2. Level detection uses the wrong folder (code path CONFIRMED)

**Where:** `gamemode.cpp:159` and `server_browser.cpp:117-125`. They use `g_dir`, the DLL's folder, but the game reads its working directory (`opfor.cpp:91-103`).

**Result:** with `[paths] game=` set to a separate folder, the Pacific content is reported missing (and the flag is erased), and the Onslaught rows disappear.

**Fix:** pass the effective game directory to these checks.

### M3. Pacific level membership depends on whether Offline Matches has been opened (code path CONFIRMED)

**Where:** `IsPacificLevel` (`gamemode.cpp:114-119`) uses the `pacific_levels` list plus a "seen" set. Only the multiplayerMaps builder fills that set (`server_browser.cpp:492`).

**Result:**
- A level tagged PACIFIC but not in the list shows up in the BFBC2 and Vietnam browsers until Offline Matches has been opened once.
- `g_ww2Level` is wrong for that level too.
- With `pacific_war=0`, `InstallGameMode` returns (lines 146-149) before the list is parsed, so Wake appears in the BFBC2 browser.

**Fix:** always parse the list, and fill the seen set from the description data when the catalog is read.

### M4. Progression stats object reused across servers (LIKELY)

**Where:** `persistence.cpp:268-282`.

**What goes wrong:** `g_maxStats` is built once, from the first server's stats definitions and the first player's id, then reused on every later level.

**Result:** dangling definitions if the server is rebuilt per session. This profile has `all_progression=1`, so it applies here.

**Fix:** cache the service pointer and rebuild the object when it changes.

### M5. Console-aimer scan thread (CPU waste CONFIRMED, raw-mode corruption LIKELY)

**Where:** `padaimer.cpp:225-236`, `301`; `input.cpp:535`.

**What goes wrong:**
- The thread starts whenever `opfor_console_aimer.ini` exists, and that file is present.
- It rescans all private read-write memory every 3 s while no aimer is found, even in the default `mode=curve`, where the result is never used.
- In raw mode, `Write(true)` (lines 238-257) writes about 20 floats into each found instance without checking it still holds the PC values. Memory freed and reused within the 3 s window gets corrupted.

**Fix:** don't start the thread in curve mode, and run the `Same()` check before every write.

### M6. Exception-swallowing wrappers around game code (LIKELY)

**Where:**
- `levelfix.cpp:89-96` (`CallSphereQuery`): always installed, on a hot AI path;
- `stats_screens.cpp:589-597`;
- `persistence.cpp:392-396`;
- the virtual calls in `PartSetupDetour`.

**What goes wrong:** catching an access violation in the middle of a game function can leave a lock held, an output buffer half filled, or a refcount off.

**Fix:** keep these wrappers dev-only, or validate inputs before the call instead of catching faults afterwards.

### M7. The crash logger can miss the real crash (CONFIRMED: documented behaviour)

**Where:** `levelfix.cpp:432-436`, `705`.

**What goes wrong:** the comment there is wrong. Vectored handlers run **before** frame-based SEH, not after. So access violations that the game or OPFOR's own guards handle are logged as "crash:" and use up the 3-entry budget. The real crash later goes unlogged.

**Fix:** use `AddVectoredContinueHandler` or an unhandled-exception filter, or don't count handled faults.

### M8. Diagnostic probes ship on (CONFIRMED)

**Where:** `[debug] probes=1` is the default both in code (`opfor.cpp:270`) and in the template (`src\common\opfor.ini:69`).

**Cost:** 51 probes, several of them in the Kynapse pathfinder. Each one enters one global `CRITICAL_SECTION` (`probes.cpp:463`) and runs every observer.

The stub doesn't save SSE or x87 state. Sites 0x0105F278, 0x0105EEE4 and 0x010B1C1E were disassembled and have no live state, so that part is defensive only.

**Fix:** default the probes to 0, or limit them to the dev options that need them.

### M9. A failed stats save is reported as saved (CONFIRMED)

**Where:** `persistence.cpp:174`. The result of `MoveFileExW` is not checked.

**Result:** if an editor or antivirus has `stats.txt` locked, the round is lost while the log says "saved".

## Low

1. **A UTF-8 BOM hides the first ini section** (CONFIRMED): `profile.ini`'s `[profile] name` reads back as "Player". The same happens with `maps.ini`'s first map and `opfor.ini`'s `[paths]`.
2. **A long `pacific_levels` list is cut off silently** (CONFIRMED): 1,610 characters keeps 39 entries, and the last one is the junk entry "levels/".
3. **Unknown mode values reach the engine unchanged** (CONFIRMED): `MapRequest(4)` and `MapRequest(-1)` pass through, and `MenuMode(true, 7)` returns 7.
4. **The two `stats.txt` parsers disagree** (CONFIRMED): `persistence.cpp:99-115` reads "score = 100" as the key "score ", while `stats_model.h:25-45` reads "score".
5. **The `_s` formatting functions end the process on overlong input instead of truncating:**
   - `server_browser.cpp:358-359`: `name[160]` takes a `maps.ini` display name of up to 511 characters;
   - the `MAX_PATH` `swprintf_s` calls on a long install path, including `OpenLog` in DllMain.
6. **`HoldJoyFields`** (`input.cpp:160-165`) writes every frame into the last `self` seen. Write only when it equals the pad object.
7. **`prompts.cpp:125`:** `EaString tmp` isn't initialized. Zero-initialize it.
8. **Documents-path round trip** (`userdata.cpp:236-239`, `157-158`): wide → ANSI → wide turns characters outside the code page into '?'.
9. **The thread suspend has no check that it took effect** (`opfor.cpp:228-241`): no EIP check, and a thread created `CREATE_SUSPENDED` gets resumed early.
10. **The network guard patches only the exe's import table** (`net.cpp:310-337`). Modules loaded dynamically, and functions looked up with `GetProcAddress`, bypass it.
11. **Small robustness items:**
    - `hook.cpp:26-29`: no check that `length + 5 <= 32`;
    - unchecked `VirtualProtect` results;
    - `userdata` `g_keys` read without the lock;
    - `navgen` `g_open` slots never freed (dev only);
    - SEH unwinding skips destructors in `GuardedAnswer` (leaks only).
12. **Launcher:** no injection (it relies on the dinput8 proxy) and no registry access; the quoting and missing-file checks are correct. Minor: the order of the `GetLastError()` call is unspecified, and command-line arguments aren't passed through.
13. **The `opfor.ini` template has no `[gamemode]` section,** so `pacific_war` and `pacific_levels` are undocumented.

## Checked and not bugs

- The row-mode stub calls `0x12FBB40`, and `0xF7C5C0` is a thunk to it.
- The game-mode setter has no early return when the mode is unchanged.
- Every fastcall detour (with the edx dummy) matches the original's stack cleanup.
- Every relocated prologue is position-independent.
- No hook can be installed twice: the byte check would fail.

## Test gaps and proposed tests

**`gamemode_rules_test`:**
- Out-of-range modes (4, -1, INT_MIN): decide the behaviour, then assert it.
- `MenuMode` and `Effective` with an unknown engine mode.
- `Listed` with surrounding spaces or a backslash.
- `ParseLevelList` with tabs, CRLF, duplicates, only commas, and the truncated tail "levels/".
- `LevelFolder` with "..", a leading slash, or an empty string (add a rejection rule).
- `ForRecord` with lower-case "pacific", `(nullptr, listed, active)`, `("PACIFIC", listed, inactive)`, and an empty mod.
- A consistency check: `ForRecord` and `ShowInBrowser` agree for every combination.
- Extract a pure `Step(flag, mode, fromMenu, engineAfter, content)` and test sequences: a stored flag without content, a refused switch, menu 1 after 3, a replay of 1 with the flag set.

**Pure logic worth extracting and testing:**

| Code | What to test |
|---|---|
| `profile.cpp` | `CleanName`, `CleanTag`, `SaveFromDialog` parsing; `IsLocalName` agrees with `CleanName` (catches M1) |
| `persistence.cpp` | `HasToken` (ends, double spaces, "nam" vs "namx"); promo-code normalization; replace `LoadStats` with `statsmodel::ParseStats`, with round-trips in `%.9g` |
| `server_browser.cpp` | `MapId`, `LaunchLevel`, `ModeKey`, `StartOnslaughtFromPanel` parsing, `JoinOfflineMatch` row parsing |
| `onslaught_hud` | `Format` at 3599.95 s, at 0, and above 99 h |
| `input.cpp` | `Stick` at the dead zone and on a diagonal beyond 1; `InvertPc` monotonic and in [0, 1]; `ParseCurve`; `AimTapHold` with an injected clock |
| `stats_model` | Move `work\agent_stats\test\test_model.cpp` into `src\dll\tests`. Add `RankThreshold` beyond the table, `BestByKills` ties, `DecideUnlock` for "nam" items with and without the Vietnam patch, `StarLevel` boundaries (gold 8/9) |

**Path handling:** test the wide-path fix for H2 with a non-ASCII temp folder.
