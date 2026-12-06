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
use std::path::Path;
use std::sync::Mutex;
#[cfg(target_arch = "x86")]
use std::sync::OnceLock;

use opfor_vfs::ModeId;

use crate::console_menu::ExternValue;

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

/// 12-field BFBC1 Gunrack weapon row parsed from `modules/bfbc1/gunrack_weapons.tsv` (`XBM9-EXT` -> `GRK3`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GunrackWeaponRow {
    pub name: String,
    pub scene: String,
    pub weapon_class: String,
    pub damage: i32,
    pub accuracy: i32,
    pub rate_of_fire: i32,
    pub magazine_size: i32,
    pub unlock_type: String,
    pub unlock_param: String,
    pub description: String,
    pub locked: bool,
    pub redeem_code: String,
}

impl GunrackWeaponRow {
    /// Convert into BFBC1's 12-element APT `extern.currentGunrackWeapon` array.
    #[must_use]
    pub fn to_extern_row(&self) -> ExternValue {
        ExternValue::Array(vec![
            ExternValue::OwnedStr(self.name.clone()),
            ExternValue::OwnedStr(self.scene.clone()),
            ExternValue::OwnedStr(self.weapon_class.clone()),
            ExternValue::Int(self.damage),
            ExternValue::Int(self.accuracy),
            ExternValue::Int(self.rate_of_fire),
            ExternValue::Int(self.magazine_size),
            ExternValue::OwnedStr(self.unlock_type.clone()),
            ExternValue::OwnedStr(self.unlock_param.clone()),
            ExternValue::OwnedStr(self.description.clone()),
            ExternValue::Int(i32::from(self.locked)),
            ExternValue::OwnedStr(self.redeem_code.clone()),
        ])
    }
}

/// Parse `modules/bfbc1/gunrack_weapons.tsv` (written by `XBM9-EXT`).
#[must_use]
pub fn parse_gunrack_tsv(tsv: &str) -> Vec<GunrackWeaponRow> {
    let mut rows = Vec::new();
    for raw in tsv.lines() {
        let line = raw.trim_end_matches(['\r', '\n']);
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 11 {
            continue;
        }
        rows.push(GunrackWeaponRow {
            name: cols[0].to_string(),
            scene: cols[1].to_string(),
            weapon_class: cols[2].to_string(),
            damage: cols[3].parse().unwrap_or(0),
            accuracy: cols[4].parse().unwrap_or(0),
            rate_of_fire: cols[5].parse().unwrap_or(0),
            magazine_size: cols[6].parse().unwrap_or(0),
            unlock_type: cols[7].to_string(),
            unlock_param: cols[8].to_string(),
            description: cols[9].to_string(),
            locked: matches!(cols[10], "1" | "true" | "True"),
            redeem_code: cols.get(11).copied().unwrap_or("").to_string(),
        });
    }
    rows
}

/// Showroom 3-point lighting & exposure preset matching BFBC1's Xbox 360 Gunrack captures (`GRK4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GunrackLighting {
    pub key_dir: [f32; 3],
    pub key_rgb: [f32; 3],
    pub rim_dir: [f32; 3],
    pub rim_rgb: [f32; 3],
    pub ambient_rgb: [f32; 3],
    pub exposure_ev: f32,
}

impl Default for GunrackLighting {
    fn default() -> Self {
        Self {
            key_dir: [-0.45, -0.72, -0.53],
            key_rgb: [1.15, 1.08, 0.96],
            rim_dir: [0.62, -0.35, 0.70],
            rim_rgb: [0.55, 0.65, 0.80],
            ambient_rgb: [0.22, 0.21, 0.19],
            exposure_ev: 0.15,
        }
    }
}

/// Orbit + zoom camera state for the Gunrack 3D weapon showroom (`GRK3` / `GRK4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GunrackCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom_t: f32,
    pub target_zoom: f32,
}

impl Default for GunrackCamera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            zoom_t: 0.0,
            target_zoom: 0.0,
        }
    }
}

impl GunrackCamera {
    pub const DEADZONE: f32 = 0.12;
    pub const YAW_SPEED: f32 = 2.2;
    pub const PITCH_SPEED: f32 = 1.4;
    pub const MAX_PITCH: f32 = 0.65;
    pub const DIST_NORMAL: f32 = 1.25;
    pub const DIST_ZOOMED: f32 = 0.62;
    pub const FOV_NORMAL_DEG: f32 = 45.0;
    pub const FOV_ZOOMED_DEG: f32 = 28.0;
    /// `GRK4` default ruling: Gunrack's redeem button is an ownership flow and stays visible.
    pub const REDEEM_VISIBLE_DEFAULT: bool = true;

    /// Vertical field of view in radians (for D3D/projection parity with BFBC1 Gunrack captures).
    #[must_use]
    pub fn fov_rad(&self) -> f32 {
        self.fov_deg().to_radians()
    }

    /// Apply right-stick input `(rx, ry)` in `[-1.0, 1.0]` and frame delta `dt` seconds.
    pub fn apply_right_stick(&mut self, rx: f32, ry: f32, dt: f32) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        let ax = if rx.abs() > Self::DEADZONE { rx } else { 0.0 };
        let ay = if ry.abs() > Self::DEADZONE { ry } else { 0.0 };
        self.yaw += ax * Self::YAW_SPEED * dt;
        // Wrap yaw into [-pi, pi]
        let pi = std::f32::consts::PI;
        if self.yaw > pi {
            self.yaw -= 2.0 * pi;
        } else if self.yaw < -pi {
            self.yaw += 2.0 * pi;
        }
        self.pitch =
            (self.pitch + ay * Self::PITCH_SPEED * dt).clamp(-Self::MAX_PITCH, Self::MAX_PITCH);
        // Smoothly interpolate zoom toward target_zoom
        let step = (dt * 6.0).clamp(0.0, 1.0);
        self.zoom_t += (self.target_zoom - self.zoom_t) * step;
    }

    pub fn set_zoomed(&mut self, zoomed: bool) {
        self.target_zoom = if zoomed { 1.0 } else { 0.0 };
    }

    pub fn reset_for_weapon(&mut self) {
        self.yaw = 0.0;
        self.pitch = 0.0;
        self.zoom_t = 0.0;
        self.target_zoom = 0.0;
    }

    #[must_use]
    pub fn distance(&self) -> f32 {
        Self::DIST_NORMAL + (Self::DIST_ZOOMED - Self::DIST_NORMAL) * self.zoom_t.clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn fov_deg(&self) -> f32 {
        Self::FOV_NORMAL_DEG
            + (Self::FOV_ZOOMED_DEG - Self::FOV_NORMAL_DEG) * self.zoom_t.clamp(0.0, 1.0)
    }

    /// Compute the right-handed 4x4 camera world transform matrix (rows = right, up, forward, translation)
    /// orbiting the weapon origin at `self.distance()`.
    #[must_use]
    pub fn view_matrix(&self) -> [[f32; 4]; 4] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let dist = self.distance();
        // Eye position on sphere around origin
        let ex = dist * cp * sy;
        let ey = dist * sp;
        let ez = dist * cp * cy;
        // Forward vector from eye to origin (normalized)
        let fx = -cp * sy;
        let fy = -sp;
        let fz = -cp * cy;
        // Right = normalize(cross(forward, world_up(0,1,0))) = (-fz, 0, fx) / hypot
        let rx_raw = -fz;
        let rz_raw = fx;
        let r_len = (rx_raw * rx_raw + rz_raw * rz_raw).sqrt().max(1e-6);
        let rx = rx_raw / r_len;
        let ry = 0.0;
        let rz = rz_raw / r_len;
        // Up = cross(right, forward)
        let ux = ry * fz - rz * fy;
        let uy = rz * fx - rx * fz;
        let uz = rx * fy - ry * fx;
        [
            [rx, ry, rz, 0.0],
            [ux, uy, uz, 0.0],
            [fx, fy, fz, 0.0],
            [ex, ey, ez, 1.0],
        ]
    }
}

/// Runtime state of the UI 3D scene manager (Gunrack showroom stack & weapon/camera state).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ui3dSceneState {
    pub enabled: bool,
    pub scene_stack: Vec<String>,
    pub bound_target: String,
    pub current_weapon: String,
    pub camera_zoomed: bool,
    pub camera: GunrackCamera,
    pub weapons: Vec<GunrackWeaponRow>,
}

impl Ui3dSceneState {
    /// Load weapon rows from `modules/bfbc1/gunrack_weapons.tsv` if present.
    pub fn load_weapons_from_root(&mut self, opfor_root: &Path) {
        let p = opfor_root
            .join("modules")
            .join("bfbc1")
            .join("gunrack_weapons.tsv");
        if let Ok(tsv) = std::fs::read_to_string(&p) {
            let parsed = parse_gunrack_tsv(&tsv);
            if !parsed.is_empty() {
                self.weapons = parsed;
            }
        }
    }

    /// Resolve the active weapon's 12-field row (`extern.currentGunrackWeapon`).
    #[must_use]
    pub fn current_weapon_row(&self) -> Option<&GunrackWeaponRow> {
        if self.current_weapon.is_empty() {
            return self.weapons.first();
        }
        self.weapons
            .iter()
            .find(|w| {
                w.name.eq_ignore_ascii_case(&self.current_weapon)
                    || w.scene.eq_ignore_ascii_case(&self.current_weapon)
            })
            .or_else(|| self.weapons.first())
    }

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
                self.camera_zoomed = false;
                self.camera.reset_for_weapon();
                true
            }
            "zoomGunrackCamera" => {
                self.camera_zoomed =
                    matches!(a, "1" | "true" | "in") || (a.is_empty() && !self.camera_zoomed);
                self.camera.set_zoomed(self.camera_zoomed);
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
    camera: GunrackCamera {
        yaw: 0.0,
        pitch: 0.0,
        zoom_t: 0.0,
        target_zoom: 0.0,
    },
    weapons: Vec::new(),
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

/// Apply right-stick rotation/zoom tick to the Gunrack camera (`GRK3`).
pub fn tick_gunrack_camera(rx: f32, ry: f32, dt: f32) -> [[f32; 4]; 4] {
    if let Ok(mut st) = SCENE_STATE.lock() {
        st.camera.apply_right_stick(rx, ry, dt);
        st.camera.view_matrix()
    } else {
        GunrackCamera::default().view_matrix()
    }
}

/// Read the active Gunrack weapon name.
#[must_use]
pub fn current_weapon() -> String {
    SCENE_STATE
        .lock()
        .ok()
        .map(|st| st.current_weapon.clone())
        .unwrap_or_default()
}

/// Read the active Gunrack weapon's 12-field APT array (`extern.currentGunrackWeapon`).
#[must_use]
pub fn current_weapon_extern() -> ExternValue {
    if let Ok(st) = SCENE_STATE.lock() {
        if let Some(row) = st.current_weapon_row() {
            return row.to_extern_row();
        }
        if !st.current_weapon.is_empty() {
            return GunrackWeaponRow {
                name: st.current_weapon.clone(),
                ..GunrackWeaponRow::default()
            }
            .to_extern_row();
        }
    }
    GunrackWeaponRow::default().to_extern_row()
}

#[cfg(target_arch = "x86")]
type LoadSceneFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32, u32) -> u32;
#[cfg(target_arch = "x86")]
type BindSceneFn =
    unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32, u32, u32, u32, u32) -> u32;
#[cfg(target_arch = "x86")]
type CreateViewFn =
    unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32, u32, u32, u32, u32) -> *mut c_void;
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

/// The per-frame view setup (`0x00BAA400`, `thiscall (this, arg)`): reads the world renderer's settings
/// (`*(*(this + 0x4C) + 4)`) and sizes the view's static / dynamic cull vectors (`view + 0x6890` / `+ 0x6880`) from
/// `GenericEntityMaxStaticEntityCount` (`+0x34`) / `GenericEntityMaxDynamicEntityCount` (`+0x38`).
pub const VIEW_SETUP_ADDR: usize = 0x00BA_A400;
pub const VIEW_SETUP_PROLOGUE: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xE4, 0x80];
/// `WorldRenderSettings`' vtable (`0x013DCD30` constructs it).
const WRS_VTABLE: u32 = 0x0147_6300;
/// The words of a `WorldRenderSettings` past its vtable and reference count (the constructor's allocation is 0x100).
const WRS_BODY: std::ops::Range<usize> = 0x08..0x100;
#[cfg(target_arch = "x86")]
type ViewSetupFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32);
#[cfg(target_arch = "x86")]
static ORIG_VIEW_SETUP: OnceLock<ViewSetupFn> = OnceLock::new();
/// The world's settings as they were the last time they were not the UI preset: (object, body words).
#[cfg(target_arch = "x86")]
static WORLD_SETTINGS_GOOD: Mutex<Option<(usize, Vec<u32>)>> = Mutex::new(None);
#[cfg(target_arch = "x86")]
static WORLD_SETTINGS_PUT_BACK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Whether a `WorldRenderSettings` holds the UI scene preset the scene loader's settings step (`0x00FA8390`) writes
/// for the first UI 3D scene: `MemoryBufferSize` 0x20000, `GenericEntityMaxStaticEntityCount` 0,
/// `GenericEntityMaxDynamicEntityCount` 200.
fn is_ui_scene_preset(
    memory: Option<u32>,
    max_static: Option<u32>,
    max_dynamic: Option<u32>,
) -> bool {
    memory == Some(0x2_0000) && max_static == Some(0) && max_dynamic == Some(200)
}

/// BFBC2 loads UI 3D scenes only in its menus; BFBC1's HUD loads its 3D minimap scene in a match as the first UI
/// scene, so the scene loader hands the world renderer the scene's settings with the UI preset, and the renderer
/// copies them into the settings object the main view uses. The main view then lost its static-entity budget (its
/// static cull vector shrank to 0 entries, and the minimap view's never got one) and the static cull merge wrote past
/// an empty per-view buffer or into a null one (`staticCullMerge`, SP_02 / SP_05 / SP_06; `[debug] cull_probe`,
/// round BC1-FIX-08). In a match, the view setup puts the world's previous static-entity count back before it sizes
/// the vectors whenever it finds the preset (the rest of the preset stays: the scene's view needs it, and both views
/// share the object, so the main view keeps the preset's shadow-map setting); menus keep the engine's behaviour.
#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_view_setup(this: *mut c_void, edx: *mut c_void, arg: u32) {
    use crate::levelfix::seh::read_u32;
    let holder = read_u32(this as usize + 0x4C).unwrap_or(0) as usize;
    let settings = if holder == 0 {
        0
    } else {
        read_u32(holder + 4).unwrap_or(0) as usize
    };
    if settings != 0 && read_u32(settings) == Some(WRS_VTABLE) {
        let preset = is_ui_scene_preset(
            read_u32(settings + 0x2C),
            read_u32(settings + 0x34),
            read_u32(settings + 0x38),
        );
        let in_match = crate::ui_state::current_scene() == crate::ui_state::GameScene::InMatch;
        if let Ok(mut good) = WORLD_SETTINGS_GOOD.lock() {
            if !preset {
                let body: Option<Vec<u32>> = WRS_BODY
                    .step_by(4)
                    .map(|o| read_u32(settings + o))
                    .collect();
                if let Some(body) = body {
                    *good = Some((settings, body));
                }
            } else if in_match
                && let Some((obj, body)) = good.as_ref()
                && *obj == settings
            {
                // Only the static-entity budget goes back: the scene's view needs the rest of the preset (with the
                // world's full settings, shadow maps on, the minimap view's setup read a null shadow buffer at
                // 0x00BAE9CF), and the two views share the one settings object.
                let budget = body[(0x34 - WRS_BODY.start) / 4];
                // SAFETY: `settings` is the live `WorldRenderSettings` (vtable checked) the view is about to read;
                // `+0x34` is its `GenericEntityMaxStaticEntityCount` word.
                unsafe { ((settings + 0x34) as *mut u32).write(budget) };
                if WORLD_SETTINGS_PUT_BACK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 4 {
                    crate::log_line(&format!(
                        "hk4: UI 3D scene preset on the world render settings 0x{settings:08X} in a match: static entity \
                         count put back to {:?}",
                        read_u32(settings + 0x34)
                    ));
                }
            }
        }
    }
    if let Some(orig) = ORIG_VIEW_SETUP.get() {
        unsafe { orig(this, edx, arg) };
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_load_scene(
    this: *mut c_void,
    edx: *mut c_void,
    a1: u32,
    a2: u32,
) -> u32 {
    if let Some(orig) = ORIG_LOAD_SCENE.get() {
        unsafe { orig(this, edx, a1, a2) }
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
pub unsafe fn install(opfor_root: &Path, initial_mode: ModeId) -> (usize, usize) {
    if initial_mode != ModeId::Bfbc1 {
        return (0, 0);
    }
    if let Ok(mut st) = SCENE_STATE.lock() {
        st.load_weapons_from_root(opfor_root);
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
    if let Some(tramp) = unsafe {
        crate::hooks::install_detour(
            VIEW_SETUP_ADDR,
            &VIEW_SETUP_PROLOGUE,
            detour_view_setup as *const c_void,
        )
    } {
        let _ = ORIG_VIEW_SETUP
            .set(unsafe { std::mem::transmute::<*const c_void, ViewSetupFn>(tramp) });
        installed += 1;
    }
    crate::log_line(&format!("hk4: UI 3D scene hooks installed ({installed}/5)"));
    (installed, 5)
}

#[cfg(not(target_arch = "x86"))]
pub unsafe fn install(_opfor_root: &Path, initial_mode: ModeId) -> (usize, usize) {
    if initial_mode == ModeId::Bfbc1 {
        (0, 5)
    } else {
        (0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_scene_preset_is_the_scene_loaders_three_values() {
        assert!(is_ui_scene_preset(Some(0x2_0000), Some(0), Some(200)));
        // the PC constructor's defaults and BFBC1's level settings are not the preset
        assert!(!is_ui_scene_preset(
            Some(0x30_0000),
            Some(15000),
            Some(15000)
        ));
        assert!(!is_ui_scene_preset(
            Some(0x30_0000),
            Some(10000),
            Some(2000)
        ));
        assert!(!is_ui_scene_preset(Some(0x2_0000), Some(0), Some(15000)));
        assert!(!is_ui_scene_preset(None, Some(0), Some(200)));
    }

    #[test]
    fn grk3_loads_12_field_weapon_row_from_tsv_and_builds_extern() {
        let tsv = "# header\nAEK971\tScenes/UI/Gunrack/AEK971_UI\tAssault\t42\t65\t80\t30\tRank\t1\tID_W_AEK971\t0\t\n";
        let rows = parse_gunrack_tsv(tsv);
        assert_eq!(rows.len(), 1);
        let mut st = Ui3dSceneState::default();
        st.weapons = rows;
        assert!(st.handle_command("setGunrackWeapon", "AEK971"));
        let ext = st.current_weapon_row().unwrap().to_extern_row();
        match ext {
            ExternValue::Array(items) => {
                assert_eq!(items.len(), 12);
                assert_eq!(items[0], ExternValue::OwnedStr("AEK971".to_string()));
                assert_eq!(items[3], ExternValue::Int(42));
                assert_eq!(items[6], ExternValue::Int(30));
                assert_eq!(items[10], ExternValue::Int(0));
            }
            other => panic!("expected 12-field array, got {other:?}"),
        }
    }

    #[test]
    fn grk3_camera_right_stick_orbit_and_zoom_matrix_is_orthonormal() {
        let mut cam = GunrackCamera::default();
        // Inside deadzone: no movement
        cam.apply_right_stick(0.05, -0.05, 0.016);
        assert_eq!(cam.yaw, 0.0);
        assert_eq!(cam.pitch, 0.0);

        // Orbit right + pitch up + zoom in
        cam.set_zoomed(true);
        for _ in 0..30 {
            cam.apply_right_stick(0.8, 0.5, 0.016);
        }
        assert!(cam.yaw.abs() > 0.1);
        assert!(cam.pitch > 0.1 && cam.pitch <= GunrackCamera::MAX_PITCH);
        assert!(cam.distance() < GunrackCamera::DIST_NORMAL);
        assert!(cam.fov_deg() < GunrackCamera::FOV_NORMAL_DEG);

        let m = cam.view_matrix();
        let dot = |a: [f32; 4], b: [f32; 4]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        assert!((dot(m[0], m[0]) - 1.0).abs() < 1e-4, "right unit length");
        assert!((dot(m[1], m[1]) - 1.0).abs() < 1e-4, "up unit length");
        assert!((dot(m[2], m[2]) - 1.0).abs() < 1e-4, "forward unit length");
        assert!(dot(m[0], m[1]).abs() < 1e-4, "right ⟂ up");
        assert!(dot(m[0], m[2]).abs() < 1e-4, "right ⟂ forward");
        assert!(dot(m[1], m[2]).abs() < 1e-4, "up ⟂ forward");
    }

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
