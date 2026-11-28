//! The game window's thread services the messages DXGI sends it while that thread waits on the
//! render job.
//!
//! Frostbite creates its window on the main thread (`CreateWindowExA` in `0x0056B6E0`, under the
//! client's main loop) and renders on a job worker: each frame the main thread waits for the
//! `renderDispatch` job in `0x00508CC0`, a spin that runs other ready jobs (`0x00A30730`), yields
//! with `SwitchToThread` and polls the job (`0x00A32070`). That wait never pumps messages.
//!
//! When the display mode changes (the `changeResolution` FSCommand, `0x00960F0D`, picks an adapter
//! mode and applies it), the worker's `IDXGISwapChain::Present` has to wait for the window's
//! thread: DXGI sends the window synchronous messages for the mode / window transition and blocks
//! until the owning thread processes them (the DXGI rule for swap chains whose window belongs to
//! another thread: that thread must keep processing messages). The owning thread is the main
//! thread, spinning in `0x00508CC0` for the very job that is blocked: a deadlock with a black
//! window that still answers `IsHungAppWindow` probes (the BF1943 boot hang of 2026-11-27).
//!
//! The fix: the payload's `SwitchToThread` import is resolved to [`hook_switch_to_thread`], which
//! on the window's thread first processes pending *sent* messages only
//! (`PeekMessageW(PM_NOREMOVE | PM_QS_SENDMESSAGE)`: no posted message is removed or reordered, so
//! the game's own pump still sees its input), then yields as before. On every other thread, and
//! when nothing was sent, it is a plain `SwitchToThread`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// `GetQueueStatus` / `PeekMessage` flag: a message sent by another thread or application.
pub const QS_SENDMESSAGE: u32 = 0x0040;
/// `PeekMessage`: leave posted messages in the queue.
pub const PM_NOREMOVE: u32 = 0x0000;
/// `PeekMessage`: process sent messages only.
pub const PM_QS_SENDMESSAGE: u32 = QS_SENDMESSAGE << 16;

static WINDOW_THREAD: AtomicU32 = AtomicU32::new(0);
static IN_PUMP: AtomicBool = AtomicBool::new(false);

/// Record the thread that created (and therefore owns) the game window; the first one wins.
pub fn note_window_thread(tid: u32) {
    let _ = WINDOW_THREAD.compare_exchange(0, tid, Ordering::AcqRel, Ordering::Acquire);
}

/// The game window's thread id, or 0 before the window exists.
pub fn window_thread() -> u32 {
    WINDOW_THREAD.load(Ordering::Acquire)
}

/// Whether a yield on thread `current` must first process sent messages: only on the window's
/// own thread, only when `GetQueueStatus(QS_SENDMESSAGE)` reports one waiting (its high word: the
/// messages currently in the queue), and never re-entrantly (a sent message's handler that itself
/// spins must not pump again inside itself).
#[must_use]
pub fn should_pump(current: u32, window: u32, queue_status: u32, nested: bool) -> bool {
    window != 0 && current == window && !nested && (queue_status >> 16) & QS_SENDMESSAGE != 0
}

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetQueueStatus(flags: u32) -> u32;
        pub fn PeekMessageW(
            msg: *mut c_void,
            hwnd: *mut c_void,
            min: u32,
            max: u32,
            remove: u32,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetCurrentThreadId() -> u32;
        pub fn SwitchToThread() -> i32;
    }
}

/// The calling thread's id.
#[cfg(windows)]
pub fn current_thread() -> u32 {
    unsafe { sys::GetCurrentThreadId() }
}

/// Process messages other threads sent to the window's thread, if this is that thread and any
/// are waiting. Returns whether it pumped.
#[cfg(windows)]
pub fn service_sent_messages() -> bool {
    let window = window_thread();
    if window == 0 {
        return false;
    }
    let current = current_thread();
    if current != window {
        return false;
    }
    let status = unsafe { sys::GetQueueStatus(QS_SENDMESSAGE) };
    if !should_pump(current, window, status, IN_PUMP.load(Ordering::Acquire)) {
        return false;
    }
    IN_PUMP.store(true, Ordering::Release);
    // MSG is 28 bytes on x86 (48 with the private field on x64); a larger buffer is harmless.
    let mut msg = [0u8; 64];
    // With PM_QS_SENDMESSAGE, PeekMessage delivers the pending sent messages to their window
    // procedures before it returns; no posted message is retrieved.
    unsafe {
        sys::PeekMessageW(
            msg.as_mut_ptr().cast(),
            std::ptr::null_mut(),
            0,
            0,
            PM_NOREMOVE | PM_QS_SENDMESSAGE,
        );
    }
    IN_PUMP.store(false, Ordering::Release);
    true
}

/// The payload's `KERNEL32!SwitchToThread`: service sent messages on the window's thread, then yield.
///
/// # Safety
/// Called by the mapped Frostbite image through its import table, like `SwitchToThread`.
#[cfg(windows)]
pub unsafe extern "system" fn hook_switch_to_thread() -> i32 {
    let _ = service_sent_messages();
    unsafe { sys::SwitchToThread() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SENT: u32 = QS_SENDMESSAGE << 16;

    #[test]
    fn pumps_only_on_the_window_thread_with_a_sent_message() {
        assert!(should_pump(7, 7, SENT, false));
        // another thread (the render worker, the job workers) never pumps
        assert!(!should_pump(8, 7, SENT, false));
        // no window yet
        assert!(!should_pump(7, 0, SENT, false));
        // nothing sent (only posted input, timers ...): leave the queue to the game's own pump
        assert!(!should_pump(7, 7, 0x00FF_0000 & !SENT, false));
        // QS_SENDMESSAGE only in the low word ("added since the last call") is not a waiting message
        assert!(!should_pump(7, 7, QS_SENDMESSAGE, false));
        // never inside a sent message's own handler
        assert!(!should_pump(7, 7, SENT, true));
    }

    #[test]
    fn the_flags_are_the_win32_values() {
        assert_eq!(QS_SENDMESSAGE, 0x40);
        assert_eq!(PM_QS_SENDMESSAGE, 0x0040_0000);
        assert_eq!(PM_NOREMOVE, 0);
    }

    #[test]
    fn the_first_window_thread_wins() {
        // the static is process-wide; this test is the only writer
        note_window_thread(41);
        note_window_thread(42);
        assert_eq!(window_thread(), 41);
    }
}
