//! Menu patch files applied to a `SwfMovie` `.res` (a BIGF archive): the format of project-opfor-bfbc2's
//! `src/menus/*.patch` (its `build_menus.bat`, then the suite's `bfbc2 aptpatch`, spec MENU-PATCH-1), ported for
//! battlefield-opfor's own menu build (round SP-2).
//!
//! A patch file holds, besides `#` comments and blank lines:
//! - `<member> <hex offset> <expected bytes> -> <new bytes>   # comment`: the member's bytes at the offset must be
//!   the expected ones (checked before anything is written); the new bytes replace them, the same count. A new byte
//!   may be `@label`, the label's 4-byte little-endian offset in its member;
//! - `append <member> <label> "text"   # comment`: the text, NUL-terminated, at the member's end after padding it to a
//!   4-byte boundary with zero bytes; it defines `@label` for the lines below it.
//!
//! The lines apply in their order (a line sees the earlier lines' bytes). Refused, with nothing written: a malformed
//! line, a member the archive does not have, expected bytes not found, a size change, an offset past the member's end,
//! a label used before its `append` or defined twice, non-ASCII append text.

use crate::bigf::BigfEntry;

/// A new byte: a value, or a label's offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewByte {
    Byte(u8),
    Label(String),
}

/// One line of a patch file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// `<member> <offset> <expected> -> <new>`
    Bytes {
        number: usize,
        member: String,
        offset: usize,
        expected: Vec<u8>,
        new: Vec<NewByte>,
    },
    /// `append <member> <label> "text"`
    Append {
        number: usize,
        member: String,
        label: String,
        text: String,
    },
}

/// What a patch did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Applied {
    /// byte lines applied
    pub lines: usize,
    /// strings appended
    pub appended: usize,
}

fn hex_byte(t: &str) -> Option<u8> {
    (t.len() == 2 && t.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| u8::from_str_radix(t, 16).ok())
        .flatten()
}

/// Parse a patch file's text (`name` names it in errors).
pub fn parse(text: &str, name: &str) -> Result<Vec<Line>, String> {
    let mut out = Vec::new();
    for (k, raw) in text.lines().enumerate() {
        let number = k + 1;
        let at = |msg: &str| format!("{name} line {number}: {msg}");
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("append ") {
            // the comment starts after the text's closing quote
            let (Some(q1), Some(q2)) = (rest.find('"'), rest.rfind('"')) else {
                return Err(at("an append line is: append <member> <label> \"text\""));
            };
            let head: Vec<&str> = rest[..q1].split_whitespace().collect();
            if q2 <= q1 || head.len() != 2 {
                return Err(at("an append line is: append <member> <label> \"text\""));
            }
            let tail = rest[q2 + 1..].trim();
            if !(tail.is_empty() || tail.starts_with('#')) {
                return Err(at("text after an append line's closing quote"));
            }
            let text = &rest[q1 + 1..q2];
            if !text.is_ascii() {
                return Err(at("append text must be ASCII"));
            }
            out.push(Line::Append {
                number,
                member: head[0].to_string(),
                label: head[1].to_string(),
                text: text.to_string(),
            });
            continue;
        }
        let body = line.split('#').next().unwrap_or("").trim();
        let Some((lhs, rhs)) = body.split_once("->") else {
            return Err(at(
                "a patch line is: <member> <hex offset> <expected bytes> -> <new bytes>",
            ));
        };
        if rhs.contains("->") {
            return Err(at("one -> per line"));
        }
        let left: Vec<&str> = lhs.split_whitespace().collect();
        if left.len() < 3 {
            return Err(at("missing member, offset or expected bytes"));
        }
        let offset =
            usize::from_str_radix(left[1], 16).map_err(|_| at("the offset must be hex"))?;
        let expected = left[2..]
            .iter()
            .map(|t| hex_byte(t))
            .collect::<Option<Vec<u8>>>()
            .ok_or_else(|| at("expected bytes must be hex bytes (two digits)"))?;
        let new = rhs
            .split_whitespace()
            .map(|t| match t.strip_prefix('@') {
                Some(l) if !l.is_empty() => Some(NewByte::Label(l.to_string())),
                Some(_) => None,
                None => hex_byte(t).map(NewByte::Byte),
            })
            .collect::<Option<Vec<NewByte>>>()
            .ok_or_else(|| at("new bytes must be hex bytes (two digits) or @label"))?;
        if new.is_empty() {
            return Err(at("no new bytes"));
        }
        out.push(Line::Bytes {
            number,
            member: left[0].to_string(),
            offset,
            expected,
            new,
        });
    }
    Ok(out)
}

/// Apply `lines` to the archive's `members` in place (all or nothing: on an error the members are unchanged).
pub fn apply(members: &mut [BigfEntry], lines: &[Line], name: &str) -> Result<Applied, String> {
    let mut work: Vec<BigfEntry> = members.to_vec();
    let index =
        |work: &[BigfEntry], m: &str| work.iter().position(|e| e.name.eq_ignore_ascii_case(m));
    let mut labels: Vec<(String, usize)> = Vec::new();
    let mut done = Applied::default();
    for l in lines {
        match l {
            Line::Append {
                number,
                member,
                label,
                text,
            } => {
                let at = |msg: String| format!("{name} line {number}: {msg}");
                let i = index(&work, member)
                    .ok_or_else(|| at(format!("no member {member} in the movie")))?;
                if labels.iter().any(|(k, _)| k == label) {
                    return Err(at(format!("label {label} defined twice")));
                }
                let buf = &mut work[i].data;
                while !buf.len().is_multiple_of(4) {
                    buf.push(0);
                }
                labels.push((label.clone(), buf.len()));
                buf.extend_from_slice(text.as_bytes());
                buf.push(0);
                done.appended += 1;
            }
            Line::Bytes {
                number,
                member,
                offset,
                expected,
                new,
            } => {
                let at = |msg: String| format!("{name} line {number}: {msg}");
                let i = index(&work, member)
                    .ok_or_else(|| at(format!("no member {member} in the movie")))?;
                let mut bytes = Vec::with_capacity(new.len() + 3);
                for b in new {
                    match b {
                        NewByte::Byte(v) => bytes.push(*v),
                        NewByte::Label(k) => {
                            let off = labels
                                .iter()
                                .find(|(n, _)| n == k)
                                .map(|&(_, o)| o)
                                .ok_or_else(|| {
                                    at(format!(
                                        "undefined label @{k} (an append line must define it first)"
                                    ))
                                })?;
                            bytes.extend_from_slice(
                                &u32::try_from(off)
                                    .map_err(|_| at("label offset".into()))?
                                    .to_le_bytes(),
                            );
                        }
                    }
                }
                if bytes.len() != expected.len() {
                    return Err(at(format!(
                        "size change: {} expected byte(s), {} new - a patch keeps the size",
                        expected.len(),
                        bytes.len()
                    )));
                }
                let buf = &mut work[i].data;
                let end = offset
                    .checked_add(expected.len())
                    .filter(|&e| e <= buf.len())
                    .ok_or_else(|| {
                        at(format!(
                            "offset {offset:X} + {} is past the end of {member} ({:X})",
                            expected.len(),
                            buf.len()
                        ))
                    })?;
                if buf[*offset..end] != expected[..] {
                    return Err(at(format!(
                        "{member} {offset:X}: expected {:02X?}, found {:02X?} - wrong source movie, or the line overlaps an earlier one",
                        expected,
                        &buf[*offset..end]
                    )));
                }
                buf[*offset..end].copy_from_slice(&bytes);
                done.lines += 1;
            }
        }
    }
    members.clone_from_slice(&work);
    Ok(done)
}

/// Patch a `.res` archive with a patch file's text: the rebuilt archive (DICE's BIGF layout, [`crate::bigf::write`]).
pub fn patch_res(res: &[u8], patch_text: &str, name: &str) -> Result<(Vec<u8>, Applied), String> {
    let lines = parse(patch_text, name)?;
    let mut members = crate::bigf::parse(res)?;
    let done = apply(&mut members, &lines, name)?;
    Ok((crate::bigf::write(&members), done))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archive(members: &[(&str, &[u8])]) -> Vec<u8> {
        let e: Vec<BigfEntry> = members
            .iter()
            .map(|(n, d)| BigfEntry {
                name: (*n).to_string(),
                data: d.to_vec(),
            })
            .collect();
        crate::bigf::write(&e)
    }

    /// The suite's own case (bc2-menu aptpatch `patches_and_appends`): the same bytes.
    #[test]
    fn patches_and_appends() {
        let res = archive(&[
            ("m.apt", &[1, 2, 3, 4, 5, 6, 7, 8, 9]),
            ("m.const", &[0xAA; 6]),
        ]);
        let text = "# a comment\nappend m.apt lbl \"hi#there\" # note\nm.apt 4 05 06 07 08 -> @lbl # point at it\nm.const 1 AA -> BB\n";
        let (out, done) = patch_res(&res, text, "t.patch").unwrap();
        assert_eq!(
            done,
            Applied {
                lines: 2,
                appended: 1
            }
        );
        let m = crate::bigf::parse(&out).unwrap();
        assert_eq!(
            m[0].data,
            [
                1, 2, 3, 4, 12, 0, 0, 0, 9, 0, 0, 0, b'h', b'i', b'#', b't', b'h', b'e', b'r',
                b'e', 0
            ]
        );
        assert_eq!(m[1].data, [0xAA, 0xBB, 0xAA, 0xAA, 0xAA, 0xAA]);
    }

    /// Each refusal of the suite's `refusals` case, and nothing changes on one.
    #[test]
    fn refusals() {
        let res = archive(&[("m.apt", &[1, 2, 3, 4])]);
        for text in [
            "m.apt 0 09 -> 01\n",                           // the expected byte is not there
            "m.apt 3 04 05 -> 01 02\n",                     // past the end
            "m.apt 0 01 -> 01 02\n",                        // a size change
            "x.apt 0 01 -> 02\n",                           // no such member
            "m.apt 0 01 -> @nolabel\n",                     // an undefined label
            "m.apt zz 01 -> 02\n",                          // not hex
            "append m.apt a \"x\"\nappend m.apt a \"y\"\n", // a label twice
            "m.apt 0 1 -> 02\n",                            // one digit
            "m.apt 0 01 02\n",                              // no arrow
        ] {
            assert!(patch_res(&res, text, "t.patch").is_err(), "{text}");
        }
        assert!(patch_res(b"NOPE", "", "t.patch").is_err());
        let mut members = crate::bigf::parse(&res).unwrap();
        let lines = parse("m.apt 0 01 -> 07\nm.apt 1 09 -> 00\n", "t").unwrap();
        assert!(apply(&mut members, &lines, "t").is_err());
        assert_eq!(
            members[0].data,
            [1, 2, 3, 4],
            "a refused patch leaves the members as they were"
        );
    }

    /// A later line sees an earlier line's bytes; member names match without case.
    #[test]
    fn lines_apply_in_order() {
        let res = archive(&[("Main.apt", &[0x73, 0x87])]);
        let (out, done) = patch_res(
            &res,
            "main.apt 0 73 -> 74\nmain.apt 0 74 87 -> 59 17\n",
            "t",
        )
        .unwrap();
        assert_eq!(done.lines, 2);
        assert_eq!(crate::bigf::parse(&out).unwrap()[0].data, [0x59, 0x17]);
    }
}
