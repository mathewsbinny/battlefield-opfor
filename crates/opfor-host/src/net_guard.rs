//! The offline network guard: the hosted game never talks to anything outside this PC.
//!
//! A port of OPFOR's `src/dll/net.cpp` (and `net_rules.h`), with the same policy:
//! - `connect` / `sendto` / `WSAConnect` / `WSASendTo`: loopback only (127.0.0.0/8, `::1`);
//! - DNS (`gethostbyname` / `getaddrinfo` / `gethostbyaddr`): only "localhost" and 127.x literals, everything else
//!   fails without a query being sent;
//! - `bind` to any interface is rewritten to 127.0.0.1, so the in-process server is not exposed;
//! - WinHTTP (`WinHttpConnect` / `WinHttpSendRequest`): always fails;
//! - ICMP echo (`IcmpSendEcho2`): loopback only;
//! - NetBIOS: local adapter queries only (enumerate / reset / local adapter status);
//! - `socket` / `listen` / `accept` / `send` / `recv` / `recvfrom` / `closesocket`: logged, never blocked.
//!
//! **Matched by resolved address.** BFBC2Game.exe imports WS2_32 by ordinal (41 imports), so a match on the import's
//! name never sees them. Every import's resolved target is compared with the guarded functions' addresses (what
//! `GetProcAddress` gives for each by name), whatever DLL name or ordinal the import used. The exe's own
//! `GetProcAddress` is routed too: a lookup whose result is a guarded function returns the wrapper (by address, so
//! WSOCK32's forwarders to WS2_32 and ICMP.DLL's to IPHLPAPI route as well); a lookup of another network export is
//! logged. `[patches] offline_network_guard = false` in opfor.ini turns the guard off (logged loudly).

#![allow(non_snake_case, clippy::too_many_arguments)]

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicUsize, Ordering};

/// The guard's rules (no game memory, no Windows calls).
pub mod rules {
    pub const AF_INET: u16 = 2;
    pub const AF_INET6: u16 = 23;

    /// A destination `sockaddr` (raw bytes; `None` for a null pointer) that the guard lets through.
    /// Null is allowed: connected-socket calls were checked at `connect`.
    #[must_use]
    pub fn sockaddr_is_loopback(sa: Option<&[u8]>) -> bool {
        let Some(b) = sa else { return true };
        if b.len() < 2 {
            return false;
        }
        match u16::from_le_bytes([b[0], b[1]]) {
            AF_INET => b.len() >= 8 && b[4] == 127,
            // sockaddr_in6: family, port, flowinfo (4), then the 16-byte address
            AF_INET6 => b.len() >= 24 && b[8..23].iter().all(|&x| x == 0) && b[23] == 1,
            _ => false,
        }
    }

    /// A strict dotted-decimal IPv4 literal (what `inet_pton(AF_INET, ...)` accepts).
    #[must_use]
    pub fn parse_ipv4(s: &str) -> Option<[u8; 4]> {
        let mut out = [0u8; 4];
        let mut n = 0;
        for part in s.split('.') {
            if n == 4
                || part.is_empty()
                || part.len() > 3
                || !part.bytes().all(|c| c.is_ascii_digit())
            {
                return None;
            }
            if part.len() > 1 && part.starts_with('0') {
                return None;
            }
            out[n] = part.parse::<u16>().ok().filter(|&v| v <= 255)? as u8;
            n += 1;
        }
        (n == 4).then_some(out)
    }

    /// A host name a DNS call may resolve: "localhost" (any case), a 127.x.x.x literal, or IPv6 `::1`.
    #[must_use]
    pub fn is_local_name(name: &str) -> bool {
        name.eq_ignore_ascii_case("localhost")
            || name == "::1"
            || parse_ipv4(name).is_some_and(|a| a[0] == 127)
    }

    /// `gethostbyaddr`: only a 4-byte AF_INET loopback address.
    #[must_use]
    pub fn reverse_lookup_allowed(addr_first: Option<u8>, len: i32, kind: i32) -> bool {
        kind == i32::from(AF_INET) && len == 4 && addr_first == Some(127)
    }

    /// `IcmpSendEcho2`'s destination (an `IPAddr`, network order in memory): loopback only.
    #[must_use]
    pub const fn icmp_dest_allowed(dest: u32) -> bool {
        (dest & 0xFF) == 127
    }

    pub const NCBRESET: u8 = 0x32;
    pub const NCBASTAT: u8 = 0x33;
    pub const NCBENUM: u8 = 0x37;

    /// A NetBIOS command that only queries this PC: enumerate, reset, or the local adapter's status (call name `*`).
    #[must_use]
    pub const fn netbios_local_query(command: u8, callname0: u8) -> bool {
        let cmd = command & 0x7F; // the ASYNCH flag
        cmd == NCBENUM || cmd == NCBRESET || (cmd == NCBASTAT && callname0 == b'*')
    }

    /// What a lookup returns: the wrapper when the function found is a guarded one, else the function itself.
    #[must_use]
    pub fn route_proc(found: usize, routes: &[(usize, usize)]) -> usize {
        if found == 0 {
            return 0;
        }
        routes.iter().find(|r| r.0 == found).map_or(found, |r| r.1)
    }

    /// A module whose exports the guard covers (or should): base name, any case, with or without ".dll".
    #[must_use]
    pub fn is_net_module(base: &str) -> bool {
        let b = base.to_ascii_lowercase();
        let stem = b.strip_suffix(".dll").unwrap_or(&b);
        matches!(
            stem,
            "ws2_32"
                | "wsock32"
                | "winhttp"
                | "wininet"
                | "iphlpapi"
                | "icmp"
                | "netapi32"
                | "mswsock"
                | "dnsapi"
        )
    }

    /// Traffic logging: the first calls per socket, then every 100th.
    #[must_use]
    pub const fn log_traffic(call: i32) -> bool {
        call <= 6 || call % 100 == 0
    }
}

use crate::win32::{self, BOOL, DWORD, HANDLE, HMODULE, LPCSTR, LPCWSTR, LPVOID};

const SOCKET_ERROR: i32 = -1;
const INVALID_SOCKET: usize = usize::MAX;
const WSAENETUNREACH: i32 = 10051;
const WSAHOST_NOT_FOUND: i32 = 11001;
const EAI_NONAME: i32 = WSAHOST_NOT_FOUND;
const ERROR_WINHTTP_CANNOT_CONNECT: DWORD = 12029;
const ERROR_NETWORK_UNREACHABLE: DWORD = 1231;
const NRC_SYSTEM: u8 = 0x40;
const SOCK_STREAM: i32 = 1;
const SOCK_DGRAM: i32 = 2;

#[link(name = "ws2_32")]
unsafe extern "system" {
    fn WSASetLastError(err: i32);
    fn WSAGetLastError() -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetLastError(code: DWORD);
    fn GetModuleHandleA(name: LPCSTR) -> HMODULE;
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static ROUTES: OnceLock<Vec<(usize, usize)>> = OnceLock::new();
static BLOCKED: AtomicU32 = AtomicU32::new(0);
static ROUTED_LOOKUPS: AtomicU32 = AtomicU32::new(0);
static OTHER_LOOKUPS: AtomicU32 = AtomicU32::new(0);
static PATCHED: AtomicU32 = AtomicU32::new(0);

const MAX_SOCKETS: usize = 4096;
static SEND_COUNT: [AtomicI32; MAX_SOCKETS] = [const { AtomicI32::new(0) }; MAX_SOCKETS];
static RECV_COUNT: [AtomicI32; MAX_SOCKETS] = [const { AtomicI32::new(0) }; MAX_SOCKETS];

// The real functions (set from the loaded DLLs at `init`).
macro_rules! reals {
    ($($n:ident),* $(,)?) => { $( static $n: AtomicUsize = AtomicUsize::new(0); )* };
}
reals!(
    R_SOCKET,
    R_BIND,
    R_CONNECT,
    R_WSACONNECT,
    R_LISTEN,
    R_ACCEPT,
    R_SEND,
    R_RECV,
    R_SENDTO,
    R_WSASENDTO,
    R_RECVFROM,
    R_CLOSESOCKET,
    R_GETHOSTBYNAME,
    R_GETHOSTBYADDR,
    R_GETADDRINFO,
    R_WINHTTPCONNECT,
    R_WINHTTPSENDREQUEST,
    R_ICMPSENDECHO,
    R_ICMPSENDECHO2,
    R_NETBIOS,
    R_GETPROCADDRESS,
);

/// The guarded functions: DLL, export name, wrapper, real slot.
fn guarded() -> [(&'static str, &'static str, usize, &'static AtomicUsize); 21] {
    [
        (
            "ws2_32.dll",
            "socket",
            my_socket as *const () as usize,
            &R_SOCKET,
        ),
        ("ws2_32.dll", "bind", my_bind as *const () as usize, &R_BIND),
        (
            "ws2_32.dll",
            "connect",
            my_connect as *const () as usize,
            &R_CONNECT,
        ),
        (
            "ws2_32.dll",
            "WSAConnect",
            my_wsaconnect as *const () as usize,
            &R_WSACONNECT,
        ),
        (
            "ws2_32.dll",
            "listen",
            my_listen as *const () as usize,
            &R_LISTEN,
        ),
        (
            "ws2_32.dll",
            "accept",
            my_accept as *const () as usize,
            &R_ACCEPT,
        ),
        ("ws2_32.dll", "send", my_send as *const () as usize, &R_SEND),
        ("ws2_32.dll", "recv", my_recv as *const () as usize, &R_RECV),
        (
            "ws2_32.dll",
            "sendto",
            my_sendto as *const () as usize,
            &R_SENDTO,
        ),
        (
            "ws2_32.dll",
            "WSASendTo",
            my_wsasendto as *const () as usize,
            &R_WSASENDTO,
        ),
        (
            "ws2_32.dll",
            "recvfrom",
            my_recvfrom as *const () as usize,
            &R_RECVFROM,
        ),
        (
            "ws2_32.dll",
            "closesocket",
            my_closesocket as *const () as usize,
            &R_CLOSESOCKET,
        ),
        (
            "ws2_32.dll",
            "gethostbyname",
            my_gethostbyname as *const () as usize,
            &R_GETHOSTBYNAME,
        ),
        (
            "ws2_32.dll",
            "gethostbyaddr",
            my_gethostbyaddr as *const () as usize,
            &R_GETHOSTBYADDR,
        ),
        (
            "ws2_32.dll",
            "getaddrinfo",
            my_getaddrinfo as *const () as usize,
            &R_GETADDRINFO,
        ),
        (
            "winhttp.dll",
            "WinHttpConnect",
            my_winhttpconnect as *const () as usize,
            &R_WINHTTPCONNECT,
        ),
        (
            "winhttp.dll",
            "WinHttpSendRequest",
            my_winhttpsendrequest as *const () as usize,
            &R_WINHTTPSENDREQUEST,
        ),
        (
            "iphlpapi.dll",
            "IcmpSendEcho",
            my_icmpsendecho as *const () as usize,
            &R_ICMPSENDECHO,
        ),
        (
            "iphlpapi.dll",
            "IcmpSendEcho2",
            my_icmpsendecho2 as *const () as usize,
            &R_ICMPSENDECHO2,
        ),
        (
            "netapi32.dll",
            "Netbios",
            my_netbios as *const () as usize,
            &R_NETBIOS,
        ),
        (
            "kernel32.dll",
            "GetProcAddress",
            my_getprocaddress as *const () as usize,
            &R_GETPROCADDRESS,
        ),
    ]
}

fn real(slot: &AtomicUsize) -> usize {
    slot.load(Ordering::Acquire)
}

/// Resolve the guarded functions' addresses (loading their DLLs, which the exe imports anyway) and build the route
/// table, before the import table is resolved. `enabled`: opfor.ini's `[patches] offline_network_guard`.
pub fn init(enabled: bool) {
    let mut routes = Vec::new();
    if enabled {
        for (dll, name, wrapper, slot) in guarded() {
            let cdll = std::ffi::CString::new(dll).unwrap_or_default();
            let cname = std::ffi::CString::new(name).unwrap_or_default();
            let mut h = unsafe { GetModuleHandleA(cdll.as_ptr().cast()) };
            if h.is_null() {
                h = unsafe { win32::LoadLibraryA(cdll.as_ptr().cast()) };
            }
            if h.is_null() {
                continue;
            }
            let target = unsafe { win32::GetProcAddress(h, cname.as_ptr().cast()) } as usize;
            if target == 0 {
                continue;
            }
            slot.store(target, Ordering::Release);
            routes.push((target, wrapper));
        }
    }
    ENABLED.store(enabled, Ordering::Release);
    let n = routes.len();
    let _ = ROUTES.set(routes);
    if enabled {
        crate::log_line(&format!(
            "network guard: loopback only - {n} guarded functions resolved"
        ));
    } else {
        crate::log_line(
            "network guard: OFF ([patches] offline_network_guard = false) - the game may reach the network",
        );
    }
}

/// The wrapper for an import whose resolved target is a guarded function (any DLL name, by name or by ordinal).
#[must_use]
pub fn route_import(real_proc: *const c_void) -> Option<*const c_void> {
    if !ENABLED.load(Ordering::Acquire) {
        return None;
    }
    let found = real_proc as usize;
    let routed = rules::route_proc(found, ROUTES.get()?);
    (routed != found).then(|| {
        PATCHED.fetch_add(1, Ordering::Relaxed);
        routed as *const c_void
    })
}

/// How many import slots were routed through the guard.
pub fn routed_imports() -> u32 {
    PATCHED.load(Ordering::Relaxed)
}

fn log_blocked(what: &str, detail: &str) {
    let n = BLOCKED.fetch_add(1, Ordering::Relaxed) + 1;
    crate::log_line(&format!("net BLOCKED {what} {detail}  [blocked #{n}]"));
}

/// A `sockaddr` pointer as bytes (at most `len`, capped to the largest family the rules read).
unsafe fn sockaddr<'a>(sa: *const c_void, len: i32) -> Option<&'a [u8]> {
    if sa.is_null() {
        return None;
    }
    let n = (len.max(0) as usize).min(28);
    Some(unsafe { std::slice::from_raw_parts(sa.cast::<u8>(), n) })
}

fn format_addr(sa: Option<&[u8]>) -> String {
    match sa {
        None => "-".into(),
        Some(b) if b.len() >= 8 && u16::from_le_bytes([b[0], b[1]]) == rules::AF_INET => {
            format!(
                "{}.{}.{}.{}:{}",
                b[4],
                b[5],
                b[6],
                b[7],
                u16::from_be_bytes([b[2], b[3]])
            )
        }
        Some(b) if b.len() >= 2 => format!("family {}", u16::from_le_bytes([b[0], b[1]])),
        Some(_) => "family ?".into(),
    }
}

fn bump(table: &[AtomicI32; MAX_SOCKETS], s: usize) -> i32 {
    table[s % MAX_SOCKETS].fetch_add(1, Ordering::Relaxed) + 1
}

fn log_traffic(
    what: &str,
    table: &[AtomicI32; MAX_SOCKETS],
    s: usize,
    result: i32,
    peer: Option<&[u8]>,
) {
    let n = bump(table, s);
    if rules::log_traffic(n) {
        crate::log_line(&format!(
            "net {what}(sock {s}, peer {}) -> {result}  [call #{n}]",
            format_addr(peer)
        ));
    }
}

const fn sock_type(t: i32) -> &'static str {
    match t {
        SOCK_STREAM => "TCP",
        SOCK_DGRAM => "UDP",
        _ => "?",
    }
}

// --- WinSock wrappers ------------------------------------------------------------------------------------------

type FnSocket = unsafe extern "system" fn(i32, i32, i32) -> usize;
type FnAddr = unsafe extern "system" fn(usize, *const c_void, i32) -> i32;
type FnWsaConnect =
    unsafe extern "system" fn(usize, *const c_void, i32, LPVOID, LPVOID, LPVOID, LPVOID) -> i32;
type FnListen = unsafe extern "system" fn(usize, i32) -> i32;
type FnAccept = unsafe extern "system" fn(usize, *mut c_void, *mut i32) -> usize;
type FnSendRecv = unsafe extern "system" fn(usize, *mut u8, i32, i32) -> i32;
type FnSendTo = unsafe extern "system" fn(usize, *const u8, i32, i32, *const c_void, i32) -> i32;
type FnWsaSendTo = unsafe extern "system" fn(
    usize,
    LPVOID,
    DWORD,
    *mut DWORD,
    DWORD,
    *const c_void,
    i32,
    LPVOID,
    LPVOID,
) -> i32;
type FnRecvFrom = unsafe extern "system" fn(usize, *mut u8, i32, i32, *mut c_void, *mut i32) -> i32;
type FnClose = unsafe extern "system" fn(usize) -> i32;
type FnGetHostByName = unsafe extern "system" fn(LPCSTR) -> LPVOID;
type FnGetHostByAddr = unsafe extern "system" fn(LPCSTR, i32, i32) -> LPVOID;
type FnGetAddrInfo = unsafe extern "system" fn(LPCSTR, LPCSTR, LPVOID, *mut LPVOID) -> i32;
type FnIcmp1 = unsafe extern "system" fn(
    HANDLE,
    u32,
    LPVOID,
    u32,
    LPVOID,
    LPVOID,
    DWORD,
    DWORD,
) -> DWORD;
type FnIcmp = unsafe extern "system" fn(
    HANDLE,
    HANDLE,
    LPVOID,
    LPVOID,
    u32,
    LPVOID,
    u32,
    LPVOID,
    LPVOID,
    DWORD,
    DWORD,
) -> DWORD;
type FnNetbios = unsafe extern "system" fn(*mut u8) -> u8;
type FnGetProc = unsafe extern "system" fn(HMODULE, LPCSTR) -> *const c_void;

macro_rules! call_real {
    ($slot:expr, $ty:ty, $fail:expr, ($($a:expr),*)) => {{
        let p = real(&$slot);
        if p == 0 { $fail } else { unsafe { std::mem::transmute::<usize, $ty>(p)($($a),*) } }
    }};
}

unsafe extern "system" fn my_socket(af: i32, kind: i32, proto: i32) -> usize {
    let s = call_real!(R_SOCKET, FnSocket, INVALID_SOCKET, (af, kind, proto));
    crate::log_line(&format!("net socket({}) -> {s}", sock_type(kind)));
    s
}

unsafe extern "system" fn my_bind(s: usize, addr: *const c_void, len: i32) -> i32 {
    let mut local = [0u8; 28];
    let mut addr = addr;
    if let Some(b) = unsafe { sockaddr(addr, len) } {
        if b.len() >= 16
            && u16::from_le_bytes([b[0], b[1]]) == rules::AF_INET
            && b[4..8] == [0, 0, 0, 0]
        {
            // INADDR_ANY -> INADDR_LOOPBACK: keep the in-process server off the LAN
            local[..16].copy_from_slice(&b[..16]);
            local[4..8].copy_from_slice(&[127, 0, 0, 1]);
            addr = local.as_ptr().cast();
        } else if b.len() >= 28
            && u16::from_le_bytes([b[0], b[1]]) == rules::AF_INET6
            && b[8..24].iter().all(|&x| x == 0)
        {
            // IPv6 unspecified `::` -> `::1`
            local[..28].copy_from_slice(&b[..28]);
            local[23] = 1;
            addr = local.as_ptr().cast();
        }
    }
    let r = call_real!(R_BIND, FnAddr, SOCKET_ERROR, (s, addr, len));
    let err = if r != 0 {
        unsafe { WSAGetLastError() }
    } else {
        0
    };
    crate::log_line(&format!(
        "net bind(sock {s}, {}) -> {r} (WSA {err})",
        format_addr(unsafe { sockaddr(addr, len) })
    ));
    if r != 0 {
        unsafe { WSASetLastError(err) };
    }
    r
}

unsafe extern "system" fn my_connect(s: usize, addr: *const c_void, len: i32) -> i32 {
    let sa = unsafe { sockaddr(addr, len) };
    if !rules::sockaddr_is_loopback(sa) {
        log_blocked("connect to", &format_addr(sa));
        unsafe { WSASetLastError(WSAENETUNREACH) };
        return SOCKET_ERROR;
    }
    let r = call_real!(R_CONNECT, FnAddr, SOCKET_ERROR, (s, addr, len));
    let err = if r != 0 {
        unsafe { WSAGetLastError() }
    } else {
        0
    };
    crate::log_line(&format!(
        "net connect(sock {s}, {}) -> {r} (WSA {err})",
        format_addr(sa)
    ));
    if r != 0 {
        unsafe { WSASetLastError(err) };
    }
    r
}

unsafe extern "system" fn my_wsaconnect(
    s: usize,
    addr: *const c_void,
    len: i32,
    caller: LPVOID,
    callee: LPVOID,
    sqos: LPVOID,
    gqos: LPVOID,
) -> i32 {
    let sa = unsafe { sockaddr(addr, len) };
    if !rules::sockaddr_is_loopback(sa) {
        log_blocked("WSAConnect to", &format_addr(sa));
        unsafe { WSASetLastError(WSAENETUNREACH) };
        return SOCKET_ERROR;
    }
    crate::log_line(&format!("net WSAConnect(sock {s}, {})", format_addr(sa)));
    call_real!(
        R_WSACONNECT,
        FnWsaConnect,
        SOCKET_ERROR,
        (s, addr, len, caller, callee, sqos, gqos)
    )
}

unsafe extern "system" fn my_listen(s: usize, backlog: i32) -> i32 {
    let r = call_real!(R_LISTEN, FnListen, SOCKET_ERROR, (s, backlog));
    crate::log_line(&format!("net listen(sock {s}) -> {r}"));
    r
}

unsafe extern "system" fn my_accept(s: usize, addr: *mut c_void, len: *mut i32) -> usize {
    let r = call_real!(R_ACCEPT, FnAccept, INVALID_SOCKET, (s, addr, len));
    if r != INVALID_SOCKET {
        let n = if len.is_null() { 0 } else { unsafe { *len } };
        crate::log_line(&format!(
            "net accept(sock {s}) -> sock {r} from {}",
            format_addr(unsafe { sockaddr(addr, n) })
        ));
    }
    r
}

unsafe extern "system" fn my_send(s: usize, buf: *mut u8, len: i32, flags: i32) -> i32 {
    let r = call_real!(R_SEND, FnSendRecv, SOCKET_ERROR, (s, buf, len, flags));
    log_traffic("send", &SEND_COUNT, s, r, None);
    r
}

unsafe extern "system" fn my_recv(s: usize, buf: *mut u8, len: i32, flags: i32) -> i32 {
    let r = call_real!(R_RECV, FnSendRecv, SOCKET_ERROR, (s, buf, len, flags));
    if r != SOCKET_ERROR {
        log_traffic("recv", &RECV_COUNT, s, r, None);
    }
    r
}

unsafe extern "system" fn my_sendto(
    s: usize,
    buf: *const u8,
    len: i32,
    flags: i32,
    to: *const c_void,
    tolen: i32,
) -> i32 {
    let sa = unsafe { sockaddr(to, tolen) };
    if !rules::sockaddr_is_loopback(sa) {
        log_blocked("sendto", &format_addr(sa));
        unsafe { WSASetLastError(WSAENETUNREACH) };
        return SOCKET_ERROR;
    }
    let r = call_real!(
        R_SENDTO,
        FnSendTo,
        SOCKET_ERROR,
        (s, buf, len, flags, to, tolen)
    );
    log_traffic("sendto", &SEND_COUNT, s, r, sa);
    r
}

unsafe extern "system" fn my_wsasendto(
    s: usize,
    bufs: LPVOID,
    count: DWORD,
    sent: *mut DWORD,
    flags: DWORD,
    to: *const c_void,
    tolen: i32,
    ov: LPVOID,
    cb: LPVOID,
) -> i32 {
    let sa = unsafe { sockaddr(to, tolen) };
    if !rules::sockaddr_is_loopback(sa) {
        log_blocked("WSASendTo", &format_addr(sa));
        unsafe { WSASetLastError(WSAENETUNREACH) };
        return SOCKET_ERROR;
    }
    let r = call_real!(
        R_WSASENDTO,
        FnWsaSendTo,
        SOCKET_ERROR,
        (s, bufs, count, sent, flags, to, tolen, ov, cb)
    );
    log_traffic("WSASendTo", &SEND_COUNT, s, r, sa);
    r
}

unsafe extern "system" fn my_recvfrom(
    s: usize,
    buf: *mut u8,
    len: i32,
    flags: i32,
    from: *mut c_void,
    fromlen: *mut i32,
) -> i32 {
    let r = call_real!(
        R_RECVFROM,
        FnRecvFrom,
        SOCKET_ERROR,
        (s, buf, len, flags, from, fromlen)
    );
    if r != SOCKET_ERROR {
        let n = if fromlen.is_null() {
            0
        } else {
            unsafe { *fromlen }
        };
        log_traffic("recvfrom", &RECV_COUNT, s, r, unsafe { sockaddr(from, n) });
    }
    r
}

unsafe extern "system" fn my_closesocket(s: usize) -> i32 {
    let i = s % MAX_SOCKETS;
    crate::log_line(&format!(
        "net closesocket(sock {s}) after {} sends / {} receives",
        SEND_COUNT[i].swap(0, Ordering::Relaxed),
        RECV_COUNT[i].swap(0, Ordering::Relaxed)
    ));
    call_real!(R_CLOSESOCKET, FnClose, SOCKET_ERROR, (s))
}

unsafe extern "system" fn my_gethostbyname(name: LPCSTR) -> LPVOID {
    let host = unsafe { win32::from_ansi_ptr(name) };
    if !host.as_deref().is_some_and(rules::is_local_name) {
        log_blocked("DNS gethostbyname", host.as_deref().unwrap_or("(null)"));
        unsafe { WSASetLastError(WSAHOST_NOT_FOUND) };
        return std::ptr::null_mut();
    }
    crate::log_line(&format!(
        "net gethostbyname('{}') - local",
        host.unwrap_or_default()
    ));
    call_real!(
        R_GETHOSTBYNAME,
        FnGetHostByName,
        std::ptr::null_mut(),
        (name)
    )
}

unsafe extern "system" fn my_gethostbyaddr(addr: LPCSTR, len: i32, kind: i32) -> LPVOID {
    let first = if addr.is_null() || len < 1 {
        None
    } else {
        Some(unsafe { *addr })
    };
    if !rules::reverse_lookup_allowed(first, len, kind) {
        log_blocked("DNS gethostbyaddr", "(reverse lookup)");
        unsafe { WSASetLastError(WSAHOST_NOT_FOUND) };
        return std::ptr::null_mut();
    }
    call_real!(
        R_GETHOSTBYADDR,
        FnGetHostByAddr,
        std::ptr::null_mut(),
        (addr, len, kind)
    )
}

unsafe extern "system" fn my_getaddrinfo(
    node: LPCSTR,
    service: LPCSTR,
    hints: LPVOID,
    result: *mut LPVOID,
) -> i32 {
    let host = unsafe { win32::from_ansi_ptr(node) };
    if let Some(h) = host.as_deref()
        && !rules::is_local_name(h)
    {
        log_blocked("DNS getaddrinfo", h);
        return EAI_NONAME;
    }
    let svc = unsafe { win32::from_ansi_ptr(service) }.unwrap_or_default();
    crate::log_line(&format!(
        "net getaddrinfo('{}', '{svc}') - local",
        host.unwrap_or_default()
    ));
    call_real!(
        R_GETADDRINFO,
        FnGetAddrInfo,
        EAI_NONAME,
        (node, service, hints, result)
    )
}

// --- WinHTTP, ICMP, NetBIOS -----------------------------------------------------------------------------------

unsafe extern "system" fn my_winhttpconnect(
    _session: HANDLE,
    server: LPCWSTR,
    _port: u32,
    _reserved: DWORD,
) -> HANDLE {
    let host = unsafe { win32::from_wide_ptr(server) }.unwrap_or_else(|| "(null)".into());
    log_blocked("WinHttpConnect", &host);
    unsafe { SetLastError(ERROR_WINHTTP_CANNOT_CONNECT) };
    std::ptr::null_mut()
}

unsafe extern "system" fn my_winhttpsendrequest(
    _req: HANDLE,
    _headers: LPCWSTR,
    _headers_len: DWORD,
    _optional: LPVOID,
    _optional_len: DWORD,
    _total: DWORD,
    _context: usize,
) -> BOOL {
    log_blocked("WinHttpSendRequest", "");
    unsafe { SetLastError(ERROR_WINHTTP_CANNOT_CONNECT) };
    0
}

unsafe extern "system" fn my_icmpsendecho(
    icmp: HANDLE,
    dest: u32,
    data: LPVOID,
    size: u32,
    options: LPVOID,
    reply: LPVOID,
    reply_size: DWORD,
    timeout: DWORD,
) -> DWORD {
    if !rules::icmp_dest_allowed(dest) {
        let b = dest.to_le_bytes();
        log_blocked(
            "ICMP ping (v1) to",
            &format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]),
        );
        unsafe { SetLastError(ERROR_NETWORK_UNREACHABLE) };
        return 0;
    }
    call_real!(
        R_ICMPSENDECHO,
        FnIcmp1,
        0,
        (icmp, dest, data, size, options, reply, reply_size, timeout)
    )
}

unsafe extern "system" fn my_icmpsendecho2(
    icmp: HANDLE,
    event: HANDLE,
    apc: LPVOID,
    apc_ctx: LPVOID,
    dest: u32,
    data: LPVOID,
    size: u32,
    options: LPVOID,
    reply: LPVOID,
    reply_size: DWORD,
    timeout: DWORD,
) -> DWORD {
    if !rules::icmp_dest_allowed(dest) {
        let b = dest.to_le_bytes();
        log_blocked(
            "ICMP ping to",
            &format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]),
        );
        unsafe { SetLastError(ERROR_NETWORK_UNREACHABLE) };
        return 0;
    }
    call_real!(
        R_ICMPSENDECHO2,
        FnIcmp,
        0,
        (
            icmp, event, apc, apc_ctx, dest, data, size, options, reply, reply_size, timeout
        )
    )
}

/// NCB: command (0), retcode (1), lsn, num, buffer (4), length (8), callname[16] (10).
unsafe extern "system" fn my_netbios(ncb: *mut u8) -> u8 {
    let (cmd, call0) = if ncb.is_null() {
        (0, 0)
    } else {
        unsafe { (*ncb, *ncb.add(10)) }
    };
    if !rules::netbios_local_query(cmd, call0) {
        log_blocked("NetBIOS", &format!("command 0x{:02X}", cmd & 0x7F));
        if !ncb.is_null() {
            unsafe { *ncb.add(1) = NRC_SYSTEM };
        }
        return NRC_SYSTEM;
    }
    call_real!(R_NETBIOS, FnNetbios, NRC_SYSTEM, (ncb))
}

// --- The exe's own lookups -------------------------------------------------------------------------------------

unsafe extern "system" fn my_getprocaddress(module: HMODULE, name: LPCSTR) -> *const c_void {
    let found = call_real!(
        R_GETPROCADDRESS,
        FnGetProc,
        std::ptr::null(),
        (module, name)
    );
    let routed = ROUTES
        .get()
        .map_or(found as usize, |r| rules::route_proc(found as usize, r));
    let what = || {
        if (name as usize) < 0x1_0000 {
            format!("#{}", name as usize)
        } else {
            unsafe { win32::from_ansi_ptr(name) }.unwrap_or_default()
        }
    };
    if routed != found as usize {
        if ROUTED_LOOKUPS.fetch_add(1, Ordering::Relaxed) < 20 {
            crate::log_line(&format!(
                "net: GetProcAddress({}) - routed through the guard",
                what()
            ));
        }
        return routed as *const c_void;
    }
    if !found.is_null() && !module.is_null() {
        let mut path = [0u16; 260];
        let len = unsafe { win32::GetModuleFileNameW(module, path.as_mut_ptr(), 260) } as usize;
        let full = String::from_utf16_lossy(&path[..len.min(260)]);
        let base = full.rsplit(['\\', '/']).next().unwrap_or("");
        if len > 0
            && rules::is_net_module(base)
            && OTHER_LOOKUPS.fetch_add(1, Ordering::Relaxed) < 20
        {
            crate::log_line(&format!(
                "net: GetProcAddress({base}!{}) - a network function the guard does not wrap",
                what()
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn v4(a: [u8; 4]) -> Vec<u8> {
        let mut b = vec![2, 0, 0x1B, 0x58];
        b.extend_from_slice(&a);
        b.extend_from_slice(&[0; 8]);
        b
    }

    #[test]
    fn destinations_loopback_only() {
        assert!(
            sockaddr_is_loopback(None),
            "connected-socket calls: checked at connect"
        );
        assert!(sockaddr_is_loopback(Some(&v4([127, 0, 0, 1]))));
        assert!(sockaddr_is_loopback(Some(&v4([127, 4, 5, 6]))));
        assert!(!sockaddr_is_loopback(Some(&v4([192, 168, 1, 2]))));
        assert!(!sockaddr_is_loopback(Some(&v4([0, 0, 0, 0]))));
        assert!(!sockaddr_is_loopback(Some(&v4([159, 153, 1, 1]))));
        let mut six = vec![23, 0, 0, 0, 0, 0, 0, 0];
        six.extend_from_slice(&[0; 15]);
        six.push(1);
        six.extend_from_slice(&[0; 4]);
        assert!(sockaddr_is_loopback(Some(&six)), "::1");
        six[23] = 2;
        assert!(!sockaddr_is_loopback(Some(&six)));
        six[23] = 1;
        six[8] = 0x20;
        assert!(!sockaddr_is_loopback(Some(&six)), "a global IPv6 address");
        assert!(
            !sockaddr_is_loopback(Some(&[17, 0, 1, 2, 3, 4, 5, 6])),
            "another family"
        );
        assert!(!sockaddr_is_loopback(Some(&[2])), "truncated");
    }

    #[test]
    fn dns_names_as_inet_pton() {
        assert!(is_local_name("localhost"));
        assert!(is_local_name("LocalHost"));
        assert!(is_local_name("127.0.0.1"));
        assert!(is_local_name("127.255.0.9"));
        assert!(
            is_local_name("::1"),
            "HK2: IPv6 loopback literal allowed alongside IPv4 loopback and localhost"
        );
        assert!(!is_local_name("127.1"));
        assert!(!is_local_name("127.0.0.01"));
        assert!(!is_local_name("127.0.0.256"));
        assert!(!is_local_name("bfbc2-pc.fesl.ea.com"));
        assert!(!is_local_name("localhost.ea.com"));
        assert!(!is_local_name(""));
        assert_eq!(parse_ipv4("10.0.0.1"), Some([10, 0, 0, 1]));
    }

    #[test]
    fn reverse_icmp_netbios() {
        assert!(reverse_lookup_allowed(Some(127), 4, 2));
        assert!(!reverse_lookup_allowed(Some(10), 4, 2));
        assert!(!reverse_lookup_allowed(Some(127), 16, 23));
        assert!(!reverse_lookup_allowed(None, 4, 2));
        assert!(icmp_dest_allowed(u32::from_le_bytes([127, 0, 0, 1])));
        assert!(!icmp_dest_allowed(u32::from_le_bytes([8, 8, 8, 8])));
        assert!(netbios_local_query(NCBENUM, 0));
        assert!(
            netbios_local_query(NCBRESET | 0x80, 0),
            "ASYNCH flag stripped"
        );
        assert!(netbios_local_query(NCBASTAT, b'*'));
        assert!(
            !netbios_local_query(NCBASTAT, b'H'),
            "a remote adapter's status"
        );
        assert!(!netbios_local_query(0x10, 0), "NCBCALL");
    }

    #[test]
    fn lookups_route_by_address() {
        let routes = [(0x7000_1000, 0x1000_0010), (0x7000_2000, 0x1000_0020)];
        assert_eq!(route_proc(0x7000_1000, &routes), 0x1000_0010);
        assert_eq!(route_proc(0x7000_2000, &routes), 0x1000_0020);
        assert_eq!(route_proc(0x7000_3000, &routes), 0x7000_3000);
        assert_eq!(route_proc(0, &routes), 0);
        assert!(is_net_module("WS2_32.dll"));
        assert!(is_net_module("wsock32"));
        assert!(is_net_module("IPHLPAPI.DLL"));
        assert!(!is_net_module("ws2_32x.dll"));
        assert!(!is_net_module("kernel32.dll"));
        assert!(log_traffic(1) && log_traffic(6) && !log_traffic(7) && log_traffic(200));
    }

    /// The live check of the address match: WS2_32's ordinal exports resolve to the same address as their names,
    /// so `route_import` catches an import by ordinal (BFBC2Game.exe imports connect as #4, sendto as #20).
    #[test]
    fn ordinal_imports_match_the_guarded_addresses() {
        use crate::win32;
        super::init(true);
        let ws2 = unsafe { win32::LoadLibraryA(c"ws2_32.dll".as_ptr().cast()) };
        assert!(!ws2.is_null());
        for (ord, name) in [
            (4usize, c"connect"),
            (20, c"sendto"),
            (52, c"gethostbyname"),
            (2, c"bind"),
        ] {
            let by_ord = unsafe { win32::GetProcAddress(ws2, ord as *const u8) };
            let by_name = unsafe { win32::GetProcAddress(ws2, name.as_ptr().cast()) };
            assert_eq!(by_ord, by_name, "{name:?}");
            assert!(
                super::route_import(by_ord).is_some(),
                "{name:?} by ordinal #{ord} is routed"
            );
        }
        let k32 = unsafe { win32::LoadLibraryA(c"kernel32.dll".as_ptr().cast()) };
        let sleep = unsafe { win32::GetProcAddress(k32, c"Sleep".as_ptr().cast()) };
        assert!(super::route_import(sleep).is_none());
        // the exe's own lookup of a guarded function returns the wrapper
        let gpa = super::route_import(unsafe {
            win32::GetProcAddress(k32, c"GetProcAddress".as_ptr().cast())
        })
        .expect("GetProcAddress routed");
        let gpa: super::FnGetProc = unsafe { std::mem::transmute(gpa) };
        let looked_up = unsafe { gpa(ws2, c"connect".as_ptr().cast()) } as usize;
        assert_eq!(looked_up, super::my_connect as *const () as usize);
        let looked_up = unsafe { gpa(ws2, 4 as *const u8) } as usize;
        assert_eq!(
            looked_up,
            super::my_connect as *const () as usize,
            "by ordinal"
        );
    }
}
