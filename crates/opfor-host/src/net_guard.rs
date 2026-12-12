//! The offline network guard: the hosted game never talks to anything outside this PC, and never listens on a
//! network interface (so Windows Firewall never asks to "allow public and private networks" for OPFOREngine.exe).
//!
//! A port of OPFOR's `src/dll/net.cpp` (and `net_rules.h`), extended in round NET-01:
//! - `connect` / `sendto` / `WSAConnect` / `WSASendTo` / `WSASendMsg`: loopback only (127.0.0.0/8, `::1`);
//! - DNS (`gethostbyname` / `getaddrinfo` / `GetAddrInfoW` / `gethostbyaddr`): only "localhost" and 127.x literals,
//!   everything else fails without a query being sent;
//! - `bind`: any local address that is not loopback (the wildcard `0.0.0.0` / `::`, or a LAN / public interface's
//!   address) is rewritten to the family's loopback, port kept;
//! - implicit binds: a send or connect on a socket that is not bound yet binds it to loopback first (Windows would
//!   bind it to the wildcard address);
//! - `listen` on a socket bound to a non-loopback address is refused (a socket bound before the guard started);
//! - WinHTTP (`WinHttpConnect` / `WinHttpSendRequest`): always fails;
//! - ICMP echo (`IcmpSendEcho` / `IcmpSendEcho2`): loopback only;
//! - NetBIOS: local adapter queries only (enumerate / reset / local adapter status);
//! - `socket` / `WSASocketA` / `WSASocketW` / `accept` / `send` / `recv` / `recvfrom` / `closesocket` /
//!   `WSAIoctl`'s extension-function lookups: logged, never blocked.
//!
//! **Hooked in place, from process start (NET-01).** The guarded exports of the 32-bit system DLLs all begin with the
//! hot-patch prologue (`mov edi,edi; push ebp; mov ebp,esp`). The guard replaces those five bytes with a jump to its
//! wrapper, so every caller goes through it: BFBC2Game.exe's imports (by ordinal or name), `GetProcAddress` lookups,
//! and every other module in the process, whenever it was loaded. WS2_32's exports are hooked from a TLS callback of
//! OPFOREngine.exe, which the loader runs before the entry point and before any DLL injected at start (RenderDoc's
//! `renderdoc.dll` listens on TCP 0.0.0.0:38920 from its DllMain: the firewall prompt NET-01 found); WinHTTP, ICMP and
//! NetBIOS are hooked at [`init`], before the game's import table is resolved. Each wrapper logs its caller's module.
//!
//! **Matched by resolved address, as a fallback.** A function whose prologue is not the expected one is routed
//! through the game's import table instead: every import's resolved target is compared with the guarded functions'
//! addresses, whatever DLL name or ordinal the import used (BFBC2Game.exe imports WS2_32 by ordinal). The exe's own
//! `GetProcAddress` is routed the same way. `[patches] offline_network_guard = false` in opfor.ini turns the guard off
//! (the in-place hooks are removed; logged loudly).

#![allow(non_snake_case, clippy::too_many_arguments)]

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// The guard's rules (no game memory, no Windows calls).
pub mod rules {
    pub const AF_INET: u16 = 2;
    pub const AF_INET6: u16 = 23;

    /// The first five bytes of every guarded export of the 32-bit system DLLs: `mov edi,edi; push ebp; mov ebp,esp`.
    pub const HOT_PATCH_PROLOGUE: [u8; 5] = [0x8B, 0xFF, 0x55, 0x8B, 0xEC];

    /// The mapped game image (BFBC2Game.exe build 795745 at its native base), inside the host's own image.
    pub const GAME_IMAGE: (usize, usize) = (0x0040_0000, 0x01D1_3000);

    fn v6_addr(b: &[u8]) -> Option<&[u8]> {
        b.get(8..24)
    }

    /// `::1`, or an IPv4-mapped 127.x address (`::ffff:127.x.x.x`).
    fn v6_is_loopback(a: &[u8]) -> bool {
        (a[..15].iter().all(|&x| x == 0) && a[15] == 1)
            || (a[..10].iter().all(|&x| x == 0) && a[10] == 0xFF && a[11] == 0xFF && a[12] == 127)
    }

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

    /// A socket's own (local) address that may listen: loopback, or a family Windows Firewall does not filter.
    #[must_use]
    pub fn local_is_loopback(b: &[u8]) -> bool {
        if b.len() < 2 {
            return true;
        }
        match u16::from_le_bytes([b[0], b[1]]) {
            AF_INET => b.len() >= 8 && b[4] == 127,
            AF_INET6 => v6_addr(b).is_some_and(v6_is_loopback),
            _ => true,
        }
    }

    /// The address a `bind` uses instead of `b` (the caller's `sockaddr`, as long as its length): every local address
    /// that is not loopback (the wildcard, a LAN or public interface's) becomes the family's loopback, port kept.
    /// `None`: bind as asked (already loopback, too short to be valid, or a family the firewall does not see).
    #[must_use]
    pub fn bind_rewrite(b: &[u8]) -> Option<Vec<u8>> {
        if b.len() < 2 {
            return None;
        }
        match u16::from_le_bytes([b[0], b[1]]) {
            AF_INET if b.len() >= 8 && b[4] != 127 => {
                let mut v = b.to_vec();
                v[4..8].copy_from_slice(&[127, 0, 0, 1]);
                Some(v)
            }
            AF_INET6 if b.len() >= 24 && !v6_addr(b).is_some_and(v6_is_loopback) => {
                let mut v = b.to_vec();
                v[4..8].fill(0); // flowinfo
                v[8..24].fill(0);
                v[23] = 1;
                if v.len() >= 28 {
                    v[24..28].fill(0); // a link-local address's scope id
                }
                Some(v)
            }
            _ => None,
        }
    }

    /// The loopback address (any port) an unbound socket of `family` is bound to before a send or connect.
    #[must_use]
    pub fn loopback_any(family: u16) -> Option<Vec<u8>> {
        match family {
            AF_INET => {
                let mut v = vec![0u8; 16];
                v[0..2].copy_from_slice(&AF_INET.to_le_bytes());
                v[4..8].copy_from_slice(&[127, 0, 0, 1]);
                Some(v)
            }
            AF_INET6 => {
                let mut v = vec![0u8; 28];
                v[0..2].copy_from_slice(&AF_INET6.to_le_bytes());
                v[23] = 1;
                Some(v)
            }
            _ => None,
        }
    }

    /// The family of a `sockaddr` (0 when too short).
    #[must_use]
    pub fn family(b: &[u8]) -> u16 {
        if b.len() < 2 {
            0
        } else {
            u16::from_le_bytes([b[0], b[1]])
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

    /// Who called a guarded function: the mapped game, else the module the return address is in.
    #[must_use]
    pub fn caller_label(addr: usize, module: Option<&str>) -> String {
        if addr == 0 {
            "?".into()
        } else if (GAME_IMAGE.0..GAME_IMAGE.1).contains(&addr) {
            format!("BFBC2Game 0x{addr:08X}")
        } else if let Some(m) = module {
            format!("{m} 0x{addr:08X}")
        } else {
            format!("0x{addr:08X}")
        }
    }

    pub const SIO_GET_EXTENSION_FUNCTION_POINTER: u32 = 0xC800_0006;

    /// The name of a WinSock extension function by its GUID (`WSAIoctl`'s lookup), as the GUID's 16 bytes in memory.
    #[must_use]
    pub fn extension_name(guid: &[u8]) -> &'static str {
        const KNOWN: [(&str, u32, u16, u16, [u8; 8]); 6] = [
            (
                "ConnectEx",
                0x25a2_07b9,
                0xddf3,
                0x4660,
                [0x8e, 0xe9, 0x76, 0xe5, 0x8c, 0x74, 0x06, 0x3e],
            ),
            (
                "AcceptEx",
                0xb536_7df1,
                0xcbac,
                0x11cf,
                [0x95, 0xca, 0x00, 0x80, 0x5f, 0x48, 0xa1, 0x92],
            ),
            (
                "WSASendMsg",
                0xa441_e712,
                0x754f,
                0x43ca,
                [0x84, 0xa7, 0x0d, 0xee, 0x44, 0xcf, 0x60, 0x6d],
            ),
            (
                "WSARecvMsg",
                0xf689_d7c8,
                0x6f1f,
                0x436b,
                [0x8a, 0x53, 0xe5, 0x4f, 0xe3, 0x51, 0xc3, 0x22],
            ),
            (
                "GetAcceptExSockaddrs",
                0xb536_7df2,
                0xcbac,
                0x11cf,
                [0x95, 0xca, 0x00, 0x80, 0x5f, 0x48, 0xa1, 0x92],
            ),
            (
                "TransmitFile",
                0xb536_7df0,
                0xcbac,
                0x11cf,
                [0x95, 0xca, 0x00, 0x80, 0x5f, 0x48, 0xa1, 0x92],
            ),
        ];
        if guid.len() < 16 {
            return "?";
        }
        for (name, d1, d2, d3, d4) in KNOWN {
            let mut g = [0u8; 16];
            g[0..4].copy_from_slice(&d1.to_le_bytes());
            g[4..6].copy_from_slice(&d2.to_le_bytes());
            g[6..8].copy_from_slice(&d3.to_le_bytes());
            g[8..16].copy_from_slice(&d4);
            if guid[..16] == g {
                return name;
            }
        }
        "another"
    }

    /// `jmp rel32` at `at` to `to` (5 bytes).
    #[must_use]
    pub fn jmp(at: u32, to: u32) -> [u8; 5] {
        let r = to.wrapping_sub(at.wrapping_add(5)).to_le_bytes();
        [0xE9, r[0], r[1], r[2], r[3]]
    }

    /// The hook stub at `at`: keep the caller's return address in the thread's TLS slot (`fs:[tls_offset]`, when
    /// there is one), then jump to the wrapper. `mov eax,[esp]` (eax is free at a stdcall entry);
    /// `mov fs:[off],eax`; `jmp wrapper`.
    #[must_use]
    pub fn hook_stub(at: u32, wrapper: u32, tls_offset: Option<u32>) -> Vec<u8> {
        let mut v = Vec::with_capacity(14);
        if let Some(off) = tls_offset {
            v.extend_from_slice(&[0x8B, 0x04, 0x24, 0x64, 0xA3]);
            v.extend_from_slice(&off.to_le_bytes());
        }
        let here = at + v.len() as u32;
        v.extend_from_slice(&jmp(here, wrapper));
        v
    }

    /// The trampoline at `at` that calls the real function: its five prologue bytes, then a jump past them.
    #[must_use]
    pub fn trampoline(at: u32, target: u32) -> [u8; 10] {
        let mut t = [0u8; 10];
        t[..5].copy_from_slice(&HOT_PATCH_PROLOGUE);
        t[5..].copy_from_slice(&jmp(at + 5, target + 5));
        t
    }
}

use crate::win32::{self, BOOL, DWORD, HANDLE, HMODULE, LPCSTR, LPCWSTR, LPVOID};

const SOCKET_ERROR: i32 = -1;
const INVALID_SOCKET: usize = usize::MAX;
const WSAEINVAL: i32 = 10022;
const WSAEADDRNOTAVAIL: i32 = 10049;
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
    fn getsockname(s: usize, name: *mut c_void, namelen: *mut i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetLastError(code: DWORD);
    fn GetModuleHandleA(name: LPCSTR) -> HMODULE;
    fn GetModuleHandleExW(flags: DWORD, name: LPCWSTR, module: *mut HMODULE) -> BOOL;
    #[cfg(target_arch = "x86")]
    fn TlsAlloc() -> DWORD;
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static ROUTES: OnceLock<Vec<(usize, usize)>> = OnceLock::new();
static BLOCKED: AtomicU32 = AtomicU32::new(0);
static ROUTED_LOOKUPS: AtomicU32 = AtomicU32::new(0);
static OTHER_LOOKUPS: AtomicU32 = AtomicU32::new(0);
static EXT_LOOKUPS: AtomicU32 = AtomicU32::new(0);
static PATCHED: AtomicU32 = AtomicU32::new(0);
/// Exports hooked from the TLS callback (before the entry point).
static AT_START: AtomicU32 = AtomicU32::new(0);

const MAX_SOCKETS: usize = 4096;
static SEND_COUNT: [AtomicI32; MAX_SOCKETS] = [const { AtomicI32::new(0) }; MAX_SOCKETS];
static RECV_COUNT: [AtomicI32; MAX_SOCKETS] = [const { AtomicI32::new(0) }; MAX_SOCKETS];
/// Sockets known to be bound (the handle, at its slot): the implicit-bind check skips `getsockname` for them.
static BOUND: [AtomicUsize; MAX_SOCKETS] = [const { AtomicUsize::new(0) }; MAX_SOCKETS];

fn slot_of(s: usize) -> usize {
    (s >> 2) % MAX_SOCKETS
}

// The real functions: the trampoline of an export hooked in place, else the export (set at the TLS callback / `init`).
macro_rules! reals {
    ($($n:ident),* $(,)?) => { $( static $n: AtomicUsize = AtomicUsize::new(0); )* };
}
reals!(
    R_SOCKET,
    R_WSASOCKETA,
    R_WSASOCKETW,
    R_BIND,
    R_CONNECT,
    R_WSACONNECT,
    R_LISTEN,
    R_ACCEPT,
    R_SEND,
    R_RECV,
    R_SENDTO,
    R_WSASENDTO,
    R_WSASENDMSG,
    R_EXT_SENDMSG,
    R_RECVFROM,
    R_CLOSESOCKET,
    R_WSAIOCTL,
    R_GETHOSTBYNAME,
    R_GETHOSTBYADDR,
    R_GETADDRINFO,
    R_GETADDRINFOW,
    R_WINHTTPCONNECT,
    R_WINHTTPSENDREQUEST,
    R_ICMPSENDECHO,
    R_ICMPSENDECHO2,
    R_NETBIOS,
    R_GETPROCADDRESS,
);

macro_rules! call_real {
    ($slot:expr, $ty:ty, $fail:expr, ($($a:expr),*)) => {{
        let p = real(&$slot);
        if p == 0 { $fail } else { unsafe { std::mem::transmute::<usize, $ty>(p)($($a),*) } }
    }};
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// hooked at the export (any caller), the import table as the fallback
    InPlace,
    /// the game's import table only (`GetProcAddress`: its caller matters to the real function)
    ImportOnly,
}

struct Guarded {
    dll: &'static str,
    name: &'static str,
    wrapper: usize,
    slot: &'static AtomicUsize,
    how: How,
}

macro_rules! g {
    ($dll:literal, $name:literal, $w:ident, $slot:ident) => {
        Guarded {
            dll: $dll,
            name: $name,
            wrapper: $w as *const () as usize,
            slot: &$slot,
            how: How::InPlace,
        }
    };
}

/// The guarded functions.
fn guarded() -> [Guarded; 26] {
    [
        g!("ws2_32.dll", "socket", my_socket, R_SOCKET),
        g!("ws2_32.dll", "WSASocketA", my_wsasocketa, R_WSASOCKETA),
        g!("ws2_32.dll", "WSASocketW", my_wsasocketw, R_WSASOCKETW),
        g!("ws2_32.dll", "bind", my_bind, R_BIND),
        g!("ws2_32.dll", "connect", my_connect, R_CONNECT),
        g!("ws2_32.dll", "WSAConnect", my_wsaconnect, R_WSACONNECT),
        g!("ws2_32.dll", "listen", my_listen, R_LISTEN),
        g!("ws2_32.dll", "accept", my_accept, R_ACCEPT),
        g!("ws2_32.dll", "send", my_send, R_SEND),
        g!("ws2_32.dll", "recv", my_recv, R_RECV),
        g!("ws2_32.dll", "sendto", my_sendto, R_SENDTO),
        g!("ws2_32.dll", "WSASendTo", my_wsasendto, R_WSASENDTO),
        g!("ws2_32.dll", "WSASendMsg", my_wsasendmsg, R_WSASENDMSG),
        g!("ws2_32.dll", "recvfrom", my_recvfrom, R_RECVFROM),
        g!("ws2_32.dll", "closesocket", my_closesocket, R_CLOSESOCKET),
        g!("ws2_32.dll", "WSAIoctl", my_wsaioctl, R_WSAIOCTL),
        g!(
            "ws2_32.dll",
            "gethostbyname",
            my_gethostbyname,
            R_GETHOSTBYNAME
        ),
        g!(
            "ws2_32.dll",
            "gethostbyaddr",
            my_gethostbyaddr,
            R_GETHOSTBYADDR
        ),
        g!("ws2_32.dll", "getaddrinfo", my_getaddrinfo, R_GETADDRINFO),
        g!(
            "ws2_32.dll",
            "GetAddrInfoW",
            my_getaddrinfow,
            R_GETADDRINFOW
        ),
        g!(
            "winhttp.dll",
            "WinHttpConnect",
            my_winhttpconnect,
            R_WINHTTPCONNECT
        ),
        g!(
            "winhttp.dll",
            "WinHttpSendRequest",
            my_winhttpsendrequest,
            R_WINHTTPSENDREQUEST
        ),
        g!(
            "iphlpapi.dll",
            "IcmpSendEcho",
            my_icmpsendecho,
            R_ICMPSENDECHO
        ),
        g!(
            "iphlpapi.dll",
            "IcmpSendEcho2",
            my_icmpsendecho2,
            R_ICMPSENDECHO2
        ),
        g!("netapi32.dll", "Netbios", my_netbios, R_NETBIOS),
        Guarded {
            how: How::ImportOnly,
            ..g!(
                "kernel32.dll",
                "GetProcAddress",
                my_getprocaddress,
                R_GETPROCADDRESS
            )
        },
    ]
}

fn real(slot: &AtomicUsize) -> usize {
    slot.load(Ordering::Acquire)
}

// --- Log lines from before the logger ---------------------------------------------------------------------------

static EARLY: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A log line: to the host log, or kept until [`init`] when the call came before the logger was set up.
fn note(line: String) {
    if crate::logger_ready() {
        crate::log_line(&line);
    } else if let Ok(mut v) = EARLY.lock()
        && v.len() < 256
    {
        v.push(line);
    }
}

// --- Hooks in place (32-bit) --------------------------------------------------------------------------------------

struct Hook {
    target: usize,
    slot: &'static AtomicUsize,
}

static HOOKS: Mutex<Vec<Hook>> = Mutex::new(Vec::new());
static STUB_PAGE: AtomicUsize = AtomicUsize::new(0);
static STUB_NEXT: AtomicUsize = AtomicUsize::new(0);
/// The caller's return address: `fs:[CALLER_TLS]` (the thread's TLS slot the stubs write), 0 = none.
static CALLER_TLS: AtomicU32 = AtomicU32::new(0);
const STUB_SIZE: usize = 32;
const MAX_HOOKS: usize = 4096 / STUB_SIZE;

fn hooked_in_place(target: usize) -> bool {
    target != 0
        && HOOKS
            .lock()
            .map(|h| h.iter().any(|k| k.target == target))
            .unwrap_or(false)
}

#[cfg(target_arch = "x86")]
unsafe fn write_protected(addr: usize, bytes: &[u8], prot_after: Option<DWORD>) -> bool {
    let mut old: DWORD = 0;
    let p = addr as *mut c_void;
    if unsafe { win32::VirtualProtect(p, bytes.len(), win32::PAGE_EXECUTE_READWRITE, &mut old) }
        == 0
    {
        return false;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), addr as *mut u8, bytes.len());
        let mut dummy: DWORD = 0;
        win32::VirtualProtect(p, bytes.len(), prot_after.unwrap_or(old), &mut dummy);
        win32::FlushInstructionCache(win32::GetCurrentProcess(), p, bytes.len());
    }
    true
}

/// Hook the export at `target` in place: its five prologue bytes become a jump to a stub (caller kept, then the
/// wrapper), and `slot` gets the trampoline that runs the real function.
#[cfg(target_arch = "x86")]
unsafe fn hook_in_place(
    target: usize,
    wrapper: usize,
    slot: &'static AtomicUsize,
) -> Result<(), &'static str> {
    let mut hooks = HOOKS.lock().map_err(|_| "lock")?;
    if hooks.iter().any(|k| k.target == target) {
        return Ok(());
    }
    if unsafe { std::slice::from_raw_parts(target as *const u8, 5) } != rules::HOT_PATCH_PROLOGUE {
        return Err("not the hot-patch prologue");
    }
    let mut page = STUB_PAGE.load(Ordering::Acquire);
    if page == 0 {
        page = unsafe {
            win32::VirtualAlloc(
                std::ptr::null_mut(),
                4096,
                win32::MEM_COMMIT | win32::MEM_RESERVE,
                win32::PAGE_EXECUTE_READ,
            )
        } as usize;
        if page == 0 {
            return Err("no stub page");
        }
        STUB_PAGE.store(page, Ordering::Release);
        let idx = unsafe { TlsAlloc() };
        // the TEB's TlsSlots (64 of them) are at fs:[0xE10]
        if idx < 64 {
            CALLER_TLS.store(0xE10 + 4 * idx, Ordering::Release);
        }
    }
    let n = STUB_NEXT.load(Ordering::Acquire);
    if n >= MAX_HOOKS {
        return Err("stub page full");
    }
    let at = page + n * STUB_SIZE;
    let tls = CALLER_TLS.load(Ordering::Acquire);
    let mut entry = rules::hook_stub(at as u32, wrapper as u32, (tls != 0).then_some(tls));
    entry.resize(16, 0xCC);
    entry.extend_from_slice(&rules::trampoline((at + 16) as u32, target as u32));
    if !unsafe { write_protected(at, &entry, Some(win32::PAGE_EXECUTE_READ)) } {
        return Err("stub page not writable");
    }
    STUB_NEXT.store(n + 1, Ordering::Release);
    slot.store(at + 16, Ordering::Release);
    if !unsafe { write_protected(target, &rules::jmp(target as u32, at as u32), None) } {
        slot.store(target, Ordering::Release);
        return Err("export not writable");
    }
    hooks.push(Hook { target, slot });
    Ok(())
}

/// 64-bit builds (the workspace's tests): no hooks in place, the import table only.
#[cfg(not(target_arch = "x86"))]
unsafe fn hook_in_place(
    _target: usize,
    _wrapper: usize,
    _slot: &'static AtomicUsize,
) -> Result<(), &'static str> {
    Err("32-bit only")
}

/// Put the hooked exports back (`offline_network_guard = false`).
fn unhook_all() -> usize {
    let Ok(mut hooks) = HOOKS.lock() else {
        return 0;
    };
    let n = hooks.len();
    for h in hooks.drain(..) {
        #[cfg(target_arch = "x86")]
        unsafe {
            write_protected(h.target, &rules::HOT_PATCH_PROLOGUE, None);
        }
        h.slot.store(h.target, Ordering::Release);
    }
    n
}

/// Hook (or, failing that, prepare to route) every guarded function in a loaded DLL. `load`: load the DLLs not
/// loaded yet (at `init`; the TLS callback only takes what is loaded: WS2_32, the host's own import).
/// `routes`: where the import-table routes go (None at the TLS callback, which leaves them to `init`).
fn install(load: bool, mut routes: Option<&mut Vec<(usize, usize)>>) -> (usize, Vec<String>) {
    let mut in_place = 0;
    let mut failed = Vec::new();
    for g in guarded() {
        let cdll = std::ffi::CString::new(g.dll).unwrap_or_default();
        let cname = std::ffi::CString::new(g.name).unwrap_or_default();
        let mut h = unsafe { GetModuleHandleA(cdll.as_ptr().cast()) };
        if h.is_null() && load {
            h = unsafe { win32::LoadLibraryA(cdll.as_ptr().cast()) };
        }
        if h.is_null() {
            continue;
        }
        let target = unsafe { win32::GetProcAddress(h, cname.as_ptr().cast()) } as usize;
        if target == 0 {
            continue;
        }
        if g.how == How::InPlace {
            match unsafe { hook_in_place(target, g.wrapper, g.slot) } {
                Ok(()) => {
                    in_place += 1;
                    continue;
                }
                Err(e) => failed.push(format!("{}!{} ({e})", g.dll, g.name)),
            }
        }
        if let Some(r) = routes.as_deref_mut() {
            if g.slot.load(Ordering::Acquire) == 0 {
                g.slot.store(target, Ordering::Release);
            }
            r.push((target, g.wrapper));
        }
    }
    (in_place, failed)
}

/// The TLS callback: hook WS2_32 before anything in the process can make a socket (the loader runs it before the
/// entry point, and before a DLL injected into a suspended process runs its DllMain).
#[cfg(all(target_arch = "x86", not(test)))]
unsafe extern "system" fn at_process_start(_module: *mut c_void, reason: u32, _r: *mut c_void) {
    const DLL_PROCESS_ATTACH: u32 = 1;
    if reason == DLL_PROCESS_ATTACH && AT_START.load(Ordering::Acquire) == 0 {
        let (n, failed) = install(false, None);
        AT_START.store(n as u32, Ordering::Release);
        for f in failed {
            note(format!(
                "network guard: {f} not hooked in place at process start"
            ));
        }
    }
}

#[cfg(all(target_arch = "x86", not(test)))]
#[unsafe(link_section = ".CRT$XLB")]
#[used]
static NET_GUARD_TLS_CALLBACK: unsafe extern "system" fn(*mut c_void, u32, *mut c_void) =
    at_process_start;

/// Finish the guard before the import table is resolved: hook the rest in place (loading WinHTTP, IPHLPAPI and
/// NETAPI32, which the exe imports anyway) and build the route table for anything that could not be hooked.
/// `enabled`: opfor.ini's `[patches] offline_network_guard`.
pub fn init(enabled: bool) {
    let mut routes = Vec::new();
    let mut lines = Vec::new();
    if enabled {
        let (_, failed) = install(true, Some(&mut routes));
        let total = HOOKS.lock().map(|h| h.len()).unwrap_or(0);
        let at_start = AT_START.load(Ordering::Acquire) as usize;
        lines.push(format!(
            "network guard: loopback only - {total} functions hooked in place ({at_start} at process start, {} at init), {} by import routing",
            total.saturating_sub(at_start),
            routes.len()
        ));
        lines.extend(
            failed
                .into_iter()
                .map(|f| format!("network guard: {f} not hooked in place: import routing")),
        );
    } else {
        let n = unhook_all();
        lines.push(format!(
            "network guard: OFF ([patches] offline_network_guard = false) - {n} hooks removed; the game may reach the network"
        ));
    }
    ENABLED.store(enabled, Ordering::Release);
    let _ = ROUTES.set(routes);
    for l in lines {
        note(l);
    }
    let early = EARLY
        .lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default();
    for l in early {
        note(format!("{l}  [before the log]"));
    }
}

/// The wrapper for an import whose resolved target is a guarded function not hooked in place (any DLL name, by
/// name or by ordinal).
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

// --- Call bookkeeping ------------------------------------------------------------------------------------------

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Apply the rules once per call from outside: `outer` for the outermost guarded call on this thread, `nested` for a
/// guarded function another one calls (WS2_32's `socket` calls `WSASocketW`, ...), which runs as is.
fn once<R>(outer: impl FnOnce() -> R, nested: impl FnOnce() -> R) -> R {
    let d = DEPTH.with(|c| {
        let v = c.get();
        c.set(v + 1);
        v
    });
    let r = if d == 0 { outer() } else { nested() };
    DEPTH.with(|c| c.set(d));
    r
}

/// The return address the hook stub kept for this call (0 when unknown), cleared.
fn take_caller() -> usize {
    #[cfg(target_arch = "x86")]
    {
        let off = CALLER_TLS.load(Ordering::Relaxed);
        if off == 0 {
            return 0;
        }
        let v: usize;
        unsafe {
            core::arch::asm!(
                "mov {v}, dword ptr fs:[{o}]",
                "mov dword ptr fs:[{o}], 0",
                v = out(reg) v,
                o = in(reg) off,
                options(nostack, preserves_flags)
            );
        }
        v
    }
    #[cfg(not(target_arch = "x86"))]
    0
}

fn caller_name(addr: usize) -> String {
    const FROM_ADDRESS: DWORD = 0x4;
    const UNCHANGED_REFCOUNT: DWORD = 0x2;
    if addr == 0 || (rules::GAME_IMAGE.0..rules::GAME_IMAGE.1).contains(&addr) {
        return rules::caller_label(addr, None);
    }
    let mut h: HMODULE = std::ptr::null_mut();
    let ok =
        unsafe { GetModuleHandleExW(FROM_ADDRESS | UNCHANGED_REFCOUNT, addr as LPCWSTR, &mut h) };
    let name = (ok != 0).then(|| module_base_name(h)).flatten();
    rules::caller_label(addr, name.as_deref())
}

fn module_base_name(h: HMODULE) -> Option<String> {
    let mut path = [0u16; 260];
    let len = unsafe { win32::GetModuleFileNameW(h, path.as_mut_ptr(), 260) } as usize;
    if len == 0 {
        return None;
    }
    let full = String::from_utf16_lossy(&path[..len.min(260)]);
    full.rsplit(['\\', '/']).next().map(str::to_string)
}

fn log_blocked(what: &str, detail: &str, caller: usize) {
    let n = BLOCKED.fetch_add(1, Ordering::Relaxed) + 1;
    note(format!(
        "net BLOCKED {what} {detail} by {}  [blocked #{n}]",
        caller_name(caller)
    ));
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
        Some(b) if b.len() >= 8 && rules::family(b) == rules::AF_INET => {
            format!(
                "{}.{}.{}.{}:{}",
                b[4],
                b[5],
                b[6],
                b[7],
                u16::from_be_bytes([b[2], b[3]])
            )
        }
        Some(b) if b.len() >= 24 && rules::family(b) == rules::AF_INET6 => {
            let groups: Vec<String> = b[8..24]
                .chunks(2)
                .map(|c| format!("{:x}", u16::from_be_bytes([c[0], c[1]])))
                .collect();
            format!(
                "[{}]:{}",
                groups.join(":"),
                u16::from_be_bytes([b[2], b[3]])
            )
        }
        Some(b) if b.len() >= 2 => format!("family {}", rules::family(b)),
        Some(_) => "family ?".into(),
    }
}

/// The socket's own address (None when it is not bound, with WSA error WSAEINVAL, or on another error).
unsafe fn local_addr(s: usize) -> Result<Vec<u8>, i32> {
    let mut buf = [0u8; 128];
    let mut n: i32 = 128;
    if unsafe { getsockname(s, buf.as_mut_ptr().cast(), &mut n) } == 0 {
        Ok(buf[..(n.clamp(0, 128) as usize)].to_vec())
    } else {
        Err(unsafe { WSAGetLastError() })
    }
}

/// Before a send or connect that names a destination: a socket that is not bound yet is bound to loopback (Windows
/// would bind it to the wildcard address of `family`).
unsafe fn ensure_bound(s: usize, family: u16, why: &str, caller: usize) {
    let i = slot_of(s);
    if BOUND[i].load(Ordering::Relaxed) == s {
        return;
    }
    let err = unsafe { WSAGetLastError() };
    match unsafe { local_addr(s) } {
        Ok(local) => {
            BOUND[i].store(s, Ordering::Relaxed);
            if !rules::local_is_loopback(&local) {
                note(format!(
                    "net: sock {s} was bound to {} before the guard saw it ({why} by {})",
                    format_addr(Some(&local)),
                    caller_name(caller)
                ));
            }
        }
        Err(WSAEINVAL) => {
            if let Some(lb) = rules::loopback_any(family) {
                let r = call_real!(
                    R_BIND,
                    FnAddr,
                    SOCKET_ERROR,
                    (s, lb.as_ptr().cast(), lb.len() as i32)
                );
                if r == 0 {
                    BOUND[i].store(s, Ordering::Relaxed);
                }
                note(format!(
                    "net implicit bind of sock {s} to {} before {why} -> {r} by {}",
                    format_addr(Some(&lb)),
                    caller_name(caller)
                ));
            }
        }
        Err(_) => {}
    }
    unsafe { WSASetLastError(err) };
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
        note(format!(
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
type FnWsaSocket = unsafe extern "system" fn(i32, i32, i32, LPVOID, u32, DWORD) -> usize;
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
type FnWsaSendMsg =
    unsafe extern "system" fn(usize, *const WsaMsg, DWORD, *mut DWORD, LPVOID, LPVOID) -> i32;
type FnRecvFrom = unsafe extern "system" fn(usize, *mut u8, i32, i32, *mut c_void, *mut i32) -> i32;
type FnClose = unsafe extern "system" fn(usize) -> i32;
type FnWsaIoctl = unsafe extern "system" fn(
    usize,
    DWORD,
    LPVOID,
    DWORD,
    LPVOID,
    DWORD,
    *mut DWORD,
    LPVOID,
    LPVOID,
) -> i32;
type FnGetHostByName = unsafe extern "system" fn(LPCSTR) -> LPVOID;
type FnGetHostByAddr = unsafe extern "system" fn(LPCSTR, i32, i32) -> LPVOID;
type FnGetAddrInfo = unsafe extern "system" fn(LPCSTR, LPCSTR, LPVOID, *mut LPVOID) -> i32;
type FnGetAddrInfoW = unsafe extern "system" fn(LPCWSTR, LPCWSTR, LPVOID, *mut LPVOID) -> i32;
type FnIcmp1 =
    unsafe extern "system" fn(HANDLE, u32, LPVOID, u32, LPVOID, LPVOID, DWORD, DWORD) -> DWORD;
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

/// `WSAMSG`'s head: the destination and its length.
#[repr(C)]
struct WsaMsg {
    name: *const c_void,
    namelen: i32,
}

unsafe extern "system" fn my_socket(af: i32, kind: i32, proto: i32) -> usize {
    let caller = take_caller();
    let call = || call_real!(R_SOCKET, FnSocket, INVALID_SOCKET, (af, kind, proto));
    once(
        || {
            let s = call();
            note(format!(
                "net socket({}, af {af}) -> {s} by {}",
                sock_type(kind),
                caller_name(caller)
            ));
            s
        },
        call,
    )
}

unsafe fn wsasocket(
    which: &str,
    slot: &AtomicUsize,
    af: i32,
    kind: i32,
    proto: i32,
    info: LPVOID,
    group: u32,
    flags: DWORD,
) -> usize {
    let caller = take_caller();
    let call = || {
        call_real!(
            *slot,
            FnWsaSocket,
            INVALID_SOCKET,
            (af, kind, proto, info, group, flags)
        )
    };
    once(
        || {
            let s = call();
            note(format!(
                "net {which}({}, af {af}) -> {s} by {}",
                sock_type(kind),
                caller_name(caller)
            ));
            s
        },
        call,
    )
}

unsafe extern "system" fn my_wsasocketa(
    af: i32,
    kind: i32,
    proto: i32,
    info: LPVOID,
    group: u32,
    flags: DWORD,
) -> usize {
    unsafe {
        wsasocket(
            "WSASocketA",
            &R_WSASOCKETA,
            af,
            kind,
            proto,
            info,
            group,
            flags,
        )
    }
}

unsafe extern "system" fn my_wsasocketw(
    af: i32,
    kind: i32,
    proto: i32,
    info: LPVOID,
    group: u32,
    flags: DWORD,
) -> usize {
    unsafe {
        wsasocket(
            "WSASocketW",
            &R_WSASOCKETW,
            af,
            kind,
            proto,
            info,
            group,
            flags,
        )
    }
}

unsafe extern "system" fn my_bind(s: usize, addr: *const c_void, len: i32) -> i32 {
    let caller = take_caller();
    once(
        || {
            let asked: Option<Vec<u8>> = (!addr.is_null()).then(|| {
                let n = len.clamp(0, 128) as usize;
                unsafe { std::slice::from_raw_parts(addr.cast::<u8>(), n) }.to_vec()
            });
            let rewritten = asked.as_deref().and_then(rules::bind_rewrite);
            let (p, n) = match &rewritten {
                Some(v) => (v.as_ptr().cast::<c_void>(), v.len() as i32),
                None => (addr, len),
            };
            let r = call_real!(R_BIND, FnAddr, SOCKET_ERROR, (s, p, n));
            let err = if r != 0 {
                unsafe { WSAGetLastError() }
            } else {
                BOUND[slot_of(s)].store(s, Ordering::Relaxed);
                0
            };
            let what = match &rewritten {
                Some(v) => format!(
                    "{} -> {} (loopback only)",
                    format_addr(asked.as_deref()),
                    format_addr(Some(v))
                ),
                None => format_addr(asked.as_deref()),
            };
            note(format!(
                "net bind(sock {s}, {what}) -> {r} (WSA {err}) by {}",
                caller_name(caller)
            ));
            if r != 0 {
                unsafe { WSASetLastError(err) };
            }
            r
        },
        || call_real!(R_BIND, FnAddr, SOCKET_ERROR, (s, addr, len)),
    )
}

/// `connect` and `WSAConnect`: loopback destinations only; an unbound socket is bound to loopback first.
unsafe fn checked_connect(
    what: &str,
    s: usize,
    addr: *const c_void,
    len: i32,
    caller: usize,
    call: impl FnOnce() -> i32,
) -> i32 {
    let sa = unsafe { sockaddr(addr, len) };
    if !rules::sockaddr_is_loopback(sa) {
        log_blocked(&format!("{what} to"), &format_addr(sa), caller);
        unsafe { WSASetLastError(WSAENETUNREACH) };
        return SOCKET_ERROR;
    }
    if let Some(b) = sa {
        unsafe { ensure_bound(s, rules::family(b), what, caller) };
    }
    let r = call();
    let err = if r != 0 {
        unsafe { WSAGetLastError() }
    } else {
        0
    };
    note(format!(
        "net {what}(sock {s}, {}) -> {r} (WSA {err}) by {}",
        format_addr(sa),
        caller_name(caller)
    ));
    if r != 0 {
        unsafe { WSASetLastError(err) };
    }
    r
}

unsafe extern "system" fn my_connect(s: usize, addr: *const c_void, len: i32) -> i32 {
    let caller = take_caller();
    let call = || call_real!(R_CONNECT, FnAddr, SOCKET_ERROR, (s, addr, len));
    once(
        || unsafe { checked_connect("connect", s, addr, len, caller, call) },
        call,
    )
}

unsafe extern "system" fn my_wsaconnect(
    s: usize,
    addr: *const c_void,
    len: i32,
    caller_data: LPVOID,
    callee_data: LPVOID,
    sqos: LPVOID,
    gqos: LPVOID,
) -> i32 {
    let caller = take_caller();
    let call = || {
        call_real!(
            R_WSACONNECT,
            FnWsaConnect,
            SOCKET_ERROR,
            (s, addr, len, caller_data, callee_data, sqos, gqos)
        )
    };
    once(
        || unsafe { checked_connect("WSAConnect", s, addr, len, caller, call) },
        call,
    )
}

unsafe extern "system" fn my_listen(s: usize, backlog: i32) -> i32 {
    let caller = take_caller();
    let call = || call_real!(R_LISTEN, FnListen, SOCKET_ERROR, (s, backlog));
    once(
        || {
            let local = unsafe { local_addr(s) }.ok();
            if let Some(l) = &local
                && !rules::local_is_loopback(l)
            {
                // bound before the guard saw it (a socket made before the hooks): never listen on the network
                log_blocked("listen on", &format_addr(Some(l)), caller);
                unsafe { WSASetLastError(WSAEADDRNOTAVAIL) };
                return SOCKET_ERROR;
            }
            let r = call();
            note(format!(
                "net listen(sock {s}, {}) -> {r} by {}",
                format_addr(local.as_deref()),
                caller_name(caller)
            ));
            r
        },
        call,
    )
}

unsafe extern "system" fn my_accept(s: usize, addr: *mut c_void, len: *mut i32) -> usize {
    let _ = take_caller();
    let r = call_real!(R_ACCEPT, FnAccept, INVALID_SOCKET, (s, addr, len));
    if r != INVALID_SOCKET && DEPTH.with(Cell::get) == 0 {
        let n = if len.is_null() { 0 } else { unsafe { *len } };
        note(format!(
            "net accept(sock {s}) -> sock {r} from {}",
            format_addr(unsafe { sockaddr(addr, n) })
        ));
    }
    r
}

unsafe extern "system" fn my_send(s: usize, buf: *mut u8, len: i32, flags: i32) -> i32 {
    let _ = take_caller();
    let r = call_real!(R_SEND, FnSendRecv, SOCKET_ERROR, (s, buf, len, flags));
    if DEPTH.with(Cell::get) == 0 {
        log_traffic("send", &SEND_COUNT, s, r, None);
    }
    r
}

unsafe extern "system" fn my_recv(s: usize, buf: *mut u8, len: i32, flags: i32) -> i32 {
    let _ = take_caller();
    let r = call_real!(R_RECV, FnSendRecv, SOCKET_ERROR, (s, buf, len, flags));
    if r != SOCKET_ERROR && DEPTH.with(Cell::get) == 0 {
        log_traffic("recv", &RECV_COUNT, s, r, None);
    }
    r
}

/// The destination check of the datagram sends: loopback only; an unbound socket is bound to loopback first.
/// `Err` when blocked (WSA error set).
unsafe fn check_send_to(
    what: &str,
    s: usize,
    to: *const c_void,
    tolen: i32,
    caller: usize,
) -> Result<Option<&'static [u8]>, ()> {
    let sa = unsafe { sockaddr(to, tolen) };
    if !rules::sockaddr_is_loopback(sa) {
        log_blocked(what, &format_addr(sa), caller);
        unsafe { WSASetLastError(WSAENETUNREACH) };
        return Err(());
    }
    if let Some(b) = sa {
        unsafe { ensure_bound(s, rules::family(b), what, caller) };
    }
    Ok(sa)
}

unsafe extern "system" fn my_sendto(
    s: usize,
    buf: *const u8,
    len: i32,
    flags: i32,
    to: *const c_void,
    tolen: i32,
) -> i32 {
    let caller = take_caller();
    let call = || {
        call_real!(
            R_SENDTO,
            FnSendTo,
            SOCKET_ERROR,
            (s, buf, len, flags, to, tolen)
        )
    };
    once(
        || match unsafe { check_send_to("sendto", s, to, tolen, caller) } {
            Err(()) => SOCKET_ERROR,
            Ok(sa) => {
                let r = call();
                log_traffic("sendto", &SEND_COUNT, s, r, sa);
                r
            }
        },
        call,
    )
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
    let caller = take_caller();
    let call = || {
        call_real!(
            R_WSASENDTO,
            FnWsaSendTo,
            SOCKET_ERROR,
            (s, bufs, count, sent, flags, to, tolen, ov, cb)
        )
    };
    once(
        || match unsafe { check_send_to("WSASendTo", s, to, tolen, caller) } {
            Err(()) => SOCKET_ERROR,
            Ok(sa) => {
                let r = call();
                log_traffic("WSASendTo", &SEND_COUNT, s, r, sa);
                r
            }
        },
        call,
    )
}

unsafe fn wsasendmsg(
    slot: &AtomicUsize,
    s: usize,
    msg: *const WsaMsg,
    flags: DWORD,
    sent: *mut DWORD,
    ov: LPVOID,
    cb: LPVOID,
    caller: usize,
) -> i32 {
    let call = || {
        call_real!(
            *slot,
            FnWsaSendMsg,
            SOCKET_ERROR,
            (s, msg, flags, sent, ov, cb)
        )
    };
    once(
        || {
            let (to, tolen) = if msg.is_null() {
                (std::ptr::null(), 0)
            } else {
                unsafe { ((*msg).name, (*msg).namelen) }
            };
            match unsafe { check_send_to("WSASendMsg", s, to, tolen, caller) } {
                Err(()) => SOCKET_ERROR,
                Ok(sa) => {
                    let r = call();
                    log_traffic("WSASendMsg", &SEND_COUNT, s, r, sa);
                    r
                }
            }
        },
        call,
    )
}

unsafe extern "system" fn my_wsasendmsg(
    s: usize,
    msg: *const WsaMsg,
    flags: DWORD,
    sent: *mut DWORD,
    ov: LPVOID,
    cb: LPVOID,
) -> i32 {
    let caller = take_caller();
    unsafe { wsasendmsg(&R_WSASENDMSG, s, msg, flags, sent, ov, cb, caller) }
}

/// WSASendMsg as `WSAIoctl`'s extension lookup gives it (the provider's own function, not the export).
unsafe extern "system" fn my_ext_wsasendmsg(
    s: usize,
    msg: *const WsaMsg,
    flags: DWORD,
    sent: *mut DWORD,
    ov: LPVOID,
    cb: LPVOID,
) -> i32 {
    unsafe { wsasendmsg(&R_EXT_SENDMSG, s, msg, flags, sent, ov, cb, 0) }
}

unsafe extern "system" fn my_recvfrom(
    s: usize,
    buf: *mut u8,
    len: i32,
    flags: i32,
    from: *mut c_void,
    fromlen: *mut i32,
) -> i32 {
    let _ = take_caller();
    let r = call_real!(
        R_RECVFROM,
        FnRecvFrom,
        SOCKET_ERROR,
        (s, buf, len, flags, from, fromlen)
    );
    if r != SOCKET_ERROR && DEPTH.with(Cell::get) == 0 {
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
    let _ = take_caller();
    let i = s % MAX_SOCKETS;
    let _ = BOUND[slot_of(s)].compare_exchange(s, 0, Ordering::Relaxed, Ordering::Relaxed);
    let (sends, recvs) = (
        SEND_COUNT[i].swap(0, Ordering::Relaxed),
        RECV_COUNT[i].swap(0, Ordering::Relaxed),
    );
    if DEPTH.with(Cell::get) == 0 {
        note(format!(
            "net closesocket(sock {s}) after {sends} sends / {recvs} receives"
        ));
    }
    call_real!(R_CLOSESOCKET, FnClose, SOCKET_ERROR, (s))
}

unsafe extern "system" fn my_wsaioctl(
    s: usize,
    code: DWORD,
    inbuf: LPVOID,
    inlen: DWORD,
    outbuf: LPVOID,
    outlen: DWORD,
    returned: *mut DWORD,
    ov: LPVOID,
    cb: LPVOID,
) -> i32 {
    let caller = take_caller();
    let r = call_real!(
        R_WSAIOCTL,
        FnWsaIoctl,
        SOCKET_ERROR,
        (s, code, inbuf, inlen, outbuf, outlen, returned, ov, cb)
    );
    if r == 0
        && code == rules::SIO_GET_EXTENSION_FUNCTION_POINTER
        && !inbuf.is_null()
        && inlen >= 16
        && !outbuf.is_null()
        && outlen >= 4
    {
        let guid = unsafe { std::slice::from_raw_parts(inbuf.cast::<u8>(), 16) };
        let name = rules::extension_name(guid);
        if name == "WSASendMsg" {
            // a send that names its destination: wrapped like the export (the first provider's function)
            let f = unsafe { *(outbuf as *const usize) };
            let wrapped = R_EXT_SENDMSG
                .compare_exchange(0, f, Ordering::AcqRel, Ordering::Acquire)
                .map_or_else(|cur| cur == f, |_| true);
            if wrapped {
                unsafe { *(outbuf as *mut usize) = my_ext_wsasendmsg as *const () as usize };
            }
        }
        if EXT_LOOKUPS.fetch_add(1, Ordering::Relaxed) < 20 {
            note(format!(
                "net WSAIoctl(sock {s}): extension function {name} looked up by {}",
                caller_name(caller)
            ));
        }
    }
    r
}

unsafe extern "system" fn my_gethostbyname(name: LPCSTR) -> LPVOID {
    let caller = take_caller();
    let call = || {
        call_real!(
            R_GETHOSTBYNAME,
            FnGetHostByName,
            std::ptr::null_mut(),
            (name)
        )
    };
    once(
        || {
            let host = unsafe { win32::from_ansi_ptr(name) };
            if !host.as_deref().is_some_and(rules::is_local_name) {
                log_blocked(
                    "DNS gethostbyname",
                    host.as_deref().unwrap_or("(null)"),
                    caller,
                );
                unsafe { WSASetLastError(WSAHOST_NOT_FOUND) };
                return std::ptr::null_mut();
            }
            note(format!(
                "net gethostbyname('{}') - local",
                host.unwrap_or_default()
            ));
            call()
        },
        call,
    )
}

unsafe extern "system" fn my_gethostbyaddr(addr: LPCSTR, len: i32, kind: i32) -> LPVOID {
    let caller = take_caller();
    let call = || {
        call_real!(
            R_GETHOSTBYADDR,
            FnGetHostByAddr,
            std::ptr::null_mut(),
            (addr, len, kind)
        )
    };
    once(
        || {
            let first = if addr.is_null() || len < 1 {
                None
            } else {
                Some(unsafe { *addr })
            };
            if !rules::reverse_lookup_allowed(first, len, kind) {
                log_blocked("DNS gethostbyaddr", "(reverse lookup)", caller);
                unsafe { WSASetLastError(WSAHOST_NOT_FOUND) };
                return std::ptr::null_mut();
            }
            call()
        },
        call,
    )
}

unsafe extern "system" fn my_getaddrinfo(
    node: LPCSTR,
    service: LPCSTR,
    hints: LPVOID,
    result: *mut LPVOID,
) -> i32 {
    let caller = take_caller();
    let call = || {
        call_real!(
            R_GETADDRINFO,
            FnGetAddrInfo,
            EAI_NONAME,
            (node, service, hints, result)
        )
    };
    once(
        || {
            let host = unsafe { win32::from_ansi_ptr(node) };
            if let Some(h) = host.as_deref()
                && !rules::is_local_name(h)
            {
                log_blocked("DNS getaddrinfo", h, caller);
                unsafe { WSASetLastError(EAI_NONAME) };
                return EAI_NONAME;
            }
            let svc = unsafe { win32::from_ansi_ptr(service) }.unwrap_or_default();
            note(format!(
                "net getaddrinfo('{}', '{svc}') - local",
                host.unwrap_or_default()
            ));
            call()
        },
        call,
    )
}

unsafe extern "system" fn my_getaddrinfow(
    node: LPCWSTR,
    service: LPCWSTR,
    hints: LPVOID,
    result: *mut LPVOID,
) -> i32 {
    let caller = take_caller();
    let call = || {
        call_real!(
            R_GETADDRINFOW,
            FnGetAddrInfoW,
            EAI_NONAME,
            (node, service, hints, result)
        )
    };
    once(
        || {
            let host = unsafe { win32::from_wide_ptr(node) };
            if let Some(h) = host.as_deref()
                && !rules::is_local_name(h)
            {
                log_blocked("DNS GetAddrInfoW", h, caller);
                unsafe { WSASetLastError(EAI_NONAME) };
                return EAI_NONAME;
            }
            note(format!(
                "net GetAddrInfoW('{}') - local",
                host.unwrap_or_default()
            ));
            call()
        },
        call,
    )
}

// --- WinHTTP, ICMP, NetBIOS -----------------------------------------------------------------------------------

unsafe extern "system" fn my_winhttpconnect(
    _session: HANDLE,
    server: LPCWSTR,
    _port: u32,
    _reserved: DWORD,
) -> HANDLE {
    let caller = take_caller();
    let host = unsafe { win32::from_wide_ptr(server) }.unwrap_or_else(|| "(null)".into());
    log_blocked("WinHttpConnect", &host, caller);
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
    let caller = take_caller();
    log_blocked("WinHttpSendRequest", "", caller);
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
    let caller = take_caller();
    if DEPTH.with(Cell::get) == 0 && !rules::icmp_dest_allowed(dest) {
        let b = dest.to_le_bytes();
        log_blocked(
            "ICMP ping (v1) to",
            &format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]),
            caller,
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
    let caller = take_caller();
    if DEPTH.with(Cell::get) == 0 && !rules::icmp_dest_allowed(dest) {
        let b = dest.to_le_bytes();
        log_blocked(
            "ICMP ping to",
            &format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]),
            caller,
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
    let caller = take_caller();
    let (cmd, call0) = if ncb.is_null() {
        (0, 0)
    } else {
        unsafe { (*ncb, *ncb.add(10)) }
    };
    if !rules::netbios_local_query(cmd, call0) {
        log_blocked("NetBIOS", &format!("command 0x{:02X}", cmd & 0x7F), caller);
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
            note(format!(
                "net: GetProcAddress({}) - routed through the guard",
                what()
            ));
        }
        return routed as *const c_void;
    }
    if !found.is_null() && !module.is_null() && !hooked_in_place(found as usize) {
        let base = module_base_name(module).unwrap_or_default();
        if rules::is_net_module(&base) && OTHER_LOOKUPS.fetch_add(1, Ordering::Relaxed) < 20 {
            note(format!(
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

    fn v6(addr: [u8; 16], scope: u32) -> Vec<u8> {
        let mut b = vec![23, 0, 0x1B, 0x58, 9, 9, 9, 9];
        b.extend_from_slice(&addr);
        b.extend_from_slice(&scope.to_le_bytes());
        b
    }

    fn v6_one() -> [u8; 16] {
        let mut a = [0u8; 16];
        a[15] = 1;
        a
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

    /// NET-01: every local address that is not loopback becomes loopback, port kept; loopback stays as asked.
    #[test]
    fn binds_become_loopback() {
        let lb = v4([127, 0, 0, 1]);
        for asked in [
            v4([0, 0, 0, 0]),
            v4([192, 168, 1, 23]),
            v4([10, 0, 0, 5]),
            v4([169, 254, 3, 4]),
            v4([81, 2, 3, 4]),
        ] {
            assert_eq!(bind_rewrite(&asked), Some(lb.clone()), "{asked:?}");
        }
        assert_eq!(bind_rewrite(&v4([127, 0, 0, 1])), None);
        assert_eq!(bind_rewrite(&v4([127, 9, 9, 9])), None, "all of 127/8");
        // a sockaddr_storage-sized buffer keeps its length; only the address changes
        let mut big = v4([0, 0, 0, 0]);
        big.resize(128, 0xAB);
        let r = bind_rewrite(&big).unwrap();
        assert_eq!(r.len(), 128);
        assert_eq!(&r[..8], &lb[..8]);
        assert_eq!(r[100], 0xAB);
        // IPv6: the unspecified address, a global one, a link-local one (scope id dropped) -> ::1, port kept
        let want = v6(v6_one(), 0);
        let mut want = want.clone();
        want[4..8].fill(0);
        let mut global = [0u8; 16];
        global[0] = 0x20;
        global[1] = 0x01;
        global[15] = 7;
        let mut link = [0u8; 16];
        link[0] = 0xFE;
        link[1] = 0x80;
        link[15] = 3;
        for asked in [v6([0; 16], 0), v6(global, 0), v6(link, 12)] {
            assert_eq!(bind_rewrite(&asked), Some(want.clone()), "{asked:?}");
        }
        assert_eq!(bind_rewrite(&v6(v6_one(), 0)), None, "::1");
        let mut mapped = [0u8; 16];
        mapped[10] = 0xFF;
        mapped[11] = 0xFF;
        mapped[12] = 127;
        mapped[15] = 1;
        assert_eq!(bind_rewrite(&v6(mapped, 0)), None, "::ffff:127.0.0.1");
        mapped[12] = 192;
        assert!(bind_rewrite(&v6(mapped, 0)).is_some(), "::ffff:192.x");
        // other families (AF_UNIX = 1, AF_BTH = 32) and short buffers: as asked
        assert_eq!(bind_rewrite(&[1, 0, b'a', 0]), None);
        assert_eq!(bind_rewrite(&[32, 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(bind_rewrite(&[2, 0, 0x1B]), None);
    }

    /// NET-01: `listen` only on a loopback-bound socket; implicit binds use the family's loopback, any port.
    #[test]
    fn listen_and_implicit_binds() {
        assert!(local_is_loopback(&v4([127, 0, 0, 1])));
        assert!(!local_is_loopback(&v4([0, 0, 0, 0])), "TCP 0.0.0.0:38920");
        assert!(!local_is_loopback(&v4([192, 168, 0, 2])));
        assert!(local_is_loopback(&v6(v6_one(), 0)));
        assert!(!local_is_loopback(&v6([0; 16], 0)));
        assert!(local_is_loopback(&[1, 0, b'p']), "AF_UNIX");
        let a = loopback_any(AF_INET).unwrap();
        assert_eq!(a, vec![2, 0, 0, 0, 127, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(sockaddr_is_loopback(Some(&a)) && local_is_loopback(&a));
        let b = loopback_any(AF_INET6).unwrap();
        assert_eq!(b.len(), 28);
        assert!(sockaddr_is_loopback(Some(&b)) && local_is_loopback(&b));
        assert_eq!(loopback_any(1), None);
        assert_eq!(family(&a), AF_INET);
        assert_eq!(family(&[2]), 0);
    }

    /// NET-01: the hook's bytes. The jump goes to the stub, the stub keeps the caller in the TLS slot and goes to the
    /// wrapper, the trampoline runs the five prologue bytes and jumps past them.
    #[test]
    fn hook_encoding() {
        assert_eq!(jmp(0x7000_1000, 0x0020_0000), {
            let r = 0x0020_0000u32.wrapping_sub(0x7000_1005).to_le_bytes();
            [0xE9, r[0], r[1], r[2], r[3]]
        });
        assert_eq!(jmp(0x1000, 0x1005), [0xE9, 0, 0, 0, 0]);
        let s = hook_stub(0x0500_0000, 0x0030_1234, Some(0xE10 + 4 * 7));
        assert_eq!(&s[..3], &[0x8B, 0x04, 0x24], "mov eax,[esp]");
        assert_eq!(
            &s[3..9],
            &[0x64, 0xA3, 0x2C, 0x0E, 0, 0],
            "mov fs:[0xE2C],eax"
        );
        assert_eq!(&s[9..], &jmp(0x0500_0009, 0x0030_1234));
        assert_eq!(
            hook_stub(0x0500_0000, 0x0030_1234, None),
            jmp(0x0500_0000, 0x0030_1234).to_vec()
        );
        let t = trampoline(0x0500_0010, 0x7700_0000);
        assert_eq!(&t[..5], &HOT_PATCH_PROLOGUE);
        assert_eq!(&t[5..], &jmp(0x0500_0015, 0x7700_0005));
    }

    #[test]
    fn callers_and_extensions() {
        assert_eq!(caller_label(0, Some("x.dll")), "?");
        assert_eq!(caller_label(0x0095_1E00, None), "BFBC2Game 0x00951E00");
        assert_eq!(
            caller_label(0x0095_1E00, Some("OPFOREngine.exe")),
            "BFBC2Game 0x00951E00",
            "the mapped game is inside the host image"
        );
        assert_eq!(
            caller_label(0x7A00_1234, Some("renderdoc.dll")),
            "renderdoc.dll 0x7A001234"
        );
        let connectex = [
            0xb9, 0x07, 0xa2, 0x25, 0xf3, 0xdd, 0x60, 0x46, 0x8e, 0xe9, 0x76, 0xe5, 0x8c, 0x74,
            0x06, 0x3e,
        ];
        assert_eq!(extension_name(&connectex), "ConnectEx");
        let sendmsg = [
            0x12, 0xe7, 0x41, 0xa4, 0x4f, 0x75, 0xca, 0x43, 0x84, 0xa7, 0x0d, 0xee, 0x44, 0xcf,
            0x60, 0x6d,
        ];
        assert_eq!(extension_name(&sendmsg), "WSASendMsg");
        assert_eq!(extension_name(&[0; 16]), "another");
        assert_eq!(extension_name(&[0; 4]), "?");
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

    fn init_once() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| super::init(true));
    }

    /// The live check of the address match: WS2_32's ordinal exports resolve to the same address as their names, so
    /// a guarded function is caught whatever the import used: hooked in place (32-bit), or routed by `route_import`
    /// (BFBC2Game.exe imports connect as #4, sendto as #20).
    #[test]
    fn ordinal_imports_match_the_guarded_addresses() {
        use crate::win32;
        init_once();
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
                super::route_import(by_ord).is_some() || super::hooked_in_place(by_ord as usize),
                "{name:?} by ordinal #{ord} is guarded"
            );
            assert!(
                cfg!(not(target_arch = "x86")) || super::hooked_in_place(by_ord as usize),
                "{name:?}: hooked in place on 32-bit"
            );
        }
        let k32 = unsafe { win32::LoadLibraryA(c"kernel32.dll".as_ptr().cast()) };
        let sleep = unsafe { win32::GetProcAddress(k32, c"Sleep".as_ptr().cast()) };
        assert!(super::route_import(sleep).is_none());
        // the exe's own lookup of a guarded function returns the wrapper, or the export hooked in place
        let gpa = super::route_import(unsafe {
            win32::GetProcAddress(k32, c"GetProcAddress".as_ptr().cast())
        })
        .expect("GetProcAddress routed");
        let gpa: super::FnGetProc = unsafe { std::mem::transmute(gpa) };
        for looked_up in [
            unsafe { gpa(ws2, c"connect".as_ptr().cast()) } as usize,
            unsafe { gpa(ws2, 4 as *const u8) } as usize,
        ] {
            assert!(
                looked_up == super::my_connect as *const () as usize
                    || super::hooked_in_place(looked_up),
                "connect by name / by ordinal"
            );
        }
    }

    /// NET-01, live on 32-bit: a call through WS2_32's own export (any module's path) meets the guard. A connect to
    /// a public address fails with WSAENETUNREACH before WinSock is even started; a bind to an interface address
    /// this PC does not have (which WinSock would refuse) is bound to 127.0.0.1 instead; an unbound socket is bound
    /// to loopback before a send. Nothing here can bind a network interface, guard or not.
    #[cfg(target_arch = "x86")]
    #[test]
    fn exports_hooked_in_place_apply_the_rules() {
        use crate::win32;
        #[repr(C)]
        struct WsaData([u8; 408]);
        #[link(name = "ws2_32")]
        unsafe extern "system" {
            fn WSAStartup(v: u16, d: *mut WsaData) -> i32;
        }
        type Sock = unsafe extern "system" fn(i32, i32, i32) -> usize;
        type Addr = unsafe extern "system" fn(usize, *const u8, i32) -> i32;
        init_once();
        let ws2 = unsafe { win32::LoadLibraryA(c"ws2_32.dll".as_ptr().cast()) };
        let f = |n: &std::ffi::CStr| unsafe { win32::GetProcAddress(ws2, n.as_ptr().cast()) };
        let connect: Addr = unsafe { std::mem::transmute(f(c"connect")) };
        let bind: Addr = unsafe { std::mem::transmute(f(c"bind")) };
        let socket: Sock = unsafe { std::mem::transmute(f(c"socket")) };
        let public = v4([8, 8, 8, 8]);
        assert_eq!(
            unsafe { connect(super::INVALID_SOCKET, public.as_ptr(), 16) },
            -1
        );
        assert_eq!(unsafe { super::WSAGetLastError() }, super::WSAENETUNREACH);

        let mut d = WsaData([0; 408]);
        assert_eq!(unsafe { WSAStartup(0x0202, &mut d) }, 0);
        let s = unsafe { socket(2, 2, 17) };
        assert_ne!(s, super::INVALID_SOCKET);
        let mut elsewhere = v4([203, 0, 113, 77]); // TEST-NET-3: never this PC's address
        elsewhere[2..4].fill(0); // any port
        assert_eq!(unsafe { bind(s, elsewhere.as_ptr(), 16) }, 0, "rewritten");
        let local = unsafe { super::local_addr(s) }.unwrap();
        assert_eq!(&local[4..8], &[127, 0, 0, 1]);

        let u = unsafe { socket(2, 2, 17) };
        assert_eq!(unsafe { super::local_addr(u) }, Err(super::WSAEINVAL));
        unsafe { super::ensure_bound(u, AF_INET, "test", 0) };
        let local = unsafe { super::local_addr(u) }.unwrap();
        assert_eq!(&local[4..8], &[127, 0, 0, 1], "implicit bind: loopback");
    }
}

#[cfg(test)]
#[path = "net_guard_coverage.rs"]
mod coverage;
