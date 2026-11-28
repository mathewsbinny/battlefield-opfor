//! Structured-exception guards for the hosted game's code, the host's equivalent of MSVC's `__try` / `__except`.
//!
//! OPFOR's guards (`src/dll/levelfix.cpp`) wrap game calls in `__try { ... } __except (filter) { ... }`. Rust has no
//! SEH, so [`call`] builds the same x86 frame by hand: an `EXCEPTION_REGISTRATION` on `fs:[0]` whose handler asks a
//! filter (as `__except`'s expression), and for a handled exception unwinds the frames above it with `RtlUnwind`
//! (their own handlers run, as under `__except`), then resumes after the call with the fault reported. A filter that
//! declines (`EXCEPTION_CONTINUE_SEARCH`, OPFOR's probes that only log) lets the exception go on to the next handler,
//! so the crash goes on as before.
//!
//! While a guarded call runs, [`guarded`] is true on that thread: the host's vectored crash logger, which sees every
//! exception first, then reports a handled fault rather than a crash (OPFOR's `GuardEnter` / `GuardLeave`).

use std::cell::Cell;
use std::ffi::c_void;

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Inside a guarded call on this thread (a fault here is handled, not a crash).
#[must_use]
pub fn guarded() -> bool {
    DEPTH.with(Cell::get) > 0
}

/// OPFOR's GuardEnter / GuardLeave, for a guard that reads game memory itself.
pub fn enter() {
    DEPTH.with(|d| d.set(d.get() + 1));
}
pub fn leave() {
    DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
}

/// A filter: (its context, exception code, faulting address) -> handle it (resume after the call) or not.
pub type Filter = unsafe extern "C" fn(ctx: *mut c_void, code: u32, addr: usize) -> u32;

const EXCEPTION_UNWINDING: u32 = 0x2;
const EXCEPTION_EXIT_UNWIND: u32 = 0x4;
const EXCEPTION_CONTINUE_EXECUTION: u32 = 0;
const EXCEPTION_CONTINUE_SEARCH: u32 = 1;

#[repr(C)]
struct ExceptionRecord {
    code: u32,
    flags: u32,
    next: *mut ExceptionRecord,
    addr: usize,
}

#[cfg(target_arch = "x86")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn RtlUnwind(target_frame: *mut c_void, target_ip: *mut c_void, rec: *mut c_void, ret: *mut c_void);
}

/// The registration record, as `seh_enter` pushes it (`frame` is its address):
/// +0 previous, +4 handler, +8 filter, +12 filter context, +16.. the saved edi, esi, ebx, ebp.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn seh_enter(
    _cb: unsafe extern "C" fn(*mut c_void) -> usize,
    _ctx: *mut c_void,
    _filter: Option<Filter>,
    _fctx: *mut c_void,
    _handler: usize,
) -> u64 {
    std::arch::naked_asm!(
        "push ebp",
        "mov ebp, esp",
        "push ebx",
        "push esi",
        "push edi",
        "push dword ptr [ebp + 20]", // filter context
        "push dword ptr [ebp + 16]", // filter
        "push dword ptr [ebp + 24]", // the handler (passed in: no absolute relocation here)
        "push dword ptr fs:[0]",
        "mov dword ptr fs:[0], esp",
        "push dword ptr [ebp + 12]",
        "call dword ptr [ebp + 8]",
        "add esp, 4",
        "mov ecx, dword ptr [esp]",
        "mov dword ptr fs:[0], ecx",
        "add esp, 16",
        "xor edx, edx",
        "pop edi",
        "pop esi",
        "pop ebx",
        "pop ebp",
        "ret",
    );
}

/// Resume after a handled exception: esp back at the record (the dispatcher's stack above it is dropped, as
/// MSVC's `__except` does), the record taken off `fs:[0]`, `seh_enter` returns 0 with edx = 1 (faulted).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn seh_resume(_frame: *mut c_void) -> ! {
    std::arch::naked_asm!(
        "mov esp, dword ptr [esp + 4]",
        "mov ecx, dword ptr [esp]",
        "mov dword ptr fs:[0], ecx",
        "add esp, 16",
        "xor eax, eax",
        "mov edx, 1",
        "pop edi",
        "pop esi",
        "pop ebx",
        "pop ebp",
        "ret",
    );
}

// the handler is in the image's safe-handler table (a linked /SAFESEH image refuses others)
#[cfg(target_arch = "x86")]
std::arch::global_asm!(".safeseh {h}", h = sym seh_handler);

#[cfg(target_arch = "x86")]
unsafe extern "C" fn seh_handler(rec: *mut ExceptionRecord, frame: *mut c_void, _ctx: *mut c_void, _disp: *mut c_void) -> u32 {
    let r = unsafe { &*rec };
    if r.flags & (EXCEPTION_UNWINDING | EXCEPTION_EXIT_UNWIND) != 0 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let words = frame as *const usize;
    let filter = unsafe { *words.add(2) };
    let fctx = unsafe { *words.add(3) } as *mut c_void;
    let handle = if filter == 0 {
        true
    } else {
        let f: Filter = unsafe { std::mem::transmute(filter) };
        unsafe { f(fctx, r.code, r.addr) != 0 }
    };
    if !handle {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // the frames above ours run their unwind handlers; fs:[0] is ours afterwards
    unsafe { RtlUnwind(frame, std::ptr::null_mut(), rec.cast(), std::ptr::null_mut()) };
    unsafe { seh_resume(frame) }
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn trampoline<F: FnMut() -> usize>(ctx: *mut c_void) -> usize {
    let f = unsafe { &mut *ctx.cast::<F>() };
    f()
}

/// Run `f` under a guard: `Ok(result)`, or `Err(())` when an exception the filter handled (every one, when
/// `filter` is `None`: `__except (EXCEPTION_EXECUTE_HANDLER)`) ended it. `f` must not hold anything that needs
/// dropping across a game call that may fault (an unwound Rust frame is not dropped).
#[cfg(target_arch = "x86")]
pub fn call<F: FnMut() -> usize>(mut f: F, filter: Option<(Filter, *mut c_void)>) -> Result<usize, ()> {
    enter();
    let (flt, fctx) = filter.map_or((None, std::ptr::null_mut()), |(a, b)| (Some(a), b));
    let r = unsafe { seh_enter(trampoline::<F>, (&raw mut f).cast(), flt, fctx, seh_handler as *const () as usize) };
    leave();
    if (r >> 32) != 0 { Err(()) } else { Ok(r as u32 as usize) }
}

/// Read a u32 from game memory, `None` on a fault.
#[cfg(target_arch = "x86")]
#[must_use]
pub fn read_u32(addr: usize) -> Option<u32> {
    if addr < 0x1_0000 {
        return None;
    }
    call(|| unsafe { std::ptr::read_volatile(addr as *const u32) } as usize, None).ok().map(|v| v as u32)
}

/// Copy a printable C string (at most `max` bytes) from game memory; `None` on a fault.
#[cfg(target_arch = "x86")]
#[must_use]
pub fn read_cstr(addr: usize, max: usize) -> Option<String> {
    if addr < 0x1_0000 {
        return None;
    }
    let mut out = Vec::new();
    let ok = call(
        || {
            let p = addr as *const u8;
            let mut k = 0;
            while k < max {
                let c = unsafe { std::ptr::read_volatile(p.add(k)) };
                if c == 0 {
                    break;
                }
                out.push(c);
                k += 1;
            }
            k
        },
        None,
    );
    ok.ok().map(|_| String::from_utf8_lossy(&out).into_owned())
}

#[cfg(all(test, target_arch = "x86"))]
mod tests {
    use super::*;

    #[test]
    fn a_fault_is_handled_and_the_call_returns() {
        assert_eq!(call(|| 41 + 1, None), Ok(42));
        let r = call(|| unsafe { std::ptr::read_volatile(0x10 as *const u32) } as usize, None);
        assert_eq!(r, Err(()));
        assert!(!guarded());
        // nested guards: the inner one handles its own fault, the outer call goes on
        let outer = call(
            || {
                let inner = call(|| unsafe { std::ptr::read_volatile(8 as *const u32) } as usize, None);
                assert!(guarded());
                usize::from(inner.is_err()) + 10
            },
            None,
        );
        assert_eq!(outer, Ok(11));
        assert_eq!(read_u32(0x20), None);
        let x = 0x1234_5678u32;
        assert_eq!(read_u32((&raw const x) as usize), Some(0x1234_5678));
        let s = b"conquest\0";
        assert_eq!(read_cstr(s.as_ptr() as usize, 32).as_deref(), Some("conquest"));
    }

    unsafe extern "C" fn decline(ctx: *mut c_void, code: u32, _addr: usize) -> u32 {
        unsafe { *ctx.cast::<u32>() = code };
        0
    }
    unsafe extern "C" fn accept(ctx: *mut c_void, code: u32, _addr: usize) -> u32 {
        unsafe { *ctx.cast::<u32>() = code };
        1
    }

    #[test]
    fn a_declining_filter_passes_the_exception_on() {
        let mut seen = 0u32;
        // the inner probe logs and declines; the outer guard (the next handler) handles it
        let outer = call(
            || {
                let _ = call(
                    || unsafe { std::ptr::read_volatile(4 as *const u32) } as usize,
                    Some((decline, (&raw mut seen).cast())),
                );
                7
            },
            None,
        );
        assert_eq!(outer, Err(()), "the inner probe did not swallow it");
        assert_eq!(seen, 0xC000_0005);
        let mut seen2 = 0u32;
        let r = call(|| unsafe { std::ptr::read_volatile(4 as *const u32) } as usize, Some((accept, (&raw mut seen2).cast())));
        assert_eq!(r, Err(()));
        assert_eq!(seen2, 0xC000_0005);
    }
}
