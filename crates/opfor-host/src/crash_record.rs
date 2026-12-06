//! The host's crash record (fix5 D6): written before the process dies, in the game's `crashreport.xml` format so the
//! suite's crash reader (`bfbc2 crashreader <path>`, `crash-reader/README.md`) reads it as it reads the game's own.
//!
//! VR-fix4 found no crash reaching `opfor_crash.log` and no `crashreport.xml`. The cause on the main thread: the
//! engine runs its main loop (0x005703E0, from 0x00401DF0) under its own `__except`, whose filter expression
//! (0x00401E89) calls the engine's crash filter 0x00401570 directly, so a main-thread fault never reaches the
//! process's top-level filter (the host's). The host now redirects that call (0x00401E8D) to [`engine_frame_filter`],
//! which reports and then calls 0x00401570 as before; the top-level filter reports the other threads' crashes. A fault
//! with no usable stack (D1's esp = 0) cannot run any handler and still leaves only WER's dump.
//!
//! The record: `user/logs/crashreport.xml` (the newest crash; the reader's `<report>` elements: `type`, `sku`,
//! `createtime`, `buildsignature`, `categoryid` = the fault address, `stack` = the stack's code addresses, and
//! `contextdata` = the registers), plus OPFOR's own elements the reader ignores: the exception code and access, the
//! module + offset of the fault, the hook or patch site in play, the thread and the path that reported it. The same
//! facts go to `opfor_crash.log` as one line.

use std::fmt::Write as _;

/// One crash, as the filters collect it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    pub code: u32,
    pub addr: u32,
    /// the access (0 read, 1 write, 8 execute) and its target, for an access violation
    pub access: Option<(u32, u32)>,
    /// eax, ebx, ecx, edx, esi, edi, ebp, esp, eip
    pub regs: [u32; 9],
    /// the stack's words that are code addresses (host, game or a module), innermost first
    pub stack: Vec<u32>,
    /// `frostbite.bin+0x34EAB3`, `host+0x570D0`, `ntdll.dll+0x51819`
    pub module: String,
    /// the hook or patch site the fault is in or next to, if any
    pub hook: Option<String>,
    pub thread: u32,
    /// which filter reported it (`engine main-loop __except` / `top-level filter`)
    pub source: &'static str,
    pub first_chance: u32,
}

const REG_NAMES: [&str; 9] = [
    "Eax", "Ebx", "Ecx", "Edx", "Esi", "Edi", "Ebp", "Esp", "Eip",
];

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

impl Record {
    /// The report in the game's `crashreport.xml` layout (`<report>`; the suite reader's fields), `time` the local
    /// time `YYYY-MM-DD hh:mm:ss`.
    #[must_use]
    pub fn to_xml(&self, time: &str) -> String {
        let mut stack = String::new();
        for a in &self.stack {
            let _ = write!(stack, " 0x{a:X}");
        }
        let mut regs = String::from("registers:");
        for (i, (n, v)) in REG_NAMES.iter().zip(self.regs).enumerate() {
            let _ = write!(regs, "{} {n} {v:08x}", if i == 0 { "" } else { "," });
        }
        let access = self.access.map_or_else(String::new, |(rw, t)| {
            format!("<opfor_access>{rw} 0x{t:08X}</opfor_access>")
        });
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><report><version>2</version><type>crash</type><sku>opfor.host</sku>\
             <createtime>{time}</createtime><buildsignature>795745</buildsignature><categoryid> 0x{addr:X}</categoryid>\
             <stack>{stack}</stack><contextdata>{regs}</contextdata><opfor_code>0x{code:08X}</opfor_code>{access}\
             <opfor_module>{module}</opfor_module><opfor_hook>{hook}</opfor_hook><opfor_thread>{thread}</opfor_thread>\
             <opfor_source>{source}</opfor_source><opfor_first_chance>{fc}</opfor_first_chance></report>\n",
            addr = self.addr,
            code = self.code,
            module = esc(&self.module),
            hook = esc(self.hook.as_deref().unwrap_or("")),
            thread = self.thread,
            source = esc(self.source),
            fc = self.first_chance,
        )
    }

    /// The one-line form for `opfor_crash.log` / `opfor_host.log`.
    #[must_use]
    pub fn line(&self) -> String {
        let mut s = format!(
            "CRASH code=0x{:08X} eip=0x{:08X} ({})",
            self.code, self.addr, self.module
        );
        if let Some((rw, t)) = self.access {
            let _ = write!(s, " rw={rw} target=0x{t:08X}");
        }
        for (n, v) in REG_NAMES.iter().zip(self.regs) {
            let _ = write!(s, " {}=0x{v:08X}", n.to_ascii_lowercase());
        }
        if let Some(h) = &self.hook {
            let _ = write!(s, " hook=[{h}]");
        }
        let _ = write!(s, " ret=[");
        for (i, a) in self.stack.iter().enumerate() {
            let _ = write!(s, "{}0x{a:08X}", if i == 0 { "" } else { " " });
        }
        let _ = write!(
            s,
            "] thread={} via {} (first-chance faults before: {})",
            self.thread, self.source, self.first_chance
        );
        s
    }
}

/// The game image's range (the manually mapped `frostbite.bin`).
pub const GAME_IMAGE: std::ops::Range<u32> = 0x0040_0000..0x01D1_3000;

/// The module + offset of an address: the game image, the host image (`host_range`), else `other` (a loaded DLL's
/// name and base, if the address lies in one).
#[must_use]
pub fn module_of(
    addr: u32,
    host_range: std::ops::Range<u32>,
    other: Option<(&str, u32)>,
) -> String {
    if GAME_IMAGE.contains(&addr) {
        // the image base is GAME_IMAGE.start (0x00400000), so the offset is the RVA
        return format!("frostbite.bin+0x{:X}", addr - GAME_IMAGE.start);
    }
    if host_range.contains(&addr) {
        return format!("host+0x{:X}", addr - host_range.start);
    }
    match other {
        Some((name, base)) if addr >= base => format!("{name}+0x{:X}", addr - base),
        _ => "unknown module".into(),
    }
}

/// The hook in play: for a game address the patch sites within 0x40 bytes (a fault in or just after a patched
/// range), for a host address the registered detour entry at or below it (`near`, with the distance into it).
#[must_use]
pub fn hook_label(
    addr: u32,
    in_host: bool,
    sites: &[(usize, &str)],
    near: Option<(usize, usize)>,
) -> Option<String> {
    if in_host {
        return near.map(|(site, off)| {
            let id = sites.iter().find(|(a, _)| *a == site).map_or("?", |(_, n)| n);
            format!("host code {off:#x} past the entry of the hook at 0x{site:08X} {id} (nearest registered)")
        });
    }
    let a = addr as usize;
    let hits: Vec<String> = sites
        .iter()
        .filter(|(s, _)| a.abs_diff(*s) <= 0x40)
        .map(|(s, n)| format!("patch site 0x{s:08X} {n}"))
        .collect();
    (!hits.is_empty()).then(|| hits.join(", "))
}

#[cfg(target_arch = "x86")]
mod runtime {
    use super::Record;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut *mut c_void) -> i32;
        fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
        fn GetCurrentThreadId() -> u32;
    }

    static REPORTED: AtomicBool = AtomicBool::new(false);

    fn host_range() -> std::ops::Range<u32> {
        let base = unsafe { crate::win32::GetModuleHandleW(std::ptr::null()) } as u32;
        let size = crate::levelfix::seh::read_u32(base as usize + 0x3C)
            .and_then(|pe| crate::levelfix::seh::read_u32(base as usize + pe as usize + 0x50))
            .unwrap_or(0x0010_0000);
        base..base.saturating_add(size)
    }

    fn other_module(addr: u32) -> Option<(String, u32)> {
        let mut m: *mut c_void = std::ptr::null_mut();
        // FROM_ADDRESS | UNCHANGED_REFCOUNT
        if unsafe { GetModuleHandleExW(0x4 | 0x2, addr as usize as *const u16, &mut m) } == 0
            || m.is_null()
        {
            return None;
        }
        let mut buf = [0u16; 260];
        let n = unsafe { GetModuleFileNameW(m, buf.as_mut_ptr(), 260) } as usize;
        let path = String::from_utf16_lossy(&buf[..n.min(260)]);
        let name = path.rsplit(['\\', '/']).next().unwrap_or("?").to_owned();
        Some((name, m as u32))
    }

    fn module_of(addr: u32, host: &std::ops::Range<u32>) -> String {
        let other = if super::GAME_IMAGE.contains(&addr) || host.contains(&addr) {
            None
        } else {
            other_module(addr)
        };
        super::module_of(
            addr,
            host.clone(),
            other.as_ref().map(|(n, b)| (n.as_str(), *b)),
        )
    }

    fn is_code(addr: u32, host: &std::ops::Range<u32>) -> bool {
        super::GAME_IMAGE.contains(&addr)
            || host.contains(&addr)
            || (addr >= 0x0100_0000 && other_module(addr).is_some())
    }

    /// Collect the record from the exception pointers (`[record, context]`), every read guarded.
    unsafe fn collect(
        ep: *const [usize; 2],
        source: &'static str,
        first_chance: u32,
    ) -> Option<Record> {
        let read = |a: usize| crate::levelfix::seh::read_u32(a);
        let ep = ep as usize;
        let rec = read(ep)? as usize;
        let ctx = read(ep + 4).unwrap_or(0) as usize;
        let code = read(rec)?;
        let addr = read(rec + 12)?;
        let nparams = read(rec + 16).unwrap_or(0);
        let access = (code == 0xC000_0005 && nparams >= 2)
            .then(|| (read(rec + 20).unwrap_or(0), read(rec + 24).unwrap_or(0)));
        let mut regs = [0u32; 9];
        if ctx != 0 {
            // x86 CONTEXT: edi 0x9C, esi 0xA0, ebx 0xA4, edx 0xA8, ecx 0xAC, eax 0xB0, ebp 0xB4, eip 0xB8, esp 0xC4
            for (i, off) in [0xB0, 0xA4, 0xAC, 0xA8, 0xA0, 0x9C, 0xB4, 0xC4, 0xB8]
                .into_iter()
                .enumerate()
            {
                regs[i] = read(ctx + off).unwrap_or(0);
            }
        }
        let host = host_range();
        let mut stack = Vec::new();
        let esp = regs[7] as usize;
        if esp > 0x1_0000 && esp & 3 == 0 {
            for i in 0..512 {
                let Some(v) = read(esp + 4 * i) else { break };
                if is_code(v, &host) {
                    stack.push(v);
                    if stack.len() >= 48 {
                        break;
                    }
                }
            }
        }
        let in_host = host.contains(&addr);
        let sites: Vec<(usize, &str)> = crate::patch_sites::SITES
            .iter()
            .map(|s| (s.address, s.id))
            .collect();
        let hook = super::hook_label(
            addr,
            in_host,
            &sites,
            crate::levelfix::hits::hook_near(addr as usize),
        )
        .or_else(|| {
            // a fault in a module or in the game's code under a host hook: the innermost host return address
            stack.iter().find(|a| host.contains(a)).and_then(|&a| {
                super::hook_label(
                    a,
                    true,
                    &sites,
                    crate::levelfix::hits::hook_near(a as usize),
                )
                .map(|h| format!("called from {} ({h})", module_of(a, &host)))
            })
        });
        Some(Record {
            code,
            addr,
            access,
            regs,
            stack,
            module: module_of(addr, &host),
            hook,
            thread: unsafe { GetCurrentThreadId() },
            source,
            first_chance,
        })
    }

    /// `crash mem:` lines: for the access target and each register that is a user-mode address, the region's
    /// `VirtualQuery` facts (allocation base, state, protection, type) and the first 48 bytes there (guarded reads).
    fn memory_lines(r: &Record) -> Vec<String> {
        const NAMES: [&str; 9] = [
            "eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp", "eip",
        ];
        let mut what: Vec<(String, u32)> = Vec::new();
        if let Some((_, target)) = r.access {
            what.push(("target".into(), target));
        }
        for (i, &v) in r.regs.iter().enumerate().take(7) {
            what.push((NAMES[i].into(), v));
        }
        let mut out = Vec::new();
        for (name, v) in what {
            if !(0x1_0000..0x7FFF_0000).contains(&v) {
                continue;
            }
            let mut m = crate::padaimer::MemoryBasicInformation {
                base_address: std::ptr::null_mut(),
                allocation_base: std::ptr::null_mut(),
                allocation_protect: 0,
                region_size: 0,
                state: 0,
                protect: 0,
                type_: 0,
            };
            let ok = unsafe {
                crate::padaimer::VirtualQuery(
                    v as usize as *const c_void,
                    &mut m,
                    std::mem::size_of::<crate::padaimer::MemoryBasicInformation>(),
                )
            } != 0;
            let mut bytes = String::new();
            for k in 0..12 {
                match crate::levelfix::seh::read_u32(v as usize + 4 * k) {
                    Some(w) => bytes.push_str(&format!(" {w:08X}")),
                    None => {
                        bytes.push_str(" (unreadable)");
                        break;
                    }
                }
            }
            out.push(if ok {
                format!(
                    "crash mem: {name}=0x{v:08X} region 0x{:08X}+0x{:X} alloc 0x{:08X} state 0x{:X} protect 0x{:X} \
                     (alloc 0x{:X}) type 0x{:X}:{bytes}",
                    m.base_address as usize,
                    m.region_size,
                    m.allocation_base as usize,
                    m.state,
                    m.protect,
                    m.allocation_protect,
                    m.type_
                )
            } else {
                format!("crash mem: {name}=0x{v:08X} (no region):{bytes}")
            });
        }
        out
    }

    fn local_time() -> String {
        #[repr(C)]
        #[derive(Default)]
        struct SystemTime {
            y: u16,
            mo: u16,
            dow: u16,
            d: u16,
            h: u16,
            mi: u16,
            s: u16,
            ms: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(t: *mut SystemTime);
        }
        let mut t = SystemTime::default();
        unsafe { GetLocalTime(&mut t) };
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            t.y, t.mo, t.d, t.h, t.mi, t.s
        )
    }

    /// Report a crash once per process: `crashreport.xml` and the crash line, written on this thread now (the logger
    /// thread gets the line too). Returns whether this call wrote it.
    pub unsafe fn report(ep: *const [usize; 2], source: &'static str, first_chance: u32) -> bool {
        // each way out is logged (VR2's V7: a report that never appeared had to be told apart from one never asked)
        if ep.is_null() {
            crate::log_line_sync(&format!(
                "crash record: {source}: no exception pointers - not reported"
            ));
            return false;
        }
        if REPORTED.swap(true, Ordering::AcqRel) {
            crate::log_line_sync(&format!(
                "crash record: {source}: already reported in this process"
            ));
            return false;
        }
        let Some(r) = (unsafe { collect(ep, source, first_chance) }) else {
            crate::log_line_sync(&format!(
                "crash record: {source}: the exception record is unreadable - not reported"
            ));
            return false;
        };
        let line = r.line();
        let Some(dir) = crate::log_dir() else {
            crate::log_line_sync(&format!("crash record: no log folder - {line}"));
            return true;
        };
        let xml = dir.join("crashreport.xml");
        let wrote_xml = std::fs::write(&xml, r.to_xml(&local_time()));
        let wrote_log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("opfor_crash.log"))
            .and_then(|mut f| {
                use std::io::Write;
                writeln!(f, "[OPFOR-HOST] {} {line}", local_time())?;
                f.flush()
            });
        crate::log_line_sync(&line);
        // round BC1-FIX-08: the memory the faulting address and the registers point at (no dump survives a crash)
        for l in memory_lines(&r) {
            crate::log_line_sync(&l);
        }
        if let Err(e) = &wrote_xml {
            crate::log_line_sync(&format!(
                "crash record: {} not written ({e})",
                xml.display()
            ));
        }
        if let Err(e) = &wrote_log {
            crate::log_line_sync(&format!("crash record: opfor_crash.log not written ({e})"));
        }
        true
    }
}

#[cfg(target_arch = "x86")]
pub use runtime::report;

/// The engine's main-loop `__except` filter expression calls the engine's crash filter here (0x00401E8D).
#[cfg(target_arch = "x86")]
pub const ENGINE_FRAME_FILTER_CALL: usize = 0x0040_1E8D;
/// `call 0x00401570` at 0x00401E8D.
#[cfg(target_arch = "x86")]
pub const ENGINE_FRAME_FILTER_CALL_BYTES: [u8; 5] = [0xE8, 0xDE, 0xF6, 0xFF, 0xFF];
/// The engine's crash filter (also its top-level filter, registered at 0x00401E4A).
#[cfg(target_arch = "x86")]
pub const ENGINE_CRASH_FILTER: usize = 0x0040_1570;

/// The main loop's `__except` filter, through the host: report, then the engine's own filter decides as before.
#[cfg(target_arch = "x86")]
unsafe extern "system" fn engine_frame_filter(ep: *const [usize; 2]) -> i32 {
    unsafe {
        report(
            ep,
            "the engine's main-loop __except (0x00401DF0)",
            crate::first_chance_count(),
        )
    };
    let f: unsafe extern "system" fn(*const [usize; 2]) -> i32 =
        unsafe { std::mem::transmute(ENGINE_CRASH_FILTER) };
    let verdict = unsafe { f(ep) };
    // EXCEPTION_EXECUTE_HANDLER: the main loop's handler ends the game through exit(0); the process exit code
    // becomes the exception's (VR3's A2)
    if verdict == 1 {
        let code = if ep.is_null() {
            None
        } else {
            let rec = unsafe { (*ep)[0] };
            crate::levelfix::seh::read_u32(rec)
        };
        let code = code.unwrap_or(0xC000_0005);
        crate::note_crash_exit(code);
        crate::log_line_sync(&format!(
            "crash record: the engine's main-loop handler ends the game; exit code 0x{code:08X} (not 0)"
        ));
    }
    verdict
}

/// Route the main loop's `__except` filter call through [`engine_frame_filter`].
#[cfg(target_arch = "x86")]
pub unsafe fn install() -> bool {
    let at = ENGINE_FRAME_FILTER_CALL;
    let rel = (engine_frame_filter as *const () as usize).wrapping_sub(at + 5) as u32;
    let mut new = [0xE8u8, 0, 0, 0, 0];
    new[1..].copy_from_slice(&rel.to_le_bytes());
    unsafe {
        crate::hooks::patch_verified(
            ENGINE_FRAME_FILTER_CALL,
            &ENGINE_FRAME_FILTER_CALL_BYTES,
            &new,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Record {
        Record {
            code: 0xC000_0005,
            addr: 0x0074_EAB3,
            access: Some((0, 0x34)),
            regs: [
                0x30,
                0x0FA5_9D80,
                0,
                1,
                0x001A_E768,
                0x0FAD_C178,
                0x001A_E7EC,
                0x001A_E730,
                0x0074_EAB3,
            ],
            stack: vec![0x00FA_1ADD, 0x0092_0237, 0x0095_2657],
            module: "frostbite.bin+0x34EAB3".into(),
            hook: Some("patch site 0x0074EAB3 lf.vo.sp_74eab3_guard".into()),
            thread: 34452,
            source: "top-level filter",
            first_chance: 3,
        }
    }

    /// The fields the suite's reader takes (crashreaderlib.read_report / bc2-cli crash::crashreader::read_report):
    /// `categoryid`, `stack` (0x.. words), `contextdata` (`Name xxxxxxxx` pairs), under the root element.
    #[test]
    fn the_record_has_the_readers_fields() {
        let x = sample().to_xml("2026-11-28 03:30:00");
        assert!(x.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?><report>"));
        assert!(x.contains("<categoryid> 0x74EAB3</categoryid>"));
        assert!(x.contains("<stack> 0xFA1ADD 0x920237 0x952657</stack>"));
        assert!(x.contains("<contextdata>registers: Eax 00000030, Ebx 0fa59d80, Ecx 00000000, Edx 00000001, Esi 001ae768, Edi 0fadc178, Ebp 001ae7ec, Esp 001ae730, Eip 0074eab3</contextdata>"));
        assert!(
            x.contains("<type>crash</type>")
                && x.contains("<createtime>2026-11-28 03:30:00</createtime>")
        );
        assert!(x.contains(
            "<opfor_code>0xC0000005</opfor_code><opfor_access>0 0x00000034</opfor_access>"
        ));
        assert!(x.contains("<opfor_hook>patch site 0x0074EAB3 lf.vo.sp_74eab3_guard</opfor_hook>"));
        // every register name the reader looks for, each followed by 8 hex digits
        for n in REG_NAMES {
            let at = x.find(&format!(" {n} ")).expect(n) + n.len() + 2;
            assert!(x[at..at + 8].bytes().all(|b| b.is_ascii_hexdigit()), "{n}");
        }
        let l = sample().line();
        assert!(l.starts_with(
            "CRASH code=0xC0000005 eip=0x0074EAB3 (frostbite.bin+0x34EAB3) rw=0 target=0x00000034"
        ));
        assert!(
            l.contains("ret=[0x00FA1ADD 0x00920237 0x00952657] thread=34452 via top-level filter")
        );
    }

    #[test]
    fn modules_and_hooks_are_named() {
        let host = 0x0030_0000..0x003A_6000;
        assert_eq!(
            module_of(0x0074_EAB3, host.clone(), None),
            "frostbite.bin+0x34EAB3"
        );
        assert_eq!(module_of(0x0035_70D0, host.clone(), None), "host+0x570D0");
        assert_eq!(
            module_of(0x77BA_1819, host.clone(), Some(("ntdll.dll", 0x77B5_0000))),
            "ntdll.dll+0x51819"
        );
        assert_eq!(module_of(0x0000_0010, host, None), "unknown module");
        let sites = [
            (0x0074_EAB3usize, "lf.vo.sp_74eab3_guard"),
            (0x0074_D885, "lf.vo.sp_74d885_guard"),
        ];
        assert_eq!(
            hook_label(0x0074_EAB8, false, &sites, None).as_deref(),
            Some("patch site 0x0074EAB3 lf.vo.sp_74eab3_guard")
        );
        assert_eq!(hook_label(0x0090_0000, false, &sites, None), None);
        let h = hook_label(0x0035_7100, true, &sites, Some((0x0074_D885, 0x30))).unwrap();
        assert!(
            h.contains("0x30 past the entry of the hook at 0x0074D885 lf.vo.sp_74d885_guard"),
            "{h}"
        );
        let x = Record {
            module: "a<b&c".into(),
            ..sample()
        }
        .to_xml("t");
        assert!(x.contains("<opfor_module>a&lt;b&amp;c</opfor_module>"));
    }
}
