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

/// `FontBank::loadFont(eastl::string* name)` (`0x00F9D0A0`, `__thiscall`, `ret 4`).
/// Diagnostic-only trace hook enabled when `OPFOR_FONT_TRACE=1`.
pub const FONT_LOAD_ADDR: usize = 0x00F9_D0A0;
/// Verified 7-byte prologue: `mov eax, [esp+4]; sub esp, 0x0c`.
pub const FONT_LOAD_PROLOGUE: [u8; 7] = [0x8B, 0x44, 0x24, 0x04, 0x83, 0xEC, 0x0C];

/// `AptTextRenderer::buildText(AptTextFieldInfo* info)` (`0x00FA3410`, `__thiscall`, `ret 4`).
/// BF1943's `TextManagerComponent` passes the real font family via `font:<name>;...` inside the
/// `style` string (`info + 0x70`, `eastl::string`), leaving `info[0]` (`TextFormat.font`) at the
/// movie's baked default (`"MorganSnLining"`, which is not in BF1943's `us_fonts.dbx`). BFBC2 PC's
/// style parser ignores the `font:` key, so `FontBank::findFont` fails and returns NULL.
pub const TEXT_BUILD_ADDR: usize = 0x00FA_3410;
/// Verified 6-byte prologue: `sub esp, 0xa4`.
pub const TEXT_BUILD_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0xA4, 0x00, 0x00, 0x00];

/// Extract the value of `font:<name>` from a semicolon-delimited BF1943 `TextManager` style string.
#[must_use]
pub fn extract_style_font(style: &str) -> Option<&str> {
    for part in style.split(';') {
        let trimmed = part.trim();
        if let Some(rest) = trimmed.strip_prefix("font:") {
            let name = rest.trim();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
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

/// `UI7`: Last input device reported to `extern.opforDevice` (`0=kbm`, `1=xbox`, `2=ps3`).
static OPFOR_DEVICE: AtomicU8 = AtomicU8::new(0);

/// `UI7`: Map an [`InputDevice`] to the canonical `extern.opforDevice` string (`"kbm"`, `"xbox"`, `"ps3"`).
#[must_use]
pub const fn opfor_device_str(dev: crate::ui_state::InputDevice) -> &'static str {
    match dev {
        crate::ui_state::InputDevice::KeyboardMouse => "kbm",
        crate::ui_state::InputDevice::GamepadXbox => "xbox",
        crate::ui_state::InputDevice::GamepadPlayStation => "ps3",
    }
}

/// `UI7`: Current `extern.opforDevice` value (`"kbm"` / `"xbox"` / `"ps3"`).
#[must_use]
pub fn current_opfor_device() -> &'static str {
    match OPFOR_DEVICE.load(Ordering::Acquire) {
        1 => "xbox",
        2 => "ps3",
        _ => "kbm",
    }
}

/// `UI7`: Update `extern.opforDevice` and emit `opforDeviceChanged` when the active input device changes.
/// Returns `true` if the device changed.
pub fn notify_opfor_device_changed(dev: crate::ui_state::InputDevice) -> bool {
    let code = match dev {
        crate::ui_state::InputDevice::KeyboardMouse => 0,
        crate::ui_state::InputDevice::GamepadXbox => 1,
        crate::ui_state::InputDevice::GamepadPlayStation => 2,
    };
    if OPFOR_DEVICE.swap(code, Ordering::AcqRel) == code {
        return false;
    }
    #[cfg(target_arch = "x86")]
    unsafe {
        crate::profile::send_ui_event(b"opforDeviceChanged\0");
    }
    crate::log_line(&format!(
        "ui7: extern.opforDevice -> '{}' (emitted opforDeviceChanged)",
        opfor_device_str(dev)
    ));
    true
}

/// Constant console extern values answered by the `GENERIC_GETTER_ADDR` (`0x0095A1B0`) hook
/// (`XBM2` / `XBM3` / `UI7` baseline). Returns `None` to defer to Frostbite's native getter.
#[must_use]
pub fn generic_getter_override(mode: ModeId, key: &str) -> Option<&'static str> {
    if key == "opforDevice" {
        return Some(current_opfor_device());
    }
    if !matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        return None;
    }
    match key {
        "isTrial" => Some("0"),
        "fetchedIsTrial" => Some("1"),
        "trialTimeLeft" | "getTrialTimeLeft" | "cachedTrialTimeLeft" => Some("9999"),
        "canChangeStorageDevice" => Some("0"),
        "hasProfile" => Some("1"),
        "hasCoralSea" if mode == ModeId::Bf1943 => Some("1"),
        _ => None,
    }
}

/// HUD extern getter override for `HUD_GETTER_ADDR` (`0x00777B30`, `XBM8` / `UI7` hook point).
/// Returns `None` to defer to Frostbite's native HUD getter.
#[must_use]
pub fn hud_getter_override(mode: ModeId, key: &str) -> Option<&'static str> {
    if key == "opforDevice" {
        return Some(current_opfor_device());
    }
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
type FontLoadFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const usize) -> usize;
#[cfg(target_arch = "x86")]
type TextBuildFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut u32) -> usize;

#[cfg(target_arch = "x86")]
static ORIG_HUD_GETTER: OnceLock<HudGetterFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_GENERIC_GETTER: OnceLock<GenericGetterFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_EVENT_DRAIN: OnceLock<EventDrainFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_FONT_LOAD: OnceLock<FontLoadFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_TEXT_BUILD: OnceLock<TextBuildFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static TEXT_BUILD_LOG_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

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
    // `[dev] enter_battle_kit` (BC1-LIVE-04): the drain runs from the HUD update every frame
    crate::era_ui::enter_battle_tick();
    if let Some(orig) = ORIG_EVENT_DRAIN.get() {
        unsafe { orig(this, edx) }
    } else {
        0
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_font_load(
    this: *mut c_void,
    edx: *mut c_void,
    name_str: *const usize,
) -> usize {
    let label = if !name_str.is_null() {
        let cptr = unsafe { *name_str } as *const i8;
        if !cptr.is_null() {
            unsafe { CStr::from_ptr(cptr) }
                .to_str()
                .unwrap_or("<non-utf8>")
        } else {
            "<null-cstr>"
        }
    } else {
        "<null>"
    };
    let ret = if let Some(orig) = ORIG_FONT_LOAD.get() {
        unsafe { orig(this, edx, name_str) }
    } else {
        0
    };
    crate::log_line(&format!("font_trace: loadFont('{label}') -> {ret:#010x}"));
    ret
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_text_build(
    this: *mut c_void,
    edx: *mut c_void,
    info: *mut u32,
) -> usize {
    let Some(orig) = ORIG_TEXT_BUILD.get() else {
        return 0;
    };
    if info.is_null() {
        return unsafe { orig(this, edx, info) };
    }
    let flags = unsafe { *info.add(0x12) };
    if (flags & 0x406) == 0 {
        return unsafe { orig(this, edx, info) };
    }

    let style_ptr = unsafe { *info.add(0x1c) } as *const i8;
    let style_str = if !style_ptr.is_null() {
        unsafe { CStr::from_ptr(style_ptr) }.to_str().unwrap_or("")
    } else {
        ""
    };

    let mut override_cstr: Option<std::ffi::CString> = None;
    let orig_font_slot = unsafe { *info };
    if decode_mode(ACTIVE_ERA.load(Ordering::Relaxed)) == ModeId::Bf1943
        && let Some(font_name) = extract_style_font(style_str)
        && let Ok(cs) = std::ffi::CString::new(font_name)
    {
        unsafe {
            *info = cs.as_ptr() as u32;
        }
        override_cstr = Some(cs);
    }

    if ORIG_FONT_LOAD.get().is_some() {
        let n = TEXT_BUILD_LOG_COUNT.fetch_add(1, Ordering::Relaxed);
        if n < 80 {
            let orig_font = if orig_font_slot != 0 {
                unsafe { CStr::from_ptr(orig_font_slot as *const i8) }
                    .to_str()
                    .unwrap_or("<non-utf8>")
            } else {
                "<null>"
            };
            let pt = f32::from_bits(unsafe { *info.add(0x0e) });
            let bold_bits = unsafe { *info.add(0x13) };
            crate::log_line(&format!(
                "font_trace: buildText[{n}] font='{orig_font}' override={:?} pt={pt} bits={bold_bits:#x} style='{style_str}'",
                override_cstr.as_ref().and_then(|c| c.to_str().ok()),
            ));
        }
    }

    let ret = unsafe { orig(this, edx, info) };

    if override_cstr.is_some() {
        unsafe {
            *info = orig_font_slot;
        }
    }
    ret
}

/// Install the `HK3` console-menu detours when launching into BFBC1 or BF1943.
/// Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    ACTIVE_ERA.store(encode_mode(initial_mode), Ordering::Relaxed);
    let set = hooks_for(initial_mode, crate::era_ui::dev_deploy_enabled());
    if !set.getters && !set.drain {
        return (0, 0);
    }
    if !set.getters {
        // FIX-SMALL (REL-SMOKE s02 / s03): BFBC2 / Vietnam with `[dev] deploy_kit`: only the per-frame drain, so
        // the deploy fallback also runs on a deploy screen that sends no command after it opens (Rush attackers)
        let mut installed = 0usize;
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
            "hk3: {initial_mode:?}: the UI event drain hooked for [dev] deploy_kit ({installed}/1)"
        ));
        return (installed, 1);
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
    let mut expected = 3usize;
    let trace_fonts = std::env::var_os("OPFOR_FONT_TRACE").is_some();
    if initial_mode == ModeId::Bf1943 || trace_fonts {
        if initial_mode == ModeId::Bf1943 {
            expected += 1;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                TEXT_BUILD_ADDR,
                &TEXT_BUILD_PROLOGUE,
                detour_text_build as *const c_void,
            )
        } {
            let _ = ORIG_TEXT_BUILD
                .set(unsafe { std::mem::transmute::<*const c_void, TextBuildFn>(tramp) });
            if initial_mode == ModeId::Bf1943 {
                installed += 1;
            }
        }
    }
    if trace_fonts
        && let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                FONT_LOAD_ADDR,
                &FONT_LOAD_PROLOGUE,
                detour_font_load as *const c_void,
            )
        }
    {
        let _ = ORIG_FONT_LOAD
            .set(unsafe { std::mem::transmute::<*const c_void, FontLoadFn>(tramp) });
        crate::log_line("font_trace: installed loadFont @ 0x00F9D0A0");
    }
    crate::log_line(&format!(
        "hk3: console menu hooks installed ({installed}/{expected}; callback_ptr={MENU_CALLBACK_PTR:#010X})"
    ));
    (installed, expected)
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
    match initial_mode {
        ModeId::Bfbc1 => (0, 3),
        ModeId::Bf1943 => (0, 4),
        _ => (0, 0),
    }
}

/// Which of the console-menu hooks an era gets: the text getters (and with them the per-frame UI event drain)
/// in BFBC1 and BF1943; in BFBC2 and Vietnam only the drain, and only with `[dev] deploy_kit` set.
///
/// FIX-SMALL (REL-SMOKE s02 / s03): `[dev] deploy_kit` deploys from [`crate::era_ui`]'s check, which runs on each
/// HUD command and every frame from the event drain (0x918E50). BFBC2's PC deploy screen sends its commands once
/// when it opens (selectKit, selectSquadSpawn, selectSpawnPoint, enterMenu, enableGameInput) and then only when
/// squads or spawn points change; without the drain, BFBC2 had no per-frame check, so a screen that never changes
/// (Rush and Squad Rush attackers: one fixed deployment, no flags) never deployed, while Conquest and Squad
/// Deathmatch did on a later spawn-point update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookSet {
    pub getters: bool,
    pub drain: bool,
}

#[must_use]
pub fn hooks_for(mode: ModeId, dev_deploy: bool) -> HookSet {
    let console = matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943);
    HookSet {
        getters: console,
        drain: console || dev_deploy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deploy_fallback_gets_the_frame_drain_in_every_era() {
        for dev in [false, true] {
            for m in [ModeId::Bfbc1, ModeId::Bf1943] {
                assert_eq!(
                    hooks_for(m, dev),
                    HookSet {
                        getters: true,
                        drain: true
                    }
                );
            }
        }
        for m in [ModeId::Bfbc2, ModeId::Vietnam] {
            assert_eq!(
                hooks_for(m, false),
                HookSet {
                    getters: false,
                    drain: false
                },
                "normal play: no new hook"
            );
            assert_eq!(
                hooks_for(m, true),
                HookSet {
                    getters: false,
                    drain: true
                }
            );
        }
    }

    #[test]
    fn extracts_font_from_bf1943_style_string() {
        assert_eq!(
            extract_style_font("font:Eurostile LT Std Condensed;shadow:1;shadowColor:0;"),
            Some("Eurostile LT Std Condensed")
        );
        assert_eq!(
            extract_style_font("shadow:0; font: Artbrush ; outline:0"),
            Some("Artbrush")
        );
        assert_eq!(extract_style_font("shadow:1;outline:0;"), None);
        assert_eq!(extract_style_font("font:;shadow:0"), None);
    }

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

    #[test]
    fn ui7_opfor_device_extern_tracks_kbm_xbox_and_ps3() {
        assert_eq!(opfor_device_str(crate::ui_state::InputDevice::KeyboardMouse), "kbm");
        assert_eq!(opfor_device_str(crate::ui_state::InputDevice::GamepadXbox), "xbox");
        assert_eq!(opfor_device_str(crate::ui_state::InputDevice::GamepadPlayStation), "ps3");
        OPFOR_DEVICE.store(1, Ordering::Release);
        assert_eq!(generic_getter_override(ModeId::Bfbc2, "opforDevice"), Some("xbox"));
        assert_eq!(hud_getter_override(ModeId::Bf1943, "opforDevice"), Some("xbox"));
        OPFOR_DEVICE.store(2, Ordering::Release);
        assert_eq!(generic_getter_override(ModeId::Bfbc1, "opforDevice"), Some("ps3"));
        OPFOR_DEVICE.store(0, Ordering::Release);
        assert_eq!(generic_getter_override(ModeId::Vietnam, "opforDevice"), Some("kbm"));
    }
}
