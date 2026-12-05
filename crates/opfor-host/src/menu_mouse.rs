//! MENU-06: a real mouse pointer in the console-ported menus (BFBC1, BF1943).
//!
//! ## The method, and why
//!
//! The console movies are key-driven: none of them has a mouse handler (no `onRollOver`, `onPress`, `onRelease`,
//! `onMouseMove`, `Mouse.addListener`; checked over main_nav, main_root, main_popups, menu_common, common_screens,
//! settings and collectibles of both eras). Each page keeps its own focus (`curSel`, `menuItems`, page-local
//! `selectItem` / `up` / `down` / `dpadleft` ...) and its own highlight (`gotoAndStop("selected")`, a highlight
//! clip switched on), with the navigation sound inside its `up` / `down`. So the pointer works through the movie's own
//! navigation, host-side, with no movie bytes:
//!
//! 1. each UI frame, while the mouse is the active device in a console menu, the host reads the live display tree
//!    ([`crate::apt_tree`]): every item's box on screen and its look (what its timeline shows now);
//! 2. a menu is a set of sibling clips drawn from one template ([`groups`]); the one whose look differs from the
//!    rest is the focused item ([`focus_of`]), the selected / unselected frames of the movie's own highlight;
//! 3. hovering an item steps the movie's focus to it with the pad's own D-pad events (`UIManager::SendAptInput`,
//!    `0x00F82020`), one step at a time, re-read after each, so lists that skip disabled items, wrap, scroll or are
//!    grids (the awards grid) land on the item under the pointer with the movie's own highlight and sound;
//! 4. a click on the focused item is the pad's A; on an option's arrows, Left / Right; on a slider, Left / Right
//!    until the knob is under the pointer (a drag keeps following it); the wheel is Up / Down; a right click is B.
//!
//! The rejected alternative, a Frame-0 ActionScript hit-test injected at port time (opfor-apt `mouse_hittest`),
//! changes every movie, must be re-checked by `aptcheck` on each port, and reaches only `_root`'s direct lists; the
//! host reading works on any page the movies build, including the popups and the in-game menus, and needs no port.
//!
//! What it cannot do: an item that is not one of a set of sibling clips from one template (a lone button) has no
//! focus to move; a click there, with no menu on screen, is the pad's A (the Start screen, one-button dialogs).

#![allow(dead_code)]

use std::collections::HashMap;

use crate::apt_tree::{KIND_SPRITE, Rect, STAGE_H, STAGE_W, Snapshot};
use crate::console_input::{
    APT_PAD_A, APT_PAD_DOWN, APT_PAD_LEFT, APT_PAD_RIGHT, APT_PAD_UP,
};

/// A set of sibling clips from one template: a list, a row of tabs, a grid, a dialog's buttons.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub parent: usize,
    pub character: usize,
    /// Node indices, in display order.
    pub items: Vec<usize>,
}

/// The smallest and largest item a menu can have (stage pixels).
const MIN_W: f32 = 12.0;
const MIN_H: f32 = 8.0;
const MAX_AREA: f32 = STAGE_W * STAGE_H * 0.45;

fn item_box(s: &Snapshot, i: usize) -> Option<Rect> {
    let n = &s.nodes[i];
    let b = n.bounds?;
    (n.shown && n.kind == KIND_SPRITE && b.w() >= MIN_W && b.h() >= MIN_H && b.area() <= MAX_AREA)
        .then_some(b)
}

fn overlap(a: &Rect, b: &Rect) -> f32 {
    let w = (a.x1.min(b.x1) - a.x0.max(b.x0)).max(0.0);
    let h = (a.y1.min(b.y1) - a.y0.max(b.y0)).max(0.0);
    w * h
}

/// The menus on screen: under one parent, two or more shown sprites from one character that sit apart (stacked
/// copies are pages or layers, not items).
#[must_use]
pub fn groups(s: &Snapshot) -> Vec<Group> {
    let mut by_parent: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, n) in s.nodes.iter().enumerate() {
        let Some(p) = n.parent else { continue };
        if n.character == 0 || item_box(s, i).is_none() {
            continue;
        }
        by_parent.entry((p, n.character)).or_default().push(i);
    }
    let mut out: Vec<Group> = by_parent
        .into_iter()
        .filter(|(_, items)| items.len() >= 2)
        .filter(|(_, items)| {
            // apart: no two items share more than half of the smaller one
            items.iter().enumerate().all(|(k, &a)| {
                items.iter().skip(k + 1).all(|&b| {
                    let (ra, rb) = (item_box(s, a).unwrap(), item_box(s, b).unwrap());
                    overlap(&ra, &rb) <= 0.5 * ra.area().min(rb.area())
                })
            })
        })
        .map(|((parent, character), items)| Group {
            parent,
            character,
            items,
        })
        .collect();
    out.sort_by_key(|g| g.items[0]);
    out
}

/// What the planner has learned of each template's focused look (from menus of three or more items, where the
/// focused one is the odd one out), for the two-item menus.
#[derive(Debug, Default, Clone)]
pub struct Looks {
    focused: HashMap<usize, Vec<u64>>,
    plain: HashMap<usize, Vec<u64>>,
}

impl Looks {
    fn note(map: &mut HashMap<usize, Vec<u64>>, ch: usize, look: u64) {
        let v = map.entry(ch).or_default();
        if !v.contains(&look) {
            if v.len() >= 8 {
                v.remove(0);
            }
            v.push(look);
        }
    }
}

/// The position of the one value that differs from all the others, which agree (three or more values).
fn odd_one_out<T: PartialEq + Copy>(vals: &[T]) -> Option<usize> {
    if vals.len() < 3 {
        return None;
    }
    let first_other = |k: usize| vals.iter().enumerate().find(|(j, _)| *j != k).map(|(_, v)| *v);
    (0..vals.len()).find(|&k| {
        let Some(common) = first_other(k) else {
            return false;
        };
        vals[k] != common && vals.iter().enumerate().all(|(j, v)| j == k || *v == common)
    })
}

/// A frame label that names a focused state (`selected`, `on`, `over`, `focus`, `active`, `highlight` ...; never
/// `unselected`, `off`, `inactive`).
#[must_use]
pub fn is_focus_label(label: &str) -> bool {
    let l = label.to_ascii_lowercase();
    if l.starts_with("un") || l.starts_with("de") || l.starts_with("in") || l.contains("off") || l.contains("disabled") {
        return false;
    }
    [
        "selected", "select", "sel", "on", "over", "rollover", "focus", "focused", "active", "hilite", "highlight",
        "highlighted", "hover", "hi",
    ]
    .iter()
    .any(|w| l == *w || l.starts_with(&format!("{w}_")) || l.ends_with(&format!("_{w}")))
}

/// Each item's state over the parts all the items have (a part by its instance name, else its character, along
/// its path from the item): a highlight clip switched on, a clip on another frame. Parts only some items have
/// (an item's own label, arrows, a slider) do not count.
fn common_looks(s: &Snapshot, g: &Group) -> Option<Vec<u64>> {
    let maps: Vec<HashMap<String, (bool, u32)>> = g
        .items
        .iter()
        .map(|&i| {
            let d0 = s.nodes[i].depth;
            let mut path: Vec<String> = Vec::new();
            let mut m = HashMap::new();
            for d in s.descendants(i) {
                let n = &s.nodes[d];
                path.truncate((n.depth - d0 - 1) as usize);
                path.push(if n.name.is_empty() {
                    format!("#{:x}", n.character)
                } else {
                    n.name.clone()
                });
                m.insert(path.join("/"), (n.shown, n.frame.unwrap_or(0)));
            }
            m
        })
        .collect();
    let mut keys: Vec<&String> = maps[0].keys().filter(|k| maps.iter().all(|m| m.contains_key(*k))).collect();
    if keys.is_empty() {
        return None;
    }
    keys.sort();
    Some(
        maps.iter()
            .map(|m| {
                keys.iter().fold(0xCBF2_9CE4_8422_2325u64, |h, k| {
                    let (shown, frame) = m[*k];
                    (h ^ (u64::from(shown) | u64::from(frame) << 1)).wrapping_mul(0x0100_0000_01B3).rotate_left(5)
                })
            })
            .collect(),
    )
}

/// The focused item of a menu (its position in `g.items`), by the movie's own highlight, first that applies:
///
/// 1. the item whose timeline sits on a focus label (`gotoAndStop("selected")`) while no other's does;
/// 2. the one item on a different frame from all the others;
/// 3. the one item whose shared parts differ (a highlight clip switched on in it alone);
/// 4. the one item whose whole look differs;
/// 5. a selector clip drawn over one item ([`highlight_over`]);
/// 6. in a two-item menu, a look learned as focused for that template in a larger menu.
#[must_use]
pub fn focus_of(s: &Snapshot, g: &Group, looks: &mut Looks) -> Option<usize> {
    let labels: Vec<bool> = g
        .items
        .iter()
        .map(|&i| s.nodes[i].label.as_deref().is_some_and(is_focus_label))
        .collect();
    if labels.iter().filter(|l| **l).count() == 1 && g.items.iter().all(|&i| s.nodes[i].label.is_some()) {
        return labels.iter().position(|l| *l);
    }
    let frames: Vec<Option<u32>> = g.items.iter().map(|&i| s.nodes[i].frame).collect();
    if frames.iter().all(Option::is_some)
        && let Some(k) = odd_one_out(&frames)
    {
        return Some(k);
    }
    let ls: Vec<u64> = g.items.iter().map(|&i| s.nodes[i].look).collect();
    let common = common_looks(s, g);
    let pick = common
        .as_deref()
        .and_then(odd_one_out)
        .or_else(|| odd_one_out(&ls));
    if let Some(k) = pick {
        if let Some(c) = &common {
            Looks::note(&mut looks.focused, g.character, c[k]);
            if let Some(o) = (0..c.len()).find(|&j| j != k) {
                Looks::note(&mut looks.plain, g.character, c[o]);
            }
        }
        return Some(k);
    }
    let same = |v: &[u64]| v.iter().all(|l| *l == v[0]);
    if same(&ls) || common.as_deref().is_some_and(same) {
        if let Some(k) = highlight_over(s, g) {
            return Some(k);
        }
    }
    if g.items.len() == 2
        && let Some(c) = &common
        && c[0] != c[1]
    {
        let f = looks.focused.get(&g.character);
        let p = looks.plain.get(&g.character);
        for k in 0..2 {
            let o = 1 - k;
            if f.is_some_and(|v| v.contains(&c[k])) || p.is_some_and(|v| v.contains(&c[o])) {
                return Some(k);
            }
        }
    }
    None
}

/// A menu whose items all look alike, with one highlight clip drawn over the focused item (a selector bar that
/// moves): the item that a shown clip outside the items covers mostly, while it covers no other item much.
fn highlight_over(s: &Snapshot, g: &Group) -> Option<usize> {
    let boxes: Vec<Rect> = g.items.iter().map(|&i| item_box(s, i)).collect::<Option<_>>()?;
    let scope = s.nodes[g.parent].parent.unwrap_or(g.parent);
    let mut found: Option<usize> = None;
    for d in s.descendants(scope) {
        if g.items.contains(&d) || g.items.iter().any(|&i| s.descendants(i).contains(&d)) {
            continue;
        }
        let n = &s.nodes[d];
        if !n.shown || n.kind != KIND_SPRITE {
            continue;
        }
        let Some(b) = n.bounds else { continue };
        let covers: Vec<f32> = boxes.iter().map(|r| overlap(&b, r) / r.area().max(1.0)).collect();
        let strong: Vec<usize> = (0..covers.len()).filter(|&k| covers[k] >= 0.6).collect();
        if strong.len() == 1 && covers.iter().filter(|c| **c >= 0.2).count() == 1 && b.area() <= boxes[strong[0]].area() * 2.5 {
            if found.is_some_and(|f| f != strong[0]) {
                return None;
            }
            found = Some(strong[0]);
        }
    }
    found
}

/// The item under the pointer: the smallest item box of any menu with a focus that holds it (a set of clips with
/// no focus is decoration). `(group, position)`.
#[must_use]
pub fn hit(s: &Snapshot, gs: &[Group], foci: &[Option<usize>], x: f32, y: f32) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize, f32)> = None;
    for (gi, g) in gs.iter().enumerate() {
        if foci.get(gi).copied().flatten().is_none() {
            continue;
        }
        for (k, &i) in g.items.iter().enumerate() {
            let Some(b) = item_box(s, i) else { continue };
            if b.contains(x, y) && best.is_none_or(|(_, _, a)| b.area() < a) {
                best = Some((gi, k, b.area()));
            }
        }
    }
    best.map(|(g, k, _)| (g, k))
}

/// The D-pad step from the focused item's box toward the target's: the dominant axis first (grids then take
/// rows and columns in turn).
#[must_use]
pub fn step_toward(from: &Rect, to: &Rect) -> u32 {
    let dx = to.cx() - from.cx();
    let dy = to.cy() - from.cy();
    if dy.abs() >= dx.abs() * 0.6 && dy.abs() > 1.0 {
        if dy < 0.0 { APT_PAD_UP } else { APT_PAD_DOWN }
    } else if dx < 0.0 {
        APT_PAD_LEFT
    } else {
        APT_PAD_RIGHT
    }
}

/// A control inside the focused item, by its instance name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    /// An option cycler's left / right arrow.
    Arrow(u32),
    /// A slider: its track, and its knob when it has one.
    Slider { track: Rect, knob: Option<Rect> },
}

fn name_has(name: &str, keys: &[&str]) -> bool {
    let l = name.to_ascii_lowercase();
    keys.iter().any(|k| l.contains(k))
}

/// The control of the focused item `item` under the pointer, if any.
#[must_use]
pub fn part_at(s: &Snapshot, item: usize, x: f32, y: f32) -> Option<Part> {
    let mut slider: Option<(usize, Rect)> = None;
    for d in s.descendants(item) {
        let n = &s.nodes[d];
        let Some(b) = n.bounds.filter(|_| n.shown) else {
            continue;
        };
        if b.contains(x, y) {
            if name_has(&n.name, &["leftarr", "arrowl", "arrow_l", "arrl", "left_arrow", "prev"]) {
                return Some(Part::Arrow(APT_PAD_LEFT));
            }
            if name_has(&n.name, &["rightarr", "arrowr", "arrow_r", "arrr", "right_arrow", "next"]) {
                return Some(Part::Arrow(APT_PAD_RIGHT));
            }
        }
        if slider.is_none() && name_has(&n.name, &["slider", "sliderbar", "track"]) {
            slider = Some((d, b));
        }
    }
    let (sd, track) = slider?;
    if !(track.contains(x, y) || (y >= track.y0 - 12.0 && y <= track.y1 + 12.0 && x >= track.x0 - 12.0 && x <= track.x1 + 12.0)) {
        return None;
    }
    let knob = s
        .descendants(sd)
        .into_iter()
        .filter(|&d| s.nodes[d].shown)
        .filter_map(|d| {
            let n = &s.nodes[d];
            let b = n.bounds?;
            name_has(&n.name, &["knob", "handle", "thumb", "marker", "pointer", "nub", "grip"]).then_some(b)
        })
        .next();
    Some(Part::Slider { track, knob })
}

/// The pointer's input for one UI frame, in stage coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pointer {
    pub x: f32,
    pub y: f32,
    /// It moved since the last frame.
    pub moved: bool,
    /// Left button pressed / released since the last frame, and held now.
    pub pressed: bool,
    pub released: bool,
    pub held: bool,
}

/// One input for the movie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Out {
    /// A press and release of a pad code.
    Tap(u32),
}

/// A focus walk in progress.
#[derive(Debug, Clone, PartialEq)]
struct Walk {
    /// The target item's address, its menu's parent and character (stable while the page is up).
    target: usize,
    parent_addr: usize,
    character: usize,
    steps: u32,
    /// Frames since the last step, and the focus seen when it was sent.
    wait: u32,
    focus_at_step: Option<usize>,
    stalls: u32,
    /// Activate (A) once the focus is there (a click on an item not yet focused).
    then_activate: bool,
}

/// Frames to let the movie take a step before reading again, and the most to wait.
const SETTLE_FRAMES: u32 = 2;
const STEP_TIMEOUT: u32 = 8;
const MAX_STALLS: u32 = 2;

/// The pointer's state across frames.
#[derive(Debug, Default)]
pub struct Planner {
    pub looks: Looks,
    walk: Option<Walk>,
    /// An item the focus could not reach (until the pointer leaves it).
    unreachable: Option<usize>,
    /// The slider being dragged (its focused item's address).
    dragging: Option<usize>,
    slider_wait: u32,
    last_hover: Option<usize>,
}

/// What the planner saw (for the log and the tests).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    pub menus: usize,
    pub hovered: Option<String>,
    pub focused: Option<String>,
}

impl Planner {
    /// One UI frame: the snapshot and the pointer in, the pad events to send out.
    pub fn frame(&mut self, s: &Snapshot, p: Pointer) -> (Vec<Out>, Seen) {
        let gs = groups(s);
        let foci: Vec<Option<usize>> = gs.iter().map(|g| focus_of(s, g, &mut self.looks)).collect();
        let hovered = hit(s, &gs, &foci, p.x, p.y);
        let mut seen = Seen {
            menus: gs.len(),
            hovered: hovered.map(|(g, k)| s.path(gs[g].items[k])),
            focused: None,
        };
        let mut out = Vec::new();

        let hover_addr = hovered.map(|(g, k)| s.nodes[gs[g].items[k]].addr);
        if hover_addr != self.last_hover {
            self.last_hover = hover_addr;
            if self.unreachable.is_some() && self.unreachable != hover_addr {
                self.unreachable = None;
            }
        }

        // a drag on a slider follows the pointer while the button is held
        if let Some(item_addr) = self.dragging {
            if !p.held || p.released {
                self.dragging = None;
            } else if let Some(i) = s.nodes.iter().position(|n| n.addr == item_addr) {
                self.slider_wait = self.slider_wait.saturating_sub(1);
                if self.slider_wait == 0
                    && let Some(Part::Slider { track, knob }) = part_at(s, i, p.x, p.y)
                        .or_else(|| slider_of(s, i))
                    && let Some(code) = slider_step(&track, knob.as_ref(), p.x)
                {
                    out.push(Out::Tap(code));
                    self.slider_wait = SETTLE_FRAMES;
                }
                return (out, seen);
            } else {
                self.dragging = None;
            }
        }

        // the walk toward the hovered (or clicked) item
        if let Some((g, k)) = hovered {
            let target = s.nodes[gs[g].items[k]].addr;
            let then_activate = p.pressed;
            match foci[g] {
                Some(f) if f == k => {
                    seen.focused = seen.hovered.clone();
                    let was_walking = self.walk.take();
                    if p.pressed || was_walking.is_some_and(|w| w.then_activate && w.target == target) {
                        let item = gs[g].items[k];
                        match part_at(s, item, p.x, p.y) {
                            Some(Part::Arrow(code)) if p.pressed => out.push(Out::Tap(code)),
                            Some(Part::Slider { track, knob }) if p.pressed => {
                                if let Some(code) = slider_step(&track, knob.as_ref(), p.x) {
                                    out.push(Out::Tap(code));
                                }
                                self.dragging = Some(target);
                                self.slider_wait = SETTLE_FRAMES;
                            }
                            _ => out.push(Out::Tap(APT_PAD_A)),
                        }
                    }
                }
                Some(f) if self.unreachable != Some(target) => {
                    let fi = gs[g].items[f];
                    let (Some(fb), Some(tb)) = (item_box(s, fi), item_box(s, gs[g].items[k])) else {
                        return (out, seen);
                    };
                    // the focus follows the pointer only when the pointer moves (or clicks): keys and the pad move
                    // it away from a pointer that stays still
                    if !p.moved && !p.pressed && self.walk.as_ref().is_none_or(|w| w.target != target) {
                        return (out, seen);
                    }
                    let walk = match self.walk.take() {
                        Some(mut w) if w.target == target => {
                            w.then_activate |= then_activate;
                            w
                        }
                        _ => Walk {
                            target,
                            parent_addr: s.nodes[gs[g].parent].addr,
                            character: gs[g].character,
                            steps: 0,
                            wait: STEP_TIMEOUT,
                            focus_at_step: None,
                            stalls: 0,
                            then_activate,
                        },
                    };
                    let mut w = walk;
                    w.wait += 1;
                    let moved_since = w.focus_at_step != Some(f);
                    if w.wait >= STEP_TIMEOUT || (moved_since && w.wait >= SETTLE_FRAMES) {
                        if !moved_since && w.focus_at_step.is_some() {
                            w.stalls += 1;
                        }
                        let limit = gs[g].items.len() as u32 * 2 + 2;
                        if w.stalls > MAX_STALLS || w.steps >= limit {
                            self.unreachable = Some(target);
                            return (out, seen);
                        }
                        out.push(Out::Tap(step_toward(&fb, &tb)));
                        w.steps += 1;
                        w.wait = 0;
                        w.focus_at_step = Some(f);
                    }
                    self.walk = Some(w);
                }
                _ => {
                    self.walk = None;
                }
            }
            return (out, seen);
        }

        // a walk in progress keeps going for a click until it lands, even if the pointer left the menu
        self.walk = None;
        if p.pressed && foci.iter().all(Option::is_none) {
            // no menu with a focus on screen: the Start screen, a one-button dialog
            out.push(Out::Tap(APT_PAD_A));
        }
        (out, seen)
    }
}

/// The slider part of item `i` (when the pointer is off its track during a drag).
fn slider_of(s: &Snapshot, i: usize) -> Option<Part> {
    for d in s.descendants(i) {
        let n = &s.nodes[d];
        if n.shown && name_has(&n.name, &["slider", "sliderbar", "track"]) {
            let b = n.bounds?;
            return part_at(s, i, b.cx(), b.cy());
        }
    }
    None
}

/// Left / Right toward `x` on a slider: by its knob when it has one (within half a step's tolerance), else by the
/// side of the track's middle the pointer is on.
#[must_use]
pub fn slider_step(track: &Rect, knob: Option<&Rect>, x: f32) -> Option<u32> {
    let x = x.clamp(track.x0, track.x1);
    let at = knob.map_or(track.cx(), Rect::cx);
    let tol = knob.map_or(track.w() * 0.1, |k| (k.w() * 0.5).max(4.0));
    if x < at - tol {
        Some(APT_PAD_LEFT)
    } else if x > at + tol {
        Some(APT_PAD_RIGHT)
    } else {
        None
    }
}

/// Client pixels to stage coordinates (the menus are stretched over the client area).
#[must_use]
pub fn to_stage(x: i32, y: i32, cw: i32, ch: i32) -> (f32, f32) {
    let cw = cw.max(1) as f32;
    let ch = ch.max(1) as f32;
    (x as f32 * STAGE_W / cw, y as f32 * STAGE_H / ch)
}

// --- The live side: the window's mouse, the UI frame -------------------------------------------------------------

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

static MX: AtomicI32 = AtomicI32::new(-1);
static MY: AtomicI32 = AtomicI32::new(-1);
static CW: AtomicI32 = AtomicI32::new(1280);
static CH: AtomicI32 = AtomicI32::new(720);
static MOVES: AtomicU32 = AtomicU32::new(0);
static DOWNS: AtomicU32 = AtomicU32::new(0);
static UPS: AtomicU32 = AtomicU32::new(0);
static HELD: AtomicBool = AtomicBool::new(false);
static PROBE: AtomicBool = AtomicBool::new(false);

struct Live {
    planner: Planner,
    moves: u32,
    downs: u32,
    ups: u32,
    last_dump: u64,
    frames: u64,
    last_seen: Seen,
}

static LIVE: Mutex<Option<Live>> = Mutex::new(None);

/// `[dev] menu_tree_probe = true`: log the display tree when the page changes (MENU-06's layout check).
pub fn set_probe(on: bool) {
    PROBE.store(on, Ordering::Relaxed);
}

/// The window procedure's mouse messages (any thread, never blocks): the position in client pixels with the
/// client size, and the left button's edges. Returns whether the message is the pointer's in a console menu, so
/// the caller does not also send it as a pad button.
pub fn note_mouse(msg: u32, lparam: isize, client_w: i32, client_h: i32) {
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    let x = (lparam & 0xFFFF) as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
    match msg {
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
            MX.store(x, Ordering::Relaxed);
            MY.store(y, Ordering::Relaxed);
            CW.store(client_w.max(1), Ordering::Relaxed);
            CH.store(client_h.max(1), Ordering::Relaxed);
        }
        _ => return,
    }
    match msg {
        WM_MOUSEMOVE => {
            MOVES.fetch_add(1, Ordering::AcqRel);
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            HELD.store(true, Ordering::Release);
            DOWNS.fetch_add(1, Ordering::AcqRel);
        }
        _ => {
            HELD.store(false, Ordering::Release);
            UPS.fetch_add(1, Ordering::AcqRel);
        }
    }
}

/// One UI frame (the UI manager's flag update, the game's main thread): in a console era's menu with the mouse
/// in use, read the tree and send the planner's pad events.
#[cfg(target_arch = "x86")]
pub fn on_ui_frame(mode: opfor_vfs::ModeId, in_menu: bool, mouse_active: bool) {
    use opfor_vfs::ModeId;
    let Ok(mut g) = LIVE.lock() else { return };
    let live = g.get_or_insert_with(|| Live {
        planner: Planner::default(),
        moves: MOVES.load(Ordering::Acquire),
        downs: DOWNS.load(Ordering::Acquire),
        ups: UPS.load(Ordering::Acquire),
        last_dump: 0,
        frames: 0,
        last_seen: Seen::default(),
    });
    live.frames += 1;
    let (moves, downs, ups) = (
        MOVES.load(Ordering::Acquire),
        DOWNS.load(Ordering::Acquire),
        UPS.load(Ordering::Acquire),
    );
    let p_moved = moves != live.moves;
    let pressed = downs != live.downs;
    let released = ups != live.ups;
    live.moves = moves;
    live.downs = downs;
    live.ups = ups;
    if !in_menu || !mouse_active || !matches!(mode, ModeId::Bfbc1 | ModeId::Bf1943) {
        live.planner.walk = None;
        live.planner.dragging = None;
        return;
    }
    let probe = PROBE.load(Ordering::Relaxed);
    let Some(snap) = crate::apt_tree::snapshot(&crate::apt_tree::GameMem, if probe { 40 } else { 0 }) else {
        return;
    };
    let (x, y) = to_stage(
        MX.load(Ordering::Relaxed),
        MY.load(Ordering::Relaxed),
        CW.load(Ordering::Relaxed),
        CH.load(Ordering::Relaxed),
    );
    let pointer = Pointer {
        x,
        y,
        moved: p_moved,
        pressed,
        released,
        held: HELD.load(Ordering::Acquire),
    };
    let (outs, seen) = live.planner.frame(&snap, pointer);
    for o in &outs {
        let Out::Tap(code) = *o;
        let _ = crate::console_input::send_edge(mode, crate::console_input::AptPadEvent::new(code, true));
        let _ = crate::console_input::send_edge(mode, crate::console_input::AptPadEvent::new(code, false));
    }
    if seen != live.last_seen || !outs.is_empty() || pressed {
        crate::log_line(&format!(
            "menu06: menus={} hover={} focus={} at ({x:.0},{y:.0}){}{}",
            seen.menus,
            seen.hovered.as_deref().unwrap_or("-"),
            seen.focused.as_deref().unwrap_or("-"),
            if pressed { " click" } else { "" },
            if outs.is_empty() {
                String::new()
            } else {
                format!(" -> {:?}", outs.iter().map(|Out::Tap(c)| format!("{c:#X}")).collect::<Vec<_>>())
            }
        ));
        live.last_seen = seen;
    }
    if probe && (pressed || live.frames >= live.last_dump + 300) {
        live.last_dump = live.frames;
        dump(&snap, &live.planner);
    }
}

#[cfg(not(target_arch = "x86"))]
pub fn on_ui_frame(_mode: opfor_vfs::ModeId, _in_menu: bool, _mouse_active: bool) {}

/// The MENU-06 probe: the shown sprites of the tree with their boxes, looks, groups and the first character-instance
/// words, to `user/logs/menu06_tree.log`.
fn dump(s: &Snapshot, planner: &Planner) {
    use std::fmt::Write as _;
    let mut looks = planner.looks.clone();
    let gs = groups(s);
    let mut t = String::new();
    let _ = writeln!(t, "=== menu06 tree: {} nodes, {} menus", s.nodes.len(), gs.len());
    for g in &gs {
        let f = focus_of(s, g, &mut looks);
        let _ = writeln!(
            t,
            "menu {} char={:#X} items={} focus={:?}",
            s.path(g.parent),
            g.character,
            g.items.len(),
            f
        );
    }
    for (i, n) in s.nodes.iter().enumerate() {
        if !n.shown || n.kind == 1 {
            continue;
        }
        let b = n.bounds.map_or(String::from("-"), |b| {
            format!("{:.0},{:.0},{:.0},{:.0}", b.x0, b.y0, b.x1, b.y1)
        });
        let words: Vec<String> = n.probe.iter().map(|w| format!("{w:08X}")).collect();
        let _ = writeln!(
            t,
            "{:>4} {}{} k={} ch={:#X} box={} look={:016X} ci=[{}]",
            i,
            "  ".repeat(n.depth as usize),
            if n.name.is_empty() { "?" } else { &n.name },
            n.kind,
            n.character,
            b,
            n.look,
            words.join(" ")
        );
    }
    if let Some(root) = crate::dx_overlay::opfor_root() {
        let p = root.join("user").join("logs").join("menu06_tree.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            use std::io::Write as _;
            let _ = f.write_all(t.as_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apt_tree::fake::FakeMem;
    use crate::apt_tree::{KIND_MOVIE, snapshot_from};

    /// A page: a vertical list of `n` items (template `row`, 300 x 40, 50 apart, from (200, 100)), the item
    /// `focus` with its highlight shown; returns the memory, the root, and the highlight clips.
    fn list(n: usize, focus: usize) -> (FakeMem, usize, Vec<usize>) {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let row = m.sprite();
        let bg = m.shape(300.0, 40.0);
        let glow = m.shape(300.0, 40.0);
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let page = m.sprite();
        let p = m.item("page", page, Some(root), 200.0, 100.0, true);
        let mut hls = Vec::new();
        for k in 0..n {
            let it = m.item(&format!("b{k}"), row, Some(p), 0.0, 50.0 * k as f32, true);
            m.item("bg", bg, Some(it), 0.0, 0.0, true);
            hls.push(m.item("hl", glow, Some(it), 0.0, 0.0, k == focus));
        }
        (m, root, hls)
    }

    fn at(k: usize) -> (f32, f32) {
        (350.0, 120.0 + 50.0 * k as f32)
    }

    #[test]
    fn a_list_s_items_and_its_focus_are_found() {
        let (m, root, _) = list(5, 2);
        let s = snapshot_from(&m, root, 0).unwrap();
        let gs = groups(&s);
        assert_eq!(gs.len(), 1);
        assert_eq!(gs[0].items.len(), 5);
        let mut looks = Looks::default();
        assert_eq!(focus_of(&s, &gs[0], &mut looks), Some(2));
        let (x, y) = at(4);
        assert_eq!(hit(&s, &gs, &[Some(2)], x, y), Some((0, 4)));
        assert_eq!(hit(&s, &gs, &[Some(2)], 10.0, 10.0), None);
        assert_eq!(hit(&s, &gs, &[None], x, y), None, "a set with no focus is decoration");
    }

    #[test]
    fn frame_labels_and_frames_mark_the_focus() {
        assert!(is_focus_label("selected") && is_focus_label("Over") && is_focus_label("on"));
        assert!(!is_focus_label("unselected") && !is_focus_label("off") && !is_focus_label("inactive"));
        assert!(!is_focus_label("start") && !is_focus_label("idle"));
        let (m, root, _) = list(3, 0);
        let mut s = snapshot_from(&m, root, 0).unwrap();
        let g = groups(&s)[0].clone();
        for &i in &g.items {
            for d in s.descendants(i) {
                s.nodes[d].shown = true;
            }
        }
        // every item's highlight looks alike, the timelines say which is focused
        for (k, &i) in g.items.iter().enumerate() {
            let n = &mut s.nodes[i];
            n.frame = Some(if k == 1 { 4 } else { 2 });
            n.label = Some(if k == 1 { "selected" } else { "unselected" }.to_string());
        }
        assert_eq!(focus_of(&s, &g, &mut Looks::default()), Some(1));
        for &i in &g.items {
            s.nodes[i].label = None;
        }
        assert_eq!(focus_of(&s, &g, &mut Looks::default()), Some(1), "the odd frame");
        assert_eq!(odd_one_out(&[1, 1, 1]), None);
        assert_eq!(odd_one_out(&[1, 2]), None);
        assert_eq!(odd_one_out(&[1, 2, 3]), None);
        assert_eq!(odd_one_out(&[7, 7, 3, 7]), Some(2));
    }

    #[test]
    fn a_selector_bar_over_identical_items_marks_the_focus() {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let row = m.sprite();
        let bg = m.shape(300.0, 40.0);
        let bar = m.shape(310.0, 44.0);
        let selector = m.sprite();
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let page = m.sprite();
        let p = m.item("page", page, Some(root), 200.0, 100.0, true);
        for k in 0..4 {
            let it = m.item(&format!("b{k}"), row, Some(p), 0.0, 50.0 * k as f32, true);
            m.item("bg", bg, Some(it), 0.0, 0.0, true);
        }
        let sel = m.item("selector", selector, Some(p), -5.0, 98.0, true);
        m.item("bar", bar, Some(sel), 0.0, 0.0, true);
        let s = snapshot_from(&m, root, 0).unwrap();
        let gs = groups(&s);
        assert_eq!(gs.len(), 1);
        assert_eq!(focus_of(&s, &gs[0], &mut Looks::default()), Some(2));
    }

    #[test]
    fn a_two_item_menu_uses_the_learned_focused_look() {
        let (m, root, _) = list(3, 0);
        let s = snapshot_from(&m, root, 0).unwrap();
        let mut looks = Looks::default();
        let g = &groups(&s)[0];
        assert_eq!(focus_of(&s, g, &mut looks), Some(0));
        // the same template with two items (a dialog's yes / no): the learned look decides
        let two = Group {
            parent: g.parent,
            character: g.character,
            items: vec![g.items[1], g.items[0]],
        };
        assert_eq!(focus_of(&s, &two, &mut looks), Some(1));
        assert_eq!(focus_of(&s, &two, &mut Looks::default()), None, "nothing learned: no guess");
    }

    #[test]
    fn hovering_walks_the_focus_one_step_at_a_time_and_a_click_activates() {
        let (mut m, root, hls) = list(4, 0);
        let mut pl = Planner::default();
        let (x, y) = at(2);
        let mut focus = 0;
        let mut sent = Vec::new();
        for _frame in 0..40 {
            let s = snapshot_from(&m, root, 0).unwrap();
            let (outs, _) = pl.frame(
                &s,
                Pointer {
                    x,
                    y,
                    moved: true,
                    ..Pointer::default()
                },
            );
            for o in outs {
                sent.push(o);
                // the movie: Down moves the highlight one item on
                if o == Out::Tap(APT_PAD_DOWN) {
                    m.set_visible(hls[focus], false);
                    focus += 1;
                    m.set_visible(hls[focus], true);
                }
            }
        }
        assert_eq!(sent, vec![Out::Tap(APT_PAD_DOWN), Out::Tap(APT_PAD_DOWN)]);
        assert_eq!(focus, 2);
        let s = snapshot_from(&m, root, 0).unwrap();
        let (outs, seen) = pl.frame(
            &s,
            Pointer {
                x,
                y,
                pressed: true,
                held: true,
                ..Pointer::default()
            },
        );
        assert_eq!(outs, vec![Out::Tap(APT_PAD_A)]);
        assert_eq!(seen.focused.as_deref(), Some("root.page.b2"));
    }

    #[test]
    fn a_click_on_an_unfocused_item_walks_then_activates() {
        let (mut m, root, hls) = list(3, 2);
        let mut pl = Planner::default();
        let (x, y) = at(0);
        let mut focus = 2;
        let mut sent = Vec::new();
        for frame in 0..30 {
            let s = snapshot_from(&m, root, 0).unwrap();
            let (outs, _) = pl.frame(
                &s,
                Pointer {
                    x,
                    y,
                    pressed: frame == 0,
                    held: frame < 2,
                    released: frame == 2,
                    ..Pointer::default()
                },
            );
            for o in outs {
                sent.push(o);
                if o == Out::Tap(APT_PAD_UP) {
                    m.set_visible(hls[focus], false);
                    focus -= 1;
                    m.set_visible(hls[focus], true);
                }
            }
        }
        assert_eq!(
            sent,
            vec![Out::Tap(APT_PAD_UP), Out::Tap(APT_PAD_UP), Out::Tap(APT_PAD_A)]
        );
    }

    #[test]
    fn a_still_pointer_does_not_pull_the_focus_back_from_the_keys() {
        let (m, root, _) = list(4, 0);
        let mut pl = Planner::default();
        let (x, y) = at(2);
        let s = snapshot_from(&m, root, 0).unwrap();
        let (outs, seen) = pl.frame(&s, Pointer { x, y, ..Pointer::default() });
        assert!(outs.is_empty());
        assert_eq!(seen.hovered.as_deref(), Some("root.page.b2"));
    }

    #[test]
    fn an_item_the_focus_never_reaches_is_given_up() {
        let (m, root, _) = list(4, 0);
        let mut pl = Planner::default();
        let (x, y) = at(3);
        let mut taps = 0;
        for _ in 0..200 {
            let s = snapshot_from(&m, root, 0).unwrap();
            // the movie ignores every step (a disabled item, a page that is not listening)
            taps += pl
                .frame(
                    &s,
                    Pointer {
                        x,
                        y,
                        moved: true,
                        ..Pointer::default()
                    },
                )
                .0
                .len();
        }
        assert_eq!(taps as u32, MAX_STALLS + 1);
    }

    #[test]
    fn a_grid_is_walked_by_rows_and_columns() {
        let a = Rect {
            x0: 0.0,
            y0: 0.0,
            x1: 100.0,
            y1: 100.0,
        };
        let right_down = Rect {
            x0: 300.0,
            y0: 110.0,
            x1: 400.0,
            y1: 210.0,
        };
        assert_eq!(step_toward(&a, &right_down), APT_PAD_RIGHT);
        let below = Rect {
            x0: 0.0,
            y0: 110.0,
            x1: 100.0,
            y1: 210.0,
        };
        assert_eq!(step_toward(&a, &below), APT_PAD_DOWN);
        assert_eq!(step_toward(&below, &a), APT_PAD_UP);
        assert_eq!(step_toward(&right_down, &below), APT_PAD_LEFT);
    }

    #[test]
    fn no_menu_on_screen_a_click_is_the_pad_s_a() {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let s = snapshot_from(&m, root, 0).unwrap();
        let mut pl = Planner::default();
        let (outs, _) = pl.frame(
            &s,
            Pointer {
                x: 640.0,
                y: 360.0,
                pressed: true,
                held: true,
                ..Pointer::default()
            },
        );
        assert_eq!(outs, vec![Out::Tap(APT_PAD_A)]);
        // with a focused menu on screen, a click beside it does nothing
        let (m2, root2, _) = list(3, 1);
        let s2 = snapshot_from(&m2, root2, 0).unwrap();
        let (outs, _) = pl.frame(
            &s2,
            Pointer {
                x: 1200.0,
                y: 700.0,
                pressed: true,
                held: true,
                ..Pointer::default()
            },
        );
        assert!(outs.is_empty());
    }

    #[test]
    fn arrows_and_sliders_in_the_focused_item() {
        let mut m = FakeMem::new();
        let movie = m.character(KIND_MOVIE, None);
        let row = m.sprite();
        let bg = m.shape(600.0, 40.0);
        let glow = m.shape(600.0, 40.0);
        let arrow = m.shape(20.0, 20.0);
        let bar = m.shape(200.0, 10.0);
        let knob = m.shape(10.0, 20.0);
        let sp = m.sprite();
        let root = m.item("root", movie, None, 0.0, 0.0, true);
        let mut items = Vec::new();
        for k in 0..3 {
            let it = m.item(&format!("s{k}"), row, Some(root), 100.0, 100.0 + 50.0 * k as f32, true);
            m.item("bg", bg, Some(it), 0.0, 0.0, true);
            m.item("hl", glow, Some(it), 0.0, 0.0, k == 0);
            items.push(it);
        }
        // s0: an option cycler; s1: a slider with a knob at 25 %
        m.item("leftArrow", arrow, Some(items[0]), 300.0, 10.0, true);
        m.item("rightArrow", arrow, Some(items[0]), 560.0, 10.0, true);
        let sl = m.item("slider_msc", sp, Some(items[1]), 300.0, 15.0, true);
        m.item("bar", bar, Some(sl), 0.0, 0.0, true);
        m.item("knob", knob, Some(sl), 45.0, -5.0, true);
        let s = snapshot_from(&m, root, 0).unwrap();
        let i0 = s.nodes.iter().position(|n| n.name == "s0").unwrap();
        let i1 = s.nodes.iter().position(|n| n.name == "s1").unwrap();
        assert_eq!(part_at(&s, i0, 410.0, 120.0), Some(Part::Arrow(APT_PAD_LEFT)));
        assert_eq!(part_at(&s, i0, 670.0, 120.0), Some(Part::Arrow(APT_PAD_RIGHT)));
        assert_eq!(part_at(&s, i0, 200.0, 120.0), None);
        let Some(Part::Slider { track, knob }) = part_at(&s, i1, 550.0, 170.0) else {
            panic!("no slider");
        };
        assert_eq!(slider_step(&track, knob.as_ref(), 550.0), Some(APT_PAD_RIGHT));
        assert_eq!(slider_step(&track, knob.as_ref(), 305.0), Some(APT_PAD_LEFT));
        assert_eq!(slider_step(&track, knob.as_ref(), 450.0), None);

        // a click on the focused cycler's right arrow is Right, not A
        let mut pl = Planner::default();
        let (outs, _) = pl.frame(
            &s,
            Pointer {
                x: 670.0,
                y: 120.0,
                pressed: true,
                held: true,
                ..Pointer::default()
            },
        );
        assert_eq!(outs, vec![Out::Tap(APT_PAD_RIGHT)]);
    }

    #[test]
    fn client_pixels_map_onto_the_stage() {
        assert_eq!(to_stage(960, 540, 1920, 1080), (640.0, 360.0));
        assert_eq!(to_stage(0, 0, 0, 0), (0.0, 0.0));
    }
}
