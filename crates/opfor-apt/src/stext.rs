//! Static text (character type 10) of a little-endian (PC) APT movie, checked the way the game draws it (round
//! BF43-FIX-10).
//!
//! BFBC2Game.exe's text draw (0x012F9AA0) walks a static text's records 0x38 bytes apart: the font's character id at
//! +0x00, a colour transform (8 floats) at +0x04, x / y / height at +0x24 / +0x28 / +0x2C, the glyph count at +0x30
//! and the glyph array at +0x34. A glyph is 4 bytes: its index in the font (i16) and its advance in twips (i16, the
//! draw divides it by 20.0). For each glyph it takes the font's glyph table entry (font + 0x10) at that index and
//! hands it to 0x01305620, which reads its type word. Nothing is bounds-checked: a glyph array pointer outside the
//! movie faults at 0x012F9CF2, an index past the font's glyphs at 0x01305620.
//!
//! xenolith's byte-order converter before BF43-FIX-10 swapped a record as 7 words (28 bytes) and a glyph as two u32
//! words: every converted record kept its x, y, height, glyph count and glyph pointer big-endian, so every static
//! text of a console movie (BF1943's and BFBC1's HUDs and menus) crashed the game when it was drawn - BF1943+ on its
//! first HUD frame (BFBC2's HUD root shows BF1943's crosshair and pop-up texts), BF1943 Vanilla on entering a
//! Corsair. [`check`] finds such records; Setup's HUD checks refuse a movie that has any.

use crate::bigf;
use crate::movie::{APT_SIGNATURE, rd32};

/// A static text record's size.
pub const RECORD_BYTES: usize = 0x38;

/// The static text character type.
const STATIC_TEXT: u32 = 10;
/// The font character type.
const FONT: u32 = 3;

/// One static text record the game cannot draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadRecord {
    /// The static text's character id.
    pub character: u32,
    /// The record's offset in the `.apt`.
    pub at: usize,
    /// Why it cannot be drawn.
    pub why: String,
}

/// A movie's static text: how many records, and the ones the game cannot draw.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Static text characters.
    pub texts: usize,
    /// Their records.
    pub records: usize,
    /// The records the game cannot draw.
    pub bad: Vec<BadRecord>,
}

/// The static text of a little-endian `.apt` whose root movie is at `movie`.
///
/// # Errors
/// The root movie or its character table is outside the `.apt`.
pub fn check_apt(apt: &[u8], movie: usize) -> Result<Report, String> {
    let r = |at: usize| rd32(apt, at).ok_or_else(|| format!(".apt truncated at {at:#x}"));
    if r(movie)? != 9 || r(movie + 4)? != APT_SIGNATURE {
        return Err(format!("no PC root movie at {movie:#x}"));
    }
    let count = r(movie + 20)? as usize;
    let table = r(movie + 24)? as usize;
    let character = |id: usize| -> Option<(usize, u32)> {
        let cp = rd32(apt, table.checked_add(id.checked_mul(4)?)?)? as usize;
        (cp != 0 && rd32(apt, cp + 4) == Some(APT_SIGNATURE)).then_some((cp, rd32(apt, cp)?))
    };
    let mut rep = Report::default();
    for id in 0..count {
        let Some((cp, STATIC_TEXT)) = character(id) else {
            continue;
        };
        rep.texts += 1;
        let n = r(cp + 48)? as usize;
        let records = r(cp + 52)? as usize;
        rep.records += n;
        let bad = |at: usize, why: String| BadRecord {
            character: id as u32,
            at,
            why,
        };
        if records.saturating_add(n.saturating_mul(RECORD_BYTES)) > apt.len() {
            rep.bad.push(bad(
                records,
                format!("{n} records at {records:#x} run past the .apt"),
            ));
            continue;
        }
        for k in 0..n {
            let at = records + k * RECORD_BYTES;
            let font = r(at)? as usize;
            let glyphs = r(at + 0x30)? as usize;
            let array = r(at + 0x34)? as usize;
            let Some((fp, FONT)) = character(font) else {
                rep.bad.push(bad(
                    at,
                    format!("font {font:#x} is not a font of the movie"),
                ));
                continue;
            };
            let in_font = r(fp + 12)? as usize;
            if array.saturating_add(glyphs.saturating_mul(4)) > apt.len() {
                rep.bad.push(bad(
                    at,
                    format!("{glyphs} glyphs at {array:#x} run past the .apt"),
                ));
                continue;
            }
            let past = (0..glyphs)
                .filter_map(|g| apt.get(array + 4 * g..array + 4 * g + 2))
                .map(|b| i16::from_le_bytes([b[0], b[1]]))
                .find(|&i| i < 0 || i as usize >= in_font);
            if let Some(i) = past {
                rep.bad.push(bad(
                    at,
                    format!("glyph index {i} past font {font:#x}'s {in_font} glyphs"),
                ));
            }
        }
    }
    Ok(rep)
}

/// The static text of a `SwfMovie` resource (a `BIGF` of `.apt` and `.const`).
///
/// # Errors
/// Not a `BIGF` with an `.apt` and a `.const`, or [`check_apt`]'s.
pub fn check(res: &[u8]) -> Result<Report, String> {
    let members = bigf::parse(res)?;
    let member = |ext: &str| {
        members
            .iter()
            .find(|e| e.name.to_ascii_lowercase().ends_with(ext))
            .ok_or_else(|| format!("no {ext} member"))
    };
    let apt = member(".apt")?;
    let c = member(".const")?;
    let movie = rd32(&c.data, 20).ok_or(".const truncated")? as usize;
    check_apt(&apt.data, movie)
}

fn put(v: &mut [u8], at: usize, x: u32) {
    v[at..at + 4].copy_from_slice(&x.to_le_bytes());
}

/// A PC `.apt`: root movie at 0x10 with 3 characters (1 a font of 51 glyphs, 2 a static text of one record with
/// two glyphs), as DICE's `hud_crosshair` has them. `old_converter`: the record as xenolith wrote it before
/// BF43-FIX-10 (words from +0x1C and the glyphs left big-endian).
#[doc(hidden)]
#[must_use]
pub fn sample_apt(old_converter: bool) -> Vec<u8> {
    let mut a = vec![0u8; 0x200];
    // root movie: type, sig, frames 0, -, -, character count 3, table at 0x80
    for (k, x) in [9, APT_SIGNATURE, 0, 0, 0, 3, 0x80].into_iter().enumerate() {
        put(&mut a, 0x10 + 4 * k, x);
    }
    put(&mut a, 0x80, 0x10);
    put(&mut a, 0x84, 0xA0);
    put(&mut a, 0x88, 0xC0);
    // font: type, sig, name, 51 glyphs, table
    for (k, x) in [FONT, APT_SIGNATURE, 0, 51, 0x1F0].into_iter().enumerate() {
        put(&mut a, 0xA0 + 4 * k, x);
    }
    // static text: type, sig, bounds, matrix, 1 record at 0x100
    put(&mut a, 0xC0, STATIC_TEXT);
    put(&mut a, 0xC4, APT_SIGNATURE);
    put(&mut a, 0xC0 + 48, 1);
    put(&mut a, 0xC0 + 52, 0x100);
    let words: [u32; 14] = [
        1,
        0x3F7F_0000,
        0x3F7F_0000,
        0x3F7F_0000,
        0x3F7F_0000,
        0,
        0,
        0,
        0,
        0x4110_0000,
        0x4130_0000,
        0x3E4C_CCCD,
        2,
        0x140,
    ];
    for (k, w) in words.into_iter().enumerate() {
        let w = if old_converter && k >= 7 {
            w.swap_bytes()
        } else {
            w
        };
        put(&mut a, 0x100 + 4 * k, w);
    }
    for (g, (index, advance)) in [(44i16, 100i16), (39, 111)].into_iter().enumerate() {
        let b = if old_converter {
            [index.to_be_bytes(), advance.to_be_bytes()]
        } else {
            [index.to_le_bytes(), advance.to_le_bytes()]
        };
        a[0x140 + 4 * g..0x144 + 4 * g].copy_from_slice(b.as_flattened());
    }
    a
}

/// [`sample_apt`] as a `SwfMovie` resource (`t.apt`, `t.const` naming the root movie at 0x10).
#[doc(hidden)]
#[must_use]
pub fn sample_res(old_converter: bool) -> Vec<u8> {
    let mut c = crate::movie::CONST_MAGIC.to_vec();
    c.extend_from_slice(&0x10u32.to_le_bytes());
    c.extend_from_slice(&[0; 8]);
    bigf::write(&[
        bigf::BigfEntry {
            name: "t.apt".into(),
            data: sample_apt(old_converter),
        },
        bigf::BigfEntry {
            name: "t.const".into(),
            data: c,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dice_layout_record_draws() {
        let rep = check_apt(&sample_apt(false), 0x10).unwrap();
        assert_eq!((rep.texts, rep.records), (1, 1));
        assert!(rep.bad.is_empty(), "{:?}", rep.bad);
    }

    #[test]
    fn the_old_converters_record_is_refused() {
        let rep = check_apt(&sample_apt(true), 0x10).unwrap();
        assert_eq!((rep.texts, rep.records, rep.bad.len()), (1, 1, 1));
        assert_eq!(rep.bad[0].character, 2);
        assert_eq!(rep.bad[0].at, 0x100);
        assert!(
            rep.bad[0].why.contains("run past the .apt"),
            "{}",
            rep.bad[0].why
        );
    }

    #[test]
    fn a_glyph_past_the_font_and_a_record_without_a_font_are_refused() {
        let mut a = sample_apt(false);
        a[0x140..0x142].copy_from_slice(&51u16.to_le_bytes());
        let rep = check_apt(&a, 0x10).unwrap();
        assert!(
            rep.bad[0]
                .why
                .contains("glyph index 51 past font 0x1's 51 glyphs"),
            "{:?}",
            rep.bad
        );
        let mut b = sample_apt(false);
        put(&mut b, 0x100, 2);
        let rep = check_apt(&b, 0x10).unwrap();
        assert!(rep.bad[0].why.contains("not a font"), "{:?}", rep.bad);
        assert!(check_apt(&b, 0x14).is_err(), "no root movie there");
    }

    #[test]
    fn a_swf_movie_resource_is_checked_through_its_members() {
        assert_eq!(check(&sample_res(true)).unwrap().bad.len(), 1);
        assert!(check(&sample_res(false)).unwrap().bad.is_empty());
        assert!(check(b"nope").is_err());
    }
}
