//! CUR-01: the menus' mouse cursor, per era, made from BFBC2's own cursor in the player's game files.
//!
//! ## Where BFBC2 keeps its cursor
//!
//! BFBC2 PC draws no cursor of its own: its window class has a Windows cursor, the exe's resource cursor group 103
//! (`RT_GROUP_CURSOR`, one 32 x 32 image, 4 bits per pixel, 16-colour palette, `RT_CURSOR` 15, hotspot (0, 0)):
//! an arrow 12 x 17 pixels with a white outline, a black body, grey edge pixels and an amber / brown band. The window
//! creation (`0x0056B6E0`) loads it with `LoadCursorA(<the exe's module>, 103)`, falling back to the system arrow,
//! and the window procedure (`0x0056AB20`) sets it on every `WM_SETCURSOR` (`0x0056AC76`). Under battlefield-opfor the
//! game's module handle is the host's (`OPFOREngine.exe`), which has no cursor 103, so the game showed the system
//! arrow: the host now answers that `LoadCursorA` with the cursor read from the mapped game image (the player's own
//! `frostbite.bin`, its `.rsrc`), so BFBC2, Vietnam and Onslaught keep the game's own path with the game's own cursor.
//! No EA byte is in battlefield-opfor: the cursor is read at run time from the player's file.
//!
//! ## The eras
//!
//! | Era | Cursor |
//! |---|---|
//! | BFBC2, Vietnam, Onslaught | BFBC2's, unchanged (the game's own `WM_SETCURSOR`) |
//! | BF1943 | the same arrow, white outline, green interior |
//! | BFBC1 | the same arrow, black and white |
//!
//! Every cursor is scaled for the game window's DPI (32 pixels at 96 DPI; nearest neighbour, so the pixel art stays
//! sharp), and shown in a menu only while the mouse is the active device ([`crate::dx_overlay`]'s `WM_SETCURSOR`).

#![allow(dead_code)]

use opfor_vfs::ModeId;

/// BFBC2's cursor group in its exe's resources.
pub const BFBC2_CURSOR_GROUP: u16 = 103;
const RT_CURSOR: u32 = 1;
const RT_GROUP_CURSOR: u32 = 12;

/// A cursor image: `w` x `h` straight-alpha ARGB pixels, top row first, and its hotspot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorImage {
    pub w: u32,
    pub h: u32,
    pub hot_x: u32,
    pub hot_y: u32,
    pub argb: Vec<u32>,
}

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

/// The resource directory entry `id` of the directory at `dir` (offsets from the resource section's start `rsrc`).
fn res_entry(img: &[u8], rsrc: usize, dir: usize, id: Option<u32>) -> Option<u32> {
    let at = rsrc + dir;
    let named = u16_at(img, at + 12)? as usize;
    let ids = u16_at(img, at + 14)? as usize;
    for k in 0..named + ids {
        let e = at + 16 + 8 * k;
        let name = u32_at(img, e)?;
        let off = u32_at(img, e + 4)?;
        if name & 0x8000_0000 == 0 && id.is_none_or(|want| name == want) {
            return Some(off);
        }
    }
    None
}

/// The data of resource (`kind`, `id`), first language, in a PE image laid out by RVA (a mapped image).
#[must_use]
pub fn find_resource(img: &[u8], kind: u32, id: Option<u32>) -> Option<&[u8]> {
    let pe = u32_at(img, 0x3C)? as usize;
    if img.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    let opt = pe + 24;
    let dirs = match u16_at(img, opt)? {
        0x010B => opt + 96,
        0x020B => opt + 112,
        _ => return None,
    };
    let rsrc = u32_at(img, dirs + 2 * 8)? as usize;
    if rsrc == 0 {
        return None;
    }
    let t = res_entry(img, rsrc, 0, Some(kind))?;
    let n = res_entry(img, rsrc, (t & 0x7FFF_FFFF) as usize, id)?;
    let mut l = res_entry(img, rsrc, (n & 0x7FFF_FFFF) as usize, None)?;
    if l & 0x8000_0000 != 0 {
        l = res_entry(img, rsrc, (l & 0x7FFF_FFFF) as usize, None)?;
    }
    let data = rsrc + l as usize;
    let rva = u32_at(img, data)? as usize;
    let size = u32_at(img, data + 4)? as usize;
    img.get(rva..rva + size)
}

/// The cursor of group `group` (its largest, deepest image): the `RT_CURSOR` resource's data.
#[must_use]
pub fn find_cursor(img: &[u8], group: u16) -> Option<&[u8]> {
    let g = find_resource(img, RT_GROUP_CURSOR, Some(u32::from(group)))?;
    let count = u16_at(g, 4)? as usize;
    let mut best: Option<(u32, u16)> = None;
    for k in 0..count {
        let e = 6 + 14 * k;
        let w = u32::from(u16_at(g, e)?);
        let bpp = u32::from(u16_at(g, e + 6)?);
        let id = u16_at(g, e + 12)?;
        let score = w * 64 + bpp;
        if best.is_none_or(|(s, _)| score > s) {
            best = Some((score, id));
        }
    }
    find_resource(img, RT_CURSOR, Some(u32::from(best?.1)))
}

/// Decode an `RT_CURSOR` resource: its hotspot, then a DIB of 1, 4, 8 or 32 bits per pixel with the AND mask
/// below (height doubled). Masked pixels are transparent (an inverting pixel too: none of BFBC2's).
#[must_use]
pub fn decode(res: &[u8]) -> Option<CursorImage> {
    let hot_x = u32::from(u16_at(res, 0)?);
    let hot_y = u32::from(u16_at(res, 2)?);
    let bi = 4;
    let hsize = u32_at(res, bi)? as usize;
    let w = u32_at(res, bi + 4)? as usize;
    let h = (u32_at(res, bi + 8)? / 2) as usize;
    let bpp = u16_at(res, bi + 14)? as usize;
    if w == 0 || h == 0 || w > 256 || h > 256 || !matches!(bpp, 1 | 4 | 8 | 32) {
        return None;
    }
    let used = u32_at(res, bi + 32)? as usize;
    let ncol = if bpp <= 8 {
        if used == 0 { 1 << bpp } else { used }
    } else {
        0
    };
    let pal_at = bi + hsize;
    let palette: Vec<u32> = (0..ncol)
        .map(|k| u32_at(res, pal_at + 4 * k).map(|c| c & 0x00FF_FFFF))
        .collect::<Option<_>>()?;
    let xor_at = pal_at + 4 * ncol;
    let stride = (w * bpp).div_ceil(32) * 4;
    let and_at = xor_at + stride * h;
    let mstride = w.div_ceil(32) * 4;
    res.get(and_at..and_at + mstride * h)?;
    let mut argb = vec![0u32; w * h];
    for y in 0..h {
        let src = h - 1 - y; // bottom-up
        for x in 0..w {
            let mbit = (res[and_at + src * mstride + x / 8] >> (7 - x % 8)) & 1;
            let row = xor_at + src * stride;
            let colour = match bpp {
                32 => u32_at(res, row + 4 * x)?,
                8 => 0xFF00_0000 | palette[res[row + x] as usize],
                4 => {
                    let b = res[row + x / 2];
                    let i = if x % 2 == 0 { b >> 4 } else { b & 0xF };
                    0xFF00_0000 | palette[i as usize]
                }
                _ => {
                    let i = (res[row + x / 8] >> (7 - x % 8)) & 1;
                    0xFF00_0000 | palette[i as usize]
                }
            };
            argb[y * w + x] = if mbit == 1 {
                0
            } else if bpp == 32 && colour >> 24 == 0 {
                colour | 0xFF00_0000
            } else {
                colour
            };
        }
    }
    Some(CursorImage {
        w: w as u32,
        h: h as u32,
        hot_x,
        hot_y,
        argb,
    })
}

/// Which look an era's cursor has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Variant {
    /// BFBC2's, unchanged (BFBC2, Vietnam, Onslaught).
    Bfbc2,
    /// White outline, green interior (BF1943).
    Green,
    /// Black and white (BFBC1).
    Mono,
}

#[must_use]
pub const fn variant_for(mode: ModeId) -> Variant {
    match mode {
        ModeId::Bf1943 => Variant::Green,
        ModeId::Bfbc1 => Variant::Mono,
        ModeId::Bfbc2 | ModeId::Vietnam => Variant::Bfbc2,
    }
}

fn rgb(c: u32) -> (f32, f32, f32) {
    (
        ((c >> 16) & 0xFF) as f32 / 255.0,
        ((c >> 8) & 0xFF) as f32 / 255.0,
        (c & 0xFF) as f32 / 255.0,
    )
}

fn pack(a: u32, r: f32, g: f32, b: f32) -> u32 {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (a << 24) | (q(r) << 16) | (q(g) << 8) | q(b)
}

/// BF1943's interior green: the ramp from the darkest interior pixel to the lightest.
const GREEN_DARK: (f32, f32, f32) = (0.16, 0.40, 0.14);
const GREEN_LIGHT: (f32, f32, f32) = (0.62, 0.86, 0.48);

/// Recolour BFBC2's cursor for an era. The outline (near-white, unsaturated pixels) stays white in every variant;
/// `Mono` turns the coloured band black and keeps the neutral greys (black body, grey edges: black and white);
/// `Green` maps every interior pixel onto a green ramp by its lightness.
#[must_use]
pub fn recolour(img: &CursorImage, v: Variant) -> CursorImage {
    if v == Variant::Bfbc2 {
        return img.clone();
    }
    let mut out = img.clone();
    for px in &mut out.argb {
        let a = *px >> 24;
        if a == 0 {
            continue;
        }
        let (r, g, b) = rgb(*px);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let light = 0.299 * r + 0.587 * g + 0.114 * b;
        let chroma = max - min;
        if light >= 0.9 && chroma < 0.1 {
            *px = pack(a, 1.0, 1.0, 1.0);
            continue;
        }
        *px = match v {
            Variant::Mono => {
                if chroma >= 0.15 {
                    pack(a, 0.0, 0.0, 0.0)
                } else {
                    pack(a, light, light, light)
                }
            }
            _ => {
                let t = light.clamp(0.0, 1.0);
                let (dr, dg, db) = GREEN_DARK;
                let (lr, lg, lb) = GREEN_LIGHT;
                pack(
                    a,
                    dr + (lr - dr) * t,
                    dg + (lg - dg) * t,
                    db + (lb - db) * t,
                )
            }
        };
    }
    out
}

/// The cursor's size in pixels for a DPI (32 at 96 DPI, the Windows default).
#[must_use]
pub fn size_for_dpi(dpi: u32) -> u32 {
    let dpi = if dpi == 0 { 96 } else { dpi };
    ((32 * dpi + 48) / 96).clamp(16, 256)
}

/// Scale to `size` x `size` (nearest neighbour), the hotspot with it.
#[must_use]
pub fn scale(img: &CursorImage, size: u32) -> CursorImage {
    if size == img.w && size == img.h {
        return img.clone();
    }
    let (w, h) = (size, size * img.h / img.w.max(1));
    let mut argb = vec![0u32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let sx = (x * img.w / w).min(img.w - 1);
            let sy = (y * img.h / h).min(img.h - 1);
            argb[(y * w + x) as usize] = img.argb[(sy * img.w + sx) as usize];
        }
    }
    CursorImage {
        w,
        h,
        hot_x: img.hot_x * w / img.w.max(1),
        hot_y: img.hot_y * h / img.h.max(1),
        argb,
    }
}

// --- The live side ------------------------------------------------------------------------------------------------

#[cfg(target_arch = "x86")]
mod live {
    use super::{CursorImage, Variant};
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::sync::{Mutex, OnceLock};

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        xppm: i32,
        yppm: i32,
        clr_used: u32,
        clr_important: u32,
    }

    #[repr(C)]
    struct IconInfo {
        icon: i32,
        hot_x: u32,
        hot_y: u32,
        mask: *mut c_void,
        color: *mut c_void,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateIconIndirect(info: *const IconInfo) -> *mut c_void;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateDIBSection(
            hdc: *mut c_void,
            bmi: *const BitmapInfoHeader,
            usage: u32,
            bits: *mut *mut c_void,
            section: *mut c_void,
            offset: u32,
        ) -> *mut c_void;
        fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const c_void) -> *mut c_void;
        fn DeleteObject(o: *mut c_void) -> i32;
    }

    /// BFBC2's cursor, decoded once from the mapped game image.
    static BASE: OnceLock<Option<CursorImage>> = OnceLock::new();
    static MADE: Mutex<Option<HashMap<(Variant, u32), usize>>> = Mutex::new(None);

    /// The mapped game image (`0x00400000`, `SizeOfImage` long), as bytes.
    fn game_image() -> Option<&'static [u8]> {
        const BASE_VA: usize = 0x0040_0000;
        let pe = crate::levelfix::seh::read_u32(BASE_VA + 0x3C)? as usize;
        if crate::levelfix::seh::read_u32(BASE_VA + pe)? != 0x0000_4550 {
            return None;
        }
        let size = crate::levelfix::seh::read_u32(BASE_VA + pe + 24 + 56)? as usize;
        if !(0x1000..0x0200_0000).contains(&size) {
            return None;
        }
        // the whole image is committed by the host's loader (pe_loader: headers and every section)
        Some(unsafe { std::slice::from_raw_parts(BASE_VA as *const u8, size) })
    }

    pub fn base() -> Option<&'static CursorImage> {
        BASE.get_or_init(|| {
            let img = game_image()?;
            let res = super::find_cursor(img, super::BFBC2_CURSOR_GROUP)?;
            let c = super::decode(res);
            crate::log_line(&match &c {
                Some(c) => format!(
                    "cur01: BFBC2's cursor (group {}) read from the game image: {}x{}, hotspot ({}, {})",
                    super::BFBC2_CURSOR_GROUP,
                    c.w,
                    c.h,
                    c.hot_x,
                    c.hot_y
                ),
                None => "cur01: BFBC2's cursor could not be decoded".to_string(),
            });
            c
        })
        .as_ref()
    }

    fn build(img: &CursorImage) -> *mut c_void {
        let bmi = BitmapInfoHeader {
            size: std::mem::size_of::<BitmapInfoHeader>() as u32,
            width: img.w as i32,
            height: -(img.h as i32),
            planes: 1,
            bit_count: 32,
            compression: 0,
            size_image: 0,
            xppm: 0,
            yppm: 0,
            clr_used: 0,
            clr_important: 0,
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let color = unsafe {
            CreateDIBSection(
                std::ptr::null_mut(),
                &bmi,
                0,
                &mut bits,
                std::ptr::null_mut(),
                0,
            )
        };
        if color.is_null() || bits.is_null() {
            return std::ptr::null_mut();
        }
        unsafe {
            std::ptr::copy_nonoverlapping(img.argb.as_ptr(), bits.cast::<u32>(), img.argb.len());
        }
        let mstride = img.w.div_ceil(16) * 2;
        let mask_bits = vec![0u8; (mstride * img.h) as usize];
        let mask =
            unsafe { CreateBitmap(img.w as i32, img.h as i32, 1, 1, mask_bits.as_ptr().cast()) };
        let info = IconInfo {
            icon: 0,
            hot_x: img.hot_x,
            hot_y: img.hot_y,
            mask,
            color,
        };
        let h = unsafe { CreateIconIndirect(&info) };
        unsafe {
            if !mask.is_null() {
                DeleteObject(mask);
            }
            DeleteObject(color);
        }
        h
    }

    /// The DPI of the game window (or the system's before it exists).
    pub fn dpi() -> u32 {
        type DpiForWindow = unsafe extern "system" fn(*mut c_void) -> u32;
        type DpiForSystem = unsafe extern "system" fn() -> u32;
        let name: Vec<u16> = "user32.dll\0".encode_utf16().collect();
        let user32 = unsafe { crate::win32::GetModuleHandleW(name.as_ptr()) };
        if user32.is_null() {
            return 96;
        }
        let hwnd = crate::dx_overlay::game_hwnd();
        if !hwnd.is_null() {
            let f =
                unsafe { crate::win32::GetProcAddress(user32, c"GetDpiForWindow".as_ptr().cast()) };
            if !f.is_null() {
                let d =
                    unsafe { std::mem::transmute::<*const c_void, DpiForWindow>(f)(hwnd.cast()) };
                if d != 0 {
                    return d;
                }
            }
        }
        let f = unsafe { crate::win32::GetProcAddress(user32, c"GetDpiForSystem".as_ptr().cast()) };
        if f.is_null() {
            return 96;
        }
        let d = unsafe { std::mem::transmute::<*const c_void, DpiForSystem>(f)() };
        if d == 0 { 96 } else { d }
    }

    /// The cursor for a variant at the current DPI (made once per variant and size), null when BFBC2's cursor
    /// cannot be read.
    pub fn cursor(v: Variant) -> *mut c_void {
        let Some(base) = base() else {
            return std::ptr::null_mut();
        };
        let size = super::size_for_dpi(dpi());
        let Ok(mut g) = MADE.lock() else {
            return std::ptr::null_mut();
        };
        let map = g.get_or_insert_with(HashMap::new);
        if let Some(&h) = map.get(&(v, size)) {
            return h as *mut c_void;
        }
        let img = super::scale(&super::recolour(base, v), size);
        let h = build(&img);
        if !h.is_null() {
            crate::log_line(&format!(
                "cur01: {v:?} cursor made: {size} px (DPI {}), hotspot ({}, {})",
                dpi(),
                img.hot_x,
                img.hot_y
            ));
            map.insert((v, size), h as usize);
        }
        h
    }
}

#[cfg(target_arch = "x86")]
pub use live::cursor;

/// The era's cursor (null when BFBC2's cannot be read: the caller keeps the system's).
#[cfg(target_arch = "x86")]
#[must_use]
pub fn for_mode(mode: ModeId) -> *mut std::ffi::c_void {
    cursor(variant_for(mode))
}

// --- `LoadCursorA` for the game ---------------------------------------------------------------------------------

#[cfg(target_arch = "x86")]
type LoadCursorAFn =
    unsafe extern "system" fn(*mut std::ffi::c_void, *const u8) -> *mut std::ffi::c_void;
#[cfg(target_arch = "x86")]
static ORIG_LOAD_CURSOR_A: std::sync::OnceLock<LoadCursorAFn> = std::sync::OnceLock::new();

/// The game's `LoadCursorA` import, resolved through the host (`imports::resolve_override`).
#[cfg(target_arch = "x86")]
pub fn override_load_cursor_a(real: *const std::ffi::c_void) -> *const std::ffi::c_void {
    if !real.is_null() {
        let _ = ORIG_LOAD_CURSOR_A
            .set(unsafe { std::mem::transmute::<*const std::ffi::c_void, LoadCursorAFn>(real) });
    }
    hook_load_cursor_a as *const std::ffi::c_void
}

/// The window creation's `LoadCursorA(<module>, 103)` gets BFBC2's own cursor from the mapped game image, in the
/// running era's colours (the game sets its class cursor itself at times, not only on `WM_SETCURSOR`: in BFBC1 and
/// BF1943 that must be the era's too); every other call goes to Windows.
#[cfg(target_arch = "x86")]
unsafe extern "system" fn hook_load_cursor_a(
    inst: *mut std::ffi::c_void,
    name: *const u8,
) -> *mut std::ffi::c_void {
    if !inst.is_null() && name as usize == usize::from(BFBC2_CURSOR_GROUP) {
        let mode = crate::hooks::STATE
            .try_lock()
            .ok()
            .and_then(|g| g.as_ref().map(|s| s.active))
            .unwrap_or(ModeId::Bfbc2);
        let h = cursor(variant_for(mode));
        if !h.is_null() {
            return h;
        }
    }
    match ORIG_LOAD_CURSOR_A.get() {
        Some(f) => unsafe { f(inst, name) },
        None => std::ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 32 x 32, 4-bpp cursor resource (hotspot (1, 2)) of a synthetic arrow: outline index 15 (white), body 0
    /// (black), band 1 (amber); not BFBC2's bytes.
    fn synthetic_cursor() -> Vec<u8> {
        let mut r = Vec::new();
        r.extend_from_slice(&1u16.to_le_bytes());
        r.extend_from_slice(&2u16.to_le_bytes());
        let mut bi = vec![0u8; 40];
        bi[0..4].copy_from_slice(&40u32.to_le_bytes());
        bi[4..8].copy_from_slice(&32i32.to_le_bytes());
        bi[8..12].copy_from_slice(&64i32.to_le_bytes());
        bi[12..14].copy_from_slice(&1u16.to_le_bytes());
        bi[14..16].copy_from_slice(&4u16.to_le_bytes());
        r.extend_from_slice(&bi);
        let mut pal = vec![0u32; 16];
        pal[1] = 0x00D9_9D13; // amber (0x00RRGGBB as BGRA bytes)
        pal[8] = 0x0080_8080;
        pal[15] = 0x00FF_FFFF;
        for c in pal {
            r.extend_from_slice(&c.to_le_bytes());
        }
        // pixel (x, y) top-down: a triangle; x == 0 or x == y outline, inside body, rows 8.. band
        let px = |x: usize, y: usize| -> Option<u8> {
            if y >= 12 || x > y {
                None
            } else if x == 0 || x == y {
                Some(15)
            } else if y >= 8 {
                Some(1)
            } else {
                Some(0)
            }
        };
        let mut xor = vec![0u8; 16 * 32];
        let mut and = vec![0xFFu8; 4 * 32];
        for y in 0..32 {
            let row = 31 - y;
            for x in 0..32 {
                if let Some(i) = px(x, y) {
                    let b = &mut xor[row * 16 + x / 2];
                    *b |= if x % 2 == 0 { i << 4 } else { i };
                    and[row * 4 + x / 8] &= !(1 << (7 - x % 8));
                }
            }
        }
        r.extend_from_slice(&xor);
        r.extend_from_slice(&and);
        r
    }

    /// A minimal PE32 image laid out by RVA with a resource section holding cursor group 103 -> cursor 15.
    fn synthetic_image(cursor: &[u8]) -> Vec<u8> {
        let mut img = vec![0u8; 0x3000];
        img[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        img[0x80..0x84].copy_from_slice(b"PE\0\0");
        let opt = 0x80 + 24;
        img[opt..opt + 2].copy_from_slice(&0x010Bu16.to_le_bytes());
        let rsrc = 0x1000usize;
        img[opt + 96 + 16..opt + 96 + 20].copy_from_slice(&(rsrc as u32).to_le_bytes());
        let put32 = |img: &mut Vec<u8>, at: usize, v: u32| {
            img[at..at + 4].copy_from_slice(&v.to_le_bytes())
        };
        // root: two id entries (1 -> dir A, 12 -> dir B)
        let dir = |img: &mut Vec<u8>, at: usize, n: u16| {
            img[at + 14..at + 16].copy_from_slice(&n.to_le_bytes())
        };
        dir(&mut img, rsrc, 2);
        put32(&mut img, rsrc + 16, 1);
        put32(&mut img, rsrc + 20, 0x8000_0000 | 0x40);
        put32(&mut img, rsrc + 24, 12);
        put32(&mut img, rsrc + 28, 0x8000_0000 | 0x80);
        // type 1: id 15 -> lang dir -> data entry at 0x200
        dir(&mut img, rsrc + 0x40, 1);
        put32(&mut img, rsrc + 0x40 + 16, 15);
        put32(&mut img, rsrc + 0x40 + 20, 0x8000_0000 | 0x60);
        dir(&mut img, rsrc + 0x60, 1);
        put32(&mut img, rsrc + 0x60 + 16, 1033);
        put32(&mut img, rsrc + 0x60 + 20, 0x200);
        // type 12: id 103 -> lang dir -> data entry at 0x210
        dir(&mut img, rsrc + 0x80, 1);
        put32(&mut img, rsrc + 0x80 + 16, 103);
        put32(&mut img, rsrc + 0x80 + 20, 0x8000_0000 | 0xA0);
        dir(&mut img, rsrc + 0xA0, 1);
        put32(&mut img, rsrc + 0xA0 + 16, 1033);
        put32(&mut img, rsrc + 0xA0 + 20, 0x210);
        let cur_rva = 0x1400usize;
        let grp_rva = 0x1380usize;
        put32(&mut img, rsrc + 0x200, cur_rva as u32);
        put32(&mut img, rsrc + 0x204, cursor.len() as u32);
        put32(&mut img, rsrc + 0x210, grp_rva as u32);
        put32(&mut img, rsrc + 0x214, 20);
        let grp: [u8; 20] = [
            0, 0, 2, 0, 1, 0, 32, 0, 64, 0, 1, 0, 4, 0, 0xEC, 2, 0, 0, 15, 0,
        ];
        img[grp_rva..grp_rva + 20].copy_from_slice(&grp);
        img[cur_rva..cur_rva + cursor.len()].copy_from_slice(cursor);
        img
    }

    #[test]
    fn the_cursor_group_is_found_and_decoded() {
        let cur = synthetic_cursor();
        let img = synthetic_image(&cur);
        let res = find_cursor(&img, BFBC2_CURSOR_GROUP).expect("cursor 103");
        assert_eq!(res, &cur[..]);
        let c = decode(res).unwrap();
        assert_eq!((c.w, c.h, c.hot_x, c.hot_y), (32, 32, 1, 2));
        assert_eq!(c.argb[0], 0xFFFF_FFFF, "the tip is the white outline");
        assert_eq!(c.argb[5 * 32 + 2], 0xFF00_0000, "the body is black");
        assert_eq!(c.argb[9 * 32 + 2], 0xFFD9_9D13, "the band is amber");
        assert_eq!(c.argb[31], 0, "masked pixels are transparent");
        assert!(find_cursor(&img, 104).is_none());
        assert!(find_cursor(&[0u8; 64], 103).is_none());
    }

    #[test]
    fn the_era_variants() {
        let c = decode(&synthetic_cursor()).unwrap();
        assert_eq!(recolour(&c, Variant::Bfbc2), c, "BFBC2's stays unchanged");
        let mono = recolour(&c, Variant::Mono);
        assert_eq!(mono.argb[0], 0xFFFF_FFFF);
        assert_eq!(mono.argb[5 * 32 + 2], 0xFF00_0000);
        assert_eq!(
            mono.argb[9 * 32 + 2],
            0xFF00_0000,
            "the coloured band turns black"
        );
        let green = recolour(&c, Variant::Green);
        assert_eq!(green.argb[0], 0xFFFF_FFFF, "the outline stays white");
        for at in [5 * 32 + 2, 9 * 32 + 2] {
            let p = green.argb[at];
            let (r, g, b) = ((p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);
            assert!(g > r && g > b, "the interior is green: {p:08X}");
        }
        assert_eq!(green.argb[31], 0);
        assert_eq!(variant_for(ModeId::Vietnam), Variant::Bfbc2);
        assert_eq!(variant_for(ModeId::Bf1943), Variant::Green);
        assert_eq!(variant_for(ModeId::Bfbc1), Variant::Mono);
    }

    #[test]
    fn dpi_scaling_keeps_the_pixels_and_the_hotspot() {
        assert_eq!(size_for_dpi(96), 32);
        assert_eq!(size_for_dpi(120), 40);
        assert_eq!(size_for_dpi(144), 48);
        assert_eq!(size_for_dpi(192), 64);
        assert_eq!(size_for_dpi(0), 32);
        let c = decode(&synthetic_cursor()).unwrap();
        let s = scale(&c, 64);
        assert_eq!((s.w, s.h, s.hot_x, s.hot_y), (64, 64, 2, 4));
        assert_eq!(s.argb[(10 * 64) + 4], c.argb[5 * 32 + 2]);
        assert_eq!(scale(&c, 32), c);
    }
}
