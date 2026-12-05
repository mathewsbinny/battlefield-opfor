//! MENU-06: a read-only snapshot of the live APT display tree (the movies on screen now).
//!
//! The console-ported menus (BFBC1, BF1943) are key-driven movies: their items have no mouse handlers, so the
//! pointer cannot reach them through APT. The host instead reads where each item is drawn and which one has focus,
//! and moves the focus with the movie's own navigation ([`crate::menu_mouse`]). Nothing is written to the tree and
//! no movie byte changes.
//!
//! Layout (BFBC2Game.exe build 795745; Project OPFOR's `menutree`, a read-only probe of the running game,
//! 2026-10-24, re-checked for the console movies by MENU-06's live dump):
//!
//! | Object | Offset | Field |
//! |---|---|---|
//! | global `0x01BE9C5C` | | the current APT target |
//! | target | `+0x94` | its level item |
//! | display item (CIH) | `+0x08` | name buffer (u16 length at `+2`, bytes at `+8`, not terminated) |
//! | | `+0x14` / `+0x18` / `+0x1C` | previous / next sibling, parent |
//! | | `+0x20` | the character instance |
//! | character instance | `+0x04` | the render item |
//! | | `+0x10` | a sprite's current frame (0-based) |
//! | | `+0x20` | the slot holding the first child (`+0x58` sprite / `+0x60` movie inside the instance, or elsewhere) |
//! | render item | `+0x04` | the character data: u32 type (1 shape, 2 text, 5 sprite, 9 movie), bounds at `+0x08` |
//! | | `+0x08` | position matrix (6 floats `a b c d tx ty`, null = identity) |
//! | | `+0x18` | flags, bit 0 visible |
//!
//! Every read goes through a [`Mem`]; in the game that is a fault-guarded read (`levelfix::seh`), because the tree
//! changes while the menus run and a stale pointer must cost nothing.

#![allow(dead_code)]

/// The current APT target global (`0x01BE9C5C`).
pub const CURRENT_TARGET: usize = 0x01BE_9C5C;

pub const KIND_SHAPE: u32 = 1;
pub const KIND_TEXT: u32 = 2;
pub const KIND_SPRITE: u32 = 5;
pub const KIND_MOVIE: u32 = 9;

/// The menus' stage (every console menu movie is 1280 x 720).
pub const STAGE_W: f32 = 1280.0;
pub const STAGE_H: f32 = 720.0;

/// Guarded memory reads.
pub trait Mem {
    fn u32(&self, addr: usize) -> Option<u32>;
    fn f32(&self, addr: usize) -> Option<f32> {
        self.u32(addr).map(f32::from_bits)
    }
    /// A non-null pointer at `addr + off`.
    fn ptr(&self, addr: usize, off: usize) -> Option<usize> {
        if addr < 0x1_0000 {
            return None;
        }
        let v = self.u32(addr.checked_add(off)?)? as usize;
        (v >= 0x1_0000).then_some(v)
    }
    /// Frame labels kept across snapshots (the game's: a movie's characters stay put while it is loaded), keyed by
    /// the character, its frame count and its frame table; `None` reads them afresh each snapshot.
    fn label_cache(&self) -> Option<&LabelCache> {
        None
    }
}

/// Frame labels by `(character, frame count, frame table)`.
pub type LabelCache =
    std::sync::Mutex<std::collections::HashMap<(usize, u32, usize), Vec<(u32, String)>>>;

fn labels_of(m: &impl Mem, character: usize) -> Vec<(u32, String)> {
    let Some(cache) = m.label_cache() else {
        return frame_labels(m, character);
    };
    let key = (
        character,
        m.u32(character + 8).unwrap_or(0),
        m.ptr(character, 12).unwrap_or(0),
    );
    if let Ok(c) = cache.lock()
        && let Some(v) = c.get(&key)
    {
        return v.clone();
    }
    let v = frame_labels(m, character);
    if let Ok(mut c) = cache.lock() {
        if c.len() >= 4096 {
            c.clear();
        }
        c.insert(key, v.clone());
    }
    v
}

/// An axis-aligned rectangle in stage coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    #[must_use]
    pub fn cx(&self) -> f32 {
        (self.x0 + self.x1) * 0.5
    }
    #[must_use]
    pub fn cy(&self) -> f32 {
        (self.y0 + self.y1) * 0.5
    }
    #[must_use]
    pub fn w(&self) -> f32 {
        self.x1 - self.x0
    }
    #[must_use]
    pub fn h(&self) -> f32 {
        self.y1 - self.y0
    }
    #[must_use]
    pub fn area(&self) -> f32 {
        self.w().max(0.0) * self.h().max(0.0)
    }
    #[must_use]
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }
    #[must_use]
    pub fn union(&self, o: &Rect) -> Rect {
        Rect {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }
}

/// A 2D affine matrix `a b c d tx ty` (APT / Flash order).
pub type Mat = [f32; 6];
pub const IDENTITY: Mat = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `p * l`.
#[must_use]
pub fn mul(p: &Mat, l: &Mat) -> Mat {
    [
        p[0] * l[0] + p[2] * l[1],
        p[1] * l[0] + p[3] * l[1],
        p[0] * l[2] + p[2] * l[3],
        p[1] * l[2] + p[3] * l[3],
        p[0] * l[4] + p[2] * l[5] + p[4],
        p[1] * l[4] + p[3] * l[5] + p[5],
    ]
}

/// The axis-aligned box of `r` transformed by `m`.
#[must_use]
pub fn transform(m: &Mat, r: &Rect) -> Rect {
    let mut out: Option<Rect> = None;
    for (x, y) in [(r.x0, r.y0), (r.x1, r.y0), (r.x0, r.y1), (r.x1, r.y1)] {
        let px = m[0] * x + m[2] * y + m[4];
        let py = m[1] * x + m[3] * y + m[5];
        let p = Rect {
            x0: px,
            y0: py,
            x1: px,
            y1: py,
        };
        out = Some(out.map_or(p, |o| o.union(&p)));
    }
    out.unwrap_or(*r)
}

/// One display item of the snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// The display item's address (stable while it is on screen).
    pub addr: usize,
    pub parent: Option<usize>,
    pub depth: u8,
    pub name: String,
    /// The character data's address: siblings drawn from one template share it.
    pub character: usize,
    pub kind: u32,
    /// Its own visible flag.
    pub visible: bool,
    /// It and every parent visible.
    pub shown: bool,
    /// The world box of its own shape / text, or of its shown descendants (sprites, movies).
    pub bounds: Option<Rect>,
    /// A digest of its shown descendants (their characters, kinds and visibility): it changes when the item's
    /// timeline moves to another frame (the menus' selected / unselected states).
    pub look: u64,
    /// A sprite's current frame (0-based), when the instance layout gives it ([`FRAME_OFF`]).
    pub frame: Option<u32>,
    /// The frame label at or before the current frame (the sprite character's labels).
    pub label: Option<String>,
    /// The sprite's timeline has a focus state (a frame label like `active`, `selected`, `checkedHilite`): a row
    /// of a settings page, whatever its template.
    pub focusable: bool,
    /// Raw words of the character instance (MENU-06 probe only, else empty).
    pub probe: Vec<u32>,
}

/// The whole tree, parents before children (depth-first, display order).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub nodes: Vec<Node>,
}

impl Snapshot {
    pub fn children(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.nodes
            .iter()
            .enumerate()
            .filter(move |(_, n)| n.parent == Some(i))
            .map(|(k, _)| k)
    }

    /// The node `i` or any ancestor carries `name` (case-insensitive substring) in its instance name.
    #[must_use]
    pub fn path(&self, i: usize) -> String {
        let mut parts = Vec::new();
        let mut q = Some(i);
        while let Some(k) = q {
            let n = &self.nodes[k];
            parts.push(if n.name.is_empty() {
                "?".to_string()
            } else {
                n.name.clone()
            });
            q = n.parent;
        }
        parts.reverse();
        parts.join(".")
    }

    /// `a` is `d` or one of its ancestors.
    #[must_use]
    pub fn within(&self, d: usize, a: usize) -> bool {
        let mut q = Some(d);
        while let Some(k) = q {
            if k == a {
                return true;
            }
            q = self.nodes[k].parent;
        }
        false
    }

    /// Descendants of `i` (excluding it), in order.
    #[must_use]
    pub fn descendants(&self, i: usize) -> Vec<usize> {
        let d0 = self.nodes[i].depth;
        let mut out = Vec::new();
        for (k, n) in self.nodes.iter().enumerate().skip(i + 1) {
            if n.depth <= d0 {
                break;
            }
            out.push(k);
        }
        out
    }
}

/// Walk limits.
pub const MAX_NODES: usize = 4000;
pub const MAX_DEPTH: u8 = 40;
pub const MAX_SIBLINGS: usize = 1024;

fn name_of(m: &impl Mem, item: usize) -> String {
    let Some(b) = m.ptr(item, 0x08) else {
        return String::new();
    };
    let Some(n) = m.u32(b).map(|v| (v >> 16) as usize) else {
        return String::new();
    };
    if n == 0 || n > 120 {
        return String::new();
    }
    let mut out = Vec::with_capacity(n);
    for k in (0..n).step_by(4) {
        let Some(w) = m.u32(b + 8 + k) else {
            return String::new();
        };
        for (j, byte) in w.to_le_bytes().iter().enumerate() {
            if k + j < n {
                out.push(*byte);
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn render_item(m: &impl Mem, item: usize) -> Option<usize> {
    m.ptr(m.ptr(item, 0x20)?, 0x04)
}

fn local(m: &impl Mem, ri: usize) -> Mat {
    let Some(mp) = m.ptr(ri, 0x08) else {
        return IDENTITY;
    };
    let mut v = [0f32; 6];
    for (k, slot) in v.iter_mut().enumerate() {
        match m.f32(mp + 4 * k) {
            Some(f) if f.is_finite() => *slot = f,
            _ => return IDENTITY,
        }
    }
    v
}

fn own_box(m: &impl Mem, character: usize) -> Option<Rect> {
    let f = |k: usize| m.f32(character + 8 + 4 * k).filter(|v| v.is_finite());
    let r = Rect {
        x0: f(0)?,
        y0: f(1)?,
        x1: f(2)?,
        y1: f(3)?,
    };
    (r.x1 >= r.x0 && r.y1 >= r.y0 && r.w() < 100_000.0 && r.h() < 100_000.0).then_some(r)
}

/// The children of a display item (sprites and movies): the character instance's `+0x20` points at the slot
/// holding the first child (inside the instance at `+0x58` / `+0x60` when its render item is built in, else
/// elsewhere: a loaded movie's, MENU-06's live probe); each child is linked by `+0x18` and names it as parent at
/// `+0x1C`.
fn children_of(m: &impl Mem, item: usize, kind: u32) -> Vec<usize> {
    if kind != KIND_SPRITE && kind != KIND_MOVIE {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut c = m
        .ptr(item, 0x20)
        .and_then(|ci| m.ptr(ci, 0x20))
        .and_then(|slot| m.ptr(slot, 0));
    while let Some(cur) = c {
        if out.len() >= MAX_SIBLINGS || m.ptr(cur, 0x1C) != Some(item) || out.contains(&cur) {
            break;
        }
        out.push(cur);
        c = m.ptr(cur, 0x18);
    }
    out
}

/// The sprite instance's current frame (0-based) in the character instance (MENU-06's live probe: it walks
/// the animated clips' frames and stops on a list button's last frame; the frame labels match it).
pub const FRAME_OFF: Option<usize> = Some(0x10);

/// A sprite character's frame labels, `(frame, name)`: the character data `{type, signature, frame count, frames}`,
/// each frame `{item count, items}`, an item of type 2 a label `{type, name, flags, frame}` (the movie file's
/// layout with its offsets made pointers by the loader; apt.py, OpenSAGE).
#[must_use]
pub fn frame_labels(m: &impl Mem, character: usize) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let Some(count) = m.u32(character + 8).filter(|c| *c > 0 && *c < 4096) else {
        return out;
    };
    let Some(frames) = m.ptr(character, 12) else {
        return out;
    };
    for k in 0..count as usize {
        let Some(n) = m.u32(frames + 8 * k).filter(|n| *n < 1024) else {
            break;
        };
        let Some(items) = m.ptr(frames + 8 * k, 4) else {
            continue;
        };
        for j in 0..n as usize {
            let Some(it) = m.ptr(items + 4 * j, 0) else {
                continue;
            };
            if m.u32(it) != Some(2) {
                continue;
            }
            if let Some(name) = m.ptr(it, 4).and_then(|p| cstr(m, p, 64)) {
                out.push((k as u32, name));
            }
            if out.len() >= 64 {
                return out;
            }
        }
    }
    out
}

fn cstr(m: &impl Mem, p: usize, max: usize) -> Option<String> {
    let mut out = Vec::new();
    let base = p & !3;
    let skip = p - base;
    'words: for k in (0..max + skip).step_by(4) {
        let w = m.u32(base + k)?;
        for (j, b) in w.to_le_bytes().iter().enumerate() {
            if k + j < skip {
                continue;
            }
            if *b == 0 {
                break 'words;
            }
            if !(0x20..0x7F).contains(b) {
                return None;
            }
            out.push(*b);
        }
    }
    (!out.is_empty() && out.len() <= max).then(|| String::from_utf8_lossy(&out).into_owned())
}

fn fnv(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(0x0100_0000_01B3)
}

/// Read the tree under the current APT target's level. `probe_words`: character-instance words to copy per node
/// (0 outside the MENU-06 probe).
#[must_use]
pub fn snapshot(m: &impl Mem, probe_words: usize) -> Option<Snapshot> {
    let target = m.ptr(CURRENT_TARGET, 0)?;
    let level = m.ptr(target, 0x94)?;
    snapshot_from(m, level, probe_words)
}

/// [`snapshot`] from a given root display item.
#[must_use]
pub fn snapshot_from(m: &impl Mem, root: usize, probe_words: usize) -> Option<Snapshot> {
    struct Frame {
        item: usize,
        parent: Option<usize>,
        depth: u8,
        world: Mat,
        shown: bool,
    }
    let mut snap = Snapshot::default();
    let mut labels: std::collections::HashMap<usize, Vec<(u32, String)>> =
        std::collections::HashMap::new();
    let mut stack = vec![Frame {
        item: root,
        parent: None,
        depth: 0,
        world: IDENTITY,
        shown: true,
    }];
    while let Some(f) = stack.pop() {
        if snap.nodes.len() >= MAX_NODES {
            break;
        }
        let Some(ri) = render_item(m, f.item) else {
            continue;
        };
        let character = m.ptr(ri, 0x04).unwrap_or(0);
        let kind = if character != 0 {
            m.u32(character).unwrap_or(0)
        } else {
            0
        };
        let visible = m.u32(ri + 0x18).is_some_and(|v| v & 1 != 0);
        let shown = f.shown && visible;
        let world = mul(&f.world, &local(m, ri));
        let bounds = if shown && (kind == KIND_SHAPE || kind == KIND_TEXT) {
            own_box(m, character).map(|r| transform(&world, &r))
        } else {
            None
        };
        let frame = if kind == KIND_SPRITE {
            FRAME_OFF
                .and_then(|off| m.ptr(f.item, 0x20).and_then(|ci| m.u32(ci + off)))
                .filter(|v| *v < 100_000)
        } else {
            None
        };
        let (label, focusable) = match (frame, kind) {
            (Some(fr), KIND_SPRITE) => {
                let ls = labels
                    .entry(character)
                    .or_insert_with(|| labels_of(m, character));
                (
                    ls.iter()
                        .filter(|(at, _)| *at <= fr)
                        .max_by_key(|(at, _)| *at)
                        .map(|(_, n)| n.clone()),
                    ls.iter().any(|(_, n)| is_focus_label(n)),
                )
            }
            _ => (None, false),
        };
        let probe = (0..probe_words)
            .map(|k| {
                m.ptr(f.item, 0x20)
                    .and_then(|ci| m.u32(ci + 4 * k))
                    .unwrap_or(0xDEAD_BEEF)
            })
            .collect();
        let idx = snap.nodes.len();
        snap.nodes.push(Node {
            addr: f.item,
            parent: f.parent,
            depth: f.depth,
            name: name_of(m, f.item),
            character,
            kind,
            visible,
            shown,
            bounds,
            look: 0,
            frame,
            label,
            focusable,
            probe,
        });
        if f.depth < MAX_DEPTH {
            let kids = children_of(m, f.item, kind);
            // the stack pops the last first: push in reverse for display order
            for &c in kids.iter().rev() {
                stack.push(Frame {
                    item: c,
                    parent: Some(idx),
                    depth: f.depth + 1,
                    world,
                    shown,
                });
            }
        }
    }
    finish(&mut snap);
    Some(snap)
}

/// Fold the leaves' boxes and looks up into their ancestors.
pub fn finish(snap: &mut Snapshot) {
    for i in (0..snap.nodes.len()).rev() {
        let (parent, bounds, shown, look_in) = {
            let n = &snap.nodes[i];
            let own = fnv(
                fnv(n.look ^ 0xCBF2_9CE4_8422_2325, n.character as u64),
                (u64::from(n.kind) << 1 | u64::from(n.shown))
                    ^ (u64::from(n.frame.unwrap_or(0)) << 8),
            );
            (n.parent, n.bounds, n.shown, own)
        };
        if let Some(p) = parent {
            let pn = &mut snap.nodes[p];
            if shown && let Some(b) = bounds {
                pn.bounds = Some(pn.bounds.map_or(b, |o| o.union(&b)));
            }
            // a hidden child counts by its flag only, so a highlight switched off still changes the look
            pn.look = fnv(pn.look.rotate_left(7), look_in);
        }
    }
}

/// Fault-guarded reads of the running game's memory.
#[cfg(target_arch = "x86")]
pub struct GameMem;

#[cfg(target_arch = "x86")]
static GAME_LABELS: std::sync::LazyLock<LabelCache> = std::sync::LazyLock::new(LabelCache::default);

#[cfg(target_arch = "x86")]
impl Mem for GameMem {
    fn u32(&self, addr: usize) -> Option<u32> {
        if !crate::levelfix::ptr::in_user_range(addr, 4) {
            return None;
        }
        crate::levelfix::seh::read_u32(addr)
    }
    fn label_cache(&self) -> Option<&LabelCache> {
        Some(&GAME_LABELS)
    }
}

/// A frame label that marks focus: `selected`, `active`, `over`, `focus`... and anything highlighted
/// (`checkedHilite`); not their opposites (`unselected`, `inactive`, `off`).
#[must_use]
pub fn is_focus_label(label: &str) -> bool {
    let l = label.to_ascii_lowercase();
    if l.contains("hilite")
        || l.contains("highlight")
        || l.contains("focus")
        || l.contains("rollover")
    {
        return true;
    }
    if l.starts_with("un")
        || l.starts_with("de")
        || l.starts_with("in")
        || l.contains("off")
        || l.contains("disabled")
    {
        return false;
    }
    // a long word may lead a state's name (`activeChecked`, `selectedOn`); a short one stands alone
    ["selected", "active", "hover"]
        .iter()
        .any(|w| l.starts_with(w))
        || ["select", "sel", "on", "over", "hi"]
            .iter()
            .any(|w| l == *w || l.starts_with(&format!("{w}_")) || l.ends_with(&format!("_{w}")))
        || l.ends_with("_active")
        || l.ends_with("_selected")
}

#[cfg(test)]
pub mod fake {
    //! A fake memory with a builder for display trees, for the tests here and in `menu_mouse`.
    use super::{KIND_MOVIE, KIND_SHAPE, KIND_SPRITE, Mem, Rect};
    use std::collections::HashMap;

    #[derive(Default)]
    pub struct FakeMem {
        pub words: HashMap<usize, u32>,
        next: usize,
    }

    impl Mem for FakeMem {
        fn u32(&self, addr: usize) -> Option<u32> {
            self.words.get(&addr).copied()
        }
    }

    impl FakeMem {
        pub fn new() -> Self {
            Self {
                words: HashMap::new(),
                next: 0x0010_0000,
            }
        }
        fn alloc(&mut self, size: usize) -> usize {
            let a = self.next;
            self.next += (size + 0xF) & !0xF;
            for k in (0..size).step_by(4) {
                self.words.insert(a + k, 0);
            }
            a
        }
        pub fn put(&mut self, a: usize, v: u32) {
            self.words.insert(a, v);
        }
        pub fn putf(&mut self, a: usize, v: f32) {
            self.words.insert(a, v.to_bits());
        }
        /// A character: `kind`, and for shapes a box.
        pub fn character(&mut self, kind: u32, bx: Option<Rect>) -> usize {
            let c = self.alloc(0x20);
            self.put(c, kind);
            if let Some(r) = bx {
                self.putf(c + 8, r.x0);
                self.putf(c + 12, r.y0);
                self.putf(c + 16, r.x1);
                self.putf(c + 20, r.y1);
            }
            c
        }
        /// A display item of `character`, at (`tx`, `ty`), under `parent` (appended to its children).
        pub fn item(
            &mut self,
            name: &str,
            character: usize,
            parent: Option<usize>,
            tx: f32,
            ty: f32,
            visible: bool,
        ) -> usize {
            let item = self.alloc(0x24);
            let ci = self.alloc(0x64);
            let ri = self.alloc(0x1C);
            let mat = self.alloc(0x18);
            let nb = self.alloc(8 + name.len() + 4);
            self.put(nb, (name.len() as u32) << 16);
            for (k, ch) in name.as_bytes().chunks(4).enumerate() {
                let mut w = [0u8; 4];
                w[..ch.len()].copy_from_slice(ch);
                self.put(nb + 8 + 4 * k, u32::from_le_bytes(w));
            }
            self.put(item + 0x08, nb as u32);
            self.put(item + 0x20, ci as u32);
            self.put(ci + 0x04, ri as u32);
            self.put(ri + 0x04, character as u32);
            self.put(ri + 0x08, mat as u32);
            self.put(ri + 0x18, u32::from(visible));
            let slot = ci
                + if self.words[&character] == KIND_MOVIE {
                    0x60
                } else {
                    0x58
                };
            self.put(ci + 0x20, slot as u32);
            for (k, v) in [1.0f32, 0.0, 0.0, 1.0, tx, ty].iter().enumerate() {
                self.putf(mat + 4 * k, *v);
            }
            if let Some(p) = parent {
                self.put(item + 0x1C, p as u32);
                let pc = self.words[&(p + 0x20)] as usize;
                let slot = self.words[&(pc + 0x20)] as usize;
                let first = self.words[&slot] as usize;
                if first == 0 {
                    self.put(slot, item as u32);
                } else {
                    let mut c = first;
                    while self.words[&(c + 0x18)] != 0 {
                        c = self.words[&(c + 0x18)] as usize;
                    }
                    self.put(c + 0x18, item as u32);
                    self.put(item + 0x14, c as u32);
                }
            }
            item
        }
        /// Set an item's visible flag.
        pub fn set_visible(&mut self, item: usize, on: bool) {
            let ci = self.words[&(item + 0x20)] as usize;
            let ri = self.words[&(ci + 4)] as usize;
            self.put(ri + 0x18, u32::from(on));
        }
        /// A sprite character and a shape character of size `w` x `h`.
        pub fn sprite(&mut self) -> usize {
            self.character(KIND_SPRITE, None)
        }
        pub fn shape(&mut self, w: f32, h: f32) -> usize {
            self.character(
                KIND_SHAPE,
                Some(Rect {
                    x0: 0.0,
                    y0: 0.0,
                    x1: w,
                    y1: h,
                }),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::FakeMem;
    use super::*;

    #[test]
    fn the_walk_reads_names_boxes_and_visibility_in_display_order() {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let sprite = m.sprite();
        let bar = m.shape(200.0, 30.0);
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let list = m.item("list", sprite, Some(root), 100.0, 50.0, true);
        let a = m.item("item0", sprite, Some(list), 0.0, 0.0, true);
        let b = m.item("item1", sprite, Some(list), 0.0, 40.0, true);
        m.item("bg", bar, Some(a), 0.0, 0.0, true);
        m.item("bg", bar, Some(b), 0.0, 0.0, true);
        let hidden = m.item("hidden", sprite, Some(root), 0.0, 0.0, false);
        m.item("bg", bar, Some(hidden), 0.0, 0.0, true);

        let s = snapshot_from(&m, root, 0).unwrap();
        let names: Vec<&str> = s.nodes.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(
            names,
            ["root", "list", "item0", "bg", "item1", "bg", "hidden", "bg"]
        );
        let i1 = names.iter().position(|n| *n == "item1").unwrap();
        assert_eq!(
            s.nodes[i1].bounds,
            Some(Rect {
                x0: 100.0,
                y0: 90.0,
                x1: 300.0,
                y1: 120.0
            })
        );
        assert_eq!(s.path(i1), "root.list.item1");
        let h = names.iter().position(|n| *n == "hidden").unwrap();
        assert!(!s.nodes[h].shown && s.nodes[h].bounds.is_none());
        assert!(
            !s.nodes[h + 1].shown,
            "a child of a hidden clip is not shown"
        );
        // the list's box is the union of its shown items, the hidden clip's adds nothing to the root
        assert_eq!(s.nodes[0].bounds, s.nodes[1].bounds);
    }

    #[test]
    fn a_highlight_switched_on_changes_the_item_s_look_only() {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let sprite = m.sprite();
        let bar = m.shape(200.0, 30.0);
        let glow = m.shape(200.0, 30.0);
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let a = m.item("a", sprite, Some(root), 0.0, 0.0, true);
        let b = m.item("b", sprite, Some(root), 0.0, 40.0, true);
        m.item("bg", bar, Some(a), 0.0, 0.0, true);
        m.item("bg", bar, Some(b), 0.0, 0.0, true);
        let ga = m.item("hl", glow, Some(a), 0.0, 0.0, false);
        m.item("hl", glow, Some(b), 0.0, 0.0, false);
        let s0 = snapshot_from(&m, root, 0).unwrap();
        assert_eq!(s0.nodes[1].look, s0.nodes[4].look);
        m.set_visible(ga, true);
        let s1 = snapshot_from(&m, root, 0).unwrap();
        assert_ne!(s1.nodes[1].look, s1.nodes[4].look);
        assert_eq!(s1.nodes[4].look, s0.nodes[4].look);
    }

    #[test]
    fn a_cycle_or_a_foreign_link_ends_a_child_list() {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let sprite = m.sprite();
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let a = m.item("a", sprite, Some(root), 0.0, 0.0, true);
        let b = m.item("b", sprite, Some(root), 0.0, 0.0, true);
        m.put(b + 0x18, a as u32); // b -> a: a cycle
        let s = snapshot_from(&m, root, 0).unwrap();
        assert_eq!(s.nodes.len(), 3);
        assert!(snapshot_from(&m, 0x10, 0).unwrap().nodes.is_empty());
    }

    #[test]
    fn transforms_compose_parent_then_child() {
        let p: Mat = [2.0, 0.0, 0.0, 2.0, 10.0, 20.0];
        let l: Mat = [1.0, 0.0, 0.0, 1.0, 5.0, 5.0];
        let w = mul(&p, &l);
        assert_eq!(w, [2.0, 0.0, 0.0, 2.0, 20.0, 30.0]);
        let r = transform(
            &w,
            &Rect {
                x0: 0.0,
                y0: 0.0,
                x1: 1.0,
                y1: 1.0,
            },
        );
        assert_eq!(
            r,
            Rect {
                x0: 20.0,
                y0: 30.0,
                x1: 22.0,
                y1: 32.0
            }
        );
    }
}
