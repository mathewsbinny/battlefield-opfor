//! A watchdog for the main menu's intro list, which must end in `exitIntroState`.
//!
//! After `legalDone` every game's menu waits for the engine event `exitIntroState` (round MC0).
//! Its sender is `0x00760270`, run every frame from the screen update `0x00764790`
//! (`this` = the main-menu screen; the UI manager is `[0x019A4CA8]`):
//! - nothing happens until the UI byte `+0x82CCC` is set (the `legalDone` case sets it);
//! - with the index `i` (UI `+0x82CC8`) at 0 it sends `enterIntroState`;
//! - while `i < n` (`n` = the screen's intro list, `+0x114`..`+0x118`, 12-byte entries) it plays
//!   entry `i` (`0x0075FE70`) once entry `i - 1` reports finished (`0x00F91E40`), and steps `i`;
//! - at `i == n`, once the last entry reports finished (or the list is empty), it stops the movies
//!   (`0x007438B0`, `0x00743A30`), steps `i` to `n + 1` and sends `exitIntroState`.
//!
//! An entry that never reports finished (a movie that is missing on PC, or a looping background
//! movie: BF1943's root sends `startBackgroundMovie` in frame 0, before legal, where BFBC2 sends
//! it only from `exitIntroState`) holds the menu on a black screen forever.
//!
//! The watchdog ([`Watchdog::poll`]): when the flag is set and the index has not moved for
//! [`SKIP_AFTER_SECS`], it asks the engine to skip the movie (`skipMovie`); if the index still has
//! not moved [`FORCE_AFTER_SECS`] after that, it ends the list the way `0x00760270` does (the index
//! to `n + 1`, `exitIntroState`). It logs the list's entries when it acts.

use std::time::{Duration, Instant};

/// Seconds without progress before `skipMovie`.
pub const SKIP_AFTER_SECS: u64 = 10;
/// Seconds without progress, after the skip, before the list is ended by the host.
pub const FORCE_AFTER_SECS: u64 = 8;

/// What the watchdog asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kick {
    /// Send the engine command `skipMovie`.
    Skip,
    /// End the list: the index to `n + 1`, then the event `exitIntroState`.
    Force,
}

/// The watchdog's state across frames.
#[derive(Debug, Default)]
pub struct Watchdog {
    last_index: Option<u32>,
    since: Option<Instant>,
    skipped_at: Option<Instant>,
    done: bool,
}

impl Watchdog {
    /// One frame: `flag` = UI `+0x82CCC`, `index` = UI `+0x82CC8`, `count` = the list's length.
    pub fn poll(&mut self, flag: bool, index: u32, count: u32, now: Instant) -> Option<Kick> {
        if self.done || !flag {
            return None;
        }
        if index > count {
            // exitIntroState went out
            self.done = true;
            return None;
        }
        if self.last_index != Some(index) {
            self.last_index = Some(index);
            self.since = Some(now);
            self.skipped_at = None;
            return None;
        }
        let since = *self.since.get_or_insert(now);
        match self.skipped_at {
            None if now.duration_since(since) >= Duration::from_secs(SKIP_AFTER_SECS) => {
                self.skipped_at = Some(now);
                Some(Kick::Skip)
            }
            Some(t) if now.duration_since(t) >= Duration::from_secs(FORCE_AFTER_SECS) => {
                self.done = true;
                Some(Kick::Force)
            }
            _ => None,
        }
    }

    /// Whether the intro has ended (seen or forced).
    #[cfg(test)]
    #[must_use]
    pub fn done(&self) -> bool {
        self.done
    }
}

#[cfg(target_arch = "x86")]
pub mod engine {
    //! Reads of the UI manager and the main-menu screen, through `ReadProcessMemory` on our own
    //! process (a wrong pointer reads as `None`, never a fault).
    use std::ffi::c_void;

    pub const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
    pub const INTRO_FLAG: usize = 0x82CCC;
    pub const INTRO_INDEX: usize = 0x82CC8;
    pub const LIST_BEGIN: usize = 0x114;
    pub const LIST_END: usize = 0x118;
    pub const ENTRY_SIZE: usize = 12;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn ReadProcessMemory(
            p: *mut c_void,
            addr: *const c_void,
            buf: *mut c_void,
            n: usize,
            read: *mut usize,
        ) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn WriteProcessMemory(
            p: *mut c_void,
            addr: *mut c_void,
            buf: *const c_void,
            n: usize,
            written: *mut usize,
        ) -> i32;
    }

    pub fn read_bytes(addr: usize, n: usize) -> Option<Vec<u8>> {
        if addr < 0x10000 {
            return None;
        }
        let mut buf = vec![0u8; n];
        let mut got = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                GetCurrentProcess(),
                addr as *const c_void,
                buf.as_mut_ptr().cast(),
                n,
                &mut got,
            )
        };
        (ok != 0 && got == n).then_some(buf)
    }

    pub fn read_u32(addr: usize) -> Option<u32> {
        read_bytes(addr, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn write_u32(addr: usize, v: u32) -> bool {
        let mut put = 0usize;
        let b = v.to_le_bytes();
        unsafe {
            WriteProcessMemory(
                GetCurrentProcess(),
                addr as *mut c_void,
                b.as_ptr().cast(),
                4,
                &mut put,
            ) != 0
                && put == 4
        }
    }

    pub fn ui() -> Option<usize> {
        read_u32(UI_MANAGER_GLOBAL)
            .map(|v| v as usize)
            .filter(|&v| v >= 0x10000)
    }

    /// (flag, index) from the UI manager.
    pub fn intro_state(ui: usize) -> Option<(bool, u32)> {
        let flag = read_bytes(ui + INTRO_FLAG, 1)?[0] != 0;
        Some((flag, read_u32(ui + INTRO_INDEX)?))
    }

    /// The screen's intro list: (count, raw entries); `None` when it does not look like one.
    pub fn intro_list(screen: usize) -> Option<(u32, Vec<[u32; 3]>)> {
        let b = read_u32(screen + LIST_BEGIN)? as usize;
        let e = read_u32(screen + LIST_END)? as usize;
        if b == 0 && e == 0 {
            return Some((0, Vec::new()));
        }
        if e < b || !(e - b).is_multiple_of(ENTRY_SIZE) || (e - b) / ENTRY_SIZE > 64 {
            return None;
        }
        let n = (e - b) / ENTRY_SIZE;
        let raw = read_bytes(b, n * ENTRY_SIZE)?;
        let entries = raw
            .as_chunks::<ENTRY_SIZE>()
            .0
            .iter()
            .map(|c| {
                [
                    u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                    u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
                    u32::from_le_bytes([c[8], c[9], c[10], c[11]]),
                ]
            })
            .collect();
        Some((n as u32, entries))
    }

    /// A word of an entry shown as a C string if it points at one.
    pub fn as_cstr(p: u32) -> Option<String> {
        let b = read_bytes(p as usize, 96)?;
        let n = b.iter().position(|&x| x == 0)?;
        let s = &b[..n];
        (n >= 3 && s.iter().all(|c| (0x20..0x7F).contains(c)))
            .then(|| String::from_utf8_lossy(s).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_progressing_list_is_left_alone() {
        let mut w = Watchdog::default();
        let t = Instant::now();
        assert_eq!(w.poll(false, 0, 2, t), None);
        for (k, i) in [0u32, 1, 2].iter().enumerate() {
            let at = t + Duration::from_secs(k as u64 * 4);
            assert_eq!(w.poll(true, *i, 2, at), None);
            assert_eq!(w.poll(true, *i, 2, at + Duration::from_secs(3)), None);
        }
        assert_eq!(w.poll(true, 3, 2, t + Duration::from_secs(20)), None);
        assert!(w.done());
        assert_eq!(
            w.poll(true, 0, 2, t + Duration::from_secs(60)),
            None,
            "never again after the exit"
        );
    }

    #[test]
    fn a_stalled_entry_is_skipped_then_forced() {
        let mut w = Watchdog::default();
        let t = Instant::now();
        assert_eq!(w.poll(true, 1, 2, t), None);
        assert_eq!(
            w.poll(true, 1, 2, t + Duration::from_secs(SKIP_AFTER_SECS - 1)),
            None
        );
        assert_eq!(
            w.poll(true, 1, 2, t + Duration::from_secs(SKIP_AFTER_SECS)),
            Some(Kick::Skip)
        );
        assert_eq!(
            w.poll(true, 1, 2, t + Duration::from_secs(SKIP_AFTER_SECS + 1)),
            None
        );
        assert_eq!(
            w.poll(
                true,
                1,
                2,
                t + Duration::from_secs(SKIP_AFTER_SECS + FORCE_AFTER_SECS)
            ),
            Some(Kick::Force)
        );
        assert!(w.done());
    }

    #[test]
    fn a_skip_that_works_restarts_the_clock() {
        let mut w = Watchdog::default();
        let t = Instant::now();
        let _ = w.poll(true, 0, 1, t);
        assert_eq!(
            w.poll(true, 0, 1, t + Duration::from_secs(SKIP_AFTER_SECS)),
            Some(Kick::Skip)
        );
        // the skip moved the list on
        assert_eq!(
            w.poll(true, 1, 1, t + Duration::from_secs(SKIP_AFTER_SECS + 1)),
            None
        );
        assert_eq!(
            w.poll(true, 1, 1, t + Duration::from_secs(SKIP_AFTER_SECS + 2)),
            None
        );
    }
}
