//! Three-way controller & prompt device detection + native Sony pad HID-to-XInput translation
//! (`KeyboardMouse` / `GamepadXbox` / `GamepadPlayStation`).
//!
//! - Detects connected Sony PlayStation controllers (`VID_054C`: DualShock 3, DualShock 4, DualSense,
//!   DualSense Edge) via `GetRawInputDeviceList` + `GetRawInputDeviceInfoW(RIDI_DEVICEINFO)`.
//! - Parses their HID input reports from `WM_INPUT` into an XInput-shaped state, so PlayStation pads work
//!   without DS4Windows or Steam Input (HOST-03):
//!   - DualShock 4 (`0x05C4` / `0x09CC`): USB and Bluetooth reduced report `0x01`, Bluetooth full report `0x11`;
//!   - DualSense (`0x0CE6`) / Edge (`0x0DF2`): USB report `0x01`, Bluetooth full report `0x31`, Bluetooth simple
//!     report `0x01` (DualShock 4 layout);
//!   - DualShock 3 (`0x0268`): USB report `0x01` (it streams only once a driver has started it).
//! - Hot-plug: the listener is registered with `RIDEV_DEVNOTIFY`; `WM_INPUT_DEVICE_CHANGE` rescans the presence and a
//!   removed pad's state is cleared at once. A state with no report for [`SONY_STALE_MS`] counts as gone.
//! - The translated state feeds the in-play pad read (`pad.rs`, HOST-02) and the menu poll (`ui_state.rs`).
//! - Honors optional `controller_prompts=auto|xbox|ps3` in `config/opfor.ini` (default `auto`).
//!
//! HOST-03 root cause: `RidDeviceInfo` was declared 40 bytes, Windows' `RID_DEVICE_INFO` is 32 (its union's largest
//! member is the 24-byte keyboard record), so `GetRawInputDeviceInfoW` refused every call and no Sony pad was ever
//! seen (`sony_vid_054c_hid=false` on every logged start).

#![allow(non_snake_case)]

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use crate::ui_state::InputDevice;

pub const SONY_VENDOR_ID: u32 = 0x054C;
pub const PID_DS3: u32 = 0x0268;
#[cfg(test)]
pub const PID_DS4_V1: u32 = 0x05C4;
#[cfg(test)]
pub const PID_DS4_V2: u32 = 0x09CC;
pub const PID_DUALSENSE: u32 = 0x0CE6;
pub const PID_DUALSENSE_EDGE: u32 = 0x0DF2;

/// A Sony state older than this (no report) is treated as disconnected.
pub const SONY_STALE_MS: u64 = 1000;

/// XInput button bits (`XINPUT_GAMEPAD_*`).
pub mod xb {
    pub const DPAD_UP: u16 = 0x0001;
    pub const DPAD_DOWN: u16 = 0x0002;
    pub const DPAD_LEFT: u16 = 0x0004;
    pub const DPAD_RIGHT: u16 = 0x0008;
    pub const START: u16 = 0x0010;
    pub const BACK: u16 = 0x0020;
    pub const LEFT_THUMB: u16 = 0x0040;
    pub const RIGHT_THUMB: u16 = 0x0080;
    pub const LEFT_SHOULDER: u16 = 0x0100;
    pub const RIGHT_SHOULDER: u16 = 0x0200;
    pub const LB: u16 = LEFT_SHOULDER;
    pub const RB: u16 = RIGHT_SHOULDER;
    pub const A: u16 = 0x1000;
    pub const B: u16 = 0x2000;
    pub const X: u16 = 0x4000;
    pub const Y: u16 = 0x8000;
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct XInputGamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct XInputState {
    pub packet_number: u32,
    pub gamepad: XInputGamepad,
}

/// User preference from `config/opfor.ini` (`controller_prompts=auto|xbox|ps3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PromptPref {
    Auto = 0,
    Xbox = 1,
    PlayStation = 2,
}

static PROMPT_PREF: AtomicU8 = AtomicU8::new(PromptPref::Auto as u8);
static SONY_HID_DETECTED: AtomicBool = AtomicBool::new(false);
static SONY_PKT: AtomicU32 = AtomicU32::new(1);

/// The latest translated report and the device it came from.
struct SonyState {
    state: XInputState,
    device: usize,
    at: Instant,
}

static SONY_STATE: Mutex<Option<SonyState>> = Mutex::new(None);
/// Raw-input device handle -> Sony product id (`None`: a non-Sony HID device), so the device info is asked once.
static DEVICES: Mutex<Option<HashMap<usize, Option<u32>>>> = Mutex::new(None);

/// Parse `controller_prompts` from `opfor.ini` text, in any section, the way [`crate::ini`] reads every other key:
/// the key in any case, spaces around `=` allowed, `;` / `#` lines skipped, the value maybe quoted (CODE-BUGS1: the
/// old `strip_prefix("controller_prompts=")` ignored `controller_prompts = xbox`).
#[must_use]
pub fn parse_prompt_pref(ini_text: &str) -> PromptPref {
    for raw in crate::ini::strip_bom(ini_text).lines() {
        let line = raw.trim();
        if line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case("controller_prompts") {
            match val.trim().trim_matches('"').trim().to_ascii_lowercase().as_str() {
                "ps3" | "ps4" | "ps5" | "playstation" | "sony" | "dualshock" | "dualsense" => {
                    return PromptPref::PlayStation;
                }
                "xbox" | "xbox360" | "xenon" | "xinput" => {
                    return PromptPref::Xbox;
                }
                _ => return PromptPref::Auto,
            }
        }
    }
    PromptPref::Auto
}

/// Resolve which gamepad prompt family (`GamepadXbox` vs `GamepadPlayStation`) should be active.
#[must_use]
pub fn resolve_gamepad_device(pref: PromptPref, sony_hid_present: bool) -> InputDevice {
    match pref {
        PromptPref::PlayStation => InputDevice::GamepadPlayStation,
        PromptPref::Xbox => InputDevice::GamepadXbox,
        PromptPref::Auto => {
            if sony_hid_present {
                InputDevice::GamepadPlayStation
            } else {
                InputDevice::GamepadXbox
            }
        }
    }
}

/// Current active gamepad device family for XInput/HID controller activity.
#[must_use]
pub fn active_gamepad_device() -> InputDevice {
    let pref = match PROMPT_PREF.load(Ordering::Relaxed) {
        1 => PromptPref::Xbox,
        2 => PromptPref::PlayStation,
        _ => PromptPref::Auto,
    };
    resolve_gamepad_device(pref, SONY_HID_DETECTED.load(Ordering::Relaxed))
}

/// The prompt family for a pad of the given origin (`sony`: read from the HID bridge), honouring the preference.
#[must_use]
pub fn gamepad_device_for(sony: bool) -> InputDevice {
    match PROMPT_PREF.load(Ordering::Relaxed) {
        1 => InputDevice::GamepadXbox,
        2 => InputDevice::GamepadPlayStation,
        _ if sony => InputDevice::GamepadPlayStation,
        _ => InputDevice::GamepadXbox,
    }
}

fn u8_axis_to_i16(v: u8, invert: bool) -> i16 {
    let centered = (v as i32) - 128;
    let scaled = (centered * 257).clamp(-32768, 32767);
    if invert {
        (-scaled).clamp(-32768, 32767) as i16
    } else {
        scaled as i16
    }
}

fn hat_to_xinput_dpad(hat: u8) -> u16 {
    match hat & 0x0F {
        0 => xb::DPAD_UP,
        1 => xb::DPAD_UP | xb::DPAD_RIGHT,
        2 => xb::DPAD_RIGHT,
        3 => xb::DPAD_DOWN | xb::DPAD_RIGHT,
        4 => xb::DPAD_DOWN,
        5 => xb::DPAD_DOWN | xb::DPAD_LEFT,
        6 => xb::DPAD_LEFT,
        7 => xb::DPAD_UP | xb::DPAD_LEFT,
        _ => 0,
    }
}

/// The face / shoulder / stick-click bytes shared by DualShock 4 and DualSense (b1: hat + face buttons, b2: L1 R1
/// L2 R2 Share Options L3 R3).
fn sony_buttons(b1: u8, b2: u8) -> u16 {
    let mut buttons: u16 = hat_to_xinput_dpad(b1);
    let map: [(u8, u8, u16); 12] = [
        (b1, 0x10, xb::X),             // Square
        (b1, 0x20, xb::A),             // Cross
        (b1, 0x40, xb::B),             // Circle
        (b1, 0x80, xb::Y),             // Triangle
        (b2, 0x01, xb::LEFT_SHOULDER), // L1
        (b2, 0x02, xb::RIGHT_SHOULDER),
        (b2, 0x10, xb::BACK),  // Share / Create
        (b2, 0x20, xb::START), // Options
        (b2, 0x40, xb::LEFT_THUMB),
        (b2, 0x80, xb::RIGHT_THUMB),
        (0, 0, 0),
        (0, 0, 0),
    ];
    for (byte, bit, x) in map {
        if bit != 0 && byte & bit != 0 {
            buttons |= x;
        }
    }
    buttons
}

/// DualShock 4 layout from `base` (the left stick's X): sticks, b1, b2, b3, L2, R2.
fn parse_ds4_layout(r: &[u8], base: usize) -> Option<XInputGamepad> {
    if r.len() < base + 9 {
        return None;
    }
    Some(XInputGamepad {
        buttons: sony_buttons(r[base + 4], r[base + 5]),
        left_trigger: r[base + 7],
        right_trigger: r[base + 8],
        thumb_lx: u8_axis_to_i16(r[base], false),
        thumb_ly: u8_axis_to_i16(r[base + 1], true),
        thumb_rx: u8_axis_to_i16(r[base + 2], false),
        thumb_ry: u8_axis_to_i16(r[base + 3], true),
    })
}

/// DualSense full layout from `base`: sticks, L2, R2, counter, b1, b2.
fn parse_ds5_layout(r: &[u8], base: usize) -> Option<XInputGamepad> {
    if r.len() < base + 9 {
        return None;
    }
    Some(XInputGamepad {
        buttons: sony_buttons(r[base + 7], r[base + 8]),
        left_trigger: r[base + 4],
        right_trigger: r[base + 5],
        thumb_lx: u8_axis_to_i16(r[base], false),
        thumb_ly: u8_axis_to_i16(r[base + 1], true),
        thumb_rx: u8_axis_to_i16(r[base + 2], false),
        thumb_ry: u8_axis_to_i16(r[base + 3], true),
    })
}

/// DualShock 3 USB report `0x01`: byte 2 Select L3 R3 Start Up Right Down Left, byte 3 L2 R2 L1 R1 Triangle Circle
/// Cross Square, sticks 6 - 9, analog L2 / R2 at 18 / 19.
fn parse_ds3(r: &[u8]) -> Option<XInputGamepad> {
    if r.len() < 20 || r[0] != 0x01 {
        return None;
    }
    let (b2, b3) = (r[2], r[3]);
    let map: [(u8, u8, u16); 14] = [
        (b2, 0x01, xb::BACK),
        (b2, 0x02, xb::LEFT_THUMB),
        (b2, 0x04, xb::RIGHT_THUMB),
        (b2, 0x08, xb::START),
        (b2, 0x10, xb::DPAD_UP),
        (b2, 0x20, xb::DPAD_RIGHT),
        (b2, 0x40, xb::DPAD_DOWN),
        (b2, 0x80, xb::DPAD_LEFT),
        (b3, 0x04, xb::LEFT_SHOULDER),
        (b3, 0x08, xb::RIGHT_SHOULDER),
        (b3, 0x10, xb::Y),
        (b3, 0x20, xb::B),
        (b3, 0x40, xb::A),
        (b3, 0x80, xb::X),
    ];
    let mut buttons = 0u16;
    for (byte, bit, x) in map {
        if byte & bit != 0 {
            buttons |= x;
        }
    }
    Some(XInputGamepad {
        buttons,
        left_trigger: r[18],
        right_trigger: r[19],
        thumb_lx: u8_axis_to_i16(r[6], false),
        thumb_ly: u8_axis_to_i16(r[7], true),
        thumb_rx: u8_axis_to_i16(r[8], false),
        thumb_ry: u8_axis_to_i16(r[9], true),
    })
}

/// Translate a Sony pad's HID input report (report id first) into an XInput-shaped state.
#[must_use]
pub fn parse_sony_hid_report(pid: u32, report: &[u8]) -> Option<XInputGamepad> {
    let id = *report.first()?;
    match pid {
        PID_DS3 => parse_ds3(report),
        PID_DUALSENSE | PID_DUALSENSE_EDGE => match id {
            // USB report 0x01 is 64 bytes; the Bluetooth simple report 0x01 (10 bytes) has DualShock 4's layout
            0x01 if report.len() >= 12 => parse_ds5_layout(report, 1),
            0x01 => parse_ds4_layout(report, 1),
            0x31 => parse_ds5_layout(report, 2),
            _ => None,
        },
        // DualShock 4 (and unknown Sony pids): USB / Bluetooth reduced 0x01, Bluetooth full 0x11
        _ => match id {
            0x01 => parse_ds4_layout(report, 1),
            0x11 => parse_ds4_layout(report, 3),
            _ => None,
        },
    }
}

/// True when a translated state is beyond the dead zones (counts as the pad being used).
#[must_use]
pub fn gamepad_active(gp: &XInputGamepad) -> bool {
    gp.buttons != 0
        || gp.left_trigger > 30
        || gp.right_trigger > 30
        || gp.thumb_lx.unsigned_abs() > 7849
        || gp.thumb_ly.unsigned_abs() > 7849
        || gp.thumb_rx.unsigned_abs() > 8689
        || gp.thumb_ry.unsigned_abs() > 8689
}

/// Copy the latest translated Sony state if a Sony controller reported within [`SONY_STALE_MS`].
pub fn poll_sony_xinput(out: &mut XInputState) -> bool {
    if let Ok(mut g) = SONY_STATE.lock()
        && let Some(st) = g.as_ref()
    {
        if st.at.elapsed() <= Duration::from_millis(SONY_STALE_MS) {
            *out = st.state;
            return true;
        }
        *g = None;
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawInputDeviceList {
    h_device: *mut c_void,
    dw_type: u32,
}

impl Default for RawInputDeviceList {
    fn default() -> Self {
        Self {
            h_device: std::ptr::null_mut(),
            dw_type: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawInputDevice {
    us_usage_page: u16,
    us_usage: u16,
    dw_flags: u32,
    hwnd_target: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawInputHeader {
    dw_type: u32,
    dw_size: u32,
    h_device: *mut c_void,
    w_param: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawHidHeader {
    dw_size_hid: u32,
    dw_count: u32,
}

/// `RID_DEVICE_INFO_HID`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RidDeviceInfoHid {
    dw_vendor_id: u32,
    dw_product_id: u32,
    dw_version_number: u32,
    us_usage_page: u16,
    us_usage: u16,
}

/// `RID_DEVICE_INFO`: `cbSize`, `dwType` and a union whose largest member (`RID_DEVICE_INFO_KEYBOARD`, six
/// DWORDs) is 24 bytes - 32 bytes in all, on x86 and x64 alike (HOST-03: was 40).
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RidDeviceInfo {
    cb_size: u32,
    dw_type: u32,
    hid: RidDeviceInfoHid,
    _union_rest: [u32; 2],
}

const RID_DEVICE_INFO_SIZE: u32 = 32;
const _: () = assert!(std::mem::size_of::<RidDeviceInfo>() == RID_DEVICE_INFO_SIZE as usize);

const RIM_TYPEHID: u32 = 2;
const RIDI_DEVICEINFO: u32 = 0x2000_000B;
const RID_INPUT: u32 = 0x1000_0003;
const RIDEV_INPUTSINK: u32 = 0x0000_0100;
const RIDEV_DEVNOTIFY: u32 = 0x0000_2000;
/// `WM_INPUT_DEVICE_CHANGE` wParam values.
pub const GIDC_ARRIVAL: usize = 1;
pub const GIDC_REMOVAL: usize = 2;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetRawInputDeviceList(pRawInputDeviceList: *mut RawInputDeviceList, puiNumDevices: *mut u32, cbSize: u32)
    -> u32;
    fn GetRawInputDeviceInfoW(hDevice: *mut c_void, uiCommand: u32, pData: *mut c_void, pcbSize: *mut u32) -> u32;
    fn RegisterRawInputDevices(pRawInputDevices: *const RawInputDevice, uiNumDevices: u32, cbSize: u32) -> i32;
    fn GetRawInputData(
        hRawInput: *mut c_void,
        uiCommand: u32,
        pData: *mut c_void,
        pcbSize: *mut u32,
        cbSizeHeader: u32,
    ) -> u32;
}

/// The Sony product id of a HID gamepad / joystick, `None` for anything else (or when the info call fails).
fn sony_product(h: *mut c_void) -> Option<u32> {
    let mut info = RidDeviceInfo {
        cb_size: RID_DEVICE_INFO_SIZE,
        ..Default::default()
    };
    let mut sz = RID_DEVICE_INFO_SIZE;
    let r = unsafe {
        GetRawInputDeviceInfoW(
            h,
            RIDI_DEVICEINFO,
            (&mut info as *mut RidDeviceInfo).cast::<c_void>(),
            &mut sz,
        )
    };
    (r != u32::MAX
        && info.dw_type == RIM_TYPEHID
        && info.hid.dw_vendor_id == SONY_VENDOR_ID
        && info.hid.us_usage_page == 0x01
        && matches!(info.hid.us_usage, 0x04 | 0x05))
    .then_some(info.hid.dw_product_id)
}

/// Cached [`sony_product`] by device handle.
fn cached_sony_product(h: *mut c_void) -> Option<u32> {
    let key = h as usize;
    if let Ok(mut g) = DEVICES.lock() {
        let map = g.get_or_insert_with(HashMap::new);
        if let Some(v) = map.get(&key) {
            return *v;
        }
        let v = sony_product(h);
        map.insert(key, v);
        return v;
    }
    sony_product(h)
}

/// Register the game window to receive RawInput HID gamepad/joystick reports (`WM_INPUT`) and their arrival /
/// removal (`WM_INPUT_DEVICE_CHANGE`).
pub fn register_raw_input(hwnd: *mut c_void) {
    let devs = [0x05u16, 0x04].map(|usage| RawInputDevice {
        us_usage_page: 0x01,
        us_usage: usage, // Gamepad, Joystick
        dw_flags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
        hwnd_target: hwnd,
    });
    let ok = unsafe {
        RegisterRawInputDevices(
            devs.as_ptr(),
            devs.len() as u32,
            std::mem::size_of::<RawInputDevice>() as u32,
        )
    };
    crate::log_line(&format!(
        "controller: RawInput HID gamepad/joystick listener {} (hot-plug notices on)",
        if ok != 0 { "registered" } else { "NOT registered" }
    ));
}

/// Process a `WM_INPUT` message; if it's a Sony `VID_054C` controller report, translate to `XInputState`.
pub fn handle_wm_input(lparam: isize) {
    let hraw = lparam as *mut c_void;
    let hdr_sz = std::mem::size_of::<RawInputHeader>() as u32;
    let mut size: u32 = 0;
    if unsafe { GetRawInputData(hraw, RID_INPUT, std::ptr::null_mut(), &mut size, hdr_sz) } != 0
        || size < hdr_sz + 8
        || size > 1024
    {
        return;
    }
    let mut buf = vec![0u8; size as usize];
    if unsafe { GetRawInputData(hraw, RID_INPUT, buf.as_mut_ptr().cast::<c_void>(), &mut size, hdr_sz) } == u32::MAX {
        return;
    }
    let hdr = unsafe { std::ptr::read_unaligned(buf.as_ptr().cast::<RawInputHeader>()) };
    if hdr.dw_type != RIM_TYPEHID {
        return;
    }
    let Some(pid) = cached_sony_product(hdr.h_device) else {
        return;
    };
    if !SONY_HID_DETECTED.swap(true, Ordering::AcqRel) {
        crate::log_line(&format!(
            "controller: PlayStation pad reporting (VID 054C PID {pid:04X})"
        ));
    }
    let hid_hdr_off = hdr_sz as usize;
    let hid_hdr = unsafe { std::ptr::read_unaligned(buf.as_ptr().add(hid_hdr_off).cast::<RawHidHeader>()) };
    let data_off = hid_hdr_off + std::mem::size_of::<RawHidHeader>();
    let rep_len = hid_hdr.dw_size_hid as usize;
    if rep_len == 0 || data_off + rep_len > buf.len() {
        return;
    }
    // several reports may be batched (dwCount): the last is the newest
    let count = hid_hdr.dw_count.max(1) as usize;
    let last = data_off + rep_len * (count - 1);
    let report = if last + rep_len <= buf.len() {
        &buf[last..last + rep_len]
    } else {
        &buf[data_off..data_off + rep_len]
    };
    if let Some(gp) = parse_sony_hid_report(pid, report) {
        let pkt = SONY_PKT.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut g) = SONY_STATE.lock() {
            *g = Some(SonyState {
                state: XInputState {
                    packet_number: pkt,
                    gamepad: gp,
                },
                device: hdr.h_device as usize,
                at: Instant::now(),
            });
        }
        if gamepad_active(&gp) {
            crate::ui_state::note_playstation_input();
        }
    }
}

/// `WM_INPUT_DEVICE_CHANGE`: a pad arrived or left. A removed Sony pad's state is cleared at once; the presence
/// is scanned again either way.
pub fn handle_device_change(wparam: usize, lparam: isize) {
    let dev = lparam as usize;
    if wparam == GIDC_REMOVAL {
        if let Ok(mut g) = DEVICES.lock()
            && let Some(map) = g.as_mut()
        {
            map.remove(&dev);
        }
        if let Ok(mut g) = SONY_STATE.lock()
            && g.as_ref().is_some_and(|s| s.device == dev)
        {
            *g = None;
            crate::log_line("controller: PlayStation pad removed - its state cleared");
        }
    }
    let sony = refresh_sony_hid_presence();
    crate::log_line(&format!(
        "controller: device {} (handle {dev:#X}); sony_vid_054c_hid={sony}",
        if wparam == GIDC_ARRIVAL { "arrived" } else { "removed" }
    ));
}

/// Scan connected HID devices for a Sony PlayStation controller (`VID_054C`).
pub fn refresh_sony_hid_presence() -> bool {
    let mut count: u32 = 0;
    let entry_sz = std::mem::size_of::<RawInputDeviceList>() as u32;
    let rc = unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &mut count, entry_sz) };
    if rc == u32::MAX || count == 0 {
        SONY_HID_DETECTED.store(false, Ordering::Release);
        return false;
    }
    let mut list = vec![RawInputDeviceList::default(); count as usize];
    let got = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut count, entry_sz) };
    if got == u32::MAX {
        return SONY_HID_DETECTED.load(Ordering::Relaxed);
    }
    let found = list[..got as usize]
        .iter()
        .filter(|d| d.dw_type == RIM_TYPEHID)
        .find_map(|d| sony_product(d.h_device));
    if let Some(pid) = found {
        crate::log_line(&format!("controller: PlayStation pad present (PID {pid:04X})"));
    }
    SONY_HID_DETECTED.store(found.is_some(), Ordering::Release);
    found.is_some()
}

/// Initialize controller prompt preferences from `config/opfor.ini` and scan Sony HID devices.
pub fn init(opfor_root: &Path) {
    let ini_path = opfor_root.join("config").join("opfor.ini");
    let ini = crate::ini::read(&ini_path);
    let pref = parse_prompt_pref(&ini);
    PROMPT_PREF.store(pref as u8, Ordering::Release);
    let sony = refresh_sony_hid_presence();
    crate::input_scheme::init(opfor_root);
    crate::pad::init(opfor_root, &ini);
    crate::log_line(&format!(
        "controller: initialized (pref={pref:?}, sony_vid_054c_hid={sony}, active_pad={:?})",
        active_gamepad_device()
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prompt_pref_values() {
        assert_eq!(parse_prompt_pref("controller_prompts=ps3\n"), PromptPref::PlayStation);
        assert_eq!(
            parse_prompt_pref("controller_prompts=DualSense\n"),
            PromptPref::PlayStation
        );
        assert_eq!(parse_prompt_pref("controller_prompts=xbox360\n"), PromptPref::Xbox);
        assert_eq!(parse_prompt_pref("controller_prompts=auto\n"), PromptPref::Auto);
        assert_eq!(parse_prompt_pref("other=1\n"), PromptPref::Auto);
    }

    #[test]
    fn prompt_pref_is_read_like_every_other_ini_key() {
        // CODE-BUGS1: spaces around '=', the key's case, a quoted value, a section header, a BOM
        assert_eq!(parse_prompt_pref("controller_prompts = xbox\n"), PromptPref::Xbox);
        assert_eq!(
            parse_prompt_pref("[input]\r\nController_Prompts\t=  ps3  \r\n"),
            PromptPref::PlayStation
        );
        assert_eq!(parse_prompt_pref("controller_prompts = \"xbox\"\n"), PromptPref::Xbox);
        assert_eq!(
            parse_prompt_pref("\u{FEFF}controller_prompts=ps3\n"),
            PromptPref::PlayStation
        );
        // a commented-out line is not the setting
        assert_eq!(parse_prompt_pref("; controller_prompts = ps3\n"), PromptPref::Auto);
        assert_eq!(
            parse_prompt_pref("# controller_prompts=xbox\ncontroller_prompts = ps3\n"),
            PromptPref::PlayStation
        );
        // a key that only starts with the name is another key
        assert_eq!(parse_prompt_pref("controller_prompts_old = xbox\n"), PromptPref::Auto);
    }

    #[test]
    fn resolves_three_way_gamepad_device() {
        assert_eq!(
            resolve_gamepad_device(PromptPref::Auto, true),
            InputDevice::GamepadPlayStation
        );
        assert_eq!(
            resolve_gamepad_device(PromptPref::Auto, false),
            InputDevice::GamepadXbox
        );
        assert_eq!(
            resolve_gamepad_device(PromptPref::PlayStation, false),
            InputDevice::GamepadPlayStation
        );
        assert_eq!(resolve_gamepad_device(PromptPref::Xbox, true), InputDevice::GamepadXbox);
    }

    #[test]
    fn host03_rid_device_info_is_windows_32_bytes() {
        // RID_DEVICE_INFO on x86 and x64: cbSize + dwType + a 24-byte union (the keyboard member)
        assert_eq!(std::mem::size_of::<RidDeviceInfo>(), 32);
        assert_eq!(std::mem::offset_of!(RidDeviceInfo, hid), 8);
        assert_eq!(std::mem::size_of::<RidDeviceInfoHid>(), 16);
    }

    #[test]
    fn parses_ds4_and_dualsense_usb_reports_to_xinput() {
        // DS4 USB report 0x01: Cross (0x20) + D-Pad Up (0x00), L1 (0x01), L2=200, R2=255
        let ds4 = [0x01, 128, 0, 255, 128, 0x20, 0x01, 0, 200, 255];
        let gp = parse_sony_hid_report(PID_DS4_V2, &ds4).unwrap();
        assert_eq!(gp.buttons, xb::A | xb::DPAD_UP | xb::LEFT_SHOULDER);
        assert_eq!(gp.left_trigger, 200);
        assert_eq!(gp.right_trigger, 255);
        assert!(gp.thumb_ly > 30_000); // Y inverted up -> positive
        assert!(gp.thumb_rx > 30_000);

        // DualSense USB report 0x01 (64 bytes): Circle (0x40) + hat neutral (0x08), Options (0x20), L2=10, R2=180
        let mut ds5 = [0u8; 64];
        ds5[..10].copy_from_slice(&[0x01, 128, 128, 128, 128, 10, 180, 0, 0x48, 0x20]);
        let gp5 = parse_sony_hid_report(PID_DUALSENSE, &ds5).unwrap();
        assert_eq!(gp5.buttons, xb::B | xb::START);
        assert_eq!(gp5.left_trigger, 10);
        assert_eq!(gp5.right_trigger, 180);
    }

    #[test]
    fn host03_parses_bluetooth_reports() {
        // DS4 Bluetooth full report 0x11: two header bytes, then the USB layout
        let mut bt = [0u8; 78];
        bt[..12].copy_from_slice(&[0x11, 0xC0, 0x00, 128, 128, 0, 128, 0x18, 0x02, 0, 0, 77]);
        let gp = parse_sony_hid_report(PID_DS4_V1, &bt).unwrap();
        assert_eq!(gp.buttons, xb::X | xb::RIGHT_SHOULDER); // Square, hat 8 (neutral), R1
        assert_eq!(gp.right_trigger, 77);
        assert!(gp.thumb_rx < -30_000);
        // DualSense Bluetooth full report 0x31: one header byte, then the USB layout
        let mut ds5 = [0u8; 78];
        ds5[..11].copy_from_slice(&[0x31, 0x01, 128, 128, 128, 255, 0, 99, 0, 0x88, 0x40]);
        let gp5 = parse_sony_hid_report(PID_DUALSENSE, &ds5).unwrap();
        assert_eq!(gp5.buttons, xb::Y | xb::LEFT_THUMB);
        assert_eq!(gp5.right_trigger, 99);
        assert!(gp5.thumb_ry < -30_000); // stick pulled down
        // DualSense Bluetooth simple report 0x01 (10 bytes): DualShock 4 layout
        let simple = [0x01, 128, 128, 128, 128, 0x24, 0x00, 0, 5, 6];
        let gps = parse_sony_hid_report(PID_DUALSENSE, &simple).unwrap();
        assert_eq!(gps.buttons, xb::A | xb::DPAD_DOWN);
        assert_eq!((gps.left_trigger, gps.right_trigger), (5, 6));
        // unknown report ids are ignored
        assert!(parse_sony_hid_report(PID_DS4_V2, &[0x05, 0, 0]).is_none());
    }

    #[test]
    fn host03_parses_dualshock3_usb_report() {
        let mut r = [0u8; 49];
        r[0] = 0x01;
        r[2] = 0x08 | 0x10; // Start, Up
        r[3] = 0x40 | 0x04; // Cross, L1
        r[6] = 0;
        r[7] = 128;
        r[8] = 128;
        r[9] = 128;
        r[18] = 12;
        r[19] = 250;
        let gp = parse_sony_hid_report(PID_DS3, &r).unwrap();
        assert_eq!(gp.buttons, xb::START | xb::DPAD_UP | xb::A | xb::LEFT_SHOULDER);
        assert_eq!((gp.left_trigger, gp.right_trigger), (12, 250));
        assert!(gp.thumb_lx < -30_000);
    }

    #[test]
    fn host03_stale_and_removed_sony_state_is_not_served() {
        let gp = XInputGamepad {
            buttons: xb::A,
            ..Default::default()
        };
        *SONY_STATE.lock().unwrap() = Some(SonyState {
            state: XInputState {
                packet_number: 1,
                gamepad: gp,
            },
            device: 0x1234,
            at: Instant::now(),
        });
        let mut out = XInputState::default();
        assert!(poll_sony_xinput(&mut out));
        assert_eq!(out.gamepad, gp);
        // a removal of another device keeps it; of this one clears it
        if let Ok(mut g) = SONY_STATE.lock()
            && g.as_ref().is_some_and(|s| s.device == 0x9999)
        {
            *g = None;
        }
        assert!(poll_sony_xinput(&mut out));
        *SONY_STATE.lock().unwrap() = Some(SonyState {
            state: XInputState::default(),
            device: 0x1234,
            at: Instant::now() - Duration::from_millis(SONY_STALE_MS + 50),
        });
        assert!(!poll_sony_xinput(&mut out));
        assert!(SONY_STATE.lock().unwrap().is_none());
    }
}
