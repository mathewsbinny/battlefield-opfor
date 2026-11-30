//! Manual 32-bit x86 PE loader for mapping `BFBC2Game.exe` (build 795745) at its
//! fixed native address (`0x00400000`) inside `OPFOREngine.exe` (`/BASE:0x10000000`).

use std::ffi::{CString, c_void};
use std::fs;
use std::path::Path;

use crate::imports;
use crate::win32::{
    self, DWORD, MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_NOACCESS,
    PAGE_READONLY, PAGE_READWRITE,
};

const LOAD_LIBRARY_SEARCH_SYSTEM32: DWORD = 0x0000_0800;

/// The exe's imports that must come from the system directory, never from the host's folder: DINPUT8, whose name
/// the retired `opfor-dll` proxy (`engine\dinput8.dll`, deployed by setups before round HK1a) and input wrappers
/// take. With the proxy loaded, its import patches routed the host's own file and window calls a second time.
#[must_use]
pub fn loads_from_system32(dll_name: &str) -> bool {
    dll_name.eq_ignore_ascii_case("dinput8.dll")
}

const IMAGE_SCN_MEM_EXECUTE: u32 = 0x2000_0000;
const IMAGE_SCN_MEM_READ: u32 = 0x4000_0000;
const IMAGE_SCN_MEM_WRITE: u32 = 0x8000_0000;

#[derive(Debug, Clone)]
pub struct MappedImage {
    pub image_base: usize,
    pub size_of_image: usize,
    pub entry_point: usize,
    pub section_count: usize,
    pub dll_count: usize,
    pub import_count: usize,
    pub override_count: usize,
    /// the host image's section table as the game's code sees it (`present_game_sections`): the entries written,
    /// or why not
    pub sections_presented: Result<usize, String>,
}

/// One 40-byte `IMAGE_SECTION_HEADER`.
pub type SectionHeader = [u8; 40];

fn sh_u32(h: &SectionHeader, off: usize) -> u32 {
    u32::from_le_bytes([h[off], h[off + 1], h[off + 2], h[off + 3]])
}

fn sh_set(h: &mut SectionHeader, off: usize, v: u32) {
    h[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// The host's section table with the game's own sections in place of the part of the host section (the arena in
/// `.data`) the game is mapped into: `host` and `game` are section headers, `game_rva` the game image's base as a
/// host RVA (0x00400000 - 0x00300000) and `game_size` its SizeOfImage. The host section is cut into its part before
/// the game's image and its part after (same name and characteristics; the raw data stays with the first part), and
/// each game section is listed at its host RVA with its own name, size and characteristics (no raw data). The game's
/// header page is in no section.
///
/// VR2's V7 (round FIX6): the game's `__except` frames use MSVCR80's `_except_handler3`, whose `_ValidateEH3RN`
/// checks a frame against the section table of the image `VirtualQuery` names for its scope table (the host's: the
/// game is mapped into the host image): every filter and handler of the scope table must lie in a section with
/// `IMAGE_SCN_MEM_EXECUTE` (`_ValidateScopeTableHandlers`), and a table on a writable page must not lie in a
/// writable section. Otherwise the frame is refused with `EXCEPTION_STACK_INVALID`, which ends the dispatch. The
/// game's filters are in its `.text`, which the host's headers called `.data` (not executable), so no `__except` of
/// the game (the main loop's at 0x00401DF0 among them) and no top-level filter ever ran, and every crash went
/// straight to WER (all five VR2 dumps: exception flags 0x8). Reproduced and fixed in a test process (fix6
/// results.json, `seh_experiment`).
#[must_use]
pub fn merged_section_table(
    host: &[SectionHeader],
    game: &[SectionHeader],
    game_rva: u32,
    game_size: u32,
) -> Vec<SectionHeader> {
    let (lo, hi) = (game_rva, game_rva.saturating_add(game_size));
    let mut out = Vec::with_capacity(host.len() + game.len() + 1);
    for h in host {
        let (va, vsize, rsize) = (sh_u32(h, 12), sh_u32(h, 8), sh_u32(h, 16));
        let end = va.saturating_add(vsize.max(rsize));
        if end <= lo || va >= hi {
            out.push(*h);
            continue;
        }
        if va < lo {
            let mut head = *h;
            sh_set(&mut head, 8, lo - va);
            sh_set(&mut head, 16, rsize.min(lo - va));
            out.push(head);
        }
        for g in game {
            let mut s = *g;
            let span = sh_u32(g, 8).max(sh_u32(g, 16));
            sh_set(&mut s, 12, lo + sh_u32(g, 12));
            sh_set(&mut s, 8, span);
            // raw size and pointer, relocation and line-number pointers and counts: none
            s[16..36].fill(0);
            out.push(s);
        }
        if end > hi {
            let mut tail = *h;
            sh_set(&mut tail, 12, hi);
            sh_set(&mut tail, 8, end - hi);
            sh_set(&mut tail, 16, 0);
            sh_set(&mut tail, 20, 0);
            out.push(tail);
        }
    }
    out
}

/// Write [`merged_section_table`] into the host's own (in-memory) headers. Returns the entries written.
#[cfg(target_arch = "x86")]
unsafe fn present_game_sections(
    game: &[SectionHeader],
    game_base: usize,
    game_size: usize,
) -> Result<usize, String> {
    let host = unsafe { win32::GetModuleHandleW(std::ptr::null()) } as usize;
    let rd = |a: usize| unsafe { std::ptr::read_unaligned(a as *const u32) };
    let rd16 = |a: usize| unsafe { std::ptr::read_unaligned(a as *const u16) };
    let pe = host + rd(host + 0x3C) as usize;
    let n = rd16(pe + 6) as usize;
    let table = pe + 24 + rd16(pe + 20) as usize;
    let first_rva = (0..n)
        .map(|i| rd(table + 40 * i + 12))
        .min()
        .unwrap_or(0x1000) as usize;
    let hosts: Vec<SectionHeader> = (0..n)
        .map(|i| unsafe { std::ptr::read_unaligned((table + 40 * i) as *const SectionHeader) })
        .collect();
    let rva = game_base
        .checked_sub(host)
        .ok_or("the game is below the host image")?;
    let rva = u32::try_from(rva).map_err(|e| e.to_string())?;
    let size = u32::try_from(game_size).map_err(|e| e.to_string())?;
    let merged = merged_section_table(&hosts, game, rva, size);
    let end = table + 40 * merged.len();
    if merged.len() == n {
        return Err("the game is in no host section".into());
    }
    if end > host + first_rva {
        return Err(format!(
            "{} entries do not fit before the first section",
            merged.len()
        ));
    }
    let mut old: DWORD = 0;
    if unsafe { win32::VirtualProtect(host as *mut c_void, first_rva, PAGE_READWRITE, &mut old) }
        == 0
    {
        return Err("the header page is not writable".into());
    }
    unsafe {
        for (i, s) in merged.iter().enumerate() {
            std::ptr::write_unaligned((table + 40 * i) as *mut SectionHeader, *s);
        }
        std::ptr::write_unaligned((pe + 6) as *mut u16, merged.len() as u16);
        // SizeOfHeaders covers the longer table (file alignment 0x200)
        let soh = (end - host).next_multiple_of(0x200) as u32;
        if soh > rd(pe + 24 + 60) {
            std::ptr::write_unaligned((pe + 24 + 60) as *mut u32, soh);
        }
        win32::VirtualProtect(host as *mut c_void, first_rva, old, &mut old);
    }
    Ok(merged.len())
}

fn read_u16(buf: &[u8], off: usize) -> Result<u16, String> {
    let b: [u8; 2] = buf
        .get(off..off + 2)
        .ok_or_else(|| format!("PE truncated at 0x{off:X}"))?
        .try_into()
        .unwrap();
    Ok(u16::from_le_bytes(b))
}

fn read_u32(buf: &[u8], off: usize) -> Result<u32, String> {
    let b: [u8; 4] = buf
        .get(off..off + 4)
        .ok_or_else(|| format!("PE truncated at 0x{off:X}"))?
        .try_into()
        .unwrap();
    Ok(u32::from_le_bytes(b))
}

fn section_protect(chars: u32) -> DWORD {
    let r = (chars & IMAGE_SCN_MEM_READ) != 0;
    let w = (chars & IMAGE_SCN_MEM_WRITE) != 0;
    let x = (chars & IMAGE_SCN_MEM_EXECUTE) != 0;
    match (r, w, x) {
        (_, true, true) => PAGE_EXECUTE_READWRITE,
        (_, false, true) => PAGE_EXECUTE_READ,
        (_, true, false) => PAGE_READWRITE,
        (true, false, false) => PAGE_READONLY,
        (false, false, false) => PAGE_NOACCESS,
    }
}

/// Map a 32-bit x86 PE executable from `payload_path` at its native `ImageBase` (`0x00400000`).
pub unsafe fn map_frostbite_payload(payload_path: &Path) -> Result<MappedImage, String> {
    let raw = fs::read(payload_path)
        .map_err(|e| format!("failed to read payload {}: {e}", payload_path.display()))?;
    if raw.len() < 0x1000 || raw[0] != b'M' || raw[1] != b'Z' {
        return Err("payload is not a valid MZ executable".into());
    }

    let lfanew = read_u32(&raw, 0x3C)? as usize;
    if read_u32(&raw, lfanew)? != 0x0000_4550 {
        return Err("missing PE\\0\\0 signature".into());
    }

    let machine = read_u16(&raw, lfanew + 4)?;
    if machine != 0x014C {
        return Err(format!("expected x86 PE32 (0x014C), got 0x{machine:04X}"));
    }
    let num_sections = read_u16(&raw, lfanew + 6)? as usize;
    let opt_size = read_u16(&raw, lfanew + 20)? as usize;
    let opt = lfanew + 24;

    let magic = read_u16(&raw, opt)?;
    if magic != 0x010B {
        return Err(format!(
            "expected PE32 optional header (0x010B), got 0x{magic:04X}"
        ));
    }

    let entry_rva = read_u32(&raw, opt + 16)? as usize;
    let image_base = read_u32(&raw, opt + 28)? as usize;
    let size_of_image = read_u32(&raw, opt + 56)? as usize;
    let size_of_headers = read_u32(&raw, opt + 60)? as usize;
    let import_rva = read_u32(&raw, opt + 96 + 8)? as usize;

    // 1. Make Frostbite's exact `0x00400000 .. 0x01D13000` span writable inside our
    //    pre-reserved BSS arena (host PE headers & code sit safely below 0x00400000).
    let base = image_base as *mut u8;
    let mut old_prot: DWORD = 0;
    if unsafe { win32::VirtualProtect(base.cast(), size_of_image, PAGE_READWRITE, &mut old_prot) }
        == 0
    {
        let alloc = unsafe {
            win32::VirtualAlloc(
                image_base as *mut c_void,
                size_of_image,
                MEM_RESERVE | MEM_COMMIT,
                PAGE_READWRITE,
            )
        };
        if alloc as usize != image_base {
            return Err(format!(
                "failed to prepare 0x{image_base:08X}..0x{:08X} (VirtualAlloc returned {:p})",
                image_base + size_of_image,
                alloc
            ));
        }
    }

    // 2. Copy Frostbite's PE headers into `0x00400000` so Frostbite sees its own intact PE header.
    let hdr_len = size_of_headers.min(raw.len()).min(size_of_image);
    unsafe { std::ptr::copy_nonoverlapping(raw.as_ptr(), base, hdr_len) };

    // 3. Copy all sections (VirtualAlloc memory is already zeroed for BSS tails)
    struct SecProt {
        va: usize,
        size: usize,
        prot: DWORD,
    }
    let mut prots = Vec::with_capacity(num_sections);
    let mut game_sections: Vec<SectionHeader> = Vec::with_capacity(num_sections);
    let sec_table = opt + opt_size;
    for i in 0..num_sections {
        let s = sec_table + i * 40;
        if let Some(h) = raw
            .get(s..s + 40)
            .and_then(|b| SectionHeader::try_from(b).ok())
        {
            game_sections.push(h);
        }
        let vsize = read_u32(&raw, s + 8)? as usize;
        let vaddr = read_u32(&raw, s + 12)? as usize;
        let rsize = read_u32(&raw, s + 16)? as usize;
        let rptr = read_u32(&raw, s + 20)? as usize;
        let chars = read_u32(&raw, s + 36)?;

        if rsize > 0 && rptr + rsize <= raw.len() && vaddr + rsize <= size_of_image {
            unsafe {
                std::ptr::copy_nonoverlapping(raw.as_ptr().add(rptr), base.add(vaddr), rsize);
            }
        }
        let span = vsize.max(rsize);
        if span > 0 {
            prots.push(SecProt {
                va: image_base + vaddr,
                size: span,
                prot: section_protect(chars),
            });
        }
    }

    // 4. Resolve Import Directory with OPFOR's native overrides
    #[repr(C)]
    struct ImportDescriptor {
        orig_first_thunk: u32,
        time_date_stamp: u32,
        forwarder_chain: u32,
        name_rva: u32,
        first_thunk: u32,
    }

    let mut dll_count = 0usize;
    let mut import_count = 0usize;
    let mut override_count = 0usize;

    if import_rva != 0 {
        let mut desc = unsafe { base.add(import_rva) as *const ImportDescriptor };
        unsafe {
            while (*desc).name_rva != 0 {
                let dll_name_ptr = base.add((*desc).name_rva as usize);
                let dll_name = win32::from_ansi_ptr(dll_name_ptr).unwrap_or_default();
                let c_dll = CString::new(dll_name.as_str())
                    .map_err(|_| format!("invalid DLL name '{dll_name}'"))?;
                let hmod = if loads_from_system32(&dll_name) {
                    // LOAD_LIBRARY_SEARCH_SYSTEM32: never a `dinput8.dll` beside the host (the retired
                    // opfor-dll proxy of earlier setups, or a third-party wrapper), always the system's
                    win32::LoadLibraryExA(
                        c_dll.as_ptr().cast(),
                        std::ptr::null_mut(),
                        LOAD_LIBRARY_SEARCH_SYSTEM32,
                    )
                } else {
                    win32::LoadLibraryA(c_dll.as_ptr().cast())
                };
                if hmod.is_null() {
                    return Err(format!("LoadLibraryA('{dll_name}') failed"));
                }
                dll_count += 1;

                let orig_rva = if (*desc).orig_first_thunk != 0 {
                    (*desc).orig_first_thunk
                } else {
                    (*desc).first_thunk
                } as usize;
                let mut orig_thunk = base.add(orig_rva) as *const u32;
                let mut iat_thunk = base.add((*desc).first_thunk as usize) as *mut *const c_void;

                while *orig_thunk != 0 {
                    let val = *orig_thunk;
                    let (real_proc, fname_opt) = if (val & 0x8000_0000) != 0 {
                        let ordinal = (val & 0xFFFF) as usize as *const u8;
                        (win32::GetProcAddress(hmod, ordinal), None)
                    } else {
                        let name_ptr = base.add(val as usize + 2);
                        let fname = win32::from_ansi_ptr(name_ptr).unwrap_or_default();
                        (win32::GetProcAddress(hmod, name_ptr), Some(fname))
                    };
                    if real_proc.is_null() {
                        return Err(format!(
                            "GetProcAddress failed for {dll_name}!{:?}",
                            fname_opt.unwrap_or_else(|| format!("#{}", val & 0xFFFF))
                        ));
                    }

                    // the network guard matches by resolved address (the exe imports WS2_32 by ordinal);
                    // the other overrides by name, an ordinal import through its export's name
                    let final_proc = if let Some(w) = crate::net_guard::route_import(real_proc) {
                        w
                    } else if let Some(ref fname) = fname_opt {
                        imports::resolve_override(&dll_name, fname, real_proc)
                    } else {
                        imports::resolve_ordinal_override(&dll_name, hmod, real_proc)
                    };
                    if final_proc != real_proc {
                        override_count += 1;
                    }

                    *iat_thunk = final_proc;
                    import_count += 1;
                    orig_thunk = orig_thunk.add(1);
                    iat_thunk = iat_thunk.add(1);
                }
                desc = desc.add(1);
            }
        }
    }

    // 5. Apply final page protections (code RX, rdata RO, data RW)
    unsafe {
        for sp in &prots {
            win32::VirtualProtect(sp.va as *mut c_void, sp.size, sp.prot, &mut old_prot);
        }
        win32::FlushInstructionCache(win32::GetCurrentProcess(), base.cast(), size_of_image);
    }

    // 6. The host's section table names the game's sections, so the game's SEH frames validate (VR2's V7)
    #[cfg(target_arch = "x86")]
    let sections_presented =
        unsafe { present_game_sections(&game_sections, image_base, size_of_image) };
    #[cfg(not(target_arch = "x86"))]
    let sections_presented =
        Err::<usize, String>(format!("not x86 ({} game sections)", game_sections.len()));

    Ok(MappedImage {
        image_base,
        size_of_image,
        entry_point: image_base + entry_rva,
        section_count: num_sections,
        dll_count,
        import_count,
        override_count,
        sections_presented,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sec(name: &str, va: u32, vsize: u32, rsize: u32, rptr: u32, chars: u32) -> SectionHeader {
        let mut h = [0u8; 40];
        h[..name.len()].copy_from_slice(name.as_bytes());
        sh_set(&mut h, 8, vsize);
        sh_set(&mut h, 12, va);
        sh_set(&mut h, 16, rsize);
        sh_set(&mut h, 20, rptr);
        sh_set(&mut h, 36, chars);
        h
    }

    fn view(t: &[SectionHeader]) -> Vec<(String, u32, u32, u32)> {
        t.iter()
            .map(|h| {
                let n: String = h[..8]
                    .iter()
                    .take_while(|&&b| b != 0)
                    .map(|&b| char::from(b))
                    .collect();
                (n, sh_u32(h, 12), sh_u32(h, 8), sh_u32(h, 36))
            })
            .collect()
    }

    /// The combined build's host (base 0x00300000) and BFBC2Game.exe build 795745 (base 0x00400000, SizeOfImage
    /// 0x1913000): the game's nine sections take the arena's place inside the host's .data, whose two ends stay.
    #[test]
    fn the_game_s_sections_replace_the_arena_in_the_host_table() {
        let host = [
            sec(".text", 0x1000, 0xA_B159, 0xA_B200, 0x400, 0x6000_0020),
            sec(
                ".rdata",
                0xA_D000,
                0x1_B1FE,
                0x1_B200,
                0xA_B600,
                0x4000_0040,
            ),
            sec(".data", 0xC_9000, 0x1A0_99C8, 0xE00, 0xC_6800, 0xC000_0040),
            sec(
                ".rsrc",
                0x1AD_3000,
                0x2_DB80,
                0x2_DC00,
                0xC_7600,
                0x4000_0040,
            ),
        ];
        let game = [
            sec(".text", 0x1000, 0xF8_4B7B, 0xF8_5000, 0x1000, 0x6000_0020),
            sec("ctr", 0xF8_6000, 0x7_D72A, 0x7_E000, 0xF8_6000, 0x6000_0020),
            sec("CONST", 0x100_4000, 0x50, 0x1000, 0, 0x6000_0020),
            sec(".rdata", 0x100_5000, 0xE_A10F, 0xE_B000, 0, 0x4000_0040),
            sec(".data", 0x10F_0000, 0x6F_F780, 0x5_9000, 0, 0xC000_0040),
            sec("typeinfo", 0x17F_0000, 0x2_2D18, 0x2_3000, 0, 0xC000_0040),
            sec("fieldinf", 0x181_3000, 0x3_4E60, 0x3_5000, 0, 0xC000_0040),
            sec(".tls", 0x184_8000, 0xA, 0x1000, 0, 0xC000_0040),
            sec(".rsrc", 0x184_9000, 0xC_9C00, 0xC_A000, 0, 0x4000_0040),
        ];
        let t = merged_section_table(&host, &game, 0x10_0000, 0x191_3000);
        let v = view(&t);
        assert_eq!(t.len(), 4 - 1 + 2 + 9);
        assert_eq!(
            v[2],
            (".data".into(), 0xC_9000, 0x10_0000 - 0xC_9000, 0xC000_0040),
            "the host's data before the game"
        );
        assert_eq!(sh_u32(&t[2], 16), 0xE00, "its raw data kept");
        assert_eq!(v[3], (".text".into(), 0x10_1000, 0xF8_5000, 0x6000_0020));
        assert_eq!(sh_u32(&t[3], 16), 0, "no raw data for a game section");
        // the section of the main loop's scope table (0x014DEDD0) is the game's .rdata: not writable
        let rva = 0x014D_EDD0 - 0x0030_0000;
        let k = v
            .iter()
            .position(|(_, va, size, _)| (*va..va + size).contains(&rva))
            .unwrap();
        assert_eq!(v[k].0, ".rdata");
        assert_eq!(v[k].3 & IMAGE_SCN_MEM_WRITE, 0);
        assert_eq!(
            v[12],
            (
                ".data".into(),
                0x10_0000 + 0x191_3000,
                0x1AD_29C8 - 0x1A1_3000,
                0xC000_0040
            ),
            "after the game"
        );
        assert_eq!(v[13].0, ".rsrc");
        for w in v.windows(2) {
            assert!(w[0].1 + w[0].2 <= w[1].1, "in VA order, no overlap: {w:?}");
        }
        // an image the game is not in is left as it was
        assert_eq!(
            merged_section_table(&host[..2], &game, 0x10_0000, 0x191_3000),
            host[..2].to_vec()
        );
    }

    #[test]
    fn dinput8_always_comes_from_the_system() {
        assert!(loads_from_system32("DINPUT8.dll"));
        assert!(loads_from_system32("dinput8.DLL"));
        for other in ["KERNEL32.dll", "binkw32.dll", "d3dx9_42.dll", "MSVCR80.dll"] {
            assert!(!loads_from_system32(other), "{other}");
        }
    }
}
