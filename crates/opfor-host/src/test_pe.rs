//! A small PE32 file reader for tests (round TEST-GAPS1): section mapping and the import table of a game binary on
//! disk, for the game-data tier's checks of the patch sites (`patch_sites_check`) and the network guard's coverage
//! (`net_guard`). No game memory, no Windows calls.

fn u16_at(b: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(off..off + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

/// One function imported by a module: by name, or by ordinal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Import {
    Name(String),
    Ordinal(u16),
}

/// A PE32 image read from a file.
pub struct PeFile<'a> {
    bytes: &'a [u8],
    pub image_base: u32,
    /// `(rva, virtual size, file offset, raw size)` per section.
    sections: Vec<(u32, u32, u32, u32)>,
    import_rva: u32,
}

impl<'a> PeFile<'a> {
    /// Parses the headers; `None` when `bytes` is no PE32 image.
    pub fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.get(..2)? != b"MZ" {
            return None;
        }
        let nt = u32_at(bytes, 0x3C)? as usize;
        if bytes.get(nt..nt + 4)? != b"PE\0\0" {
            return None;
        }
        let file_hdr = nt + 4;
        let nsec = usize::from(u16_at(bytes, file_hdr + 2)?);
        let opt_size = usize::from(u16_at(bytes, file_hdr + 16)?);
        let opt = file_hdr + 20;
        if u16_at(bytes, opt)? != 0x10B {
            return None; // PE32 only: the game and its DLLs are 32-bit
        }
        let image_base = u32_at(bytes, opt + 28)?;
        let import_rva = u32_at(bytes, opt + 96 + 8)?; // data directory 1
        let sec0 = opt + opt_size;
        let sections = (0..nsec)
            .map(|i| {
                let h = sec0 + i * 40;
                Some((
                    u32_at(bytes, h + 12)?,
                    u32_at(bytes, h + 8)?,
                    u32_at(bytes, h + 20)?,
                    u32_at(bytes, h + 16)?,
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            bytes,
            image_base,
            sections,
            import_rva,
        })
    }

    /// The file offset of `rva`, when a section holds it in its raw data.
    fn offset(&self, rva: u32) -> Option<usize> {
        self.sections.iter().find_map(|&(va, vsize, raw, rsize)| {
            let span = vsize.max(rsize);
            (rva >= va && rva < va + span && rva - va < rsize).then(|| (raw + rva - va) as usize)
        })
    }

    /// `len` bytes at the virtual address `va` (image base included), as the file holds them.
    pub fn at_va(&self, va: usize, len: usize) -> Option<&'a [u8]> {
        let rva = u32::try_from(va.checked_sub(self.image_base as usize)?).ok()?;
        let off = self.offset(rva)?;
        self.bytes.get(off..off + len)
    }

    fn c_str(&self, rva: u32) -> Option<String> {
        let off = self.offset(rva)?;
        let tail = self.bytes.get(off..)?;
        let end = tail.iter().position(|&c| c == 0)?;
        Some(String::from_utf8_lossy(&tail[..end]).into_owned())
    }

    /// The import table: `(module name in lower case, function)` for every import.
    pub fn imports(&self) -> Vec<(String, Import)> {
        let mut out = Vec::new();
        let Some(mut desc) = self.offset(self.import_rva) else {
            return out;
        };
        while let (Some(ilt), Some(name), Some(iat)) = (
            u32_at(self.bytes, desc),
            u32_at(self.bytes, desc + 12),
            u32_at(self.bytes, desc + 16),
        ) {
            if name == 0 {
                break;
            }
            let dll = self.c_str(name).unwrap_or_default().to_ascii_lowercase();
            let mut thunk = self.offset(if ilt != 0 { ilt } else { iat });
            while let Some(t) = thunk
                && let Some(v) = u32_at(self.bytes, t)
                && v != 0
            {
                let imp = if v & 0x8000_0000 != 0 {
                    Import::Ordinal((v & 0xFFFF) as u16)
                } else {
                    Import::Name(self.c_str(v + 2).unwrap_or_default())
                };
                out.push((dll.clone(), imp));
                thunk = Some(t + 4);
            }
            desc += 20;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal PE32 image: one section at RVA 0x1000 (file offset 0x200) holding an import of
    /// `ws2_32.dll!connect` and `ws2_32.dll!#20`.
    fn synthetic() -> Vec<u8> {
        let mut b = vec![0u8; 0x400];
        b[..2].copy_from_slice(b"MZ");
        b[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        b[0x40..0x44].copy_from_slice(b"PE\0\0");
        let fh = 0x44;
        b[fh + 2..fh + 4].copy_from_slice(&1u16.to_le_bytes());
        b[fh + 16..fh + 18].copy_from_slice(&224u16.to_le_bytes());
        let opt = fh + 20;
        b[opt..opt + 2].copy_from_slice(&0x10Bu16.to_le_bytes());
        b[opt + 28..opt + 32].copy_from_slice(&0x0040_0000u32.to_le_bytes());
        b[opt + 104..opt + 108].copy_from_slice(&0x1000u32.to_le_bytes());
        let sh = opt + 224;
        for (off, v) in [(8, 0x200u32), (12, 0x1000), (16, 0x200), (20, 0x200)] {
            b[sh + off..sh + off + 4].copy_from_slice(&v.to_le_bytes());
        }
        // descriptor at RVA 0x1000: ILT 0x1040, name 0x1060, IAT 0x1040; a zero descriptor follows
        let d = 0x200;
        b[d..d + 4].copy_from_slice(&0x1040u32.to_le_bytes());
        b[d + 12..d + 16].copy_from_slice(&0x1060u32.to_le_bytes());
        b[d + 16..d + 20].copy_from_slice(&0x1040u32.to_le_bytes());
        b[0x240..0x244].copy_from_slice(&0x1070u32.to_le_bytes());
        b[0x244..0x248].copy_from_slice(&0x8000_0014u32.to_le_bytes());
        b[0x260..0x26B].copy_from_slice(b"WS2_32.dll\0");
        b[0x272..0x27A].copy_from_slice(b"connect\0");
        b[0x300..0x306].copy_from_slice(&[0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF8]);
        b
    }

    #[test]
    fn reads_imports_and_bytes_of_a_synthetic_image() {
        let b = synthetic();
        let pe = PeFile::parse(&b).expect("PE32");
        assert_eq!(
            pe.imports(),
            vec![
                ("ws2_32.dll".into(), Import::Name("connect".into())),
                ("ws2_32.dll".into(), Import::Ordinal(20))
            ]
        );
        assert_eq!(
            pe.at_va(0x0040_1100, 6),
            Some(&[0x55, 0x8B, 0xEC, 0x83, 0xE4, 0xF8][..])
        );
        assert_eq!(pe.at_va(0x0040_5000, 1), None);
        assert!(PeFile::parse(b"MZ").is_none());
    }
}
