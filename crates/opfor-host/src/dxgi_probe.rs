//! `[debug] dxgi_output_probe = true` (ONS-LEAK-1): who asks DXGI for outputs, and how often.
//!
//! VS-ONS-0's Onslaught session grew ~2 MB/s until the 32-bit process ran out of memory. Full dumps (ONS-LEAK-1) put
//! all of the growth in one kind of heap block: 12,808-byte DXGI output objects (`\\.\DISPLAY1`, 1920 x 1080), each
//! held by one reference that nobody releases, ~100 new ones a second. The probe patches the shared DXGI vtables
//! (as the `Present` hook does) for the calls that hand out an output or touch the fullscreen state, and counts the
//! calls per caller return address; a summary goes to the host log every 10 s while the counts move.
//!
//! Slots: `IDXGISwapChain` 10 `SetFullscreenState`, 11 `GetFullscreenState`, 15 `GetContainingOutput`;
//! `IDXGIAdapter` 7 `EnumOutputs`.

#![cfg(target_arch = "x86")]

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

static ORIG_SET_FS: AtomicUsize = AtomicUsize::new(0);
static ORIG_GET_FS: AtomicUsize = AtomicUsize::new(0);
static ORIG_GCO: AtomicUsize = AtomicUsize::new(0);
static ORIG_ENUM_OUT: AtomicUsize = AtomicUsize::new(0);

const NAMES: [&str; 4] = [
    "SwapChain::SetFullscreenState",
    "SwapChain::GetFullscreenState",
    "SwapChain::GetContainingOutput",
    "Adapter::EnumOutputs",
];

struct Counts {
    by_site: BTreeMap<(u8, usize), u64>,
    logged: BTreeMap<(u8, usize), u64>,
    last: Option<Instant>,
}

static COUNTS: Mutex<Counts> = Mutex::new(Counts {
    by_site: BTreeMap::new(),
    logged: BTreeMap::new(),
    last: None,
});

#[repr(C)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

const IID_IDXGI_DEVICE: Guid = Guid {
    d1: 0x54EC_77FA,
    d2: 0x1377,
    d3: 0x44E6,
    d4: [0x8C, 0x32, 0x88, 0xFD, 0x5F, 0x44, 0xC8, 0x4C],
};

/// One call: count it under its caller; every 10 s, log the sites whose count moved.
unsafe extern "C" fn note(slot: u32, ret: usize) {
    let Ok(mut c) = COUNTS.try_lock() else { return };
    *c.by_site.entry((slot as u8, ret)).or_insert(0) += 1;
    let now = Instant::now();
    let due = c.last.is_none_or(|t| now.duration_since(t).as_secs() >= 10);
    if !due {
        return;
    }
    c.last = Some(now);
    let mut lines = Vec::new();
    let moved: Vec<((u8, usize), u64)> = c.by_site.iter().map(|(k, v)| (*k, *v)).collect();
    for (k, v) in moved {
        let before = c.logged.get(&k).copied().unwrap_or(0);
        if v != before {
            lines.push(format!(
                "dxgi_probe: {} from 0x{:08X}: {v} calls (+{})",
                NAMES.get(k.0 as usize).unwrap_or(&"?"),
                k.1,
                v - before
            ));
            c.logged.insert(k, v);
        }
    }
    drop(c);
    for l in lines {
        crate::log_line(&l);
    }
}

macro_rules! thunk {
    ($name:ident, $slot:expr, $orig:ident) => {
        #[unsafe(naked)]
        unsafe extern "C" fn $name() {
            std::arch::naked_asm!(
                "push dword ptr [esp]", // the caller's return address
                "push {slot}",
                "call {note}",
                "add esp, 8",
                "jmp dword ptr [{orig}]",
                slot = const $slot,
                note = sym note,
                orig = sym $orig,
            );
        }
    };
}

thunk!(thunk_set_fs, 0, ORIG_SET_FS);
thunk!(thunk_get_fs, 1, ORIG_GET_FS);
thunk!(thunk_gco, 2, ORIG_GCO);
thunk!(thunk_enum_out, 3, ORIG_ENUM_OUT);

unsafe fn patch(vtbl: *const usize, idx: usize, orig: &AtomicUsize, thunk: usize, what: &str) {
    let slot = unsafe { vtbl.add(idx) } as usize;
    let old = unsafe { *(slot as *const usize) };
    orig.store(old, Ordering::Release);
    if unsafe { crate::hooks::write_code(slot, &thunk.to_le_bytes()) } {
        crate::log_line(&format!(
            "dxgi_probe: {what} vtable[{idx}] @ 0x{slot:08X} (orig=0x{old:08X})"
        ));
    }
}

/// Called with the `Present` hook's dummy swap chain and device, before they are released.
pub unsafe fn install(sc: *mut c_void, dev: *mut c_void) {
    let scv = unsafe { *(sc as *const *const usize) };
    unsafe {
        patch(scv, 10, &ORIG_SET_FS, thunk_set_fs as *const () as usize, NAMES[0]);
        patch(scv, 11, &ORIG_GET_FS, thunk_get_fs as *const () as usize, NAMES[1]);
        patch(scv, 15, &ORIG_GCO, thunk_gco as *const () as usize, NAMES[2]);
    }
    // the adapter: device -> IDXGIDevice (QueryInterface, vtable[0]) -> GetAdapter (vtable[7])
    type QiFn = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type GetAdapterFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
    let dv = unsafe { *(dev as *const *const usize) };
    let qi: QiFn = unsafe { std::mem::transmute(*dv) };
    let mut dxgi_dev = std::ptr::null_mut();
    if unsafe { qi(dev, &IID_IDXGI_DEVICE, &mut dxgi_dev) } < 0 || dxgi_dev.is_null() {
        crate::log_line("dxgi_probe: no IDXGIDevice");
        return;
    }
    let ddv = unsafe { *(dxgi_dev as *const *const usize) };
    let get_adapter: GetAdapterFn = unsafe { std::mem::transmute(*ddv.add(7)) };
    let mut adapter = std::ptr::null_mut();
    if unsafe { get_adapter(dxgi_dev, &mut adapter) } >= 0 && !adapter.is_null() {
        let av = unsafe { *(adapter as *const *const usize) };
        unsafe { patch(av, 7, &ORIG_ENUM_OUT, thunk_enum_out as *const () as usize, NAMES[3]) };
        let rel: ReleaseFn = unsafe { std::mem::transmute(*av.add(2)) };
        unsafe { rel(adapter) };
    }
    let rel: ReleaseFn = unsafe { std::mem::transmute(*ddv.add(2)) };
    unsafe { rel(dxgi_dev) };
}
