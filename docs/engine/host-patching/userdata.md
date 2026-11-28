# The user-data redirect: folders, registry and mutex names per era

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 9 sites: 9 keep.

The user-data redirect (`userdata.rs`, `[paths] userdata`, separated by default) points the exe's Documents folder,
registry keys and mutex names at the host's per-era user folder, by import override (MOD-IMP-1).

**HK0's findings.** No behavioural redirect OPFOR has is missing (OPFOR's extra slots only log). The named pipe
`\\.\pipe\rome_snowroller` (CreateNamedPipeA) is not renamed (low risk: one host at a time). The VFS does not cover
FindFirstFile, CopyFile, MoveFile, DeleteFile or CreateDirectory.

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`ud.userdata.shgetspecialfolderpatha`](#ud-userdata-shgetspecialfolderpatha) | 0x014057C4 | iat | all | **keep** | 1 |
| [`ud.userdata.shgetfolderpathw`](#ud-userdata-shgetfolderpathw) | 0x014057CC | iat | all | **keep** | 0 |
| [`ud.userdata.regopenkeyexa`](#ud-userdata-regopenkeyexa) | 0x01405014 | iat | all | **keep** | 0 |
| [`ud.userdata.regcreatekeyexa`](#ud-userdata-regcreatekeyexa) | 0x0140501C | iat | all | **keep** | 0 |
| [`ud.userdata.createmutexa`](#ud-userdata-createmutexa) | 0x01405118 | iat | all | **keep** | 0 |
| [`ud.userdata.createeventa`](#ud-userdata-createeventa) | 0x01405230 | iat | all | **keep** | 0 |
| [`ud.userdata.createsemaphorea`](#ud-userdata-createsemaphorea) | 0x01405214 | iat | all | **keep** | 0 |
| [`ud.userdata.opensemaphorea`](#ud-userdata-opensemaphorea) | 0x01405114 | iat | all | **keep** | 0 |
| [`ud.userdata.findwindowa`](#ud-userdata-findwindowa) | 0x014057F8 | iat | all | **keep** | 0 |

## Trail, site by site

<a id="ud-userdata-shgetspecialfolderpatha"></a>

### `ud.userdata.shgetspecialfolderpatha`: 0x014057C4 (iat)

**What it is.** CSIDL_PERSONAL -> the era's Documents folder (prepared on first use)

- **Site:** import `SHELL32.dll!SHGetSpecialFolderPathA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:**
  - A path not representable in the ANSI code page falls back to the shared Documents folder (logged) - the base game's settings are then shared silently except for one log line.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.shgetspecialfolderpatha`.

<a id="ud-userdata-shgetfolderpathw"></a>

### `ud.userdata.shgetfolderpathw`: 0x014057CC (iat)

**What it is.** same answer for the wide lookup

- **Site:** import `SHELL32.dll!SHGetFolderPathW`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.shgetfolderpathw`.

<a id="ud-userdata-regopenkeyexa"></a>

### `ud.userdata.regopenkeyexa`: 0x01405014 (iat)

**What it is.** HKLM\SOFTWARE\DICE\ROME\Game -> HKCU\Software\Battlefield OPFOR\BFBC2

- **Site:** import `ADVAPI32.dll!RegOpenKeyExA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.regopenkeyexa`.

<a id="ud-userdata-regcreatekeyexa"></a>

### `ud.userdata.regcreatekeyexa`: 0x0140501C (iat)

**What it is.** same redirect for the create

- **Site:** import `ADVAPI32.dll!RegCreateKeyExA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.regcreatekeyexa`.

<a id="ud-userdata-createmutexa"></a>

### `ud.userdata.createmutexa`: 0x01405118 (iat)

**What it is.** BFBC2* names get '-OPFOR' (single-instance mutex BFBC2-6A8D82A8-... 0x14097C4)

- **Site:** import `KERNEL32.dll!CreateMutexA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.createmutexa`.

<a id="ud-userdata-createeventa"></a>

### `ud.userdata.createeventa`: 0x01405230 (iat)

**What it is.** same renaming

- **Site:** import `KERNEL32.dll!CreateEventA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.createeventa`.

<a id="ud-userdata-createsemaphorea"></a>

### `ud.userdata.createsemaphorea`: 0x01405214 (iat)

**What it is.** same renaming (BFBC2Server-124DD424-... 0x14097F0)

- **Site:** import `KERNEL32.dll!CreateSemaphoreA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.createsemaphorea`.

<a id="ud-userdata-opensemaphorea"></a>

### `ud.userdata.opensemaphorea`: 0x01405114 (iat)

**What it is.** same renaming

- **Site:** import `KERNEL32.dll!OpenSemaphoreA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.opensemaphorea`.

<a id="ud-userdata-findwindowa"></a>

### `ud.userdata.findwindowa`: 0x014057F8 (iat)

**What it is.** logged only

- **Site:** import `USER32.dll!FindWindowA`; patch: import slot resolved to the host's hook (by name).
- **Gate:** [paths] userdata (default separated; 'shared' = trace only) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes (GetLastError saved and restored around the logging)
- **Callers and reach:** the exe's import slot
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/userdata.cpp:441-451 - same redirects; OPFOR's extra 3 + 13 + 5 slots are trace-only logging
- **Risks and defects found by HK0:** none.
- **How it is verified:** static: import names present (pefile); live: 'userdata: Documents (...) ->' line
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 7de94c9; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/userdata.rs:349`. **Table record:** `<suite>/spec/engine/patch_sites/userdata.toml`, id `ud.userdata.findwindowa`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/userdata.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
