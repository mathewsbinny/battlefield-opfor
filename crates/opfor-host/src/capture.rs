//! LIVE-CAP-01: game-window captures for unattended live rounds, from the swap chain's own back buffer.
//!
//! `[dev] capture_dir = <folder>` in opfor.ini (or `OPFOR_CAPTURE_DIR`, which wins) turns it on. A round script writes a
//! label into `<folder>\capture.req`; a watcher thread takes the request, and the next `Present` (DXGI for Dx10 / Dx11,
//! `IDirect3DDevice9::Present` / `IDirect3DSwapChain9::Present` for Dx9) copies the back buffer, before the frame is
//! presented, into system memory. A writer thread saves it as `<folder>\<seq>_<label>.png` and appends one JSON line to
//! `<folder>\captures.jsonl` (`saved`, `refused_white`, `refused_black` or `failed`). Nothing reads the desktop: the
//! frame is the game's own, so a window behind other windows captures the same.
//!
//! A frame that is uniformly white or black (PrintWindow's white frames, a cleared target) is refused, not saved.

#![allow(dead_code)]

use std::ffi::c_void;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static DIR: OnceLock<PathBuf> = OnceLock::new();
static PENDING: AtomicBool = AtomicBool::new(false);
static LABEL: Mutex<Option<(String, Instant)>> = Mutex::new(None);
static SEQ: AtomicU32 = AtomicU32::new(0);

/// How the copied rows are laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    /// bytes B, G, R, A (D3DFMT_A8R8G8B8 / X8R8G8B8, DXGI B8G8R8A8 / X8)
    Bgra8,
    /// bytes R, G, B, A (DXGI R8G8B8A8)
    Rgba8,
    /// little-endian u32, R in bits 0-9, G 10-19, B 20-29 (DXGI R10G10B10A2, D3DFMT_A2B10G10R10)
    Rgb10a2,
    /// little-endian u32, B in bits 0-9, G 10-19, R 20-29 (D3DFMT_A2R10G10B10)
    Bgr10a2,
}

/// A copied frame: tightly packed rows of 4 bytes per pixel.
pub(crate) struct Frame {
    pub w: u32,
    pub h: u32,
    pub layout: Layout,
    pub px: Vec<u8>,
    pub api: &'static str,
}

/// Read `[dev] capture_dir` / `OPFOR_CAPTURE_DIR` and start the request watcher.
pub fn init(opfor_root: &Path, ini: &str) {
    let env = std::env::var("OPFOR_CAPTURE_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty());
    let Some(v) =
        env.or_else(|| crate::ini::get(ini, "dev", "capture_dir").filter(|v| !v.trim().is_empty()))
    else {
        return;
    };
    let p = PathBuf::from(v.trim().trim_matches('"'));
    let dir = if p.is_absolute() {
        p
    } else {
        opfor_root.join(p)
    };
    if std::fs::create_dir_all(&dir).is_err() {
        crate::log_line(&format!("capture: cannot create {}", dir.display()));
        return;
    }
    // a request left from an earlier session is stale
    let _ = std::fs::remove_file(dir.join("capture.req"));
    SEQ.store(next_seq(&dir), Ordering::Release);
    if DIR.set(dir.clone()).is_err() {
        return;
    }
    crate::log_line(&format!(
        "capture: back-buffer captures on request ({}\\capture.req)",
        dir.display()
    ));
    let _ = std::thread::Builder::new()
        .name("opfor-capture-watch".into())
        .spawn(move || watch(dir));
}

/// The first free sequence number in `dir` (captures of earlier sessions are kept).
fn next_seq(dir: &Path) -> u32 {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    n.strip_suffix(".png")?
                        .split('_')
                        .next()?
                        .parse::<u32>()
                        .ok()
                })
                .max()
                .map_or(0, |m| m + 1)
        })
        .unwrap_or(0)
}

fn watch(dir: PathBuf) {
    let req = dir.join("capture.req");
    loop {
        std::thread::sleep(Duration::from_millis(150));
        if PENDING.load(Ordering::Acquire) {
            // a request nobody served for 10 s (no Present: minimised, loading on another thread, hung)
            let stale = LABEL
                .lock()
                .ok()
                .and_then(|g| g.as_ref().map(|(l, t)| (l.clone(), t.elapsed())))
                .filter(|(_, age)| *age > Duration::from_secs(10));
            if let Some((label, _)) = stale
                && PENDING.swap(false, Ordering::AcqRel)
            {
                record(
                    &dir,
                    None,
                    &label,
                    "failed",
                    None,
                    Some("no Present within 10 s"),
                );
            }
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&req) else {
            continue;
        };
        if std::fs::remove_file(&req).is_err() {
            continue; // still being written: next round
        }
        let label = sanitize(text.trim());
        if let Ok(mut g) = LABEL.lock() {
            *g = Some((label, Instant::now()));
        }
        PENDING.store(true, Ordering::Release);
    }
}

/// A label safe for a file name: letters, digits, `-` and `_`, at most 60 characters.
pub(crate) fn sanitize(label: &str) -> String {
    let s: String = label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(60)
        .collect();
    if s.is_empty() { "shot".into() } else { s }
}

/// Whether a capture is wanted at this Present (cheap: one atomic load when none is).
#[inline]
pub fn wanted() -> bool {
    PENDING.load(Ordering::Acquire)
}

/// Hand a copied frame (or the reason none could be copied) to the writer thread; clears the request.
pub(crate) fn deliver(frame: Result<Frame, String>) {
    if !PENDING.swap(false, Ordering::AcqRel) {
        return;
    }
    let Some(dir) = DIR.get().cloned() else {
        return;
    };
    let label = LABEL
        .lock()
        .ok()
        .and_then(|mut g| g.take().map(|(l, _)| l))
        .unwrap_or_else(|| "shot".into());
    let _ = std::thread::Builder::new()
        .name("opfor-capture-write".into())
        .spawn(move || match frame {
            Ok(f) => write_frame(&dir, &label, f),
            Err(e) => record(&dir, None, &label, "failed", None, Some(&e)),
        });
}

fn write_frame(dir: &Path, label: &str, f: Frame) {
    let rgb = to_rgb(&f);
    if let Some(kind) = uniform(&rgb) {
        record(
            dir,
            None,
            label,
            if kind == Uniform::White {
                "refused_white"
            } else {
                "refused_black"
            },
            Some(&f),
            None,
        );
        return;
    }
    let seq = SEQ.fetch_add(1, Ordering::AcqRel);
    let name = format!("{seq:03}_{label}.png");
    let png = encode_png(f.w, f.h, &rgb);
    match std::fs::write(dir.join(&name), png) {
        Ok(()) => record(dir, Some(&name), label, "saved", Some(&f), None),
        Err(e) => record(dir, None, label, "failed", Some(&f), Some(&e.to_string())),
    }
}

fn record(
    dir: &Path,
    file: Option<&str>,
    label: &str,
    status: &str,
    f: Option<&Frame>,
    err: Option<&str>,
) {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let line = format!(
        "{{\"label\":\"{}\",\"status\":\"{status}\",\"file\":{},\"api\":\"{}\",\"w\":{},\"h\":{},\"err\":{}}}",
        esc(label),
        file.map_or("null".into(), |n| format!("\"{}\"", esc(n))),
        f.map_or("", |f| f.api),
        f.map_or(0, |f| f.w),
        f.map_or(0, |f| f.h),
        err.map_or("null".into(), |e| format!("\"{}\"", esc(e))),
    );
    crate::log_line(&format!("capture: {line}"));
    if let Ok(mut out) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("captures.jsonl"))
    {
        let _ = writeln!(out, "{line}");
    }
}

/// Packed RGB8 from a frame.
pub(crate) fn to_rgb(f: &Frame) -> Vec<u8> {
    let n = f.w as usize * f.h as usize;
    let mut rgb = Vec::with_capacity(n * 3);
    for p in f.px.as_chunks::<4>().0.iter().take(n) {
        match f.layout {
            Layout::Bgra8 => rgb.extend_from_slice(&[p[2], p[1], p[0]]),
            Layout::Rgba8 => rgb.extend_from_slice(&[p[0], p[1], p[2]]),
            Layout::Rgb10a2 | Layout::Bgr10a2 => {
                let v = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
                let c = |s: u32| (((v >> s) & 0x3FF) >> 2) as u8;
                let (lo, hi) = (c(0), c(20));
                if f.layout == Layout::Rgb10a2 {
                    rgb.extend_from_slice(&[lo, c(10), hi]);
                } else {
                    rgb.extend_from_slice(&[hi, c(10), lo]);
                }
            }
        }
    }
    rgb
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Uniform {
    White,
    Black,
}

/// A frame whose every pixel is within a few levels of white, or of black.
pub(crate) fn uniform(rgb: &[u8]) -> Option<Uniform> {
    let (mut lo, mut hi) = (255u8, 0u8);
    let px = rgb.len() / 3;
    if px == 0 {
        return Some(Uniform::Black);
    }
    for &c in &rgb[..px * 3] {
        lo = lo.min(c);
        hi = hi.max(c);
    }
    if lo >= 247 {
        Some(Uniform::White)
    } else if hi <= 8 {
        Some(Uniform::Black)
    } else {
        None
    }
}

// --- PNG -----------------------------------------------------------------------------------------------------------

fn crc32(chunks: &[&[u8]]) -> u32 {
    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
    let t = TABLE.get_or_init(|| {
        let mut t = [0u32; 256];
        for (n, e) in t.iter_mut().enumerate() {
            let mut c = n as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
            *e = c;
        }
        t
    });
    let mut c = 0xFFFF_FFFFu32;
    for b in chunks.iter().flat_map(|s| s.iter()) {
        c = t[((c ^ u32::from(*b)) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(&[kind, data]).to_be_bytes());
}

/// A zlib stream of stored (uncompressed) deflate blocks. The host links no compressor: its image must end below the
/// game's mapping at 0x00400000 (main.rs), so a capture is a little under 3 MB at 1280x720.
pub(crate) fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + data.len() / 65_535 * 5 + 16);
    out.extend_from_slice(&[0x78, 0x01]);
    let mut blocks = data.chunks(65_535).peekable();
    if blocks.peek().is_none() {
        out.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    while let Some(b) = blocks.next() {
        out.push(u8::from(blocks.peek().is_none()));
        let n = b.len() as u16;
        out.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&(!n).to_le_bytes());
        out.extend_from_slice(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &x in chunk {
            a += u32::from(x);
            b += a;
        }
        a %= 65_521;
        b %= 65_521;
    }
    out.extend_from_slice(&((b << 16) | a).to_be_bytes());
    out
}

/// An 8-bit RGB PNG of `w` x `h` packed pixels (filter None, stored deflate blocks).
pub(crate) fn encode_png(w: u32, h: u32, rgb: &[u8]) -> Vec<u8> {
    let stride = w as usize * 3;
    let mut raw = Vec::with_capacity((stride + 1) * h as usize);
    for row in rgb.chunks_exact(stride.max(1)).take(h as usize) {
        raw.push(0); // filter None
        raw.extend_from_slice(row);
    }
    let z = zlib_stored(&raw);
    let mut out = Vec::with_capacity(z.len() + 64);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit, truecolour, deflate, adaptive filters, no interlace
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

// --- Copying the back buffer ---------------------------------------------------------------------------------------

#[repr(C)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

const IID_ID3D11_TEXTURE2D: Guid = Guid {
    d1: 0x6F15_AAF2,
    d2: 0xD208,
    d3: 0x4E89,
    d4: [0x9A, 0xB4, 0x48, 0x95, 0x35, 0xD3, 0x4F, 0x9C],
};
const IID_ID3D10_TEXTURE2D: Guid = Guid {
    d1: 0x9B7E_4C04,
    d2: 0x342C,
    d3: 0x4106,
    d4: [0xA1, 0x9F, 0x4F, 0x27, 0x04, 0xF6, 0x89, 0xF0],
};
const IID_ID3D10_DEVICE: Guid = Guid {
    d1: 0x9B7E_4C0F,
    d2: 0x342C,
    d3: 0x4106,
    d4: [0xA1, 0x9F, 0x4F, 0x27, 0x04, 0xF6, 0x89, 0xF0],
};

#[repr(C)]
#[derive(Clone, Copy)]
struct Tex2dDesc {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: u32,
    sample_count: u32,
    sample_quality: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

#[repr(C)]
struct Mapped {
    data: *const u8,
    row_pitch: u32,
    depth_pitch: u32,
}

unsafe fn vfn(obj: *mut c_void, slot: usize) -> usize {
    unsafe { *(*(obj as *const *const usize)).add(slot) }
}

unsafe fn release(obj: *mut c_void) {
    if !obj.is_null() {
        let f: unsafe extern "system" fn(*mut c_void) -> u32 =
            unsafe { std::mem::transmute(vfn(obj, 2)) };
        unsafe { f(obj) };
    }
}

/// The pixel layout of a DXGI format, `None` for formats a capture does not read.
fn dxgi_layout(format: u32) -> Option<Layout> {
    match format {
        27..=32 => Some(Layout::Rgba8), // R8G8B8A8 typeless / unorm / srgb / uint / snorm / sint
        87 | 88 | 90..=93 => Some(Layout::Bgra8), // B8G8R8A8 / B8G8R8X8 (+ typeless / srgb)
        23..=25 => Some(Layout::Rgb10a2), // R10G10B10A2 typeless / unorm / uint
        _ => None,
    }
}

/// Copy `rows` of a mapped texture into a packed frame.
unsafe fn read_rows(data: *const u8, pitch: usize, w: u32, h: u32) -> Vec<u8> {
    let row = w as usize * 4;
    let mut px = Vec::with_capacity(row * h as usize);
    for y in 0..h as usize {
        let src = unsafe { std::slice::from_raw_parts(data.add(y * pitch), row) };
        px.extend_from_slice(src);
    }
    px
}

/// DXGI `Present` (Dx10 / Dx11): copy back buffer 0. Called only when [`wanted`].
pub unsafe fn on_dxgi_present(swapchain: *mut c_void) {
    if swapchain.is_null() {
        return;
    }
    // IDXGIDeviceSubObject::GetDevice = vtable[7]: a Dx10 device answers ID3D10Device
    type GetDevFn = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    let get_dev: GetDevFn = unsafe { std::mem::transmute(vfn(swapchain, 7)) };
    let mut d10 = std::ptr::null_mut();
    let is10 = unsafe { get_dev(swapchain, &IID_ID3D10_DEVICE, &mut d10) } >= 0 && !d10.is_null();
    unsafe { release(d10) };
    let r = if is10 {
        unsafe { copy_dx10(swapchain) }
    } else {
        unsafe { copy_dx11(swapchain) }
    };
    deliver(r);
}

unsafe fn copy_dx11(swapchain: *mut c_void) -> Result<Frame, String> {
    type GetBufFn =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
    let get_buf: GetBufFn = unsafe { std::mem::transmute(vfn(swapchain, 9)) };
    let mut bb = std::ptr::null_mut();
    let hr = unsafe { get_buf(swapchain, 0, &IID_ID3D11_TEXTURE2D, &mut bb) };
    if hr < 0 || bb.is_null() {
        return Err(format!("dx11 GetBuffer hr=0x{hr:08X}"));
    }
    let r = unsafe { copy_dx11_tex(bb) };
    unsafe { release(bb) };
    r
}

unsafe fn copy_dx11_tex(bb: *mut c_void) -> Result<Frame, String> {
    type GetDescFn = unsafe extern "system" fn(*mut c_void, *mut Tex2dDesc);
    type GetDeviceFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
    type CreateTexFn = unsafe extern "system" fn(
        *mut c_void,
        *const Tex2dDesc,
        *const c_void,
        *mut *mut c_void,
    ) -> i32;
    type CtxFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
    type CopyFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void);
    type ResolveFn =
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void, u32, u32);
    type MapFn =
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, u32, *mut Mapped) -> i32;
    type UnmapFn = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);

    let mut desc: Tex2dDesc = unsafe { std::mem::zeroed() };
    unsafe { (std::mem::transmute::<usize, GetDescFn>(vfn(bb, 10)))(bb, &mut desc) };
    let layout = dxgi_layout(desc.format).ok_or(format!("dx11 format {}", desc.format))?;
    let mut dev = std::ptr::null_mut();
    unsafe { (std::mem::transmute::<usize, GetDeviceFn>(vfn(bb, 3)))(bb, &mut dev) };
    if dev.is_null() {
        return Err("dx11 GetDevice".into());
    }
    let mut ctx = std::ptr::null_mut();
    unsafe { (std::mem::transmute::<usize, CtxFn>(vfn(dev, 40)))(dev, &mut ctx) };
    let create: CreateTexFn = unsafe { std::mem::transmute(vfn(dev, 5)) };
    let mut out = Err("dx11 copy".to_string());
    let mut resolved = std::ptr::null_mut();
    let mut staging = std::ptr::null_mut();
    'run: {
        if ctx.is_null() {
            break 'run;
        }
        let mut src = bb;
        if desc.sample_count > 1 {
            let rd = Tex2dDesc {
                mip_levels: 1,
                array_size: 1,
                sample_count: 1,
                sample_quality: 0,
                usage: 0,
                bind_flags: 0,
                cpu_access_flags: 0,
                misc_flags: 0,
                ..desc
            };
            if unsafe { create(dev, &rd, std::ptr::null(), &mut resolved) } < 0
                || resolved.is_null()
            {
                out = Err("dx11 resolve texture".into());
                break 'run;
            }
            let fmt = if desc.format == 27 { 28 } else { desc.format };
            unsafe {
                (std::mem::transmute::<usize, ResolveFn>(vfn(ctx, 57)))(
                    ctx, resolved, 0, bb, 0, fmt,
                )
            };
            src = resolved;
        }
        let sd = Tex2dDesc {
            mip_levels: 1,
            array_size: 1,
            sample_count: 1,
            sample_quality: 0,
            usage: 3, // STAGING
            bind_flags: 0,
            cpu_access_flags: 0x20000, // READ
            misc_flags: 0,
            ..desc
        };
        if unsafe { create(dev, &sd, std::ptr::null(), &mut staging) } < 0 || staging.is_null() {
            out = Err("dx11 staging texture".into());
            break 'run;
        }
        unsafe { (std::mem::transmute::<usize, CopyFn>(vfn(ctx, 47)))(ctx, staging, src) };
        let mut m = Mapped {
            data: std::ptr::null(),
            row_pitch: 0,
            depth_pitch: 0,
        };
        let hr = unsafe {
            (std::mem::transmute::<usize, MapFn>(vfn(ctx, 14)))(ctx, staging, 0, 1, 0, &mut m)
        };
        if hr < 0 || m.data.is_null() {
            out = Err(format!("dx11 Map hr=0x{hr:08X}"));
            break 'run;
        }
        let px = unsafe { read_rows(m.data, m.row_pitch as usize, desc.width, desc.height) };
        unsafe { (std::mem::transmute::<usize, UnmapFn>(vfn(ctx, 15)))(ctx, staging, 0) };
        out = Ok(Frame {
            w: desc.width,
            h: desc.height,
            layout,
            px,
            api: "dx11",
        });
    }
    unsafe {
        release(staging);
        release(resolved);
        release(ctx);
        release(dev);
    }
    out
}

unsafe fn copy_dx10(swapchain: *mut c_void) -> Result<Frame, String> {
    type GetBufFn =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
    type GetDescFn = unsafe extern "system" fn(*mut c_void, *mut Tex2dDesc);
    type GetDeviceFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
    type CreateTexFn = unsafe extern "system" fn(
        *mut c_void,
        *const Tex2dDesc,
        *const c_void,
        *mut *mut c_void,
    ) -> i32;
    type CopyFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void);
    type ResolveFn =
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void, u32, u32);
    type MapFn = unsafe extern "system" fn(*mut c_void, u32, u32, u32, *mut Mapped) -> i32;
    type UnmapFn = unsafe extern "system" fn(*mut c_void, u32);

    let get_buf: GetBufFn = unsafe { std::mem::transmute(vfn(swapchain, 9)) };
    let mut bb = std::ptr::null_mut();
    let hr = unsafe { get_buf(swapchain, 0, &IID_ID3D10_TEXTURE2D, &mut bb) };
    if hr < 0 || bb.is_null() {
        return Err(format!("dx10 GetBuffer hr=0x{hr:08X}"));
    }
    let mut desc: Tex2dDesc = unsafe { std::mem::zeroed() };
    unsafe { (std::mem::transmute::<usize, GetDescFn>(vfn(bb, 12)))(bb, &mut desc) };
    let Some(layout) = dxgi_layout(desc.format) else {
        unsafe { release(bb) };
        return Err(format!("dx10 format {}", desc.format));
    };
    let mut dev = std::ptr::null_mut();
    unsafe { (std::mem::transmute::<usize, GetDeviceFn>(vfn(bb, 3)))(bb, &mut dev) };
    let mut out = Err("dx10 copy".to_string());
    let mut resolved = std::ptr::null_mut();
    let mut staging = std::ptr::null_mut();
    'run: {
        if dev.is_null() {
            break 'run;
        }
        let create: CreateTexFn = unsafe { std::mem::transmute(vfn(dev, 73)) };
        let mut src = bb;
        if desc.sample_count > 1 {
            let rd = Tex2dDesc {
                mip_levels: 1,
                array_size: 1,
                sample_count: 1,
                sample_quality: 0,
                usage: 0,
                bind_flags: 0,
                cpu_access_flags: 0,
                misc_flags: 0,
                ..desc
            };
            if unsafe { create(dev, &rd, std::ptr::null(), &mut resolved) } < 0
                || resolved.is_null()
            {
                out = Err("dx10 resolve texture".into());
                break 'run;
            }
            let fmt = if desc.format == 27 { 28 } else { desc.format };
            unsafe {
                (std::mem::transmute::<usize, ResolveFn>(vfn(dev, 38)))(
                    dev, resolved, 0, bb, 0, fmt,
                )
            };
            src = resolved;
        }
        let sd = Tex2dDesc {
            mip_levels: 1,
            array_size: 1,
            sample_count: 1,
            sample_quality: 0,
            usage: 3,
            bind_flags: 0,
            cpu_access_flags: 0x20000,
            misc_flags: 0,
            ..desc
        };
        if unsafe { create(dev, &sd, std::ptr::null(), &mut staging) } < 0 || staging.is_null() {
            out = Err("dx10 staging texture".into());
            break 'run;
        }
        unsafe { (std::mem::transmute::<usize, CopyFn>(vfn(dev, 33)))(dev, staging, src) };
        let mut m = Mapped {
            data: std::ptr::null(),
            row_pitch: 0,
            depth_pitch: 0,
        };
        // ID3D10Texture2D::Map = vtable[10], Unmap = [11]
        let hr = unsafe {
            (std::mem::transmute::<usize, MapFn>(vfn(staging, 10)))(staging, 0, 1, 0, &mut m)
        };
        if hr < 0 || m.data.is_null() {
            out = Err(format!("dx10 Map hr=0x{hr:08X}"));
            break 'run;
        }
        let px = unsafe { read_rows(m.data, m.row_pitch as usize, desc.width, desc.height) };
        unsafe { (std::mem::transmute::<usize, UnmapFn>(vfn(staging, 11)))(staging, 0) };
        out = Ok(Frame {
            w: desc.width,
            h: desc.height,
            layout,
            px,
            api: "dx10",
        });
    }
    unsafe {
        release(staging);
        release(resolved);
        release(dev);
        release(bb);
    }
    out
}

// --- Dx9 -----------------------------------------------------------------------------------------------------------

type D3dCreate9Fn = unsafe extern "system" fn(u32) -> *mut c_void;
type CreateDevice9Fn = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    *mut c_void,
    u32,
    *mut c_void,
    *mut *mut c_void,
) -> i32;
type DevPresent9Fn = unsafe extern "system" fn(
    *mut c_void,
    *const c_void,
    *const c_void,
    *mut c_void,
    *const c_void,
) -> i32;
type ScPresent9Fn = unsafe extern "system" fn(
    *mut c_void,
    *const c_void,
    *const c_void,
    *mut c_void,
    *const c_void,
    u32,
) -> i32;

static ORIG_D3D_CREATE9: OnceLock<D3dCreate9Fn> = OnceLock::new();
static ORIG_CREATE_DEVICE9: OnceLock<CreateDevice9Fn> = OnceLock::new();
static ORIG_DEV_PRESENT9: OnceLock<DevPresent9Fn> = OnceLock::new();
static ORIG_SC_PRESENT9: OnceLock<ScPresent9Fn> = OnceLock::new();

/// The import override for `d3d9.dll!Direct3DCreate9`: the game's own Dx9 object gets its `CreateDevice` hooked, so
/// only a game that really creates a Dx9 device gets the Dx9 `Present` hooks. `real` is the system function.
pub fn direct3d_create9_override(real: *const c_void) -> *const c_void {
    // only with captures on: without [dev] capture_dir the game's Dx9 objects stay untouched
    if real.is_null() || DIR.get().is_none() {
        return real;
    }
    let _ =
        ORIG_D3D_CREATE9.set(unsafe { std::mem::transmute::<*const c_void, D3dCreate9Fn>(real) });
    hook_direct3d_create9 as *const c_void
}

unsafe fn patch_slot(obj: *mut c_void, slot: usize, detour: usize) -> usize {
    let vt = unsafe { *(obj as *const *mut usize) };
    let at = unsafe { vt.add(slot) } as usize;
    let orig = unsafe { *(at as *const usize) };
    if orig != detour && unsafe { crate::hooks::write_code(at, &detour.to_le_bytes()) } {
        orig
    } else {
        0
    }
}

unsafe extern "system" fn hook_direct3d_create9(sdk: u32) -> *mut c_void {
    let Some(&orig) = ORIG_D3D_CREATE9.get() else {
        return std::ptr::null_mut();
    };
    let d3d = unsafe { orig(sdk) };
    if !d3d.is_null() && ORIG_CREATE_DEVICE9.get().is_none() {
        let o = unsafe { patch_slot(d3d, 16, hook_create_device9 as *const () as usize) };
        if o != 0 {
            let _ = ORIG_CREATE_DEVICE9
                .set(unsafe { std::mem::transmute::<usize, CreateDevice9Fn>(o) });
        }
    }
    d3d
}

unsafe extern "system" fn hook_create_device9(
    this: *mut c_void,
    adapter: u32,
    kind: u32,
    focus: *mut c_void,
    flags: u32,
    pp: *mut c_void,
    out: *mut *mut c_void,
) -> i32 {
    let Some(&orig) = ORIG_CREATE_DEVICE9.get() else {
        return -1;
    };
    let hr = unsafe { orig(this, adapter, kind, focus, flags, pp, out) };
    if hr >= 0 && !out.is_null() {
        let dev = unsafe { *out };
        if !dev.is_null() && ORIG_DEV_PRESENT9.get().is_none() {
            let o = unsafe { patch_slot(dev, 17, hook_dev_present9 as *const () as usize) };
            if o != 0 {
                let _ = ORIG_DEV_PRESENT9
                    .set(unsafe { std::mem::transmute::<usize, DevPresent9Fn>(o) });
            }
            // IDirect3DDevice9::GetSwapChain = vtable[14]; the swap chain's Present = vtable[3]
            type GetScFn = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
            let get_sc: GetScFn = unsafe { std::mem::transmute(vfn(dev, 14)) };
            let mut sc = std::ptr::null_mut();
            if unsafe { get_sc(dev, 0, &mut sc) } >= 0 && !sc.is_null() {
                let o = unsafe { patch_slot(sc, 3, hook_sc_present9 as *const () as usize) };
                if o != 0 {
                    let _ = ORIG_SC_PRESENT9
                        .set(unsafe { std::mem::transmute::<usize, ScPresent9Fn>(o) });
                }
                unsafe { release(sc) };
            }
            crate::log_line("capture: Dx9 device Present hooked");
        }
    }
    hr
}

unsafe extern "system" fn hook_dev_present9(
    dev: *mut c_void,
    src: *const c_void,
    dst: *const c_void,
    wnd: *mut c_void,
    dirty: *const c_void,
) -> i32 {
    if wanted() {
        deliver(unsafe { copy_dx9(dev) });
    }
    match ORIG_DEV_PRESENT9.get() {
        Some(&o) => unsafe { o(dev, src, dst, wnd, dirty) },
        None => 0,
    }
}

unsafe extern "system" fn hook_sc_present9(
    sc: *mut c_void,
    src: *const c_void,
    dst: *const c_void,
    wnd: *mut c_void,
    dirty: *const c_void,
    flags: u32,
) -> i32 {
    if wanted() {
        // IDirect3DSwapChain9::GetDevice = vtable[8]
        type GetDevFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        let get_dev: GetDevFn = unsafe { std::mem::transmute(vfn(sc, 8)) };
        let mut dev = std::ptr::null_mut();
        if unsafe { get_dev(sc, &mut dev) } >= 0 && !dev.is_null() {
            deliver(unsafe { copy_dx9(dev) });
            unsafe { release(dev) };
        }
    }
    match ORIG_SC_PRESENT9.get() {
        Some(&o) => unsafe { o(sc, src, dst, wnd, dirty, flags) },
        None => 0,
    }
}

#[repr(C)]
struct SurfaceDesc9 {
    format: u32,
    kind: u32,
    usage: u32,
    pool: u32,
    multisample: u32,
    ms_quality: u32,
    width: u32,
    height: u32,
}

#[repr(C)]
struct LockedRect9 {
    pitch: i32,
    bits: *const u8,
}

unsafe fn copy_dx9(dev: *mut c_void) -> Result<Frame, String> {
    type GetBbFn = unsafe extern "system" fn(*mut c_void, u32, u32, u32, *mut *mut c_void) -> i32;
    type GetDescFn = unsafe extern "system" fn(*mut c_void, *mut SurfaceDesc9) -> i32;
    type CreateOffFn = unsafe extern "system" fn(
        *mut c_void,
        u32,
        u32,
        u32,
        u32,
        *mut *mut c_void,
        *mut c_void,
    ) -> i32;
    type CreateRtFn = unsafe extern "system" fn(
        *mut c_void,
        u32,
        u32,
        u32,
        u32,
        u32,
        i32,
        *mut *mut c_void,
        *mut c_void,
    ) -> i32;
    type StretchFn = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const c_void,
        *mut c_void,
        *const c_void,
        u32,
    ) -> i32;
    type GetRtDataFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
    type LockFn =
        unsafe extern "system" fn(*mut c_void, *mut LockedRect9, *const c_void, u32) -> i32;
    type UnlockFn = unsafe extern "system" fn(*mut c_void) -> i32;

    let mut bb = std::ptr::null_mut();
    let hr =
        unsafe { (std::mem::transmute::<usize, GetBbFn>(vfn(dev, 18)))(dev, 0, 0, 0, &mut bb) };
    if hr < 0 || bb.is_null() {
        return Err(format!("dx9 GetBackBuffer hr=0x{hr:08X}"));
    }
    let mut d: SurfaceDesc9 = unsafe { std::mem::zeroed() };
    unsafe { (std::mem::transmute::<usize, GetDescFn>(vfn(bb, 12)))(bb, &mut d) };
    let layout = match d.format {
        21 | 22 => Some(Layout::Bgra8),
        35 => Some(Layout::Bgr10a2),
        31 => Some(Layout::Rgb10a2),
        32 | 33 => Some(Layout::Rgba8), // A8B8G8R8 / X8B8G8R8
        _ => None,
    };
    let mut out = Err(format!("dx9 format {}", d.format));
    let mut rt = std::ptr::null_mut();
    let mut sys = std::ptr::null_mut();
    'run: {
        let Some(layout) = layout else { break 'run };
        let mut src = bb;
        if d.multisample != 0 {
            let create_rt: CreateRtFn = unsafe { std::mem::transmute(vfn(dev, 28)) };
            if unsafe {
                create_rt(
                    dev,
                    d.width,
                    d.height,
                    d.format,
                    0,
                    0,
                    0,
                    &mut rt,
                    std::ptr::null_mut(),
                )
            } < 0
                || rt.is_null()
            {
                out = Err("dx9 resolve target".into());
                break 'run;
            }
            let stretch: StretchFn = unsafe { std::mem::transmute(vfn(dev, 34)) };
            if unsafe { stretch(dev, bb, std::ptr::null(), rt, std::ptr::null(), 0) } < 0 {
                out = Err("dx9 StretchRect".into());
                break 'run;
            }
            src = rt;
        }
        let create_off: CreateOffFn = unsafe { std::mem::transmute(vfn(dev, 36)) };
        // D3DPOOL_SYSTEMMEM = 2
        if unsafe {
            create_off(
                dev,
                d.width,
                d.height,
                d.format,
                2,
                &mut sys,
                std::ptr::null_mut(),
            )
        } < 0
            || sys.is_null()
        {
            out = Err("dx9 system-memory surface".into());
            break 'run;
        }
        let get_rt: GetRtDataFn = unsafe { std::mem::transmute(vfn(dev, 32)) };
        let hr = unsafe { get_rt(dev, src, sys) };
        if hr < 0 {
            out = Err(format!("dx9 GetRenderTargetData hr=0x{hr:08X}"));
            break 'run;
        }
        let mut lr = LockedRect9 {
            pitch: 0,
            bits: std::ptr::null(),
        };
        // D3DLOCK_READONLY = 0x10
        let hr = unsafe {
            (std::mem::transmute::<usize, LockFn>(vfn(sys, 13)))(
                sys,
                &mut lr,
                std::ptr::null(),
                0x10,
            )
        };
        if hr < 0 || lr.bits.is_null() {
            out = Err(format!("dx9 LockRect hr=0x{hr:08X}"));
            break 'run;
        }
        let px = unsafe { read_rows(lr.bits, lr.pitch.max(0) as usize, d.width, d.height) };
        unsafe { (std::mem::transmute::<usize, UnlockFn>(vfn(sys, 14)))(sys) };
        out = Ok(Frame {
            w: d.width,
            h: d.height,
            layout,
            px,
            api: "dx9",
        });
    }
    unsafe {
        release(sys);
        release(rt);
        release(bb);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Inflate a zlib stream of stored blocks, checking the block lengths and the Adler-32.
    fn inflate_stored(z: &[u8]) -> Vec<u8> {
        assert_eq!(&z[..2], &[0x78, 0x01]);
        assert_eq!(
            (u16::from(z[0]) << 8 | u16::from(z[1])) % 31,
            0,
            "zlib header check"
        );
        let (mut pos, mut out) = (2, Vec::new());
        loop {
            let last = z[pos] & 1;
            assert_eq!(z[pos] >> 1, 0, "stored block");
            let n = u16::from_le_bytes([z[pos + 1], z[pos + 2]]);
            assert_eq!(!n, u16::from_le_bytes([z[pos + 3], z[pos + 4]]));
            out.extend_from_slice(&z[pos + 5..pos + 5 + n as usize]);
            pos += 5 + n as usize;
            if last == 1 {
                break;
            }
        }
        let (mut a, mut b) = (1u32, 0u32);
        for &x in &out {
            a = (a + u32::from(x)) % 65_521;
            b = (b + a) % 65_521;
        }
        assert_eq!(&z[pos..], &((b << 16) | a).to_be_bytes(), "adler32");
        out
    }

    /// A PNG reader good enough for the writer's own output: chunk CRCs, IHDR, zlib, filter None.
    fn decode(png: &[u8]) -> (u32, u32, Vec<u8>) {
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let (mut pos, mut w, mut h, mut idat) = (8, 0, 0, Vec::new());
        let mut kinds = Vec::new();
        while pos < png.len() {
            let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
            let kind = &png[pos + 4..pos + 8];
            let data = &png[pos + 8..pos + 8 + len];
            let crc = u32::from_be_bytes(png[pos + 8 + len..pos + 12 + len].try_into().unwrap());
            assert_eq!(crc, crc32(&[kind, data]), "chunk CRC");
            kinds.push(String::from_utf8_lossy(kind).into_owned());
            match kind {
                b"IHDR" => {
                    w = u32::from_be_bytes(data[0..4].try_into().unwrap());
                    h = u32::from_be_bytes(data[4..8].try_into().unwrap());
                    assert_eq!(&data[8..], &[8, 2, 0, 0, 0]);
                }
                b"IDAT" => idat.extend_from_slice(data),
                _ => {}
            }
            pos += 12 + len;
        }
        assert_eq!(kinds, ["IHDR", "IDAT", "IEND"]);
        let raw = inflate_stored(&idat);
        let stride = w as usize * 3;
        let mut rgb = Vec::new();
        for row in raw.chunks_exact(stride + 1) {
            assert_eq!(row[0], 0, "filter None");
            rgb.extend_from_slice(&row[1..]);
        }
        (w, h, rgb)
    }

    #[test]
    fn crc32_matches_the_png_reference() {
        // the CRC of an empty IEND chunk is fixed by the PNG spec
        assert_eq!(crc32(&[b"IEND", &[]]), 0xAE42_6082);
    }

    #[test]
    fn zlib_spans_several_stored_blocks() {
        let data: Vec<u8> = (0..200_000u32).map(|i| (i % 253) as u8).collect();
        assert_eq!(inflate_stored(&zlib_stored(&data)), data);
        assert!(inflate_stored(&zlib_stored(&[])).is_empty());
    }

    #[test]
    fn png_round_trips_its_pixels() {
        let (w, h) = (37u32, 11u32);
        let rgb: Vec<u8> = (0..w * h * 3).map(|i| (i * 7 % 251) as u8).collect();
        let png = encode_png(w, h, &rgb);
        let (dw, dh, back) = decode(&png);
        assert_eq!((dw, dh), (w, h));
        assert_eq!(back, rgb);
    }

    #[test]
    fn layouts_convert_to_rgb() {
        let f = |layout, px: Vec<u8>| Frame {
            w: 1,
            h: 1,
            layout,
            px,
            api: "t",
        };
        assert_eq!(to_rgb(&f(Layout::Bgra8, vec![1, 2, 3, 255])), [3, 2, 1]);
        assert_eq!(to_rgb(&f(Layout::Rgba8, vec![1, 2, 3, 255])), [1, 2, 3]);
        let v: u32 = 0x3FF | (0x200 << 10) | (3 << 30); // R max, G half, B 0 (bits 20..29)
        assert_eq!(
            to_rgb(&f(Layout::Rgb10a2, v.to_le_bytes().to_vec())),
            [255, 128, 0]
        );
        assert_eq!(
            to_rgb(&f(Layout::Bgr10a2, v.to_le_bytes().to_vec())),
            [0, 128, 255]
        );
    }

    #[test]
    fn uniform_white_and_black_frames_are_refused() {
        assert_eq!(uniform(&vec![255u8; 64 * 36 * 3]), Some(Uniform::White));
        assert_eq!(uniform(&vec![0u8; 64 * 36 * 3]), Some(Uniform::Black));
        let mut spinner = vec![0u8; 64 * 36 * 3];
        spinner[3 * 500] = 200; // one lit pixel: a black loading screen with a spinner is a real frame
        assert_eq!(uniform(&spinner), None);
        let grey = vec![128u8; 64 * 36 * 3];
        assert_eq!(uniform(&grey), None);
    }

    #[test]
    fn labels_become_file_names() {
        assert_eq!(sanitize("wake/deploy 4 cards"), "wake_deploy_4_cards");
        assert_eq!(sanitize(""), "shot");
    }
}
