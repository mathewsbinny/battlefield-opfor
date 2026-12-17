//! EA `BIGF` archive reader & writer (used by Frostbite `SwfMovie` `.res` files).

/// One entry inside a `BIGF` archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BigfEntry {
    pub name: String,
    pub data: Vec<u8>,
}

/// Parse an EA `BIGF` archive (`"BIGF"`, u32 LE total size, u32 BE count, u32 BE header size).
pub fn parse(raw: &[u8]) -> Result<Vec<BigfEntry>, String> {
    if raw.len() < 16 || &raw[0..4] != b"BIGF" {
        return Err("not a BIGF archive".to_string());
    }
    let count = u32::from_be_bytes([raw[8], raw[9], raw[10], raw[11]]) as usize;
    let mut pos = 16usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if pos + 8 > raw.len() {
            return Err("truncated BIGF directory".to_string());
        }
        let off = u32::from_be_bytes([raw[pos], raw[pos + 1], raw[pos + 2], raw[pos + 3]]) as usize;
        let len = u32::from_be_bytes([raw[pos + 4], raw[pos + 5], raw[pos + 6], raw[pos + 7]]) as usize;
        pos += 8;
        let Some(nul) = raw[pos..].iter().position(|&b| b == 0) else {
            return Err("unterminated BIGF entry name".to_string());
        };
        let name = String::from_utf8_lossy(&raw[pos..pos + nul]).into_owned();
        pos += nul + 1;
        if off + len > raw.len() {
            return Err(format!("BIGF entry {name} runs past EOF"));
        }
        out.push(BigfEntry {
            name,
            data: raw[off..off + len].to_vec(),
        });
    }
    Ok(out)
}

/// Pack entries into an EA `BIGF` archive in DICE's layout (spec APT-RES-1, as every `SwfMovie`
/// of the game is written): the header-size word is the exact index length (16 + per member
/// 8 + name + NUL), each member starts on the next 4-byte boundary (gaps of 0 - 3 zero bytes),
/// the last member ends at the end of the archive, and the total-size word is the archive length.
/// A DICE-layout archive therefore writes back byte for byte.
#[must_use]
pub fn write(entries: &[BigfEntry]) -> Vec<u8> {
    let mut dir_len = 16usize;
    for e in entries {
        dir_len += 8 + e.name.len() + 1;
    }
    let hdr_size = dir_len;
    let mut offsets = Vec::with_capacity(entries.len());
    let mut cur = hdr_size;
    for e in entries {
        cur = align4(cur);
        offsets.push(cur);
        cur += e.data.len();
    }
    let total_size = cur;
    let mut out = vec![0u8; total_size];
    out[0..4].copy_from_slice(b"BIGF");
    out[4..8].copy_from_slice(&(total_size as u32).to_le_bytes());
    out[8..12].copy_from_slice(&(entries.len() as u32).to_be_bytes());
    out[12..16].copy_from_slice(&(hdr_size as u32).to_be_bytes());

    let mut pos = 16usize;
    for (e, &off) in entries.iter().zip(&offsets) {
        out[pos..pos + 4].copy_from_slice(&(off as u32).to_be_bytes());
        out[pos + 4..pos + 8].copy_from_slice(&(e.data.len() as u32).to_be_bytes());
        pos += 8;
        out[pos..pos + e.name.len()].copy_from_slice(e.name.as_bytes());
        pos += e.name.len();
        out[pos] = 0;
        pos += 1;
        out[off..off + e.data.len()].copy_from_slice(&e.data);
    }
    out
}

const fn align4(v: usize) -> usize {
    (v + 3) & !3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bigf_roundtrip() {
        let entries = vec![
            BigfEntry {
                name: "test.apt".to_string(),
                data: b"Apt Data:test".to_vec(),
            },
            BigfEntry {
                name: "test.const".to_string(),
                data: vec![1, 2, 3, 4, 5],
            },
        ];
        let packed = write(&entries);
        let parsed = parse(&packed).unwrap();
        assert_eq!(parsed, entries);
    }

    /// A DICE-layout archive, built byte by byte: an index of 16 + (8 + 6) + (8 + 8) + (8 + 6) = 60
    /// bytes is the header word; members at 60, 68 (7 data bytes + 1 gap) and 76; no tail padding.
    fn dice_layout() -> Vec<u8> {
        let members: [(&str, &[u8]); 3] = [("m.apt", b"Apt Dat"), ("m.const", b"Apt con"), ("m.geo", b"geo")];
        let index_len = 16 + members.iter().map(|(n, _)| 8 + n.len() + 1).sum::<usize>();
        let mut cur = index_len;
        let mut offs = Vec::new();
        for (_, d) in &members {
            cur = (cur + 3) & !3;
            offs.push(cur);
            cur += d.len();
        }
        let mut out = b"BIGF".to_vec();
        out.extend_from_slice(&u32::try_from(cur).unwrap().to_le_bytes());
        out.extend_from_slice(&3u32.to_be_bytes());
        out.extend_from_slice(&u32::try_from(index_len).unwrap().to_be_bytes());
        for ((n, d), &o) in members.iter().zip(&offs) {
            out.extend_from_slice(&u32::try_from(o).unwrap().to_be_bytes());
            out.extend_from_slice(&u32::try_from(d.len()).unwrap().to_be_bytes());
            out.extend_from_slice(n.as_bytes());
            out.push(0);
        }
        for ((_, d), &o) in members.iter().zip(&offs) {
            out.resize(o, 0);
            out.extend_from_slice(d);
        }
        assert_eq!(index_len, 60);
        assert_eq!(offs, [60, 68, 76]);
        out
    }

    #[test]
    fn dice_layout_writes_back_byte_for_byte() {
        let raw = dice_layout();
        assert_eq!(write(&parse(&raw).unwrap()), raw);
        // an index whose length is not a multiple of 4: header word exact, first member aligned
        let e = vec![BigfEntry {
            name: "ab.apt".into(),
            data: vec![7; 5],
        }];
        let w = write(&e);
        assert_eq!(u32::from_be_bytes(w[12..16].try_into().unwrap()), 31);
        assert_eq!(u32::from_be_bytes(w[16..20].try_into().unwrap()), 32);
        assert_eq!(w.len(), 37);
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()), 37);
        assert_eq!(parse(&w).unwrap(), e);
    }

    /// `OPFOR_BIGF_CORPUS=<folder>` (default: the suite data root's `extracted\opfor-xbox\menu_main`, BFBC2's Xbox 360
    /// main menu with its loose BIGF movies): every `.res` BIGF under it writes back byte for byte.
    #[test]
    #[ignore = "game: OPFOR_BIGF_CORPUS=<folder of .res BIGF archives> (default: <data>/extracted/opfor-xbox/menu_main)"]
    fn corpus_writes_back_byte_for_byte() {
        let Some(dir) = opfor_vfs::game_tier::input(
            "OPFOR_BIGF_CORPUS",
            &opfor_vfs::game_tier::in_data(&["extracted/opfor-xbox/menu_main"]),
        ) else {
            return;
        };
        let mut stack = vec![dir];
        let mut n = 0usize;
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("res")) {
                    let raw = std::fs::read(&p).unwrap();
                    if raw.starts_with(b"BIGF") {
                        assert_eq!(write(&parse(&raw).unwrap()), raw, "{}", p.display());
                        n += 1;
                    }
                }
            }
        }
        eprintln!("{n} BIGF archives written back byte for byte");
        assert!(n > 0);
    }
}
