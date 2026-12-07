//! The host's services as seen from `opfor_bots.dll` (round HOST-11): thin wrappers over the
//! [`opfor_bots_abi::HostServices`] table the host passes to `opfor_bots_init`, with the signatures the bot code
//! used inside the host (`crate::log_line`, `hooks::install_detour`, `levelfix::seh`, `ini::read`,
//! `start_queue::last_start_type`, `userdata::active_documents`, the mode state's kit count and era).
//!
//! Without a host (the crate's unit tests) logging is dropped, detours are not installed, the mode state is
//! unavailable and a guarded call runs its body unguarded.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use opfor_bots_abi::HostServices;
use opfor_vfs::ModeId;

static HOST: OnceLock<HostServices> = OnceLock::new();

/// Keep the host's table (the first one wins).
pub(crate) fn set(services: HostServices) {
    let _ = HOST.set(services);
}

/// One line for the host log.
pub fn log_line(msg: &str) {
    if let Some(h) = HOST.get() {
        unsafe { (h.log_line)(msg.as_ptr(), msg.len()) };
    }
}

/// The host's `hooks::install_detour`: the trampoline, `None` when the prologue didn't match (or there's no host).
///
/// # Safety
/// Patches code at `target`; as the host's.
pub unsafe fn install_detour(
    target: usize,
    expected_prologue: &[u8],
    detour: *const c_void,
) -> Option<*const c_void> {
    let h = HOST.get()?;
    let t = unsafe {
        (h.install_detour)(
            target,
            expected_prologue.as_ptr(),
            expected_prologue.len(),
            detour,
        )
    };
    (!t.is_null()).then_some(t)
}

/// The text of an ini file without its UTF-8 byte-order mark ("" when the file can't be read): the host's
/// `ini::read`.
#[must_use]
pub fn ini_read(path: &Path) -> String {
    std::fs::read(path)
        .map(|b| {
            let body = b.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(&b);
            String::from_utf8_lossy(body).into_owned()
        })
        .unwrap_or_default()
}

/// The host's `start_queue::last_start_type`.
#[must_use]
pub fn last_start_type() -> Option<i32> {
    let h = HOST.get()?;
    let mut t = 0i32;
    unsafe { (h.last_start_type)(&mut t) }.then_some(t)
}

/// The host's `userdata::active_documents`.
#[must_use]
pub fn active_documents() -> Option<PathBuf> {
    let h = HOST.get()?;
    // a Windows path is at most 32767 UTF-16 units: one call, no retry (the host prepares the folder on first use)
    let mut buf = vec![0u16; 32_768];
    let n = unsafe { (h.active_documents)(buf.as_mut_ptr(), buf.len()) };
    if n == 0 || n > buf.len() {
        return None;
    }
    Some(path_from_wide(&buf[..n]))
}

/// The active era's kit count from the host's mode state; `None` when it is unavailable (as `try_lock` failing).
#[must_use]
pub fn active_kit_count() -> Option<u8> {
    let h = HOST.get()?;
    match unsafe { (h.active_kit_count)() } {
        0 => None,
        n => u8::try_from(n).ok(),
    }
}

/// Asks the host to release the BF1943 landing craft cradled at `pos` (Frostbite world position), the release a
/// human driver's throttle gets (round BOT-15). False without a host or when the host's queue is full.
#[must_use]
pub fn request_lcvp_release(pos: [f32; 3]) -> bool {
    let Some(h) = HOST.get() else {
        return false;
    };
    unsafe { (h.request_lcvp_release)(pos.as_ptr()) }
}

/// The active era from the host's mode state; `None` when it is unavailable.
#[must_use]
pub fn active_mode() -> Option<ModeId> {
    let h = HOST.get()?;
    mode_from_u32(unsafe { (h.active_mode)() })
}

/// `ModeId as u32` back to the era.
#[must_use]
pub fn mode_from_u32(v: u32) -> Option<ModeId> {
    [
        ModeId::Bfbc2,
        ModeId::Vietnam,
        ModeId::Bf1943,
        ModeId::Bfbc1,
    ]
    .into_iter()
    .find(|m| *m as u32 == v)
}

/// A path from UTF-16 (the boundary's path encoding).
#[must_use]
pub fn path_from_wide(w: &[u16]) -> PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        PathBuf::from(std::ffi::OsString::from_wide(w))
    }
    #[cfg(not(windows))]
    {
        PathBuf::from(String::from_utf16_lossy(w))
    }
}

/// The host's `levelfix::seh` guards.
pub mod seh {
    #[cfg(target_arch = "x86")]
    use std::ffi::c_void;

    /// A filter: (its context, exception code, faulting address) -> handle it (resume after the call) or not.
    pub type Filter = opfor_bots_abi::SehFilter;

    /// Run `f` under the host's SEH guard: `Err(())` when it faulted. Without a host, `f` runs unguarded.
    #[cfg(target_arch = "x86")]
    pub fn call<F: FnMut() -> usize>(
        mut f: F,
        filter: Option<(Filter, *mut c_void)>,
    ) -> Result<usize, ()> {
        unsafe extern "C" fn body<F: FnMut() -> usize>(ctx: *mut c_void) -> usize {
            unsafe { (*ctx.cast::<F>())() }
        }
        let Some(h) = super::HOST.get() else {
            return Ok(f());
        };
        let (flt, fctx) = filter.map_or((None, std::ptr::null_mut()), |(a, b)| (Some(a), b));
        let r = unsafe { (h.seh_call)(body::<F>, (&raw mut f).cast(), flt, fctx) };
        if (r >> 32) != 0 {
            Err(())
        } else {
            Ok(r as u32 as usize)
        }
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_round_trip_through_the_boundary() {
        for m in [
            ModeId::Bfbc2,
            ModeId::Vietnam,
            ModeId::Bf1943,
            ModeId::Bfbc1,
        ] {
            assert_eq!(mode_from_u32(m as u32), Some(m));
        }
        assert_eq!(mode_from_u32(u32::MAX), None);
    }

    #[test]
    fn ini_read_strips_the_bom() {
        let p = std::env::temp_dir().join(format!("opfor-bots-ini-{}.ini", std::process::id()));
        std::fs::write(&p, b"\xEF\xBB\xBF[dev]\nx = 1\n").unwrap();
        assert_eq!(ini_read(&p), "[dev]\nx = 1\n");
        let _ = std::fs::remove_file(&p);
        assert_eq!(ini_read(&p), "");
    }

    #[test]
    fn without_a_host_the_services_are_off() {
        assert_eq!(last_start_type(), None);
        assert_eq!(active_documents(), None);
        assert_eq!(active_kit_count(), None);
        assert_eq!(active_mode(), None);
        assert!(!request_lcvp_release([0.0; 3]));
        assert!(unsafe { install_detour(0x0040_1000, &[0x90; 5], std::ptr::null()) }.is_none());
    }
}
