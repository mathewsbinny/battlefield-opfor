//! The swap chain's containing output found without leaking DXGI outputs (round ONS-LEAK-1).
//!
//! 0x9E07F0 (thiscall on the D3D11 renderer, no arguments, returns `al`) picks the output that holds the game window's
//! centre: it releases the output kept at renderer +0x74, reads the window rectangle (`GetWindowRect` of the window at
//! +0x160), walks the adapter at +0x70 with `IDXGIAdapter::EnumOutputs` (vtable +0x1C) until `DXGI_ERROR_NOT_FOUND`,
//! and for each output reads `IDXGIOutput::GetDesc` (vtable +0x1C; `DesktopCoordinates` at +0x40). The first output
//! whose desktop rectangle holds the centre (half-open: left/top in, right/bottom out; the centre is
//! `(left + right) / 2`, `(top + bottom) / 2` truncated toward zero) is kept at +0x74; with none, output 0 is kept.
//! It returns 0 only when output 0 does not exist.
//!
//! DICE's code leaks: it never releases an output that does not hold the centre, and it `AddRef`s the one it keeps on
//! top of the reference `EnumOutputs` already gave it, so every call leaks at least one 12,808-byte DXGI output. The
//! per-frame present (0x9EEA30) calls it each time it tries to enter fullscreen, which it does every frame while the
//! window counts as active (0x155D024, set by `WM_ACTIVATE`) but fullscreen is not reached
//! (`SetFullscreenState` at 0x9D801E fails while another program holds the foreground). A game started behind another
//! window therefore grew by ~0.5-2 MB/s until the 32-bit process ran out of memory (VS-ONS-0: 0xC0000409 at ~16 min).
//!
//! The detour replaces 0x9E07F0 with the same walk and the same result, with the references counted: the kept output
//! holds the one reference `EnumOutputs` gave, every other output is released. An enumeration error other than
//! `DXGI_ERROR_NOT_FOUND` ends the walk (DICE's loop would read the previous output again). The previous kept output
//! is released only when a new one replaces it: if `EnumOutputs(0)` then also fails with an error other than
//! `DXGI_ERROR_NOT_FOUND`, the previous output stays at +0x74 (all four callers ignore `al`, and two of the readers of
//! +0x74 dereference it unchecked, so a null there would crash; DICE's stale pointer stayed alive only through its
//! leak). No realistic trigger is known. DICE's per-frame retry of fullscreen behind another window is held by
//! fullscreen_focus.rs (ONS-FOCUS-1).

#[cfg(target_arch = "x86")]
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

/// 0x9E07F0's entry: `sub esp, 0x70` / `push ebx` / `push esi`.
pub const FIND_OUTPUT_FN: usize = 0x009E_07F0;
/// The entry's original bytes.
pub const FIND_OUTPUT_PROLOGUE: [u8; 5] = [0x83, 0xEC, 0x70, 0x53, 0x56];
/// Renderer fields: the adapter, the kept output, the window.
const ADAPTER_OFF: usize = 0x70;
const OUTPUT_OFF: usize = 0x74;
const HWND_OFF: usize = 0x160;
/// `DXGI_ERROR_NOT_FOUND`.
const DXGI_ERROR_NOT_FOUND: i32 = 0x887A_0002_u32 as i32;
/// `DXGI_OUTPUT_DESC` (0x5C bytes): `DesktopCoordinates` at +0x40.
const OUTPUT_DESC_SIZE: usize = 0x5C;
const DESKTOP_COORDS_OFF: usize = 0x40;

/// Calls of the detour, and outputs released that DICE's code would have leaked.
static CALLS: AtomicU32 = AtomicU32::new(0);
static RELEASED: AtomicU32 = AtomicU32::new(0);
/// The four calls of 0x9E07F0 in the image: swap-chain create, the mode/resize path of the present, the present's
/// fullscreen retry, renderer init.
pub const CALL_SITES: [usize; 4] = [0x009E_0FE8, 0x009E_EB00, 0x009E_EBA9, 0x009F_BF30];
/// Calls per site in `CALL_SITES` order, then any other return address.
static BY_SITE: [AtomicU32; 5] = [const { AtomicU32::new(0) }; 5];

/// The `BY_SITE` slot of a return address (`call rel32` is 5 bytes).
#[must_use]
pub fn site_slot(return_address: usize) -> usize {
    CALL_SITES
        .iter()
        .position(|&s| s + 5 == return_address)
        .unwrap_or(CALL_SITES.len())
}

/// A Win32 `RECT`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// 0x9E07F0's test: does the output's desktop rectangle hold the window's centre?
#[must_use]
pub fn holds_centre(window: Rect, desktop: Rect) -> bool {
    let cx = window.left.wrapping_add(window.right) / 2;
    let cy = window.top.wrapping_add(window.bottom) / 2;
    cx >= desktop.left && cy >= desktop.top && cx < desktop.right && cy < desktop.bottom
}

/// The detour's counts, for the host log.
#[must_use]
pub fn report_line() -> Option<String> {
    let calls = CALLS.load(Ordering::Relaxed);
    (calls > 0).then(|| {
        let mut by_site: Vec<String> = CALL_SITES
            .iter()
            .zip(&BY_SITE)
            .map(|(s, n)| format!("0x{s:08X} {}", n.load(Ordering::Relaxed)))
            .collect();
        by_site.push(format!("other {}", BY_SITE[CALL_SITES.len()].load(Ordering::Relaxed)));
        format!(
            "output_ref: containing output looked up {calls} time(s) at 0x{FIND_OUTPUT_FN:08X} (DICE's code leaked at least one output reference per lookup); {} non-matching output(s) released; by call site: {}",
            RELEASED.load(Ordering::Relaxed),
            by_site.join(", ")
        )
    })
}

#[cfg(target_arch = "x86")]
unsafe extern "system" {
    fn GetWindowRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
}

#[cfg(target_arch = "x86")]
unsafe fn vcall_release(obj: *mut c_void) {
    type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
    let vt = unsafe { *(obj as *const *const usize) };
    let f: ReleaseFn = unsafe { std::mem::transmute(*vt.add(2)) };
    unsafe { f(obj) };
}

#[cfg(target_arch = "x86")]
unsafe fn enum_outputs(adapter: *mut c_void, i: u32, out: &mut *mut c_void) -> i32 {
    type EnumFn = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    let vt = unsafe { *(adapter as *const *const usize) };
    let f: EnumFn = unsafe { std::mem::transmute(*vt.add(0x1C / 4)) };
    unsafe { f(adapter, i, out) }
}

#[cfg(target_arch = "x86")]
unsafe fn output_desktop(output: *mut c_void) -> Option<Rect> {
    type GetDescFn = unsafe extern "system" fn(*mut c_void, *mut u8) -> i32;
    let vt = unsafe { *(output as *const *const usize) };
    let f: GetDescFn = unsafe { std::mem::transmute(*vt.add(0x1C / 4)) };
    let mut desc = [0u8; OUTPUT_DESC_SIZE];
    if unsafe { f(output, desc.as_mut_ptr()) } < 0 {
        return None;
    }
    let r = |o: usize| i32::from_le_bytes(desc[o..o + 4].try_into().unwrap_or([0; 4]));
    Some(Rect {
        left: r(DESKTOP_COORDS_OFF),
        top: r(DESKTOP_COORDS_OFF + 4),
        right: r(DESKTOP_COORDS_OFF + 8),
        bottom: r(DESKTOP_COORDS_OFF + 12),
    })
}

/// 0x9E07F0 with its references counted (see the module text). `renderer` is the thiscall `this`.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn find_output_impl(renderer: usize, return_address: usize) -> u8 {
    CALLS.fetch_add(1, Ordering::Relaxed);
    BY_SITE[site_slot(return_address)].fetch_add(1, Ordering::Relaxed);
    let kept = (renderer + OUTPUT_OFF) as *mut *mut c_void;
    // DICE releases the kept output at entry; here it is released only once a new one replaces it (see `replace`)
    let previous = unsafe { *kept };
    // store `new` (one reference, now owned by +0x74) and drop the previous output's reference
    let replace = |new: *mut c_void| unsafe {
        *kept = new;
        if !previous.is_null() {
            vcall_release(previous);
        }
    };
    let mut window = Rect::default();
    unsafe { GetWindowRect(*((renderer + HWND_OFF) as *const *mut c_void), &mut window) };
    let adapter = unsafe { *((renderer + ADAPTER_OFF) as *const *mut c_void) };
    let mut i = 0u32;
    loop {
        let mut out = std::ptr::null_mut();
        let hr = unsafe { enum_outputs(adapter, i, &mut out) };
        if hr < 0 || out.is_null() {
            break;
        }
        // DICE ignores GetDesc's result: a failed one leaves its buffer as it was, here an empty rectangle
        let desktop = unsafe { output_desktop(out) }.unwrap_or_default();
        if holds_centre(window, desktop) {
            replace(out);
            return 1;
        }
        unsafe { vcall_release(out) };
        RELEASED.fetch_add(1, Ordering::Relaxed);
        i += 1;
    }
    let mut out = std::ptr::null_mut();
    let hr = unsafe { enum_outputs(adapter, 0, &mut out) };
    if hr == DXGI_ERROR_NOT_FOUND {
        // no outputs at all: DICE's result (+0x74 null, 0)
        replace(std::ptr::null_mut());
        return 0;
    }
    if hr >= 0 && !out.is_null() {
        replace(out);
        return 1;
    }
    // EnumOutputs failed with another error twice: keep the previous output (its reference is still held) rather
    // than leave +0x74 null, which 0x9E0920 and 0x9F72F0 dereference without a check; 0 when there was none
    u8::from(!previous.is_null())
}

/// thiscall entry (ecx = renderer, no stack arguments, result in `al`; eax is the result register, so it is free).
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
unsafe extern "C" fn find_output_entry() {
    std::arch::naked_asm!(
        "mov eax, [esp]",
        "push eax",
        "push ecx",
        "call {imp}",
        "add esp, 8",
        "ret",
        imp = sym find_output_impl,
    );
}

/// Install the detour (every era: the renderer is shared). Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install() -> (usize, usize) {
    let ok = unsafe {
        crate::hooks::install_detour(
            FIND_OUTPUT_FN,
            &FIND_OUTPUT_PROLOGUE,
            find_output_entry as *const c_void,
        )
    }
    .is_some();
    crate::log_line(&format!(
        "output_ref: containing-output lookup without leaked DXGI outputs @ 0x{FIND_OUTPUT_FN:08X}: {ok}"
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

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn centre_is_tested_half_open_like_dice() {
        let screen = r(0, 0, 1920, 1080);
        assert!(holds_centre(r(0, 0, 1920, 1080), screen));
        // centre (1920, 540): right edge is outside
        assert!(!holds_centre(r(960, 0, 2880, 1080), screen));
        assert!(holds_centre(r(959, 0, 2880, 1080), screen));
        // a second monitor to the left
        assert!(holds_centre(r(-1900, 100, -100, 900), r(-1920, 0, 0, 1080)));
        assert!(!holds_centre(r(-1900, 100, -100, 900), screen));
    }

    #[test]
    fn centre_truncates_toward_zero() {
        // (-3 + 0) / 2 = -1 (cdq; sub; sar), not -2
        assert!(holds_centre(r(-3, -3, 0, 0), r(-1, -1, 5, 5)));
        assert!(!holds_centre(r(-3, -3, 0, 0), r(0, 0, 5, 5)));
    }

    #[test]
    fn prologue_is_the_entry_of_the_lookup() {
        // sub esp, 0x70; push ebx; push esi
        assert_eq!(FIND_OUTPUT_PROLOGUE, [0x83, 0xEC, 0x70, 0x53, 0x56]);
        assert_eq!(DXGI_ERROR_NOT_FOUND as u32, 0x887A_0002);
    }

    #[test]
    fn report_only_after_a_call() {
        // no test calls the detour, so this test alone moves the counters
        assert_eq!(CALLS.load(Ordering::Relaxed), 0);
        assert!(report_line().is_none());
        CALLS.store(3, Ordering::Relaxed);
        RELEASED.store(2, Ordering::Relaxed);
        let line = report_line();
        CALLS.store(0, Ordering::Relaxed);
        RELEASED.store(0, Ordering::Relaxed);
        let line = line.expect("a report after a call");
        assert!(line.contains("looked up 3 time(s) at 0x009E07F0"), "{line}");
        assert!(line.contains("2 non-matching output(s) released"), "{line}");
        assert!(line.contains("0x009EEBA9 0") && line.ends_with("other 0"), "{line}");
    }

    #[test]
    fn return_addresses_map_to_their_call_sites() {
        assert_eq!(site_slot(0x009E_0FED), 0);
        assert_eq!(site_slot(0x009E_EB05), 1);
        assert_eq!(site_slot(0x009E_EBAE), 2);
        assert_eq!(site_slot(0x009F_BF35), 3);
        assert_eq!(site_slot(0x009E_EBA9), 4);
    }
}
