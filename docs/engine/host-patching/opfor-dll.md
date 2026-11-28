# The legacy proxy opfor-dll: retired (HK1a)

**Status:** **retired** (round HK1a, 2026-11-28). Written by HK0 (2026-11-27; static audit). 25 sites: 25 retired.

**HK1a (2026-11-28).** The crate is gone: removed from the workspace (`Cargo.toml`) and from `engine_stage`, so
`setup-engine`, `setup-bfbc2` and Setup no longer deploy it (the `--dinput8` flag is gone). Setup **removes** an
`engine\dinput8.dll` that is ours: one of the four builds' SHA-256 that were deployed or staged, or a PE carrying the
crate's build identity (its source path `crates\opfor-dll\src`, the `[OPFOR] ` log prefix and the
`DirectInput8Create` export); any other `dinput8.dll` stays (`opfor-cli` `engine_stage::remove_stale_proxy`). The host
now loads the exe's DINPUT8 import with `LOAD_LIBRARY_SEARCH_SYSTEM32` (`pe_loader::loads_from_system32`), so even a
stale copy never loads, and it logs a note when one is present. Nothing the host needs lived only here: the VFS
(`imports.rs`), the network guard (`net_guard.rs`), the window title and icon (`imports.rs` CreateWindowExA) and every
code patch (`hooks.rs`) are the host's own; `DirectInput8Create` forwarding is the system DLL itself.
Tests: `opfor-cli` `engine_stage::tests` (`removes_the_retired_proxy_and_keeps_a_foreign_dinput8`,
`sha256_matches_the_standard_vectors`), `opfor-host` `pe_loader::tests::dinput8_always_comes_from_the_system`.
Live (L1): the host log has none of the proxy's lines (`IAT VFS hooks installed`, `Window branding`).

`crates/opfor-dll` is the old `dinput8.dll` proxy, from before the host mapped the exe itself. **It is still a
workspace member, still built, and `opfor-cli setup-engine` still copies it to `engine\dinput8.dll`**
(`crates/opfor-cli/src/engine_stage.rs`). When the host resolves the exe's DINPUT8 import, `LoadLibraryA` loads this
proxy from the application folder, so its `DllMain` runs in every host session (the live log of 2026-11-27 shows
"IAT VFS hooks installed: 5/5", "Window branding 2 IAT slots" and "signature match: false").

- Its code patches (11 records, `status = "inert"`) repeat addresses the host's `hooks.rs` already patches; they never
  apply, because its signature gate fails under the host.
- Its import patches **do** apply, to the host's own import slots: CreateFileA / W, GetFileAttributesA / W / ExW and
  CreateWindowExA / W. Every host file call is routed a second time, by a router frozen at the launch.ini era; after
  an era switch inside the host, a path the host passes through can be redirected to the launch era's files. Host
  windows are branded twice. Its network patches find nothing to patch (the host imports only WSAGetLastError /
  WSASetLastError from WS2_32; the live log says "0 IAT slots").

**Verdict: retire the crate wholesale** (HK1; done in HK1a): remove it from the workspace, stop `engine_stage` deploying it, and
delete the deployed `engine\dinput8.dll` (the exe's DINPUT8 import then resolves to the system's).

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`dll.gamemode.set_game_mod`](#dll-gamemode-set_game_mod) | 0x0075FCB0 | detour | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.mod_switch_gate`](#dll-gamemode-mod_switch_gate) | 0x0075FCC9 | byte_patch | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.nam_redeem_event`](#dll-gamemode-nam_redeem_event) | 0x0075FE35 | byte_patch | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.nam_label_pushes`](#dll-gamemode-nam_label_pushes) | 0x0075FDB7 | byte_patch | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.transport_select`](#dll-gamemode-transport_select) | 0x0054AF2C | byte_patch | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.menu_extern_getter`](#dll-gamemode-menu_extern_getter) | 0x0076EC30 | detour | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.min_player_checks`](#dll-gamemode-min_player_checks) | 0x00865F36 (+4) | byte_patch | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.parse_game_mod`](#dll-gamemode-parse_game_mod) | 0x008FF330 | detour | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.menu_config_pick`](#dll-gamemode-menu_config_pick) | 0x0075AEA1 | byte_patch | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.ui_flags`](#dll-gamemode-ui_flags) | 0x0092A160 | detour | all | **retire** -> retired (HK1a) | 1 |
| [`dll.gamemode.main_menu_dispatcher`](#dll-gamemode-main_menu_dispatcher) | 0x0077BC10 | detour | all | **retire** -> retired (HK1a) | 1 |
| [`dll.iat_vfs.createfilea`](#dll-iat_vfs-createfilea) | host IAT (OPFOREngine.exe) KERNEL32!Crea | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.iat_vfs.createfilew`](#dll-iat_vfs-createfilew) | host IAT KERNEL32!CreateFileW | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.iat_vfs.getfileattributesa`](#dll-iat_vfs-getfileattributesa) | host IAT KERNEL32!GetFileAttributesA | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.iat_vfs.getfileattributesw`](#dll-iat_vfs-getfileattributesw) | host IAT KERNEL32!GetFileAttributesW | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.iat_vfs.getfileattributesexw`](#dll-iat_vfs-getfileattributesexw) | host IAT KERNEL32!GetFileAttributesExW | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.net_guard.connect`](#dll-net_guard-connect) | WS2_32!connect (by name) | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.net_guard.sendto`](#dll-net_guard-sendto) | WS2_32!sendto | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.net_guard.bind`](#dll-net_guard-bind) | WS2_32!bind | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.net_guard.gethostbyname`](#dll-net_guard-gethostbyname) | WS2_32!gethostbyname | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.net_guard.getaddrinfo`](#dll-net_guard-getaddrinfo) | WS2_32!getaddrinfo | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.net_guard.winhttpconnect`](#dll-net_guard-winhttpconnect) | WINHTTP!WinHttpConnect | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.net_guard.winhttpsendrequest`](#dll-net_guard-winhttpsendrequest) | WINHTTP!WinHttpSendRequest | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.window_brand.createwindowexa`](#dll-window_brand-createwindowexa) | host IAT USER32!CreateWindowExA | iat | all | **retire** -> retired (HK1a) | 1 |
| [`dll.window_brand.createwindowexw`](#dll-window_brand-createwindowexw) | host IAT USER32!CreateWindowExW | iat | all | **retire** -> retired (HK1a) | 1 |

## Trail, site by site

<a id="dll-gamemode-set_game_mod"></a>

### `dll.gamemode.set_game_mod`: 0x0075FCB0 (detour)

**What it is.** SetGameMod (era switch) (legacy proxy copy)

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, at its start; original `83 EC 0C 55 8B 6C 24 14`; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:333`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.set_game_mod`.

<a id="dll-gamemode-mod_switch_gate"></a>

### `dll.gamemode.mod_switch_gate`: 0x0075FCC9 (byte_patch)

**What it is.** jne -> jmp in SetGameMod (legacy proxy copy)

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, +0x19; 75 16 -> EB 23; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:305`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.mod_switch_gate`.

<a id="dll-gamemode-nam_redeem_event"></a>

### `dll.gamemode.nam_redeem_event`: 0x0075FE35 (byte_patch)

**What it is.** skip the Vietnam redeem event (legacy proxy copy)

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, +0x185; 75 10 -> EB 10; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:306`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.nam_redeem_event`.

<a id="dll-gamemode-nam_label_pushes"></a>

### `dll.gamemode.nam_label_pushes`: 0x0075FDB7 (byte_patch)

**What it is.** era label pushes (legacy proxy copy)

- **Site:** in DC0's function 0x0075FCB0 (SetGameMod), 386 bytes, +0x107; original `68 74 B2 42 01 68 6C B2 42 01`; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:321`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.nam_label_pushes`.

<a id="dll-gamemode-transport_select"></a>

### `dll.gamemode.transport_select`: 0x0054AF2C (byte_patch)

**What it is.** transport select in spec_createClient (legacy proxy copy)

- **Site:** in DC0's function 0x0054AEE0 (spec_createClient), 207 bytes, +0x4C; 84 DB 74 04 33 ED EB 0E (22 bytes compared); patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:295`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.transport_select`.

<a id="dll-gamemode-menu_extern_getter"></a>

### `dll.gamemode.menu_extern_getter`: 0x0076EC30 (detour)

**What it is.** main menu extern getter (legacy proxy copy)

- **Site:** in DC0's function 0x0076EC30 (MenuExternGetter), 4415 bytes, at its start; original `81 EC DC 00 00 00`; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:346`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.menu_extern_getter`.

<a id="dll-gamemode-min_player_checks"></a>

### `dll.gamemode.min_player_checks`: 0x00865F36, 0x0086FD12, 0x00842E6A, 0x00842E9A, 0x0083B591 (byte_patch)

**What it is.** offline scoring with < 4 players (legacy proxy copy)

- **Site:** in DC0's function 0x00865D70, 494 bytes, +0x1C6; original `83 F8 04 73`; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:365`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.min_player_checks`.

<a id="dll-gamemode-parse_game_mod"></a>

### `dll.gamemode.parse_game_mod`: 0x008FF330 (detour)

**What it is.** startup mode override (legacy proxy copy)

- **Site:** in DC0's function 0x008FF330 (ParseGameMod), 49 bytes, at its start; original `56 8B 74 24 08 56`; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:373`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.parse_game_mod`.

<a id="dll-gamemode-menu_config_pick"></a>

### `dll.gamemode.menu_config_pick`: 0x0075AEA1 (byte_patch)

**What it is.** menu config pick (legacy proxy copy)

- **Site:** in DC0's function 0x0075AE80, 275 bytes, +0x21; push imm at +18 (0x75AEB3) replaced; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:388`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.menu_config_pick`.

<a id="dll-gamemode-ui_flags"></a>

### `dll.gamemode.ui_flags`: 0x0092A160 (detour)

**What it is.** UI flag update (legacy proxy copy)

- **Site:** in DC0's function 0x0092A160 (UiFlags), 761 bytes, at its start; original `56 8B F1 80 BE 2A 3F 0C 00 00`; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:400`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.ui_flags`.

<a id="dll-gamemode-main_menu_dispatcher"></a>

### `dll.gamemode.main_menu_dispatcher`: 0x0077BC10 (detour)

**What it is.** main menu command dispatcher (legacy proxy copy)

- **Site:** in DC0's function 0x0077BC10 (main_menu_command_dispatcher), 7328 bytes, at its start; original `81 EC 08 0A 00 00`; patch: see the host record for the same address (crates/opfor-host/src/hooks.rs bc2_795745 table duplicates every constant).
- **Gate:** only when GetModuleHandleW(NULL) == 0x400000 and SetGameMod's prologue matches: never true under OPFOREngine.exe (base 0x300000) (era `all`).
- **Convention:** as the host hook.
- **What it must preserve:** n/a here
- **Callers and reach:** see sites_raw / host record
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-MODE-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** gamemode.cpp equivalents
- **Risks and defects found by HK0:**
  - Duplicate of the host's hooks.rs site; dead under the host (gate false) - but would double-hook and make the host's install_detour byte check fail if the gate ever passed.
- **How it is verified:** live log 'signature match: false'; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/gamemode.rs:413`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.gamemode.main_menu_dispatcher`.

<a id="dll-iat_vfs-createfilea"></a>

### `dll.iat_vfs.createfilea`: host IAT (OPFOREngine.exe) KERNEL32!CreateFileA (iat)

**What it is.** legacy proxy VFS

- **Site:** import `CreateFileA`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - LIVE BUG: patches OPFOREngine.exe's own import slot, so every host file call (the host's own VFS hooks forward through win32::CreateFile*/GetFileAttributes*, std::fs, the log, stats.txt) is routed a second time by a VfsRouter frozen at the launch.ini era; after an in-host era switch, paths the host passes through can be redirected to the launch era's files.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/iat_vfs.rs:51`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.iat_vfs.createfilea`.

<a id="dll-iat_vfs-createfilew"></a>

### `dll.iat_vfs.createfilew`: host IAT KERNEL32!CreateFileW (iat)

**What it is.** legacy proxy VFS

- **Site:** import `CreateFileW`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - LIVE BUG: patches OPFOREngine.exe's own import slot, so every host file call (the host's own VFS hooks forward through win32::CreateFile*/GetFileAttributes*, std::fs, the log, stats.txt) is routed a second time by a VfsRouter frozen at the launch.ini era; after an in-host era switch, paths the host passes through can be redirected to the launch era's files.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/iat_vfs.rs:55`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.iat_vfs.createfilew`.

<a id="dll-iat_vfs-getfileattributesa"></a>

### `dll.iat_vfs.getfileattributesa`: host IAT KERNEL32!GetFileAttributesA (iat)

**What it is.** legacy proxy VFS

- **Site:** import `GetFileAttributesA`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - LIVE BUG: patches OPFOREngine.exe's own import slot, so every host file call (the host's own VFS hooks forward through win32::CreateFile*/GetFileAttributes*, std::fs, the log, stats.txt) is routed a second time by a VfsRouter frozen at the launch.ini era; after an in-host era switch, paths the host passes through can be redirected to the launch era's files.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/iat_vfs.rs:59`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.iat_vfs.getfileattributesa`.

<a id="dll-iat_vfs-getfileattributesw"></a>

### `dll.iat_vfs.getfileattributesw`: host IAT KERNEL32!GetFileAttributesW (iat)

**What it is.** legacy proxy VFS

- **Site:** import `GetFileAttributesW`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - LIVE BUG: patches OPFOREngine.exe's own import slot, so every host file call (the host's own VFS hooks forward through win32::CreateFile*/GetFileAttributes*, std::fs, the log, stats.txt) is routed a second time by a VfsRouter frozen at the launch.ini era; after an in-host era switch, paths the host passes through can be redirected to the launch era's files.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/iat_vfs.rs:63`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.iat_vfs.getfileattributesw`.

<a id="dll-iat_vfs-getfileattributesexw"></a>

### `dll.iat_vfs.getfileattributesexw`: host IAT KERNEL32!GetFileAttributesExW (iat)

**What it is.** legacy proxy VFS

- **Site:** import `GetFileAttributesExW`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - LIVE BUG: patches OPFOREngine.exe's own import slot, so every host file call (the host's own VFS hooks forward through win32::CreateFile*/GetFileAttributes*, std::fs, the log, stats.txt) is routed a second time by a VfsRouter frozen at the launch.ini era; after an in-host era switch, paths the host passes through can be redirected to the launch era's files.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/iat_vfs.rs:67`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.iat_vfs.getfileattributesexw`.

<a id="dll-net_guard-connect"></a>

### `dll.net_guard.connect`: WS2_32!connect (by name) (iat)

**What it is.** legacy proxy net guard

- **Site:** import `connect`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - Inert under the host: the host imports only WSAGetLastError / WSASetLastError from WS2_32 ('0 IAT slots' in the live log); the exe's own slots are guarded by the host's net_guard.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/net_guard.rs:112`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.net_guard.connect`.

<a id="dll-net_guard-sendto"></a>

### `dll.net_guard.sendto`: WS2_32!sendto (iat)

**What it is.** legacy proxy net guard

- **Site:** import `sendto`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - Inert under the host: the host imports only WSAGetLastError / WSASetLastError from WS2_32 ('0 IAT slots' in the live log); the exe's own slots are guarded by the host's net_guard.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/net_guard.rs:116`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.net_guard.sendto`.

<a id="dll-net_guard-bind"></a>

### `dll.net_guard.bind`: WS2_32!bind (iat)

**What it is.** legacy proxy net guard

- **Site:** import `bind`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - Inert under the host: the host imports only WSAGetLastError / WSASetLastError from WS2_32 ('0 IAT slots' in the live log); the exe's own slots are guarded by the host's net_guard.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/net_guard.rs:120`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.net_guard.bind`.

<a id="dll-net_guard-gethostbyname"></a>

### `dll.net_guard.gethostbyname`: WS2_32!gethostbyname (iat)

**What it is.** legacy proxy net guard

- **Site:** import `gethostbyname`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - Inert under the host: the host imports only WSAGetLastError / WSASetLastError from WS2_32 ('0 IAT slots' in the live log); the exe's own slots are guarded by the host's net_guard.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/net_guard.rs:124`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.net_guard.gethostbyname`.

<a id="dll-net_guard-getaddrinfo"></a>

### `dll.net_guard.getaddrinfo`: WS2_32!getaddrinfo (iat)

**What it is.** legacy proxy net guard

- **Site:** import `getaddrinfo`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - Inert under the host: the host imports only WSAGetLastError / WSASetLastError from WS2_32 ('0 IAT slots' in the live log); the exe's own slots are guarded by the host's net_guard.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/net_guard.rs:128`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.net_guard.getaddrinfo`.

<a id="dll-net_guard-winhttpconnect"></a>

### `dll.net_guard.winhttpconnect`: WINHTTP!WinHttpConnect (iat)

**What it is.** legacy proxy net guard

- **Site:** import `WinHttpConnect`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - Inert under the host: the host imports only WSAGetLastError / WSASetLastError from WS2_32 ('0 IAT slots' in the live log); the exe's own slots are guarded by the host's net_guard.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/net_guard.rs:132`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.net_guard.winhttpconnect`.

<a id="dll-net_guard-winhttpsendrequest"></a>

### `dll.net_guard.winhttpsendrequest`: WINHTTP!WinHttpSendRequest (iat)

**What it is.** legacy proxy net guard

- **Site:** import `WinHttpSendRequest`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - Inert under the host: the host imports only WSAGetLastError / WSASetLastError from WS2_32 ('0 IAT slots' in the live log); the exe's own slots are guarded by the host's net_guard.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/net_guard.rs:135`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.net_guard.winhttpsendrequest`.

<a id="dll-window_brand-createwindowexa"></a>

### `dll.window_brand.createwindowexa`: host IAT USER32!CreateWindowExA (iat)

**What it is.** legacy proxy branding

- **Site:** import `CreateWindowExA`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - LIVE BUG: patches OPFOREngine.exe's own CreateWindowEx import, so the host's branding hook (which calls win32::CreateWindowExA) is branded twice, and any host-created top-level window (overlay, dialogs) gets the proxy's title/icon.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/window_brand.rs:71`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.window_brand.createwindowexa`.

<a id="dll-window_brand-createwindowexw"></a>

### `dll.window_brand.createwindowexw`: host IAT USER32!CreateWindowExW (iat)

**What it is.** legacy proxy branding

- **Site:** import `CreateWindowExW`; patch: the proxy's hook (patch_iat on GetModuleHandleW(NULL) = the host exe, not frostbite.bin).
- **Gate:** always (DllMain of engine/dinput8.dll) (era `all`).
- **Convention:** stdcall.
- **What it must preserve:** n/a
- **Callers and reach:** OPFOREngine.exe's own calls
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`); user/logs/opfor.log: '[OPFOR] Win32 IAT VFS hooks installed: 5/5 slots (era=Bf1943, skip_intro=true)', 'Window branding (opfor.ico + era title) installed: 2 IAT slots', 'BFBC2Game.exe build 795745 signature match: false'; engine/OPFOREngine.exe base 0x300000 imports CreateFileA/W, GetFileAttributesA/W/ExW, CreateWindowExA/W; opfor-dll is still a workspace member, still built, and opfor-cli setup-engine still deploys it as engine/dinput8.dll next to OPFOREngine.exe (crates/opfor-cli/src/engine_stage.rs:143). The host's import resolution LoadLibraryA('DINPUT8.dll') for frostbite.bin then loads THIS proxy from the application folder, so its DllMain runs inside every host session (live user/logs/opfor.log, last run 2026-11-27: 'Win32 IAT VFS hooks installed: 5/5', 'Window branding ... 2 IAT slots', 'Offline network guard installed: 0 IAT slots', 'signature match: false'). GetModuleHandleW(NULL) is OPFOREngine.exe (base 0x300000), so the build-795745 gate is false (no code patches), but the proxy patches the HOST's OWN import table..
- **OPFOR:** the C++ proxy patched the game exe (the proxy WAS the game's dinput8)
- **Risks and defects found by HK0:**
  - LIVE BUG: patches OPFOREngine.exe's own CreateWindowEx import, so the host's branding hook (which calls win32::CreateWindowExA) is branded twice, and any host-created top-level window (overlay, dialogs) gets the proxy's title/icon.
- **How it is verified:** live: delete engine/dinput8.dll (the host then loads System32's) - opfor.log stops getting '[OPFOR] initialized' lines; host behaviour unchanged; HK1a: cargo test -p opfor-cli engine_stage (removes_the_retired_proxy_and_keeps_a_foreign_dinput8), opfor-host pe_loader::dinput8_always_comes_from_the_system; live L1: the host log has no 'IAT VFS hooks installed' / 'Window branding' lines from the proxy
- **Verdict (HK0):** **retire**, confidence high.
- **Status (HK1a):** retired (HK1a).
- **History:** added 2026-11-26 68d3323 (initial Rust workspace); audited 2026-11-27 by HK0; changed 2026-11-28 by HK1a: retired with the crate (removed from the workspace and from engine_stage / setup-bfbc2 / setup-engine; Setup deletes a deployed engine\dinput8.dll that is ours by SHA-256 or build identity; the host loads DINPUT8 from System32 only, pe_loader::loads_from_system32).
- **Code:** `crates/opfor-dll/src/window_brand.rs:75`. **Table record:** `<suite>/spec/engine/patch_sites/opfor_dll.toml`, id `dll.window_brand.createwindowexw`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/opfor_dll.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/decomp/README.md` (addresses only are quoted here).
