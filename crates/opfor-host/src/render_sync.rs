//! The render dispatch's UI wait taken out of the display lock (round BC1FIX1, VR4-BC1-2).
//!
//! In a threaded frame (render manager byte +0x9DC set, the in-level default) the client render 0x540D00 starts the
//! `uiUpdate` job (0x909650, job function 0x8FE980) and does not wait for it before the `renderDispatch` job
//! (0x5CA820 -> 0x5C9B40). For each of its five UI layers the dispatch takes the display object's lock (the object at
//! 0x1572A60, vtable +0x18; a critical section at +0x50) at 0x5CA178 and calls the layer's vtable +0x14. For the UI
//! manager's layer that is 0x8FEB30, which spins (0xA32070 / 0xA30730) until the `uiUpdate` job is done (flag
//! UI layer +0x41530, job handle +0x41540) - while the lock is held. The `uiUpdate` job's HUD update (0x785140 ->
//! 0x94F4E0) takes the same lock at 0x94F9CB every frame. When the dispatch reaches 0x5CA178 before the HUD update
//! has passed its locked section, the two jobs wait on each other for ever: VR4's nine BFBC1 freezes (SP_06 - SP_08,
//! Harbour, Ignition, Monastery, the menu's quick match) all show that pair (the display lock's owner is the
//! dispatch's worker, the `uiUpdate` worker waits at 0x9D8148, the main thread waits for the dispatch at 0x5D1CBE).
//!
//! The fix keeps DICE's order of work and only moves the wait: the detour at 0x5CA178 runs 0x8FEB30's own wait before
//! the lock is taken, so 0x8FEB30's check finds the job done and the HUD update can always take the lock. It waits
//! only when the layer's vtable +0x14 is 0x8FEB30 and the job is still pending: otherwise it is the original
//! `mov esi, [0x1572A60]`. The race is DICE's (stock BFBC2 has the same code); BFBC1's lighter render (no terrain)
//! reaches the lock early far more often, so the fix is installed in every era.

#[cfg(target_arch = "x86")]
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

/// `mov esi, dword ptr [0x1572A60]` in 0x5C9B40's UI-layer loop, right before the display lock (vtable +0x18).
pub const DISPATCH_UI_LOCK_SITE: usize = 0x005C_A178;
/// The site's original bytes (one 6-byte instruction).
pub const DISPATCH_UI_LOCK_PROLOGUE: [u8; 6] = [0x8B, 0x35, 0x60, 0x2A, 0x57, 0x01];
/// Where 0x5C9B40 continues (`mov edx, [esi]`).
const DISPATCH_UI_LOCK_CONT: usize = 0x005C_A17E;
/// The UI manager layer's vtable +0x14: waits for `uiUpdate`, then draws the UI.
const UI_LAYER_DRAW: usize = 0x008F_EB30;
/// The display object (its lock is vtable +0x18 / +0x1C).
const DISPLAY_OBJECT: usize = 0x0157_2A60;
/// Job handle "is done" (thiscall, no arguments, returns al).
const JOB_IS_DONE: usize = 0x00A3_2070;
/// The job scheduler's yield / run-one-job (thiscall, one argument, `ret 4`); scheduler pointer at 0x1562D3C.
const JOB_YIELD: usize = 0x00A3_0730;
const JOB_SCHEDULER: usize = 0x0156_2D3C;

/// Frames in which the wait had to run outside the lock (each one a freeze before this fix, if the HUD update was
/// not yet past its locked section).
static WAITS: AtomicU32 = AtomicU32::new(0);

/// The waits so far, for the host log.
#[must_use]
pub fn waits() -> u32 {
    WAITS.load(Ordering::Relaxed)
}

/// One log line when the wait ran at least once.
#[must_use]
pub fn report_line() -> Option<String> {
    let n = waits();
    (n > 0).then(|| {
        format!(
            "render_sync: uiUpdate waited for outside the display lock at 0x{DISPATCH_UI_LOCK_SITE:08X}: {n} frame(s)"
        )
    })
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn note_wait() {
    WAITS.fetch_add(1, Ordering::Relaxed);
}

/// At 0x5CA178: `[esp+0x1C]` points at the current UI layer slot (non-null, checked at 0x5CA173).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn dispatch_ui_lock_entry() {
    std::arch::naked_asm!(
        "pushad",
        "pushfd",
        // pushad (0x20) + pushfd (4): the caller's [esp+0x1C] is at [esp+0x40]
        "mov eax, dword ptr [esp + 0x40]",
        "mov ecx, dword ptr [eax]",
        "test ecx, ecx",
        "jz 3f",
        "mov eax, dword ptr [ecx]",
        "cmp dword ptr [eax + 0x14], {draw}",
        "jne 3f",
        "cmp byte ptr [ecx + 0x41530], 0",
        "je 3f",
        "lea edi, [ecx + 0x41540]",
        "mov ecx, edi",
        "mov eax, {is_done}",
        "call eax",
        "test al, al",
        "jnz 3f",
        "call {note}",
        "2:",
        "mov ecx, dword ptr [{sched}]",
        "push 1",
        "mov eax, {yield_}",
        "call eax",
        "mov ecx, edi",
        "mov eax, {is_done}",
        "call eax",
        "test al, al",
        "jz 2b",
        "3:",
        "popfd",
        "popad",
        "mov esi, dword ptr [{display}]",
        "push {cont}",
        "ret",
        draw = const UI_LAYER_DRAW,
        is_done = const JOB_IS_DONE,
        yield_ = const JOB_YIELD,
        sched = const JOB_SCHEDULER,
        display = const DISPLAY_OBJECT,
        cont = const DISPATCH_UI_LOCK_CONT,
        note = sym note_wait,
    );
}

/// Install the detour (every era). Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install() -> (usize, usize) {
    let ok = unsafe {
        crate::hooks::install_detour(
            DISPATCH_UI_LOCK_SITE,
            &DISPATCH_UI_LOCK_PROLOGUE,
            dispatch_ui_lock_entry as *const c_void,
        )
    }
    .is_some();
    crate::log_line(&format!(
        "render_sync: renderDispatch UI wait moved out of the display lock @ 0x{DISPATCH_UI_LOCK_SITE:08X}: {ok}"
    ));
    (usize::from(ok), 1)
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install() -> (usize, usize) {
    (0, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_bytes_are_one_instruction_reading_the_display_object() {
        // mov esi, dword ptr [0x01572A60]
        assert_eq!(DISPATCH_UI_LOCK_PROLOGUE[..2], [0x8B, 0x35]);
        assert_eq!(
            u32::from_le_bytes(DISPATCH_UI_LOCK_PROLOGUE[2..6].try_into().unwrap()) as usize,
            DISPLAY_OBJECT
        );
        assert_eq!(
            DISPATCH_UI_LOCK_SITE + DISPATCH_UI_LOCK_PROLOGUE.len(),
            DISPATCH_UI_LOCK_CONT
        );
    }

    #[test]
    fn report_line_only_after_a_wait() {
        assert!(report_line().is_none() || waits() > 0);
    }
}
