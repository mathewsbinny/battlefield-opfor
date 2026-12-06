//! The pad in play (HOST-02): one pad read for the game and the host's menus, fed into the game's own global pad.
//!
//! - **Source:** the scripted virtual pad when one is set (`[dev] virtual_pad = <file>` or `OPFOR_VIRTUAL_PAD`, for
//!   unattended tests), else the first connected XInput slot (slots scanned once a second while none answers), else a
//!   PlayStation pad through the raw-input bridge (`controller`).
//! - **Into the game:** the global pad (`0x0150A470`) is filled by its update (`0x007CC4A0`: 18 `IDB_` floats at +0,
//!   four axes at +0x68, LX LY RX RY, Y up) only from a DirectInput device, and the client input (`0x007D2480`) skips
//!   the update and the merge when there is none (`je` at `0x007D24F9`). The `je` is made a no-op and the update is
//!   detoured: an XInput / Sony / virtual state fills the floats, else the original runs when there is a device, else
//!   the pad reads idle. The merge then works as for a DirectInput pad: the floats > 0.1 into the button mask, the
//!   axes times the joystick sliders.
//! - **Bindings:** DICE's PC patch unbound every pad entry, so each era's console layout is written into the era's
//!   user input maps (`opfor_vfs::inputmap`) on the era folder's first use in a run (rows the player bound are kept).
//! - **Inventory cycle:** the console games cycle weapons with one press (BFBC2's Y; BF1943 / BFBC1's RB / LB); the
//!   PC concept steps once per frame while held, so a press becomes a one-frame pulse on `IDB_Rtopright` (next) or
//!   `IDB_Rtopleft` (previous), the two triggers the PC pad never has.
//! - **Scoreboard:** BFBC2 / Vietnam's Back is spot / order when tapped and the scoreboard while held (from
//!   [`BACK_HOLD`]): held, the host lifts `IDB_alt` and holds `IDB_Rtopleft` (bound to `ConceptScoreboard`, with its
//!   Tab key kept). BF1943 and BFBC1 use both pulse slots for the inventory, so their Back carries the scoreboard
//!   itself.
//! - **Look:** the game's Default concepts bind the right stick to the soldier's yaw / pitch unscaled, so a stick
//!   reached the PC aimer (made for mouse counts) at full range and turned many times the console rate. The host
//!   shapes the right stick to the era's console curve and speeds ([`opfor_vfs::inputmap::look_tuning`]); vehicle
//!   rows scale it back to 0 - 1. `[input] look_speed` (default 1) multiplies the rate.
//! - **Presets (INP6):** `[input] stick_preset` / `button_preset` apply to the read before it is used.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use opfor_vfs::ModeId;

use crate::controller::{XInputGamepad, XInputState, xb};

/// Which device the read came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    XInput,
    Sony,
    Virtual,
}

/// XInput's own dead zones (`XINPUT_GAMEPAD_*_THUMB_DEADZONE`, `XINPUT_GAMEPAD_TRIGGER_THRESHOLD`).
pub const LEFT_DEADZONE: i16 = 7849;
pub const RIGHT_DEADZONE: i16 = 8689;
pub const TRIGGER_THRESHOLD: u8 = 30;

/// The game's global pad and the fields the detour writes.
#[allow(dead_code)] // documents the detour's target; the update receives it as `this`
pub const GLOBAL_PAD: usize = 0x0150_A470;
pub const PAD_UPDATE: usize = 0x007C_C4A0;
/// `push ebp; mov ebp, esp; and esp, -8` (whole instructions, 6 bytes).
pub const PAD_UPDATE_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF8];
/// The client input's "no DirectInput device" branch around the update and the merge.
pub const NO_DEVICE_JE: usize = 0x007D_24F9;
pub const NO_DEVICE_JE_BYTES: [u8; 6] = [0x0F, 0x84, 0xB8, 0x00, 0x00, 0x00];
/// The byte the update's POV read checks first (the window has focus).
pub const APP_ACTIVE: usize = 0x0155_D024;

/// `IDB_` float indices in the global pad (+0 .. +0x44).
pub mod idb {
    pub const LUP: usize = 0;
    pub const LDOWN: usize = 1;
    pub const LLEFT: usize = 2;
    pub const LRIGHT: usize = 3;
    pub const RUP: usize = 4;
    pub const RDOWN: usize = 5;
    pub const RLEFT: usize = 6;
    pub const RRIGHT: usize = 7;
    pub const RTOPLEFT: usize = 8;
    pub const RTOPRIGHT: usize = 9;
    pub const LTHUMB: usize = 10;
    pub const RTHUMB: usize = 11;
    pub const START: usize = 12;
    pub const ALT: usize = 13;
    pub const LTRIGGER: usize = 14;
    pub const RTRIGGER: usize = 15;
    pub const LTRIGGER2: usize = 16;
    pub const RTRIGGER2: usize = 17;
    pub const COUNT: usize = 18;
}

/// One frame for the global pad: the 18 `IDB_` floats and the four axes (LX, LY, RX, RY; Y up).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PadFrame {
    pub buttons: [f32; idb::COUNT],
    pub axes: [f32; 4],
}

/// `[input] look_speed` as f32 bits (1.0 by default).
static LOOK_SPEED: AtomicU32 = AtomicU32::new(0x3F80_0000);
/// Dev tuning from the virtual pad file (`yaw_mul`, `pitch_mul`; 1.0 when absent), for live calibration.
static YAW_MUL: AtomicU32 = AtomicU32::new(0x3F80_0000);
static PITCH_MUL: AtomicU32 = AtomicU32::new(0x3F80_0000);

/// The era's user folder for the look tuning.
#[must_use]
pub const fn era_folder(mode: ModeId) -> &'static str {
    match mode {
        ModeId::Bfbc2 | ModeId::Vietnam => "BFBC2",
        ModeId::Bf1943 => "BF1943",
        ModeId::Bfbc1 => "BFBC1",
    }
}

/// Shape the right stick (after its dead zone, -1 - 1, Y up) to the era's console look rate, sent as the era's look
/// value per rad/s: radially, so the direction is kept.
#[must_use]
pub fn shape_look(rx: f32, ry: f32, mode: ModeId, speed: f32) -> (f32, f32) {
    use opfor_vfs::inputmap::look_tuning;
    let m = (rx * rx + ry * ry).sqrt();
    if m <= 0.0 {
        return (0.0, 0.0);
    }
    let tune = look_tuning(era_folder(mode));
    let t = tune.curve_at(m.min(1.0)) * speed / m * tune.rate;
    (rx * t * tune.yaw_speed, ry * t * tune.pitch_speed)
}

/// How long Back is held before it is the scoreboard (BFBC2 / Vietnam).
pub const BACK_HOLD: Duration = Duration::from_millis(300);

/// The buttons whose press cycles the inventory in an era: (next, previous).
#[must_use]
pub const fn cycle_buttons(mode: ModeId) -> (u16, u16) {
    match mode {
        // BFBC2's console Y ("switch weapon"); no "previous".
        ModeId::Bfbc2 | ModeId::Vietnam => (xb::Y, 0),
        // BF1943 and BFBC1: RB next, LB previous.
        ModeId::Bf1943 | ModeId::Bfbc1 => (xb::RB, xb::LB),
    }
}

/// Build a frame from a pad state (after presets): XInput's dead zones (radial for the sticks), the triggers as
/// independent axes, the inventory pulses from the buttons pressed since `prev_buttons`, and (BFBC2 / Vietnam)
/// the scoreboard while `back_held` (Back down for [`BACK_HOLD`]).
#[must_use]
pub fn frame_from(gp: &XInputGamepad, mode: ModeId, prev_buttons: u16, back_held: bool) -> PadFrame {
    use crate::input_scheme::{apply_radial_deadzone, split_triggers};
    let deadzone = |v: i16| f32::from(v) / 32767.0;
    let (lx, ly) = apply_radial_deadzone(gp.thumb_lx, gp.thumb_ly, deadzone(LEFT_DEADZONE));
    let (rx, ry) = apply_radial_deadzone(gp.thumb_rx, gp.thumb_ry, deadzone(RIGHT_DEADZONE));
    let (lt, rt) = split_triggers(gp.left_trigger, gp.right_trigger, TRIGGER_THRESHOLD);
    let b = gp.buttons;
    let on = |mask: u16| if b & mask != 0 { 1.0 } else { 0.0 };
    let mut f = PadFrame::default();
    f.buttons[idb::LUP] = on(xb::DPAD_UP);
    f.buttons[idb::LDOWN] = on(xb::DPAD_DOWN);
    f.buttons[idb::LLEFT] = on(xb::DPAD_LEFT);
    f.buttons[idb::LRIGHT] = on(xb::DPAD_RIGHT);
    f.buttons[idb::RUP] = on(xb::Y);
    f.buttons[idb::RDOWN] = on(xb::A);
    f.buttons[idb::RLEFT] = on(xb::X);
    f.buttons[idb::RRIGHT] = on(xb::B);
    f.buttons[idb::LTHUMB] = on(xb::LEFT_THUMB);
    f.buttons[idb::RTHUMB] = on(xb::RIGHT_THUMB);
    f.buttons[idb::START] = on(xb::START);
    f.buttons[idb::ALT] = on(xb::BACK);
    f.buttons[idb::LTRIGGER] = lt;
    f.buttons[idb::RTRIGGER] = rt;
    f.buttons[idb::LTRIGGER2] = on(xb::LB);
    f.buttons[idb::RTRIGGER2] = on(xb::RB);
    let pressed = b & !prev_buttons;
    let (next, prev) = cycle_buttons(mode);
    if next != 0 && pressed & next != 0 {
        f.buttons[idb::RTOPRIGHT] = 1.0;
    }
    if prev != 0 && pressed & prev != 0 {
        f.buttons[idb::RTOPLEFT] = 1.0;
    }
    // BFBC2 / Vietnam have no "previous" pulse: their Rtopleft is the scoreboard
    if prev == 0 && back_held && b & xb::BACK != 0 {
        f.buttons[idb::ALT] = 0.0;
        f.buttons[idb::RTOPLEFT] = 1.0;
    }
    let (rx, ry) = shape_look(rx, ry, mode, f32::from_bits(LOOK_SPEED.load(Ordering::Relaxed)));
    let (rx, ry) = (
        rx * f32::from_bits(YAW_MUL.load(Ordering::Relaxed)),
        ry * f32::from_bits(PITCH_MUL.load(Ordering::Relaxed)),
    );
    f.axes = [lx, ly, rx, ry];
    f
}

// ---------------------------------------------------------------------------------------------------------------
// The virtual pad: `key = value` lines (`buttons` as XInput's mask, hex `0x..` or decimal; `lt`, `rt` 0 - 255;
// `lx`, `ly`, `rx`, `ry` -32768 - 32767). Written atomically by the test driver; read at most every 15 ms.
// ---------------------------------------------------------------------------------------------------------------

/// Parse a virtual pad file's text. Unknown keys and bad values are ignored.
#[must_use]
pub fn parse_virtual(text: &str) -> XInputGamepad {
    fn int(v: &str) -> Option<i64> {
        let v = v.trim();
        if let Some(h) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
            i64::from_str_radix(h, 16).ok()
        } else {
            v.parse().ok()
        }
    }
    let mut gp = XInputGamepad::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let Some(n) = int(v) else { continue };
        let axis = |n: i64| n.clamp(-32768, 32767) as i16;
        let trig = |n: i64| n.clamp(0, 255) as u8;
        match k.trim().to_ascii_lowercase().as_str() {
            "buttons" => gp.buttons = (n & 0xFFFF) as u16,
            "lt" => gp.left_trigger = trig(n),
            "rt" => gp.right_trigger = trig(n),
            "lx" => gp.thumb_lx = axis(n),
            "ly" => gp.thumb_ly = axis(n),
            "rx" => gp.thumb_rx = axis(n),
            "ry" => gp.thumb_ry = axis(n),
            _ => {}
        }
    }
    gp
}

struct VirtualPad {
    path: PathBuf,
    read_at: Option<Instant>,
    modified: Option<SystemTime>,
    state: Option<XInputGamepad>,
}

static VIRTUAL: Mutex<Option<VirtualPad>> = Mutex::new(None);

fn read_virtual() -> Option<XInputGamepad> {
    let mut g = VIRTUAL.lock().ok()?;
    let vp = g.as_mut()?;
    if vp
        .read_at
        .is_none_or(|t| t.elapsed() >= Duration::from_millis(15))
    {
        vp.read_at = Some(Instant::now());
        match std::fs::metadata(&vp.path).and_then(|m| m.modified()) {
            Ok(m) if Some(m) == vp.modified => {}
            Ok(m) => {
                vp.modified = Some(m);
                let text = std::fs::read_to_string(&vp.path).ok();
                vp.state = text.as_deref().map(parse_virtual);
                for (key, slot) in [("yaw_mul", &YAW_MUL), ("pitch_mul", &PITCH_MUL)] {
                    let v = text
                        .as_deref()
                        .and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix(key)))
                        .and_then(|r| r.trim().strip_prefix('='))
                        .and_then(|v| v.trim().parse::<f32>().ok())
                        .filter(|v| v.is_finite())
                        .unwrap_or(1.0);
                    slot.store(v.to_bits(), Ordering::Relaxed);
                }
            }
            Err(_) => {
                vp.modified = None;
                vp.state = None;
            }
        }
    }
    vp.state
}

// ---------------------------------------------------------------------------------------------------------------
// XInput: the first slot that answers; while none does, the four slots are asked once a second (asking an empty
// slot is slow).
// ---------------------------------------------------------------------------------------------------------------

type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

fn xinput() -> Option<XInputGetStateFn> {
    static FN: OnceLock<Option<XInputGetStateFn>> = OnceLock::new();
    *FN.get_or_init(|| {
        for dll in [
            b"xinput1_4.dll\0".as_slice(),
            b"xinput1_3.dll\0".as_slice(),
            b"xinput9_1_0.dll\0".as_slice(),
        ] {
            let h = unsafe { crate::win32::LoadLibraryA(dll.as_ptr()) };
            if !h.is_null() {
                let p =
                    unsafe { crate::win32::GetProcAddress(h, c"XInputGetState".as_ptr().cast()) };
                if !p.is_null() {
                    return Some(unsafe {
                        std::mem::transmute::<*const std::ffi::c_void, XInputGetStateFn>(p)
                    });
                }
            }
        }
        None
    })
}

struct Slot {
    index: Option<u32>,
    scanned: Option<Instant>,
}

static SLOT: Mutex<Slot> = Mutex::new(Slot {
    index: None,
    scanned: None,
});

fn read_xinput() -> Option<XInputGamepad> {
    let get = xinput()?;
    let mut slot = SLOT.lock().ok()?;
    if let Some(i) = slot.index {
        let mut st = XInputState::default();
        if unsafe { get(i, &mut st) } == 0 {
            return Some(st.gamepad);
        }
        crate::log_line(&format!("pad: XInput slot {i} gone"));
        slot.index = None;
    }
    if slot
        .scanned
        .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
    {
        return None;
    }
    slot.scanned = Some(Instant::now());
    for i in 0..4 {
        let mut st = XInputState::default();
        if unsafe { get(i, &mut st) } == 0 {
            crate::log_line(&format!("pad: XInput pad in slot {i}"));
            slot.index = Some(i);
            return Some(st.gamepad);
        }
    }
    None
}

/// The pad's state this frame (presets applied) and where it came from; `None` when no pad is there.
#[must_use]
pub fn read_pad() -> Option<(XInputGamepad, Source)> {
    let (gp, src) = if let Some(gp) = read_virtual() {
        (gp, Source::Virtual)
    } else if let Some(gp) = read_xinput() {
        (gp, Source::XInput)
    } else {
        let mut st = XInputState::default();
        if !crate::controller::poll_sony_xinput(&mut st) {
            return None;
        }
        (st.gamepad, Source::Sony)
    };
    let (stick, button) = crate::input_scheme::presets();
    Some((crate::input_scheme::remap_gamepad(gp, stick, button), src))
}

/// Read `[input] look_speed` and the `[dev] virtual_pad` / `OPFOR_VIRTUAL_PAD` setting (env wins).
pub fn init(opfor_root: &Path, ini: &str) {
    if let Some(v) = crate::ini::get(ini, "input", "look_speed")
        .and_then(|v| v.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite() && *v > 0.0 && *v <= 4.0)
    {
        LOOK_SPEED.store(v.to_bits(), Ordering::Relaxed);
        crate::log_line(&format!("pad: look speed x{v}"));
    }
    let env = std::env::var("OPFOR_VIRTUAL_PAD")
        .ok()
        .filter(|v| !v.trim().is_empty());
    let cfg =
        env.or_else(|| crate::ini::get(ini, "dev", "virtual_pad").filter(|v| !v.trim().is_empty()));
    if let Some(v) = cfg {
        let p = PathBuf::from(v.trim());
        let path = if p.is_absolute() {
            p
        } else {
            opfor_root.join(p)
        };
        crate::log_line(&format!("pad: virtual pad from {}", path.display()));
        if let Ok(mut g) = VIRTUAL.lock() {
            *g = Some(VirtualPad {
                path,
                read_at: None,
                modified: None,
                state: None,
            });
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The bindings
// ---------------------------------------------------------------------------------------------------------------

/// Write the era's console pad layout into its user input maps in `input_dir` (`<era>\BFBC2\input`): each map is
/// the player's own file when it is the game's current form (`MapDataVersion` 11 and up), else the install's base
/// map (`cache\input\base`, from `opfor-cli input-maps`). A file is written only when something changed.
pub fn install_bindings(input_dir: &Path, folder: &str, install_root: Option<&Path>) {
    use opfor_vfs::inputmap::{
        Doc, MAP_DATA_VERSION, USER_MAPS, apply_layout, layout_for, retire_rows, retired_for,
    };
    let layout = layout_for(folder);
    let retired = retired_for(folder);
    let base = install_root.map(|r| r.join("cache").join("input").join("base"));
    let mut total = 0usize;
    for map in USER_MAPS {
        let path = input_dir.join(format!("{map}.dbx"));
        let own = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| Doc::parse(&t).ok())
            .filter(|d| d.map_data_version().is_some_and(|v| v >= MAP_DATA_VERSION));
        let had_own = own.is_some();
        let doc = own.or_else(|| {
            let p = base.as_ref()?.join(format!("{map}.dbx"));
            Doc::parse(&std::fs::read_to_string(p).ok()?).ok()
        });
        let Some(mut doc) = doc else {
            crate::log_line(&format!(
                "pad: no {map} input map to bind (run `opfor-cli input-maps`)"
            ));
            continue;
        };
        let retired_rows = retire_rows(&mut doc, map, &retired).unwrap_or_default();
        match apply_layout(&mut doc, map, &layout).map(|mut c| {
            c.extend(retired_rows);
            c
        }) {
            Ok(changes) if changes.is_empty() && had_own => {}
            Ok(changes) => {
                let _ = std::fs::create_dir_all(input_dir);
                let tmp = path.with_extension("dbx.tmp");
                let written = std::fs::write(&tmp, doc.to_game_xml())
                    .and_then(|()| std::fs::rename(&tmp, &path));
                match written {
                    Ok(()) => {
                        total += changes.len();
                        crate::log_line(&format!(
                            "pad: {folder} {map}: {} pad binding(s) written{}",
                            changes.len(),
                            if had_own { "" } else { " (from the base map)" }
                        ));
                    }
                    Err(e) => crate::log_line(&format!("pad: write {}: {e}", path.display())),
                }
            }
            Err(e) => crate::log_line(&format!("pad: {folder} {map}: {e}")),
        }
    }
    crate::log_line(&format!("pad: {folder} bindings ready ({total} change(s))"));
}

// ---------------------------------------------------------------------------------------------------------------
// The hook
// ---------------------------------------------------------------------------------------------------------------

static PREV_BUTTONS: AtomicU16 = AtomicU16::new(0);
/// When Back went down (for the scoreboard hold).
static BACK_DOWN: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether Back has been down for [`BACK_HOLD`], tracking its press time.
fn back_held(buttons: u16) -> bool {
    let Ok(mut g) = BACK_DOWN.lock() else {
        return false;
    };
    if buttons & xb::BACK == 0 {
        *g = None;
        return false;
    }
    g.get_or_insert_with(Instant::now).elapsed() >= BACK_HOLD
}
/// The first pad input of the run has been logged.
static FED: AtomicBool = AtomicBool::new(false);

fn active_mode() -> ModeId {
    crate::hooks::STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.active))
        .unwrap_or(ModeId::Bfbc2)
}

/// This frame's pad for the game: `None` leaves the update to the game (no pad here).
fn game_frame() -> Option<PadFrame> {
    let (gp, src) = read_pad()?;
    #[cfg(target_arch = "x86")]
    let focused = src == Source::Virtual || unsafe { *(APP_ACTIVE as *const u8) } != 0;
    #[cfg(not(target_arch = "x86"))]
    let focused = src == Source::Virtual;
    let gp = if focused {
        gp
    } else {
        XInputGamepad::default()
    };
    let prev = PREV_BUTTONS.swap(gp.buttons, Ordering::AcqRel);
    let mode = active_mode();
    if crate::controller::gamepad_active(&gp) && !FED.swap(true, Ordering::AcqRel) {
        crate::log_line(&format!(
            "pad: first pad input fed to the game ({src:?}, {mode:?}, buttons {:#06X})",
            gp.buttons
        ));
    }
    Some(frame_from(&gp, mode, prev, back_held(gp.buttons)))
}

#[cfg(target_arch = "x86")]
type PadUpdateFn = unsafe extern "fastcall" fn(*mut std::ffi::c_void, *mut std::ffi::c_void);
#[cfg(target_arch = "x86")]
static ORIG_PAD_UPDATE: OnceLock<PadUpdateFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_pad_update(
    pad: *mut std::ffi::c_void,
    edx: *mut std::ffi::c_void,
) {
    if pad.is_null() {
        return;
    }
    let p = pad.cast::<f32>();
    if let Some(f) = game_frame() {
        unsafe {
            for (i, v) in f.buttons.iter().enumerate() {
                p.add(i).write(*v);
            }
            for (i, v) in f.axes.iter().enumerate() {
                p.add(0x68 / 4 + i).write(*v);
            }
        }
        return;
    }
    PREV_BUTTONS.store(0, Ordering::Release);
    // The pad's DirectInput device pointer (+0x84, `0x0150A4F4` for the global pad at `GLOBAL_PAD`).
    let has_device = unsafe { *((pad as usize + 0x84) as *const usize) } != 0;
    if has_device && let Some(&orig) = ORIG_PAD_UPDATE.get() {
        unsafe { orig(pad, edx) };
        return;
    }
    unsafe {
        for i in 0..idb::COUNT {
            p.add(i).write(0.0);
        }
        for i in 0..4 {
            p.add(0x68 / 4 + i).write(0.0);
        }
    }
}

/// Install the pad feed: the update's detour, then the client input's branch (only once the detour is in, so the
/// game never calls the original update without a device). Returns the number of patches made.
///
/// # Safety
/// The mapped image must be build 795745 (checked byte for byte at both sites).
#[cfg(target_arch = "x86")]
pub unsafe fn install() -> usize {
    let Some(tramp) = (unsafe {
        crate::hooks::install_detour(
            PAD_UPDATE,
            &PAD_UPDATE_PROLOGUE,
            detour_pad_update as *const std::ffi::c_void,
        )
    }) else {
        crate::log_line("pad: the pad update does not match build 795745; pad feed off");
        return 0;
    };
    let _ = ORIG_PAD_UPDATE
        .set(unsafe { std::mem::transmute::<*const std::ffi::c_void, PadUpdateFn>(tramp) });
    if unsafe { crate::hooks::patch_verified(NO_DEVICE_JE, &NO_DEVICE_JE_BYTES, &[0x90; 6]) } {
        crate::log_line("pad: pad feed installed (update detoured, no-device branch removed)");
        2
    } else {
        crate::log_line(
            "pad: the client input's branch does not match; only a DirectInput pad is fed",
        );
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gp(buttons: u16) -> XInputGamepad {
        XInputGamepad {
            buttons,
            ..XInputGamepad::default()
        }
    }

    #[test]
    fn buttons_land_on_the_idb_order() {
        let f = frame_from(
            &gp(xb::A | xb::DPAD_LEFT | xb::BACK | xb::RB),
            ModeId::Bfbc2,
            0,
            false,
        );
        assert_eq!(f.buttons[idb::RDOWN], 1.0);
        assert_eq!(f.buttons[idb::LLEFT], 1.0);
        assert_eq!(f.buttons[idb::ALT], 1.0);
        assert_eq!(f.buttons[idb::RTRIGGER2], 1.0);
        let lit = f.buttons.iter().filter(|v| **v > 0.0).count();
        assert_eq!(lit, 4);
    }

    #[test]
    fn sticks_and_triggers_have_dead_zones() {
        let mut g = gp(0);
        g.thumb_lx = 7000;
        g.thumb_ry = 32767;
        g.left_trigger = 20;
        g.right_trigger = 255;
        let f = frame_from(&g, ModeId::Bfbc2, 0, false);
        assert_eq!(f.axes[0], 0.0);
        let (_, full_y) = opfor_vfs::inputmap::look_tuning("BFBC2").full_stick();
        assert!((f.axes[3] / full_y - 1.0).abs() < 1e-3, "RY up is + (shaped)");
        assert_eq!(f.buttons[idb::LTRIGGER], 0.0);
        assert!((f.buttons[idb::RTRIGGER] - 1.0).abs() < 1e-4);
        g.thumb_lx = 0;
        g.thumb_ly = -32768;
        let f = frame_from(&g, ModeId::Bfbc2, 0, false);
        assert!(f.axes[1] < -0.99, "LY down is -1");
    }

    #[test]
    fn cycle_pulses_once_per_press_per_era() {
        // BFBC2: Y pulses "next" on the press only.
        let f = frame_from(&gp(xb::Y), ModeId::Bfbc2, 0, false);
        assert_eq!(f.buttons[idb::RTOPRIGHT], 1.0);
        assert_eq!(f.buttons[idb::RUP], 1.0);
        let held = frame_from(&gp(xb::Y), ModeId::Bfbc2, xb::Y, false);
        assert_eq!(held.buttons[idb::RTOPRIGHT], 0.0);
        // BFBC2's bumpers never cycle.
        let f = frame_from(&gp(xb::LB | xb::RB), ModeId::Vietnam, 0, false);
        assert_eq!(f.buttons[idb::RTOPRIGHT] + f.buttons[idb::RTOPLEFT], 0.0);
        // BF1943 / BFBC1: RB next, LB previous.
        for mode in [ModeId::Bf1943, ModeId::Bfbc1] {
            let f = frame_from(&gp(xb::RB), mode, 0, false);
            assert_eq!(
                (f.buttons[idb::RTOPRIGHT], f.buttons[idb::RTOPLEFT]),
                (1.0, 0.0)
            );
            let f = frame_from(&gp(xb::LB), mode, 0, false);
            assert_eq!(
                (f.buttons[idb::RTOPRIGHT], f.buttons[idb::RTOPLEFT]),
                (0.0, 1.0)
            );
            let f = frame_from(&gp(xb::Y), mode, 0, false);
            assert_eq!(f.buttons[idb::RTOPRIGHT], 0.0);
        }
    }

    #[test]
    fn the_right_stick_is_shaped_to_the_console_rate() {
        for mode in [ModeId::Bfbc2, ModeId::Vietnam, ModeId::Bf1943, ModeId::Bfbc1] {
            let tune = opfor_vfs::inputmap::look_tuning(era_folder(mode));
            let (fx, fy) = tune.full_stick();
            let (x, y) = shape_look(1.0, 0.0, mode, 1.0);
            assert!((x / fx - 1.0).abs() < 1e-5 && y == 0.0, "{mode:?}");
            let (x, y) = shape_look(0.0, -1.0, mode, 1.0);
            assert!(x == 0.0 && (y / fy + 1.0).abs() < 1e-5, "{mode:?}");
            // monotonic, small near the dead zone, direction kept
            let (a, _) = shape_look(0.1, 0.0, mode, 1.0);
            let (b, _) = shape_look(0.5, 0.0, mode, 1.0);
            assert!(0.0 < a && a < b && b < fx, "{mode:?}");
            let (x, y) = shape_look(0.6, 0.8, mode, 1.0);
            assert!(x > 0.0 && y > 0.0);
            assert_eq!(shape_look(0.0, 0.0, mode, 1.0), (0.0, 0.0));
        }
        // BFBC2: the console's 1.75 rad/s yaw at a full stick is 0.001; speed doubles it
        let (x, _) = shape_look(1.0, 0.0, ModeId::Bfbc2, 2.0);
        assert!((x - 0.002).abs() < 1e-6);
        // a frame carries the shaped stick
        let mut g = gp(0);
        g.thumb_rx = 32767;
        let f = frame_from(&g, ModeId::Bfbc2, 0, false);
        assert!((f.axes[2] - 0.001).abs() < 1e-5);
    }

    #[test]
    fn back_held_is_the_scoreboard_in_bfbc2_only() {
        // tapped: spot / order (Back), no scoreboard
        let f = frame_from(&gp(xb::BACK), ModeId::Bfbc2, 0, false);
        assert_eq!((f.buttons[idb::ALT], f.buttons[idb::RTOPLEFT]), (1.0, 0.0));
        // held: the scoreboard slot instead of Back
        for mode in [ModeId::Bfbc2, ModeId::Vietnam] {
            let f = frame_from(&gp(xb::BACK), mode, xb::BACK, true);
            assert_eq!((f.buttons[idb::ALT], f.buttons[idb::RTOPLEFT]), (0.0, 1.0));
        }
        // BF1943 / BFBC1: Back stays Back (their Rtopleft is "previous item")
        for mode in [ModeId::Bf1943, ModeId::Bfbc1] {
            let f = frame_from(&gp(xb::BACK), mode, xb::BACK, true);
            assert_eq!((f.buttons[idb::ALT], f.buttons[idb::RTOPLEFT]), (1.0, 0.0));
        }
        // the hold timer: released resets
        assert!(!back_held(xb::BACK));
        assert!(!back_held(0));
    }

    #[test]
    fn virtual_pad_file_parses() {
        let g = parse_virtual("buttons=0x1010\nlt=300\nrt=12\nlx=-40000\nry=1234\nbogus=1\nly=x\n");
        assert_eq!(g.buttons, 0x1010);
        assert_eq!(g.left_trigger, 255);
        assert_eq!(g.right_trigger, 12);
        assert_eq!(g.thumb_lx, -32768);
        assert_eq!(g.thumb_ry, 1234);
        assert_eq!(g.thumb_ly, 0);
    }

    const PARTITION: &str = r#"<partition guid="1" primaryInstance="5780A065-4637-4FE3-9466-F8E589382CB9">
	<instance guid="5780A065-4637-4FE3-9466-F8E589382CB9" type="GameSharedResources.EntryInputActionMapsData">
		<field name="DefaultInputActionMap">0</field>
		<array name="InputActionMaps">
			<item ref="1808a3c4-8c5b-4950-9c4c-21a020acaee6" />
		</array>
	</instance>
	<instance guid="1808A3C4-8C5B-4950-9C4C-21A020ACAEE6" type="GameSharedResources.EntryInputActionMapData">
		<array name="Actions">
			<item ref="aaaaaaaa-0000-0000-0000-000000000001" />
		</array>
		<field name="PlatformSpecific">IampXenon</field>
		<field name="Slot">IAMESlot1</field>
	</instance>
	<instance guid="AAAAAAAA-0000-0000-0000-000000000001" type="GameSharedResources.InputActionsData">
		<field name="ConceptIdentifier">ConceptFire</field>
		<array name="InputActions">
		</array>
	</instance>
</partition>"#;

    #[test]
    fn bindings_install_from_the_base_maps_and_settle() {
        use opfor_vfs::inputmap::{Doc, USER_MAPS, user_map_from_partitions};
        let dir = std::env::temp_dir().join(format!("opfor-pad-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let base = dir.join("install").join("cache").join("input").join("base");
        std::fs::create_dir_all(&base).unwrap();
        let part = Doc::parse(PARTITION).unwrap();
        let user = user_map_from_partitions(&part, None).unwrap().to_game_xml();
        for map in USER_MAPS {
            std::fs::write(base.join(format!("{map}.dbx")), &user).unwrap();
        }
        let input = dir.join("era").join("BFBC2").join("input");
        install_bindings(&input, "BFBC2", Some(&dir.join("install")));
        let first = std::fs::read_to_string(input.join("infantry.dbx")).unwrap();
        assert!(first.contains("IDB_Rtrigger"), "fire bound on RT");
        // A second run changes nothing.
        install_bindings(&input, "BFBC2", Some(&dir.join("install")));
        assert_eq!(
            std::fs::read_to_string(input.join("infantry.dbx")).unwrap(),
            first
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
