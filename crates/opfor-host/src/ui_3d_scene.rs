//! UI 3D scene host glue (`HK4`): verified `frostbite.bin` (build 795745) hook foundation for
//! BFBC1's Gunrack 3D showroom (`GRK1`–`GRK4`) and console UI 3D scene commands.
//!
//! Verified against `engine/frostbite.bin`:
//! - `LOAD_SCENE_ADDR` (`0x00FA8D80`, prologue `83 EC 10 56 8B F1`): UI 3D scene loader.
//! - `BIND_SCENE_ADDR` (`0x00FA4BF0`, prologue `83 EC 1C 53 55 56`): APT-to-3D-scene bind body.
//! - `CREATE_VIEW_ADDR` (`0x00FA4550`, prologue `83 EC 0C 53 55 56`): UI 3D render view creator.
//! - `SCENE_AUX_ADDR` (`0x00FA7EB0`, prologue `56 8B F1 57 C7 06 68 F5 4A 01`): UI 3D scene ctor.
//!
//! Active only in `ModeId::Bfbc1`; BFBC2, Vietnam, and BF1943 pass through untouched.

#![allow(dead_code)]

#[cfg(target_arch = "x86")]
use std::ffi::c_void;
use std::sync::Mutex;
#[cfg(target_arch = "x86")]
use std::sync::OnceLock;

use opfor_vfs::ModeId;

/// `loadScene` (`thiscall`: `sub esp, 0x10; push esi; mov esi, ecx`).
pub const LOAD_SCENE_ADDR: usize = 0x00FA_8D80;
pub const LOAD_SCENE_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x10, 0x56, 0x8B, 0xF1];

/// `bind` body (`thiscall`: `sub esp, 0x1C; push ebx; push ebp; push esi`).
pub const BIND_SCENE_ADDR: usize = 0x00FA_4BF0;
pub const BIND_SCENE_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x1C, 0x53, 0x55, 0x56];

/// `createView` (`thiscall`: `sub esp, 0x0C; push ebx; push ebp; push esi`).
pub const CREATE_VIEW_ADDR: usize = 0x00FA_4550;
pub const CREATE_VIEW_PROLOGUE: [u8; 6] = [0x83, 0xEC, 0x0C, 0x53, 0x55, 0x56];

/// UI 3D scene auxiliary ctor (`thiscall`: `push esi; mov esi, ecx; push edi; mov [esi], 0x014AF568`).
pub const SCENE_AUX_ADDR: usize = 0x00FA_7EB0;
pub const SCENE_AUX_PROLOGUE: [u8; 10] =
    [0x56, 0x8B, 0xF1, 0x57, 0xC7, 0x06, 0x68, 0xF5, 0x4A, 0x01];

/// Runtime state of the UI 3D scene manager (Gunrack showroom stack & weapon/camera state).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ui3dSceneState {
    pub enabled: bool,
    pub scene_stack: Vec<String>,
    pub bound_target: String,
    pub current_weapon: String,
    pub camera_zoomed: bool,
}

impl Ui3dSceneState {
    /// Apply a console UI 3D scene command (`load3D`, `bind3D`, `pop3D`, `unload3D`,
    /// `enableSceneManager`, `setGunrackWeapon`, `zoomGunrackCamera`).
    pub fn handle_command(&mut self, cmd: &str, args: &str) -> bool {
        let a = args.trim();
        match cmd {
            "enableSceneManager" => {
                self.enabled = !matches!(a, "0" | "false" | "off");
                true
            }
            "load3D" => {
                if !a.is_empty() {
                    self.scene_stack.push(a.to_string());
                }
                true
            }
            "bind3D" => {
                self.bound_target = a.to_string();
                true
            }
            "pop3D" => {
                self.scene_stack.pop();
                true
            }
            "unload3D" => {
                if a.is_empty() {
                    self.scene_stack.clear();
                } else {
                    self.scene_stack.retain(|s| s != a);
                }
                self.bound_target.clear();
                true
            }
            "setGunrackWeapon" => {
                self.current_weapon = a.to_string();
                true
            }
            "zoomGunrackCamera" => {
                self.camera_zoomed =
                    matches!(a, "1" | "true" | "in") || (a.is_empty() && !self.camera_zoomed);
                true
            }
            _ => false,
        }
    }
}

static SCENE_STATE: Mutex<Ui3dSceneState> = Mutex::new(Ui3dSceneState {
    enabled: false,
    scene_stack: Vec::new(),
    bound_target: String::new(),
    current_weapon: String::new(),
    camera_zoomed: false,
});

/// Route a UI 3D scene command through `HK4` state.
pub fn handle_command(mode: ModeId, cmd: &str, args: &str) -> bool {
    if mode != ModeId::Bfbc1 {
        return false;
    }
    SCENE_STATE
        .lock()
        .ok()
        .is_some_and(|mut st| st.handle_command(cmd, args))
}

/// Read the active Gunrack weapon name (`extern.currentGunrackWeapon`).
#[must_use]
pub fn current_weapon() -> String {
    SCENE_STATE
        .lock()
        .ok()
        .map(|st| st.current_weapon.clone())
        .unwrap_or_default()
}

#[cfg(target_arch = "x86")]
type LoadSceneFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> u32;
#[cfg(target_arch = "x86")]
type BindSceneFn = unsafe extern "fastcall" fn(
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
) -> u32;
#[cfg(target_arch = "x86")]
type CreateViewFn = unsafe extern "fastcall" fn(
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
) -> *mut c_void;
#[cfg(target_arch = "x86")]
type SceneAuxFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void;

#[cfg(target_arch = "x86")]
static ORIG_LOAD_SCENE: OnceLock<LoadSceneFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_BIND_SCENE: OnceLock<BindSceneFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_CREATE_VIEW: OnceLock<CreateViewFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_SCENE_AUX: OnceLock<SceneAuxFn> = OnceLock::new();

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_load_scene(this: *mut c_void, edx: *mut c_void) -> u32 {
    if let Some(orig) = ORIG_LOAD_SCENE.get() {
        unsafe { orig(this, edx) }
    } else {
        0
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_bind_scene(
    this: *mut c_void,
    edx: *mut c_void,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
) -> u32 {
    if let Some(orig) = ORIG_BIND_SCENE.get() {
        unsafe { orig(this, edx, a1, a2, a3, a4, a5) }
    } else {
        0
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_create_view(
    this: *mut c_void,
    edx: *mut c_void,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
) -> *mut c_void {
    if let Some(orig) = ORIG_CREATE_VIEW.get() {
        unsafe { orig(this, edx, a1, a2, a3, a4, a5) }
    } else {
        std::ptr::null_mut()
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_scene_aux(this: *mut c_void, edx: *mut c_void) -> *mut c_void {
    if let Some(orig) = ORIG_SCENE_AUX.get() {
        unsafe { orig(this, edx) }
    } else {
        this
    }
}

/// Install the `HK4` UI 3D scene hooks when launching into `ModeId::Bfbc1`.
/// Returns `(installed, expected)`.
#[cfg(target_arch = "x86")]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    if initial_mode != ModeId::Bfbc1 {
        return (0, 0);
    }
    let mut installed = 0usize;
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            LOAD_SCENE_ADDR,
            &LOAD_SCENE_PROLOGUE,
            detour_load_scene as *const c_void,
        )
    } {
        let _ = ORIG_LOAD_SCENE
            .set(unsafe { std::mem::transmute::<*const c_void, LoadSceneFn>(tramp) });
        installed += 1;
    }
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            BIND_SCENE_ADDR,
            &BIND_SCENE_PROLOGUE,
            detour_bind_scene as *const c_void,
        )
    } {
        let _ = ORIG_BIND_SCENE
            .set(unsafe { std::mem::transmute::<*const c_void, BindSceneFn>(tramp) });
        installed += 1;
    }
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            CREATE_VIEW_ADDR,
            &CREATE_VIEW_PROLOGUE,
            detour_create_view as *const c_void,
        )
    } {
        let _ = ORIG_CREATE_VIEW
            .set(unsafe { std::mem::transmute::<*const c_void, CreateViewFn>(tramp) });
        installed += 1;
    }
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            SCENE_AUX_ADDR,
            &SCENE_AUX_PROLOGUE,
            detour_scene_aux as *const c_void,
        )
    } {
        let _ =
            ORIG_SCENE_AUX.set(unsafe { std::mem::transmute::<*const c_void, SceneAuxFn>(tramp) });
        installed += 1;
    }
    crate::log_line(&format!("hk4: UI 3D scene hooks installed ({installed}/4)"));
    (installed, 4)
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install(initial_mode: ModeId) -> (usize, usize) {
    if initial_mode == ModeId::Bfbc1 {
        (0, 4)
    } else {
        (0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hk4_scene_state_tracks_gunrack_lifecycle() {
        let mut st = Ui3dSceneState::default();
        assert!(st.handle_command("enableSceneManager", "1"));
        assert!(st.enabled);
        assert!(st.handle_command("load3D", "gunrack"));
        assert!(st.handle_command("bind3D", "mc_gunrack"));
        assert!(st.handle_command("setGunrackWeapon", "AEK971"));
        assert!(st.handle_command("zoomGunrackCamera", "1"));
        assert_eq!(st.scene_stack, vec!["gunrack"]);
        assert_eq!(st.bound_target, "mc_gunrack");
        assert_eq!(st.current_weapon, "AEK971");
        assert!(st.camera_zoomed);
        assert!(st.handle_command("pop3D", ""));
        assert!(st.scene_stack.is_empty());
        assert!(st.handle_command("unload3D", ""));
        assert!(st.bound_target.is_empty());
    }

    #[test]
    fn hk4_verified_prologues_match_x86_lengths() {
        assert_eq!(LOAD_SCENE_PROLOGUE.len(), 6);
        assert_eq!(BIND_SCENE_PROLOGUE.len(), 6);
        assert_eq!(CREATE_VIEW_PROLOGUE.len(), 6);
        assert_eq!(SCENE_AUX_PROLOGUE.len(), 10);
    }
}
