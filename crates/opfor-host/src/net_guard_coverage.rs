//! The network guard's coverage (round TEST-GAPS1): every network function of the modules the guard watches
//! ([`super::rules::is_net_module`]) that can open, send, listen, resolve or ping is listed here, and each is either
//! guarded (in [`super::guarded`], or [`super::GUARDED_EXTENSIONS`] for a WinSock extension function) or allowed with
//! the reason it cannot reach the network on its own. There are no gaps: round NET-02 hooked the 26 functions
//! TEST-GAPS1 listed as gaps (the user's ruling of 2026-12-11: every one guarded), and a function that can reach the
//! network has no third way into the table. A function added to the guard must be added here, and the other way
//! round; the game tier checks the game's own imports against the list.

use super::rules::is_net_module;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cover {
    /// In [`super::guarded`] (or [`super::GUARDED_EXTENSIONS`]).
    Guarded,
    /// Cannot reach the network by itself: the reason.
    Allowed(&'static str),
}
use Cover::{Allowed, Guarded};

const STATE: &str = "socket state or WinSock bookkeeping on sockets opened through the guarded calls; no traffic";
const CONVERT: &str = "byte order or text conversion; no I/O";
const WAIT: &str = "waits on or reports sockets already opened through the guarded calls; no traffic of its own";
const CONNECTED: &str = "only on a socket bound or connected through the guarded bind / connect (binds become \
                         loopback; an unbound or unconnected socket fails)";
const LOCAL: &str = "reads this PC's own tables (hosts / protocols / services / adapters); no query is sent";
const HTTP_AFTER: &str = "works on a request WinHttpConnect / WinHttpSendRequest (guarded, always refused) never made";
const HANDLE: &str = "opens or closes a handle; no traffic";

/// `(module, function, cover)`. `ws2_32.dll` extension functions (reached through `WSAIoctl`, not exports) are
/// listed under the pseudo-module `ws2_32.dll+ext`.
const TABLE: &[(&str, &str, Cover)] = &[
    // --- ws2_32: guarded
    ("ws2_32.dll", "socket", Guarded),
    ("ws2_32.dll", "WSASocketA", Guarded),
    ("ws2_32.dll", "WSASocketW", Guarded),
    ("ws2_32.dll", "bind", Guarded),
    ("ws2_32.dll", "connect", Guarded),
    ("ws2_32.dll", "WSAConnect", Guarded),
    ("ws2_32.dll", "listen", Guarded),
    ("ws2_32.dll", "accept", Guarded),
    ("ws2_32.dll", "send", Guarded),
    ("ws2_32.dll", "recv", Guarded),
    ("ws2_32.dll", "sendto", Guarded),
    ("ws2_32.dll", "WSASendTo", Guarded),
    ("ws2_32.dll", "WSASendMsg", Guarded),
    ("ws2_32.dll", "recvfrom", Guarded),
    ("ws2_32.dll", "closesocket", Guarded),
    ("ws2_32.dll", "WSAIoctl", Guarded),
    ("ws2_32.dll", "gethostbyname", Guarded),
    ("ws2_32.dll", "gethostbyaddr", Guarded),
    ("ws2_32.dll", "getaddrinfo", Guarded),
    ("ws2_32.dll", "GetAddrInfoW", Guarded),
    // --- ws2_32: allowed
    ("ws2_32.dll", "WSAStartup", Allowed(STATE)),
    ("ws2_32.dll", "WSACleanup", Allowed(STATE)),
    ("ws2_32.dll", "WSAGetLastError", Allowed(STATE)),
    ("ws2_32.dll", "WSASetLastError", Allowed(STATE)),
    ("ws2_32.dll", "getsockname", Allowed(STATE)),
    ("ws2_32.dll", "getpeername", Allowed(STATE)),
    ("ws2_32.dll", "getsockopt", Allowed(STATE)),
    ("ws2_32.dll", "setsockopt", Allowed(STATE)),
    ("ws2_32.dll", "ioctlsocket", Allowed(STATE)),
    ("ws2_32.dll", "freeaddrinfo", Allowed(STATE)),
    ("ws2_32.dll", "htonl", Allowed(CONVERT)),
    ("ws2_32.dll", "htons", Allowed(CONVERT)),
    ("ws2_32.dll", "ntohl", Allowed(CONVERT)),
    ("ws2_32.dll", "ntohs", Allowed(CONVERT)),
    ("ws2_32.dll", "inet_addr", Allowed(CONVERT)),
    ("ws2_32.dll", "inet_ntoa", Allowed(CONVERT)),
    ("ws2_32.dll", "inet_pton", Allowed(CONVERT)),
    ("ws2_32.dll", "inet_ntop", Allowed(CONVERT)),
    ("ws2_32.dll", "select", Allowed(WAIT)),
    ("ws2_32.dll", "__WSAFDIsSet", Allowed(WAIT)),
    ("ws2_32.dll", "WSAAsyncSelect", Allowed(WAIT)),
    ("ws2_32.dll", "WSAEventSelect", Allowed(WAIT)),
    ("ws2_32.dll", "WSACreateEvent", Allowed(WAIT)),
    ("ws2_32.dll", "WSASetEvent", Allowed(WAIT)),
    ("ws2_32.dll", "WSAResetEvent", Allowed(WAIT)),
    ("ws2_32.dll", "WSACloseEvent", Allowed(WAIT)),
    ("ws2_32.dll", "WSAWaitForMultipleEvents", Allowed(WAIT)),
    ("ws2_32.dll", "WSAGetOverlappedResult", Allowed(WAIT)),
    ("ws2_32.dll", "WSAPoll", Allowed(WAIT)),
    ("ws2_32.dll", "shutdown", Allowed(CONNECTED)),
    ("ws2_32.dll", "WSASend", Allowed(CONNECTED)),
    ("ws2_32.dll", "WSASendDisconnect", Allowed(CONNECTED)),
    ("ws2_32.dll", "WSARecv", Allowed(CONNECTED)),
    ("ws2_32.dll", "WSARecvFrom", Allowed(CONNECTED)),
    ("ws2_32.dll", "WSAAccept", Allowed(CONNECTED)),
    ("ws2_32.dll", "gethostname", Allowed(LOCAL)),
    ("ws2_32.dll", "getprotobyname", Allowed(LOCAL)),
    ("ws2_32.dll", "getprotobynumber", Allowed(LOCAL)),
    ("ws2_32.dll", "getservbyname", Allowed(LOCAL)),
    ("ws2_32.dll", "getservbyport", Allowed(LOCAL)),
    // --- ws2_32: connect or resolve by another export or by an extension pointer (NET-02)
    ("ws2_32.dll", "WSAConnectByNameA", Guarded),
    ("ws2_32.dll", "WSAConnectByNameW", Guarded),
    ("ws2_32.dll", "WSAConnectByList", Guarded),
    ("ws2_32.dll", "WSAJoinLeaf", Guarded),
    ("ws2_32.dll", "GetAddrInfoExA", Guarded),
    ("ws2_32.dll", "GetAddrInfoExW", Guarded),
    ("ws2_32.dll", "GetNameInfoW", Guarded),
    ("ws2_32.dll", "getnameinfo", Guarded),
    ("ws2_32.dll", "WSAAsyncGetHostByName", Guarded),
    ("ws2_32.dll", "WSAAsyncGetHostByAddr", Guarded),
    ("ws2_32.dll+ext", "ConnectEx", Guarded),
    ("ws2_32.dll+ext", "WSASendMsg", Guarded),
    ("ws2_32.dll+ext", "TransmitFile", Allowed(CONNECTED)),
    ("ws2_32.dll+ext", "AcceptEx", Allowed(CONNECTED)),
    // --- winhttp
    ("winhttp.dll", "WinHttpConnect", Guarded),
    ("winhttp.dll", "WinHttpSendRequest", Guarded),
    ("winhttp.dll", "WinHttpOpen", Allowed(HANDLE)),
    ("winhttp.dll", "WinHttpCloseHandle", Allowed(HANDLE)),
    ("winhttp.dll", "WinHttpSetStatusCallback", Allowed(HANDLE)),
    ("winhttp.dll", "WinHttpOpenRequest", Allowed(HTTP_AFTER)),
    ("winhttp.dll", "WinHttpReceiveResponse", Allowed(HTTP_AFTER)),
    ("winhttp.dll", "WinHttpQueryHeaders", Allowed(HTTP_AFTER)),
    ("winhttp.dll", "WinHttpQueryDataAvailable", Allowed(HTTP_AFTER)),
    ("winhttp.dll", "WinHttpReadData", Allowed(HTTP_AFTER)),
    ("winhttp.dll", "WinHttpWriteData", Allowed(HTTP_AFTER)),
    ("winhttp.dll", "WinHttpGetProxyForUrl", Guarded),
    // --- iphlpapi (ICMP) and netapi32 (NetBIOS)
    ("iphlpapi.dll", "IcmpSendEcho", Guarded),
    ("iphlpapi.dll", "IcmpSendEcho2", Guarded),
    ("iphlpapi.dll", "IcmpCreateFile", Allowed(HANDLE)),
    ("iphlpapi.dll", "IcmpCloseHandle", Allowed(HANDLE)),
    ("iphlpapi.dll", "GetAdaptersAddresses", Allowed(LOCAL)),
    ("iphlpapi.dll", "GetAdaptersInfo", Allowed(LOCAL)),
    ("iphlpapi.dll", "IcmpSendEcho2Ex", Guarded),
    ("iphlpapi.dll", "Icmp6SendEcho2", Guarded),
    ("netapi32.dll", "Netbios", Guarded),
    // --- dnsapi and wininet (NET-02: hooked when loaded; the guard never loads them)
    ("dnsapi.dll", "DnsQuery_A", Guarded),
    ("dnsapi.dll", "DnsQuery_W", Guarded),
    ("dnsapi.dll", "DnsQuery_UTF8", Guarded),
    ("dnsapi.dll", "DnsQueryEx", Guarded),
    ("wininet.dll", "InternetOpenUrlA", Guarded),
    ("wininet.dll", "InternetOpenUrlW", Guarded),
    ("wininet.dll", "InternetConnectA", Guarded),
    ("wininet.dll", "InternetConnectW", Guarded),
    ("wininet.dll", "HttpSendRequestA", Guarded),
    ("wininet.dll", "HttpSendRequestW", Guarded),
    ("wininet.dll", "HttpSendRequestExA", Guarded),
    ("wininet.dll", "HttpSendRequestExW", Guarded),
    // --- kernel32: the game's own lookups of the guarded functions
    ("kernel32.dll", "GetProcAddress", Guarded),
];

fn cover(dll: &str, name: &str) -> Option<Cover> {
    TABLE
        .iter()
        .find(|(d, n, _)| d.eq_ignore_ascii_case(dll) && *n == name)
        .map(|&(_, _, c)| c)
}

#[test]
fn the_guard_and_the_table_agree() {
    let guarded: Vec<(&str, &str)> = super::guarded().iter().map(|g| (g.dll, g.name)).collect();
    for &(dll, name) in &guarded {
        assert_eq!(
            cover(dll, name),
            Some(Guarded),
            "{dll}!{name} is guarded but not listed as such"
        );
    }
    for &(dll, name, c) in TABLE {
        if c != Guarded {
            continue;
        }
        if dll.ends_with("+ext") {
            assert!(
                super::GUARDED_EXTENSIONS.contains(&name),
                "{dll}!{name} is listed as guarded but WSAIoctl does not wrap it"
            );
        } else {
            assert!(
                guarded.contains(&(dll, name)),
                "{dll}!{name} is listed as guarded but the guard has no hook"
            );
        }
    }
    for name in super::GUARDED_EXTENSIONS {
        assert_eq!(
            cover("ws2_32.dll+ext", name),
            Some(Guarded),
            "the extension {name} is wrapped but not listed as such"
        );
    }
}

#[test]
fn the_table_is_well_formed() {
    let mut seen = std::collections::HashSet::new();
    for &(dll, name, c) in TABLE {
        assert!(
            seen.insert((dll.to_ascii_lowercase(), name)),
            "{dll}!{name} listed twice"
        );
        let module = dll.trim_end_matches("+ext");
        assert!(
            is_net_module(module) || name == "GetProcAddress",
            "{dll}: not a module the guard watches"
        );
        if let Allowed(r) = c {
            assert!(!r.trim().is_empty(), "{dll}!{name}: no reason");
        }
    }
}

/// Full coverage (NET-02, the user's ruling of 2026-12-11): every function that can reach the network is guarded.
/// The 26 TEST-GAPS1 listed as gaps are all hooked now, and the table has no third kind of entry, so a new network
/// function is either guarded or allowed with a reason; the counts pin the table to the guard.
#[test]
fn every_network_function_is_guarded() {
    const NET02: [(&str, &str); 26] = [
        ("ws2_32.dll", "WSAConnectByNameA"),
        ("ws2_32.dll", "WSAConnectByNameW"),
        ("ws2_32.dll", "WSAConnectByList"),
        ("ws2_32.dll", "WSAJoinLeaf"),
        ("ws2_32.dll", "GetAddrInfoExA"),
        ("ws2_32.dll", "GetAddrInfoExW"),
        ("ws2_32.dll", "GetNameInfoW"),
        ("ws2_32.dll", "getnameinfo"),
        ("ws2_32.dll", "WSAAsyncGetHostByName"),
        ("ws2_32.dll", "WSAAsyncGetHostByAddr"),
        ("ws2_32.dll+ext", "ConnectEx"),
        ("winhttp.dll", "WinHttpGetProxyForUrl"),
        ("iphlpapi.dll", "IcmpSendEcho2Ex"),
        ("iphlpapi.dll", "Icmp6SendEcho2"),
        ("dnsapi.dll", "DnsQuery_A"),
        ("dnsapi.dll", "DnsQuery_W"),
        ("dnsapi.dll", "DnsQuery_UTF8"),
        ("dnsapi.dll", "DnsQueryEx"),
        ("wininet.dll", "InternetOpenUrlA"),
        ("wininet.dll", "InternetOpenUrlW"),
        ("wininet.dll", "InternetConnectA"),
        ("wininet.dll", "InternetConnectW"),
        ("wininet.dll", "HttpSendRequestA"),
        ("wininet.dll", "HttpSendRequestW"),
        ("wininet.dll", "HttpSendRequestExA"),
        ("wininet.dll", "HttpSendRequestExW"),
    ];
    for (dll, name) in NET02 {
        assert_eq!(
            cover(dll, name),
            Some(Guarded),
            "{dll}!{name}: TEST-GAPS1's gap is guarded"
        );
    }
    let guarded = TABLE.iter().filter(|(_, _, c)| *c == Guarded).count();
    assert_eq!(
        guarded,
        super::guarded().len() + super::GUARDED_EXTENSIONS.len(),
        "every guarded entry is a hook"
    );
    assert_eq!(
        guarded,
        26 + 26 + 1,
        "TEST-GAPS1's 26 guarded, NET-02's 26, the WSASendMsg extension"
    );
}

/// Every name in the table is a real export of the system DLL (no typo hides a function), on this machine.
#[test]
fn every_listed_export_exists() {
    use crate::win32;
    let mut missing = Vec::new();
    for &(dll, name, _) in TABLE {
        if dll.ends_with("+ext") {
            continue;
        }
        let dll_c = std::ffi::CString::new(dll).unwrap();
        let name_c = std::ffi::CString::new(name).unwrap();
        let module = unsafe { win32::LoadLibraryA(dll_c.as_ptr().cast()) };
        assert!(!module.is_null(), "{dll} does not load");
        if unsafe { win32::GetProcAddress(module, name_c.as_ptr().cast()) }.is_null() {
            missing.push(format!("{dll}!{name}"));
        }
    }
    assert!(missing.is_empty(), "not exported: {missing:?}");
}

/// The shipped config keeps the guard on: `[patches] offline_network_guard = true` in config/opfor.ini (the host's
/// default when the key is missing is on as well; a shipped `false` would turn it off for every player).
#[test]
fn the_shipped_config_keeps_the_guard_on() {
    let shipped = crate::ini::decode(include_bytes!("../../../config/opfor.ini"));
    assert_eq!(
        crate::ini::get(&shipped, "patches", "offline_network_guard").as_deref(),
        Some("true")
    );
    assert!(crate::ini::get_bool(
        &shipped,
        "patches",
        "offline_network_guard",
        false
    ));
}

/// Game tier: every network import of the game image is guarded or allowed, never a gap or unlisted. Ordinal imports
/// (BFBC2Game.exe imports WS2_32 by ordinal) are named through this machine's DLL: the export at that ordinal is
/// the one whose address a listed name resolves to.
#[test]
#[ignore = "game: BFO_ROOT (engine\\frostbite.bin) or OPFOR_GAME_EXE"]
fn the_games_network_imports_are_all_covered() {
    use crate::test_pe::{Import, PeFile};
    use crate::win32;
    let exe = opfor_vfs::game_tier::path("OPFOR_GAME_EXE", "engine/frostbite.bin");
    let bytes = std::fs::read(&exe).unwrap();
    let pe = PeFile::parse(&bytes).expect("a PE32 game image");
    let mut problems = Vec::new();
    let mut checked = 0;
    for (dll, imp) in pe.imports() {
        if !is_net_module(&dll) {
            continue;
        }
        let name = match imp {
            Import::Name(n) => n,
            Import::Ordinal(ord) => {
                let dll_c = std::ffi::CString::new(dll.as_str()).unwrap();
                let module = unsafe { win32::LoadLibraryA(dll_c.as_ptr().cast()) };
                let by_ord = unsafe { win32::GetProcAddress(module, usize::from(ord) as *const u8) };
                let named = TABLE
                    .iter()
                    .filter(|(d, _, _)| d.eq_ignore_ascii_case(&dll))
                    .find(|(_, n, _)| {
                        let n = std::ffi::CString::new(*n).unwrap();
                        !by_ord.is_null() && unsafe { win32::GetProcAddress(module, n.as_ptr().cast()) } == by_ord
                    });
                match named {
                    Some((_, n, _)) => (*n).to_string(),
                    None => {
                        problems.push(format!("{dll}!#{ord}: no listed function"));
                        continue;
                    }
                }
            }
        };
        checked += 1;
        match cover(&dll, &name) {
            Some(Guarded | Allowed(_)) => {}
            None => problems.push(format!("{dll}!{name}: imported by the game, not in the coverage table")),
        }
    }
    assert!(
        checked >= 20,
        "only {checked} network imports read from {}",
        exe.display()
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
