//! The structure of a little-endian (PC) APT movie, as far as the rewrite pass and its gate need it: the `.const`
//! table (spec `formats/apt.md`) and every top-level action stream of the `.apt` - the frame actions (frame item 1),
//! the clip-event actions of PlaceObject items (frame item 3, +0x3C), the init actions (frame item 8), of the root
//! movie and of every sprite (character type 5), walked the way xenolith's byte-order converter walks them.

use std::collections::BTreeSet;

/// The `.const` magic (20 bytes).
pub const CONST_MAGIC: &[u8; 20] = b"Apt constant file\x1A\0\0";
/// The root movie's signature (after its type word 9).
pub const APT_SIGNATURE: u32 = 0x0987_6543;

pub(crate) fn rd32(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4)
        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
}

/// A NUL-terminated string at `at`.
#[must_use]
pub fn cstr(b: &[u8], at: usize) -> Option<&str> {
    let rest = b.get(at..)?;
    let n = rest.iter().position(|&c| c == 0)?;
    std::str::from_utf8(&rest[..n]).ok()
}

/// The `.const` header and entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstTable {
    /// Where the root movie is in `.apt`.
    pub movie_offset: usize,
    /// Where the entries are in `.const`.
    pub entries_offset: usize,
    /// `(type, value)` per constant: type 1 is a string at `value` in `.const`.
    pub entries: Vec<(u32, u32)>,
}

impl ConstTable {
    /// Parse a little-endian `.const`.
    pub fn parse(c: &[u8]) -> Result<Self, String> {
        if c.get(..20) != Some(&CONST_MAGIC[..]) {
            return Err("not an Apt constant file".into());
        }
        let r = |at| rd32(c, at).ok_or_else(|| format!(".const truncated at {at:#x}"));
        let movie_offset = r(20)? as usize;
        let count = r(24)? as usize;
        let entries_offset = r(28)? as usize;
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            entries.push((r(entries_offset + 8 * i)?, r(entries_offset + 8 * i + 4)?));
        }
        Ok(Self {
            movie_offset,
            entries_offset,
            entries,
        })
    }

    /// Constant `g` as a string (type 1), read from `c`.
    #[must_use]
    pub fn string<'a>(&self, c: &'a [u8], g: usize) -> Option<&'a str> {
        match self.entries.get(g) {
            Some(&(1, v)) => cstr(c, v as usize),
            _ => None,
        }
    }

    /// Where constant `g`'s value word is in `.const`.
    #[must_use]
    pub fn value_at(&self, g: usize) -> usize {
        self.entries_offset + 8 * g + 4
    }
}

/// What holds a top-level action stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamKind {
    /// A frame's action item (type 1).
    Frame,
    /// A PlaceObject's clip-event action.
    ClipEvent,
    /// An init action (type 8).
    Init,
}

/// A top-level action stream: where its code starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stream {
    pub start: usize,
    pub kind: StreamKind,
}

struct Walker<'a> {
    apt: &'a [u8],
    seen_chars: BTreeSet<usize>,
    seen_streams: BTreeSet<usize>,
    out: Vec<Stream>,
}

impl Walker<'_> {
    fn r(&self, at: usize) -> usize {
        rd32(self.apt, at).unwrap_or(0) as usize
    }

    fn stream(&mut self, start: usize, kind: StreamKind) {
        if start != 0 && start < self.apt.len() && self.seen_streams.insert(start) {
            self.out.push(Stream { start, kind });
        }
    }

    fn frames(&mut self, ptr: usize, count: usize) {
        if ptr == 0 {
            return;
        }
        for f in 0..count {
            let n = self.r(ptr + 8 * f);
            let items = self.r(ptr + 8 * f + 4);
            if items == 0 {
                continue;
            }
            for k in 0..n {
                let it = self.r(items + 4 * k);
                if it != 0 {
                    self.item(it);
                }
            }
        }
    }

    fn item(&mut self, it: usize) {
        match self.r(it) {
            1 => {
                let bc = self.r(it + 4);
                self.stream(bc, StreamKind::Frame);
            }
            3 => {
                let clip = self.r(it + 0x3C);
                if clip != 0 && clip + 8 <= self.apt.len() {
                    let (n, events) = (self.r(clip), self.r(clip + 4));
                    if events != 0 {
                        for c in 0..n {
                            let bc = self.r(events + 12 * c + 8);
                            self.stream(bc, StreamKind::ClipEvent);
                        }
                    }
                }
            }
            8 => {
                let bc = self.r(it + 8);
                self.stream(bc, StreamKind::Init);
            }
            _ => {}
        }
    }

    fn character(&mut self, cp: usize) {
        if !self.seen_chars.insert(cp) {
            return;
        }
        if self.r(cp) == 5 {
            let (count, ptr) = (self.r(cp + 8), self.r(cp + 12));
            self.frames(ptr, count);
        }
    }
}

/// Every top-level action stream of a little-endian `.apt` whose root movie is at `movie_offset`, in walk order
/// (root frames, then the characters in table order).
pub fn action_streams(apt: &[u8], movie_offset: usize) -> Result<Vec<Stream>, String> {
    if rd32(apt, movie_offset) != Some(9) || rd32(apt, movie_offset + 4) != Some(APT_SIGNATURE) {
        return Err(format!(
            "no little-endian root Movie (9, {APT_SIGNATURE:#x}) at .apt {movie_offset:#x}"
        ));
    }
    let mut w = Walker {
        apt,
        seen_chars: BTreeSet::new(),
        seen_streams: BTreeSet::new(),
        out: Vec::new(),
    };
    let (frame_count, frames) = (w.r(movie_offset + 8), w.r(movie_offset + 12));
    let (char_count, chars) = (w.r(movie_offset + 20), w.r(movie_offset + 24));
    w.frames(frames, frame_count);
    if chars != 0 {
        for i in 0..char_count {
            let cp = w.r(chars + 4 * i);
            if cp != 0 && cp != movie_offset {
                w.character(cp);
            }
        }
    }
    Ok(w.out)
}
