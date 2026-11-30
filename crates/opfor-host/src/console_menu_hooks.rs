//! Console menu host hooks (`HK3`): the hook foundation for `XBM2` / `XBM3` / `XBM8` / `HK4`.
//!
//! Verified against `frostbite.bin` (BFBC2 PC build 795745):
//! - `MENU_CALLBACK_PTR` (`0x01BEAAF8`): BSS pointer to the active APT menu callback receiver.
//! - `HUD_GETTER_ADDR` (`0x00777B30`, prologue `55 8B EC 83 E4 F0`): HUD extern value getter.
//! - `GENERIC_GETTER_ADDR` (`0x0095A1B0`, prologue `55 8B EC 83 E4 F0`): menu generic extern getter.
//! - `EVENT_DRAIN_ADDR` (`0x00918E50`, prologue `51 53 8B D9 89 5C 24 04`): UI event drain/filter.
//! - `userLogin` / `settingsLoaded` senders: bridged through `crate::profile::send_simple_menu_event`
//!   (`0x00929A70`).
//!
//! Active only in console eras (`ModeId::Bfbc1` | `ModeId::Bf1943`); PC BFBC2 and Vietnam never
//! install these detours and pass through untouched.

#![allow(dead_code)]

#[cfg(target_arch = "x86")]
use std::ffi::{CStr, c_void};
#[cfg(target_arch = "x86")]
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use opfor_vfs::ModeId;

/// BSS global holding the active APT menu callback object pointer (`frostbite.bin` 795745).
pub const MENU_CALLBACK_PTR: usize = 0x01BE_AAF8;

/// HUD extern getter (`thiscall(this, const char* key, ...)`).
pub const HUD_GETTER_ADDR: usize = 0x0077_7B30;
/// Verified 6-byte prologue: `push ebp; mov ebp, esp; and esp, 0xFFFFFFF0`.
pub const HUD_GETTER_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];

/// Menu generic extern getter (`thiscall(this, const char* key, ...)`).
pub const GENERIC_GETTER_ADDR: usize = 0x0095_A1B0;
/// Verified 6-byte prologue: `push ebp; mov ebp, esp; and esp, 0xFFFFFFF0`.
pub const GENERIC_GETTER_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF0];

/// UI event drain / dispatch filter (`thiscall(this, ...)`).
pub const EVENT_DRAIN_ADDR: usize = 0x0091_8E50;
/// Verified 8-byte prologue: `push ecx; push ebx; mov ebx, ecx; mov [esp+4], ebx`.
pub const EVENT_DRAIN_PROLOGUE: [u8; 8] = [0x51, 0x53, 0x8B, 0xD9, 0x89, 0x5C, 0x24, 0x04];

/// `XBM6` BFBC1 mainmenu name site 1 (`0x009294E0 + 0xC`):
/// `mov dword ptr [esi + 0xC3F20], 0x0143BC84` (`"menu/main/mainmenu"`).
pub const MAINMENU_NAME_SITE_1: usize = 0x0092_94EC;
/// `XBM6` BFBC1 mainmenu name site 2 (`0x009098B0 + 0x8`):
/// `mov dword ptr [esi + 0xC3F20], 0x0143BC84` (`"menu/main/mainmenu"`).
pub const MAINMENU_NAME_SITE_2: usize = 0x0090_98B8;
/// Verified 10-byte instruction at both `XBM6` UI `+0xC3F20` name thunk sites.
pub const MAINMENU_NAME_ORIG: [u8; 10] = [0xC7, 0x86, 0x20, 0x3F, 0x0C, 0x00, 0x84, 0xBC, 0x43, 0x01];

/// Static NUL-terminated bundle names used when era-isolated `mainmenu_bc1` / `mainmenu_bf1943`
/// bundles are staged (`XBM5` / `XBM6`).
static MAINMENU_BC1_CSTR: &[u8] = b"menu/main/mainmenu_bc1\0";
static MAINMENU_BF1943_CSTR: &[u8] = b"menu/main/mainmenu_bf1943\0";

/// Build the 10-byte replacement instruction `mov dword ptr [esi + 0xC3F20], <ptr>` for `XBM5`/`XBM6`.
#[must_use]
pub fn build_mainmenu_name_patch(str_ptr: u32) -> [u8; 10] {
    let mut out = MAINMENU_NAME_ORIG;
    out[6..10].copy_from_slice(&str_ptr.to_le_bytes());
    out
}

/// True if the BFBC1 era has a dedicated `menu/main/mainmenu_bc1-00.fbrb` bundle staged (`XBM6`).
#[must_use]
pub fn has_bfbc1_named_mainmenu(root: &std::path::Path) -> bool {
    root.join("modules")
        .join("bfbc1")
        .join("menu")
        .join("main")
        .join("mainmenu_bc1-00.fbrb")
        .is_file()
}

/// True if the BF1943 era has a dedicated `menu/main/mainmenu_bf1943-00.fbrb` bundle staged (`XBM5`).
#[must_use]
pub fn has_bf1943_named_mainmenu(root: &std::path::Path) -> bool {
    root.join("modules")
        .join("bf1943")
        .join("menu")
        .join("main")
        .join("mainmenu_bf1943-00.fbrb")
        .is_file()
}

/// Active era tag stored for lock-free reads inside x86 detours (`0=Bfbc2, 1=Vietnam, 2=Bf1943, 3=Bfbc1`).
static ACTIVE_ERA: AtomicU8 = AtomicU8::new(0);

fn encode_mode(mode: ModeId) -> u8 {
    match mode {
        ModeId::Bfbc2 => 0,
        ModeId::Vietnam => 1,
        ModeId::Bf1943 => 2,
        ModeId::Bfbc1 => 3,
    }
}

fn decode_mode(v: u8) -> ModeId {
    match v {
        1 => ModeId::Vietnam,
        2 => ModeId::Bf1943,
        3 => ModeId::Bfbc1,
        _ => ModeId::Bfbc2,
    }
}

/// Decision for one UI event observed at `EVENT_DRAIN_ADDR` (`0x00918E50`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventFilterDecision {
    /// Forward unchanged to the engine's native drain.
    Pass,
    /// Suppress dead Xbox Live / marketplace / trial events in console eras.
    Drop,
    /// Remap a console event name to its PC equivalent.
    Remap(&'static str),
}

/// Filter a UI event name for the active era (`HK3` event filter).
#[must_use]
pub fn filter_event(mode: ModeId, event_name: &str) -> EventFilterDecision {
    if !matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return EventFilterDecision::Pass;
    }
    match event_name {
        // Dead Xbox Live / marketplace / trial / presence / couch / invite notifications
        // that stall or reset offline console menus (HK3 + LV1)
        "showMarketplace"
        | "trialExpired"
        | "liveDisconnected"
        | "storageDeviceRemoved"
        | "signInChanged"
        | "presenceDisconnected"
        | "userDisconnected"
        | "inviteReceived"
        | "couchInvite"
        | "partyInvite" => EventFilterDecision::Drop,
        // Console presence event remapped to offline-ready equivalent
        "presenceOffline" => EventFilterDecision::Remap("presenceConnected"),
        _ => EventFilterDecision::Pass,
    }
}

/// Constant console extern values answered by the `GENERIC_GETTER_ADDR` (`0x0095A1B0`) hook
/// (`XBM2` / `XBM3` baseline). Returns `None` to defer to Frostbite's native getter.
#[must_use]
pub fn generic_getter_override(mode: ModeId, key: &str) -> Option<&'static str> {
    if !matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return None;
    }
    match key {
        "isTrial" => Some("0"),
        "trialTimeLeft" => Some("0"),
        "canChangeStorageDevice" => Some("0"),
        "hasProfile" => Some("1"),
        "hasCoralSea" if mode == ModeId::Bf1943 => Some("1"),
        _ => None,
    }
}

/// HUD extern getter override for `HUD_GETTER_ADDR` (`0x00777B30`, `XBM8` hook point).
/// Returns `None` to defer to Frostbite's native HUD getter.
#[must_use]
pub fn hud_getter_override(mode: ModeId, key: &str) -> Option<&'static str> {
    if !matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return None;
    }
    match key {
        "isTrial" => Some("0"),
        "hasCoralSea" if mode == ModeId::Bf1943 => Some("1"),
        _ => None,
    }
}

/// Read the engine's active APT menu callback receiver pointer (`0x01BEAAF8`).
#[cfg(target_arch = "x86")]
#[must_use]
pub unsafe fn read_menu_callback_ptr() -> *mut c_void {
    unsafe { *(MENU_CALLBACK_PTR as *const *mut c_void) }
}

/// Send `userLogin` and `settingsLoaded` through the engine's verified event sender (`0x00929A70`).
#[cfg(target_arch = "x86")]
pub unsafe fn send_profile_handshake() {
    unsafe {
        crate::profile::after_menu_command("startPressed");
    }
}

#[cfg(target_arch = "x86")]
type HudGetterFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const i8) -> u32;
#[cfg(target_arch = "x86")]
type GenericGetterFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const i8) -> u32;
#[cfg(target_arch = "x86")]
type EventDrainFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> u32;

#[cfg(target_arch = "x86")]
static ORIG_HUD_GETTER: OnceLock<HudGetterFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_GENERIC_GETTER: OnceLock<GenericGetterFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_EVENT_DRAIN: OnceLock<EventDrainFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_hud_getter(
    this: *mut c_void,
    edx: *mut c_void,
    key_ptr: *const i8,
) -> u32 {
    if !key_ptr.is_null()
        && let Ok(key) = unsafe { CStr::from_ptr(key_ptr) }.to_str()
    {
        let mode = decode_mode(ACTIVE_ERA.load(Ordering::Relaxed));
        if let Some(val) = crate::console_hud::lookup_hud_extern(mode, key) {
            return unsafe { crate::console_menu::extern_to_apt(&val) };
        }
        if let Some(val) = hud_getter_override(mode, key) {
            crate::log_line(&format!("hk3(hud_getter): key='{key}' -> override '{val}'"));
        }
    }
    if let Some(orig) = ORIG_HUD_GETTER.get() {
        unsafe { orig(this, edx, key_ptr) }
    } else {
        0
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_generic_getter(
    this: *mut c_void,
    edx: *mut c_void,
    key_ptr: *const i8,
) -> u32 {
    if !key_ptr.is_null()
        && let Ok(key) = unsafe { CStr::from_ptr(key_ptr) }.to_str()
    {
        let mode = decode_mode(ACTIVE_ERA.load(Ordering::Relaxed));
        if let Some(val) = crate::console_menu::lookup_extern_live(mode, key) {
            return unsafe { crate::console_menu::extern_to_apt(&val) };
        }
        if let Some(val) = generic_getter_override(mode, key) {
            crate::log_line(&format!(
                "hk3(generic_getter): key='{key}' -> override '{val}'"
            ));
        }
    }
    if let Some(orig) = ORIG_GENERIC_GETTER.get() {
        unsafe { orig(this, edx, key_ptr) }
    } else {
        0
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_event_drain(this: *mut c_void, edx: *mut c_void) -> u32 {
    if let Some(orig) = ORIG_EVENT_DRAIN.get() {
        unsafe { orig(this, edx) }
    } else {
        0
    }
}

/// Install the `HK3` console-menu detours when launching into BFBC1 or BF1943.
/// Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    ACTIVE_ERA.store(encode_mode(initial_mode), Ordering::Relaxed);
    if !matches!(initial_mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return (0, 0);
    }
    let mut installed = 0usize;
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            HUD_GETTER_ADDR,
            &HUD_GETTER_PROLOGUE,
            detour_hud_getter as *const c_void,
        )
    } {
        let _ = ORIG_HUD_GETTER
            .set(unsafe { std::mem::transmute::<*const c_void, HudGetterFn>(tramp) });
        installed += 1;
    }
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            GENERIC_GETTER_ADDR,
            &GENERIC_GETTER_PROLOGUE,
            detour_generic_getter as *const c_void,
        )
    } {
        let _ = ORIG_GENERIC_GETTER
            .set(unsafe { std::mem::transmute::<*const c_void, GenericGetterFn>(tramp) });
        installed += 1;
    }
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            EVENT_DRAIN_ADDR,
            &EVENT_DRAIN_PROLOGUE,
            detour_event_drain as *const c_void,
        )
    } {
        let _ = ORIG_EVENT_DRAIN
            .set(unsafe { std::mem::transmute::<*const c_void, EventDrainFn>(tramp) });
        installed += 1;
    }
    crate::log_line(&format!(
        "hk3: console menu hooks installed ({installed}/3; callback_ptr={MENU_CALLBACK_PTR:#010X})"
    ));
    (installed, 3)
}

/// Patch the two UI `+0xC3F20` `"menu/main/mainmenu"` sites (`0x009294EC`, `0x009098B8`) to
/// `"menu/main/mainmenu_bc1"` (`XBM6`) or `"menu/main/mainmenu_bf1943"` (`XBM5`) when the era's
/// dedicated named bundle is staged. Falls back cleanly to `"menu/main/mainmenu"` otherwise.
#[cfg(target_arch = "x86")]
pub unsafe fn install_mainmenu_name_thunk(initial_mode: ModeId, root: &std::path::Path) -> usize {
    let (target_cstr, label) = match initial_mode {
        ModeId::Bfbc1 if has_bfbc1_named_mainmenu(root) => {
            (MAINMENU_BC1_CSTR, "menu/main/mainmenu_bc1")
        }
        ModeId::Bf1943 if has_bf1943_named_mainmenu(root) => {
            (MAINMENU_BF1943_CSTR, "menu/main/mainmenu_bf1943")
        }
        _ => return 0,
    };
    let ptr = target_cstr.as_ptr() as u32;
    let repl = build_mainmenu_name_patch(ptr);
    let mut patched = 0usize;
    if unsafe { crate::hooks::patch_verified(MAINMENU_NAME_SITE_1, &MAINMENU_NAME_ORIG, &repl) } {
        patched += 1;
    }
    if unsafe { crate::hooks::patch_verified(MAINMENU_NAME_SITE_2, &MAINMENU_NAME_ORIG, &repl) } {
        patched += 1;
    }
    crate::log_line(&format!(
        "xbm5/6: {initial_mode:?} name thunk patched ({patched}/2 sites -> '{label}')"
    ));
    patched
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install_mainmenu_name_thunk(initial_mode: ModeId, root: &std::path::Path) -> usize {
    let _ = (initial_mode, root);
    0
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    ACTIVE_ERA.store(encode_mode(initial_mode), Ordering::Relaxed);
    if matches!(initial_mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        (0, 3)
    } else {
        (0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_and_hud_getters_answer_console_externs_only() {
        assert_eq!(
            generic_getter_override(ModeId::Bf1943, "isTrial"),
            Some("0")
        );
        assert_eq!(
            generic_getter_override(ModeId::Bf1943, "hasCoralSea"),
            Some("1")
        );
        assert_eq!(generic_getter_override(ModeId::Bfbc1, "hasCoralSea"), None);
        assert_eq!(
            generic_getter_override(ModeId::Bfbc1, "hasProfile"),
            Some("1")
        );
        assert_eq!(generic_getter_override(ModeId::Bfbc2, "isTrial"), None);
        assert_eq!(generic_getter_override(ModeId::Vietnam, "hasProfile"), None);
        assert_eq!(
            hud_getter_override(ModeId::Bf1943, "hasCoralSea"),
            Some("1")
        );
        assert_eq!(hud_getter_override(ModeId::Bfbc2, "isTrial"), None);
    }

    #[test]
    fn event_filter_drops_dead_live_events_in_console_eras() {
        assert_eq!(
            filter_event(ModeId::Bfbc1, "showMarketplace"),
            EventFilterDecision::Drop
        );
        assert_eq!(
            filter_event(ModeId::Bf1943, "presenceOffline"),
            EventFilterDecision::Remap("presenceConnected")
        );
        assert_eq!(
            filter_event(ModeId::Bfbc1, "userLogin"),
            EventFilterDecision::Pass
        );
        assert_eq!(
            filter_event(ModeId::Bfbc2, "showMarketplace"),
            EventFilterDecision::Pass
        );
    }

    #[test]
    fn verified_prologues_have_expected_x86_lengths() {
        assert_eq!(HUD_GETTER_PROLOGUE.len(), 6);
        assert_eq!(GENERIC_GETTER_PROLOGUE.len(), 6);
        assert_eq!(EVENT_DRAIN_PROLOGUE.len(), 8);
        assert_eq!(MAINMENU_NAME_ORIG.len(), 10);
        let patched = build_mainmenu_name_patch(0x1234_5678);
        assert_eq!(&patched[..6], &MAINMENU_NAME_ORIG[..6]);
        assert_eq!(&patched[6..10], &0x1234_5678u32.to_le_bytes());
        assert_eq!(decode_mode(encode_mode(ModeId::Bfbc1)), ModeId::Bfbc1);
        assert_eq!(decode_mode(encode_mode(ModeId::Bf1943)), ModeId::Bf1943);
    }
}
