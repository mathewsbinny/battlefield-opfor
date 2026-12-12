# The network guard: loopback only, by import address

**Status:** **written** (round HK0, 2026-11-27; static audit, no live run). 20 sites: 19 keep, 1 fix.

The network guard (`net_guard.rs`, `[patches] offline_network_guard`, on by default) routes the exe's network imports
to wrappers that allow loopback only (NET-*, MOD-IMP-1). Since bfo-fix3 it matches an import by its **resolved
address**, so the WS2_32 imports the exe takes by ordinal are caught (MV0's top finding, fixed).

**HK0's findings.** The set matches OPFOR's (15 Winsock functions, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress).
The exe imports 41 WS2_32 functions (mostly by ordinal), 10 WinHTTP, 5 iphlpapi and Netbios; no wsock32, icmp,
dnsapi or wininet. Gaps: `IcmpSendEcho` (not the 2 variant) is unguarded, and the FLEXnet code at 0x11D743B looks it
up by name in icmp.dll; an IPv6 bind to `::` is not rewritten to loopback (latent). WSARecv, WSARecvFrom and WSAIoctl
are unguarded but send nothing; the extension-function constant (ConnectEx) is nowhere in the exe. NetHASP's
look-ups of WSOCK32 functions at 0x12A8F80 sit in the copy-protection range and were not analysed.

**NET-01 (2026-12-05, live): hooked in place from process start.** The Windows Firewall prompt ("allow public and
private networks to access opforengine") came from a socket no import route could see: `renderdoc.dll`, injected by
`renderdoccmd capture` before the host's entry point, opens TCP 0.0.0.0:38920 for its target control
(`WSASocketW`, `bind`, `listen` from its own imports). Seen live from a fresh exe path: netstat showed
`TCP 0.0.0.0:38920 LISTENING` for OPFOREngine.exe and PickerHost.exe opened the prompt at once. The game itself made
no socket in the same kind of session (BFBC2 MP_001 without RenderDoc: no endpoint, no prompt). An unanswered prompt
stays on screen after the process ends, which is why later rounds without RenderDoc still saw it.

The guard now:
- hooks the guarded exports themselves (WS2_32, WinHTTP, IPHLPAPI, NETAPI32 all start with the hot-patch prologue
  `8B FF 55 8B EC`), so every module's calls go through it, by import, ordinal or `GetProcAddress`; the import-table
  route stays as the fallback for a function whose prologue differs (and for the exe's own `GetProcAddress`);
- hooks WS2_32 from a TLS callback of OPFOREngine.exe, which the loader runs before the entry point and before a DLL
  injected into the suspended process runs its DllMain; WinHTTP / IPHLPAPI / NETAPI32 at `init`, before the game's
  import table is resolved. Calls made before the logger are kept and written at `init` ("[before the log]");
- rewrites **every** non-loopback local address in `bind` (the wildcard, a LAN or public interface's address, IPv6
  global / link-local) to the family's loopback, port kept;
- binds an unbound socket to loopback before `connect` / `WSAConnect` / `sendto` / `WSASendTo` / `WSASendMsg` (the
  export and the `WSAIoctl` extension pointer), where Windows would bind it to the wildcard address;
- refuses `listen` on a socket bound to a non-loopback address (bound before the guard saw it);
- adds `WSASocketA` / `WSASocketW` / `GetAddrInfoW` / `WSAIoctl` (extension look-ups logged) to the set, and logs each
  call's caller module (the hook stub keeps the return address in a TLS slot).

Live proof (NET-01 results.json): from a brand-new exe path under RenderDoc, the log reads
`net bind(sock 636, 0.0.0.0:38920 -> 127.0.0.1:38920 (loopback only)) -> 0 (WSA 0) by renderdoc.dll`, netstat shows
only `127.0.0.1:38920`, and no new prompt appears.

**NET-02 (2026-12-11, static; live proof by the live train): every network function guarded.** TEST-GAPS1's coverage
table (`net_guard_coverage.rs`) listed 26 functions that could reach the network unguarded. None is imported by
BFBC2Game.exe; another module in the process could call them. By the user's ruling (2026-12-11) all 26 are now hooked
in place, in the same style (all start with the hot-patch prologue on this machine's SysWOW64 DLLs):
- WinSock: `WSAConnectByNameA` / `W` (local names only), `WSAConnectByList` (every address loopback), `WSAJoinLeaf`
  (loopback only), `GetAddrInfoExA` / `W` and `WSAAsyncGetHostByName` (local names only), `WSAAsyncGetHostByAddr` (as
  `gethostbyaddr`), `getnameinfo` / `GetNameInfoW` (a host name only for a loopback address: otherwise the numeric
  host, or a failure under `NI_NAMEREQD`), and the `ConnectEx` extension (wrapped in `WSAIoctl`'s look-up like
  `WSASendMsg`'s; loopback only). A look-up whose function differs from the one already wrapped (a second provider,
  an LSP) now fails with WSAEOPNOTSUPP, for both extensions, instead of handing out an unwrapped pointer.
- `WinHttpGetProxyForUrl` (WPAD / PAC downloads): always fails (ERROR_WINHTTP_AUTODETECTION_FAILED).
- `IcmpSendEcho2Ex` (loopback only) and `Icmp6SendEcho2` (`::1` only).
- DNSAPI `DnsQuery_A` / `W` / `UTF8` and `DnsQueryEx`: local names only (DNS_ERROR_RCODE_NAME_ERROR otherwise).
- WinINet `InternetOpenUrlA` / `W`, `InternetConnectA` / `W`, `HttpSendRequestA` / `W`, `HttpSendRequestExA` / `W`:
  always fail (ERROR_INTERNET_CANNOT_CONNECT), as WinHTTP's connects do.

The guard never loads DNSAPI or WinINet itself. A load watch (`LdrRegisterDllNotification`, registered from the TLS
callback) hooks them when any module loads them, before `LoadLibrary` returns and before their DllMain runs, reading
the exports from the mapped image (no loader call under the loader lock); an unload forgets the hooks and frees their
stubs. The host log reads `network guard: wininet.dll loaded - 8 of 8 functions hooked in place`. The coverage table
now has no gap kind at all: every entry is guarded or allowed with a reason.

**Counting the guard (FIX-T5-UNINST, after live train 5).** 50 functions are hooked in place, plus `GetProcAddress`
by import routing. The init line counts only what is hooked when `init` runs. In train 5 that was 38: WS2_32's 30
from the TLS callback, plus the 8 of WinHTTP, IPHLPAPI and NETAPI32, which `init` loads itself. DNSAPI's 4 came when
the game loaded it. WinINet's 8 never came, because nothing in the session loads WinINet. So after the level loaded,
42 of 50 were hooked and the remaining 8 waited for their module. The `loaded - N of M` lines printed before the init
line are already inside its total; adding them again gave train 5's figure of 50. The host now prints a coverage line
at `init` and after each load or unload of a guarded module:
`network guard: coverage - 42 of 50 functions hooked in place; not loaded (hooked when loaded): wininet.dll 8`. The
live acceptance reads the last of these lines.

The hooks are in place before a late module's first network call. The loader sends every load notification before it
runs the new module's DllMain. A test (`modules_loaded_later_are_hooked`) registers a second notification after the
guard's, loads WinINet and DNSAPI, and finds each of their guarded exports already jumping to its stub at that point.
The load watch used to skip a guarded name that the image forwards to another module, or does not export, without
logging anything. It now logs `not hooked in place: UNGUARDED` for that name, as it already did for a failed hook.

## The sites

| Site | Address | Kind | Era | Verdict | Defects |
|---|---|---|---|---|---|
| [`net.net_guard.socket`](#net-net_guard-socket) | 0x014059EC | iat | all | **keep** | 0 |
| [`net.net_guard.bind`](#net-net_guard-bind) | 0x014059E0 | iat | all | **keep** | 1 |
| [`net.net_guard.connect`](#net-net_guard-connect) | 0x014059D0 | iat | all | **keep** | 0 |
| [`net.net_guard.wsaconnect`](#net-net_guard-wsaconnect) | not imported | iat | all | **keep** | 0 |
| [`net.net_guard.listen`](#net-net_guard-listen) | 0x014059DC | iat | all | **keep** | 0 |
| [`net.net_guard.accept`](#net-net_guard-accept) | 0x014059B4 | iat | all | **keep** | 0 |
| [`net.net_guard.send`](#net-net_guard-send) | 0x014059B8 | iat | all | **keep** | 0 |
| [`net.net_guard.recv`](#net-net_guard-recv) | 0x014059AC | iat | all | **keep** | 0 |
| [`net.net_guard.sendto`](#net-net_guard-sendto) | 0x01405A24 | iat | all | **keep** | 0 |
| [`net.net_guard.wsasendto`](#net-net_guard-wsasendto) | not imported | iat | all | **keep** | 0 |
| [`net.net_guard.recvfrom`](#net-net_guard-recvfrom) | 0x01405A3C | iat | all | **keep** | 0 |
| [`net.net_guard.closesocket`](#net-net_guard-closesocket) | 0x01405A48 | iat | all | **keep** | 0 |
| [`net.net_guard.gethostbyname`](#net-net_guard-gethostbyname) | 0x014059D4 | iat | all | **keep** | 0 |
| [`net.net_guard.gethostbyaddr`](#net-net_guard-gethostbyaddr) | 0x014059CC | iat | all | **keep** | 0 |
| [`net.net_guard.getaddrinfo`](#net-net_guard-getaddrinfo) | not imported | iat | all | **keep** | 0 |
| [`net.net_guard.winhttpconnect`](#net-net_guard-winhttpconnect) | 0x01405920 | iat | all | **keep** | 0 |
| [`net.net_guard.winhttpsendrequest`](#net-net_guard-winhttpsendrequest) | 0x01405934 | iat | all | **keep** | 0 |
| [`net.net_guard.icmpsendecho2`](#net-net_guard-icmpsendecho2) | 0x01405B30 | iat | all | **fix** | 1 |
| [`net.net_guard.netbios`](#net-net_guard-netbios) | 0x01405794 | iat | all | **keep** | 0 |
| [`net.net_guard.getprocaddress`](#net-net_guard-getprocaddress) | 0x01405314 | iat | all | **keep** | 0 |

## Trail, site by site

<a id="net-net_guard-socket"></a>

### `net.net_guard.socket`: 0x014059EC (iat)

**What it is.** logged

- **Site:** import `ws2_32!socket (import by ordinal #23)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.socket`.

<a id="net-net_guard-bind"></a>

### `net.net_guard.bind`: 0x014059E0 (iat)

**What it is.** INADDR_ANY rewritten to 127.0.0.1

- **Site:** import `ws2_32!bind (import by ordinal #2)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:**
  - Only AF_INET with len >= 16 is rewritten; an AF_INET6 bind to :: passes untouched and would expose the server on IPv6 (the exe only creates AF_INET sockets as far as seen, so latent).
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.bind`.

<a id="net-net_guard-connect"></a>

### `net.net_guard.connect`: 0x014059D0 (iat)

**What it is.** loopback only (127/8, ::1)

- **Site:** import `ws2_32!connect (import by ordinal #4)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.connect`.

<a id="net-net_guard-wsaconnect"></a>

### `net.net_guard.wsaconnect`: not imported (iat)

**What it is.** loopback only

- **Site:** import `ws2_32 (GetProcAddress only)!WSAConnect`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.wsaconnect`.

<a id="net-net_guard-listen"></a>

### `net.net_guard.listen`: 0x014059DC (iat)

**What it is.** logged

- **Site:** import `ws2_32!listen (import by ordinal #13)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.listen`.

<a id="net-net_guard-accept"></a>

### `net.net_guard.accept`: 0x014059B4 (iat)

**What it is.** logged

- **Site:** import `ws2_32!accept (import by ordinal #1)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.accept`.

<a id="net-net_guard-send"></a>

### `net.net_guard.send`: 0x014059B8 (iat)

**What it is.** logged (connected sockets were checked at connect)

- **Site:** import `ws2_32!send (import by ordinal #19)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.send`.

<a id="net-net_guard-recv"></a>

### `net.net_guard.recv`: 0x014059AC (iat)

**What it is.** logged

- **Site:** import `ws2_32!recv (import by ordinal #16)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.recv`.

<a id="net-net_guard-sendto"></a>

### `net.net_guard.sendto`: 0x01405A24 (iat)

**What it is.** loopback only (a null destination is allowed: connected UDP)

- **Site:** import `ws2_32!sendto (import by ordinal #20)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.sendto`.

<a id="net-net_guard-wsasendto"></a>

### `net.net_guard.wsasendto`: not imported (iat)

**What it is.** loopback only

- **Site:** import `ws2_32 (GetProcAddress only)!WSASendTo`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.wsasendto`.

<a id="net-net_guard-recvfrom"></a>

### `net.net_guard.recvfrom`: 0x01405A3C (iat)

**What it is.** logged

- **Site:** import `ws2_32!recvfrom (import by ordinal #17)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.recvfrom`.

<a id="net-net_guard-closesocket"></a>

### `net.net_guard.closesocket`: 0x01405A48 (iat)

**What it is.** logged with per-socket counts

- **Site:** import `ws2_32!closesocket (import by ordinal #3)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.closesocket`.

<a id="net-net_guard-gethostbyname"></a>

### `net.net_guard.gethostbyname`: 0x014059D4 (iat)

**What it is.** localhost / 127.x literal only

- **Site:** import `ws2_32!gethostbyname (import by ordinal #52)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.gethostbyname`.

<a id="net-net_guard-gethostbyaddr"></a>

### `net.net_guard.gethostbyaddr`: 0x014059CC (iat)

**What it is.** 127.x AF_INET only

- **Site:** import `ws2_32!gethostbyaddr (import by ordinal #51)`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.gethostbyaddr`.

<a id="net-net_guard-getaddrinfo"></a>

### `net.net_guard.getaddrinfo`: not imported (iat)

**What it is.** localhost / 127.x only; a null node passes (passive / loopback lookup)

- **Site:** import `ws2_32 (GetProcAddress only)!getaddrinfo`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.getaddrinfo`.

<a id="net-net_guard-winhttpconnect"></a>

### `net.net_guard.winhttpconnect`: 0x01405920 (iat)

**What it is.** always fails

- **Site:** import `winhttp (by name)!WinHttpConnect`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.winhttpconnect`.

<a id="net-net_guard-winhttpsendrequest"></a>

### `net.net_guard.winhttpsendrequest`: 0x01405934 (iat)

**What it is.** always fails

- **Site:** import `winhttp (by name)!WinHttpSendRequest`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.winhttpsendrequest`.

<a id="net-net_guard-icmpsendecho2"></a>

### `net.net_guard.icmpsendecho2`: 0x01405B30 (iat)

**What it is.** loopback only

- **Site:** import `iphlpapi (by name)!IcmpSendEcho2`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:**
  - IcmpSendEcho (the non-2 variant) is not guarded: the FLEXnet code at 0x11D743B resolves icmp.dll!IcmpSendEcho by GetProcAddress (string 0x152CC3C), which forwards to iphlpapi!IcmpSendEcho - the guard only logs that lookup.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **fix**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.icmpsendecho2`.

<a id="net-net_guard-netbios"></a>

### `net.net_guard.netbios`: 0x01405794 (iat)

**What it is.** local enumerate / reset / '*' adapter status only

- **Site:** import `netapi32 (by name)!Netbios`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.netbios`.

<a id="net-net_guard-getprocaddress"></a>

### `net.net_guard.getprocaddress`: 0x01405314 (iat)

**What it is.** a lookup returning a guarded function returns the wrapper; other network-module lookups logged

- **Site:** import `kernel32 (by name)!GetProcAddress`; patch: slot resolved to the wrapper when the import's resolved address equals the guarded export's (route_import, pe_loader.rs:204).
- **Gate:** ini [patches] offline_network_guard (default on) (era `all`).
- **Convention:** stdcall, same signature.
- **What it must preserve:** yes; WSA error re-set after logging
- **Callers and reach:** the exe's import slot and any GetProcAddress lookup
- **Why it exists:** root cause **n/a**.
- **Evidence:** spec rules MOD-IMP-1 (`<suite>/spec/engine/module.md`).
- **OPFOR:** src/dll/net.cpp:403-421 - same set (15 Winsock, 2 WinHTTP, IcmpSendEcho2, Netbios, GetProcAddress); bfo matches by resolved address, OPFOR by name (missed the ordinal imports)
- **Risks and defects found by HK0:** none.
- **How it is verified:** unit test ordinal_imports_match_the_guarded_addresses; live: 'network guard: N import slots routed by address'
- **Verdict (HK0):** **keep**, confidence high.
- **History:** added 2026-11-27 5c978fd; audited 2026-11-27 by HK0.
- **Code:** `crates/opfor-host/src/net_guard.rs:168`. **Table record:** `<suite>/spec/engine/patch_sites/network.toml`, id `net.net_guard.getprocaddress`.

## Sources

- `<suite>/spec/engine/module.md` (MOD-SITE-1 - MOD-SITE-4, MOD-FIX-1, MOD-FIX-2, MOD-BFO-1 and the MOD-* tables), `<suite>/spec/engine/crashes.md`.
- The table: `<suite>/spec/engine/patch_sites/network.toml`; checked by `python <suite>/spec/probes/patch_sites.py --check --bfo <this checkout>`.
- The HK0 report: [../../research/rounds/HK0_REPORT_2026-11-27.md](../../research/rounds/HK0_REPORT_2026-11-27.md).
- DC0, the private decompiled database: `<suite>/tools/exedb/README.md` (addresses only are quoted here).
