//! `DefineFunction2` headers of byte-order-converted console movies (round FIX6, VR2's V1 / V2 / V6).
//!
//! A `DefineFunction2` (0x8E) operand is 7 aligned words: name, parameter count, then **two u16s** - the register
//! count (+8) and the flags (+10) - then the parameter list, the body size and the two magic words (APT-CODE-4; the
//! suite's `apt.py`: "u16 register count, u16 flags"). xenolith's `AptSwapper` (`convert_bigf_be_to_le`, used by
//! the ports and the console-menu pass) swaps all 7 as u32s, which exchanges the two u16s: every function of an
//! Xbox 360 movie came out with its flags as the register count and its register count as the flags (BFBC1's
//! `main_root` `onLoad`: 41 registers and flags 0x0002 for DICE's 2 registers and flags 0x0029, PreloadThis |
//! SuppressArguments | SuppressSuper). The PC runtime then gave each function the wrong frame (no `this` in r1, the
//! wrong preloads, up to 106 registers): BFBC1's level loads crashed in the interpreter (VR2 c1 - c3, the
//! TextManager code of the converted loading movie and menus), BFBC1's menu drew nothing and BF1943's native menu
//! rows stayed blank.
//!
//! [`repair_res`] swaps the two u16s back in every `DefineFunction2` of a movie whose functions all show the
//! exchange. The test is the movie's own, as DICE's data has it: in DICE's PC movies the register count is the
//! smaller of the two (2 - 14 against flags such as 0x16A); in a swapped movie the "register count" is the larger
//! for its functions. A movie is repaired only when at least [`SWAPPED_SHARE`] of its functions whose two values
//! differ read that way, so a PC movie (or one already repaired) is never touched and the repair is idempotent.

use crate::bigf::{self, BigfEntry};
use crate::movie::{self, ConstTable, rd32};

/// The share (per mille) of a movie's functions that must read "register count > flags" to call it swapped.
pub const SWAPPED_SHARE: usize = 900;

fn align4(v: usize) -> usize {
    (v + 3) & !3
}

/// The operand offset of every `DefineFunction2` in the stream at `start` (and in every function body in it).
fn walk(
    apt: &[u8],
    start: usize,
    limit: Option<usize>,
    out: &mut Vec<usize>,
    depth: usize,
) -> Result<(), String> {
    if depth > 64 {
        return Err(format!("functions nested deeper than 64 at {start:#x}"));
    }
    let r = |at: usize| rd32(apt, at).ok_or_else(|| format!(".apt truncated at {at:#x}"));
    let mut p = start;
    loop {
        if limit.is_some_and(|end| p >= end) {
            return Ok(());
        }
        let op = *apt
            .get(p)
            .ok_or_else(|| format!("stream at {start:#x} runs past .apt"))?;
        let q = p + 1;
        p = match op {
            0x00 => {
                if limit.is_some() {
                    return Err(format!("End inside the function body at {start:#x}"));
                }
                return Ok(());
            }
            0x01..=0x7F | 0x9A => q,
            0x81 | 0x87 | 0x94 | 0x9F | 0x99 | 0x9D | 0xB8 => align4(q) + 4,
            0x83 | 0x8A => align4(q) + 8,
            0x88 | 0x96 => align4(q) + 8,
            0x8B | 0x8C | 0xA1 | 0xA4..=0xA7 => align4(q) + 4,
            0x8D | 0xA2 | 0xAE | 0xAF | 0xB0..=0xB3 | 0xB5 | 0xB9 => q + 1,
            0xA3 | 0xB6 => q + 2,
            0xB4 | 0xB7 => q + 4,
            0x9B | 0x8E => {
                let o = align4(q);
                let (size, body) = if op == 0x9B {
                    (r(o + 12)?, o + 24)
                } else {
                    (r(o + 16)?, o + 28)
                };
                if op == 0x8E {
                    out.push(o);
                }
                let end = body + size as usize;
                walk(apt, body, Some(end), out, depth + 1)?;
                end
            }
            _ => return Err(format!("unknown opcode {op:#04x} at {p:#x}")),
        };
    }
}

/// The operand offset of every `DefineFunction2` of a little-endian `.apt` whose root movie is at `movie_offset`.
pub fn sites(apt: &[u8], movie_offset: usize) -> Result<Vec<usize>, String> {
    let mut out = Vec::new();
    for s in movie::action_streams(apt, movie_offset)? {
        walk(apt, s.start, None, &mut out, 0)?;
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

/// The two u16s of each site: (the register-count field, the flags field).
#[must_use]
pub fn fields(apt: &[u8], sites: &[usize]) -> Vec<(u16, u16)> {
    sites
        .iter()
        .filter(|&&o| o + 12 <= apt.len())
        .map(|&o| (u16_at(apt, o + 8), u16_at(apt, o + 10)))
        .collect()
}

/// Whether these functions read as exchanged (module doc): (exchanged, compared).
#[must_use]
pub fn exchanged(fields: &[(u16, u16)]) -> (usize, usize) {
    let compared: Vec<&(u16, u16)> = fields.iter().filter(|(r, f)| r != f).collect();
    (
        compared.iter().filter(|(r, f)| r > f).count(),
        compared.len(),
    )
}

/// What [`repair_res`] found in one movie.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Repair {
    pub functions: usize,
    /// functions whose register-count field read larger than their flags field
    pub exchanged: usize,
    /// whether the movie was rewritten
    pub repaired: bool,
}

/// Swap the two u16s back in every `DefineFunction2` of a little-endian `.apt` (module doc). Returns what it found.
pub fn repair_apt(apt: &mut [u8], movie_offset: usize) -> Result<Repair, String> {
    let s = sites(apt, movie_offset)?;
    let (x, n) = exchanged(&fields(apt, &s));
    let repaired = n > 0 && x * 1000 >= n * SWAPPED_SHARE;
    if repaired {
        for &o in &s {
            if o + 12 <= apt.len() {
                apt.swap(o + 8, o + 10);
                apt.swap(o + 9, o + 11);
            }
        }
    }
    Ok(Repair {
        functions: s.len(),
        exchanged: x,
        repaired,
    })
}

/// [`repair_apt`] on a `SwfMovie` resource (BIGF of `.apt` / `.const` / `.geo`): `Some(new resource)` when the movie
/// was repaired, else `None` (with what was found).
pub fn repair_res(res: &[u8]) -> Result<(Option<Vec<u8>>, Repair), String> {
    let mut m: Vec<BigfEntry> = bigf::parse(res)?;
    let ai = m
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".apt"))
        .ok_or("no .apt member")?;
    let ci = m
        .iter()
        .position(|e| e.name.to_ascii_lowercase().ends_with(".const"))
        .ok_or("no .const member")?;
    let ct = ConstTable::parse(&m[ci].data)?;
    let r = repair_apt(&mut m[ai].data, ct.movie_offset)?;
    Ok((r.repaired.then(|| bigf::write(&m)), r))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A root movie (type 9, one frame with one action item) whose action stream defines two functions.
    fn movie(fields: [(u16, u16); 2]) -> (Vec<u8>, usize) {
        let mut a = vec![0u8; 0x100];
        let w =
            |a: &mut Vec<u8>, at: usize, v: u32| a[at..at + 4].copy_from_slice(&v.to_le_bytes());
        // the root movie at 0x10: type 9, signature, 1 frame at 0x40
        w(&mut a, 0x10, 9);
        w(&mut a, 0x14, movie::APT_SIGNATURE);
        w(&mut a, 0x18, 1);
        w(&mut a, 0x1C, 0x40);
        // frame 0: 1 item, item list at 0x48 -> item 0x50: type 1, code at 0x60
        w(&mut a, 0x40, 1);
        w(&mut a, 0x44, 0x48);
        w(&mut a, 0x48, 0x50);
        w(&mut a, 0x50, 1);
        w(&mut a, 0x54, 0x60);
        // 0x60: DefineFunction2, operand at 0x64 (7 words), a 1-byte body (Pop) at 0x80; again at 0x81
        let mut p = 0x60;
        for (regs, flags) in fields {
            a[p] = 0x8E;
            let o = align4(p + 1);
            a[o + 8..o + 10].copy_from_slice(&regs.to_le_bytes());
            a[o + 10..o + 12].copy_from_slice(&flags.to_le_bytes());
            w(&mut a, o + 16, 1);
            a[o + 28] = 0x17;
            p = o + 29;
        }
        a[p] = 0x00;
        (a, 0x10)
    }

    #[test]
    fn exchanged_headers_are_swapped_back_once() {
        // BFBC1's onLoad (41, 0x0002) for DICE's (2, 0x0029), and another
        let (mut a, mo) = movie([(0x29, 2), (0x6A, 3)]);
        let s = sites(&a, mo).unwrap();
        assert_eq!(s.len(), 2);
        let r = repair_apt(&mut a, mo).unwrap();
        assert_eq!(
            r,
            Repair {
                functions: 2,
                exchanged: 2,
                repaired: true
            }
        );
        assert_eq!(fields(&a, &s), [(2, 0x29), (3, 0x6A)]);
        // a second run leaves it: DICE's order reads register count < flags
        let r = repair_apt(&mut a, mo).unwrap();
        assert!(!r.repaired);
        assert_eq!(fields(&a, &s), [(2, 0x29), (3, 0x6A)]);
    }

    #[test]
    fn a_pc_movie_is_never_touched() {
        // DICE's main_root goOnlineAnd (4, 0x016A); one function with more registers than flags bits
        let (mut a, mo) = movie([(4, 0x16A), (0x29, 0x02)]);
        let before = a.clone();
        let r = repair_apt(&mut a, mo).unwrap();
        assert_eq!((r.exchanged, r.repaired), (1, false), "half is not all");
        assert_eq!(a, before);
    }
}
